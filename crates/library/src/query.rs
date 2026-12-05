//! Read queries for the UI. All of them take a [`LibraryFilter`].

use rusqlite::params_from_iter;
use rusqlite::types::Value;

use crate::db::Library;
use crate::error::Result;
use crate::model::{AlbumRow, ArtistRow, Counts, Facet, LibraryRecord, PlaylistRow, SongRow};

/// Restricts a query to some libraries. `None` means all libraries; an empty
/// list matches nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LibraryFilter {
    /// Library ids to include, or `None` for all.
    pub library_ids: Option<Vec<i64>>,
}

impl LibraryFilter {
    /// A filter that matches every library.
    pub fn all() -> Self {
        Self::default()
    }

    /// A filter for the given libraries.
    pub fn only(ids: impl IntoIterator<Item = i64>) -> Self {
        Self {
            library_ids: Some(ids.into_iter().collect()),
        }
    }

    /// SQL predicate for `column`. Ids are integers, so inlining is safe.
    pub(crate) fn sql(&self, column: &str) -> String {
        match &self.library_ids {
            None => "1".to_owned(),
            Some(ids) if ids.is_empty() => "0".to_owned(),
            Some(ids) => {
                let list = ids.iter().map(i64::to_string).collect::<Vec<_>>().join(",");
                format!("{column} IN ({list})")
            }
        }
    }
}

/// Content filters shared by album and song lists.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ItemFilter {
    /// Genre, case-insensitive.
    pub genre: Option<String>,
    /// Decade as its start year (for example `1990`).
    pub decade: Option<i64>,
    /// File suffix such as `flac`, case-insensitive.
    pub suffix: Option<String>,
    /// Only songs with a bit depth of 24 or more.
    pub hi_res: bool,
}

/// An accumulating `WHERE` clause.
struct Where {
    parts: Vec<String>,
    params: Vec<Value>,
}

impl Where {
    fn new(library: &LibraryFilter, column: &str) -> Self {
        Self {
            parts: vec![library.sql(column)],
            params: Vec::new(),
        }
    }

    fn push(&mut self, sql: impl Into<String>, params: impl IntoIterator<Item = Value>) {
        self.parts.push(sql.into());
        self.params.extend(params);
    }

    fn sql(&self) -> String {
        self.parts.join(" AND ")
    }

    fn songs(mut self, f: &ItemFilter) -> Self {
        if let Some(g) = &f.genre {
            self.push("s.genre = ? COLLATE NOCASE", [Value::Text(g.clone())]);
        }
        if let Some(d) = f.decade {
            self.push(
                "s.year >= ? AND s.year < ?",
                [Value::Integer(d), Value::Integer(d + 10)],
            );
        }
        if let Some(x) = &f.suffix {
            self.push("s.suffix = ? COLLATE NOCASE", [Value::Text(x.clone())]);
        }
        if f.hi_res {
            self.push("s.bit_depth >= 24", []);
        }
        self
    }

    fn albums(mut self, f: &ItemFilter) -> Self {
        if let Some(g) = &f.genre {
            self.push("a.genre = ? COLLATE NOCASE", [Value::Text(g.clone())]);
        }
        if let Some(d) = f.decade {
            self.push(
                "a.year >= ? AND a.year < ?",
                [Value::Integer(d), Value::Integer(d + 10)],
            );
        }
        let mut song = Vec::new();
        let mut params = Vec::new();
        if let Some(x) = &f.suffix {
            song.push("s.suffix = ? COLLATE NOCASE");
            params.push(Value::Text(x.clone()));
        }
        if f.hi_res {
            song.push("s.bit_depth >= 24");
        }
        if !song.is_empty() {
            self.push(
                format!(
                    "EXISTS (SELECT 1 FROM songs s WHERE s.album_id = a.id AND s.missing = 0 AND {})",
                    song.join(" AND ")
                ),
                params,
            );
        }
        self
    }
}

/// Sort keys for songs. Text keys compare case-insensitively.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SongSortKey {
    /// Title.
    #[default]
    Title,
    /// Track artist.
    Artist,
    /// Album title, then disc and track.
    Album,
    /// Album artist.
    AlbumArtist,
    /// Genre.
    Genre,
    /// Year.
    Year,
    /// Track number.
    TrackNumber,
    /// Disc number.
    DiscNumber,
    /// Duration.
    Duration,
    /// Bitrate.
    Bitrate,
    /// Sample rate.
    SampleRate,
    /// Bit depth.
    BitDepth,
    /// File suffix.
    Suffix,
    /// Play count.
    PlayCount,
    /// Last played.
    LastPlayed,
    /// Rating.
    Rating,
    /// Starred.
    Loved,
    /// Date added.
    DateAdded,
    /// File size.
    Size,
}

