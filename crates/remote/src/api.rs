//! The HTTP handlers and the router, annotated for OpenAPI.
//!
//! Every path lives under `/remote/v1`. Handlers call [`CoreHandle`] exactly
//! like the desktop UI does. Responses serialise core's own types (their
//! JSON is camelCase); the `ToSchema` mirrors in [`crate::schema`] describe
//! them for the spec.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::{Instant, UNIX_EPOCH};

use axum::Extension;
use axum::Json;
use axum::extract::{ConnectInfo, DefaultBodyLimit, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use ndp_core::{
    CoreHandle, CurrentOutput, LibraryState, NowPlaying, OutputCommand, OutputInfo, PlaybackState,
    PlayerCommand, PlaylistCommand, QueueCommand, QueueState, RemoteCommand, Reply, SongCommand,
};
use ndp_library::{AlbumSort, AlbumSortKey, ItemFilter, SearchKind};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio::task::spawn_blocking;
use utoipa::{IntoParams, IntoResponses, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::auth::{self, SharedScopes};
use crate::error::{ApiError, ApiJson, ApiPath, ApiQuery};
use crate::pairing::{Attempt, PairingState, Verdict};
use crate::schema::{self, Problem};

/// Shared by every handler.
#[derive(Clone)]
pub(crate) struct AppState {
    pub(crate) core: CoreHandle,
    pub(crate) pairing: Arc<PairingState>,
    pub(crate) desktop: schema::DesktopInfo,
    pub(crate) scopes: SharedScopes,
}

/// Scopes a token can hold.
pub const SCOPES: [&str; 3] = ["control", "library:read", "playlists:write"];

const ALL_SCOPES: [&str; 3] = SCOPES;

// ---- shared error responses --------------------------------------------------------------

/// 401 and 403 of every authenticated route.
#[derive(IntoResponses)]
#[allow(dead_code)]
pub(crate) enum AuthErrors {
    /// The token is missing, unknown or revoked. Re-pair.
    #[response(status = 401, content_type = "application/problem+json")]
    Unauthorized(#[to_schema] Problem),
    /// The token lacks the scope this route needs.
    #[response(status = 403, content_type = "application/problem+json")]
    Forbidden(#[to_schema] Problem),
}

/// Errors that core commands can produce.
#[derive(IntoResponses)]
#[allow(dead_code)]
pub(crate) enum CoreErrors {
    /// The request values are wrong (bad index, volume out of range, ...).
    #[response(status = 422, content_type = "application/problem+json")]
    Invalid(#[to_schema] Problem),
    /// The song, album, playlist or queue entry does not exist.
    #[response(status = 404, content_type = "application/problem+json")]
    NotFound(#[to_schema] Problem),
    /// The desktop is not signed in to its Navidrome server.
    #[response(status = 409, content_type = "application/problem+json")]
    NotConnected(#[to_schema] Problem),
    /// The desktop or its server does not offer this.
    #[response(status = 501, content_type = "application/problem+json")]
    Unavailable(#[to_schema] Problem),
    /// The desktop could not reach its Navidrome server, or the server
    /// rejected the desktop's own credentials (type `serverAuth`; this is
    /// *not* a problem with the phone's token).
    #[response(status = 502, content_type = "application/problem+json")]
    Upstream(#[to_schema] Problem),
}

// ---- helpers -----------------------------------------------------------------------------

async fn run(core: &CoreHandle, cmd: impl Into<ndp_core::Command>) -> Result<Reply, ApiError> {
    Ok(core.send(cmd).await?)
}

async fn blocking<T: Send + 'static>(
    f: impl FnOnce() -> Result<T, ndp_library::Error> + Send + 'static,
) -> Result<T, ApiError> {
    spawn_blocking(f)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .map_err(ApiError::from)
}

fn no_content() -> StatusCode {
    StatusCode::NO_CONTENT
}

/// Library routes answer `libraryNotLoaded` until the desktop's first load
/// finishes, so an empty session catalog is not mistaken for an empty library.
fn ensure_library_loaded(core: &CoreHandle) -> Result<(), ApiError> {
    if core.snapshot().library.loaded_at.is_none() {
        return Err(ApiError::library_not_loaded());
    }
    Ok(())
}

impl TryFrom<schema::QueueSource> for ndp_core::QueueSource {
    type Error = ApiError;

    fn try_from(s: schema::QueueSource) -> Result<Self, ApiError> {
        use schema::QueueSource as S;
        Ok(match s {
            S::Album { id } => Self::Album { id },
            S::Playlist { id } => Self::Playlist { id },
            S::SmartPlaylist { id } => Self::SmartPlaylist { id },
            S::Artist { id } => Self::Artist { id },
            S::Songs { ids, name } => {
                if ids.is_empty() || ids.len() > 5000 {
                    return Err(ApiError::invalid("`ids` needs 1 to 5000 song ids"));
                }
                Self::Songs { ids, name }
            }
        })
    }
}

// ---- server ------------------------------------------------------------------------------

/// What this desktop supports.
#[utoipa::path(
    get, path = "/remote/v1/capabilities", tag = "server", operation_id = "getCapabilities",
    security(()),
    responses((status = 200, description = "Capabilities.", body = schema::Capabilities))
)]
pub(crate) async fn capabilities(State(st): State<AppState>) -> Json<schema::Capabilities> {
    let _ = &st.core;
    Json(schema::Capabilities {
        api_version: 1,
        app_version: env!("CARGO_PKG_VERSION").to_owned(),
        desktop: st.desktop.clone(),
        scopes: ALL_SCOPES.iter().map(|s| (*s).to_owned()).collect(),
        features: schema::Features {
            lyrics: true,
            smart_playlists_read_only: true,
            smart_playlist_editing: true,
            outputs: true,
            artwork: true,
            events: true,
        },
    })
}

/// The OpenAPI document of this API.
#[utoipa::path(
    get, path = "/remote/v1/openapi.json", tag = "server", operation_id = "getOpenApi",
    security(()),
    responses((status = 200, description = "This document.", content_type = "application/json",
        body = Object))
)]
pub(crate) async fn openapi_json() -> Response {
    (
        [(header::CONTENT_TYPE, "application/json")],
        crate::openapi::spec_json(),
    )
        .into_response()
}

// ---- pairing -------------------------------------------------------------------------------

/// Trades a one-time code (or a proof of it) for a device token.
///
/// **QR path:** send `code` over the TLS connection pinned to the
/// fingerprint from the QR code. **Typed-code path:** send `nonce` and
/// `proof = hex(HMAC-SHA256(key = code, msg = fingerprint_hex || nonce))`,
/// where `fingerprint_hex` is the lower-case hex SHA-256 of the certificate
/// the phone saw. The QR text is
/// `segue://pair?h=<host>&a=<ip:port,...>&fp=<sha256 hex>&c=<code>&n=<name>`
/// (values percent-encoded).
///
/// Codes have six digits, last two minutes, work once, and are replaced after
/// five wrong attempts. At most ten requests per minute per address are
/// served; beyond that the answer is 429 with `Retry-After`.
#[utoipa::path(
    post, path = "/remote/v1/pair", tag = "pairing", operation_id = "pair",
    security(()),
    request_body = schema::PairRequest,
    responses(
        (status = 200, description = "Paired. The token is shown only once.", body = schema::PairResponse),
        (status = 401, description = "Wrong, expired or used code or proof.",
            content_type = "application/problem+json", body = Problem),
        (status = 422, description = "The request is malformed.",
            content_type = "application/problem+json", body = Problem),
        (status = 429, description = "Too many attempts.",
            content_type = "application/problem+json", body = Problem,
            headers(("Retry-After" = u64, description = "Seconds to wait."))),
    )
)]
pub(crate) async fn pair(
    State(st): State<AppState>,
    peer: Option<Extension<ConnectInfo<SocketAddr>>>,
    ApiJson(req): ApiJson<schema::PairRequest>,
) -> Result<Json<schema::PairResponse>, ApiError> {
    let ip = peer.map_or(IpAddr::V4(Ipv4Addr::LOCALHOST), |p| (p.0).0.ip());
    st.pairing
        .rate_limit(ip, Instant::now())
        .map_err(ApiError::rate_limited)?;
    let name = req.device_name.trim();
    if name.is_empty() || name.chars().count() > 64 || name.chars().any(char::is_control) {
        return Err(ApiError::invalid(
            "`deviceName` must be 1 to 64 characters without control characters",
        ));
    }
    let attempt = match (&req.code, &req.proof, &req.nonce) {
        (Some(code), None, None) => Attempt::Code(code),
        (None, Some(proof), Some(nonce)) => {
            if !(8..=128).contains(&nonce.chars().count()) {
                return Err(ApiError::invalid("`nonce` must be 8 to 128 characters"));
            }
            Attempt::Proof { proof, nonce }
        }
        _ => {
            return Err(ApiError::invalid(
                "send either `code`, or `proof` together with `nonce`",
            ));
        }
    };
    if st.pairing.verify(&attempt, Instant::now()) != Verdict::Accepted {
        return Err(ApiError::pairing_failed());
    }
    let token = auth::new_token();
    let scopes: Vec<String> = SCOPES.iter().map(|s| (*s).to_owned()).collect();
    let reply = run(
        &st.core,
        RemoteCommand::AddDevice(ndp_core::NewDevice {
            name: name.to_owned(),
            token_hash: auth::token_hash(&token),
            scopes,
        }),
    )
    .await?;
    let Reply::Device(device) = reply else {
        return Err(ApiError::internal("core did not return the new device"));
    };
    tracing::info!(device = %device.name, "phone paired");
    Ok(Json(schema::PairResponse {
        token,
        device_id: device.id,
        scopes: device.scopes,
        desktop: st.desktop.clone(),
    }))
}

// ---- state ---------------------------------------------------------------------------------

/// A [`ndp_core::Snapshot`] as the phone sees it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SnapshotBody<'a> {
    pub seq: u64,
    pub playback: &'a PlaybackState,
    pub now_playing: &'a NowPlaying,
    pub queue: &'a QueueState,
    pub library: &'a LibraryState,
    pub server_connected: bool,
}

pub(crate) fn snapshot_json(core: &CoreHandle) -> Result<serde_json::Value, serde_json::Error> {
    let s = core.snapshot();
    serde_json::to_value(SnapshotBody {
        seq: s.seq,
        playback: &s.playback,
        now_playing: &s.now_playing,
        queue: &s.queue,
        library: &s.library,
        server_connected: s.account.connected().is_some(),
    })
}

/// The whole state at one sequence number.
#[utoipa::path(
    get, path = "/remote/v1/state", tag = "state", operation_id = "getState",
    security(("bearerAuth" = ["control"])),
    responses((status = 200, description = "The snapshot.", body = schema::Snapshot), AuthErrors)
)]
pub(crate) async fn get_state(
    State(st): State<AppState>,
) -> Result<Json<serde_json::Value>, ApiError> {
    snapshot_json(&st.core)
        .map(Json)
        .map_err(|e| ApiError::internal(e.to_string()))
}

