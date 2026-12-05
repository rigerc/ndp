//! One handle for all three APIs of a server.

use std::time::Duration;

use opensubsonic::data::ServerInfo;
use url::Url;

use crate::capabilities::{Capabilities, Probe};
use crate::credentials::Credentials;
use crate::error::{Error, Result};
use crate::native::NativeClient;
use crate::stream::{StreamOptions, StreamReader};
use crate::util::parse_base_url;
use crate::v1::V1Client;

/// Who is talking: the name sent as `c` to Subsonic and as `client` to API v1.
#[derive(Debug, Clone)]
pub struct ClientInfo {
    /// App name.
    pub name: String,
    /// App version.
    pub version: String,
}

impl Default for ClientInfo {
    fn default() -> Self {
        Self {
            name: "Segue".into(),
            version: env!("CARGO_PKG_VERSION").into(),
        }
    }
}

fn build_http(info: &ClientInfo) -> Result<reqwest::Client> {
    reqwest::Client::builder()
        .user_agent(format!("{}/{}", info.name, info.version))
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(60))
        .build()
        .map_err(Error::from)
}

/// The client for song streams. A total timeout would include reading the
/// body and cut off long downloads, so it only limits connecting and the gap
/// between reads.
fn build_stream_http(info: &ClientInfo) -> Result<reqwest::Client> {
    reqwest::Client::builder()
        .user_agent(format!("{}/{}", info.name, info.version))
        .connect_timeout(Duration::from_secs(10))
        .read_timeout(Duration::from_secs(30))
        .build()
        .map_err(Error::from)
}

/// A Navidrome server and the clients for its three APIs.
#[derive(Debug)]
pub struct Server {
    url: Url,
    info: ClientInfo,
    http: reqwest::Client,
    /// Song streams: no total timeout. See [`build_stream_http`].
    stream_http: reqwest::Client,
    probe: Probe,
    capabilities: Capabilities,
    rest: opensubsonic::Client,
    v1: V1Client,
    native: Option<NativeClient>,
}

impl Server {
    /// Finds out what is at `url` before anyone logs in.
    ///
    /// Calls `GET /api/v1/server`, which is public. A 404 means an older
    /// server, so it falls back to Subsonic `ping` without credentials (which
    /// answers with an authentication error; that still proves a Subsonic
    /// server is there).
    pub async fn probe(url: &str) -> Result<Probe> {
        Self::probe_as(url, &ClientInfo::default()).await
    }

    /// Like [`Self::probe`] with a custom client name.
    pub async fn probe_as(url: &str, info: &ClientInfo) -> Result<Probe> {
        let base = parse_base_url(url)?;
        let http = build_http(info)?;
        probe_with(&http, &base, info).await
    }

    /// Probes the server, logs in with `credentials` and reads its capabilities.
    ///
    /// API v1 capabilities need a grant, so they are read only for
    /// [`Credentials::V1Grant`] (or after [`Self::use_grant`]).
    /// With other credentials `Capabilities::v1_known` is false.
    pub async fn connect(url: &str, credentials: Credentials) -> Result<Self> {
        Self::connect_as(url, credentials, ClientInfo::default()).await
    }

    /// Like [`Self::connect`] with a custom client name.
    pub async fn connect_as(url: &str, credentials: Credentials, info: ClientInfo) -> Result<Self> {
        let base = parse_base_url(url)?;
        let http = build_http(&info)?;
        let probe = probe_with(&http, &base, &info).await?;
        let grant = credentials.v1_secret().map(str::to_owned);
        // The API-key decision needs the extension list, which is read with
        // the capabilities after the struct exists. Build with the password
        // (or a lone key) first and swap in the key afterwards.
        let rest = rest_client(&base, &credentials, false, &http, &info)?;
        let v1 = V1Client::new(http.clone(), &base, grant)?;
        let stream_http = build_stream_http(&info)?;
        let mut server = Self {
            url: base,
            info,
            http,
            stream_http,
            probe,
            capabilities: Capabilities::default(),
            rest,
            v1,
            native: None,
        };
        server.refresh_capabilities().await?;
        if credentials.api_key_value().is_some() && server.capabilities.api_key_auth {
            let (url, http, info) = (server.url.clone(), server.http.clone(), server.info.clone());
            server.rest = rest_client(&url, &credentials, true, &http, &info)?;
        }
        // Built after the probe was completed with credentials, so an older
        // server without `/api/v1` is still recognised as Navidrome.
        if let Some((user, password)) = credentials.user_password()
            && server.probe.is_navidrome()
        {
            let http = server.http.clone();
            let base = server.url.clone();
            server.native = Some(NativeClient::new(http, &base, user, password)?);
        }
        Ok(server)
    }

