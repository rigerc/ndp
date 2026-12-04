//! The native Navidrome API (`/api`).
//!
//! This API is built for Navidrome's web UI and may change without notice, so
//! everything here is optional. All calls sit behind [`NativeApi`]. A missing
//! endpoint, a rejected query or a response that no longer decodes becomes
//! [`NativeError::Unavailable`], and callers switch the feature off instead of
//! failing. Network errors and 5xx answers are retried with exponential
//! back-off first.

use std::future::Future;
use std::time::Duration;

use reqwest::{Method, RequestBuilder, Response, StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::Mutex;
use url::Url;

use crate::error::Error;
use crate::util::string_or_number;

/// Header that carries the JWT, in requests and in refreshed responses.
pub const AUTH_HEADER: &str = "X-ND-Authorization";

/// Why a native call failed.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum NativeError {
    /// The endpoint is gone or changed. Disable the feature.
    #[error("native API unavailable: {0}")]
    Unavailable(String),
    /// The credentials were rejected.
    #[error("native API login failed: {0}")]
    Auth(String),
    /// The server could not be reached after all retries.
    #[error("native API network error: {0}")]
    Network(String),
    /// The server kept answering with an error after all retries.
    #[error("native API server error {status}: {message}")]
    Server {
        /// The HTTP status.
        status: u16,
        /// What the server said.
        message: String,
    },
}

impl From<NativeError> for Error {
    fn from(err: NativeError) -> Self {
        match err {
            NativeError::Unavailable(m) => Error::Unavailable(m),
            NativeError::Auth(m) => Error::Auth(m),
            NativeError::Network(m) => Error::Protocol(format!("network: {m}")),
            NativeError::Server { status, message } => Error::Server {
                code: i32::from(status),
                message,
            },
        }
    }
}

/// A `Result` for native calls.
pub type NativeResult<T> = Result<T, NativeError>;

/// Exponential back-off for retried requests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Backoff {
    /// Total attempts, including the first.
    pub max_attempts: u32,
    /// Delay before the second attempt. Doubles each time.
    pub initial_delay: Duration,
    /// The delay never grows beyond this.
    pub max_delay: Duration,
}

impl Default for Backoff {
    fn default() -> Self {
        Self {
            max_attempts: 4,
            initial_delay: Duration::from_millis(250),
            max_delay: Duration::from_secs(4),
        }
    }
}

impl Backoff {
    /// The delay after `attempt` failed attempts (1-based).
    pub fn delay(&self, attempt: u32) -> Duration {
        let factor = 1u32 << attempt.saturating_sub(1).min(16);
        self.initial_delay
            .saturating_mul(factor)
            .min(self.max_delay)
    }
}

/// A song as the native API reports it.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NativeSong {
    /// The song id, the same as in the Subsonic API.
    #[serde(deserialize_with = "string_or_number")]
    pub id: String,
    /// Id of the library the file is in.
    pub library_id: Option<u32>,
    /// Path relative to the library root.
    pub path: String,
    /// Title.
    pub title: String,
    /// Album name.
    pub album: String,
    /// Album id.
    pub album_id: String,
    /// Track artist.
    pub artist: String,
    /// Artist id.
    pub artist_id: String,
    /// Album artist.
    pub album_artist: String,
    /// Track number.
    pub track_number: Option<u32>,
    /// Disc number.
    pub disc_number: Option<u32>,
    /// Year.
    pub year: Option<u32>,
    /// File size in bytes.
    pub size: u64,
    /// File extension without the dot.
    pub suffix: String,
    /// Duration in seconds.
    pub duration: f64,
    /// Bit rate in kbit/s.
    pub bit_rate: Option<u32>,
    /// Sample rate in Hz.
    pub sample_rate: Option<u32>,
    /// Bit depth, 0 for lossy.
    pub bit_depth: Option<u32>,
    /// Channel count.
    pub channels: Option<u32>,
    /// Primary genre.
    pub genre: String,
    /// Album gain in dB.
    pub rg_album_gain: Option<f64>,
    /// Album peak.
    pub rg_album_peak: Option<f64>,
    /// Track gain in dB.
    pub rg_track_gain: Option<f64>,
    /// Track peak.
    pub rg_track_peak: Option<f64>,
    /// Whether the user starred it.
    pub starred: bool,
    /// When it was starred, RFC 3339.
    pub starred_at: Option<String>,
    /// The user's rating, 0 to 5.
    pub rating: Option<u8>,
    /// How often it was played.
    pub play_count: Option<u64>,
    /// When it was last played, RFC 3339.
    pub play_date: Option<String>,
    /// True when the file was removed from disk but is still known.
    pub missing: bool,
    /// When the file changed, RFC 3339.
    pub updated_at: String,
    /// When the file was added to the database, RFC 3339.
    pub created_at: String,
    /// Every tag of the file: tag name (as the server spells it, usually
    /// lower case) to its values. Includes `genre`, `mood`, `composer` and
    /// custom tags.
    pub tags: std::collections::BTreeMap<String, Vec<String>>,
}

