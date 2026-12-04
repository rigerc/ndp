//! JSON schemas of everything the phone sends and receives.
//!
//! Core's state and event types are `Serialize`-only and carry no OpenAPI
//! metadata, so this module mirrors their wire shape with `ToSchema`
//! types. Handlers serialise the real core values; the mirrors exist for the
//! generated spec and are checked against real core output by the tests
//! (`tests/schema_conformance.rs`), so the two cannot drift silently.
//!
//! # Open enums
//!
//! Every enumeration in this API is **open**: a later `v1` release may add
//! values. Clients must treat an unknown value as "something I do not
//! understand" and ignore it (or show a neutral fallback) instead of failing.
//! This covers `repeat`, `status`, `kind`, event `type`, queue patch `op`,
//! sync `status`, problem `type` and scope names.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::ToSchema;

// ---- errors ----------------------------------------------------------------

/// An RFC 9457 problem document, served as `application/problem+json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Problem {
    /// A URI naming the kind of problem, such as
    /// `urn:segue:problem:notFound`. Open: clients ignore unknown values and
    /// fall back to `status`.
    #[serde(rename = "type")]
    #[schema(example = "urn:segue:problem:notFound")]
    pub r#type: String,
    /// A short, stable, human-readable summary.
    #[schema(example = "Not found")]
    pub title: String,
    /// The HTTP status code.
    #[schema(example = 404)]
    pub status: u16,
    /// Details about this occurrence, for logs and developers.
    pub detail: Option<String>,
    /// For rate limiting (429): seconds until the next attempt may succeed.
    pub retry_after_seconds: Option<u64>,
    /// For smart playlist rules that fail validation: every problem found,
    /// with the place in the rules and a sentence for the user. Absent for
    /// other problems.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issues: Option<Vec<ProblemIssue>>,
}

/// One thing wrong with submitted smart playlist rules.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ProblemIssue {
    /// Where it is, such as `all[1].any[0]` or `limitPercent`.
    #[schema(example = "all[0]")]
    pub path: String,
    /// What is wrong, in a sentence for the user.
    pub message: String,
}

// ---- server ------------------------------------------------------------------

/// Who this desktop is.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DesktopInfo {
    /// The name shown to the user and advertised over mDNS.
    pub name: String,
    /// A stable random id of this desktop installation (also the `id` TXT
    /// record of the mDNS advertisement).
    pub id: String,
}

/// Optional features of this desktop. Booleans only grow within `v1`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Features {
    /// `GET /songs/{id}/lyrics` is served.
    pub lyrics: bool,
    /// `GET /playlists/{id}` returns the rules of smart playlists.
    pub smart_playlists_read_only: bool,
    /// `GET /outputs` and `PUT /outputs/current` are served.
    pub outputs: bool,
    /// `GET /artwork/{id}` is served.
    pub artwork: bool,
    /// The events WebSocket is served.
    pub events: bool,
    /// Smart playlists can be created, changed and deleted
    /// (`/smart/fields`, `/smart/preview`, `POST /playlists`,
    /// `PUT` and `DELETE /playlists/{id}`). Saving still needs the desktop's
    /// server to allow it; see problem type `nativeApiUnavailable`.
    pub smart_playlist_editing: bool,
}

/// What this desktop supports. Public: no token needed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Capabilities {
    /// The API version, `1` for everything under `/remote/v1`.
    pub api_version: u32,
    /// The Segue version of the desktop app.
    pub app_version: String,
    /// The desktop.
    pub desktop: DesktopInfo,
    /// Scope names this server knows. Open.
    pub scopes: Vec<String>,
    /// Optional features.
    pub features: Features,
}

// ---- pairing -------------------------------------------------------------------