    /// Uses an API v1 grant (from [`V1Client::login`]) to read the v1
    /// capabilities, then refreshes them.
    pub async fn use_grant(&mut self, secret: String) -> Result<()> {
        self.v1 = self.v1.with_grant_secret(Some(secret));
        self.refresh_capabilities().await
    }

    /// Reads `/api/v1/capabilities` (when a grant is held and the server has
    /// API v1) and `getOpenSubsonicExtensions` again, and updates how requests
    /// are built: `apiKey` vs token.
    pub async fn refresh_capabilities(&mut self) -> Result<()> {
        // The fallback probe only learns that *something* Subsonic answers;
        // now that credentials are available, read the server's real name and
        // version. API v1 already carries them.
        if self.probe.subsonic.is_none() && !self.probe.api_v1 {
            match self.rest.server_info().await {
                Ok(info) => self.probe.subsonic = Some(info),
                Err(error) => tracing::debug!(%error, "could not read the server info"),
            }
        }

        let extensions = match self.rest.get_open_subsonic_extensions().await {
            Ok(list) => list,
            Err(error) => match Error::from(error) {
                // Plain Subsonic servers have no extensions: the endpoint is
                // missing (HTTP 404) or the answer is not OpenSubsonic JSON.
                Error::Unavailable(_) => Vec::new(),
                Error::Protocol(msg) => {
                    tracing::debug!(%msg, "no OpenSubsonic extensions");
                    Vec::new()
                }
                other => return Err(other),
            },
        };

        let v1_caps = if self.probe.api_v1 && self.v1.has_grant() {
            match self.v1.capabilities().await {
                Ok(caps) => Some(caps),
                Err(Error::Unavailable(_)) => None,
                Err(other) => return Err(other),
            }
        } else {
            None
        };
        self.capabilities = Capabilities::merge(&self.probe, v1_caps.as_ref(), &extensions);
        Ok(())
    }

    /// The server root URL.
    pub fn url(&self) -> &Url {
        &self.url
    }

    /// What the probe found.
    pub fn probe_result(&self) -> &Probe {
        &self.probe
    }

    /// The merged capabilities. Check these, never version strings.
    pub fn capabilities(&self) -> &Capabilities {
        &self.capabilities
    }

    /// The `opensubsonic` client for `/rest`.
    ///
    /// Built with the password token, or with the account's API key when the
    /// server lists `apiKeyAuthentication`. An account that only holds an API
    /// v1 grant cannot authenticate `/rest`; calls on this client fail until
    /// it has a password or key.
    pub fn rest(&self) -> &opensubsonic::Client {
        &self.rest
    }

    /// The client for `/api/v1`. Its calls fail with [`Error::Unavailable`]
    /// when the server has no API v1.
    pub fn v1(&self) -> &V1Client {
        &self.v1
    }

    /// The client for `/api`, when the credentials include a password and the
    /// server is Navidrome. Calls on it report [`NativeError::Unavailable`]
    /// when the endpoints are gone.
    ///
    /// [`NativeError::Unavailable`]: crate::native::NativeError::Unavailable
    pub fn native(&self) -> Option<&NativeClient> {
        self.native.as_ref()
    }

    /// The shared HTTP client, for fetching other URLs from the same server.
    pub fn http(&self) -> &reqwest::Client {
        &self.http
    }

    /// The client identity in use.
    pub fn client_info(&self) -> &ClientInfo {
        &self.info
    }

