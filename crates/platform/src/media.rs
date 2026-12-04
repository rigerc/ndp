//! OS media controls: MPRIS on Linux, System Media Transport Controls on
//! Windows and Now Playing on macOS, through `souvlaki`.
//!
//! # Threading
//!
//! - Linux: `attach` starts a D-Bus service thread; call it before
//!   `set_metadata`/`set_playback`, which fail until then. The handler runs
//!   on that thread, so forward actions over a channel.
//! - Windows: `hwnd` in [`MediaConfig`] is required (the GPUI window handle).
//!   Create and use the controls on the thread that owns the window.
//! - macOS: create and use the controls on the main thread, with the main run
//!   loop running (the one GPUI drives).
//!
//! [`MediaControls`] is `Send` only where `souvlaki`'s is (Linux).

use std::ffi::c_void;
use std::time::Duration;

use souvlaki::{MediaControlEvent, MediaPosition, PlatformConfig, SeekDirection};

use crate::Result;

/// How far an unspecified "seek" request (`Seek(direction)`) moves.
pub const DEFAULT_SEEK_STEP: Duration = Duration::from_secs(5);

/// Static identity of the player.
#[derive(Debug, Clone, Copy)]
pub struct MediaConfig<'a> {
    /// Shown to the user, e.g. `"Segue"`.
    pub display_name: &'a str,
    /// The D-Bus name suffix (`org.mpris.MediaPlayer2.<dbus_name>`).
    pub dbus_name: &'a str,
    /// The window handle; required on Windows, ignored elsewhere.
    pub hwnd: Option<*mut c_void>,
}

/// A request from the OS (media keys, lock screen, `playerctl`).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum MediaAction {
    /// Start or resume playback.
    Play,
    /// Pause playback.
    Pause,
    /// Toggle between playing and paused.
    Toggle,
    /// Skip to the next track.
    Next,
    /// Go back to the previous track.
    Previous,
    /// Stop playback.
    Stop,
    /// Move the position relative to now.
    SeekBy {
        /// `true` to move forward.
        forward: bool,
        /// How far to move.
        amount: Duration,
    },
    /// Jump to an absolute position in the current track.
    SeekTo(Duration),
    /// Set the volume, `0.0..=1.0` (not clamped).
    SetVolume(f64),
    /// Bring the player window to the front.
    Raise,
    /// Quit the player.
    Quit,
}

impl MediaAction {
    fn from_event(event: MediaControlEvent) -> Option<Self> {
        Some(match event {
            MediaControlEvent::Play => Self::Play,
            MediaControlEvent::Pause => Self::Pause,
            MediaControlEvent::Toggle => Self::Toggle,
            MediaControlEvent::Next => Self::Next,
            MediaControlEvent::Previous => Self::Previous,
            MediaControlEvent::Stop => Self::Stop,
            MediaControlEvent::Seek(dir) => Self::SeekBy {
                forward: dir == SeekDirection::Forward,
                amount: DEFAULT_SEEK_STEP,
            },
            MediaControlEvent::SeekBy(dir, amount) => Self::SeekBy {
                forward: dir == SeekDirection::Forward,
                amount,
            },
            MediaControlEvent::SetPosition(MediaPosition(p)) => Self::SeekTo(p),
            MediaControlEvent::SetVolume(v) => Self::SetVolume(v),
            MediaControlEvent::Raise => Self::Raise,
            MediaControlEvent::Quit => Self::Quit,
            // Shuffle and open-URI requests are not supported.
            _ => return None,
        })
    }
}

/// What the OS shows as the current track.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MediaMetadata {
    /// Track title.
    pub title: String,
    /// Track artist.
    pub artist: String,
    /// Album title.
    pub album: String,
    /// Cover art as a `file://` URL.
    pub cover_url: Option<String>,
    /// Track length.
    pub duration: Option<Duration>,
}

/// The playback state the OS shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaPlayback {
    /// Nothing is playing.
    Stopped,
    /// Paused at `position`.
    Paused {
        /// Where playback is paused.
        position: Duration,
    },
    /// Playing, currently at `position`.
    Playing {
        /// Where playback is now.
        position: Duration,
    },
}

