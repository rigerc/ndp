//! The playback engine: public handle and the engine thread.
//!
//! One thread owns everything that is not real-time: it handles commands,
//! opens and decodes sources, converts to the device format, writes into the
//! ring buffer, and turns the renderer's frame counter into position and
//! transition events. The audio callback (see [`crate::output`]) only pops
//! from the ring buffer.

use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver, Sender, TryRecvError};

use crate::decoder::{Step, TrackDecoder, TrackInfo};
use crate::output::{self, DefaultBackend, OpenedOutput, OutputBackend, Shared};
use crate::types::{
    AudioError, EngineConfig, EngineEvent, OutputDevice, OutputSelection, PositionAnchor,
    ReplayGainMode, Result, Source, SourceId,
};

/// Interval between position anchors while playing.
const ANCHOR_EVERY: Duration = Duration::from_millis(250);
/// Idle wait between engine loop iterations when there is nothing to decode.
const IDLE_WAIT: Duration = Duration::from_millis(4);
/// How long to wait for the renderer to acknowledge a ring buffer flush.
const FLUSH_TIMEOUT: Duration = Duration::from_millis(250);
/// Packets decoded per loop iteration before commands are looked at again.
const MAX_STEPS: usize = 16;

enum Cmd {
    Play(Source),
    EnqueueNext(Source),
    ClearNext,
    Pause,
    Resume,
    Stop,
    Seek(Duration),
    SetVolume(f32),
    SetReplayGainMode(ReplayGainMode),
    SetOutput(OutputSelection),
    Shutdown,
}

/// Handle to the playback engine. Cheap to use from any thread; all methods
/// return immediately and results arrive as [`EngineEvent`]s.
///
/// Dropping the handle stops playback and joins the engine thread.
pub struct Engine {
    cmd: Sender<Cmd>,
    events: Receiver<EngineEvent>,
    thread: Option<JoinHandle<()>>,
}

impl Engine {
    /// Starts the engine and opens the configured output.
    ///
    /// # Errors
    ///
    /// Fails when the output device cannot be opened or the thread cannot start.
    pub fn new(config: EngineConfig) -> Result<Self> {
        Self::with_backend(config, Box::new(DefaultBackend))
    }

    pub(crate) fn with_backend(
        config: EngineConfig,
        mut backend: Box<dyn OutputBackend + Send>,
    ) -> Result<Self> {
        let (cmd_tx, cmd_rx) = crossbeam_channel::unbounded();
        let (ev_tx, ev_rx) = crossbeam_channel::unbounded();
        let (ready_tx, ready_rx) = crossbeam_channel::bounded::<Result<()>>(1);
        let thread = std::thread::Builder::new()
            .name("ndp-audio-engine".into())
            .spawn(move || {
                let volume = config.volume.clamp(0.0, 1.0);
                let out = match backend.open(&config.output, config.buffer, volume) {
                    Ok(o) => o,
                    Err(e) => {
                        let _ = ready_tx.send(Err(e));
                        return;
                    }
                };
                let _ = ready_tx.send(Ok(()));
                let mut core = Core::new(config, backend, out, ev_tx, volume);
                core.run(&cmd_rx);
            })
            .map_err(|e| AudioError::Engine(e.to_string()))?;
        match ready_rx.recv() {
            Ok(Ok(())) => {}
            Ok(Err(e)) => {
                let _ = thread.join();
                return Err(e);
            }
            Err(e) => return Err(AudioError::Engine(e.to_string())),
        }
        Ok(Self {
            cmd: cmd_tx,
            events: ev_rx,
            thread: Some(thread),
        })
    }

    fn send(&self, cmd: Cmd) {
        if self.cmd.send(cmd).is_err() {
            tracing::warn!("audio engine thread is gone");
        }
    }

    /// Starts `src` immediately, replacing whatever plays (and any queued next
    /// source). Probe failures arrive as [`EngineEvent::Unsupported`].
    pub fn play(&self, src: Source) {
        self.send(Cmd::Play(src));
    }

    /// Queues the source that follows the current one without a gap. The engine
    /// probes it right away. A previously queued source is replaced.
    ///
    /// If nothing is playing this behaves like [`Engine::play`].
    pub fn enqueue_next(&self, src: Source) {
        self.send(Cmd::EnqueueNext(src));
    }

    /// Drops the queued next source.
    pub fn clear_next(&self) {
        self.send(Cmd::ClearNext);
    }

    /// Pauses with a short fade. No-op when nothing plays.
    pub fn pause(&self) {
        self.send(Cmd::Pause);
    }

