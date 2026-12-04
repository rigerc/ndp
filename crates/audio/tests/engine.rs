//! Offline engine tests. Everything renders to the null output.

mod common;

use std::process::Command;
use std::time::Duration;

use common::*;
use ndp_audio::{EngineEvent, ReplayGainInfo, ReplayGainMode, Source};

fn drain_until_ended(
    rx: &crossbeam_channel::Receiver<EngineEvent>,
    last: &str,
) -> Vec<EngineEvent> {
    let mut seen = Vec::new();
    wait_for(rx, T, "TrackEnded", |ev| {
        seen.push(ev.clone());
        matches!(ev, EngineEvent::TrackEnded { id } if id.as_str() == last).then_some(())
    });
    seen
}

fn transitions(events: &[EngineEvent]) -> Vec<(String, String)> {
    events
        .iter()
        .filter_map(|e| match e {
            EngineEvent::Transitioned { from, to, .. } => Some((from.to_string(), to.to_string())),
            _ => None,
        })
        .collect()
}

#[test]
fn gapless_three_segments_has_no_gap() {
    let rate = 44_100;
    let lens = [30_011usize, 45_007, 22_003];
    let mut start = 0;
    let mut files = Vec::new();
    for len in lens {
        files.push(wav_i16(&sine_stereo(440.0, rate, start, len, 0.8), rate, 2));
        start += len;
    }
    let expected: Vec<f32> = files.iter().flat_map(|f| decode_all(f, "wav")).collect();
    assert_eq!(expected.len(), (lens.iter().sum::<usize>()) * 2);

    let (engine, cap) = null_engine(rate, 2, false);
    let rx = engine.events();
    engine.play(Source::from_bytes("a", files[0].clone()).with_hint("wav"));
    engine.enqueue_next(Source::from_bytes("b", files[1].clone()).with_hint("wav"));
    let mut queued_c = false;
    let mut seen = Vec::new();
    wait_for(&rx, T, "TrackEnded c", |ev| {
        seen.push(ev.clone());
        if let EngineEvent::Transitioned { to, .. } = ev
            && to.as_str() == "b"
            && !queued_c
        {
            queued_c = true;
            engine.enqueue_next(Source::from_bytes("c", files[2].clone()).with_hint("wav"));
        }
        matches!(ev, EngineEvent::TrackEnded { id } if id.as_str() == "c").then_some(())
    });
    wait_capture(&cap, expected.len(), T);
    let got = cap.samples();
    assert_eq!(got.len(), expected.len(), "rendered length");
    assert!(
        max_abs_diff(&got, &expected) < 1e-6,
        "rendered audio differs from decoded files"
    );
    assert_eq!(
        transitions(&seen),
        vec![("a".into(), "b".into()), ("b".into(), "c".into())]
    );
    assert!(
        !seen
            .iter()
            .any(|e| matches!(e, EngineEvent::TrackEnded { id } if id.as_str() != "c"))
    );
}

#[test]
fn gapless_with_late_enqueue_while_tail_is_buffered() {
    // The next source arrives only after the current decoder hit the end of its stream.
    let rate = 44_100;
    let a = wav_i16(&sine_stereo(300.0, rate, 0, 8_000, 0.5), rate, 2);
    let b = wav_i16(&sine_stereo(300.0, rate, 8_000, 8_000, 0.5), rate, 2);
    let expected: Vec<f32> = [&a, &b].iter().flat_map(|f| decode_all(f, "wav")).collect();
    let (engine, cap) = null_engine(rate, 2, true);
    let rx = engine.events();
    engine.play(Source::from_bytes("a", a).with_hint("wav"));
    wait_for(&rx, T, "NeedNext a", |e| {
        matches!(e, EngineEvent::NeedNext { .. }).then_some(())
    });
    engine.enqueue_next(Source::from_bytes("b", b).with_hint("wav"));
    drain_until_ended(&rx, "b");
    wait_capture(&cap, expected.len(), T);
    assert_eq!(cap.len(), expected.len());
    assert!(max_abs_diff(&cap.samples(), &expected) < 1e-6);
}

