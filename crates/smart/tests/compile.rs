//! Runs compiled rules against an in-memory SQLite database that mimics the
//! library crate's `smart_songs` view (as a plain table) and helper tables.

use jiff::Timestamp;
use ndp_smart::{CompileOptions, Criteria, SqlValue, Unsupported, compile};
use rusqlite::types::Value as Sql;
use rusqlite::{Connection, params_from_iter};
use serde_json::{Value, json};

const COLUMNS: &str = "id TEXT PRIMARY KEY, library_id INTEGER, title TEXT, album TEXT, album_id TEXT,
 artist TEXT, artist_id TEXT, album_artist TEXT, genre TEXT, track_number INTEGER, disc_number INTEGER,
 disc_subtitle TEXT, year INTEGER, date TEXT, original_year INTEGER, original_date TEXT,
 release_year INTEGER, release_date TEXT, size INTEGER, compilation INTEGER, created_at TEXT,
 updated_at TEXT, comment TEXT, lyrics TEXT, sort_title TEXT, sort_album TEXT, sort_artist TEXT,
 sort_album_artist TEXT, album_comment TEXT, catalog_number TEXT, path TEXT, suffix TEXT,
 duration REAL, bitrate INTEGER, bit_depth INTEGER, sample_rate INTEGER, bpm INTEGER, channels INTEGER,
 has_cover_art INTEGER, play_count INTEGER, last_played TEXT, rating INTEGER, rated_at TEXT,
 loved INTEGER, loved_at TEXT, album_rating INTEGER, album_loved INTEGER, album_play_count INTEGER,
 album_last_played TEXT, artist_rating INTEGER, artist_loved INTEGER, mbz_recording_id TEXT,
 mbz_release_track_id TEXT, mbz_album_id TEXT, mbz_album_artist_id TEXT, mbz_artist_id TEXT,
 mbz_release_group_id TEXT, rg_track_gain REAL, rg_track_peak REAL, rg_album_gain REAL, rg_album_peak REAL";

fn now() -> Timestamp {
    "2024-06-15T12:00:00Z".parse().expect("timestamp")
}

fn t(s: &str) -> Sql {
    Sql::Text(s.to_owned())
}
fn i(n: i64) -> Sql {
    Sql::Integer(n)
}

fn add(db: &Connection, cols: &[(&str, Sql)]) {
    let names: Vec<_> = cols.iter().map(|(n, _)| *n).collect();
    let marks = vec!["?"; cols.len()].join(",");
    db.execute(
        &format!(
            "INSERT INTO smart_songs ({}) VALUES ({marks})",
            names.join(",")
        ),
        params_from_iter(cols.iter().map(|(_, v)| v.clone())),
    )
    .expect("insert song");
    // Every song gets its genre column as a tag too.
    let id = cols[0].1.clone();
    if let Some((_, Sql::Text(g))) = cols.iter().find(|(n, _)| *n == "genre") {
        tag(db, &id, "genre", g);
    }
}

fn tag(db: &Connection, id: &Sql, name: &str, value: &str) {
    db.execute(
        "INSERT INTO song_tags (song_id, name, value) VALUES (?, ?, ?)",
        (id, name, value),
    )
    .expect("insert tag");
}

