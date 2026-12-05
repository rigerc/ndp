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

/// Reads `T`, or the default when the value is of the wrong type or an
/// unknown variant, so a bad appearance value never fails the whole file.
fn lenient<'de, D, T>(deserializer: D) -> std::result::Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::de::DeserializeOwned + Default,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(value).unwrap_or_default())
}

/// Like [`lenient`], with an explicit fallback.
fn lenient_or<'de, D, T>(deserializer: D, fallback: T) -> std::result::Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::de::DeserializeOwned,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(value).unwrap_or(fallback))
}

fn opacity_or_opaque<'de, D: serde::Deserializer<'de>>(d: D) -> std::result::Result<u8, D::Error> {
    lenient_or(d, 100)
}

fn gap_or_default<'de, D: serde::Deserializer<'de>>(d: D) -> std::result::Result<u8, D::Error> {
    lenient_or(d, 2)
}

fn height_or_default<'de, D: serde::Deserializer<'de>>(d: D) -> std::result::Result<u8, D::Error> {
    lenient_or(d, 38)
}

fn true_or_default<'de, D: serde::Deserializer<'de>>(d: D) -> std::result::Result<bool, D::Error> {
    lenient_or(d, true)
}

/// The accent colour preset.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Accent {
    /// The brand violet.
    #[default]
    Violet,
    /// Cyan.
    Cyan,
    /// Magenta.
    Magenta,
    /// Green.
    Green,
    /// Amber.
    Amber,
}

/// The background tone preset.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BackgroundTone {
    /// The brand midnight blue.
    #[default]
    Midnight,
    /// A desaturated grey-blue.
    Neutral,
    /// Near black.
    Black,
}

/// How the waveform seek bar is drawn.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WaveStyle {
    /// Vertical bars.
    #[default]
    Bars,
    /// Bars mirrored around the centre line.
    Mirrored,
    /// A single line.
    Line,
    /// A plain progress bar.
    Plain,
}

/// How many waveform bars are drawn.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Density {
    /// Fit the width.
    #[default]
    Auto,
    /// A fixed count, `24..=160`.
    Fixed(u16),
}

/// The waveform density range.
pub const DENSITY_RANGE: std::ops::RangeInclusive<u16> = 24..=160;
/// The waveform gap range in pixels.
pub const GAP_RANGE: std::ops::RangeInclusive<u8> = 0..=4;
/// The waveform height range in pixels.
pub const HEIGHT_RANGE: std::ops::RangeInclusive<u8> = 24..=56;
/// The window opacity range in percent.
pub const OPACITY_RANGE: std::ops::RangeInclusive<u8> = 50..=100;

/// The waveform seek bar's look.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct WaveformSettings {
    /// Drawing style.
    #[serde(deserialize_with = "lenient")]
    pub style: WaveStyle,
    /// Bar count.
    #[serde(deserialize_with = "lenient")]
    pub density: Density,
    /// Gap between bars, in pixels.
    #[serde(deserialize_with = "gap_or_default")]
    pub gap: u8,
    /// Height in pixels.
    #[serde(deserialize_with = "height_or_default")]
    pub height: u8,
    /// Rounded bar ends.
    #[serde(deserialize_with = "true_or_default")]
    pub rounded: bool,
    /// Show the playhead line.
    #[serde(deserialize_with = "true_or_default")]
    pub playhead: bool,
}

impl Default for WaveformSettings {
    fn default() -> Self {
        Self {
            style: WaveStyle::Bars,
            density: Density::Auto,
            gap: 2,
            height: 38,
            rounded: true,
            playhead: true,
        }
    }
}

impl WaveformSettings {
    /// Clamps every number into its range.
    pub fn sanitize(&mut self) {
        if let Density::Fixed(n) = self.density {
            self.density = Density::Fixed(n.clamp(*DENSITY_RANGE.start(), *DENSITY_RANGE.end()));
        }
        self.gap = self.gap.clamp(*GAP_RANGE.start(), *GAP_RANGE.end());
        self.height = self
            .height
            .clamp(*HEIGHT_RANGE.start(), *HEIGHT_RANGE.end());
    }
}

/// The player bar's own transparency. By default it follows the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PlayerBarAppearance {
    /// Use the window's opacity and blur instead of the values below.
    #[serde(deserialize_with = "true_or_default")]
    pub match_window: bool,
    /// Bar opacity in percent, `50..=100`.
    #[serde(deserialize_with = "opacity_or_opaque")]
    pub opacity: u8,
    /// Blur behind a translucent bar, where the system supports it.
    #[serde(deserialize_with = "lenient")]
    pub blur: bool,
}

impl Default for PlayerBarAppearance {
    fn default() -> Self {
        Self {
            match_window: true,
            opacity: 100,
            blur: false,
        }
    }
}