    /// Resumes after [`Engine::pause`] with a short fade.
    pub fn resume(&self) {
        self.send(Cmd::Resume);
    }

    /// Stops playback and forgets current and queued sources.
    pub fn stop(&self) {
        self.send(Cmd::Stop);
    }

    /// Seeks within the current track. Lands within a few milliseconds of `pos`
    /// for seekable sources and emits a fresh position anchor.
    pub fn seek(&self, pos: Duration) {
        self.send(Cmd::Seek(pos));
    }

    /// Sets the volume (0..=1), smoothed over about 5 ms.
    pub fn set_volume(&self, v: f32) {
        self.send(Cmd::SetVolume(v.clamp(0.0, 1.0)));
    }

    /// Chooses which ReplayGain value applies. Takes effect on audio decoded
    /// from now on (up to one buffer length later).
    pub fn set_replay_gain_mode(&self, m: ReplayGainMode) {
        self.send(Cmd::SetReplayGainMode(m));
    }

    /// Lists the output devices cpal can see.
    pub fn outputs() -> Vec<OutputDevice> {
        output::list_devices()
    }

    /// Switches the output device, rebuilding the stream and resampler and
    /// continuing from the current position. Emits [`EngineEvent::OutputChanged`]
    /// or [`EngineEvent::Error`].
    pub fn set_output(&self, sel: OutputSelection) {
        self.send(Cmd::SetOutput(sel));
    }