/// Twenty songs. See each test for the rows it expects.
fn library() -> Connection {
    let db = Connection::open_in_memory().expect("open");
    db.execute_batch(&format!(
        "CREATE TABLE smart_songs ({COLUMNS});
         CREATE TABLE song_tags (song_id TEXT, name TEXT, value TEXT);
         CREATE TABLE playlists (id TEXT PRIMARY KEY, name TEXT, public INTEGER);
         CREATE TABLE playlist_songs (playlist_id TEXT, position INTEGER, song_id TEXT);
         INSERT INTO playlists VALUES ('pl1', 'Mine', 1), ('pl2', 'Other', 1);
         INSERT INTO playlist_songs VALUES ('pl1', 0, 's01'), ('pl1', 1, 's04'), ('pl2', 0, 's10');"
    ))
    .expect("schema");

    // (id, library, title, artist, album, genre, year, plays, rating, loved, added, last played)
    #[allow(clippy::type_complexity)]
    let rows: [(
        &str,
        i64,
        &str,
        &str,
        &str,
        Option<&str>,
        Option<i64>,
        Option<i64>,
        Option<i64>,
        i64,
        &str,
        Option<&str>,
    ); 20] = [
        (
            "s01",
            1,
            "Blue Train",
            "John Coltrane",
            "Blue Train",
            Some("Jazz"),
            Some(1957),
            Some(5),
            Some(5),
            1,
            "2024-06-10T08:00:00Z",
            Some("2024-06-12T20:00:00Z"),
        ),
        (
            "s02",
            1,
            "So What",
            "Miles Davis",
            "Kind of Blue",
            Some("Jazz"),
            Some(1959),
            Some(0),
            Some(0),
            0,
            "2024-05-01T08:00:00Z",
            None,
        ),
        (
            "s03",
            1,
            "Giant Steps",
            "John Coltrane",
            "Giant Steps",
            Some("Jazz"),
            Some(1960),
            Some(2),
            Some(4),
            0,
            "2023-01-01T08:00:00Z",
            Some("2023-02-01T08:00:00Z"),
        ),
        (
            "s04",
            1,
            "Take Five",
            "Dave Brubeck",
            "Time Out",
            Some("Jazz"),
            Some(1959),
            Some(10),
            Some(5),
            1,
            "2022-03-01T08:00:00Z",
            Some("2024-06-14T08:00:00Z"),
        ),
        (
            "s05",
            1,
            "Paranoid Android",
            "Radiohead",
            "OK Computer",
            Some("Rock"),
            Some(1997),
            Some(3),
            Some(4),
            0,
            "2021-01-01T08:00:00Z",
            Some("2024-01-01T08:00:00Z"),
        ),
        (
            "s06",
            1,
            "Karma Police",
            "Radiohead",
            "OK Computer",
            Some("Rock"),
            Some(1997),
            Some(0),
            Some(0),
            0,
            "2024-06-14T08:00:00Z",
            None,
        ),
        (
            "s07",
            1,
            "Creep",
            "Radiohead",
            "Pablo Honey",
            Some("Rock"),
            Some(1993),
            Some(7),
            Some(3),
            0,
            "2020-01-01T08:00:00Z",
            Some("2024-06-01T08:00:00Z"),
        ),
        (
            "s08",
            1,
            "Come As You Are",
            "Nirvana",
            "Nevermind",
            Some("Rock"),
            Some(1991),
            Some(1),
            Some(2),
            0,
            "2020-01-01T08:00:00Z",
            Some("2022-01-01T08:00:00Z"),
        ),
        (
            "s09",
            1,
            "Smells Like Teen Spirit",
            "Nirvana",
            "Nevermind",
            Some("Rock"),
            Some(1991),
            Some(0),
            Some(0),
            1,
            "2020-01-01T08:00:00Z",
            None,
        ),
        (
            "s10",
            1,
            "Alright",
            "Kendrick Lamar",
            "To Pimp a Butterfly",
            Some("Hip-Hop"),
            Some(2015),
            Some(4),
            Some(5),
            1,
            "2019-01-01T08:00:00Z",
            Some("2024-05-20T08:00:00Z"),
        ),
        (
            "s11",
            2,
            "HUMBLE.",
            "Kendrick Lamar",
            "DAMN.",
            Some("Hip-Hop"),
            Some(2017),
            Some(8),
            Some(4),
            0,
            "2019-01-01T08:00:00Z",
            Some("2024-06-15T09:00:00Z"),
        ),
        (
            "s12",
            2,
            "Blue in Green",
            "Miles Davis",
            "Kind of Blue",
            Some("Jazz"),
            Some(1959),
            Some(1),
            Some(3),
            0,
            "2024-06-01T00:00:00Z",
            Some("2024-06-02T00:00:00Z"),
        ),
        (
            "s13",
            2,
            "Around the World",
            "Daft Punk",
            "Homework",
            Some("Electronic"),
            Some(1997),
            Some(0),
            Some(0),
            0,
            "2024-06-15T11:00:00Z",
            None,
        ),
        (
            "s14",
            2,
            "One More Time",
            "Daft Punk",
            "Discovery",
            Some("Electronic"),
            Some(2001),
            Some(6),
            Some(4),
            1,
            "2018-01-01T08:00:00Z",
            Some("2024-06-10T08:00:00Z"),
        ),
        (
            "s15",
            2,
            "Roygbiv",
            "Boards of Canada",
            "Music Has the Right to Children",
            Some("Electronic"),
            Some(1998),
            Some(2),
            None,
            0,
            "2018-01-01T08:00:00Z",
            Some("2023-12-31T23:59:59Z"),
        ),
        (
            "s16",
            2,
            "100% Real_Deal",
            "The Band",
            "Special",
            Some("Folk"),
            None,
            Some(0),
            Some(0),
            0,
            "2018-01-01T08:00:00Z",
            None,
        ),
        (
            "s17",
            2,
            "No Genre Song",
            "Anon",
            "Untitled",
            None,
            Some(2000),
            Some(0),
            Some(0),
            0,
            "2018-01-01T08:00:00Z",
            None,
        ),
        (
            "s18",
            2,
            "Blue Moon",
            "Frank Sinatra",
            "Songs for Swingin' Lovers",
            Some("Pop"),
            Some(1956),
            Some(1),
            Some(3),
            0,
            "2018-01-01T08:00:00Z",
            Some("2024-06-15T11:59:59Z"),
        ),
        (
            "s19",
            2,
            "Echoes",
            "Pink Floyd",
            "Meddle",
            Some("Rock"),
            Some(1971),
            Some(2),
            Some(5),
            0,
            "2018-01-01T08:00:00Z",
            Some("2024-06-15T12:00:00Z"),
        ),
        (
            "s20",
            3,
            "Elsewhere",
            "Remote Artist",
            "Far Away",
            Some("Jazz"),
            Some(1999),
            Some(0),
            Some(0),
            0,
            "2024-06-01T08:00:00Z",
            None,
        ),
    ];
    for (id, lib, title, artist, album, genre, year, plays, rating, loved, added, last) in rows {
        let mut cols: Vec<(&str, Sql)> = vec![
            ("id", t(id)),
            ("library_id", i(lib)),
            ("title", t(title)),
            ("artist", t(artist)),
            ("album", t(album)),
            ("created_at", t(added)),
            ("loved", i(loved)),
        ];
        if let Some(g) = genre {
            cols.push(("genre", t(g)));
        }
        if let Some(y) = year {
            cols.push(("year", i(y)));
        }
        if let Some(p) = plays {
            cols.push(("play_count", i(p)));
        }
        if let Some(r) = rating {
            cols.push(("rating", i(r)));
        }
        if let Some(l) = last {
            cols.push(("last_played", t(l)));
        }
        add(&db, &cols);
    }
    // Per-song extras, set after insertion.
    db.execute_batch(
        "UPDATE smart_songs SET comment = 'Live at Newport' WHERE id IN ('s01', 's04');
         UPDATE smart_songs SET comment = '' WHERE id = 's02';
         UPDATE smart_songs SET lyrics = 'la la' WHERE id = 's14';
         UPDATE smart_songs SET lyrics = '' WHERE id = 's13';
         UPDATE smart_songs SET date = '1959-08-17', release_date = '1959-08' WHERE id IN ('s02', 's12');
         UPDATE smart_songs SET date = '1997-05-21' WHERE id = 's05';
         UPDATE smart_songs SET date = '1997' WHERE id = 's06';
         UPDATE smart_songs SET bitrate = 320 WHERE id IN ('s05', 's06');
         UPDATE smart_songs SET bitrate = 1000 WHERE id = 's01';
         UPDATE smart_songs SET compilation = 1 WHERE id = 's18';
         UPDATE smart_songs SET compilation = 0 WHERE id != 's18';
         UPDATE smart_songs SET mbz_artist_id = 'abc' WHERE id = 's19';",
    )
    .expect("extras");
    let s = |id: &str| Sql::Text(id.into());
    tag(&db, &s("s01"), "genre", "Hard Bop");
    tag(&db, &s("s05"), "mood", "Anxious");
    tag(&db, &s("s14"), "mood", "Happy");
    tag(&db, &s("s14"), "mood", "Dance");
    tag(&db, &s("s10"), "Custom Tag".to_lowercase().as_str(), "x");
    db
}

