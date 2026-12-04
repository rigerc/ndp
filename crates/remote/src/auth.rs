//! Bearer-token authentication and per-route scopes.
//!
//! The scopes a route needs are **read from the generated OpenAPI document**
//! (the `security` of each operation), so the spec and the enforcement cannot
//! disagree. An operation without a `security` entry is denied; an operation
//! with `security(())` is public.

use std::collections::HashMap;
use std::sync::Arc;

use axum::extract::{MatchedPath, Request, State};
use axum::http::{Method, header};
use axum::middleware::Next;
use axum::response::Response;
use base64::Engine;
use ndp_core::{DeviceInfo, RemoteCommand};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::api::AppState;
use crate::error::ApiError;

/// The path of the events WebSocket, the one route that accepts `?token=`.
pub(crate) const EVENTS_PATH: &str = "/remote/v1/events";

/// What a route requires.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Requirement {
    /// No token needed.
    Public,
    /// A valid token holding at least one of these scopes.
    AnyScope(Vec<String>),
    /// Not declared in the spec: always denied.
    Undeclared,
}

/// Required scopes per `(method, path template)`.
#[derive(Debug, Default)]
pub(crate) struct ScopeTable(HashMap<(Method, String), Requirement>);

impl ScopeTable {
    /// Reads the table from a serialized OpenAPI document.
    pub(crate) fn from_spec(spec: &Value) -> Self {
        let mut table = HashMap::new();
        let Some(paths) = spec.get("paths").and_then(Value::as_object) else {
            return Self::default();
        };
        for (path, item) in paths {
            let Some(item) = item.as_object() else {
                continue;
            };
            for (verb, op) in item {
                let Ok(method) = verb.to_ascii_uppercase().parse::<Method>() else {
                    continue;
                };
                table.insert((method, path.clone()), requirement(op.get("security")));
            }
        }
        Self(table)
    }

    pub(crate) fn get(&self, method: &Method, path: &str) -> Requirement {
        self.0
            .get(&(method.clone(), path.to_owned()))
            .cloned()
            .unwrap_or(Requirement::Undeclared)
    }

    /// Every operation, for tests.
    #[cfg(test)]
    pub(crate) fn entries(&self) -> impl Iterator<Item = (&(Method, String), &Requirement)> {
        self.0.iter()
    }
}

fn requirement(security: Option<&Value>) -> Requirement {
    let Some(list) = security.and_then(Value::as_array) else {
        return Requirement::Undeclared;
    };
    let mut scopes = Vec::new();
    for entry in list {
        let Some(map) = entry.as_object() else {
            continue;
        };
        if map.is_empty() {
            return Requirement::Public;
        }
        for names in map.values() {
            for scope in names.as_array().into_iter().flatten() {
                if let Some(s) = scope.as_str()
                    && !scopes.iter().any(|x| x == s)
                {
                    scopes.push(s.to_owned());
                }
            }
        }
    }
    if list.is_empty() {
        Requirement::Public
    } else {
        Requirement::AnyScope(scopes)
    }
}

/// A device that authenticated this request.
#[derive(Debug, Clone)]
pub(crate) struct AuthedDevice {
    pub info: DeviceInfo,
    pub token_hash: String,
}

/// `hex(SHA-256(token))`, what core stores for a device.
pub(crate) fn token_hash(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}

