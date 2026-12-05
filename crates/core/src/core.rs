//! [`Core`], [`CoreConfig`] and [`CoreHandle`]: the public face of the crate.

use std::future::Future;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use ndp_audio::{Engine, EngineConfig, OutputSelection};
use ndp_library::{ArtworkCache, DEFAULT_MAX_BYTES, Library};
use ndp_smart::Criteria;
use tokio::sync::{broadcast, mpsc, oneshot};

use crate::command::{
    AccountCommand, Command, LibraryCommand, OutputCommand, PlayerCommand, PlaylistCommand,
    QueueCommand, RemoteCommand, Reply, SettingsCommand, SongCommand,
};
use crate::controller::{self, CtlMsg, QueueEdit, Start};
use crate::ctx::{Ctx, CtxParts};
use crate::error::{CoreError, Result};
use crate::events::{Gap, LibraryEvent, SeqEvent};
use crate::read::{Artwork, Lyrics, SmartPreview};
use crate::secrets::SecretStore;
use crate::settings::{PairedDevice, PersistedSettings};
use crate::source::{NavidromeProvider, SourceProvider};
use crate::state::{DeviceInfo, OutputInfo, Snapshot, StateWatchers, unix_ms_now};
use crate::{account, resolve};

/// What [`Core::start`] needs from the app.
pub struct CoreConfig {
    /// Where `settings.json` lives.
    pub config_dir: PathBuf,
    /// Where the saved queue lives.
    pub data_dir: PathBuf,
    /// Where the artwork cache lives.
    pub cache_dir: PathBuf,
    /// A name for this machine, used to label the API v1 grant.
    pub device_name: String,
    /// Where passwords and tokens are kept. The app adapts the OS keyring.
    pub secrets: Arc<dyn SecretStore>,
    /// The audio output. [`OutputSelection::Default`] lets the saved device
    /// setting decide.
    pub audio_output: OutputSelection,
}

/// Entry point. See [`Core::start`].
pub struct Core;

impl Core {
    /// Starts core: a Tokio runtime on its own threads, the library, the
    /// audio engine and the background workers.
    ///
    /// The calling thread does not need a Tokio runtime. Saved credentials
    /// are used to reconnect in the background; the returned handle works at
    /// once and the [`AccountState`](crate::AccountState) slice reports
    /// progress.
    pub fn start(config: CoreConfig) -> Result<CoreHandle> {
        Self::start_with(config, None)
    }

    pub(crate) fn start_with(
        config: CoreConfig,
        provider: Option<Arc<dyn SourceProvider>>,
    ) -> Result<CoreHandle> {
        for dir in [&config.config_dir, &config.data_dir, &config.cache_dir] {
            std::fs::create_dir_all(dir)?;
        }
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(3)
            .thread_name("segue-core")
            .enable_all()
            .build()?;
        let library = Arc::new(Library::session()?);
        let artwork_cache = ArtworkCache::new(
            library.clone(),
            config.cache_dir.join("artwork"),
            DEFAULT_MAX_BYTES,
        )?;
        artwork_cache.clear()?;
        let persisted = PersistedSettings::load(&config.config_dir);
        let output = match (&config.audio_output, &persisted.settings.output_device) {
            (OutputSelection::Default, Some(id)) => OutputSelection::Device(id.clone()),
            (other, _) => other.clone(),
        };
        let engine = Engine::new(EngineConfig {
            output,
            replay_gain_mode: persisted.settings.replay_gain.into(),
            volume: f32::from(persisted.settings.volume) / 100.0,
            ..EngineConfig::default()
        })?;
        let (tx, rx) = mpsc::unbounded_channel();
        let ctx = Ctx::new(CtxParts {
            config_dir: config.config_dir,
            data_dir: config.data_dir,
            device_name: config.device_name,
            library,
            artwork: artwork_cache,
            secrets: config.secrets,
            persisted,
            player: tx.clone(),
            rt: runtime.handle().clone(),
        });
        let provider: Arc<dyn SourceProvider> =
            provider.unwrap_or_else(|| Arc::new(NavidromeProvider::new(ctx.session.clone())));
        let restored = controller::load_saved_queue(&ctx);
        controller::spawn(ctx.clone(), rx, tx, engine, provider, Start { restored });
        ctx.refresh_library_state();
        account::restore(&ctx);
        Ok(CoreHandle {
            inner: Arc::new(HandleInner {
                artwork: Artwork::new(ctx.clone()),
                ctx,
                runtime: Mutex::new(Some(runtime)),
                stopped: AtomicBool::new(false),
            }),
        })
    }
}

struct HandleInner {
    ctx: Arc<Ctx>,
    artwork: Artwork,
    runtime: Mutex<Option<tokio::runtime::Runtime>>,
    stopped: AtomicBool,
}

impl Drop for HandleInner {
    fn drop(&mut self) {
        // Never block here: the last handle may be dropped on an async thread.
        let rt = self
            .runtime
            .get_mut()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some(rt) = rt {
            rt.shutdown_background();
        }
    }
}

/// A handle to a running core. Cheap to clone; usable from any thread.
///
/// Both the GPUI app and the remote server hold one. Commands go in through
/// [`send`](Self::send), [`dispatch`](Self::dispatch) or
/// [`send_blocking`](Self::send_blocking); state comes out through
/// [`watchers`](Self::watchers), [`subscribe`](Self::subscribe) and
/// [`snapshot`](Self::snapshot).
#[derive(Clone)]
pub struct CoreHandle {
    inner: Arc<HandleInner>,
}

const STOPPED: &str = "core has shut down";

impl CoreHandle {
    // ---- commands --------------------------------------------------------