/// One page of results.
#[derive(Debug, Clone, PartialEq)]
pub struct Page<T> {
    /// The items on this page.
    pub items: Vec<T>,
    /// The total number of matches, from `X-Total-Count`.
    pub total: Option<u64>,
}

/// Fields songs can be sorted by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SongSort {
    /// By `updatedAt`.
    UpdatedAt,
    /// By title.
    Title,
    /// By album.
    Album,
    /// By artist.
    Artist,
    /// By year.
    Year,
}

impl SongSort {
    fn wire(self) -> &'static str {
        match self {
            Self::UpdatedAt => "updatedAt",
            Self::Title => "title",
            Self::Album => "album",
            Self::Artist => "artist",
            Self::Year => "year",
        }
    }
}

/// Sort direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortOrder {
    /// Smallest first.
    Ascending,
    /// Largest first.
    Descending,
}

/// A request for a page of songs.
#[derive(Debug, Clone)]
pub struct SongQuery {
    /// Index of the first song.
    pub offset: u32,
    /// Page size.
    pub limit: u32,
    /// Sort field.
    pub sort: SongSort,
    /// Sort direction.
    pub order: SortOrder,
    /// Restrict to one library.
    pub library_id: Option<u32>,
    /// Include songs whose file is missing. Needed to see deletions.
    pub include_missing: bool,
}

impl SongQuery {
    /// The first `limit` songs, oldest change first.
    pub fn new(limit: u32) -> Self {
        Self {
            offset: 0,
            limit,
            sort: SongSort::UpdatedAt,
            order: SortOrder::Ascending,
            library_id: None,
            include_missing: false,
        }
    }

    fn query(&self) -> Vec<(&'static str, String)> {
        let mut q = vec![
            ("_start", self.offset.to_string()),
            (
                "_end",
                (u64::from(self.offset) + u64::from(self.limit)).to_string(),
            ),
            ("_sort", self.sort.wire().to_owned()),
            (
                "_order",
                match self.order {
                    SortOrder::Ascending => "ASC",
                    SortOrder::Descending => "DESC",
                }
                .to_owned(),
            ),
        ];
        if let Some(id) = self.library_id {
            q.push(("library_id", id.to_string()));
        }
        if self.include_missing {
            q.push(("missing", "true".to_owned()));
        }
        q
    }
}

/// A playlist as the native API reports it.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NativePlaylist {
    /// The playlist id.
    #[serde(deserialize_with = "string_or_number")]
    pub id: String,
    /// The name.
    pub name: String,
    /// The description.
    pub comment: String,
    /// Total duration in seconds.
    pub duration: f64,
    /// Number of songs.
    pub song_count: u32,
    /// The owner's user name.
    pub owner_name: String,
    /// The owner's id.
    pub owner_id: String,
    /// Whether other users can see it.
    pub public: bool,
    /// Smart playlist rules, exactly as the server stores them. `None` for a
    /// plain playlist. The `smart` crate gives this a type.
    pub rules: Option<Value>,
    /// When the rules were last evaluated, RFC 3339.
    pub evaluated_at: Option<String>,
    /// When it was created, RFC 3339.
    pub created_at: String,
    /// When it last changed, RFC 3339.
    pub updated_at: String,
}

/// A playlist to create.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NewPlaylist {
    /// The name.
    pub name: String,
    /// The description.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub comment: String,
    /// Whether other users can see it.
    pub public: bool,
    /// Smart playlist rules. Omit for a plain playlist.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rules: Option<Value>,
}

/// Changes to a playlist. Only the fields that are `Some` are sent.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistUpdate {
    /// New name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// New description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    /// New visibility.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public: Option<bool>,
    /// New smart playlist rules.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rules: Option<Value>,
}

/// Everything the app needs from `/api`.
///
/// Implemented by [`NativeClient`]. Other crates can implement it to fake the
/// server in tests.
pub trait NativeApi: Send + Sync {
    /// One page of songs.
    fn songs(
        &self,
        query: &SongQuery,
    ) -> impl Future<Output = NativeResult<Page<NativeSong>>> + Send;

    /// All playlists of the user, smart ones with their rules.
    fn playlists(&self) -> impl Future<Output = NativeResult<Vec<NativePlaylist>>> + Send;

    /// One playlist.
    fn playlist(&self, id: &str) -> impl Future<Output = NativeResult<NativePlaylist>> + Send;

