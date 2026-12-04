//! Error type for the library crate.

/// A boxed error returned by a [`CatalogSource`](crate::CatalogSource).
pub type SourceError = Box<dyn std::error::Error + Send + Sync>;

/// Everything that can go wrong in `ndp-library`.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// SQLite reported an error.
    #[error("database error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    /// A schema migration failed.
    #[error("migration error: {0}")]
    Migration(#[from] rusqlite_migration::Error),
    /// A filesystem operation failed.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    /// An image could not be decoded or encoded.
    #[error("image error: {0}")]
    Image(#[from] image::ImageError),
    /// A JSON payload could not be encoded or decoded.
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    /// The catalog source failed.
    #[error("catalog source error: {0}")]
    Source(#[source] SourceError),
    /// The sync was cancelled by the caller.
    #[error("sync cancelled")]
    Cancelled,
    /// The requested item does not exist.
    #[error("not found: {0}")]
    NotFound(String),
    /// Smart playlist criteria use something that cannot be evaluated locally.
    #[error(transparent)]
    Unsupported(#[from] ndp_smart::Unsupported),
    /// The caller supplied an invalid argument.
    #[error("invalid argument: {0}")]
    Invalid(String),
}

/// Result alias for this crate.
pub type Result<T, E = Error> = std::result::Result<T, E>;
