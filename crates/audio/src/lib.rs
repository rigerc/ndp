//! Audio decoding, resampling, and output: the Segue playback engine.
//!
//! The engine plays any `Read + Seek` source (a Symphonia `MediaSource`); it has
//! no network code. Everything is blocking and threaded, with no async runtime.
//!
//! # Threads
//!
//! * The **engine thread** handles commands, opens sources, decodes with
//!   Symphonia to interleaved `f32`, converts the channel layout and sample rate
//!   (rubato) to the output device format, applies ReplayGain with peak based
//!   clipping prevention, and pushes frames into an `rtrb` ring buffer
//!   (300 ms by default).
//! * The **audio callback** (cpal, or the [`NullOutputConfig`] software sink)
//!   only pops from the ring buffer, applies volume and pause ramps (5 ms) and
//!   writes silence on underrun. It never allocates, locks or logs. It counts
//!   the frames it consumed in an atomic, which is the single source of truth
//!   for playback position.
//!
//! # Events
//!
//! [`Engine::events`] yields [`EngineEvent`]s: `Started`, `Position` anchors,
//! `TrackEnded`, gapless `Transitioned`, `NeedNext` (about 10 s before the end
//! when no next source is queued), `Unsupported` (probe/decode failed; the
//! caller should retry with a server transcode), `Stopped`, `Error`,
//! `OutputChanged` and `Underrun`.
//!
//! # Gapless
//!
//! Call [`Engine::enqueue_next`] before the current track ends. The next source
//! is probed immediately. When the current decoder reaches the end of its stream
//! the next one continues straight into the ring buffer. Symphonia trims encoder
//! delay and padding (`gapless` decoder option), so the rendered stream is the
//! exact concatenation of the decoded tracks. Position rebases at the boundary
//! and a `Transitioned` event is emitted when the first frame of the new track
//! is rendered.
//!
//! # Testing without a sound card
//!
//! Select [`OutputSelection::Null`] with a [`NullOutputConfig`]. The sink runs
//! the same renderer as the real callback, optionally capturing every rendered
//! frame ([`NullOutputConfig::capturing`]).

mod convert;
mod cpal_out;
mod decoder;
mod engine;
mod output;
mod types;

pub use engine::Engine;
pub use types::{
    AudioError, AudioFormatInfo, EngineConfig, EngineEvent, NullCapture, NullOutputConfig,
    OutputDevice, OutputSelection, PositionAnchor, ReplayGainInfo, ReplayGainMode, Result, Source,
    SourceId,
};
