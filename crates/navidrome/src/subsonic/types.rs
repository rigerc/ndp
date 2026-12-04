//! Typed results of the Subsonic and OpenSubsonic calls.
//!
//! Every field is optional or defaulted, and unknown fields are ignored, so a
//! server that adds or drops fields never breaks decoding. Timestamps are kept
//! as the RFC 3339 strings the server sent.

use serde::{Deserialize, Serialize};

use crate::util::{opt_string_or_number, string_or_number};

/// ReplayGain values from the file tags. Gains are in dB.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ReplayGain {
    /// Track gain in dB.
    pub track_gain: Option<f64>,
    /// Album gain in dB.
    pub album_gain: Option<f64>,
    /// Track peak, 1.0 being full scale.
    pub track_peak: Option<f64>,
    /// Album peak, 1.0 being full scale.
    pub album_peak: Option<f64>,
    /// Gain applied by the base encoder, in dB.
    pub base_gain: Option<f64>,
    /// Gain that avoids clipping, in dB.
    pub fallback_gain: Option<f64>,
}

/// A genre attached to a song or album.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct ItemGenre {
    /// The genre name.
    pub name: String,
}

/// An artist reference on a song or album.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct ArtistRef {
    /// The artist id.
    #[serde(deserialize_with = "string_or_number")]
    pub id: String,
    /// The artist name.
    pub name: String,
}

/// A song (a `child` in Subsonic terms).
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Song {
    /// The song id.
    #[serde(deserialize_with = "string_or_number")]
    pub id: String,
    /// The song title.
    pub title: String,
    /// The album name.
    pub album: Option<String>,
    /// The album id.
    #[serde(deserialize_with = "opt_string_or_number")]
    pub album_id: Option<String>,
    /// The track artist.
    pub artist: Option<String>,
    /// The track artist id.
    #[serde(deserialize_with = "opt_string_or_number")]
    pub artist_id: Option<String>,
    /// All artists as one display string.
    pub display_artist: Option<String>,
    /// Album artists as one display string.
    pub display_album_artist: Option<String>,
    /// Track number on the disc.
    pub track: Option<u32>,
    /// Disc number.
    pub disc_number: Option<u32>,
    /// Release year.
    pub year: Option<u32>,
    /// Primary genre.
    pub genre: Option<String>,
    /// All genres.
    pub genres: Vec<ItemGenre>,
    /// Id to pass to `getCoverArt`.
    #[serde(deserialize_with = "opt_string_or_number")]
    pub cover_art: Option<String>,
    /// File size in bytes.
    pub size: Option<u64>,
    /// MIME type of the original file.
    pub content_type: Option<String>,
    /// File extension without the dot, such as `flac`.
    pub suffix: Option<String>,
    /// Duration in seconds.
    pub duration: Option<u32>,
    /// Bit rate in kbit/s.
    pub bit_rate: Option<u32>,
    /// Bit depth. Zero or absent for lossy formats.
    pub bit_depth: Option<u32>,
    /// Sampling rate in Hz.
    pub sampling_rate: Option<u32>,
    /// Number of channels.
    pub channel_count: Option<u32>,
    /// Path inside the music folder.
    pub path: Option<String>,
    /// When the file was added, RFC 3339.
    pub created: Option<String>,
    /// When the user starred it, RFC 3339. Absent when not starred.
    pub starred: Option<String>,
    /// When it was last played, RFC 3339.
    pub played: Option<String>,
    /// How often the user played it.
    pub play_count: Option<u64>,
    /// The user's rating from 1 to 5. Zero or absent when unrated.
    pub user_rating: Option<u8>,
    /// Average rating of all users.
    pub average_rating: Option<f64>,
    /// ReplayGain from the tags.
    pub replay_gain: Option<ReplayGain>,
    /// Beats per minute.
    pub bpm: Option<u32>,
    /// The comment tag.
    pub comment: Option<String>,
    /// MusicBrainz recording id.
    pub music_brainz_id: Option<String>,
    /// Sort name for ordering.
    pub sort_name: Option<String>,
}

impl Song {
    /// Whether the user starred this song.
    pub fn is_starred(&self) -> bool {
        self.starred.is_some()
    }
}

/// An album, with its songs when it came from `getAlbum`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Album {
    /// The album id.
    #[serde(deserialize_with = "string_or_number")]
    pub id: String,
    /// The album name (older servers use `title`).
    #[serde(alias = "title")]
    pub name: String,
    /// The album artist.
    pub artist: Option<String>,
    /// The album artist id.
    #[serde(deserialize_with = "opt_string_or_number")]
    pub artist_id: Option<String>,
    /// Release year.
    pub year: Option<u32>,
    /// Primary genre.
    pub genre: Option<String>,
    /// All genres.
    pub genres: Vec<ItemGenre>,
    /// Id to pass to `getCoverArt`.
    #[serde(deserialize_with = "opt_string_or_number")]
    pub cover_art: Option<String>,
    /// Number of songs.
    pub song_count: Option<u32>,
    /// Total duration in seconds.
    pub duration: Option<u32>,
    /// When the album was added, RFC 3339.
    pub created: Option<String>,
    /// When the user starred it, RFC 3339.
    pub starred: Option<String>,
    /// When it was last played, RFC 3339.
    pub played: Option<String>,
    /// How often it was played.
    pub play_count: Option<u64>,
    /// The user's rating from 1 to 5.
    pub user_rating: Option<u8>,
    /// Whether it is a compilation.
    pub is_compilation: Option<bool>,
    /// MusicBrainz release group id.
    pub music_brainz_id: Option<String>,
    /// Sort name for ordering.
    pub sort_name: Option<String>,
    /// All artists as one display string.
    pub display_artist: Option<String>,
    /// The songs. Empty unless the album came from `getAlbum`.
    pub song: Vec<Song>,
}