fn param(p: &SqlValue) -> Sql {
    match p {
        SqlValue::Null => Sql::Null,
        SqlValue::Integer(n) => Sql::Integer(*n),
        SqlValue::Real(r) => Sql::Real(*r),
        SqlValue::Text(s) => Sql::Text(s.clone()),
    }
}

fn run(db: &Connection, criteria: &Value, opts: &CompileOptions) -> Vec<String> {
    let c = Criteria::from_value(criteria.clone()).expect("criteria");
    let q = compile(&c, opts).unwrap_or_else(|e| panic!("{criteria}: {e}"));
    assert_eq!(
        q.sql.matches('?').count(),
        q.params.len(),
        "placeholder count: {}",
        q.sql
    );
    let mut stmt = db
        .prepare(&q.sql)
        .unwrap_or_else(|e| panic!("{}: {e}", q.sql));
    let rows = stmt
        .query_map(params_from_iter(q.params.iter().map(param)), |r| {
            r.get::<_, rusqlite::types::Value>(0)
        })
        .expect("query");
    rows.map(|r| match r.expect("row") {
        Sql::Text(s) => s,
        Sql::Integer(n) => n.to_string(),
        other => panic!("{other:?}"),
    })
    .collect()
}

fn opts() -> CompileOptions {
    CompileOptions::new(now())
}

