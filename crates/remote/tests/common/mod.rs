//! Shared fixtures: a real core with a seeded library, a running server,
//! pinned TLS clients.
#![allow(dead_code)]

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;

use ndp_audio::{NullOutputConfig, OutputSelection};
use ndp_core::{Core, CoreConfig, CoreHandle, MemorySecretStore, NewDevice, RemoteCommand, Reply};
use ndp_library::{AlbumRecord, ArtistRecord, LibraryRecord, PlaylistRecord, SongRecord};
use ndp_remote::{RemoteConfig, RemoteServer};
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerifier};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{DigitallySignedStruct, SignatureScheme};
use serde_json::Value;

/// A core with a few library rows, in temp directories.
pub struct Fixture {
    pub core: CoreHandle,
    pub dir: tempfile::TempDir,
}

impl Fixture {
    pub fn new() -> Self {
        let dir = tempfile::tempdir().expect("tempdir");
        let core = Core::start(CoreConfig {
            config_dir: dir.path().join("core-config"),
            data_dir: dir.path().join("data"),
            cache_dir: dir.path().join("cache"),
            device_name: "test".into(),
            secrets: Arc::new(MemorySecretStore::new()),
            audio_output: OutputSelection::Null(NullOutputConfig {
                sample_rate: 8_000,
                channels: 1,
                realtime: false,
                capture: None,
            }),
        })
        .expect("core starts");
        seed(&core);
        // The fixture seeds rows directly; tell core the catalog is loaded so
        // the library routes serve it.
        core.set_loaded_at(Some("2026-01-01T00:00:00Z".into()));
        Self { core, dir }
    }

    /// A core with the same rows but no finished load, as before the first one.
    pub fn unloaded() -> Self {
        let fixture = Self::new();
        fixture.core.set_loaded_at(None);
        fixture
    }

    pub fn remote_config(&self) -> RemoteConfig {
        RemoteConfig {
            config_dir: self.dir.path().join("remote"),
            port: 0,
            device_name: "Test Desktop".into(),
            bind: IpAddr::V4(Ipv4Addr::LOCALHOST),
        }
    }

    /// Registers a device directly in core and returns its token.
    pub async fn add_device(&self, name: &str, scopes: &[&str]) -> String {
        let token = format!("test-token-{name}");
        let reply = self
            .core
            .send(RemoteCommand::AddDevice(NewDevice {
                name: name.into(),
                token_hash: ndp_remote::testing::token_hash(&token),
                scopes: scopes.iter().map(|s| (*s).to_owned()).collect(),
            }))
            .await
            .expect("add device");
        assert!(matches!(reply, Reply::Device(_)));
        token
    }

    pub fn device_id(&self, token: &str) -> String {
        self.core
            .find_device_by_token_hash(&ndp_remote::testing::token_hash(token))
            .expect("device")
            .id
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        self.core.shutdown();
    }
}

/// Two albums by one artist, three songs, one playlist.
pub fn seed(core: &CoreHandle) {
    let lib = core.library();
    lib.upsert_libraries(&[LibraryRecord {
        id: 1,
        name: "Music".into(),
        path: None,
    }])
    .unwrap();
    lib.upsert_artists(&[ArtistRecord {
        id: "ar1".into(),
        name: "Nina Example".into(),
        ..ArtistRecord::default()
    }])
    .unwrap();
    let album = |id: &str, name: &str, created: &str| AlbumRecord {
        id: id.into(),
        library_id: 1,
        name: name.into(),
        artist: Some("Nina Example".into()),
        artist_id: Some("ar1".into()),
        year: Some(2020),
        song_count: 2,
        duration: 360.0,
        created_at: Some(created.into()),
        ..AlbumRecord::default()
    };
    lib.upsert_albums(&[
        album("al1", "First Light", "2024-01-01T00:00:00Z"),
        album("al2", "Second Wind", "2025-01-01T00:00:00Z"),
    ])
    .unwrap();
    let song = |id: &str, album: &str, n: i64, title: &str| SongRecord {
        id: id.into(),
        library_id: 1,
        title: title.into(),
        album: Some(album.into()),
        album_id: Some(if album == "First Light" { "al1" } else { "al2" }.into()),
        artist: Some("Nina Example".into()),
        artist_id: Some("ar1".into()),
        track_number: Some(n),
        suffix: Some("flac".into()),
        duration: Some(180.0),
        ..SongRecord::default()
    };
    lib.upsert_songs(&[
        song("s1", "First Light", 1, "Dawn Chorus"),
        song("s2", "First Light", 2, "Morning Static"),
        song("s3", "Second Wind", 1, "Headwind"),
    ])
    .unwrap();
    lib.replace_playlists(&[PlaylistRecord {
        id: "p1".into(),
        name: "Road Trip".into(),
        public: true,
        owner: Some("me".into()),
        song_ids: vec!["s1".into(), "s3".into()],
        ..PlaylistRecord::default()
    }])
    .unwrap();
}

