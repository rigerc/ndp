//! The error type shared by every command and read call.

use serde::Serialize;

/// Coarse class of a [`CoreError`], stable enough to map onto HTTP statuses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ErrorKind {
    /// No server account is connected, so the request cannot be served.
    NotConnected,
    /// The song, album, playlist, device or queue index does not exist.
    NotFound,
    /// The request itself is wrong (bad index, volume out of range, bad rules).
    Invalid,
    /// The feature is not offered: the server lacks an endpoint, or the
    /// component (audio, native API) is not running.
    Unavailable,
    /// The server rejected the credentials.
    Auth,
    /// The server could not be reached.
    Network,
    /// A bug or an unexpected local failure (database, disk).
    Internal,
}

impl ErrorKind {
    /// A suggested HTTP status for the remote server's `problem+json` mapping.
    pub fn http_status(self) -> u16 {
        match self {
            Self::NotConnected => 409,
            Self::NotFound => 404,
            Self::Invalid => 422,
            Self::Unavailable => 501,
            Self::Auth => 401,
            Self::Network => 502,
            Self::Internal => 500,
        }
    }
}

/// Everything a command or read call can fail with.
///
/// Cloneable and serializable (`{"kind": "notFound", "message": "..."}`) so it
/// can travel in an [`Event::Error`](crate::Event::Error) and in remote
/// responses.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Serialize)]
#[serde(tag = "kind", content = "message", rename_all = "camelCase")]
pub enum CoreError {
    /// No server account is connected.
    #[error("not connected to a server")]
    NotConnected,
    /// Something does not exist.
    #[error("not found: {0}")]
    NotFound(String),
    /// The request is invalid.
    #[error("invalid request: {0}")]
    Invalid(String),
    /// The feature is not available.
    #[error("unavailable: {0}")]
    Unavailable(String),
    /// The server rejected the credentials.
    #[error("authentication failed: {0}")]
    Auth(String),
    /// The server could not be reached.
    #[error("network error: {0}")]
    Network(String),
    /// An unexpected local failure.
    #[error("internal error: {0}")]
    Internal(String),
}

impl CoreError {
    /// The coarse class of this error.
    pub fn kind(&self) -> ErrorKind {
        match self {
            Self::NotConnected => ErrorKind::NotConnected,
            Self::NotFound(_) => ErrorKind::NotFound,
            Self::Invalid(_) => ErrorKind::Invalid,
            Self::Unavailable(_) => ErrorKind::Unavailable,
            Self::Auth(_) => ErrorKind::Auth,
            Self::Network(_) => ErrorKind::Network,
            Self::Internal(_) => ErrorKind::Internal,
        }
    }

    /// Whether retrying later may succeed.
    pub fn is_transient(&self) -> bool {
        matches!(self, Self::Network(_) | Self::NotConnected)
    }

    pub(crate) fn internal(err: impl std::fmt::Display) -> Self {
        Self::Internal(err.to_string())
    }
}

/// A `Result` with [`CoreError`].
pub type Result<T, E = CoreError> = std::result::Result<T, E>;

impl From<ndp_navidrome::Error> for CoreError {
    fn from(err: ndp_navidrome::Error) -> Self {
        use ndp_navidrome::Error as E;
        match err {
            E::Auth(m) => Self::Auth(m),
            E::NotFound(m) => Self::NotFound(m),
            E::Unavailable(m) => Self::Unavailable(m),
            E::Network(e) => Self::Network(e.to_string()),
            E::Server { code, message } if code >= 500 => {
                Self::Network(format!("server error {code}: {message}"))
            }
            other => Self::Internal(other.to_string()),
        }
    }
}

impl From<ndp_navidrome::NativeError> for CoreError {
    fn from(err: ndp_navidrome::NativeError) -> Self {
        use ndp_navidrome::NativeError as E;
        match err {
            E::Unavailable(m) => Self::Unavailable(m),
            E::Auth(m) => Self::Auth(m),
            E::Network(m) => Self::Network(m),
            E::Server { status, message } if status >= 500 => {
                Self::Network(format!("server error {status}: {message}"))
            }
            E::Server {
                status: 404,
                message,
            } => Self::NotFound(message),
            other => Self::Internal(other.to_string()),
        }
    }
}

impl From<ndp_library::Error> for CoreError {
    fn from(err: ndp_library::Error) -> Self {
        use ndp_library::Error as E;
        match err {
            E::NotFound(m) => Self::NotFound(m),
            E::Invalid(m) => Self::Invalid(m),
            E::Source(source) => Self::Network(source.to_string()),
            other => Self::Internal(other.to_string()),
        }
    }
}

impl From<ndp_navidrome::opensubsonic::Error> for CoreError {
    fn from(err: ndp_navidrome::opensubsonic::Error) -> Self {
        use ndp_navidrome::opensubsonic::{Error as E, SubsonicErrorCode};
        let code = err.api_error_code();
        match code {
            Some(
                SubsonicErrorCode::WrongCredentials
                | SubsonicErrorCode::TokenAuthNotSupported
                | SubsonicErrorCode::AuthMechanismNotSupported
                | SubsonicErrorCode::ConflictingAuthentication
                | SubsonicErrorCode::InvalidApiKey
                | SubsonicErrorCode::NotAuthorized,
            ) => Self::Auth(err.to_string()),
            Some(SubsonicErrorCode::NotFound) => Self::NotFound(err.to_string()),
            _ => match err {
                E::Http(error) => Self::Network(error.to_string()),
                E::Parse(message) => Self::Internal(message),
                E::Url(error) => Self::Invalid(error.to_string()),
                other => Self::Network(other.to_string()),
            },
        }
    }
}

impl From<ndp_audio::AudioError> for CoreError {
    fn from(err: ndp_audio::AudioError) -> Self {
        Self::Unavailable(err.to_string())
    }
}

impl From<std::io::Error> for CoreError {
    fn from(err: std::io::Error) -> Self {
        Self::Internal(err.to_string())
    }
}

impl From<serde_json::Error> for CoreError {
    fn from(err: serde_json::Error) -> Self {
        Self::Internal(err.to_string())
    }
}