// ---- player --------------------------------------------------------------------------------

macro_rules! transport {
    ($fn:ident, $path:literal, $id:literal, $cmd:expr, $doc:literal) => {
        #[doc = $doc]
        #[utoipa::path(
                            post, path = $path, tag = "player", operation_id = $id,
                            security(("bearerAuth" = ["control"])),
                            responses((status = 204, description = "Done."), AuthErrors, CoreErrors)
                        )]
        pub(crate) async fn $fn(State(st): State<AppState>) -> Result<StatusCode, ApiError> {
            run(&st.core, $cmd).await?;
            Ok(no_content())
        }
    };
}

transport!(
    player_play,
    "/remote/v1/player/play",
    "play",
    PlayerCommand::Play,
    "Starts or resumes playback."
);
transport!(
    player_pause,
    "/remote/v1/player/pause",
    "pause",
    PlayerCommand::Pause,
    "Pauses."
);
transport!(
    player_toggle,
    "/remote/v1/player/toggle",
    "togglePlayback",
    PlayerCommand::Toggle,
    "Plays when paused or stopped, pauses when playing."
);
transport!(
    player_next,
    "/remote/v1/player/next",
    "next",
    PlayerCommand::Next,
    "Goes to the next queue entry."
);
transport!(
    player_previous,
    "/remote/v1/player/previous",
    "previous",
    PlayerCommand::Previous,
    "Restarts the track after 3 seconds, otherwise goes to the previous entry."
);

