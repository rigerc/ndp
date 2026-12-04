//! Events, the sequence-numbered ring buffer, and the hub that publishes
//! state slices and events together.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde::Serialize;
use tokio::sync::{broadcast, watch};

use crate::error::CoreError;
use crate::queue::QueuePatch;
use crate::settings::Settings;
use crate::state::{
    AccountState, LibraryState, NowPlaying, PlaybackState, QueueState, RemoteState, Snapshot,
    StateWatchers,
};

/// How many events the ring buffer keeps for replay.
pub const RING_CAPACITY: usize = 512;

/// A change in the library or its playlists.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum LibraryEvent {
    /// A sync began.
    #[serde(rename_all = "camelCase")]
    SyncStarted {
        /// `full` or `incremental`.
        mode: String,
    },
    /// A sync advanced. Rate-limited to a few per second.
    #[serde(rename_all = "camelCase")]
    SyncProgress {
        /// Current phase.
        phase: String,
        /// Items done in this phase.
        done: u64,
        /// Items expected, when known.
        total: Option<u64>,
    },
    /// A sync ended.
    #[serde(rename_all = "camelCase")]
    SyncFinished {
        /// Whether it succeeded.
        ok: bool,
        /// The mode that actually ran.
        mode: String,
        /// Songs written.
        songs: u64,
        /// Albums written.
        albums: u64,
        /// Songs marked missing.
        pruned: u64,
        /// The error message when it failed.
        error: Option<String>,
    },
    /// Playlists were created, changed or deleted.
    PlaylistsChanged,
    /// A song's rating, love or play count changed.
    #[serde(rename_all = "camelCase")]
    SongChanged {
        /// The song id.
        id: String,
    },
    /// The library filter changed.
    FilterChanged,
}

/// Something that happened. The slices in [`Snapshot`] hold the current
/// values; events say what changed, with the new value for small slices.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
pub enum Event {
    /// Playback state changed (play, pause, seek, track change, volume, mode).
    /// Never sent per tick.
    Playback(Arc<PlaybackState>),
    /// The current song changed or its data was updated.
    NowPlaying(Arc<NowPlaying>),
    /// The queue changed. `version` is the version after `patch`.
    Queue {
        /// Version after this change.
        version: u64,
        /// The change.
        patch: QueuePatch,
    },
    /// Library or playlist change.
    Library(LibraryEvent),
    /// The account state changed.
    Account(Arc<AccountState>),
    /// Settings changed.
    Settings(Arc<Settings>),
    /// Remote settings or the device list changed.
    Remote(Arc<RemoteState>),
    /// A background operation failed, or a fire-and-forget command failed.
    Error(CoreError),
}

/// An event with its sequence number. Sequence numbers start at 1 and rise by
/// one per event.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SeqEvent {
    /// Position in the event stream.
    pub seq: u64,
    /// The event.
    #[serde(flatten)]
    pub event: Event,
}

/// Returned by [`CoreHandle::events_since`](crate::CoreHandle::events_since)
/// when the asked-for events are no longer in the ring buffer. The client
/// should fetch a fresh [`Snapshot`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error, Serialize)]
#[serde(rename_all = "camelCase")]
#[error("events after {since} were dropped; the oldest kept is {oldest}")]
pub struct Gap {
    /// The sequence number the client asked to continue from.
    pub since: u64,
    /// The oldest sequence number still available (0 when the log is empty).
    pub oldest: u64,
}

/// A bounded log of the most recent events.
#[derive(Debug)]
pub struct EventLog {
    next_seq: u64,
    capacity: usize,
    ring: VecDeque<SeqEvent>,
}

impl EventLog {
    /// An empty log keeping at most `capacity` events.
    pub fn new(capacity: usize) -> Self {
        Self {
            next_seq: 1,
            capacity: capacity.max(1),
            ring: VecDeque::with_capacity(capacity.min(RING_CAPACITY)),
        }
    }

    /// Assigns the next sequence number and stores the event.
    pub fn push(&mut self, event: Event) -> SeqEvent {
        let ev = SeqEvent {
            seq: self.next_seq,
            event,
        };
        self.next_seq += 1;
        if self.ring.len() == self.capacity {
            self.ring.pop_front();
        }
        self.ring.push_back(ev.clone());
        ev
    }

