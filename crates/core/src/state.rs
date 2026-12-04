//! The state slices. Each is published as `watch::Receiver<Arc<T>>`.
//!
//! All types serialize to camelCase JSON for the remote server.

use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::Serialize;
use tokio::sync::watch;

use crate::dto::SongInfo;
use crate::queue::{QueueItem, QueueSourceInfo, RepeatMode};
use crate::settings::{PairedDevice, Settings};

/// Milliseconds since the Unix epoch.
pub fn unix_ms_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

/// Whether audio is advancing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PlayStatus {
    /// Audio is playing (or about to, while `buffering`).
    Playing,
    /// Playback is paused.
    Paused,
    /// Nothing is loaded in the engine.
    Stopped,
}

/// A playback position tied to a moment in time, so clients can extrapolate
/// without a stream of ticks.
///
/// The position now is `position_ms + rate * (now - at)`. Local clients use
/// [`PositionAnchor::position_now`]; remote clients use `at_unix_ms`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PositionAnchor {
    /// Position inside the current track at `at`, in milliseconds.
    pub position_ms: u64,
    /// When `position_ms` was true (monotonic; not serialized).
    #[serde(skip, default = "Instant::now")]
    pub at: Instant,
    /// The same moment as wall-clock Unix milliseconds, for remote clients.
    pub at_unix_ms: u64,
    /// Playback rate: `1.0` while playing, `0.0` otherwise.
    pub rate: f32,
}

impl PositionAnchor {
    /// An anchor at `position_ms`, measured now.
    pub fn now(position_ms: u64, rate: f32) -> Self {
        Self {
            position_ms,
            at: Instant::now(),
            at_unix_ms: unix_ms_now(),
            rate,
        }
    }

    /// An anchor measured at `at` (an earlier instant).
    pub fn at_instant(position_ms: u64, at: Instant, rate: f32) -> Self {
        let age = at.elapsed();
        Self {
            position_ms,
            at,
            at_unix_ms: unix_ms_now().saturating_sub(age.as_millis() as u64),
            rate,
        }
    }

    /// The extrapolated position at `now`.
    pub fn position_at(&self, now: Instant) -> Duration {
        let base = Duration::from_millis(self.position_ms);
        if self.rate <= 0.0 {
            return base;
        }
        base + now.saturating_duration_since(self.at).mul_f32(self.rate)
    }

    /// The extrapolated position right now.
    pub fn position_now(&self) -> Duration {
        self.position_at(Instant::now())
    }
}

/// The format of the track being decoded.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioFormat {
    /// Codec name such as `flac`.
    pub codec: String,
    /// File sample rate in Hz.
    pub sample_rate: u32,
    /// Bits per sample, when known.
    pub bit_depth: Option<u32>,
    /// Channel count.
    pub channels: u16,
    /// True when the server transcoded the stream (the fallback path).
    pub transcoded: bool,
}

/// An output device.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OutputInfo {
    /// Id to pass to [`OutputCommand::Select`](crate::OutputCommand::Select).
    pub id: String,
    /// Display name.
    pub name: String,
    /// Whether this is the system default.
    pub is_default: bool,
}

/// The device audio goes to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CurrentOutput {
    /// The selected device id, or `None` for the system default.
    pub device: Option<String>,
    /// The name the device reported when the stream was built.
    pub name: Option<String>,
}

/// Slice: what the player is doing.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackState {
    /// Playing, paused or stopped.
    pub status: PlayStatus,
    /// True while a stream is being opened.
    pub buffering: bool,
    /// Position anchor of the current track.
    pub position: PositionAnchor,
    /// Length of the current track in milliseconds, when known.
    pub duration_ms: Option<u64>,
    /// Volume, 0 to 100.
    pub volume: u8,
    /// Shuffle on or off.
    pub shuffle: bool,
    /// Repeat mode.
    pub repeat: RepeatMode,
    /// The output device.
    pub output: CurrentOutput,
    /// Format of the current track.
    pub format: Option<AudioFormat>,
}

impl Default for PlaybackState {
    fn default() -> Self {
        Self {
            status: PlayStatus::Stopped,
            buffering: false,
            position: PositionAnchor::now(0, 0.0),
            duration_ms: None,
            volume: 100,
            shuffle: false,
            repeat: RepeatMode::Off,
            output: CurrentOutput {
                device: None,
                name: None,
            },
            format: None,
        }
    }
}

