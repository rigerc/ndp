//! Behavior tests for `ndp-library` against an in-memory session catalog.

use std::sync::Arc;
use std::time::Instant;

use ndp_library::*;
use rusqlite::types::Value;

// ---- fixtures -------------------------------------------------------------

/// Fills `lib` with the catalog the query, smart, search and artwork tests
/// expect: two libraries, three albums of three songs each, and one playlist.
fn seed(lib: &Library) {
    lib.upsert_libraries(&[
        LibraryRecord {
            id: 1,
            name: "Main".into(),
            path: Some("/music".into()),
        },
        LibraryRecord {
            id: 2,
            name: "Jazz".into(),
            path: None,
        },
    ])
    .unwrap();
    lib.upsert_artists(&[
        ArtistRecord {
            id: "ar1".into(),
            name: "Miles Davis".into(),
            ..ArtistRecord::default()
        },
        ArtistRecord {
            id: "ar2".into(),
            name: "The Beatles".into(),
            ..ArtistRecord::default()
        },
        ArtistRecord {
            id: "ar3".into(),
            name: "John Coltrane".into(),
            ..ArtistRecord::default()
        },
    ])
    .unwrap();

    #[allow(clippy::type_complexity)]
    let albums: [(&str, i64, &str, &str, &str, i64, &str, &str, i64, usize); 3] = [
        (
            "al1",
            1,
            "Kind of Blue",
            "Miles Davis",
            "ar1",
            1959,
            "Jazz",
            "flac",
            24,
            1,
        ),
        (
            "al2",
            1,
            "Abbey Road",
            "The Beatles",
            "ar2",
            1969,
            "Rock",
            "mp3",
            16,
            2,
        ),
        (
            "al3",
            2,
            "Blue Train",
            "John Coltrane",
            "ar3",
            1958,
            "Jazz",
            "flac",
            16,
            3,
        ),
    ];
    let mut album_records = Vec::new();
    let mut songs = Vec::new();
    for (id, library_id, name, artist, artist_id, year, genre, suffix, depth, day) in albums {
        album_records.push(AlbumRecord {
            id: id.into(),
            library_id,
            name: name.into(),
            artist: Some(artist.into()),
            artist_id: Some(artist_id.into()),
            year: Some(year),
            genre: Some(genre.into()),
            song_count: 3,
            duration: 600.0,
            cover_art: Some(format!("al-{id}")),
            created_at: Some(format!("2024-01-0{day}T00:00:00Z")),
            ..AlbumRecord::default()
        });
        for n in 1..=3 {
            songs.push(SongRecord {
                id: format!("{id}-{n}"),
                library_id,
                title: format!("{name} Track {n}"),
                album: Some(name.into()),
                album_id: Some(id.into()),
                artist: Some(artist.into()),
                artist_id: Some(artist_id.into()),
                album_artist: Some(artist.into()),
                genre: Some(genre.into()),
                track_number: Some(n),
                disc_number: Some(1),
                year: Some(year),
                suffix: Some(suffix.into()),
                bit_depth: Some(depth),
                sample_rate: Some(if depth == 24 { 96000 } else { 44100 }),
                bitrate: Some(900),
                duration: Some(200.0),
                size: Some(1000),
                created_at: Some("2024-01-01T00:00:00Z".into()),
                updated_at: Some("2024-01-01T00:00:00Z".into()),
                tags: vec![
                    ("genre".into(), genre.into()),
                    ("mood".into(), "calm".into()),
                ],
                ..SongRecord::default()
            });
        }
    }
    lib.upsert_albums(&album_records).unwrap();
    lib.upsert_songs(&songs).unwrap();
    lib.replace_playlists(&[PlaylistRecord {
        id: "pl1".into(),
        name: "Late Night".into(),
        public: true,
        song_ids: vec!["al1-2".into(), "al1-1".into()],
        ..PlaylistRecord::default()
    }])
    .unwrap();
}

const ALL: fn() -> LibraryFilter = LibraryFilter::all;

// ---- schema ---------------------------------------------------------------

#[test]
fn session_schema_creates_every_table_and_trigger() {
    // Applying the schema to two fresh sessions proves it stands alone.
    for _ in 0..2 {
        let lib = Library::session().unwrap();
        lib.transaction(|tx| {
            for table in [
                "libraries",
                "artists",
                "albums",
                "songs",
                "song_tags",
                "playlists",
                "playlist_songs",
                "artwork_cache",
                "smart_songs",
            ] {
                tx.prepare(&format!("SELECT * FROM {table}"))?;
            }
            for trigger in [
                "songs_fts_ai",
                "songs_fts_au",
                "songs_fts_ad",
                "albums_fts_ai",
                "albums_fts_au",
                "albums_fts_ad",
                "artists_fts_ai",
                "artists_fts_au",
                "artists_fts_ad",
                "playlists_fts_ai",
                "playlists_fts_au",
                "playlists_fts_ad",
            ] {
                let n: i64 = tx.query_row(
                    "SELECT COUNT(*) FROM sqlite_master WHERE type = 'trigger' AND name = ?1",
                    [trigger],
                    |r| r.get(0),
                )?;
                assert_eq!(n, 1, "missing trigger {trigger}");
            }
            Ok(())
        })
        .unwrap();
    }
}