/// Body of `POST /pair`. Send either `code` (over the pinned TLS connection,
/// the QR path) or `proof` and `nonce` (the typed-code path).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PairRequest {
    /// A name for this phone, shown in the desktop's device list (1 to 64
    /// characters).
    #[schema(example = "Pixel 9")]
    pub device_name: String,
    /// The six-digit code, digits only. QR path.
    #[schema(example = "482913")]
    pub code: Option<String>,
    /// Lower-case hex of `HMAC-SHA256(key = code, msg = fingerprint || nonce)`,
    /// where `fingerprint` is the lower-case hex SHA-256 of the certificate the
    /// phone actually saw (from mDNS or its own TLS session) and `code` and
    /// `nonce` are used as their UTF-8 text. Typed-code path.
    pub proof: Option<String>,
    /// A random string (8 to 128 characters) chosen by the phone. Required
    /// with `proof`.
    pub nonce: Option<String>,
}

/// The result of a successful pairing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PairResponse {
    /// The device token: 32 random bytes, base64url without padding. Send it as
    /// `Authorization: Bearer <token>`. Shown once; the desktop keeps only its
    /// SHA-256.
    pub token: String,
    /// The id of this device in the desktop's list.
    pub device_id: String,
    /// The granted scopes. Open.
    pub scopes: Vec<String>,
    /// The desktop that issued the token.
    pub desktop: DesktopInfo,
}

// ---- state mirrors -----------------------------------------------------------------

/// Whether audio is advancing. Open enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub enum PlayStatus {
    /// Playing, or about to (see `buffering`).
    Playing,
    /// Paused.
    Paused,
    /// Nothing loaded.
    Stopped,
}

/// What happens at the end of a track or of the queue. Open enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub enum RepeatMode {
    /// Stop after the last track.
    Off,
    /// Start over after the last track.
    All,
    /// Repeat the current track.
    One,
}

/// A playback position tied to a moment, so clients can extrapolate: the
/// position now is `positionMs + rate * (now - atUnixMs)`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PositionAnchor {
    /// Position in the current track at `atUnixMs`, in milliseconds.
    pub position_ms: u64,
    /// The desktop's wall clock at that moment, Unix milliseconds.
    pub at_unix_ms: u64,
    /// `1.0` while playing, `0.0` otherwise.
    pub rate: f32,
}

/// The selected audio output.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CurrentOutput {
    /// Device id; `null` is the system default.
    pub device: Option<String>,
    /// Display name, when known.
    pub name: Option<String>,
}

/// Format of the playing track.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AudioFormat {
    /// Codec name such as `flac`.
    pub codec: String,
    /// Sample rate in Hz.
    pub sample_rate: u32,
    /// Bit depth, when the codec has one.
    pub bit_depth: Option<u32>,
    /// Channel count.
    pub channels: u16,
    /// Whether the server transcoded it.
    pub transcoded: bool,
}

/// What the player is doing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackState {
    /// Playing, paused or stopped.
    pub status: PlayStatus,
    /// True while a stream is being opened.
    pub buffering: bool,
    /// Where in the track we are.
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

/// A song.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SongInfo {
    /// Server song id.
    pub id: String,
    /// Title.
    pub title: String,
    /// Album name.
    pub album: Option<String>,
    /// Album id.
    pub album_id: Option<String>,
    /// Artist name.
    pub artist: Option<String>,
    /// Artist id.
    pub artist_id: Option<String>,
    /// Album artist name.
    pub album_artist: Option<String>,
    /// Genre.
    pub genre: Option<String>,
    /// Track number.
    pub track: Option<i64>,
    /// Disc number.
    pub disc: Option<i64>,
    /// Year.
    pub year: Option<i64>,
    /// Length in milliseconds.
    pub duration_ms: Option<u64>,
    /// File suffix such as `flac`.
    pub suffix: Option<String>,
    /// Bitrate in kbit/s.
    pub bitrate: Option<i64>,
    /// Bit depth.
    pub bit_depth: Option<i64>,
    /// Sample rate in Hz.
    pub sample_rate: Option<i64>,
    /// Channel count.
    pub channels: Option<i64>,
    /// Id for `GET /artwork/{id}`.
    pub cover_id: Option<String>,
    /// Rating 0 to 5.
    pub rating: i64,
    /// Whether the song is loved.
    pub loved: bool,
    /// Number of plays.
    pub play_count: i64,
}

