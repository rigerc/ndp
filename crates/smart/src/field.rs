//! The field catalog: Navidrome's built-in criteria fields and how the
//! editor groups and types them.

use crate::op::Op;

/// How the editor groups a field in its picker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PickerGroup {
    /// Title, genre, track and disc numbers, lyrics.
    Track,
    /// Album-level fields.
    Album,
    /// Artist-level fields.
    Artist,
    /// Years and timestamps.
    Dates,
    /// Duration, bitrate, sample rate and other file properties.
    Audio,
    /// Play counts, ratings, loves and their dates.
    YourStats,
    /// MusicBrainz identifiers.
    MusicBrainz,
    /// ReplayGain, library and file location.
    Library,
}

impl PickerGroup {
    /// Every group, in picker order.
    pub const ALL: [PickerGroup; 8] = [
        PickerGroup::Track,
        PickerGroup::Album,
        PickerGroup::Artist,
        PickerGroup::Dates,
        PickerGroup::Audio,
        PickerGroup::YourStats,
        PickerGroup::MusicBrainz,
        PickerGroup::Library,
    ];

    /// Heading shown in the picker.
    pub fn label(self) -> &'static str {
        match self {
            PickerGroup::Track => "Track",
            PickerGroup::Album => "Album",
            PickerGroup::Artist => "Artist",
            PickerGroup::Dates => "Dates",
            PickerGroup::Audio => "Audio",
            PickerGroup::YourStats => "Your stats",
            PickerGroup::MusicBrainz => "MusicBrainz",
            PickerGroup::Library => "ReplayGain and library",
        }
    }
}

/// The kind of value a field holds, which decides the operators and the
/// editor's value input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ValueType {
    /// Free text, compared case-insensitively.
    Text,
    /// An integer or decimal number.
    Number,
    /// A date or timestamp.
    Date,
    /// `true` or `false`.
    Boolean,
    /// A star rating from 0 to 5.
    Rating,
    /// A playlist id (only the `id` pseudo-field).
    Playlist,
}

/// Where a field's value lives in the local database.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// A nullable `smart_songs` column.
    Column(&'static str),
    /// A `smart_songs` column where NULL means zero (counts, ratings, flags).
    ZeroColumn(&'static str),
    /// Matched through `song_tags` (multi-valued tags such as genre).
    Tag(&'static str),
    /// No local equivalent; rules on it cannot be compiled.
    Unsupported,
}

/// Static description of a [`KnownField`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FieldInfo {
    /// Navidrome's field name, lower case.
    pub name: &'static str,
    /// Label for the editor.
    pub label: &'static str,
    /// Picker group.
    pub group: PickerGroup,
    /// Value type.
    pub value_type: ValueType,
    /// Local database mapping.
    pub source: Source,
}

macro_rules! known_fields {
    ($($var:ident => ($name:literal, $label:literal, $group:ident, $vt:ident, $src:expr)),+ $(,)?) => {
        /// A built-in Navidrome criteria field.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum KnownField { $(
            #[doc = $label]
            $var
        ),+ }

        impl KnownField {
            /// Every built-in field, in catalog order.
            pub const ALL: &'static [KnownField] = &[$(KnownField::$var),+];

            /// Static description of this field.
            pub const fn info(self) -> &'static FieldInfo {
                match self {
                    $(KnownField::$var => &FieldInfo {
                        name: $name,
                        label: $label,
                        group: PickerGroup::$group,
                        value_type: ValueType::$vt,
                        source: $src,
                    }),+
                }
            }
        }
    };
}

use Source::{Column as C, Tag as T, Unsupported as U, ZeroColumn as Z};

