//! The paged session load: reads the server's catalog into the session library.
//!
//! The walk is deliberately simple, in the shape of
//! [`docs/decisions/session-library.md`](../../../docs/decisions/session-library.md):
//! folders, artists, albums per folder, one unscoped song listing, playlists
//! and one totals pass. Every request (the folder and artist listings, each
//! page and each playlist) that fails transiently is retried three times;
//! only an empty page ends a walk, and a page that repeats every id already
//! walked is an error. Rows are upserted as pages arrive and the
//! rows the server no longer has are deleted in one transaction after the
//! complete walk, so the UI never shows an empty library.
//!
//! [`session`] is the orchestration R2 wires into connect and Refresh: it owns
//! the load lock, publishes [`LibraryEvent`] progress and records the time.
//! [`playlists`] refreshes just the playlist set after a playlist command.

#![allow(dead_code)] // Some mapping helpers only run from the fixture test.

use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use ndp_library::{AlbumRecord, ArtistRecord, Library, LibraryRecord, PlaylistRecord, SongRecord};
use ndp_navidrome::NativeApi;
use ndp_navidrome::NativeClient;
use ndp_navidrome::opensubsonic::data::{
    AlbumId3, ArtistId3, Child, ItemDate, MusicFolder, PlaylistWithSongs,
};
use ndp_navidrome::opensubsonic::{
    AlbumListOptions, AlbumListType, Client, Error as RestError, Search3Options, SubsonicErrorCode,
};

use crate::ctx::Ctx;
use crate::error::{CoreError, Result};
use crate::events::LibraryEvent;
use crate::state::LoadStatus;

/// Albums and songs requested per page.
const PAGE_SIZE: u32 = 500;
/// Attempts for one page, including the first.
const ATTEMPTS: u32 = 3;
/// Delay before the second attempt; multiplied by the attempt number.
const RETRY_DELAY: Duration = Duration::from_millis(250);
/// Progress events are sent at most this often; phase changes always go out.
const PROGRESS_EVERY: Duration = Duration::from_millis(250);

/// Which part of a load is running.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LoadPhase {
    /// Music folders, written as libraries.
    Folders,
    /// Artists.
    Artists,
    /// Album pages, folder by folder.
    Albums,
    /// The unscoped song walk.
    Songs,
    /// Playlists and their entries.
    Playlists,
    /// The album totals pass.
    Totals,
}

/// Progress callback payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct LoadProgress {
    /// Current phase.
    pub phase: LoadPhase,
    /// Items done in this phase.
    pub done: u64,
    /// Items expected in this phase, when known.
    pub total: Option<u64>,
}

/// What a load did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LoadReport {
    /// Libraries written.
    pub libraries: usize,
    /// Artists written.
    pub artists: usize,
    /// Albums written.
    pub albums: usize,
    /// Songs written.
    pub songs: usize,
    /// Playlists written.
    pub playlists: usize,
    /// Wall-clock time of the load.
    pub elapsed: Duration,
}

/// One page of a bulk song listing.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct SongPage {
    /// The songs on this page.
    pub songs: Vec<SongRecord>,
    /// How many rows the whole listing holds, when the server reports it.
    pub total: Option<u64>,
}

/// Everything that can go wrong in a load.
#[derive(Debug, thiserror::Error)]
pub(crate) enum LoadError {
    /// The session database refused a write.
    #[error("library error: {0}")]
    Library(#[from] ndp_library::Error),
    /// The source could not answer. `retryable` marks transport and 5xx-like
    /// failures; authentication and other 4xx errors fail at once.
    #[error("source error: {message}")]
    Source {
        /// What the source said.
        message: String,
        /// Whether another attempt may succeed.
        retryable: bool,
    },
    /// Shutdown or sign-out asked the walk to stop.
    #[error("load cancelled")]
    Cancelled,
}

impl LoadError {
    /// Builds a source error.
    fn source(message: impl Into<String>, retryable: bool) -> Self {
        Self::Source {
            message: message.into(),
            retryable,
        }
    }

    /// Whether another attempt may succeed.
    fn retryable(&self) -> bool {
        matches!(
            self,
            Self::Source {
                retryable: true,
                ..
            }
        )
    }
}

impl From<LoadError> for CoreError {
    fn from(error: LoadError) -> Self {
        match error {
            LoadError::Library(error) => error.into(),
            LoadError::Source { message, .. } => CoreError::Network(message),
            LoadError::Cancelled => CoreError::Unavailable("load cancelled".into()),
        }
    }
}

/// A catalog the loader can page through. Async and generic: no trait objects.
///
/// The futures are `Send` so a load can run in a spawned task. `Sync` lets the
/// source (and the native client it borrows) be held across pages.
pub(crate) trait Source: Sync {
    /// The server's music folders.
    fn folders(&self) -> impl Future<Output = Result<Vec<LibraryRecord>, LoadError>> + Send;
    /// The server's artists.
    fn artists(&self) -> impl Future<Output = Result<Vec<ArtistRecord>, LoadError>> + Send;
    /// One page of albums for `folder_id`. An empty page ends the walk.
    fn albums(
        &self,
        folder_id: i64,
        offset: u32,
        limit: u32,
    ) -> impl Future<Output = Result<Vec<AlbumRecord>, LoadError>> + Send;
    /// One page of the unscoped song listing. An empty page ends the walk.
    fn songs(
        &self,
        offset: u32,
        limit: u32,
    ) -> impl Future<Output = Result<SongPage, LoadError>> + Send;
    /// Every playlist with its song ids.
    fn playlists(&self) -> impl Future<Output = Result<Vec<PlaylistRecord>, LoadError>> + Send;
}

/// A [`Source`] over the `opensubsonic` client.
pub(crate) struct RestSource<'a> {
    client: Client,
    /// The native `/api` client, when the server has one. Only the smart
    /// playlist rules come from it; the load works without it.
    native: Option<&'a NativeClient>,
}

impl<'a> RestSource<'a> {
    /// Wraps a configured client, without native rules.
    pub(crate) fn new(client: Client) -> Self {
        Self {
            client,
            native: None,
        }
    }

    /// Wraps a configured client and, when available, the native client that
    /// carries smart playlist rules.
    pub(crate) fn with_native(client: Client, native: Option<&'a NativeClient>) -> Self {
        Self { client, native }
    }
}