/// An album in a list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AlbumInfo {
    /// Server album id.
    pub id: String,
    /// Album name.
    pub name: String,
    /// Artist name.
    pub artist: Option<String>,
    /// Artist id.
    pub artist_id: Option<String>,
    /// Release year.
    pub year: Option<i64>,
    /// Genre.
    pub genre: Option<String>,
    /// Number of songs.
    pub song_count: i64,
    /// Total length in milliseconds.
    pub duration_ms: u64,
    /// Id for `GET /artwork/{id}`.
    pub cover_id: Option<String>,
    /// Rating 0 to 5.
    pub rating: i64,
    /// Whether the album is loved.
    pub loved: bool,
}

/// An artist in a list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ArtistInfo {
    /// Server artist id.
    pub id: String,
    /// Name.
    pub name: String,
    /// Id for `GET /artwork/{id}`.
    pub cover_id: Option<String>,
    /// Number of albums.
    pub album_count: i64,
    /// Number of songs.
    pub song_count: i64,
    /// Whether the artist is loved.
    pub loved: bool,
}

/// A playlist in a list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistInfo {
    /// Server playlist id.
    pub id: String,
    /// Name.
    pub name: String,
    /// Visible to other users.
    pub public: bool,
    /// Owner user name.
    pub owner: Option<String>,
    /// Number of songs.
    pub song_count: i64,
    /// Total length in milliseconds.
    pub duration_ms: u64,
    /// Whether the playlist is made of rules.
    pub smart: bool,
}

/// The current song. `song` is `null` when the queue has no current item.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct NowPlaying {
    /// The song.
    pub song: Option<SongInfo>,
    /// Its cover id.
    pub cover_id: Option<String>,
    /// The `uid` of the queue entry being played.
    pub queue_uid: Option<u64>,
}

/// One entry of the queue. `uid` identifies the entry, not the song.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct QueueItem {
    /// Unique id of this entry; stable while it stays in the queue.
    pub uid: u64,
    /// Server song id.
    pub song_id: String,
    /// Title.
    pub title: String,
    /// Artist name.
    pub artist: Option<String>,
    /// Album name.
    pub album: Option<String>,
    /// Id for `GET /artwork/{id}`.
    pub cover_id: Option<String>,
    /// Length in milliseconds.
    pub duration_ms: Option<u64>,
}

/// What kind of thing filled the queue. Open enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub enum SourceKind {
    /// An album.
    Album,
    /// A playlist.
    Playlist,
    /// A smart playlist.
    SmartPlaylist,
    /// An explicit list, such as search results.
    Songs,
    /// All songs of an artist.
    Artist,
    /// A queue restored from the server or the last session.
    Restored,
}

/// Where the queue came from, for a "Playing from ..." line.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct QueueSourceInfo {
    /// The kind of source.
    pub kind: SourceKind,
    /// Its id, when it has one.
    pub id: Option<String>,
    /// Its display name, when known.
    pub name: Option<String>,
}

/// A queue saved on the Navidrome server that could be restored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RestorableQueue {
    /// The saved entries.
    pub items: Vec<QueueItem>,
    /// Index of the current entry.
    pub current: Option<usize>,
    /// Position in the current track, milliseconds.
    pub position_ms: u64,
    /// Which client saved it.
    pub changed_by: Option<String>,
}

/// The queue. `version` rises with every change; a client that sees a gap in
/// versions refetches.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct QueueState {
    /// Version of this state.
    pub version: u64,
    /// The entries in natural (unshuffled) order.
    pub items: Vec<QueueItem>,
    /// Index of the current entry.
    pub current: Option<usize>,
    /// Where the queue came from.
    pub source: Option<QueueSourceInfo>,
    /// A restorable server queue, when one is offered.
    pub restorable_queue: Option<RestorableQueue>,
}

