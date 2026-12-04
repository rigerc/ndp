//! What a server can do, merged from API v1 and OpenSubsonic.
//!
//! Features check these fields, never version strings.

use std::collections::BTreeMap;

use opensubsonic::data::{OpenSubsonicExtension, ServerInfo};

use crate::v1;

/// What [`Server::probe`](crate::Server::probe) learned before login.
#[derive(Debug, Clone, PartialEq)]
pub struct Probe {
    /// The server root that was probed.
    pub url: String,
    /// Whether `GET /api/v1/server` answered.
    pub api_v1: bool,
    /// The public description from API v1. `None` on older servers.
    pub v1_server: Option<v1::ServerInfo>,
    /// What Subsonic `ping` reported. On the fallback path the probe only sees
    /// an authentication error, so the fields may be empty until
    /// [`Server::connect`](crate::Server::connect) reads them with credentials.
    pub subsonic: Option<ServerInfo>,
}

impl Probe {
    /// A name to show the user, such as `Navidrome`.
    pub fn display_name(&self) -> String {
        if let Some(info) = &self.v1_server {
            return info.name.clone();
        }
        self.subsonic
            .as_ref()
            .and_then(|p| p.server_type.clone())
            .unwrap_or_else(|| "Subsonic server".to_owned())
    }

    /// The server version for display only. Never branch on it.
    pub fn display_version(&self) -> Option<String> {
        self.v1_server
            .as_ref()
            .map(|i| i.server_version.clone())
            .or_else(|| {
                self.subsonic
                    .as_ref()
                    .and_then(|p| p.server_version.clone())
            })
    }

    /// Whether the first admin still has to be created.
    pub fn setup_required(&self) -> bool {
        self.v1_server.as_ref().is_some_and(|i| i.setup_required)
    }

    /// Whether the server accepts a password login through API v1.
    pub fn v1_password_login(&self) -> bool {
        self.v1_server
            .as_ref()
            .is_some_and(|i| i.login_methods.has_password())
    }

    /// Whether the server looks like Navidrome (and so has `/api`).
    pub fn is_navidrome(&self) -> bool {
        self.api_v1
            || self
                .subsonic
                .as_ref()
                .and_then(|p| p.server_type.as_deref())
                .is_some_and(|t| t.eq_ignore_ascii_case("navidrome"))
    }
}

/// Groups the extension list by name.
fn extension_map(extensions: &[OpenSubsonicExtension]) -> BTreeMap<String, Vec<u32>> {
    extensions
        .iter()
        .map(|e| {
            (
                e.name.clone(),
                e.versions.iter().map(|v| *v as u32).collect(),
            )
        })
        .collect()
}

/// The features of a server.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Capabilities {
    /// The server answers `/api/v1`.
    pub api_v1: bool,
    /// The `/api/v1/capabilities` list was read. False when no grant was
    /// available, in which case the `v1_*` flags below are unknown, not absent.
    pub v1_known: bool,
    /// API v1 lists the `grants` module: grants can be listed and revoked.
    pub v1_grants: bool,
    /// API v1 lists the `password` module.
    pub v1_password: bool,
    /// The server speaks OpenSubsonic.
    pub open_subsonic: bool,
    /// The native `/api` can be tried. True for Navidrome. It stays a hint:
    /// the first call decides, through `NativeError::Unavailable`.
    pub native_api: bool,
    /// Extension `apiKeyAuthentication`.
    pub api_key_auth: bool,
    /// Extension `formPost`: credentials can go in a POST body. Always false:
    /// the `/rest` client issues GET only.
    pub form_post: bool,
    /// Extension `songLyrics`: `getLyricsBySongId`.
    pub song_lyrics: bool,
    /// Extension `sonicSimilarity`: `getSonicSimilarTracks` and `findSonicPath`.
    pub sonic_similarity: bool,
    /// Extension `transcoding`.
    pub transcoding: bool,
    /// Extension `transcodeOffset`.
    pub transcode_offset: bool,
    /// Extension `indexBasedQueue`.
    pub index_based_queue: bool,
    /// Extension `playbackReport`.
    pub playback_report: bool,
    /// Extension `topSongsByArtistId`.
    pub top_songs_by_artist_id: bool,
    /// Every OpenSubsonic extension with its versions, known or not.
    pub extensions: BTreeMap<String, Vec<u32>>,
    /// Every API v1 module with its version, known or not.
    pub v1_modules: BTreeMap<String, u32>,
}

impl Capabilities {
    /// Merges the pieces. Each part may be absent.
    pub fn merge(
        probe: &Probe,
        v1: Option<&v1::Capabilities>,
        extensions: &[OpenSubsonicExtension],
    ) -> Self {
        let ext = extension_map(extensions);
        let has = |name: &str| ext.contains_key(name);
        let v1_modules = v1.map(v1::Capabilities::modules).unwrap_or_default();
        Self {
            api_v1: probe.api_v1,
            v1_known: v1.is_some(),
            v1_grants: v1_modules.contains_key("grants"),
            v1_password: v1_modules.contains_key("password") || probe.v1_password_login(),
            open_subsonic: probe.subsonic.as_ref().is_some_and(|p| p.open_subsonic)
                || !extensions.is_empty(),
            native_api: probe.is_navidrome(),
            api_key_auth: has("apiKeyAuthentication"),
            // The crate sends every request as GET, so `formPost` is never used.
            form_post: false,
            song_lyrics: has("songLyrics"),
            sonic_similarity: has("sonicSimilarity"),
            transcoding: has("transcoding"),
            transcode_offset: has("transcodeOffset"),
            index_based_queue: has("indexBasedQueue"),
            playback_report: has("playbackReport"),
            top_songs_by_artist_id: has("topSongsByArtistId"),
            extensions: ext,
            v1_modules,
        }
    }
}