/// Colours, window transparency and the waveform look.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppearanceSettings {
    /// Accent preset.
    #[serde(deserialize_with = "lenient")]
    pub accent: Accent,
    /// Background tone preset.
    #[serde(deserialize_with = "lenient")]
    pub background: BackgroundTone,
    /// Window opacity in percent, `50..=100`.
    #[serde(deserialize_with = "opacity_or_opaque")]
    pub opacity: u8,
    /// Blur behind a translucent window, where the system supports it.
    #[serde(deserialize_with = "lenient")]
    pub blur: bool,
    /// The player bar's transparency.
    #[serde(deserialize_with = "lenient")]
    pub player_bar: PlayerBarAppearance,
    /// The waveform seek bar.
    #[serde(deserialize_with = "lenient")]
    pub waveform: WaveformSettings,
}

impl Default for AppearanceSettings {
    fn default() -> Self {
        Self {
            accent: Accent::Violet,
            background: BackgroundTone::Midnight,
            opacity: 100,
            blur: false,
            player_bar: PlayerBarAppearance::default(),
            waveform: WaveformSettings::default(),
        }
    }
}

impl AppearanceSettings {
    /// Clamps every number into its range.
    pub fn sanitize(&mut self) {
        self.opacity = self
            .opacity
            .clamp(*OPACITY_RANGE.start(), *OPACITY_RANGE.end());
        self.player_bar.opacity = self
            .player_bar
            .opacity
            .clamp(*OPACITY_RANGE.start(), *OPACITY_RANGE.end());
        self.waveform.sanitize();
    }

    /// The opacity and blur the player bar shows: the window's while it
    /// matches the window, otherwise its own.
    pub fn player_bar_look(&self) -> (u8, bool) {
        if self.player_bar.match_window {
            (self.opacity, self.blur)
        } else {
            (self.player_bar.opacity, self.player_bar.blur)
        }
    }
}

/// A section of the Home page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum HomeSection {
    /// One recently added album, shown large.
    Featured,
    /// Albums by date added, newest first.
    RecentlyAdded,
    /// Albums by when they were last played.
    RecentlyPlayed,
    /// Albums by play count.
    MostPlayed,
    /// Albums marked as favourites.
    Favourites,
    /// Albums rated four stars or more.
    TopRated,
    /// A random pick of albums.
    Random,
    /// Playlists.
    Playlists,
}

impl HomeSection {
    /// Every section in its default order.
    pub const ALL: [HomeSection; 8] = [
        HomeSection::Featured,
        HomeSection::RecentlyAdded,
        HomeSection::RecentlyPlayed,
        HomeSection::Favourites,
        HomeSection::Playlists,
        HomeSection::MostPlayed,
        HomeSection::TopRated,
        HomeSection::Random,
    ];

    /// Whether the section shows on a fresh install.
    pub fn shown_by_default(self) -> bool {
        !matches!(
            self,
            HomeSection::MostPlayed | HomeSection::TopRated | HomeSection::Random
        )
    }
}

/// One Home section and whether it shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HomeSectionSetting {
    /// The section.
    pub section: HomeSection,
    /// Shown on Home.
    pub visible: bool,
}

/// The Home sections in their default order and visibility.
pub fn default_home_sections() -> Vec<HomeSectionSetting> {
    HomeSection::ALL
        .into_iter()
        .map(|section| HomeSectionSetting {
            section,
            visible: section.shown_by_default(),
        })
        .collect()
}

/// Makes a section list complete: drops repeats, then appends any section it is
/// missing (one a newer version added) with its default visibility.
pub fn normalize_home_sections(sections: &mut Vec<HomeSectionSetting>) {
    let mut seen = std::collections::HashSet::new();
    sections.retain(|s| seen.insert(s.section));
    for section in HomeSection::ALL {
        if !seen.contains(&section) {
            sections.push(HomeSectionSetting {
                section,
                visible: section.shown_by_default(),
            });
        }
    }
}

