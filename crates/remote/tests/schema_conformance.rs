//! The `ToSchema` mirrors in `ndp_remote::schema` describe what the server
//! really sends. Each response and WebSocket message is parsed into its
//! mirror and written back: any field core adds, drops or renames shows up as
//! a difference.

mod common;

use std::time::Duration;

use common::{Fixture, Running, drain_json};
use ndp_core::AccountCommand;
use ndp_remote::schema as s;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use wiremock::matchers::path;
use wiremock::{Mock, MockServer, ResponseTemplate};

/// A Subsonic server that accepts a sign-in, loves and ratings. Love and
/// rating need a connection, and they are what sends `library` events here.
async fn upstream() -> MockServer {
    let ok = ResponseTemplate::new(200).set_body_json(json!({"subsonic-response": {
        "status": "ok", "version": "1.16.1", "type": "navidrome",
        "serverVersion": "0.99.0", "openSubsonic": true,
        "openSubsonicExtensions": []
    }}));
    let server = MockServer::start().await;
    Mock::given(path("/api/v1/server"))
        .respond_with(ResponseTemplate::new(404))
        .mount(&server)
        .await;
    for route in [
        "/rest/ping",
        "/rest/getOpenSubsonicExtensions",
        "/rest/star",
        "/rest/setRating",
    ] {
        Mock::given(path(route))
            .respond_with(ok.clone())
            .mount(&server)
            .await;
    }
    server
}

fn conforms<T: Serialize + DeserializeOwned>(what: &str, value: &Value) -> T {
    let parsed: T = serde_json::from_value(value.clone())
        .unwrap_or_else(|e| panic!("{what} does not parse into its schema: {e}\n{value:#}"));
    let back = serde_json::to_value(&parsed).unwrap();
    assert_eq!(&back, value, "{what}: schema and wire shape differ");
    parsed
}

