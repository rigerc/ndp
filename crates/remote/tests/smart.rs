//! Smart playlist editing through the API: catalog, preview, validation,
//! scopes and a create/update/delete round trip against a mock Navidrome.

mod common;

use common::{Fixture, Running};
use ndp_core::AccountCommand;
use serde_json::{Value, json};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn subsonic_ok(kind: &str) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({"subsonic-response": {
        "status": "ok", "version": "1.16.1", "type": kind,
        "serverVersion": "0.99.0", "openSubsonic": true,
        "openSubsonicExtensions": []}}))
}

async fn mock_server(kind: &str, native: bool) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(path("/api/v1/server"))
        .respond_with(ResponseTemplate::new(404))
        .mount(&server)
        .await;
    Mock::given(path("/rest/ping"))
        .respond_with(subsonic_ok(kind))
        .mount(&server)
        .await;
    Mock::given(path("/rest/getOpenSubsonicExtensions"))
        .respond_with(subsonic_ok(kind))
        .mount(&server)
        .await;
    Mock::given(path("/rest/getPlaylists"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"subsonic-response": {
            "status": "ok", "version": "1.16.1", "type": kind,
            "serverVersion": "0.99.0", "openSubsonic": true,
            "playlists": {"playlist": []}}})),
        )
        .mount(&server)
        .await;
    if native {
        Mock::given(method("POST"))
            .and(path("/auth/login"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"token": "t"})))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/api/playlist"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id": "new1"})))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/api/playlist"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
            .mount(&server)
            .await;
        Mock::given(method("PUT"))
            .and(path("/api/playlist/new1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id": "new1"})))
            .mount(&server)
            .await;
        Mock::given(method("DELETE"))
            .and(path("/api/playlist/new1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id": "new1"})))
            .mount(&server)
            .await;
    }
    server
}

async fn connect(fx: &Fixture, upstream: &MockServer) {
    fx.core
        .send(AccountCommand::Connect {
            url: upstream.uri(),
            username: "user".into(),
            password: "pass".into(),
            api_key: None,
        })
        .await
        .expect("connects to the mock server");
}

async fn send(
    run: &Running,
    verb: &str,
    token: &str,
    path: &str,
    body: Value,
) -> reqwest::Response {
    let m = reqwest::Method::from_bytes(verb.as_bytes()).unwrap();
    run.http
        .request(m, run.url(path))
        .bearer_auth(token)
        .json(&body)
        .send()
        .await
        .unwrap()
}

fn rules() -> Value {
    json!({"all": [{"contains": {"title": "wind"}}], "sort": "title", "limit": 10})
}