impl From<MediaPlayback> for souvlaki::MediaPlayback {
    fn from(p: MediaPlayback) -> Self {
        match p {
            MediaPlayback::Stopped => Self::Stopped,
            MediaPlayback::Paused { position } => Self::Paused {
                progress: Some(MediaPosition(position)),
            },
            MediaPlayback::Playing { position } => Self::Playing {
                progress: Some(MediaPosition(position)),
            },
        }
    }
}

/// A handle to the OS media controls.
#[derive(Debug)]
pub struct MediaControls {
    inner: souvlaki::MediaControls,
}

impl MediaControls {
    /// Creates the controls. Nothing is visible to the OS until [`attach`].
    ///
    /// [`attach`]: MediaControls::attach
    pub fn new(config: MediaConfig<'_>) -> Result<Self> {
        let inner = souvlaki::MediaControls::new(PlatformConfig {
            display_name: config.display_name,
            dbus_name: config.dbus_name,
            hwnd: config.hwnd,
        })?;
        Ok(Self { inner })
    }

    /// Registers with the OS and starts delivering actions to `handler`.
    /// The handler may run on another thread.
    pub fn attach(&mut self, handler: impl Fn(MediaAction) + Send + 'static) -> Result<()> {
        self.inner.attach(move |event| {
            if let Some(action) = MediaAction::from_event(event) {
                handler(action);
            } else {
                tracing::debug!("ignored unsupported media event");
            }
        })?;
        Ok(())
    }

    /// Sets the track the OS shows.
    pub fn set_metadata(&mut self, metadata: &MediaMetadata) -> Result<()> {
        self.inner.set_metadata(souvlaki::MediaMetadata {
            title: non_empty(&metadata.title),
            artist: non_empty(&metadata.artist),
            album: non_empty(&metadata.album),
            cover_url: metadata.cover_url.as_deref(),
            duration: metadata.duration,
        })?;
        Ok(())
    }

    /// Sets the playback state and position.
    pub fn set_playback(&mut self, playback: MediaPlayback) -> Result<()> {
        self.inner.set_playback(playback.into())?;
        Ok(())
    }

    /// Publishes the volume (`0.0..=1.0`). Only MPRIS shows it; elsewhere
    /// this does nothing.
    #[cfg_attr(not(target_os = "linux"), allow(unused_variables))]
    pub fn set_volume(&mut self, volume: f64) -> Result<()> {
        #[cfg(all(unix, not(target_os = "macos")))]
        self.inner.set_volume(volume)?;
        Ok(())
    }

    /// Unregisters from the OS. Also done on drop.
    pub fn detach(&mut self) -> Result<()> {
        self.inner.detach()?;
        Ok(())
    }
}

fn non_empty(s: &str) -> Option<&str> {
    (!s.is_empty()).then_some(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use souvlaki::SeekDirection::{Backward, Forward};

    #[test]
    fn maps_events() {
        let ms = Duration::from_millis;
        let cases = [
            (MediaControlEvent::Toggle, Some(MediaAction::Toggle)),
            (MediaControlEvent::Next, Some(MediaAction::Next)),
            (
                MediaControlEvent::Seek(Backward),
                Some(MediaAction::SeekBy {
                    forward: false,
                    amount: DEFAULT_SEEK_STEP,
                }),
            ),
            (
                MediaControlEvent::SeekBy(Forward, ms(1500)),
                Some(MediaAction::SeekBy {
                    forward: true,
                    amount: ms(1500),
                }),
            ),
            (
                MediaControlEvent::SetPosition(MediaPosition(ms(42))),
                Some(MediaAction::SeekTo(ms(42))),
            ),
            (
                MediaControlEvent::SetVolume(0.5),
                Some(MediaAction::SetVolume(0.5)),
            ),
            (MediaControlEvent::SetShuffle(true), None),
            (MediaControlEvent::OpenUri("x".into()), None),
        ];
        for (event, want) in cases {
            assert_eq!(MediaAction::from_event(event), want);
        }
    }

    #[test]
    fn playback_maps_position() {
        let p = souvlaki::MediaPlayback::from(MediaPlayback::Playing {
            position: Duration::from_secs(3),
        });
        assert_eq!(
            p,
            souvlaki::MediaPlayback::Playing {
                progress: Some(MediaPosition(Duration::from_secs(3)))
            }
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn controls_are_send_on_linux() {
        fn assert_send<T: Send>() {}
        assert_send::<MediaControls>();
    }
}