/// Accepts only a certificate with the given SHA-256 fingerprint.
#[derive(Debug)]
pub struct Pin {
    pub fingerprint: String,
}

impl ServerCertVerifier for Pin {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        _: &[CertificateDer<'_>],
        _: &ServerName<'_>,
        _: &[u8],
        _: UnixTime,
    ) -> Result<rustls::client::danger::ServerCertVerified, rustls::Error> {
        if ndp_remote::fingerprint_hex(end_entity) == self.fingerprint {
            Ok(rustls::client::danger::ServerCertVerified::assertion())
        } else {
            Err(rustls::Error::General("fingerprint mismatch".into()))
        }
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls12_signature(
            message,
            cert,
            dss,
            &provider().signature_verification_algorithms,
        )
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls13_signature(
            message,
            cert,
            dss,
            &provider().signature_verification_algorithms,
        )
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        provider()
            .signature_verification_algorithms
            .supported_schemes()
    }
}

pub fn provider() -> Arc<rustls::crypto::CryptoProvider> {
    Arc::new(rustls::crypto::aws_lc_rs::default_provider())
}

pub fn client_config(fingerprint: &str) -> Arc<rustls::ClientConfig> {
    let mut config = rustls::ClientConfig::builder_with_provider(provider())
        .with_safe_default_protocol_versions()
        .unwrap()
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(Pin {
            fingerprint: fingerprint.to_owned(),
        }))
        .with_no_client_auth();
    config.alpn_protocols = vec![b"http/1.1".to_vec()];
    Arc::new(config)
}

/// Connects once and returns the fingerprint of whatever certificate the
/// server presents, as a phone's first contact would.
pub async fn presented_fingerprint(addr: SocketAddr) -> String {
    #[derive(Debug)]
    struct Capture(std::sync::Mutex<Option<String>>);
    impl ServerCertVerifier for Capture {
        fn verify_server_cert(
            &self,
            end_entity: &CertificateDer<'_>,
            _: &[CertificateDer<'_>],
            _: &ServerName<'_>,
            _: &[u8],
            _: UnixTime,
        ) -> Result<rustls::client::danger::ServerCertVerified, rustls::Error> {
            *self.0.lock().unwrap() = Some(ndp_remote::fingerprint_hex(end_entity));
            Ok(rustls::client::danger::ServerCertVerified::assertion())
        }
        fn verify_tls12_signature(
            &self,
            _: &[u8],
            _: &CertificateDer<'_>,
            _: &DigitallySignedStruct,
        ) -> Result<HandshakeSignatureValid, rustls::Error> {
            Ok(HandshakeSignatureValid::assertion())
        }
        fn verify_tls13_signature(
            &self,
            _: &[u8],
            _: &CertificateDer<'_>,
            _: &DigitallySignedStruct,
        ) -> Result<HandshakeSignatureValid, rustls::Error> {
            Ok(HandshakeSignatureValid::assertion())
        }
        fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
            provider()
                .signature_verification_algorithms
                .supported_schemes()
        }
    }
    let capture = Arc::new(Capture(Default::default()));
    let config = rustls::ClientConfig::builder_with_provider(provider())
        .with_safe_default_protocol_versions()
        .unwrap()
        .dangerous()
        .with_custom_certificate_verifier(capture.clone())
        .with_no_client_auth();
    let connector = tokio_rustls::TlsConnector::from(Arc::new(config));
    let tcp = tokio::net::TcpStream::connect(addr).await.unwrap();
    let _tls = connector
        .connect(ServerName::try_from("segue.local").unwrap(), tcp)
        .await
        .unwrap();
    capture.0.lock().unwrap().clone().expect("a certificate")
}