/// A library (music folder) on the server.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LibraryInfo {
    /// Library id.
    pub id: i64,
    /// Name.
    pub name: String,
}

/// Row counts of the desktop's library copy.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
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

/// Where a library sync is. Tagged by `status`. Open enum.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum SyncStatus {
    /// No sync is running.
    Idle,
    /// A sync is running.
    #[serde(rename_all = "camelCase")]
    Syncing {
        /// Phase name: `libraries`, `albums`, `songs`, `prune`, `playlists`.
        phase: String,
        /// Items done in this phase.
        done: u64,
        /// Items expected, when known.
        total: Option<u64>,
        /// `full` or `incremental`.
        mode: String,
    },
}

/// The desktop's library state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LibraryState {
    /// Sync progress.
    pub sync: SyncStatus,
    /// When the last sync finished (ISO-8601).
    pub last_synced: Option<String>,
    /// The last sync error, when it failed.
    pub error: Option<String>,
    /// Libraries on the server.
    pub libraries: Vec<LibraryInfo>,
    /// Library ids the desktop currently shows; `null` is all.
    pub filter: Option<Vec<i64>>,
    /// Row counts.
    pub counts: CountsInfo,
    /// Loves, ratings and scrobbles waiting to reach the server.
    pub outbox_pending: u32,
}

/// Everything at one sequence number: the body of `GET /state` and the
/// `snapshot` WebSocket message. The desktop's account, settings and device
/// list are never included.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    /// The sequence number of the last event this snapshot includes.
    pub seq: u64,
    /// Playback.
    pub playback: PlaybackState,
    /// The current song.
    pub now_playing: NowPlaying,
    /// The queue.
    pub queue: QueueState,
    /// Library state.
    pub library: LibraryState,
    /// Whether the desktop is signed in to its Navidrome server right now.
    pub server_connected: bool,
}

// ---- events --------------------------------------------------------------------------

/// A change to the queue, tagged by `op`. Open enum: for an unknown `op`,
/// refetch `GET /queue`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(tag = "op", rename_all = "camelCase")]
pub enum QueuePatch {
    /// The whole queue was replaced.
    Reset {
        /// The new entries.
        items: Vec<QueueItem>,
        /// The new current index.
        current: Option<usize>,
    },
    /// Entries were inserted at `index`.
    Insert {
        /// Index of the first new entry.
        index: usize,
        /// The new entries.
        items: Vec<QueueItem>,
        /// Current index after the change.
        current: Option<usize>,
    },
    /// The entry at `index` was removed.
    Remove {
        /// The removed index.
        index: usize,
        /// Current index after the change.
        current: Option<usize>,
    },
    /// An entry moved.
    Move {
        /// Where it was.
        from: usize,
        /// Where it is now.
        to: usize,
        /// Current index after the change.
        current: Option<usize>,
    },
    /// Only the current index changed.
    Current {
        /// The new current index.
        index: Option<usize>,
    },
    /// The source or restorable queue changed; refetch `GET /queue`.
    Meta,
}

/// The payload of a `queue` event.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct QueueChange {
    /// The queue version after `patch`.
    pub version: u64,
    /// The change.
    pub patch: QueuePatch,
}

