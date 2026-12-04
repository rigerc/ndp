//! Catalog sync: pull from a [`CatalogSource`] into a [`Library`].
//!
//! A full walk reads the server in bulk: one page of albums, then one page of
//! songs, 500 rows at a time. It never calls `getAlbum` once per album; that
//! cost 14,635 requests on a 97,000-song library. A refresh asks the server for
//! its scan marker first and does nothing when the library has not changed.
//! When it has, the album list is compared with the local copy and only the
//! albums whose entry moved are read again, followed by the songs whose
//! `updatedAt` moved.
//!
//! Each page is written before the cursor that follows it, so a crash replays
//! at most the page in flight; upserts are idempotent. Only a complete walk may
//! prune, and only when the listing was not short against the server's own
//! count.

use std::collections::HashSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crate::db::Library;
use crate::error::{Error, Result, SourceError};
use crate::model::{AlbumRecord, ArtistRecord, LibraryRecord, PlaylistRecord, SongRecord};

/// Result type of [`CatalogSource`] calls.
pub type SourceResult<T> = std::result::Result<T, SourceError>;

/// One page of a bulk song listing.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SongPage {
    /// The songs on this page.
    pub songs: Vec<SongRecord>,
    /// How many rows the whole listing holds, when the server reports it.
    pub total: Option<u64>,
}

/// A blocking view of the server's catalog. `core` adapts the Navidrome
/// client to this trait, so this crate does not depend on it.
pub trait CatalogSource {
    /// The server's libraries.
    fn libraries(&self) -> SourceResult<Vec<LibraryRecord>>;
    /// Artists with ratings and stars. Optional: albums and songs already
    /// create artist rows with names.
    fn artists(&self) -> SourceResult<Vec<ArtistRecord>> {
        Ok(Vec::new())
    }
    /// A page of albums (`getAlbumList2`). An empty page ends the walk.
    fn albums_page(&self, offset: u32, size: u32) -> SourceResult<Vec<AlbumRecord>>;
    /// One album with its songs. Only used for albums that changed.
    fn album_songs(&self, album_id: &str) -> SourceResult<Vec<SongRecord>>;
    /// A page of every song on the server, in an order that holds between
    /// pages. `None` when the server cannot list songs in bulk; the walk then
    /// reads every album instead.
    fn songs_page(&self, _offset: u32, _size: u32) -> SourceResult<Option<SongPage>> {
        Ok(None)
    }
    /// Songs changed at or after `since` (ISO-8601 UTC). `None` when the
    /// server cannot answer; the refresh then relies on the album list alone.
    fn songs_updated_since(
        &self,
        _since: &str,
        _offset: u32,
        _size: u32,
    ) -> SourceResult<Option<Vec<SongRecord>>> {
        Ok(None)
    }
    /// The server's marker for its last completed library scan. `None` when it
    /// cannot say, which makes every refresh read the album list again.
    fn scan_marker(&self) -> SourceResult<Option<String>> {
        Ok(None)
    }
    /// True while the server is scanning its own files. Automatic syncs wait:
    /// its catalog is half written and its disk is busy.
    fn scan_busy(&self) -> SourceResult<bool> {
        Ok(false)
    }
    /// The newest `updatedAt` on the server, for servers whose song listing
    /// carries no timestamp.
    fn newest_change(&self) -> SourceResult<Option<String>> {
        Ok(None)
    }
    /// All playlists with their song ids.
    fn playlists(&self) -> SourceResult<Vec<PlaylistRecord>>;
}

/// Kind of sync to run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncMode {
    /// Walk every album and song, then prune.
    Full,
    /// Read only what changed; falls back to [`SyncMode::Full`] when the
    /// library was never synced.
    Incremental,
}

/// Which part of a sync is running.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncPhase {
    /// Libraries and artists.
    Libraries,
    /// Paging albums.
    Albums,
    /// Paging songs.
    Songs,
    /// Comparing song ids with the server.
    Prune,
    /// Playlists.
    Playlists,
    /// Done.
    Finished,
}

/// Progress callback payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyncProgress {
    /// Current phase.
    pub phase: SyncPhase,
    /// Items done in this phase.
    pub done: u64,
    /// Items expected in this phase, when known.
    pub total: Option<u64>,
}