/// A running server plus an HTTP client that trusts its certificate.
pub struct Running {
    pub server: RemoteServer,
    pub base: String,
    pub addr: SocketAddr,
    pub fingerprint: String,
    pub http: reqwest::Client,
}

impl Running {
    pub fn start(fx: &Fixture) -> Self {
        let server = RemoteServer::start(fx.core.clone(), fx.remote_config()).expect("server");
        let status = server.status();
        let addr = status.listening_addrs[0];
        let http = reqwest::Client::builder()
            .danger_accept_invalid_certs(true)
            .build()
            .unwrap();
        Self {
            base: format!("https://{addr}/remote/v1"),
            addr,
            fingerprint: status.fingerprint_sha256_hex,
            server,
            http,
        }
    }

    pub fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base)
    }

    pub async fn get(&self, token: &str, path: &str) -> reqwest::Response {
        self.http
            .get(self.url(path))
            .bearer_auth(token)
            .send()
            .await
            .unwrap()
    }

    pub async fn post(&self, token: &str, path: &str, body: Value) -> reqwest::Response {
        self.http
            .post(self.url(path))
            .bearer_auth(token)
            .json(&body)
            .send()
            .await
            .unwrap()
    }

    pub async fn pair_code(&self, name: &str, code: &str) -> reqwest::Response {
        self.http
            .post(self.url("/pair"))
            .json(&serde_json::json!({"deviceName": name, "code": code}))
            .send()
            .await
            .unwrap()
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.server.stop();
    }
}

pub type Ws =
    tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

impl Running {
    /// Opens the events WebSocket, pinned to this server's fingerprint.
    pub async fn ws(
        &self,
        token: Option<&str>,
        query_token: bool,
        since: Option<u64>,
    ) -> Result<Ws, tokio_tungstenite::tungstenite::Error> {
        use tokio_tungstenite::tungstenite::client::IntoClientRequest;
        let mut params = Vec::new();
        if let Some(s) = since {
            params.push(format!("since={s}"));
        }
        if let (true, Some(t)) = (query_token, token) {
            params.push(format!("token={t}"));
        }
        let query = if params.is_empty() {
            String::new()
        } else {
            format!("?{}", params.join("&"))
        };
        let mut req = format!("wss://{}/remote/v1/events{query}", self.addr)
            .into_client_request()
            .unwrap();
        if let (false, Some(t)) = (query_token, token) {
            req.headers_mut()
                .insert("authorization", format!("Bearer {t}").parse().unwrap());
        }
        let connector = tokio_tungstenite::Connector::Rustls(client_config(&self.fingerprint));
        let (ws, _) =
            tokio_tungstenite::connect_async_tls_with_config(req, None, false, Some(connector))
                .await?;
        Ok(ws)
    }
}

/// Reads the next text frame as JSON, skipping pings; `None` on timeout or close.
pub async fn next_json(ws: &mut Ws, wait: std::time::Duration) -> Option<Value> {
    use futures_util::StreamExt;
    use tokio_tungstenite::tungstenite::Message;
    let deadline = tokio::time::Instant::now() + wait;
    loop {
        match tokio::time::timeout_at(deadline, ws.next()).await {
            Ok(Some(Ok(Message::Text(t)))) => return serde_json::from_str(t.as_str()).ok(),
            Ok(Some(Ok(Message::Ping(_) | Message::Pong(_)))) => {}
            _ => return None,
        }
    }
}

/// Collects JSON messages until `wait` passes with nothing new.
pub async fn drain_json(ws: &mut Ws, wait: std::time::Duration) -> Vec<Value> {
    let mut out = Vec::new();
    while let Some(v) = next_json(ws, wait).await {
        out.push(v);
    }
    out
}