    /// The sequence number of the most recent event (0 before any).
    pub fn last_seq(&self) -> u64 {
        self.next_seq - 1
    }

    /// The events with `seq > since`, oldest first.
    ///
    /// `since == 0` asks for everything, which succeeds only while nothing has
    /// been dropped. Asking for a sequence number from the future is a gap
    /// too: the client's state does not belong to this run.
    pub fn since(&self, since: u64) -> Result<Vec<SeqEvent>, Gap> {
        let last = self.last_seq();
        let oldest = self.ring.front().map_or(0, |e| e.seq);
        if since > last {
            return Err(Gap { since, oldest });
        }
        if since == last {
            return Ok(Vec::new());
        }
        // Events since+1 ..= last must all be present.
        if oldest > since + 1 {
            return Err(Gap { since, oldest });
        }
        Ok(self
            .ring
            .iter()
            .filter(|e| e.seq > since)
            .cloned()
            .collect())
    }
}

struct Senders {
    playback: watch::Sender<Arc<PlaybackState>>,
    now_playing: watch::Sender<Arc<NowPlaying>>,
    queue: watch::Sender<Arc<QueueState>>,
    library: watch::Sender<Arc<LibraryState>>,
    account: watch::Sender<Arc<AccountState>>,
    settings: watch::Sender<Arc<Settings>>,
    remote: watch::Sender<Arc<RemoteState>>,
}

/// Publishes state slices and events atomically: a [`Snapshot`] taken at
/// sequence `n` contains exactly the changes of events `1..=n`.
pub struct Hub {
    log: Mutex<EventLog>,
    broadcast: broadcast::Sender<SeqEvent>,
    senders: Senders,
    watchers: StateWatchers,
}

impl Hub {
    /// Creates a hub with default slices.
    pub fn new(
        playback: PlaybackState,
        queue: QueueState,
        library: LibraryState,
        account: AccountState,
        settings: Settings,
        remote: RemoteState,
    ) -> Self {
        let (playback_tx, playback_rx) = watch::channel(Arc::new(playback));
        let (now_playing_tx, now_playing_rx) = watch::channel(Arc::new(NowPlaying::default()));
        let (queue_tx, queue_rx) = watch::channel(Arc::new(queue));
        let (library_tx, library_rx) = watch::channel(Arc::new(library));
        let (account_tx, account_rx) = watch::channel(Arc::new(account));
        let (settings_tx, settings_rx) = watch::channel(Arc::new(settings));
        let (remote_tx, remote_rx) = watch::channel(Arc::new(remote));
        let (broadcast, _) = broadcast::channel(RING_CAPACITY);
        Self {
            log: Mutex::new(EventLog::new(RING_CAPACITY)),
            broadcast,
            senders: Senders {
                playback: playback_tx,
                now_playing: now_playing_tx,
                queue: queue_tx,
                library: library_tx,
                account: account_tx,
                settings: settings_tx,
                remote: remote_tx,
            },
            watchers: StateWatchers {
                playback: playback_rx,
                now_playing: now_playing_rx,
                queue: queue_rx,
                library: library_rx,
                account: account_rx,
                settings: settings_rx,
                remote: remote_rx,
            },
        }
    }

    fn lock(&self) -> MutexGuard<'_, EventLog> {
        self.log.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn emit_locked(&self, log: &mut EventLog, event: Event) {
        let ev = log.push(event);
        // No subscribers is fine.
        let _ = self.broadcast.send(ev);
    }

    /// The slice receivers.
    pub fn watchers(&self) -> StateWatchers {
        self.watchers.clone()
    }

    /// A receiver for new events.
    pub fn subscribe(&self) -> broadcast::Receiver<SeqEvent> {
        self.broadcast.subscribe()
    }

    /// See [`EventLog::since`].
    pub fn events_since(&self, since: u64) -> Result<Vec<SeqEvent>, Gap> {
        self.lock().since(since)
    }

    /// All slices and the sequence number they match.
    pub fn snapshot(&self) -> Snapshot {
        let log = self.lock();
        Snapshot {
            seq: log.last_seq(),
            playback: self.senders.playback.borrow().clone(),
            now_playing: self.senders.now_playing.borrow().clone(),
            queue: self.senders.queue.borrow().clone(),
            library: self.senders.library.borrow().clone(),
            account: self.senders.account.borrow().clone(),
            settings: self.senders.settings.borrow().clone(),
            remote: self.senders.remote.borrow().clone(),
        }
    }

