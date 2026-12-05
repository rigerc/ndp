//! Session library, search and artwork cache.
//!
//! [`Library`] is the in-memory SQLite catalog for one session. The schema (see
//! `SCHEMA.md`) exposes the `smart_songs` view for smart playlist SQL. `core`'s
//! loader fills it from the server; the crate has no network code.

mod artwork;
mod db;
mod error;
mod model;
mod query;
mod search;
mod smart;

pub use artwork::{ArtworkCache, DEFAULT_MAX_BYTES};
pub use db::Library;
pub use error::{Error, Result};
pub use model::{
    AlbumRecord, AlbumRow, ArtistRecord, ArtistRow, Counts, Facet, LibraryRecord, PlaylistRecord,
    PlaylistRow, SongFlags, SongRecord, SongRow,
};
pub use query::{
    AlbumShelf, AlbumSort, AlbumSortKey, ItemFilter, LibraryFilter, SongSort, SongSortKey,
};
pub use search::{SearchKind, SearchResults, fts_query};
