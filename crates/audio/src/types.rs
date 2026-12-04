//! Public value types: sources, events, configuration and errors.

use std::fmt;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use symphonia::core::io::MediaSource;

/// Opaque identifier of a source, chosen by the caller (typically a song id).
///
/// Every [`EngineEvent`] that concerns a track carries the id it was given.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SourceId(Arc<str>);

impl SourceId {
    /// Creates an id from any string-like value.
    pub fn new(id: impl AsRef<str>) -> Self {
        Self(Arc::from(id.as_ref()))
    }

    /// The id as a string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for SourceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<&str> for SourceId {
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

impl From<String> for SourceId {
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

/// ReplayGain tags of a track, as read from the library or the server.
///
/// Gains are in decibels, peaks are linear sample peaks (1.0 is full scale).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ReplayGainInfo {
    /// Track gain in dB.
    pub track_gain_db: Option<f32>,
    /// Track peak, linear.
    pub track_peak: Option<f32>,
    /// Album gain in dB.
    pub album_gain_db: Option<f32>,
    /// Album peak, linear.
    pub album_peak: Option<f32>,
}

/// Which ReplayGain value the engine applies.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ReplayGainMode {
    /// No loudness adjustment.
    #[default]
    Off,
    /// Use the track gain.
    Track,
    /// Use the album gain, falling back to the track gain when the album gain is missing.
    Album,
}

/// Something to play: any seekable byte source plus metadata.
///
/// The engine never touches the network; the caller supplies a reader (a local
/// file, a temp-file backed download, an in-memory buffer, ...).
pub struct Source {
    /// Caller-chosen identifier echoed in events.
    pub id: SourceId,
    /// The bytes. Must be seekable for seeking to work.
    pub reader: Box<dyn MediaSource>,
    /// File extension hint (`"flac"`, `"mp3"`, ...) to speed up probing.
    pub hint_extension: Option<String>,
    /// ReplayGain tags for this track.
    pub replay_gain: Option<ReplayGainInfo>,
}

impl Source {
    /// Creates a source from a reader without hint or ReplayGain.
    pub fn new(id: impl Into<SourceId>, reader: Box<dyn MediaSource>) -> Self {
        Self {
            id: id.into(),
            reader,
            hint_extension: None,
            replay_gain: None,
        }
    }

    /// Creates a source from an in-memory buffer.
    pub fn from_bytes(id: impl Into<SourceId>, bytes: Vec<u8>) -> Self {
        Self::new(id, Box::new(std::io::Cursor::new(bytes)))
    }

    /// Opens a local file. The extension is used as the format hint.
    pub fn from_path(
        id: impl Into<SourceId>,
        path: impl AsRef<std::path::Path>,
    ) -> std::io::Result<Self> {
        let path = path.as_ref();
        let file = std::fs::File::open(path)?;
        let mut src = Self::new(id, Box::new(file));
        src.hint_extension = path.extension().and_then(|e| e.to_str()).map(str::to_owned);
        Ok(src)
    }

    /// Sets the extension hint.
    #[must_use]
    pub fn with_hint(mut self, ext: impl Into<String>) -> Self {
        self.hint_extension = Some(ext.into());
        self
    }

    /// Sets the ReplayGain tags.
    #[must_use]
    pub fn with_replay_gain(mut self, rg: ReplayGainInfo) -> Self {
        self.replay_gain = Some(rg);
        self
    }
}

impl fmt::Debug for Source {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Source")
            .field("id", &self.id)
            .field("hint_extension", &self.hint_extension)
            .field("replay_gain", &self.replay_gain)
            .finish_non_exhaustive()
    }
}

/// Format of the decoded stream, reported in [`EngineEvent::Started`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AudioFormatInfo {
    /// Short codec name, e.g. `"flac"`, `"mp3"`, `"pcm"`.
    pub codec: String,
    /// Sample rate of the file in Hz.
    pub sample_rate: u32,
    /// Bits per sample of the file, when known (lossy codecs often do not say).
    pub bit_depth: Option<u32>,
    /// Channel count of the file.
    pub channels: u16,
}

/// A playback position tied to a wall-clock instant.
///
/// A UI can extrapolate: when `playing`, the position now is
/// `position + at.elapsed()`.
#[derive(Clone, Debug, PartialEq)]
pub struct PositionAnchor {
    /// Track this anchor belongs to.
    pub id: SourceId,
    /// Position within the track.
    pub position: Duration,
    /// Wall-clock time at which `position` was measured.
    pub at: Instant,
    /// Whether audio is advancing.
    pub playing: bool,
}