impl Source for RestSource<'_> {
    fn folders(&self) -> impl Future<Output = Result<Vec<LibraryRecord>, LoadError>> + Send {
        async move {
            let folders = self
                .client
                .get_music_folders()
                .await
                .map_err(source_error)?;
            Ok(folders.iter().map(library_record).collect())
        }
    }

    fn artists(&self) -> impl Future<Output = Result<Vec<ArtistRecord>, LoadError>> + Send {
        async move {
            let artists = self.client.get_artists(None).await.map_err(source_error)?;
            Ok(artists
                .index
                .iter()
                .flat_map(|index| index.artist.iter())
                .map(artist_record)
                .collect())
        }
    }

    fn albums(
        &self,
        folder_id: i64,
        offset: u32,
        limit: u32,
    ) -> impl Future<Output = Result<Vec<AlbumRecord>, LoadError>> + Send {
        async move {
            let options = AlbumListOptions::new()
                .size(limit as i32)
                .offset(offset as i32)
                .music_folder_id(folder_id.to_string());
            let page = self
                .client
                .get_album_list2(AlbumListType::AlphabeticalByName, &options)
                .await
                .map_err(source_error)?;
            Ok(page
                .iter()
                .map(|album| album_record(album, folder_id))
                .collect())
        }
    }

    fn songs(
        &self,
        offset: u32,
        limit: u32,
    ) -> impl Future<Output = Result<SongPage, LoadError>> + Send {
        async move {
            let options = Search3Options::new()
                .artist_count(0)
                .album_count(0)
                .song_count(limit as i32)
                .song_offset(offset as i32);
            let result = self
                .client
                .search3("", &options)
                .await
                .map_err(source_error)?;
            Ok(SongPage {
                songs: result.song.iter().map(song_record).collect(),
                // `search3` reports no total, so the walk trusts its own count.
                total: None,
            })
        }
    }

    fn playlists(&self) -> impl Future<Output = Result<Vec<PlaylistRecord>, LoadError>> + Send {
        async move {
            let list =
                retry(|| async { self.client.get_playlists(None).await.map_err(source_error) })
                    .await?;
            // The native API says which playlists are smart and what their rules
            // are. Without it every playlist is shown as a regular one.
            let rules: HashMap<String, serde_json::Value> = match self.native {
                Some(native) => match native.playlists().await {
                    Ok(all) => all
                        .into_iter()
                        .filter_map(|p| p.rules.map(|r| (p.id, r)))
                        .filter(|(_, rules)| !rules.is_null())
                        .collect(),
                    Err(error) => {
                        tracing::info!(%error, "smart playlist rules unavailable");
                        HashMap::new()
                    }
                },
                None => HashMap::new(),
            };
            let mut playlists = Vec::with_capacity(list.len());
            for entry in list {
                let full = retry(|| async {
                    match self.client.get_playlist(&entry.id).await {
                        Ok(full) => Ok(Some(full)),
                        // Deleted between the list and the read.
                        Err(error)
                            if error.api_error_code() == Some(SubsonicErrorCode::NotFound) =>
                        {
                            Ok(None)
                        }
                        Err(error) => Err(source_error(error)),
                    }
                })
                .await?;
                if let Some(full) = full {
                    playlists.push(playlist_record(full, rules.get(&entry.id)));
                }
            }
            Ok(playlists)
        }
    }
}

/// Loads `source` into `library`.
///
/// Rows stay in place while the walk runs. Reconciliation only happens after
/// every page arrived, so a failed or stalled load leaves the previous library
/// usable.
pub(crate) async fn run<S: Source>(
    library: &Library,
    source: &S,
    progress: impl Fn(LoadProgress) + Send + Sync,
) -> Result<LoadReport, LoadError> {
    run_cancellable(library, source, progress, None).await
}

/// Like [`run`], checking `cancel` between pages so shutdown does not wait.
pub(crate) async fn run_cancellable<S: Source>(
    library: &Library,
    source: &S,
    progress: impl Fn(LoadProgress) + Send + Sync,
    cancel: Option<&AtomicBool>,
) -> Result<LoadReport, LoadError> {
    let started = Instant::now();
    check_cancel(cancel)?;
    begin_load(library)?;

    check_cancel(cancel)?;
    let libraries = retry(|| source.folders()).await?;
    library.upsert_libraries(&libraries)?;
    progress(LoadProgress {
        phase: LoadPhase::Folders,
        done: libraries.len() as u64,
        total: Some(libraries.len() as u64),
    });

    check_cancel(cancel)?;
    let artists = retry(|| source.artists()).await?;
    library.upsert_artists(&artists)?;
    mark_seen(
        library,
        "load_seen_artists",
        artists.iter().map(|artist| artist.id.as_str()),
    )?;
    progress(LoadProgress {
        phase: LoadPhase::Artists,
        done: artists.len() as u64,
        total: Some(artists.len() as u64),
    });

    // Albums per folder, so every row carries the library it belongs to. The
    // map is what gives each song its library later; `search3` has no library
    // id of its own.
    let mut album_library: HashMap<String, i64> = HashMap::new();
    let mut albums_done = 0u64;
    for folder in &libraries {
        // Like the song walk below: an all-seen page means the server is
        // ignoring `offset`, which would otherwise loop forever.
        let mut walked_albums: HashSet<String> = HashSet::new();
        let mut offset = 0u32;
        loop {
            check_cancel(cancel)?;
            let mut page = retry(|| source.albums(folder.id, offset, PAGE_SIZE)).await?;
            if page.is_empty() {
                break;
            }
            if page.iter().all(|album| walked_albums.contains(&album.id)) {
                return Err(LoadError::source(
                    format!(
                        "album page for folder {} at offset {offset} repeated every id; \
                         the server may ignore offset",
                        folder.id
                    ),
                    false,
                ));
            }
            walked_albums.extend(page.iter().map(|album| album.id.clone()));
            offset = offset.saturating_add(page.len() as u32);
            for album in &mut page {
                album.library_id = folder.id;
            }
            mark_seen(
                library,
                "load_seen_albums",
                page.iter().map(|album| album.id.as_str()),
            )?;
            for album in &page {
                album_library.insert(album.id.clone(), folder.id);
            }
            library.upsert_albums(&page)?;
            albums_done += page.len() as u64;
            progress(LoadProgress {
                phase: LoadPhase::Albums,
                done: albums_done,
                total: None,
            });
        }
    }

    // One unscoped song walk. Only an empty page ends it; an all-seen page
    // means the server is ignoring `offset`, which is an error, not an end.
    let mut walked_songs: HashSet<String> = HashSet::new();
    let mut songs_done = 0u64;
    let mut offset = 0u32;
    loop {
        check_cancel(cancel)?;
        let page = retry(|| source.songs(offset, PAGE_SIZE)).await?;
        if page.songs.is_empty() {
            break;
        }
        let page_len = page.songs.len() as u32;
        if page
            .songs
            .iter()
            .all(|song| walked_songs.contains(&song.id))
        {
            return Err(LoadError::source(
                format!(
                    "song page at offset {offset} repeated every id; the server may ignore offset"
                ),
                false,
            ));
        }

        let mut songs = Vec::with_capacity(page.songs.len());
        let mut loaded_ids = Vec::with_capacity(page.songs.len());
        for song in page.songs {
            walked_songs.insert(song.id.clone());
            let Some(album_id) = song.album_id.as_deref() else {
                tracing::debug!(song = %song.id, "skipping a song without an album id");
                continue;
            };
            let Some(&library_id) = album_library.get(album_id) else {
                tracing::debug!(
                    song = %song.id,
                    album = album_id,
                    "skipping a song whose album is not in the album pages"
                );
                continue;
            };
            let mut record = song;
            record.library_id = library_id;
            loaded_ids.push(record.id.clone());
            songs.push(record);
        }
        if !songs.is_empty() {
            library.upsert_songs(&songs)?;
            mark_seen(
                library,
                "load_seen_songs",
                loaded_ids.iter().map(String::as_str),
            )?;
        }
        offset = offset.saturating_add(page_len);
        songs_done += songs.len() as u64;
        progress(LoadProgress {
            phase: LoadPhase::Songs,
            done: songs_done,
            total: page.total,
        });
    }

    check_cancel(cancel)?;
    let playlists = source.playlists().await?;
    library.replace_playlists(&playlists)?;
    progress(LoadProgress {
        phase: LoadPhase::Playlists,
        done: playlists.len() as u64,
        total: Some(playlists.len() as u64),
    });

    // Reconciliation comes before the totals pass so the counts describe the
    // rows that are actually left. It only runs after every page arrived.
    check_cancel(cancel)?;
    let folder_ids: Vec<i64> = libraries.iter().map(|folder| folder.id).collect();
    reconcile(library, &folder_ids)?;

    let album_ids: Vec<String> = album_library.keys().cloned().collect();
    library.refresh_album_totals(&album_ids)?;
    progress(LoadProgress {
        phase: LoadPhase::Totals,
        done: album_ids.len() as u64,
        total: Some(album_ids.len() as u64),
    });

    Ok(LoadReport {
        libraries: libraries.len(),
        artists: artists.len(),
        albums: albums_done as usize,
        songs: songs_done as usize,
        playlists: playlists.len(),
        elapsed: started.elapsed(),
    })
}

