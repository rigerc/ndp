//! Offline tests against a mock server.

use std::collections::HashMap;
use std::time::Duration;

use ndp_navidrome::native::{
    Backoff, NativeApi, NativeError, NativeResult, NativeSong, NewPlaylist, Page, PlaylistUpdate,
    SongQuery, songs_updated_since,
};
use ndp_navidrome::subsonic::{AlbumListQuery, AlbumListType};
use ndp_navidrome::v1::{Capabilities as V1Capabilities, Grant, Problem, ProblemCode, Scope};
use ndp_navidrome::{Credentials, Error, NativeClient, Server};
use serde_json::{Value, json};
use wiremock::matchers::{header, method, path, query_param, query_param_is_missing};
use wiremock::{Match, Mock, MockServer, Request, ResponseTemplate};

fn subsonic(body: Value) -> ResponseTemplate {
    let mut inner = json!({
        "status": "ok", "version": "1.16.1", "type": "navidrome",
        "serverVersion": "0.99.0", "openSubsonic": true
    });
    if let (Some(map), Some(extra)) = (inner.as_object_mut(), body.as_object()) {
        map.extend(extra.clone());
    }
    ResponseTemplate::new(200).set_body_json(json!({ "subsonic-response": inner }))
}

fn subsonic_error(code: i64, message: &str) -> ResponseTemplate {
    subsonic(json!({"status": "failed", "error": {"code": code, "message": message}}))
}

fn not_found() -> ResponseTemplate {
    ResponseTemplate::new(404).set_body_string("404 page not found")
}

fn v1_server_json() -> Value {
    json!({
        "name": "Navidrome", "serverVersion": "0.70.0", "specVersion": "1.0.0",
        "setupRequired": false,
        "loginMethods": {"password": {}, "passkey": {"rp": "x"}}
    })
}

async fn mount_extensions(server: &MockServer, names: &[&str]) {
    let list: Vec<Value> = names
        .iter()
        .map(|n| json!({"name": n, "versions": [1]}))
        .collect();
    Mock::given(path("/rest/getOpenSubsonicExtensions"))
        .respond_with(subsonic(json!({"openSubsonicExtensions": list})))
        .mount(server)
        .await;
}

async fn mount_no_v1(server: &MockServer) {
    Mock::given(path("/api/v1/server"))
        .respond_with(not_found())
        .mount(server)
        .await;
    Mock::given(path("/rest/ping"))
        .respond_with(subsonic_error(40, "Wrong username or password"))
        .mount(server)
        .await;
}

#[tokio::test]
async fn probe_reads_api_v1_server_info() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/server"))
        .respond_with(ResponseTemplate::new(200).set_body_json(v1_server_json()))
        .expect(1)
        .mount(&server)
        .await;

    let probe = Server::probe(&server.uri()).await.expect("probe");
    assert!(probe.api_v1);
    assert_eq!(probe.display_name(), "Navidrome");
    assert_eq!(probe.display_version().as_deref(), Some("0.70.0"));
    assert!(probe.v1_password_login());
    assert!(!probe.setup_required());
    assert!(probe.is_navidrome());
    // An unknown login method is kept, not an error.
    let info = probe.v1_server.expect("v1 info");
    assert!(info.login_methods.other.contains_key("passkey"));
}

#[tokio::test]
async fn probe_falls_back_to_subsonic_ping_on_404() {
    let server = MockServer::start().await;
    mount_no_v1(&server).await;

    let probe = Server::probe(&server.uri()).await.expect("probe");
    assert!(!probe.api_v1);
    assert!(probe.v1_server.is_none());
    let ping = probe.subsonic.as_ref().expect("ping info");
    assert_eq!(ping.server_type.as_deref(), Some("navidrome"));
    assert!(ping.open_subsonic);
    assert!(probe.is_navidrome());
}

#[tokio::test]
async fn probe_rejects_a_server_that_speaks_neither() {
    let server = MockServer::start().await;
    Mock::given(path("/api/v1/server"))
        .respond_with(not_found())
        .mount(&server)
        .await;
    Mock::given(path("/rest/ping"))
        .respond_with(ResponseTemplate::new(200).set_body_string("<html>hello</html>"))
        .mount(&server)
        .await;
    let err = Server::probe(&server.uri())
        .await
        .expect_err("not a server");
    assert!(matches!(err, Error::Protocol(_)), "{err:?}");
}