    /// Creates a playlist and returns its id.
    fn create_playlist(
        &self,
        playlist: &NewPlaylist,
    ) -> impl Future<Output = NativeResult<String>> + Send;

    /// Changes a playlist.
    fn update_playlist(
        &self,
        id: &str,
        update: &PlaylistUpdate,
    ) -> impl Future<Output = NativeResult<()>> + Send;

    /// Deletes a playlist.
    fn delete_playlist(&self, id: &str) -> impl Future<Output = NativeResult<()>> + Send;
}

/// Returns every song changed after `since` (RFC 3339), oldest change first,
/// for incremental sync.
///
/// The server has no filter for `updatedAt` that works across versions, so
/// this reads songs newest change first and stops at the first one that is not
/// newer. Pass `include_missing` to also see songs whose file was removed.
/// An unparsable `since` or `updatedAt` yields [`NativeError::Unavailable`].
pub async fn songs_updated_since<A: NativeApi>(
    api: &A,
    since: &str,
    page_size: u32,
    include_missing: bool,
) -> NativeResult<Vec<NativeSong>> {
    let cutoff = parse_time(since)?;
    let mut query = SongQuery::new(page_size.max(1));
    query.order = SortOrder::Descending;
    query.include_missing = include_missing;
    let mut out = Vec::new();
    loop {
        let page = api.songs(&query).await?;
        let page_len = page.items.len();
        for song in page.items {
            if parse_time(&song.updated_at)? <= cutoff {
                out.reverse();
                return Ok(out);
            }
            out.push(song);
        }
        if page_len < query.limit as usize {
            out.reverse();
            return Ok(out);
        }
        query.offset += query.limit;
    }
}

fn parse_time(text: &str) -> NativeResult<time::OffsetDateTime> {
    time::OffsetDateTime::parse(text, &time::format_description::well_known::Rfc3339)
        .map_err(|e| NativeError::Unavailable(format!("bad timestamp `{text}`: {e}")))
}

/// The HTTP client for `/api`.
pub struct NativeClient {
    http: reqwest::Client,
    base: Url,
    username: String,
    password: String,
    backoff: Backoff,
    token: Mutex<Option<String>>,
}

impl std::fmt::Debug for NativeClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NativeClient")
            .field("base", &self.base.as_str())
            .field("username", &self.username)
            .finish_non_exhaustive()
    }
}

impl NativeClient {
    /// Creates a client. `base` is the server root. Nothing is sent until the
    /// first call.
    pub fn new(
        http: reqwest::Client,
        base: &Url,
        username: impl Into<String>,
        password: impl Into<String>,
    ) -> NativeResult<Self> {
        Ok(Self {
            http,
            base: base.clone(),
            username: username.into(),
            password: password.into(),
            backoff: Backoff::default(),
            token: Mutex::new(None),
        })
    }

    /// Replaces the retry policy.
    pub fn with_backoff(mut self, backoff: Backoff) -> Self {
        self.backoff = backoff;
        self
    }

    /// The JWT currently held, if any.
    pub async fn current_token(&self) -> Option<String> {
        self.token.lock().await.clone()
    }

    fn url(&self, path: &str) -> NativeResult<Url> {
        self.base
            .join(path)
            .map_err(|e| NativeError::Unavailable(format!("bad URL: {e}")))
    }

    /// `POST /auth/login`. Called automatically when there is no token or the
    /// token is rejected. Login is rate limited by the server, so tokens are
    /// reused and refreshed from response headers instead.
    pub async fn login(&self) -> NativeResult<()> {
        let mut guard = self.token.lock().await;
        self.login_locked(&mut guard).await
    }

    async fn login_locked(&self, slot: &mut Option<String>) -> NativeResult<()> {
        #[derive(Deserialize)]
        struct LoginReply {
            token: String,
        }
        let body = serde_json::json!({"username": self.username, "password": self.password});
        let url = self.url("auth/login")?;
        let response = self
            .with_retries(|| self.http.post(url.clone()).json(&body))
            .await?;
        let status = response.status();
        if status == StatusCode::UNAUTHORIZED || status == StatusCode::FORBIDDEN {
            return Err(NativeError::Auth("wrong user name or password".into()));
        }
        let response = Self::ok_or_error(response)?;
        let reply: LoginReply = response
            .json()
            .await
            .map_err(|e| NativeError::Unavailable(format!("login response changed: {e}")))?;
        *slot = Some(reply.token);
        Ok(())
    }

