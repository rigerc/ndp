//! The API v1 client (`/api/v1`).
//!
//! Types are written from `docs/api-1.json`. Every operation there is marked
//! `alpha`, so a 404 or 405 maps to [`Error::Unavailable`] and callers fall
//! back to the older APIs. Every enum keeps the values it does not know, and
//! objects keep unknown keys where the spec says new ones will appear.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::error::{Error, Result};
use crate::util::open_enum;

open_enum! {
    /// Machine-readable error codes of a [`Problem`].
    pub enum ProblemCode {
        /// A field failed validation.
        Validation => "validation",
        /// No or bad credentials.
        Unauthorized => "unauthorized",
        /// Not allowed.
        Forbidden => "forbidden",
        /// The grant lacks the scope.
        InsufficientScope => "insufficient_scope",
        /// The object does not exist.
        NotFound => "not_found",
        /// The method is not allowed on this path.
        MethodNotAllowed => "method_not_allowed",
        /// First-admin setup already happened.
        SetupComplete => "setup_complete",
        /// The password is managed by an external provider.
        PasswordManagedExternally => "password_managed_externally",
        /// The request body was too large.
        PayloadTooLarge => "payload_too_large",
        /// Too many requests.
        RateLimited => "rate_limited",
        /// The server is temporarily unavailable.
        Unavailable => "unavailable",
        /// An internal server error.
        Internal => "internal",
    }
}

open_enum! {
    /// A permission scope of a grant.
    pub enum Scope {
        /// Everything the user may do, now and in future releases.
        All => "all",
        /// Read access.
        Read => "read",
        /// Change the password.
        Password => "password",
        /// List and revoke grants.
        Grants => "grants",
    }
}

/// RFC 9457 problem details, returned for every 4xx and 5xx response.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Problem {
    /// URI identifying the problem type.
    #[serde(rename = "type")]
    pub kind: Option<String>,
    /// Short summary.
    pub title: String,
    /// HTTP status of the response.
    pub status: u16,
    /// Detail safe to show to the user.
    pub detail: Option<String>,
    /// The code to switch on.
    pub code: Option<ProblemCode>,
    /// Quote this when reporting a problem.
    pub reference_id: Option<String>,
    /// Per-field failures for `validation`.
    pub errors: Vec<FieldError>,
}

/// One field-level validation failure.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct FieldError {
    /// The offending field.
    pub field: String,
    /// Why it was rejected.
    pub message: String,
}

/// Login methods a server accepts. Unknown methods are kept in `other`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct LoginMethods {
    /// Username and password login, when offered.
    pub password: Option<Value>,
    /// Methods this client does not know.
    #[serde(flatten)]
    pub other: BTreeMap<String, Value>,
}

impl LoginMethods {
    /// Whether password login is offered.
    pub fn has_password(&self) -> bool {
        self.password.is_some()
    }
}

/// Public server description from `GET /server`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ServerInfo {
    /// Product name.
    pub name: String,
    /// Version of the running build. Display it; never branch on it.
    pub server_version: String,
    /// Version of the OpenAPI document the server implements.
    pub spec_version: String,
    /// True until the first admin exists.
    pub setup_required: bool,
    /// Accepted login methods.
    pub login_methods: LoginMethods,
}

/// A capability module, such as `grants`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct ModuleCapability {
    /// Module version.
    pub version: u32,
}

/// The modules a server implements, from `GET /capabilities`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct Capabilities {
    /// The mandatory core module.
    pub core: Option<ModuleCapability>,
    /// Password login, setup and change.
    pub password: Option<ModuleCapability>,
    /// Listing and revoking grants.
    pub grants: Option<ModuleCapability>,
    /// Modules this client does not know, with their raw value.
    #[serde(flatten)]
    pub other: BTreeMap<String, Value>,
}

impl Capabilities {
    /// Every module with its version, known or not.
    pub fn modules(&self) -> BTreeMap<String, u32> {
        let mut map = BTreeMap::new();
        for (name, module) in [
            ("core", &self.core),
            ("password", &self.password),
            ("grants", &self.grants),
        ] {
            if let Some(m) = module {
                map.insert(name.to_owned(), m.version);
            }
        }
        for (name, value) in &self.other {
            let version = value.get("version").and_then(Value::as_u64).unwrap_or(0);
            map.insert(name.clone(), u32::try_from(version).unwrap_or(u32::MAX));
        }
        map
    }
}