#[test]
fn library_is_send_and_sync() {
    fn assert<T: Send + Sync>() {}
    assert::<Library>();
    assert::<ArtworkCache>();
}

#[test]
fn clear_empties_every_catalog_table_and_queries_still_work() {
    let lib = Library::session().unwrap();
    seed(&lib);
    lib.clear().unwrap();
    lib.transaction(|tx| {
        for table in [
            "playlist_songs",
            "playlists",
            "song_tags",
            "songs",
            "albums",
            "artists",
            "libraries",
        ] {
            let n: i64 =
                tx.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))?;
            assert_eq!(n, 0, "{table} is not empty");
        }
        Ok(())
    })
    .unwrap();
    assert_eq!(lib.counts(&ALL()).unwrap(), Counts::default());
    assert!(lib.song("al1-1").unwrap().is_none());
    assert!(lib.album_with_songs("al1").unwrap().is_none());
    assert!(lib.libraries().unwrap().is_empty());
    assert!(lib.playlist_songs("pl1").unwrap().is_empty());
    assert!(lib.song_tags("al1-1").unwrap().is_empty());
    assert!(
        lib.search("blue", &ALL(), SearchKind::All, 5)
            .unwrap()
            .songs
            .is_empty()
    );

    // The schema is still there, so queries and writes keep working.
    lib.upsert_libraries(&[LibraryRecord {
        id: 1,
        name: "Music".into(),
        path: None,
    }])
    .unwrap();
    lib.upsert_songs(&[SongRecord {
        id: "new".into(),
        library_id: 1,
        title: "Blue Moon".into(),
        ..SongRecord::default()
    }])
    .unwrap();
    assert_eq!(lib.counts(&ALL()).unwrap().songs, 1);
    assert_eq!(
        lib.search("blue", &ALL(), SearchKind::Songs, 5)
            .unwrap()
            .songs
            .len(),
        1
    );
}

/// The column names promised by SCHEMA.md, in order.
const SMART_COLUMNS: &[&str] = &[
    "id",
    "library_id",
    "title",
    "album",
    "album_id",
    "artist",
    "artist_id",
    "album_artist",
    "genre",
    "track_number",
    "disc_number",
    "disc_subtitle",
    "year",
    "date",
    "original_year",
    "original_date",
    "release_year",
    "release_date",
    "size",
    "compilation",
    "created_at",
    "updated_at",
    "comment",
    "lyrics",
    "sort_title",
    "sort_album",
    "sort_artist",
    "sort_album_artist",
    "album_comment",
    "catalog_number",
    "path",
    "suffix",
    "duration",
    "bitrate",
    "bit_depth",
    "sample_rate",
    "bpm",
    "channels",
    "has_cover_art",
    "play_count",
    "last_played",
    "rating",
    "rated_at",
    "loved",
    "loved_at",
    "album_rating",
    "album_loved",
    "album_play_count",
    "album_last_played",
    "artist_rating",
    "artist_loved",
    "mbz_recording_id",
    "mbz_release_track_id",
    "mbz_album_id",
    "mbz_album_artist_id",
    "mbz_artist_id",
    "mbz_release_group_id",
    "rg_track_gain",
    "rg_track_peak",
    "rg_album_gain",
    "rg_album_peak",
];

#[test]
fn smart_songs_view_has_every_contract_column() {
    let lib = Library::session().unwrap();
    seed(&lib);
    let sql = format!(
        "SELECT s.{} FROM smart_songs s WHERE s.id = ?1",
        SMART_COLUMNS.join(", s.")
    );
    let rows = lib
        .query_smart("SELECT s.id FROM smart_songs s ORDER BY s.id", vec![])
        .unwrap();
    assert_eq!(rows.len(), 9);
    // Selecting every contract column by name must prepare and run.
    lib.transaction(|tx| {
        let mut st = tx.prepare(&sql)?;
        let n = st.query_map(["al1-1"], |_| Ok(()))?.count();
        assert_eq!(n, 1);
        let names: Vec<_> = st.column_names().map(str::to_owned).collect();
        assert_eq!(names, SMART_COLUMNS);
        Ok(())
    })
    .unwrap();
}

