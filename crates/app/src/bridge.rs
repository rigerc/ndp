//! The bridge between the core's state streams and GPUI.
//!
//! [`CoreModel`] is a GPUI entity that holds the [`CoreHandle`] and the latest `Arc` of
//! every state slice. Foreground tasks await the core's `watch` receivers and its event
//! broadcast (neither needs a Tokio context) and call `cx.notify()` when something
//! changes, so views just `observe` the model.
//!
//! * Playback position: core publishes an anchor, not ticks. Views compute the live
//!   position with [`CoreModel::position`] and redraw from [`PositionClock`], which
//!   notifies at most [`CLOCK_PERIOD`] apart (4 Hz) while audio plays.
//! * Library changes (sync finished, love/rating/play count, playlists, filter) bump
//!   [`CoreModel::library_rev`], which data views compare to decide when to re-query.
//! * Commands go through [`CoreHandle::dispatch`]; when the reply matters, a view uses
//!   [`CoreModel::send`], which runs the future on the GPUI executor.

use std::sync::Arc;
use std::time::Duration;

use gpui_kit::{App, AppContext as _, Context, Entity, Global, Task, WeakEntity};
use ndp_core::{
    AccountState, CoreError, CoreHandle, Event, LibraryEvent, LibraryState, NowPlaying, PlayStatus,
    PlaybackState, QueueState, RemoteState, Reply, Settings,
};
use tokio::sync::{broadcast, watch};

use crate::covers::Covers;
use crate::nav::Nav;
use crate::overlay::Overlay;
use crate::remote_host::RemoteHost;

/// The slowest position redraw rate: one notification every 250 ms.
pub const CLOCK_PERIOD: Duration = Duration::from_millis(250);

/// An entity that notifies at most every [`CLOCK_PERIOD`] while audio is playing.
/// Observe it from views that draw the playhead.
#[derive(Default)]
pub struct PositionClock {
    ticks: u64,
}

impl PositionClock {
    /// How many times the clock has ticked (changes with every notification).
    pub fn ticks(&self) -> u64 {
        self.ticks
    }
}

/// The latest state of the core, as GPUI entities see it.
pub struct CoreModel {
    core: CoreHandle,
    /// Transport state.
    pub playback: Arc<PlaybackState>,
    /// The current song.
    pub now_playing: Arc<NowPlaying>,
    /// The play queue.
    pub queue: Arc<QueueState>,
    /// Sync status, libraries and filter.
    pub library: Arc<LibraryState>,
    /// Server account state.
    pub account: Arc<AccountState>,
    /// User settings.
    pub settings: Arc<Settings>,
    /// Phone remote state.
    pub remote: Arc<RemoteState>,
    /// Bumped whenever library contents or the filter change.
    pub library_rev: u64,
    /// The latest error core reported, until dismissed.
    pub error: Option<String>,
    /// Ticks while playing; see [`PositionClock`].
    pub clock: Entity<PositionClock>,
    _tasks: Vec<Task<()>>,
}

impl CoreModel {
    /// Wrap `core` and start following it. Must run inside a GPUI context.
    pub fn new(core: CoreHandle, cx: &mut Context<Self>) -> Self {
        let snapshot = core.snapshot();
        let watchers = core.watchers();
        let clock = cx.new(|_| PositionClock::default());
        let tasks = vec![
            follow(watchers.playback, cx, |m, v| m.playback = v),
            follow(watchers.now_playing, cx, |m, v| m.now_playing = v),
            follow(watchers.queue, cx, |m, v| m.queue = v),
            follow(watchers.library, cx, |m, v| m.library = v),
            follow(watchers.account, cx, |m, v| m.account = v),
            follow(watchers.settings, cx, |m, v| m.settings = v),
            follow(watchers.remote, cx, |m, v| m.remote = v),
            follow_events(core.subscribe(), cx),
            run_clock(clock.downgrade(), cx),
        ];
        Self {
            core,
            playback: snapshot.playback,
            now_playing: snapshot.now_playing,
            queue: snapshot.queue,
            library: snapshot.library,
            account: snapshot.account,
            settings: snapshot.settings,
            remote: snapshot.remote,
            library_rev: 0,
            error: None,
            clock,
            _tasks: tasks,
        }
    }

    /// The core handle, for reads (`library()`, `artwork()`, `lyrics()`).
    pub fn core(&self) -> &CoreHandle {
        &self.core
    }

    /// Send a command and forget it. A failure arrives as [`CoreModel::error`].
    pub fn dispatch(&self, command: impl Into<ndp_core::Command>) {
        self.core.dispatch(command);
    }