// Names follow Navidrome's `criteria/fields.go` as best recalled. Navidrome
// matches field names case-insensitively; the canonical spelling here is
// lower case (the SCHEMA.md right-hand column). Fields with no column in the
// local `smart_songs` view are marked `Unsupported`.
known_fields! {
    Title => ("title", "Title", Track, Text, C("title")),
    Artist => ("artist", "Artist", Artist, Text, C("artist")),
    AlbumArtist => ("albumartist", "Album artist", Artist, Text, C("album_artist")),
    Genre => ("genre", "Genre", Track, Text, T("genre")),
    Mood => ("mood", "Mood", Track, Text, T("mood")),
    Grouping => ("grouping", "Grouping", Track, Text, T("grouping")),
    TrackNumber => ("tracknumber", "Track number", Track, Number, C("track_number")),
    DiscNumber => ("discnumber", "Disc number", Track, Number, C("disc_number")),
    DiscSubtitle => ("discsubtitle", "Disc subtitle", Track, Text, C("disc_subtitle")),
    Comment => ("comment", "Comment", Track, Text, C("comment")),
    Lyrics => ("lyrics", "Lyrics", Track, Text, C("lyrics")),
    SortTitle => ("sorttitle", "Sort title", Track, Text, C("sort_title")),
    Album => ("album", "Album", Album, Text, C("album")),
    AlbumType => ("albumtype", "Album type", Album, Text, T("albumtype")),
    AlbumComment => ("albumcomment", "Album comment", Album, Text, C("album_comment")),
    CatalogNumber => ("catalognumber", "Catalog number", Album, Text, C("catalog_number")),
    SortAlbum => ("sortalbum", "Sort album", Album, Text, C("sort_album")),
    Compilation => ("compilation", "Compilation", Album, Boolean, Z("compilation")),
    HasCoverArt => ("hascoverart", "Has cover art", Album, Boolean, Z("has_cover_art")),
    SortArtist => ("sortartist", "Sort artist", Artist, Text, C("sort_artist")),
    SortAlbumArtist => ("sortalbumartist", "Sort album artist", Artist, Text, C("sort_album_artist")),
    Year => ("year", "Year", Dates, Number, C("year")),
    Date => ("date", "Date", Dates, Date, C("date")),
    OriginalYear => ("originalyear", "Original year", Dates, Number, C("original_year")),
    OriginalDate => ("originaldate", "Original date", Dates, Date, C("original_date")),
    ReleaseYear => ("releaseyear", "Release year", Dates, Number, C("release_year")),
    ReleaseDate => ("releasedate", "Release date", Dates, Date, C("release_date")),
    DateAdded => ("dateadded", "Date added", Dates, Date, C("created_at")),
    DateModified => ("datemodified", "Date modified", Dates, Date, C("updated_at")),
    Duration => ("duration", "Duration (seconds)", Audio, Number, C("duration")),
    Bitrate => ("bitrate", "Bitrate (kbps)", Audio, Number, C("bitrate")),
    BitDepth => ("bitdepth", "Bit depth", Audio, Number, C("bit_depth")),
    SampleRate => ("samplerate", "Sample rate (Hz)", Audio, Number, C("sample_rate")),
    Bpm => ("bpm", "BPM", Audio, Number, C("bpm")),
    Channels => ("channels", "Channels", Audio, Number, C("channels")),
    Size => ("size", "File size (bytes)", Audio, Number, C("size")),
    FileType => ("filetype", "File type", Audio, Text, C("suffix")),
    PlayCount => ("playcount", "Play count", YourStats, Number, Z("play_count")),
    LastPlayed => ("lastplayed", "Last played", YourStats, Date, C("last_played")),
    Rating => ("rating", "Rating", YourStats, Rating, Z("rating")),
    DateRated => ("daterated", "Date rated", YourStats, Date, C("rated_at")),
    Loved => ("loved", "Loved", YourStats, Boolean, Z("loved")),
    DateLoved => ("dateloved", "Date loved", YourStats, Date, C("loved_at")),
    AlbumRating => ("albumrating", "Album rating", YourStats, Rating, Z("album_rating")),
    AlbumLoved => ("albumloved", "Album loved", YourStats, Boolean, Z("album_loved")),
    AlbumPlayCount => ("albumplaycount", "Album play count", YourStats, Number, Z("album_play_count")),
    AlbumLastPlayed => ("albumlastplayed", "Album last played", YourStats, Date, C("album_last_played")),
    ArtistRating => ("artistrating", "Artist rating", YourStats, Rating, Z("artist_rating")),
    ArtistLoved => ("artistloved", "Artist loved", YourStats, Boolean, Z("artist_loved")),
    AverageRating => ("averagerating", "Average rating", YourStats, Number, U),
    AlbumDateLoved => ("albumdateloved", "Album date loved", YourStats, Date, U),
    AlbumDateRated => ("albumdaterated", "Album date rated", YourStats, Date, U),
    ArtistPlayCount => ("artistplaycount", "Artist play count", YourStats, Number, U),
    ArtistLastPlayed => ("artistlastplayed", "Artist last played", YourStats, Date, U),
    ArtistDateLoved => ("artistdateloved", "Artist date loved", YourStats, Date, U),
    ArtistDateRated => ("artistdaterated", "Artist date rated", YourStats, Date, U),
    MbzRecordingId => ("mbz_recording_id", "Recording ID", MusicBrainz, Text, C("mbz_recording_id")),
    MbzReleaseTrackId => ("mbz_release_track_id", "Release track ID", MusicBrainz, Text, C("mbz_release_track_id")),
    MbzAlbumId => ("mbz_album_id", "Album ID", MusicBrainz, Text, C("mbz_album_id")),
    MbzAlbumArtistId => ("mbz_album_artist_id", "Album artist ID", MusicBrainz, Text, C("mbz_album_artist_id")),
    MbzArtistId => ("mbz_artist_id", "Artist ID", MusicBrainz, Text, C("mbz_artist_id")),
    MbzReleaseGroupId => ("mbz_release_group_id", "Release group ID", MusicBrainz, Text, C("mbz_release_group_id")),
    // Assumption: Navidrome exposes ReplayGain as the tag-named fields below;
    // locally they come from the `rg_*` columns.
    ReplayGainTrackGain => ("replaygain_track_gain", "Track gain (dB)", Library, Number, C("rg_track_gain")),
    ReplayGainTrackPeak => ("replaygain_track_peak", "Track peak", Library, Number, C("rg_track_peak")),
    ReplayGainAlbumGain => ("replaygain_album_gain", "Album gain (dB)", Library, Number, C("rg_album_gain")),
    ReplayGainAlbumPeak => ("replaygain_album_peak", "Album peak", Library, Number, C("rg_album_peak")),
    LibraryId => ("library_id", "Library", Library, Number, C("library_id")),
    FilePath => ("filepath", "File path", Library, Text, C("path")),
    // Pseudo-field used by `inPlaylist` / `notInPlaylist`: the value is the
    // playlist id, as in `{"inPlaylist": {"id": "<playlist id>"}}`.
    Id => ("id", "Playlist", Library, Playlist, C("id")),
}

