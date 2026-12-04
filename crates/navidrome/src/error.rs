//! The error type shared by all three clients.

use std::fmt;

/// Everything that can go wrong when talking to a Navidrome server.
///
/// The variants are split by what the caller can do about them:
///
/// * [`Error::Auth`]: ask the user for credentials again.
/// * [`Error::NotFound`]: the thing asked for does not exist.
/// * [`Error::Unavailable`]: the server does not offer this feature or
///   endpoint. Disable the feature instead of reporting a failure.
/// * [`Error::Network`]: the server could not be reached. Retry later.
/// * [`Error::Protocol`]: the server answered, but not in a way this client
///   understands.
/// * [`Error::Server`]: the server understood the request and reported a
///   failure of its own.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The credentials were missing, wrong, revoked or not allowed to do this.
    #[error("authentication failed: {0}")]
    Auth(String),
    /// The requested song, album, playlist or other object does not exist.
    #[error("not found: {0}")]
    NotFound(String),
    /// The server does not offer this endpoint or feature.
    #[error("not available on this server: {0}")]
    Unavailable(String),
    /// The server could not be reached or the connection failed.
    #[error("network error: {0}")]
    Network(#[source] reqwest::Error),
    /// The response was not what the API promises.
    #[error("unexpected response: {0}")]
    Protocol(String),
    /// The server reported an error that is none of the above.
    #[error("server error {code}: {message}")]
    Server {
        /// A Subsonic error code or an HTTP status.
        code: i32,
        /// The message the server gave.
        message: String,
    },
}

impl Error {
    /// Builds a [`Error::Protocol`] from anything printable.
    pub(crate) fn protocol(msg: impl fmt::Display) -> Self {
        Self::Protocol(msg.to_string())
    }

    /// Maps a numeric Subsonic error code to the matching variant.
    pub(crate) fn from_subsonic_error(code: i32, message: String) -> Self {
        match code {
            10 | 20 | 30 => Self::Protocol(format!("{message} (code {code})")),
            40..=44 | 50 => Self::Auth(message),
            70 => Self::NotFound(message),
            _ => Self::Server { code, message },
        }
    }

    /// Whether retrying the same request later may succeed.
    pub fn is_transient(&self) -> bool {
        match self {
            Self::Network(_) => true,
            Self::Server { code, .. } => *code >= 500,
            _ => false,
        }
    }
}

impl From<reqwest::Error> for Error {
    fn from(err: reqwest::Error) -> Self {
        if err.is_decode() {
            Self::Protocol(err.to_string())
        } else {
            Self::Network(err)
        }
    }
}

impl From<url::ParseError> for Error {
    fn from(err: url::ParseError) -> Self {
        Self::Protocol(format!("invalid server URL: {err}"))
    }
}

/// Maps the `opensubsonic` crate's errors into this crate's error type.
impl From<opensubsonic::Error> for Error {
    fn from(err: opensubsonic::Error) -> Self {
        use opensubsonic::Error as E;
        match err {
            E::Api(error) => Self::from_subsonic_error(error.code, error.message),
            E::Http(error) => {
                // The crate calls `error_for_status`, so an HTTP failure may be
                // the server saying the endpoint is absent rather than a
                // transport problem.
                match error.status().map(|status| status.as_u16()) {
                    Some(401 | 403) => Self::Auth(format!("HTTP {error}")),
                    Some(404 | 405 | 501) => Self::Unavailable(format!("HTTP {error}")),
                    _ => Self::Network(error),
                }
            }
            E::Parse(message) => Self::Protocol(message),
            E::Url(error) => Self::from(error),
            E::Other(message) => Self::Protocol(message),
            other => Self::Protocol(other.to_string()),
        }
    }
}

/// A specialised `Result` for this crate.
pub type Result<T, E = Error> = std::result::Result<T, E>;