/// A change in the library or its playlists, tagged by `type`. Open enum.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum LibraryEvent {
    /// A sync began.
    #[serde(rename_all = "camelCase")]
    SyncStarted {
        /// `full` or `incremental`.
        mode: String,
    },
    /// A sync advanced.
    #[serde(rename_all = "camelCase")]
    SyncProgress {
        /// Current phase.
        phase: String,
        /// Items done in this phase.
        done: u64,
        /// Items expected, when known.
        total: Option<u64>,
    },
    /// A sync ended.
    #[serde(rename_all = "camelCase")]
    SyncFinished {
        /// Whether it succeeded.
        ok: bool,
        /// The mode that ran.
        mode: String,
        /// Songs written.
        songs: u64,
        /// Albums written.
        albums: u64,
        /// Songs marked missing.
        pruned: u64,
        /// The error message when it failed.
        error: Option<String>,
    },
    /// Playlists were created, changed or deleted: refetch `GET /playlists`.
    PlaylistsChanged,
    /// A song's rating, love or play count changed.
    #[serde(rename_all = "camelCase")]
    SongChanged {
        /// The song id.
        id: String,
    },
    /// The desktop's library filter changed: refetch lists.
    FilterChanged,
}

macro_rules! event_message {
    ($(#[$meta:meta])* $name:ident, $kind:literal, $data:ty) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
        #[serde(rename_all = "camelCase")]
        pub struct $name {
            /// Sequence number: rises with every desktop event. The phone sees
            /// gaps, because internal events are not forwarded.
            pub seq: u64,
            /// The message kind: a fixed string for this message type.
            #[schema(example = $kind)]
            pub r#type: String,
            /// The payload.
            pub data: $data,
        }
    };
}

event_message!(
    /// WebSocket message: playback changed. Sent only on change (play, pause,
    /// seek, track change, volume, modes), never per tick: extrapolate from
    /// the position anchor.
    PlaybackEvent,
    "playback",
    PlaybackState
);
event_message!(
    /// WebSocket message: the current song changed or its data was updated.
    NowPlayingEvent,
    "nowPlaying",
    NowPlaying
);
event_message!(
    /// WebSocket message: the queue changed.
    QueueEvent,
    "queue",
    QueueChange
);
event_message!(
    /// WebSocket message: a library or playlist change.
    LibraryMessage,
    "library",
    LibraryEvent
);

/// WebSocket message: the full state. Sent first on a fresh connection, when
/// `since` is too old, and after the server dropped events for a slow client.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotMessage {
    /// Same as `data.seq`.
    pub seq: u64,
    /// Always the string `snapshot`.
    pub r#type: String,
    /// The state.
    pub data: Snapshot,
}

/// Every message the events WebSocket sends, discriminated by `type`. Open
/// enum: ignore messages whose `type` you do not know (their `seq` is still
/// valid). Messages are JSON text frames.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(untagged)]
#[schema(discriminator(
    property_name = "type",
    mapping(
        ("snapshot" = "#/components/schemas/SnapshotMessage"),
        ("playback" = "#/components/schemas/PlaybackEvent"),
        ("nowPlaying" = "#/components/schemas/NowPlayingEvent"),
        ("queue" = "#/components/schemas/QueueEvent"),
        ("library" = "#/components/schemas/LibraryMessage"),
    )
))]
#[allow(clippy::large_enum_variant)] // a schema type; never held in bulk
pub enum WsMessage {
    Snapshot(SnapshotMessage),
    Playback(PlaybackEvent),
    NowPlaying(NowPlayingEvent),
    Queue(QueueEvent),
    Library(LibraryMessage),
}

// ---- requests ---------------------------------------------------------------------------

/// Body of `POST /player/seek`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SeekRequest {
    /// Target position in milliseconds.
    pub position_ms: u64,
}

/// Body of `PUT /player/volume`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct VolumeRequest {
    /// 0 to 100.
    #[schema(minimum = 0, maximum = 100)]
    pub volume: u8,
}

/// Body of `PUT /player/mode`. Set at least one field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ModeRequest {
    /// Turn shuffle on or off.
    pub shuffle: Option<bool>,
    /// Set the repeat mode.
    pub repeat: Option<RepeatMode>,
}