/// What the engine reports to the controller.
#[derive(Clone, Debug)]
pub enum EngineEvent {
    /// A track was probed and is now the current track.
    Started {
        /// Track id.
        id: SourceId,
        /// Playable duration, when the container says.
        duration: Option<Duration>,
        /// Format of the file.
        format: AudioFormatInfo,
    },
    /// Position anchor of the current track. Sent on start, pause, resume, seek and
    /// transitions, and about four times a second while playing.
    Position(PositionAnchor),
    /// The current track played to its end and nothing followed.
    TrackEnded {
        /// Track id.
        id: SourceId,
    },
    /// Gapless hand-over: `to` started playing right after `from`, with no gap.
    Transitioned {
        /// The track that finished.
        from: SourceId,
        /// The track now playing.
        to: SourceId,
        /// Playable duration of `to`, when known.
        duration: Option<Duration>,
        /// Format of `to`.
        format: AudioFormatInfo,
    },
    /// The current track is about 10 s from its end (or fully decoded) and no next
    /// source is queued. Call [`Engine::enqueue_next`](crate::Engine::enqueue_next).
    NeedNext {
        /// The current track.
        id: SourceId,
    },
    /// Probing or decoding failed. The controller should retry with a server
    /// transcode.
    Unsupported {
        /// Track id.
        id: SourceId,
        /// Human readable reason.
        reason: String,
    },
    /// The engine stopped playback (after [`Engine::stop`](crate::Engine::stop)).
    Stopped,
    /// A non-recoverable problem, e.g. the output device vanished.
    Error {
        /// Track being played, if any.
        id: Option<SourceId>,
        /// Human readable message.
        message: String,
    },
    /// The output was (re)built.
    OutputChanged {
        /// Device name.
        name: String,
        /// Device sample rate in Hz.
        sample_rate: u32,
        /// Device channel count.
        channels: u16,
    },
    /// The output ran dry while audio was expected (rate limited to one per second).
    Underrun,
}

/// Which output device to render to.
#[derive(Clone, Debug, Default)]
pub enum OutputSelection {
    /// The system default device.
    #[default]
    Default,
    /// A device id as returned by [`Engine::outputs`](crate::Engine::outputs).
    Device(String),
    /// A software sink for tests and headless use.
    Null(NullOutputConfig),
}

/// Configuration of the [`OutputSelection::Null`] sink.
#[derive(Clone, Debug)]
pub struct NullOutputConfig {
    /// Sample rate of the virtual device.
    pub sample_rate: u32,
    /// Channel count of the virtual device.
    pub channels: u16,
    /// Consume frames in real time (`true`) or as fast as they are produced (`false`).
    pub realtime: bool,
    /// Optional capture of every frame that was actually rendered (silence on
    /// underrun is not captured).
    pub capture: Option<NullCapture>,
}

impl Default for NullOutputConfig {
    fn default() -> Self {
        Self {
            sample_rate: 48_000,
            channels: 2,
            realtime: false,
            capture: None,
        }
    }
}

impl NullOutputConfig {
    /// A non-realtime config with a fresh capture buffer.
    pub fn capturing(sample_rate: u32, channels: u16) -> (Self, NullCapture) {
        let capture = NullCapture::default();
        (
            Self {
                sample_rate,
                channels,
                realtime: false,
                capture: Some(capture.clone()),
            },
            capture,
        )
    }
}

/// Shared buffer holding the frames a null output rendered (interleaved f32).
#[derive(Clone, Debug, Default)]
pub struct NullCapture(pub(crate) Arc<Mutex<Vec<f32>>>);

impl NullCapture {
    /// A copy of everything captured so far.
    pub fn samples(&self) -> Vec<f32> {
        self.0.lock().map(|g| g.clone()).unwrap_or_default()
    }

    /// Number of captured samples (frames times channels).
    pub fn len(&self) -> usize {
        self.0.lock().map(|g| g.len()).unwrap_or(0)
    }

    /// True when nothing has been captured.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Discards everything captured so far.
    pub fn clear(&self) {
        if let Ok(mut g) = self.0.lock() {
            g.clear();
        }
    }
}

/// A selectable output device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutputDevice {
    /// Stable id to pass back in [`OutputSelection::Device`].
    pub id: String,
    /// Display name.
    pub name: String,
    /// Whether this is the system default.
    pub is_default: bool,
}

/// Engine construction options.
#[derive(Clone, Debug)]
pub struct EngineConfig {
    /// Initial output.
    pub output: OutputSelection,
    /// Initial ReplayGain mode.
    pub replay_gain_mode: ReplayGainMode,
    /// Extra gain in dB added when ReplayGain is active.
    pub replay_gain_preamp_db: f32,
    /// Initial volume, 0..=1.
    pub volume: f32,
    /// Ring buffer length between decoder and device.
    pub buffer: Duration,
    /// Emit [`EngineEvent::NeedNext`] when this much of the track remains.
    pub need_next_lead: Duration,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            output: OutputSelection::Default,
            replay_gain_mode: ReplayGainMode::Off,
            replay_gain_preamp_db: 0.0,
            volume: 1.0,
            buffer: Duration::from_millis(300),
            need_next_lead: Duration::from_secs(10),
        }
    }
}

/// Errors returned by the engine API.
#[derive(Debug, thiserror::Error)]
pub enum AudioError {
    /// The output device could not be opened.
    #[error("output device error: {0}")]
    Output(String),
    /// A source could not be probed or decoded.
    #[error("unsupported media: {0}")]
    Unsupported(String),
    /// The engine thread could not be started or is gone.
    #[error("engine thread unavailable: {0}")]
    Engine(String),
}

/// Result alias for this crate.
pub type Result<T, E = AudioError> = std::result::Result<T, E>;
