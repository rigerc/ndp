//! Record types (sync input) and row types (query output).

use rusqlite::Row;
use rusqlite::types::ToSql;

/// A Navidrome music library (a server-side folder set).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LibraryRecord {
    /// Server library id.
    pub id: i64,
    /// Display name.
    pub name: String,
    /// Server-side path, when known.
    pub path: Option<String>,
}

/// An artist as delivered by a catalog source.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ArtistRecord {
    /// Server artist id.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Sort name.
    pub sort_name: Option<String>,
    /// Cover art id.
    pub cover_art: Option<String>,
    /// Rating 0 to 5.
    pub rating: i64,
    /// Starred.
    pub loved: bool,
    /// MusicBrainz artist id.
    pub mbz_artist_id: Option<String>,
}

/// An album as delivered by a catalog source.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AlbumRecord {
    /// Server album id.
    pub id: String,
    /// Library the album belongs to.
    pub library_id: i64,
    /// Album title.
    pub name: String,
    /// Sort title.
    pub sort_name: Option<String>,
    /// Album artist name.
    pub artist: Option<String>,
    /// Album artist id.
    pub artist_id: Option<String>,
    /// Release year.
    pub year: Option<i64>,
    /// Partial date as tagged.
    pub date: Option<String>,
    /// Primary genre.
    pub genre: Option<String>,
    /// Compilation flag.
    pub compilation: bool,
    /// Number of songs.
    pub song_count: i64,
    /// Total duration in seconds.
    pub duration: f64,
    /// Total size in bytes.
    pub size: i64,
    /// Cover art id.
    pub cover_art: Option<String>,
    /// When the album was added (ISO-8601 UTC).
    pub created_at: Option<String>,
    /// When the album last changed (ISO-8601 UTC).
    pub updated_at: Option<String>,
    /// Play count.
    pub play_count: i64,
    /// Last played (ISO-8601 UTC).
    pub last_played: Option<String>,
    /// Rating 0 to 5.
    pub rating: i64,
    /// Starred.
    pub loved: bool,
    /// MusicBrainz album id.
    pub mbz_album_id: Option<String>,
}

