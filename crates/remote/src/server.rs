//! The server: sockets, TLS, runtime and lifecycle.

use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use axum::Router;
use axum::extract::ConnectInfo;
use hyper::body::Incoming;
use hyper_util::rt::{TokioExecutor, TokioIo, TokioTimer};
use hyper_util::server::conn::auto::Builder;
use ndp_core::CoreHandle;
use tokio::net::TcpListener;
use tokio::sync::{Semaphore, watch};
use tokio_rustls::TlsAcceptor;
use tower::ServiceExt as _;

use crate::api::{self, AppState};
use crate::auth::ScopeTable;
use crate::discovery::{Advert, Advertisement};
use crate::error::{RemoteError, Result};
use crate::net;
use crate::pairing::{PairingHandle, PairingState, QrContext};
use crate::schema::DesktopInfo;
use crate::tls;

const MAX_CONNECTIONS: usize = 128;
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(10);
const HEADER_TIMEOUT: Duration = Duration::from_secs(15);
/// File in the config directory holding the stable desktop id.
pub const ID_FILE: &str = "remote-id";

/// How to start the server.
#[derive(Debug, Clone)]
pub struct RemoteConfig {
    /// Where the certificate, key and desktop id live.
    pub config_dir: PathBuf,
    /// The TCP port. `0` picks a free one (see [`RemoteStatus::port`]).
    pub port: u16,
    /// The name advertised over mDNS and shown on the phone.
    pub device_name: String,
    /// The address to listen on; `0.0.0.0` for every IPv4 interface.
    pub bind: IpAddr,
}

/// What the app shows about the running server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteStatus {
    /// The addresses a phone can use (interface addresses when bound to every
    /// interface).
    pub listening_addrs: Vec<SocketAddr>,
    /// The port actually in use.
    pub port: u16,
    /// Lower-case hex SHA-256 of the certificate.
    pub fingerprint_sha256_hex: String,
    /// The advertised name.
    pub advertised_name: String,
    /// The machine's host name.
    pub host: String,
    /// The stable desktop id (also in the mDNS TXT record).
    pub desktop_id: String,
    /// Whether the mDNS advertisement is running. The server works without
    /// it: the phone can still pair by QR code.
    pub mdns_active: bool,
}

/// The phone-remote server.
///
/// # Threads
///
/// The server owns a small multi-thread Tokio runtime (two workers), separate
/// from core's, because core's runtime is private. [`RemoteServer::start`] and
/// [`RemoteServer::stop`] are plain functions: call them from any thread,
/// async or not. mDNS runs on its own daemon thread.
pub struct RemoteServer {
    runtime: Mutex<Option<tokio::runtime::Runtime>>,
    shutdown: watch::Sender<bool>,
    advert: Mutex<Option<Advertisement>>,
    pairing: PairingHandle,
    status: RemoteStatus,
    bind: IpAddr,
}

impl RemoteServer {
    /// Makes or loads the certificate, opens the port, starts serving and
    /// advertises over mDNS.
    ///
    /// # Errors
    ///
    /// When the config directory is unusable, the certificate cannot be made
    /// or the port cannot be bound. A failing mDNS daemon is not an error.
    pub fn start(core: CoreHandle, config: RemoteConfig) -> Result<Self> {
        let host = net::hostname();
        let mut names = vec![
            host.clone(),
            "segue.local".to_owned(),
            "localhost".to_owned(),
        ];
        names.push(format!("{}.local", net::dns_label(&host)));
        let ips = net::all_ips(config.bind);
        let identity = tls::load_or_create(&config.config_dir, &names, &ips)?;
        let tls_config = tls::server_config(&identity)?;
        let desktop_id = desktop_id(&config.config_dir)?;

        let addr = SocketAddr::new(config.bind, config.port);
        let std_listener = std::net::TcpListener::bind(addr)
            .map_err(|source| RemoteError::Bind { addr, source })?;
        std_listener.set_nonblocking(true)?;
        let port = std_listener.local_addr()?.port();

        let desktop = DesktopInfo {
            name: config.device_name.clone(),
            id: desktop_id.clone(),
        };
        let pairing = Arc::new(PairingState::new(QrContext {
            host: host.clone(),
            name: config.device_name.clone(),
            fingerprint: identity.fingerprint.clone(),
            bind: config.bind,
            port,
        }));
        let scopes = Arc::new(ScopeTable::from_spec(
            &serde_json::to_value(crate::openapi::generate()).unwrap_or_default(),
        ));
        let state = AppState {
            core,
            pairing: pairing.clone(),
            desktop,
            scopes,
        };
        let router = api::router(state);

        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("segue-remote")
            .enable_all()
            .build()?;
        let (shutdown, shutdown_rx) = watch::channel(false);
        runtime.spawn(serve(std_listener, tls_config, router, shutdown_rx));

        let advert = match Advertisement::start(&Advert {
            name: &config.device_name,
            host_label: &net::dns_label(&host),
            port,
            bind: config.bind,
            fingerprint: &identity.fingerprint,
            id: &desktop_id,
        }) {
            Ok(a) => Some(a),
            Err(error) => {
                tracing::warn!(%error, "mDNS advertisement failed; pairing by QR code still works");
                None
            }
        };
        let status = RemoteStatus {
            listening_addrs: net::reachable_addrs(config.bind, port),
            port,
            fingerprint_sha256_hex: identity.fingerprint,
            advertised_name: config.device_name,
            host,
            desktop_id,
            mdns_active: advert.is_some(),
        };
        tracing::info!(port, fingerprint = %status.fingerprint_sha256_hex, "phone remote listening");
        Ok(Self {
            runtime: Mutex::new(Some(runtime)),
            shutdown,
            advert: Mutex::new(advert),
            pairing: PairingHandle::new(pairing),
            status,
            bind: config.bind,
        })
    }