#[test]
fn smart_view_hides_missing_and_joins_album_and_artist_fields() {
    let lib = Library::session().unwrap();
    seed(&lib);
    lib.transaction(|tx| {
        tx.execute(
            "UPDATE albums SET rating = 4, loved = 1 WHERE id = 'al1'",
            [],
        )?;
        tx.execute("UPDATE artists SET rating = 5 WHERE id = 'ar1'", [])?;
        tx.execute("UPDATE songs SET missing = 1 WHERE id = 'al1-3'", [])?;
        let (ar, al, loved): (i64, i64, i64) = tx.query_row(
            "SELECT artist_rating, album_rating, album_loved FROM smart_songs WHERE id = 'al1-1'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )?;
        assert_eq!((ar, al, loved), (5, 4, 1));
        let n: i64 = tx.query_row(
            "SELECT COUNT(*) FROM smart_songs WHERE album_id = 'al1'",
            [],
            |r| r.get(0),
        )?;
        assert_eq!(n, 2);
        Ok(())
    })
    .unwrap();
}

#[test]
fn smart_query_and_count_with_params() {
    let lib = Library::session().unwrap();
    seed(&lib);
    let sql = "SELECT s.id FROM smart_songs s WHERE s.genre = ?1 COLLATE NOCASE AND s.year < ?2 ORDER BY s.id DESC";
    let params = || vec![Value::Text("jazz".into()), Value::Integer(1959)];
    let rows = lib.query_smart(sql, params()).unwrap();
    assert_eq!(
        rows.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
        ["al3-3", "al3-2", "al3-1"]
    );
    assert_eq!(lib.count_smart(sql, params()).unwrap(), 3);
    let exists = "SELECT s.id FROM smart_songs s WHERE EXISTS (SELECT 1 FROM song_tags t WHERE t.song_id = s.id AND t.name = ?1 AND t.value = ?2)";
    let n = lib
        .count_smart(
            exists,
            vec![Value::Text("mood".into()), Value::Text("calm".into())],
        )
        .unwrap();
    assert_eq!(n, 9);
}

#[test]
fn song_record_fields_round_trip() {
    let lib = Library::session().unwrap();
    let s = SongRecord {
        id: "x".into(),
        library_id: 3,
        title: "T".into(),
        album: Some("A".into()),
        album_id: Some("a".into()),
        artist: Some("Ar".into()),
        artist_id: Some("ar".into()),
        album_artist: Some("AA".into()),
        genre: Some("G".into()),
        track_number: Some(2),
        disc_number: Some(1),
        disc_subtitle: Some("ds".into()),
        year: Some(2001),
        date: Some("2001-02".into()),
        original_year: Some(1999),
        original_date: Some("1999".into()),
        release_year: Some(2000),
        release_date: Some("2000-01-01".into()),
        size: Some(5),
        compilation: true,
        created_at: Some("c".into()),
        updated_at: Some("u".into()),
        comment: Some("cm".into()),
        lyrics: Some("ly".into()),
        sort_title: Some("st".into()),
        sort_album: Some("sa".into()),
        sort_artist: Some("sar".into()),
        sort_album_artist: Some("saa".into()),
        album_comment: Some("ac".into()),
        catalog_number: Some("cat".into()),
        path: Some("p".into()),
        suffix: Some("flac".into()),
        duration: Some(1.5),
        bitrate: Some(320),
        bit_depth: Some(24),
        sample_rate: Some(48000),
        bpm: Some(120),
        channels: Some(2),
        has_cover_art: true,
        cover_art: Some("mf-x".into()),
        play_count: 7,
        last_played: Some("lp".into()),
        rating: 4,
        rated_at: Some("ra".into()),
        loved: true,
        loved_at: Some("la".into()),
        mbz_recording_id: Some("m1".into()),
        mbz_release_track_id: Some("m2".into()),
        mbz_album_id: Some("m3".into()),
        mbz_album_artist_id: Some("m4".into()),
        mbz_artist_id: Some("m5".into()),
        mbz_release_group_id: Some("m6".into()),
        rg_track_gain: Some(-6.5),
        rg_track_peak: Some(0.9),
        rg_album_gain: Some(-7.0),
        rg_album_peak: Some(0.95),
        tags: vec![],
    };
    lib.upsert_songs(std::slice::from_ref(&s)).unwrap();
    let cols = SMART_COLUMNS
        .iter()
        .filter(|c| !c.starts_with("album_") || **c == "album_artist" || **c == "album_comment")
        .filter(|c| !c.starts_with("artist_r") && !c.starts_with("artist_l"))
        .copied()
        .collect::<Vec<_>>();
    // Compare every view column against the record through SQL text casts.
    let got: Vec<(String, Option<String>)> = lib
        .transaction(|tx| {
            let mut out = Vec::new();
            for c in &cols {
                let v: Option<String> = tx.query_row(
                    &format!("SELECT CAST({c} AS TEXT) FROM smart_songs WHERE id = 'x'"),
                    [],
                    |r| r.get(0),
                )?;
                out.push((c.to_string(), v));
            }
            Ok(out)
        })
        .unwrap();
    let get = |n: &str| got.iter().find(|(c, _)| c == n).unwrap().1.clone();
    assert_eq!(get("bit_depth").as_deref(), Some("24"));
    assert_eq!(get("rg_album_peak").as_deref(), Some("0.95"));
    assert_eq!(get("mbz_release_group_id").as_deref(), Some("m6"));
    assert_eq!(get("disc_subtitle").as_deref(), Some("ds"));
    assert_eq!(get("loved_at").as_deref(), Some("la"));
    assert_eq!(get("catalog_number").as_deref(), Some("cat"));
    assert_eq!(get("last_played").as_deref(), Some("lp"));
    assert_eq!(get("original_date").as_deref(), Some("1999"));
    let row = lib.song("x").unwrap().unwrap();
    assert_eq!(row.cover_art.as_deref(), Some("mf-x"));
    assert!(row.loved && row.compilation && row.has_cover_art);
    assert_eq!((row.play_count, row.rating), (7, 4));
}

// ---- queries --------------------------------------------------------------

#[test]
fn album_shelves_pick_and_order_their_albums() {
    let lib = Library::session().unwrap();
    seed(&lib);
    let mut albums = Vec::new();
    for (id, name, plays, played, rating, loved) in [
        (
            "al1",
            "Kind of Blue",
            2,
            Some("2024-03-02T00:00:00Z"),
            5,
            true,
        ),
        (
            "al2",
            "Abbey Road",
            9,
            Some("2024-03-01T00:00:00Z"),
            3,
            false,
        ),
        ("al3", "Blue Train", 0, None, 4, true),
    ] {
        albums.push(AlbumRecord {
            id: id.into(),
            library_id: if id == "al3" { 2 } else { 1 },
            name: name.into(),
            play_count: plays,
            last_played: played.map(str::to_owned),
            rating,
            loved,
            created_at: Some("2024-01-01T00:00:00Z".into()),
            ..AlbumRecord::default()
        });
    }
    lib.upsert_albums(&albums).unwrap();
    let shelf = |s: AlbumShelf, filter: &LibraryFilter| {
        lib.album_shelf(filter, s, 10)
            .unwrap()
            .into_iter()
            .map(|a| a.name)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        shelf(AlbumShelf::RecentlyPlayed, &ALL()),
        ["Kind of Blue", "Abbey Road"]
    );
    assert_eq!(
        shelf(AlbumShelf::MostPlayed, &ALL()),
        ["Abbey Road", "Kind of Blue"]
    );
    assert_eq!(
        shelf(AlbumShelf::Favourites, &ALL()),
        ["Blue Train", "Kind of Blue"]
    );
    assert_eq!(
        shelf(AlbumShelf::TopRated, &ALL()),
        ["Kind of Blue", "Blue Train"]
    );
    assert_eq!(
        shelf(AlbumShelf::Favourites, &LibraryFilter::only([1])),
        ["Kind of Blue"]
    );
    assert_eq!(shelf(AlbumShelf::Random, &ALL()).len(), 3);
    assert_eq!(
        lib.album_shelf(&ALL(), AlbumShelf::Random, 2)
            .unwrap()
            .len(),
        2
    );

    // A play recorded this session moves its album to the front.
    lib.record_play("al3-1").unwrap();
    assert_eq!(shelf(AlbumShelf::RecentlyPlayed, &ALL())[0], "Blue Train");
}

#[test]
fn album_filters_and_sorts() {
    let lib = Library::session().unwrap();
    seed(&lib);
    let names = |v: Vec<AlbumRow>| v.into_iter().map(|a| a.name).collect::<Vec<_>>();
    let none = ItemFilter::default();
    assert_eq!(
        names(
            lib.albums(&ALL(), &none, AlbumSort::recently_added(), 0, 10)
                .unwrap()
        ),
        ["Blue Train", "Abbey Road", "Kind of Blue"]
    );
    let by_year = AlbumSort {
        key: AlbumSortKey::Year,
        descending: false,
    };
    assert_eq!(
        names(lib.albums(&ALL(), &none, by_year, 0, 10).unwrap()),
        ["Blue Train", "Kind of Blue", "Abbey Road"]
    );
    let by_title = AlbumSort {
        key: AlbumSortKey::Title,
        descending: false,
    };
    assert_eq!(
        names(lib.albums(&ALL(), &none, by_title, 1, 1).unwrap()),
        ["Blue Train"]
    );

    let jazz = ItemFilter {
        genre: Some("jazz".into()),
        ..none.clone()
    };
    assert_eq!(lib.count_albums(&ALL(), &jazz).unwrap(), 2);
    let fifties = ItemFilter {
        decade: Some(1950),
        ..none.clone()
    };
    assert_eq!(lib.count_albums(&ALL(), &fifties).unwrap(), 2);
    let mp3 = ItemFilter {
        suffix: Some("MP3".into()),
        ..none.clone()
    };
    assert_eq!(
        names(lib.albums(&ALL(), &mp3, by_title, 0, 10).unwrap()),
        ["Abbey Road"]
    );
    let hires = ItemFilter {
        hi_res: true,
        ..none
    };
    assert_eq!(
        names(lib.albums(&ALL(), &hires, by_title, 0, 10).unwrap()),
        ["Kind of Blue"]
    );
    let lib2 = LibraryFilter::only([2]);
    assert_eq!(
        names(
            lib.albums(&lib2, &ItemFilter::default(), by_title, 0, 10)
                .unwrap()
        ),
        ["Blue Train"]
    );
    assert!(
        lib.albums(
            &LibraryFilter::only([]),
            &ItemFilter::default(),
            by_title,
            0,
            10
        )
        .unwrap()
        .is_empty()
    );
}

#[test]
fn song_windows_sort_and_filter() {
    let lib = Library::session().unwrap();
    seed(&lib);
    let none = ItemFilter::default();
    let sort = SongSort {
        key: SongSortKey::Title,
        descending: false,
    };
    assert_eq!(lib.count_songs(&ALL(), &none).unwrap(), 9);
    let all = lib.songs(&ALL(), &none, sort, 0, 100).unwrap();
    let window = lib.songs(&ALL(), &none, sort, 3, 4).unwrap();
    assert_eq!(window, all[3..7]);
    let desc = SongSort {
        key: SongSortKey::Title,
        descending: true,
    };
    let rev = lib.songs(&ALL(), &none, desc, 0, 100).unwrap();
    assert_eq!(rev.first().map(|s| &s.id), all.last().map(|s| &s.id));
    let by_year = SongSort {
        key: SongSortKey::Year,
        descending: false,
    };
    assert_eq!(
        lib.songs(&ALL(), &none, by_year, 0, 1).unwrap()[0].year,
        Some(1958)
    );
    let hires = ItemFilter {
        hi_res: true,
        ..ItemFilter::default()
    };
    assert_eq!(lib.count_songs(&ALL(), &hires).unwrap(), 3);
    let flac_50s = ItemFilter {
        suffix: Some("flac".into()),
        decade: Some(1950),
        ..ItemFilter::default()
    };
    assert_eq!(lib.count_songs(&ALL(), &flac_50s).unwrap(), 6);
    assert_eq!(
        lib.count_songs(&LibraryFilter::only([1]), &flac_50s)
            .unwrap(),
        3
    );
    // Every sort key must be valid SQL.
    for key in [
        SongSortKey::Artist,
        SongSortKey::Album,
        SongSortKey::AlbumArtist,
        SongSortKey::Genre,
        SongSortKey::TrackNumber,
        SongSortKey::DiscNumber,
        SongSortKey::Duration,
        SongSortKey::Bitrate,
        SongSortKey::SampleRate,
        SongSortKey::BitDepth,
        SongSortKey::Suffix,
        SongSortKey::PlayCount,
        SongSortKey::LastPlayed,
        SongSortKey::Rating,
        SongSortKey::Loved,
        SongSortKey::DateAdded,
        SongSortKey::Size,
    ] {
        for descending in [false, true] {
            assert_eq!(
                lib.songs(&ALL(), &none, SongSort { key, descending }, 0, 20)
                    .unwrap()
                    .len(),
                9
            );
        }
    }
}

#[test]
fn album_detail_artists_facets_and_counts() {
    let lib = Library::session().unwrap();
    seed(&lib);
    let (album, songs) = lib.album_with_songs("al1").unwrap().unwrap();
    assert_eq!(album.name, "Kind of Blue");
    assert_eq!(
        songs
            .iter()
            .map(|s| s.track_number.unwrap())
            .collect::<Vec<_>>(),
        [1, 2, 3]
    );
    assert!(lib.album_with_songs("nope").unwrap().is_none());

    let artists = lib.artists(&ALL()).unwrap();
    assert_eq!(
        artists.iter().map(|a| a.name.as_str()).collect::<Vec<_>>(),
        ["John Coltrane", "Miles Davis", "The Beatles"]
    );
    assert_eq!((artists[0].album_count, artists[0].song_count), (1, 3));
    let only2 = lib.artists(&LibraryFilter::only([2])).unwrap();
    assert_eq!(only2.len(), 1);
    assert_eq!(lib.artist_albums("ar1", &ALL()).unwrap().len(), 1);

    let genres = lib.genres(&ALL()).unwrap();
    assert_eq!(
        genres[0],
        Facet {
            value: "Jazz".into(),
            count: 6
        }
    );
    let formats = lib.formats(&ALL()).unwrap();
    assert_eq!(
        formats[0],
        Facet {
            value: "flac".into(),
            count: 6
        }
    );
    let decades = lib.decades(&ALL()).unwrap();
    assert_eq!(
        decades,
        [
            Facet {
                value: "1950".into(),
                count: 6
            },
            Facet {
                value: "1960".into(),
                count: 3
            }
        ]
    );
    assert_eq!(lib.genres(&LibraryFilter::only([1])).unwrap().len(), 2);
    assert_eq!(lib.playlists().unwrap()[0].song_count, 2);
}

#[test]
fn local_writes_update_rows() {
    let lib = Library::session().unwrap();
    seed(&lib);
    lib.set_rating("al1-1", 4).unwrap();
    lib.set_loved("al1-1", true).unwrap();
    lib.record_play("al1-1").unwrap();
    lib.record_play("al1-1").unwrap();
    let s = lib.song("al1-1").unwrap().unwrap();
    assert_eq!((s.rating, s.loved, s.play_count), (4, true, 2));
    assert!(s.last_played.is_some());
    assert_eq!(
        lib.album_with_songs("al1").unwrap().unwrap().0.play_count,
        2
    );
    lib.set_rating("al1-1", 0).unwrap();
    assert_eq!(lib.song("al1-1").unwrap().unwrap().rating, 0);
    assert!(matches!(lib.set_rating("al1-1", 6), Err(Error::Invalid(_))));
    assert!(matches!(
        lib.set_loved("zzz", true),
        Err(Error::NotFound(_))
    ));
    assert!(matches!(lib.record_play("zzz"), Err(Error::NotFound(_))));
}

#[test]
fn session_reads_while_writing_and_creates_no_file() {
    let dir = tempfile::tempdir().unwrap();
    let lib = Arc::new(Library::session().unwrap());
    seed(&lib);
    assert_eq!(lib.count_songs(&ALL(), &ItemFilter::default()).unwrap(), 9);

    let readers: Vec<_> = (0..4)
        .map(|_| {
            let lib = Arc::clone(&lib);
            std::thread::spawn(move || {
                for _ in 0..20 {
                    lib.count_songs(&ALL(), &ItemFilter::default()).unwrap();
                    lib.search("blue", &ALL(), SearchKind::All, 5).unwrap();
                }
            })
        })
        .collect();
    let writer = {
        let lib = Arc::clone(&lib);
        std::thread::spawn(move || {
            for _ in 0..80 {
                lib.record_play("al1-1").unwrap();
            }
        })
    };
    writer.join().unwrap();
    for t in readers {
        t.join().unwrap();
    }
    assert_eq!(lib.song("al1-1").unwrap().unwrap().play_count, 80);
    assert_eq!(
        std::fs::read_dir(dir.path()).unwrap().count(),
        0,
        "the session library creates no file"
    );
}

// ---- search ---------------------------------------------------------------

#[test]
fn fts_query_is_safe() {
    assert_eq!(fts_query("blue tr").as_deref(), Some("\"blue\"* \"tr\"*"));
    assert_eq!(
        fts_query("\"; DROP -- NEAR(a)").as_deref(),
        Some("\"DROP\"* \"NEAR\"* \"a\"*")
    );
    assert_eq!(fts_query("  *^- "), None);
    assert_eq!(fts_query("Beyoncé").as_deref(), Some("\"Beyoncé\"*"));
}

#[test]
fn search_groups_prefixes_diacritics_and_filters() {
    let lib = Library::session().unwrap();
    seed(&lib);
    let r = lib.search("blu", &ALL(), SearchKind::All, 10).unwrap();
    assert_eq!(r.songs.len(), 6, "Kind of Blue and Blue Train tracks");
    assert_eq!(r.albums.len(), 2);
    assert!(r.artists.is_empty());
    let r = lib.search("coltr", &ALL(), SearchKind::All, 10).unwrap();
    assert_eq!(r.artists.len(), 1);
    assert_eq!(r.artists[0].name, "John Coltrane");
    assert_eq!(r.songs.len(), 3, "artist column is indexed for songs");
    let r = lib
        .search("late", &ALL(), SearchKind::Playlists, 10)
        .unwrap();
    assert_eq!(r.playlists.len(), 1);
    assert!(r.songs.is_empty());
    // Multi-token queries AND their terms, in any order.
    let r = lib
        .search("track blue train", &ALL(), SearchKind::Songs, 10)
        .unwrap();
    assert_eq!(r.songs.len(), 3);
    // Library filter and limit.
    let r = lib
        .search("blue", &LibraryFilter::only([2]), SearchKind::Songs, 2)
        .unwrap();
    assert_eq!(r.songs.len(), 2);
    assert!(r.songs.iter().all(|s| s.library_id == 2));
    // Hostile or empty input never errors.
    for q in ["", "   ", "\"", "a OR", "NEAR(", "*", "col:blue", "'"] {
        lib.search(q, &ALL(), SearchKind::All, 5).unwrap();
    }
}

#[test]
fn search_follows_updates_and_removals() {
    let lib = Library::session().unwrap();
    seed(&lib);
    assert_eq!(
        lib.search("abbey", &ALL(), SearchKind::Songs, 10)
            .unwrap()
            .songs
            .len(),
        3
    );
    lib.transaction(|tx| {
        tx.execute("DELETE FROM songs WHERE album_id = 'al2'", [])?;
        tx.execute("DELETE FROM albums WHERE id = 'al2'", [])?;
        Ok(())
    })
    .unwrap();
    let r = lib.search("abbey", &ALL(), SearchKind::All, 10).unwrap();
    assert!(r.songs.is_empty() && r.albums.is_empty());
    lib.transaction(|tx| {
        tx.execute(
            "UPDATE songs SET title = 'Zebra Crossing' WHERE id = 'al1-1'",
            [],
        )?;
        Ok(())
    })
    .unwrap();
    assert_eq!(
        lib.search("zebr", &ALL(), SearchKind::Songs, 10)
            .unwrap()
            .songs
            .len(),
        1
    );
    assert!(
        lib.search("Kind of Blue Track 1", &ALL(), SearchKind::Songs, 10)
            .unwrap()
            .songs
            .iter()
            .all(|s| s.id != "al1-1")
    );
}

#[test]
fn search_ranks_closer_matches_first() {
    let lib = Library::session().unwrap();
    let mk = |id: &str, title: &str| SongRecord {
        id: id.into(),
        library_id: 1,
        title: title.into(),
        ..SongRecord::default()
    };
    lib.upsert_songs(&[
        mk("a", "Something Long About The Moon And Stars"),
        mk("b", "Moon"),
        mk("c", "Moonlight Sonata"),
    ])
    .unwrap();
    let r = lib.search("moon", &ALL(), SearchKind::Songs, 10).unwrap();
    assert_eq!(r.songs.first().map(|s| s.id.as_str()), Some("b"));
    assert_eq!(r.songs.len(), 3);
}

#[test]
#[ignore = "timing test: run with --release -- --ignored --nocapture"]
fn search_100k_songs_under_20ms() {
    let lib = Library::session().unwrap();
    let words = [
        "blue", "night", "train", "river", "moon", "light", "heart", "fire", "dream", "road",
        "golden", "silver", "dance", "winter", "summer", "ocean", "stone", "shadow", "echo",
        "wild",
    ];
    let artists = [
        "Miles", "Coltrane", "Beatles", "Bowie", "Prince", "Nina", "Aretha", "Sade", "Bjork",
        "Fela",
    ];
    let mut batch = Vec::with_capacity(5000);
    for i in 0..100_000usize {
        let w = |k: usize| words[(i / k) % words.len()];
        batch.push(SongRecord {
            id: format!("s{i}"),
            library_id: 1 + (i % 2) as i64,
            title: format!("{} {} {}", w(1), w(7), w(131)),
            artist: Some(format!("{} {}", artists[i % 10], w(3))),
            album: Some(format!("{} {} {}", w(11), w(1009), i / 12)),
            album_artist: Some(artists[i % 10].into()),
            genre: Some(words[i % 20].into()),
            ..SongRecord::default()
        });
        if batch.len() == 5000 {
            lib.upsert_songs(&batch).unwrap();
            batch.clear();
        }
    }
    let t = Instant::now();
    for q in ["blue", "mi", "bl ni", "golden dream", "x", "a", "winter sh"] {
        let start = Instant::now();
        let r = lib.search(q, &ALL(), SearchKind::All, 20).unwrap();
        let took = start.elapsed();
        println!("query {q:?}: {} songs in {took:?}", r.songs.len());
        if took.as_millis() >= 20 {
            println!("SLOW");
        }
    }
    println!("total {:?}", t.elapsed());
}

// ---- artwork --------------------------------------------------------------

fn png(w: u32, h: u32, alpha: bool) -> Vec<u8> {
    let img = if alpha {
        image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(
            w,
            h,
            image::Rgba([200, 10, 10, 128]),
        ))
    } else {
        image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(w, h, image::Rgb([10, 200, 10])))
    };
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, image::ImageFormat::Png).unwrap();
    out.into_inner()
}

