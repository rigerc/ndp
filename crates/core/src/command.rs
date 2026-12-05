//! Commands: everything a client (desktop UI or remote server) can ask core
//! to do.
//!
//! Commands are plain data and deserialize from camelCase JSON, so the remote
//! server can map HTTP bodies straight onto them. See
//! [`CoreHandle::send`](crate::CoreHandle::send) for how they run.

use std::path::PathBuf;

use ndp_smart::Criteria;
use serde::{Deserialize, Serialize};

use crate::queue::RepeatMode;
use crate::settings::{AppearanceSettings, HomeSectionSetting, ReplayGainSetting};
use crate::state::{DeviceInfo, OutputInfo};

/// A request to core.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "args", rename_all = "camelCase")]
pub enum Command {
    /// Transport and playback modes.
    Player(PlayerCommand),
    /// Queue editing.
    Queue(QueueCommand),
    /// Love and rate.
    Song(SongCommand),
    /// Sync and library filter.
    Library(LibraryCommand),
    /// Playlists.
    Playlist(PlaylistCommand),
    /// Audio output.
    Output(OutputCommand),
    /// Server account.
    Account(AccountCommand),
    /// Settings.
    Settings(SettingsCommand),
    /// Phone remote registry.
    Remote(RemoteCommand),
}

macro_rules! from_cmd {
    ($($ty:ident => $variant:ident),* $(,)?) => {$(
        impl From<$ty> for Command {
            fn from(c: $ty) -> Self { Command::$variant(c) }
        }
    )*};
}

from_cmd!(
    PlayerCommand => Player,
    QueueCommand => Queue,
    SongCommand => Song,
    LibraryCommand => Library,
    PlaylistCommand => Playlist,
    OutputCommand => Output,
    AccountCommand => Account,
    SettingsCommand => Settings,
    RemoteCommand => Remote,
);

/// Transport controls.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum PlayerCommand {
    /// Starts or resumes playback. From a stopped queue it plays the current
    /// item, or the first one.
    Play,
    /// Pauses.
    Pause,
    /// Plays when paused or stopped, pauses when playing.
    Toggle,
    /// Stops and unloads the current track. The queue stays.
    Stop,
    /// Goes to the next item. At the end of a non-repeating queue it stops.
    Next,
    /// Restarts the current item when more than 3 seconds in, otherwise goes
    /// to the previous item.
    Previous,
    /// Seeks within the current track.
    #[serde(rename_all = "camelCase")]
    Seek {
        /// Target position in milliseconds.
        position_ms: u64,
    },
    /// Sets the volume.
    SetVolume {
        /// 0 to 100.
        volume: u8,
    },
    /// Turns shuffle on or off.
    SetShuffle {
        /// The new state.
        enabled: bool,
    },
    /// Sets the repeat mode.
    SetRepeat {
        /// The new mode.
        mode: RepeatMode,
    },
}

/// What to put in the queue.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum QueueSource {
    /// All songs of an album.
    Album {
        /// Album id.
        id: String,
    },
    /// A regular playlist.
    Playlist {
        /// Playlist id.
        id: String,
    },
    /// A smart playlist by id. Its rules are evaluated locally; when the
    /// rules cannot be read the server's last evaluation is used.
    SmartPlaylist {
        /// Playlist id.
        id: String,
    },
    /// Smart playlist rules that are not saved (the editor's preview).
    SmartCriteria {
        /// The rules.
        criteria: Box<Criteria>,
        /// A name for the "Playing from" line.
        name: Option<String>,
    },
    /// An explicit list, such as search results.
    Songs {
        /// Song ids, in play order.
        ids: Vec<String>,
        /// A name for the "Playing from" line.
        name: Option<String>,
    },
    /// All songs of an artist, album by album.
    Artist {
        /// Artist id.
        id: String,
    },
}