/// What a sync did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncReport {
    /// The mode that actually ran.
    pub mode: SyncMode,
    /// True when an incremental sync fell back to a full one.
    pub fell_back: bool,
    /// Albums written.
    pub albums: u64,
    /// Songs written.
    pub songs: u64,
    /// Songs newly marked missing.
    pub pruned: u64,
    /// True when the server had not changed since the last sync, so the walk
    /// was skipped.
    pub unchanged: bool,
}

/// Newest `updatedAt` read by the last sync; the start of the next one.
pub const WATERMARK: &str = "songs_updated_watermark";
/// When a sync last finished.
pub const LAST_SYNC: &str = "last_sync_at";
/// When a full walk last finished.
pub const LAST_FULL: &str = "last_full_sync_at";
/// When songs were last compared with the server.
pub const LAST_PRUNE: &str = "last_prune_at";
/// When playlists were last read.
pub const LAST_PLAYLISTS: &str = "last_playlists_at";
/// The server's scan marker at the last successful walk.
pub const SCAN_MARKER: &str = "scan_marker";
/// Where an interrupted full walk stopped: `albums:<offset>` or `songs:<offset>`.
pub const FULL_CURSOR: &str = "full_sync_cursor";
/// How many songs the album list said the library holds, for the prune guard.
const ALBUM_SONG_TOTAL: &str = "full_album_song_count";
/// Before this time, automatic syncs stay away from the server.
pub const BACKOFF_UNTIL: &str = "sync_backoff_until";
/// Failed syncs in a row, which lengthens the back-off.
pub const FAILURES: &str = "sync_failures";

/// The epoch, used when a library was synced before watermarks existed.
const EPOCH: &str = "1970-01-01T00:00:00Z";
/// Songs buffered before the per-album fallback writes them.
const FALLBACK_BATCH: usize = 2000;

/// Runs syncs. Cheap to construct; cancel from another thread with the
/// handle from [`Syncer::cancel_handle`].
#[derive(Debug, Clone)]
pub struct Syncer {
    /// Albums or songs requested per page.
    pub page_size: u32,
    /// Pause between pages, to be gentle on a shared server.
    pub page_delay: Duration,
    /// An incremental sync also reads playlists when they are older than this.
    pub playlist_interval_hours: u32,
    /// A full walk runs at least this often, even when the server says nothing
    /// changed, because deletions are only visible in a complete listing.
    pub full_interval_hours: u32,
    /// Longest wait after repeated failures.
    pub max_backoff_minutes: u64,
    cancel: Arc<AtomicBool>,
}

impl Default for Syncer {
    fn default() -> Self {
        Self {
            page_size: 1000,
            page_delay: Duration::from_millis(20),
            playlist_interval_hours: 1,
            full_interval_hours: 24,
            max_backoff_minutes: 360,
            cancel: Arc::new(AtomicBool::new(false)),
        }
    }
}

/// Where an interrupted full walk stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Walk {
    Albums,
    Songs,
}

impl Syncer {
    /// A syncer with default settings.
    pub fn new() -> Self {
        Self::default()
    }

