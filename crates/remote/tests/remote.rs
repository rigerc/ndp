//! End-to-end tests over a real TLS listener.

mod common;

use common::{Fixture, Running};
use ndp_remote::pairing_proof;
use reqwest::StatusCode;
use serde_json::{Value, json};

#[tokio::test(flavor = "multi_thread")]
async fn certificate_is_pinned_persisted_and_private() {
    let fx = Fixture::new();
    let first = {
        let run = Running::start(&fx);
        let seen = common::presented_fingerprint(run.addr).await;
        assert_eq!(seen, run.fingerprint);
        assert_eq!(seen.len(), 64);
        assert!(
            seen.bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        );
        run.fingerprint.clone()
    };
    let dir = fx.dir.path().join("remote");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(dir.join(ndp_remote::KEY_FILE))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
    }
    let again = Running::start(&fx);
    assert_eq!(again.fingerprint, first, "the certificate is reused");
}

#[tokio::test(flavor = "multi_thread")]
async fn public_routes_need_no_token_and_others_do() {
    let fx = Fixture::new();
    let run = Running::start(&fx);
    let caps: Value = run
        .http
        .get(run.url("/capabilities"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(caps["apiVersion"], 1);
    assert_eq!(caps["desktop"]["name"], "Test Desktop");
    assert_eq!(caps["features"]["lyrics"], true);
    let spec: Value = run
        .http
        .get(run.url("/openapi.json"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(spec["openapi"], "3.1.0");

    let res = run.http.get(run.url("/state")).send().await.unwrap();
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(res.headers()["content-type"], "application/problem+json");
    assert!(
        res.headers()["www-authenticate"]
            .to_str()
            .unwrap()
            .starts_with("Bearer")
    );
    let problem: Value = res.json().await.unwrap();
    assert_eq!(problem["status"], 401);
    assert_eq!(problem["type"], "urn:segue:problem:unauthorized");
    assert!(problem["title"].is_string() && problem["detail"].is_string());
}

#[tokio::test(flavor = "multi_thread")]
async fn pairing_with_the_code_from_the_qr_payload() {
    let fx = Fixture::new();
    let run = Running::start(&fx);
    let code = run.server.pairing().new_code();
    assert!(code.qr_payload.starts_with("segue://pair?h="));
    assert!(code.qr_payload.contains(&format!("fp={}", run.fingerprint)));
    assert!(code.qr_payload.contains(&format!("c={}", code.code)));
    assert!(code.qr_payload.contains(&format!("a={}", run.addr)));
    assert!(code.qr_payload.contains("n=Test%20Desktop"));

    let res = run.pair_code("Pixel 9", &code.code).await;
    assert_eq!(res.status(), StatusCode::OK);
    let body: Value = res.json().await.unwrap();
    let token = body["token"].as_str().unwrap().to_owned();
    assert_eq!(token.len(), 43, "32 bytes in base64url without padding");
    assert!(!token.contains(['+', '/', '=']));
    assert_eq!(
        body["scopes"],
        json!(["control", "library:read", "playlists:write"])
    );
    assert_eq!(body["desktop"]["name"], "Test Desktop");
    assert_eq!(body["deviceId"], fx.device_id(&token));

    // Core keeps the hash, never the token.
    let remote = fx.core.snapshot().remote;
    assert_eq!(remote.devices.len(), 1);
    assert_eq!(remote.devices[0].name, "Pixel 9");

    // The token works, the code does not work twice.
    assert_eq!(run.get(&token, "/state").await.status(), StatusCode::OK);
    assert_eq!(
        run.pair_code("Again", &code.code).await.status(),
        StatusCode::UNAUTHORIZED
    );
    assert!(run.server.pairing().current().is_none());
}

#[tokio::test(flavor = "multi_thread")]
async fn pairing_with_a_proof_ties_the_code_to_the_fingerprint() {
    let fx = Fixture::new();
    let run = Running::start(&fx);
    let pairing = run.server.pairing();
    let nonce = "phone-nonce-0123456789";
    let post = |proof: String, nonce: &str| {
        let req = json!({"deviceName": "Pixel", "proof": proof, "nonce": nonce});
        let http = run.http.clone();
        let url = run.url("/pair");
        async move { http.post(url).json(&req).send().await.unwrap() }
    };

    // A relay with another certificate: the phone saw a different fingerprint.
    let code = pairing.new_code();
    let bad = pairing_proof(&code.code, &"cd".repeat(32), nonce);
    assert_eq!(post(bad, nonce).await.status(), StatusCode::UNAUTHORIZED);

    // The right fingerprint and a different nonce than the proof covers.
    let good = pairing_proof(&code.code, &run.fingerprint, nonce);
    assert_eq!(
        post(good.clone(), "another-nonce-123").await.status(),
        StatusCode::UNAUTHORIZED
    );

    // The right proof pairs; the code is then used up.
    let res = post(good.clone(), nonce).await;
    assert_eq!(res.status(), StatusCode::OK);
    let body: Value = res.json().await.unwrap();
    assert_eq!(body["token"].as_str().unwrap().len(), 43);
    assert_eq!(post(good, nonce).await.status(), StatusCode::UNAUTHORIZED);

    // Code and proof together, or a short nonce, are malformed.
    let res = run
        .http
        .post(run.url("/pair"))
        .json(&json!({"deviceName": "x", "code": "123456", "proof": "ab", "nonce": nonce}))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        post("ab".into(), "short").await.status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn five_wrong_codes_replace_the_code() {
    let fx = Fixture::new();
    let run = Running::start(&fx);
    let pairing = run.server.pairing();
    let code = pairing.new_code();
    let wrong = if code.code == "000000" {
        "000001"
    } else {
        "000000"
    };
    for _ in 0..5 {
        assert_eq!(
            run.pair_code("Mallory", wrong).await.status(),
            StatusCode::UNAUTHORIZED
        );
    }
    // Even the right (old) code is dead now.
    assert_eq!(
        run.pair_code("Alice", &code.code).await.status(),
        StatusCode::UNAUTHORIZED
    );
    let fresh = pairing.current().expect("a replacement code");
    assert_ne!(fresh.code, code.code);
    assert_eq!(
        run.pair_code("Alice", &fresh.code).await.status(),
        StatusCode::OK
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn pairing_is_rate_limited_per_address() {
    let fx = Fixture::new();
    let run = Running::start(&fx);
    for i in 0..10 {
        let res = run.pair_code("Mallory", "123456").await;
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED, "request {i}");
    }
    let res = run.pair_code("Mallory", "123456").await;
    assert_eq!(res.status(), StatusCode::TOO_MANY_REQUESTS);
    let retry: u64 = res.headers()["retry-after"]
        .to_str()
        .unwrap()
        .parse()
        .unwrap();
    assert!((1..=60).contains(&retry));
    assert_eq!(res.headers()["content-type"], "application/problem+json");
    let problem: Value = res.json().await.unwrap();
    assert_eq!(problem["status"], 429);
    assert_eq!(problem["retryAfterSeconds"], retry);
}

#[tokio::test(flavor = "multi_thread")]
async fn scopes_are_enforced_per_route() {
    let fx = Fixture::new();
    let run = Running::start(&fx);
    let control = fx.add_device("control-only", &["control"]).await;
    let reader = fx.add_device("reader-only", &["library:read"]).await;
    let none = fx.add_device("nothing", &[]).await;

    // control: player, queue, state; not the library.
    assert_eq!(run.get(&control, "/state").await.status(), StatusCode::OK);
    assert_eq!(run.get(&control, "/queue").await.status(), StatusCode::OK);
    assert_eq!(
        run.get(&control, "/library/albums").await.status(),
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        run.get(&control, "/playlists").await.status(),
        StatusCode::FORBIDDEN
    );

    // library:read: browse; not control.
    assert_eq!(
        run.get(&reader, "/library/albums").await.status(),
        StatusCode::OK
    );
    assert_eq!(
        run.get(&reader, "/playlists").await.status(),
        StatusCode::OK
    );
    assert_eq!(
        run.get(&reader, "/state").await.status(),
        StatusCode::FORBIDDEN
    );
    let res = run.post(&reader, "/player/play", json!({})).await;
    assert_eq!(res.status(), StatusCode::FORBIDDEN);
    assert_eq!(res.headers()["content-type"], "application/problem+json");
    let problem: Value = res.json().await.unwrap();
    assert_eq!(problem["type"], "urn:segue:problem:forbidden");

    // Artwork accepts either scope (this one 409s: no server, so no cover).
    assert_ne!(
        run.get(&control, "/artwork/al-al1?size=64").await.status(),
        StatusCode::FORBIDDEN
    );
    assert_ne!(
        run.get(&reader, "/artwork/al-al1?size=64").await.status(),
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        run.get(&none, "/artwork/al-al1").await.status(),
        StatusCode::FORBIDDEN
    );

    // Public routes are public for everyone.
    assert_eq!(
        run.get(&none, "/capabilities").await.status(),
        StatusCode::OK
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn revoked_tokens_stop_working() {
    let fx = Fixture::new();
    let run = Running::start(&fx);
    let token = fx.add_device("Pixel", &["control", "library:read"]).await;
    assert_eq!(run.get(&token, "/state").await.status(), StatusCode::OK);
    fx.core
        .send(ndp_core::RemoteCommand::RevokeDevice {
            id: fx.device_id(&token),
        })
        .await
        .unwrap();
    let res = run.get(&token, "/state").await;
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(res.headers()["content-type"], "application/problem+json");
}

#[tokio::test(flavor = "multi_thread")]
async fn authenticated_requests_touch_the_device() {
    let fx = Fixture::new();
    let run = Running::start(&fx);
    let token = fx.add_device("Pixel", &["control"]).await;
    assert!(fx.core.snapshot().remote.devices[0].last_seen_ms.is_none());
    run.get(&token, "/state").await;
    let touched = (0..50).any(|_| {
        std::thread::sleep(std::time::Duration::from_millis(20));
        fx.core.snapshot().remote.devices[0].last_seen_ms.is_some()
    });
    assert!(touched);
}

#[tokio::test(flavor = "multi_thread")]
async fn errors_are_problem_json_with_core_statuses() {
    let fx = Fixture::new();
    let run = Running::start(&fx);
    let token = fx.add_device("Pixel", &["control", "library:read"]).await;
    let check = |res: reqwest::Response, status: StatusCode, kind: &'static str| async move {
        assert_eq!(res.status(), status, "{kind}");
        assert_eq!(
            res.headers()["content-type"],
            "application/problem+json",
            "{kind}"
        );
        let p: Value = res.json().await.unwrap();
        assert_eq!(p["status"], status.as_u16());
        assert_eq!(p["type"], format!("urn:segue:problem:{kind}"));
        assert!(p["title"].as_str().is_some_and(|t| !t.is_empty()));
        assert!(p["detail"].is_string());
    };
    // Core Invalid -> 422.
    check(
        run.http
            .delete(run.url("/queue/items/9"))
            .bearer_auth(&token)
            .send()
            .await
            .unwrap(),
        StatusCode::UNPROCESSABLE_ENTITY,
        "invalid",
    )
    .await;
    // Library NotFound -> 404.
    check(
        run.get(&token, "/library/albums/nope").await,
        StatusCode::NOT_FOUND,
        "notFound",
    )
    .await;
    check(
        run.get(&token, "/playlists/nope").await,
        StatusCode::NOT_FOUND,
        "notFound",
    )
    .await;
    // Core NotConnected -> 409 (no Navidrome account in this fixture).
    check(
        run.get(&token, "/artwork/al-al1?size=64").await,
        StatusCode::CONFLICT,
        "notConnected",
    )
    .await;
    // Unknown route and wrong method.
    check(
        run.get(&token, "/nothing/here").await,
        StatusCode::NOT_FOUND,
        "notFound",
    )
    .await;
    let res = run
        .http
        .put(run.url("/state"))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(res.headers()["content-type"], "application/problem+json");
    // Malformed bodies and parameters.
    let res = run
        .http
        .post(run.url("/player/seek"))
        .bearer_auth(&token)
        .header("content-type", "application/json")
        .body("{nope")
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    assert_eq!(res.headers()["content-type"], "application/problem+json");
    check(
        run.post(&token, "/player/seek", json!({"positionMs": "soon"}))
            .await,
        StatusCode::UNPROCESSABLE_ENTITY,
        "invalid",
    )
    .await;
    check(
        run.get(&token, "/library/albums?limit=abc").await,
        StatusCode::UNPROCESSABLE_ENTITY,
        "invalid",
    )
    .await;
    check(
        run.post(
            &token,
            "/queue/items",
            json!({"source": {"type": "songs", "ids": []}, "position": "last"}),
        )
        .await,
        StatusCode::UNPROCESSABLE_ENTITY,
        "invalid",
    )
    .await;
    check(
        run.http
            .put(run.url("/player/volume"))
            .bearer_auth(&token)
            .json(&json!({"volume": 300}))
            .send()
            .await
            .unwrap(),
        StatusCode::UNPROCESSABLE_ENTITY,
        "invalid",
    )
    .await;
    check(
        run.http
            .put(run.url("/player/mode"))
            .bearer_auth(&token)
            .json(&json!({}))
            .send()
            .await
            .unwrap(),
        StatusCode::UNPROCESSABLE_ENTITY,
        "invalid",
    )
    .await;
}

#[tokio::test(flavor = "multi_thread")]
async fn library_routes_report_an_unloaded_catalog() {
    let fx = Fixture::unloaded();
    let run = Running::start(&fx);
    let token = fx.add_device("Pixel", &["control", "library:read"]).await;
    for path in [
        "/library/albums",
        "/library/albums/al1",
        "/library/artists",
        "/library/artists/ar1",
        "/library/search?q=a",
        "/playlists",
        "/playlists/p1",
    ] {
        let res = run.get(&token, path).await;
        assert_eq!(res.status(), StatusCode::CONFLICT, "{path}");
        assert_eq!(
            res.headers()["content-type"],
            "application/problem+json",
            "{path}"
        );
        let problem: Value = res.json().await.unwrap();
        assert_eq!(problem["status"], 409, "{path}");
        assert_eq!(
            problem["type"], "urn:segue:problem:libraryNotLoaded",
            "{path}"
        );
    }

    // A smart rule preview would otherwise report 0 matches.
    let rules = json!({"criteria": {"all": [{"is": {"loved": true}}]}});
    let res = run.post(&token, "/smart/preview", rules).await;
    assert_eq!(res.status(), StatusCode::CONFLICT);
    let problem: Value = res.json().await.unwrap();
    assert_eq!(problem["type"], "urn:segue:problem:libraryNotLoaded");

    // The state still answers, so the phone can show the load.
    let res = run.get(&token, "/state").await;
    assert_eq!(res.status(), StatusCode::OK);
    let body: Value = res.json().await.unwrap();
    assert!(body["library"]["loadedAt"].is_null());
    assert_eq!(body["library"]["load"]["status"], "idle");
}

#[tokio::test(flavor = "multi_thread")]
async fn player_controls_are_reflected_in_state() {
    let fx = Fixture::new();
    let run = Running::start(&fx);
    let token = fx.add_device("Pixel", &["control", "library:read"]).await;
    let state = |run: &Running, token: &str| {
        let http = run.http.clone();
        let (url, token) = (run.url("/state"), token.to_owned());
        async move {
            http.get(url)
                .bearer_auth(token)
                .send()
                .await
                .unwrap()
                .json::<Value>()
                .await
                .unwrap()
        }
    };
    let before = state(&run, &token).await;
    assert_eq!(before["playback"]["status"], "stopped");
    assert_eq!(before["serverConnected"], false);

    let res = run
        .http
        .put(run.url("/player/volume"))
        .bearer_auth(&token)
        .json(&json!({"volume": 35}))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    let res = run
        .http
        .put(run.url("/player/mode"))
        .bearer_auth(&token)
        .json(&json!({"shuffle": true, "repeat": "all"}))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    let after = state(&run, &token).await;
    assert_eq!(after["playback"]["volume"], 35);
    assert_eq!(after["playback"]["shuffle"], true);
    assert_eq!(after["playback"]["repeat"], "all");
    assert!(after["seq"].as_u64() > before["seq"].as_u64());

    // Playing needs a server; tests/playback.rs covers toggle and next with a mock one.
    // Without one, transport commands are accepted and change nothing.
    for action in ["play", "pause", "toggle", "next", "previous"] {
        let res = run
            .post(&token, &format!("/player/{action}"), json!(null))
            .await;
        assert!(
            res.status().is_success() || res.status().is_client_error(),
            "{action}: {}",
            res.status()
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn queue_library_and_playlist_routes() {
    let fx = Fixture::new();
    let run = Running::start(&fx);
    let token = fx.add_device("Pixel", &["control", "library:read"]).await;

    // Library.
    let albums: Value = run
        .get(&token, "/library/albums")
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(albums["total"], 2);
    assert_eq!(albums["items"][0]["id"], "al2", "recently added first");
    let by_title: Value = run
        .get(&token, "/library/albums?sort=title&limit=1&offset=1")
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(by_title["items"].as_array().unwrap().len(), 1);
    assert_eq!(by_title["items"][0]["name"], "Second Wind");
    assert_eq!(by_title["limit"], 1);
    let album: Value = run
        .get(&token, "/library/albums/al1")
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(album["album"]["name"], "First Light");
    assert_eq!(album["songs"].as_array().unwrap().len(), 2);
    assert_eq!(album["songs"][0]["title"], "Dawn Chorus");
    let artists: Value = run
        .get(&token, "/library/artists")
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(artists["total"], 1);
    let artist: Value = run
        .get(&token, "/library/artists/ar1")
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(artist["artist"]["name"], "Nina Example");
    assert_eq!(artist["albums"].as_array().unwrap().len(), 2);
    let found: Value = run
        .get(&token, "/library/search?q=dawn")
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(found["songs"][0]["id"], "s1");
    assert!(
        found["albums"].is_array() && found["artists"].is_array() && found["playlists"].is_array()
    );
    let found: Value = run
        .get(&token, "/library/search?q=road&kind=playlists")
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(found["playlists"][0]["id"], "p1");

    // Playlists.
    let list: Value = run.get(&token, "/playlists").await.json().await.unwrap();
    assert_eq!(list["items"][0]["name"], "Road Trip");
    let playlist: Value = run.get(&token, "/playlists/p1").await.json().await.unwrap();
    assert_eq!(playlist["songs"].as_array().unwrap().len(), 2);
    assert_eq!(playlist["smart"], false);
    assert!(playlist["rules"].is_null());

    // Queue.
    let q = json!({"source": {"type": "songs", "ids": ["s1", "s2"], "name": "Test"}, "position": "last"});
    assert_eq!(
        run.post(&token, "/queue/items", q).await.status(),
        StatusCode::NO_CONTENT
    );
    let nx = json!({"source": {"type": "album", "id": "al2"}, "position": "next"});
    assert_eq!(
        run.post(&token, "/queue/items", nx).await.status(),
        StatusCode::NO_CONTENT
    );
    let queue: Value = run.get(&token, "/queue").await.json().await.unwrap();
    assert_eq!(queue["items"].as_array().unwrap().len(), 3);
    let mv = run
        .post(&token, "/queue/move", json!({"from": 0, "to": 2}))
        .await;
    assert_eq!(mv.status(), StatusCode::NO_CONTENT);
    let rm = run
        .http
        .delete(run.url("/queue/items/0"))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(rm.status(), StatusCode::NO_CONTENT);
    let queue: Value = run.get(&token, "/queue").await.json().await.unwrap();
    assert_eq!(queue["items"].as_array().unwrap().len(), 2);
    let rp = json!({"source": {"type": "playlist", "id": "p1"}, "play": false});
    assert_eq!(
        run.post(&token, "/queue/replace", rp).await.status(),
        StatusCode::NO_CONTENT
    );
    let queue: Value = run.get(&token, "/queue").await.json().await.unwrap();
    let ids: Vec<&str> = queue["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["songId"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["s1", "s3"]);
    assert_eq!(queue["source"]["kind"], "playlist");
    assert_eq!(
        run.http
            .delete(run.url("/queue/items"))
            .bearer_auth(&token)
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::NO_CONTENT
    );
    let queue: Value = run.get(&token, "/queue").await.json().await.unwrap();
    assert!(queue["items"].as_array().unwrap().is_empty());

    // Outputs.
    let outputs: Value = run.get(&token, "/outputs").await.json().await.unwrap();
    assert!(outputs["devices"].is_array());
    assert!(outputs["current"].is_object());
}