    fn submit(&self, cmd: Command) -> oneshot::Receiver<Result<Reply>> {
        let (reply, rx) = oneshot::channel();
        let ctx = self.inner.ctx.clone();
        match cmd {
            // Sent now, in call order, rather than when a task first runs.
            Command::Player(cmd) => {
                if let Err(rejected) = ctx.player.send(CtlMsg::Player(cmd, reply))
                    && let CtlMsg::Player(_, reply) = rejected.0
                {
                    let _ = reply.send(Err(CoreError::Unavailable(STOPPED.into())));
                }
            }
            other => {
                ctx.rt.clone().spawn(async move {
                    let result = execute(&ctx, other).await;
                    let _ = reply.send(result);
                });
            }
        }
        rx
    }

    /// Runs a command and returns its result.
    ///
    /// The command is queued when this function is *called*, not when the
    /// returned future is first polled, so `send` calls from one thread run
    /// in order. The future can be awaited on any executor.
    pub fn send(
        &self,
        cmd: impl Into<Command>,
    ) -> impl Future<Output = Result<Reply>> + Send + 'static {
        let rx = self.submit(cmd.into());
        async move {
            rx.await
                .unwrap_or_else(|_| Err(CoreError::Unavailable(STOPPED.into())))
        }
    }

    /// Runs a command and forgets it. A failure becomes an
    /// [`Event::Error`](crate::Event::Error).
    pub fn dispatch(&self, cmd: impl Into<Command>) {
        let rx = self.submit(cmd.into());
        let ctx = self.inner.ctx.clone();
        ctx.rt.clone().spawn(async move {
            if let Ok(Err(error)) = rx.await {
                ctx.hub.emit_error(error);
            }
        });
    }

    /// Runs a command and blocks the calling thread until it finishes. For
    /// non-async callers. Do not call it from inside an async task.
    pub fn send_blocking(&self, cmd: impl Into<Command>) -> Result<Reply> {
        self.submit(cmd.into())
            .blocking_recv()
            .unwrap_or_else(|_| Err(CoreError::Unavailable(STOPPED.into())))
    }

    // ---- state -----------------------------------------------------------

    /// The state slices as `watch` receivers. They work without a Tokio
    /// context, so a GUI executor can await `changed()`.
    pub fn watchers(&self) -> StateWatchers {
        self.inner.ctx.hub.watchers()
    }

    /// A receiver for new events, each with its sequence number. A slow
    /// receiver gets `RecvError::Lagged`; recover with
    /// [`events_since`](Self::events_since) or [`snapshot`](Self::snapshot).
    pub fn subscribe(&self) -> broadcast::Receiver<SeqEvent> {
        self.inner.ctx.hub.subscribe()
    }

    /// The events after `seq` still held in the 512-event ring buffer.
    ///
    /// # Errors
    ///
    /// [`Gap`] when some of them were dropped; fetch a
    /// [`snapshot`](Self::snapshot) instead.
    pub fn events_since(&self, seq: u64) -> std::result::Result<Vec<SeqEvent>, Gap> {
        self.inner.ctx.hub.events_since(seq)
    }

    /// All slices and the sequence number they correspond to.
    pub fn snapshot(&self) -> Snapshot {
        self.inner.ctx.hub.snapshot()
    }

    // ---- reads -----------------------------------------------------------

    /// The local library, for direct read-only queries (lists, search,
    /// album and playlist contents). Writes go through commands.
    pub fn library(&self) -> Arc<Library> {
        self.inner.ctx.library.clone()
    }

    /// The library filter currently in force, to pass to library queries.
    pub fn library_filter(&self) -> ndp_library::LibraryFilter {
        self.inner.ctx.library_filter()
    }

    /// Records when the session library was loaded. Embedders and tests that
    /// fill the library without a server load call this so the published slice
    /// (and the phone remote) know the catalog is usable.
    pub fn set_loaded_at(&self, at: Option<String>) {
        let ctx = self.inner.ctx.clone();
        ctx.set_loaded_at(at);
        ctx.refresh_library_state();
    }

    /// Cover art on demand.
    pub fn artwork(&self) -> Artwork {
        self.inner.artwork.clone()
    }

    /// Lyrics for a song: `getLyricsBySongId` when the server has it,
    /// otherwise `getLyrics`. `None` when there are none or the server cannot
    /// be reached.
    pub async fn lyrics(&self, song_id: &str) -> Option<Lyrics> {
        let ctx = self.inner.ctx.clone();
        let id = song_id.to_owned();
        ctx.rt
            .clone()
            .spawn(async move { crate::read::lyrics(&ctx, &id).await })
            .await
            .ok()
            .flatten()
    }

    /// The rules JSON of a smart playlist as Navidrome stores it, so rules
    /// from newer servers pass through unchanged. `None` for a regular
    /// playlist, or when the server or its native API cannot be reached.
    pub async fn playlist_rules(&self, playlist_id: &str) -> Option<serde_json::Value> {
        let ctx = self.inner.ctx.clone();
        let id = playlist_id.to_owned();
        ctx.rt
            .clone()
            .spawn(async move { crate::resolve::fetch_raw_rules(&ctx, &id).await })
            .await
            .ok()
            .flatten()
    }

    /// Evaluates smart playlist rules against the local library: the match
    /// count and the first `limit` songs. Works offline; the active library
    /// filter applies. A quick database read, safe to call on a keystroke.
    ///
    /// # Errors
    ///
    /// `Invalid` when the rules use something that cannot be evaluated
    /// locally; the editor then says the preview is unavailable.
    pub fn smart_preview(&self, criteria: &Criteria, limit: u32) -> Result<SmartPreview> {
        let ctx = &self.inner.ctx;
        let (count, songs) =
            resolve::preview(&ctx.library, criteria, &ctx.library_filter(), limit)?;
        Ok(SmartPreview { count, songs })
    }

    /// The audio output devices. May take a moment; call off the UI thread.
    pub fn outputs(&self) -> Vec<OutputInfo> {
        list_outputs()
    }

    /// Looks up a paired device by the hash of its token. The remote server
    /// calls this for every request, then
    /// [`RemoteCommand::TouchDevice`](crate::RemoteCommand::TouchDevice).
    pub fn find_device_by_token_hash(&self, token_hash: &str) -> Option<DeviceInfo> {
        self.inner
            .ctx
            .persisted
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .devices
            .iter()
            .find(|d| d.token_hash == token_hash)
            .map(DeviceInfo::from)
    }

    // ---- lifecycle -------------------------------------------------------

    /// Saves the play queue and the settings, stops audio and stops the
    /// runtime. Blocks; call it from a non-async thread (it is safe from an
    /// async thread too, but it will block that thread). Further commands
    /// fail with `Unavailable`. Idempotent.
    pub fn shutdown(&self) {
        if self.inner.stopped.swap(true, Ordering::AcqRel) {
            return;
        }
        let runtime = self
            .inner
            .runtime
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        let Some(runtime) = runtime else { return };
        let ctx = self.inner.ctx.clone();
        // A fresh thread has no runtime context, so `block_on` is always legal.
        let worker = std::thread::Builder::new()
            .name("segue-core-shutdown".into())
            .spawn(move || {
                runtime.block_on(finish(&ctx));
                runtime.shutdown_timeout(Duration::from_secs(3));
            });
        match worker {
            Ok(handle) => {
                let _ = handle.join();
            }
            Err(error) => tracing::warn!(%error, "could not start the shutdown thread"),
        }
    }
}