/// What to queue, tagged by `type`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum QueueSource {
    /// All songs of an album.
    Album {
        /// Album id.
        id: String,
    },
    /// A playlist.
    Playlist {
        /// Playlist id.
        id: String,
    },
    /// A smart playlist; the desktop evaluates its rules.
    SmartPlaylist {
        /// Playlist id.
        id: String,
    },
    /// All songs of an artist, album by album.
    Artist {
        /// Artist id.
        id: String,
    },
    /// An explicit list, such as search results.
    Songs {
        /// Song ids in play order (1 to 5000).
        ids: Vec<String>,
        /// A name for the "Playing from" line.
        name: Option<String>,
    },
}

/// Where `POST /queue/items` puts the songs. Open enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub enum QueuePosition {
    /// After the current item.
    Next,
    /// At the end.
    Last,
}

/// Body of `POST /queue/items`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AddToQueueRequest {
    /// What to add.
    pub source: QueueSource,
    /// Where to add it.
    pub position: QueuePosition,
}

/// Body of `POST /queue/move`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct MoveRequest {
    /// Where the entry is.
    pub from: usize,
    /// Where it should end up.
    pub to: usize,
}

/// Body of `POST /queue/replace`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReplaceQueueRequest {
    /// What to queue.
    pub source: QueueSource,
    /// Index of the song to start with. Default 0.
    pub start_index: Option<usize>,
    /// Start playing right away. Default true.
    pub play: Option<bool>,
}

/// Body of `POST /queue/jump`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct JumpRequest {
    /// Index of the entry to play.
    pub index: usize,
}

/// Body of `POST /songs/{id}/love`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LoveRequest {
    /// Love (`true`) or unlove (`false`).
    pub loved: bool,
}

/// Body of `PUT /songs/{id}/rating`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RatingRequest {
    /// 0 clears the rating; 1 to 5 sets it.
    #[schema(minimum = 0, maximum = 5)]
    pub rating: u8,
}

/// Body of `PUT /outputs/current`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SelectOutputRequest {
    /// An id from `GET /outputs`; `null` selects the system default.
    pub device: Option<String>,
}

// ---- responses ----------------------------------------------------------------------------

/// One audio output device.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct OutputInfo {
    /// Id for `PUT /outputs/current`.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Whether it is the system default.
    pub is_default: bool,
}

/// Body of `GET /outputs`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct OutputsResponse {
    /// The selected output.
    pub current: CurrentOutput,
    /// The devices the desktop can play on.
    pub devices: Vec<OutputInfo>,
}

/// Search hits grouped by kind, best first.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SearchResponse {
    /// Matching songs.
    pub songs: Vec<SongInfo>,
    /// Matching albums.
    pub albums: Vec<AlbumInfo>,
    /// Matching artists.
    pub artists: Vec<ArtistInfo>,
    /// Matching playlists.
    pub playlists: Vec<PlaylistInfo>,
}

/// A page of albums.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AlbumPage {
    /// The albums of this page.
    pub items: Vec<AlbumInfo>,
    /// How many albums match in total.
    pub total: u64,
    /// Offset of this page.
    pub offset: u32,
    /// The limit used.
    pub limit: u32,
}

/// A page of artists.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ArtistPage {
    /// The artists of this page.
    pub items: Vec<ArtistInfo>,
    /// How many artists exist in total.
    pub total: u64,
    /// Offset of this page.
    pub offset: u32,
    /// The limit used.
    pub limit: u32,
}

/// Body of `GET /library/albums/{id}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AlbumDetail {
    /// The album.
    pub album: AlbumInfo,
    /// Its songs in disc and track order.
    pub songs: Vec<SongInfo>,
}

/// Body of `GET /library/artists/{id}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ArtistDetail {
    /// The artist.
    pub artist: ArtistInfo,
    /// Their albums, newest release first.
    pub albums: Vec<AlbumInfo>,
}

/// Body of `GET /playlists`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistList {
    /// All playlists, by name.
    pub items: Vec<PlaylistInfo>,
}

