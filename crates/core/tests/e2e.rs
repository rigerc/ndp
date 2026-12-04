//! End-to-end tests against a real Navidrome from `tool/navidrome-fixture.sh`.
//!
//! ```text
//! export DOCKER_CONTEXT=default
//! export $(tool/navidrome-fixture.sh up | grep '^NDP_')
//! cargo test -p ndp-core --test e2e -- --ignored --nocapture
//! tool/navidrome-fixture.sh down
//! ```
//!
//! Navidrome rate limits `POST /auth/login`, so everything runs as one flow
//! that connects twice (two cores) instead of one connection per test.

use std::time::Duration;

use ndp_audio::{NullOutputConfig, OutputSelection};
use ndp_core::{
    AccountCommand, AccountState, Core, CoreConfig, CoreHandle, Event, LibraryCommand,
    LibraryEvent, MemorySecretStore, PlayStatus, PlayerCommand, PlaylistCommand, QueueCommand,
    QueuePatch, QueueSource, Reply, SongCommand, SyncKind,
};
use ndp_library::{LibraryFilter, SearchKind};
use ndp_navidrome::{Credentials, Server};
use tokio::sync::broadcast::{Receiver, error::RecvError};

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

fn start(dir: &std::path::Path, realtime: bool) -> CoreHandle {
    Core::start(CoreConfig {
        config_dir: dir.join("config"),
        data_dir: dir.join("data"),
        cache_dir: dir.join("cache"),
        device_name: "e2e".into(),
        secrets: std::sync::Arc::new(MemorySecretStore::new()),
        audio_output: OutputSelection::Null(NullOutputConfig {
            sample_rate: 48_000,
            channels: 2,
            realtime,
            capture: None,
        }),
    })
    .expect("start core")
}

async fn wait_for<T>(
    rx: &mut Receiver<ndp_core::SeqEvent>,
    what: &str,
    secs: u64,
    mut pick: impl FnMut(&Event) -> Option<T>,
) -> T {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(secs);
    loop {
        match tokio::time::timeout_at(deadline, rx.recv()).await {
            Ok(Ok(ev)) => {
                if let Some(v) = pick(&ev.event) {
                    return v;
                }
            }
            Ok(Err(RecvError::Lagged(_))) => {}
            Ok(Err(e)) => panic!("event stream ended waiting for {what}: {e}"),
            Err(_) => panic!("timed out waiting for {what}"),
        }
    }
}