fn check_cancel(cancel: Option<&AtomicBool>) -> Result<(), LoadError> {
    match cancel {
        Some(flag) if flag.load(Ordering::Acquire) => Err(LoadError::Cancelled),
        _ => Ok(()),
    }
}

// ---- orchestration -------------------------------------------------------

/// Runs one session load for the connected server and publishes its progress.
///
/// Returns at once when a load is already running or one was cancelled. On
/// success it records the load time and announces the finished library; on
/// failure the previous rows stay and the error goes into the
/// [`LoadStatus`](crate::state::LoadStatus) slice.
pub(crate) async fn session(ctx: &Arc<Ctx>) -> Result<()> {
    let session = ctx.require_session()?;
    if ctx.load_cancel.load(Ordering::Acquire) {
        return Ok(());
    }
    let source = RestSource::with_native(session.server.rest().clone(), session.server.native());
    run_with_source(ctx, &source).await
}

/// Like [`session`], with an injected source (the loader tests use this).
pub(crate) async fn run_with_source<S: Source>(ctx: &Arc<Ctx>, source: &S) -> Result<()> {
    let Ok(_guard) = ctx.load_lock.try_lock() else {
        return Ok(());
    };
    if ctx.load_cancel.load(Ordering::Acquire) || ctx.shutting_down.load(Ordering::Acquire) {
        return Ok(());
    }
    ctx.hub.emit_library(LibraryEvent::LoadStarted);
    ctx.hub.update_library(|s| {
        s.error = None;
        s.load = LoadStatus::Loading {
            phase: "libraries".into(),
            done: 0,
            total: None,
        };
    });

    let throttle = Mutex::new((
        Instant::now()
            .checked_sub(PROGRESS_EVERY)
            .unwrap_or_else(Instant::now),
        None::<LoadPhase>,
    ));
    let progress = |p: LoadProgress| {
        let name = phase_name(p.phase);
        ctx.hub.update_library(|s| {
            s.load = LoadStatus::Loading {
                phase: name.into(),
                done: p.done,
                total: p.total,
            };
        });
        let mut throttle = throttle.lock().unwrap_or_else(PoisonError::into_inner);
        let phase_changed = throttle.1 != Some(p.phase);
        if !phase_changed && throttle.0.elapsed() < PROGRESS_EVERY {
            return;
        }
        throttle.0 = Instant::now();
        throttle.1 = Some(p.phase);
        drop(throttle);
        ctx.hub.emit_library(LibraryEvent::LoadProgress {
            phase: name.into(),
            done: p.done,
            total: p.total,
        });
    };

    let result = run_cancellable(&ctx.library, source, progress, Some(&ctx.load_cancel)).await;
    match result {
        Ok(report) => {
            if let Ok(now) = ctx.library.now() {
                ctx.set_loaded_at(Some(now));
            }
            ctx.refresh_library_state();
            ctx.hub.update_library(|s| {
                s.load = LoadStatus::Idle;
                s.error = None;
            });
            ctx.hub.emit_library(LibraryEvent::LoadFinished {
                ok: true,
                songs: report.songs as u64,
                albums: report.albums as u64,
                error: None,
            });
            ctx.hub.emit_library(LibraryEvent::PlaylistsChanged);
            // The queue saved by the last run waits for these rows.
            let _ = ctx.player.send(crate::controller::CtlMsg::LibraryLoaded);
            Ok(())
        }
        Err(LoadError::Cancelled) => {
            ctx.hub.update_library(|s| s.load = LoadStatus::Idle);
            Ok(())
        }
        Err(error) => {
            let message = error.to_string();
            ctx.refresh_library_state();
            ctx.hub.update_library(|s| {
                s.load = LoadStatus::Idle;
                s.error = Some(message.clone());
            });
            ctx.hub.emit_library(LibraryEvent::LoadFinished {
                ok: false,
                songs: 0,
                albums: 0,
                error: Some(message),
            });
            Err(error.into())
        }
    }
}

/// Refreshes just the playlist set, with smart rules, after a playlist write.
pub(crate) async fn playlists(ctx: &Arc<Ctx>) -> Result<()> {
    let session = ctx.require_session()?;
    let source = RestSource::with_native(session.server.rest().clone(), session.server.native());
    let playlists = source.playlists().await?;
    ctx.library.replace_playlists(&playlists)?;
    ctx.refresh_library_state();
    ctx.hub.emit_library(LibraryEvent::PlaylistsChanged);
    Ok(())
}

fn phase_name(phase: LoadPhase) -> &'static str {
    match phase {
        LoadPhase::Folders => "libraries",
        LoadPhase::Artists => "artists",
        LoadPhase::Albums => "albums",
        LoadPhase::Songs => "songs",
        LoadPhase::Playlists => "playlists",
        LoadPhase::Totals => "totals",
    }
}

/// Attempts one page up to [`ATTEMPTS`] times for retryable errors only.
async fn retry<T, F, Fut>(mut page: F) -> Result<T, LoadError>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<T, LoadError>>,
{
    let mut attempt = 1u32;
    loop {
        match page().await {
            Ok(value) => return Ok(value),
            Err(error) if attempt >= ATTEMPTS || !error.retryable() => return Err(error),
            Err(error) => {
                tracing::warn!(attempt, error = %error, "load page failed; retrying");
                tokio::time::sleep(RETRY_DELAY * attempt).await;
                attempt += 1;
            }
        }
    }
}

// ---- seen-id bookkeeping and reconciliation ------------------------------