/// Seeks within the current track.
#[utoipa::path(
    post, path = "/remote/v1/player/seek", tag = "player", operation_id = "seek",
    security(("bearerAuth" = ["control"])),
    request_body = schema::SeekRequest,
    responses((status = 204, description = "Done."), AuthErrors, CoreErrors)
)]
pub(crate) async fn player_seek(
    State(st): State<AppState>,
    ApiJson(body): ApiJson<schema::SeekRequest>,
) -> Result<StatusCode, ApiError> {
    run(
        &st.core,
        PlayerCommand::Seek {
            position_ms: body.position_ms,
        },
    )
    .await?;
    Ok(no_content())
}

/// Sets the volume of the desktop's player.
#[utoipa::path(
    put, path = "/remote/v1/player/volume", tag = "player", operation_id = "setVolume",
    security(("bearerAuth" = ["control"])),
    request_body = schema::VolumeRequest,
    responses((status = 204, description = "Done."), AuthErrors, CoreErrors)
)]
pub(crate) async fn player_volume(
    State(st): State<AppState>,
    ApiJson(body): ApiJson<schema::VolumeRequest>,
) -> Result<StatusCode, ApiError> {
    run(
        &st.core,
        PlayerCommand::SetVolume {
            volume: body.volume,
        },
    )
    .await?;
    Ok(no_content())
}

/// Sets shuffle and/or repeat.
#[utoipa::path(
    put, path = "/remote/v1/player/mode", tag = "player", operation_id = "setMode",
    security(("bearerAuth" = ["control"])),
    request_body = schema::ModeRequest,
    responses((status = 204, description = "Done."), AuthErrors, CoreErrors)
)]
pub(crate) async fn player_mode(
    State(st): State<AppState>,
    ApiJson(body): ApiJson<schema::ModeRequest>,
) -> Result<StatusCode, ApiError> {
    if body.shuffle.is_none() && body.repeat.is_none() {
        return Err(ApiError::invalid("set `shuffle`, `repeat` or both"));
    }
    if let Some(enabled) = body.shuffle {
        run(&st.core, PlayerCommand::SetShuffle { enabled }).await?;
    }
    if let Some(mode) = body.repeat {
        let mode = match mode {
            schema::RepeatMode::Off => ndp_core::RepeatMode::Off,
            schema::RepeatMode::All => ndp_core::RepeatMode::All,
            schema::RepeatMode::One => ndp_core::RepeatMode::One,
        };
        run(&st.core, PlayerCommand::SetRepeat { mode }).await?;
    }
    Ok(no_content())
}

// ---- queue ---------------------------------------------------------------------------------

/// The queue.
#[utoipa::path(
    get, path = "/remote/v1/queue", tag = "queue", operation_id = "getQueue",
    security(("bearerAuth" = ["control"])),
    responses((status = 200, description = "The queue.", body = schema::QueueState), AuthErrors)
)]
pub(crate) async fn get_queue(State(st): State<AppState>) -> Json<serde_json::Value> {
    Json(serde_json::to_value(&*st.core.snapshot().queue).unwrap_or_default())
}

/// Adds songs after the current entry or at the end.
#[utoipa::path(
    post, path = "/remote/v1/queue/items", tag = "queue", operation_id = "addToQueue",
    security(("bearerAuth" = ["control"])),
    request_body = schema::AddToQueueRequest,
    responses((status = 204, description = "Added."), AuthErrors, CoreErrors)
)]
pub(crate) async fn queue_add(
    State(st): State<AppState>,
    ApiJson(body): ApiJson<schema::AddToQueueRequest>,
) -> Result<StatusCode, ApiError> {
    let source = body.source.try_into()?;
    let cmd = match body.position {
        schema::QueuePosition::Next => QueueCommand::AddNext { source },
        schema::QueuePosition::Last => QueueCommand::AddLast { source },
    };
    run(&st.core, cmd).await?;
    Ok(no_content())
}

/// Removes the queue entry at `index`.
#[utoipa::path(
    delete, path = "/remote/v1/queue/items/{index}", tag = "queue", operation_id = "removeFromQueue",
    security(("bearerAuth" = ["control"])),
    params(("index" = usize, Path, description = "Natural-order index of the entry.")),
    responses((status = 204, description = "Removed."), AuthErrors, CoreErrors)
)]
pub(crate) async fn queue_remove(
    State(st): State<AppState>,
    ApiPath(index): ApiPath<usize>,
) -> Result<StatusCode, ApiError> {
    run(&st.core, QueueCommand::Remove { index }).await?;
    Ok(no_content())
}

/// Empties the queue and stops playback.
#[utoipa::path(
    delete, path = "/remote/v1/queue/items", tag = "queue", operation_id = "clearQueue",
    security(("bearerAuth" = ["control"])),
    responses((status = 204, description = "Cleared."), AuthErrors, CoreErrors)
)]
pub(crate) async fn queue_clear(State(st): State<AppState>) -> Result<StatusCode, ApiError> {
    run(&st.core, QueueCommand::Clear).await?;
    Ok(no_content())
}

/// Moves a queue entry.
#[utoipa::path(
    post, path = "/remote/v1/queue/move", tag = "queue", operation_id = "moveInQueue",
    security(("bearerAuth" = ["control"])),
    request_body = schema::MoveRequest,
    responses((status = 204, description = "Moved."), AuthErrors, CoreErrors)
)]
pub(crate) async fn queue_move(
    State(st): State<AppState>,
    ApiJson(body): ApiJson<schema::MoveRequest>,
) -> Result<StatusCode, ApiError> {
    run(
        &st.core,
        QueueCommand::Move {
            from: body.from,
            to: body.to,
        },
    )
    .await?;
    Ok(no_content())
}

/// Replaces the queue with an album, playlist, smart playlist, artist or
/// list of songs and (by default) starts playing at `startIndex`.
#[utoipa::path(
    post, path = "/remote/v1/queue/replace", tag = "queue", operation_id = "replaceQueue",
    security(("bearerAuth" = ["control"])),
    request_body = schema::ReplaceQueueRequest,
    responses((status = 204, description = "Replaced."), AuthErrors, CoreErrors)
)]
pub(crate) async fn queue_replace(
    State(st): State<AppState>,
    ApiJson(body): ApiJson<schema::ReplaceQueueRequest>,
) -> Result<StatusCode, ApiError> {
    let source = body.source.try_into()?;
    run(
        &st.core,
        QueueCommand::Replace {
            source,
            start_index: body.start_index.unwrap_or(0),
            play: body.play.unwrap_or(true),
        },
    )
    .await?;
    Ok(no_content())
}