#[test]
fn started_reports_duration_and_format() {
    let rate = 22_050;
    let f = wav_i16(&sine_stereo(100.0, rate, 0, 22_050, 0.5), rate, 2);
    let (engine, _cap) = null_engine(rate, 2, false);
    let rx = engine.events();
    engine.play(Source::from_bytes("x", f).with_hint("wav"));
    let (dur, fmt) = wait_for(&rx, T, "Started", |e| match e {
        EngineEvent::Started {
            duration, format, ..
        } => Some((*duration, format.clone())),
        _ => None,
    });
    let dur = dur.expect("duration");
    assert!((dur.as_secs_f64() - 1.0).abs() < 0.001, "{dur:?}");
    assert_eq!(fmt.sample_rate, 22_050);
    assert_eq!(fmt.channels, 2);
    assert_eq!(fmt.bit_depth, Some(16));
    assert!(!fmt.codec.is_empty());
}

#[test]
fn seek_lands_within_50ms() {
    let rate = 44_100;
    let secs = 10usize;
    // Mono-ish ramp on both channels: sample value encodes time, 0..1 over 10 s.
    let total = rate as usize * secs;
    let ramp: Vec<f32> = (0..total)
        .flat_map(|i| [i as f32 / total as f32, i as f32 / total as f32])
        .collect();
    let file = wav_f32(&ramp, rate, 2);
    let (engine, cap) = null_engine(rate, 2, false);
    let rx = engine.events();
    engine.play(Source::from_bytes("ramp", file).with_hint("wav"));
    wait_for(&rx, T, "Started", |e| {
        matches!(e, EngineEvent::Started { .. }).then_some(())
    });
    engine.pause();
    wait_for(&rx, T, "paused anchor", |e| match e {
        EngineEvent::Position(a) if !a.playing => Some(()),
        _ => None,
    });
    cap.clear();
    let target = Duration::from_millis(6_000);
    engine.seek(target);
    let anchor = wait_for(&rx, T, "seek anchor", |e| match e {
        EngineEvent::Position(a) if !a.playing => Some(a.clone()),
        _ => None,
    });
    let err = anchor.position.abs_diff(target);
    assert!(err < Duration::from_millis(50), "anchor off by {err:?}");
    engine.resume();
    wait_capture(&cap, 2 * 5_000, T);
    let got = cap.samples();
    // Skip the 5 ms resume fade; check content at frame 1000 (~23 ms in).
    let frame = 1_000usize;
    let t_secs = got[frame * 2] as f64 * secs as f64;
    let expected = 6.0 + frame as f64 / f64::from(rate);
    assert!(
        (t_secs - expected).abs() < 0.05,
        "content at {t_secs}, expected {expected}"
    );
}

#[test]
fn seek_while_playing_rebases_position() {
    let rate = 44_100;
    let f = wav_i16(
        &sine_stereo(200.0, rate, 0, rate as usize * 6, 0.5),
        rate,
        2,
    );
    let (engine, _cap) = null_engine(rate, 2, true);
    let rx = engine.events();
    engine.play(Source::from_bytes("s", f).with_hint("wav"));
    wait_for(&rx, T, "Started", |e| {
        matches!(e, EngineEvent::Started { .. }).then_some(())
    });
    engine.seek(Duration::from_secs(4));
    let a = wait_for(&rx, T, "anchor near 4s", |e| match e {
        EngineEvent::Position(a) if a.position >= Duration::from_millis(3_990) => Some(a.clone()),
        _ => None,
    });
    assert!(a.playing);
    assert!(
        a.position < Duration::from_millis(4_300),
        "{:?}",
        a.position
    );
    // The track must still end naturally after the seek.
    drain_until_ended(&rx, "s");
}

