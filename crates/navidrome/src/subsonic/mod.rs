//! The OpenSubsonic client for `/rest`.
//!
//! The `opensubsonic` crate was evaluated and not used: it sends every call as
//! a GET with the auth mode fixed at construction, so it cannot switch to
//! `formPost` or pick `apiKey` after reading the server's extensions, and it
//! decodes into its own types, which hide fields we need (`replayGain`,
//! `played`, `bitDepth`). This module is a thin typed client on `reqwest`.

mod stream;
pub mod types;

use std::collections::BTreeMap;

use bytes::Bytes;
use md5::{Digest, Md5};
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};
use url::Url;

use crate::credentials::Credentials;
use crate::error::{Error, Result};
use crate::util::hex;

pub use stream::StreamReader;
use types::{
    Album, Extension, Lyrics, MusicFolder, PingInfo, PlayQueue, Playlist, ScanStatus, SearchResult,
    Song, StructuredLyrics,
};

/// The Subsonic API version this client speaks.
pub const API_VERSION: &str = "1.16.1";

type Params = Vec<(String, String)>;

/// Which `getAlbumList2` list to fetch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AlbumListType {
    /// Random albums.
    Random,
    /// Most recently added.
    Newest,
    /// Highest rated.
    Highest,
    /// Most played.
    Frequent,
    /// Most recently played.
    Recent,
    /// Sorted by album name.
    AlphabeticalByName,
    /// Sorted by artist name.
    AlphabeticalByArtist,
    /// Starred albums.
    Starred,
    /// Albums released between two years, inclusive.
    ByYear {
        /// First year.
        from: u32,
        /// Last year.
        to: u32,
    },
    /// Albums of one genre.
    ByGenre(String),
}

impl AlbumListType {
    fn wire(&self) -> &'static str {
        match self {
            Self::Random => "random",
            Self::Newest => "newest",
            Self::Highest => "highest",
            Self::Frequent => "frequent",
            Self::Recent => "recent",
            Self::AlphabeticalByName => "alphabeticalByName",
            Self::AlphabeticalByArtist => "alphabeticalByArtist",
            Self::Starred => "starred",
            Self::ByYear { .. } => "byYear",
            Self::ByGenre(_) => "byGenre",
        }
    }
}

/// A page request for `getAlbumList2`.
#[derive(Debug, Clone)]
pub struct AlbumListQuery {
    /// Which list.
    pub kind: AlbumListType,
    /// Page size. Servers cap this at 500.
    pub size: u32,
    /// Index of the first album.
    pub offset: u32,
    /// Restrict to one music folder (library).
    pub music_folder_id: Option<String>,
}

impl AlbumListQuery {
    /// The first page of `kind` with the given size.
    pub fn new(kind: AlbumListType, size: u32) -> Self {
        Self {
            kind,
            size,
            offset: 0,
            music_folder_id: None,
        }
    }

    /// The page after this one.
    pub fn next_page(&self) -> Self {
        Self {
            offset: self.offset + self.size,
            ..self.clone()
        }
    }
}

/// A `search3` request.
#[derive(Debug, Clone)]
pub struct SearchQuery {
    /// The text to search for. An empty string lists everything on Navidrome.
    pub query: String,
    /// Maximum artists to return.
    pub artist_count: u32,
    /// Index of the first artist.
    pub artist_offset: u32,
    /// Maximum albums to return.
    pub album_count: u32,
    /// Index of the first album.
    pub album_offset: u32,
    /// Maximum songs to return.
    pub song_count: u32,
    /// Index of the first song.
    pub song_offset: u32,
    /// Restrict to one music folder (library).
    pub music_folder_id: Option<String>,
}

impl SearchQuery {
    /// A search for `query` returning up to 20 of each kind.
    pub fn new(query: impl Into<String>) -> Self {
        Self {
            query: query.into(),
            artist_count: 20,
            artist_offset: 0,
            album_count: 20,
            album_offset: 0,
            song_count: 20,
            song_offset: 0,
            music_folder_id: None,
        }
    }
}