/// Plays the queue entry at `index`.
#[utoipa::path(
    post, path = "/remote/v1/queue/jump", tag = "queue", operation_id = "jumpInQueue",
    security(("bearerAuth" = ["control"])),
    request_body = schema::JumpRequest,
    responses((status = 204, description = "Jumped."), AuthErrors, CoreErrors)
)]
pub(crate) async fn queue_jump(
    State(st): State<AppState>,
    ApiJson(body): ApiJson<schema::JumpRequest>,
) -> Result<StatusCode, ApiError> {
    run(&st.core, QueueCommand::JumpTo { index: body.index }).await?;
    Ok(no_content())
}

// ---- library -------------------------------------------------------------------------------

/// Which groups to search. Open enum on the response side only: unknown
/// request values are rejected with 422.
#[derive(Debug, Clone, Copy, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) enum SearchGroup {
    /// Every group.
    #[default]
    All,
    /// Songs only.
    Songs,
    /// Albums only.
    Albums,
    /// Artists only.
    Artists,
    /// Playlists only.
    Playlists,
}

/// Query of `GET /library/search`.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub(crate) struct SearchQuery {
    /// The text to search for.
    q: String,
    /// Which groups to search; default `all`.
    kind: Option<SearchGroup>,
    /// Maximum hits per group, 1 to 100; default 20.
    limit: Option<u32>,
}

/// Searches the desktop's loaded library. Answers `libraryNotLoaded` (409)
/// until the first load finishes.
#[utoipa::path(
    get, path = "/remote/v1/library/search", tag = "library", operation_id = "search",
    security(("bearerAuth" = ["library:read"])),
    params(SearchQuery),
    responses((status = 200, description = "Hits by group, best first.", body = schema::SearchResponse),
        AuthErrors, CoreErrors)
)]
pub(crate) async fn library_search(
    State(st): State<AppState>,
    ApiQuery(q): ApiQuery<SearchQuery>,
) -> Result<Json<serde_json::Value>, ApiError> {
    ensure_library_loaded(&st.core)?;
    let limit = q.limit.unwrap_or(20).clamp(1, 100);
    let kind = match q.kind.unwrap_or_default() {
        SearchGroup::All => SearchKind::All,
        SearchGroup::Songs => SearchKind::Songs,
        SearchGroup::Albums => SearchKind::Albums,
        SearchGroup::Artists => SearchKind::Artists,
        SearchGroup::Playlists => SearchKind::Playlists,
    };
    let library = st.core.library();
    let filter = st.core.library_filter();
    let text = q.q;
    let found = blocking(move || library.search(&text, &filter, kind, limit)).await?;
    Ok(Json(serde_json::json!({
        "songs": found.songs.iter().map(ndp_core::SongInfo::from).collect::<Vec<_>>(),
        "albums": found.albums.iter().map(ndp_core::AlbumInfo::from).collect::<Vec<_>>(),
        "artists": found.artists.iter().map(ndp_core::ArtistInfo::from).collect::<Vec<_>>(),
        "playlists": found.playlists.iter().map(ndp_core::PlaylistInfo::from).collect::<Vec<_>>(),
    })))
}

/// How to sort albums.
#[derive(Debug, Clone, Copy, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) enum AlbumSortParam {
    /// Newest first by default: the "recently added" list.
    #[default]
    RecentlyAdded,
    /// By title.
    Title,
    /// By year.
    Year,
    /// By artist.
    Artist,
}

/// Sort direction.
#[derive(Debug, Clone, Copy, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) enum OrderParam {
    /// Ascending.
    Asc,
    /// Descending.
    Desc,
}

/// Query of `GET /library/albums`.
#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
#[into_params(parameter_in = Query)]
pub(crate) struct AlbumsQuery {
    /// Page start; default 0.
    offset: Option<u32>,
    /// Page size, 1 to 200; default 50.
    limit: Option<u32>,
    /// Sort key; default `recentlyAdded`.
    sort: Option<AlbumSortParam>,
    /// Direction; default `desc` for `recentlyAdded`, otherwise `asc`.
    order: Option<OrderParam>,
    /// Only this genre.
    genre: Option<String>,
}

/// Query of `GET /library/artists`.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub(crate) struct PageQuery {
    /// Page start; default 0.
    offset: Option<u32>,
    /// Page size, 1 to 200; default 50.
    limit: Option<u32>,
}

#[derive(Serialize)]
struct Page<T> {
    items: Vec<T>,
    total: u64,
    offset: u32,
    limit: u32,
}

/// A page of albums, newest first by default.
#[utoipa::path(
    get, path = "/remote/v1/library/albums", tag = "library", operation_id = "listAlbums",
    security(("bearerAuth" = ["library:read"])),
    params(AlbumsQuery),
    responses((status = 200, description = "One page.", body = schema::AlbumPage), AuthErrors, CoreErrors)
)]
pub(crate) async fn library_albums(
    State(st): State<AppState>,
    ApiQuery(q): ApiQuery<AlbumsQuery>,
) -> Result<Json<impl Serialize>, ApiError> {
    ensure_library_loaded(&st.core)?;
    let offset = q.offset.unwrap_or(0);
    let limit = q.limit.unwrap_or(50).clamp(1, 200);
    let key = match q.sort.unwrap_or_default() {
        AlbumSortParam::RecentlyAdded => AlbumSortKey::RecentlyAdded,
        AlbumSortParam::Title => AlbumSortKey::Title,
        AlbumSortParam::Year => AlbumSortKey::Year,
        AlbumSortParam::Artist => AlbumSortKey::Artist,
    };
    let descending = match q.order {
        Some(OrderParam::Asc) => false,
        Some(OrderParam::Desc) => true,
        None => key == AlbumSortKey::RecentlyAdded,
    };
    let item_filter = ItemFilter {
        genre: q.genre,
        ..ItemFilter::default()
    };
    let library = st.core.library();
    let filter = st.core.library_filter();
    let (rows, total) = blocking(move || {
        let sort = AlbumSort { key, descending };
        let rows = library.albums(&filter, &item_filter, sort, offset, limit)?;
        let total = library.count_albums(&filter, &item_filter)?;
        Ok((rows, total))
    })
    .await?;
    Ok(Json(Page {
        items: rows.iter().map(ndp_core::AlbumInfo::from).collect(),
        total: total.max(0) as u64,
        offset,
        limit,
    }))
}