/// The user a grant belongs to.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AuthUser {
    /// User id.
    pub id: String,
    /// Login name.
    pub user_name: String,
    /// Display name.
    pub name: String,
    /// Whether the user is an administrator.
    pub is_admin: bool,
    /// Whether the password can be changed through the API.
    pub password_changeable: bool,
}

/// A long-lived grant held by one client of one user.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Grant {
    /// Grant id.
    pub id: String,
    /// Label shown to the user.
    pub name: String,
    /// Name of the client app.
    pub client: String,
    /// Version of the client app.
    pub client_version: Option<String>,
    /// Scopes the grant carries.
    pub scopes: Vec<Scope>,
    /// How the grant was created, such as `password`. Free-form.
    pub provider: String,
    /// When it was created, RFC 3339.
    pub created_at: String,
    /// When it was last used, RFC 3339.
    pub last_used_at: Option<String>,
    /// Client IP of the last use.
    pub last_used_ip: Option<String>,
    /// True for the grant that made this request.
    pub current: bool,
}

/// A page of grants.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct GrantList {
    /// Grants on this page, most recently used first.
    pub items: Vec<Grant>,
    /// Total number of grants.
    pub total: u32,
    /// Index of the first item.
    pub offset: u32,
    /// Page size.
    pub limit: u32,
}

/// Returned by every login method. The secret is shown only once.
#[derive(Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct GrantCreated {
    /// The grant secret. Store it in the keychain.
    pub secret: String,
    /// The new grant.
    pub grant: Grant,
    /// The user it belongs to.
    pub user: AuthUser,
}

impl std::fmt::Debug for GrantCreated {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GrantCreated")
            .field("grant", &self.grant)
            .field("user", &self.user)
            .finish_non_exhaustive()
    }
}

/// The body of `POST /auth/login` and `POST /auth/setup`.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginRequest {
    /// Login name.
    pub username: String,
    /// Password.
    pub password: String,
    /// Name of this client app.
    pub client: String,
    /// Version of this client app.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_version: Option<String>,
    /// Label for the grant, such as the host name. Defaults to `client`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Scopes to request. Omit for `all`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scopes: Option<Vec<String>>,
}

impl std::fmt::Debug for LoginRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LoginRequest")
            .field("username", &self.username)
            .field("client", &self.client)
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

/// Result of `POST /auth/logout`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LogoutResponse {
    /// Where to send a browser to finish logging out of an external provider.
    pub logout_url: Option<String>,
}

/// The client for `/api/v1`.
#[derive(Clone)]
pub struct V1Client {
    http: reqwest::Client,
    base: Url,
    grant_secret: Option<String>,
}

impl std::fmt::Debug for V1Client {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("V1Client")
            .field("base", &self.base.as_str())
            .field("has_grant", &self.grant_secret.is_some())
            .finish()
    }
}

impl V1Client {
    /// Creates a client. `base` is the server root, not the `/api/v1` URL.
    pub fn new(http: reqwest::Client, base: &Url, grant_secret: Option<String>) -> Result<Self> {
        Ok(Self {
            http,
            base: base.join("api/v1/")?,
            grant_secret,
        })
    }

    /// The same client with a different grant secret.
    pub fn with_grant_secret(&self, secret: Option<String>) -> Self {
        Self {
            grant_secret: secret,
            ..self.clone()
        }
    }

    /// Whether the client holds a grant secret.
    pub fn has_grant(&self) -> bool {
        self.grant_secret.is_some()
    }

    fn url(&self, path: &str) -> Result<Url> {
        Ok(self.base.join(path)?)
    }

    fn authorized(&self, request: reqwest::RequestBuilder) -> Result<reqwest::RequestBuilder> {
        match &self.grant_secret {
            Some(secret) => Ok(request.bearer_auth(secret)),
            None => Err(Error::Auth("no API v1 grant".into())),
        }
    }

