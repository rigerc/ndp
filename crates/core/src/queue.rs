//! The play queue as a pure data structure.
//!
//! [`QueueModel`] knows nothing about audio. The playback controller applies
//! its mutations and turns their [`Change`] into events. Every successful
//! mutation bumps [`QueueModel::version`] by exactly one and returns the
//! [`QueuePatch`] that describes it, so a client holding version `n` can apply
//! the patch for `n + 1` or refetch.
//!
//! # Shuffle
//!
//! With shuffle on the model keeps a separate play order, a permutation of
//! the item indices. The natural order shown to the user never changes. When
//! shuffle is turned on, the current item moves to the front of the play
//! order and the rest follow in random order. Turning it off drops the play
//! order, so playback continues from the current item's place in the natural
//! list.

use ndp_library::SongRow;
use serde::{Deserialize, Serialize};

use crate::dto::cover_of;
use crate::error::{CoreError, Result};

/// What happens at the end of a track or of the queue.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RepeatMode {
    /// Stop after the last track.
    #[default]
    Off,
    /// Start over after the last track.
    All,
    /// Repeat the current track.
    One,
}

/// One entry of the queue.
///
/// `uid` identifies the entry, not the song: the same song queued twice has
/// two uids. It never changes while the entry is in the queue.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueItem {
    /// Unique id of this entry.
    pub uid: u64,
    /// Server song id.
    pub song_id: String,
    /// Title.
    pub title: String,
    /// Artist name.
    pub artist: Option<String>,
    /// Album name.
    pub album: Option<String>,
    /// Cover id.
    pub cover_id: Option<String>,
    /// Length in milliseconds.
    pub duration_ms: Option<u64>,
}

impl QueueItem {
    /// Builds an entry from a library row.
    pub fn from_row(uid: u64, row: &SongRow) -> Self {
        Self {
            uid,
            song_id: row.id.clone(),
            title: row.title.clone(),
            artist: row.artist.clone(),
            album: row.album.clone(),
            cover_id: cover_of(row),
            duration_ms: row.duration.map(|d| (d.max(0.0) * 1000.0).round() as u64),
        }
    }
}

/// What kind of thing filled the queue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SourceKind {
    /// An album.
    Album,
    /// A regular playlist.
    Playlist,
    /// A smart playlist.
    SmartPlaylist,
    /// An explicit list of songs, such as search results.
    Songs,
    /// All songs of an artist.
    Artist,
    /// A queue restored from the server or from the last session.
    Restored,
}

/// Where the queue came from, for the "Playing from ..." line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueSourceInfo {
    /// The kind of source.
    pub kind: SourceKind,
    /// Its id, when it has one.
    pub id: Option<String>,
    /// Its display name, when known.
    pub name: Option<String>,
}

/// A description of one queue change.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "op", rename_all = "camelCase")]
pub enum QueuePatch {
    /// The whole queue was replaced.
    Reset {
        /// The new items.
        items: Vec<QueueItem>,
        /// The new current index.
        current: Option<usize>,
    },
    /// Items were inserted at `index`.
    Insert {
        /// Natural-order index of the first new item.
        index: usize,
        /// The new items.
        items: Vec<QueueItem>,
        /// Current index after the change.
        current: Option<usize>,
    },
    /// The item at `index` was removed.
    Remove {
        /// The removed index.
        index: usize,
        /// Current index after the change.
        current: Option<usize>,
    },
    /// An item moved.
    Move {
        /// Where it was.
        from: usize,
        /// Where it is now.
        to: usize,
        /// Current index after the change.
        current: Option<usize>,
    },
    /// Only the current index changed.
    Current {
        /// The new current index.
        index: Option<usize>,
    },
    /// The source or the restorable queue changed; refetch the queue state.
    /// The version does not change.
    Meta,
}

/// The result of a mutation.
#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    /// The new version.
    pub version: u64,
    /// What changed.
    pub patch: QueuePatch,
    /// True when the current item is now a different entry (or none), so the
    /// controller must load it.
    pub current_changed: bool,
}