#[derive(Serialize)]
struct AlbumDetailBody {
    album: ndp_core::AlbumInfo,
    songs: Vec<ndp_core::SongInfo>,
}

/// One album and its songs.
#[utoipa::path(
    get, path = "/remote/v1/library/albums/{id}", tag = "library", operation_id = "getAlbum",
    security(("bearerAuth" = ["library:read"])),
    params(("id" = String, Path, description = "Album id.")),
    responses((status = 200, description = "The album.", body = schema::AlbumDetail), AuthErrors, CoreErrors)
)]
pub(crate) async fn library_album(
    State(st): State<AppState>,
    ApiPath(id): ApiPath<String>,
) -> Result<Json<impl Serialize>, ApiError> {
    ensure_library_loaded(&st.core)?;
    let library = st.core.library();
    let wanted = id.clone();
    let found = blocking(move || library.album_with_songs(&wanted)).await?;
    let (album, songs) = found.ok_or_else(|| ApiError::not_found(format!("album {id}")))?;
    Ok(Json(AlbumDetailBody {
        album: (&album).into(),
        songs: songs.iter().map(Into::into).collect(),
    }))
}

/// A page of artists by name.
#[utoipa::path(
    get, path = "/remote/v1/library/artists", tag = "library", operation_id = "listArtists",
    security(("bearerAuth" = ["library:read"])),
    params(PageQuery),
    responses((status = 200, description = "One page.", body = schema::ArtistPage), AuthErrors, CoreErrors)
)]
pub(crate) async fn library_artists(
    State(st): State<AppState>,
    ApiQuery(q): ApiQuery<PageQuery>,
) -> Result<Json<impl Serialize>, ApiError> {
    ensure_library_loaded(&st.core)?;
    let offset = q.offset.unwrap_or(0);
    let limit = q.limit.unwrap_or(50).clamp(1, 200);
    let library = st.core.library();
    let filter = st.core.library_filter();
    let all = blocking(move || library.artists(&filter)).await?;
    let total = all.len() as u64;
    let items = all
        .iter()
        .skip(offset as usize)
        .take(limit as usize)
        .map(ndp_core::ArtistInfo::from)
        .collect();
    Ok(Json(Page {
        items,
        total,
        offset,
        limit,
    }))
}

#[derive(Serialize)]
struct ArtistDetailBody {
    artist: ndp_core::ArtistInfo,
    albums: Vec<ndp_core::AlbumInfo>,
}

/// One artist and their albums.
#[utoipa::path(
    get, path = "/remote/v1/library/artists/{id}", tag = "library", operation_id = "getArtist",
    security(("bearerAuth" = ["library:read"])),
    params(("id" = String, Path, description = "Artist id.")),
    responses((status = 200, description = "The artist.", body = schema::ArtistDetail), AuthErrors, CoreErrors)
)]
pub(crate) async fn library_artist(
    State(st): State<AppState>,
    ApiPath(id): ApiPath<String>,
) -> Result<Json<impl Serialize>, ApiError> {
    ensure_library_loaded(&st.core)?;
    let library = st.core.library();
    let filter = st.core.library_filter();
    let wanted = id.clone();
    let (artists, albums) = blocking(move || {
        Ok((
            library.artists(&filter)?,
            library.artist_albums(&wanted, &filter)?,
        ))
    })
    .await?;
    let artist = artists
        .iter()
        .find(|a| a.id == id)
        .ok_or_else(|| ApiError::not_found(format!("artist {id}")))?;
    Ok(Json(ArtistDetailBody {
        artist: artist.into(),
        albums: albums.iter().map(Into::into).collect(),
    }))
}

// ---- playlists -----------------------------------------------------------------------------

/// All playlists by name.
#[utoipa::path(
    get, path = "/remote/v1/playlists", tag = "playlists", operation_id = "listPlaylists",
    security(("bearerAuth" = ["library:read"])),
    responses((status = 200, description = "The playlists.", body = schema::PlaylistList), AuthErrors, CoreErrors)
)]
pub(crate) async fn playlists(
    State(st): State<AppState>,
) -> Result<Json<serde_json::Value>, ApiError> {
    ensure_library_loaded(&st.core)?;
    let library = st.core.library();
    let rows = blocking(move || library.playlists()).await?;
    Ok(Json(serde_json::json!({
        "items": rows.iter().map(ndp_core::PlaylistInfo::from).collect::<Vec<_>>()
    })))
}

#[derive(Serialize)]
struct PlaylistDetailBody {
    playlist: ndp_core::PlaylistInfo,
    songs: Vec<ndp_core::SongInfo>,
    smart: bool,
    rules: Option<serde_json::Value>,
}

/// The rules of a smart playlist, read from Navidrome through core. `None`
/// for a regular playlist or when the desktop cannot reach the server.
async fn playlist_rules(core: &CoreHandle, id: &str) -> Option<serde_json::Value> {
    core.playlist_rules(id).await
}

/// One playlist and its songs. Smart playlists include their rules JSON when
/// the desktop can read them (see `features.smartPlaylistsReadOnly`).
#[utoipa::path(
    get, path = "/remote/v1/playlists/{id}", tag = "playlists", operation_id = "getPlaylist",
    security(("bearerAuth" = ["library:read"])),
    params(("id" = String, Path, description = "Playlist id.")),
    responses((status = 200, description = "The playlist.", body = schema::PlaylistDetail), AuthErrors, CoreErrors)
)]
pub(crate) async fn playlist(
    State(st): State<AppState>,
    ApiPath(id): ApiPath<String>,
) -> Result<Json<impl Serialize>, ApiError> {
    ensure_library_loaded(&st.core)?;
    let library = st.core.library();
    let wanted = id.clone();
    let (rows, songs) =
        blocking(move || Ok((library.playlists()?, library.playlist_songs(&wanted)?))).await?;
    let row = rows
        .iter()
        .find(|p| p.id == id)
        .ok_or_else(|| ApiError::not_found(format!("playlist {id}")))?;
    let rules = playlist_rules(&st.core, &id).await;
    Ok(Json(PlaylistDetailBody {
        playlist: row.into(),
        songs: songs.iter().map(Into::into).collect(),
        smart: rules.is_some(),
        rules,
    }))
}

