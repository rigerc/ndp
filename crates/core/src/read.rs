//! Read-side helpers: artwork, lyrics, smart playlist preview.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use ndp_navidrome::opensubsonic::data::StructuredLyrics;
use serde::{Serialize, Serializer};

use crate::ctx::Ctx;
use crate::dto::SongInfo;
use crate::error::{CoreError, Result};

/// One line of lyrics.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LyricLine {
    /// When the line starts. `None` for unsynced lyrics.
    #[serde(rename = "startMs", serialize_with = "ser_ms")]
    pub start: Option<Duration>,
    /// The text.
    pub text: String,
}

fn ser_ms<S: Serializer>(v: &Option<Duration>, s: S) -> std::result::Result<S::Ok, S::Error> {
    match v {
        Some(d) => s.serialize_some(&(d.as_millis() as u64)),
        None => s.serialize_none(),
    }
}

/// Lyrics of a song.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Lyrics {
    /// True when every line has a start time, so the current line can follow
    /// the playhead.
    pub synced: bool,
    /// The lines, in order.
    pub lines: Vec<LyricLine>,
}

impl Lyrics {
    /// Index of the line playing at `position`: the last line that started at
    /// or before it. `None` before the first line or for unsynced lyrics.
    pub fn current_line(&self, position: Duration) -> Option<usize> {
        if !self.synced {
            return None;
        }
        self.lines
            .iter()
            .rposition(|l| l.start.is_some_and(|s| s <= position))
    }

    pub(crate) fn from_structured(s: &StructuredLyrics) -> Option<Self> {
        if s.line.is_empty() {
            return None;
        }
        let synced = s.synced && s.line.iter().all(|l| l.start.is_some());
        let lines = s
            .line
            .iter()
            .map(|l| LyricLine {
                start: synced
                    .then(|| l.start.map(|ms| Duration::from_millis(ms.max(0.0) as u64)))
                    .flatten(),
                text: l.value.clone(),
            })
            .collect();
        Some(Self { synced, lines })
    }

    pub(crate) fn from_plain(text: &str) -> Option<Self> {
        let lines: Vec<LyricLine> = text
            .lines()
            .map(|l| LyricLine {
                start: None,
                text: l.trim_end().to_owned(),
            })
            .collect();
        (!lines.iter().all(|l| l.text.is_empty())).then_some(Self {
            synced: false,
            lines,
        })
    }
}

/// Fetches lyrics through the connected server.
pub(crate) async fn lyrics(ctx: &Arc<Ctx>, song_id: &str) -> Option<Lyrics> {
    let session = ctx.session()?;
    let rest = session.server.rest();
    if session.server.capabilities().song_lyrics {
        match rest.get_lyrics_by_song_id(song_id, None).await {
            Ok(list) => {
                let lyrics = list.structured_lyrics;
                let best = lyrics
                    .iter()
                    .filter(|l| l.synced)
                    .chain(lyrics.iter())
                    .find_map(Lyrics::from_structured);
                if best.is_some() {
                    return best;
                }
            }
            Err(error) => tracing::debug!(%error, "getLyricsBySongId failed"),
        }
    }
    let library = ctx.library.clone();
    let id = song_id.to_owned();
    let row = tokio::task::spawn_blocking(move || library.song(&id))
        .await
        .ok()?
        .ok()??;
    let artist = row.artist.or(row.album_artist)?;
    match rest.get_lyrics(Some(&artist), Some(&row.title)).await {
        Ok(l) => Lyrics::from_plain(l.value.as_deref().unwrap_or_default()),
        Err(error) => {
            tracing::debug!(%error, "getLyrics failed");
            None
        }
    }
}

/// A smart playlist evaluated against the local library.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SmartPreview {
    /// How many songs match.
    pub count: i64,
    /// The first matches, in the rules' sort order.
    pub songs: Vec<SongInfo>,
}

/// Cover art on demand: a disk cache that fills itself from the server.
#[derive(Clone)]
pub struct Artwork {
    ctx: Arc<Ctx>,
    locks: Arc<Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>>>,
}

impl Artwork {
    pub(crate) fn new(ctx: Arc<Ctx>) -> Self {
        Self {
            ctx,
            locks: Arc::default(),
        }
    }

    /// The cached file for `cover_id` at `size` (longest edge in pixels, `0`
    /// for the original), without touching the network.
    pub fn cached(&self, cover_id: &str, size: u32) -> Option<PathBuf> {
        self.ctx.artwork.get(cover_id, size)
    }