/// Declares [`SongRecord`] and the column list used to write it, so the two
/// cannot drift apart. Field names equal `songs` column names.
macro_rules! song_record {
    ($($(#[$doc:meta])* $name:ident : $ty:ty),* $(,)?) => {
        /// A song as delivered by a catalog source. Field names equal the
        /// `songs` column names documented in `SCHEMA.md`.
        #[derive(Debug, Clone, Default, PartialEq)]
        pub struct SongRecord {
            $($(#[$doc])* pub $name: $ty,)*
            /// Every tag value, one `(name, value)` pair per value. Names are
            /// lower case.
            pub tags: Vec<(String, String)>,
        }
        /// Column names written for a song, in bind order.
        pub(crate) const SONG_COLUMNS: &[&str] = &[$(stringify!($name)),*];
        impl SongRecord {
            /// Values in `SONG_COLUMNS` order.
            pub(crate) fn params(&self) -> Vec<&dyn ToSql> {
                vec![$(&self.$name as &dyn ToSql),*]
            }
        }
    };
}

song_record! {
    /// Server song id.
    id: String,
    /// Library id.
    library_id: i64,
    /// Title.
    title: String,
    /// Album title.
    album: Option<String>,
    /// Album id.
    album_id: Option<String>,
    /// Track artist name.
    artist: Option<String>,
    /// Track artist id.
    artist_id: Option<String>,
    /// Album artist name.
    album_artist: Option<String>,
    /// First genre.
    genre: Option<String>,
    /// Track number.
    track_number: Option<i64>,
    /// Disc number.
    disc_number: Option<i64>,
    /// Disc subtitle.
    disc_subtitle: Option<String>,
    /// Year.
    year: Option<i64>,
    /// Partial date.
    date: Option<String>,
    /// Original year.
    original_year: Option<i64>,
    /// Original partial date.
    original_date: Option<String>,
    /// Release year.
    release_year: Option<i64>,
    /// Release partial date.
    release_date: Option<String>,
    /// File size in bytes.
    size: Option<i64>,
    /// Compilation flag.
    compilation: bool,
    /// Date added (ISO-8601 UTC).
    created_at: Option<String>,
    /// Date modified (ISO-8601 UTC).
    updated_at: Option<String>,
    /// Comment.
    comment: Option<String>,
    /// Lyrics.
    lyrics: Option<String>,
    /// Sort title.
    sort_title: Option<String>,
    /// Sort album.
    sort_album: Option<String>,
    /// Sort artist.
    sort_artist: Option<String>,
    /// Sort album artist.
    sort_album_artist: Option<String>,
    /// Album comment.
    album_comment: Option<String>,
    /// Catalog number.
    catalog_number: Option<String>,
    /// Server file path.
    path: Option<String>,
    /// File suffix, for example `flac`.
    suffix: Option<String>,
    /// Duration in seconds.
    duration: Option<f64>,
    /// Bitrate in kbps.
    bitrate: Option<i64>,
    /// Bit depth.
    bit_depth: Option<i64>,
    /// Sample rate in Hz.
    sample_rate: Option<i64>,
    /// Beats per minute.
    bpm: Option<i64>,
    /// Channel count.
    channels: Option<i64>,
    /// Whether the song has embedded cover art.
    has_cover_art: bool,
    /// Cover art id.
    cover_art: Option<String>,
    /// Play count.
    play_count: i64,
    /// Last played (ISO-8601 UTC).
    last_played: Option<String>,
    /// Rating 0 to 5.
    rating: i64,
    /// When rated.
    rated_at: Option<String>,
    /// Starred.
    loved: bool,
    /// When starred.
    loved_at: Option<String>,
    /// MusicBrainz recording id.
    mbz_recording_id: Option<String>,
    /// MusicBrainz release track id.
    mbz_release_track_id: Option<String>,
    /// MusicBrainz album id.
    mbz_album_id: Option<String>,
    /// MusicBrainz album artist id.
    mbz_album_artist_id: Option<String>,
    /// MusicBrainz artist id.
    mbz_artist_id: Option<String>,
    /// MusicBrainz release group id.
    mbz_release_group_id: Option<String>,
    /// ReplayGain track gain in dB.
    rg_track_gain: Option<f64>,
    /// ReplayGain track peak.
    rg_track_peak: Option<f64>,
    /// ReplayGain album gain in dB.
    rg_album_gain: Option<f64>,
    /// ReplayGain album peak.
    rg_album_peak: Option<f64>,
}

/// A playlist as delivered by a catalog source.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlaylistRecord {
    /// Server playlist id.
    pub id: String,
    /// Name.
    pub name: String,
    /// Public flag.
    pub public: bool,
    /// Owner name.
    pub owner: Option<String>,
    /// Comment.
    pub comment: Option<String>,
    /// Created (ISO-8601 UTC).
    pub created_at: Option<String>,
    /// Updated (ISO-8601 UTC).
    pub updated_at: Option<String>,
    /// Song ids in order.
    pub song_ids: Vec<String>,
    /// Whether the playlist is made of rules.
    pub smart: bool,
    /// The rules as the server's JSON text, for a smart playlist.
    pub rules: Option<String>,
}

/// The rating and star fields of a song, as a write-through rollback needs them.
///
/// The visible `rating` and `loved` flags are here together with the timestamps
/// the server also owns, so a refused write can put all four back.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SongFlags {
    /// Rating 0 to 5.
    pub rating: i64,
    /// When the rating was set.
    pub rated_at: Option<String>,
    /// Starred.
    pub loved: bool,
    /// When the song was starred.
    pub loved_at: Option<String>,
}

/// A song as read for the UI (the commonly shown columns).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SongRow {
    /// Song id.
    pub id: String,
    /// Library id.
    pub library_id: i64,
    /// Title.
    pub title: String,
    /// Album title.
    pub album: Option<String>,
    /// Album id.
    pub album_id: Option<String>,
    /// Track artist.
    pub artist: Option<String>,
    /// Track artist id.
    pub artist_id: Option<String>,
    /// Album artist.
    pub album_artist: Option<String>,
    /// First genre.
    pub genre: Option<String>,
    /// Track number.
    pub track_number: Option<i64>,
    /// Disc number.
    pub disc_number: Option<i64>,
    /// Year.
    pub year: Option<i64>,
    /// Partial date.
    pub date: Option<String>,
    /// File size in bytes.
    pub size: Option<i64>,
    /// Date added.
    pub created_at: Option<String>,
    /// Date modified.
    pub updated_at: Option<String>,
    /// Server path.
    pub path: Option<String>,
    /// File suffix.
    pub suffix: Option<String>,
    /// Duration in seconds.
    pub duration: Option<f64>,
    /// Bitrate in kbps.
    pub bitrate: Option<i64>,
    /// Bit depth.
    pub bit_depth: Option<i64>,
    /// Sample rate in Hz.
    pub sample_rate: Option<i64>,
    /// Channel count.
    pub channels: Option<i64>,
    /// Beats per minute.
    pub bpm: Option<i64>,
    /// Compilation flag.
    pub compilation: bool,
    /// Embedded cover art flag.
    pub has_cover_art: bool,
    /// Cover art id.
    pub cover_art: Option<String>,
    /// Play count.
    pub play_count: i64,
    /// Last played.
    pub last_played: Option<String>,
    /// Rating 0 to 5.
    pub rating: i64,
    /// Starred.
    pub loved: bool,
    /// ReplayGain track gain.
    pub rg_track_gain: Option<f64>,
    /// ReplayGain track peak.
    pub rg_track_peak: Option<f64>,
    /// ReplayGain album gain.
    pub rg_album_gain: Option<f64>,
    /// ReplayGain album peak.
    pub rg_album_peak: Option<f64>,
}

impl SongRow {
    /// Column list (qualified with alias `s`) matching [`SongRow::from_row`].
    pub(crate) const COLUMNS: &str = "s.id, s.library_id, s.title, s.album, s.album_id, \
        s.artist, s.artist_id, s.album_artist, s.genre, s.track_number, s.disc_number, \
        s.year, s.date, s.size, s.created_at, s.updated_at, s.path, s.suffix, s.duration, \
        s.bitrate, s.bit_depth, s.sample_rate, s.channels, s.bpm, s.compilation, \
        s.has_cover_art, s.cover_art, s.play_count, s.last_played, s.rating, s.loved, \
        s.rg_track_gain, s.rg_track_peak, s.rg_album_gain, s.rg_album_peak";

    pub(crate) fn from_row(r: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: r.get(0)?,
            library_id: r.get(1)?,
            title: r.get(2)?,
            album: r.get(3)?,
            album_id: r.get(4)?,
            artist: r.get(5)?,
            artist_id: r.get(6)?,
            album_artist: r.get(7)?,
            genre: r.get(8)?,
            track_number: r.get(9)?,
            disc_number: r.get(10)?,
            year: r.get(11)?,
            date: r.get(12)?,
            size: r.get(13)?,
            created_at: r.get(14)?,
            updated_at: r.get(15)?,
            path: r.get(16)?,
            suffix: r.get(17)?,
            duration: r.get(18)?,
            bitrate: r.get(19)?,
            bit_depth: r.get(20)?,
            sample_rate: r.get(21)?,
            channels: r.get(22)?,
            bpm: r.get(23)?,
            compilation: r.get(24)?,
            has_cover_art: r.get(25)?,
            cover_art: r.get(26)?,
            play_count: r.get(27)?,
            last_played: r.get(28)?,
            rating: r.get(29)?,
            loved: r.get(30)?,
            rg_track_gain: r.get(31)?,
            rg_track_peak: r.get(32)?,
            rg_album_gain: r.get(33)?,
            rg_album_peak: r.get(34)?,
        })
    }
}