// ---- smart playlist editing ----------------------------------------------------------------

fn value_type_name(t: ndp_smart::ValueType) -> &'static str {
    use ndp_smart::ValueType as T;
    match t {
        T::Text => "text",
        T::Number => "number",
        T::Date => "date",
        T::Boolean => "boolean",
        T::Rating => "rating",
        T::Playlist => "playlist",
    }
}

fn smart_catalog() -> schema::SmartCatalog {
    use ndp_smart::{KnownField, ValueType, operators_for, templates};
    let fields = KnownField::ALL
        .iter()
        .map(|f| {
            let info = f.info();
            schema::SmartField {
                name: info.name.to_owned(),
                label: info.label.to_owned(),
                group: info.group.label().to_owned(),
                value_type: value_type_name(info.value_type).to_owned(),
            }
        })
        .collect();
    let operators = [
        ValueType::Text,
        ValueType::Number,
        ValueType::Date,
        ValueType::Boolean,
        ValueType::Rating,
        ValueType::Playlist,
    ]
    .into_iter()
    .map(|t| {
        (
            value_type_name(t).to_owned(),
            operators_for(t)
                .iter()
                .map(|op| op.as_str().to_owned())
                .collect(),
        )
    })
    .collect();
    let template = |id: &str, name: &str, c: ndp_smart::Criteria| schema::SmartTemplate {
        id: id.to_owned(),
        name: name.to_owned(),
        criteria: c.to_value(),
    };
    schema::SmartCatalog {
        fields,
        operators,
        templates: vec![
            template(
                "recentlyAdded",
                "Recently added",
                templates::recently_added(),
            ),
            template("neverPlayed", "Never played", templates::never_played()),
            template("topRated", "Top rated", templates::top_rated()),
            template(
                "forgottenFavourites",
                "Forgotten favourites",
                templates::forgotten_favourites(),
            ),
        ],
    }
}

/// Parses submitted rules and lists what is wrong with them. Rules the phone
/// cannot edit (unknown operators, unrecognised nodes) are kept as they are,
/// so they are not errors here.
fn parse_criteria(value: serde_json::Value) -> Result<ndp_smart::Criteria, ApiError> {
    let criteria = ndp_smart::Criteria::from_value(value).map_err(|e| {
        ApiError::invalid_rules(vec![schema::ProblemIssue {
            path: "$".into(),
            message: e.to_string(),
        }])
    })?;
    let issues: Vec<schema::ProblemIssue> = criteria
        .validate()
        .into_iter()
        .filter(|i| {
            !i.message.starts_with("unknown operator")
                && !i.message.starts_with("not a recognisable")
        })
        .map(|i| schema::ProblemIssue {
            path: i.path,
            message: i.message,
        })
        .collect();
    if issues.is_empty() {
        Ok(criteria)
    } else {
        Err(ApiError::invalid_rules(issues))
    }
}

/// Playlist writes go through the server's native API; when that is missing
/// the phone is told so in a way it can explain.
async fn run_playlist_write(core: &CoreHandle, cmd: PlaylistCommand) -> Result<Reply, ApiError> {
    core.send(cmd).await.map_err(|e| match e {
        ndp_core::CoreError::Unavailable(detail) => ApiError::native_api_unavailable(detail),
        other => other.into(),
    })
}

/// The fields, operators and templates of the smart playlist editor.
#[utoipa::path(
    get, path = "/remote/v1/smart/fields", tag = "playlists", operation_id = "getSmartFields",
    security(("bearerAuth" = ["library:read"])),
    responses((status = 200, description = "The catalog.", body = schema::SmartCatalog), AuthErrors)
)]
pub(crate) async fn smart_fields() -> Json<schema::SmartCatalog> {
    Json(smart_catalog())
}

/// Evaluates rules against the desktop's copy of the library: how many songs
/// match and the first 50. Rules that cannot be evaluated locally (for
/// example fields only the server knows) answer 422 with problem type
/// `previewUnavailable`.
#[utoipa::path(
    post, path = "/remote/v1/smart/preview", tag = "playlists", operation_id = "previewSmart",
    security(("bearerAuth" = ["library:read"])),
    request_body = schema::SmartPreviewRequest,
    responses((status = 200, description = "The matches.", body = schema::SmartPreview),
        AuthErrors, CoreErrors)
)]
pub(crate) async fn smart_preview(
    State(st): State<AppState>,
    ApiJson(body): ApiJson<schema::SmartPreviewRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    // Rules matched against an unloaded library would report 0 songs.
    ensure_library_loaded(&st.core)?;
    let criteria = ndp_smart::Criteria::from_value(body.criteria).map_err(|e| {
        ApiError::invalid_rules(vec![schema::ProblemIssue {
            path: "$".into(),
            message: e.to_string(),
        }])
    })?;
    let core = st.core.clone();
    let preview = spawn_blocking(move || core.smart_preview(&criteria, 50))
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .map_err(|e| match e {
            ndp_core::CoreError::Invalid(detail) => ApiError::preview_unavailable(detail),
            other => other.into(),
        })?;
    Ok(Json(serde_json::json!({
        "count": preview.count,
        "songs": preview.songs,
    })))
}

/// Creates a smart playlist on the desktop's server.
#[utoipa::path(
    post, path = "/remote/v1/playlists", tag = "playlists", operation_id = "createSmartPlaylist",
    security(("bearerAuth" = ["playlists:write"])),
    request_body = schema::CreateSmartPlaylist,
    responses((status = 201, description = "Created.", body = schema::CreatedPlaylist),
        AuthErrors, CoreErrors)
)]
pub(crate) async fn playlist_create(
    State(st): State<AppState>,
    ApiJson(body): ApiJson<schema::CreateSmartPlaylist>,
) -> Result<(StatusCode, Json<schema::CreatedPlaylist>), ApiError> {
    let name = body.name.trim().to_owned();
    if name.is_empty() {
        return Err(ApiError::invalid("`name` must not be empty"));
    }
    let criteria = parse_criteria(body.criteria)?;
    let reply = run_playlist_write(
        &st.core,
        PlaylistCommand::CreateSmart {
            name,
            comment: body.comment.unwrap_or_default(),
            public: body.public,
            criteria: Box::new(criteria),
        },
    )
    .await?;
    match reply {
        Reply::Id(id) => Ok((StatusCode::CREATED, Json(schema::CreatedPlaylist { id }))),
        _ => Err(ApiError::internal("core did not return the new id")),
    }
}