/// Queue editing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum QueueCommand {
    /// Replaces the queue with `source`, starting at `start_index` of the
    /// resolved song list.
    #[serde(rename_all = "camelCase")]
    Replace {
        /// What to queue.
        source: QueueSource,
        /// Index of the song to start with.
        #[serde(default)]
        start_index: usize,
        /// Start playing right away (default true).
        #[serde(default = "yes")]
        play: bool,
    },
    /// Plays `source` after the current item.
    AddNext {
        /// What to add.
        source: QueueSource,
    },
    /// Appends `source`.
    AddLast {
        /// What to add.
        source: QueueSource,
    },
    /// Removes the item at `index`.
    Remove {
        /// Natural-order index.
        index: usize,
    },
    /// Moves an item.
    Move {
        /// Where it is.
        from: usize,
        /// Where it should end up.
        to: usize,
    },
    /// Empties the queue and stops.
    Clear,
    /// Plays the item at `index`.
    JumpTo {
        /// Natural-order index.
        index: usize,
    },
    /// Loads the server's saved queue (offered in
    /// [`QueueState::restorable_queue`](crate::QueueState)).
    RestoreServerQueue {
        /// Start playing right away.
        #[serde(default)]
        play: bool,
    },
}

fn yes() -> bool {
    true
}

/// Loves and ratings. The local row changes first and the server is written
/// through to; a refused write is rolled back and returned as an error.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum SongCommand {
    /// Stars a song.
    #[serde(rename_all = "camelCase")]
    Love {
        /// Song id.
        song_id: String,
    },
    /// Removes the star.
    #[serde(rename_all = "camelCase")]
    Unlove {
        /// Song id.
        song_id: String,
    },
    /// Sets the rating; 0 clears it.
    #[serde(rename_all = "camelCase")]
    Rate {
        /// Song id.
        song_id: String,
        /// 0 to 5.
        rating: u8,
    },
}

/// Library commands.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum LibraryCommand {
    /// Starts a session load. Returns once it has started, or at once when one
    /// is already running.
    Refresh,
    /// Restricts every list to these library ids; `None` shows all.
    #[serde(rename_all = "camelCase")]
    SetFilter {
        /// The libraries to show.
        library_ids: Option<Vec<i64>>,
    },
}

/// Playlist commands. Everything except export needs a connection.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum PlaylistCommand {
    /// Creates a regular playlist. Replies [`Reply::Id`].
    #[serde(rename_all = "camelCase")]
    Create {
        /// Name.
        name: String,
        /// Songs to put in it.
        song_ids: Vec<String>,
    },
    /// Adds songs to a regular playlist.
    #[serde(rename_all = "camelCase")]
    AddSongs {
        /// Playlist id.
        playlist_id: String,
        /// Songs to append.
        song_ids: Vec<String>,
    },
    /// Creates a smart playlist through the native API. Replies
    /// [`Reply::Id`]. Fails with `Unavailable` when the server refuses; offer
    /// [`PlaylistCommand::ExportNsp`] then.
    CreateSmart {
        /// Name.
        name: String,
        /// Description.
        #[serde(default)]
        comment: String,
        /// Whether other users see it.
        #[serde(default)]
        public: bool,
        /// The rules.
        criteria: Box<Criteria>,
    },
    /// Changes a smart playlist. Only the fields that are set change.
    UpdateSmart {
        /// Playlist id.
        id: String,
        /// New name.
        name: Option<String>,
        /// New description.
        comment: Option<String>,
        /// New visibility.
        public: Option<bool>,
        /// New rules.
        criteria: Option<Box<Criteria>>,
    },
    /// Deletes a playlist of either kind.
    Delete {
        /// Playlist id.
        id: String,
    },
    /// Writes the rules as a Navidrome `.nsp` file. Replies
    /// [`Reply::Path`]. Works offline.
    ExportNsp {
        /// The rules.
        criteria: Box<Criteria>,
        /// The playlist name stored in the file.
        name: Option<String>,
        /// Where to write.
        path: PathBuf,
    },
}

/// Output commands.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum OutputCommand {
    /// Lists the devices. Replies [`Reply::Outputs`].
    List,
    /// Switches the device; `None` is the system default.
    Select {
        /// Device id from [`OutputInfo::id`].
        device: Option<String>,
    },
}