/// Slice: the current song.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NowPlaying {
    /// The song, or `None` when the queue has no current item.
    pub song: Option<SongInfo>,
    /// Its cover id (also in `song.cover_id`).
    pub cover_id: Option<String>,
    /// The queue entry that is current.
    pub queue_uid: Option<u64>,
}

/// A queue the server saved (`getPlayQueue`) that the user can pick up.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RestorableQueue {
    /// The saved songs that exist in the local library.
    pub items: Vec<QueueItem>,
    /// Index of the saved current song.
    pub current: Option<usize>,
    /// Saved position inside the current song.
    pub position_ms: u64,
    /// The client that saved it.
    pub changed_by: Option<String>,
}

/// Slice: the play queue.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueState {
    /// Bumped by every change of items or current index.
    pub version: u64,
    /// The songs in natural order.
    pub items: Vec<QueueItem>,
    /// Index of the current item.
    pub current: Option<usize>,
    /// Where the queue came from.
    pub source: Option<QueueSourceInfo>,
    /// The server's saved queue, offered after connecting.
    pub restorable_queue: Option<RestorableQueue>,
}

/// Where a sync is.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum SyncStatus {
    /// No sync is running.
    Idle,
    /// A sync is running.
    #[serde(rename_all = "camelCase")]
    Syncing {
        /// Phase name: `libraries`, `artists`, `albums`, `songs`, `playlists`,
        /// `totals`.
        phase: String,
        /// Items done in this phase.
        done: u64,
        /// Items expected, when known.
        total: Option<u64>,
        /// `full` or `incremental`.
        mode: String,
    },
}

/// A library (music folder) on the server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryInfo {
    /// Library id.
    pub id: i64,
    /// Display name.
    pub name: String,
}

/// Row counts under the active filter.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CountsInfo {
    /// Songs.
    pub songs: i64,
    /// Albums.
    pub albums: i64,
    /// Artists.
    pub artists: i64,
    /// Playlists.
    pub playlists: i64,
}

/// Slice: the local library and its sync.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryState {
    /// Sync progress.
    pub sync: SyncStatus,
    /// When the last successful sync finished (ISO-8601 UTC).
    pub last_synced: Option<String>,
    /// The error of the last sync, cleared by the next success.
    pub error: Option<String>,
    /// Libraries known from the last sync.
    pub libraries: Vec<LibraryInfo>,
    /// The active filter: `None` shows all libraries.
    pub filter: Option<Vec<i64>>,
    /// Counts under the filter.
    pub counts: CountsInfo,
    /// Writes (scrobbles, stars, ratings) waiting to reach the server.
    pub outbox_pending: u32,
}

impl Default for LibraryState {
    fn default() -> Self {
        Self {
            sync: SyncStatus::Idle,
            last_synced: None,
            error: None,
            libraries: Vec::new(),
            filter: None,
            counts: CountsInfo::default(),
            outbox_pending: 0,
        }
    }
}

/// What the connected server offers (a serializable subset of
/// `ndp_navidrome::Capabilities`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerCapabilities {
    /// `/api/v1` exists.
    pub api_v1: bool,
    /// The server speaks OpenSubsonic.
    pub open_subsonic: bool,
    /// The native `/api` can be used (needed for smart playlists).
    pub native_api: bool,
    /// `getLyricsBySongId` exists.
    pub song_lyrics: bool,
    /// API keys are accepted.
    pub api_key_auth: bool,
    /// Server-side transcoding extension.
    pub transcoding: bool,
    /// The API v1 grants module exists, so signed-in devices can be listed
    /// and revoked.
    pub v1_grants: bool,
}

impl From<&ndp_navidrome::Capabilities> for ServerCapabilities {
    fn from(c: &ndp_navidrome::Capabilities) -> Self {
        Self {
            api_v1: c.api_v1,
            open_subsonic: c.open_subsonic,
            native_api: c.native_api,
            song_lyrics: c.song_lyrics,
            api_key_auth: c.api_key_auth,
            transcoding: c.transcoding,
            v1_grants: c.v1_grants,
        }
    }
}

/// Details of a live connection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectedInfo {
    /// Server root URL.
    pub url: String,
    /// Product name, such as `Navidrome`.
    pub server_name: String,
    /// Server version, for display.
    pub server_version: Option<String>,
    /// User name.
    pub user: String,
    /// What the server offers.
    pub capabilities: ServerCapabilities,
}

