//! Errors: the crate's own error type and the `application/problem+json`
//! documents the HTTP API returns.

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use ndp_core::{CoreError, ErrorKind};

use crate::schema::{Problem, ProblemIssue};

/// Everything that can go wrong starting or running the server.
#[derive(Debug, thiserror::Error)]
pub enum RemoteError {
    /// A file in the config directory could not be read or written.
    #[error("remote config i/o: {0}")]
    Io(#[from] std::io::Error),
    /// The certificate could not be made or loaded.
    #[error("certificate: {0}")]
    Certificate(String),
    /// The TLS configuration was rejected.
    #[error("tls: {0}")]
    Tls(#[from] rustls::Error),
    /// The listening socket could not be opened.
    #[error("cannot listen on {addr}: {source}")]
    Bind {
        /// The address that failed.
        addr: std::net::SocketAddr,
        /// Why.
        source: std::io::Error,
    },
    /// The server is already stopped.
    #[error("the remote server is stopped")]
    Stopped,
}

/// `Result` with [`RemoteError`].
pub type Result<T, E = RemoteError> = std::result::Result<T, E>;

/// The prefix of every problem `type` URI.
pub const PROBLEM_PREFIX: &str = "urn:segue:problem:";

/// An error response: a [`Problem`] plus the headers that go with it.
#[derive(Debug, Clone)]
pub struct ApiError {
    status: StatusCode,
    kind: String,
    title: &'static str,
    detail: Option<String>,
    retry_after: Option<u64>,
    challenge: bool,
    issues: Option<Vec<ProblemIssue>>,
}

impl ApiError {
    fn new(status: StatusCode, kind: &str, title: &'static str, detail: impl Into<String>) -> Self {
        Self {
            status,
            kind: kind.to_owned(),
            title,
            detail: Some(detail.into()),
            retry_after: None,
            challenge: false,
            issues: None,
        }
    }

    /// 400: the request could not be parsed.
    pub fn bad_request(detail: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, "badRequest", "Bad request", detail)
    }

    /// 422: the request parsed but its values are wrong.
    pub fn invalid(detail: impl Into<String>) -> Self {
        Self::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid",
            "Invalid request",
            detail,
        )
    }

    /// 422 with the list of problems found in submitted smart playlist rules.
    pub fn invalid_rules(issues: Vec<ProblemIssue>) -> Self {
        let detail = issues
            .iter()
            .map(|i| format!("{}: {}", i.path, i.message))
            .collect::<Vec<_>>()
            .join("; ");
        let mut e = Self::invalid(detail);
        e.issues = Some(issues);
        e
    }

    /// 422: the rules cannot be evaluated against the desktop's library copy.
    pub fn preview_unavailable(detail: impl Into<String>) -> Self {
        Self::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "previewUnavailable",
            "Preview unavailable",
            detail,
        )
    }

    /// 501: the desktop's server does not allow saving playlists this way.
    pub fn native_api_unavailable(detail: impl Into<String>) -> Self {
        Self::new(
            StatusCode::NOT_IMPLEMENTED,
            "nativeApiUnavailable",
            "The server does not allow saving",
            detail,
        )
    }

    /// 409: the desktop has not finished loading its library yet.
    pub fn library_not_loaded() -> Self {
        Self::new(
            StatusCode::CONFLICT,
            "libraryNotLoaded",
            "Library not loaded",
            "the desktop has not finished loading its library; retry once the load completes",
        )
    }

    /// 404.
    pub fn not_found(detail: impl Into<String>) -> Self {
        Self::new(StatusCode::NOT_FOUND, "notFound", "Not found", detail)
    }

    /// 401 with a `WWW-Authenticate: Bearer` challenge.
    pub fn unauthorized(detail: impl Into<String>) -> Self {
        let mut e = Self::new(
            StatusCode::UNAUTHORIZED,
            "unauthorized",
            "Unauthorized",
            detail,
        );
        e.challenge = true;
        e
    }

    /// 401 for a failed pairing attempt. No challenge: no token is expected.
    pub fn pairing_failed() -> Self {
        Self::new(
            StatusCode::UNAUTHORIZED,
            "pairingFailed",
            "Pairing failed",
            "the pairing code or proof is wrong or has expired",
        )
    }

    /// 403: the token lacks the scope.
    pub fn forbidden(scopes: &[&str]) -> Self {
        Self::new(
            StatusCode::FORBIDDEN,
            "forbidden",
            "Forbidden",
            format!("the token needs the scope {}", scopes.join(" or ")),
        )
    }

    /// 429 with `Retry-After`.
    pub fn rate_limited(retry_after_secs: u64) -> Self {
        let mut e = Self::new(
            StatusCode::TOO_MANY_REQUESTS,
            "rateLimited",
            "Too many requests",
            format!("try again in {retry_after_secs} seconds"),
        );
        e.retry_after = Some(retry_after_secs);
        e
    }

    /// 500.
    pub fn internal(detail: impl Into<String>) -> Self {
        Self::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "internal",
            "Internal error",
            detail,
        )
    }

    /// The HTTP status.
    pub fn status(&self) -> StatusCode {
        self.status
    }
}