impl SongSortKey {
    fn order_by(self, dir: &str) -> String {
        let col = |c: &str| format!("s.{c} {dir}");
        let text = |c: &str| format!("s.{c} COLLATE NOCASE {dir}");
        let primary = match self {
            Self::Title => text("title"),
            Self::Artist => text("artist"),
            Self::Album => format!(
                "{}, s.disc_number {dir}, s.track_number {dir}",
                text("album")
            ),
            Self::AlbumArtist => text("album_artist"),
            Self::Genre => text("genre"),
            Self::Year => col("year"),
            Self::TrackNumber => col("track_number"),
            Self::DiscNumber => col("disc_number"),
            Self::Duration => col("duration"),
            Self::Bitrate => col("bitrate"),
            Self::SampleRate => col("sample_rate"),
            Self::BitDepth => col("bit_depth"),
            Self::Suffix => text("suffix"),
            Self::PlayCount => col("play_count"),
            Self::LastPlayed => col("last_played"),
            Self::Rating => col("rating"),
            Self::Loved => col("loved"),
            Self::DateAdded => col("created_at"),
            Self::Size => col("size"),
        };
        format!("{primary}, s.rid {dir}")
    }
}

/// A song sort: key and direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SongSort {
    /// Column to sort by.
    pub key: SongSortKey,
    /// Descending when true.
    pub descending: bool,
}

/// Sort keys for albums.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AlbumSortKey {
    /// Date added.
    #[default]
    RecentlyAdded,
    /// Title.
    Title,
    /// Year.
    Year,
    /// Album artist.
    Artist,
}

/// An album sort: key and direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AlbumSort {
    /// Column to sort by.
    pub key: AlbumSortKey,
    /// Descending when true.
    pub descending: bool,
}

impl AlbumSort {
    /// Newest first.
    pub fn recently_added() -> Self {
        Self {
            key: AlbumSortKey::RecentlyAdded,
            descending: true,
        }
    }

    fn order_by(self) -> String {
        let dir = if self.descending { "DESC" } else { "ASC" };
        let primary = match self.key {
            AlbumSortKey::RecentlyAdded => format!("a.created_at {dir}"),
            AlbumSortKey::Title => format!("a.name COLLATE NOCASE {dir}"),
            AlbumSortKey::Year => format!("a.year {dir}, a.name COLLATE NOCASE ASC"),
            AlbumSortKey::Artist => format!("a.artist COLLATE NOCASE {dir}, a.year ASC"),
        };
        format!("{primary}, a.rid {dir}")
    }
}

/// A selection of albums for a Home shelf.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlbumShelf {
    /// Newest first.
    RecentlyAdded,
    /// Played albums, most recent play first.
    RecentlyPlayed,
    /// Played albums, most plays first.
    MostPlayed,
    /// Albums marked as favourites, by name.
    Favourites,
    /// Albums rated four stars or more, best first.
    TopRated,
    /// A random pick.
    Random,
}

impl AlbumShelf {
    /// The shelf's `WHERE` condition, if any, and its `ORDER BY`.
    fn sql(self) -> (Option<&'static str>, &'static str) {
        match self {
            AlbumShelf::RecentlyAdded => (None, "a.created_at DESC, a.rid DESC"),
            AlbumShelf::RecentlyPlayed => (
                Some("a.last_played IS NOT NULL AND a.last_played <> ''"),
                "a.last_played DESC, a.rid DESC",
            ),
            AlbumShelf::MostPlayed => (
                Some("a.play_count > 0"),
                "a.play_count DESC, a.last_played DESC, a.rid DESC",
            ),
            AlbumShelf::Favourites => (Some("a.loved = 1"), "a.name COLLATE NOCASE ASC, a.rid ASC"),
            AlbumShelf::TopRated => (
                Some("a.rating >= 4"),
                "a.rating DESC, a.name COLLATE NOCASE ASC, a.rid ASC",
            ),
            AlbumShelf::Random => (None, "RANDOM()"),
        }
    }
}

