//! The OpenAPI document.
//!
//! It is generated from the handlers' `#[utoipa::path]` attributes (see
//! [`crate::api`]) and committed as `crates/remote/openapi.json`; a test fails
//! when the two differ (`UPDATE_OPENAPI=1 cargo test -p ndp-remote --test
//! openapi` rewrites the file). The Dart client is generated from that file.

use std::sync::OnceLock;

use utoipa::openapi::security::{ApiKey, ApiKeyValue, HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::{Modify, OpenApi};

use crate::schema;

struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.get_or_insert_with(Default::default);
        components.add_security_scheme(
            "bearerAuth",
            SecurityScheme::Http(
                HttpBuilder::new()
                    .scheme(HttpAuthScheme::Bearer)
                    .bearer_format("opaque")
                    .description(Some(
                        "The device token from `POST /pair`, sent as `Authorization: Bearer <token>`. \
                         Scopes listed on an operation are alternatives: holding any one of them is enough.",
                    ))
                    .build(),
            ),
        );
        components.add_security_scheme(
            "tokenQuery",
            SecurityScheme::ApiKey(ApiKey::Query(ApiKeyValue::with_description(
                "token",
                "Fallback for WebSocket clients that cannot set headers: the same device token as `?token=<token>`. Only the events route accepts it.",
            ))),
        );
    }
}

/// Document-level metadata and the schemas no operation refers to (the
/// WebSocket messages).
#[derive(OpenApi)]
#[openapi(
    info(
        title = "Segue phone remote API",
        version = "1.0.0",
        description = "Control Segue on a desktop from a phone on the same network.\n\n\
## Transport\n\nHTTPS with a self-signed certificate. The phone pins the SHA-256 fingerprint of \
the certificate (from the pairing QR code or mDNS TXT record `fp`) instead of checking names. All \
paths are under `/remote/v1`. Bodies are JSON with camelCase names; errors are \
`application/problem+json` (`type`, `title`, `status`, `detail`).\n\n\
## Authentication\n\nEvery route except `GET /capabilities`, `GET /openapi.json` and `POST /pair` needs \
`Authorization: Bearer <token>`. A revoked or unknown token gets 401; a token without the needed scope \
gets 403. Scopes: `control`, `library:read`, `playlists:write`.\n\n\
## Pairing\n\nShow the user a six-digit code on the desktop. **QR path:** the QR code holds \
`segue://pair?h=<host>&a=<ip:port,...>&fp=<sha256 hex>&c=<code>&n=<name>` (values percent-encoded). \
Pin `fp`, then `POST /pair {deviceName, code}`. **Typed-code path:** take address and `fp` from mDNS \
(`_segue._tcp.local.`, TXT `v=1`, `fp`, `id`), generate a random `nonce` and send \
`POST /pair {deviceName, nonce, proof}` with \
`proof = hex(HMAC-SHA256(key = code, msg = fp_seen || nonce))`. Codes last two minutes, work once and \
are replaced after five wrong attempts; ten requests per minute per address are allowed.\n\n\
## Events\n\n`GET /events` upgrades to a WebSocket. Every message is a JSON text frame described by \
`WsMessage` (discriminated by `type`): `snapshot`, `playback`, `nowPlaying`, `queue` or `library`. \
Pass `?since=<seq>` to replay missed events; if they are gone the server sends a `snapshot` instead. \
Send the token as a header, or as `?token=` when the client cannot set headers.\n\n\
## Open enums\n\nEvery enumeration is open: a later `v1` release may add values. Clients must ignore \
values they do not know (unknown event `type`, queue patch `op`, `repeat`, problem `type`, scopes, ...). \
Within `v1` only additive changes are made: new routes, new optional fields, new enum values."
    ),
    servers((url = "/", description = "The desktop's own address, https://<host>:<port>.")),
    tags(
        (name = "server", description = "Discovery of what the desktop supports."),
        (name = "pairing", description = "Obtaining a device token."),
        (name = "state", description = "Reading the current state."),
        (name = "player", description = "Transport, volume, shuffle and repeat."),
        (name = "queue", description = "Reading and editing the play queue."),
        (name = "library", description = "Browsing and searching the desktop's local copy."),
        (name = "playlists", description = "Playlists, smart ones with their rules."),
        (name = "songs", description = "Lyrics, loves and ratings."),
        (name = "artwork", description = "Cover images."),
        (name = "outputs", description = "The desktop's audio devices."),
        (name = "events", description = "Live updates over a WebSocket."),
    ),
    components(schemas(
        schema::WsMessage,
        schema::SnapshotMessage,
        schema::PlaybackEvent,
        schema::NowPlayingEvent,
        schema::QueueEvent,
        schema::LibraryMessage,
        schema::QueueChange,
        schema::QueuePatch,
        schema::LibraryEvent,
        schema::Problem,
        crate::api::SearchGroup,
        crate::api::AlbumSortParam,
        crate::api::OrderParam,
    )),
    modifiers(&SecurityAddon)
)]
pub struct ApiDoc;

pub(crate) fn base() -> utoipa::openapi::OpenApi {
    ApiDoc::openapi()
}

/// Replaces the inlined problem schemas by a reference and gives artwork a
/// binary schema. (`utoipa` inlines `IntoResponses` schemas and renders
/// `Vec<u8>` as an integer array.)
fn tidy(spec: &mut serde_json::Value) {
    let Some(paths) = spec
        .get_mut("paths")
        .and_then(serde_json::Value::as_object_mut)
    else {
        return;
    };
    for item in paths.values_mut() {
        let Some(item) = item.as_object_mut() else {
            continue;
        };
        for op in item.values_mut() {
            let Some(responses) = op
                .get_mut("responses")
                .and_then(serde_json::Value::as_object_mut)
            else {
                continue;
            };
            for response in responses.values_mut() {
                let Some(content) = response
                    .get_mut("content")
                    .and_then(serde_json::Value::as_object_mut)
                else {
                    continue;
                };
                for (media, body) in content.iter_mut() {
                    if media == "application/problem+json" {
                        body["schema"] =
                            serde_json::json!({"$ref": "#/components/schemas/Problem"});
                    } else if media.starts_with("image/") {
                        body["schema"] = serde_json::json!({"type": "string", "format": "binary"});
                    }
                }
            }
        }
    }
}

/// The generated document.
pub fn generate() -> utoipa::openapi::OpenApi {
    let spec = crate::api::routes().split_for_parts().1;
    let Ok(mut value) = serde_json::to_value(&spec) else {
        return spec;
    };
    tidy(&mut value);
    serde_json::from_value(value).unwrap_or(spec)
}

/// The generated document as pretty JSON with a trailing newline. Keys of
/// objects are sorted, so the text is stable.
pub fn generate_json() -> String {
    let mut text = generate()
        .to_pretty_json()
        .unwrap_or_else(|e| format!("{{\"error\":\"{e}\"}}"));
    text.push('\n');
    text
}

/// The document served at `/openapi.json`, built once.
pub(crate) fn spec_json() -> &'static str {
    static SPEC: OnceLock<String> = OnceLock::new();
    SPEC.get_or_init(generate_json)
}
