//! One opened track: probing, decoding, conversion and ReplayGain.

use std::time::Duration;

use symphonia::core::audio::Channels;
use symphonia::core::codecs::audio::{AudioDecoder, AudioDecoderOptions};
use symphonia::core::errors::Error as SymError;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, FormatReader, SeekMode, SeekTo, TrackType};
use symphonia::core::io::{MediaSourceStream, MediaSourceStreamOptions};
use symphonia::core::meta::MetadataOptions;
use symphonia::core::units::{Time, TimeBase, Timestamp};

use crate::convert::Converter;
use crate::types::{AudioFormatInfo, ReplayGainInfo, ReplayGainMode, Source, SourceId};

/// Static facts about an opened track.
#[derive(Clone, Debug)]
pub(crate) struct TrackInfo {
    pub duration: Option<Duration>,
    pub format: AudioFormatInfo,
}

/// Result of decoding one packet.
pub(crate) enum Step {
    /// Frames were appended (possibly none, e.g. a skipped corrupt packet).
    More,
    /// End of stream; the converter was flushed and its tail appended.
    Done,
}

pub(crate) struct TrackDecoder {
    pub id: SourceId,
    pub info: TrackInfo,
    format: Box<dyn FormatReader>,
    decoder: Box<dyn AudioDecoder>,
    track_id: u32,
    src_rate: u32,
    time_base: Option<TimeBase>,
    replay_gain: Option<ReplayGainInfo>,
    dev_rate: u32,
    dev_ch: usize,
    converter: Option<Converter>,
    scratch: Vec<f32>,
    /// After a seek: the exact timestamp wanted, until the first packet fixed the skip.
    seek_target: Option<Timestamp>,
    /// Source frames still to be dropped after a seek.
    skip_frames: u64,
    last_gain: f32,
    finished: bool,
}

impl TrackDecoder {
    /// Probes `src` and prepares a decoder. The error is a user-readable reason.
    pub fn open(src: Source, dev_rate: u32, dev_ch: usize) -> Result<Self, String> {
        let Source {
            id,
            reader,
            hint_extension,
            replay_gain,
        } = src;
        let mss = MediaSourceStream::new(reader, MediaSourceStreamOptions::default());
        let mut hint = Hint::new();
        if let Some(ext) = &hint_extension {
            hint.with_extension(ext);
        }
        let format = symphonia::default::get_probe()
            .probe(
                &hint,
                mss,
                FormatOptions::default(),
                MetadataOptions::default(),
            )
            .map_err(|e| format!("probe failed: {e}"))?;
        let track = format
            .default_track(TrackType::Audio)
            .or_else(|| format.first_track(TrackType::Audio))
            .ok_or_else(|| "no audio track".to_string())?;
        let params = track
            .codec_params
            .as_ref()
            .and_then(|p| p.audio())
            .ok_or_else(|| "missing audio codec parameters".to_string())?;
        let decoder = symphonia::default::get_codecs()
            .make_audio_decoder(params, &AudioDecoderOptions::default())
            .map_err(|e| format!("unsupported codec: {e}"))?;
        let src_rate = params
            .sample_rate
            .ok_or_else(|| "unknown sample rate".to_string())?;
        let channels = params.channels.as_ref().map_or(0, Channels::count);
        let time_base = track.time_base;
        let duration = track
            .num_frames
            .map(|n| Duration::from_secs_f64(n as f64 / f64::from(src_rate)))
            .or_else(|| {
                let tb = time_base?;
                let t = tb.calc_duration(track.duration?)?;
                Some(Duration::from_secs_f64(t.as_secs_f64().max(0.0)))
            });
        let info = TrackInfo {
            duration,
            format: AudioFormatInfo {
                codec: decoder.codec_info().short_name.to_string(),
                sample_rate: src_rate,
                bit_depth: params.bits_per_sample,
                channels: u16::try_from(channels).unwrap_or(0),
            },
        };
        let track_id = track.id;
        Ok(Self {
            id,
            info,
            format,
            decoder,
            track_id,
            src_rate,
            time_base,
            replay_gain,
            dev_rate,
            dev_ch,
            converter: None,
            scratch: Vec::new(),
            seek_target: None,
            skip_frames: 0,
            last_gain: 1.0,
            finished: false,
        })
    }

    /// Retargets the output format (device switch). Call [`Self::seek`] afterwards
    /// to realign the stream.
    pub fn set_device(&mut self, rate: u32, channels: usize) {
        self.dev_rate = rate;
        self.dev_ch = channels;
        self.converter = None;
    }

    /// ReplayGain linear factor for `mode`, with clipping prevention from the peak.
    pub fn gain(&self, mode: ReplayGainMode, preamp_db: f32) -> f32 {
        replay_gain_factor(self.replay_gain.as_ref(), mode, preamp_db)
    }