#[test]
fn sample_rate_conversion_keeps_pitch() {
    let src_rate = 44_100;
    let dst_rate = 96_000;
    let secs = 1.0;
    let n = (f64::from(src_rate) * secs) as usize;
    let mut samples = Vec::with_capacity(n * 2);
    for i in 0..n {
        let s = 0.5 * (2.0 * std::f64::consts::PI * 1000.0 * i as f64 / f64::from(src_rate)).sin();
        samples.push(s as f32);
        samples.push(s as f32);
    }
    let file = wav_i16(&samples, src_rate, 2);
    let (engine, cap) = null_engine(dst_rate, 2, false);
    let rx = engine.events();
    engine.play(Source::from_bytes("sine", file).with_hint("wav"));
    drain_until_ended(&rx, "sine");
    let expected_frames = dst_rate as usize;
    wait_capture(&cap, expected_frames * 2, T);
    let got = cap.samples();
    assert_eq!(
        got.len(),
        expected_frames * 2,
        "resampled length must be exact"
    );
    let left: Vec<f32> = got.iter().step_by(2).copied().collect();
    // Ignore the edges, count rising zero crossings in the middle 80 %.
    let lo = left.len() / 10;
    let hi = left.len() - lo;
    let mid = &left[lo..hi];
    let crossings = mid.windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count();
    let freq = crossings as f64 / (mid.len() as f64 / f64::from(dst_rate));
    assert!((freq - 1000.0).abs() < 10.0, "pitch drifted: {freq} Hz");
    // And the amplitude survived.
    let peak = mid.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    assert!((peak - 0.5).abs() < 0.02, "peak {peak}");
}

#[test]
fn mono_source_is_upmixed_and_downmix_is_clean() {
    let rate = 44_100;
    let mono: Vec<f32> = (0..4_410).map(|i| (i as f32 * 0.01).sin() * 0.5).collect();
    let file = wav_i16(&mono, rate, 1);
    let reference = decode_all(&file, "wav");
    let (engine, cap) = null_engine(rate, 2, false);
    let rx = engine.events();
    engine.play(Source::from_bytes("m", file).with_hint("wav"));
    drain_until_ended(&rx, "m");
    wait_capture(&cap, reference.len() * 2, T);
    let got = cap.samples();
    assert_eq!(got.len(), reference.len() * 2);
    for (i, s) in reference.iter().enumerate() {
        assert!((got[2 * i] - s).abs() < 1e-6 && (got[2 * i + 1] - s).abs() < 1e-6);
    }
}

fn dc_file(value: f32, frames: usize, rate: u32) -> Vec<u8> {
    wav_f32(&vec![value; frames * 2], rate, 2)
}

/// Mean absolute value of the steady part of a capture (skips the first 2000 samples).
fn steady_level(cap: &ndp_audio::NullCapture) -> f32 {
    let s = cap.samples();
    let body = &s[2_000..s.len() - 2_000];
    body.iter().sum::<f32>() / body.len() as f32
}

#[test]
fn volume_scales_output() {
    let rate = 44_100;
    let (engine, cap) = null_engine(rate, 2, false);
    let rx = engine.events();
    engine.set_volume(0.5);
    engine.play(Source::from_bytes("dc", dc_file(0.5, 20_000, rate)).with_hint("wav"));
    drain_until_ended(&rx, "dc");
    wait_capture(&cap, 40_000, T);
    assert!((steady_level(&cap) - 0.25).abs() < 1e-4);
}

#[test]
fn replay_gain_modes() {
    let rate = 44_100;
    let rg = ReplayGainInfo {
        track_gain_db: Some(-6.0206),
        track_peak: Some(0.5),
        album_gain_db: Some(-12.0412),
        album_peak: Some(0.5),
    };
    let cases = [
        (ReplayGainMode::Off, 0.5),
        (ReplayGainMode::Track, 0.25),
        (ReplayGainMode::Album, 0.125),
    ];
    for (mode, want) in cases {
        let (engine, cap) = null_engine_with(rate, 2, false, |c| c.replay_gain_mode = mode);
        let rx = engine.events();
        engine.play(
            Source::from_bytes("rg", dc_file(0.5, 20_000, rate))
                .with_hint("wav")
                .with_replay_gain(rg),
        );
        drain_until_ended(&rx, "rg");
        wait_capture(&cap, 40_000, T);
        let level = steady_level(&cap);
        assert!((level - want).abs() < 1e-3, "{mode:?}: {level} vs {want}");
    }
}