    /// Emits an event that has no slice.
    pub fn emit(&self, event: Event) {
        let mut log = self.lock();
        self.emit_locked(&mut log, event);
    }

    /// Emits a library event.
    pub fn emit_library(&self, event: LibraryEvent) {
        self.emit(Event::Library(event));
    }

    /// Emits an error event and logs it.
    pub fn emit_error(&self, error: CoreError) {
        tracing::warn!(%error, "core error");
        self.emit(Event::Error(error));
    }

    /// Publishes the playback slice and its event.
    pub fn publish_playback(&self, state: PlaybackState) {
        let state = Arc::new(state);
        let mut log = self.lock();
        self.senders.playback.send_replace(state.clone());
        self.emit_locked(&mut log, Event::Playback(state));
    }

    /// Publishes the now-playing slice and its event.
    pub fn publish_now_playing(&self, state: NowPlaying) {
        let state = Arc::new(state);
        let mut log = self.lock();
        self.senders.now_playing.send_replace(state.clone());
        self.emit_locked(&mut log, Event::NowPlaying(state));
    }

    /// Publishes the queue slice with the patch that produced it.
    pub fn publish_queue(&self, state: QueueState, patch: QueuePatch) {
        let version = state.version;
        let mut log = self.lock();
        self.senders.queue.send_replace(Arc::new(state));
        self.emit_locked(&mut log, Event::Queue { version, patch });
    }

    /// Publishes the library slice. Library events are emitted separately
    /// with [`Hub::emit_library`].
    pub fn publish_library(&self, state: LibraryState) {
        let _log = self.lock();
        self.senders.library.send_replace(Arc::new(state));
    }

    /// Publishes the account slice and its event.
    pub fn publish_account(&self, state: AccountState) {
        let state = Arc::new(state);
        let mut log = self.lock();
        self.senders.account.send_replace(state.clone());
        self.emit_locked(&mut log, Event::Account(state));
    }

    /// Publishes the settings slice and its event.
    pub fn publish_settings(&self, state: Settings) {
        let state = Arc::new(state);
        let mut log = self.lock();
        self.senders.settings.send_replace(state.clone());
        self.emit_locked(&mut log, Event::Settings(state));
    }

    /// Publishes the remote slice and its event.
    pub fn publish_remote(&self, state: RemoteState) {
        let state = Arc::new(state);
        let mut log = self.lock();
        self.senders.remote.send_replace(state.clone());
        self.emit_locked(&mut log, Event::Remote(state));
    }

    /// The current queue slice.
    pub fn queue(&self) -> Arc<QueueState> {
        self.senders.queue.borrow().clone()
    }

    /// The current library slice.
    pub fn library(&self) -> Arc<LibraryState> {
        self.senders.library.borrow().clone()
    }

    /// The current settings slice.
    pub fn settings(&self) -> Arc<Settings> {
        self.senders.settings.borrow().clone()
    }

    /// The current account slice.
    pub fn account(&self) -> Arc<AccountState> {
        self.senders.account.borrow().clone()
    }

    /// The current remote slice.
    pub fn remote(&self) -> Arc<RemoteState> {
        self.senders.remote.borrow().clone()
    }

    /// The current playback slice.
    pub fn playback(&self) -> Arc<PlaybackState> {
        self.senders.playback.borrow().clone()
    }

    /// Updates the library slice in place with `f` and publishes it.
    pub fn update_library(&self, f: impl FnOnce(&mut LibraryState)) {
        let _log = self.lock();
        self.senders.library.send_modify(|s| f(Arc::make_mut(s)));
    }