/// Creates (or empties) the temporary tables that track what this walk saw.
fn begin_load(library: &Library) -> Result<(), LoadError> {
    library.transaction(|tx| {
        tx.execute_batch(
            "CREATE TEMP TABLE IF NOT EXISTS load_seen_songs (id TEXT PRIMARY KEY) WITHOUT ROWID;
             DELETE FROM temp.load_seen_songs;
             CREATE TEMP TABLE IF NOT EXISTS load_seen_albums (id TEXT PRIMARY KEY) WITHOUT ROWID;
             DELETE FROM temp.load_seen_albums;
             CREATE TEMP TABLE IF NOT EXISTS load_seen_artists (id TEXT PRIMARY KEY) WITHOUT ROWID;
             DELETE FROM temp.load_seen_artists;",
        )?;
        Ok(())
    })?;
    Ok(())
}

/// Records ids the completed walk saw, one temporary table per entity.
fn mark_seen<'a>(
    library: &Library,
    table: &str,
    ids: impl IntoIterator<Item = &'a str>,
) -> Result<(), LoadError> {
    library.transaction(|tx| {
        let sql = format!("INSERT OR IGNORE INTO temp.{table} (id) VALUES (?1)");
        let mut insert = tx.prepare_cached(&sql)?;
        for id in ids {
            insert.execute([id])?;
        }
        Ok(())
    })?;
    Ok(())
}

/// Deletes what a complete walk did not see.
///
/// Songs go first (with their tags), then albums and artists are only dropped
/// when no visible song or album still points at them, and libraries when
/// the server no longer lists them as a folder and no row points at them.
/// Playlists are not touched: `replace_playlists` already wrote the full set.
fn reconcile(library: &Library, folder_ids: &[i64]) -> Result<(), LoadError> {
    library.transaction(|tx| {
        tx.execute(
            "DELETE FROM song_tags
              WHERE song_id NOT IN (SELECT id FROM temp.load_seen_songs)",
            [],
        )?;
        tx.execute(
            "DELETE FROM songs WHERE id NOT IN (SELECT id FROM temp.load_seen_songs)",
            [],
        )?;
        tx.execute(
            "DELETE FROM albums
              WHERE id NOT IN (SELECT id FROM temp.load_seen_albums)
                AND NOT EXISTS (SELECT 1 FROM songs
                                 WHERE songs.album_id = albums.id AND songs.missing = 0)",
            [],
        )?;
        tx.execute(
            "DELETE FROM artists
              WHERE id NOT IN (SELECT id FROM temp.load_seen_artists)
                AND NOT EXISTS (SELECT 1 FROM albums WHERE albums.artist_id = artists.id)
                AND NOT EXISTS (SELECT 1 FROM songs
                                 WHERE songs.artist_id = artists.id AND songs.missing = 0)",
            [],
        )?;
        tx.execute_batch(
            "CREATE TEMP TABLE IF NOT EXISTS load_seen_libraries (id INTEGER PRIMARY KEY);
             DELETE FROM temp.load_seen_libraries;",
        )?;
        {
            let mut insert = tx.prepare_cached(
                "INSERT OR IGNORE INTO temp.load_seen_libraries (id) VALUES (?1)",
            )?;
            for id in folder_ids {
                insert.execute([id])?;
            }
        }
        tx.execute(
            "DELETE FROM libraries
              WHERE id NOT IN (SELECT id FROM temp.load_seen_libraries)
                AND NOT EXISTS (SELECT 1 FROM albums WHERE albums.library_id = libraries.id)
                AND NOT EXISTS (SELECT 1 FROM songs WHERE songs.library_id = libraries.id)",
            [],
        )?;
        Ok(())
    })?;
    Ok(())
}

// ---- opensubsonic -> ndp_library mapping ---------------------------------

fn source_error(error: RestError) -> LoadError {
    LoadError::source(error.to_string(), is_transient(&error))
}

/// Transport failures, timeouts, 5xx and throttling are worth a retry; an API
/// error or a 4xx is not.
fn is_transient(error: &RestError) -> bool {
    match error {
        RestError::Http(error) => error.status().is_none_or(|status| {
            let code = status.as_u16();
            code >= 500 || code == 408 || code == 429
        }),
        _ => false,
    }
}

fn library_record(folder: &MusicFolder) -> LibraryRecord {
    LibraryRecord {
        id: folder.id,
        name: folder
            .name
            .clone()
            .unwrap_or_else(|| format!("Library {}", folder.id)),
        path: None,
    }
}

fn artist_record(artist: &ArtistId3) -> ArtistRecord {
    ArtistRecord {
        id: artist.id.clone(),
        name: artist.name.clone(),
        sort_name: artist.sort_name.clone(),
        cover_art: artist.cover_art.clone(),
        // The ID3 artist listing carries no user rating.
        rating: 0,
        loved: artist.starred.is_some(),
        mbz_artist_id: artist.music_brainz_id.clone(),
    }
}

fn album_record(album: &AlbumId3, library_id: i64) -> AlbumRecord {
    let genre = album.genre.clone().or_else(|| {
        album
            .genres
            .as_ref()
            .and_then(|genres| genres.first())
            .map(|genre| genre.name.clone())
    });
    AlbumRecord {
        id: album.id.clone(),
        library_id,
        name: album.name.clone(),
        sort_name: album.sort_name.clone(),
        artist: album
            .display_artist
            .clone()
            .or_else(|| album.artist.clone()),
        artist_id: album.artist_id.clone(),
        year: album.year.map(i64::from),
        date: album.release_date.as_ref().and_then(item_date),
        genre,
        compilation: album.is_compilation.unwrap_or(false),
        song_count: album.song_count.unwrap_or(0),
        duration: album.duration.map_or(0.0, |seconds| seconds as f64),
        // The album list does not carry a size; `refresh_album_totals` fills it
        // from the songs.
        size: 0,
        cover_art: album.cover_art.clone(),
        created_at: album.created.clone(),
        // Subsonic albums carry no `updatedAt`.
        updated_at: None,
        play_count: album.play_count.unwrap_or(0),
        last_played: album.played.clone(),
        rating: album.user_rating.map_or(0, i64::from),
        loved: album.starred.is_some(),
        mbz_album_id: album.music_brainz_id.clone(),
    }
}

fn song_record(song: &Child) -> SongRecord {
    let album_artist = song.display_album_artist.clone().or_else(|| {
        song.album_artists
            .as_ref()
            .and_then(|artists| artists.first())
            .map(|artist| artist.name.clone())
    });
    let genre = song.genre.clone().or_else(|| {
        song.genres
            .as_ref()
            .and_then(|genres| genres.first())
            .map(|genre| genre.name.clone())
    });
    let replay_gain = song.replay_gain.as_ref();
    SongRecord {
        id: song.id.clone(),
        // Filled by the loader from the album -> library map.
        library_id: 0,
        title: song.title.clone(),
        album: song.album.clone(),
        album_id: song.album_id.clone(),
        artist: song.display_artist.clone().or_else(|| song.artist.clone()),
        artist_id: song.artist_id.clone(),
        album_artist,
        genre,
        track_number: song.track.map(i64::from),
        disc_number: song.disc_number.map(i64::from),
        year: song.year.map(i64::from),
        size: song.size,
        created_at: song.created.clone(),
        // Neither `updatedAt` nor a per-song date is in the Subsonic model.
        updated_at: None,
        comment: song.comment.clone(),
        sort_title: song.sort_name.clone(),
        path: song.path.clone(),
        suffix: song.suffix.clone(),
        duration: song.duration.map(|seconds| seconds as f64),
        bitrate: song.bit_rate.map(i64::from),
        bit_depth: song.bit_depth.map(i64::from),
        sample_rate: song.sampling_rate.map(i64::from),
        bpm: song.bpm.map(i64::from),
        channels: song.channel_count.map(i64::from),
        has_cover_art: song.cover_art.is_some(),
        cover_art: song.cover_art.clone(),
        play_count: song.play_count.unwrap_or(0),
        last_played: song.played.clone(),
        rating: song.user_rating.map_or(0, i64::from),
        loved: song.starred.is_some(),
        mbz_recording_id: song.music_brainz_id.clone(),
        rg_track_gain: replay_gain.and_then(|gain| gain.track_gain),
        rg_track_peak: replay_gain.and_then(|gain| gain.track_peak),
        rg_album_gain: replay_gain.and_then(|gain| gain.album_gain),
        rg_album_peak: replay_gain.and_then(|gain| gain.album_peak),
        tags: song_tags(song),
        ..SongRecord::default()
    }
}

