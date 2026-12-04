//! User settings and their persistence.
//!
//! Settings live as pretty JSON in `<config_dir>/settings.json`. Writes go to
//! a temporary file first and are renamed over the target, so a crash never
//! leaves half a file. Unknown or missing fields are tolerated in both
//! directions.

use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::Result;

/// Which ReplayGain value is applied.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ReplayGainSetting {
    /// No loudness adjustment.
    Off,
    /// Per-track gain.
    #[default]
    Track,
    /// Per-album gain.
    Album,
}

impl From<ReplayGainSetting> for ndp_audio::ReplayGainMode {
    fn from(s: ReplayGainSetting) -> Self {
        match s {
            ReplayGainSetting::Off => Self::Off,
            ReplayGainSetting::Track => Self::Track,
            ReplayGainSetting::Album => Self::Album,
        }
    }
}

/// How the app authenticated, without the secret.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AuthKind {
    /// User name and password (Subsonic token auth and the native login).
    #[default]
    Password,
    /// Password plus an OpenSubsonic API key.
    PasswordWithApiKey,
}

/// The non-secret part of the account. The secret is in the
/// [`SecretStore`](crate::SecretStore) under `server:<url>:<user>`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AccountRecord {
    /// Server root URL.
    pub url: String,
    /// User name.
    pub user: String,
    /// How the secret authenticates.
    pub auth: AuthKind,
    /// Id of the API v1 grant created for this device, if one was.
    pub grant_id: Option<String>,
}

impl Default for AccountRecord {
    fn default() -> Self {
        Self {
            url: String::new(),
            user: String::new(),
            auth: AuthKind::Password,
            grant_id: None,
        }
    }
}

/// Phone remote settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RemoteSettings {
    /// Whether the remote server runs.
    pub enabled: bool,
    /// The port it listens on.
    pub port: u16,
}

/// The default remote port.
pub const DEFAULT_REMOTE_PORT: u16 = 8484;

impl Default for RemoteSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            port: DEFAULT_REMOTE_PORT,
        }
    }
}

/// The song table columns shown by default.
pub fn default_song_columns() -> Vec<String> {
    ["title", "artist", "album", "duration"]
        .into_iter()
        .map(str::to_owned)
        .collect()
}

/// Slice: user settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// ReplayGain mode.
    pub replay_gain: ReplayGainSetting,
    /// Volume 0 to 100.
    pub volume: u8,
    /// Shuffle on or off.
    pub shuffle: bool,
    /// Repeat mode.
    pub repeat: crate::queue::RepeatMode,
    /// Selected output device id; `None` is the system default.
    pub output_device: Option<String>,
    /// Active library filter; `None` shows all libraries.
    pub library_filter: Option<Vec<i64>>,
    /// Song table column keys, in order.
    pub song_columns: Vec<String>,
    /// Phone remote settings.
    pub remote: RemoteSettings,
    /// The signed-in account, if any.
    pub account: Option<AccountRecord>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            replay_gain: ReplayGainSetting::default(),
            volume: 100,
            shuffle: false,
            repeat: crate::queue::RepeatMode::Off,
            output_device: None,
            library_filter: None,
            song_columns: default_song_columns(),
            remote: RemoteSettings::default(),
            account: None,
        }
    }
}

/// A phone that paired with this desktop. Only the hash of its token is kept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PairedDevice {
    /// Core-assigned id.
    pub id: String,
    /// Name given by the phone.
    pub name: String,
    /// Hex SHA-256 (or similar) of the device token, computed by the remote crate.
    pub token_hash: String,
    /// Granted scopes.
    pub scopes: Vec<String>,
    /// When it paired (Unix ms).
    pub paired_at_ms: u64,
    /// Last request (Unix ms).
    pub last_seen_ms: Option<u64>,
}

/// What is written to `settings.json`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PersistedSettings {
    /// File format version.
    pub version: u32,
    /// The settings.
    pub settings: Settings,
    /// Paired phones.
    pub devices: Vec<PairedDevice>,
}

/// The name of the settings file inside the config directory.
pub const SETTINGS_FILE: &str = "settings.json";