/// Slice: the server account.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum AccountState {
    /// No account is configured.
    Disconnected,
    /// Probing or logging in.
    #[serde(rename_all = "camelCase")]
    Connecting {
        /// The server being contacted.
        url: String,
    },
    /// Logged in.
    Connected(ConnectedInfo),
    /// An account exists but the server cannot be reached. Core retries with
    /// back-off; the local library keeps working.
    #[serde(rename_all = "camelCase")]
    Offline {
        /// The server URL.
        url: String,
        /// The user name.
        user: String,
        /// Why the last attempt failed.
        message: String,
    },
    /// The account cannot be used until the user acts (bad password, ...).
    #[serde(rename_all = "camelCase")]
    Error {
        /// What went wrong.
        message: String,
        /// The class of error.
        kind: crate::error::ErrorKind,
    },
}

impl AccountState {
    /// The connection details when connected.
    pub fn connected(&self) -> Option<&ConnectedInfo> {
        match self {
            Self::Connected(info) => Some(info),
            _ => None,
        }
    }
}

/// A paired phone, without its token hash.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceInfo {
    /// Core-assigned id.
    pub id: String,
    /// Name the phone gave when pairing.
    pub name: String,
    /// Granted scopes, such as `control`.
    pub scopes: Vec<String>,
    /// When it paired (Unix ms).
    pub paired_at_ms: u64,
    /// When it last made a request (Unix ms), if ever.
    pub last_seen_ms: Option<u64>,
}

impl From<&PairedDevice> for DeviceInfo {
    fn from(d: &PairedDevice) -> Self {
        Self {
            id: d.id.clone(),
            name: d.name.clone(),
            scopes: d.scopes.clone(),
            paired_at_ms: d.paired_at_ms,
            last_seen_ms: d.last_seen_ms,
        }
    }
}

/// Slice: the phone remote.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteState {
    /// Whether the remote server should run.
    pub enabled: bool,
    /// The port it listens on.
    pub port: u16,
    /// Paired devices.
    pub devices: Vec<DeviceInfo>,
}

/// The receiving ends of all slices. Clone freely; each clone tracks changes
/// independently. `watch` receivers need no Tokio context, so a GUI
/// executor can await `changed()`.
#[derive(Clone)]
pub struct StateWatchers {
    /// [`PlaybackState`].
    pub playback: watch::Receiver<Arc<PlaybackState>>,
    /// [`NowPlaying`].
    pub now_playing: watch::Receiver<Arc<NowPlaying>>,
    /// [`QueueState`].
    pub queue: watch::Receiver<Arc<QueueState>>,
    /// [`LibraryState`].
    pub library: watch::Receiver<Arc<LibraryState>>,
    /// [`AccountState`].
    pub account: watch::Receiver<Arc<AccountState>>,
    /// [`Settings`].
    pub settings: watch::Receiver<Arc<Settings>>,
    /// [`RemoteState`].
    pub remote: watch::Receiver<Arc<RemoteState>>,
}

/// All slices at one moment plus the event sequence number they correspond to.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    /// The last event sequence number included in these slices.
    pub seq: u64,
    /// Playback.
    pub playback: Arc<PlaybackState>,
    /// Now playing.
    pub now_playing: Arc<NowPlaying>,
    /// Queue.
    pub queue: Arc<QueueState>,
    /// Library.
    pub library: Arc<LibraryState>,
    /// Account.
    pub account: Arc<AccountState>,
    /// Settings.
    pub settings: Arc<Settings>,
    /// Remote.
    pub remote: Arc<RemoteState>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anchor_extrapolates_only_while_moving() {
        let t0 = Instant::now();
        let moving = PositionAnchor::at_instant(1000, t0, 1.0);
        let at = t0 + Duration::from_secs(2);
        assert_eq!(moving.position_at(at), Duration::from_millis(3000));
        let still = PositionAnchor::at_instant(1000, t0, 0.0);
        assert_eq!(still.position_at(at), Duration::from_millis(1000));
    }

    #[test]
    fn account_state_serializes_with_state_tag() {
        let v = serde_json::to_value(AccountState::Connecting { url: "u".into() }).unwrap();
        assert_eq!(v["state"], "connecting");
        let v = serde_json::to_value(AccountState::Disconnected).unwrap();
        assert_eq!(v["state"], "disconnected");
    }

    #[test]
    fn playback_serializes_camel_case_without_instant() {
        let v = serde_json::to_value(PlaybackState::default()).unwrap();
        assert_eq!(v["status"], "stopped");
        assert!(v["position"]["positionMs"].is_number());
        assert!(v["position"]["atUnixMs"].is_number());
        assert!(v["position"].get("at").is_none());
    }
}