async fn wait_until(what: &str, secs: u64, mut ok: impl FnMut() -> bool) {
    let deadline = std::time::Instant::now() + Duration::from_secs(secs);
    while !ok() {
        assert!(
            std::time::Instant::now() < deadline,
            "timed out waiting for {what}"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs the Navidrome fixture (NDP_NAVIDROME_URL)"]
async fn fixture_end_to_end() {
    let env = env();
    let dir = tempfile::tempdir().unwrap();
    let core = start(dir.path(), true);
    let mut events = core.subscribe();
    // Every error event of the whole flow. Nothing in it may report an error
    // (an empty lyrics or play-queue answer is not one).
    let errors = std::sync::Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    {
        let mut errs = core.subscribe();
        let errors = errors.clone();
        tokio::spawn(async move {
            while let Ok(ev) = errs.recv().await {
                if let Event::Error(e) = ev.event {
                    errors.lock().unwrap().push(e.to_string());
                }
            }
        });
    }

    // --- connect and full sync -------------------------------------------
    core.send(AccountCommand::Connect {
        url: env.url.clone(),
        username: env.user.clone(),
        password: env.password.clone(),
        api_key: None,
    })
    .await
    .expect("connect");
    let AccountState::Connected(info) = (**core.watchers().account.borrow()).clone() else {
        panic!("not connected");
    };
    assert_eq!(info.user, env.user);
    println!(
        "connected to {} {:?}",
        info.server_name, info.server_version
    );

    let finished = wait_for(&mut events, "sync", 120, |e| match e {
        Event::Library(LibraryEvent::SyncFinished {
            ok, error, songs, ..
        }) => Some((*ok, error.clone(), *songs)),
        _ => None,
    })
    .await;
    assert!(finished.0, "sync failed: {:?}", finished.1);
    let lib = core.watchers().library.borrow().clone();
    println!("synced: {:?} libraries={:?}", lib.counts, lib.libraries);
    assert!(lib.counts.songs >= 30, "songs: {}", lib.counts.songs);
    assert_eq!(lib.libraries.len(), 2, "both libraries");
    assert!(lib.last_synced.is_some());

    // Tags beyond genre reach `song_tags`, so local rules on them match.
    let calm = ndp_smart::Criteria::from_json(r#"{"all":[{"is":{"mood":"Calm"}}]}"#).unwrap();
    assert_eq!(
        core.smart_preview(&calm, 50).unwrap().count,
        10,
        "mood rule"
    );
    let upbeat = ndp_smart::Criteria::from_json(r#"{"all":[{"is":{"mood":"Upbeat"}}]}"#).unwrap();
    assert_eq!(core.smart_preview(&upbeat, 50).unwrap().count, 5);

    // An incremental sync right after has nothing to do and works.
    core.send(LibraryCommand::SyncNow {
        kind: SyncKind::Incremental,
    })
    .await
    .unwrap();
    let inc = wait_for(&mut events, "incremental sync", 60, |e| match e {
        Event::Library(LibraryEvent::SyncFinished { ok, mode, .. }) => Some((*ok, mode.clone())),
        _ => None,
    })
    .await;
    assert!(inc.0);
    assert_eq!(inc.1, "incremental");

    // --- search -----------------------------------------------------------
    let found = core
        .library()
        .search("modal", &LibraryFilter::all(), SearchKind::All, 10)
        .unwrap();
    assert!(
        !found.albums.is_empty(),
        "album 'Modal Studies' is searchable"
    );
    let album = found.albums[0].clone();

    // --- play an album through the null output to a gapless transition ------
    core.send(QueueCommand::Replace {
        source: QueueSource::Album {
            id: album.id.clone(),
        },
        start_index: 0,
        play: true,
    })
    .await
    .unwrap();
    let q = core.snapshot().queue;
    assert!(q.items.len() >= 3);
    wait_for(&mut events, "first track playing", 30, |e| match e {
        Event::Playback(p) if p.status == PlayStatus::Playing && !p.buffering => Some(()),
        _ => None,
    })
    .await;
    let pb = core.snapshot().playback;
    println!("format: {:?}", pb.format);
    assert!(pb.format.is_some());
    wait_for(&mut events, "transition to track 2", 60, |e| match e {
        Event::Queue {
            patch: QueuePatch::Current { index: Some(1) },
            ..
        } => Some(()),
        _ => None,
    })
    .await;
    wait_until("now playing follows the transition", 5, || {
        core.snapshot()
            .now_playing
            .song
            .as_ref()
            .map(|s| s.id.clone())
            == Some(q.items[1].song_id.clone())
    })
    .await;
    core.send(PlayerCommand::Pause).await.unwrap();

    // Artwork comes from the server into the cache.
    let cover = core
        .snapshot()
        .now_playing
        .cover_id
        .clone()
        .expect("cover id of the playing song");
    let path = core
        .artwork()
        .cover_path(&cover, 64)
        .await
        .expect("cover art");
    assert!(path.is_file());
    assert!(core.artwork().cached(&cover, 64).is_some());
    // Lyrics: the fixture has none, which must not be an error.
    let _ = core.lyrics(&q.items[0].song_id).await;

    // --- love and rate round-trip ----------------------------------------
    let song_id = q.items[2].song_id.clone();
    let server = Server::connect(&env.url, Credentials::password(&env.user, &env.password))
        .await
        .unwrap();
    core.send(SongCommand::Love {
        song_id: song_id.clone(),
    })
    .await
    .unwrap();
    core.send(SongCommand::Rate {
        song_id: song_id.clone(),
        rating: 4,
    })
    .await
    .unwrap();
    let local = core.library().song(&song_id).unwrap().unwrap();
    assert!(local.loved && local.rating == 4, "optimistic local write");
    // The command writes through before it returns, so no outbox to wait for.
    let remote = server.subsonic().song(&song_id).await.unwrap();
    assert!(remote.starred.is_some(), "star reached the server");
    assert_eq!(remote.user_rating, Some(4));
    core.send(SongCommand::Unlove {
        song_id: song_id.clone(),
    })
    .await
    .unwrap();
    core.send(SongCommand::Rate {
        song_id: song_id.clone(),
        rating: 0,
    })
    .await
    .unwrap();
    let remote = server.subsonic().song(&song_id).await.unwrap();
    assert!(remote.starred.is_none());
    assert!(remote.user_rating.is_none() || remote.user_rating == Some(0));

    // --- scrobble: play a whole short track, then see it on the server -----
    let target = q.items[0].song_id.clone();
    let before = server
        .subsonic()
        .song(&target)
        .await
        .unwrap()
        .play_count
        .unwrap_or(0);
    core.send(QueueCommand::Replace {
        source: QueueSource::Songs {
            ids: vec![target.clone()],
            name: None,
        },
        start_index: 0,
        play: true,
    })
    .await
    .unwrap();
    wait_for(&mut events, "short track plays", 30, |e| match e {
        Event::Playback(p) if p.status == PlayStatus::Playing && !p.buffering => Some(()),
        _ => None,
    })
    .await;
    wait_for(&mut events, "track ends", 60, |e| match e {
        Event::Playback(p) if p.status == PlayStatus::Stopped => Some(()),
        _ => None,
    })
    .await;
    // Submission goes straight to the server from a background task now, so
    // poll the server rather than the (always-empty) outbox counter.
    let deadline = std::time::Instant::now() + Duration::from_secs(30);
    let after = loop {
        let after = server
            .subsonic()
            .song(&target)
            .await
            .unwrap()
            .play_count
            .unwrap_or(0);
        if after > before {
            break after;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "scrobble never reached the server (play count {before})"
        );
        tokio::time::sleep(Duration::from_millis(100)).await;
    };
    assert!(after > before, "play count {before} -> {after}");
    assert!(core.library().song(&target).unwrap().unwrap().play_count >= 1);

    // --- a format the engine cannot decode falls back to a server transcode ---
    let wma = core
        .library()
        .search(
            "Odd One Out Track 5",
            &LibraryFilter::all(),
            SearchKind::Songs,
            5,
        )
        .unwrap();
    if let Some(song) = wma.songs.first() {
        core.send(QueueCommand::Replace {
            source: QueueSource::Songs {
                ids: vec![song.id.clone()],
                name: None,
            },
            start_index: 0,
            play: true,
        })
        .await
        .unwrap();
        let format = wait_for(&mut events, "wma fallback", 60, |e| match e {
            Event::Playback(p) if p.format.is_some() => p.format.clone(),
            Event::Error(err) => panic!("playback error: {err}"),
            _ => None,
        })
        .await;
        println!("wma played as {format:?}");
        assert!(format.transcoded, "wma needs the server transcode");
        core.send(PlayerCommand::Stop).await.unwrap();
    }

    // Opus is not decodable either: the same fallback, and no error toast.
    let opus = core
        .library()
        .search(
            "Opus Magnum Track 1",
            &LibraryFilter::all(),
            SearchKind::Songs,
            5,
        )
        .unwrap();
    if let Some(song) = opus.songs.first() {
        core.send(QueueCommand::Replace {
            source: QueueSource::Songs {
                ids: vec![song.id.clone()],
                name: None,
            },
            start_index: 0,
            play: true,
        })
        .await
        .unwrap();
        let format = wait_for(&mut events, "opus fallback", 60, |e| match e {
            Event::Playback(p) if p.format.is_some() => p.format.clone(),
            _ => None,
        })
        .await;
        println!("opus played as {format:?}");
        core.send(PlayerCommand::Stop).await.unwrap();
    }

    // A whole album the engine cannot decode, played through two gapless
    // transitions: the pre-opened next track is transcoded as well.
    let opus_album = core
        .library()
        .search("opus magnum", &LibraryFilter::all(), SearchKind::Albums, 5)
        .unwrap();
    if let Some(album) = opus_album.albums.first() {
        core.send(QueueCommand::Replace {
            source: QueueSource::Album {
                id: album.id.clone(),
            },
            start_index: 0,
            play: true,
        })
        .await
        .unwrap();
        wait_for(&mut events, "opus album transitions", 60, |e| match e {
            Event::Queue {
                patch: QueuePatch::Current { index: Some(2) },
                ..
            } => Some(()),
            _ => None,
        })
        .await;
        core.send(PlayerCommand::Stop).await.unwrap();
    }

    // --- playlists: plain and smart ----------------------------------------
    let Reply::Id(plain) = core
        .send(PlaylistCommand::Create {
            name: "core e2e".into(),
            song_ids: vec![target.clone()],
        })
        .await
        .unwrap()
    else {
        panic!("create returns an id")
    };
    core.send(PlaylistCommand::AddSongs {
        playlist_id: plain.clone(),
        song_ids: vec![song_id.clone()],
    })
    .await
    .unwrap();
    let songs = core.library().playlist_songs(&plain).unwrap();
    assert_eq!(songs.len(), 2, "playlist shows the added song at once");
    let criteria = ndp_smart::Criteria::from_json(
        r#"{"all":[{"contains":{"title":"Track"}}],"sort":"title","limit":5}"#,
    )
    .unwrap();
    let preview = core.smart_preview(&criteria, 50).unwrap();
    assert!(preview.count > 0 && preview.songs.len() <= 5);
    let Reply::Id(smart) = core
        .send(PlaylistCommand::CreateSmart {
            name: "core e2e smart".into(),
            comment: String::new(),
            public: false,
            criteria: Box::new(criteria.clone()),
        })
        .await
        .unwrap()
    else {
        panic!("create smart returns an id")
    };
    core.send(QueueCommand::Replace {
        source: QueueSource::SmartPlaylist { id: smart.clone() },
        start_index: 0,
        play: false,
    })
    .await
    .unwrap();
    let queued = core.snapshot().queue;
    assert!(
        !queued.items.is_empty() && queued.items.len() <= 5,
        "{} songs",
        queued.items.len()
    );
    core.send(PlaylistCommand::Delete { id: smart })
        .await
        .unwrap();
    core.send(PlaylistCommand::Delete { id: plain })
        .await
        .unwrap();

    // --- save the queue on shutdown, offer it to a fresh install ----------
    core.send(QueueCommand::Replace {
        source: QueueSource::Album {
            id: album.id.clone(),
        },
        start_index: 1,
        play: false,
    })
    .await
    .unwrap();
    let saved_ids: Vec<String> = core
        .snapshot()
        .queue
        .items
        .iter()
        .map(|i| i.song_id.clone())
        .collect();
    // The "not found: data not found" toast came from here once.
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(
        errors.lock().unwrap().clone(),
        Vec::<String>::new(),
        "no error events in a normal session"
    );
    core.shutdown();

    let dir2 = tempfile::tempdir().unwrap();
    let core2 = start(dir2.path(), false);
    let mut events2 = core2.subscribe();
    core2
        .send(AccountCommand::Connect {
            url: env.url.clone(),
            username: env.user.clone(),
            password: env.password.clone(),
            api_key: None,
        })
        .await
        .unwrap();
    wait_for(&mut events2, "second sync", 120, |e| match e {
        Event::Library(LibraryEvent::SyncFinished { ok: true, .. }) => Some(()),
        _ => None,
    })
    .await;
    wait_until("restorable queue", 20, || {
        core2.snapshot().queue.restorable_queue.is_some()
    })
    .await;
    let restorable = core2.snapshot().queue.restorable_queue.clone().unwrap();
    assert_eq!(
        restorable
            .items
            .iter()
            .map(|i| i.song_id.clone())
            .collect::<Vec<_>>(),
        saved_ids
    );
    assert_eq!(restorable.current, Some(1));
    core2
        .send(QueueCommand::RestoreServerQueue { play: false })
        .await
        .unwrap();
    let q2 = core2.snapshot().queue;
    assert_eq!(q2.items.len(), saved_ids.len());
    assert_eq!(q2.current, Some(1));
    assert!(q2.restorable_queue.is_none());
    core2.send(AccountCommand::SignOut).await.unwrap();
    core2.shutdown();
}