impl Library {
    /// The libraries known from the last sync.
    pub fn libraries(&self) -> Result<Vec<LibraryRecord>> {
        self.read(|c| {
            let mut st = c.prepare("SELECT id, name, path FROM libraries ORDER BY id")?;
            let rows = st.query_map([], |r| {
                Ok(LibraryRecord {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    path: r.get(2)?,
                })
            })?;
            Ok(rows.collect::<Result<_, _>>()?)
        })
    }

    /// A page of albums.
    pub fn albums(
        &self,
        library: &LibraryFilter,
        filter: &ItemFilter,
        sort: AlbumSort,
        offset: u32,
        limit: u32,
    ) -> Result<Vec<AlbumRow>> {
        let w = Where::new(library, "a.library_id").albums(filter);
        let sql = format!(
            "SELECT {} FROM albums a WHERE {} ORDER BY {} LIMIT {limit} OFFSET {offset}",
            AlbumRow::COLUMNS,
            w.sql(),
            sort.order_by()
        );
        self.read(|c| {
            let mut st = c.prepare_cached(&sql)?;
            let rows = st.query_map(params_from_iter(w.params), AlbumRow::from_row)?;
            Ok(rows.collect::<Result<_, _>>()?)
        })
    }

    /// Number of albums matching the filters.
    pub fn count_albums(&self, library: &LibraryFilter, filter: &ItemFilter) -> Result<i64> {
        let w = Where::new(library, "a.library_id").albums(filter);
        let sql = format!("SELECT COUNT(*) FROM albums a WHERE {}", w.sql());
        self.read(|c| Ok(c.query_row(&sql, params_from_iter(w.params), |r| r.get(0))?))
    }

    /// The newest albums.
    pub fn recently_added_albums(
        &self,
        library: &LibraryFilter,
        limit: u32,
    ) -> Result<Vec<AlbumRow>> {
        self.albums(
            library,
            &ItemFilter::default(),
            AlbumSort::recently_added(),
            0,
            limit,
        )
    }

    /// Up to `limit` albums for a Home shelf.
    pub fn album_shelf(
        &self,
        library: &LibraryFilter,
        shelf: AlbumShelf,
        limit: u32,
    ) -> Result<Vec<AlbumRow>> {
        let (condition, order) = shelf.sql();
        let mut w = Where::new(library, "a.library_id");
        if let Some(condition) = condition {
            w.push(condition, []);
        }
        let sql = format!(
            "SELECT {} FROM albums a WHERE {} ORDER BY {order} LIMIT {limit}",
            AlbumRow::COLUMNS,
            w.sql(),
        );
        self.read(|c| {
            let mut st = c.prepare_cached(&sql)?;
            let rows = st.query_map(params_from_iter(w.params), AlbumRow::from_row)?;
            Ok(rows.collect::<Result<_, _>>()?)
        })
    }

    /// One album and its songs in disc and track order.
    pub fn album_with_songs(&self, album_id: &str) -> Result<Option<(AlbumRow, Vec<SongRow>)>> {
        self.read(|c| {
            let sql = format!("SELECT {} FROM albums a WHERE a.id = ?1", AlbumRow::COLUMNS);
            let album = match c.query_row(&sql, [album_id], AlbumRow::from_row) {
                Ok(a) => a,
                Err(rusqlite::Error::QueryReturnedNoRows) => return Ok(None),
                Err(e) => return Err(e.into()),
            };
            let sql = format!(
                "SELECT {} FROM songs s WHERE s.album_id = ?1 AND s.missing = 0
                 ORDER BY COALESCE(s.disc_number, 1), COALESCE(s.track_number, 0), s.title COLLATE NOCASE, s.rid",
                SongRow::COLUMNS
            );
            let mut st = c.prepare_cached(&sql)?;
            let songs = st
                .query_map([album_id], SongRow::from_row)?
                .collect::<Result<_, _>>()?;
            Ok(Some((album, songs)))
        })
    }