#[tokio::test]
async fn capabilities_merge_v1_and_extensions() {
    let server = MockServer::start().await;
    Mock::given(path("/api/v1/server"))
        .respond_with(ResponseTemplate::new(200).set_body_json(v1_server_json()))
        .mount(&server)
        .await;
    Mock::given(path("/api/v1/capabilities"))
        .and(header("authorization", "Bearer grant-secret"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "core": {"version": 1}, "password": {"version": 1}, "grants": {"version": 2},
            "futureModule": {"version": 7}
        })))
        .expect(1)
        .mount(&server)
        .await;
    mount_extensions(&server, &["songLyrics", "sonicSimilarity", "mystery"]).await;

    let connected = Server::connect(&server.uri(), Credentials::v1_grant("grant-secret"))
        .await
        .expect("connect");
    let caps = connected.capabilities();
    assert!(caps.api_v1 && caps.v1_known && caps.v1_grants && caps.v1_password);
    assert!(caps.song_lyrics && caps.sonic_similarity);
    assert!(!caps.api_key_auth && !caps.form_post);
    assert_eq!(caps.v1_modules.get("futureModule"), Some(&7));
    assert!(caps.extensions.contains_key("mystery"));
    assert!(caps.native_api);
    // A grant-only login has no password for the native API.
    assert!(connected.native().is_none());
}