fn ids(rule: Value) -> Vec<String> {
    run(&library(), &json!({"all": [rule]}), &opts())
}

fn assert_ids(rule: Value, expected: &[&str]) {
    let got = ids(rule.clone());
    assert_eq!(got, expected, "{rule}");
}

#[test]
fn op_is() {
    assert_ids(json!({"is": {"title": "BLUE TRAIN"}}), &["s01"]);
    assert_ids(json!({"is": {"year": 1959}}), &["s02", "s04", "s12"]);
    assert_ids(
        json!({"is": {"loved": true}}),
        &["s01", "s04", "s09", "s10", "s14"],
    );
    // Multi-valued genre matches any value; names are case-insensitive.
    assert_ids(json!({"is": {"genre": "hard bop"}}), &["s01"]);
    assert_ids(
        json!({"is": {"playCount": 0}}),
        &["s02", "s06", "s09", "s13", "s16", "s17", "s20"],
    );
    assert_ids(json!({"is": {"date": "1997"}}), &["s05", "s06"]);
    assert_ids(json!({"is": {"date": "1997-05-21"}}), &["s05"]);
    assert_ids(json!({"is": {"dateadded": "2024-06-14"}}), &["s06"]);
    assert_ids(json!({"is": {"mood": "dance"}}), &["s14"]);
    assert_ids(json!({"is": {"custom tag": "X"}}), &["s10"]);
}

#[test]
fn op_is_not() {
    assert_ids(
        json!({"isNot": {"genre": "Rock"}}),
        &[
            "s01", "s02", "s03", "s04", "s10", "s11", "s12", "s13", "s14", "s15", "s16", "s17",
            "s18", "s20",
        ],
    );
    // NULL titles/years count as "not equal".
    assert_ids(
        json!({"isNot": {"year": 1959}}).clone(),
        &[
            "s01", "s03", "s05", "s06", "s07", "s08", "s09", "s10", "s11", "s13", "s14", "s15",
            "s16", "s17", "s18", "s19", "s20",
        ],
    );
    assert_ids(
        json!({"isNot": {"loved": true}}).clone(),
        &[
            "s02", "s03", "s05", "s06", "s07", "s08", "s11", "s12", "s13", "s15", "s16", "s17",
            "s18", "s19", "s20",
        ],
    );
}

