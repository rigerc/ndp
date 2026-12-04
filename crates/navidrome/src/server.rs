//! One handle for all three APIs of a server.

use std::time::Duration;

use url::Url;

use crate::capabilities::{Capabilities, Probe};
use crate::credentials::Credentials;
use crate::error::{Error, Result};
use crate::native::NativeClient;
use crate::subsonic::{Features, SubsonicClient};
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

/// A Navidrome server and the clients for its three APIs.
#[derive(Debug)]
pub struct Server {
    url: Url,
    info: ClientInfo,
    http: reqwest::Client,
    probe: Probe,
    capabilities: Capabilities,
    subsonic: SubsonicClient,
    rest: opensubsonic::Client,
    v1: V1Client,
    native: Option<NativeClient>,
}

impl Server {
    /// Finds out what is at `url` before anyone logs in.
    ///
    /// Calls `GET /api/v1/server`, which is public. A 404 means an older
    /// server, so it falls back to Subsonic `ping` (which may answer with an
    /// authentication error; that still proves a Subsonic server is there).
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
        let subsonic = SubsonicClient::new(
            http.clone(),
            base.clone(),
            Some(credentials.clone()),
            info.name.clone(),
        );
        // The API-key decision needs the extension list, which is read with
        // the capabilities after the struct exists. Build with the password
        // (or a lone key) first and swap in the key afterwards.
        let rest = rest_client(&base, &credentials, false, &http, &info)?;
        let v1 = V1Client::new(http.clone(), &base, grant)?;
        let native = match credentials.user_password() {
            Some((user, password)) if probe.is_navidrome() => {
                Some(NativeClient::new(http.clone(), &base, user, password)?)
            }
            _ => None,
        };
        let mut server = Self {
            url: base,
            info,
            http,
            probe,
            capabilities: Capabilities::default(),
            subsonic,
            rest,
            v1,
            native,
        };
        server.refresh_capabilities().await?;
        if credentials.api_key_value().is_some() && server.subsonic.features().api_key {
            let (url, http, info) = (server.url.clone(), server.http.clone(), server.info.clone());
            server.rest = rest_client(&url, &credentials, true, &http, &info)?;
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
    /// are built: `apiKey` vs token, GET vs POST.
    pub async fn refresh_capabilities(&mut self) -> Result<()> {
        let extensions = match self.subsonic.open_subsonic_extensions().await {
            Ok(list) => list,
            // Plain Subsonic servers have no extensions.
            Err(Error::Unavailable(_)) => Vec::new(),
            Err(Error::Protocol(msg)) => {
                tracing::debug!(%msg, "no OpenSubsonic extensions");
                Vec::new()
            }
            Err(other) => return Err(other),
        };
        self.subsonic
            .set_features(Features::from_extensions(&extensions));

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

    /// The client for `/rest`.
    pub fn subsonic(&self) -> &SubsonicClient {
        &self.subsonic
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
            let subsonic = SubsonicClient::new(http.clone(), base.clone(), None, info.name.clone());
            let ping = subsonic.ping_anonymous().await.map_err(|err| match err {
                Error::Unavailable(_) | Error::Protocol(_) => {
                    Error::Protocol(format!("{base} is not a Navidrome or Subsonic server"))
                }
                other => other,
            })?;
            Ok(Probe {
                url: base.to_string(),
                api_v1: false,
                v1_server: None,
                subsonic: Some(ping),
            })
        }
        Err(other) => Err(other),
    }
}

#[cfg(test)]
mod tests {
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;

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