    /// Send a command and call `done` with its reply on the GPUI thread. See
    /// [`send_command`].
    pub fn send<T: 'static>(
        &self,
        command: impl Into<ndp_core::Command>,
        cx: &mut Context<T>,
        done: impl FnOnce(&mut T, Result<Reply, CoreError>, &mut Context<T>) + 'static,
    ) {
        send_command(&self.core, command, cx, done);
    }

    /// The playback position right now, clamped to the track length.
    pub fn position(&self) -> Duration {
        let position = self.playback.position.position_now();
        match self.playback.duration_ms {
            Some(ms) => position.min(Duration::from_millis(ms)),
            None => position,
        }
    }

    /// Whether audio is advancing.
    pub fn is_playing(&self) -> bool {
        self.playback.status == PlayStatus::Playing
    }

    /// Hide the error banner.
    pub fn dismiss_error(&mut self, cx: &mut Context<Self>) {
        if self.error.take().is_some() {
            cx.notify();
        }
    }
}

/// Send `command` and call `done` with its reply on the GPUI thread, on the view `cx`
/// belongs to. The command is queued in core immediately; only the reply is awaited.
pub fn send_command<T: 'static>(
    core: &CoreHandle,
    command: impl Into<ndp_core::Command>,
    cx: &mut Context<T>,
    done: impl FnOnce(&mut T, Result<Reply, CoreError>, &mut Context<T>) + 'static,
) {
    let reply = core.send(command);
    cx.spawn(async move |this: WeakEntity<T>, cx| {
        let reply = reply.await;
        this.update(cx, |this, cx| done(this, reply, cx)).ok();
    })
    .detach();
}

/// Await `rx` and apply each new value to the model.
fn follow<T: Send + Sync + 'static>(
    mut rx: watch::Receiver<Arc<T>>,
    cx: &mut Context<CoreModel>,
    apply: impl Fn(&mut CoreModel, Arc<T>) + 'static,
) -> Task<()> {
    cx.spawn(async move |this, cx| {
        while rx.changed().await.is_ok() {
            let value = rx.borrow_and_update().clone();
            if this
                .update(cx, |model, cx| {
                    apply(model, value);
                    cx.notify();
                })
                .is_err()
            {
                break;
            }
        }
    })
}

/// Turn core events into `library_rev` bumps and error messages.
fn follow_events(
    mut rx: broadcast::Receiver<ndp_core::SeqEvent>,
    cx: &mut Context<CoreModel>,
) -> Task<()> {
    cx.spawn(async move |this, cx| {
        loop {
            let change = match rx.recv().await {
                Ok(seq_event) => match seq_event.event {
                    Event::Library(LibraryEvent::SyncProgress { .. }) => Change::None,
                    Event::Library(_) => Change::Library,
                    Event::Error(error) => Change::Error(error.to_string()),
                    _ => Change::None,
                },
                // Missed some events: assume the library changed.
                Err(broadcast::error::RecvError::Lagged(_)) => Change::Library,
                Err(broadcast::error::RecvError::Closed) => break,
            };
            if matches!(change, Change::None) {
                continue;
            }
            if this
                .update(cx, |model, cx| {
                    match change {
                        Change::Library => model.library_rev += 1,
                        Change::Error(message) => {
                            tracing::warn!(%message, "core reported an error");
                            model.error = Some(message);
                        }
                        Change::None => {}
                    }
                    cx.notify();
                })
                .is_err()
            {
                break;
            }
        }
    })
}

enum Change {
    None,
    Library,
    Error(String),
}

/// Tick the clock every [`CLOCK_PERIOD`] while audio plays.
fn run_clock(clock: WeakEntity<PositionClock>, cx: &mut Context<CoreModel>) -> Task<()> {
    cx.spawn(async move |this, cx| {
        loop {
            cx.background_executor().timer(CLOCK_PERIOD).await;
            let Ok(playing) = this.read_with(cx, |model, _| model.is_playing()) else {
                break;
            };
            if playing
                && clock
                    .update(cx, |clock, cx| {
                        clock.ticks += 1;
                        cx.notify();
                    })
                    .is_err()
            {
                break;
            }
        }
    })
}