#[test]
fn replay_gain_mode_can_change_at_runtime() {
    let rate = 44_100;
    let rg = ReplayGainInfo {
        track_gain_db: Some(-6.0206),
        ..ReplayGainInfo::default()
    };
    let (engine, cap) = null_engine(rate, 2, false);
    let rx = engine.events();
    engine.set_replay_gain_mode(ReplayGainMode::Track);
    engine.play(
        Source::from_bytes("rg", dc_file(0.5, 20_000, rate))
            .with_hint("wav")
            .with_replay_gain(rg),
    );
    drain_until_ended(&rx, "rg");
    wait_capture(&cap, 40_000, T);
    assert!((steady_level(&cap) - 0.25).abs() < 1e-3);
}

#[test]
fn replay_gain_never_clips() {
    let rate = 44_100;
    // +12 dB would be 3.98x; the 0.5 peak limits the factor to 2x.
    let rg = ReplayGainInfo {
        track_gain_db: Some(12.0),
        track_peak: Some(0.5),
        ..ReplayGainInfo::default()
    };
    let (engine, cap) = null_engine_with(rate, 2, false, |c| {
        c.replay_gain_mode = ReplayGainMode::Track
    });
    let rx = engine.events();
    engine.play(
        Source::from_bytes("rg", dc_file(0.5, 20_000, rate))
            .with_hint("wav")
            .with_replay_gain(rg),
    );
    drain_until_ended(&rx, "rg");
    wait_capture(&cap, 40_000, T);
    let level = steady_level(&cap);
    assert!((level - 1.0).abs() < 1e-3, "{level}");
}

#[test]
fn pause_resume_stop() {
    let rate = 44_100;
    let (engine, cap) = null_engine(rate, 2, true);
    let rx = engine.events();
    let f = wav_i16(
        &sine_stereo(220.0, rate, 0, rate as usize * 20, 0.5),
        rate,
        2,
    );
    engine.play(Source::from_bytes("long", f).with_hint("wav"));
    wait_capture(&cap, 2 * 4_000, T);
    engine.pause();
    let paused = wait_for(&rx, T, "paused anchor", |e| match e {
        EngineEvent::Position(a) if !a.playing => Some(a.clone()),
        _ => None,
    });
    let len = cap.len();
    std::thread::sleep(Duration::from_millis(150));
    assert_eq!(cap.len(), len, "output advanced while paused");
    // The pause fade must end in silence, not a cut: last rendered frames are tiny.
    let s = cap.samples();
    assert!(s[s.len() - 2].abs() < 0.01 && s[s.len() - 1].abs() < 0.01);
    engine.resume();
    let resumed = wait_for(&rx, T, "resumed anchor", |e| match e {
        EngineEvent::Position(a) if a.playing => Some(a.clone()),
        _ => None,
    });
    assert!(resumed.position.abs_diff(paused.position) < Duration::from_millis(20));
    wait_capture(&cap, len + 2 * 4_000, T);
    engine.stop();
    wait_for(&rx, T, "Stopped", |e| {
        matches!(e, EngineEvent::Stopped).then_some(())
    });
    std::thread::sleep(Duration::from_millis(50));
    let after = cap.len();
    std::thread::sleep(Duration::from_millis(150));
    assert_eq!(cap.len(), after, "output advanced after stop");
}

#[test]
fn unsupported_for_garbage_input() {
    let (engine, _cap) = null_engine(44_100, 2, false);
    let rx = engine.events();
    let junk: Vec<u8> = (0..4096u32)
        .map(|i| (i.wrapping_mul(2_654_435_761) >> 13) as u8)
        .collect();
    engine.play(Source::from_bytes("junk", junk).with_hint("mp3"));
    let (id, reason) = wait_for(&rx, T, "Unsupported", |e| match e {
        EngineEvent::Unsupported { id, reason } => Some((id.to_string(), reason.clone())),
        _ => None,
    });
    assert_eq!(id, "junk");
    assert!(!reason.is_empty());
    // The engine stays usable.
    let rate = 44_100;
    let f = wav_i16(&sine_stereo(220.0, rate, 0, 4_410, 0.5), rate, 2);
    engine.play(Source::from_bytes("ok", f).with_hint("wav"));
    drain_until_ended(&rx, "ok");
}