/// Options for `stream`.
#[derive(Debug, Clone, Default)]
pub struct StreamOptions {
    /// Ask the server to transcode to at most this many kbit/s.
    pub max_bit_rate: Option<u32>,
    /// Ask the server to transcode to this format, such as `mp3` or `opus`.
    /// `raw` forces the original file.
    pub format: Option<String>,
    /// Ask for an estimated `Content-Length` when transcoding.
    pub estimate_content_length: bool,
    /// Start this many seconds into the song.
    pub time_offset: Option<u32>,
}

/// Something that can be starred or unstarred.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StarTarget {
    /// A song id.
    Song(String),
    /// An album id.
    Album(String),
    /// An artist id.
    Artist(String),
}

/// OpenSubsonic features that change how requests are built.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Features {
    /// The server lists `apiKeyAuthentication`.
    pub api_key: bool,
    /// The server lists `formPost`.
    pub form_post: bool,
}

impl Features {
    /// Reads the features out of an extension list.
    pub fn from_extensions(extensions: &[Extension]) -> Self {
        let has = |name: &str| extensions.iter().any(|e| e.name == name);
        Self {
            api_key: has("apiKeyAuthentication"),
            form_post: has("formPost"),
        }
    }
}

/// The client for `/rest`.
#[derive(Debug, Clone)]
pub struct SubsonicClient {
    http: reqwest::Client,
    base: Url,
    credentials: Option<Credentials>,
    client_name: String,
    features: Features,
}

impl SubsonicClient {
    /// Creates a client. `base` is the server root, such as `https://music.example.com/`.
    pub fn new(
        http: reqwest::Client,
        base: Url,
        credentials: Option<Credentials>,
        client_name: impl Into<String>,
    ) -> Self {
        Self {
            http,
            base,
            credentials,
            client_name: client_name.into(),
            features: Features::default(),
        }
    }

    /// The features currently assumed. Set by [`Self::set_features`].
    pub fn features(&self) -> Features {
        self.features
    }

    /// Tells the client which extensions the server lists.
    pub fn set_features(&mut self, features: Features) {
        self.features = features;
    }

    fn endpoint(&self, name: &str) -> Result<Url> {
        Ok(self.base.join(&format!("rest/{name}"))?)
    }

    /// The `v`, `c`, `f` and authentication parameters.
    fn base_params(&self, authenticated: bool) -> Result<Params> {
        let mut params: Params = vec![
            ("v".into(), API_VERSION.into()),
            ("c".into(), self.client_name.clone()),
            ("f".into(), "json".into()),
        ];
        if authenticated {
            params.extend(self.auth_params()?);
        }
        Ok(params)
    }

    /// Picks `apiKey` when the server lists the extension (or when it is all
    /// we have), and the salted token otherwise.
    fn auth_params(&self) -> Result<Params> {
        let creds = self
            .credentials
            .as_ref()
            .ok_or_else(|| Error::Auth("no credentials".into()))?;
        match (creds.api_key_value(), creds.user_password()) {
            (Some(key), pw) if self.features.api_key || pw.is_none() => {
                Ok(vec![("apiKey".into(), key.to_owned())])
            }
            (_, Some((user, password))) => {
                let salt = format!("{:016x}", rand::random::<u64>());
                let token = hex(&Md5::digest(format!("{password}{salt}")));
                Ok(vec![
                    ("u".into(), user.to_owned()),
                    ("t".into(), token),
                    ("s".into(), salt),
                ])
            }
            (_, None) => Err(Error::Unavailable(
                "the Subsonic API needs a password or an API key".into(),
            )),
        }
    }

    async fn send(
        &self,
        endpoint: &str,
        mut params: Params,
        authenticated: bool,
    ) -> Result<reqwest::Response> {
        let mut all = self.base_params(authenticated)?;
        all.append(&mut params);
        let url = self.endpoint(endpoint)?;
        tracing::debug!(endpoint, post = self.features.form_post, "subsonic request");
        let request = if self.features.form_post {
            self.http.post(url).form(&all)
        } else {
            self.http.get(url).query(&all)
        };
        let response = request.send().await?;
        check_http_status(endpoint, response.status())?;
        Ok(response)
    }