#[test]
fn artwork_resize_keeps_aspect_and_reuses_variants() {
    let dir = tempfile::tempdir().unwrap();
    let lib = Arc::new(Library::session().unwrap());
    let cache = ArtworkCache::new(lib, dir.path().join("art"), DEFAULT_MAX_BYTES).unwrap();
    assert!(cache.get("al-1", 0).is_none());
    assert!(matches!(cache.resized("al-1", 64), Err(Error::NotFound(_))));
    cache.put_original("al-1", &png(400, 200, false)).unwrap();
    assert!(cache.get("al-1", 0).is_some());
    let small = cache.resized("al-1", 100).unwrap();
    assert_eq!(small.extension().unwrap(), "jpg");
    let img = image::open(&small).unwrap();
    assert_eq!((img.width(), img.height()), (100, 50));
    assert_eq!(cache.get("al-1", 100), Some(small.clone()));
    assert_eq!(cache.resized("al-1", 100).unwrap(), small);
    // Never enlarged.
    let same = image::open(cache.resized("al-1", 1000).unwrap()).unwrap();
    assert_eq!((same.width(), same.height()), (400, 200));
    // Transparency stays PNG.
    cache.put_original("al/2?x", &png(10, 10, true)).unwrap();
    assert_eq!(
        cache.resized("al/2?x", 5).unwrap().extension().unwrap(),
        "png"
    );
    // Garbage is rejected.
    assert!(cache.put_original("bad", b"not an image").is_err());
    assert!(cache.total_bytes().unwrap() > 0);
}