    /// Opens a song as a blocking, seekable reader.
    ///
    /// Must be called inside a tokio runtime. Reading and seeking block, so do
    /// them on a blocking thread (`spawn_blocking`) or in the audio thread,
    /// never on an async worker.
    pub async fn open_stream(&self, id: &str, options: &StreamOptions) -> Result<StreamReader> {
        crate::stream::open_stream(&self.rest, &self.stream_http, id, options).await
    }
}

/// Builds the `/rest` client from the same URL, HTTP client and client name.
///
/// `use_api_key` is set once the server lists `apiKeyAuthentication`; until
/// then a password account uses its token, and a lone API key is always used
/// as a key.
fn rest_client(
    base: &Url,
    credentials: &Credentials,
    use_api_key: bool,
    http: &reqwest::Client,
    info: &ClientInfo,
) -> Result<opensubsonic::Client> {
    use opensubsonic::Auth;

    let auth = if use_api_key {
        credentials.api_key_value().map(Auth::api_key)
    } else {
        None
    }
    .or_else(|| {
        credentials
            .user_password()
            .map(|(user, password)| Auth::token(user, password))
    })
    .or_else(|| credentials.api_key_value().map(Auth::api_key))
    // An API v1 grant carries no `/rest` credential; the client still has to
    // exist, and its calls report the server's authentication error.
    .unwrap_or_else(|| Auth::api_key(""));

    let base = base.as_str().trim_end_matches('/');
    opensubsonic::Client::new(base, auth)
        .map(|client| {
            client
                .with_client_name(&info.name)
                .with_http_client(http.clone())
        })
        .map_err(|error| Error::Protocol(format!("opensubsonic client: {error}")))
}

async fn probe_with(http: &reqwest::Client, base: &Url, info: &ClientInfo) -> Result<Probe> {
    let v1 = V1Client::new(http.clone(), base, None)?;
    match v1.server_info().await {
        Ok(server) => Ok(Probe {
            url: base.to_string(),
            api_v1: true,
            v1_server: Some(server),
            subsonic: None,
        }),
        Err(Error::Unavailable(reason)) => {
            tracing::debug!(%reason, "no API v1, falling back to Subsonic ping");
            let info = subsonic_probe(http, base, info).await?;
            Ok(Probe {
                url: base.to_string(),
                api_v1: false,
                v1_server: None,
                subsonic: info,
            })
        }
        Err(other) => Err(other),
    }
}