/// Matches when `t` is the MD5 of password + salt.
struct ValidToken(&'static str);

impl Match for ValidToken {
    fn matches(&self, request: &Request) -> bool {
        use md5::{Digest, Md5};
        let q: HashMap<_, _> = request.url.query_pairs().into_owned().collect();
        let (Some(t), Some(s)) = (q.get("t"), q.get("s")) else {
            return false;
        };
        let expected: String = Md5::digest(format!("{}{s}", self.0))
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        *t == expected && q.get("u").map(String::as_str) == Some("alice")
    }
}

#[tokio::test]
async fn uses_api_key_when_the_server_lists_the_extension() {
    let server = MockServer::start().await;
    mount_no_v1(&server).await;
    mount_extensions(&server, &["apiKeyAuthentication"]).await;
    Mock::given(path("/rest/getMusicFolders"))
        .and(query_param("apiKey", "KEY123"))
        .and(query_param_is_missing("t"))
        .and(query_param_is_missing("u"))
        .respond_with(subsonic(
            json!({"musicFolders": {"musicFolder": [{"id": 1, "name": "Main"}]}}),
        ))
        .expect(1)
        .mount(&server)
        .await;

    let creds = Credentials::PasswordWithApiKey {
        username: "alice".into(),
        password: "pw".into(),
        api_key: "KEY123".into(),
    };
    let connected = Server::connect(&server.uri(), creds)
        .await
        .expect("connect");
    assert!(connected.capabilities().api_key_auth);
    let folders = connected.subsonic().music_folders().await.expect("folders");
    assert_eq!(folders[0].id, "1");
    assert_eq!(folders[0].name, "Main");
}

#[tokio::test]
async fn uses_salted_token_when_api_key_is_not_listed() {
    let server = MockServer::start().await;
    mount_no_v1(&server).await;
    mount_extensions(&server, &["songLyrics"]).await;
    Mock::given(path("/rest/getMusicFolders"))
        .and(ValidToken("pw"))
        .and(query_param_is_missing("apiKey"))
        .and(query_param_is_missing("p"))
        .respond_with(subsonic(json!({"musicFolders": {"musicFolder": []}})))
        .expect(2)
        .mount(&server)
        .await;

    let creds = Credentials::PasswordWithApiKey {
        username: "alice".into(),
        password: "pw".into(),
        api_key: "KEY123".into(),
    };
    let connected = Server::connect(&server.uri(), creds)
        .await
        .expect("connect");
    assert!(!connected.capabilities().api_key_auth);
    // Two calls: each uses a fresh salt.
    connected.subsonic().music_folders().await.expect("first");
    connected.subsonic().music_folders().await.expect("second");
}

#[tokio::test]
async fn api_key_only_credentials_always_send_the_key() {
    let server = MockServer::start().await;
    mount_no_v1(&server).await;
    mount_extensions(&server, &[]).await;
    Mock::given(path("/rest/getMusicFolders"))
        .and(query_param("apiKey", "ONLY"))
        .respond_with(subsonic(json!({"musicFolders": {}})))
        .expect(1)
        .mount(&server)
        .await;
    let connected = Server::connect(&server.uri(), Credentials::api_key("ONLY"))
        .await
        .expect("connect");
    assert!(
        connected
            .subsonic()
            .music_folders()
            .await
            .expect("folders")
            .is_empty()
    );
    assert!(connected.native().is_none());
}

#[tokio::test]
async fn posts_a_form_when_form_post_is_listed() {
    let server = MockServer::start().await;
    mount_no_v1(&server).await;
    mount_extensions(&server, &["formPost"]).await;
    Mock::given(method("POST"))
        .and(path("/rest/search3"))
        .and(header("content-type", "application/x-www-form-urlencoded"))
        .and(wiremock::matchers::body_string_contains("query=a+b"))
        .and(wiremock::matchers::body_string_contains("u=alice"))
        .and(wiremock::matchers::body_string_contains("t="))
        .and(query_param_is_missing("t"))
        .respond_with(subsonic(
            json!({"searchResult3": {"song": [{"id": "s1", "title": "T"}]}}),
        ))
        .expect(1)
        .mount(&server)
        .await;

    let connected = Server::connect(&server.uri(), Credentials::password("alice", "pw"))
        .await
        .expect("connect");
    assert!(connected.capabilities().form_post);
    let found = connected
        .subsonic()
        .search3(&ndp_navidrome::subsonic::SearchQuery::new("a b"))
        .await
        .expect("search");
    assert_eq!(found.song[0].id, "s1");
    assert!(found.album.is_empty());
}

#[tokio::test]
async fn stream_url_carries_authentication_and_options() {
    let server = MockServer::start().await;
    mount_no_v1(&server).await;
    mount_extensions(&server, &[]).await;
    let connected = Server::connect(&server.uri(), Credentials::password("alice", "pw"))
        .await
        .expect("connect");
    let url = connected
        .subsonic()
        .stream_url(
            "song 1",
            &ndp_navidrome::subsonic::StreamOptions {
                max_bit_rate: Some(192),
                format: Some("mp3".into()),
                ..Default::default()
            },
        )
        .expect("url");
    let q: HashMap<_, _> = url.query_pairs().into_owned().collect();
    assert_eq!(url.path(), "/rest/stream");
    assert_eq!(q["id"], "song 1");
    assert_eq!(q["maxBitRate"], "192");
    assert_eq!(q["format"], "mp3");
    assert!(q.contains_key("t") && q.contains_key("s") && q["u"] == "alice");
}

#[tokio::test]
async fn subsonic_errors_map_to_the_right_variants() {
    let server = MockServer::start().await;
    mount_no_v1(&server).await;
    mount_extensions(&server, &[]).await;
    Mock::given(path("/rest/getSong"))
        .and(query_param("id", "missing"))
        .respond_with(subsonic_error(70, "Song not found"))
        .mount(&server)
        .await;
    Mock::given(path("/rest/getAlbum"))
        .respond_with(subsonic_error(40, "Wrong username or password"))
        .mount(&server)
        .await;
    Mock::given(path("/rest/getPlayQueue"))
        .respond_with(ResponseTemplate::new(503))
        .mount(&server)
        .await;
    Mock::given(path("/rest/getLyricsBySongId"))
        .respond_with(not_found())
        .mount(&server)
        .await;
    let connected = Server::connect(&server.uri(), Credentials::password("alice", "pw"))
        .await
        .expect("connect");
    let sub = connected.subsonic();
    assert!(matches!(sub.song("missing").await, Err(Error::NotFound(_))));
    assert!(matches!(sub.album("x").await, Err(Error::Auth(_))));
    assert!(matches!(
        sub.play_queue().await,
        Err(Error::Server { code: 503, .. })
    ));
    assert!(matches!(
        sub.lyrics_by_song_id("x").await,
        Err(Error::Unavailable(_))
    ));
}

#[tokio::test]
async fn subsonic_types_tolerate_unknown_and_missing_fields() {
    let server = MockServer::start().await;
    mount_no_v1(&server).await;
    mount_extensions(&server, &[]).await;
    Mock::given(path("/rest/getAlbum"))
        .respond_with(subsonic(json!({"album": {
            "id": 7, "name": "A", "futureField": [1, 2],
            "song": [{
                "id": "s", "title": "T", "suffix": "flac", "bitDepth": 24, "samplingRate": 96000,
                "bitRate": 2000, "played": "2026-01-01T00:00:00Z", "playCount": 3, "userRating": 4,
                "starred": "2026-01-02T00:00:00Z", "created": "2025-01-01T00:00:00Z",
                "replayGain": {"trackGain": -3.5, "albumPeak": 0.99, "brandNew": 1},
                "duration": 3, "somethingNew": {"a": 1}
            }, {"id": "s2", "title": "bare"}]
        }})))
        .mount(&server)
        .await;
    Mock::given(path("/rest/getAlbumList2"))
        .and(query_param("type", "byYear"))
        .and(query_param("fromYear", "1970"))
        .and(query_param("toYear", "1979"))
        .and(query_param("size", "10"))
        .and(query_param("offset", "20"))
        .respond_with(subsonic(json!({"albumList2": {}})))
        .expect(1)
        .mount(&server)
        .await;
    let connected = Server::connect(&server.uri(), Credentials::password("alice", "pw"))
        .await
        .expect("connect");
    let album = connected.subsonic().album("7").await.expect("album");
    assert_eq!(album.id, "7");
    let song = &album.song[0];
    assert_eq!(song.bit_depth, Some(24));
    assert_eq!(song.sampling_rate, Some(96000));
    assert_eq!(song.play_count, Some(3));
    assert_eq!(song.user_rating, Some(4));
    assert!(song.is_starred());
    assert_eq!(
        song.replay_gain.as_ref().and_then(|r| r.track_gain),
        Some(-3.5)
    );
    assert_eq!(album.song[1].suffix, None);

    let mut query = AlbumListQuery::new(
        AlbumListType::ByYear {
            from: 1970,
            to: 1979,
        },
        10,
    );
    query.offset = 20;
    assert!(
        connected
            .subsonic()
            .album_list2(&query)
            .await
            .expect("list")
            .is_empty()
    );
}

#[test]
fn v1_enums_keep_unknown_values() {
    let grant: Grant = serde_json::from_value(json!({
        "id": "g1", "name": "Laptop", "client": "Segue", "clientVersion": null,
        "scopes": ["read", "all", "teleport"], "provider": "passkey",
        "createdAt": "2026-01-01T00:00:00Z", "lastUsedAt": null, "lastUsedIp": null,
        "current": true
    }))
    .expect("grant");
    assert_eq!(
        grant.scopes,
        vec![Scope::Read, Scope::All, Scope::Unknown("teleport".into())]
    );
    let back = serde_json::to_value(&grant).expect("serialize");
    assert_eq!(back["scopes"], json!(["read", "all", "teleport"]));

    let problem: Problem = serde_json::from_value(json!({
        "title": "Slow down", "status": 429, "code": "brand_new_code"
    }))
    .expect("problem");
    assert_eq!(
        problem.code,
        Some(ProblemCode::Unknown("brand_new_code".into()))
    );
    let known: Problem =
        serde_json::from_value(json!({"title": "x", "status": 429, "code": "rate_limited"}))
            .expect("known");
    assert_eq!(known.code, Some(ProblemCode::RateLimited));

    let caps: V1Capabilities =
        serde_json::from_value(json!({"core": {"version": 1}, "x": {"version": 3}})).expect("caps");
    assert_eq!(caps.modules().get("x"), Some(&3));
}

#[tokio::test]
async fn v1_login_and_grants_round_trip() {
    let server = MockServer::start().await;
    let grant = json!({
        "id": "g1", "name": "host", "client": "Segue", "clientVersion": "0.1.0",
        "scopes": ["all"], "provider": "password", "createdAt": "2026-01-01T00:00:00Z",
        "lastUsedAt": null, "lastUsedIp": null, "current": true
    });
    Mock::given(method("POST"))
        .and(path("/api/v1/auth/login"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "secret": "s3cret", "grant": grant,
            "user": {"id": "u", "userName": "alice", "name": "Alice", "isAdmin": false, "passwordChangeable": true}
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/v1/auth/grants"))
        .and(header("authorization", "Bearer s3cret"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({"items": [grant], "total": 1, "offset": 0, "limit": 50})),
        )
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api/v1/auth/grants/g1"))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api/v1/auth/grants/nope"))
        .respond_with(
            ResponseTemplate::new(404)
                .set_body_json(json!({"title": "Not found", "status": 404, "code": "not_found"})),
        )
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api/v1/auth/logout"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"logoutUrl": null})))
        .mount(&server)
        .await;

    let http = reqwest::Client::new();
    let base = url::Url::parse(&server.uri()).expect("url");
    let anon = ndp_navidrome::V1Client::new(http, &base, None).expect("client");
    let created = anon
        .login(&ndp_navidrome::v1::LoginRequest {
            username: "alice".into(),
            password: "pw".into(),
            client: "Segue".into(),
            client_version: Some("0.1.0".into()),
            name: Some("host".into()),
            scopes: None,
        })
        .await
        .expect("login");
    assert_eq!(created.secret, "s3cret");
    assert!(!format!("{created:?}").contains("s3cret"));

    let authed = anon.with_grant_secret(Some(created.secret));
    let grants = authed.grants(0, 50).await.expect("grants");
    assert_eq!(grants.total, 1);
    assert!(grants.items[0].current);
    authed.revoke_grant("g1").await.expect("revoke");
    assert!(matches!(
        authed.revoke_grant("nope").await,
        Err(Error::NotFound(_))
    ));
    assert!(authed.logout().await.expect("logout").logout_url.is_none());
    assert!(matches!(anon.grants(0, 1).await, Err(Error::Auth(_))));
}

fn fast_backoff() -> Backoff {
    Backoff {
        max_attempts: 3,
        initial_delay: Duration::from_millis(5),
        max_delay: Duration::from_millis(20),
    }
}

fn native_client(server: &MockServer) -> NativeClient {
    let base = url::Url::parse(&format!("{}/", server.uri())).expect("url");
    NativeClient::new(reqwest::Client::new(), &base, "alice", "pw")
        .expect("client")
        .with_backoff(fast_backoff())
}

fn login_mock(token: &str) -> Mock {
    Mock::given(method("POST"))
        .and(path("/auth/login"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"token": token, "username": "alice"})),
        )
}

