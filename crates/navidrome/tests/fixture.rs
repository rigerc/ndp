//! Integration tests against a real Navidrome from `tool/navidrome-fixture.sh`.
//!
//! ```text
//! export $(tool/navidrome-fixture.sh up | grep '^NDP_')
//! cargo test -p ndp-navidrome -- --ignored
//! ```
//!
//! They need `NDP_NAVIDROME_URL`, `NDP_NAVIDROME_USER` and
//! `NDP_NAVIDROME_PASSWORD`. Navidrome rate limits `POST /auth/login`, so the
//! tests share one native client and never log in more than a few times.

use std::io::{Read, Seek, SeekFrom};

use ndp_navidrome::native::{NativeApi, SongQuery, songs_updated_since};
use ndp_navidrome::subsonic::{
    AlbumListQuery, AlbumListType, SearchQuery, StarTarget, StreamOptions,
};
use ndp_navidrome::{Credentials, Server};

struct Env {
    url: String,
    user: String,
    password: String,
}

fn env() -> Env {
    let get = |key: &str| {
        std::env::var(key)
            .unwrap_or_else(|_| panic!("{key} is not set; run tool/navidrome-fixture.sh up"))
    };
    Env {
        url: get("NDP_NAVIDROME_URL"),
        user: get("NDP_NAVIDROME_USER"),
        password: get("NDP_NAVIDROME_PASSWORD"),
    }
}

async fn connect() -> Server {
    let env = env();
    Server::connect(&env.url, Credentials::password(env.user, env.password))
        .await
        .expect("connect to the fixture")
}

async fn all_albums(server: &Server, page: u32) -> Vec<ndp_navidrome::subsonic::types::Album> {
    let mut query = AlbumListQuery::new(AlbumListType::AlphabeticalByName, page);
    let mut all = Vec::new();
    loop {
        let batch = server
            .subsonic()
            .album_list2(&query)
            .await
            .expect("album page");
        let full = batch.len() == page as usize;
        all.extend(batch);
        if !full {
            return all;
        }
        query = query.next_page();
    }
}

#[tokio::test]
#[ignore = "needs the Navidrome fixture"]
async fn probe_finds_navidrome() {
    let probe = Server::probe(&env().url).await.expect("probe");
    assert!(probe.is_navidrome(), "{probe:?}");
    // Older releases have no /api/v1, which must fall back to ping.
    assert_eq!(probe.api_v1, probe.v1_server.is_some());
    if !probe.api_v1 {
        let ping = probe.subsonic.expect("ping fallback");
        assert!(ping.open_subsonic);
    }
}

#[tokio::test]
#[ignore = "needs the Navidrome fixture"]
async fn connect_reports_capabilities() {
    let server = connect().await;
    let caps = server.capabilities();
    assert!(caps.open_subsonic && caps.native_api, "{caps:?}");
    assert!(caps.form_post && caps.song_lyrics, "{caps:?}");
    // Both are unknown ahead of time; the flags must at least agree with the raw list.
    assert_eq!(
        caps.api_key_auth,
        caps.extensions.contains_key("apiKeyAuthentication")
    );
    assert!(server.native().is_some());
    server
        .subsonic()
        .ping()
        .await
        .expect("ping with the chosen auth mode");
}

#[tokio::test]
#[ignore = "needs the Navidrome fixture"]
async fn wrong_password_is_an_auth_error() {
    let env = env();
    let server = Server::connect(
        &env.url,
        Credentials::password(env.user, "not-the-password"),
    )
    .await
    .expect("connect does not need a valid password");
    let err = server.subsonic().ping().await.expect_err("bad password");
    assert!(matches!(err, ndp_navidrome::Error::Auth(_)), "{err:?}");
}