#[tokio::test(flavor = "multi_thread")]
async fn capabilities_and_catalog() {
    let fx = Fixture::new();
    let run = Running::start(&fx);
    let token = fx.add_device("Pixel", &["library:read"]).await;
    let caps: Value = run
        .http
        .get(run.url("/capabilities"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(caps["features"]["smartPlaylistEditing"], true);

    let catalog: Value = run.get(&token, "/smart/fields").await.json().await.unwrap();
    let fields = catalog["fields"].as_array().unwrap();
    let genre = fields.iter().find(|f| f["name"] == "genre").unwrap();
    assert_eq!(genre["valueType"], "text");
    assert_eq!(genre["group"], "Track");
    assert!(
        catalog["operators"]["date"]
            .as_array()
            .unwrap()
            .contains(&json!("inTheLast"))
    );
    assert!(
        !catalog["operators"]["text"]
            .as_array()
            .unwrap()
            .contains(&json!("inTheLast"))
    );
    assert_eq!(catalog["templates"].as_array().unwrap().len(), 4);
    assert!(catalog["templates"][0]["criteria"]["all"].is_array());
}

#[tokio::test(flavor = "multi_thread")]
async fn preview_counts_matches_and_reports_unavailable() {
    let fx = Fixture::new();
    let run = Running::start(&fx);
    let token = fx.add_device("Pixel", &["library:read"]).await;

    let res = run
        .post(&token, "/smart/preview", json!({"criteria": rules()}))
        .await;
    assert_eq!(res.status(), 200);
    let body: Value = res.json().await.unwrap();
    assert_eq!(body["count"], 1);
    assert_eq!(body["songs"][0]["id"], "s3");

    let unknown = json!({"criteria": {"all": [{"fuzzyMatch": {"title": "x"}}]}});
    let res = run.post(&token, "/smart/preview", unknown).await;
    assert_eq!(res.status(), 422);
    let problem: Value = res.json().await.unwrap();
    assert_eq!(problem["type"], "urn:segue:problem:previewUnavailable");

    let res = run
        .post(&token, "/smart/preview", json!({"criteria": {"nope": 1}}))
        .await;
    assert_eq!(res.status(), 422);
    let problem: Value = res.json().await.unwrap();
    assert_eq!(problem["issues"][0]["path"], "$");
}

#[tokio::test(flavor = "multi_thread")]
async fn writes_need_the_playlists_write_scope() {
    let fx = Fixture::new();
    let run = Running::start(&fx);
    let token = fx.add_device("Pixel", &["control", "library:read"]).await;
    let body = json!({"name": "A", "public": false, "criteria": rules()});
    assert_eq!(run.post(&token, "/playlists", body).await.status(), 403);
    assert_eq!(
        send(&run, "PUT", &token, "/playlists/p1", json!({"name": "B"}))
            .await
            .status(),
        403
    );
    assert_eq!(
        send(&run, "DELETE", &token, "/playlists/p1", json!(null))
            .await
            .status(),
        403
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn invalid_rules_list_their_issues() {
    let fx = Fixture::new();
    let run = Running::start(&fx);
    let token = fx.add_device("Pixel", &["playlists:write"]).await;
    let bad = json!({"name": "A", "public": false, "criteria": {
        "all": [{"gt": {"rating": "lots"}}, {"inTheLast": {"title": 3}}], "limitPercent": 0}});
    let res = run.post(&token, "/playlists", bad).await;
    assert_eq!(res.status(), 422);
    let problem: Value = res.json().await.unwrap();
    assert_eq!(problem["type"], "urn:segue:problem:invalid");
    let paths: Vec<&str> = problem["issues"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["path"].as_str().unwrap())
        .collect();
    assert!(
        paths.contains(&"all[0]") && paths.contains(&"all[1]"),
        "{paths:?}"
    );
    assert!(problem["issues"][0]["message"].as_str().is_some());

    let res = run
        .post(
            &token,
            "/playlists",
            json!({"name": "  ", "public": false, "criteria": rules()}),
        )
        .await;
    assert_eq!(res.status(), 422);
    let res = send(&run, "PUT", &token, "/playlists/p1", json!({})).await;
    assert_eq!(res.status(), 422);
}

#[tokio::test(flavor = "multi_thread")]
async fn create_update_delete_round_trip() {
    let upstream = mock_server("navidrome", true).await;
    let fx = Fixture::new();
    connect(&fx, &upstream).await;
    let run = Running::start(&fx);
    let token = fx.add_device("Pixel", &["playlists:write"]).await;

    // Unknown rules are kept, not rejected.
    let criteria = json!({"all": [{"contains": {"title": "wind"}},
        {"similarTo": {"artist": ["Bonobo"]}}], "sort": "random", "limitPercent": 25});
    let res = run
        .post(
            &token,
            "/playlists",
            json!({"name": " Windy ", "comment": "c", "public": true, "criteria": criteria}),
        )
        .await;
    let status = res.status();
    let text = res.text().await.unwrap();
    assert_eq!(status, 201, "{text}");
    let res_json: Value = serde_json::from_str(&text).unwrap();
    let created = res_json;
    assert_eq!(created["id"], "new1");

    let res = send(
        &run,
        "PUT",
        &token,
        "/playlists/new1",
        json!({"name": "Renamed", "criteria": rules()}),
    )
    .await;
    assert_eq!(res.status(), 204);
    let res = send(&run, "DELETE", &token, "/playlists/new1", json!(null)).await;
    assert_eq!(res.status(), 204);

    let requests = upstream.received_requests().await.unwrap();
    let body_of = |verb: &str| -> Value {
        let r = requests
            .iter()
            .find(|r| r.method.as_str() == verb && r.url.path().starts_with("/api/playlist"))
            .unwrap_or_else(|| panic!("no {verb} request"));
        serde_json::from_slice(&r.body).unwrap_or(Value::Null)
    };
    let post = body_of("POST");
    assert_eq!(post["name"], "Windy");
    assert_eq!(post["public"], true);
    assert_eq!(post["rules"], criteria);
    let put = body_of("PUT");
    assert_eq!(put["name"], "Renamed");
    assert_eq!(put["rules"], rules());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_server_without_the_native_api_answers_501() {
    let upstream = mock_server("gonic", false).await;
    let fx = Fixture::new();
    connect(&fx, &upstream).await;
    let run = Running::start(&fx);
    let token = fx.add_device("Pixel", &["playlists:write"]).await;
    let res = run
        .post(
            &token,
            "/playlists",
            json!({"name": "A", "public": false, "criteria": rules()}),
        )
        .await;
    assert_eq!(res.status(), 501);
    let problem: Value = res.json().await.unwrap();
    assert_eq!(problem["type"], "urn:segue:problem:nativeApiUnavailable");
}