#[test]
fn op_gt_and_lt() {
    assert_ids(json!({"gt": {"rating": 4}}), &["s01", "s04", "s10", "s19"]);
    assert_ids(
        json!({"lt": {"year": 1960}}),
        &["s01", "s02", "s04", "s12", "s18"],
    );
    assert_ids(json!({"gt": {"bitrate": 900}}), &["s01"]);
    assert_ids(json!({"gt": {"title": "S"}}), &["s02", "s04", "s09"]);
}

#[test]
fn op_contains_family() {
    assert_ids(
        json!({"contains": {"title": "BLUE"}}),
        &["s01", "s12", "s18"],
    );
    assert_ids(json!({"contains": {"title": "100%"}}), &["s16"]);
    // `_` and `%` are literal, not wildcards.
    assert_ids(json!({"contains": {"title": "R_a"}}), &[]);
    assert_ids(json!({"contains": {"title": "%"}}), &["s16"]);
    assert_ids(
        json!({"startsWith": {"artist": "radio"}}),
        &["s05", "s06", "s07"],
    );
    assert_ids(json!({"endsWith": {"artist": "davis"}}), &["s02", "s12"]);
    assert_ids(json!({"contains": {"comment": "live"}}), &["s01", "s04"]);
    // NULL and empty comments are not "contains live".
    assert_eq!(ids(json!({"notContains": {"comment": "live"}})).len(), 18);
    assert_ids(json!({"contains": {"genre": "bop"}}), &["s01"]);
    // Negative tag rules need no matching tag value, so a song with no tags passes.
    let no_rock = ids(json!({"notContains": {"genre": "rock"}}));
    assert_eq!(no_rock.len(), 14);
    assert!(no_rock.contains(&"s17".to_owned()) && !no_rock.contains(&"s05".to_owned()));
}

#[test]
fn op_in_the_range() {
    assert_ids(
        json!({"inTheRange": {"year": [1990, 1997]}}),
        &["s05", "s06", "s07", "s08", "s09", "s13"],
    );
    assert_ids(
        json!({"inTheRange": {"rating": [4, 5]}}),
        &["s01", "s03", "s04", "s05", "s10", "s11", "s14", "s19"],
    );
    assert_ids(
        json!({"inTheRange": {"dateadded": ["2024-06-14", "2024-06-15"]}}),
        &["s06", "s13"],
    );
    assert_ids(
        json!({"inTheRange": {"title": ["a", "b"]}}),
        &["s10", "s13"],
    );
}

#[test]
fn op_before_and_after() {
    assert_ids(
        json!({"before": {"dateAdded": "2019-01-01"}}),
        &["s14", "s15", "s16", "s17", "s18", "s19"],
    );
    assert_ids(json!({"after": {"dateadded": "2024-06-14"}}), &["s13"]);
    assert_ids(
        json!({"before": {"date": "1998"}}),
        &["s02", "s05", "s06", "s12"],
    );
    assert_ids(json!({"after": {"date": "1959-08"}}), &["s05", "s06"]);
}

#[test]
fn op_in_the_last_and_not_in_the_last() {
    // now = 2024-06-15T12:00:00Z; 1 day back = 2024-06-14T12:00:00Z.
    assert_ids(
        json!({"inTheLast": {"lastplayed": 1}}),
        &["s11", "s18", "s19"],
    );
    assert_ids(
        json!({"inTheLast": {"dateadded": 14}}),
        &["s01", "s06", "s13"],
    );
    assert_ids(
        json!({"notInTheLast": {"lastplayed": 30}}),
        &[
            "s02", "s03", "s05", "s06", "s08", "s09", "s13", "s15", "s16", "s17", "s20",
        ],
    );
}

