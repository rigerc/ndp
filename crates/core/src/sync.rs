//! Sync orchestration: run the library syncer against the connected server
//! and publish progress.
//!
//! R2 replaces this engine with [`crate::load`]. The module stays compiled
//! until R2b removes it, so it may be unused.

#![allow(dead_code)]

use std::cell::Cell;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ndp_library::{CatalogSource, SyncMode, SyncPhase, SyncProgress};

use crate::catalog::NavidromeCatalog;
use crate::command::SyncKind;
use crate::ctx::{Ctx, LAST_SYNC_KEY};
use crate::error::{CoreError, Result};
use crate::events::LibraryEvent;
use crate::state::SyncStatus;

/// How often a connected core syncs incrementally.
pub(crate) const SYNC_INTERVAL: Duration = Duration::from_secs(15 * 60);
/// Progress events are sent at most this often.
const PROGRESS_EVERY: Duration = Duration::from_millis(250);

fn phase_name(phase: SyncPhase) -> &'static str {
    match phase {
        SyncPhase::Libraries => "libraries",
        SyncPhase::Albums => "albums",
        SyncPhase::Songs => "songs",
        SyncPhase::Prune => "prune",
        SyncPhase::Playlists => "playlists",
        SyncPhase::Finished => "finished",
    }
}

fn mode_name(mode: SyncMode) -> &'static str {
    match mode {
        SyncMode::Full => "full",
        SyncMode::Incremental => "incremental",
    }
}

/// The mode a first connect should use: full when nothing was ever synced.
pub(crate) fn default_kind(ctx: &Ctx) -> SyncKind {
    match ctx.library.state_get(LAST_SYNC_KEY) {
        Ok(Some(_)) => SyncKind::Incremental,
        _ => SyncKind::Full,
    }
}

/// Runs one sync and waits for it. Returns at once when one is running.
pub(crate) async fn run(ctx: &Arc<Ctx>, kind: SyncKind) -> Result<()> {
    let session = ctx.require_session()?;
    let Ok(_guard) = ctx.load_lock.try_lock() else {
        return Ok(());
    };
    let mode = match kind {
        SyncKind::Full => SyncMode::Full,
        SyncKind::Incremental => SyncMode::Incremental,
    };
    ctx.hub.emit_library(LibraryEvent::SyncStarted {
        mode: mode_name(mode).into(),
    });
    ctx.hub.update_library(|s| {
        s.error = None;
        s.sync = SyncStatus::Syncing {
            phase: "libraries".into(),
            done: 0,
            total: None,
            mode: mode_name(mode).into(),
        };
    });

    let worker = ctx.clone();
    let result = tokio::task::spawn_blocking(move || {
        let catalog = NavidromeCatalog::new(session, worker.rt.clone());
        let last_emit = Cell::new(Instant::now() - PROGRESS_EVERY);
        let last_phase = Cell::new(None);
        let progress = |p: SyncProgress| {
            let name = phase_name(p.phase);
            worker.hub.update_library(|s| {
                s.sync = SyncStatus::Syncing {
                    phase: name.into(),
                    done: p.done,
                    total: p.total,
                    mode: mode_name(mode).into(),
                };
            });
            let phase_changed = last_phase.replace(Some(p.phase)) != Some(p.phase);
            if phase_changed || last_emit.get().elapsed() >= PROGRESS_EVERY {
                last_emit.set(Instant::now());
                worker.hub.emit_library(LibraryEvent::SyncProgress {
                    phase: name.into(),
                    done: p.done,
                    total: p.total,
                });
            }
        };
        let report = worker.syncer.run(
            &worker.library,
            &catalog as &dyn CatalogSource,
            mode,
            &progress,
        )?;
        Ok::<_, ndp_library::Error>(report)
    })
    .await
    .map_err(CoreError::internal)?;

    match result {
        Ok(report) => {
            ctx.refresh_library_state();
            ctx.hub.update_library(|s| {
                s.sync = SyncStatus::Idle;
                s.error = None;
            });
            ctx.hub.emit_library(LibraryEvent::SyncFinished {
                ok: true,
                mode: mode_name(report.mode).into(),
                songs: report.songs,
                albums: report.albums,
                pruned: report.pruned,
                error: None,
            });
            ctx.hub.emit_library(LibraryEvent::PlaylistsChanged);
            Ok(())
        }
        Err(error) => {
            let error = CoreError::from(error);
            let cancelled = matches!(&error, CoreError::Internal(m) if m.contains("cancelled"));
            ctx.refresh_library_state();
            ctx.hub.update_library(|s| {
                s.sync = SyncStatus::Idle;
                s.error = (!cancelled).then(|| error.to_string());
            });
            ctx.hub.emit_library(LibraryEvent::SyncFinished {
                ok: false,
                mode: mode_name(mode).into(),
                songs: 0,
                albums: 0,
                pruned: 0,
                error: Some(error.to_string()),
            });
            Err(error)
        }
    }
}

/// Replaces the local playlists with the server's and announces the change.
pub(crate) async fn refresh_playlists(ctx: &Arc<Ctx>) -> Result<()> {
    let session = ctx.require_session()?;
    let worker = ctx.clone();
    tokio::task::spawn_blocking(move || -> Result<()> {
        let catalog = NavidromeCatalog::new(session, worker.rt.clone());
        let playlists = catalog
            .playlists()
            .map_err(|e| CoreError::Network(e.to_string()))?;
        worker.library.replace_playlists(&playlists)?;
        worker.refresh_library_state();
        Ok(())
    })
    .await
    .map_err(CoreError::internal)??;
    ctx.hub.emit_library(LibraryEvent::PlaylistsChanged);
    Ok(())
}

/// True while a failed sync's back-off still holds.
fn backing_off(ctx: &Ctx) -> bool {
    let until = ctx
        .library
        .state_get(ndp_library::BACKOFF_UNTIL)
        .ok()
        .flatten();
    let now = ctx.library.now().ok();
    match (until, now) {
        (Some(until), Some(now)) => !until.is_empty() && until > now,
        _ => false,
    }
}

/// Syncs incrementally every [`SYNC_INTERVAL`] while connected.
pub(crate) async fn periodic(ctx: Arc<Ctx>) {
    let mut ticker = tokio::time::interval(SYNC_INTERVAL);
    ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    ticker.tick().await; // The first tick is immediate; connecting syncs by itself.
    loop {
        tokio::select! {
            _ = ticker.tick() => {}
            _ = ctx.shutdown_wake.notified() => return,
        }
        if ctx.shutting_down.load(std::sync::atomic::Ordering::Acquire) {
            return;
        }
        if backing_off(&ctx) {
            tracing::debug!("sync back-off still holds; skipping this tick");
            continue;
        }
        if ctx.session().is_some()
            && let Err(error) = run(&ctx, SyncKind::Incremental).await
        {
            tracing::debug!(%error, "periodic sync failed");
        }
    }
}