/// The queue: items, current index, shuffle order, repeat mode, version.
#[derive(Debug, Clone)]
pub struct QueueModel {
    items: Vec<QueueItem>,
    current: Option<usize>,
    shuffle: bool,
    /// Play order when shuffled: a permutation of `0..items.len()`.
    order: Vec<usize>,
    repeat: RepeatMode,
    version: u64,
    source: Option<QueueSourceInfo>,
    next_uid: u64,
    rng: u64,
}

impl Default for QueueModel {
    fn default() -> Self {
        Self::with_seed(rand::random::<u64>())
    }
}

impl QueueModel {
    /// An empty queue.
    pub fn new() -> Self {
        Self::default()
    }

    /// An empty queue with a fixed shuffle seed, for tests.
    pub fn with_seed(seed: u64) -> Self {
        Self {
            items: Vec::new(),
            current: None,
            shuffle: false,
            order: Vec::new(),
            repeat: RepeatMode::Off,
            version: 0,
            source: None,
            next_uid: 1,
            rng: seed | 1,
        }
    }

    // ---- reads -----------------------------------------------------------

    /// Items in natural order.
    pub fn items(&self) -> &[QueueItem] {
        &self.items
    }

    /// Number of items.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Whether the queue has no items.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// The current index in natural order.
    pub fn current(&self) -> Option<usize> {
        self.current
    }

    /// The current entry.
    pub fn current_item(&self) -> Option<&QueueItem> {
        self.current.and_then(|i| self.items.get(i))
    }

    /// The version, bumped by every mutation.
    pub fn version(&self) -> u64 {
        self.version
    }

    /// Whether shuffle is on.
    pub fn shuffle(&self) -> bool {
        self.shuffle
    }

    /// The repeat mode.
    pub fn repeat(&self) -> RepeatMode {
        self.repeat
    }

    /// Where the queue came from.
    pub fn source(&self) -> Option<&QueueSourceInfo> {
        self.source.as_ref()
    }

    /// The shuffled play order (empty when shuffle is off).
    pub fn play_order(&self) -> &[usize] {
        &self.order
    }

    /// The index of the entry with `uid`.
    pub fn index_of_uid(&self, uid: u64) -> Option<usize> {
        self.items.iter().position(|i| i.uid == uid)
    }

    /// Allocates a fresh entry id and builds the entry.
    pub fn make_item(&mut self, row: &SongRow) -> QueueItem {
        let uid = self.next_uid;
        self.next_uid += 1;
        QueueItem::from_row(uid, row)
    }

    // ---- navigation ------------------------------------------------------

    fn play_pos(&self) -> Option<usize> {
        let cur = self.current?;
        if self.shuffle {
            self.order.iter().position(|&i| i == cur)
        } else {
            Some(cur)
        }
    }

    fn at_pos(&self, pos: usize) -> usize {
        if self.shuffle { self.order[pos] } else { pos }
    }

    /// The first item to play from a stopped queue.
    pub fn first(&self) -> Option<usize> {
        if self.items.is_empty() {
            None
        } else {
            Some(self.at_pos(0))
        }
    }

    /// The item that follows the current one when it ends by itself.
    /// This is what gapless pre-loading uses.
    pub fn auto_next(&self) -> Option<usize> {
        let pos = self.play_pos()?;
        if self.repeat == RepeatMode::One {
            return self.current;
        }
        if pos + 1 < self.items.len() {
            Some(self.at_pos(pos + 1))
        } else if self.repeat == RepeatMode::All {
            Some(self.at_pos(0))
        } else {
            None
        }
    }

    /// The item the Next button goes to. Repeat-one does not trap the user:
    /// it behaves like repeat-all here.
    pub fn manual_next(&self) -> Option<usize> {
        let pos = self.play_pos()?;
        if pos + 1 < self.items.len() {
            Some(self.at_pos(pos + 1))
        } else if self.repeat != RepeatMode::Off {
            Some(self.at_pos(0))
        } else {
            None
        }
    }