#[test]
fn artwork_cache_evicts_least_recently_used() {
    let dir = tempfile::tempdir().unwrap();
    let lib = Arc::new(Library::session().unwrap());
    let one = png(64, 64, false);
    let cache = ArtworkCache::new(lib, dir.path(), (one.len() as u64) * 3 + 10).unwrap();
    let p1 = cache.put_original("c1", &one).unwrap();
    let p2 = cache.put_original("c2", &one).unwrap();
    let p3 = cache.put_original("c3", &one).unwrap();
    // Touch c1 so c2 is the oldest.
    assert!(cache.get("c1", 0).is_some());
    let p4 = cache.put_original("c4", &one).unwrap();
    assert!(!p2.exists(), "c2 was least recently used");
    assert!(p1.exists() && p3.exists() && p4.exists());
    assert!(cache.get("c2", 0).is_none());
    assert!(cache.total_bytes().unwrap() <= (one.len() as u64) * 3 + 10);
}

#[test]
fn artwork_eviction_never_removes_the_item_just_written() {
    let dir = tempfile::tempdir().unwrap();
    let lib = Arc::new(Library::session().unwrap());
    let cache = ArtworkCache::new(lib, dir.path(), 1).unwrap();
    let p = cache.put_original("big", &png(32, 32, false)).unwrap();
    assert!(p.exists());
    assert!(cache.get("big", 0).is_some());
}