    /// Setting this flag stops the running sync with [`Error::Cancelled`].
    pub fn cancel_handle(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.cancel)
    }

    fn check(&self) -> Result<()> {
        if self.cancel.load(Ordering::Relaxed) {
            Err(Error::Cancelled)
        } else {
            Ok(())
        }
    }

    fn pause(&self) {
        if !self.page_delay.is_zero() {
            std::thread::sleep(self.page_delay);
        }
    }

    /// Syncs `library` from `source`, reporting progress through `progress`.
    pub fn run(
        &self,
        library: &Library,
        source: &dyn CatalogSource,
        mode: SyncMode,
        progress: &dyn Fn(SyncProgress),
    ) -> Result<SyncReport> {
        self.cancel.store(false, Ordering::Relaxed);
        let outcome = self.run_inner(library, source, mode, progress);
        match &outcome {
            Ok(_) => {
                library.state_set(FAILURES, "0")?;
                library.state_delete(BACKOFF_UNTIL)?;
            }
            Err(Error::Cancelled) => {}
            Err(_) => {
                let failures = library
                    .state_get(FAILURES)?
                    .and_then(|v| v.parse::<u32>().ok())
                    .unwrap_or(0)
                    + 1;
                library.state_set(FAILURES, &failures.to_string())?;
                let seconds = self.backoff_seconds(failures);
                library.state_set_after(BACKOFF_UNTIL, seconds as i64)?;
            }
        }
        outcome
    }

    /// The wait after `failures` failed syncs: one interval, doubling, capped.
    fn backoff_seconds(&self, failures: u32) -> u64 {
        let step = 15 * 60u64;
        let factor = 1u64 << failures.saturating_sub(1).min(10);
        (step * factor).min(self.max_backoff_minutes * 60)
    }

    fn run_inner(
        &self,
        library: &Library,
        source: &dyn CatalogSource,
        mode: SyncMode,
        progress: &dyn Fn(SyncProgress),
    ) -> Result<SyncReport> {
        let emit = |phase, done, total| progress(SyncProgress { phase, done, total });

        emit(SyncPhase::Libraries, 0, None);
        library.upsert_libraries(&source.libraries().map_err(Error::Source)?)?;
        library.upsert_artists(&source.artists().map_err(Error::Source)?)?;
        self.check()?;

        let mut report = SyncReport {
            mode,
            fell_back: false,
            albums: 0,
            songs: 0,
            pruned: 0,
            unchanged: false,
        };

        let marker = source.scan_marker().map_err(Error::Source)?;
        let stored_marker = library.state_get(SCAN_MARKER)?.filter(|m| !m.is_empty());
        let synced_before = library.state_get(LAST_SYNC)?.is_some();
        let full_due = older_than(library, LAST_FULL, self.full_interval_hours)?;

        let unchanged = synced_before
            && !full_due
            && match (&marker, &stored_marker) {
                (Some(m), Some(s)) => m == s,
                _ => false,
            };
        let busy = mode == SyncMode::Incremental && source.scan_busy().map_err(Error::Source)?;
        if unchanged || busy {
            self.refresh_playlists(library, source, &emit)?;
            library.state_set(LAST_SYNC, &library.now()?)?;
            report.unchanged = true;
            if busy {
                tracing::debug!("server is scanning; sync deferred");
            } else {
                tracing::debug!("library unchanged since the last scan");
            }
            emit(SyncPhase::Finished, 0, Some(0));
            return Ok(report);
        }

        let full = mode == SyncMode::Full || !synced_before || full_due;
        if full && mode == SyncMode::Incremental {
            report.fell_back = true;
        }

        if !full {
            let since = match library.state_get(WATERMARK)? {
                Some(w) => w,
                None => library
                    .read(|c| {
                        Ok(c.query_row("SELECT MAX(updated_at) FROM songs", [], |r| {
                            r.get::<_, Option<String>>(0)
                        })?)
                    })?
                    .unwrap_or_else(|| EPOCH.to_owned()),
            };
            self.delta(library, source, &since, &marker, &mut report, &emit)?;
        }
        if full {
            report.mode = SyncMode::Full;
            self.full(library, source, &marker, &mut report, &emit)?;
        }

        self.refresh_playlists(library, source, &emit)?;
        library.state_set(LAST_SYNC, &library.now()?)?;
        tracing::info!(?report, "library sync finished");
        emit(SyncPhase::Finished, report.songs, Some(report.songs));
        Ok(report)
    }

    /// Reads playlists when they are due. They change without moving the
    /// library's scan marker, so they keep their own clock.
    fn refresh_playlists(
        &self,
        library: &Library,
        source: &dyn CatalogSource,
        emit: &dyn Fn(SyncPhase, u64, Option<u64>),
    ) -> Result<()> {
        if !older_than(library, LAST_PLAYLISTS, self.playlist_interval_hours)? {
            return Ok(());
        }
        self.check()?;
        emit(SyncPhase::Playlists, 0, None);
        let playlists = source.playlists().map_err(Error::Source)?;
        library.replace_playlists(&playlists)?;
        library.state_set(LAST_PLAYLISTS, &library.now()?)?;
        Ok(())
    }

    /// Reads only what moved: albums whose entry changed, then songs whose
    /// `updatedAt` moved.
    fn delta(
        &self,
        library: &Library,
        source: &dyn CatalogSource,
        since: &str,
        marker: &Option<String>,
        report: &mut SyncReport,
        emit: &dyn Fn(SyncPhase, u64, Option<u64>),
    ) -> Result<()> {
        let known = library.album_fingerprints()?;
        let mut offset = 0u32;
        loop {
            self.check()?;
            let page = source
                .albums_page(offset, self.page_size)
                .map_err(Error::Source)?;
            if page.is_empty() {
                break;
            }
            for album in &page {
                let changed = known.get(&album.id).is_none_or(|f| f.differs(album));
                if !changed {
                    continue;
                }
                self.check()?;
                let songs = source.album_songs(&album.id).map_err(Error::Source)?;
                if !songs.is_empty() {
                    report.songs += songs.len() as u64;
                    library.upsert_songs_keep_tags(&songs)?;
                }
            }
            library.upsert_albums(&page)?;
            report.albums += page.len() as u64;
            offset += page.len() as u32;
            emit(SyncPhase::Albums, report.albums, None);
            self.pause();
        }

        let mut offset = 0u32;
        let mut watermark = since.to_owned();
        let mut touched: HashSet<String> = HashSet::new();
        loop {
            self.check()?;
            let page = source
                .songs_updated_since(since, offset, self.page_size)
                .map_err(Error::Source)?;
            let Some(page) = page else {
                tracing::debug!("server cannot list changed songs; album list was the refresh");
                break;
            };
            if page.is_empty() {
                break;
            }
            offset += page.len() as u32;
            for s in &page {
                if let Some(u) = &s.updated_at
                    && *u > watermark
                {
                    watermark.clone_from(u);
                }
                if let Some(a) = &s.album_id {
                    touched.insert(a.clone());
                }
            }
            library.upsert_songs(&page)?;
            report.songs += page.len() as u64;
            emit(SyncPhase::Songs, report.songs, None);
            self.pause();
        }
        let touched: Vec<String> = touched.into_iter().collect();
        library.refresh_album_totals(&touched)?;
        library.state_set(WATERMARK, &watermark)?;
        if let Some(m) = marker {
            library.state_set(SCAN_MARKER, m)?;
        }
        Ok(())
    }

    /// Walks the whole library. Resumes at the saved cursor when an earlier
    /// walk was interrupted.
    fn full(
        &self,
        library: &Library,
        source: &dyn CatalogSource,
        marker: &Option<String>,
        report: &mut SyncReport,
        emit: &dyn Fn(SyncPhase, u64, Option<u64>),
    ) -> Result<()> {
        let saved = library.state_get(FULL_CURSOR)?;
        let resumed = saved.is_some();
        let (mut walk, mut offset) = match saved.as_deref() {
            Some(cursor) => parse_cursor(cursor),
            None => (Walk::Albums, 0),
        };

        let mut album_song_total: Option<u64> = None;
        if walk == Walk::Albums {
            loop {
                self.check()?;
                let page = source
                    .albums_page(offset, self.page_size)
                    .map_err(Error::Source)?;
                if page.is_empty() {
                    break;
                }
                library.upsert_albums(&page)?;
                report.albums += page.len() as u64;
                album_song_total = Some(
                    album_song_total.unwrap_or(0)
                        + page.iter().map(|a| a.song_count.max(0) as u64).sum::<u64>(),
                );
                offset += page.len() as u32;
                library.state_set(FULL_CURSOR, &format!("albums:{offset}"))?;
                emit(SyncPhase::Albums, report.albums, None);
                self.pause();
            }
            if let Some(total) = album_song_total {
                library.state_set(ALBUM_SONG_TOTAL, &total.to_string())?;
            }
            walk = Walk::Songs;
            offset = 0;
            library.state_set(FULL_CURSOR, "songs:0")?;
        }
        debug_assert_eq!(walk, Walk::Songs);

        let mut ids: Vec<String> = Vec::new();
        let mut total: Option<u64> = None;
        let mut watermark: Option<String> = None;
        let mut bulk = true;
        loop {
            self.check()?;
            let Some(page) = source
                .songs_page(offset, self.page_size)
                .map_err(Error::Source)?
            else {
                bulk = false;
                break;
            };
            if page.songs.is_empty() {
                break;
            }
            total = total.or(page.total);
            for s in &page.songs {
                ids.push(s.id.clone());
                if s.updated_at.as_ref() > watermark.as_ref() {
                    watermark.clone_from(&s.updated_at);
                }
            }
            let n = page.songs.len() as u32;
            report.songs += u64::from(n);
            library.upsert_songs(&page.songs)?;
            offset += n;
            library.state_set(FULL_CURSOR, &format!("songs:{offset}"))?;
            emit(SyncPhase::Songs, report.songs, total);
            self.pause();
        }
        if !bulk {
            tracing::info!("no bulk song listing; reading every album instead");
            self.songs_via_albums(library, source, report, emit, &mut ids, &mut watermark)?;
        }

        if watermark.is_none() {
            watermark = source.newest_change().map_err(Error::Source)?;
        }
        if let Some(w) = watermark {
            library.state_set(WATERMARK, &w)?;
        }

        let expected = match total {
            Some(total) => Some(total),
            None => library
                .state_get(ALBUM_SONG_TOTAL)?
                .and_then(|v| v.parse().ok()),
        };
        let unique = ids.iter().collect::<HashSet<_>>().len() as u64;
        // A resumed walk only holds the ids of the pages it read in this run,
        // so it cannot tell a deleted song from one it never reached. Leave
        // the prune to the next walk that starts from the first page.
        let trustworthy = !resumed
            && match expected {
                Some(expected) => unique >= expected,
                None => unique > 0,
            }
            && unique > 0;
        if trustworthy {
            self.check()?;
            emit(SyncPhase::Prune, 0, None);
            report.pruned = library.prune_songs(&ids)? as u64;
            library.state_set(LAST_PRUNE, &library.now()?)?;
        } else if resumed {
            tracing::info!("resumed walk; leaving the prune to the next full pass");
        } else {
            tracing::warn!(
                found = unique,
                ?expected,
                "song listing was short of the library count; not pruning"
            );
        }

        library.state_set(LAST_FULL, &library.now()?)?;
        library.state_delete(FULL_CURSOR)?;
        library.state_delete(ALBUM_SONG_TOTAL)?;
        if let Some(m) = marker {
            library.state_set(SCAN_MARKER, m)?;
        }
        Ok(())
    }

    /// The slow path for servers with no bulk song listing: every album, one
    /// `getAlbum` at a time. Ids are collected on the way so the walk can
    /// still prune.
    fn songs_via_albums(
        &self,
        library: &Library,
        source: &dyn CatalogSource,
        report: &mut SyncReport,
        emit: &dyn Fn(SyncPhase, u64, Option<u64>),
        ids: &mut Vec<String>,
        watermark: &mut Option<String>,
    ) -> Result<()> {
        let mut offset = 0u32;
        let mut buffer: Vec<SongRecord> = Vec::new();
        loop {
            self.check()?;
            let page = source
                .albums_page(offset, self.page_size)
                .map_err(Error::Source)?;
            if page.is_empty() {
                break;
            }
            offset += page.len() as u32;
            for album in &page {
                self.check()?;
                let songs = source.album_songs(&album.id).map_err(Error::Source)?;
                for s in &songs {
                    ids.push(s.id.clone());
                    if s.updated_at.as_ref() > watermark.as_ref() {
                        watermark.clone_from(&s.updated_at);
                    }
                }
                buffer.extend(songs);
                if buffer.len() >= FALLBACK_BATCH {
                    report.songs += buffer.len() as u64;
                    library.upsert_songs(&buffer)?;
                    buffer.clear();
                }
                emit(SyncPhase::Songs, report.songs + buffer.len() as u64, None);
                self.pause();
            }
        }
        if !buffer.is_empty() {
            report.songs += buffer.len() as u64;
            library.upsert_songs(&buffer)?;
        }
        Ok(())
    }
}