/// Makes a device token: 32 random bytes as base64url without padding.
pub(crate) fn new_token() -> String {
    let mut bytes = [0u8; 32];
    rand::fill(&mut bytes);
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

fn bearer(req: &Request) -> Option<String> {
    let value = req.headers().get(header::AUTHORIZATION)?.to_str().ok()?;
    let (scheme, token) = value.split_once(' ')?;
    scheme
        .eq_ignore_ascii_case("bearer")
        .then(|| token.trim().to_owned())
}

fn query_token(req: &Request) -> Option<String> {
    req.uri().query()?.split('&').find_map(|pair| {
        let (k, v) = pair.split_once('=')?;
        (k == "token").then(|| percent_decode(v))
    })
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let Some(v) = std::str::from_utf8(&bytes[i + 1..i + 3])
                .ok()
                .and_then(|h| u8::from_str_radix(h, 16).ok())
        {
            out.push(v);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// The middleware: applies the spec's requirement for the matched route.
pub(crate) async fn authorize(
    State(state): State<AppState>,
    mut req: Request,
    next: Next,
) -> Result<Response, ApiError> {
    let path = req
        .extensions()
        .get::<MatchedPath>()
        .map(|p| p.as_str().to_owned())
        .unwrap_or_default();
    match state.scopes.get(req.method(), &path) {
        Requirement::Public => Ok(next.run(req).await),
        Requirement::Undeclared => Err(ApiError::forbidden(&["(undeclared route)"])),
        Requirement::AnyScope(scopes) => {
            let token = bearer(&req)
                .or_else(|| (path == EVENTS_PATH).then(|| query_token(&req)).flatten())
                .ok_or_else(|| ApiError::unauthorized("send Authorization: Bearer <token>"))?;
            let hash = token_hash(&token);
            let info = state
                .core
                .find_device_by_token_hash(&hash)
                .ok_or_else(|| ApiError::unauthorized("the token is unknown or was revoked"))?;
            if !scopes.iter().any(|s| info.scopes.iter().any(|g| g == s)) {
                let wanted: Vec<&str> = scopes.iter().map(String::as_str).collect();
                return Err(ApiError::forbidden(&wanted));
            }
            state.core.dispatch(RemoteCommand::TouchDevice {
                id: info.id.clone(),
            });
            req.extensions_mut().insert(AuthedDevice {
                info,
                token_hash: hash,
            });
            Ok(next.run(req).await)
        }
    }
}

/// Shared handle on the scope table.
pub(crate) type SharedScopes = Arc<ScopeTable>;

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> ScopeTable {
        ScopeTable::from_spec(&serde_json::to_value(crate::openapi::generate()).unwrap())
    }

    #[test]
    fn every_operation_declares_its_security() {
        let table = table();
        let mut count = 0;
        for ((method, path), req) in table.entries() {
            count += 1;
            assert_ne!(
                *req,
                Requirement::Undeclared,
                "{method} {path} has no `security`"
            );
            assert!(path.starts_with("/remote/v1/"), "{path}");
        }
        assert!(count >= 30, "{count} operations");
    }

    #[test]
    fn only_the_three_documented_routes_are_public() {
        let table = table();
        let mut public: Vec<String> = table
            .entries()
            .filter(|(_, r)| **r == Requirement::Public)
            .map(|((m, p), _)| format!("{m} {p}"))
            .collect();
        public.sort();
        assert_eq!(
            public,
            [
                "GET /remote/v1/capabilities",
                "GET /remote/v1/openapi.json",
                "POST /remote/v1/pair"
            ]
        );
    }

    #[test]
    fn scopes_come_from_the_spec() {
        let table = table();
        assert_eq!(
            table.get(&Method::POST, "/remote/v1/player/play"),
            Requirement::AnyScope(vec!["control".into()])
        );
        assert_eq!(
            table.get(&Method::GET, "/remote/v1/library/albums"),
            Requirement::AnyScope(vec!["library:read".into()])
        );
        assert_eq!(
            table.get(&Method::GET, "/remote/v1/artwork/{id}"),
            Requirement::AnyScope(vec!["control".into(), "library:read".into()])
        );
        assert_eq!(
            table.get(&Method::GET, "/remote/v1/unknown"),
            Requirement::Undeclared
        );
    }

    #[test]
    fn tokens_are_43_characters_of_base64url_and_hash_to_64_hex() {
        let a = new_token();
        let b = new_token();
        assert_ne!(a, b);
        assert_eq!(a.len(), 43);
        assert!(
            a.bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
        );
        let h = token_hash(&a);
        assert_eq!(h.len(), 64);
        assert_eq!(h, token_hash(&a));
    }

    #[test]
    fn query_tokens_are_percent_decoded() {
        assert_eq!(percent_decode("a%2Bb%zz%"), "a+b%zz%");
        assert_eq!(percent_decode("abc-_"), "abc-_");
    }
}