fn playlist_record(
    playlist: PlaylistWithSongs,
    rules: Option<&serde_json::Value>,
) -> PlaylistRecord {
    PlaylistRecord {
        id: playlist.id,
        name: playlist.name,
        public: playlist.public.unwrap_or(false),
        owner: playlist.owner,
        comment: playlist.comment,
        created_at: playlist.created,
        updated_at: playlist.changed,
        song_ids: playlist.entry.into_iter().map(|song| song.id).collect(),
        smart: rules.is_some(),
        rules: rules.map(|rules| rules.to_string()),
    }
}

/// `genres`, `moods` and `displayComposer` as `song_tags` rows. Empty values
/// are dropped.
fn song_tags(song: &Child) -> Vec<(String, String)> {
    let mut tags = Vec::new();
    if let Some(genres) = &song.genres {
        for genre in genres {
            push_tag(&mut tags, "genre", &genre.name);
        }
    }
    // OpenSubsonic servers normally send `genres`, but a plain one may only
    // send the primary `genre`. Smart rules read the tag table, so keep it.
    if !tags.iter().any(|(name, _)| name == "genre")
        && let Some(genre) = &song.genre
    {
        push_tag(&mut tags, "genre", genre);
    }
    if let Some(moods) = &song.moods {
        for mood in moods {
            push_tag(&mut tags, "mood", mood);
        }
    }
    if let Some(composer) = &song.display_composer {
        push_tag(&mut tags, "composer", composer);
    }
    tags
}

fn push_tag(tags: &mut Vec<(String, String)>, name: &str, value: &str) {
    if !value.trim().is_empty() {
        tags.push((name.to_owned(), value.to_owned()));
    }
}