/// Saves state and stops the workers.
async fn finish(ctx: &Arc<Ctx>) {
    ctx.shutting_down.store(true, Ordering::Release);
    ctx.load_cancel.store(true, Ordering::Release);
    ctx.shutdown_wake.notify_waiters();
    let (done, wait) = oneshot::channel();
    if ctx.player.send(CtlMsg::Shutdown(done)).is_ok() {
        let _ = tokio::time::timeout(Duration::from_secs(8), wait).await;
    }
    if let Err(error) = ctx.flush_settings() {
        tracing::warn!(%error, "could not save settings");
    }
}

fn list_outputs() -> Vec<OutputInfo> {
    Engine::outputs()
        .into_iter()
        .map(|d| OutputInfo {
            id: d.id,
            name: d.name,
            is_default: d.is_default,
        })
        .collect()
}

// ---- command execution ---------------------------------------------------

async fn player(ctx: &Arc<Ctx>, cmd: PlayerCommand) -> Result<Reply> {
    controller::call(&ctx.player, |r| CtlMsg::Player(cmd, r)).await
}

async fn edit(ctx: &Arc<Ctx>, e: QueueEdit) -> Result<Reply> {
    controller::call(&ctx.player, |r| CtlMsg::Queue(e, r)).await
}

pub(crate) async fn execute(ctx: &Arc<Ctx>, cmd: Command) -> Result<Reply> {
    match cmd {
        Command::Player(c) => player(ctx, c).await,
        Command::Queue(c) => queue(ctx, c).await,
        Command::Song(c) => song(ctx, c).await,
        Command::Library(c) => library(ctx, c).await,
        Command::Playlist(c) => playlist(ctx, c).await,
        Command::Output(c) => output(ctx, c).await,
        Command::Account(c) => account_cmd(ctx, c).await,
        Command::Settings(c) => settings(ctx, c),
        Command::Remote(c) => remote(ctx, c),
    }
}

async fn queue(ctx: &Arc<Ctx>, cmd: QueueCommand) -> Result<Reply> {
    match cmd {
        QueueCommand::Replace {
            source,
            start_index,
            play,
        } => {
            let resolved = resolve::resolve(ctx, source).await?;
            if resolved.rows.is_empty() {
                return Err(CoreError::NotFound("there is nothing to play there".into()));
            }
            if start_index >= resolved.rows.len() {
                return Err(CoreError::Invalid(format!(
                    "start index {start_index} is outside the {} songs",
                    resolved.rows.len()
                )));
            }
            edit(
                ctx,
                QueueEdit::Replace {
                    rows: resolved.rows,
                    start: start_index,
                    play,
                    source: resolved.source,
                },
            )
            .await
        }
        QueueCommand::AddNext { source } => {
            let resolved = resolve::resolve(ctx, source).await?;
            edit(ctx, QueueEdit::AddNext(resolved.rows)).await
        }
        QueueCommand::AddLast { source } => {
            let resolved = resolve::resolve(ctx, source).await?;
            edit(ctx, QueueEdit::AddLast(resolved.rows)).await
        }
        QueueCommand::Remove { index } => edit(ctx, QueueEdit::Remove(index)).await,
        QueueCommand::Move { from, to } => edit(ctx, QueueEdit::Move(from, to)).await,
        QueueCommand::Clear => edit(ctx, QueueEdit::Clear).await,
        QueueCommand::JumpTo { index } => edit(ctx, QueueEdit::JumpTo(index)).await,
        QueueCommand::RestoreServerQueue { play } => edit(ctx, QueueEdit::Restore { play }).await,
    }
}

