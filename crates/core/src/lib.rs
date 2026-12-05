//! Shared application state and commands for desktop and remote clients.
//!
//! `ndp-core` is the GPUI-free backbone of Segue. The desktop app and the
//! phone-remote server are thin clients of one [`CoreHandle`]:
//!
//! * **Commands** go in: [`Command`] and its sub-enums, sent with
//!   [`CoreHandle::send`] (async), [`CoreHandle::dispatch`] (fire and forget)
//!   or [`CoreHandle::send_blocking`].
//! * **State** comes out as seven slices, each a
//!   `tokio::sync::watch::Receiver<Arc<T>>` in [`StateWatchers`]:
//!   [`PlaybackState`], [`NowPlaying`], [`QueueState`], [`LibraryState`],
//!   [`AccountState`], [`Settings`], [`RemoteState`].
//! * **Events** say what changed: [`SeqEvent`]s with a sequence number, from
//!   [`CoreHandle::subscribe`]. The last 512 are kept, so
//!   [`CoreHandle::events_since`] serves a reconnecting remote client, and
//!   [`CoreHandle::snapshot`] returns every slice at one sequence number.
//! * **Reads**: [`CoreHandle::library`] for direct queries,
//!   [`CoreHandle::artwork`], [`CoreHandle::lyrics`],
//!   [`CoreHandle::smart_preview`].
//!
//! # Threads
//!
//! [`Core::start`] builds its own multi-thread Tokio runtime. The caller
//! needs none, and every future and receiver the handle returns works on any
//! executor (the `watch` and `broadcast` receivers need no Tokio context to
//! be awaited).
//!
//! # Moving parts
//!
//! * `controller`: owns the [`QueueModel`] and the audio engine; gapless
//!   pre-loading, transcode fallback, scrobble tracking, queue saving.
//! * `load`: fills the session library from the server, paged and retried.
//! * `account`: sign-in, reconnect, secrets (see its docs for the auth
//!   caveats).
//! * [`PersistedSettings`]: settings and paired devices as JSON, written
//!   atomically.

mod account;
mod command;
mod controller;
mod core;
mod ctx;
mod dto;
mod error;
mod events;
mod load;
mod queue;
mod read;
mod resolve;
mod scrobble;
mod secrets;
mod session;
mod settings;
mod source;
mod state;
#[cfg(test)]
mod test_support;

pub use command::{
    AccountCommand, Command, LibraryCommand, NewDevice, OutputCommand, PlayerCommand,
    PlaylistCommand, QueueCommand, QueueSource, RemoteCommand, Reply, SettingsCommand, SongCommand,
};
pub use core::{Core, CoreConfig, CoreHandle};
pub use dto::{AlbumInfo, ArtistInfo, GrantInfo, PlaylistInfo, SongInfo};
pub use error::{CoreError, ErrorKind, Result};
pub use events::{Event, EventLog, Gap, Hub, LibraryEvent, RING_CAPACITY, SeqEvent};
pub use queue::{
    Change as QueueChange, QueueItem, QueueModel, QueuePatch, QueueSourceInfo, RepeatMode,
    SourceKind,
};
pub use read::{Artwork, LyricLine, Lyrics, SmartPreview};
pub use scrobble::{
    MAX_THRESHOLD as SCROBBLE_MAX_THRESHOLD, ScrobbleTracker, threshold as scrobble_threshold,
};
pub use secrets::{MemorySecretStore, SecretStore, account_key};
pub use settings::{
    Accent, AccountRecord, AppearanceSettings, AuthKind, BackgroundTone, DEFAULT_REMOTE_PORT,
    DENSITY_RANGE, Density, GAP_RANGE, HEIGHT_RANGE, HomeSection, HomeSectionSetting,
    OPACITY_RANGE, PairedDevice, PersistedSettings, PlayerBarAppearance, RemoteSettings,
    ReplayGainSetting, SETTINGS_FILE, Settings, WaveStyle, WaveformSettings, default_home_sections,
    default_song_columns,
};
pub use state::{
    AccountState, AudioFormat, ConnectedInfo, CountsInfo, CurrentOutput, DeviceInfo, LibraryInfo,
    LibraryState, LoadStatus, NowPlaying, OutputInfo, PlayStatus, PlaybackState, PositionAnchor,
    QueueState, RemoteState, RestorableQueue, ServerCapabilities, Snapshot, StateWatchers,
    unix_ms_now,
};