fn item_date(date: &ItemDate) -> Option<String> {
    let year = date.year?;
    Some(match (date.month, date.day) {
        (Some(month), Some(day)) => format!("{year:04}-{month:02}-{day:02}"),
        (Some(month), None) => format!("{year:04}-{month:02}"),
        _ => format!("{year:04}"),
    })
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, VecDeque};
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use ndp_library::{AlbumRow, AlbumSort, ItemFilter, LibraryFilter, SongRow, SongSort};
    use ndp_navidrome::opensubsonic::Auth;

    use crate::events::Event;
    use crate::test_support::Harness;

    use super::*;

    // ---- a scriptable source ---------------------------------------------

    #[derive(Default)]
    struct FakeSource {
        folders: Vec<LibraryRecord>,
        artists: Vec<ArtistRecord>,
        albums: BTreeMap<i64, Vec<AlbumRecord>>,
        /// Albums returned per page, smaller than [`PAGE_SIZE`] on purpose.
        album_page: usize,
        songs: Mutex<Vec<SongRecord>>,
        /// Songs returned per page when `song_page_sizes` is empty.
        song_page: usize,
        /// Per-call page sizes, consumed in order.
        song_page_sizes: Mutex<VecDeque<usize>>,
        /// Return the whole song list on every page, to simulate a server
        /// that ignores `offset`.
        repeat_songs: Mutex<bool>,
        /// Per-call failures, consumed in order.
        song_failures: Mutex<VecDeque<(String, bool)>>,
        playlists: Vec<PlaylistRecord>,
        /// Return the first album page on every call, to simulate a server
        /// that ignores `offset`.
        repeat_albums: Mutex<bool>,
        /// Per-call folder failures, consumed in order.
        folder_failures: Mutex<VecDeque<(String, bool)>>,
        folder_calls: AtomicUsize,
        album_calls: AtomicUsize,
        song_calls: AtomicUsize,
    }

    impl FakeSource {
        fn new() -> Self {
            Self {
                album_page: 1,
                song_page: 2,
                ..Self::default()
            }
        }

        fn set_songs(&self, songs: Vec<SongRecord>) {
            *self.songs.lock().unwrap() = songs;
        }

        fn album_calls(&self) -> usize {
            self.album_calls.load(Ordering::SeqCst)
        }

        fn song_calls(&self) -> usize {
            self.song_calls.load(Ordering::SeqCst)
        }
    }

    impl Source for FakeSource {
        fn folders(&self) -> impl Future<Output = Result<Vec<LibraryRecord>, LoadError>> + Send {
            async move {
                self.folder_calls.fetch_add(1, Ordering::SeqCst);
                if let Some((message, retryable)) = self.folder_failures.lock().unwrap().pop_front()
                {
                    return Err(LoadError::Source { message, retryable });
                }
                Ok(self.folders.clone())
            }
        }

        fn artists(&self) -> impl Future<Output = Result<Vec<ArtistRecord>, LoadError>> + Send {
            async move { Ok(self.artists.clone()) }
        }

        fn albums(
            &self,
            folder_id: i64,
            offset: u32,
            _limit: u32,
        ) -> impl Future<Output = Result<Vec<AlbumRecord>, LoadError>> + Send {
            async move {
                self.album_calls.fetch_add(1, Ordering::SeqCst);
                let albums = self
                    .albums
                    .get(&folder_id)
                    .map(Vec::as_slice)
                    .unwrap_or_default();
                let start = if *self.repeat_albums.lock().unwrap() {
                    0
                } else {
                    offset as usize
                };
                if start >= albums.len() {
                    return Ok(Vec::new());
                }
                let end = (start + self.album_page).min(albums.len());
                Ok(albums[start..end].to_vec())
            }
        }

        fn songs(
            &self,
            offset: u32,
            _limit: u32,
        ) -> impl Future<Output = Result<SongPage, LoadError>> + Send {
            async move {
                self.song_calls.fetch_add(1, Ordering::SeqCst);
                if let Some((message, retryable)) = self.song_failures.lock().unwrap().pop_front() {
                    return Err(LoadError::Source { message, retryable });
                }
                let songs = self.songs.lock().unwrap();
                if *self.repeat_songs.lock().unwrap() {
                    return Ok(SongPage {
                        songs: songs.clone(),
                        total: Some(songs.len() as u64),
                    });
                }
                let start = offset as usize;
                if start >= songs.len() {
                    return Ok(SongPage {
                        songs: Vec::new(),
                        total: Some(songs.len() as u64),
                    });
                }
                let size = self
                    .song_page_sizes
                    .lock()
                    .unwrap()
                    .pop_front()
                    .unwrap_or(self.song_page);
                let end = (start + size).min(songs.len());
                Ok(SongPage {
                    songs: songs[start..end].to_vec(),
                    total: Some(songs.len() as u64),
                })
            }
        }

        fn playlists(&self) -> impl Future<Output = Result<Vec<PlaylistRecord>, LoadError>> + Send {
            async move { Ok(self.playlists.clone()) }
        }
    }

    // ---- fixtures ---------------------------------------------------------

    fn library(id: i64, name: &str) -> LibraryRecord {
        LibraryRecord {
            id,
            name: name.into(),
            path: None,
        }
    }

    fn artist(id: &str, name: &str) -> ArtistRecord {
        ArtistRecord {
            id: id.into(),
            name: name.into(),
            ..ArtistRecord::default()
        }
    }

    fn album(id: &str, artist_id: &str, name: &str) -> AlbumRecord {
        AlbumRecord {
            id: id.into(),
            name: name.into(),
            artist_id: Some(artist_id.into()),
            artist: Some(format!("Artist {artist_id}")),
            ..AlbumRecord::default()
        }
    }

    fn song(id: &str, album_id: &str, title: &str) -> SongRecord {
        SongRecord {
            id: id.into(),
            title: title.into(),
            album_id: Some(album_id.into()),
            album: Some("Album".into()),
            ..SongRecord::default()
        }
    }

    /// Two folders, three albums and five songs. Pages are smaller than
    /// [`PAGE_SIZE`], so a short page must not end either walk.
    fn sample_source() -> FakeSource {
        let mut source = FakeSource::new();
        source.folders = vec![library(1, "One"), library(2, "Two")];
        source.artists = vec![artist("ar1", "Artist One"), artist("ar2", "Artist Two")];
        source.albums.insert(
            1,
            vec![album("a1", "ar1", "First"), album("a2", "ar1", "Second")],
        );
        source.albums.insert(2, vec![album("a3", "ar2", "Third")]);

        let mut one = song("s1", "a1", "One");
        one.duration = Some(12.5);
        one.tags = vec![
            ("genre".into(), "Rock".into()),
            ("mood".into(), "Calm".into()),
            ("composer".into(), "Bach".into()),
        ];
        let mut two = song("s2", "a1", "Two");
        two.duration = Some(7.5);
        let mut three = song("s3", "a2", "Three");
        three.duration = Some(10.0);
        let mut four = song("s4", "a3", "Four");
        four.duration = Some(20.0);
        let mut five = song("s5", "a3", "Five");
        five.duration = Some(5.0);
        source.set_songs(vec![one, two, three, four, five]);

        source.playlists = vec![PlaylistRecord {
            id: "p1".into(),
            name: "Mix".into(),
            song_ids: vec!["s1".into(), "s2".into()],
            ..PlaylistRecord::default()
        }];
        source
    }

    fn seed_old(library: &Library) {
        library
            .upsert_albums(&[album("old-album", "old-artist", "Old Album")])
            .unwrap();
        library
            .upsert_artists(&[artist("old-artist", "Old Artist")])
            .unwrap();
        library
            .upsert_songs(&[song("old", "old-album", "Old Song")])
            .unwrap();
    }

    fn album_rows(library: &Library) -> Vec<AlbumRow> {
        library
            .albums(
                &LibraryFilter::all(),
                &ItemFilter::default(),
                AlbumSort::default(),
                0,
                1000,
            )
            .unwrap()
    }

    fn song_rows(library: &Library) -> Vec<SongRow> {
        library
            .songs(
                &LibraryFilter::all(),
                &ItemFilter::default(),
                SongSort::default(),
                0,
                1000,
            )
            .unwrap()
    }

    #[test]
    fn a_plain_genre_still_becomes_a_tag() {
        let child: Child = serde_json::from_value(serde_json::json!({
            "id": "s", "title": "T", "isDir": false, "genre": "Jazz"
        }))
        .unwrap();
        assert_eq!(
            song_tags(&child),
            vec![("genre".to_owned(), "Jazz".to_owned())]
        );
    }

    // ---- load shape -------------------------------------------------------

    #[tokio::test]
    async fn fake_load_writes_folders_albums_songs_tags_and_totals() {
        let library = Library::session().unwrap();
        let source = sample_source();
        let seen = Mutex::new(Vec::new());

        let report = run(&library, &source, |progress| {
            seen.lock().unwrap().push(progress);
        })
        .await
        .expect("load");

        assert_eq!(report.libraries, 2);
        assert_eq!(report.artists, 2);
        assert_eq!(report.albums, 3);
        assert_eq!(report.songs, 5);
        assert_eq!(report.playlists, 1);

        let libraries = library.libraries().unwrap();
        assert_eq!(
            libraries.iter().map(|entry| entry.id).collect::<Vec<_>>(),
            vec![1, 2]
        );

        let counts = library.counts(&LibraryFilter::all()).unwrap();
        assert_eq!(counts.songs, 5);
        assert_eq!(counts.albums, 3);
        assert_eq!(counts.artists, 2);
        assert_eq!(counts.playlists, 1);

        let albums = album_rows(&library);
        assert_eq!(albums.len(), 3);
        let albums: HashMap<&str, &AlbumRow> =
            albums.iter().map(|row| (row.id.as_str(), row)).collect();
        assert_eq!(albums["a1"].library_id, 1);
        assert_eq!(albums["a2"].library_id, 1);
        assert_eq!(albums["a3"].library_id, 2);
        assert_eq!(albums["a1"].song_count, 2);
        assert!((albums["a1"].duration - 20.0).abs() < f64::EPSILON);
        assert_eq!(albums["a2"].song_count, 1);
        assert!((albums["a2"].duration - 10.0).abs() < f64::EPSILON);
        assert_eq!(albums["a3"].song_count, 2);
        assert!((albums["a3"].duration - 25.0).abs() < f64::EPSILON);

        // Each page held one album, so five pages (two folders plus the empty
        // page each) prove the short pages were followed to the end.
        assert_eq!(source.album_calls(), 5);

        let songs = song_rows(&library);
        assert_eq!(songs.len(), 5);
        let songs: HashMap<&str, &SongRow> =
            songs.iter().map(|row| (row.id.as_str(), row)).collect();
        for (id, expected_library) in [("s1", 1), ("s2", 1), ("s3", 1), ("s4", 2), ("s5", 2)] {
            assert_eq!(
                songs[id].library_id, expected_library,
                "song {id} has the library of its album"
            );
        }
        assert_eq!(
            library.song_tags("s1").unwrap(),
            vec![
                ("composer".to_owned(), "Bach".to_owned()),
                ("genre".to_owned(), "Rock".to_owned()),
                ("mood".to_owned(), "Calm".to_owned()),
            ]
        );

        let progress: Vec<LoadProgress> = seen.into_inner().unwrap();
        let phases: Vec<LoadPhase> = progress.iter().map(|entry| entry.phase).collect();
        for phase in [
            LoadPhase::Folders,
            LoadPhase::Artists,
            LoadPhase::Albums,
            LoadPhase::Songs,
            LoadPhase::Playlists,
            LoadPhase::Totals,
        ] {
            assert!(phases.contains(&phase), "missing {phase:?} in {phases:?}");
        }
        assert_eq!(phases.last(), Some(&LoadPhase::Totals));
        let last_songs = progress
            .iter()
            .rev()
            .find(|entry| entry.phase == LoadPhase::Songs)
            .expect("a song page");
        assert_eq!(last_songs.done, 5);
        assert_eq!(last_songs.total, Some(5));
    }

    #[tokio::test]
    async fn a_short_page_does_not_end_the_song_walk() {
        let library = Library::session().unwrap();
        let source = sample_source();
        // First page one song (short), then two songs (non-empty) and on.
        *source.song_page_sizes.lock().unwrap() = VecDeque::from([1, 2]);

        let report = run(&library, &source, |_| {}).await.expect("load");

        assert_eq!(report.songs, 5);
        assert_eq!(song_rows(&library).len(), 5);
        assert!(source.song_calls() >= 4, "{}", source.song_calls());
    }

    #[tokio::test]
    async fn a_stalled_page_errors_and_deletes_nothing() {
        let library = Library::session().unwrap();
        seed_old(&library);
        let source = sample_source();
        *source.repeat_songs.lock().unwrap() = true;

        let error = run(&library, &source, |_| {}).await.expect_err("stall");

        assert!(
            matches!(
                error,
                LoadError::Source {
                    retryable: false,
                    ..
                }
            ),
            "{error:?}"
        );
        assert!(library.song("old").unwrap().is_some(), "old song kept");
        assert!(
            album_rows(&library)
                .iter()
                .any(|album| album.id == "old-album"),
            "old album kept"
        );
        // The pages that arrived before the repeat are still there.
        assert!(library.song("s1").unwrap().is_some());
    }

    #[tokio::test]
    async fn a_repeated_album_page_errors_instead_of_looping() {
        let library = Library::session().unwrap();
        seed_old(&library);
        let source = sample_source();
        *source.repeat_albums.lock().unwrap() = true;

        let error = run(&library, &source, |_| {}).await.expect_err("stall");

        assert!(
            matches!(
                error,
                LoadError::Source {
                    retryable: false,
                    ..
                }
            ),
            "{error:?}"
        );
        // Folder 1 has two one-album pages: the first, then the repeat.
        assert_eq!(source.album_calls(), 2);
        assert!(library.song("old").unwrap().is_some(), "old song kept");
    }

    #[tokio::test]
    async fn a_retryable_folder_listing_is_retried_then_loaded() {
        let library = Library::session().unwrap();
        let source = sample_source();
        source
            .folder_failures
            .lock()
            .unwrap()
            .push_back(("502 bad gateway".into(), true));

        let report = run(&library, &source, |_| {}).await.expect("load");

        assert_eq!(report.libraries, 2);
        assert_eq!(source.folder_calls.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn a_folder_removed_on_the_server_is_deleted_after_a_complete_load() {
        let library = Library::session().unwrap();
        let mut source = sample_source();
        run(&library, &source, |_| {}).await.expect("first load");
        assert_eq!(library.libraries().unwrap().len(), 2);

        source.folders.retain(|folder| folder.id != 2);
        source.albums.remove(&2);
        let remaining: Vec<SongRecord> = source
            .songs
            .lock()
            .unwrap()
            .iter()
            .filter(|song| song.album_id.as_deref() != Some("a3"))
            .cloned()
            .collect();
        source.set_songs(remaining);
        run(&library, &source, |_| {}).await.expect("second load");

        assert_eq!(
            library
                .libraries()
                .unwrap()
                .iter()
                .map(|entry| entry.id)
                .collect::<Vec<_>>(),
            vec![1]
        );
    }

    #[tokio::test]
    async fn a_retryable_page_is_retried_then_loaded() {
        let library = Library::session().unwrap();
        let source = sample_source();
        {
            let mut failures = source.song_failures.lock().unwrap();
            failures.push_back(("connection reset".into(), true));
            failures.push_back(("timed out".into(), true));
        }

        let report = run(&library, &source, |_| {}).await.expect("load");

        assert_eq!(report.songs, 5);
        // Two failures, three song pages and the empty page.
        assert_eq!(source.song_calls(), 6);
    }

    #[tokio::test]
    async fn a_4xx_page_fails_at_once() {
        let library = Library::session().unwrap();
        seed_old(&library);
        let source = sample_source();
        source
            .song_failures
            .lock()
            .unwrap()
            .push_back(("403 forbidden".into(), false));

        let error = run(&library, &source, |_| {}).await.expect_err("4xx");

        assert!(
            matches!(
                error,
                LoadError::Source {
                    retryable: false,
                    ..
                }
            ),
            "{error:?}"
        );
        assert_eq!(source.song_calls(), 1, "a 4xx is not retried");
        assert!(library.song("old").unwrap().is_some(), "old song kept");
    }

    #[tokio::test]
    async fn a_song_removed_on_the_server_is_deleted_after_a_complete_load() {
        let library = Library::session().unwrap();
        let source = sample_source();
        run(&library, &source, |_| {}).await.expect("first load");
        assert!(library.song("s2").unwrap().is_some());

        let remaining: Vec<SongRecord> = {
            let songs = source.songs.lock().unwrap();
            songs
                .iter()
                .filter(|song| song.id != "s2")
                .cloned()
                .collect()
        };
        source.set_songs(remaining);
        let report = run(&library, &source, |_| {}).await.expect("second load");

        assert_eq!(report.songs, 4);
        assert!(library.song("s2").unwrap().is_none(), "removed song gone");
        assert!(library.song("s1").unwrap().is_some(), "other song kept");
        let albums = album_rows(&library);
        let first = albums.iter().find(|album| album.id == "a1").unwrap();
        assert_eq!(first.song_count, 1, "album totals refreshed");
        assert_eq!(library.counts(&LibraryFilter::all()).unwrap().songs, 4);
    }

    #[tokio::test]
    async fn a_failed_load_leaves_the_previous_song() {
        let library = Library::session().unwrap();
        seed_old(&library);
        let source = sample_source();
        {
            let mut failures = source.song_failures.lock().unwrap();
            for _ in 0..ATTEMPTS {
                failures.push_back(("connection refused".into(), true));
            }
        }

        let error = run(&library, &source, |_| {}).await.expect_err("failure");

        assert!(matches!(error, LoadError::Source { .. }), "{error:?}");
        assert_eq!(source.song_calls(), ATTEMPTS as usize, "attempts exhausted");
        assert!(library.song("old").unwrap().is_some(), "old song kept");
    }

    #[tokio::test]
    async fn cancelling_between_pages_stops_the_walk() {
        let library = Library::session().unwrap();
        seed_old(&library);
        let source = sample_source();
        let cancel = AtomicBool::new(true);

        let error = run_cancellable(&library, &source, |_| {}, Some(&cancel))
            .await
            .expect_err("cancelled");

        assert!(matches!(error, LoadError::Cancelled), "{error:?}");
        assert_eq!(source.song_calls(), 0, "no page was requested");
        assert!(library.song("old").unwrap().is_some(), "old rows kept");
    }

    // ---- orchestration ----------------------------------------------------

    #[tokio::test(flavor = "multi_thread")]
    async fn a_successful_session_records_counts_and_the_load_time() {
        let mut h = Harness::new(false);
        let source = sample_source();

        run_with_source(&h.ctx, &source).await.expect("load");

        let state = h.ctx.hub.library();
        assert_eq!(state.counts.songs, 5);
        assert_eq!(state.counts.albums, 3);
        assert_eq!(state.counts.artists, 2);
        assert_eq!(state.counts.playlists, 1);
        assert!(state.loaded_at.is_some(), "load time recorded");
        assert!(state.error.is_none());
        assert!(matches!(state.load, LoadStatus::Idle));
        assert_eq!(h.ctx.loaded_at(), state.loaded_at);

        let events: Vec<Event> = h.drain();
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::Library(LibraryEvent::LoadStarted)))
        );
        assert!(events.iter().any(|event| matches!(
            event,
            Event::Library(LibraryEvent::LoadFinished {
                ok: true,
                songs: 5,
                albums: 3,
                ..
            })
        )));
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::Library(LibraryEvent::PlaylistsChanged)))
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_failed_session_keeps_the_old_rows_and_sets_the_error() {
        let mut h = Harness::new(false);
        seed_old(&h.ctx.library);
        let source = sample_source();
        {
            let mut failures = source.song_failures.lock().unwrap();
            for _ in 0..ATTEMPTS {
                failures.push_back(("connection refused".into(), true));
            }
        }

        let error = run_with_source(&h.ctx, &source)
            .await
            .expect_err("failed load");

        assert_eq!(error.kind(), crate::ErrorKind::Network);
        let state = h.ctx.hub.library();
        assert!(state.error.is_some(), "error in the slice");
        assert!(state.loaded_at.is_none(), "no load time on failure");
        assert!(matches!(state.load, LoadStatus::Idle));
        assert_eq!(
            h.ctx.library.song("old").unwrap().map(|song| song.id),
            Some("old".into()),
            "old row kept"
        );

        let events: Vec<Event> = h.drain();
        assert!(events.iter().any(|event| matches!(
            event,
            Event::Library(LibraryEvent::LoadFinished { ok: false, .. })
        )));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_second_load_returns_at_once_while_one_is_running() {
        let h = Harness::new(false);
        let source = sample_source();
        let _guard = h.ctx.load_lock.try_lock().expect("free");

        run_with_source(&h.ctx, &source).await.expect("no-op");

        assert!(h.ctx.loaded_at().is_none());
        assert_eq!(
            h.ctx.library.counts(&LibraryFilter::all()).unwrap().songs,
            0
        );
    }

    fn rss_mb() -> Option<u64> {
        let text = std::fs::read_to_string("/proc/self/status").ok()?;
        let line = text.lines().find(|line| line.starts_with("VmRSS:"))?;
        let kb: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
        Some(kb / 1024)
    }

    #[tokio::test]
    #[ignore = "timing test: run with --release -- --ignored --nocapture"]
    async fn a_hundred_thousand_songs_load_under_the_budget() {
        let mut source = FakeSource::new();
        source.album_page = 500;
        source.song_page = 500;
        source.folders = vec![library(1, "One"), library(2, "Two")];
        let mut songs = Vec::with_capacity(100_000);
        for a in 0..10_000 {
            let album_id = format!("a{a}");
            let folder = if a % 2 == 0 { 1 } else { 2 };
            source
                .albums
                .entry(folder)
                .or_default()
                .push(album(&album_id, "ar1", "Album"));
            for n in 0..10 {
                let mut song = song(&format!("s{a}-{n}"), &album_id, "Title");
                song.library_id = folder;
                songs.push(song);
            }
        }
        source.set_songs(songs);
        let library = Library::session().unwrap();

        let started = Instant::now();
        let report = run(&library, &source, |_| {}).await.expect("load");
        let elapsed = started.elapsed();
        let rss = rss_mb();
        println!(
            "100k load: {:?}, {} songs, {} song pages, {} album pages, rss {:?} MB",
            elapsed,
            report.songs,
            source.song_calls(),
            source.album_calls(),
            rss
        );
        assert_eq!(report.songs, 100_000);
        assert!(elapsed < Duration::from_secs(30), "{elapsed:?}");
        assert!(rss.is_none_or(|mb| mb < 400), "{rss:?} MB");
    }

    // ---- fixture (Docker) -------------------------------------------------

    struct Env {
        url: String,
        user: String,
        password: String,
    }

    fn env() -> Env {
        let get = |key: &str| {
            std::env::var(key)
                .unwrap_or_else(|_| panic!("{key} is not set; run tool/navidrome-fixture.sh up"))
        };
        Env {
            url: get("NDP_NAVIDROME_URL"),
            user: get("NDP_NAVIDROME_USER"),
            password: get("NDP_NAVIDROME_PASSWORD"),
        }
    }

    #[tokio::test]
    #[ignore = "needs the Navidrome fixture (NDP_NAVIDROME_URL)"]
    async fn fixture_load_fills_the_session_library() {
        let env = env();
        let client = Client::new(&env.url, Auth::token(&env.user, &env.password))
            .expect("rest client")
            .with_client_name("Segue");
        let source = RestSource::new(client);
        let library = Library::session().expect("session library");

        let report = run(&library, &source, |_| {}).await.expect("load");
        println!("{report:?}");
        assert_eq!(report.libraries, 2);
        assert_eq!(report.albums, 8);
        assert_eq!(report.songs, 40);
        assert_eq!(report.playlists, 0);

        let all = LibraryFilter::all();
        let counts = library.counts(&all).unwrap();
        assert_eq!(counts.songs, 40);
        assert_eq!(counts.albums, 8);
        assert_eq!(counts.playlists, 0);
        assert_eq!(library.libraries().unwrap().len(), 2);

        let albums = album_rows(&library);
        assert_eq!(albums.len(), 8);
        let album_library: HashMap<&str, i64> = albums
            .iter()
            .map(|album| (album.id.as_str(), album.library_id))
            .collect();

        let songs = song_rows(&library);
        assert_eq!(songs.len(), 40);
        for song in &songs {
            let album_id = song.album_id.as_deref().expect("album id on a song");
            let expected = album_library.get(album_id).unwrap_or_else(|| {
                panic!("song {} has album {album_id}, not in the pages", song.id)
            });
            assert_eq!(song.library_id, *expected, "song {}", song.id);
            assert!(
                song.library_id == 1 || song.library_id == 2,
                "song {} has library {}",
                song.id,
                song.library_id
            );
        }

        let mut calm = 0;
        let mut upbeat = 0;
        for song in &songs {
            let tags = library.song_tags(&song.id).unwrap();
            let has = |value: &str| {
                tags.iter()
                    .any(|(name, tag)| name == "mood" && tag == value)
            };
            if has("Calm") {
                calm += 1;
            }
            if has("Upbeat") {
                upbeat += 1;
            }
        }
        println!("moods: {calm} Calm, {upbeat} Upbeat");
        assert_eq!((calm, upbeat), (10, 5));
    }
}