#[test]
fn op_in_playlist_and_not_in_playlist() {
    assert_ids(json!({"inPlaylist": {"id": "pl1"}}), &["s01", "s04"]);
    assert_eq!(ids(json!({"notInPlaylist": {"id": "pl1"}})).len(), 18);
    assert_ids(json!({"inPlaylist": {"id": "nope"}}), &[]);
}

#[test]
fn op_is_missing_and_is_present() {
    assert_ids(json!({"isMissing": {"year": true}}), &["s16"]);
    assert_ids(json!({"isMissing": {"genre": true}}), &["s17"]);
    assert_ids(
        json!({"isMissing": {"lyrics": true}}).clone(),
        &[
            "s01", "s02", "s03", "s04", "s05", "s06", "s07", "s08", "s09", "s10", "s11", "s12",
            "s13", "s15", "s16", "s17", "s18", "s19", "s20",
        ],
    );
    assert_ids(json!({"isPresent": {"lyrics": true}}), &["s14"]);
    assert_ids(json!({"isPresent": {"comment": true}}), &["s01", "s04"]);
    assert_ids(
        json!({"isMissing": {"lastplayed": true}}),
        &["s02", "s06", "s09", "s13", "s16", "s17", "s20"],
    );
    assert_ids(json!({"isPresent": {"mood": true}}), &["s05", "s14"]);
    assert_ids(
        json!({"isMissing": {"lastplayed": false}}).clone(),
        &ids(json!({"isPresent": {"lastplayed": true}}))
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
    );
    assert_ids(json!({"isPresent": {"mbz_artist_id": true}}), &["s19"]);
}

#[test]
fn groups_nest_and_compose() {
    let db = library();
    let c = json!({"all": [
        {"any": [{"is": {"genre": "Jazz"}}, {"is": {"genre": "Rock"}}]},
        {"all": [{"gt": {"rating": 4}}, {"lt": {"year": 1990}}]}
    ]});
    assert_eq!(run(&db, &c, &opts()), ["s01", "s04", "s19"]);
    let any = json!({"any": [{"is": {"title": "Creep"}}, {"is": {"title": "Echoes"}}]});
    assert_eq!(run(&db, &any, &opts()), ["s07", "s19"]);
    assert_eq!(run(&db, &json!({"all": []}), &opts()).len(), 20);
    assert!(run(&db, &json!({"any": []}), &opts()).is_empty());
}

#[test]
fn sort_order_and_limit() {
    let db = library();
    let base = |extra: Value| {
        let mut v = json!({"all": [{"is": {"genre": "Jazz"}}]});
        v.as_object_mut()
            .expect("obj")
            .extend(extra.as_object().expect("obj").clone());
        v
    };
    // Jazz: s01 1957, s02 1959, s03 1960, s04 1959, s12 1959, s20 1999.
    assert_eq!(
        run(&db, &base(json!({"sort": "year"})), &opts()),
        ["s01", "s02", "s04", "s12", "s03", "s20"]
    );
    assert_eq!(
        run(
            &db,
            &base(json!({"sort": "year", "order": "desc"})),
            &opts()
        ),
        ["s20", "s03", "s02", "s04", "s12", "s01"]
    );
    assert_eq!(
        run(&db, &base(json!({"sort": "-year,title"})), &opts()),
        ["s20", "s03", "s12", "s02", "s04", "s01"]
    );
    assert_eq!(
        run(&db, &base(json!({"sort": "title", "limit": 2})), &opts()),
        ["s12", "s01"]
    );
    assert_eq!(
        run(
            &db,
            &base(json!({"sort": "playcount", "order": "desc", "limit": 1})),
            &opts()
        ),
        ["s04"]
    );
    // Sorting by a tag runs through song_tags.
    assert_eq!(
        run(&db, &base(json!({"sort": "mood", "limit": 6})), &opts()).len(),
        6
    );
    // Random keeps every row, whatever the order.
    let mut random = run(&db, &base(json!({"sort": "random"})), &opts());
    assert_eq!(random.len(), 6);
    random.sort();
    assert_eq!(random, ["s01", "s02", "s03", "s04", "s12", "s20"]);
    let mut limited = run(&db, &base(json!({"sort": "random", "limit": 3})), &opts());
    limited.dedup();
    assert_eq!(limited.len(), 3);
    // limit 0 means unset.
    assert_eq!(run(&db, &base(json!({"limit": 0})), &opts()).len(), 6);
}