/// An album as read for the UI.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AlbumRow {
    /// Album id.
    pub id: String,
    /// Library id.
    pub library_id: i64,
    /// Title.
    pub name: String,
    /// Album artist.
    pub artist: Option<String>,
    /// Album artist id.
    pub artist_id: Option<String>,
    /// Year.
    pub year: Option<i64>,
    /// Genre.
    pub genre: Option<String>,
    /// Number of songs.
    pub song_count: i64,
    /// Duration in seconds.
    pub duration: f64,
    /// Cover art id.
    pub cover_art: Option<String>,
    /// Date added.
    pub created_at: Option<String>,
    /// Play count.
    pub play_count: i64,
    /// Rating 0 to 5.
    pub rating: i64,
    /// Starred.
    pub loved: bool,
}

impl AlbumRow {
    pub(crate) const COLUMNS: &str = "a.id, a.library_id, a.name, a.artist, a.artist_id, \
        a.year, a.genre, a.song_count, a.duration, a.cover_art, a.created_at, \
        a.play_count, a.rating, a.loved";

    pub(crate) fn from_row(r: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: r.get(0)?,
            library_id: r.get(1)?,
            name: r.get(2)?,
            artist: r.get(3)?,
            artist_id: r.get(4)?,
            year: r.get(5)?,
            genre: r.get(6)?,
            song_count: r.get(7)?,
            duration: r.get(8)?,
            cover_art: r.get(9)?,
            created_at: r.get(10)?,
            play_count: r.get(11)?,
            rating: r.get(12)?,
            loved: r.get(13)?,
        })
    }
}

