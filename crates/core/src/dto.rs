//! Serializable views of library rows, for the remote server and events.
//!
//! `ndp-library` rows are plain Rust structs. These mirror them with camelCase
//! JSON names and durations in milliseconds.

use ndp_library::{AlbumRow, ArtistRow, PlaylistRow, SongRow};
use serde::Serialize;

fn ms(seconds: Option<f64>) -> Option<u64> {
    seconds.map(|s| (s.max(0.0) * 1000.0).round() as u64)
}

/// A song, as shown in lists and on Now Playing.
#[derive(Debug, Clone, PartialEq, Serialize)]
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
    /// Cover id for [`CoreHandle::artwork`](crate::CoreHandle::artwork).
    pub cover_id: Option<String>,
    /// Rating 0 to 5.
    pub rating: i64,
    /// Whether the song is loved (starred).
    pub loved: bool,
    /// Number of plays.
    pub play_count: i64,
}

impl From<&SongRow> for SongInfo {
    fn from(r: &SongRow) -> Self {
        Self {
            id: r.id.clone(),
            title: r.title.clone(),
            album: r.album.clone(),
            album_id: r.album_id.clone(),
            artist: r.artist.clone(),
            artist_id: r.artist_id.clone(),
            album_artist: r.album_artist.clone(),
            genre: r.genre.clone(),
            track: r.track_number,
            disc: r.disc_number,
            year: r.year,
            duration_ms: ms(r.duration),
            suffix: r.suffix.clone(),
            bitrate: r.bitrate,
            bit_depth: r.bit_depth,
            sample_rate: r.sample_rate,
            channels: r.channels,
            cover_id: cover_of(r),
            rating: r.rating,
            loved: r.loved,
            play_count: r.play_count,
        }
    }
}

impl From<SongRow> for SongInfo {
    fn from(r: SongRow) -> Self {
        Self::from(&r)
    }
}

/// The cover id to use for a song: its own, or its album's.
pub(crate) fn cover_of(r: &SongRow) -> Option<String> {
    if let Some(c) = r.cover_art.as_ref().filter(|c| !c.is_empty()) {
        return Some(c.clone());
    }
    r.album_id.as_ref().map(|a| format!("al-{a}"))
}

/// An album in a list.
#[derive(Debug, Clone, PartialEq, Serialize)]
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
    /// Cover id.
    pub cover_id: Option<String>,
    /// Rating 0 to 5.
    pub rating: i64,
    /// Whether the album is loved.
    pub loved: bool,
}

impl From<&AlbumRow> for AlbumInfo {
    fn from(r: &AlbumRow) -> Self {
        Self {
            id: r.id.clone(),
            name: r.name.clone(),
            artist: r.artist.clone(),
            artist_id: r.artist_id.clone(),
            year: r.year,
            genre: r.genre.clone(),
            song_count: r.song_count,
            duration_ms: ms(Some(r.duration)).unwrap_or(0),
            cover_id: r.cover_art.clone().or_else(|| Some(format!("al-{}", r.id))),
            rating: r.rating,
            loved: r.loved,
        }
    }
}

/// An artist in a list.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtistInfo {
    /// Server artist id.
    pub id: String,
    /// Name.
    pub name: String,
    /// Cover id.
    pub cover_id: Option<String>,
    /// Number of albums.
    pub album_count: i64,
    /// Number of songs.
    pub song_count: i64,
    /// Whether the artist is loved.
    pub loved: bool,
}

impl From<&ArtistRow> for ArtistInfo {
    fn from(r: &ArtistRow) -> Self {
        Self {
            id: r.id.clone(),
            name: r.name.clone(),
            cover_id: r.cover_art.clone(),
            album_count: r.album_count,
            song_count: r.song_count,
            loved: r.loved,
        }
    }
}

/// A playlist in a list.
#[derive(Debug, Clone, PartialEq, Serialize)]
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

impl From<&PlaylistRow> for PlaylistInfo {
    fn from(r: &PlaylistRow) -> Self {
        Self {
            id: r.id.clone(),
            name: r.name.clone(),
            public: r.public,
            owner: r.owner.clone(),
            song_count: r.song_count,
            duration_ms: ms(Some(r.duration)).unwrap_or(0),
            smart: r.smart,
        }
    }
}

/// A sign-in of this account on the server (an API v1 grant).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GrantInfo {
    /// Grant id, for revoking.
    pub id: String,
    /// Label the client gave it.
    pub name: String,
    /// The client app, such as `Segue`.
    pub client: String,
    /// When it was created, RFC 3339.
    pub created_at: String,
    /// When it was last used, RFC 3339.
    pub last_used_at: Option<String>,
    /// Whether this is the grant of the running app.
    pub current: bool,
}

impl From<&ndp_navidrome::v1::Grant> for GrantInfo {
    fn from(g: &ndp_navidrome::v1::Grant) -> Self {
        Self {
            id: g.id.clone(),
            name: g.name.clone(),
            client: g.client.clone(),
            created_at: g.created_at.clone(),
            last_used_at: g.last_used_at.clone(),
            current: g.current,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn song_info_maps_fields_and_falls_back_to_album_cover() {
        let row = SongRow {
            id: "s1".into(),
            title: "T".into(),
            album_id: Some("a1".into()),
            duration: Some(1.5),
            ..SongRow::default()
        };
        let info = SongInfo::from(&row);
        assert_eq!(info.duration_ms, Some(1500));
        assert_eq!(info.cover_id.as_deref(), Some("al-a1"));
        let json = serde_json::to_value(&info).unwrap();
        assert_eq!(json["durationMs"], 1500);
        assert_eq!(json["albumId"], "a1");
    }
}