#[test]
fn limit_percent() {
    let db = library();
    let c = |pct: u32, sort: &str| json!({"all": [{"is": {"genre": "Rock"}}], "sort": sort, "limitPercent": pct});
    // Rock: s05, s06, s07, s08, s09, s19 (6 songs). 50% = 3, best rating first.
    assert_eq!(run(&db, &c(50, "-rating"), &opts()), ["s19", "s05", "s07"]);
    assert_eq!(run(&db, &c(100, "title"), &opts()).len(), 6);
    // Rounds down: 10% of 6 = 0.6 -> 0, but at least one song.
    assert_eq!(run(&db, &c(10, "-rating"), &opts()), ["s19"]);
    assert_eq!(run(&db, &c(34, "id"), &opts()).len(), 2);
    // No matches stays empty.
    let none = json!({"all": [{"is": {"title": "zzz"}}], "limitPercent": 50});
    assert!(run(&db, &none, &opts()).is_empty());
    // limitPercent wins over limit.
    let both = json!({"all": [{"is": {"genre": "Rock"}}], "limit": 1, "limitPercent": 50, "sort": "title"});
    assert_eq!(run(&db, &both, &opts()).len(), 3);
    // Random and a page limit.
    let rnd = json!({"all": [{"is": {"genre": "Rock"}}], "sort": "random", "limitPercent": 100});
    let page = CompileOptions {
        page_limit: Some(2),
        ..opts()
    };
    assert_eq!(run(&db, &rnd, &page).len(), 2);
    // Sorting by a tag inside the percent form keeps parameters in order.
    let tagged = json!({"all": [{"is": {"genre": "Rock"}}], "sort": "mood", "limitPercent": 50});
    assert_eq!(run(&db, &tagged, &opts()).len(), 3);
}

#[test]
fn library_filter() {
    let db = library();
    let all = json!({"all": [{"is": {"genre": "Jazz"}}]});
    let lib = |ids: Option<Vec<i64>>| CompileOptions {
        library_ids: ids,
        ..opts()
    };
    assert_eq!(
        run(&db, &all, &lib(Some(vec![1]))),
        ["s01", "s02", "s03", "s04"]
    );
    assert_eq!(run(&db, &all, &lib(Some(vec![2, 3]))), ["s12", "s20"]);
    assert!(run(&db, &all, &lib(Some(vec![]))).is_empty());
    // `any` groups are parenthesised before the filter is appended.
    let any = json!({"any": [{"is": {"title": "Creep"}}, {"is": {"title": "Echoes"}}]});
    assert_eq!(run(&db, &any, &lib(Some(vec![2]))), ["s19"]);
}

#[test]
fn count_only_and_page_limit() {
    let db = library();
    let count = CompileOptions {
        count_only: true,
        ..opts()
    };
    let jazz = json!({"all": [{"is": {"genre": "Jazz"}}], "sort": "random"});
    assert_eq!(run(&db, &jazz, &count), ["6"]);
    let limited = json!({"all": [{"is": {"genre": "Jazz"}}], "limit": 4});
    assert_eq!(run(&db, &limited, &count), ["4"]);
    let pct = json!({"all": [{"is": {"genre": "Jazz"}}], "limitPercent": 50});
    assert_eq!(run(&db, &pct, &count), ["3"]);
    let none = json!({"all": [{"is": {"title": "zzz"}}], "limitPercent": 50});
    assert_eq!(run(&db, &none, &count), ["0"]);
    let page = CompileOptions {
        page_limit: Some(2),
        ..opts()
    };
    assert_eq!(run(&db, &jazz, &page).len(), 2);
    let both = CompileOptions {
        page_limit: Some(2),
        count_only: true,
        ..opts()
    };
    assert_eq!(run(&db, &pct, &both), ["2"]);
    assert_eq!(run(&db, &jazz, &both), ["2"]);
}