/// An artist as read for the UI.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ArtistRow {
    /// Artist id.
    pub id: String,
    /// Name.
    pub name: String,
    /// Cover art id.
    pub cover_art: Option<String>,
    /// Rating 0 to 5.
    pub rating: i64,
    /// Starred.
    pub loved: bool,
    /// Number of albums credited to this artist.
    pub album_count: i64,
    /// Number of songs by this artist.
    pub song_count: i64,
}

/// A playlist as read for the UI.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlaylistRow {
    /// Playlist id.
    pub id: String,
    /// Name.
    pub name: String,
    /// Public flag.
    pub public: bool,
    /// Owner.
    pub owner: Option<String>,
    /// Number of songs.
    pub song_count: i64,
    /// Duration in seconds.
    pub duration: f64,
    /// Whether the playlist is made of rules.
    pub smart: bool,
    /// The rules as the server's JSON text, for a smart playlist.
    pub rules: Option<String>,
}

/// The parts of an album entry that move when its songs change. A refresh
/// compares these with the server's entry and reads the album again only when
/// one of them differs.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AlbumFingerprint {
    /// Number of songs the server reported at the last sync.
    pub song_count: i64,
    /// Total duration in seconds.
    pub duration: f64,
    /// Cover art id.
    pub cover_art: Option<String>,
}

impl AlbumFingerprint {
    /// True when `album` no longer matches this fingerprint.
    pub fn differs(&self, album: &AlbumRecord) -> bool {
        self.song_count != album.song_count
            || (self.duration - album.duration).abs() > 0.5
            || self.cover_art != album.cover_art
    }
}

/// A facet value with the number of songs that have it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Facet {
    /// The genre, suffix or decade (as the start year, for example `1990`).
    pub value: String,
    /// Number of songs.
    pub count: i64,
}

/// Row counts for the sidebar.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Counts {
    /// Songs that are not missing.
    pub songs: i64,
    /// Albums.
    pub albums: i64,
    /// Artists.
    pub artists: i64,
    /// Playlists.
    pub playlists: i64,
}
