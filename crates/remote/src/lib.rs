//! The phone-remote server of Segue.
//!
//! `ndp-remote` runs a small HTTPS server inside the desktop app. A paired
//! phone controls playback, browses the library and follows live state
//! through it. Like the desktop UI, the server is a thin client of one
//! [`ndp_core::CoreHandle`]: every handler sends the same commands the desktop
//! buttons send. The crate has no GPUI and no platform dependencies.
//!
//! # Using it from the app
//!
//! ```no_run
//! # fn demo(core: ndp_core::CoreHandle) -> Result<(), ndp_remote::RemoteError> {
//! use ndp_remote::{RemoteConfig, RemoteServer};
//!
//! let server = RemoteServer::start(core, RemoteConfig {
//!     config_dir: "/home/me/.config/segue".into(),
//!     port: 47_290,
//!     device_name: "Studio desktop".into(),
//!     bind: "0.0.0.0".parse().unwrap(),
//! })?;
//! let code = server.pairing().new_code();     // show code.display and the QR
//! let svg = server.pairing().qr_svg(&code);
//! let status = server.status();               // addresses, fingerprint, name
//! server.stop();
//! # let _ = (svg, status); Ok(()) }
//! ```
//!
//! Start it when `RemoteState::enabled` becomes true and stop it when it
//! turns false. The server owns a small Tokio runtime, so it works from any
//! thread (see [`RemoteServer`]).
//!
//! # What is on the wire
//!
//! * **Transport:** HTTPS (TLS 1.2/1.3, HTTP/1.1 and HTTP/2) with a
//!   self-signed certificate kept in the config directory (`remote-cert.pem`,
//!   `remote-key.pem`, mode 0600 on Unix). Phones pin its SHA-256
//!   fingerprint.
//! * **API:** under `/remote/v1`, described by the OpenAPI document committed
//!   as `crates/remote/openapi.json` (also served at
//!   `/remote/v1/openapi.json`). It is generated from the handlers and a test
//!   fails when the committed file is stale.
//! * **Auth:** `Authorization: Bearer <token>`. A token is 32 random bytes in
//!   base64url (43 characters, no padding). Core stores only
//!   `hex(SHA-256(token text))` together with the scopes.
//! * **Pairing and QR payload:** see [`pairing`].
//! * **Events:** see [`events`].
//! * **Discovery:** `_segue._tcp.local.` with TXT `v=1`, `fp`, `id`; see
//!   [`discovery`].
//! * **Errors:** `application/problem+json`; core errors map through
//!   `CoreError::kind().http_status()`, except that a Navidrome `Auth` failure
//!   is 502 (it is the desktop's login that failed, not the phone's token).
//!
//! # Open enums
//!
//! All enumerations are open. Clients must ignore values they do not know;
//! see [`schema`].

mod api;
mod auth;
pub mod discovery;
mod error;
pub mod events;
mod net;
pub mod openapi;
pub mod pairing;
pub mod schema;
mod server;
mod tls;

pub use api::SCOPES;
pub use error::{ApiError, RemoteError, Result};
pub use pairing::{PairingCode, PairingHandle, QrMatrix, pairing_proof, qr_matrix, qr_svg};
pub use server::{ID_FILE, RemoteConfig, RemoteServer, RemoteStatus};
pub use tls::{CERT_FILE, KEY_FILE, fingerprint_hex};

/// Hooks for tests of this crate and of the app. Not part of the stable API.
#[doc(hidden)]
pub mod testing {
    use std::net::{IpAddr, Ipv4Addr};
    use std::sync::Arc;

    use ndp_core::CoreHandle;

    use crate::api::{self, AppState};
    use crate::auth::ScopeTable;
    use crate::pairing::{PairingHandle, PairingState, QrContext};
    use crate::schema::DesktopInfo;

    /// The router without sockets or TLS, for `tower::ServiceExt::oneshot`.
    /// Add `axum::extract::ConnectInfo<SocketAddr>` to a request's extensions
    /// to choose the client address that rate limiting sees.
    pub fn router(
        core: CoreHandle,
        name: &str,
        fingerprint: &str,
    ) -> (axum::Router, PairingHandle) {
        let pairing = Arc::new(PairingState::new(QrContext {
            host: "test-host".into(),
            name: name.into(),
            fingerprint: fingerprint.into(),
            bind: IpAddr::V4(Ipv4Addr::LOCALHOST),
            port: 4711,
        }));
        let scopes = Arc::new(ScopeTable::from_spec(
            &serde_json::to_value(crate::openapi::generate()).unwrap_or_default(),
        ));
        let state = AppState {
            core,
            pairing: pairing.clone(),
            desktop: DesktopInfo {
                name: name.into(),
                id: "test-desktop-id".into(),
            },
            scopes,
        };
        (api::router(state), PairingHandle::new(pairing))
    }

    /// `hex(SHA-256(token))`: the hash core stores for a device token.
    pub fn token_hash(token: &str) -> String {
        crate::auth::token_hash(token)
    }
}
