//! Smart playlist criteria run against a populated in-memory library.

use std::collections::BTreeSet;
use std::time::Instant;

use jiff::Timestamp;
use ndp_library::{Error, Library, LibraryRecord, PlaylistRecord, SongRecord};
use ndp_smart::{CompileOptions, Criteria, templates};
use serde_json::{Value, json};

fn now() -> Timestamp {
    "2024-06-15T12:00:00Z".parse().unwrap()
}

fn opts() -> CompileOptions {
    CompileOptions::new(now())
}

/// Thirty songs: library 1 holds the first twenty, library 2 the last ten.
fn songs() -> Vec<SongRecord> {
    let artists = ["Alpha Band", "Beta Trio", "Gamma Duo"];
    let genres = ["Jazz", "Rock", "Pop"];
    (0..30usize)
        .map(|i| {
            let genre = genres[(i / 3) % 3];
            let mut tags = vec![
                ("genre".to_owned(), genre.to_owned()),
                (
                    "mood".to_owned(),
                    if i % 2 == 0 { "calm" } else { "tense" }.to_owned(),
                ),
            ];
            if i % 10 == 0 {
                tags.push(("label".to_owned(), "Blue Note".to_owned()));
            }
            let play_count = (i % 4) as i64;
            SongRecord {
                id: format!("s{i:02}"),
                library_id: if i < 20 { 1 } else { 2 },
                title: if i % 5 == 0 {
                    format!("Blue Moon {i}")
                } else {
                    format!("Track {i}")
                },
                artist: Some(artists[i % 3].to_owned()),
                genre: Some(genre.to_owned()),
                year: Some(1980 + i as i64),
                rating: (i % 6) as i64,
                play_count,
                last_played: (play_count > 0)
                    .then(|| format!("2024-06-{:02}T00:00:00Z", 1 + i % 14)),
                created_at: Some(format!("2024-05-{:02}T00:00:00Z", 1 + i)),
                loved: i % 7 == 0,
                comment: (i % 8 == 0).then(|| "Live at the club".to_owned()),
                tags,
                ..SongRecord::default()
            }
        })
        .collect()
}

fn library() -> (Library, Vec<SongRecord>) {
    let lib = Library::open_in_memory().unwrap();
    let data = songs();
    let libraries = [1, 2].map(|id| LibraryRecord {
        id,
        name: format!("Library {id}"),
        path: None,
    });
    lib.upsert_libraries(&libraries).unwrap();
    lib.upsert_songs(&data).unwrap();
    lib.replace_playlists(&[PlaylistRecord {
        id: "pl1".into(),
        name: "Picks".into(),
        song_ids: vec!["s01".into(), "s04".into(), "s05".into()],
        ..PlaylistRecord::default()
    }])
    .unwrap();
    (lib, data)
}

fn criteria(v: Value) -> Criteria {
    Criteria::from_value(v).unwrap()
}

fn run(lib: &Library, v: Value) -> Vec<String> {
    lib.smart_query(&criteria(v), &opts())
        .unwrap()
        .into_iter()
        .map(|r| r.id)
        .collect()
}

/// Checks `rule` (wrapped in `all`) against a Rust predicate over the data,
/// and that the count agrees with the rows.
#[track_caller]
fn check(lib: &Library, data: &[SongRecord], rule: Value, want: impl Fn(&SongRecord) -> bool) {
    let c = criteria(json!({ "all": [rule.clone()] }));
    let got: BTreeSet<String> = run(lib, json!({ "all": [rule.clone()] }))
        .into_iter()
        .collect();
    let expect: BTreeSet<String> = data
        .iter()
        .filter(|s| want(s))
        .map(|s| s.id.clone())
        .collect();
    assert_eq!(got, expect, "rows for {rule}");
    assert_eq!(
        lib.smart_count(&c, &opts()).unwrap(),
        expect.len() as u64,
        "count for {rule}"
    );
}

fn day(s: &SongRecord) -> Option<&str> {
    s.last_played.as_deref().map(|d| &d[..10])
}