async fn json_of(run: &Running, token: &str, path: &str) -> Value {
    let res = run.get(token, path).await;
    assert!(res.status().is_success(), "{path}: {}", res.status());
    res.json().await.unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn http_responses_match_their_schemas() {
    let fx = Fixture::new();
    let run = Running::start(&fx);
    let token = fx.add_device("Pixel", &["control", "library:read"]).await;
    let caps: Value = run
        .http
        .get(run.url("/capabilities"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    conforms::<s::Capabilities>("capabilities", &caps);

    // Give the queue, playback and library some content.
    let body = json!({"source": {"type": "album", "id": "al1"}, "play": false});
    assert_eq!(run.post(&token, "/queue/replace", body).await.status(), 204);
    run.http
        .put(run.url("/player/mode"))
        .bearer_auth(&token)
        .json(&json!({"shuffle": true, "repeat": "one"}))
        .send()
        .await
        .unwrap();

    let state = json_of(&run, &token, "/state").await;
    let snapshot = conforms::<s::Snapshot>("state", &state);
    assert_eq!(snapshot.queue.items.len(), 2);
    assert_eq!(snapshot.playback.repeat, s::RepeatMode::One);
    assert!(snapshot.now_playing.song.is_some());
    conforms::<s::QueueState>("queue", &json_of(&run, &token, "/queue").await);
    conforms::<s::AlbumPage>("albums", &json_of(&run, &token, "/library/albums").await);
    conforms::<s::AlbumDetail>("album", &json_of(&run, &token, "/library/albums/al1").await);
    conforms::<s::ArtistPage>("artists", &json_of(&run, &token, "/library/artists").await);
    conforms::<s::ArtistDetail>(
        "artist",
        &json_of(&run, &token, "/library/artists/ar1").await,
    );
    conforms::<s::SearchResponse>(
        "search",
        &json_of(&run, &token, "/library/search?q=a").await,
    );
    conforms::<s::PlaylistList>("playlists", &json_of(&run, &token, "/playlists").await);
    conforms::<s::PlaylistDetail>("playlist", &json_of(&run, &token, "/playlists/p1").await);
    conforms::<s::OutputsResponse>("outputs", &json_of(&run, &token, "/outputs").await);

    let res = run.get(&token, "/library/albums/missing").await;
    let problem: Value = res.json().await.unwrap();
    conforms::<s::Problem>("problem", &problem);
    let res = run.pair_code("x", "000000").await;
    conforms::<s::Problem>("pairing problem", &res.json().await.unwrap());
}

#[tokio::test(flavor = "multi_thread")]
async fn websocket_messages_match_their_schemas() {
    let upstream = upstream().await;
    let fx = Fixture::new();
    fx.core
        .send(AccountCommand::Connect {
            url: upstream.uri(),
            username: "user".into(),
            password: "pass".into(),
            api_key: None,
        })
        .await
        .expect("connects to the mock server");
    let run = Running::start(&fx);
    let token = fx.add_device("Pixel", &["control"]).await;
    let mut ws = run.ws(Some(&token), false, None).await.unwrap();
    let mut messages = drain_json(&mut ws, Duration::from_millis(300)).await;

    // Provoke every forwarded kind.
    let add = json!({"source": {"type": "album", "id": "al1"}, "position": "last"});
    run.post(&token, "/queue/items", add).await;
    run.post(&token, "/queue/move", json!({"from": 0, "to": 1}))
        .await;
    run.http
        .delete(run.url("/queue/items/0"))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    run.http
        .put(run.url("/player/volume"))
        .bearer_auth(&token)
        .json(&json!({"volume": 20}))
        .send()
        .await
        .unwrap();
    run.post(&token, "/songs/s1/love", json!({"loved": true}))
        .await;
    run.http
        .put(run.url("/songs/s1/rating"))
        .bearer_auth(&token)
        .json(&json!({"rating": 4}))
        .send()
        .await
        .unwrap();
    run.post(
        &token,
        "/queue/replace",
        json!({"source": {"type": "playlist", "id": "p1"}, "play": false}),
    )
    .await;
    messages.extend(drain_json(&mut ws, Duration::from_millis(500)).await);

    let mut kinds = std::collections::BTreeSet::new();
    for m in &messages {
        let kind = m["type"].as_str().unwrap().to_owned();
        match kind.as_str() {
            "snapshot" => drop(conforms::<s::SnapshotMessage>("snapshot message", m)),
            "playback" => drop(conforms::<s::PlaybackEvent>("playback event", m)),
            "nowPlaying" => drop(conforms::<s::NowPlayingEvent>("nowPlaying event", m)),
            "queue" => drop(conforms::<s::QueueEvent>("queue event", m)),
            "library" => drop(conforms::<s::LibraryMessage>("library event", m)),
            other => panic!("unexpected message type {other}"),
        }
        // Every message also parses as the oneOf the spec publishes.
        assert!(
            serde_json::from_value::<s::WsMessage>(m.clone()).is_ok(),
            "{m}"
        );
        let patch = m["data"]["patch"]["op"].as_str().map(str::to_owned);
        kinds.insert(match patch {
            Some(op) => format!("queue/{op}"),
            None => kind,
        });
    }
    for needed in [
        "snapshot",
        "playback",
        "nowPlaying",
        "queue/insert",
        "queue/move",
        "queue/remove",
        "queue/reset",
        "library",
    ] {
        assert!(kinds.contains(needed), "never saw {needed}; saw {kinds:?}");
    }
}

#[test]
fn schema_enums_use_the_documented_spellings() {
    // Enums are open (clients ignore unknown values); this pins today's spelling.
    assert_eq!(serde_json::to_value(s::RepeatMode::All).unwrap(), "all");
    assert_eq!(
        serde_json::to_value(s::PlayStatus::Stopped).unwrap(),
        "stopped"
    );
    assert_eq!(
        serde_json::to_value(s::SourceKind::SmartPlaylist).unwrap(),
        "smartPlaylist"
    );
}