fn kind_name(kind: ErrorKind) -> &'static str {
    match kind {
        ErrorKind::NotConnected => "notConnected",
        ErrorKind::NotFound => "notFound",
        ErrorKind::Invalid => "invalid",
        ErrorKind::Unavailable => "unavailable",
        ErrorKind::Auth => "serverAuth",
        ErrorKind::Network => "network",
        ErrorKind::Internal => "internal",
    }
}

fn kind_title(kind: ErrorKind) -> &'static str {
    match kind {
        ErrorKind::NotConnected => "Desktop not connected to its server",
        ErrorKind::NotFound => "Not found",
        ErrorKind::Invalid => "Invalid request",
        ErrorKind::Unavailable => "Not available",
        ErrorKind::Auth => "Server rejected the desktop's credentials",
        ErrorKind::Network => "Server unreachable",
        ErrorKind::Internal => "Internal error",
    }
}

impl From<CoreError> for ApiError {
    /// Maps [`CoreError::kind`] through `http_status()`, with one exception:
    /// `Auth` means the *Navidrome server* rejected the desktop, not that the
    /// phone's token is bad, so it becomes 502 instead of 401 (a 401 would
    /// make the phone forget its pairing).
    fn from(err: CoreError) -> Self {
        let kind = err.kind();
        let status = match kind {
            ErrorKind::Auth => StatusCode::BAD_GATEWAY,
            other => StatusCode::from_u16(other.http_status())
                .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
        };
        Self {
            status,
            kind: kind_name(kind).to_owned(),
            title: kind_title(kind),
            detail: Some(err.to_string()),
            retry_after: None,
            challenge: false,
            issues: None,
        }
    }
}

impl From<ndp_library::Error> for ApiError {
    fn from(err: ndp_library::Error) -> Self {
        CoreError::from(err).into()
    }
}

impl From<JsonRejection> for ApiError {
    fn from(r: JsonRejection) -> Self {
        let status = r.status();
        let mut e = if status == StatusCode::UNPROCESSABLE_ENTITY {
            Self::invalid(r.body_text())
        } else {
            let mut e = Self::bad_request(r.body_text());
            e.status = status;
            e
        };
        if status == StatusCode::UNSUPPORTED_MEDIA_TYPE {
            e.title = "Unsupported media type";
            e.kind = "unsupportedMediaType".into();
        }
        e
    }
}

impl From<QueryRejection> for ApiError {
    fn from(r: QueryRejection) -> Self {
        Self::invalid(r.body_text())
    }
}

impl From<PathRejection> for ApiError {
    fn from(r: PathRejection) -> Self {
        Self::invalid(r.body_text())
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let problem = Problem {
            r#type: format!("{PROBLEM_PREFIX}{}", self.kind),
            title: self.title.to_owned(),
            status: self.status.as_u16(),
            detail: self.detail,
            retry_after_seconds: self.retry_after,
            issues: self.issues,
        };
        let mut response = (self.status, Json(problem)).into_response();
        let headers = response.headers_mut();
        headers.insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/problem+json"),
        );
        if self.challenge {
            headers.insert(
                header::WWW_AUTHENTICATE,
                HeaderValue::from_static("Bearer realm=\"segue-remote\""),
            );
        }
        if let Some(secs) = self.retry_after
            && let Ok(v) = HeaderValue::from_str(&secs.to_string())
        {
            headers.insert(header::RETRY_AFTER, v);
        }
        response
    }
}

/// A JSON body that rejects with `problem+json`.
#[derive(axum::extract::FromRequest)]
#[from_request(via(axum::Json), rejection(ApiError))]
pub struct ApiJson<T>(pub T);

/// A query string that rejects with `problem+json`.
#[derive(axum::extract::FromRequestParts)]
#[from_request(via(axum::extract::Query), rejection(ApiError))]
pub struct ApiQuery<T>(pub T);

/// A path parameter set that rejects with `problem+json`.
#[derive(axum::extract::FromRequestParts)]
#[from_request(via(axum::extract::Path), rejection(ApiError))]
pub struct ApiPath<T>(pub T);