#[test]
fn unsupported_for_junk_next_keeps_current_playing() {
    let rate = 44_100;
    let (engine, _cap) = null_engine(rate, 2, false);
    let rx = engine.events();
    let f = wav_i16(&sine_stereo(220.0, rate, 0, 20_000, 0.5), rate, 2);
    engine.play(Source::from_bytes("a", f).with_hint("wav"));
    engine.enqueue_next(Source::from_bytes("bad", vec![7u8; 2048]));
    let seen = drain_until_ended(&rx, "a");
    assert!(
        seen.iter()
            .any(|e| matches!(e, EngineEvent::Unsupported { id, .. } if id.as_str() == "bad"))
    );
}

#[test]
fn need_next_is_emitted_once_near_the_end() {
    let rate = 44_100;
    let f = wav_i16(
        &sine_stereo(220.0, rate, 0, rate as usize * 5, 0.5),
        rate,
        2,
    );
    let (engine, _cap) = null_engine_with(rate, 2, false, |c| {
        c.need_next_lead = Duration::from_secs(2);
    });
    let rx = engine.events();
    engine.play(Source::from_bytes("n", f).with_hint("wav"));
    let seen = drain_until_ended(&rx, "n");
    let need: Vec<_> = seen
        .iter()
        .enumerate()
        .filter(|(_, e)| matches!(e, EngineEvent::NeedNext { id } if id.as_str() == "n"))
        .collect();
    assert_eq!(need.len(), 1, "NeedNext count");
    // It must not fire at the very start: a position anchor in the first 2.9 s came before it.
    let first_need = need[0].0;
    let early_anchor = seen[..first_need].iter().any(
        |e| matches!(e, EngineEvent::Position(a) if a.position < Duration::from_millis(3_000)),
    );
    assert!(early_anchor);
}

#[test]
fn clear_next_makes_the_track_end_normally() {
    let rate = 44_100;
    let (engine, _cap) = null_engine(rate, 2, true);
    let rx = engine.events();
    let a = wav_i16(&sine_stereo(220.0, rate, 0, rate as usize, 0.5), rate, 2);
    let b = wav_i16(&sine_stereo(220.0, rate, 0, rate as usize, 0.5), rate, 2);
    engine.play(Source::from_bytes("a", a).with_hint("wav"));
    engine.enqueue_next(Source::from_bytes("b", b).with_hint("wav"));
    engine.clear_next();
    let seen = drain_until_ended(&rx, "a");
    assert!(transitions(&seen).is_empty());
}

#[test]
fn switching_output_rebuilds_resampler_and_continues() {
    let rate = 44_100;
    let secs = 4usize;
    let f = wav_i16(
        &sine_stereo(1000.0, rate, 0, rate as usize * secs, 0.5),
        rate,
        2,
    );
    let (engine, cap1) = null_engine(rate, 2, true);
    let rx = engine.events();
    engine.play(Source::from_bytes("sw", f).with_hint("wav"));
    wait_capture(&cap1, 2 * rate as usize / 4, T);
    let (mut cfg2, cap2) = ndp_audio::NullOutputConfig::capturing(96_000, 2);
    cfg2.realtime = false;
    engine.set_output(ndp_audio::OutputSelection::Null(cfg2));
    let sr = wait_for(&rx, T, "OutputChanged", |e| match e {
        EngineEvent::OutputChanged {
            sample_rate: 96_000,
            ..
        } => Some(96_000),
        _ => None,
    });
    assert_eq!(sr, 96_000);
    let a = wait_for(&rx, T, "anchor after switch", |e| match e {
        EngineEvent::Position(a) => Some(a.clone()),
        _ => None,
    });
    assert!(a.position > Duration::from_millis(150) && a.position < Duration::from_secs(2));
    drain_until_ended(&rx, "sw");
    let played_before = cap1.len() as f64 / 2.0 / f64::from(rate);
    wait_capture(&cap2, 2 * 96_000, T);
    let played_after = cap2.len() as f64 / 2.0 / 96_000.0;
    let total = played_before + played_after;
    assert!(
        (total - secs as f64).abs() < 0.8,
        "total {total}s of {secs}s"
    );
    // Pitch on the new device is still 1 kHz.
    let left: Vec<f32> = cap2.samples().iter().step_by(2).copied().collect();
    let mid = &left[4_000..left.len() - 4_000];
    let crossings = mid.windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count();
    let freq = crossings as f64 / (mid.len() as f64 / 96_000.0);
    assert!((freq - 1000.0).abs() < 15.0, "{freq}");
}

