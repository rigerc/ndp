//! Shared context handed to every worker task.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use ndp_library::{ArtworkCache, Library, LibraryFilter};
use tokio::sync::{Notify, mpsc};

use crate::controller::CtlMsg;
use crate::error::{CoreError, Result};
use crate::events::Hub;
use crate::secrets::SecretStore;
use crate::session::{self, Session, SessionSlot};
use crate::settings::PersistedSettings;
use crate::state::{
    AccountState, CountsInfo, CurrentOutput, DeviceInfo, LibraryInfo, LibraryState, PlaybackState,
    QueueState, RemoteState,
};

pub(crate) struct Ctx {
    pub config_dir: PathBuf,
    pub data_dir: PathBuf,
    pub device_name: String,
    pub hub: Hub,
    pub library: Arc<Library>,
    pub artwork: ArtworkCache,
    pub secrets: Arc<dyn SecretStore>,
    pub persisted: Mutex<PersistedSettings>,
    pub session: SessionSlot,
    pub player: mpsc::UnboundedSender<CtlMsg>,
    pub rt: tokio::runtime::Handle,
    /// Held for the length of one session load. A second load returns at once.
    pub load_lock: tokio::sync::Mutex<()>,
    /// Set to stop a running load between pages.
    pub load_cancel: AtomicBool,
    /// When the last successful load finished (ISO-8601 UTC), kept in memory.
    pub loaded_at: Mutex<Option<String>>,
    /// Plays that could not be scrobbled yet, oldest first.
    pub pending_scrobbles: Mutex<VecDeque<PendingScrobble>>,
    /// Held while pending plays are submitted, so only one flush runs.
    pub scrobble_flush: tokio::sync::Mutex<()>,
    /// Bumped whenever a connection attempt starts or the account changes, so
    /// older retry loops notice they are stale.
    pub account_epoch: AtomicU64,
    pub settings_dirty: AtomicBool,
    pub shutting_down: AtomicBool,
    pub shutdown_wake: Notify,
}

/// A finished play waiting to reach the server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PendingScrobble {
    pub song_id: String,
    /// When the play started, in Unix milliseconds.
    pub started_ms: i64,
}

pub(crate) struct CtxParts {
    pub config_dir: PathBuf,
    pub data_dir: PathBuf,
    pub device_name: String,
    pub library: Arc<Library>,
    pub artwork: ArtworkCache,
    pub secrets: Arc<dyn SecretStore>,
    pub persisted: PersistedSettings,
    pub player: mpsc::UnboundedSender<CtlMsg>,
    pub rt: tokio::runtime::Handle,
}

impl Ctx {
    pub fn new(parts: CtxParts) -> Arc<Self> {
        let s = &parts.persisted.settings;
        let playback = PlaybackState {
            volume: s.volume,
            shuffle: s.shuffle,
            repeat: s.repeat,
            output: CurrentOutput {
                device: s.output_device.clone(),
                name: None,
            },
            ..PlaybackState::default()
        };
        let library_state = LibraryState {
            filter: s.library_filter.clone(),
            ..LibraryState::default()
        };
        let account = match &s.account {
            Some(a) => AccountState::Connecting { url: a.url.clone() },
            None => AccountState::Disconnected,
        };
        let hub = Hub::new(
            playback,
            QueueState::default(),
            library_state,
            account,
            s.clone(),
            remote_state(&parts.persisted),
        );
        Arc::new(Self {
            config_dir: parts.config_dir,
            data_dir: parts.data_dir,
            device_name: parts.device_name,
            hub,
            library: parts.library,
            artwork: parts.artwork,
            secrets: parts.secrets,
            persisted: Mutex::new(parts.persisted),
            session: SessionSlot::default(),
            player: parts.player,
            rt: parts.rt,
            load_lock: tokio::sync::Mutex::new(()),
            load_cancel: AtomicBool::new(false),
            loaded_at: Mutex::new(None),
            pending_scrobbles: Mutex::new(VecDeque::new()),
            scrobble_flush: tokio::sync::Mutex::new(()),
            account_epoch: AtomicU64::new(0),
            settings_dirty: AtomicBool::new(false),
            shutting_down: AtomicBool::new(false),
            shutdown_wake: Notify::new(),
        })
    }

