//! A regular playlist: title, length, Play and Shuffle, and its songs.
//!
//! The song rows use [`song_cell`](super::songs::song_cell), so they look like the Songs
//! table. Double-click plays from that row; right-click opens the song menu.

use std::ops::Range;
use std::sync::Arc;

use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::prelude::*;
use gpui_kit::{
    ClickEvent, Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, Render, StatefulInteractiveElement, Styled, Subscription,
    UniformListScrollHandle, Window, div, px, uniform_list,
};
use ndp_core::{PlayerCommand, PlaylistCommand, QueueCommand, QueueSource};
use ndp_library::{PlaylistRow, SongRow};
use ndp_ui::components::{ActionButton, EmptyNote, PageTitle};
use ndp_ui::theme::{ActiveTokens, font_size, radius, weight};

use super::DataKey;
use super::songs::{Column, song_cell, visible_columns};
use crate::bridge::Services;
use crate::fmt;
use crate::nav::{NavEvent, Route};
use crate::overlay::MenuTarget;

const ROW_HEIGHT: f32 = 40.0;
const COLUMN_KEYS: [&str; 4] = ["title", "artist", "album", "duration"];

/// The regular playlist page.
pub struct PlaylistView {
    services: Services,
    id: Option<String>,
    playlist: Option<PlaylistRow>,
    songs: Arc<Vec<SongRow>>,
    loaded: bool,
    selected: Option<usize>,
    scroll: UniformListScrollHandle,
    key: Option<DataKey>,
    _load: Option<gpui_kit::Task<()>>,
    _subscriptions: Vec<Subscription>,
}

impl PlaylistView {
    /// Create the page for the playlist the navigation points at.
    pub fn new(services: Services, cx: &mut Context<Self>) -> Self {
        let subscriptions = vec![
            cx.observe(&services.model, |this, _, cx| this.maybe_reload(cx)),
            cx.observe(&services.covers, |_, _, cx| cx.notify()),
            cx.subscribe(&services.nav, |this, _, event: &NavEvent, cx| {
                if matches!(event, NavEvent::Route(Route::Playlist)) {
                    this.target_changed(cx);
                }
            }),
        ];
        let mut view = Self {
            services,
            id: None,
            playlist: None,
            songs: Arc::default(),
            loaded: false,
            selected: None,
            scroll: UniformListScrollHandle::new(),
            key: None,
            _load: None,
            _subscriptions: subscriptions,
        };
        view.target_changed(cx);
        view
    }

    fn target_changed(&mut self, cx: &mut Context<Self>) {
        let target = self.services.nav.read(cx).target().map(str::to_owned);
        if target != self.id {
            self.id = target;
            self.playlist = None;
            self.songs = Arc::default();
            self.loaded = false;
            self.selected = None;
        }
        self.key = None;
        self.maybe_reload(cx);
    }

    fn maybe_reload(&mut self, cx: &mut Context<Self>) {
        let key = DataKey::of(self.services.model.read(cx));
        if self.key.as_ref() == Some(&key) {
            return;
        }
        self.key = Some(key);
        let Some(id) = self.id.clone() else { return };
        let library = self.services.core.library();
        self._load = Some(cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_spawn(async move {
                    let playlist = library.playlists()?.into_iter().find(|p| p.id == id);
                    let songs = library.playlist_songs(&id)?;
                    Ok::<_, ndp_library::Error>((playlist, songs))
                })
                .await;
            this.update(cx, |this, cx| {
                match loaded {
                    Ok((playlist, songs)) => {
                        this.playlist = playlist;
                        this.songs = Arc::new(songs);
                        this.loaded = true;
                    }
                    Err(error) => tracing::warn!(%error, "could not load the playlist"),
                }
                cx.notify();
            })
            .ok();
        }));
    }

    fn play_from(&mut self, index: usize, shuffle: bool) {
        let Some(id) = self.id.clone() else { return };
        if self.songs.is_empty() {
            return;
        }
        let core = &self.services.core;
        core.dispatch(PlayerCommand::SetShuffle { enabled: shuffle });
        core.dispatch(QueueCommand::Replace {
            source: QueueSource::Playlist { id },
            start_index: index,
            play: true,
        });
    }

    fn delete(&mut self, cx: &mut Context<Self>) {
        let Some(playlist) = self.playlist.clone() else {
            return;
        };
        let services = self.services.clone();
        let id = playlist.id.clone();
        self.services.overlay.update(cx, |overlay, cx| {
            overlay.confirm(
                "Delete playlist",
                format!(
                    "Delete {}? The songs stay in your library. This cannot be undone.",
                    playlist.name
                ),
                "Delete",
                move |cx| {
                    services.core.dispatch(PlaylistCommand::Delete { id });
                    services.nav.update(cx, |nav, cx| nav.go(Route::Home, cx));
                },
                cx,
            );
        });
    }

    fn render_rows(
        &mut self,
        range: Range<usize>,
        columns: &[Column],
        playing: Option<&str>,
        cx: &mut Context<Self>,
    ) -> Vec<gpui_kit::AnyElement> {
        let t = cx.tokens();
        range
            .map(|index| {
                let row = self.songs.get(index).cloned();
                let is_playing = row.as_ref().is_some_and(|r| playing == Some(r.id.as_str()));
                let is_selected = self.selected == Some(index);
                let cells: Vec<_> = columns
                    .iter()
                    .map(|column| song_cell(column, row.as_ref(), is_playing, cx))
                    .collect();
                let id = row.as_ref().map(|r| r.id.clone());
                div()
                    .id(("playlist-row", index))
                    .w_full()
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .h(px(ROW_HEIGHT))
                    .px(px(12.0))
                    .border_b_1()
                    .border_color(t.line)
                    .cursor_pointer()
                    .map(|el| {
                        if is_playing {
                            el.bg(t.accent_surface)
                        } else if is_selected {
                            el.bg(t.raised)
                        } else {
                            el.hover(move |s| s.bg(t.raised))
                        }
                    })
                    .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                        this.selected = Some(index);
                        if event.click_count() >= 2 {
                            this.play_from(index, false);
                        }
                        cx.notify();
                    }))
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                            this.selected = Some(index);
                            if let Some(id) = &id {
                                let position = event.position;
                                let target = MenuTarget::song(id.clone());
                                this.services
                                    .overlay
                                    .update(cx, |o, cx| o.open_menu(position, target, cx));
                            }
                            cx.notify();
                        }),
                    )
                    .children(cells)
                    .into_any_element()
            })
            .collect()
    }
}