fn ffmpeg_available() -> bool {
    Command::new("ffmpeg")
        .arg("-version")
        .output()
        .is_ok_and(|o| o.status.success())
}

/// Encodes `wav` with ffmpeg into `ext` using `codec_args`; None if ffmpeg fails.
fn ffmpeg_encode(wav: &[u8], ext: &str, codec_args: &[&str]) -> Option<Vec<u8>> {
    let dir = std::env::temp_dir().join(format!("ndp-audio-test-{}-{ext}", std::process::id()));
    std::fs::create_dir_all(&dir).ok()?;
    let input = dir.join(format!("in-{}.wav", wav.len()));
    let output = dir.join(format!("out-{}.{ext}", wav.len()));
    std::fs::write(&input, wav).ok()?;
    let status = Command::new("ffmpeg")
        .args(["-v", "error", "-y", "-i"])
        .arg(&input)
        .args(codec_args)
        .arg(&output)
        .status()
        .ok()?;
    let bytes = status
        .success()
        .then(|| std::fs::read(&output).ok())
        .flatten();
    let _ = std::fs::remove_dir_all(&dir);
    bytes
}

fn gapless_with_codec(ext: &str, codec_args: &[&str]) {
    if !ffmpeg_available() {
        eprintln!("skipping {ext} gapless test: ffmpeg not found");
        return;
    }
    let rate = 44_100;
    let lens = [50_001usize, 61_003, 40_009];
    let mut start = 0;
    let mut files = Vec::new();
    for len in lens {
        let wav = wav_i16(&sine_stereo(523.0, rate, start, len, 0.6), rate, 2);
        start += len;
        match ffmpeg_encode(&wav, ext, codec_args) {
            Some(b) => files.push(b),
            None => {
                eprintln!("skipping {ext} gapless test: ffmpeg cannot encode it");
                return;
            }
        }
    }
    let expected: Vec<f32> = files.iter().flat_map(|f| decode_all(f, ext)).collect();
    let (engine, cap) = null_engine(rate, 2, false);
    let rx = engine.events();
    engine.play(Source::from_bytes("a", files[0].clone()).with_hint(ext));
    engine.enqueue_next(Source::from_bytes("b", files[1].clone()).with_hint(ext));
    let mut queued_c = false;
    wait_for(&rx, T, "TrackEnded c", |ev| {
        if let EngineEvent::Transitioned { to, .. } = ev
            && to.as_str() == "b"
            && !queued_c
        {
            queued_c = true;
            engine.enqueue_next(Source::from_bytes("c", files[2].clone()).with_hint(ext));
        }
        matches!(ev, EngineEvent::TrackEnded { id } if id.as_str() == "c").then_some(())
    });
    wait_capture(&cap, expected.len(), T);
    let got = cap.samples();
    assert_eq!(got.len(), expected.len(), "{ext}: rendered length");
    assert!(
        max_abs_diff(&got, &expected) < 1e-6,
        "{ext}: rendered audio differs"
    );
    // Trimming worked: the decoded length is the original length, not padded by codec delay.
    let orig = lens.iter().sum::<usize>() * 2;
    let slack = if ext == "flac" { 0 } else { 2 * 2_400 };
    assert!(
        got.len().abs_diff(orig) <= slack,
        "{ext}: {} vs original {orig}",
        got.len()
    );
}

#[test]
fn gapless_flac_via_ffmpeg() {
    gapless_with_codec("flac", &["-c:a", "flac"]);
}

#[test]
fn gapless_mp3_via_ffmpeg() {
    gapless_with_codec("mp3", &["-c:a", "libmp3lame", "-b:a", "192k"]);
}