/// Changes a smart playlist. Only the fields that are present change.
#[utoipa::path(
    put, path = "/remote/v1/playlists/{id}", tag = "playlists", operation_id = "updateSmartPlaylist",
    security(("bearerAuth" = ["playlists:write"])),
    params(("id" = String, Path, description = "Playlist id.")),
    request_body = schema::UpdateSmartPlaylist,
    responses((status = 204, description = "Saved."), AuthErrors, CoreErrors)
)]
pub(crate) async fn playlist_update(
    State(st): State<AppState>,
    ApiPath(id): ApiPath<String>,
    ApiJson(body): ApiJson<schema::UpdateSmartPlaylist>,
) -> Result<StatusCode, ApiError> {
    if body.name.is_none()
        && body.comment.is_none()
        && body.public.is_none()
        && body.criteria.is_none()
    {
        return Err(ApiError::invalid("nothing to change"));
    }
    let name = body.name.map(|n| n.trim().to_owned());
    if name.as_deref() == Some("") {
        return Err(ApiError::invalid("`name` must not be empty"));
    }
    let criteria = body.criteria.map(parse_criteria).transpose()?;
    run_playlist_write(
        &st.core,
        PlaylistCommand::UpdateSmart {
            id,
            name,
            comment: body.comment,
            public: body.public,
            criteria: criteria.map(Box::new),
        },
    )
    .await?;
    Ok(no_content())
}

/// Deletes a playlist of either kind.
#[utoipa::path(
    delete, path = "/remote/v1/playlists/{id}", tag = "playlists", operation_id = "deletePlaylist",
    security(("bearerAuth" = ["playlists:write"])),
    params(("id" = String, Path, description = "Playlist id.")),
    responses((status = 204, description = "Deleted."), AuthErrors, CoreErrors)
)]
pub(crate) async fn playlist_delete(
    State(st): State<AppState>,
    ApiPath(id): ApiPath<String>,
) -> Result<StatusCode, ApiError> {
    run_playlist_write(&st.core, PlaylistCommand::Delete { id }).await?;
    Ok(no_content())
}

// ---- songs ---------------------------------------------------------------------------------

/// Lyrics of a song, synced when the server has timestamps.
#[utoipa::path(
    get, path = "/remote/v1/songs/{id}/lyrics", tag = "songs", operation_id = "getLyrics",
    security(("bearerAuth" = ["library:read"])),
    params(("id" = String, Path, description = "Song id.")),
    responses((status = 200, description = "The lyrics.", body = schema::Lyrics),
        AuthErrors, CoreErrors)
)]
pub(crate) async fn song_lyrics(
    State(st): State<AppState>,
    ApiPath(id): ApiPath<String>,
) -> Result<Json<ndp_core::Lyrics>, ApiError> {
    st.core
        .lyrics(&id)
        .await
        .map(Json)
        .ok_or_else(|| ApiError::not_found(format!("lyrics for song {id}")))
}

/// Loves or unloves a song. The desktop passes it on to Navidrome.
#[utoipa::path(
    post, path = "/remote/v1/songs/{id}/love", tag = "songs", operation_id = "loveSong",
    security(("bearerAuth" = ["control"])),
    params(("id" = String, Path, description = "Song id.")),
    request_body = schema::LoveRequest,
    responses((status = 204, description = "Done."), AuthErrors, CoreErrors)
)]
pub(crate) async fn song_love(
    State(st): State<AppState>,
    ApiPath(song_id): ApiPath<String>,
    ApiJson(body): ApiJson<schema::LoveRequest>,
) -> Result<StatusCode, ApiError> {
    let cmd = if body.loved {
        SongCommand::Love { song_id }
    } else {
        SongCommand::Unlove { song_id }
    };
    run(&st.core, cmd).await?;
    Ok(no_content())
}

/// Rates a song, 0 to 5 (0 clears). The desktop passes it on to Navidrome.
#[utoipa::path(
    put, path = "/remote/v1/songs/{id}/rating", tag = "songs", operation_id = "rateSong",
    security(("bearerAuth" = ["control"])),
    params(("id" = String, Path, description = "Song id.")),
    request_body = schema::RatingRequest,
    responses((status = 204, description = "Done."), AuthErrors, CoreErrors)
)]
pub(crate) async fn song_rating(
    State(st): State<AppState>,
    ApiPath(song_id): ApiPath<String>,
    ApiJson(body): ApiJson<schema::RatingRequest>,
) -> Result<StatusCode, ApiError> {
    run(
        &st.core,
        SongCommand::Rate {
            song_id,
            rating: body.rating,
        },
    )
    .await?;
    Ok(no_content())
}

// ---- artwork -------------------------------------------------------------------------------

/// Query of `GET /artwork/{id}`.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub(crate) struct ArtworkQuery {
    /// Longest edge in pixels (16 to 4096). Omit or 0 for the original.
    size: Option<u32>,
}

fn valid_cover_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && !id.contains("..")
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b':'))
}

fn sniff(bytes: &[u8]) -> &'static str {
    match bytes {
        [0x89, b'P', b'N', b'G', ..] => "image/png",
        [0xff, 0xd8, ..] => "image/jpeg",
        [b'G', b'I', b'F', ..] => "image/gif",
        [
            b'R',
            b'I',
            b'F',
            b'F',
            _,
            _,
            _,
            _,
            b'W',
            b'E',
            b'B',
            b'P',
            ..,
        ] => "image/webp",
        _ => "application/octet-stream",
    }
}