    /// Seeks to `pos` (accurately: frames before `pos` are dropped while decoding).
    pub fn seek(&mut self, pos: Duration) -> Result<(), String> {
        let max = self.info.duration.unwrap_or(Duration::MAX);
        let pos = pos.min(max);
        let time = Time::try_from_secs_f64(pos.as_secs_f64())
            .ok_or_else(|| "seek position out of range".to_string())?;
        let seeked = self
            .format
            .seek(
                SeekMode::Accurate,
                SeekTo::Time {
                    time,
                    track_id: Some(self.track_id),
                },
            )
            .map_err(|e| format!("seek failed: {e}"))?;
        self.decoder.reset();
        if let Some(c) = &mut self.converter {
            c.reset();
        }
        self.seek_target = Some(seeked.required_ts);
        self.skip_frames = 0;
        self.finished = false;
        Ok(())
    }

    fn ticks_to_frames(&self, ticks: i64) -> u64 {
        if ticks <= 0 {
            return 0;
        }
        match self.time_base {
            Some(tb) => tb
                .calc_duration(symphonia::core::units::Duration::new(ticks as u64))
                .map_or(0, |t| {
                    (t.as_secs_f64() * f64::from(self.src_rate)).round() as u64
                }),
            None => ticks as u64,
        }
    }

    /// Decodes one packet and appends device-format frames (gain applied) to `out`.
    pub fn step(&mut self, gain: f32, out: &mut Vec<f32>) -> Result<Step, String> {
        if self.finished {
            return Ok(Step::Done);
        }
        let packet = match self.format.next_packet() {
            Ok(Some(p)) => p,
            Ok(None) => return Ok(self.finish(gain, out)),
            Err(SymError::ResetRequired) => return Ok(self.finish(gain, out)),
            Err(SymError::IoError(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
                return Ok(self.finish(gain, out));
            }
            Err(e) => return Err(format!("read failed: {e}")),
        };
        if packet.track_id != self.track_id {
            return Ok(Step::More);
        }
        if let Some(target) = self.seek_target.take() {
            let ticks = target.get() - packet.pts.get();
            self.skip_frames = self.ticks_to_frames(ticks);
        }
        let decoded = match self.decoder.decode(&packet) {
            Ok(d) => d,
            Err(SymError::DecodeError(_) | SymError::IoError(_)) => return Ok(Step::More),
            Err(e) => return Err(format!("decode failed: {e}")),
        };
        let spec = decoded.spec().clone();
        let src_ch = spec.channels().count();
        if src_ch == 0 || decoded.frames() == 0 {
            return Ok(Step::More);
        }
        self.scratch.resize(decoded.samples_interleaved(), 0.0);
        decoded.copy_to_slice_interleaved::<f32, _>(&mut self.scratch);
        let mut start = 0;
        if self.skip_frames > 0 {
            let drop = (self.skip_frames as usize).min(self.scratch.len() / src_ch);
            self.skip_frames -= drop as u64;
            start = drop * src_ch;
        }
        if start >= self.scratch.len() {
            return Ok(Step::More);
        }
        if self.converter.is_none() {
            self.converter = Some(
                Converter::new(
                    spec.rate(),
                    spec.channels(),
                    src_ch,
                    self.dev_rate,
                    self.dev_ch,
                )
                .map_err(|e| e.to_string())?,
            );
        }
        let before = out.len();
        if let Some(conv) = &mut self.converter {
            conv.push(&self.scratch[start..], out);
        }
        self.apply_gain(gain, &mut out[before..]);
        Ok(Step::More)
    }

    fn finish(&mut self, gain: f32, out: &mut Vec<f32>) -> Step {
        let before = out.len();
        if let Some(conv) = &mut self.converter {
            conv.finish(out);
        }
        self.apply_gain(gain, &mut out[before..]);
        self.finished = true;
        Step::Done
    }

    /// Applies `gain`, interpolating from the previous value to avoid a step.
    fn apply_gain(&mut self, gain: f32, samples: &mut [f32]) {
        let from = self.last_gain;
        self.last_gain = gain;
        if samples.is_empty() {
            return;
        }
        if (from - gain).abs() < f32::EPSILON {
            if (gain - 1.0).abs() > f32::EPSILON {
                for s in samples {
                    *s *= gain;
                }
            }
            return;
        }
        let frames = (samples.len() / self.dev_ch).max(1);
        for (i, f) in samples.chunks_mut(self.dev_ch).enumerate() {
            let g = from + (gain - from) * (i as f32 / frames as f32);
            for s in f {
                *s *= g;
            }
        }
    }
}

/// ReplayGain scale factor for the given tags and mode. Reduced if the peak
/// would otherwise clip. Returns 1.0 when disabled or untagged.
pub(crate) fn replay_gain_factor(
    rg: Option<&ReplayGainInfo>,
    mode: ReplayGainMode,
    preamp_db: f32,
) -> f32 {
    let Some(rg) = rg else { return 1.0 };
    let (gain, peak) = match mode {
        ReplayGainMode::Off => return 1.0,
        ReplayGainMode::Track => (rg.track_gain_db, rg.track_peak),
        ReplayGainMode::Album => (
            rg.album_gain_db.or(rg.track_gain_db),
            if rg.album_gain_db.is_some() {
                rg.album_peak
            } else {
                rg.track_peak
            },
        ),
    };
    let Some(gain) = gain else { return 1.0 };
    let mut lin = 10f32.powf((gain + preamp_db) / 20.0);
    if let Some(p) = peak.filter(|p| *p > 0.0) {
        lin = lin.min(1.0 / p);
    }
    lin
}