    /// A window of songs, for a virtual table. `offset` and `limit` select the
    /// visible rows.
    pub fn songs(
        &self,
        library: &LibraryFilter,
        filter: &ItemFilter,
        sort: SongSort,
        offset: u32,
        limit: u32,
    ) -> Result<Vec<SongRow>> {
        let w = Where::new(library, "s.library_id").songs(filter);
        let dir = if sort.descending { "DESC" } else { "ASC" };
        let sql = format!(
            "SELECT {} FROM songs s WHERE s.missing = 0 AND {} ORDER BY {} LIMIT {limit} OFFSET {offset}",
            SongRow::COLUMNS,
            w.sql(),
            sort.key.order_by(dir)
        );
        self.read(|c| {
            let mut st = c.prepare_cached(&sql)?;
            let rows = st.query_map(params_from_iter(w.params), SongRow::from_row)?;
            Ok(rows.collect::<Result<_, _>>()?)
        })
    }

    /// Number of songs matching the filters (the virtual table's row count).
    pub fn count_songs(&self, library: &LibraryFilter, filter: &ItemFilter) -> Result<i64> {
        let w = Where::new(library, "s.library_id").songs(filter);
        let sql = format!(
            "SELECT COUNT(*) FROM songs s WHERE s.missing = 0 AND {}",
            w.sql()
        );
        self.read(|c| Ok(c.query_row(&sql, params_from_iter(w.params), |r| r.get(0))?))
    }

    /// One song by id (missing songs are not returned).
    pub fn song(&self, id: &str) -> Result<Option<SongRow>> {
        Ok(self.songs_by_ids(&[id.to_owned()])?.into_iter().next())
    }

    /// The tags of a song, as `(name, value)` pairs.
    pub fn song_tags(&self, id: &str) -> Result<Vec<(String, String)>> {
        self.read(|c| {
            let mut st = c.prepare_cached(
                "SELECT name, value FROM song_tags WHERE song_id = ?1 ORDER BY name, rowid",
            )?;
            let rows = st
                .query_map([id], |r| Ok((r.get(0)?, r.get(1)?)))?
                .collect::<Result<_, _>>()?;
            Ok(rows)
        })
    }

    /// Artists, sorted by name.
    pub fn artists(&self, library: &LibraryFilter) -> Result<Vec<ArtistRow>> {
        let scope = match &library.library_ids {
            None => "1".to_owned(),
            Some(_) => format!(
                "(EXISTS (SELECT 1 FROM albums al WHERE al.artist_id = ar.id AND {}) \
                 OR EXISTS (SELECT 1 FROM songs s WHERE s.artist_id = ar.id AND s.missing = 0 AND {}))",
                library.sql("al.library_id"),
                library.sql("s.library_id")
            ),
        };
        let sql = format!(
            "SELECT ar.id, ar.name, ar.cover_art, ar.rating, ar.loved,
               (SELECT COUNT(*) FROM albums al WHERE al.artist_id = ar.id AND {al}),
               (SELECT COUNT(*) FROM songs s WHERE s.artist_id = ar.id AND s.missing = 0 AND {sg})
             FROM artists ar WHERE {scope} ORDER BY ar.name COLLATE NOCASE, ar.rid",
            al = library.sql("al.library_id"),
            sg = library.sql("s.library_id"),
        );
        self.read(|c| {
            let mut st = c.prepare_cached(&sql)?;
            let rows = st
                .query_map([], |r| {
                    Ok(ArtistRow {
                        id: r.get(0)?,
                        name: r.get(1)?,
                        cover_art: r.get(2)?,
                        rating: r.get(3)?,
                        loved: r.get(4)?,
                        album_count: r.get(5)?,
                        song_count: r.get(6)?,
                    })
                })?
                .collect::<Result<_, _>>()?;
            Ok(rows)
        })
    }

    /// Albums by one artist, newest release first.
    pub fn artist_albums(&self, artist_id: &str, library: &LibraryFilter) -> Result<Vec<AlbumRow>> {
        let sql = format!(
            "SELECT {} FROM albums a WHERE a.artist_id = ?1 AND {} ORDER BY a.year DESC, a.name COLLATE NOCASE",
            AlbumRow::COLUMNS,
            library.sql("a.library_id")
        );
        self.read(|c| {
            let mut st = c.prepare_cached(&sql)?;
            Ok(st
                .query_map([artist_id], AlbumRow::from_row)?
                .collect::<Result<_, _>>()?)
        })
    }