    /// The event stream. There is a single stream: clones of the receiver
    /// compete for events, so give it to one consumer.
    pub fn events(&self) -> Receiver<EngineEvent> {
        self.events.clone()
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        let _ = self.cmd.send(Cmd::Shutdown);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// A track as it travels through the ring buffer.
struct Segment {
    id: SourceId,
    info: TrackInfo,
    dec: TrackDecoder,
    /// Ring-domain frame index of the first frame of this segment.
    start_frame: u64,
    /// Track position corresponding to `start_frame`.
    start_pos: Duration,
    /// Frames generated so far (device format).
    generated: u64,
    /// Decoder reached the end of the stream.
    done: bool,
    need_next_sent: bool,
}

impl Segment {
    fn new(dec: TrackDecoder, start_frame: u64, start_pos: Duration) -> Self {
        Self {
            id: dec.id.clone(),
            info: dec.info.clone(),
            dec,
            start_frame,
            start_pos,
            generated: 0,
            done: false,
            need_next_sent: false,
        }
    }

    fn end_frame(&self) -> Option<u64> {
        self.done.then_some(self.start_frame + self.generated)
    }
}

struct Core {
    cfg: EngineConfig,
    backend: Box<dyn OutputBackend + Send>,
    out: OpenedOutput,
    events: Sender<EngineEvent>,
    volume: f32,
    rg_mode: ReplayGainMode,
    paused: bool,
    segs: VecDeque<Segment>,
    next: Option<TrackDecoder>,
    /// Decoded frames not yet in the ring buffer, with the read offset.
    carry: Vec<f32>,
    carry_pos: usize,
    /// Frames generated in the ring-buffer domain (continues `consumed`).
    gen_idx: u64,
    last_anchor: Instant,
    seen_underruns: u64,
    last_underrun_event: Option<Instant>,
    lost_reported: bool,
}

impl Core {
    fn new(
        cfg: EngineConfig,
        backend: Box<dyn OutputBackend + Send>,
        out: OpenedOutput,
        events: Sender<EngineEvent>,
        volume: f32,
    ) -> Self {
        let rg_mode = cfg.replay_gain_mode;
        let core = Self {
            cfg,
            backend,
            out,
            events,
            volume,
            rg_mode,
            paused: false,
            segs: VecDeque::new(),
            next: None,
            carry: Vec::new(),
            carry_pos: 0,
            gen_idx: 0,
            last_anchor: Instant::now(),
            seen_underruns: 0,
            last_underrun_event: None,
            lost_reported: false,
        };
        core.emit(EngineEvent::OutputChanged {
            name: core.out.name.clone(),
            sample_rate: core.out.sample_rate,
            channels: core.out.channels,
        });
        core
    }

    fn emit(&self, ev: EngineEvent) {
        let _ = self.events.send(ev);
    }

    fn rate(&self) -> u32 {
        self.out.sample_rate
    }

    fn ch(&self) -> usize {
        usize::from(self.out.channels).max(1)
    }

    fn consumed(&self) -> u64 {
        self.out.shared.consumed.load(Ordering::Acquire)
    }

    fn run(&mut self, cmds: &Receiver<Cmd>) {
        loop {
            let busy = self.has_decode_work();
            let first = if busy {
                match cmds.try_recv() {
                    Ok(c) => Some(c),
                    Err(TryRecvError::Empty) => None,
                    Err(TryRecvError::Disconnected) => return,
                }
            } else {
                match cmds.recv_timeout(IDLE_WAIT) {
                    Ok(c) => Some(c),
                    Err(crossbeam_channel::RecvTimeoutError::Timeout) => None,
                    Err(crossbeam_channel::RecvTimeoutError::Disconnected) => return,
                }
            };
            let mut pending = first;
            while let Some(cmd) = pending.take() {
                if matches!(cmd, Cmd::Shutdown) {
                    return;
                }
                self.handle(cmd);
                pending = cmds.try_recv().ok();
            }
            self.feed();
            self.tick();
        }
    }

    /// True when a decoder could produce frames right now (so do not sleep).
    fn has_decode_work(&self) -> bool {
        let room = self.out.producer.slots() >= self.ch() * 256;
        let can_decode = self.segs.back().is_some_and(|s| !s.done) || self.can_promote();
        (self.carry_pos < self.carry.len() || can_decode) && room
    }

    fn handle(&mut self, cmd: Cmd) {
        match cmd {
            Cmd::Play(src) => self.play(src),
            Cmd::EnqueueNext(src) => self.enqueue_next(src),
            Cmd::ClearNext => self.clear_next(),
            Cmd::Pause => self.pause(),
            Cmd::Resume => self.resume(),
            Cmd::Stop => self.stop(),
            Cmd::Seek(pos) => self.seek(pos),
            Cmd::SetVolume(v) => {
                self.volume = v;
                self.out.shared.volume.store(v.to_bits(), Ordering::Relaxed);
            }
            Cmd::SetReplayGainMode(m) => self.rg_mode = m,
            Cmd::SetOutput(sel) => self.set_output(&sel),
            Cmd::Shutdown => {}
        }
    }

    // ----- commands -------------------------------------------------------

    fn open(&self, src: Source) -> Option<TrackDecoder> {
        let id = src.id.clone();
        match TrackDecoder::open(src, self.rate(), self.ch()) {
            Ok(d) => Some(d),
            Err(reason) => {
                tracing::warn!(%id, %reason, "source is not playable");
                self.emit(EngineEvent::Unsupported { id, reason });
                None
            }
        }
    }

    fn play(&mut self, src: Source) {
        self.reset_playback();
        let Some(dec) = self.open(src) else { return };
        self.start_track(dec);
    }

    fn start_track(&mut self, dec: TrackDecoder) {
        self.paused = false;
        self.out.shared.paused.store(false, Ordering::Relaxed);
        self.gen_idx = self.consumed();
        let seg = Segment::new(dec, self.gen_idx, Duration::ZERO);
        self.emit(EngineEvent::Started {
            id: seg.id.clone(),
            duration: seg.info.duration,
            format: seg.info.format.clone(),
        });
        self.segs.push_back(seg);
        self.out.shared.expecting.store(true, Ordering::Relaxed);
        self.anchor();
    }

    fn enqueue_next(&mut self, src: Source) {
        if self.segs.is_empty() {
            self.play(src);
            return;
        }
        if self.segs.len() > 1 {
            // The old next track is already in the ring buffer: re-sync without it.
            self.resync_front(None, false);
        }
        if let Some(dec) = self.open(src) {
            self.next = Some(dec);
        }
    }

    fn clear_next(&mut self) {
        self.next = None;
        if self.segs.len() > 1 {
            self.resync_front(None, false);
        }
        for s in &mut self.segs {
            s.need_next_sent = false;
        }
    }

    fn pause(&mut self) {
        if self.segs.is_empty() || self.paused {
            return;
        }
        self.paused = true;
        self.out.shared.paused.store(true, Ordering::Relaxed);
        // Let the fade finish so the anchor holds the settled position.
        std::thread::sleep(Duration::from_millis(12));
        self.anchor();
    }

    fn resume(&mut self) {
        if self.segs.is_empty() || !self.paused {
            return;
        }
        self.paused = false;
        self.out.shared.paused.store(false, Ordering::Relaxed);
        self.anchor();
    }

    fn stop(&mut self) {
        self.reset_playback();
        self.paused = false;
        self.out.shared.paused.store(false, Ordering::Relaxed);
        self.emit(EngineEvent::Stopped);
    }

    fn seek(&mut self, pos: Duration) {
        if self.segs.is_empty() {
            return;
        }
        self.resync_front(Some(pos), true);
        self.anchor();
    }

    fn set_output(&mut self, sel: &OutputSelection) {
        let pos = self.front_position();
        let new = match self.backend.open(sel, self.cfg.buffer, self.volume) {
            Ok(o) => o,
            Err(e) => {
                self.emit(EngineEvent::Error {
                    id: self.segs.front().map(|s| s.id.clone()),
                    message: e.to_string(),
                });
                return;
            }
        };
        new.shared.paused.store(self.paused, Ordering::Relaxed);
        let expecting = self.out.shared.expecting.load(Ordering::Relaxed);
        new.shared.expecting.store(expecting, Ordering::Relaxed);
        self.out = new;
        self.seen_underruns = 0;
        self.lost_reported = false;
        let (rate, ch) = (self.rate(), self.ch());
        for s in &mut self.segs {
            s.dec.set_device(rate, ch);
        }
        if let Some(n) = &mut self.next {
            n.set_device(rate, ch);
        }
        self.emit(EngineEvent::OutputChanged {
            name: self.out.name.clone(),
            sample_rate: rate,
            channels: self.out.channels,
        });
        if !self.segs.is_empty() {
            self.resync_front(Some(pos), true);
            self.anchor();
        }
    }

    // ----- state helpers --------------------------------------------------

    /// Drops all tracks and silences the ring buffer.
    fn reset_playback(&mut self) {
        self.flush();
        self.segs.clear();
        self.next = None;
        self.out.shared.expecting.store(false, Ordering::Relaxed);
    }

    /// Asks the renderer to drain the ring buffer and waits for it.
    fn flush(&mut self) {
        let req = self.out.shared.flush_req.fetch_add(1, Ordering::AcqRel) + 1;
        let start = Instant::now();
        while self.out.shared.flush_ack.load(Ordering::Acquire) != req {
            if start.elapsed() > FLUSH_TIMEOUT {
                tracing::warn!("audio callback did not acknowledge flush");
                break;
            }
            std::thread::sleep(Duration::from_micros(200));
        }
        self.carry.clear();
        self.carry_pos = 0;
        self.gen_idx = self.consumed();
    }

    /// Re-positions the front track at `pos` (or where it currently is) and
    /// discards everything buffered after it. With `keep_next`, a following
    /// track that was already promoted goes back to the queue.
    fn resync_front(&mut self, pos: Option<Duration>, keep_next: bool) {
        let pos = pos.unwrap_or_else(|| self.front_position());
        let Some(front) = self.segs.front_mut() else {
            return;
        };
        if let Err(msg) = front.dec.seek(pos) {
            let id = front.id.clone();
            tracing::warn!(%id, %msg, "seek failed");
            self.emit(EngineEvent::Error {
                id: Some(id),
                message: msg,
            });
            return;
        }
        self.flush();
        let mut segs = std::mem::take(&mut self.segs);
        let Some(mut front) = segs.pop_front() else {
            return;
        };
        if keep_next
            && self.next.is_none()
            && let Some(second) = segs.pop_front()
        {
            self.next = Some(second.dec);
        }
        front.start_frame = self.gen_idx;
        front.start_pos = pos.min(front.info.duration.unwrap_or(Duration::MAX));
        front.generated = 0;
        front.done = false;
        let mut segs = VecDeque::new();
        segs.push_back(front);
        self.segs = segs;
        self.out.shared.expecting.store(true, Ordering::Relaxed);
    }

    fn position_in(&self, seg: &Segment, consumed: u64) -> Duration {
        let frames = consumed.saturating_sub(seg.start_frame);
        let pos = seg.start_pos + Duration::from_secs_f64(frames as f64 / f64::from(self.rate()));
        seg.info.duration.map_or(pos, |d| pos.min(d))
    }

    fn front_position(&self) -> Duration {
        self.segs
            .front()
            .map_or(Duration::ZERO, |s| self.position_in(s, self.consumed()))
    }

    fn anchor(&mut self) {
        let Some(seg) = self.segs.front() else { return };
        let a = PositionAnchor {
            id: seg.id.clone(),
            position: self.position_in(seg, self.consumed()),
            at: Instant::now(),
            playing: !self.paused,
        };
        self.last_anchor = a.at;
        self.emit(EngineEvent::Position(a));
    }

    // ----- decoding -------------------------------------------------------

    fn can_promote(&self) -> bool {
        self.next.is_some()
            && !self.segs.is_empty()
            && self.segs.len() < 2
            && self.segs.back().is_some_and(|s| s.done)
    }

    /// Pushes `carry` into the ring, then decodes more until the ring is full or
    /// the per-iteration budget is spent.
    fn feed(&mut self) {
        for _ in 0..MAX_STEPS {
            self.push_carry();
            if self.carry_pos < self.carry.len() {
                break;
            }
            if self.can_promote()
                && let Some(dec) = self.next.take()
            {
                let seg = Segment::new(dec, self.gen_idx, Duration::ZERO);
                self.segs.push_back(seg);
            }
            if !self.decode_one() {
                break;
            }
        }
        let working =
            self.segs.back().is_some_and(|s| !s.done) || self.carry_pos < self.carry.len();
        self.out.shared.expecting.store(working, Ordering::Relaxed);
    }

    fn push_carry(&mut self) {
        if self.carry_pos >= self.carry.len() {
            return;
        }
        let ch = self.ch();
        let slots = self.out.producer.slots() / ch * ch;
        let n = slots.min(self.carry.len() - self.carry_pos);
        if n == 0 {
            return;
        }
        let (pushed, _) = self
            .out
            .producer
            .push_partial_slice(&self.carry[self.carry_pos..self.carry_pos + n]);
        self.carry_pos += pushed.len();
        if self.carry_pos >= self.carry.len() {
            self.carry.clear();
            self.carry_pos = 0;
        }
    }

    /// Decodes one packet of the head track. Returns false if there is nothing to decode.
    fn decode_one(&mut self) -> bool {
        let mode = self.rg_mode;
        let preamp = self.cfg.replay_gain_preamp_db;
        let ch = self.ch();
        let Some(seg) = self.segs.back_mut().filter(|s| !s.done) else {
            return false;
        };
        let gain = seg.dec.gain(mode, preamp);
        let before = self.carry.len();
        let result = seg.dec.step(gain, &mut self.carry);
        let frames = ((self.carry.len() - before) / ch) as u64;
        seg.generated += frames;
        self.gen_idx += frames;
        match result {
            Ok(Step::More) => true,
            Ok(Step::Done) => {
                seg.done = true;
                true
            }
            Err(reason) => {
                let id = seg.id.clone();
                tracing::warn!(%id, %reason, "decode failed");
                if seg.generated == 0 {
                    self.segs.pop_back();
                    self.emit(EngineEvent::Unsupported { id, reason });
                } else {
                    seg.done = true;
                }
                true
            }
        }
    }

    // ----- position, transitions, ends -------------------------------------

    fn tick(&mut self) {
        let shared: Arc<Shared> = self.out.shared.clone();
        if shared.device_lost.load(Ordering::Acquire) && !self.lost_reported {
            self.lost_reported = true;
            self.emit(EngineEvent::Error {
                id: self.segs.front().map(|s| s.id.clone()),
                message: "output device lost".into(),
            });
        }
        let under = shared.underruns.load(Ordering::Relaxed);
        if under != self.seen_underruns {
            self.seen_underruns = under;
            let due = self
                .last_underrun_event
                .is_none_or(|t| t.elapsed() >= Duration::from_secs(1));
            if due && !self.paused {
                self.last_underrun_event = Some(Instant::now());
                self.emit(EngineEvent::Underrun);
            }
        }
        if self.segs.is_empty() {
            return;
        }
        let consumed = self.consumed();
        let mut transitioned = false;
        while self.segs.len() >= 2 && consumed >= self.segs[1].start_frame {
            let Some(old) = self.segs.pop_front() else {
                break;
            };
            let new = &self.segs[0];
            self.emit(EngineEvent::Transitioned {
                from: old.id,
                to: new.id.clone(),
                duration: new.info.duration,
                format: new.info.format.clone(),
            });
            transitioned = true;
        }
        if self.segs.len() == 1
            && let Some(end) = self.segs[0].end_frame()
            && consumed >= end
            && self.carry_pos >= self.carry.len()
            && self.next.is_none()
        {
            if let Some(seg) = self.segs.pop_front() {
                self.emit(EngineEvent::TrackEnded { id: seg.id });
            }
            return;
        }
        self.check_need_next(consumed);
        if transitioned || (!self.paused && self.last_anchor.elapsed() >= ANCHOR_EVERY) {
            self.anchor();
        }
    }

    fn check_need_next(&mut self, consumed: u64) {
        if self.segs.len() != 1 || self.next.is_some() {
            return;
        }
        let lead = self.cfg.need_next_lead;
        let seg = &self.segs[0];
        if seg.need_next_sent {
            return;
        }
        let near_end = seg.done
            || seg
                .info
                .duration
                .is_some_and(|d| d.saturating_sub(self.position_in(seg, consumed)) <= lead);
        if near_end {
            let id = seg.id.clone();
            self.segs[0].need_next_sent = true;
            self.emit(EngineEvent::NeedNext { id });
        }
    }
}
