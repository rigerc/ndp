//! The pages of the main area and their shared helpers.

pub mod albums;
pub mod connect;
pub mod editor;
pub mod home;
pub mod now_playing;
pub mod playlist;
pub mod remote;
pub mod search;
pub mod settings;
pub mod songs;

use gpui_kit::{App, Styled, div, px};
use ndp_core::{QueueCommand, QueueSource};
use ndp_library::{LibraryFilter, PlaylistRow};

use crate::bridge::{CoreModel, Services};
use crate::nav::Route;

/// What a data view loaded its rows for. When the key changes (a sync finished, a song
/// changed or the library filter moved) the view queries again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataKey {
    rev: u64,
    filter: Option<Vec<i64>>,
}

impl DataKey {
    /// The key for the model's current state.
    pub fn of(model: &CoreModel) -> Self {
        Self {
            rev: model.library_rev,
            filter: model.library.filter.clone(),
        }
    }

    /// The library filter to query with.
    pub fn library_filter(&self) -> LibraryFilter {
        LibraryFilter {
            library_ids: self.filter.clone(),
        }
    }
}

/// Replace the queue with `source` and start playing, staying on the current page.
pub fn start_source(services: &Services, source: QueueSource, start_index: usize) {
    services.core.dispatch(QueueCommand::Replace {
        source,
        start_index,
        play: true,
    });
}

/// Replace the queue with `source`, start playing and show Now Playing.
pub fn play_source(services: &Services, source: QueueSource, start_index: usize, cx: &mut App) {
    start_source(services, source, start_index);
    services
        .nav
        .update(cx, |nav, cx| nav.go(Route::NowPlaying, cx));
}

/// What playing `playlist` queues: a smart playlist runs its rules, a regular one its songs.
pub fn playlist_source(playlist: &PlaylistRow) -> QueueSource {
    if playlist.smart {
        QueueSource::SmartPlaylist {
            id: playlist.id.clone(),
        }
    } else {
        QueueSource::Playlist {
            id: playlist.id.clone(),
        }
    }
}

/// Open `playlist`: a smart playlist in the editor, a regular one on its page.
pub fn open_playlist(services: &Services, playlist: &PlaylistRow, cx: &mut App) {
    let route = if playlist.smart {
        Route::Editor
    } else {
        Route::Playlist
    };
    let id = playlist.id.clone();
    services
        .nav
        .update(cx, |nav, cx| nav.open(route, Some(id), cx));
}

/// Open the editor on a new smart playlist.
pub fn new_smart_playlist(services: &Services, cx: &mut App) {
    services
        .nav
        .update(cx, |nav, cx| nav.open(Route::Editor, None, cx));
}

/// Play an album from its first song.
pub fn play_album(services: &Services, album_id: &str, cx: &mut App) {
    play_source(
        services,
        QueueSource::Album {
            id: album_id.to_owned(),
        },
        0,
        cx,
    );
}

/// The standard page column: padded, centred, at most 1390 px wide.
pub fn page_column() -> gpui_kit::Div {
    div()
        .w_full()
        .max_w(px(1390.0))
        .mx_auto()
        .px(px(26.0))
        .pt(px(23.0))
        .pb(px(26.0))
}

/// Columns of a card grid that fits `available` pixels with cards at least `min_card`
/// wide, within `min..=max`.
pub fn grid_columns(available: f32, min_card: f32, gap: f32, min: usize, max: usize) -> usize {
    (((available + gap) / (min_card + gap)).floor() as usize).clamp(min, max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_columns_fit_and_clamp() {
        assert_eq!(grid_columns(834.0, 150.0, 14.0, 2, 8), 5);
        assert_eq!(grid_columns(100.0, 150.0, 14.0, 2, 8), 2);
        assert_eq!(grid_columns(4000.0, 150.0, 14.0, 2, 8), 8);
    }
}