    /// Playlists, by name.
    pub fn playlists(&self) -> Result<Vec<PlaylistRow>> {
        self.read(|c| {
            let mut st = c.prepare(
                "SELECT id, name, public, owner, song_count, duration, smart, rules FROM playlists
                 ORDER BY name COLLATE NOCASE, rid",
            )?;
            let rows = st
                .query_map([], |r| {
                    Ok(PlaylistRow {
                        id: r.get(0)?,
                        name: r.get(1)?,
                        public: r.get(2)?,
                        owner: r.get(3)?,
                        song_count: r.get(4)?,
                        duration: r.get(5)?,
                        smart: r.get(6)?,
                        rules: r.get(7)?,
                    })
                })?
                .collect::<Result<_, _>>()?;
            Ok(rows)
        })
    }

    /// The songs of a playlist in order (songs not in the library are skipped).
    pub fn playlist_songs(&self, playlist_id: &str) -> Result<Vec<SongRow>> {
        self.read(|c| {
            let sql = format!(
                "SELECT {} FROM playlist_songs ps JOIN songs s ON s.id = ps.song_id
                 WHERE ps.playlist_id = ?1 AND s.missing = 0 ORDER BY ps.position",
                SongRow::COLUMNS
            );
            let mut st = c.prepare_cached(&sql)?;
            Ok(st
                .query_map([playlist_id], SongRow::from_row)?
                .collect::<Result<_, _>>()?)
        })
    }

    fn facets(&self, library: &LibraryFilter, expr: &str, order: &str) -> Result<Vec<Facet>> {
        let sql = format!(
            "SELECT {expr} AS v, COUNT(*) FROM songs s
             WHERE s.missing = 0 AND {} AND {expr} IS NOT NULL AND {expr} <> ''
             GROUP BY v ORDER BY {order}",
            library.sql("s.library_id")
        );
        self.read(|c| {
            let mut st = c.prepare_cached(&sql)?;
            let rows = st
                .query_map([], |r| {
                    let v: Value = r.get(0)?;
                    let value = match v {
                        Value::Text(t) => t,
                        Value::Integer(i) => i.to_string(),
                        other => format!("{other:?}"),
                    };
                    Ok(Facet {
                        value,
                        count: r.get(1)?,
                    })
                })?
                .collect::<Result<_, _>>()?;
            Ok(rows)
        })
    }

    /// Genres with song counts, most common first.
    pub fn genres(&self, library: &LibraryFilter) -> Result<Vec<Facet>> {
        self.facets(library, "s.genre", "COUNT(*) DESC, v COLLATE NOCASE")
    }

    /// File formats (suffix, lower case) with song counts.
    pub fn formats(&self, library: &LibraryFilter) -> Result<Vec<Facet>> {
        self.facets(library, "LOWER(s.suffix)", "COUNT(*) DESC, v")
    }

    /// Decades (start year) with song counts, oldest first.
    pub fn decades(&self, library: &LibraryFilter) -> Result<Vec<Facet>> {
        self.facets(library, "(s.year / 10) * 10", "v")
    }

    /// Row counts for the sidebar.
    pub fn counts(&self, library: &LibraryFilter) -> Result<Counts> {
        self.read(|c| {
            let artists = if library.library_ids.is_none() {
                c.query_row("SELECT COUNT(*) FROM artists", [], |r| r.get(0))?
            } else {
                let sql = format!(
                    "SELECT COUNT(*) FROM artists ar WHERE EXISTS (SELECT 1 FROM albums al \
                     WHERE al.artist_id = ar.id AND {}) OR EXISTS (SELECT 1 FROM songs s \
                     WHERE s.artist_id = ar.id AND s.missing = 0 AND {})",
                    library.sql("al.library_id"),
                    library.sql("s.library_id")
                );
                c.query_row(&sql, [], |r| r.get(0))?
            };
            let songs = c.query_row(
                &format!(
                    "SELECT COUNT(*) FROM songs s WHERE s.missing = 0 AND {}",
                    library.sql("s.library_id")
                ),
                [],
                |r| r.get(0),
            )?;
            let albums = c.query_row(
                &format!(
                    "SELECT COUNT(*) FROM albums a WHERE {}",
                    library.sql("a.library_id")
                ),
                [],
                |r| r.get(0),
            )?;
            let playlists = c.query_row("SELECT COUNT(*) FROM playlists", [], |r| r.get(0))?;
            Ok(Counts {
                songs,
                albums,
                artists,
                playlists,
            })
        })
    }
}
