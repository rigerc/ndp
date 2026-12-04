//! Turning a queue entry into something the engine can decode.
//!
//! [`SourceProvider`] is the seam between the playback controller and the
//! network: the production provider opens a Navidrome stream, tests inject
//! in-memory audio.

use std::future::Future;
use std::io::{self, Read, Seek, SeekFrom};
use std::pin::Pin;
use std::sync::{Mutex, PoisonError};

use ndp_audio::{ReplayGainInfo, Source, SourceId};
use ndp_library::SongRow;
use ndp_navidrome::subsonic::{StreamOptions, StreamReader};
use symphonia::core::io::MediaSource;

use crate::error::{CoreError, Result};
use crate::session::SessionSlot;

/// A boxed future, so the provider can be used as a trait object.
pub type BoxFuture<T> = Pin<Box<dyn Future<Output = T> + Send + 'static>>;

/// What the controller asks a provider to open.
#[derive(Debug, Clone)]
pub struct OpenRequest {
    /// The id the engine will report events under.
    pub id: SourceId,
    /// The song.
    pub song: SongRow,
    /// A server-side transcode format (`flac`, `mp3`), used by the retry
    /// after the engine could not decode the original file.
    pub transcode: Option<String>,
}

/// Opens songs for playback.
pub trait SourceProvider: Send + Sync + 'static {
    /// Opens the song. Must not block the caller's thread; the returned
    /// future runs on the core runtime.
    fn open(&self, request: OpenRequest) -> BoxFuture<Result<Source>>;
}

/// The transcode format to retry with when decoding `suffix` failed:
/// `mp3` for lossy formats, `flac` for everything else.
///
/// The plan says `opus` for lossy sources, but the audio engine's decoder
/// (Symphonia 0.6) cannot decode Opus, so a retry in that format would fail the
/// same way. MP3 is the smallest format the engine does decode.
pub fn fallback_format(suffix: Option<&str>) -> &'static str {
    const LOSSY: &[&str] = &[
        "mp3", "aac", "m4a", "ogg", "oga", "opus", "wma", "mpc", "ac3", "mp2", "amr",
    ];
    match suffix.map(str::to_ascii_lowercase) {
        Some(s) if LOSSY.contains(&s.as_str()) => "mp3",
        _ => "flac",
    }
}

/// Converts the ReplayGain columns of a row.
pub fn replay_gain_of(song: &SongRow) -> Option<ReplayGainInfo> {
    let rg = ReplayGainInfo {
        track_gain_db: song.rg_track_gain.map(|v| v as f32),
        track_peak: song.rg_track_peak.map(|v| v as f32),
        album_gain_db: song.rg_album_gain.map(|v| v as f32),
        album_peak: song.rg_album_peak.map(|v| v as f32),
    };
    (rg != ReplayGainInfo::default()).then_some(rg)
}

/// A [`StreamReader`] made `Sync` so the engine can take it as a
/// `MediaSource`. Only the engine thread reads it, so the lock is never
/// contended.
struct NetReader {
    inner: Mutex<StreamReader>,
    len: Option<u64>,
}

impl Read for NetReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.inner
            .get_mut()
            .unwrap_or_else(PoisonError::into_inner)
            .read(buf)
    }
}

impl Seek for NetReader {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.inner
            .get_mut()
            .unwrap_or_else(PoisonError::into_inner)
            .seek(pos)
    }
}

impl MediaSource for NetReader {
    fn is_seekable(&self) -> bool {
        self.len.is_some()
    }

    fn byte_len(&self) -> Option<u64> {
        self.len
    }
}

/// Opens songs from the connected Navidrome server.
pub struct NavidromeProvider {
    session: SessionSlot,
}

impl NavidromeProvider {
    /// A provider that follows the shared session slot: whatever server is in
    /// it when a song is opened.
    pub(crate) fn new(session: SessionSlot) -> Self {
        Self { session }
    }
}

impl SourceProvider for NavidromeProvider {
    fn open(&self, request: OpenRequest) -> BoxFuture<Result<Source>> {
        let session = crate::session::current(&self.session);
        Box::pin(async move {
            let session = session.ok_or(CoreError::NotConnected)?;
            let server = &session.server;
            let options = StreamOptions {
                format: request.transcode.clone(),
                ..StreamOptions::default()
            };
            let reader = server
                .subsonic()
                .open_stream(&request.song.id, &options)
                .await?;
            let len = reader.content_length();
            let mut source = Source::new(
                request.id,
                Box::new(NetReader {
                    inner: Mutex::new(reader),
                    len,
                }),
            );
            let hint = request
                .transcode
                .clone()
                .or_else(|| request.song.suffix.clone());
            if let Some(h) = hint {
                source = source.with_hint(h);
            }
            if let Some(rg) = replay_gain_of(&request.song) {
                source = source.with_replay_gain(rg);
            }
            Ok(source)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fallback_format_picks_mp3_for_lossy() {
        assert_eq!(fallback_format(Some("opus")), "mp3");
        assert_eq!(fallback_format(Some("M4A")), "mp3");
        assert_eq!(fallback_format(Some("flac")), "flac");
        assert_eq!(fallback_format(Some("ape")), "flac");
        assert_eq!(fallback_format(None), "flac");
    }

    #[test]
    fn replay_gain_is_none_without_tags() {
        let mut row = SongRow::default();
        assert!(replay_gain_of(&row).is_none());
        row.rg_track_gain = Some(-6.5);
        let rg = replay_gain_of(&row).unwrap();
        assert_eq!(rg.track_gain_db, Some(-6.5));
        assert_eq!(rg.album_gain_db, None);
    }
}