    /// Calls `endpoint` and returns the payload of the envelope.
    async fn payload(&self, endpoint: &str, params: Params) -> Result<Map<String, Value>> {
        let response = self.send(endpoint, params, true).await?;
        parse_envelope(&response.bytes().await?)
    }

    async fn field<T: DeserializeOwned>(
        &self,
        endpoint: &str,
        params: Params,
        key: &str,
    ) -> Result<T> {
        let mut map = self.payload(endpoint, params).await?;
        let value = map
            .remove(key)
            .ok_or_else(|| Error::protocol(format!("`{endpoint}` response has no `{key}`")))?;
        serde_json::from_value(value)
            .map_err(|e| Error::protocol(format!("`{endpoint}` `{key}`: {e}")))
    }

    async fn field_or_default<T: DeserializeOwned + Default>(
        &self,
        endpoint: &str,
        params: Params,
        key: &str,
    ) -> Result<T> {
        let mut map = self.payload(endpoint, params).await?;
        match map.remove(key) {
            None | Some(Value::Null) => Ok(T::default()),
            Some(value) => serde_json::from_value(value)
                .map_err(|e| Error::protocol(format!("`{endpoint}` `{key}`: {e}"))),
        }
    }

    /// `ping` without credentials, used to recognise a Subsonic server.
    ///
    /// A server that answers with an authentication error still counts: it is
    /// a Subsonic server, only not one we are logged in to.
    pub async fn ping_anonymous(&self) -> Result<PingInfo> {
        let response = self.send("ping", Vec::new(), false).await?;
        let bytes = response.bytes().await?;
        let inner = envelope(&bytes)?;
        Ok(ping_info(&inner))
    }

    /// `ping`: checks the credentials and returns what the server reports.
    pub async fn ping(&self) -> Result<PingInfo> {
        let response = self.send("ping", Vec::new(), true).await?;
        let bytes = response.bytes().await?;
        let inner = envelope(&bytes)?;
        check_status(&inner)?;
        Ok(ping_info(&inner))
    }

    /// `getOpenSubsonicExtensions`. Servers answer without credentials.
    pub async fn open_subsonic_extensions(&self) -> Result<Vec<Extension>> {
        let response = self
            .send("getOpenSubsonicExtensions", Vec::new(), false)
            .await?;
        let mut map = parse_envelope(&response.bytes().await?)?;
        match map.remove("openSubsonicExtensions") {
            None | Some(Value::Null) => Ok(Vec::new()),
            Some(v) => serde_json::from_value(v).map_err(Error::protocol),
        }
    }

    /// `getMusicFolders`: the libraries the user can see.
    pub async fn music_folders(&self) -> Result<Vec<MusicFolder>> {
        #[derive(serde::Deserialize, Default)]
        #[serde(default, rename_all = "camelCase")]
        struct Folders {
            music_folder: Vec<MusicFolder>,
        }
        let folders: Folders = self
            .field_or_default("getMusicFolders", vec![], "musicFolders")
            .await?;
        Ok(folders.music_folder)
    }

    /// `getAlbumList2`: one page of albums. Fetch the next page with
    /// [`AlbumListQuery::next_page`] until the result is shorter than `size`.
    pub async fn album_list2(&self, query: &AlbumListQuery) -> Result<Vec<Album>> {
        #[derive(serde::Deserialize, Default)]
        #[serde(default)]
        struct List {
            album: Vec<Album>,
        }
        let mut params: Params = vec![
            ("type".into(), query.kind.wire().into()),
            ("size".into(), query.size.to_string()),
            ("offset".into(), query.offset.to_string()),
        ];
        match &query.kind {
            AlbumListType::ByYear { from, to } => {
                params.push(("fromYear".into(), from.to_string()));
                params.push(("toYear".into(), to.to_string()));
            }
            AlbumListType::ByGenre(genre) => params.push(("genre".into(), genre.clone())),
            _ => {}
        }
        if let Some(id) = &query.music_folder_id {
            params.push(("musicFolderId".into(), id.clone()));
        }
        let list: List = self
            .field_or_default("getAlbumList2", params, "albumList2")
            .await?;
        Ok(list.album)
    }