#[tokio::test]
#[ignore = "needs the Navidrome fixture"]
async fn browse_albums_songs_and_folders() {
    let server = connect().await;
    let sub = server.subsonic();

    let folders = sub.music_folders().await.expect("folders");
    assert_eq!(folders.len(), 2, "two libraries: {folders:?}");

    // Page size 3 forces several pages for the 8 albums.
    let albums = all_albums(&server, 3).await;
    assert_eq!(
        albums.len(),
        8,
        "{:?}",
        albums.iter().map(|a| &a.name).collect::<Vec<_>>()
    );
    let in_one_page = all_albums(&server, 100).await;
    assert_eq!(in_one_page.len(), 8);

    let mut query = AlbumListQuery::new(AlbumListType::AlphabeticalByName, 50);
    query.music_folder_id = Some(folders[1].id.clone());
    let archive = sub.album_list2(&query).await.expect("archive albums");
    assert_eq!(archive.len(), 4);

    let jazz = sub
        .album_list2(&AlbumListQuery::new(
            AlbumListType::ByYear {
                from: 1970,
                to: 1979,
            },
            50,
        ))
        .await
        .expect("1970s albums");
    assert!(jazz.len() >= 3, "{jazz:?}");

    let midnight = albums
        .iter()
        .find(|a| a.name == "Midnight Sines")
        .expect("album");
    let album = sub.album(&midnight.id).await.expect("getAlbum");
    assert_eq!(album.song.len(), 5);
    let first = &album.song[0];
    assert_eq!(first.suffix.as_deref(), Some("flac"));
    assert_eq!(first.bit_depth, Some(24));
    assert_eq!(first.sampling_rate, Some(44100));
    assert_eq!(first.year, Some(1974));
    assert_eq!(first.genre.as_deref(), Some("Jazz"));
    let gain = first
        .replay_gain
        .as_ref()
        .and_then(|r| r.track_gain)
        .expect("replay gain");
    assert!((gain + 3.5).abs() < 0.01, "{gain}");
    assert!(first.created.is_some());

    let song = sub.song(&first.id).await.expect("getSong");
    assert_eq!(song.title, first.title);

    let missing = sub.song("does-not-exist").await.expect_err("missing song");
    assert!(
        matches!(missing, ndp_navidrome::Error::NotFound(_)),
        "{missing:?}"
    );

    // The file Symphonia cannot decode is still indexed.
    let wma = sub
        .search3(&SearchQuery::new("Odd One Out"))
        .await
        .expect("search wma");
    assert!(
        wma.song.iter().any(|s| s.suffix.as_deref() == Some("wma")),
        "{wma:?}"
    );
}

#[tokio::test]
#[ignore = "needs the Navidrome fixture"]
async fn search3_finds_songs_albums_and_artists() {
    let server = connect().await;
    let result = server
        .subsonic()
        .search3(&SearchQuery::new("Hit Parade"))
        .await
        .expect("search3");
    assert!(
        result.album.iter().any(|a| a.name == "Hit Parade"),
        "{result:?}"
    );
    assert_eq!(result.song.len(), 5);
    let artists = server
        .subsonic()
        .search3(&SearchQuery::new("Radio Waves"))
        .await
        .expect("artist search");
    assert!(artists.artist.iter().any(|a| a.name == "Radio Waves"));
    let none = server
        .subsonic()
        .search3(&SearchQuery::new("zzzzqqqq"))
        .await
        .expect("empty search");
    assert!(none.song.is_empty() && none.album.is_empty() && none.artist.is_empty());
}

#[tokio::test]
#[ignore = "needs the Navidrome fixture"]
async fn stream_reads_and_seeks() {
    let server = connect().await;
    let result = server
        .subsonic()
        .search3(&SearchQuery::new("Midnight Sines"))
        .await
        .expect("search");
    let song = result.song.first().expect("a FLAC song");
    let size = song.size.expect("size");

    let reader = server
        .subsonic()
        .open_stream(
            &song.id,
            &StreamOptions {
                format: Some("raw".into()),
                ..Default::default()
            },
        )
        .await
        .expect("open stream");
    assert_eq!(reader.content_length(), Some(size));

    let outcome = tokio::task::spawn_blocking(move || {
        let mut reader = reader;
        let mut head = [0u8; 4];
        reader.read_exact(&mut head).expect("read head");
        let tail_start = reader.seek(SeekFrom::End(-16)).expect("seek to end");
        let mut tail = [0u8; 16];
        reader.read_exact(&mut tail).expect("read tail");
        let back = reader.seek(SeekFrom::Start(0)).expect("seek back");
        let mut again = [0u8; 4];
        reader.read_exact(&mut again).expect("read again");
        (head, tail_start, back, again)
    })
    .await
    .expect("join");
    assert_eq!(&outcome.0, b"fLaC");
    assert_eq!(outcome.1, size - 16);
    assert_eq!(outcome.2, 0);
    assert_eq!(outcome.3, outcome.0);

    let bad = server
        .subsonic()
        .open_stream("does-not-exist", &StreamOptions::default())
        .await;
    assert!(bad.is_err(), "a missing song must not open");
}

#[tokio::test]
#[ignore = "needs the Navidrome fixture"]
async fn cover_art_returns_image_bytes() {
    let server = connect().await;
    let albums = all_albums(&server, 50).await;
    let album = albums.first().expect("an album");
    let id = album.cover_art.clone().unwrap_or_else(|| album.id.clone());
    let bytes = server
        .subsonic()
        .cover_art(&id, Some(64))
        .await
        .expect("getCoverArt");
    // Albums without embedded art get the server's placeholder image.
    assert!(bytes.len() > 100, "{} bytes", bytes.len());
    let magic = &bytes[..4];
    assert!(
        magic.starts_with(&[0xFF, 0xD8])
            || magic == b"\x89PNG"
            || magic == b"RIFF"
            || magic.starts_with(b"GIF"),
        "not an image: {magic:?}"
    );
}