/// Reads `albums:<offset>` or `songs:<offset>`.
fn parse_cursor(cursor: &str) -> (Walk, u32) {
    let (walk, offset) = cursor.split_once(':').unwrap_or(("albums", cursor));
    let offset = offset.parse().unwrap_or(0);
    match walk {
        "songs" => (Walk::Songs, offset),
        _ => (Walk::Albums, offset),
    }
}

/// True when `key` is missing or older than `hours`.
fn older_than(library: &Library, key: &str, hours: u32) -> Result<bool> {
    library.read(|c| {
        Ok(c.query_row(
            "SELECT NOT EXISTS (SELECT 1 FROM sync_state WHERE key = ?1 AND value >
               strftime('%Y-%m-%dT%H:%M:%SZ', 'now', ?2))",
            rusqlite::params![key, format!("-{hours} hours")],
            |r| r.get::<_, bool>(0),
        )?)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cursors_round_trip() {
        assert_eq!(parse_cursor("albums:1500"), (Walk::Albums, 1500));
        assert_eq!(parse_cursor("songs:500"), (Walk::Songs, 500));
        assert_eq!(parse_cursor("garbage"), (Walk::Albums, 0));
    }

    #[test]
    fn backoff_doubles_and_caps() {
        let syncer = Syncer::new();
        assert_eq!(syncer.backoff_seconds(1), 900);
        assert_eq!(syncer.backoff_seconds(2), 1800);
        assert_eq!(syncer.backoff_seconds(10), 21_600);
    }
}