    /// `GET /server`: public information, used to probe a server before login.
    /// A 404 means the server predates API v1 and gives [`Error::Unavailable`].
    pub async fn server_info(&self) -> Result<ServerInfo> {
        let request = self.http.get(self.url("server")?);
        self.json(request).await
    }

    /// `GET /capabilities`. Needs a grant.
    pub async fn capabilities(&self) -> Result<Capabilities> {
        let request = self.authorized(self.http.get(self.url("capabilities")?))?;
        self.json(request).await
    }

    /// `POST /auth/login`: exchanges a password for a grant. This is also how
    /// a grant is created: the API has no separate create call.
    pub async fn login(&self, request: &LoginRequest) -> Result<GrantCreated> {
        let request = self.http.post(self.url("auth/login")?).json(request);
        self.json(request).await
    }

    /// `POST /auth/setup`: creates the first admin when
    /// [`ServerInfo::setup_required`] is true.
    pub async fn setup_first_admin(&self, request: &LoginRequest) -> Result<GrantCreated> {
        let request = self.http.post(self.url("auth/setup")?).json(request);
        self.json(request).await
    }

    /// `GET /auth/grants`: one page of the user's grants. Needs the `grants` scope.
    pub async fn grants(&self, offset: u32, limit: u32) -> Result<GrantList> {
        let request = self
            .authorized(self.http.get(self.url("auth/grants")?))?
            .query(&[("offset", offset), ("limit", limit)]);
        self.json(request).await
    }

    /// `DELETE /auth/grants/{id}`: revokes a grant. Needs the `grants` scope.
    pub async fn revoke_grant(&self, id: &str) -> Result<()> {
        let mut url = self.url("auth/grants/")?;
        url.path_segments_mut()
            .map_err(|()| Error::protocol("server URL cannot be a base"))?
            .pop_if_empty()
            .push(id);
        let request = self.authorized(self.http.delete(url))?;
        let response = request.send().await?;
        Self::check(response).await.map(drop)
    }

    /// `POST /auth/logout`: revokes the grant in use.
    pub async fn logout(&self) -> Result<LogoutResponse> {
        let request = self.authorized(self.http.post(self.url("auth/logout")?))?;
        self.json(request).await
    }

    async fn json<T: serde::de::DeserializeOwned>(
        &self,
        request: reqwest::RequestBuilder,
    ) -> Result<T> {
        let response = Self::check(request.send().await?).await?;
        let bytes = response.bytes().await?;
        serde_json::from_slice(&bytes).map_err(|e| Error::protocol(format!("API v1: {e}")))
    }

    /// Maps non-2xx responses to errors using the problem document when there is one.
    async fn check(response: reqwest::Response) -> Result<reqwest::Response> {
        let status = response.status();
        if status.is_success() {
            return Ok(response);
        }
        let bytes = response.bytes().await.unwrap_or_default();
        let problem: Option<Problem> = serde_json::from_slice(&bytes).ok();
        Err(map_problem(status, problem))
    }
}

/// Turns an error response into an [`Error`].
fn map_problem(status: reqwest::StatusCode, problem: Option<Problem>) -> Error {
    use reqwest::StatusCode;
    let detail = problem
        .as_ref()
        .and_then(|p| p.detail.clone().or_else(|| Some(p.title.clone())))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| status.to_string());
    let code = problem.as_ref().and_then(|p| p.code.clone());
    match (&code, status) {
        (
            Some(
                ProblemCode::Unauthorized | ProblemCode::Forbidden | ProblemCode::InsufficientScope,
            ),
            _,
        ) => Error::Auth(detail),
        // A problem document with `not_found` means the object is missing.
        (Some(ProblemCode::NotFound), _) if problem.is_some() => Error::NotFound(detail),
        (_, StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN) => Error::Auth(detail),
        // No problem document: the route itself does not exist.
        (_, StatusCode::NOT_FOUND | StatusCode::METHOD_NOT_ALLOWED) => {
            Error::Unavailable(format!("API v1: {detail}"))
        }
        _ => Error::Server {
            code: i32::from(status.as_u16()),
            message: detail,
        },
    }
}
