//! Local library, incremental sync, search and artwork cache.
//!
//! [`Library`] is the SQLite copy of the Navidrome catalog. The schema (see
//! `SCHEMA.md`) exposes the `smart_songs` view for smart playlist SQL.
//! [`Syncer`] fills it from any [`CatalogSource`]; the crate has no network
//! code, so the `core` crate adapts the Navidrome client to that trait.

mod artwork;
mod db;
mod error;
mod model;
mod query;
mod search;
mod smart;
mod sync;

pub use artwork::{ArtworkCache, DEFAULT_MAX_BYTES};
pub use db::{Library, OutboxEntry, migrations, outbox_kind};
pub use error::{Error, Result, SourceError};
pub use model::{
    AlbumFingerprint, AlbumRecord, AlbumRow, ArtistRecord, ArtistRow, Counts, Facet, LibraryRecord,
    PlaylistRecord, PlaylistRow, SongRecord, SongRow,
};
pub use query::{AlbumSort, AlbumSortKey, ItemFilter, LibraryFilter, SongSort, SongSortKey};
pub use search::{SearchKind, SearchResults, fts_query};
pub use sync::{
    BACKOFF_UNTIL, CatalogSource, FAILURES, FULL_CURSOR, LAST_FULL, LAST_PLAYLISTS, LAST_PRUNE,
    LAST_SYNC, SCAN_MARKER, SongPage, SourceResult, SyncMode, SyncPhase, SyncProgress, SyncReport,
    Syncer, WATERMARK,
};
