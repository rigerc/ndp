//! Spike for the `opensubsonic` crate (R0 in `docs/decisions/session-library.md`).
//!
//! Proves the crate can carry the session loader described in the plan: folders,
//! per-folder album pages, one unscoped `search3`, playlists, cover bytes and a
//! stream URL, against the Docker fixture from `tool/navidrome-fixture.sh`.
//!
//! ```text
//! export DOCKER_CONTEXT=default
//! export $(tool/navidrome-fixture.sh up --version 0.65.0 | grep '^NDP_')
//! cargo test -p ndp-navidrome --test opensubsonic -- --ignored --nocapture
//! tool/navidrome-fixture.sh down
//! ```
//!
//! The existing hand-written client is untouched; this only adds the crate as a
//! second dependency so the API can be exercised before R3 swaps the client.

use std::collections::HashMap;

use opensubsonic::{AlbumListOptions, AlbumListType, Auth, Client, Search3Options, StreamOptions};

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

fn client(env: &Env) -> Client {
    Client::new(&env.url, Auth::token(&env.user, &env.password))
        .expect("client")
        .with_client_name("Segue")
}

#[test]
fn api_key_auth_uses_the_api_key_parameter() {
    let params = Auth::api_key("k").params();
    assert!(
        params
            .iter()
            .any(|(key, value)| *key == "apiKey" && value == "k"),
        "{params:?}"
    );
    // No username is sent with an API key.
    assert!(Auth::api_key("k").username().is_none());
}