    /// The item the Previous button goes to, or `None` when it should restart
    /// the current one.
    pub fn manual_prev(&self) -> Option<usize> {
        let pos = self.play_pos()?;
        if pos > 0 {
            Some(self.at_pos(pos - 1))
        } else if self.repeat != RepeatMode::Off && self.items.len() > 1 {
            Some(self.at_pos(self.items.len() - 1))
        } else {
            None
        }
    }

    // ---- mutations -------------------------------------------------------

    fn bump(&mut self, patch: QueuePatch, current_changed: bool) -> Change {
        self.version += 1;
        Change {
            version: self.version,
            patch,
            current_changed,
        }
    }

    fn next_rand(&mut self, below: usize) -> usize {
        // xorshift64*
        let mut x = self.rng;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rng = x;
        (x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as usize % below.max(1)
    }

    fn shuffled(&mut self, mut rest: Vec<usize>) -> Vec<usize> {
        for i in (1..rest.len()).rev() {
            let j = self.next_rand(i + 1);
            rest.swap(i, j);
        }
        rest
    }

    fn rebuild_order(&mut self, first: Option<usize>) {
        let rest: Vec<usize> = (0..self.items.len())
            .filter(|&i| Some(i) != first)
            .collect();
        let mut order: Vec<usize> = first.into_iter().collect();
        order.extend(self.shuffled(rest));
        self.order = order;
    }

    /// Replaces the whole queue. `start` becomes current (and, with shuffle
    /// on, the first item of the play order).
    pub fn replace(
        &mut self,
        items: Vec<QueueItem>,
        start: Option<usize>,
        source: Option<QueueSourceInfo>,
    ) -> Result<Change> {
        if let Some(s) = start
            && s >= items.len()
        {
            return Err(CoreError::Invalid(format!(
                "start index {s} is outside the {} songs",
                items.len()
            )));
        }
        self.items = items;
        self.current = start;
        self.source = source;
        if self.shuffle {
            self.rebuild_order(start);
        } else {
            self.order.clear();
        }
        let patch = QueuePatch::Reset {
            items: self.items.clone(),
            current: self.current,
        };
        Ok(self.bump(patch, true))
    }

    /// Inserts `new` right after the current item (or at the front when there
    /// is no current item). With shuffle on they also play next.
    pub fn insert_next(&mut self, new: Vec<QueueItem>) -> Option<Change> {
        let index = self.current.map_or(0, |c| c + 1);
        let order_pos = self.play_pos().map(|p| p + 1);
        self.insert_at(index, order_pos, new)
    }

    /// Appends `new` to the end.
    pub fn insert_last(&mut self, new: Vec<QueueItem>) -> Option<Change> {
        let index = self.items.len();
        self.insert_at(index, None, new)
    }

    fn insert_at(
        &mut self,
        index: usize,
        order_pos: Option<usize>,
        new: Vec<QueueItem>,
    ) -> Option<Change> {
        if new.is_empty() {
            return None;
        }
        let k = new.len();
        let index = index.min(self.items.len());
        self.items.splice(index..index, new.iter().cloned());
        if let Some(c) = self.current.as_mut()
            && *c >= index
        {
            *c += k;
        }
        if self.shuffle {
            for o in &mut self.order {
                if *o >= index {
                    *o += k;
                }
            }
            let pos = order_pos.unwrap_or(self.order.len()).min(self.order.len());
            self.order.splice(pos..pos, index..index + k);
        }
        let patch = QueuePatch::Insert {
            index,
            items: new,
            current: self.current,
        };
        Some(self.bump(patch, false))
    }

    /// Removes the item at `index`. When it was current, the item that
    /// followed it becomes current (or none), and `current_changed` is true.
    pub fn remove(&mut self, index: usize) -> Result<Change> {
        if index >= self.items.len() {
            return Err(CoreError::Invalid(format!(
                "queue index {index} is outside the {} items",
                self.items.len()
            )));
        }
        let was_current = self.current == Some(index);
        let pos_of_removed = if self.shuffle {
            self.order.iter().position(|&i| i == index)
        } else {
            Some(index)
        };
        self.items.remove(index);
        let mut successor = None;
        if self.shuffle {
            if let Some(p) = pos_of_removed {
                self.order.remove(p);
            }
            for o in &mut self.order {
                if *o > index {
                    *o -= 1;
                }
            }
            if was_current {
                successor = pos_of_removed.and_then(|p| self.order.get(p).copied());
            }
        } else if was_current {
            successor = (index < self.items.len()).then_some(index);
        }
        if was_current {
            self.current = successor;
        } else if let Some(c) = self.current.as_mut()
            && *c > index
        {
            *c -= 1;
        }
        let patch = QueuePatch::Remove {
            index,
            current: self.current,
        };
        Ok(self.bump(patch, was_current))
    }

    /// Moves the item at `from` so that it ends up at index `to`. The current
    /// item stays the same entry.
    pub fn move_item(&mut self, from: usize, to: usize) -> Result<Change> {
        let n = self.items.len();
        if from >= n || to >= n {
            return Err(CoreError::Invalid(format!(
                "cannot move {from} to {to} in a queue of {n}"
            )));
        }
        let map = |i: usize| -> usize {
            if i == from {
                to
            } else if from < to && i > from && i <= to {
                i - 1
            } else if from > to && i >= to && i < from {
                i + 1
            } else {
                i
            }
        };
        let item = self.items.remove(from);
        self.items.insert(to, item);
        self.current = self.current.map(map);
        for o in &mut self.order {
            *o = map(*o);
        }
        let patch = QueuePatch::Move {
            from,
            to,
            current: self.current,
        };
        Ok(self.bump(patch, false))
    }

    /// Empties the queue.
    pub fn clear(&mut self) -> Change {
        self.items.clear();
        self.order.clear();
        let changed = self.current.take().is_some();
        self.source = None;
        let patch = QueuePatch::Reset {
            items: Vec::new(),
            current: None,
        };
        self.bump(patch, changed)
    }

    /// Makes `index` the current item (or none). Returns `None` when nothing
    /// changes.
    pub fn set_current(&mut self, index: Option<usize>) -> Result<Option<Change>> {
        if let Some(i) = index
            && i >= self.items.len()
        {
            return Err(CoreError::Invalid(format!(
                "queue index {i} is outside the {} items",
                self.items.len()
            )));
        }
        if self.current == index {
            return Ok(None);
        }
        self.current = index;
        Ok(Some(self.bump(QueuePatch::Current { index }, true)))
    }

    /// Turns shuffle on or off. Does not change the version: the natural
    /// order and the current item stay as they are.
    pub fn set_shuffle(&mut self, on: bool) {
        if on == self.shuffle {
            return;
        }
        self.shuffle = on;
        if on {
            self.rebuild_order(self.current);
        } else {
            self.order.clear();
        }
    }

    /// Sets the repeat mode.
    pub fn set_repeat(&mut self, mode: RepeatMode) {
        self.repeat = mode;
    }

    /// Notes that the source description changed. Does not bump the version.
    pub fn set_source(&mut self, source: Option<QueueSourceInfo>) {
        self.source = source;
    }

    /// Checks the internal invariants. Used by tests.
    #[cfg(test)]
    pub fn check_invariants(&self) {
        if let Some(c) = self.current {
            assert!(c < self.items.len(), "current {c} out of range");
        }
        if self.shuffle {
            let mut sorted = self.order.clone();
            sorted.sort_unstable();
            assert_eq!(
                sorted,
                (0..self.items.len()).collect::<Vec<_>>(),
                "play order is not a permutation"
            );
        } else {
            assert!(self.order.is_empty());
        }
        let mut uids: Vec<u64> = self.items.iter().map(|i| i.uid).collect();
        uids.sort_unstable();
        uids.dedup();
        assert_eq!(uids.len(), self.items.len(), "duplicate uids");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn row(n: usize) -> SongRow {
        SongRow {
            id: format!("s{n}"),
            title: format!("Song {n}"),
            duration: Some(100.0),
            ..SongRow::default()
        }
    }

    fn items(q: &mut QueueModel, n: usize) -> Vec<QueueItem> {
        (0..n).map(|i| q.make_item(&row(i))).collect()
    }

    fn uids(q: &QueueModel) -> Vec<u64> {
        q.items().iter().map(|i| i.uid).collect()
    }

    fn filled(n: usize, start: usize) -> QueueModel {
        let mut q = QueueModel::with_seed(7);
        let it = items(&mut q, n);
        q.replace(it, Some(start), None).unwrap();
        q
    }

    #[test]
    fn replace_sets_current_and_bumps_version() {
        let q = filled(5, 2);
        assert_eq!(q.current(), Some(2));
        assert_eq!(q.version(), 1);
        q.check_invariants();
    }

    #[test]
    fn replace_rejects_bad_start() {
        let mut q = QueueModel::with_seed(1);
        let it = items(&mut q, 2);
        assert!(q.replace(it, Some(2), None).is_err());
        assert_eq!(q.version(), 0);
    }

    #[test]
    fn repeat_off_walks_to_the_end() {
        let mut q = filled(3, 0);
        assert_eq!(q.auto_next(), Some(1));
        q.set_current(Some(2)).unwrap();
        assert_eq!(q.auto_next(), None);
        assert_eq!(q.manual_next(), None);
        assert_eq!(q.manual_prev(), Some(1));
        q.set_current(Some(0)).unwrap();
        assert_eq!(q.manual_prev(), None);
    }

    #[test]
    fn repeat_all_wraps_and_repeat_one_sticks() {
        let mut q = filled(3, 2);
        q.set_repeat(RepeatMode::All);
        assert_eq!(q.auto_next(), Some(0));
        assert_eq!(q.manual_next(), Some(0));
        q.set_current(Some(0)).unwrap();
        assert_eq!(q.manual_prev(), Some(2));
        q.set_repeat(RepeatMode::One);
        assert_eq!(q.auto_next(), Some(0));
        assert_eq!(q.manual_next(), Some(1), "next button leaves repeat-one");
    }

    #[test]
    fn shuffle_starts_at_current_and_visits_everything_once() {
        let mut q = filled(20, 7);
        q.set_shuffle(true);
        assert_eq!(q.play_order()[0], 7);
        q.check_invariants();
        let mut seen = vec![q.current().unwrap()];
        while let Some(n) = q.manual_next() {
            q.set_current(Some(n)).unwrap();
            seen.push(n);
        }
        seen.sort_unstable();
        assert_eq!(seen, (0..20).collect::<Vec<_>>());
    }

    #[test]
    fn shuffle_off_returns_to_natural_order_at_current() {
        let mut q = filled(10, 3);
        q.set_shuffle(true);
        let n = q.manual_next().unwrap();
        q.set_current(Some(n)).unwrap();
        q.set_shuffle(false);
        assert_eq!(q.current(), Some(n));
        assert_eq!(q.auto_next(), (n + 1 < 10).then_some(n + 1));
        q.check_invariants();
    }

    #[test]
    fn insert_next_plays_next_even_when_shuffled() {
        let mut q = filled(6, 2);
        q.set_shuffle(true);
        let new = items(&mut q, 2);
        let new_uids: Vec<u64> = new.iter().map(|i| i.uid).collect();
        q.insert_next(new).unwrap();
        q.check_invariants();
        assert_eq!(q.current(), Some(2));
        let n1 = q.auto_next().unwrap();
        assert_eq!(q.items()[n1].uid, new_uids[0]);
        q.set_current(Some(n1)).unwrap();
        let n2 = q.auto_next().unwrap();
        assert_eq!(q.items()[n2].uid, new_uids[1]);
    }

    #[test]
    fn insert_last_appends() {
        let mut q = filled(2, 0);
        let new = items(&mut q, 3);
        let c = q.insert_last(new).unwrap();
        assert_eq!(q.len(), 5);
        assert!(matches!(c.patch, QueuePatch::Insert { index: 2, .. }));
        assert!(!c.current_changed);
        assert!(
            q.insert_last(Vec::new()).is_none(),
            "empty insert is a no-op"
        );
    }

    #[test]
    fn remove_before_current_shifts_current() {
        let mut q = filled(5, 3);
        let c = q.remove(1).unwrap();
        assert!(!c.current_changed);
        assert_eq!(q.current(), Some(2));
        assert_eq!(q.current_item().unwrap().song_id, "s3");
    }

    #[test]
    fn remove_current_picks_successor_or_none() {
        let mut q = filled(3, 1);
        let c = q.remove(1).unwrap();
        assert!(c.current_changed);
        assert_eq!(q.current_item().unwrap().song_id, "s2");
        let c = q.remove(1).unwrap();
        assert!(c.current_changed);
        assert_eq!(q.current(), None);
        assert!(q.remove(5).is_err());
    }

    #[test]
    fn move_keeps_current_entry() {
        let mut q = filled(5, 2);
        let uid = q.current_item().unwrap().uid;
        q.move_item(2, 4).unwrap();
        assert_eq!(q.current_item().unwrap().uid, uid);
        q.move_item(0, 3).unwrap();
        assert_eq!(q.current_item().unwrap().uid, uid);
        q.move_item(4, 0).unwrap();
        assert_eq!(q.current_item().unwrap().uid, uid);
        q.check_invariants();
        assert!(q.move_item(0, 5).is_err());
    }

    #[test]
    fn move_matches_vec_semantics() {
        let mut q = filled(6, 0);
        let mut reference = uids(&q);
        for (from, to) in [(0, 5), (5, 0), (2, 3), (3, 2), (1, 1)] {
            q.move_item(from, to).unwrap();
            let x = reference.remove(from);
            reference.insert(to, x);
            assert_eq!(uids(&q), reference);
        }
    }

    #[test]
    fn clear_empties_and_flags_current() {
        let mut q = filled(3, 1);
        let c = q.clear();
        assert!(c.current_changed);
        assert!(q.is_empty());
        assert_eq!(q.current(), None);
        assert_eq!(q.first(), None);
    }

    #[test]
    fn set_current_noop_does_not_bump() {
        let mut q = filled(3, 1);
        let v = q.version();
        assert!(q.set_current(Some(1)).unwrap().is_none());
        assert_eq!(q.version(), v);
        assert!(q.set_current(Some(9)).is_err());
    }

    #[test]
    fn patches_serialize_with_op_tag() {
        let v = serde_json::to_value(QueuePatch::Move {
            from: 1,
            to: 2,
            current: Some(0),
        })
        .unwrap();
        assert_eq!(v["op"], "move");
        assert_eq!(v["from"], 1);
    }

    #[derive(Debug, Clone)]
    enum Op {
        Replace(usize, usize),
        Next(usize),
        Last(usize),
        Remove(usize),
        Move(usize, usize),
        Clear,
        SetCurrent(usize),
        Shuffle(bool),
        Repeat(u8),
        Advance,
    }

    fn op_strategy() -> impl Strategy<Value = Op> {
        prop_oneof![
            (0usize..8, 0usize..8).prop_map(|(n, s)| Op::Replace(n, s)),
            (1usize..4).prop_map(Op::Next),
            (1usize..4).prop_map(Op::Last),
            (0usize..10).prop_map(Op::Remove),
            (0usize..10, 0usize..10).prop_map(|(a, b)| Op::Move(a, b)),
            Just(Op::Clear),
            (0usize..10).prop_map(Op::SetCurrent),
            any::<bool>().prop_map(Op::Shuffle),
            (0u8..3).prop_map(Op::Repeat),
            Just(Op::Advance),
        ]
    }

    proptest! {
        #[test]
        fn random_sequences_keep_the_queue_consistent(
            seed in any::<u64>(),
            ops in proptest::collection::vec(op_strategy(), 1..60),
        ) {
            let mut q = QueueModel::with_seed(seed);
            // The reference model is a plain list of uids and an optional current uid.
            let mut reference: Vec<u64> = Vec::new();
            let mut ref_current: Option<u64> = None;
            for op in ops {
                let before = q.version();
                let mut expect_bump = true;
                match op {
                    Op::Replace(n, s) => {
                        let it = items(&mut q, n);
                        let start = (n > 0).then_some(s % n.max(1));
                        reference = it.iter().map(|i| i.uid).collect();
                        ref_current = start.map(|s| reference[s]);
                        q.replace(it, start, None).unwrap();
                    }
                    Op::Next(k) => {
                        let it = items(&mut q, k);
                        let at = ref_current
                            .and_then(|u| reference.iter().position(|&x| x == u))
                            .map_or(0, |p| p + 1);
                        for (j, i) in it.iter().enumerate() {
                            reference.insert(at + j, i.uid);
                        }
                        q.insert_next(it).unwrap();
                    }
                    Op::Last(k) => {
                        let it = items(&mut q, k);
                        reference.extend(it.iter().map(|i| i.uid));
                        q.insert_last(it).unwrap();
                    }
                    Op::Remove(i) => {
                        if i < reference.len() {
                            let removed = reference.remove(i);
                            let change = q.remove(i).unwrap();
                            prop_assert_eq!(change.current_changed, ref_current == Some(removed));
                            if ref_current == Some(removed) {
                                ref_current = q.current_item().map(|i| i.uid);
                            }
                        } else {
                            prop_assert!(q.remove(i).is_err());
                            expect_bump = false;
                        }
                    }
                    Op::Move(a, b) => {
                        if a < reference.len() && b < reference.len() {
                            let x = reference.remove(a);
                            reference.insert(b, x);
                            q.move_item(a, b).unwrap();
                        } else {
                            prop_assert!(q.move_item(a, b).is_err());
                            expect_bump = false;
                        }
                    }
                    Op::Clear => {
                        reference.clear();
                        ref_current = None;
                        q.clear();
                    }
                    Op::SetCurrent(i) => {
                        if i < reference.len() {
                            let changed = ref_current != Some(reference[i]);
                            ref_current = Some(reference[i]);
                            expect_bump = changed;
                            q.set_current(Some(i)).unwrap();
                        } else {
                            prop_assert!(q.set_current(Some(i)).is_err());
                            expect_bump = false;
                        }
                    }
                    Op::Shuffle(on) => {
                        q.set_shuffle(on);
                        expect_bump = false;
                    }
                    Op::Repeat(m) => {
                        q.set_repeat([RepeatMode::Off, RepeatMode::All, RepeatMode::One][m as usize]);
                        expect_bump = false;
                    }
                    Op::Advance => {
                        if let Some(n) = q.manual_next() {
                            expect_bump = q.current() != Some(n);
                            q.set_current(Some(n)).unwrap();
                            ref_current = Some(reference[n]);
                        } else {
                            expect_bump = false;
                        }
                    }
                }
                q.check_invariants();
                prop_assert_eq!(uids(&q), reference.clone());
                prop_assert_eq!(q.current_item().map(|i| i.uid), ref_current);
                if expect_bump {
                    prop_assert!(q.version() > before, "version must increase");
                } else {
                    prop_assert_eq!(q.version(), before);
                }
            }
        }
    }

    #[test]
    fn advance_in_shuffle_visits_each_once_for_random_seeds() {
        for seed in 0..50u64 {
            let mut q = QueueModel::with_seed(seed);
            let it = items(&mut q, 12);
            q.replace(it, Some((seed % 12) as usize), None).unwrap();
            q.set_shuffle(true);
            let mut seen = vec![q.current().unwrap()];
            while let Some(n) = q.manual_next() {
                q.set_current(Some(n)).unwrap();
                seen.push(n);
            }
            assert_eq!(seen.len(), 12);
            seen.sort_unstable();
            seen.dedup();
            assert_eq!(seen.len(), 12);
        }
    }
}