    /// Sends a request with back-off on network errors and 5xx answers.
    async fn with_retries(&self, build: impl Fn() -> RequestBuilder) -> NativeResult<Response> {
        let mut attempt = 0;
        loop {
            attempt += 1;
            let outcome = build().send().await;
            let retry = match &outcome {
                Ok(response) => response.status().is_server_error(),
                Err(_) => true,
            };
            if !retry || attempt >= self.backoff.max_attempts {
                return outcome.map_err(|e| NativeError::Network(e.to_string()));
            }
            let delay = self.backoff.delay(attempt);
            tracing::debug!(attempt, ?delay, "retrying native API request");
            tokio::time::sleep(delay).await;
        }
    }

    /// Sends an authenticated request, logging in first and once more after a
    /// 401, and stores the refreshed token from the response headers.
    async fn request(
        &self,
        method: Method,
        path: &str,
        configure: impl Fn(RequestBuilder) -> RequestBuilder,
    ) -> NativeResult<Response> {
        let url = self.url(path)?;
        let mut relogged = false;
        loop {
            let token = {
                let mut guard = self.token.lock().await;
                if guard.is_none() {
                    self.login_locked(&mut guard).await?;
                }
                guard.clone().unwrap_or_default()
            };
            let response = self
                .with_retries(|| {
                    configure(
                        self.http
                            .request(method.clone(), url.clone())
                            .header(AUTH_HEADER, format!("Bearer {token}")),
                    )
                })
                .await?;
            if response.status() == StatusCode::UNAUTHORIZED && !relogged {
                relogged = true;
                let mut guard = self.token.lock().await;
                *guard = None;
                continue;
            }
            if let Some(fresh) = response
                .headers()
                .get(AUTH_HEADER)
                .and_then(|v| v.to_str().ok())
                .filter(|v| !v.is_empty())
            {
                let fresh = fresh.strip_prefix("Bearer ").unwrap_or(fresh).to_owned();
                *self.token.lock().await = Some(fresh);
            }
            return Self::ok_or_error(response);
        }
    }

    /// Maps error statuses. Missing or rejected endpoints become `Unavailable`.
    fn ok_or_error(response: Response) -> NativeResult<Response> {
        let status = response.status();
        if status.is_success() {
            return Ok(response);
        }
        Err(match status {
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
                NativeError::Auth(format!("native API answered {status}"))
            }
            StatusCode::NOT_FOUND
            | StatusCode::METHOD_NOT_ALLOWED
            | StatusCode::GONE
            | StatusCode::NOT_IMPLEMENTED
            | StatusCode::BAD_REQUEST => {
                NativeError::Unavailable(format!("native API answered {status}"))
            }
            s => NativeError::Server {
                status: s.as_u16(),
                message: format!("native API answered {s}"),
            },
        })
    }

    async fn decode<T: serde::de::DeserializeOwned>(response: Response) -> NativeResult<T> {
        response
            .json()
            .await
            .map_err(|e| NativeError::Unavailable(format!("response shape changed: {e}")))
    }
}

impl NativeApi for NativeClient {
    async fn songs(&self, query: &SongQuery) -> NativeResult<Page<NativeSong>> {
        let params = query.query();
        let response = self
            .request(Method::GET, "api/song", |r| r.query(&params))
            .await?;
        let total = response
            .headers()
            .get("x-total-count")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse().ok());
        let items = Self::decode(response).await?;
        Ok(Page { items, total })
    }

    async fn playlists(&self) -> NativeResult<Vec<NativePlaylist>> {
        let response = self
            .request(Method::GET, "api/playlist", |r| {
                r.query(&[("_start", "0"), ("_end", "500")])
            })
            .await?;
        Self::decode(response).await
    }

    async fn playlist(&self, id: &str) -> NativeResult<NativePlaylist> {
        let response = self
            .request(
                Method::GET,
                &format!("api/playlist/{}", encode_segment(id)),
                |r| r,
            )
            .await?;
        Self::decode(response).await
    }

    async fn create_playlist(&self, playlist: &NewPlaylist) -> NativeResult<String> {
        #[derive(Deserialize)]
        struct Created {
            id: String,
        }
        let response = self
            .request(Method::POST, "api/playlist", |r| r.json(playlist))
            .await?;
        Ok(Self::decode::<Created>(response).await?.id)
    }

    async fn update_playlist(&self, id: &str, update: &PlaylistUpdate) -> NativeResult<()> {
        self.request(
            Method::PUT,
            &format!("api/playlist/{}", encode_segment(id)),
            |r| r.json(update),
        )
        .await
        .map(drop)
    }

    async fn delete_playlist(&self, id: &str) -> NativeResult<()> {
        self.request(
            Method::DELETE,
            &format!("api/playlist/{}", encode_segment(id)),
            |r| r,
        )
        .await
        .map(drop)
    }
}

/// Percent-encodes one path segment.
fn encode_segment(segment: &str) -> String {
    url::form_urlencoded::byte_serialize(segment.as_bytes())
        .collect::<String>()
        .replace('+', "%20")
}