async fn blocking<T: Send + 'static>(
    ctx: &Arc<Ctx>,
    f: impl FnOnce(&Ctx) -> Result<T> + Send + 'static,
) -> Result<T> {
    let ctx = ctx.clone();
    tokio::task::spawn_blocking(move || f(&ctx))
        .await
        .map_err(CoreError::internal)?
}

/// A local write that also has to reach the server.
#[derive(Clone, Copy)]
enum SongWrite {
    Love(bool),
    Rate(u8),
}

/// Applies a love or rating locally, then writes it through to the server.
///
/// The local row is updated first so the UI responds at once. If the server
/// refuses, all four rating/star fields (values and timestamps) are put back
/// and the error is returned; `SongChanged` is only emitted after success.
/// Without a connection the write is refused with `NotConnected`: a local-only
/// change would be overwritten by the next load and never reach the server.
async fn song(ctx: &Arc<Ctx>, cmd: SongCommand) -> Result<Reply> {
    let (song_id, write) = match cmd {
        SongCommand::Love { song_id } => (song_id, SongWrite::Love(true)),
        SongCommand::Unlove { song_id } => (song_id, SongWrite::Love(false)),
        SongCommand::Rate { song_id, rating } => {
            if rating > 5 {
                return Err(CoreError::Invalid(format!(
                    "rating {rating} is not in 0..=5"
                )));
            }
            (song_id, SongWrite::Rate(rating))
        }
    };
    let session = ctx.require_session()?;
    let id = song_id.clone();
    let old = blocking(ctx, move |ctx| Ok(ctx.library.song_flags(&id)?)).await?;
    let id = song_id.clone();
    blocking(ctx, move |ctx| {
        match write {
            SongWrite::Love(loved) => ctx.library.set_loved(&id, loved)?,
            SongWrite::Rate(rating) => ctx.library.set_rating(&id, i64::from(rating))?,
        }
        Ok(())
    })
    .await?;

    let rest = session.server.rest();
    let result = match write {
        SongWrite::Love(true) => rest.star(&[song_id.as_str()], &[], &[]).await,
        SongWrite::Love(false) => rest.unstar(&[song_id.as_str()], &[], &[]).await,
        SongWrite::Rate(rating) => rest.set_rating(&song_id, i32::from(rating)).await,
    };
    if let Err(error) = result {
        let id = song_id.clone();
        blocking(ctx, move |ctx| Ok(ctx.library.restore_flags(&id, &old)?)).await?;
        return Err(error.into());
    }
    ctx.hub.emit_library(LibraryEvent::SongChanged {
        id: song_id.clone(),
    });
    let _ = ctx.player.send(CtlMsg::SongChanged(song_id));
    Ok(Reply::Ack)
}

async fn library(ctx: &Arc<Ctx>, cmd: LibraryCommand) -> Result<Reply> {
    match cmd {
        LibraryCommand::Refresh => {
            ctx.require_session()?;
            let task = ctx.clone();
            let runner = task.clone();
            task.rt.spawn(async move {
                // Failures are reported through LoadFinished and the slice.
                let _ = crate::load::session(&runner).await;
            });
            Ok(Reply::Ack)
        }
        LibraryCommand::SetFilter { library_ids } => {
            ctx.update_settings(|p| p.settings.library_filter = library_ids);
            blocking(ctx, |ctx| {
                ctx.refresh_library_state();
                Ok(())
            })
            .await?;
            ctx.hub.emit_library(LibraryEvent::FilterChanged);
            Ok(Reply::Ack)
        }
    }
}

/// Most song ids sent in one `createPlaylist`/`updatePlaylist` URL. Keeps the
/// query well under the 8 KB a proxy such as nginx accepts.
const PLAYLIST_BATCH: usize = 150;

async fn playlist(ctx: &Arc<Ctx>, cmd: PlaylistCommand) -> Result<Reply> {
    use ndp_navidrome::NativeApi;
    use ndp_navidrome::native::{NewPlaylist, PlaylistUpdate};
    use ndp_navidrome::opensubsonic::UpdatePlaylistOptions;
    match cmd {
        PlaylistCommand::Create { name, song_ids } => {
            let session = ctx.require_session()?;
            let rest = session.server.rest();
            let mut chunks = song_ids.chunks(PLAYLIST_BATCH);
            let first: Vec<&str> = chunks
                .next()
                .map(|chunk| chunk.iter().map(String::as_str).collect())
                .unwrap_or_default();
            let created = rest.create_playlist(None, Some(&name), &first).await?;
            for chunk in chunks {
                let mut update = UpdatePlaylistOptions::new();
                for id in chunk {
                    update = update.add_song(id.as_str());
                }
                rest.update_playlist(&created.id, &update).await?;
            }
            crate::load::playlists(ctx).await?;
            Ok(Reply::Id(created.id))
        }
        PlaylistCommand::AddSongs {
            playlist_id,
            song_ids,
        } => {
            if song_ids.is_empty() {
                return Ok(Reply::Ack);
            }
            let session = ctx.require_session()?;
            for chunk in song_ids.chunks(PLAYLIST_BATCH) {
                let mut update = UpdatePlaylistOptions::new();
                for id in chunk {
                    update = update.add_song(id.as_str());
                }
                session
                    .server
                    .rest()
                    .update_playlist(&playlist_id, &update)
                    .await?;
            }
            crate::load::playlists(ctx).await?;
            Ok(Reply::Ack)
        }
        PlaylistCommand::CreateSmart {
            name,
            comment,
            public,
            criteria,
        } => {
            let session = ctx.require_session()?;
            let native = native_for_playlists(&session)?;
            let id = native
                .create_playlist(&NewPlaylist {
                    name,
                    comment,
                    public,
                    rules: Some(criteria.to_value()),
                })
                .await?;
            crate::load::playlists(ctx).await?;
            Ok(Reply::Id(id))
        }
        PlaylistCommand::UpdateSmart {
            id,
            name,
            comment,
            public,
            criteria,
        } => {
            let session = ctx.require_session()?;
            let native = native_for_playlists(&session)?;
            native
                .update_playlist(
                    &id,
                    &PlaylistUpdate {
                        name,
                        comment,
                        public,
                        rules: criteria.map(|c| c.to_value()),
                    },
                )
                .await?;
            crate::load::playlists(ctx).await?;
            Ok(Reply::Ack)
        }
        PlaylistCommand::Delete { id } => {
            let session = ctx.require_session()?;
            // Navidrome's own delete removes smart playlists as well; the
            // Subsonic call is the fallback for servers without `/api`.
            match session.server.native() {
                Some(native) => native.delete_playlist(&id).await?,
                None => session.server.rest().delete_playlist(&id).await?,
            }
            crate::load::playlists(ctx).await?;
            Ok(Reply::Ack)
        }
        PlaylistCommand::ExportNsp {
            criteria,
            name,
            path,
        } => {
            let mut criteria = *criteria;
            if let Some(name) = name {
                criteria
                    .extra
                    .insert("name".into(), serde_json::Value::String(name));
            }
            let text = criteria.to_json_pretty();
            let target = path.clone();
            blocking(ctx, move |_| {
                crate::settings::write_atomic(&target, text.as_bytes())
            })
            .await?;
            Ok(Reply::Path(path))
        }
    }
}

