//! OS media controls: media keys, the lock screen and MPRIS.
//!
//! [`MediaBridge`] creates `ndp_platform::MediaControls`, maps each [`MediaAction`] to the
//! same core commands the transport buttons send, and keeps the OS metadata (title,
//! artist, album, cover as a `file://` URL from the artwork cache) and playback state in
//! step with the core. Failure to create the controls is logged as a warning and the app
//! carries on without them.

use std::path::Path;
use std::time::Duration;

use gpui_kit::{App, AppContext as _, Context, Entity, Window};
use ndp_core::{CoreHandle, PlayStatus, PlayerCommand};
use ndp_platform::{MediaAction, MediaConfig, MediaControls, MediaMetadata, MediaPlayback};

use crate::bridge::{CoreModel, Services};
use crate::covers::{SIZE_LARGE, cover_path};

/// Map an OS media action to the core command it triggers, given the current position.
/// Returns `None` for actions that are not playback commands.
pub fn command_for(action: &MediaAction, position: Duration) -> Option<PlayerCommand> {
    Some(match action {
        MediaAction::Play => PlayerCommand::Play,
        MediaAction::Pause => PlayerCommand::Pause,
        MediaAction::Toggle => PlayerCommand::Toggle,
        MediaAction::Next => PlayerCommand::Next,
        MediaAction::Previous => PlayerCommand::Previous,
        MediaAction::Stop => PlayerCommand::Stop,
        MediaAction::SeekBy { forward, amount } => PlayerCommand::Seek {
            position_ms: if *forward {
                position.saturating_add(*amount)
            } else {
                position.saturating_sub(*amount)
            }
            .as_millis() as u64,
        },
        MediaAction::SeekTo(to) => PlayerCommand::Seek {
            position_ms: to.as_millis() as u64,
        },
        MediaAction::SetVolume(volume) => PlayerCommand::SetVolume {
            volume: (volume.clamp(0.0, 1.0) * 100.0).round() as u8,
        },
        _ => return None,
    })
}

/// A `file://` URL for `path`, with characters outside the URL-safe set percent-encoded.
pub fn file_url(path: &Path) -> String {
    let text = path.to_string_lossy().replace('\\', "/");
    let mut url = String::from("file://");
    if !text.starts_with('/') {
        url.push('/');
    }
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'/' | b':' => {
                url.push(byte as char)
            }
            other => url.push_str(&format!("%{other:02X}")),
        }
    }
    url
}

/// Whether a D-Bus session bus can be reached. souvlaki's D-Bus thread panics when there
/// is none, so the Linux build checks first.
#[cfg(all(unix, not(target_os = "macos")))]
fn session_bus_available() -> bool {
    if std::env::var_os("DBUS_SESSION_BUS_ADDRESS").is_some_and(|v| !v.is_empty()) {
        return true;
    }
    std::env::var_os("XDG_RUNTIME_DIR")
        .map(|dir| Path::new(&dir).join("bus").exists())
        .unwrap_or(false)
}

#[cfg(windows)]
fn window_hwnd(window: &Window) -> Option<*mut std::ffi::c_void> {
    use raw_window_handle::{HasWindowHandle as _, RawWindowHandle};
    match window.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(handle) => Some(handle.hwnd.get() as *mut std::ffi::c_void),
        _ => None,
    }
}

#[cfg(not(windows))]
fn window_hwnd(_: &Window) -> Option<*mut std::ffi::c_void> {
    None
}

/// What was last published to the OS, to skip redundant updates.
#[derive(Default, PartialEq)]
struct Published {
    song: Option<String>,
    has_cover: bool,
    status: Option<PlayStatus>,
    anchor: Option<(u64, u64)>,
}

/// Keeps the OS media controls in step with the model.
pub struct MediaBridge {
    controls: MediaControls,
    model: Entity<CoreModel>,
    published: Published,
}