    /// Handle for making and rendering pairing codes.
    pub fn pairing(&self) -> PairingHandle {
        self.pairing.clone()
    }

    /// The current status. Interface addresses are looked up again, so the
    /// list follows network changes.
    pub fn status(&self) -> RemoteStatus {
        RemoteStatus {
            listening_addrs: net::reachable_addrs(self.bind, self.status.port),
            ..self.status.clone()
        }
    }

    /// Stops listening, closes every connection and withdraws the mDNS
    /// advertisement. Idempotent. When called outside a Tokio context it also
    /// waits (up to two seconds) for the port to be released.
    pub fn stop(&self) {
        let _ = self.shutdown.send(true);
        if let Some(advert) = self
            .advert
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
        {
            advert.stop();
        }
        let runtime = self
            .runtime
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some(rt) = runtime {
            if tokio::runtime::Handle::try_current().is_ok() {
                rt.shutdown_background();
            } else {
                rt.shutdown_timeout(Duration::from_secs(2));
            }
        }
    }
}

impl Drop for RemoteServer {
    fn drop(&mut self) {
        self.stop();
    }
}

fn desktop_id(dir: &Path) -> Result<String> {
    let path = dir.join(ID_FILE);
    if let Ok(text) = std::fs::read_to_string(&path) {
        let id = text.trim();
        if !id.is_empty() {
            return Ok(id.to_owned());
        }
    }
    std::fs::create_dir_all(dir)?;
    let id = format!("{:016x}", rand::random::<u64>());
    std::fs::write(&path, &id)?;
    Ok(id)
}

async fn serve(
    std_listener: std::net::TcpListener,
    tls_config: Arc<rustls::ServerConfig>,
    router: Router,
    mut shutdown: watch::Receiver<bool>,
) {
    let listener = match TcpListener::from_std(std_listener) {
        Ok(l) => l,
        Err(error) => {
            tracing::error!(%error, "remote listener failed");
            return;
        }
    };
    let acceptor = TlsAcceptor::from(tls_config);
    let permits = Arc::new(Semaphore::new(MAX_CONNECTIONS));
    loop {
        let (stream, peer) = tokio::select! {
            accepted = listener.accept() => match accepted {
                Ok(pair) => pair,
                Err(error) => {
                    tracing::warn!(%error, "accept failed");
                    tokio::time::sleep(Duration::from_millis(100)).await;
                    continue;
                }
            },
            _ = shutdown.changed() => break,
        };
        let Ok(permit) = permits.clone().try_acquire_owned() else {
            tracing::debug!(%peer, "too many connections; dropping");
            continue;
        };
        let acceptor = acceptor.clone();
        let router = router.clone();
        let mut done = shutdown.clone();
        tokio::spawn(async move {
            let _permit = permit;
            let _ = stream.set_nodelay(true);
            let tls = match tokio::time::timeout(HANDSHAKE_TIMEOUT, acceptor.accept(stream)).await {
                Ok(Ok(tls)) => tls,
                Ok(Err(error)) => {
                    tracing::debug!(%peer, %error, "tls handshake failed");
                    return;
                }
                Err(_) => return,
            };
            let service = router.map_request(move |mut req: axum::http::Request<Incoming>| {
                req.extensions_mut().insert(ConnectInfo(peer));
                req
            });
            let hyper_service = hyper::service::service_fn(move |req| service.clone().oneshot(req));
            let mut builder = Builder::new(TokioExecutor::new());
            builder
                .http1()
                .timer(TokioTimer::new())
                .header_read_timeout(HEADER_TIMEOUT);
            let conn = builder.serve_connection_with_upgrades(TokioIo::new(tls), hyper_service);
            tokio::select! {
                result = conn => {
                    if let Err(error) = result {
                        tracing::debug!(%peer, %error, "connection ended with an error");
                    }
                }
                _ = done.changed() => {}
            }
        });
    }
}