/// Body of `GET /playlists/{id}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistDetail {
    /// The playlist.
    pub playlist: PlaylistInfo,
    /// Its songs in order, as last synced.
    pub songs: Vec<SongInfo>,
    /// Whether this is a smart playlist. `false` when the desktop cannot tell
    /// (see `features.smartPlaylistsReadOnly`).
    pub smart: bool,
    /// The smart playlist's rules, exactly as Navidrome stores them (a JSON
    /// object with `all` or `any`, `sort`, `order`, `limit`). Read-only on
    /// the phone in v1. `null` for regular playlists.
    #[schema(value_type = Option<Object>)]
    pub rules: Option<Value>,
}

/// One line of lyrics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LyricLine {
    /// When the line starts, milliseconds; `null` for unsynced lyrics.
    pub start_ms: Option<u64>,
    /// The text.
    pub text: String,
}

/// Lyrics of a song.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Lyrics {
    /// True when every line has a start time.
    pub synced: bool,
    /// The lines in order.
    pub lines: Vec<LyricLine>,
}

// ---- smart playlist editing ----------------------------------------------------

/// One field smart playlist rules can use.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SmartField {
    /// The name used in rules, lower case.
    #[schema(example = "genre")]
    pub name: String,
    /// The name to show.
    #[schema(example = "Genre")]
    pub label: String,
    /// The picker group to list it under. Open. Fields of one group are
    /// adjacent; groups come in picker order.
    #[schema(example = "Track")]
    pub group: String,
    /// The kind of value: `text`, `number`, `date`, `boolean`, `rating` or
    /// `playlist`. Open; treat unknown values like `text`.
    #[schema(example = "text")]
    pub value_type: String,
}

/// A starting point for a new smart playlist.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SmartTemplate {
    /// A stable id.
    #[schema(example = "recentlyAdded")]
    pub id: String,
    /// The name to show.
    pub name: String,
    /// Its rules.
    #[schema(value_type = Object)]
    pub criteria: Value,
}

/// Body of `GET /smart/fields`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SmartCatalog {
    /// Every field Segue knows, in picker order. Rules may also use custom
    /// tag names, which count as text.
    pub fields: Vec<SmartField>,
    /// For each value type, the operators to offer (`is`, `contains`,
    /// `inTheRange`, ...). Open.
    pub operators: std::collections::BTreeMap<String, Vec<String>>,
    /// Starting points.
    pub templates: Vec<SmartTemplate>,
}

/// Body of `POST /smart/preview`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SmartPreviewRequest {
    /// The rules, as Navidrome stores them: an object with `all` or `any`,
    /// and optionally `sort`, `order`, `limit` or `limitPercent`.
    #[schema(value_type = Object)]
    pub criteria: Value,
}

/// Body of the answer to `POST /smart/preview`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SmartPreview {
    /// How many songs in the desktop's copy of the library match.
    pub count: i64,
    /// The first matches (at most 50), in the rules' sort order.
    pub songs: Vec<SongInfo>,
}

/// Body of `POST /playlists`: a new smart playlist.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateSmartPlaylist {
    /// The name (not empty).
    pub name: String,
    /// A description.
    pub comment: Option<String>,
    /// Whether other users of the server can see it.
    pub public: bool,
    /// The rules; see [`SmartPreviewRequest::criteria`].
    #[schema(value_type = Object)]
    pub criteria: Value,
}

/// Body of `PUT /playlists/{id}`: only the fields that are present change.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSmartPlaylist {
    /// A new name (not empty).
    pub name: Option<String>,
    /// A new description.
    pub comment: Option<String>,
    /// New visibility.
    pub public: Option<bool>,
    /// New rules.
    #[schema(value_type = Option<Object>)]
    pub criteria: Option<Value>,
}

/// Body of the answer to `POST /playlists`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreatedPlaylist {
    /// The new playlist's id.
    pub id: String,
}
