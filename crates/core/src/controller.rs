//! The playback controller: queue in, engine calls out.
//!
//! One task owns the [`QueueModel`], the playback state and the audio
//! [`Engine`]. Everything reaches it as a [`CtlMsg`]: commands from clients,
//! engine events, and the results of stream opens. Because one task handles
//! every message in order there are no locks and no races between, say, a
//! `Next` command and a gapless transition.
//!
//! # Opening tracks
//!
//! Opening a stream takes network time, so it runs on the runtime and comes
//! back as [`CtlMsg::Opened`], tagged with the `epoch` it was requested in.
//! Every action that makes earlier opens irrelevant (starting another track,
//! a transition) bumps the epoch, and stale results are dropped.
//!
//! # Gapless
//!
//! The engine emits `NeedNext` shortly before the current track ends. The
//! controller then opens the track that [`QueueModel::auto_next`] points at
//! and hands it to `Engine::enqueue_next`. When the queue changes while a
//! next track is loaded, the controller re-evaluates and replaces it.
//!
//! # Fallback
//!
//! If the engine cannot decode a source (`EngineEvent::Unsupported`) the
//! controller retries once with a server-side transcode, see
//! [`fallback_format`](crate::source::fallback_format).

use std::collections::HashSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ndp_audio::{Engine, EngineEvent, PositionAnchor as EnginePosition, Source, SourceId};
use ndp_library::SongRow;
use serde_json::json;
use tokio::sync::{mpsc, oneshot};

use crate::command::{PlayerCommand, Reply};
use crate::ctx::{Ctx, PendingScrobble};
use crate::dto::SongInfo;
use crate::error::{CoreError, Result};
use crate::events::LibraryEvent;
use crate::queue::{Change, QueueItem, QueueModel, QueuePatch, QueueSourceInfo, SourceKind};
use crate::scrobble::ScrobbleTracker;
use crate::settings::write_atomic;
use crate::source::{OpenRequest, SourceProvider, fallback_format};
use crate::state::{
    AudioFormat, NowPlaying, PlayStatus, PlaybackState, PositionAnchor, QueueState, RestorableQueue,
};

/// A reply channel for one command.
pub(crate) type Responder = oneshot::Sender<Result<Reply>>;

/// Name of the file that keeps the queue between runs.
pub(crate) const QUEUE_FILE: &str = "queue.json";

/// Previous restarts the track when more than this far in.
const RESTART_AFTER: Duration = Duration::from_secs(3);
/// Position anchors that agree with the extrapolation to within this are not
/// published again.
const DRIFT_TOLERANCE: Duration = Duration::from_millis(150);
/// Seconds between queue saves while playing.
const SAVE_EVERY_TICKS: u32 = 30;
/// Most songs sent in one `savePlayQueue` call.
const MAX_SAVED_SONGS: usize = 500;

