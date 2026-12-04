//! Plays a local file on the default output device.
//!
//! ```text
//! cargo run -p ndp-audio --example play -- <file> [seconds]
//! ```
//!
//! Plays the whole file, or stops after `seconds` when given.

use std::time::{Duration, Instant};

use ndp_audio::{Engine, EngineConfig, EngineEvent, Source};

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(path) = args.next() else {
        eprintln!("usage: play <file> [seconds]");
        std::process::exit(2);
    };
    let limit = args
        .next()
        .and_then(|s| s.parse::<f64>().ok())
        .map(Duration::from_secs_f64);
    let engine = match Engine::new(EngineConfig::default()) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("cannot open output: {e}");
            std::process::exit(1);
        }
    };
    for d in Engine::outputs() {
        eprintln!(
            "device: {} {}{}",
            d.id,
            d.name,
            if d.is_default { " (default)" } else { "" }
        );
    }
    let src = match Source::from_path(path.as_str(), &path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("cannot open {path}: {e}");
            std::process::exit(1);
        }
    };
    let rx = engine.events();
    engine.play(src);
    let started = Instant::now();
    while let Ok(ev) = rx.recv_timeout(Duration::from_secs(1)) {
        match ev {
            EngineEvent::Position(a) => eprintln!("position {:.1}s", a.position.as_secs_f64()),
            EngineEvent::TrackEnded { .. } | EngineEvent::Stopped => break,
            EngineEvent::Unsupported { reason, .. } => {
                eprintln!("unsupported: {reason}");
                break;
            }
            EngineEvent::Error { message, .. } => {
                eprintln!("error: {message}");
                break;
            }
            other => eprintln!("{other:?}"),
        }
        if limit.is_some_and(|l| started.elapsed() >= l) {
            break;
        }
    }
    engine.stop();
}
