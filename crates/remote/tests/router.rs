//! Handler tests without sockets: the router driven by `oneshot`.

mod common;

use std::net::SocketAddr;

use axum::body::{Body, to_bytes};
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode, header};
use common::Fixture;
use serde_json::{Value, json};
use tower::ServiceExt;

const FP: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

struct Api {
    router: axum::Router,
    pairing: ndp_remote::PairingHandle,
}

impl Api {
    fn new(fx: &Fixture) -> Self {
        let (router, pairing) = ndp_remote::testing::router(fx.core.clone(), "Test Desktop", FP);
        Self { router, pairing }
    }

    async fn call(&self, req: Request<Body>) -> (StatusCode, axum::http::HeaderMap, Value) {
        let res = self.router.clone().oneshot(req).await.unwrap();
        let (parts, body) = res.into_parts();
        let bytes = to_bytes(body, 1 << 20).await.unwrap();
        let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        (parts.status, parts.headers, json)
    }

    async fn get(
        &self,
        token: Option<&str>,
        path: &str,
    ) -> (StatusCode, axum::http::HeaderMap, Value) {
        let mut req = Request::get(format!("/remote/v1{path}"));
        if let Some(t) = token {
            req = req.header(header::AUTHORIZATION, format!("Bearer {t}"));
        }
        self.call(req.body(Body::empty()).unwrap()).await
    }

    async fn pair(&self, ip: &str, body: Value) -> (StatusCode, axum::http::HeaderMap, Value) {
        let mut req = Request::post("/remote/v1/pair")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        let addr: SocketAddr = format!("{ip}:50000").parse().unwrap();
        req.extensions_mut().insert(ConnectInfo(addr));
        self.call(req).await
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn public_and_protected_routes() {
    let fx = Fixture::new();
    let api = Api::new(&fx);
    let (status, _, caps) = api.get(None, "/capabilities").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(caps["desktop"]["id"], "test-desktop-id");
    assert_eq!(
        caps["scopes"],
        json!(["control", "library:read", "playlists:write"])
    );
    let (status, headers, spec) = api.get(None, "/openapi.json").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers[header::CONTENT_TYPE], "application/json");
    assert!(spec["paths"]["/remote/v1/pair"].is_object());

    let (status, headers, problem) = api.get(None, "/state").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(headers[header::CONTENT_TYPE], "application/problem+json");
    assert_eq!(problem["title"], "Unauthorized");
    for bad in ["", "Basic abc", "Bearer ", "Bearer nope"] {
        let req = Request::get("/remote/v1/state")
            .header(header::AUTHORIZATION, bad)
            .body(Body::empty())
            .unwrap();
        assert_eq!(api.call(req).await.0, StatusCode::UNAUTHORIZED, "{bad:?}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn pairing_by_code_and_the_rate_limit_per_address() {
    let fx = Fixture::new();
    let api = Api::new(&fx);
    let code = api.pairing.new_code();
    assert!(code.qr_payload.contains(FP));

    let (status, _, body) = api
        .pair(
            "10.0.0.5",
            json!({"deviceName": "  Pixel  ", "code": code.code}),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let token = body["token"].as_str().unwrap();
    assert_eq!(
        fx.core.snapshot().remote.devices[0].name,
        "Pixel",
        "names are trimmed"
    );
    assert_eq!(api.get(Some(token), "/state").await.0, StatusCode::OK);

    // Device names are validated.
    for name in ["", "   ", &"x".repeat(65), "tab\there"] {
        let code = api.pairing.new_code();
        let (status, ..) = api
            .pair("10.0.0.6", json!({"deviceName": name, "code": code.code}))
            .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{name:?}");
    }

    // Ten requests per minute per address, counted separately per address.
    for _ in 0..10 {
        api.pair("10.0.0.9", json!({"deviceName": "x", "code": "111111"}))
            .await;
    }
    let (status, headers, problem) = api
        .pair("10.0.0.9", json!({"deviceName": "x", "code": "111111"}))
        .await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert!(headers.contains_key(header::RETRY_AFTER));
    assert_eq!(problem["type"], "urn:segue:problem:rateLimited");
    let (status, ..) = api
        .pair("10.0.0.10", json!({"deviceName": "x", "code": "111111"}))
        .await;
    assert_eq!(
        status,
        StatusCode::UNAUTHORIZED,
        "another address is not limited"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn bad_media_types_and_bodies_get_problem_json() {
    let fx = Fixture::new();
    let api = Api::new(&fx);
    let token = fx.add_device("Pixel", &["control"]).await;
    let req = Request::post("/remote/v1/player/seek")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "text/plain")
        .body(Body::from("{}"))
        .unwrap();
    let (status, headers, problem) = api.call(req).await;
    assert_eq!(status, StatusCode::UNSUPPORTED_MEDIA_TYPE);
    assert_eq!(headers[header::CONTENT_TYPE], "application/problem+json");
    assert_eq!(problem["status"], 415);
    let req = Request::post("/remote/v1/player/seek")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(json!({"positionMs": -5}).to_string()))
        .unwrap();
    let (status, _, problem) = api.call(req).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(problem["type"], "urn:segue:problem:invalid");
}

#[tokio::test(flavor = "multi_thread")]
async fn artwork_validates_ids_and_sizes() {
    let fx = Fixture::new();
    let api = Api::new(&fx);
    let token = fx.add_device("Pixel", &["library:read"]).await;
    for path in [
        "/artwork/..%2F..%2Fetc?size=64",
        "/artwork/a..b",
        "/artwork/al-1?size=7",
        "/artwork/al-1?size=99999",
    ] {
        let (status, ..) = api.get(Some(&token), path).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{path}");
    }
}