impl PersistedSettings {
    /// Reads `<dir>/settings.json`. A missing file gives the defaults; an
    /// unreadable one is moved aside to `settings.json.bad` and defaults are
    /// used, so a corrupt file never blocks start-up.
    pub fn load(dir: &Path) -> Self {
        let path = dir.join(SETTINGS_FILE);
        let text = match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Self::default(),
            Err(e) => {
                tracing::warn!(error = %e, "cannot read settings");
                return Self::default();
            }
        };
        match serde_json::from_str::<Self>(&text) {
            Ok(mut s) => {
                s.sanitize();
                s
            }
            Err(e) => {
                tracing::warn!(error = %e, "settings file is corrupt; starting from defaults");
                let _ = std::fs::rename(&path, path.with_extension("json.bad"));
                Self::default()
            }
        }
    }

    /// Clamps values that a hand-edited file could get wrong.
    pub fn sanitize(&mut self) {
        self.settings.volume = self.settings.volume.min(100);
        if self.settings.remote.port == 0 {
            self.settings.remote.port = DEFAULT_REMOTE_PORT;
        }
        if self.settings.song_columns.is_empty() {
            self.settings.song_columns = default_song_columns();
        }
    }

    /// Writes `<dir>/settings.json` atomically.
    pub fn save(&self, dir: &Path) -> Result<()> {
        let mut doc = self.clone();
        doc.version = 1;
        write_atomic(&dir.join(SETTINGS_FILE), &serde_json::to_vec_pretty(&doc)?)
    }
}

/// Writes `bytes` to a temporary sibling of `path`, syncs it, and renames it
/// over `path`.
pub(crate) fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut tmp: PathBuf = path.to_path_buf();
    let mut name = tmp
        .file_name()
        .map(|n| n.to_os_string())
        .unwrap_or_default();
    name.push(".tmp");
    tmp.set_file_name(name);
    {
        let mut file = std::fs::File::create(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
    }
    std::fs::rename(&tmp, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_keeps_everything() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = PersistedSettings::default();
        s.settings.volume = 42;
        s.settings.replay_gain = ReplayGainSetting::Album;
        s.settings.output_device = Some("dev".into());
        s.settings.library_filter = Some(vec![1, 3]);
        s.settings.song_columns = vec!["title".into(), "year".into()];
        s.settings.remote = RemoteSettings {
            enabled: true,
            port: 9000,
        };
        s.settings.account = Some(AccountRecord {
            url: "http://x".into(),
            user: "me".into(),
            auth: AuthKind::PasswordWithApiKey,
            grant_id: Some("g".into()),
        });
        s.devices.push(PairedDevice {
            id: "d1".into(),
            name: "Pixel".into(),
            token_hash: "abc".into(),
            scopes: vec!["control".into()],
            paired_at_ms: 5,
            last_seen_ms: Some(9),
        });
        s.save(dir.path()).unwrap();
        let back = PersistedSettings::load(dir.path());
        assert_eq!(back.settings, s.settings);
        assert_eq!(back.devices, s.devices);
        assert!(!dir.path().join("settings.json.tmp").exists());
    }

    #[test]
    fn missing_file_gives_defaults_and_partial_file_fills_in() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(
            PersistedSettings::load(dir.path()),
            PersistedSettings::default()
        );
        std::fs::write(
            dir.path().join(SETTINGS_FILE),
            r#"{"settings":{"volume":250,"remote":{"port":0}},"future":1}"#,
        )
        .unwrap();
        let s = PersistedSettings::load(dir.path());
        assert_eq!(s.settings.volume, 100);
        assert_eq!(s.settings.remote.port, DEFAULT_REMOTE_PORT);
        assert_eq!(s.settings.song_columns, default_song_columns());
    }

    #[test]
    fn corrupt_file_is_moved_aside() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(SETTINGS_FILE), "{ not json").unwrap();
        let s = PersistedSettings::load(dir.path());
        assert_eq!(s, PersistedSettings::default());
        assert!(dir.path().join("settings.json.bad").exists());
    }

    #[test]
    fn save_replaces_existing_file() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = PersistedSettings::default();
        s.save(dir.path()).unwrap();
        s.settings.volume = 7;
        s.save(dir.path()).unwrap();
        assert_eq!(PersistedSettings::load(dir.path()).settings.volume, 7);
    }
}