    /// `getAlbum`: an album with its songs.
    pub async fn album(&self, id: &str) -> Result<Album> {
        self.field("getAlbum", vec![("id".into(), id.into())], "album")
            .await
    }

    /// `getSong`: one song.
    pub async fn song(&self, id: &str) -> Result<Song> {
        self.field("getSong", vec![("id".into(), id.into())], "song")
            .await
    }

    /// `search3`: artists, albums and songs matching the query.
    pub async fn search3(&self, query: &SearchQuery) -> Result<SearchResult> {
        let mut params: Params = vec![
            ("query".into(), query.query.clone()),
            ("artistCount".into(), query.artist_count.to_string()),
            ("artistOffset".into(), query.artist_offset.to_string()),
            ("albumCount".into(), query.album_count.to_string()),
            ("albumOffset".into(), query.album_offset.to_string()),
            ("songCount".into(), query.song_count.to_string()),
            ("songOffset".into(), query.song_offset.to_string()),
        ];
        if let Some(id) = &query.music_folder_id {
            params.push(("musicFolderId".into(), id.clone()));
        }
        self.field_or_default("search3", params, "searchResult3")
            .await
    }

    /// `getScanStatus`: how the server's last library scan went.
    ///
    /// Servers that do not implement it answer [`Error::Unavailable`]; callers
    /// treat that as "no marker", not as a failure.
    pub async fn scan_status(&self) -> Result<ScanStatus> {
        self.field_or_default("getScanStatus", vec![], "scanStatus")
            .await
    }

    /// `getPlaylists`: the playlists the user can see, without their songs.
    pub async fn playlists(&self) -> Result<Vec<Playlist>> {
        #[derive(serde::Deserialize, Default)]
        #[serde(default)]
        struct Playlists {
            playlist: Vec<Playlist>,
        }
        let list: Playlists = self
            .field_or_default("getPlaylists", vec![], "playlists")
            .await?;
        Ok(list.playlist)
    }

    /// `getPlaylist`: one playlist with its songs.
    pub async fn playlist(&self, id: &str) -> Result<Playlist> {
        self.field("getPlaylist", vec![("id".into(), id.into())], "playlist")
            .await
    }

    /// `getCoverArt`: the image bytes. `size` is the longest edge in pixels.
    pub async fn cover_art(&self, id: &str, size: Option<u32>) -> Result<Bytes> {
        let mut params: Params = vec![("id".into(), id.into())];
        if let Some(size) = size {
            params.push(("size".into(), size.to_string()));
        }
        let response = self.send("getCoverArt", params, true).await?;
        binary_body("getCoverArt", response).await
    }

    /// Builds a `stream` URL that carries its own authentication.
    ///
    /// The URL is always a GET, even when the server lists `formPost`, because
    /// players and HTTP range requests need a plain URL. Every call produces a
    /// fresh token and salt. Do not log the result.
    pub fn stream_url(&self, id: &str, options: &StreamOptions) -> Result<Url> {
        let mut url = self.endpoint("stream")?;
        let mut pairs = self.base_params(true)?;
        pairs.push(("id".into(), id.into()));
        if let Some(rate) = options.max_bit_rate {
            pairs.push(("maxBitRate".into(), rate.to_string()));
        }
        if let Some(format) = &options.format {
            pairs.push(("format".into(), format.clone()));
        }
        if options.estimate_content_length {
            pairs.push(("estimateContentLength".into(), "true".into()));
        }
        if let Some(offset) = options.time_offset {
            pairs.push(("timeOffset".into(), offset.to_string()));
        }
        url.query_pairs_mut().extend_pairs(pairs);
        Ok(url)
    }