    /// The file for `cover_id` at `size`, downloading and resizing it when
    /// missing. Concurrent calls for the same cover share one download.
    ///
    /// The work runs on the core's runtime, so the future can be awaited on
    /// any executor, including GPUI's.
    pub async fn cover_path(&self, cover_id: &str, size: u32) -> Result<PathBuf> {
        if let Some(path) = self.cached(cover_id, size) {
            return Ok(path);
        }
        let this = self.clone();
        let id = cover_id.to_owned();
        self.ctx
            .rt
            .clone()
            .spawn(async move { this.load(&id, size).await })
            .await
            .map_err(CoreError::internal)?
    }

    async fn load(&self, cover_id: &str, size: u32) -> Result<PathBuf> {
        let lock = {
            let mut map = self.locks.lock().unwrap_or_else(PoisonError::into_inner);
            map.entry(cover_id.to_owned()).or_default().clone()
        };
        let _guard = lock.lock().await;
        let result = self.fill(cover_id, size).await;
        let mut map = self.locks.lock().unwrap_or_else(PoisonError::into_inner);
        if Arc::strong_count(&lock) <= 2 {
            map.remove(cover_id);
        }
        result
    }

    async fn fill(&self, cover_id: &str, size: u32) -> Result<PathBuf> {
        if let Some(path) = self.cached(cover_id, size) {
            return Ok(path);
        }
        let cache = self.ctx.artwork.clone();
        if cache.get(cover_id, 0).is_none() {
            let session = self.ctx.require_session()?;
            let bytes = session.server.rest().get_cover_art(cover_id, None).await?;
            let id = cover_id.to_owned();
            let cache = cache.clone();
            tokio::task::spawn_blocking(move || cache.put_original(&id, &bytes))
                .await
                .map_err(CoreError::internal)??;
        }
        let id = cover_id.to_owned();
        tokio::task::spawn_blocking(move || {
            if size == 0 {
                cache
                    .get(&id, 0)
                    .ok_or_else(|| ndp_library::Error::NotFound(format!("artwork {id}")))
            } else {
                cache.resized(&id, size)
            }
        })
        .await
        .map_err(CoreError::internal)?
        .map_err(Into::into)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ndp_navidrome::opensubsonic::data::Line;

    fn line(start: Option<f64>, text: &str) -> Line {
        Line {
            start,
            value: text.into(),
        }
    }

    fn structured(synced: bool, line: Vec<Line>) -> StructuredLyrics {
        StructuredLyrics {
            lang: "und".into(),
            synced,
            line,
            display_artist: None,
            display_title: None,
            offset: None,
            kind: None,
            agents: None,
            cue_line: None,
        }
    }

    #[test]
    fn synced_lyrics_follow_the_playhead() {
        let wire = structured(
            true,
            vec![
                line(Some(1000.0), "a"),
                line(Some(5000.0), "b"),
                line(Some(9000.0), "c"),
            ],
        );
        let l = Lyrics::from_structured(&wire).unwrap();
        assert!(l.synced);
        assert_eq!(l.current_line(Duration::from_millis(500)), None);
        assert_eq!(l.current_line(Duration::from_millis(1000)), Some(0));
        assert_eq!(l.current_line(Duration::from_millis(5001)), Some(1));
        assert_eq!(l.current_line(Duration::from_secs(60)), Some(2));
    }

    #[test]
    fn a_synced_flag_without_timestamps_degrades_to_plain() {
        let wire = structured(true, vec![line(Some(1000.0), "a"), line(None, "b")]);
        let l = Lyrics::from_structured(&wire).unwrap();
        assert!(!l.synced);
        assert!(l.lines.iter().all(|l| l.start.is_none()));
        assert_eq!(l.current_line(Duration::from_secs(9)), None);
    }

    #[test]
    fn plain_lyrics_split_lines_and_reject_blank() {
        let l = Lyrics::from_plain("one\ntwo\n").unwrap();
        assert_eq!(l.lines.len(), 2);
        assert!(!l.synced);
        assert!(Lyrics::from_plain("  \n\n").is_none());
        assert!(Lyrics::from_structured(&structured(false, Vec::new())).is_none());
    }

    #[test]
    fn lyric_line_serializes_milliseconds() {
        let v = serde_json::to_value(LyricLine {
            start: Some(Duration::from_millis(1500)),
            text: "x".into(),
        })
        .unwrap();
        assert_eq!(v["startMs"], 1500);
    }
}
