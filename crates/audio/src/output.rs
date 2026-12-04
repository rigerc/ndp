//! Output side: the real-time renderer and the output backends.
//!
//! The [`Renderer`] is the only code that runs in the audio callback. It pops
//! samples from the ring buffer, applies the volume and pause ramps and writes
//! silence on underrun. It never allocates, locks or logs. Both the cpal backend
//! and the null backend drive the same renderer, so tests exercise the real code.

use std::any::Any;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use rtrb::{Consumer, Producer, RingBuffer};

use crate::types::{NullOutputConfig, OutputDevice, OutputSelection, Result};

/// Length of the volume and pause ramps.
const RAMP: Duration = Duration::from_millis(5);

/// State shared between the engine thread and the render callback.
#[derive(Debug)]
pub(crate) struct Shared {
    /// Frames the renderer has popped from the ring buffer (never reset).
    pub consumed: AtomicU64,
    /// Output paused (ramps to silence, then stops consuming).
    pub paused: AtomicBool,
    /// Target volume as `f32` bits.
    pub volume: AtomicU32,
    /// Incremented by the engine to ask the renderer to drain the ring buffer.
    pub flush_req: AtomicU64,
    /// Set by the renderer to `flush_req` once it drained.
    pub flush_ack: AtomicU64,
    /// Number of callbacks that ran dry while audio was expected.
    pub underruns: AtomicU64,
    /// True while the engine still has audio to deliver.
    pub expecting: AtomicBool,
    /// Set from the device error callback when the stream died.
    pub device_lost: AtomicBool,
}

impl Shared {
    pub fn new(volume: f32) -> Arc<Self> {
        Arc::new(Self {
            consumed: AtomicU64::new(0),
            paused: AtomicBool::new(false),
            volume: AtomicU32::new(volume.to_bits()),
            flush_req: AtomicU64::new(0),
            flush_ack: AtomicU64::new(0),
            underruns: AtomicU64::new(0),
            expecting: AtomicBool::new(false),
            device_lost: AtomicBool::new(false),
        })
    }

    pub fn volume(&self) -> f32 {
        f32::from_bits(self.volume.load(Ordering::Relaxed))
    }
}

/// Real-time consumer of the ring buffer.
pub(crate) struct Renderer {
    cons: Consumer<f32>,
    shared: Arc<Shared>,
    channels: usize,
    step: f32,
    pause_gain: f32,
    vol: f32,
    seen_flush: u64,
}

impl Renderer {
    pub fn new(cons: Consumer<f32>, shared: Arc<Shared>, channels: u16, rate: u32) -> Self {
        let step = 1.0 / (RAMP.as_secs_f32() * rate as f32).max(1.0);
        let vol = shared.volume();
        let pause_gain = if shared.paused.load(Ordering::Relaxed) {
            0.0
        } else {
            1.0
        };
        Self {
            cons,
            seen_flush: shared.flush_req.load(Ordering::Acquire),
            shared,
            channels: usize::from(channels).max(1),
            step,
            pause_gain,
            vol,
        }
    }

    /// Drains the ring buffer if the engine asked for it.
    pub fn poll_flush(&mut self) {
        let req = self.shared.flush_req.load(Ordering::Acquire);
        if req != self.seen_flush {
            loop {
                let n = self.cons.slots();
                if n == 0 {
                    break;
                }
                match self.cons.read_chunk(n) {
                    Ok(chunk) => chunk.commit_all(),
                    Err(_) => break,
                }
            }
            self.seen_flush = req;
            self.shared.flush_ack.store(req, Ordering::Release);
        }
    }

    /// Frames currently buffered.
    pub fn available_frames(&self) -> usize {
        self.cons.slots() / self.channels
    }

    /// Fills `out` (interleaved) and returns the number of real frames written
    /// at the start of it. The rest is silence.
    pub fn fill(&mut self, out: &mut [f32]) -> usize {
        self.poll_flush();
        let ch = self.channels;
        let frames_out = out.len() / ch;
        let paused = self.shared.paused.load(Ordering::Relaxed);
        let target_gain = if paused { 0.0 } else { 1.0 };
        let target_vol = self.shared.volume();
        let avail = self.cons.slots() / ch;
        let mut done = 0;
        while done < frames_out {
            if paused && self.pause_gain <= 0.0 {
                break;
            }
            if done >= avail {
                break;
            }
            self.pause_gain = approach(self.pause_gain, target_gain, self.step);
            self.vol = approach(self.vol, target_vol, self.step);
            let g = self.pause_gain * self.vol;
            let base = done * ch;
            for s in &mut out[base..base + ch] {
                *s = self.cons.pop().unwrap_or(0.0) * g;
            }
            done += 1;
        }
        for s in &mut out[done * ch..] {
            *s = 0.0;
        }
        let silent_pause = paused && self.pause_gain <= 0.0;
        if done < frames_out && !silent_pause && self.shared.expecting.load(Ordering::Relaxed) {
            self.shared.underruns.fetch_add(1, Ordering::Relaxed);
        }
        if done > 0 {
            self.shared
                .consumed
                .fetch_add(done as u64, Ordering::Release);
        }
        done
    }
}