    /// Updates the queue slice in place without an event (use for fields that
    /// do not change the version, then emit `QueuePatch::Meta`).
    pub fn update_queue_meta(&self, f: impl FnOnce(&mut QueueState)) {
        let mut log = self.lock();
        let mut version = 0;
        self.senders.queue.send_modify(|s| {
            let s = Arc::make_mut(s);
            f(s);
            version = s.version;
        });
        self.emit_locked(
            &mut log,
            Event::Queue {
                version,
                patch: QueuePatch::Meta,
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ev() -> Event {
        Event::Library(LibraryEvent::PlaylistsChanged)
    }

    #[test]
    fn seq_starts_at_one_and_rises() {
        let mut log = EventLog::new(8);
        assert_eq!(log.last_seq(), 0);
        assert_eq!(log.push(ev()).seq, 1);
        assert_eq!(log.push(ev()).seq, 2);
        assert_eq!(log.last_seq(), 2);
    }

    #[test]
    fn since_returns_the_tail() {
        let mut log = EventLog::new(8);
        for _ in 0..5 {
            log.push(ev());
        }
        let got = log.since(3).unwrap();
        assert_eq!(got.iter().map(|e| e.seq).collect::<Vec<_>>(), vec![4, 5]);
        assert!(log.since(5).unwrap().is_empty());
        assert_eq!(log.since(0).unwrap().len(), 5);
    }

    #[test]
    fn since_reports_a_gap_when_events_were_dropped() {
        let mut log = EventLog::new(4);
        for _ in 0..10 {
            log.push(ev());
        }
        // Kept: 7..=10.
        assert!(
            log.since(6).is_ok(),
            "seq 7 is the oldest, so 6 is continuous"
        );
        assert_eq!(log.since(6).unwrap().len(), 4);
        assert_eq!(
            log.since(5).unwrap_err(),
            Gap {
                since: 5,
                oldest: 7
            }
        );
        assert_eq!(
            log.since(0).unwrap_err(),
            Gap {
                since: 0,
                oldest: 7
            }
        );
        assert!(log.since(10).unwrap().is_empty());
    }

    #[test]
    fn since_in_the_future_is_a_gap() {
        let mut log = EventLog::new(4);
        log.push(ev());
        assert!(log.since(2).is_err());
        let empty = EventLog::new(4);
        assert!(empty.since(0).unwrap().is_empty());
        assert!(empty.since(1).is_err());
    }

    #[test]
    fn ring_holds_exactly_the_last_512() {
        let mut log = EventLog::new(RING_CAPACITY);
        for _ in 0..(RING_CAPACITY + 100) {
            log.push(ev());
        }
        let last = log.last_seq();
        assert_eq!(last, 612);
        let kept = log.since(last - RING_CAPACITY as u64).unwrap();
        assert_eq!(kept.len(), RING_CAPACITY);
        assert!(log.since(last - RING_CAPACITY as u64 - 1).is_err());
    }

    #[test]
    fn seq_event_serializes_flat() {
        let mut log = EventLog::new(2);
        let e = log.push(Event::Library(LibraryEvent::SongChanged { id: "x".into() }));
        let v = serde_json::to_value(&e).unwrap();
        assert_eq!(v["seq"], 1);
        assert_eq!(v["type"], "library");
        assert_eq!(v["data"]["type"], "songChanged");
        assert_eq!(v["data"]["id"], "x");
        let e = log.push(Event::Error(CoreError::NotFound("a".into())));
        let v = serde_json::to_value(&e).unwrap();
        assert_eq!(v["type"], "error");
        assert_eq!(v["data"]["kind"], "notFound");
    }

    fn hub() -> Hub {
        Hub::new(
            PlaybackState::default(),
            QueueState::default(),
            LibraryState::default(),
            AccountState::Disconnected,
            Settings::default(),
            RemoteState::default(),
        )
    }

    #[test]
    fn hub_snapshot_matches_published_state_and_seq() {
        let hub = hub();
        let mut rx = hub.subscribe();
        hub.publish_playback(PlaybackState {
            volume: 33,
            ..PlaybackState::default()
        });
        hub.publish_account(AccountState::Connecting { url: "u".into() });
        let snap = hub.snapshot();
        assert_eq!(snap.seq, 2);
        assert_eq!(snap.playback.volume, 33);
        assert!(matches!(*snap.account, AccountState::Connecting { .. }));
        assert_eq!(rx.try_recv().unwrap().seq, 1);
        assert_eq!(rx.try_recv().unwrap().seq, 2);
        assert_eq!(hub.events_since(1).unwrap().len(), 1);
        let w = hub.watchers();
        assert_eq!(w.playback.borrow().volume, 33);
    }

    #[test]
    fn queue_meta_update_keeps_version() {
        let hub = hub();
        hub.update_queue_meta(|_| {});
        let e = hub.events_since(0).unwrap();
        assert!(matches!(
            &e[0].event,
            Event::Queue {
                version: 0,
                patch: QueuePatch::Meta
            }
        ));
    }
}