#[tokio::test]
#[ignore = "needs the Navidrome fixture (NDP_NAVIDROME_URL)"]
async fn crate_carries_the_session_loader() {
    let env = env();
    let client = client(&env);

    // --- system ----------------------------------------------------------
    client.ping().await.expect("ping");
    let info = client.server_info().await.expect("server_info");
    println!("server: {info:?}");
    assert_eq!(info.server_type.as_deref(), Some("navidrome"), "{info:?}");
    assert!(info.open_subsonic, "{info:?}");

    let extensions = client
        .get_open_subsonic_extensions()
        .await
        .expect("getOpenSubsonicExtensions");
    println!(
        "extensions: {:?}",
        extensions.iter().map(|e| &e.name).collect::<Vec<_>>()
    );
    assert!(!extensions.is_empty());

    // ScanStatus has only `scanning` and `count`; there is no `lastScan`.
    let scan = client.get_scan_status().await.expect("getScanStatus");
    println!("scan status: {scan:?}");
    assert!(!scan.scanning);
    assert!(scan.count.is_some());

    // --- libraries -------------------------------------------------------
    let folders = client.get_music_folders().await.expect("getMusicFolders");
    println!(
        "folders: {:?}",
        folders
            .iter()
            .map(|f| (f.id, f.name.clone()))
            .collect::<Vec<_>>()
    );
    assert_eq!(folders.len(), 2, "{folders:?}");

    // --- albums per folder ----------------------------------------------
    // The album-id -> library-id map the loader needs, built exactly as the
    // plan describes: 500 a page, per selected folder.
    let mut albums: HashMap<String, String> = HashMap::new();
    for folder in &folders {
        let library_id = folder.id.to_string();
        let mut offset = 0;
        loop {
            let options = AlbumListOptions::new()
                .size(500)
                .offset(offset)
                .music_folder_id(library_id.clone());
            let page = client
                .get_album_list2(AlbumListType::AlphabeticalByName, &options)
                .await
                .expect("getAlbumList2 page");
            let full = page.len() == 500;
            println!(
                "folder {} ({}): {} albums at offset {offset}",
                folder.id,
                folder.name.as_deref().unwrap_or("?"),
                page.len()
            );
            for album in page {
                albums.insert(album.id, library_id.clone());
            }
            if !full {
                break;
            }
            offset += 500;
        }
    }
    assert_eq!(albums.len(), 8, "eight albums across both folders");
    let per_folder = |library_id: &str| {
        albums
            .values()
            .filter(|id| id.as_str() == library_id)
            .count()
    };
    for folder in &folders {
        assert_eq!(
            per_folder(&folder.id.to_string()),
            4,
            "folder {}",
            folder.id
        );
    }

    // --- songs: one unscoped search3 walk --------------------------------
    let mut songs = Vec::new();
    let mut offset = 0;
    loop {
        let options = Search3Options::new()
            .artist_count(0)
            .album_count(0)
            .song_count(500)
            .song_offset(offset);
        let result = client.search3("", &options).await.expect("search3 page");
        let page = result.song;
        println!("search3: {} songs at offset {offset}", page.len());
        if page.is_empty() {
            break;
        }
        offset += page.len() as i32;
        songs.extend(page);
    }
    assert_eq!(songs.len(), 40, "the fixture has forty songs");

    // Every song joins back to an album page, so the loader can assign a
    // library id without guessing.
    for song in &songs {
        let album_id = song.album_id.as_deref().expect("album id on a song");
        assert!(
            albums.contains_key(album_id),
            "song {:?} has album {album_id:?}, not in the album pages",
            song.title
        );
    }
    let calm = songs
        .iter()
        .filter(|s| {
            s.moods
                .as_ref()
                .is_some_and(|m| m.iter().any(|mood| mood == "Calm"))
        })
        .count();
    let upbeat = songs
        .iter()
        .filter(|s| {
            s.moods
                .as_ref()
                .is_some_and(|m| m.iter().any(|mood| mood == "Upbeat"))
        })
        .count();
    println!("moods: {calm} Calm, {upbeat} Upbeat");
    assert!(calm > 0, "at least one Calm song");
    assert!(upbeat > 0, "at least one Upbeat song");

    // Navidrome omits `playCount` and `userRating` until they are non-zero, so
    // a fresh fixture has none. Set both through the crate, then search again:
    // the fields have to come back on `search3`, which is why the loader uses
    // it instead of `getAlbum`.
    let first = songs.first().expect("a song");
    let with_play_count = songs.iter().filter(|s| s.play_count.is_some()).count();
    let with_rating = songs.iter().filter(|s| s.user_rating.is_some()).count();
    println!("fresh fixture: {with_play_count}/40 playCount, {with_rating}/40 userRating");
    client.set_rating(&first.id, 4).await.expect("setRating");
    client
        .scrobble(&first.id, Some(1_700_000_000_000), Some(true))
        .await
        .expect("scrobble");
    let mut tagged = Vec::new();
    let mut offset = 0;
    loop {
        let options = Search3Options::new()
            .artist_count(0)
            .album_count(0)
            .song_count(500)
            .song_offset(offset);
        let page = client
            .search3("", &options)
            .await
            .expect("search3 page after write");
        if page.song.is_empty() {
            break;
        }
        offset += page.song.len() as i32;
        tagged.extend(page.song);
    }
    let played = tagged
        .iter()
        .find(|s| s.id == first.id)
        .expect("the rated song");
    println!(
        "after write: playCount={:?} userRating={:?}",
        played.play_count, played.user_rating
    );
    assert!(played.play_count.is_some_and(|n| n >= 1), "{played:?}");
    assert_eq!(played.user_rating, Some(4));
    assert!(
        tagged.iter().any(|s| s.play_count.is_some()),
        "search3 carries playCount"
    );
    assert!(
        tagged.iter().any(|s| s.user_rating.is_some()),
        "search3 carries userRating"
    );

    // --- playlists -------------------------------------------------------
    let playlists = client.get_playlists(None).await.expect("getPlaylists");
    println!("playlists: {}", playlists.len());
    assert!(playlists.is_empty(), "the fixture has none");

    // --- cover art -------------------------------------------------------
    let song = songs.first().expect("a song");
    let cover_id = song
        .cover_art
        .clone()
        .or_else(|| song.album_id.clone())
        .expect("a cover or album id");
    println!("cover {cover_id:?}");
    let cover = client
        .get_cover_art(&cover_id, Some(300))
        .await
        .expect("getCoverArt");
    println!("cover bytes: {}", cover.len());
    assert!(!cover.is_empty(), "cover bytes");
    assert_ne!(cover.first(), Some(&b'{'), "not a JSON error envelope");

    // --- stream URL through the crate, fetched by the crate --------------
    // The URL carries the auth token, so only its shape is checked; never log it.
    let stream_url = client
        .stream_url(&song.id, &StreamOptions::new())
        .expect("stream_url");
    assert!(stream_url.query().is_some(), "stream url carries auth");
    let bytes = client
        .stream(&song.id, &StreamOptions::new())
        .await
        .expect("stream");
    println!("stream bytes: {}", bytes.len());
    assert!(!bytes.is_empty(), "stream bytes");
    assert_ne!(bytes.first(), Some(&b'{'), "not a JSON error envelope");
}
