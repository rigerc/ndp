//! Channel layout conversion and sample-rate conversion.

use rubato::audioadapter_buffers::direct::InterleavedSlice;
use rubato::{Async, FixedAsync, Resampler, SincInterpolationParameters, WindowFunction};
use symphonia::core::audio::{Channels, Position};

use crate::types::{AudioError, Result};

/// Input chunk size of the resampler in frames.
const CHUNK: usize = 1024;

/// Builds the `dst x src` mixing matrix (row major, rows are output channels).
fn mix_matrix(src: &Channels, src_ch: usize, dst_ch: usize) -> Vec<f32> {
    let mut m = vec![0.0f32; dst_ch * src_ch];
    let set = |m: &mut Vec<f32>, d: usize, s: usize, v: f32| m[d * src_ch + s] = v;
    if src_ch == dst_ch {
        for i in 0..src_ch {
            set(&mut m, i, i, 1.0);
        }
    } else if src_ch == 1 {
        // Mono goes to the front pair (or the single output).
        for d in 0..dst_ch.min(2) {
            set(&mut m, d, 0, 1.0);
        }
    } else if dst_ch == 1 {
        for s in 0..src_ch {
            set(&mut m, 0, s, 1.0 / src_ch as f32);
        }
    } else if dst_ch == 2 {
        let idx = |p: Position| src.get_canonical_index_for_positioned_channel(p);
        match (idx(Position::FRONT_LEFT), idx(Position::FRONT_RIGHT)) {
            (Some(l), Some(r)) => {
                set(&mut m, 0, l, 1.0);
                set(&mut m, 1, r, 1.0);
                let k = std::f32::consts::FRAC_1_SQRT_2;
                if let Some(c) = idx(Position::FRONT_CENTER) {
                    set(&mut m, 0, c, k);
                    set(&mut m, 1, c, k);
                }
                for p in [Position::REAR_LEFT, Position::SIDE_LEFT] {
                    if let Some(i) = idx(p) {
                        set(&mut m, 0, i, k);
                    }
                }
                for p in [Position::REAR_RIGHT, Position::SIDE_RIGHT] {
                    if let Some(i) = idx(p) {
                        set(&mut m, 1, i, k);
                    }
                }
                // Normalise so a full-scale input cannot clip.
                let peak = (0..2)
                    .map(|d| m[d * src_ch..(d + 1) * src_ch].iter().sum::<f32>())
                    .fold(1.0f32, f32::max);
                for v in &mut m {
                    *v /= peak;
                }
            }
            _ => {
                set(&mut m, 0, 0, 1.0);
                set(&mut m, 1, 1, 1.0);
            }
        }
    } else {
        for i in 0..src_ch.min(dst_ch) {
            set(&mut m, i, i, 1.0);
        }
    }
    m
}

struct Rs {
    inner: Async<f32>,
    ratio: f64,
    /// Output frames still to be discarded (filter delay).
    skip: usize,
    in_total: u64,
    out_total: u64,
    pending: Vec<f32>,
    scratch: Vec<f32>,
}

/// Converts decoded audio to the device layout and rate.
pub(crate) struct Converter {
    src_ch: usize,
    dst_ch: usize,
    matrix: Option<Vec<f32>>,
    mixed: Vec<f32>,
    rs: Option<Rs>,
}

impl Converter {
    pub fn new(
        src_rate: u32,
        src_layout: &Channels,
        src_ch: usize,
        dst_rate: u32,
        dst_ch: usize,
    ) -> Result<Self> {
        // Same channel count is an identity: skip the multiply.
        let matrix = (src_ch != dst_ch).then(|| mix_matrix(src_layout, src_ch, dst_ch));
        let rs = if src_rate == dst_rate {
            None
        } else {
            let ratio = f64::from(dst_rate) / f64::from(src_rate);
            let params = SincInterpolationParameters::new(128, WindowFunction::BlackmanHarris2);
            let inner =
                Async::<f32>::new_sinc(ratio, 1.1, &params, CHUNK, dst_ch, FixedAsync::Input)
                    .map_err(|e| AudioError::Unsupported(format!("resampler: {e}")))?;
            let scratch = vec![0.0; inner.output_frames_max() * dst_ch];
            let skip = inner.output_delay();
            Some(Rs {
                inner,
                ratio,
                skip,
                in_total: 0,
                out_total: 0,
                pending: Vec::new(),
                scratch,
            })
        };
        Ok(Self {
            src_ch,
            dst_ch,
            matrix,
            mixed: Vec::new(),
            rs,
        })
    }