/// A queue change with its songs already looked up.
pub(crate) enum QueueEdit {
    Replace {
        rows: Vec<SongRow>,
        start: usize,
        play: bool,
        source: QueueSourceInfo,
    },
    AddNext(Vec<SongRow>),
    AddLast(Vec<SongRow>),
    Remove(usize),
    Move(usize, usize),
    Clear,
    JumpTo(usize),
    Restore {
        play: bool,
    },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum OpenKind {
    Current,
    Next,
}

pub(crate) enum CtlMsg {
    Player(PlayerCommand, Responder),
    Queue(QueueEdit, Responder),
    Engine(EngineEvent),
    Opened {
        epoch: u64,
        kind: OpenKind,
        uid: u64,
        result: Result<Source>,
    },
    /// A song's data changed; refresh Now Playing when it is the current one.
    SongChanged(String),
    /// The server's saved queue, read after connecting.
    ServerQueue(Option<RestorableQueue>),
    /// A session load finished: resolve the queue saved by the last run.
    LibraryLoaded,
    /// The account went away: stop and clear the queue.
    SignedOut,
    /// Switch the audio device.
    SetOutput(Option<String>, Responder),
    /// Change the ReplayGain mode.
    SetReplayGain(ndp_audio::ReplayGainMode),
    Shutdown(oneshot::Sender<()>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NextState {
    None,
    Opening(u64),
    Queued(u64),
    Failed(u64),
}

/// What the controller needs to start. The restored queue is resolved
/// against the library once a load has filled it.
pub(crate) struct Start {
    pub restored: Option<RestoredQueue>,
}

/// A queue read back from `queue.json`: song ids only, because the session
/// library is empty until the first load and the rows are looked up then.
pub(crate) struct RestoredQueue {
    pub ids: Vec<String>,
    /// Index into `ids`.
    pub current: Option<usize>,
    pub position_ms: u64,
}

struct Controller {
    ctx: Arc<Ctx>,
    engine: Engine,
    provider: Arc<dyn SourceProvider>,
    tx: mpsc::UnboundedSender<CtlMsg>,
    queue: QueueModel,
    playback: PlaybackState,
    now_playing: NowPlaying,
    restorable: Option<RestorableQueue>,
    /// The queue from the last run, waiting for the library to load. While it
    /// is pending and the queue is empty, `queue.json` is not overwritten.
    pending_restore: Option<RestoredQueue>,
    epoch: u64,
    loaded_uid: Option<u64>,
    pending_uid: Option<u64>,
    next: NextState,
    need_next: bool,
    transcoded: HashSet<u64>,
    pending_seek: Option<Duration>,
    ignore_anchors_before: Option<Instant>,
    tracker: Option<ScrobbleTracker>,
    ticks: u32,
}

/// Starts the controller task and the thread that forwards engine events.
pub(crate) fn spawn(
    ctx: Arc<Ctx>,
    rx: mpsc::UnboundedReceiver<CtlMsg>,
    tx: mpsc::UnboundedSender<CtlMsg>,
    engine: Engine,
    provider: Arc<dyn SourceProvider>,
    start: Start,
) {
    let events = engine.events();
    let forward = tx.clone();
    let spawned = std::thread::Builder::new()
        .name("segue-engine-events".into())
        .spawn(move || {
            while let Ok(event) = events.recv() {
                if forward.send(CtlMsg::Engine(event)).is_err() {
                    break;
                }
            }
        });
    if let Err(error) = spawned {
        ctx.hub
            .emit_error(CoreError::Internal(format!("engine event thread: {error}")));
    }
    let playback = (*ctx.hub.playback()).clone();
    let mut queue = QueueModel::new();
    queue.set_shuffle(playback.shuffle);
    queue.set_repeat(playback.repeat);
    let mut controller = Controller {
        ctx: ctx.clone(),
        engine,
        provider,
        tx,
        queue,
        playback,
        now_playing: NowPlaying::default(),
        restorable: None,
        pending_restore: start.restored,
        epoch: 0,
        loaded_uid: None,
        pending_uid: None,
        next: NextState::None,
        need_next: false,
        transcoded: HashSet::new(),
        pending_seek: None,
        ignore_anchors_before: None,
        tracker: None,
        ticks: 0,
    };
    controller.resolve_pending_restore(ctx.loaded_at().is_some());
    ctx.rt.spawn(controller.run(rx));
}

impl Controller {
    async fn run(mut self, mut rx: mpsc::UnboundedReceiver<CtlMsg>) {
        let mut ticker = tokio::time::interval(Duration::from_secs(1));
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            tokio::select! {
                msg = rx.recv() => match msg {
                    None => break,
                    Some(CtlMsg::Shutdown(done)) => {
                        self.shutdown().await;
                        let _ = done.send(());
                        break;
                    }
                    Some(msg) => self.handle(msg),
                },
                _ = ticker.tick(), if self.playback.status == PlayStatus::Playing => self.on_tick(),
            }
        }
        // Dropping the engine joins its thread; keep that off the async workers.
        let engine = self.engine;
        let _ = tokio::task::spawn_blocking(move || drop(engine)).await;
    }

    fn handle(&mut self, msg: CtlMsg) {
        match msg {
            CtlMsg::Player(cmd, reply) => {
                let _ = reply.send(self.player_command(cmd).map(|()| Reply::Ack));
            }
            CtlMsg::Queue(edit, reply) => {
                let result = self.queue_edit(edit);
                // The user built a new queue; the old one is no longer wanted.
                if !self.queue.is_empty() {
                    self.pending_restore = None;
                }
                let _ = reply.send(result.map(|()| Reply::Ack));
            }
            CtlMsg::Engine(event) => self.engine_event(event),
            CtlMsg::Opened {
                epoch,
                kind,
                uid,
                result,
            } => self.opened(epoch, kind, uid, result),
            CtlMsg::SongChanged(id) => {
                if self.now_playing.song.as_ref().is_some_and(|s| s.id == id) {
                    self.publish_now_playing();
                }
            }
            CtlMsg::ServerQueue(q) => {
                // Only offer a queue that differs from the one already here.
                self.restorable = q.filter(|saved| {
                    !saved.items.iter().map(|i| i.song_id.as_str()).eq(self
                        .queue
                        .items()
                        .iter()
                        .map(|i| i.song_id.as_str()))
                });
                self.publish_queue_meta();
            }
            CtlMsg::LibraryLoaded => self.resolve_pending_restore(true),
            CtlMsg::SignedOut => {
                self.finish_scrobble();
                let change = self.queue.clear();
                self.restorable = None;
                self.pending_restore = None;
                self.stop_internal();
                self.publish_queue(change.patch);
                self.publish_now_playing();
            }
            CtlMsg::SetOutput(device, reply) => {
                let selection = match &device {
                    Some(id) => ndp_audio::OutputSelection::Device(id.clone()),
                    None => ndp_audio::OutputSelection::Default,
                };
                self.engine.set_output(selection);
                self.playback.output.device.clone_from(&device);
                self.publish_playback();
                self.ctx
                    .update_settings(|p| p.settings.output_device = device);
                let _ = reply.send(Ok(Reply::Ack));
            }
            CtlMsg::SetReplayGain(mode) => self.engine.set_replay_gain_mode(mode),
            CtlMsg::Shutdown(_) => {}
        }
    }

    // ---- publishing ------------------------------------------------------

    fn publish_playback(&self) {
        self.ctx.hub.publish_playback(self.playback.clone());
    }

    fn queue_state(&self) -> QueueState {
        QueueState {
            version: self.queue.version(),
            items: self.queue.items().to_vec(),
            current: self.queue.current(),
            source: self.queue.source().cloned(),
            restorable_queue: self.restorable.clone(),
        }
    }

    fn publish_queue(&self, patch: QueuePatch) {
        self.ctx.hub.publish_queue(self.queue_state(), patch);
    }

    fn publish_queue_meta(&self) {
        self.ctx
            .hub
            .publish_queue(self.queue_state(), QueuePatch::Meta);
    }

    fn publish_change(&self, change: &Change) {
        self.publish_queue(change.patch.clone());
    }

    fn publish_now_playing(&mut self) {
        let row = self
            .queue
            .current_item()
            .and_then(|i| self.ctx.library.song(&i.song_id).ok().flatten());
        let uid = self.queue.current_item().map(|i| i.uid);
        let (song, cover_id) = match (&row, self.queue.current_item()) {
            (Some(row), _) => {
                let info = SongInfo::from(row);
                let cover = info.cover_id.clone();
                (Some(info), cover)
            }
            // The song is not in the library (yet): show what the queue knows.
            (None, Some(item)) => (
                Some(SongInfo {
                    id: item.song_id.clone(),
                    title: item.title.clone(),
                    album: item.album.clone(),
                    album_id: None,
                    artist: item.artist.clone(),
                    artist_id: None,
                    album_artist: None,
                    genre: None,
                    track: None,
                    disc: None,
                    year: None,
                    duration_ms: item.duration_ms,
                    suffix: None,
                    bitrate: None,
                    bit_depth: None,
                    sample_rate: None,
                    channels: None,
                    cover_id: item.cover_id.clone(),
                    rating: 0,
                    loved: false,
                    play_count: 0,
                }),
                item.cover_id.clone(),
            ),
            (None, None) => (None, None),
        };
        let np = NowPlaying {
            song,
            cover_id,
            queue_uid: uid,
        };
        if np != self.now_playing {
            self.now_playing = np.clone();
            self.ctx.hub.publish_now_playing(np);
        }
    }

    fn set_anchor(&mut self, position: Duration, rate: f32) {
        self.playback.position = PositionAnchor::now(position.as_millis() as u64, rate);
        self.ignore_anchors_before = Some(self.playback.position.at);
    }

    fn position_now(&self) -> Duration {
        self.playback.position.position_now()
    }

    // ---- restore ---------------------------------------------------------

    /// Turns the queue saved by the last run into queue items once the
    /// library holds its songs. Before a load has finished, an empty lookup
    /// keeps the queue pending; after one, it is dropped.
    fn resolve_pending_restore(&mut self, loaded: bool) {
        let Some(r) = self.pending_restore.take() else {
            return;
        };
        if !self.queue.is_empty() {
            return;
        }
        let rows = match self.ctx.library.songs_by_ids(&r.ids) {
            Ok(rows) => rows,
            Err(error) => {
                tracing::debug!(%error, "cannot look up the saved queue");
                if !loaded {
                    self.pending_restore = Some(r);
                }
                return;
            }
        };
        if rows.is_empty() {
            if !loaded {
                self.pending_restore = Some(r);
            }
            return;
        }
        // Unknown songs were dropped, so find the current one by id.
        let current_id = r.current.and_then(|c| r.ids.get(c));
        let current = current_id.and_then(|id| rows.iter().position(|row| &row.id == id));
        let items: Vec<QueueItem> = rows.iter().map(|row| self.queue.make_item(row)).collect();
        let start = current.filter(|c| *c < items.len());
        let source = Some(QueueSourceInfo {
            kind: SourceKind::Restored,
            id: None,
            name: None,
        });
        if let Ok(change) = self.queue.replace(items, start, source) {
            self.publish_change(&change);
            if start.is_some() {
                self.pending_seek = Some(Duration::from_millis(r.position_ms));
                self.playback.duration_ms = self.queue.current_item().and_then(|i| i.duration_ms);
                self.set_anchor(Duration::from_millis(r.position_ms), 0.0);
                self.publish_playback();
            }
            self.publish_now_playing();
        }
    }

    // ---- player commands -------------------------------------------------

    fn player_command(&mut self, cmd: PlayerCommand) -> Result<()> {
        match cmd {
            PlayerCommand::Play => self.play(),
            PlayerCommand::Pause => {
                self.pause();
                Ok(())
            }
            PlayerCommand::Toggle => {
                if self.playback.status == PlayStatus::Playing {
                    self.pause();
                    Ok(())
                } else {
                    self.play()
                }
            }
            PlayerCommand::Stop => {
                self.finish_scrobble();
                self.stop_internal();
                Ok(())
            }
            PlayerCommand::Next => {
                self.go_next();
                Ok(())
            }
            PlayerCommand::Previous => {
                self.go_previous();
                Ok(())
            }
            PlayerCommand::Seek { position_ms } => self.seek(Duration::from_millis(position_ms)),
            PlayerCommand::SetVolume { volume } => {
                if volume > 100 {
                    return Err(CoreError::Invalid(format!(
                        "volume {volume} is not in 0..=100"
                    )));
                }
                self.engine.set_volume(f32::from(volume) / 100.0);
                self.playback.volume = volume;
                self.publish_playback();
                self.ctx.update_settings(|p| p.settings.volume = volume);
                Ok(())
            }
            PlayerCommand::SetShuffle { enabled } => {
                self.queue.set_shuffle(enabled);
                self.playback.shuffle = enabled;
                self.publish_playback();
                self.ctx.update_settings(|p| p.settings.shuffle = enabled);
                self.invalidate_next();
                Ok(())
            }
            PlayerCommand::SetRepeat { mode } => {
                self.queue.set_repeat(mode);
                self.playback.repeat = mode;
                self.publish_playback();
                self.ctx.update_settings(|p| p.settings.repeat = mode);
                self.invalidate_next();
                Ok(())
            }
        }
    }

    fn play(&mut self) -> Result<()> {
        match self.playback.status {
            PlayStatus::Playing => Ok(()),
            PlayStatus::Paused => {
                let pos = self.position_now();
                self.playback.status = PlayStatus::Playing;
                if self.loaded_uid.is_some() {
                    self.engine.resume();
                }
                if let Some(t) = self.tracker.as_mut() {
                    t.resume(Instant::now());
                }
                self.set_anchor(pos, 1.0);
                self.publish_playback();
                Ok(())
            }
            PlayStatus::Stopped => {
                if self.queue.current().is_none() {
                    let first = self.queue.first();
                    match self.queue.set_current(first)? {
                        Some(change) => self.publish_change(&change),
                        None => {
                            return Err(CoreError::NotFound("the queue is empty".into()));
                        }
                    }
                }
                self.play_current();
                Ok(())
            }
        }
    }

    fn pause(&mut self) {
        if self.playback.status != PlayStatus::Playing {
            return;
        }
        let pos = self.position_now();
        if self.loaded_uid.is_some() {
            self.engine.pause();
        }
        if let Some(t) = self.tracker.as_mut() {
            t.pause(Instant::now());
        }
        self.playback.status = PlayStatus::Paused;
        self.set_anchor(pos, 0.0);
        self.publish_playback();
    }

    fn seek(&mut self, to: Duration) -> Result<()> {
        if self.queue.current().is_none() {
            return Err(CoreError::Invalid("nothing to seek in".into()));
        }
        let to = match self.playback.duration_ms {
            Some(d) => to.min(Duration::from_millis(d)),
            None => to,
        };
        let rate = if self.playback.status == PlayStatus::Playing {
            1.0
        } else {
            0.0
        };
        if self.loaded_uid.is_some() {
            self.engine.seek(to);
        } else {
            // Not loaded yet (restored or still opening): apply at start.
            self.pending_seek = Some(to);
        }
        self.set_anchor(to, if self.loaded_uid.is_some() { rate } else { 0.0 });
        self.publish_playback();
        Ok(())
    }

    fn go_next(&mut self) {
        let target = if self.queue.current().is_none() {
            self.queue.first()
        } else {
            self.queue.manual_next()
        };
        match target {
            Some(idx) => self.jump(idx),
            None => {
                self.finish_scrobble();
                self.stop_internal();
            }
        }
    }

    fn go_previous(&mut self) {
        let restart =
            self.playback.status != PlayStatus::Stopped && self.position_now() > RESTART_AFTER;
        if !restart && let Some(idx) = self.queue.manual_prev() {
            self.jump(idx);
            return;
        }
        if self.queue.current().is_some() {
            let _ = self.seek(Duration::ZERO);
        }
    }

    /// Makes `idx` current and plays it.
    fn jump(&mut self, idx: usize) {
        self.pending_seek = None;
        match self.queue.set_current(Some(idx)) {
            Ok(Some(change)) => self.publish_change(&change),
            Ok(None) => {}
            Err(error) => {
                self.ctx.hub.emit_error(error);
                return;
            }
        }
        self.play_current();
    }

    // ---- loading and stopping -------------------------------------------

    /// Starts the current queue item from the beginning (or from
    /// `pending_seek`).
    fn play_current(&mut self) {
        let Some(item) = self.queue.current_item().cloned() else {
            self.stop_internal();
            return;
        };
        self.finish_scrobble();
        self.epoch += 1;
        self.next = NextState::None;
        self.need_next = false;
        self.loaded_uid = None;
        self.pending_uid = None;
        self.transcoded.remove(&item.uid);
        self.playback.status = PlayStatus::Playing;
        self.playback.buffering = true;
        self.playback.duration_ms = item.duration_ms;
        self.playback.format = None;
        let start = self.pending_seek.unwrap_or(Duration::ZERO);
        self.set_anchor(start, 0.0);
        self.publish_playback();
        self.publish_now_playing();
        self.spawn_open(&item, OpenKind::Current, None);
    }

    fn spawn_open(&self, item: &QueueItem, kind: OpenKind, transcode: Option<String>) {
        let library = self.ctx.library.clone();
        let provider = self.provider.clone();
        let tx = self.tx.clone();
        let epoch = self.epoch;
        let uid = item.uid;
        let song_id = item.song_id.clone();
        self.ctx.rt.spawn(async move {
            let lookup = tokio::task::spawn_blocking(move || library.song(&song_id)).await;
            let result = match lookup {
                Ok(Ok(Some(song))) => {
                    provider
                        .open(OpenRequest {
                            id: SourceId::new(uid.to_string()),
                            song,
                            transcode,
                        })
                        .await
                }
                Ok(Ok(None)) => Err(CoreError::NotFound("song is not in the library".into())),
                Ok(Err(e)) => Err(e.into()),
                Err(e) => Err(CoreError::internal(e)),
            };
            let _ = tx.send(CtlMsg::Opened {
                epoch,
                kind,
                uid,
                result,
            });
        });
    }

    fn opened(&mut self, epoch: u64, kind: OpenKind, uid: u64, result: Result<Source>) {
        if epoch != self.epoch {
            return; // Stale: something newer already started.
        }
        match (kind, result) {
            (OpenKind::Current, Ok(source)) => {
                if self.queue.current_item().map(|i| i.uid) != Some(uid) {
                    return;
                }
                self.pending_uid = Some(uid);
                self.engine.play(source);
                if self.playback.status == PlayStatus::Paused {
                    self.engine.pause();
                }
            }
            (OpenKind::Current, Err(error)) => {
                self.ctx.hub.emit_error(error);
                self.stop_internal();
            }
            (OpenKind::Next, Ok(source)) => {
                let desired = self.desired_next_uid();
                if self.next == NextState::Opening(uid)
                    && desired == Some(uid)
                    && self.loaded_uid.is_some()
                {
                    self.engine.enqueue_next(source);
                    self.next = NextState::Queued(uid);
                }
            }
            (OpenKind::Next, Err(error)) => {
                if self.next == NextState::Opening(uid) {
                    self.next = NextState::Failed(uid);
                    self.ctx.hub.emit_error(error);
                }
            }
        }
    }

    /// Stops the engine and resets playback. The queue stays.
    fn stop_internal(&mut self) {
        self.epoch += 1;
        self.engine.stop();
        self.loaded_uid = None;
        self.pending_uid = None;
        self.next = NextState::None;
        self.need_next = false;
        self.pending_seek = None;
        self.transcoded.clear();
        self.playback.status = PlayStatus::Stopped;
        self.playback.buffering = false;
        self.playback.format = None;
        self.playback.duration_ms = self.queue.current_item().and_then(|i| i.duration_ms);
        self.set_anchor(Duration::ZERO, 0.0);
        self.publish_playback();
        self.publish_now_playing();
    }

    // ---- next track ------------------------------------------------------

    fn desired_next_uid(&self) -> Option<u64> {
        self.queue
            .auto_next()
            .and_then(|i| self.queue.items().get(i))
            .map(|i| i.uid)
    }

    /// Re-evaluates which track follows the current one.
    fn invalidate_next(&mut self) {
        if matches!(self.next, NextState::Failed(_)) {
            self.next = NextState::None;
        }
        self.refresh_next();
    }

    fn refresh_next(&mut self) {
        if !self.need_next || self.loaded_uid.is_none() {
            return;
        }
        let desired = self.desired_next_uid();
        match (self.next, desired) {
            (NextState::Queued(u) | NextState::Opening(u) | NextState::Failed(u), Some(d))
                if u == d => {}
            (NextState::Queued(_), None) => {
                self.engine.clear_next();
                self.next = NextState::None;
            }
            (NextState::Opening(_) | NextState::Failed(_) | NextState::None, None) => {
                self.next = NextState::None;
            }
            (state, Some(d)) => {
                if matches!(state, NextState::Queued(_)) {
                    self.engine.clear_next();
                }
                let Some(item) = self.queue.items().iter().find(|i| i.uid == d).cloned() else {
                    return;
                };
                self.next = NextState::Opening(d);
                let transcode = self
                    .transcoded
                    .contains(&d)
                    .then(|| self.fallback_for(&item));
                self.spawn_open(&item, OpenKind::Next, transcode);
            }
        }
    }

    fn fallback_for(&self, item: &QueueItem) -> String {
        let suffix = self
            .ctx
            .library
            .song(&item.song_id)
            .ok()
            .flatten()
            .and_then(|s| s.suffix);
        fallback_format(suffix.as_deref()).to_owned()
    }

    // ---- queue edits -----------------------------------------------------

    fn queue_edit(&mut self, edit: QueueEdit) -> Result<()> {
        match edit {
            QueueEdit::Replace {
                rows,
                start,
                play,
                source,
            } => {
                self.finish_scrobble();
                let items: Vec<QueueItem> = rows.iter().map(|r| self.queue.make_item(r)).collect();
                let change = self.queue.replace(items, Some(start), Some(source))?;
                self.transcoded.clear();
                self.pending_seek = None;
                self.publish_change(&change);
                self.after_replace(play);
                Ok(())
            }
            QueueEdit::AddNext(rows) => {
                let items: Vec<QueueItem> = rows.iter().map(|r| self.queue.make_item(r)).collect();
                if let Some(change) = self.queue.insert_next(items) {
                    self.publish_change(&change);
                    self.invalidate_next();
                }
                Ok(())
            }
            QueueEdit::AddLast(rows) => {
                let items: Vec<QueueItem> = rows.iter().map(|r| self.queue.make_item(r)).collect();
                if let Some(change) = self.queue.insert_last(items) {
                    self.publish_change(&change);
                    self.invalidate_next();
                }
                Ok(())
            }
            QueueEdit::Remove(index) => {
                let change = self.queue.remove(index)?;
                self.publish_change(&change);
                if change.current_changed {
                    self.finish_scrobble();
                    if self.queue.current().is_none() {
                        self.stop_internal();
                    } else if self.playback.status == PlayStatus::Playing {
                        self.play_current();
                    } else {
                        self.stop_internal();
                    }
                } else {
                    self.invalidate_next();
                }
                Ok(())
            }
            QueueEdit::Move(from, to) => {
                let change = self.queue.move_item(from, to)?;
                self.publish_change(&change);
                self.invalidate_next();
                Ok(())
            }
            QueueEdit::Clear => {
                self.finish_scrobble();
                let change = self.queue.clear();
                self.publish_change(&change);
                self.stop_internal();
                Ok(())
            }
            QueueEdit::JumpTo(index) => {
                if index >= self.queue.len() {
                    return Err(CoreError::Invalid(format!(
                        "queue index {index} is outside the {} items",
                        self.queue.len()
                    )));
                }
                self.jump(index);
                Ok(())
            }
            QueueEdit::Restore { play } => {
                let saved = self
                    .restorable
                    .as_ref()
                    .ok_or_else(|| CoreError::NotFound("the server has no saved queue".into()))?;
                let ids: Vec<String> = saved.items.iter().map(|i| i.song_id.clone()).collect();
                let rows = self.ctx.library.songs_by_ids(&ids)?;
                // Unknown songs were dropped, so find the current one by id.
                let current_id = saved
                    .current
                    .and_then(|c| saved.items.get(c))
                    .map(|i| i.song_id.clone());
                let start = current_id
                    .and_then(|id| rows.iter().position(|r| r.id == id))
                    .unwrap_or(0);
                if rows.is_empty() {
                    // Keep the offer: the library may still be loading.
                    let message = if self.ctx.loaded_at().is_some() {
                        "none of the saved songs are in the library"
                    } else {
                        "the library is still loading; try again when it has loaded"
                    };
                    return Err(CoreError::NotFound(message.into()));
                }
                let Some(saved) = self.restorable.take() else {
                    return Err(CoreError::NotFound("the server has no saved queue".into()));
                };
                self.finish_scrobble();
                let items: Vec<QueueItem> = rows.iter().map(|r| self.queue.make_item(r)).collect();
                let source = QueueSourceInfo {
                    kind: SourceKind::Restored,
                    id: None,
                    name: saved.changed_by.clone(),
                };
                let change = self.queue.replace(items, Some(start), Some(source))?;
                self.transcoded.clear();
                self.pending_seek = Some(Duration::from_millis(saved.position_ms));
                self.publish_change(&change);
                self.after_replace(play);
                Ok(())
            }
        }
    }

    /// After the queue was replaced: start the new current item or park on it.
    fn after_replace(&mut self, play: bool) {
        if play {
            self.play_current();
        } else {
            let seek = self.pending_seek;
            self.stop_internal();
            if let Some(p) = seek {
                self.pending_seek = Some(p);
                self.set_anchor(p, 0.0);
                self.publish_playback();
            }
        }
    }

    // ---- engine events ---------------------------------------------------

    fn uid_of(id: &SourceId) -> Option<u64> {
        id.as_str().parse().ok()
    }

    fn audio_format(&self, uid: u64, f: &ndp_audio::AudioFormatInfo) -> AudioFormat {
        AudioFormat {
            codec: f.codec.clone(),
            sample_rate: f.sample_rate,
            bit_depth: f.bit_depth,
            channels: f.channels,
            transcoded: self.transcoded.contains(&uid),
        }
    }

    fn engine_event(&mut self, event: EngineEvent) {
        match event {
            EngineEvent::Started {
                id,
                duration,
                format,
            } => {
                let Some(uid) = Self::uid_of(&id) else { return };
                if self.pending_uid != Some(uid) {
                    return;
                }
                self.pending_uid = None;
                self.loaded_uid = Some(uid);
                self.playback.buffering = false;
                if let Some(d) = duration {
                    self.playback.duration_ms = Some(d.as_millis() as u64);
                }
                self.playback.format = Some(self.audio_format(uid, &format));
                let start = self.pending_seek.take().unwrap_or(Duration::ZERO);
                if !start.is_zero() {
                    self.engine.seek(start);
                }
                let rate = if self.playback.status == PlayStatus::Playing {
                    1.0
                } else {
                    0.0
                };
                self.set_anchor(start, rate);
                self.publish_playback();
                self.begin_play_tracking();
            }
            EngineEvent::Position(anchor) => self.engine_position(&anchor),
            EngineEvent::NeedNext { id } => {
                if Self::uid_of(&id) == self.loaded_uid && self.loaded_uid.is_some() {
                    self.need_next = true;
                    self.refresh_next();
                }
            }
            EngineEvent::Transitioned {
                from: _,
                to,
                duration,
                format,
            } => self.transitioned(&to, duration, &format),
            EngineEvent::TrackEnded { id } => {
                if Self::uid_of(&id) != self.loaded_uid || self.loaded_uid.is_none() {
                    return;
                }
                self.finish_scrobble();
                match self.queue.auto_next() {
                    // The next track was not ready in time: load it the slow way.
                    Some(idx) => self.jump(idx),
                    None => self.stop_internal(),
                }
            }
            EngineEvent::Unsupported { id, reason } => self.unsupported(&id, &reason),
            EngineEvent::Stopped | EngineEvent::Underrun => {}
            EngineEvent::Error { id, message } => {
                let uid = id.as_ref().and_then(Self::uid_of);
                self.ctx
                    .hub
                    .emit_error(CoreError::Unavailable(format!("audio: {message}")));
                if uid.is_none() || uid == self.loaded_uid {
                    self.finish_scrobble();
                    self.stop_internal();
                }
            }
            EngineEvent::OutputChanged { name, .. } => {
                self.playback.output.name = Some(name);
                self.publish_playback();
            }
        }
    }

    fn engine_position(&mut self, anchor: &EnginePosition) {
        if Self::uid_of(&anchor.id) != self.loaded_uid || self.loaded_uid.is_none() {
            return;
        }
        if anchor.playing != (self.playback.status == PlayStatus::Playing) {
            return; // Raced with a pause or resume that is already applied.
        }
        if self.ignore_anchors_before.is_some_and(|t| anchor.at < t) {
            return; // Measured before our last seek, pause or resume.
        }
        let reported = anchor.position;
        let ours = self.playback.position.position_at(anchor.at);
        let drift = reported.abs_diff(ours);
        if drift > DRIFT_TOLERANCE {
            self.playback.position = PositionAnchor::at_instant(
                reported.as_millis() as u64,
                anchor.at,
                if anchor.playing { 1.0 } else { 0.0 },
            );
            self.publish_playback();
        }
    }

    fn transitioned(
        &mut self,
        to: &SourceId,
        duration: Option<Duration>,
        format: &ndp_audio::AudioFormatInfo,
    ) {
        let expected = match self.next {
            NextState::Queued(uid) => uid,
            _ => match Self::uid_of(to) {
                Some(uid) => uid,
                None => return,
            },
        };
        self.finish_scrobble();
        self.epoch += 1;
        self.next = NextState::None;
        self.need_next = false;
        self.loaded_uid = Some(expected);
        self.pending_uid = None;
        if let Some(idx) = self.queue.index_of_uid(expected) {
            match self.queue.set_current(Some(idx)) {
                Ok(Some(change)) => self.publish_change(&change),
                Ok(None) => {}
                Err(error) => self.ctx.hub.emit_error(error),
            }
        }
        self.playback.status = PlayStatus::Playing;
        self.playback.buffering = false;
        self.playback.duration_ms = duration
            .map(|d| d.as_millis() as u64)
            .or_else(|| self.queue.current_item().and_then(|i| i.duration_ms));
        self.playback.format = Some(self.audio_format(expected, format));
        self.set_anchor(Duration::ZERO, 1.0);
        self.publish_playback();
        self.publish_now_playing();
        self.begin_play_tracking();
    }

    fn unsupported(&mut self, id: &SourceId, reason: &str) {
        let Some(uid) = Self::uid_of(id) else { return };
        let Some(item) = self.queue.items().iter().find(|i| i.uid == uid).cloned() else {
            return;
        };
        let is_current = self.pending_uid == Some(uid) || self.loaded_uid == Some(uid);
        let is_next = matches!(self.next, NextState::Queued(u) | NextState::Opening(u) if u == uid);
        if !is_current && !is_next {
            return;
        }
        if self.transcoded.contains(&uid) {
            self.ctx.hub.emit_error(CoreError::Unavailable(format!(
                "cannot play \"{}\": {reason}",
                item.title
            )));
            if is_current {
                self.finish_scrobble();
                self.stop_internal();
            } else {
                self.next = NextState::Failed(uid);
            }
            return;
        }
        self.transcoded.insert(uid);
        let format = self.fallback_for(&item);
        tracing::info!(song = %item.song_id, %format, %reason, "retrying with server transcode");
        if is_current {
            self.epoch += 1;
            self.pending_uid = None;
            self.loaded_uid = None;
            self.playback.buffering = true;
            self.publish_playback();
            self.spawn_open(&item, OpenKind::Current, Some(format));
        } else {
            self.next = NextState::Opening(uid);
            self.spawn_open(&item, OpenKind::Next, Some(format));
        }
    }

    // ---- scrobbling and saving ------------------------------------------

    fn begin_play_tracking(&mut self) {
        let Some(item) = self.queue.current_item().cloned() else {
            return;
        };
        let length = self.playback.duration_ms.map(Duration::from_millis);
        let started = crate::state::unix_ms_now();
        let mut tracker =
            ScrobbleTracker::start(item.song_id.clone(), length, started, Instant::now());
        if self.playback.status != PlayStatus::Playing {
            tracker.pause(Instant::now());
        }
        self.tracker = Some(tracker);
        self.send_now_playing(&item.song_id, started);
    }

    fn send_now_playing(&self, song_id: &str, started_ms: u64) {
        let Some(session) = self.ctx.session() else {
            return;
        };
        let id = song_id.to_owned();
        self.ctx.rt.spawn(async move {
            if let Err(error) = session
                .server
                .rest()
                .scrobble(&id, Some(started_ms as i64), Some(false))
                .await
            {
                tracing::debug!(%error, "now-playing report failed");
            }
        });
    }

    /// Submits the running play when it was listened to long enough, then
    /// forgets it.
    fn finish_scrobble(&mut self) {
        if let Some(mut tracker) = self.tracker.take() {
            tracker.pause(Instant::now());
            if tracker.take_due(Instant::now()) {
                self.submit_scrobble(&tracker);
            }
        }
    }

    fn submit_scrobble(&mut self, tracker: &ScrobbleTracker) {
        let id = tracker.song_id().to_owned();
        if let Err(error) = self.ctx.library.record_play(&id) {
            tracing::debug!(%error, "cannot record play locally");
        }
        queue_scrobble(
            &self.ctx,
            PendingScrobble {
                song_id: id.clone(),
                started_ms: tracker.started_unix_ms() as i64,
            },
        );
        flush_scrobbles(&self.ctx);
        self.ctx
            .hub
            .emit_library(LibraryEvent::SongChanged { id: id.clone() });
        if self.now_playing.song.as_ref().is_some_and(|s| s.id == id) {
            self.publish_now_playing();
        }
    }

    fn on_tick(&mut self) {
        let now = Instant::now();
        let due = self.tracker.as_mut().is_some_and(|t| t.take_due(now));
        if due && let Some(t) = self.tracker.clone() {
            self.submit_scrobble(&t);
        }
        self.ticks += 1;
        if self.ticks >= SAVE_EVERY_TICKS {
            self.ticks = 0;
            self.save_queue_in_background();
        }
    }

    fn save_snapshot(&self) -> SavedQueue {
        let items = self.queue.items();
        let current = self.queue.current();
        // Long queues are cut to a window around the current song, because
        // `savePlayQueue` carries every id in the request.
        let window_start = current
            .map_or(0, |c| c.saturating_sub(MAX_SAVED_SONGS / 10))
            .min(items.len().saturating_sub(MAX_SAVED_SONGS));
        let window_end = (window_start + MAX_SAVED_SONGS).min(items.len());
        SavedQueue {
            all_ids: items.iter().map(|i| i.song_id.clone()).collect(),
            current,
            position_ms: self.position_now().as_millis() as u64,
            server_ids: items[window_start..window_end]
                .iter()
                .map(|i| i.song_id.clone())
                .collect(),
        }
    }

    /// Whether the queue from the last run is still waiting for the library,
    /// so an empty queue must not be written over it.
    fn keep_saved_queue(&self) -> bool {
        self.pending_restore.is_some() && self.queue.is_empty()
    }

    fn save_queue_in_background(&self) {
        if self.keep_saved_queue() {
            return;
        }
        let saved = self.save_snapshot();
        let ctx = self.ctx.clone();
        self.ctx.rt.spawn(async move {
            saved.persist(ctx).await;
        });
    }

    async fn shutdown(&mut self) {
        self.finish_scrobble();
        let saved = (!self.keep_saved_queue()).then(|| self.save_snapshot());
        self.engine.stop();
        if let Some(saved) = saved {
            saved.persist(self.ctx.clone()).await;
        }
    }
}

/// What gets written to `queue.json` and `savePlayQueue`.
struct SavedQueue {
    all_ids: Vec<String>,
    current: Option<usize>,
    position_ms: u64,
    server_ids: Vec<String>,
}

impl SavedQueue {
    async fn persist(self, ctx: Arc<Ctx>) {
        let path = ctx.data_dir.join(QUEUE_FILE);
        let doc = json!({
            "version": 1,
            "songIds": self.all_ids,
            "current": self.current,
            "positionMs": self.position_ms,
        });
        let file = tokio::task::spawn_blocking(move || {
            serde_json::to_vec(&doc)
                .map_err(CoreError::from)
                .and_then(|bytes| write_atomic(&path, &bytes))
        })
        .await;
        match file {
            Ok(Ok(())) => {}
            Ok(Err(error)) => ctx.hub.emit_error(error),
            Err(error) => ctx.hub.emit_error(CoreError::internal(error)),
        }
        // The server copy is best effort and only useful while connected.
        if let Some(session) = ctx.session()
            && !self.server_ids.is_empty()
        {
            let current_id = self
                .current
                .and_then(|c| self.all_ids.get(c))
                .map(String::as_str);
            let ids: Vec<&str> = self.server_ids.iter().map(String::as_str).collect();
            let call = session.server.rest().save_play_queue(
                &ids,
                current_id,
                Some(self.position_ms as i64),
            );
            match tokio::time::timeout(Duration::from_secs(5), call).await {
                Ok(Ok(())) => {}
                Ok(Err(error)) => tracing::debug!(%error, "savePlayQueue failed"),
                Err(_) => tracing::debug!("savePlayQueue timed out"),
            }
        }
    }
}

/// Most plays kept for a later submission; older ones are dropped first.
const MAX_PENDING_SCROBBLES: usize = 1000;

/// Keeps a finished play until [`flush_scrobbles`] gets it to the server.
fn queue_scrobble(ctx: &Ctx, play: PendingScrobble) {
    let mut pending = ctx.pending_scrobbles();
    pending.push_back(play);
    while pending.len() > MAX_PENDING_SCROBBLES {
        pending.pop_front();
    }
}

/// Submits the plays waiting for the server, oldest first, when connected.
///
/// A transport failure keeps the play and stops; the next finished play or
/// connect tries again. A play the server rejects is dropped, so one bad id
/// cannot block the rest.
pub(crate) fn flush_scrobbles(ctx: &Arc<Ctx>) {
    let Some(session) = ctx.session() else {
        return;
    };
    let task = ctx.clone();
    ctx.rt.spawn(async move {
        let Ok(_flushing) = task.scrobble_flush.try_lock() else {
            return;
        };
        let client = session.server.rest();
        loop {
            let Some(play) = task.pending_scrobbles().pop_front() else {
                break;
            };
            match client
                .scrobble(&play.song_id, Some(play.started_ms), Some(true))
                .await
            {
                Ok(()) => {}
                Err(error) if error.api_error_code().is_some() => {
                    tracing::warn!(%error, song = %play.song_id, "server rejected a scrobble");
                }
                Err(error) => {
                    tracing::warn!(%error, "scrobble submission failed; keeping it for later");
                    task.pending_scrobbles().push_front(play);
                    break;
                }
            }
        }
    });
}

/// Reads `queue.json`. The songs are looked up once the library has loaded.
pub(crate) fn load_saved_queue(ctx: &Ctx) -> Option<RestoredQueue> {
    let bytes = std::fs::read(ctx.data_dir.join(QUEUE_FILE)).ok()?;
    let doc: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    let ids: Vec<String> = doc
        .get("songIds")?
        .as_array()?
        .iter()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect();
    if ids.is_empty() {
        return None;
    }
    let current = doc
        .get("current")
        .and_then(|v| v.as_u64())
        .map(|v| v as usize)
        .filter(|c| *c < ids.len());
    let position_ms = doc.get("positionMs").and_then(|v| v.as_u64()).unwrap_or(0);
    Some(RestoredQueue {
        ids,
        current,
        position_ms,
    })
}

/// Sends a message and waits for the reply.
pub(crate) async fn call(
    tx: &mpsc::UnboundedSender<CtlMsg>,
    make: impl FnOnce(Responder) -> CtlMsg,
) -> Result<Reply> {
    let (reply, rx) = oneshot::channel();
    tx.send(make(reply))
        .map_err(|_| CoreError::Unavailable("the playback controller has stopped".into()))?;
    rx.await
        .map_err(|_| CoreError::Unavailable("the playback controller has stopped".into()))?
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::{QueueCommand, QueueSource, SongCommand};
    use crate::events::Event;
    use crate::queue::RepeatMode;
    use crate::test_support::{
        Harness, attach_rest, error_envelope, mock_rest_server, ok_envelope, wav,
    };
    use ndp_library::SongRecord;
    use wiremock::Mock;
    use wiremock::matchers::{method, path};

    fn songs(ids: &[&str]) -> QueueSource {
        QueueSource::Songs {
            ids: ids.iter().map(|s| (*s).to_owned()).collect(),
            name: Some("test".into()),
        }
    }

    fn replace(ids: &[&str], start: usize) -> QueueCommand {
        QueueCommand::Replace {
            source: songs(ids),
            start_index: start,
            play: true,
        }
    }

    fn playing(ev: &Event) -> bool {
        matches!(ev, Event::Playback(p) if p.status == PlayStatus::Playing && !p.buffering)
    }

    fn now_playing_is(id: &'static str) -> impl Fn(&Event) -> bool {
        move |ev| matches!(ev, Event::NowPlaying(n) if n.song.as_ref().is_some_and(|s| s.id == id))
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn queue_plays_through_gapless_and_stops_at_the_end() {
        let mut h = Harness::new(true);
        for id in ["a", "b", "c"] {
            h.add_song(id, "wav", 1.0);
        }
        h.run(replace(&["a", "b", "c"], 0)).await.unwrap();
        h.wait("a starts", playing).await;
        h.wait("b via transition", |e| {
            matches!(
                e,
                Event::Queue {
                    patch: QueuePatch::Current { index: Some(1) },
                    ..
                }
            )
        })
        .await;
        h.wait("c via transition", |e| {
            matches!(
                e,
                Event::Queue {
                    patch: QueuePatch::Current { index: Some(2) },
                    ..
                }
            )
        })
        .await;
        h.wait(
            "stopped at the end",
            |e| matches!(e, Event::Playback(p) if p.status == PlayStatus::Stopped),
        )
        .await;
        // Each song was opened exactly once: the hand-over used the gapless
        // path, not a reload after the track ended.
        for id in ["a", "b", "c"] {
            assert_eq!(h.provider.open_count(id), 1, "song {id}");
        }
        let queue = h.ctx.hub.queue();
        assert_eq!(queue.items.len(), 3);
        assert_eq!(queue.current, Some(2));
        assert_eq!(
            queue.source.as_ref().and_then(|s| s.name.as_deref()),
            Some("test")
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn next_previous_and_restart_semantics() {
        let mut h = Harness::new(true);
        for id in ["a", "b", "c"] {
            h.add_song(id, "wav", 30.0);
        }
        h.run(replace(&["a", "b", "c"], 0)).await.unwrap();
        h.wait("a plays", playing).await;
        h.run(PlayerCommand::Next).await.unwrap();
        h.wait("b is now playing", now_playing_is("b")).await;
        h.wait("b plays", playing).await;
        h.run(PlayerCommand::Previous).await.unwrap();
        h.wait("back to a", now_playing_is("a")).await;
        h.wait("a plays again", playing).await;
        // Seek past 3 s: Previous restarts instead of going back.
        h.run(PlayerCommand::Next).await.unwrap();
        h.wait("b again", now_playing_is("b")).await;
        h.wait("b plays", playing).await;
        h.run(PlayerCommand::Seek { position_ms: 8_000 })
            .await
            .unwrap();
        h.run(PlayerCommand::Previous).await.unwrap();
        tokio::time::sleep(Duration::from_millis(200)).await;
        let pb = h.ctx.hub.playback();
        assert_eq!(h.ctx.hub.queue().current, Some(1), "stayed on b");
        assert!(
            pb.position.position_now() < Duration::from_secs(2),
            "restarted"
        );
        // Next at the last item of a non-repeating queue stops.
        h.run(QueueCommand::JumpTo { index: 2 }).await.unwrap();
        h.wait("c plays", now_playing_is("c")).await;
        h.run(PlayerCommand::Next).await.unwrap();
        h.wait(
            "stops after the last item",
            |e| matches!(e, Event::Playback(p) if p.status == PlayStatus::Stopped),
        )
        .await;
        assert_eq!(h.ctx.hub.queue().current, Some(2));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn pause_resume_and_seek_publish_anchors() {
        let mut h = Harness::new(true);
        h.add_song("a", "wav", 30.0);
        h.run(replace(&["a"], 0)).await.unwrap();
        h.wait("plays", playing).await;
        h.drain();
        h.run(PlayerCommand::Pause).await.unwrap();
        let ev = h
            .wait(
                "paused",
                |e| matches!(e, Event::Playback(p) if p.status == PlayStatus::Paused),
            )
            .await;
        let Event::Playback(p) = ev.event else {
            unreachable!()
        };
        assert_eq!(p.position.rate, 0.0);
        h.run(PlayerCommand::Seek {
            position_ms: 12_000,
        })
        .await
        .unwrap();
        let ev = h
            .wait(
                "seek anchor",
                |e| matches!(e, Event::Playback(p) if p.position.position_ms == 12_000),
            )
            .await;
        let Event::Playback(p) = ev.event else {
            unreachable!()
        };
        assert_eq!(p.status, PlayStatus::Paused);
        h.run(PlayerCommand::Toggle).await.unwrap();
        h.wait("resumed", |e| {
            matches!(e, Event::Playback(p) if p.status == PlayStatus::Playing && p.position.rate == 1.0)
        })
        .await;
        // While playing, position events are not sent per tick.
        h.drain();
        tokio::time::sleep(Duration::from_millis(1200)).await;
        let n = h
            .drain()
            .iter()
            .filter(|e| matches!(e, Event::Playback(_)))
            .count();
        assert!(n <= 1, "playback events per tick: {n}");
        assert!(
            h.run(PlayerCommand::SetVolume { volume: 101 })
                .await
                .is_err()
        );
        h.run(PlayerCommand::SetVolume { volume: 35 })
            .await
            .unwrap();
        assert_eq!(h.ctx.hub.playback().volume, 35);
        assert_eq!(h.ctx.settings().volume, 35);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn unsupported_source_retries_once_with_server_transcode() {
        let mut h = Harness::new(true);
        h.add_song("bad", "mp3", 3.0);
        // The original is not audio; the transcode (mp3 for a lossy source) is.
        h.provider.add("bad", None, vec![0x13; 4096]);
        h.provider.add("bad", Some("mp3"), wav(8_000, 3.0));
        h.run(replace(&["bad"], 0)).await.unwrap();
        let ev = h
            .wait("playing after fallback", |e| {
                matches!(e, Event::Playback(p) if p.format.as_ref().is_some_and(|f| f.transcoded))
            })
            .await;
        let Event::Playback(p) = ev.event else {
            unreachable!()
        };
        assert_eq!(p.status, PlayStatus::Playing);
        assert_eq!(
            h.provider.open_log(),
            vec![
                ("bad".to_owned(), None),
                ("bad".to_owned(), Some("mp3".to_owned()))
            ]
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn failing_fallback_reports_an_error_and_stops() {
        let mut h = Harness::new(true);
        h.add_song("bad", "flac", 3.0);
        h.provider.add("bad", None, vec![0x13; 4096]);
        h.provider.add("bad", Some("flac"), vec![0x14; 4096]);
        h.run(replace(&["bad"], 0)).await.unwrap();
        h.wait("error event", |e| {
            matches!(e, Event::Error(CoreError::Unavailable(_)))
        })
        .await;
        h.wait(
            "stopped",
            |e| matches!(e, Event::Playback(p) if p.status == PlayStatus::Stopped),
        )
        .await;
        assert_eq!(h.provider.open_count("bad"), 2, "one retry, no loop");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn open_failure_stops_with_an_error_event() {
        let mut h = Harness::new(true);
        h.add_song("a", "wav", 3.0);
        h.provider.audio_remove("a");
        h.run(replace(&["a"], 0)).await.unwrap();
        h.wait("error", |e| {
            matches!(e, Event::Error(CoreError::NotFound(_)))
        })
        .await;
        h.wait(
            "stopped",
            |e| matches!(e, Event::Playback(p) if p.status == PlayStatus::Stopped),
        )
        .await;
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn repeat_one_plays_the_same_entry_again() {
        let mut h = Harness::new(true);
        h.add_song("a", "wav", 1.0);
        h.add_song("b", "wav", 1.0);
        h.run(replace(&["a", "b"], 0)).await.unwrap();
        h.run(PlayerCommand::SetRepeat {
            mode: RepeatMode::One,
        })
        .await
        .unwrap();
        h.wait("plays", playing).await;
        tokio::time::sleep(Duration::from_millis(2600)).await;
        assert!(
            h.provider.open_count("a") >= 2,
            "a repeated: {:?}",
            h.provider.open_log()
        );
        assert_eq!(h.provider.open_count("b"), 0);
        assert_eq!(h.ctx.hub.queue().current, Some(0));
        assert_eq!(h.ctx.hub.playback().status, PlayStatus::Playing);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn removing_the_current_item_plays_its_successor() {
        let mut h = Harness::new(true);
        for id in ["a", "b", "c"] {
            h.add_song(id, "wav", 30.0);
        }
        h.run(replace(&["a", "b", "c"], 0)).await.unwrap();
        h.wait("a plays", playing).await;
        h.run(QueueCommand::Remove { index: 0 }).await.unwrap();
        h.wait("b takes over", now_playing_is("b")).await;
        h.wait("b plays", playing).await;
        let q = h.ctx.hub.queue();
        assert_eq!(q.items.len(), 2);
        assert_eq!(q.current, Some(0));
        h.run(QueueCommand::Clear).await.unwrap();
        h.wait(
            "stopped",
            |e| matches!(e, Event::Playback(p) if p.status == PlayStatus::Stopped),
        )
        .await;
        assert!(h.ctx.hub.queue().items.is_empty());
        assert!(h.run(QueueCommand::Remove { index: 0 }).await.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn add_next_changes_what_plays_after_the_current_track() {
        let mut h = Harness::new(true);
        for id in ["a", "b", "c", "x"] {
            h.add_song(id, "wav", 1.0);
        }
        h.run(replace(&["a", "b"], 0)).await.unwrap();
        h.wait("a plays", playing).await;
        // Let the controller load b as the gapless next, then change its mind.
        tokio::time::sleep(Duration::from_millis(150)).await;
        h.run(QueueCommand::AddNext {
            source: songs(&["x"]),
        })
        .await
        .unwrap();
        h.wait("x follows a", now_playing_is("x")).await;
        h.wait("b follows x", now_playing_is("b")).await;
        let items: Vec<String> = h
            .ctx
            .hub
            .queue()
            .items
            .iter()
            .map(|i| i.song_id.clone())
            .collect();
        assert_eq!(items, ["a", "x", "b"]);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_listened_track_is_scrobbled_once_on_the_server() {
        let mut h = Harness::new(true);
        h.add_song("a", "wav", 1.0);
        let server = mock_rest_server().await;
        Mock::given(method("GET"))
            .and(path("/rest/scrobble"))
            .respond_with(ok_envelope(serde_json::json!({})))
            .mount(&server)
            .await;
        attach_rest(&h.ctx, &server.uri()).await;
        h.run(replace(&["a"], 0)).await.unwrap();
        h.wait("a plays", playing).await;
        h.wait(
            "a ends",
            |e| matches!(e, Event::Playback(p) if p.status == PlayStatus::Stopped),
        )
        .await;
        let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
        while submission_count(&server).await == 0 {
            assert!(tokio::time::Instant::now() < deadline, "no scrobble sent");
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
        assert_eq!(submission_count(&server).await, 1, "submitted exactly once");
        assert_eq!(h.ctx.library.song("a").unwrap().unwrap().play_count, 1);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_skipped_track_is_not_scrobbled() {
        let mut h = Harness::new(true);
        h.add_song("a", "wav", 30.0);
        h.add_song("b", "wav", 30.0);
        h.run(replace(&["a", "b"], 0)).await.unwrap();
        h.wait("a plays", playing).await;
        h.run(PlayerCommand::Next).await.unwrap();
        h.wait("b plays", now_playing_is("b")).await;
        assert_eq!(h.ctx.library.song("a").unwrap().unwrap().play_count, 0);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn love_and_rate_are_refused_without_a_connection() {
        let h = Harness::new(false);
        h.add_song("a", "wav", 3.0);
        let error = h
            .run(SongCommand::Love {
                song_id: "a".into(),
            })
            .await
            .unwrap_err();
        assert_eq!(error.kind(), crate::ErrorKind::NotConnected);
        let error = h
            .run(SongCommand::Rate {
                song_id: "a".into(),
                rating: 4,
            })
            .await
            .unwrap_err();
        assert_eq!(error.kind(), crate::ErrorKind::NotConnected);
        assert!(
            h.run(SongCommand::Rate {
                song_id: "a".into(),
                rating: 6
            })
            .await
            .is_err()
        );
        let row = h.ctx.library.song("a").unwrap().unwrap();
        assert!(!row.loved, "nothing written locally");
        assert_eq!(row.rating, 0);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn love_and_rate_write_through_to_the_server() {
        let h = Harness::new(false);
        h.add_song("a", "wav", 3.0);
        let server = mock_rest_server().await;
        Mock::given(method("GET"))
            .and(path("/rest/star"))
            .respond_with(ok_envelope(serde_json::json!({})))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/rest/setRating"))
            .respond_with(ok_envelope(serde_json::json!({})))
            .mount(&server)
            .await;
        attach_rest(&h.ctx, &server.uri()).await;

        h.run(SongCommand::Love {
            song_id: "a".into(),
        })
        .await
        .unwrap();
        h.run(SongCommand::Rate {
            song_id: "a".into(),
            rating: 4,
        })
        .await
        .unwrap();

        let row = h.ctx.library.song("a").unwrap().unwrap();
        assert!(row.loved);
        assert_eq!(row.rating, 4);
        assert_eq!(route_count(&server, "/rest/star").await, 1);
        assert_eq!(route_count(&server, "/rest/setRating").await, 1);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_refused_write_restores_the_value_and_timestamps() {
        let h = Harness::new(false);
        h.ctx
            .library
            .upsert_songs(&[SongRecord {
                id: "a".into(),
                library_id: 1,
                title: "Title a".into(),
                rating: 2,
                rated_at: Some("2026-01-01T00:00:00Z".into()),
                loved: true,
                loved_at: Some("2026-01-02T00:00:00Z".into()),
                ..SongRecord::default()
            }])
            .unwrap();
        let server = mock_rest_server().await;
        Mock::given(method("GET"))
            .and(path("/rest/setRating"))
            .respond_with(error_envelope(50, "not allowed"))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/rest/unstar"))
            .respond_with(error_envelope(50, "not allowed"))
            .mount(&server)
            .await;
        attach_rest(&h.ctx, &server.uri()).await;

        let error = h
            .run(SongCommand::Rate {
                song_id: "a".into(),
                rating: 5,
            })
            .await
            .unwrap_err();
        assert_eq!(error.kind(), crate::ErrorKind::Auth);
        let flags = h.ctx.library.song_flags("a").unwrap();
        assert_eq!(flags.rating, 2);
        assert_eq!(flags.rated_at.as_deref(), Some("2026-01-01T00:00:00Z"));

        let error = h
            .run(SongCommand::Unlove {
                song_id: "a".into(),
            })
            .await
            .unwrap_err();
        assert_eq!(error.kind(), crate::ErrorKind::Auth);
        let flags = h.ctx.library.song_flags("a").unwrap();
        assert!(flags.loved);
        assert_eq!(flags.loved_at.as_deref(), Some("2026-01-02T00:00:00Z"));
    }

    async fn route_count(server: &wiremock::MockServer, route: &str) -> usize {
        server
            .received_requests()
            .await
            .unwrap_or_default()
            .iter()
            .filter(|request| request.url.path() == route)
            .count()
    }

    async fn submission_count(server: &wiremock::MockServer) -> usize {
        server
            .received_requests()
            .await
            .unwrap_or_default()
            .iter()
            .filter(|request| {
                request.url.path() == "/rest/scrobble"
                    && request
                        .url
                        .query_pairs()
                        .any(|(key, value)| key == "submission" && value == "true")
            })
            .count()
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn shuffle_toggle_keeps_the_current_song_and_returns_to_natural_order() {
        let mut h = Harness::new(true);
        for id in ["a", "b", "c", "d", "e"] {
            h.add_song(id, "wav", 30.0);
        }
        h.run(replace(&["a", "b", "c", "d", "e"], 2)).await.unwrap();
        h.wait("c plays", playing).await;
        h.run(PlayerCommand::SetShuffle { enabled: true })
            .await
            .unwrap();
        assert!(h.ctx.hub.playback().shuffle);
        assert_eq!(h.ctx.hub.queue().current, Some(2));
        h.run(PlayerCommand::SetShuffle { enabled: false })
            .await
            .unwrap();
        h.run(PlayerCommand::Next).await.unwrap();
        h.wait("d follows c", now_playing_is("d")).await;
        let _ = wav(8_000, 0.0);
    }

    fn queue_ids(h: &Harness) -> Vec<String> {
        h.ctx
            .hub
            .queue()
            .items
            .iter()
            .map(|item| item.song_id.clone())
            .collect()
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn the_saved_queue_waits_for_the_first_load() {
        let mut h = Harness::with_restored(
            false,
            Some(RestoredQueue {
                ids: vec!["a".into(), "gone".into(), "b".into(), "c".into()],
                current: Some(2),
                position_ms: 5_000,
            }),
        );
        // The session library is empty at start, so nothing is restored yet.
        assert!(queue_ids(&h).is_empty());

        for id in ["a", "b", "c"] {
            h.add_song(id, "wav", 3.0);
        }
        h.ctx.player.send(CtlMsg::LibraryLoaded).unwrap();
        h.wait("restored queue", |e| {
            matches!(e, Event::Queue { patch: QueuePatch::Reset { items, .. }, .. } if items.len() == 3)
        })
        .await;

        let queue = h.ctx.hub.queue();
        assert_eq!(queue_ids(&h), vec!["a", "b", "c"]);
        assert_eq!(queue.current, Some(1), "current found by id");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_pending_saved_queue_is_not_overwritten_at_shutdown() {
        let h = Harness::with_restored(
            false,
            Some(RestoredQueue {
                ids: vec!["a".into()],
                current: Some(0),
                position_ms: 0,
            }),
        );
        let file = h.ctx.data_dir.join(QUEUE_FILE);
        std::fs::write(&file, br#"{"version":1,"songIds":["a"],"current":0}"#).unwrap();

        let (done, wait) = oneshot::channel();
        h.ctx.player.send(CtlMsg::Shutdown(done)).unwrap();
        wait.await.unwrap();

        let saved: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        assert_eq!(
            saved["songIds"],
            serde_json::json!(["a"]),
            "saved queue kept"
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_saved_queue_with_no_known_songs_is_dropped_after_a_load() {
        let mut h = Harness::with_restored(
            false,
            Some(RestoredQueue {
                ids: vec!["gone".into()],
                current: None,
                position_ms: 0,
            }),
        );
        h.ctx.player.send(CtlMsg::LibraryLoaded).unwrap();
        // A later load with the song must not bring the old queue back.
        h.add_song("gone", "wav", 3.0);
        h.ctx.player.send(CtlMsg::LibraryLoaded).unwrap();
        h.add_song("a", "wav", 3.0);
        h.run(replace(&["a"], 0)).await.unwrap();
        h.wait("a queued", |e| {
            matches!(e, Event::Queue { patch: QueuePatch::Reset { items, .. }, .. } if items.len() == 1)
        })
        .await;
        assert_eq!(queue_ids(&h), vec!["a"]);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn restoring_the_server_queue_before_the_load_keeps_the_offer() {
        let h = Harness::new(false);
        let item = QueueItem {
            uid: 0,
            song_id: "a".into(),
            title: "Title a".into(),
            artist: None,
            album: None,
            cover_id: None,
            duration_ms: Some(3_000),
        };
        h.ctx
            .player
            .send(CtlMsg::ServerQueue(Some(RestorableQueue {
                items: vec![item],
                current: Some(0),
                position_ms: 0,
                changed_by: Some("phone".into()),
            })))
            .unwrap();

        let error = h
            .run(QueueCommand::RestoreServerQueue { play: false })
            .await
            .unwrap_err();
        assert_eq!(error.kind(), crate::ErrorKind::NotFound);
        assert!(
            h.ctx.hub.queue().restorable_queue.is_some(),
            "offer kept after a failed restore"
        );

        h.add_song("a", "wav", 3.0);
        h.run(QueueCommand::RestoreServerQueue { play: false })
            .await
            .unwrap();
        assert_eq!(queue_ids(&h), vec!["a"]);
        assert!(h.ctx.hub.queue().restorable_queue.is_none());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_server_queue_equal_to_the_local_one_is_not_offered() {
        let h = Harness::new(false);
        h.add_song("a", "wav", 3.0);
        h.run(QueueCommand::Replace {
            source: songs(&["a"]),
            start_index: 0,
            play: false,
        })
        .await
        .unwrap();
        let item = h.ctx.hub.queue().items[0].clone();
        h.ctx
            .player
            .send(CtlMsg::ServerQueue(Some(RestorableQueue {
                items: vec![item],
                current: Some(0),
                position_ms: 0,
                changed_by: None,
            })))
            .unwrap();
        // A command after the message proves the controller handled it.
        h.run(PlayerCommand::Pause).await.unwrap();
        assert!(h.ctx.hub.queue().restorable_queue.is_none());
    }

    async fn wait_for_no_pending_scrobbles(ctx: &Ctx) {
        let deadline = Instant::now() + Duration::from_secs(10);
        while !ctx.pending_scrobbles().is_empty() {
            assert!(Instant::now() < deadline, "pending scrobbles not sent");
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_play_without_a_connection_is_scrobbled_after_connecting() {
        let h = Harness::new(false);
        let play = PendingScrobble {
            song_id: "a".into(),
            started_ms: 1_700_000_000_000,
        };
        queue_scrobble(&h.ctx, play.clone());
        flush_scrobbles(&h.ctx);
        assert_eq!(h.ctx.pending_scrobbles().len(), 1, "kept while offline");

        let server = mock_rest_server().await;
        Mock::given(method("GET"))
            .and(path("/rest/scrobble"))
            .respond_with(ok_envelope(serde_json::json!({})))
            .mount(&server)
            .await;
        attach_rest(&h.ctx, &server.uri()).await;
        flush_scrobbles(&h.ctx);
        wait_for_no_pending_scrobbles(&h.ctx).await;
        assert_eq!(submission_count(&server).await, 1);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_failed_scrobble_is_kept_and_a_rejected_one_dropped() {
        let h = Harness::new(false);
        let server = mock_rest_server().await;
        Mock::given(method("GET"))
            .and(path("/rest/scrobble"))
            .respond_with(wiremock::ResponseTemplate::new(503))
            .mount(&server)
            .await;
        attach_rest(&h.ctx, &server.uri()).await;
        queue_scrobble(
            &h.ctx,
            PendingScrobble {
                song_id: "a".into(),
                started_ms: 1,
            },
        );
        flush_scrobbles(&h.ctx);
        let deadline = Instant::now() + Duration::from_secs(10);
        while submission_count(&server).await == 0 {
            assert!(Instant::now() < deadline, "no attempt");
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        // The flush releases its lock after putting the play back.
        while h.ctx.scrobble_flush.try_lock().is_err() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        assert_eq!(h.ctx.pending_scrobbles().len(), 1, "kept after a 503");

        server.reset().await;
        Mock::given(method("GET"))
            .and(path("/rest/scrobble"))
            .respond_with(error_envelope(70, "song not found"))
            .mount(&server)
            .await;
        flush_scrobbles(&h.ctx);
        wait_for_no_pending_scrobbles(&h.ctx).await;
    }
}
