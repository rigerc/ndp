//! Album art, loaded on demand through the core's artwork cache.
//!
//! Views call [`Covers::get`] while rendering. A hit returns the cached file path at
//! once; a miss returns `None` (the view draws a placeholder gradient), queues a load and
//! notifies observers when the file is ready. At most [`MAX_IN_FLIGHT`] loads run at a
//! time and the most recently requested cover loads first, so a fast scroll loads what is
//! on screen now rather than what scrolled past.

use std::collections::HashMap;
use std::path::PathBuf;

use gpui_kit::{App, Context, Entity, WeakEntity};
use ndp_core::CoreHandle;

use crate::bridge::Services;

/// Largest number of concurrent loads.
pub const MAX_IN_FLIGHT: usize = 6;
/// Pending loads beyond this drop the oldest request.
const MAX_PENDING: usize = 256;

/// Thumbnail edge for table rows and the queue, in pixels.
pub const SIZE_THUMB: u32 = 96;
/// Edge for album cards and search results.
pub const SIZE_CARD: u32 = 320;
/// Edge for the player's big cover and the featured album.
pub const SIZE_LARGE: u32 = 640;

type Key = (String, u32);

enum Entry {
    Loading,
    Ready(PathBuf),
    Failed,
}

/// The cover cache entity.
pub struct Covers {
    core: CoreHandle,
    entries: HashMap<Key, Entry>,
    pending: Vec<Key>,
    in_flight: usize,
}

impl Covers {
    /// A cache that loads through `core`.
    pub fn new(core: CoreHandle) -> Self {
        Self {
            core,
            entries: HashMap::new(),
            pending: Vec::new(),
            in_flight: 0,
        }
    }

    /// The image file for `cover_id` at `size`, loading it in the background when needed.
    pub fn get(&mut self, cover_id: &str, size: u32, cx: &mut Context<Self>) -> Option<PathBuf> {
        let key = (cover_id.to_owned(), size);
        match self.entries.get(&key) {
            Some(Entry::Ready(path)) => return Some(path.clone()),
            Some(Entry::Failed) => return None,
            Some(Entry::Loading) => {
                // Still wanted: move to the front of the queue if it has not started.
                if let Some(at) = self.pending.iter().position(|k| *k == key) {
                    let key = self.pending.remove(at);
                    self.pending.push(key);
                }
                return None;
            }
            None => {}
        }
        self.entries.insert(key.clone(), Entry::Loading);
        self.pending.push(key);
        if self.pending.len() > MAX_PENDING {
            let dropped = self.pending.remove(0);
            self.entries.remove(&dropped);
        }
        self.pump(cx);
        None
    }

    /// Whether a load for this cover failed (so the view can stop waiting).
    pub fn failed(&self, cover_id: &str, size: u32) -> bool {
        matches!(
            self.entries.get(&(cover_id.to_owned(), size)),
            Some(Entry::Failed)
        )
    }

    fn pump(&mut self, cx: &mut Context<Self>) {
        while self.in_flight < MAX_IN_FLIGHT {
            let Some(key) = self.pending.pop() else {
                return;
            };
            self.in_flight += 1;
            let artwork = self.core.artwork();
            cx.spawn(async move |this: WeakEntity<Self>, cx| {
                let (id, size) = key.clone();
                // The core runs the download on its own runtime; awaiting is cheap here.
                let result = artwork.cover_path(&id, size).await;
                this.update(cx, |this, cx| {
                    this.in_flight = this.in_flight.saturating_sub(1);
                    match result {
                        Ok(path) => {
                            this.entries.insert(key, Entry::Ready(path));
                        }
                        Err(error) => {
                            tracing::debug!(%error, cover = %id, "cover did not load");
                            this.entries.insert(key, Entry::Failed);
                        }
                    }
                    this.pump(cx);
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
    }

    /// Forget failures so covers are retried (after reconnecting, for example).
    pub fn retry_failed(&mut self, cx: &mut Context<Self>) {
        self.entries
            .retain(|_, entry| !matches!(entry, Entry::Failed));
        cx.notify();
    }
}

/// The cover file for `cover_id`, or `None` while it loads or when there is no id.
pub fn cover_path(cx: &mut App, cover_id: Option<&str>, size: u32) -> Option<PathBuf> {
    let id = cover_id.filter(|id| !id.is_empty())?;
    let covers: Entity<Covers> = Services::get(cx).covers;
    covers.update(cx, |covers, cx| covers.get(id, size, cx))
}

/// The cover id of a song row: its own art, or its album's.
pub fn song_cover_id(row: &ndp_library::SongRow) -> Option<String> {
    row.cover_art
        .as_ref()
        .filter(|c| !c.is_empty())
        .cloned()
        .or_else(|| row.album_id.as_ref().map(|album| format!("al-{album}")))
}