    // ---- session ---------------------------------------------------------

    pub fn session(&self) -> Option<Arc<Session>> {
        session::current(&self.session)
    }

    pub fn require_session(&self) -> Result<Arc<Session>> {
        self.session().ok_or(CoreError::NotConnected)
    }

    pub fn pending_scrobbles(&self) -> MutexGuard<'_, VecDeque<PendingScrobble>> {
        self.pending_scrobbles
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    // ---- settings --------------------------------------------------------

    fn persisted(&self) -> MutexGuard<'_, PersistedSettings> {
        self.persisted
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    pub fn settings(&self) -> crate::settings::Settings {
        self.persisted().settings.clone()
    }

    pub fn library_filter(&self) -> LibraryFilter {
        LibraryFilter {
            library_ids: self.persisted().settings.library_filter.clone(),
        }
    }

    /// Applies `f`, publishes the changed slices and schedules a save.
    pub fn update_settings<T>(self: &Arc<Self>, f: impl FnOnce(&mut PersistedSettings) -> T) -> T {
        let (out, settings, remote) = {
            let mut p = self.persisted();
            let out = f(&mut p);
            p.sanitize();
            (out, p.settings.clone(), remote_state(&p))
        };
        if *self.hub.settings() != settings {
            self.hub.publish_settings(settings);
        }
        if *self.hub.remote() != remote {
            self.hub.publish_remote(remote);
        }
        self.persist_soon();
        out
    }

    /// Writes the settings file after a short delay, coalescing bursts.
    pub fn persist_soon(self: &Arc<Self>) {
        if self.settings_dirty.swap(true, Ordering::AcqRel) {
            return;
        }
        let ctx = Arc::clone(self);
        self.rt.spawn(async move {
            tokio::time::sleep(Duration::from_millis(500)).await;
            if ctx.settings_dirty.load(Ordering::Acquire)
                && let Err(error) = ctx.flush_settings()
            {
                ctx.hub.emit_error(error);
            }
        });
    }

    /// Writes the settings file now.
    pub fn flush_settings(&self) -> Result<()> {
        self.settings_dirty.store(false, Ordering::Release);
        let snapshot = self.persisted().clone();
        snapshot.save(&self.config_dir)
    }

    // ---- library state ---------------------------------------------------

    /// When the last successful session load finished.
    pub fn loaded_at(&self) -> Option<String> {
        self.loaded_at
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Records when the session library was last filled.
    pub fn set_loaded_at(&self, value: Option<String>) {
        *self
            .loaded_at
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = value;
    }

    /// Re-reads libraries, counts and the load time.
    pub fn refresh_library_state(&self) {
        let filter = self.library_filter();
        let libraries = self.library.libraries().unwrap_or_default();
        let counts = self.library.counts(&filter).unwrap_or_default();
        let last = self.loaded_at();
        let filter_ids = filter.library_ids;
        self.hub.update_library(|s| {
            s.libraries = libraries
                .into_iter()
                .map(|l| LibraryInfo {
                    id: l.id,
                    name: l.name,
                })
                .collect();
            s.counts = CountsInfo {
                songs: counts.songs,
                albums: counts.albums,
                artists: counts.artists,
                playlists: counts.playlists,
            };
            s.loaded_at = last;
            s.filter = filter_ids;
        });
    }
}

pub(crate) fn remote_state(p: &PersistedSettings) -> RemoteState {
    RemoteState {
        enabled: p.settings.remote.enabled,
        port: p.settings.remote.port,
        devices: p.devices.iter().map(DeviceInfo::from).collect(),
    }
}