#[test]
fn all_seventeen_operators() {
    let (lib, d) = library();
    check(&lib, &d, json!({"is": {"artist": "beta trio"}}), |s| {
        s.artist.as_deref() == Some("Beta Trio")
    });
    check(&lib, &d, json!({"isNot": {"artist": "Beta Trio"}}), |s| {
        s.artist.as_deref() != Some("Beta Trio")
    });
    check(&lib, &d, json!({"gt": {"rating": 3}}), |s| s.rating > 3);
    check(&lib, &d, json!({"lt": {"year": 1985}}), |s| {
        s.year < Some(1985)
    });
    check(&lib, &d, json!({"contains": {"title": "BLUE"}}), |s| {
        s.title.contains("Blue")
    });
    check(&lib, &d, json!({"notContains": {"title": "blue"}}), |s| {
        !s.title.contains("Blue")
    });
    check(&lib, &d, json!({"startsWith": {"title": "track 1"}}), |s| {
        s.title.starts_with("Track 1")
    });
    check(&lib, &d, json!({"endsWith": {"title": "0"}}), |s| {
        s.title.ends_with('0')
    });
    check(
        &lib,
        &d,
        json!({"inTheRange": {"year": [1990, 1999]}}),
        |s| (Some(1990)..=Some(1999)).contains(&s.year),
    );
    check(
        &lib,
        &d,
        json!({"before": {"lastplayed": "2024-06-05"}}),
        |s| day(s).is_some_and(|x| x < "2024-06-05"),
    );
    check(
        &lib,
        &d,
        json!({"after": {"lastplayed": "2024-06-10"}}),
        |s| day(s).is_some_and(|x| x > "2024-06-10"),
    );
    // Three days back from the clock is 2024-06-12T12:00:00Z.
    let cutoff = "2024-06-12T12:00:00Z";
    check(&lib, &d, json!({"inTheLast": {"lastplayed": 3}}), |s| {
        s.last_played.as_deref().is_some_and(|x| x >= cutoff)
    });
    check(&lib, &d, json!({"notInTheLast": {"lastplayed": 3}}), |s| {
        s.last_played.as_deref().is_none_or(|x| x < cutoff)
    });
    let in_pl = |s: &SongRecord| ["s01", "s04", "s05"].contains(&s.id.as_str());
    check(&lib, &d, json!({"inPlaylist": {"id": "pl1"}}), in_pl);
    check(&lib, &d, json!({"notInPlaylist": {"id": "pl1"}}), |s| {
        !in_pl(s)
    });
    check(&lib, &d, json!({"isMissing": {"comment": true}}), |s| {
        s.comment.is_none()
    });
    check(&lib, &d, json!({"isPresent": {"comment": true}}), |s| {
        s.comment.is_some()
    });
}

#[test]
fn nested_any_all_and_negation() {
    let (lib, d) = library();
    let rule = json!({"all": [
        {"any": [
            {"is": {"genre": "jazz"}},
            {"all": [{"gt": {"rating": 3}}, {"is": {"loved": false}}]}
        ]},
        {"lt": {"year": 2000}}
    ]});
    let got: BTreeSet<_> = run(&lib, rule).into_iter().collect();
    let expect: BTreeSet<_> = d
        .iter()
        .filter(|s| {
            (s.genre.as_deref() == Some("Jazz") || (s.rating > 3 && !s.loved))
                && s.year < Some(2000)
        })
        .map(|s| s.id.clone())
        .collect();
    assert!(!expect.is_empty());
    assert_eq!(got, expect);
}

#[test]
fn tag_rules() {
    let (lib, d) = library();
    check(&lib, &d, json!({"is": {"mood": "calm"}}), |s| {
        s.tags.contains(&("mood".into(), "calm".into()))
    });
    check(&lib, &d, json!({"isNot": {"mood": "calm"}}), |s| {
        !s.tags.contains(&("mood".into(), "calm".into()))
    });
    check(&lib, &d, json!({"contains": {"label": "note"}}), |s| {
        s.tags
            .iter()
            .any(|(k, v)| k == "label" && v.contains("Note"))
    });
    // A custom tag; songs without it match the negative rule.
    check(&lib, &d, json!({"notContains": {"label": "note"}}), |s| {
        s.tags.iter().all(|(k, _)| k != "label")
    });
}

#[test]
fn sort_limit_and_percent() {
    let (lib, _) = library();
    assert_eq!(
        run(
            &lib,
            json!({"all": [{"gt": {"year": 0}}], "sort": "year", "order": "desc", "limit": 5})
        ),
        ["s29", "s28", "s27", "s26", "s25"]
    );
    assert_eq!(
        run(
            &lib,
            json!({"all": [{"gt": {"year": 0}}], "sort": "-year,title", "limit": 2})
        ),
        ["s29", "s28"]
    );
    // 10 percent of 30 songs.
    let pct = json!({"all": [{"gt": {"year": 0}}], "sort": "year", "limitPercent": 10});
    assert_eq!(run(&lib, pct.clone()), ["s00", "s01", "s02"]);
    assert_eq!(lib.smart_count(&criteria(pct), &opts()).unwrap(), 3);
    // Random order still honours the limit.
    let random = json!({"all": [{"gt": {"year": 0}}], "sort": "random", "limit": 7});
    assert_eq!(run(&lib, random.clone()).len(), 7);
    assert_eq!(lib.smart_count(&criteria(random), &opts()).unwrap(), 7);
    // A preview page cap.
    let capped = CompileOptions {
        page_limit: Some(4),
        ..opts()
    };
    let all = criteria(json!({"all": [{"gt": {"year": 0}}]}));
    assert_eq!(lib.smart_query(&all, &capped).unwrap().len(), 4);
    assert_eq!(lib.smart_count(&all, &capped).unwrap(), 4);
}

