//! Shared helpers for the engine tests: WAV writing, signal generation,
//! reference decoding and event waiting.
#![allow(dead_code)]

use std::time::{Duration, Instant};

use crossbeam_channel::Receiver;
use ndp_audio::{
    Engine, EngineConfig, EngineEvent, NullCapture, NullOutputConfig, OutputSelection,
};
use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;

/// 16-bit PCM WAV from interleaved f32 samples.
pub fn wav_i16(samples: &[f32], rate: u32, channels: u16) -> Vec<u8> {
    let data: Vec<u8> = samples
        .iter()
        .flat_map(|s| ((s.clamp(-1.0, 1.0) * 32767.0).round() as i16).to_le_bytes())
        .collect();
    wav(1, 16, &data, rate, channels)
}

/// 32-bit float WAV from interleaved f32 samples.
pub fn wav_f32(samples: &[f32], rate: u32, channels: u16) -> Vec<u8> {
    let data: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
    wav(3, 32, &data, rate, channels)
}

fn wav(format: u16, bits: u16, data: &[u8], rate: u32, channels: u16) -> Vec<u8> {
    let block = channels * bits / 8;
    let mut v = Vec::with_capacity(data.len() + 44);
    v.extend_from_slice(b"RIFF");
    v.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
    v.extend_from_slice(b"WAVEfmt ");
    v.extend_from_slice(&16u32.to_le_bytes());
    v.extend_from_slice(&format.to_le_bytes());
    v.extend_from_slice(&channels.to_le_bytes());
    v.extend_from_slice(&rate.to_le_bytes());
    v.extend_from_slice(&(rate * u32::from(block)).to_le_bytes());
    v.extend_from_slice(&block.to_le_bytes());
    v.extend_from_slice(&bits.to_le_bytes());
    v.extend_from_slice(b"data");
    v.extend_from_slice(&(data.len() as u32).to_le_bytes());
    v.extend_from_slice(data);
    v
}

/// Interleaved stereo sine: left is sin, right is cos, so channels differ.
pub fn sine_stereo(freq: f64, rate: u32, start_frame: usize, frames: usize, amp: f32) -> Vec<f32> {
    let mut v = Vec::with_capacity(frames * 2);
    for i in start_frame..start_frame + frames {
        let ph = 2.0 * std::f64::consts::PI * freq * i as f64 / f64::from(rate);
        v.push(amp * ph.sin() as f32);
        v.push(amp * ph.cos() as f32);
    }
    v
}

/// Decodes a whole file natively (no conversion), as the reference.
pub fn decode_all(bytes: &[u8], ext: &str) -> Vec<f32> {
    let mss = MediaSourceStream::new(
        Box::new(std::io::Cursor::new(bytes.to_vec())),
        Default::default(),
    );
    let mut hint = Hint::new();
    hint.with_extension(ext);
    let mut format = symphonia::default::get_probe()
        .probe(
            &hint,
            mss,
            FormatOptions::default(),
            MetadataOptions::default(),
        )
        .expect("probe");
    let track = format.default_track(TrackType::Audio).expect("track");
    let id = track.id;
    let mut dec = symphonia::default::get_codecs()
        .make_audio_decoder(
            track
                .codec_params
                .as_ref()
                .and_then(|p| p.audio())
                .expect("params"),
            &AudioDecoderOptions::default(),
        )
        .expect("decoder");
    let mut out = Vec::new();
    let mut tmp = Vec::new();
    while let Ok(Some(p)) = format.next_packet() {
        if p.track_id != id {
            continue;
        }
        if let Ok(buf) = dec.decode(&p) {
            buf.copy_to_vec_interleaved::<f32>(&mut tmp);
            out.extend_from_slice(&tmp);
        }
    }
    out
}

/// A headless engine writing to a capturing null output.
pub fn null_engine(rate: u32, channels: u16, realtime: bool) -> (Engine, NullCapture) {
    null_engine_with(rate, channels, realtime, |_| {})
}

pub fn null_engine_with(
    rate: u32,
    channels: u16,
    realtime: bool,
    tweak: impl FnOnce(&mut EngineConfig),
) -> (Engine, NullCapture) {
    let (mut null, cap) = NullOutputConfig::capturing(rate, channels);
    null.realtime = realtime;
    let mut cfg = EngineConfig {
        output: OutputSelection::Null(null),
        ..EngineConfig::default()
    };
    tweak(&mut cfg);
    (Engine::new(cfg).expect("engine"), cap)
}

/// Pulls events until `f` returns `Some`, or panics after `timeout`.
pub fn wait_for<T>(
    rx: &Receiver<EngineEvent>,
    timeout: Duration,
    what: &str,
    mut f: impl FnMut(&EngineEvent) -> Option<T>,
) -> T {
    let deadline = Instant::now() + timeout;
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        match rx.recv_timeout(left) {
            Ok(ev) => {
                if let Some(v) = f(&ev) {
                    return v;
                }
            }
            Err(_) => panic!("timed out waiting for {what}"),
        }
    }
}

/// Waits until the capture holds at least `samples` samples.
pub fn wait_capture(cap: &NullCapture, samples: usize, timeout: Duration) {
    let deadline = Instant::now() + timeout;
    while cap.len() < samples {
        assert!(
            Instant::now() < deadline,
            "capture stuck at {} of {samples}",
            cap.len()
        );
        std::thread::sleep(Duration::from_millis(2));
    }
}

pub fn max_abs_diff(a: &[f32], b: &[f32]) -> f32 {
    a.iter()
        .zip(b)
        .map(|(x, y)| (x - y).abs())
        .fold(0.0, f32::max)
}

pub const T: Duration = Duration::from_secs(20);