/// Cover art from the desktop's disk cache, resized to `size`.
/// Cacheable: `Cache-Control` and `ETag` are set, and `If-None-Match` gets a 304.
#[utoipa::path(
    get, path = "/remote/v1/artwork/{id}", tag = "artwork", operation_id = "getArtwork",
    security(("bearerAuth" = ["control"]), ("bearerAuth" = ["library:read"])),
    params(("id" = String, Path, description = "Cover id from a song, album or artist."), ArtworkQuery),
    responses(
        (status = 200, description = "Image bytes.",
            content((Vec<u8> = "image/jpeg"), (Vec<u8> = "image/png"), (Vec<u8> = "image/webp")),
            headers(("ETag" = String, description = "Entity tag."),
                    ("Cache-Control" = String, description = "Private, one day."))),
        (status = 304, description = "Not modified."),
        AuthErrors, CoreErrors
    )
)]
pub(crate) async fn artwork(
    State(st): State<AppState>,
    ApiPath(id): ApiPath<String>,
    ApiQuery(q): ApiQuery<ArtworkQuery>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    if !valid_cover_id(&id) {
        return Err(ApiError::invalid("bad cover id"));
    }
    let size = q.size.unwrap_or(0);
    if size != 0 && !(16..=4096).contains(&size) {
        return Err(ApiError::invalid("`size` must be 0 or 16 to 4096"));
    }
    let path = st.core.artwork().cover_path(&id, size).await?;
    let meta = tokio::fs::metadata(&path)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;
    let mtime = meta
        .modified()
        .ok()
        .and_then(|m| m.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_nanos());
    let tag = hex::encode(&Sha256::digest(format!("{id}|{size}|{}|{mtime}", meta.len()))[..12]);
    let etag = format!("\"{tag}\"");
    let cache = HeaderValue::from_static("private, max-age=86400");
    let etag_value = HeaderValue::from_str(&etag).map_err(|e| ApiError::internal(e.to_string()))?;
    let fresh = headers
        .get(header::IF_NONE_MATCH)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| {
            v.split(',')
                .any(|t| t.trim().trim_start_matches("W/") == etag || t.trim() == "*")
        });
    if fresh {
        let mut res = StatusCode::NOT_MODIFIED.into_response();
        res.headers_mut().insert(header::ETAG, etag_value);
        res.headers_mut().insert(header::CACHE_CONTROL, cache);
        return Ok(res);
    }
    let bytes = tokio::fs::read(&path)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;
    let mut res = bytes.clone().into_response();
    let h = res.headers_mut();
    h.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static(sniff(&bytes)),
    );
    h.insert(header::ETAG, etag_value);
    h.insert(header::CACHE_CONTROL, cache);
    Ok(res)
}

// ---- outputs -------------------------------------------------------------------------------

#[derive(Serialize)]
struct OutputsBody {
    current: CurrentOutput,
    devices: Vec<OutputInfo>,
}

/// The audio devices of the desktop and the selected one.
#[utoipa::path(
    get, path = "/remote/v1/outputs", tag = "outputs", operation_id = "listOutputs",
    security(("bearerAuth" = ["control"])),
    responses((status = 200, description = "The outputs.", body = schema::OutputsResponse), AuthErrors, CoreErrors)
)]
pub(crate) async fn outputs(State(st): State<AppState>) -> Result<Json<impl Serialize>, ApiError> {
    let core = st.core.clone();
    let devices = spawn_blocking(move || core.outputs())
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;
    let current = st.core.snapshot().playback.output.clone();
    Ok(Json(OutputsBody { current, devices }))
}

/// Switches the desktop's audio device; `null` selects the system default.
#[utoipa::path(
    put, path = "/remote/v1/outputs/current", tag = "outputs", operation_id = "selectOutput",
    security(("bearerAuth" = ["control"])),
    request_body = schema::SelectOutputRequest,
    responses((status = 204, description = "Switched."), AuthErrors, CoreErrors)
)]
pub(crate) async fn output_select(
    State(st): State<AppState>,
    ApiJson(body): ApiJson<schema::SelectOutputRequest>,
) -> Result<StatusCode, ApiError> {
    run(
        &st.core,
        OutputCommand::Select {
            device: body.device,
        },
    )
    .await?;
    Ok(no_content())
}

// ---- router --------------------------------------------------------------------------------

/// The routes with their OpenAPI operations. The spec comes from here, so a
/// route cannot exist without its documentation.
pub(crate) fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::with_openapi(crate::openapi::base())
        .routes(routes!(capabilities))
        .routes(routes!(openapi_json))
        .routes(routes!(pair))
        .routes(routes!(get_state))
        .routes(routes!(player_play))
        .routes(routes!(player_pause))
        .routes(routes!(player_toggle))
        .routes(routes!(player_next))
        .routes(routes!(player_previous))
        .routes(routes!(player_seek))
        .routes(routes!(player_volume))
        .routes(routes!(player_mode))
        .routes(routes!(get_queue))
        .routes(routes!(queue_add, queue_clear))
        .routes(routes!(queue_remove))
        .routes(routes!(queue_move))
        .routes(routes!(queue_replace))
        .routes(routes!(queue_jump))
        .routes(routes!(library_search))
        .routes(routes!(library_albums))
        .routes(routes!(library_album))
        .routes(routes!(library_artists))
        .routes(routes!(library_artist))
        .routes(routes!(playlists, playlist_create))
        .routes(routes!(playlist, playlist_update, playlist_delete))
        .routes(routes!(smart_fields))
        .routes(routes!(smart_preview))
        .routes(routes!(song_lyrics))
        .routes(routes!(song_love))
        .routes(routes!(song_rating))
        .routes(routes!(artwork))
        .routes(routes!(outputs))
        .routes(routes!(output_select))
        .routes(routes!(crate::events::events))
}

/// A problem+json 404 for unknown paths.
async fn not_found() -> ApiError {
    ApiError::not_found("no such route")
}

/// A problem+json 405.
async fn method_not_allowed() -> Response {
    let mut res = ApiError::bad_request("method not allowed for this route").into_response();
    *res.status_mut() = StatusCode::METHOD_NOT_ALLOWED;
    res
}

/// Builds the full router: routes, authentication, body limit and fallbacks.
pub(crate) fn router(state: AppState) -> axum::Router {
    let (router, _) = routes().split_for_parts();
    router
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            auth::authorize,
        ))
        .fallback(not_found)
        .method_not_allowed_fallback(method_not_allowed)
        .layer(DefaultBodyLimit::max(1 << 20))
        .with_state(state)
}