fn approach(cur: f32, target: f32, step: f32) -> f32 {
    if cur < target {
        (cur + step).min(target)
    } else {
        (cur - step).max(target)
    }
}

/// An opened output: the ring buffer producer plus whatever keeps the device alive.
pub(crate) struct OpenedOutput {
    pub name: String,
    pub sample_rate: u32,
    pub channels: u16,
    pub producer: Producer<f32>,
    pub shared: Arc<Shared>,
    /// Keeps the stream or the null thread alive; dropping it stops the output.
    pub _guard: Box<dyn Any>,
}

/// Creates outputs. Implemented by the cpal backend and the null backend.
pub(crate) trait OutputBackend {
    /// Opens `sel`. `buffer` is the ring buffer length, `volume` the initial volume.
    fn open(
        &mut self,
        sel: &OutputSelection,
        buffer: Duration,
        volume: f32,
    ) -> Result<OpenedOutput>;
}

/// Chooses between cpal and the null sink based on the selection.
pub(crate) struct DefaultBackend;

impl OutputBackend for DefaultBackend {
    fn open(
        &mut self,
        sel: &OutputSelection,
        buffer: Duration,
        volume: f32,
    ) -> Result<OpenedOutput> {
        match sel {
            OutputSelection::Null(cfg) => open_null(cfg, buffer, volume),
            other => crate::cpal_out::open(other, buffer, volume),
        }
    }
}

/// Ring capacity in samples for `buffer` at the given format, a multiple of `channels`.
pub(crate) fn ring_capacity(buffer: Duration, rate: u32, channels: u16) -> usize {
    let frames = (buffer.as_secs_f64() * f64::from(rate)).ceil() as usize;
    frames.max(1024) * usize::from(channels)
}

struct NullGuard {
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl Drop for NullGuard {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

fn open_null(cfg: &NullOutputConfig, buffer: Duration, volume: f32) -> Result<OpenedOutput> {
    let (producer, cons) =
        RingBuffer::<f32>::new(ring_capacity(buffer, cfg.sample_rate, cfg.channels));
    let shared = Shared::new(volume);
    let mut renderer = Renderer::new(cons, shared.clone(), cfg.channels, cfg.sample_rate);
    let stop = Arc::new(AtomicBool::new(false));
    let stop_t = stop.clone();
    let channels = usize::from(cfg.channels);
    let chunk_frames = (cfg.sample_rate / 100).max(64) as usize;
    let realtime = cfg.realtime;
    let capture = cfg.capture.clone();
    let shared_t = shared.clone();
    let handle = std::thread::Builder::new()
        .name("ndp-audio-null-out".into())
        .spawn(move || {
            let mut buf = vec![0.0f32; chunk_frames * channels];
            let tick = Duration::from_millis(10);
            let mut next = Instant::now();
            while !stop_t.load(Ordering::Acquire) {
                if realtime {
                    next += tick;
                    let now = Instant::now();
                    if next > now {
                        std::thread::sleep(next - now);
                    } else {
                        next = now;
                    }
                } else {
                    // Fast mode: only render full chunks while audio is expected, so
                    // scheduling jitter does not show up as underruns.
                    renderer.poll_flush();
                    let expecting = shared_t.expecting.load(Ordering::Relaxed);
                    let avail = renderer.available_frames();
                    if avail == 0 || (expecting && avail < chunk_frames) {
                        std::thread::sleep(Duration::from_micros(500));
                        continue;
                    }
                }
                let n = renderer.fill(&mut buf);
                if let Some(cap) = &capture
                    && n > 0
                    && let Ok(mut g) = cap.0.lock()
                {
                    g.extend_from_slice(&buf[..n * channels]);
                }
                if !realtime && n == 0 {
                    std::thread::sleep(Duration::from_micros(500));
                }
            }
        })
        .map_err(|e| crate::types::AudioError::Output(e.to_string()))?;
    Ok(OpenedOutput {
        name: "Null output".into(),
        sample_rate: cfg.sample_rate,
        channels: cfg.channels,
        producer,
        shared,
        _guard: Box::new(NullGuard {
            stop,
            handle: Some(handle),
        }),
    })
}

/// Lists the devices cpal can see.
pub(crate) fn list_devices() -> Vec<OutputDevice> {
    crate::cpal_out::list()
}
