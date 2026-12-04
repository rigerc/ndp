//! Platform integration: OS keychain storage, media controls and app
//! directories.
//!
//! This crate has no dependency on GPUI or on any other workspace crate. It
//! exposes plain types; the app wires them to the player core.

pub mod dirs;
pub mod media;
pub mod secrets;
pub mod update;

pub use dirs::AppDirs;
pub use media::{MediaAction, MediaConfig, MediaControls, MediaMetadata, MediaPlayback};
pub use secrets::KeyringStore;
pub use update::ReleaseInfo;

/// Everything that can go wrong in `ndp-platform`.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The OS credential store failed.
    #[error("credential store error: {0}")]
    Keyring(#[from] keyring::Error),
    /// The OS media controls failed.
    #[error("media controls error: {0}")]
    Media(#[from] souvlaki::Error),
    /// A filesystem operation failed.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    /// The update check could not reach GitHub or got an unusable answer.
    #[error("update check failed: {0}")]
    Update(String),
    /// The platform has no home directory to derive paths from.
    #[error("no home directory available")]
    NoHome,
}

/// Result alias for this crate.
pub type Result<T, E = Error> = std::result::Result<T, E>;