/// Pings `/rest` without credentials. A valid Subsonic error envelope is proof
/// of a server; an HTTP or parse failure is not.
///
/// The info is `None` when only an authentication error came back: the server
/// exists, but its name and version are only readable with credentials.
async fn subsonic_probe(
    http: &reqwest::Client,
    base: &Url,
    info: &ClientInfo,
) -> Result<Option<ServerInfo>> {
    use opensubsonic::{Auth, SubsonicErrorCode};

    // A placeholder user makes every server read the request as an attempt to
    // log in, so it answers "wrong credentials" instead of "missing parameter".
    let client = opensubsonic::Client::new(
        base.as_str().trim_end_matches('/'),
        Auth::plain("anonymous", ""),
    )
    .map(|client| {
        client
            .with_client_name(&info.name)
            .with_http_client(http.clone())
    })
    .map_err(|error| Error::Protocol(format!("opensubsonic client: {error}")))?;

    match client.server_info().await {
        Err(opensubsonic::Error::Api(error))
            if matches!(
                error.error_code(),
                Some(
                    SubsonicErrorCode::WrongCredentials
                        | SubsonicErrorCode::TokenAuthNotSupported
                        | SubsonicErrorCode::AuthMechanismNotSupported
                        | SubsonicErrorCode::ConflictingAuthentication
                        | SubsonicErrorCode::InvalidApiKey
                        | SubsonicErrorCode::NotAuthorized
                        // Some servers strip an empty password before auth and
                        // report the missing parameter instead.
                        | SubsonicErrorCode::MissingParameter
                )
            ) =>
        {
            // A Subsonic server, but its name and version stay unknown until
            // `refresh_capabilities` asks again with credentials.
            Ok(None)
        }
        Ok(info) => Ok(Some(info)),
        Err(error) => Err(Error::Protocol(format!(
            "{base} is not a Navidrome or Subsonic server: {error}"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use wiremock::matchers::{method, path, query_param, query_param_is_missing};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;

    fn envelope(status: &str, extra: serde_json::Value) -> serde_json::Value {
        let mut inner = serde_json::json!({
            "status": status,
            "version": "1.16.1",
            "type": "navidrome",
            "serverVersion": "0.99.0",
            "openSubsonic": true
        });
        if let (Some(inner), Some(extra)) = (inner.as_object_mut(), extra.as_object()) {
            inner.extend(extra.clone());
        }
        serde_json::json!({ "subsonic-response": inner })
    }

    #[tokio::test]
    async fn probe_falls_back_to_an_anonymous_subsonic_ping() {
        let server = MockServer::start().await;
        Mock::given(path("/api/v1/server"))
            .respond_with(ResponseTemplate::new(404).set_body_string("404 page not found"))
            .mount(&server)
            .await;
        Mock::given(path("/rest/ping"))
            .respond_with(ResponseTemplate::new(200).set_body_json(envelope(
                "failed",
                serde_json::json!({"error": {"code": 40, "message": "Wrong username or password"}}),
            )))
            .mount(&server)
            .await;

        let probe = Server::probe(&server.uri()).await.expect("probe");
        assert!(!probe.api_v1);
        // The error envelope proves a Subsonic server, but carries no metadata.
        assert!(probe.subsonic.is_none());
    }

    #[tokio::test]
    async fn probe_rejects_a_server_that_speaks_neither() {
        let server = MockServer::start().await;
        Mock::given(path("/api/v1/server"))
            .respond_with(ResponseTemplate::new(404).set_body_string("404 page not found"))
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
    async fn connect_uses_the_api_key_when_the_server_lists_it() {
        let server = MockServer::start().await;
        Mock::given(path("/api/v1/server"))
            .respond_with(ResponseTemplate::new(404).set_body_string("404 page not found"))
            .mount(&server)
            .await;
        Mock::given(path("/rest/ping"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(envelope("ok", serde_json::json!({}))),
            )
            .mount(&server)
            .await;
        Mock::given(path("/rest/getOpenSubsonicExtensions"))
            .respond_with(ResponseTemplate::new(200).set_body_json(envelope(
                "ok",
                serde_json::json!({
                    "openSubsonicExtensions": [{"name": "apiKeyAuthentication", "versions": [1]}]
                }),
            )))
            .mount(&server)
            .await;
        Mock::given(path("/rest/getMusicFolders"))
            .and(query_param("apiKey", "KEY123"))
            .and(query_param_is_missing("t"))
            .and(query_param_is_missing("u"))
            .respond_with(ResponseTemplate::new(200).set_body_json(envelope(
                "ok",
                serde_json::json!({"musicFolders": {"musicFolder": [{"id": 1, "name": "Main"}]}}),
            )))
            .expect(1)
            .mount(&server)
            .await;

        let credentials = Credentials::PasswordWithApiKey {
            username: "alice".into(),
            password: "pw".into(),
            api_key: "KEY123".into(),
        };
        let connected = Server::connect(&server.uri(), credentials)
            .await
            .expect("connect");
        assert!(connected.capabilities().api_key_auth);
        let folders = connected.rest().get_music_folders().await.expect("folders");
        assert_eq!(folders[0].id, 1);
        assert_eq!(folders[0].name.as_deref(), Some("Main"));
    }

    #[tokio::test]
    async fn rest_client_keeps_one_slash_before_rest() {
        // `parse_base_url` always leaves a trailing slash; the crate appends
        // `/rest/...` itself, so the builder has to trim it.
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/rest/ping"))
            .respond_with(ResponseTemplate::new(200).set_body_raw(
                r#"{"subsonic-response":{"status":"ok","version":"1.16.1"}}"#,
                "application/json",
            ))
            .expect(1)
            .mount(&server)
            .await;

        let base = parse_base_url(&server.uri()).expect("base");
        let info = ClientInfo::default();
        let http = build_http(&info).expect("http");
        let client = rest_client(
            &base,
            &Credentials::password("user", "pass"),
            false,
            &http,
            &info,
        )
        .expect("rest client");

        client.ping().await.expect("ping reaches /rest/ping");
    }
}