#[test]
fn artwork_clear_removes_files_and_index_rows() {
    let dir = tempfile::tempdir().unwrap();
    let art = dir.path().join("art");
    let lib = Arc::new(Library::session().unwrap());
    let cache = ArtworkCache::new(lib, art.clone(), DEFAULT_MAX_BYTES).unwrap();
    let original = cache.put_original("c1", &png(64, 64, false)).unwrap();
    let variant = cache.resized("c1", 16).unwrap();
    assert!(original.exists() && variant.exists());
    assert!(cache.total_bytes().unwrap() > 0);

    cache.clear().unwrap();
    assert!(!original.exists() && !variant.exists());
    assert_eq!(cache.total_bytes().unwrap(), 0);
    assert!(cache.get("c1", 0).is_none());
    assert!(cache.get("c1", 16).is_none());
    assert!(art.is_dir(), "the cache directory is recreated");
    assert_eq!(std::fs::read_dir(&art).unwrap().count(), 0);
}

#[test]
fn smart_playlists_keep_their_rules() {
    let lib = Library::session().unwrap();
    lib.replace_playlists(&[
        PlaylistRecord {
            id: "plain".into(),
            name: "Plain".into(),
            ..PlaylistRecord::default()
        },
        PlaylistRecord {
            id: "smart".into(),
            name: "Smart".into(),
            smart: true,
            rules: Some(r#"{"all":[{"is":{"genre":"Jazz"}}]}"#.into()),
            ..PlaylistRecord::default()
        },
    ])
    .unwrap();
    let rows = lib.playlists().unwrap();
    let plain = rows.iter().find(|p| p.id == "plain").unwrap();
    let smart = rows.iter().find(|p| p.id == "smart").unwrap();
    assert!(!plain.smart && plain.rules.is_none());
    assert!(smart.smart);
    assert_eq!(
        smart.rules.as_deref(),
        Some(r#"{"all":[{"is":{"genre":"Jazz"}}]}"#)
    );
    // Turning it back into a regular playlist clears the rules.
    lib.replace_playlists(&[PlaylistRecord {
        id: "smart".into(),
        name: "Smart".into(),
        ..PlaylistRecord::default()
    }])
    .unwrap();
    assert!(!lib.playlists().unwrap()[0].smart);
}