/// Account commands.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum AccountCommand {
    /// Signs in and starts syncing.
    Connect {
        /// Server root URL.
        url: String,
        /// User name.
        username: String,
        /// Password.
        password: String,
        /// An OpenSubsonic API key to use when the server accepts keys.
        #[serde(default)]
        api_key: Option<String>,
    },
    /// Forgets the account, its secrets and the play queue.
    SignOut,
    /// Lists the devices signed in to this account (API v1 grants). Replies
    /// [`Reply::Grants`]. Fails with `Unavailable` when the server has no
    /// grants.
    ListGrants,
    /// Signs a device out of the account by revoking its grant.
    RevokeGrant {
        /// Grant id from [`GrantInfo::id`](crate::GrantInfo).
        id: String,
    },
}

/// Settings changes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum SettingsCommand {
    /// Sets the ReplayGain mode.
    SetReplayGain {
        /// The mode.
        mode: ReplayGainSetting,
    },
    /// Sets the song table columns.
    SetSongColumns {
        /// Column keys in order.
        columns: Vec<String>,
    },
    /// Replaces the appearance settings. Out-of-range values are clamped.
    SetAppearance {
        /// The new appearance.
        appearance: AppearanceSettings,
    },
    /// Replaces the Home section order and visibility. Repeats are dropped and
    /// missing sections appended.
    SetHomeSections {
        /// The sections in display order.
        sections: Vec<HomeSectionSetting>,
    },
    /// Turns the phone remote on or off.
    SetRemoteEnabled {
        /// The new state.
        enabled: bool,
    },
    /// Sets the phone remote port.
    SetRemotePort {
        /// The port (not 0).
        port: u16,
    },
}

/// A device to add to the registry. The remote crate does the pairing and
/// hands over the result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewDevice {
    /// Name given by the phone.
    pub name: String,
    /// Hash of the device token. Core never sees the token.
    pub token_hash: String,
    /// Granted scopes.
    pub scopes: Vec<String>,
}

/// Remote device registry commands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum RemoteCommand {
    /// Registers a paired device. Replies [`Reply::Device`].
    AddDevice(NewDevice),
    /// Removes a device; its token stops working.
    RevokeDevice {
        /// Device id.
        id: String,
    },
    /// Records that a device just made a request. Throttled: persisted lazily.
    TouchDevice {
        /// Device id.
        id: String,
    },
    /// Lists the devices with their token hashes. Replies [`Reply::Devices`].
    ListDevices,
}

/// What a command returns on success.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type", content = "value", rename_all = "camelCase")]
pub enum Reply {
    /// Done; nothing to report.
    Ack,
    /// The id of something that was created.
    Id(String),
    /// A file that was written.
    Path(PathBuf),
    /// Output devices.
    Outputs(Vec<OutputInfo>),
    /// One device.
    Device(DeviceInfo),
    /// All paired devices, with token hashes.
    Devices(Vec<crate::settings::PairedDevice>),
    /// The account's grants on the server.
    Grants(Vec<crate::dto::GrantInfo>),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_parse_from_json() {
        let c: Command =
            serde_json::from_str(r#"{"type":"player","args":{"type":"seek","positionMs":1500}}"#)
                .unwrap();
        assert!(matches!(
            c,
            Command::Player(PlayerCommand::Seek { position_ms: 1500 })
        ));
        let c: Command = serde_json::from_str(
            r#"{"type":"queue","args":{"type":"replace","source":{"type":"album","id":"a1"}}}"#,
        )
        .unwrap();
        match c {
            Command::Queue(QueueCommand::Replace {
                start_index, play, ..
            }) => {
                assert_eq!(start_index, 0);
                assert!(play);
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn smart_criteria_source_round_trips() {
        let criteria = ndp_smart::templates::top_rated();
        let c = QueueCommand::AddLast {
            source: QueueSource::SmartCriteria {
                criteria: Box::new(criteria.clone()),
                name: None,
            },
        };
        let json = serde_json::to_string(&c).unwrap();
        let back: QueueCommand = serde_json::from_str(&json).unwrap();
        assert_eq!(back, c);
    }
}