#[test]
fn templates_run() {
    let db = library();
    for c in [
        ndp_smart::templates::recently_added(),
        ndp_smart::templates::never_played(),
        ndp_smart::templates::top_rated(),
        ndp_smart::templates::forgotten_favourites(),
    ] {
        let _ = run(&db, &c.to_value(), &opts());
    }
    let recent = run(
        &db,
        &ndp_smart::templates::recently_added().to_value(),
        &opts(),
    );
    assert_eq!(recent, ["s13", "s06", "s01", "s20", "s12"]);
    let top = run(&db, &ndp_smart::templates::top_rated().to_value(), &opts());
    assert_eq!(top.len(), 8);
    let forgotten = run(
        &db,
        &ndp_smart::templates::forgotten_favourites().to_value(),
        &opts(),
    );
    assert_eq!(forgotten, ["s09"]);
}

#[test]
fn unsupported_things_are_reported() {
    let o = opts();
    let err = |v: Value| -> Unsupported {
        compile(&Criteria::from_value(v).expect("parse"), &o).expect_err("should be unsupported")
    };
    assert!(
        err(json!({"all": [{"frobnicate": {"title": "x"}}]}))
            .reason
            .contains("frobnicate")
    );
    assert!(
        err(json!({"all": [{"is": {"title": "a", "album": "b"}}]}))
            .reason
            .contains("cannot read")
    );
    assert!(
        err(json!({"all": [{"gt": {"averagerating": 3}}]}))
            .reason
            .contains("averagerating")
    );
    assert!(
        err(json!({"all": [{"inTheLast": {"title": 3}}]}))
            .reason
            .contains("inTheLast")
    );
    assert!(
        err(json!({"all": [{"inPlaylist": {"title": "x"}}]}))
            .reason
            .contains("id")
    );
    assert!(
        err(json!({"all": [{"is": {"id": "x"}}]}))
            .reason
            .contains("inPlaylist")
    );
    assert!(
        err(json!({"all": [{"gt": {"year": "abc"}}]}))
            .reason
            .contains("number")
    );
    assert!(
        err(json!({"all": [{"before": {"date": "yesterday"}}]}))
            .reason
            .contains("date")
    );
    assert!(
        err(json!({"all": [{"inTheRange": {"year": [1]}}]}))
            .reason
            .contains("two")
    );
    assert!(
        err(json!({"all": [{"is": {"title": "x"}}], "sort": "averagerating"}))
            .reason
            .contains("averagerating")
    );
}

#[test]
fn values_are_never_interpolated() {
    let evil = "x'); DROP TABLE smart_songs; --";
    let c = Criteria::from_value(json!({"all": [
        {"is": {"title": evil}}, {"is": {"mood": evil}}, {"inPlaylist": {"id": evil}}
    ]}))
    .expect("parse");
    let q = compile(
        &c,
        &CompileOptions {
            library_ids: Some(vec![7]),
            ..opts()
        },
    )
    .expect("compile");
    assert!(!q.sql.contains("DROP"), "{}", q.sql);
    assert!(!q.sql.contains("x'"));
    assert!(q.params.contains(&SqlValue::Text(evil.into())));
    let db = library();
    run(&db, &c.to_value(), &opts());
    let n: i64 = db
        .query_row("SELECT count(*) FROM smart_songs", [], |r| r.get(0))
        .expect("count");
    assert_eq!(n, 20);
}