impl Render for PlaylistView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.tokens();
        let playing = self
            .services
            .model
            .read(cx)
            .now_playing
            .song
            .as_ref()
            .map(|s| s.id.clone());
        let keys: Vec<String> = COLUMN_KEYS.iter().map(|k| (*k).to_owned()).collect();
        let columns = visible_columns(&keys);

        let Some(playlist) = self.playlist.clone() else {
            let note = if self.loaded {
                "This playlist no longer exists."
            } else {
                ""
            };
            return div()
                .size_full()
                .px(px(26.0))
                .pt(px(23.0))
                .child(EmptyNote::new(note))
                .into_any_element();
        };
        let count = self.songs.len();
        let seconds: f64 = self.songs.iter().filter_map(|s| s.duration).sum();
        let readout = if count == 0 {
            "No songs".to_owned()
        } else {
            format!(
                "{} · {}",
                fmt::count(count as i64, "song", "songs"),
                fmt::total_time(seconds)
            )
        };

        let body = if count == 0 {
            EmptyNote::new("This playlist is empty. Right-click a song to add it here.")
                .into_any_element()
        } else {
            let columns = columns.clone();
            uniform_list(
                "playlist-list",
                count,
                cx.processor(move |this, range: Range<usize>, _window, cx| {
                    this.render_rows(range, &columns, playing.as_deref(), cx)
                }),
            )
            .track_scroll(&self.scroll)
            .size_full()
            .into_any_element()
        };

        let this = cx.entity();
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(
                div().flex_none().px(px(26.0)).pt(px(23.0)).child(
                    PageTitle::new(playlist.name.clone())
                        .readout(readout)
                        .trailing(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .child(
                                    ActionButton::new("playlist-play", "Play")
                                        .primary()
                                        .icon("play")
                                        .on_click({
                                            let this = this.clone();
                                            move |_, cx| {
                                                this.update(cx, |this, _| this.play_from(0, false))
                                            }
                                        }),
                                )
                                .child(
                                    ActionButton::new("playlist-shuffle", "Shuffle")
                                        .icon("shuffle")
                                        .on_click({
                                            let this = this.clone();
                                            move |_, cx| {
                                                this.update(cx, |this, _| this.play_from(0, true))
                                            }
                                        }),
                                )
                                .child(
                                    ActionButton::new("playlist-delete", "Delete")
                                        .subtle()
                                        .icon("trash")
                                        .on_click(move |_, cx| {
                                            this.update(cx, |this, cx| this.delete(cx))
                                        }),
                                ),
                        ),
                ),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .mx(px(26.0))
                    .mt(px(4.0))
                    .mb(px(18.0))
                    .border_1()
                    .border_color(t.line)
                    .rounded(px(radius::CONTROL))
                    .overflow_hidden()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(12.0))
                            .h(px(36.0))
                            .px(px(12.0))
                            .flex_none()
                            .bg(t.raised)
                            .children(columns.iter().map(|column| {
                                let cell = div()
                                    .text_size(px(font_size::CAPTION))
                                    .font_weight(weight::SEMIBOLD)
                                    .text_color(t.muted)
                                    .child(column.label);
                                match column.width() {
                                    Some(w) => cell
                                        .w(px(w))
                                        .flex_none()
                                        .when(column.is_right(), |c| c.flex().justify_end()),
                                    None => cell
                                        .flex_1()
                                        .when(column.key == "title", |c| c.min_w(px(200.0))),
                                }
                            })),
                    )
                    .child(
                        div()
                            .id("playlist-body")
                            .flex_1()
                            .min_h_0()
                            .relative()
                            .child(body)
                            .vertical_scrollbar(&self.scroll),
                    ),
            )
            .into_any_element()
    }
}