#[tokio::test]
#[ignore = "needs the Navidrome fixture"]
async fn stars_ratings_scrobbles_and_play_queue() {
    let server = connect().await;
    let sub = server.subsonic();
    let songs = sub
        .search3(&SearchQuery::new("Hit Parade"))
        .await
        .expect("search")
        .song;
    let a = &songs[0];
    let b = &songs[1];

    sub.star(&[StarTarget::Song(a.id.clone())])
        .await
        .expect("star");
    assert!(sub.song(&a.id).await.expect("song").is_starred());
    sub.unstar(&[StarTarget::Song(a.id.clone())])
        .await
        .expect("unstar");
    assert!(!sub.song(&a.id).await.expect("song").is_starred());

    sub.set_rating(&a.id, 4).await.expect("rating");
    assert_eq!(sub.song(&a.id).await.expect("song").user_rating, Some(4));
    sub.set_rating(&a.id, 0).await.expect("clear rating");

    sub.scrobble(&a.id, None, false).await.expect("now playing");
    sub.scrobble(&a.id, Some(1_700_000_000_000), true)
        .await
        .expect("scrobble");
    let played = sub.song(&a.id).await.expect("song");
    assert!(played.play_count.unwrap_or(0) >= 1, "{played:?}");
    assert!(played.played.is_some());

    sub.save_play_queue(&[a.id.clone(), b.id.clone()], Some(&b.id), Some(1234))
        .await
        .expect("save queue");
    let queue = sub.play_queue().await.expect("get queue");
    assert_eq!(queue.entry.len(), 2);
    assert_eq!(queue.current.as_deref(), Some(b.id.as_str()));
    assert_eq!(queue.position, Some(1234));

    assert!(sub.playlists().await.is_ok());
}

#[tokio::test]
#[ignore = "needs the Navidrome fixture"]
async fn lyrics_come_back_synced() {
    let server = connect().await;
    let sub = server.subsonic();
    let songs = sub
        .search3(&SearchQuery::new("Hit Parade Track 1"))
        .await
        .expect("search")
        .song;
    let song = songs
        .iter()
        .find(|s| s.title == "Hit Parade Track 1")
        .expect("track 1");

    let lyrics = sub.lyrics_by_song_id(&song.id).await.expect("lyrics by id");
    let synced = lyrics.iter().find(|l| l.synced).expect("synced lyrics");
    assert_eq!(synced.line.len(), 3);
    assert_eq!(synced.line[0].start, Some(500));
    assert_eq!(synced.line[0].value, "Segue fixture first line");

    let plain = sub
        .lyrics("Radio Waves", "Hit Parade Track 1")
        .await
        .expect("getLyrics");
    assert!(plain.is_some_and(|l| l.value.contains("fixture second line")));
    assert!(
        sub.lyrics("Nobody", "Nothing")
            .await
            .expect("none")
            .is_none()
    );
}

#[tokio::test]
#[ignore = "needs the Navidrome fixture"]
async fn native_api_pages_songs_and_syncs_incrementally() {
    let server = connect().await;
    let native = server.native().expect("native client");

    let page = native.songs(&SongQuery::new(15)).await.expect("first page");
    assert_eq!(page.items.len(), 15);
    assert_eq!(page.total, Some(40));
    let last = native
        .songs(&SongQuery {
            offset: 30,
            ..SongQuery::new(15)
        })
        .await
        .expect("last page");
    assert_eq!(last.items.len(), 10);
    let flac24 = page
        .items
        .iter()
        .chain(&last.items)
        .find(|s| s.bit_depth == Some(24));
    assert!(flac24.is_some(), "a 24-bit song exists in the fixture");
    assert!(
        page.items
            .iter()
            .all(|s| !s.updated_at.is_empty() && !s.id.is_empty())
    );

    let all = songs_updated_since(native, "1970-01-01T00:00:00Z", 12, false)
        .await
        .expect("full sync");
    assert_eq!(all.len(), 40);
    assert!(
        all.windows(2).all(|w| w[0].updated_at <= w[1].updated_at),
        "oldest first"
    );
    let newest = all.last().expect("songs").updated_at.clone();
    let nothing = songs_updated_since(native, &newest, 12, false)
        .await
        .expect("no changes");
    assert!(nothing.is_empty());

    let mut by_library = SongQuery::new(50);
    by_library.library_id = Some(2);
    assert_eq!(
        native.songs(&by_library).await.expect("library 2").total,
        Some(20)
    );

    // The same JWT is reused: no more logins than the one above.
    assert!(native.current_token().await.is_some());
}