    /// Resets filter state after a seek.
    pub fn reset(&mut self) {
        self.mixed.clear();
        if let Some(rs) = &mut self.rs {
            rs.inner.reset();
            rs.skip = rs.inner.output_delay();
            rs.in_total = 0;
            rs.out_total = 0;
            rs.pending.clear();
        }
    }

    /// Converts `input` (interleaved, source layout) and appends device frames to `out`.
    pub fn push(&mut self, input: &[f32], out: &mut Vec<f32>) {
        let frames = input.len() / self.src_ch;
        if self.matrix.is_none() && self.rs.is_none() {
            out.extend_from_slice(input);
            return;
        }
        let mixed: &[f32] = if let Some(m) = &self.matrix {
            self.mixed.clear();
            self.mixed.reserve(frames * self.dst_ch);
            for f in input.chunks_exact(self.src_ch) {
                for d in 0..self.dst_ch {
                    let row = &m[d * self.src_ch..(d + 1) * self.src_ch];
                    self.mixed.push(row.iter().zip(f).map(|(a, b)| a * b).sum());
                }
            }
            &self.mixed
        } else {
            input
        };
        match &mut self.rs {
            None => out.extend_from_slice(mixed),
            Some(rs) => {
                rs.pending.extend_from_slice(mixed);
                rs.in_total += frames as u64;
                Self::run(rs, self.dst_ch, out, false);
            }
        }
    }

    /// Flushes the resampler at the end of a track.
    pub fn finish(&mut self, out: &mut Vec<f32>) {
        let dst_ch = self.dst_ch;
        if let Some(rs) = &mut self.rs {
            Self::run(rs, dst_ch, out, true);
        }
    }

    fn run(rs: &mut Rs, ch: usize, out: &mut Vec<f32>, flush: bool) {
        loop {
            let need = rs.inner.input_frames_next();
            let have = rs.pending.len() / ch;
            let partial = if have >= need {
                None
            } else if flush && have > 0 {
                // Pad the short final chunk with silence up to a full chunk.
                rs.pending.resize(need * ch, 0.0);
                Some(have)
            } else {
                break;
            };
            let out_frames = rs.inner.output_frames_next();
            let (Ok(inp), Ok(mut outp)) = (
                InterleavedSlice::new(&rs.pending[..need * ch], ch, need),
                InterleavedSlice::new_mut(&mut rs.scratch[..out_frames * ch], ch, out_frames),
            ) else {
                break;
            };
            let indexing = partial.map(|n| rubato::Indexing::new().partial_len(n));
            let Ok((_, written)) = rs
                .inner
                .process_into_buffer(&inp, &mut outp, indexing.as_ref())
            else {
                break;
            };
            rs.pending.drain(..need * ch);
            Self::emit(rs, ch, written, out);
        }
        if flush {
            let expected = (rs.in_total as f64 * rs.ratio).round() as u64;
            // Push zeros through until the delayed tail has come out.
            let mut guard = 0;
            while rs.out_total < expected && guard < 64 {
                guard += 1;
                let out_frames = rs.inner.output_frames_next();
                let Ok(mut outp) =
                    InterleavedSlice::new_mut(&mut rs.scratch[..out_frames * ch], ch, out_frames)
                else {
                    break;
                };
                let need = rs.inner.input_frames_next();
                let silence = vec![0.0f32; need * ch];
                let Ok(inp) = InterleavedSlice::new(&silence[..], ch, need) else {
                    break;
                };
                let indexing = rubato::Indexing::new().partial_len(0);
                let Ok((_, written)) =
                    rs.inner
                        .process_into_buffer(&inp, &mut outp, Some(&indexing))
                else {
                    break;
                };
                Self::emit(rs, ch, written, out);
            }
            // Drop anything beyond the exact expected length.
            if rs.out_total > expected {
                let extra = (rs.out_total - expected) as usize;
                out.truncate(out.len().saturating_sub(extra * ch));
                rs.out_total = expected;
            }
        }
    }

    fn emit(rs: &mut Rs, ch: usize, written: usize, out: &mut Vec<f32>) {
        let skip = rs.skip.min(written);
        rs.skip -= skip;
        let kept = &rs.scratch[skip * ch..written * ch];
        out.extend_from_slice(kept);
        rs.out_total += (written - skip) as u64;
    }
}