/// The long-lived entities and handles every view uses. Stored as a GPUI global.
#[derive(Clone)]
pub struct Services {
    /// Core handle, for reads.
    pub core: CoreHandle,
    /// The state mirror.
    pub model: Entity<CoreModel>,
    /// The album-art cache.
    pub covers: Entity<Covers>,
    /// Route and search state.
    pub nav: Entity<Nav>,
    /// The right-click menu, the new-playlist dialog and confirmations.
    pub overlay: Entity<Overlay>,
    /// The phone remote server.
    pub remote: Entity<RemoteHost>,
}

impl Global for Services {}

impl Services {
    /// Create the model, the cover cache, the navigation state and the remote host, and
    /// install them as a global. `config_dir` is where the remote keeps its certificate.
    pub fn install(core: CoreHandle, config_dir: std::path::PathBuf, cx: &mut App) -> Self {
        let model = cx.new(|cx| CoreModel::new(core.clone(), cx));
        let covers = cx.new(|_| Covers::new(core.clone()));
        let nav = cx.new(|_| Nav::default());
        let remote = cx.new(|cx| RemoteHost::new(core.clone(), config_dir, model.clone(), cx));
        let overlay = cx.new(|_| Overlay::new(core.clone()));
        let services = Self {
            core,
            model,
            covers,
            nav,
            overlay,
            remote,
        };
        cx.set_global(services.clone());
        services
    }

    /// The installed services. Panics before [`Services::install`].
    pub fn get(cx: &App) -> Self {
        cx.global::<Self>().clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::TestAppContext;
    use ndp_audio::OutputSelection;
    use ndp_core::{Core, CoreConfig, MemorySecretStore, PlayerCommand, RepeatMode};

    fn start(dir: &std::path::Path) -> CoreHandle {
        Core::start(CoreConfig {
            config_dir: dir.join("config"),
            data_dir: dir.join("data"),
            cache_dir: dir.join("cache"),
            device_name: "test".into(),
            secrets: Arc::new(MemorySecretStore::new()),
            audio_output: OutputSelection::Null(ndp_audio::NullOutputConfig::default()),
        })
        .expect("core starts with the null output")
    }

    /// Run the executor until `done` holds or a few seconds pass.
    fn settle(cx: &mut TestAppContext, mut done: impl FnMut(&mut TestAppContext) -> bool) -> bool {
        cx.executor().allow_parking();
        for _ in 0..200 {
            cx.run_until_parked();
            if done(cx) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        false
    }

    #[gpui_kit::test]
    fn player_commands_reach_the_view_state(cx: &mut TestAppContext) {
        // The core runs real threads that wake the executor at any time, which
        // the deterministic scheduler only tolerates when parking is allowed
        // before the first `run_until_parked`.
        cx.executor().allow_parking();
        let dir = tempfile::tempdir().expect("temp dir");
        let core = start(dir.path());
        let model = cx.update(|cx| cx.new(|cx| CoreModel::new(core.clone(), cx)));

        // A view that counts how often the model notified it.
        let notified = cx.update(|cx| {
            let counter = Arc::new(std::sync::atomic::AtomicUsize::new(0));
            let seen = counter.clone();
            cx.observe(&model, move |_, _| {
                seen.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            })
            .detach();
            counter
        });

        // Toggle on an empty queue is accepted and leaves the player stopped.
        model.update(cx, |m, _| m.dispatch(PlayerCommand::Toggle));
        assert!(settle(cx, |_| true));
        assert_eq!(
            model.read_with(cx, |m, _| m.playback.status),
            PlayStatus::Stopped
        );

        // State changes made through commands show up in the model and notify views.
        model.update(cx, |m, _| {
            m.dispatch(PlayerCommand::SetShuffle { enabled: true });
            m.dispatch(PlayerCommand::SetRepeat {
                mode: RepeatMode::All,
            });
            m.dispatch(PlayerCommand::SetVolume { volume: 42 });
        });
        let reached = settle(cx, |cx| {
            model.read_with(cx, |m, _| {
                m.playback.shuffle
                    && m.playback.repeat == RepeatMode::All
                    && m.playback.volume == 42
            })
        });
        assert!(reached, "the model never saw the player commands");
        assert!(notified.load(std::sync::atomic::Ordering::SeqCst) > 0);

        // `send` awaits the reply on the GPUI executor.
        let replied = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let flag = replied.clone();
        model.update(cx, |m, cx| {
            m.send(PlayerCommand::Pause, cx, move |_, reply, _| {
                flag.store(reply.is_ok(), std::sync::atomic::Ordering::SeqCst);
            });
        });
        assert!(settle(cx, |_| replied.load(std::sync::atomic::Ordering::SeqCst)));
        core.shutdown();
    }
}