/// Reads the Home sections, skipping entries this version does not know.
fn lenient_home_sections<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> std::result::Result<Vec<HomeSectionSetting>, D::Error> {
    let value = serde_json::Value::deserialize(d)?;
    let entries = match value {
        serde_json::Value::Array(entries) => entries,
        _ => return Ok(default_home_sections()),
    };
    let mut sections: Vec<HomeSectionSetting> = entries
        .into_iter()
        .filter_map(|entry| serde_json::from_value(entry).ok())
        .collect();
    normalize_home_sections(&mut sections);
    Ok(sections)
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
    /// Colours, transparency and the waveform look.
    #[serde(deserialize_with = "lenient")]
    pub appearance: AppearanceSettings,
    /// Home sections in display order, each shown or hidden.
    #[serde(deserialize_with = "lenient_home_sections")]
    pub home_sections: Vec<HomeSectionSetting>,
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
            appearance: AppearanceSettings::default(),
            home_sections: default_home_sections(),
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
        self.settings.appearance.sanitize();
        normalize_home_sections(&mut self.settings.home_sections);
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
    fn an_old_file_without_appearance_loads_the_defaults() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join(SETTINGS_FILE),
            r#"{"settings":{"volume":30}}"#,
        )
        .unwrap();
        let s = PersistedSettings::load(dir.path());
        assert_eq!(s.settings.volume, 30);
        assert_eq!(s.settings.appearance, AppearanceSettings::default());
    }

    #[test]
    fn bad_appearance_values_fall_back_without_failing_the_file() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join(SETTINGS_FILE),
            r#"{"settings":{"volume":30,"appearance":{
                "accent":"chartreuse","background":"black","opacity":"lots","blur":true,
                "playerBar":{"matchWindow":"no","opacity":-3,"blur":true},
                "waveform":{"style":"zigzag","density":{"fixed":9000},"gap":7,"height":"tall","rounded":false}}}}"#,
        )
        .unwrap();
        let s = PersistedSettings::load(dir.path());
        assert!(!dir.path().join("settings.json.bad").exists());
        assert_eq!(s.settings.volume, 30);
        let a = s.settings.appearance;
        assert_eq!(a.accent, Accent::Violet);
        assert_eq!(a.background, BackgroundTone::Black);
        assert_eq!(a.opacity, 100);
        assert!(a.blur);
        assert!(a.player_bar.match_window);
        assert_eq!(a.player_bar.opacity, 100);
        assert!(a.player_bar.blur);
        assert_eq!(a.waveform.style, WaveStyle::Bars);
        assert_eq!(a.waveform.density, Density::Fixed(160));
        assert_eq!(a.waveform.gap, 4);
        assert_eq!(a.waveform.height, 38);
        assert!(!a.waveform.rounded);
        assert!(a.waveform.playhead);
    }

    #[test]
    fn appearance_round_trips() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = PersistedSettings::default();
        s.settings.appearance = AppearanceSettings {
            accent: Accent::Amber,
            background: BackgroundTone::Neutral,
            opacity: 70,
            blur: true,
            player_bar: PlayerBarAppearance {
                match_window: false,
                opacity: 85,
                blur: false,
            },
            waveform: WaveformSettings {
                style: WaveStyle::Mirrored,
                density: Density::Fixed(80),
                ..WaveformSettings::default()
            },
        };
        s.save(dir.path()).unwrap();
        assert_eq!(PersistedSettings::load(dir.path()).settings, s.settings);
    }

    #[test]
    fn the_player_bar_follows_the_window_until_set_apart() {
        let mut a = AppearanceSettings {
            opacity: 70,
            blur: true,
            player_bar: PlayerBarAppearance {
                match_window: true,
                opacity: 90,
                blur: false,
            },
            ..AppearanceSettings::default()
        };
        assert_eq!(a.player_bar_look(), (70, true));
        a.player_bar.match_window = false;
        assert_eq!(a.player_bar_look(), (90, false));
        a.player_bar.opacity = 10;
        a.sanitize();
        assert_eq!(a.player_bar_look(), (50, false));
    }

    #[test]
    fn home_sections_keep_their_order_and_gain_new_ones() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join(SETTINGS_FILE),
            r#"{"settings":{"homeSections":[
                {"section":"playlists","visible":true},
                {"section":"someFutureSection","visible":true},
                {"section":"featured","visible":false},
                {"section":"playlists","visible":false},
                "junk"]}}"#,
        )
        .unwrap();
        let sections = PersistedSettings::load(dir.path()).settings.home_sections;
        assert_eq!(sections.len(), HomeSection::ALL.len());
        assert_eq!(
            sections[0],
            HomeSectionSetting {
                section: HomeSection::Playlists,
                visible: true
            }
        );
        assert_eq!(
            sections[1],
            HomeSectionSetting {
                section: HomeSection::Featured,
                visible: false
            }
        );
        let random = sections
            .iter()
            .find(|s| s.section == HomeSection::Random)
            .unwrap();
        assert!(!random.visible);
    }

    #[test]
    fn a_file_without_home_sections_gets_the_defaults() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(SETTINGS_FILE), r#"{"settings":{}}"#).unwrap();
        let s = PersistedSettings::load(dir.path());
        assert_eq!(s.settings.home_sections, default_home_sections());
        let mut bad = PersistedSettings::default();
        bad.settings.home_sections = Vec::new();
        bad.sanitize();
        assert_eq!(bad.settings.home_sections, default_home_sections());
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