#[tokio::test]
async fn native_refreshes_the_jwt_from_response_headers() {
    let server = MockServer::start().await;
    login_mock("jwt-1").expect(1).mount(&server).await;
    Mock::given(path("/api/song"))
        .and(header("x-nd-authorization", "Bearer jwt-1"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("X-ND-Authorization", "jwt-2")
                .insert_header("X-Total-Count", "42")
                .set_body_json(
                    json!([{"id": "a", "title": "A", "updatedAt": "2026-01-01T00:00:00Z"}]),
                ),
        )
        .up_to_n_times(1)
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(path("/api/song"))
        .and(header("x-nd-authorization", "Bearer jwt-2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .expect(1)
        .mount(&server)
        .await;

    let client = native_client(&server);
    let first = client.songs(&SongQuery::new(10)).await.expect("first page");
    assert_eq!(first.total, Some(42));
    assert_eq!(first.items[0].id, "a");
    assert_eq!(client.current_token().await.as_deref(), Some("jwt-2"));
    let second = client
        .songs(&SongQuery::new(10))
        .await
        .expect("second page");
    assert!(second.items.is_empty());
}

#[tokio::test]
async fn native_logs_in_again_after_a_401() {
    let server = MockServer::start().await;
    login_mock("fresh").expect(2).mount(&server).await;
    Mock::given(path("/api/playlist"))
        .and(header("x-nd-authorization", "Bearer fresh"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .up_to_n_times(1)
        .with_priority(2)
        .mount(&server)
        .await;
    // The first request is rejected, as if the JWT had expired.
    Mock::given(path("/api/playlist"))
        .respond_with(ResponseTemplate::new(401))
        .up_to_n_times(1)
        .with_priority(1)
        .mount(&server)
        .await;
    let client = native_client(&server);
    assert!(client.playlists().await.expect("playlists").is_empty());
}

#[tokio::test]
async fn native_maps_missing_and_changed_endpoints_to_unavailable() {
    let server = MockServer::start().await;
    login_mock("jwt").mount(&server).await;
    Mock::given(path("/api/song"))
        .respond_with(ResponseTemplate::new(404).set_body_string("404 page not found"))
        .mount(&server)
        .await;
    // 200, but not a list of playlists any more.
    Mock::given(path("/api/playlist"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": "moved"})))
        .mount(&server)
        .await;
    let client = native_client(&server);
    let songs = client.songs(&SongQuery::new(5)).await;
    assert!(
        matches!(songs, Err(NativeError::Unavailable(_))),
        "{songs:?}"
    );
    let playlists = client.playlists().await;
    assert!(
        matches!(playlists, Err(NativeError::Unavailable(_))),
        "{playlists:?}"
    );
    let as_error: Error = NativeError::Unavailable("x".into()).into();
    assert!(matches!(as_error, Error::Unavailable(_)));
}

#[tokio::test]
async fn native_reports_bad_credentials_as_auth() {
    let server = MockServer::start().await;
    Mock::given(path("/auth/login"))
        .respond_with(
            ResponseTemplate::new(401)
                .set_body_json(json!({"error": "Invalid username or password"})),
        )
        .mount(&server)
        .await;
    let client = native_client(&server);
    assert!(matches!(
        client.playlists().await,
        Err(NativeError::Auth(_))
    ));
}

#[tokio::test]
async fn native_retries_server_errors_with_backoff() {
    let server = MockServer::start().await;
    login_mock("jwt").mount(&server).await;
    Mock::given(path("/api/playlist/p1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": "p1", "name": "Smart", "rules": {"all": [{"is": {"genre": "Jazz"}}]}
        })))
        .with_priority(2)
        .mount(&server)
        .await;
    Mock::given(path("/api/playlist/p1"))
        .respond_with(ResponseTemplate::new(503))
        .up_to_n_times(2)
        .with_priority(1)
        .expect(2)
        .mount(&server)
        .await;
    let client = native_client(&server);
    let playlist = client
        .playlist("p1")
        .await
        .expect("recovers after two 503s");
    assert_eq!(playlist.name, "Smart");
    assert_eq!(
        playlist.rules.expect("rules")["all"][0]["is"]["genre"],
        "Jazz"
    );

    // Persistent failure gives up after max_attempts.
    Mock::given(path("/api/playlist/down"))
        .respond_with(ResponseTemplate::new(500))
        .expect(3)
        .mount(&server)
        .await;
    assert!(matches!(
        client.playlist("down").await,
        Err(NativeError::Server { status: 500, .. })
    ));
}

#[tokio::test]
async fn native_playlist_crud_sends_rules() {
    let server = MockServer::start().await;
    login_mock("jwt").mount(&server).await;
    Mock::given(method("POST"))
        .and(path("/api/playlist"))
        .and(wiremock::matchers::body_partial_json(json!({
            "name": "Unplayed 70s jazz", "public": false,
            "rules": {"all": [{"is": {"genre": "Jazz"}}], "sort": "random"}
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id": "new1"})))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api/playlist/new1"))
        .and(wiremock::matchers::body_json(json!({"name": "Renamed"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id": "new1"})))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api/playlist/new1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id": "new1"})))
        .expect(1)
        .mount(&server)
        .await;
    let client = native_client(&server);
    let id = client
        .create_playlist(&NewPlaylist {
            name: "Unplayed 70s jazz".into(),
            rules: Some(json!({"all": [{"is": {"genre": "Jazz"}}], "sort": "random"})),
            ..Default::default()
        })
        .await
        .expect("create");
    assert_eq!(id, "new1");
    client
        .update_playlist(
            &id,
            &PlaylistUpdate {
                name: Some("Renamed".into()),
                ..Default::default()
            },
        )
        .await
        .expect("update");
    client.delete_playlist(&id).await.expect("delete");
}

/// A fake native API with songs that have increasing update times.
struct FakeNative {
    songs: Vec<NativeSong>,
}

impl NativeApi for FakeNative {
    async fn songs(&self, q: &SongQuery) -> NativeResult<Page<NativeSong>> {
        // Newest first, as the sync helper asks for.
        let mut all = self.songs.clone();
        all.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        let items = all
            .into_iter()
            .skip(q.offset as usize)
            .take(q.limit as usize)
            .collect();
        Ok(Page {
            items,
            total: Some(self.songs.len() as u64),
        })
    }
    async fn playlists(&self) -> NativeResult<Vec<ndp_navidrome::native::NativePlaylist>> {
        Ok(Vec::new())
    }
    async fn playlist(&self, _: &str) -> NativeResult<ndp_navidrome::native::NativePlaylist> {
        Err(NativeError::Unavailable("fake".into()))
    }
    async fn create_playlist(&self, _: &NewPlaylist) -> NativeResult<String> {
        Err(NativeError::Unavailable("fake".into()))
    }
    async fn update_playlist(&self, _: &str, _: &PlaylistUpdate) -> NativeResult<()> {
        Err(NativeError::Unavailable("fake".into()))
    }
    async fn delete_playlist(&self, _: &str) -> NativeResult<()> {
        Err(NativeError::Unavailable("fake".into()))
    }
}

#[tokio::test]
async fn incremental_sync_returns_only_newer_songs_oldest_first() {
    let song = |id: &str, at: &str| NativeSong {
        id: id.into(),
        updated_at: at.into(),
        ..Default::default()
    };
    let api = FakeNative {
        songs: vec![
            song("old", "2026-01-01T00:00:00Z"),
            song("edge", "2026-02-01T00:00:00.5Z"),
            song("new1", "2026-02-01T00:00:01Z"),
            song("new2", "2026-03-01T00:00:00.123456789Z"),
            song("new3", "2026-03-01T00:00:00.223456789Z"),
        ],
    };
    // Timestamps with different fraction lengths compare by time, not text.
    let got = songs_updated_since(&api, "2026-02-01T00:00:00.5Z", 2, false)
        .await
        .expect("sync");
    let ids: Vec<_> = got.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, ["new1", "new2", "new3"]);
    let none = songs_updated_since(&api, "2030-01-01T00:00:00Z", 2, false)
        .await
        .expect("none");
    assert!(none.is_empty());
    let bad = songs_updated_since(&api, "yesterday", 2, false).await;
    assert!(matches!(bad, Err(NativeError::Unavailable(_))));
}

#[test]
fn backoff_doubles_up_to_the_cap() {
    let b = Backoff {
        max_attempts: 5,
        initial_delay: Duration::from_millis(100),
        max_delay: Duration::from_millis(350),
    };
    assert_eq!(b.delay(1), Duration::from_millis(100));
    assert_eq!(b.delay(2), Duration::from_millis(200));
    assert_eq!(b.delay(3), Duration::from_millis(350));
    assert_eq!(b.delay(30), Duration::from_millis(350));
}

#[test]
fn credentials_do_not_leak_secrets_in_debug() {
    let text = format!(
        "{:?} {:?} {:?}",
        Credentials::password("alice", "hunter2"),
        Credentials::api_key("KEYKEY"),
        Credentials::v1_grant("SECRETSECRET"),
    );
    for secret in ["hunter2", "KEYKEY", "SECRETSECRET"] {
        assert!(!text.contains(secret), "{text}");
    }
}