/// An artist from `search3`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Artist {
    /// The artist id.
    #[serde(deserialize_with = "string_or_number")]
    pub id: String,
    /// The artist name.
    pub name: String,
    /// Number of albums.
    pub album_count: Option<u32>,
    /// Id to pass to `getCoverArt`.
    #[serde(deserialize_with = "opt_string_or_number")]
    pub cover_art: Option<String>,
    /// When the user starred it, RFC 3339.
    pub starred: Option<String>,
    /// The user's rating from 1 to 5.
    pub user_rating: Option<u8>,
}

/// The result of `search3`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct SearchResult {
    /// Matching artists.
    pub artist: Vec<Artist>,
    /// Matching albums.
    pub album: Vec<Album>,
    /// Matching songs.
    pub song: Vec<Song>,
}

/// A playlist, with its songs when it came from `getPlaylist`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Playlist {
    /// The playlist id.
    #[serde(deserialize_with = "string_or_number")]
    pub id: String,
    /// The playlist name.
    pub name: String,
    /// The description.
    pub comment: Option<String>,
    /// The owner's user name.
    pub owner: Option<String>,
    /// Whether other users can see it.
    pub public: Option<bool>,
    /// Number of songs.
    pub song_count: Option<u32>,
    /// Total duration in seconds.
    pub duration: Option<u32>,
    /// When it was created, RFC 3339.
    pub created: Option<String>,
    /// When it last changed, RFC 3339.
    pub changed: Option<String>,
    /// Id to pass to `getCoverArt`.
    #[serde(deserialize_with = "opt_string_or_number")]
    pub cover_art: Option<String>,
    /// The songs. Empty unless the playlist came from `getPlaylist`.
    pub entry: Vec<Song>,
}

/// A music folder, which Navidrome calls a library.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct MusicFolder {
    /// The folder id.
    #[serde(deserialize_with = "string_or_number")]
    pub id: String,
    /// The folder name.
    pub name: String,
}

/// One OpenSubsonic extension and the versions the server supports.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct Extension {
    /// The extension name, such as `formPost`.
    pub name: String,
    /// Supported versions.
    pub versions: Vec<u32>,
}

/// What `ping` reports about the server.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PingInfo {
    /// Subsonic API version, such as `1.16.1`.
    pub version: String,
    /// Server product, such as `navidrome`.
    #[serde(rename = "type")]
    pub server_type: Option<String>,
    /// Server version.
    pub server_version: Option<String>,
    /// Whether the server speaks OpenSubsonic.
    pub open_subsonic: bool,
}

/// What `getScanStatus` reports.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ScanStatus {
    /// Whether a scan is running right now.
    pub scanning: bool,
    /// Files seen by the last scan.
    pub count: Option<u64>,
    /// Folders seen by the last scan.
    pub folder_count: Option<u64>,
    /// When the last scan finished, ISO-8601. This is the marker a refresh
    /// compares: unchanged means the library has not moved.
    pub last_scan: Option<String>,
    /// `full` or `incremental`.
    pub scan_type: Option<String>,
    /// How long the last scan took, in milliseconds.
    pub elapsed_time: Option<u64>,
    /// The error the last scan ended with, if any.
    pub error: Option<String>,
}

/// Plain lyrics from `getLyrics`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct Lyrics {
    /// The artist.
    pub artist: Option<String>,
    /// The title.
    pub title: Option<String>,
    /// The lyrics text.
    pub value: String,
}

/// One line of structured lyrics.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct LyricLine {
    /// Start time in milliseconds. Absent for unsynced lyrics.
    pub start: Option<i64>,
    /// The text of the line.
    pub value: String,
}

/// Lyrics from `getLyricsBySongId`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct StructuredLyrics {
    /// Language code, or `xxx` when unknown.
    pub lang: Option<String>,
    /// Whether the lines carry timestamps.
    pub synced: bool,
    /// Offset to add to every start time, in milliseconds.
    pub offset: Option<i64>,
    /// The artist as displayed.
    pub display_artist: Option<String>,
    /// The title as displayed.
    pub display_title: Option<String>,
    /// The lines.
    pub line: Vec<LyricLine>,
}

/// A saved play queue from `getPlayQueue`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PlayQueue {
    /// Id of the song that was playing.
    #[serde(deserialize_with = "opt_string_or_number")]
    pub current: Option<String>,
    /// Position in the current song, in milliseconds.
    pub position: Option<u64>,
    /// The user who saved it.
    pub username: Option<String>,
    /// When it was saved, RFC 3339.
    pub changed: Option<String>,
    /// The client that saved it.
    pub changed_by: Option<String>,
    /// The queued songs.
    pub entry: Vec<Song>,
}

impl PlayQueue {
    /// Whether anything was saved.
    pub fn is_empty(&self) -> bool {
        self.entry.is_empty()
    }
}