impl KnownField {
    /// Navidrome's field name, lower case.
    pub fn name(self) -> &'static str {
        self.info().name
    }

    /// Label for the editor.
    pub fn label(self) -> &'static str {
        self.info().label
    }

    /// Picker group.
    pub fn group(self) -> PickerGroup {
        self.info().group
    }

    /// Value type.
    pub fn value_type(self) -> ValueType {
        self.info().value_type
    }

    /// Looks a field up by its exact canonical name.
    pub fn from_name(name: &str) -> Option<KnownField> {
        KnownField::ALL.iter().copied().find(|f| f.name() == name)
    }

    /// Looks a field up ignoring ASCII case, as Navidrome does
    /// (`playCount` and `playcount` are the same field).
    pub fn from_name_ci(name: &str) -> Option<KnownField> {
        KnownField::ALL
            .iter()
            .copied()
            .find(|f| f.name().eq_ignore_ascii_case(name))
    }

    /// The fields to show in the picker for one group, in catalog order.
    pub fn in_group(group: PickerGroup) -> impl Iterator<Item = KnownField> {
        KnownField::ALL
            .iter()
            .copied()
            .filter(move |f| f.group() == group)
    }
}

/// A rule's field: a built-in field or a tag name (including custom tags and
/// any spelling this crate does not recognise exactly).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Field {
    /// A built-in field, written with its canonical lower case name.
    Known(KnownField),
    /// Any other name, kept verbatim. Matched through `song_tags`, unless it
    /// is a differently-cased built-in name (see [`Field::resolve`]).
    Tag(String),
}

impl Field {
    /// Parses a JSON key. Only the exact canonical name becomes
    /// [`Field::Known`]; every other spelling (for example `playCount`) is
    /// kept verbatim as [`Field::Tag`] so it is written back unchanged.
    pub fn from_name(name: &str) -> Field {
        KnownField::from_name(name)
            .map(Field::Known)
            .unwrap_or_else(|| Field::Tag(name.to_owned()))
    }

    /// The JSON key for this field.
    pub fn name(&self) -> &str {
        match self {
            Field::Known(known) => known.name(),
            Field::Tag(name) => name,
        }
    }

    /// The built-in field this refers to, matching case-insensitively.
    pub fn resolve(&self) -> Option<KnownField> {
        match self {
            Field::Known(known) => Some(*known),
            Field::Tag(name) => KnownField::from_name_ci(name),
        }
    }
}

static TEXT_OPS: [Op; 8] = [
    Op::Is,
    Op::IsNot,
    Op::Contains,
    Op::NotContains,
    Op::StartsWith,
    Op::EndsWith,
    Op::IsMissing,
    Op::IsPresent,
];
static NUMBER_OPS: [Op; 7] = [
    Op::Is,
    Op::IsNot,
    Op::Gt,
    Op::Lt,
    Op::InTheRange,
    Op::IsMissing,
    Op::IsPresent,
];
static DATE_OPS: [Op; 9] = [
    Op::Is,
    Op::IsNot,
    Op::Before,
    Op::After,
    Op::InTheRange,
    Op::InTheLast,
    Op::NotInTheLast,
    Op::IsMissing,
    Op::IsPresent,
];
static BOOLEAN_OPS: [Op; 2] = [Op::Is, Op::IsNot];
static PLAYLIST_OPS: [Op; 2] = [Op::InPlaylist, Op::NotInPlaylist];

/// The operators the editor offers for a value type.
///
/// `inTheLast` and `notInTheLast` are for dates only; `inPlaylist` and
/// `notInPlaylist` only for the `id` pseudo-field (the playlist type). The
/// compiler also accepts `gt`/`lt` on dates as synonyms of `after`/`before`.
pub fn operators_for(value_type: ValueType) -> &'static [Op] {
    match value_type {
        ValueType::Text => &TEXT_OPS,
        ValueType::Number | ValueType::Rating => &NUMBER_OPS,
        ValueType::Date => &DATE_OPS,
        ValueType::Boolean => &BOOLEAN_OPS,
        ValueType::Playlist => &PLAYLIST_OPS,
    }
}
