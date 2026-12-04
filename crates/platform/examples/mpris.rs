//! Registers MPRIS controls for manual checking.
//!
//! ```text
//! cargo run -p ndp-platform --example mpris
//! playerctl -l                      # lists "segue"
//! playerctl -p segue metadata
//! playerctl -p segue play-pause     # prints the received action
//! ```
//!
//! Exits after 30 seconds, or after `Quit`/`Stop`.

use std::sync::mpsc;
use std::time::{Duration, Instant};

use ndp_platform::{MediaAction, MediaConfig, MediaControls, MediaMetadata, MediaPlayback};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut controls = MediaControls::new(MediaConfig {
        display_name: "Segue",
        dbus_name: "segue",
        hwnd: None,
    })?;
    let (tx, rx) = mpsc::channel();
    controls.attach(move |action| {
        tx.send(action).ok();
    })?;
    controls.set_metadata(&MediaMetadata {
        title: "Sample Song".into(),
        artist: "Sample Artist".into(),
        album: "Sample Album".into(),
        cover_url: None,
        duration: Some(Duration::from_secs(215)),
    })?;
    controls.set_volume(0.8)?;
    let mut playing = false;
    controls.set_playback(MediaPlayback::Paused {
        position: Duration::ZERO,
    })?;
    eprintln!("registered; waiting for actions");

    let end = Instant::now() + Duration::from_secs(30);
    while let Some(left) = end.checked_duration_since(Instant::now()) {
        let Ok(action) = rx.recv_timeout(left) else {
            break;
        };
        eprintln!("ACTION {action:?}");
        match action {
            MediaAction::Play => playing = true,
            MediaAction::Pause => playing = false,
            MediaAction::Toggle => playing = !playing,
            MediaAction::Stop | MediaAction::Quit => break,
            _ => {}
        }
        let position = Duration::from_secs(10);
        controls.set_playback(if playing {
            MediaPlayback::Playing { position }
        } else {
            MediaPlayback::Paused { position }
        })?;
    }
    Ok(())
}