    /// Opens a song as a blocking, seekable reader that downloads in the
    /// background into temporary storage.
    ///
    /// Must be called inside a tokio runtime. Reading and seeking block, so do
    /// them on a blocking thread (`spawn_blocking`) or in the audio thread,
    /// never on an async worker.
    pub async fn open_stream(&self, id: &str, options: &StreamOptions) -> Result<StreamReader> {
        let url = self.stream_url(id, options)?;
        StreamReader::open(self.http.clone(), url).await
    }

    /// `scrobble`. With `submission` false it only reports "now playing".
    /// `time_ms` is when playback started, in milliseconds since the epoch.
    pub async fn scrobble(&self, id: &str, time_ms: Option<u64>, submission: bool) -> Result<()> {
        let mut params: Params = vec![
            ("id".into(), id.into()),
            ("submission".into(), submission.to_string()),
        ];
        if let Some(time) = time_ms {
            params.push(("time".into(), time.to_string()));
        }
        self.payload("scrobble", params).await.map(drop)
    }

    fn star_params(targets: &[StarTarget]) -> Params {
        targets
            .iter()
            .map(|t| match t {
                StarTarget::Song(id) => ("id".to_owned(), id.clone()),
                StarTarget::Album(id) => ("albumId".to_owned(), id.clone()),
                StarTarget::Artist(id) => ("artistId".to_owned(), id.clone()),
            })
            .collect()
    }

    /// `star`.
    pub async fn star(&self, targets: &[StarTarget]) -> Result<()> {
        self.payload("star", Self::star_params(targets))
            .await
            .map(drop)
    }

    /// `unstar`.
    pub async fn unstar(&self, targets: &[StarTarget]) -> Result<()> {
        self.payload("unstar", Self::star_params(targets))
            .await
            .map(drop)
    }

    /// `setRating`. `rating` is 1 to 5; 0 removes the rating.
    pub async fn set_rating(&self, id: &str, rating: u8) -> Result<()> {
        if rating > 5 {
            return Err(Error::protocol("rating must be between 0 and 5"));
        }
        self.payload(
            "setRating",
            vec![
                ("id".into(), id.into()),
                ("rating".into(), rating.to_string()),
            ],
        )
        .await
        .map(drop)
    }

    /// `savePlayQueue`: stores the queue so other clients can resume it.
    /// `position_ms` is the position inside `current`.
    pub async fn save_play_queue(
        &self,
        ids: &[String],
        current: Option<&str>,
        position_ms: Option<u64>,
    ) -> Result<()> {
        let mut params: Params = ids.iter().map(|id| ("id".to_owned(), id.clone())).collect();
        if let Some(current) = current {
            params.push(("current".into(), current.into()));
        }
        if let Some(position) = position_ms {
            params.push(("position".into(), position.to_string()));
        }
        self.payload("savePlayQueue", params).await.map(drop)
    }

    /// `getPlayQueue`: the saved queue, which is empty when none was saved.
    pub async fn play_queue(&self) -> Result<PlayQueue> {
        self.field_or_default("getPlayQueue", vec![], "playQueue")
            .await
    }

    /// `getLyricsBySongId` (OpenSubsonic `songLyrics`): all lyrics of a song,
    /// synced first. Servers without the extension answer
    /// [`Error::Unavailable`].
    pub async fn lyrics_by_song_id(&self, id: &str) -> Result<Vec<StructuredLyrics>> {
        #[derive(serde::Deserialize, Default)]
        #[serde(default, rename_all = "camelCase")]
        struct List {
            structured_lyrics: Vec<StructuredLyrics>,
        }
        let list: List = self
            .field_or_default(
                "getLyricsBySongId",
                vec![("id".into(), id.into())],
                "lyricsList",
            )
            .await?;
        Ok(list.structured_lyrics)
    }

