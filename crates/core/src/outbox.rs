//! Delivers queued writes (scrobbles, stars, ratings) to the server.
//!
//! Local state is written first; the outbox holds what the server has yet to
//! hear. The worker flushes it in order. A network failure stops the flush and
//! backs off; a write the server rejects for good is dropped after a few
//! attempts so it cannot block the writes behind it.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use ndp_library::{OutboxEntry, outbox_kind};
use ndp_navidrome::subsonic::StarTarget;

use crate::ctx::Ctx;
use crate::error::CoreError;

const BATCH: u32 = 50;
const IDLE_POLL: Duration = Duration::from_secs(60);
const FIRST_BACKOFF: Duration = Duration::from_secs(2);
const MAX_BACKOFF: Duration = Duration::from_secs(300);
/// Attempts after which a write the server keeps refusing is dropped.
const MAX_ATTEMPTS: i64 = 5;

/// What one flush pass achieved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Flush {
    /// Nothing is waiting.
    Empty,
    /// There is no connection; try again after connecting.
    Offline,
    /// A transient failure; try again later.
    Retry,
    /// Everything seen was delivered; more may remain.
    More,
}

/// The worker loop.
pub(crate) async fn worker(ctx: Arc<Ctx>) {
    let mut backoff = FIRST_BACKOFF;
    loop {
        tokio::select! {
            _ = ctx.outbox_wake.notified() => {}
            _ = tokio::time::sleep(IDLE_POLL) => {}
            _ = ctx.shutdown_wake.notified() => return,
        }
        loop {
            if ctx.shutting_down.load(Ordering::Acquire) {
                return;
            }
            match flush_once(&ctx).await {
                Flush::More => {
                    backoff = FIRST_BACKOFF;
                }
                Flush::Empty | Flush::Offline => {
                    backoff = FIRST_BACKOFF;
                    break;
                }
                Flush::Retry => {
                    tokio::select! {
                        _ = tokio::time::sleep(backoff) => {}
                        _ = ctx.shutdown_wake.notified() => return,
                    }
                    backoff = (backoff * 2).min(MAX_BACKOFF);
                    // A new write or a reconnect cuts the wait short on the
                    // next loop turn through `outbox_wake`.
                }
            }
        }
    }
}

/// Delivers up to [`BATCH`] writes in order.
pub(crate) async fn flush_once(ctx: &Arc<Ctx>) -> Flush {
    let Some(session) = ctx.session() else {
        return Flush::Offline;
    };
    let library = ctx.library.clone();
    let entries = match tokio::task::spawn_blocking(move || library.outbox_peek(BATCH)).await {
        Ok(Ok(e)) => e,
        Ok(Err(error)) => {
            ctx.hub.emit_error(error.into());
            return Flush::Retry;
        }
        Err(_) => return Flush::Retry,
    };
    if entries.is_empty() {
        return Flush::Empty;
    }
    let count = entries.len();
    for entry in entries {
        match deliver(&session.server, &entry).await {
            Ok(()) => {
                ack(ctx, entry.id).await;
            }
            Err(error) => {
                if error.is_transient() || matches!(error, CoreError::Auth(_)) {
                    tracing::debug!(%error, kind = %entry.kind, "outbox delivery postponed");
                    return Flush::Retry;
                }
                let lib = ctx.library.clone();
                let id = entry.id;
                let attempts = tokio::task::spawn_blocking(move || lib.outbox_bump_attempts(id))
                    .await
                    .ok()
                    .and_then(Result::ok)
                    .unwrap_or(MAX_ATTEMPTS);
                if attempts >= MAX_ATTEMPTS || matches!(error, CoreError::NotFound(_)) {
                    tracing::warn!(%error, kind = %entry.kind, subject = ?entry.subject_id, "dropping outbox entry");
                    ack(ctx, entry.id).await;
                } else {
                    return Flush::Retry;
                }
            }
        }
    }
    if count < BATCH as usize {
        Flush::Empty
    } else {
        Flush::More
    }
}

async fn ack(ctx: &Arc<Ctx>, id: i64) {
    let lib = ctx.library.clone();
    let _ = tokio::task::spawn_blocking(move || lib.outbox_ack(id)).await;
    ctx.hub
        .update_library(|s| s.outbox_pending = s.outbox_pending.saturating_sub(1));
}

async fn deliver(server: &ndp_navidrome::Server, entry: &OutboxEntry) -> Result<(), CoreError> {
    let sub = server.subsonic();
    let subject = entry
        .subject_id
        .as_deref()
        .ok_or_else(|| CoreError::Invalid("outbox entry has no subject".into()))?;
    match entry.kind.as_str() {
        outbox_kind::SCROBBLE => {
            let time = entry.payload.get("timeMs").and_then(|v| v.as_u64());
            let submission = entry
                .payload
                .get("submission")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            sub.scrobble(subject, time, submission).await?;
        }
        outbox_kind::STAR => {
            let starred = entry
                .payload
                .get("starred")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            let target = [StarTarget::Song(subject.to_owned())];
            if starred {
                sub.star(&target).await?;
            } else {
                sub.unstar(&target).await?;
            }
        }
        outbox_kind::RATING => {
            let rating = entry
                .payload
                .get("rating")
                .and_then(|v| v.as_u64())
                .unwrap_or(0)
                .min(5) as u8;
            sub.set_rating(subject, rating).await?;
        }
        other => {
            tracing::warn!(kind = other, "unknown outbox kind, dropping");
        }
    }
    Ok(())
}