fn native_for_playlists(session: &crate::session::Session) -> Result<&ndp_navidrome::NativeClient> {
    session.server.native().ok_or_else(|| {
        CoreError::Unavailable(
            "this server has no native API; export the rules as an .nsp file instead".into(),
        )
    })
}

async fn output(ctx: &Arc<Ctx>, cmd: OutputCommand) -> Result<Reply> {
    match cmd {
        OutputCommand::List => {
            let devices = tokio::task::spawn_blocking(list_outputs)
                .await
                .map_err(CoreError::internal)?;
            Ok(Reply::Outputs(devices))
        }
        OutputCommand::Select { device } => {
            if let Some(id) = &device {
                let devices = tokio::task::spawn_blocking(list_outputs)
                    .await
                    .map_err(CoreError::internal)?;
                if !devices.iter().any(|d| &d.id == id) {
                    return Err(CoreError::NotFound(format!("output device {id}")));
                }
            }
            controller::call(&ctx.player, |r| CtlMsg::SetOutput(device, r)).await
        }
    }
}

async fn account_cmd(ctx: &Arc<Ctx>, cmd: AccountCommand) -> Result<Reply> {
    match cmd {
        AccountCommand::Connect {
            url,
            username,
            password,
            api_key,
        } => {
            account::connect(ctx, &url, &username, &password, api_key).await?;
            Ok(Reply::Ack)
        }
        AccountCommand::SignOut => {
            account::sign_out(ctx).await?;
            Ok(Reply::Ack)
        }
        AccountCommand::ListGrants => {
            let session = ctx.require_session()?;
            Ok(Reply::Grants(
                account::list_grants(session.server.v1()).await?,
            ))
        }
        AccountCommand::RevokeGrant { id } => {
            let session = ctx.require_session()?;
            account::revoke_grant(session.server.v1(), &id).await?;
            Ok(Reply::Ack)
        }
    }
}

fn settings(ctx: &Arc<Ctx>, cmd: SettingsCommand) -> Result<Reply> {
    match cmd {
        SettingsCommand::SetReplayGain { mode } => {
            ctx.update_settings(|p| p.settings.replay_gain = mode);
            let _ = ctx.player.send(CtlMsg::SetReplayGain(mode.into()));
        }
        SettingsCommand::SetSongColumns { columns } => {
            if columns.is_empty() || columns.iter().any(|c| c.trim().is_empty()) {
                return Err(CoreError::Invalid(
                    "the song table needs at least one named column".into(),
                ));
            }
            ctx.update_settings(|p| p.settings.song_columns = columns);
        }
        SettingsCommand::SetAppearance { appearance } => {
            // `update_settings` clamps the ranges.
            ctx.update_settings(|p| p.settings.appearance = appearance);
        }
        SettingsCommand::SetHomeSections { sections } => {
            // `update_settings` completes the list.
            ctx.update_settings(|p| p.settings.home_sections = sections);
        }
        SettingsCommand::SetRemoteEnabled { enabled } => {
            ctx.update_settings(|p| p.settings.remote.enabled = enabled);
        }
        SettingsCommand::SetRemotePort { port } => {
            if port == 0 {
                return Err(CoreError::Invalid("port 0 is not allowed".into()));
            }
            ctx.update_settings(|p| p.settings.remote.port = port);
        }
    }
    Ok(Reply::Ack)
}

/// A device's `last_seen` is rewritten at most this often.
const TOUCH_EVERY_MS: u64 = 30_000;