    /// `getLyrics`: plain lyrics by artist and title. `None` when the server
    /// has none.
    pub async fn lyrics(&self, artist: &str, title: &str) -> Result<Option<Lyrics>> {
        let lyrics: Option<Lyrics> = self
            .field_or_default(
                "getLyrics",
                vec![
                    ("artist".into(), artist.into()),
                    ("title".into(), title.into()),
                ],
                "lyrics",
            )
            .await?;
        Ok(lyrics.filter(|l| !l.value.trim().is_empty()))
    }

    /// Sends a call this client has no typed method for and returns the raw
    /// payload. Useful for extensions added after this crate was written.
    pub async fn raw(&self, endpoint: &str, params: &[(&str, &str)]) -> Result<Map<String, Value>> {
        let params = params
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        self.payload(endpoint, params).await
    }
}

/// Maps HTTP-level failures that happen before any envelope is read.
fn check_http_status(endpoint: &str, status: reqwest::StatusCode) -> Result<()> {
    use reqwest::StatusCode;
    match status {
        s if s.is_success() => Ok(()),
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
            Err(Error::Auth(format!("`{endpoint}` answered {status}")))
        }
        StatusCode::NOT_FOUND | StatusCode::METHOD_NOT_ALLOWED | StatusCode::NOT_IMPLEMENTED => {
            Err(Error::Unavailable(format!(
                "`{endpoint}` answered {status}"
            )))
        }
        s => Err(Error::Server {
            code: i32::from(s.as_u16()),
            message: format!("`{endpoint}` answered {s}"),
        }),
    }
}

/// Reads a binary body, turning a JSON envelope into the error it carries.
async fn binary_body(endpoint: &str, response: reqwest::Response) -> Result<Bytes> {
    let is_json = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.contains("json"));
    let body = response.bytes().await?;
    if is_json {
        parse_envelope(&body)?;
        return Err(Error::protocol(format!(
            "`{endpoint}` returned JSON instead of data"
        )));
    }
    Ok(body)
}

/// Extracts the `subsonic-response` object.
fn envelope(body: &[u8]) -> Result<Map<String, Value>> {
    let mut root: Map<String, Value> = serde_json::from_slice(body)
        .map_err(|e| Error::protocol(format!("not a Subsonic JSON response: {e}")))?;
    match root.remove("subsonic-response") {
        Some(Value::Object(inner)) => Ok(inner),
        _ => Err(Error::protocol("missing `subsonic-response`")),
    }
}

fn ping_info(inner: &Map<String, Value>) -> PingInfo {
    let text = |key: &str| inner.get(key).and_then(Value::as_str).map(str::to_owned);
    PingInfo {
        version: text("version").unwrap_or_default(),
        server_type: text("type"),
        server_version: text("serverVersion"),
        open_subsonic: inner
            .get("openSubsonic")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    }
}

/// Turns `status: "failed"` into the matching [`Error`].
fn check_status(inner: &Map<String, Value>) -> Result<()> {
    if inner.get("status").and_then(Value::as_str) != Some("failed") {
        return Ok(());
    }
    let error = inner.get("error");
    let code = error
        .and_then(|e| e.get("code"))
        .and_then(Value::as_i64)
        .unwrap_or(0) as i32;
    let message = error
        .and_then(|e| e.get("message"))
        .and_then(Value::as_str)
        .unwrap_or("unknown error")
        .to_owned();
    Err(match code {
        10 | 20 | 30 => Error::Protocol(format!("{message} (code {code})")),
        40..=44 | 50 => Error::Auth(message),
        70 => Error::NotFound(message),
        _ => Error::Server { code, message },
    })
}

fn parse_envelope(body: &[u8]) -> Result<Map<String, Value>> {
    let inner = envelope(body)?;
    check_status(&inner)?;
    Ok(inner)
}

/// Groups extensions by name for quick lookup.
pub fn extension_map(extensions: &[Extension]) -> BTreeMap<String, Vec<u32>> {
    extensions
        .iter()
        .map(|e| (e.name.clone(), e.versions.clone()))
        .collect()
}
