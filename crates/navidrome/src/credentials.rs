//! Credentials for the three APIs.
//!
//! Nothing here is persisted. Storing secrets in the OS keychain is the job of
//! the platform crate.

use std::fmt;

/// What the client knows about the user.
///
/// Which APIs a value can reach:
///
/// | Variant | `/rest` | `/api` | `/api/v1` |
/// | --- | --- | --- | --- |
/// | [`Password`](Self::Password) | salted token | JWT login | login only |
/// | [`ApiKey`](Self::ApiKey) | `apiKey` | no | no |
/// | [`PasswordWithApiKey`](Self::PasswordWithApiKey) | `apiKey` if listed, else token | JWT login | login only |
/// | [`V1Grant`](Self::V1Grant) | no | no | bearer secret |
#[derive(Clone)]
#[non_exhaustive]
pub enum Credentials {
    /// A user name and password.
    Password {
        /// The Navidrome user name.
        username: String,
        /// The password.
        password: String,
    },
    /// An OpenSubsonic API key, which identifies the user by itself.
    ApiKey {
        /// The API key.
        api_key: String,
    },
    /// A password plus an API key. The key is used when the server lists the
    /// `apiKeyAuthentication` extension, and the password otherwise.
    PasswordWithApiKey {
        /// The Navidrome user name.
        username: String,
        /// The password.
        password: String,
        /// The API key.
        api_key: String,
    },
    /// A secret from an API v1 grant (`POST /api/v1/auth/login`).
    V1Grant {
        /// The grant secret.
        secret: String,
    },
}

impl Credentials {
    /// Shorthand for [`Credentials::Password`].
    pub fn password(username: impl Into<String>, password: impl Into<String>) -> Self {
        Self::Password {
            username: username.into(),
            password: password.into(),
        }
    }

    /// Shorthand for [`Credentials::ApiKey`].
    pub fn api_key(api_key: impl Into<String>) -> Self {
        Self::ApiKey {
            api_key: api_key.into(),
        }
    }

    /// Shorthand for [`Credentials::V1Grant`].
    pub fn v1_grant(secret: impl Into<String>) -> Self {
        Self::V1Grant {
            secret: secret.into(),
        }
    }

    /// The user name and password, when present.
    pub fn user_password(&self) -> Option<(&str, &str)> {
        match self {
            Self::Password { username, password }
            | Self::PasswordWithApiKey {
                username, password, ..
            } => Some((username, password)),
            _ => None,
        }
    }

    /// The OpenSubsonic API key, when present.
    pub fn api_key_value(&self) -> Option<&str> {
        match self {
            Self::ApiKey { api_key } | Self::PasswordWithApiKey { api_key, .. } => Some(api_key),
            _ => None,
        }
    }

    /// The API v1 grant secret, when present.
    pub fn v1_secret(&self) -> Option<&str> {
        match self {
            Self::V1Grant { secret } => Some(secret),
            _ => None,
        }
    }
}

impl fmt::Debug for Credentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Password { username, .. } => f
                .debug_struct("Password")
                .field("username", username)
                .finish_non_exhaustive(),
            Self::ApiKey { .. } => f.debug_struct("ApiKey").finish_non_exhaustive(),
            Self::PasswordWithApiKey { username, .. } => f
                .debug_struct("PasswordWithApiKey")
                .field("username", username)
                .finish_non_exhaustive(),
            Self::V1Grant { .. } => f.debug_struct("V1Grant").finish_non_exhaustive(),
        }
    }
}
