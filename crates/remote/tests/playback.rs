//! Playback through the API against a mock Navidrome server, so toggling
//! really starts and stops the (null) audio output.

mod common;

use std::time::Duration;

use common::{Fixture, Running};
use ndp_core::AccountCommand;
use serde_json::{Value, json};
use wiremock::matchers::path;
use wiremock::{Mock, MockServer, ResponseTemplate};

/// A mono 16-bit PCM WAV of silence.
fn wav(rate: u32, secs: u32) -> Vec<u8> {
    let data_len = rate * secs * 2;
    let mut out = Vec::new();
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    out.resize(out.len() + data_len as usize, 0);
    out
}

fn subsonic_ok(extra: Value) -> ResponseTemplate {
    let mut inner = json!({"status": "ok", "version": "1.16.1", "type": "navidrome",
        "serverVersion": "0.99.0", "openSubsonic": true});
    if let (Some(map), Some(more)) = (inner.as_object_mut(), extra.as_object()) {
        map.extend(more.clone());
    }
    ResponseTemplate::new(200).set_body_json(json!({ "subsonic-response": inner }))
}

async fn mock_server() -> MockServer {
    let server = MockServer::start().await;
    Mock::given(path("/api/v1/server"))
        .respond_with(ResponseTemplate::new(404))
        .mount(&server)
        .await;
    Mock::given(path("/rest/ping"))
        .respond_with(subsonic_ok(json!({})))
        .mount(&server)
        .await;
    Mock::given(path("/rest/getOpenSubsonicExtensions"))
        .respond_with(subsonic_ok(json!({"openSubsonicExtensions": []})))
        .mount(&server)
        .await;
    Mock::given(path("/rest/stream"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(wav(8_000, 30), "audio/wav"))
        .mount(&server)
        .await;
    server
}

async fn status(run: &Running, token: &str) -> String {
    let state: Value = run.get(token, "/state").await.json().await.unwrap();
    state["playback"]["status"].as_str().unwrap().to_owned()
}

async fn wait_for(run: &Running, token: &str, wanted: &str) {
    for _ in 0..200 {
        if status(run, token).await == wanted {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!(
        "playback never became {wanted}; it is {}",
        status(run, token).await
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn toggle_next_and_seek_are_reflected_in_state() {
    let upstream = mock_server().await;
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
    let token = fx.add_device("Pixel", &["control", "library:read"]).await;

    let replace = json!({"source": {"type": "album", "id": "al1"}, "play": false});
    assert_eq!(
        run.post(&token, "/queue/replace", replace).await.status(),
        204
    );
    assert_eq!(status(&run, &token).await, "stopped");

    assert_eq!(
        run.post(&token, "/player/toggle", json!(null))
            .await
            .status(),
        204
    );
    wait_for(&run, &token, "playing").await;
    let state: Value = run.get(&token, "/state").await.json().await.unwrap();
    assert_eq!(state["serverConnected"], true);
    assert_eq!(state["nowPlaying"]["song"]["id"], "s1");

    assert_eq!(
        run.post(&token, "/player/toggle", json!(null))
            .await
            .status(),
        204
    );
    wait_for(&run, &token, "paused").await;
    assert_eq!(
        run.post(&token, "/player/play", json!(null)).await.status(),
        204
    );
    wait_for(&run, &token, "playing").await;

    assert_eq!(
        run.post(&token, "/player/seek", json!({"positionMs": 1500}))
            .await
            .status(),
        204
    );
    assert_eq!(
        run.post(&token, "/player/next", json!(null)).await.status(),
        204
    );
    for _ in 0..100 {
        let state: Value = run.get(&token, "/state").await.json().await.unwrap();
        if state["nowPlaying"]["song"]["id"] == "s2" {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("next did not move to the second song");
}

#[tokio::test(flavor = "multi_thread")]
async fn artwork_is_served_from_the_cache_with_validators() {
    use base64::Engine;
    // A 1x1 PNG.
    let png = base64::engine::general_purpose::STANDARD
        .decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==")
        .unwrap();
    let upstream = mock_server().await;
    Mock::given(path("/rest/getCoverArt"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(png.clone(), "image/png"))
        .mount(&upstream)
        .await;
    let fx = Fixture::new();
    fx.core
        .send(AccountCommand::Connect {
            url: upstream.uri(),
            username: "user".into(),
            password: "pass".into(),
            api_key: None,
        })
        .await
        .unwrap();
    let run = Running::start(&fx);
    let token = fx.add_device("Pixel", &["library:read"]).await;

    let res = run.get(&token, "/artwork/al-al1").await;
    assert_eq!(res.status(), 200);
    assert_eq!(res.headers()["content-type"], "image/png");
    assert_eq!(res.headers()["cache-control"], "private, max-age=86400");
    let etag = res.headers()["etag"].to_str().unwrap().to_owned();
    assert!(etag.starts_with('"') && etag.ends_with('"'));
    assert_eq!(res.bytes().await.unwrap().as_ref(), png.as_slice());

    // A conditional request gets 304 without a body.
    let res = run
        .http
        .get(run.url("/artwork/al-al1"))
        .bearer_auth(&token)
        .header("if-none-match", &etag)
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 304);
    assert_eq!(res.headers()["etag"], etag.as_str());
    assert!(res.bytes().await.unwrap().is_empty());

    // A resized copy is a different entity.
    let res = run.get(&token, "/artwork/al-al1?size=64").await;
    assert_eq!(res.status(), 200);
    assert!(
        res.headers()["content-type"]
            .to_str()
            .unwrap()
            .starts_with("image/")
    );
    assert_ne!(res.headers()["etag"], etag.as_str());
}
