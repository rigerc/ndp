//! Catalog sync: pull from a [`CatalogSource`] into a [`Library`].

use std::collections::HashSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::db::Library;
use crate::error::{Error, Result, SourceError};
use crate::model::{AlbumRecord, ArtistRecord, LibraryRecord, PlaylistRecord, SongRecord};

/// Result type of [`CatalogSource`] calls.
pub type SourceResult<T> = std::result::Result<T, SourceError>;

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
    /// A page of albums (`getAlbumList2`). An empty page ends the scan.
    fn albums_page(&self, offset: u32, size: u32) -> SourceResult<Vec<AlbumRecord>>;
    /// All songs of an album with their tags (`getAlbum`).
    fn album_songs(&self, album_id: &str) -> SourceResult<Vec<SongRecord>>;
    /// Songs changed at or after `since` (ISO-8601 UTC). `None` means the
    /// server cannot answer, so the caller must do a full sync.
    fn songs_updated_since(
        &self,
        since: &str,
        offset: u32,
        size: u32,
    ) -> SourceResult<Option<Vec<SongRecord>>>;
    /// The ids of every song on the server.
    fn all_song_ids(&self) -> SourceResult<Vec<String>>;
    /// All playlists with their song ids.
    fn playlists(&self) -> SourceResult<Vec<PlaylistRecord>>;
}

/// Kind of sync to run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncMode {
    /// Page every album and song, then prune.
    Full,
    /// Fetch only songs changed since the last sync; falls back to
    /// [`SyncMode::Full`] when the source cannot answer or nothing was synced.
    Incremental,
}

/// Which part of a sync is running.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncPhase {
    /// Libraries and artists.
    Libraries,
    /// Paging albums and their songs.
    Albums,
    /// Paging changed songs.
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
}

const WATERMARK: &str = "songs_updated_watermark";
const LAST_SYNC: &str = "last_sync_at";
const LAST_PRUNE: &str = "last_prune_at";

/// Runs syncs. Cheap to construct; cancel from another thread with the
/// handle from [`Syncer::cancel_handle`].
#[derive(Debug, Clone)]
pub struct Syncer {
    /// Albums or songs requested per page.
    pub page_size: u32,
    /// Songs buffered before they are written in one transaction.
    pub batch_size: usize,
    /// An incremental sync also prunes when the last prune is older than this
    /// many hours. Full syncs always prune.
    pub prune_interval_hours: u32,
    cancel: Arc<AtomicBool>,
}

impl Default for Syncer {
    fn default() -> Self {
        Self {
            page_size: 500,
            batch_size: 2000,
            prune_interval_hours: 24,
            cancel: Arc::new(AtomicBool::new(false)),
        }
    }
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

    /// Syncs `library` from `source`, reporting progress through `progress`.
    pub fn run(
        &self,
        library: &Library,
        source: &dyn CatalogSource,
        mode: SyncMode,
        progress: &dyn Fn(SyncProgress),
    ) -> Result<SyncReport> {
        self.cancel.store(false, Ordering::Relaxed);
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
        };

        let mut full = mode == SyncMode::Full;
        if !full {
            let since = match library.state_get(WATERMARK)? {
                Some(w) => Some(w),
                None => library.read(|c| {
                    Ok(c.query_row("SELECT MAX(updated_at) FROM songs", [], |r| {
                        r.get::<_, Option<String>>(0)
                    })?)
                })?,
            };
            match since {
                Some(since) => {
                    if !self.incremental(library, source, &since, &mut report, &emit)? {
                        full = true;
                    }
                }
                None => full = true,
            }
            if full {
                report.mode = SyncMode::Full;
                report.fell_back = true;
            }
        }
        if full {
            self.full(library, source, &mut report, &emit)?;
        }

        let prune_due = full
            || library.read(|c| {
                Ok(!c.query_row(
                    "SELECT EXISTS (SELECT 1 FROM sync_state WHERE key = ?1 AND value >
                       strftime('%Y-%m-%dT%H:%M:%SZ', 'now', '-' || ?2 || ' hours'))",
                    rusqlite::params![LAST_PRUNE, self.prune_interval_hours],
                    |r| r.get::<_, bool>(0),
                )?)
            })?;
        if prune_due {
            self.check()?;
            emit(SyncPhase::Prune, 0, None);
            let ids = source.all_song_ids().map_err(Error::Source)?;
            self.check()?;
            report.pruned = library.prune_songs(&ids)? as u64;
            library.state_set(LAST_PRUNE, &library.now()?)?;
        }

        emit(SyncPhase::Playlists, 0, None);
        let playlists = source.playlists().map_err(Error::Source)?;
        library.replace_playlists(&playlists)?;

        library.state_set(LAST_SYNC, &library.now()?)?;
        tracing::info!(?report, "library sync finished");
        emit(SyncPhase::Finished, report.songs, Some(report.songs));
        Ok(report)
    }

    /// Returns false when the source does not support incremental reads.
    fn incremental(
        &self,
        library: &Library,
        source: &dyn CatalogSource,
        since: &str,
        report: &mut SyncReport,
        emit: &dyn Fn(SyncPhase, u64, Option<u64>),
    ) -> Result<bool> {
        let mut offset = 0u32;
        let mut watermark = since.to_owned();
        let mut touched_albums = HashSet::new();
        loop {
            self.check()?;
            let Some(page) = source
                .songs_updated_since(since, offset, self.page_size)
                .map_err(Error::Source)?
            else {
                return Ok(false);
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
                    touched_albums.insert(a.clone());
                }
            }
            library.upsert_songs(&page)?;
            report.songs += page.len() as u64;
            emit(SyncPhase::Songs, report.songs, None);
        }
        let touched: Vec<String> = touched_albums.into_iter().collect();
        library.refresh_album_totals(&touched)?;
        library.state_set(WATERMARK, &watermark)?;
        Ok(true)
    }

    fn full(
        &self,
        library: &Library,
        source: &dyn CatalogSource,
        report: &mut SyncReport,
        emit: &dyn Fn(SyncPhase, u64, Option<u64>),
    ) -> Result<()> {
        let mut offset = 0u32;
        let mut buffer: Vec<SongRecord> = Vec::new();
        let mut watermark: Option<String> = None;
        loop {
            self.check()?;
            let page = source
                .albums_page(offset, self.page_size)
                .map_err(Error::Source)?;
            if page.is_empty() {
                break;
            }
            offset += page.len() as u32;
            library.upsert_albums(&page)?;
            report.albums += page.len() as u64;
            for album in &page {
                self.check()?;
                let songs = source.album_songs(&album.id).map_err(Error::Source)?;
                for s in &songs {
                    if s.updated_at.as_ref() > watermark.as_ref() {
                        watermark.clone_from(&s.updated_at);
                    }
                }
                buffer.extend(songs);
                if buffer.len() >= self.batch_size {
                    report.songs += buffer.len() as u64;
                    library.upsert_songs(&buffer)?;
                    buffer.clear();
                }
                emit(SyncPhase::Albums, report.songs + buffer.len() as u64, None);
            }
        }
        if !buffer.is_empty() {
            report.songs += buffer.len() as u64;
            library.upsert_songs(&buffer)?;
        }
        if let Some(w) = watermark {
            library.state_set(WATERMARK, &w)?;
        }
        emit(SyncPhase::Albums, report.songs, Some(report.songs));
        Ok(())
    }
}
