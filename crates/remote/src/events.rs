//! `GET /remote/v1/events`: the events WebSocket.
//!
//! # Protocol
//!
//! Every message is a JSON text frame, `{ "seq", "type", "data" }`; see
//! [`crate::schema::WsMessage`].
//!
//! 1. Connect with the device token (`Authorization` header, or `?token=`).
//! 2. With `?since=<seq>`: if core still holds every event after `seq`, they
//!    are sent one by one, oldest first, **without** a snapshot (nothing is
//!    sent when there are none). Otherwise, and without `since`, the first
//!    message is `{"seq", "type": "snapshot", "data": Snapshot}`.
//! 3. Then each new event is forwarded as it happens.
//!
//! Only `playback`, `nowPlaying`, `queue` and `library` events are forwarded.
//! Core's `account`, `settings`, `remote` and `error` events are internal (they
//! carry server URLs and the paired-device list) and are dropped, so `seq`
//! values the phone sees have gaps. Track the last `seq` and pass it as
//! `since` on reconnect.
//!
//! If a client reads too slowly and the server's broadcast buffer overflows,
//! the server sends a fresh `snapshot` and continues from there.
//!
//! The server pings every 20 seconds (WebSocket ping frames). When the token
//! is revoked the server closes the socket with code 4401 and reason
//! `token revoked`.

use std::time::Duration;

use axum::extract::State;
use axum::extract::ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade};
use axum::response::Response;
use axum::{Extension, extract::ws::rejection::WebSocketUpgradeRejection};
use ndp_core::{Event, RemoteCommand, SeqEvent};
use serde::Deserialize;
use tokio::sync::broadcast::error::RecvError;
use utoipa::IntoParams;

use crate::api::{AppState, AuthErrors, snapshot_json};
use crate::auth::AuthedDevice;
use crate::error::{ApiError, ApiQuery};

/// Seconds between pings.
pub const PING_EVERY: Duration = Duration::from_secs(20);
const SEND_TIMEOUT: Duration = Duration::from_secs(10);
/// Close code sent when the token was revoked.
pub const CLOSE_REVOKED: u16 = 4401;

/// Query of the events route.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub(crate) struct EventsQuery {
    /// Replay events after this sequence number.
    since: Option<u64>,
    /// The device token, for clients that cannot set an `Authorization`
    /// header. Handled before this extractor; listed for the spec.
    #[allow(dead_code)]
    token: Option<String>,
}

/// Opens the events WebSocket. See the crate documentation of the events
/// module for the protocol. A plain HTTP request gets 400.
#[utoipa::path(
    get, path = "/remote/v1/events", tag = "events", operation_id = "connectEvents",
    security(("bearerAuth" = ["control"]), ("tokenQuery" = ["control"])),
    params(EventsQuery),
    responses(
        (status = 101, description = "Switching protocols. Messages are `WsMessage` JSON text frames."),
        (status = 400, description = "Not a WebSocket upgrade request.",
            content_type = "application/problem+json", body = crate::schema::Problem),
        AuthErrors,
    )
)]
pub(crate) async fn events(
    State(st): State<AppState>,
    Extension(device): Extension<AuthedDevice>,
    ApiQuery(q): ApiQuery<EventsQuery>,
    upgrade: Result<WebSocketUpgrade, WebSocketUpgradeRejection>,
) -> Result<Response, ApiError> {
    let ws = upgrade.map_err(|e| ApiError::bad_request(e.to_string()))?;
    Ok(ws.on_upgrade(move |socket| session(st, device, q.since, socket)))
}

fn forwarded(event: &Event) -> bool {
    matches!(
        event,
        Event::Playback(_) | Event::NowPlaying(_) | Event::Queue { .. } | Event::Library(_)
    )
}

async fn send(socket: &mut WebSocket, text: String) -> bool {
    matches!(
        tokio::time::timeout(SEND_TIMEOUT, socket.send(Message::Text(text.into()))).await,
        Ok(Ok(()))
    )
}

/// Sends a snapshot message; returns its sequence number.
async fn send_snapshot(st: &AppState, socket: &mut WebSocket) -> Option<u64> {
    let data = snapshot_json(&st.core).ok()?;
    let seq = data.get("seq").and_then(serde_json::Value::as_u64)?;
    let text = serde_json::json!({ "seq": seq, "type": "snapshot", "data": data }).to_string();
    send(socket, text).await.then_some(seq)
}

fn still_valid(st: &AppState, device: &AuthedDevice) -> bool {
    st.core
        .find_device_by_token_hash(&device.token_hash)
        .is_some_and(|d| d.id == device.info.id)
}

async fn close_revoked(socket: &mut WebSocket) {
    let _ = socket
        .send(Message::Close(Some(CloseFrame {
            code: CLOSE_REVOKED,
            reason: "token revoked".into(),
        })))
        .await;
}

async fn session(st: AppState, device: AuthedDevice, since: Option<u64>, mut socket: WebSocket) {
    // Subscribe first, then read history: anything in between arrives twice
    // and is skipped by its sequence number.
    let mut rx = st.core.subscribe();
    let mut last = match since.map(|s| (s, st.core.events_since(s))) {
        Some((s, Ok(missed))) => {
            let mut last = s;
            for ev in missed {
                last = last.max(ev.seq);
                if forwarded(&ev.event)
                    && let Ok(text) = serde_json::to_string(&ev)
                    && !send(&mut socket, text).await
                {
                    return;
                }
            }
            last
        }
        _ => match send_snapshot(&st, &mut socket).await {
            Some(seq) => seq,
            None => return,
        },
    };
    let mut ping = tokio::time::interval_at(tokio::time::Instant::now() + PING_EVERY, PING_EVERY);
    loop {
        tokio::select! {
            received = rx.recv() => match received {
                Ok(SeqEvent { seq, .. }) if seq <= last => {}
                Ok(ev) => {
                    last = ev.seq;
                    if matches!(ev.event, Event::Remote(_)) && !still_valid(&st, &device) {
                        close_revoked(&mut socket).await;
                        return;
                    }
                    if forwarded(&ev.event)
                        && let Ok(text) = serde_json::to_string(&ev)
                        && !send(&mut socket, text).await
                    {
                        return;
                    }
                }
                Err(RecvError::Lagged(skipped)) => {
                    tracing::debug!(skipped, "events client lagged; sending a snapshot");
                    match send_snapshot(&st, &mut socket).await {
                        Some(seq) => last = last.max(seq),
                        None => return,
                    }
                }
                Err(RecvError::Closed) => return,
            },
            _ = ping.tick() => {
                if !still_valid(&st, &device) {
                    close_revoked(&mut socket).await;
                    return;
                }
                st.core.dispatch(RemoteCommand::TouchDevice { id: device.info.id.clone() });
                let sent = tokio::time::timeout(
                    SEND_TIMEOUT,
                    socket.send(Message::Ping(Vec::new().into())),
                )
                .await;
                if !matches!(sent, Ok(Ok(()))) {
                    return;
                }
            }
            incoming = socket.recv() => match incoming {
                None | Some(Err(_) | Ok(Message::Close(_))) => return,
                Some(Ok(_)) => {}
            },
        }
    }
}