fn remote(ctx: &Arc<Ctx>, cmd: RemoteCommand) -> Result<Reply> {
    match cmd {
        RemoteCommand::AddDevice(new) => {
            if new.name.trim().is_empty() || new.token_hash.is_empty() {
                return Err(CoreError::Invalid(
                    "a device needs a name and a token hash".into(),
                ));
            }
            let device = PairedDevice {
                id: format!("{:016x}", rand::random::<u64>()),
                name: new.name,
                token_hash: new.token_hash,
                scopes: new.scopes,
                paired_at_ms: unix_ms_now(),
                last_seen_ms: None,
            };
            let info = DeviceInfo::from(&device);
            let added = ctx.update_settings(|p| {
                if p.devices.iter().any(|d| d.token_hash == device.token_hash) {
                    false
                } else {
                    p.devices.push(device);
                    true
                }
            });
            if !added {
                return Err(CoreError::Invalid(
                    "that token is already registered".into(),
                ));
            }
            ctx.flush_settings()?;
            Ok(Reply::Device(info))
        }
        RemoteCommand::RevokeDevice { id } => {
            let removed = ctx.update_settings(|p| {
                let before = p.devices.len();
                p.devices.retain(|d| d.id != id);
                p.devices.len() != before
            });
            if !removed {
                return Err(CoreError::NotFound("device".into()));
            }
            ctx.flush_settings()?;
            Ok(Reply::Ack)
        }
        RemoteCommand::TouchDevice { id } => {
            let now = unix_ms_now();
            let found = ctx.update_settings(|p| match p.devices.iter_mut().find(|d| d.id == id) {
                Some(d) => {
                    if d.last_seen_ms
                        .is_none_or(|t| now.saturating_sub(t) >= TOUCH_EVERY_MS)
                    {
                        d.last_seen_ms = Some(now);
                    }
                    true
                }
                None => false,
            });
            if found {
                Ok(Reply::Ack)
            } else {
                Err(CoreError::NotFound("device".into()))
            }
        }
        RemoteCommand::ListDevices => {
            let devices = ctx
                .persisted
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .devices
                .clone();
            Ok(Reply::Devices(devices))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::{NewDevice, QueueSource};
    use crate::events::Event;
    use crate::secrets::{MemorySecretStore, account_key};
    use crate::settings::{AccountRecord, SETTINGS_FILE};
    use crate::state::AccountState;
    use crate::test_support::MemoryProvider;
    use ndp_audio::NullOutputConfig;
    use ndp_library::{LibraryRecord, SongRecord};

    struct Fixture {
        dir: tempfile::TempDir,
        secrets: Arc<MemorySecretStore>,
        provider: Arc<MemoryProvider>,
    }

    impl Fixture {
        fn new() -> Self {
            Self {
                dir: tempfile::tempdir().unwrap(),
                secrets: Arc::new(MemorySecretStore::new()),
                provider: Arc::new(MemoryProvider::default()),
            }
        }

        fn start(&self) -> CoreHandle {
            let root = self.dir.path();
            Core::start_with(
                CoreConfig {
                    config_dir: root.join("config"),
                    data_dir: root.join("data"),
                    cache_dir: root.join("cache"),
                    device_name: "test-box".into(),
                    secrets: self.secrets.clone(),
                    audio_output: OutputSelection::Null(NullOutputConfig::default()),
                },
                Some(self.provider.clone()),
            )
            .unwrap()
        }

        fn seed(&self, core: &CoreHandle, ids: &[&str]) {
            let lib = core.library();
            lib.upsert_libraries(&[LibraryRecord {
                id: 1,
                name: "Music".into(),
                path: None,
            }])
            .unwrap();
            for id in ids {
                lib.upsert_songs(&[SongRecord {
                    id: (*id).into(),
                    library_id: 1,
                    title: format!("Title {id}"),
                    suffix: Some("wav".into()),
                    duration: Some(60.0),
                    loved: *id == "b",
                    ..SongRecord::default()
                }])
                .unwrap();
                self.provider
                    .add(id, None, crate::test_support::wav(8_000, 60.0));
            }
        }
    }

    fn songs(ids: &[&str]) -> QueueSource {
        QueueSource::Songs {
            ids: ids.iter().map(|s| (*s).to_owned()).collect(),
            name: None,
        }
    }

    #[test]
    fn set_home_sections_keeps_the_order_and_completes_the_list() {
        use crate::{HomeSection, HomeSectionSetting};
        let fx = Fixture::new();
        let core = fx.start();
        let sections = vec![
            HomeSectionSetting {
                section: HomeSection::Random,
                visible: true,
            },
            HomeSectionSetting {
                section: HomeSection::Featured,
                visible: false,
            },
        ];
        core.send_blocking(SettingsCommand::SetHomeSections { sections })
            .unwrap();
        let got = core.snapshot().settings.home_sections.clone();
        assert_eq!(got.len(), HomeSection::ALL.len());
        assert_eq!(got[0].section, HomeSection::Random);
        assert!(got[0].visible);
        assert_eq!(got[1].section, HomeSection::Featured);
        assert!(!got[1].visible);
        core.shutdown();
    }

    #[test]
    fn set_appearance_clamps_and_updates_the_slice() {
        let fx = Fixture::new();
        let core = fx.start();
        let mut appearance = crate::AppearanceSettings {
            accent: crate::Accent::Green,
            opacity: 10,
            blur: true,
            ..Default::default()
        };
        appearance.waveform.gap = 99;
        appearance.waveform.height = 1;
        appearance.waveform.density = crate::Density::Fixed(5);
        core.send_blocking(SettingsCommand::SetAppearance { appearance })
            .unwrap();
        let got = core.snapshot().settings.appearance;
        assert_eq!(got.accent, crate::Accent::Green);
        assert_eq!(got.opacity, 50);
        assert!(got.blur);
        assert_eq!(got.waveform.gap, 4);
        assert_eq!(got.waveform.height, 24);
        assert_eq!(got.waveform.density, crate::Density::Fixed(24));
        core.shutdown();
    }

    #[test]
    fn works_from_a_plain_thread_and_settings_survive_a_restart() {
        let fx = Fixture::new();
        let core = fx.start();
        fx.seed(&core, &["a", "b", "c"]);
        core.send_blocking(QueueCommand::Replace {
            source: songs(&["a", "b", "c"]),
            start_index: 1,
            play: false,
        })
        .unwrap();
        core.send_blocking(PlayerCommand::SetVolume { volume: 30 })
            .unwrap();
        core.send_blocking(PlayerCommand::SetRepeat {
            mode: crate::RepeatMode::All,
        })
        .unwrap();
        core.send_blocking(SettingsCommand::SetSongColumns {
            columns: vec!["title".into(), "year".into()],
        })
        .unwrap();
        let snap = core.snapshot();
        assert_eq!(snap.queue.items.len(), 3);
        assert_eq!(snap.queue.current, Some(1));
        assert_eq!(snap.playback.volume, 30);
        assert_eq!(
            snap.now_playing.song.as_ref().map(|s| s.id.as_str()),
            Some("b")
        );
        assert!(snap.seq >= 5, "events were numbered: {}", snap.seq);
        core.shutdown();
        core.shutdown(); // idempotent
        assert!(matches!(
            core.send_blocking(PlayerCommand::Pause),
            Err(CoreError::Unavailable(_))
        ));

        let on_disk =
            std::fs::read_to_string(fx.dir.path().join("config").join(SETTINGS_FILE)).unwrap();
        assert!(on_disk.contains("\"volume\": 30"), "{on_disk}");
        assert!(
            fx.dir
                .path()
                .join("data")
                .join(crate::controller::QUEUE_FILE)
                .exists()
        );

        let core = fx.start();
        let snap = core.snapshot();
        assert_eq!(snap.settings.volume, 30);
        assert_eq!(snap.playback.volume, 30);
        assert_eq!(snap.playback.repeat, crate::RepeatMode::All);
        assert_eq!(snap.settings.song_columns, ["title", "year"]);
        // The catalog is a session: a restart starts empty, so the saved queue
        // ids have no rows to resolve until the account loads the library.
        assert!(snap.queue.items.is_empty());
        assert_eq!(snap.playback.status, crate::PlayStatus::Stopped);
        assert!(snap.now_playing.song.is_none());
        core.shutdown();
    }

    #[test]
    fn fire_and_forget_errors_become_events() {
        let fx = Fixture::new();
        let core = fx.start();
        let mut rx = core.subscribe();
        core.dispatch(QueueCommand::Remove { index: 9 });
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        let err = loop {
            match rx.try_recv() {
                Ok(SeqEvent {
                    event: Event::Error(e),
                    ..
                }) => break e,
                Ok(_) => {}
                Err(_) => {
                    assert!(std::time::Instant::now() < deadline, "no error event");
                    std::thread::sleep(Duration::from_millis(10));
                }
            }
        };
        assert_eq!(err.kind(), crate::ErrorKind::Invalid);
        let all = core.events_since(0).unwrap();
        assert!(all.iter().any(|e| matches!(e.event, Event::Error(_))));
        assert!(core.events_since(10_000).is_err());
        core.shutdown();
    }

    #[test]
    fn device_registry_adds_finds_touches_and_revokes() {
        let fx = Fixture::new();
        let core = fx.start();
        let reply = core
            .send_blocking(RemoteCommand::AddDevice(NewDevice {
                name: "Pixel".into(),
                token_hash: "hash1".into(),
                scopes: vec!["control".into(), "library:read".into()],
            }))
            .unwrap();
        let Reply::Device(info) = reply else {
            panic!("{reply:?}")
        };
        assert_eq!(info.name, "Pixel");
        assert_eq!(core.snapshot().remote.devices.len(), 1);
        assert_eq!(core.find_device_by_token_hash("hash1").unwrap().id, info.id);
        assert!(core.find_device_by_token_hash("other").is_none());
        assert!(
            core.send_blocking(RemoteCommand::AddDevice(NewDevice {
                name: "Dup".into(),
                token_hash: "hash1".into(),
                scopes: vec![],
            }))
            .is_err()
        );
        core.send_blocking(RemoteCommand::TouchDevice {
            id: info.id.clone(),
        })
        .unwrap();
        let Reply::Devices(list) = core.send_blocking(RemoteCommand::ListDevices).unwrap() else {
            panic!()
        };
        assert_eq!(list[0].token_hash, "hash1");
        assert!(list[0].last_seen_ms.is_some());
        core.send_blocking(SettingsCommand::SetRemoteEnabled { enabled: true })
            .unwrap();
        core.send_blocking(SettingsCommand::SetRemotePort { port: 9191 })
            .unwrap();
        assert!(
            core.send_blocking(SettingsCommand::SetRemotePort { port: 0 })
                .is_err()
        );
        core.shutdown();

        let core = fx.start();
        let remote = core.snapshot().remote;
        assert!(remote.enabled);
        assert_eq!(remote.port, 9191);
        assert_eq!(remote.devices.len(), 1, "devices persist");
        core.send_blocking(RemoteCommand::RevokeDevice {
            id: info.id.clone(),
        })
        .unwrap();
        assert!(core.find_device_by_token_hash("hash1").is_none());
        assert!(matches!(
            core.send_blocking(RemoteCommand::RevokeDevice { id: info.id }),
            Err(CoreError::NotFound(_))
        ));
        core.shutdown();
    }

    #[test]
    fn saved_credentials_are_read_back_and_sign_out_forgets_them() {
        let fx = Fixture::new();
        // An account whose server is not there: the secret must be found
        // (otherwise the state would be `Error`), the connect must fail on the
        // network (`Offline`), and the retry loop must keep going.
        let url = "http://127.0.0.1:1";
        fx.secrets
            .set(&account_key(url, "me"), r#"{"password":"pw"}"#)
            .unwrap();
        let config = fx.dir.path().join("config");
        std::fs::create_dir_all(&config).unwrap();
        let mut p = PersistedSettings::default();
        p.settings.account = Some(AccountRecord {
            url: url.into(),
            user: "me".into(),
            ..AccountRecord::default()
        });
        p.save(&config).unwrap();

        let core = fx.start();
        let mut watch = core.watchers().account;
        assert!(matches!(**watch.borrow(), AccountState::Connecting { .. }));
        let deadline = std::time::Instant::now() + Duration::from_secs(15);
        loop {
            let state = (**watch.borrow_and_update()).clone();
            match state {
                AccountState::Offline { user, .. } => {
                    assert_eq!(user, "me");
                    break;
                }
                AccountState::Error { message, .. } => panic!("unexpected error: {message}"),
                _ => {}
            }
            assert!(std::time::Instant::now() < deadline, "never went offline");
            std::thread::sleep(Duration::from_millis(50));
        }
        // Commands that need a server say so.
        assert!(matches!(
            core.send_blocking(LibraryCommand::Refresh),
            Err(CoreError::NotConnected)
        ));
        assert!(matches!(
            core.send_blocking(PlaylistCommand::Delete { id: "x".into() }),
            Err(CoreError::NotConnected)
        ));
        core.send_blocking(AccountCommand::SignOut).unwrap();
        assert!(fx.secrets.keys().is_empty(), "secret removed");
        assert!(core.snapshot().settings.account.is_none());
        assert_eq!(*core.snapshot().account, AccountState::Disconnected);
        core.shutdown();
    }

    #[test]
    fn a_failed_connect_stores_nothing() {
        let fx = Fixture::new();
        let core = fx.start();
        let err = core
            .send_blocking(AccountCommand::Connect {
                url: "http://127.0.0.1:1".into(),
                username: "me".into(),
                password: "pw".into(),
                api_key: None,
            })
            .unwrap_err();
        assert_eq!(err.kind(), crate::ErrorKind::Network);
        assert!(fx.secrets.keys().is_empty());
        assert!(matches!(
            *core.snapshot().account,
            AccountState::Error { .. }
        ));
        assert!(core.snapshot().settings.account.is_none());
        let invalid = core
            .send_blocking(AccountCommand::Connect {
                url: " ".into(),
                username: "me".into(),
                password: "pw".into(),
                api_key: None,
            })
            .unwrap_err();
        assert_eq!(invalid.kind(), crate::ErrorKind::Invalid);
        core.shutdown();
    }

    #[test]
    fn smart_preview_and_nsp_export_work_offline() {
        let fx = Fixture::new();
        let core = fx.start();
        fx.seed(&core, &["a", "b", "c"]);
        let criteria =
            Criteria::from_json(r#"{"all":[{"is":{"loved":true}}],"sort":"title"}"#).unwrap();
        let preview = core.smart_preview(&criteria, 50).unwrap();
        assert_eq!(preview.count, 1);
        assert_eq!(preview.songs[0].id, "b");
        let all = Criteria::from_json(r#"{"all":[{"gt":{"rating":-1}}],"sort":"title"}"#).unwrap();
        let capped = core.smart_preview(&all, 2).unwrap();
        assert_eq!(capped.songs.len(), 2);
        assert_eq!(
            capped.count, 3,
            "the count is not capped by the preview limit"
        );

        let path = fx.dir.path().join("out").join("loved.nsp");
        let reply = core
            .send_blocking(PlaylistCommand::ExportNsp {
                criteria: Box::new(criteria.clone()),
                name: Some("Loved".into()),
                path: path.clone(),
            })
            .unwrap();
        assert_eq!(reply, Reply::Path(path.clone()));
        let back = Criteria::from_json(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(
            back.extra.get("name").and_then(|v| v.as_str()),
            Some("Loved")
        );
        assert_eq!(back.expr, criteria.expr);
        // Saving to the server needs a connection.
        assert!(matches!(
            core.send_blocking(PlaylistCommand::CreateSmart {
                name: "x".into(),
                comment: String::new(),
                public: false,
                criteria: Box::new(criteria),
            }),
            Err(CoreError::NotConnected)
        ));
        core.shutdown();
    }

    #[test]
    fn queue_sources_resolve_from_the_library() {
        let fx = Fixture::new();
        let core = fx.start();
        fx.seed(&core, &["a", "b", "c"]);
        let err = core
            .send_blocking(QueueCommand::Replace {
                source: QueueSource::Album {
                    id: "missing".into(),
                },
                start_index: 0,
                play: false,
            })
            .unwrap_err();
        assert_eq!(err.kind(), crate::ErrorKind::NotFound);
        let err = core
            .send_blocking(QueueCommand::Replace {
                source: songs(&["a"]),
                start_index: 3,
                play: false,
            })
            .unwrap_err();
        assert_eq!(err.kind(), crate::ErrorKind::Invalid);
        core.send_blocking(QueueCommand::Replace {
            source: songs(&["a", "c"]),
            start_index: 0,
            play: false,
        })
        .unwrap();
        core.send_blocking(QueueCommand::AddLast {
            source: songs(&["b"]),
        })
        .unwrap();
        core.send_blocking(QueueCommand::Move { from: 2, to: 0 })
            .unwrap();
        let q = core.snapshot().queue;
        let ids: Vec<&str> = q.items.iter().map(|i| i.song_id.as_str()).collect();
        assert_eq!(ids, ["b", "a", "c"]);
        assert_eq!(q.current, Some(1), "current follows the moved items");
        assert_eq!(q.version, 3);
        core.shutdown();
    }
}