#[test]
fn library_filter() {
    let (lib, d) = library();
    let all = criteria(json!({"all": [{"gt": {"year": 0}}]}));
    for (ids, want) in [(vec![2], 10), (vec![1], 20), (vec![1, 2], 30), (vec![], 0)] {
        let o = CompileOptions {
            library_ids: Some(ids.clone()),
            ..opts()
        };
        assert_eq!(lib.smart_query(&all, &o).unwrap().len(), want, "{ids:?}");
        assert_eq!(lib.smart_count(&all, &o).unwrap(), want as u64);
    }
    assert_eq!(d.len(), 30);
}

#[test]
fn templates_run() {
    let (lib, d) = library();
    let ids = |c: &Criteria| -> Vec<String> {
        lib.smart_query(c, &opts())
            .unwrap()
            .into_iter()
            .map(|r| r.id)
            .collect()
    };

    let recent = ids(&templates::recently_added());
    let want = d
        .iter()
        .filter(|s| s.created_at.as_deref() >= Some("2024-05-16T12:00:00Z"))
        .count();
    assert_eq!(recent.len(), want);
    assert_eq!(recent.first().map(String::as_str), Some("s29"));

    let never: BTreeSet<_> = ids(&templates::never_played()).into_iter().collect();
    let want: BTreeSet<_> = d
        .iter()
        .filter(|s| s.play_count == 0)
        .map(|s| s.id.clone())
        .collect();
    assert_eq!(never, want);

    let top = ids(&templates::top_rated());
    assert_eq!(top.len(), d.iter().filter(|s| s.rating > 3).count());
    let rating_of = |id: &String| d.iter().find(|s| &s.id == id).unwrap().rating;
    assert!(top.windows(2).all(|w| rating_of(&w[0]) >= rating_of(&w[1])));

    let forgotten = ids(&templates::forgotten_favourites());
    let want = d
        .iter()
        .filter(|s| {
            s.loved
                && s.last_played
                    .as_deref()
                    .is_none_or(|x| x < "2023-12-18T12:00:00Z")
        })
        .count();
    assert_eq!(forgotten.len(), want);
    assert!(want > 0);

    for c in [
        templates::recently_added(),
        templates::never_played(),
        templates::top_rated(),
        templates::forgotten_favourites(),
    ] {
        assert_eq!(
            lib.smart_count(&c, &opts()).unwrap(),
            lib.smart_query(&c, &opts()).unwrap().len() as u64
        );
    }
}

#[test]
fn unsupported_criteria_map_to_an_error() {
    let (lib, _) = library();
    let bad = criteria(json!({"all": [{"inPlaylist": {"title": "x"}}]}));
    assert!(matches!(
        lib.smart_query(&bad, &opts()),
        Err(Error::Unsupported(_))
    ));
    assert!(matches!(
        lib.smart_count(&bad, &opts()),
        Err(Error::Unsupported(_))
    ));
}

#[test]
#[ignore = "timing test: run with --release -- --ignored --nocapture"]
fn preview_of_100k_songs_under_100ms() {
    let t0 = Instant::now();
    let lib = Library::open_in_memory().unwrap();
    let genres = ["Jazz", "Rock", "Pop", "Folk", "Soul"];
    let mut batch = Vec::with_capacity(5000);
    for i in 0..100_000usize {
        let genre = genres[i % 5];
        batch.push(SongRecord {
            id: format!("s{i}"),
            library_id: 1 + (i % 2) as i64,
            title: format!("Song number {i}"),
            artist: Some(format!("Artist {}", i % 500)),
            genre: Some(genre.into()),
            year: Some(1950 + (i % 75) as i64),
            rating: (i % 6) as i64,
            play_count: (i % 9) as i64,
            tags: vec![("genre".into(), genre.into())],
            ..SongRecord::default()
        });
        if batch.len() == 5000 {
            lib.upsert_songs(&batch).unwrap();
            batch.clear();
        }
    }
    println!("populated in {:?}", t0.elapsed());
    let c = criteria(json!({
        "all": [
            {"is": {"genre": "jazz"}},
            {"gt": {"rating": 2}},
            {"inTheRange": {"year": [1970, 2000]}}
        ],
        "sort": "title",
        "limit": 5000
    }));
    for _ in 0..3 {
        let start = Instant::now();
        let n = lib.smart_count(&c, &opts()).unwrap();
        let first = lib
            .smart_query(
                &c,
                &CompileOptions {
                    page_limit: Some(50),
                    ..opts()
                },
            )
            .unwrap();
        let took = start.elapsed();
        println!("preview: {n} matches, first {} rows, {took:?}", first.len());
        assert!(took.as_millis() < 100, "too slow: {took:?}");
    }
}