impl MediaBridge {
    /// Create the controls for `window` and start following the model. Logs a warning and
    /// returns `None` when the platform cannot provide them.
    pub fn start(services: &Services, window: &Window, cx: &mut App) -> Option<Entity<Self>> {
        #[cfg(all(unix, not(target_os = "macos")))]
        if !session_bus_available() {
            tracing::warn!("no D-Bus session bus; media keys are disabled");
            return None;
        }
        let mut controls = match MediaControls::new(MediaConfig {
            display_name: "Segue",
            dbus_name: "segue",
            hwnd: window_hwnd(window),
        }) {
            Ok(controls) => controls,
            Err(error) => {
                tracing::warn!(%error, "media controls are unavailable");
                return None;
            }
        };
        let core: CoreHandle = services.core.clone();
        // Attach before the first metadata: souvlaki on Linux requires it.
        if let Err(error) = controls.attach(move |action| {
            let position = core.snapshot().playback.position.position_now();
            match command_for(&action, position) {
                Some(command) => core.dispatch(command),
                None => tracing::debug!(?action, "media action has no playback command"),
            }
        }) {
            tracing::warn!(%error, "could not attach the media controls");
            return None;
        }
        let model = services.model.clone();
        let bridge = cx.new(|cx: &mut Context<Self>| {
            cx.observe(&model, |this, _, cx| this.sync(cx)).detach();
            let covers = Services::get(cx).covers;
            cx.observe(&covers, |this, _, cx| this.sync(cx)).detach();
            Self {
                controls,
                model: model.clone(),
                published: Published::default(),
            }
        });
        bridge.update(cx, |bridge, cx| bridge.sync(cx));
        Some(bridge)
    }

    fn sync(&mut self, cx: &mut Context<Self>) {
        let (song, playback) = {
            let model = self.model.read(cx);
            (model.now_playing.song.clone(), model.playback.clone())
        };
        let cover = song
            .as_ref()
            .and_then(|s| cover_path(cx, s.cover_id.as_deref(), SIZE_LARGE));
        let song_id = song.as_ref().map(|s| s.id.clone());
        if song_id != self.published.song || cover.is_some() != self.published.has_cover {
            let metadata = match &song {
                Some(s) => MediaMetadata {
                    title: s.title.clone(),
                    artist: s.artist.clone().unwrap_or_default(),
                    album: s.album.clone().unwrap_or_default(),
                    cover_url: cover.as_deref().map(file_url),
                    duration: s.duration_ms.map(Duration::from_millis),
                },
                None => MediaMetadata::default(),
            };
            if let Err(error) = self.controls.set_metadata(&metadata) {
                tracing::debug!(%error, "could not publish track metadata");
            }
            self.published.song = song_id;
            self.published.has_cover = cover.is_some();
        }
        let anchor = (playback.position.position_ms, playback.position.at_unix_ms);
        if Some(playback.status) != self.published.status || Some(anchor) != self.published.anchor {
            let position = playback.position.position_now();
            let state = match playback.status {
                PlayStatus::Playing => MediaPlayback::Playing { position },
                PlayStatus::Paused => MediaPlayback::Paused { position },
                PlayStatus::Stopped => MediaPlayback::Stopped,
            };
            if let Err(error) = self.controls.set_playback(state) {
                tracing::debug!(%error, "could not publish playback state");
            }
            if let Err(error) = self.controls.set_volume(f64::from(playback.volume) / 100.0) {
                tracing::debug!(%error, "could not publish volume");
            }
            self.published.status = Some(playback.status);
            self.published.anchor = Some(anchor);
        }
    }
}

impl Drop for MediaBridge {
    fn drop(&mut self) {
        if let Err(error) = self.controls.detach() {
            tracing::debug!(%error, "could not detach the media controls");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn actions_map_to_the_transport_commands() {
        let at = Duration::from_secs(30);
        assert_eq!(
            command_for(&MediaAction::Toggle, at),
            Some(PlayerCommand::Toggle)
        );
        assert_eq!(
            command_for(&MediaAction::Next, at),
            Some(PlayerCommand::Next)
        );
        assert_eq!(
            command_for(&MediaAction::Previous, at),
            Some(PlayerCommand::Previous)
        );
        assert_eq!(
            command_for(
                &MediaAction::SeekBy {
                    forward: true,
                    amount: Duration::from_secs(5)
                },
                at
            ),
            Some(PlayerCommand::Seek {
                position_ms: 35_000
            })
        );
        assert_eq!(
            command_for(
                &MediaAction::SeekBy {
                    forward: false,
                    amount: Duration::from_secs(60)
                },
                at
            ),
            Some(PlayerCommand::Seek { position_ms: 0 })
        );
        assert_eq!(
            command_for(&MediaAction::SetVolume(0.5), at),
            Some(PlayerCommand::SetVolume { volume: 50 })
        );
        assert_eq!(command_for(&MediaAction::Raise, at), None);
    }

    #[test]
    fn file_urls_encode_unsafe_characters() {
        assert_eq!(
            file_url(Path::new("/home/me/.cache/segue/art work/1.jpg")),
            "file:///home/me/.cache/segue/art%20work/1.jpg"
        );
        assert_eq!(
            file_url(Path::new("C:\\Users\\me\\a.jpg")),
            "file:///C:/Users/me/a.jpg"
        );
    }
}
