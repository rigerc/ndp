//! The search palette: Ctrl or Cmd+K from anywhere.
//!
//! Typing starts a search 80 ms later on a background task (see [`DEBOUNCE`]). Starting
//! another search drops the previous task, so the latest query always wins. Results are
//! grouped by kind; arrow keys move the selection, Enter plays it, Ctrl or Cmd+Enter plays
//! it next and Shift+Enter adds it to the end of the queue.

use std::time::Duration;

use gpui_kit::component::input::{Input, InputEvent, InputState, MoveDown, MoveUp};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    ScrollHandle, StatefulInteractiveElement, Styled, Window, div, px,
};
use ndp_core::{AlbumInfo, QueueCommand, QueueSource};
use ndp_library::{AlbumRow, ArtistRow, PlaylistRow, SearchKind, SongRow};
use ndp_ui::components::{Cover, Dialog, Icon, IconButton, Kbd, Tabs};
use ndp_ui::theme::{ActiveTokens, FONT_MONO, font_size, radius, weight};

use crate::bridge::Services;
use crate::covers::{SIZE_THUMB, cover_path, song_cover_id};
use crate::fmt;
use crate::nav::Route;
use crate::overlay::MenuTarget;

/// Wait this long after the last keystroke before searching.
pub const DEBOUNCE: Duration = Duration::from_millis(80);

const TABS: [&str; 5] = ["All", "Songs", "Albums", "Artists", "Playlists"];
/// Rows per group on the All tab.
const ALL_LIMITS: [usize; 4] = [6, 4, 4, 4];
/// Rows on a single-kind tab.
const TAB_LIMIT: u32 = 30;

/// One result row.
// Rows are short-lived and few, so boxing the large variant buys nothing.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug)]
pub enum Entry {
    /// A song.
    Song(SongRow),
    /// An album.
    Album(AlbumRow),
    /// An artist.
    Artist(ArtistRow),
    /// A playlist.
    Playlist(PlaylistRow),
}

impl Entry {
    /// What playing this entry queues.
    pub fn source(&self) -> QueueSource {
        match self {
            Self::Song(s) => QueueSource::Songs {
                ids: vec![s.id.clone()],
                name: None,
            },
            Self::Album(a) => QueueSource::Album { id: a.id.clone() },
            Self::Artist(a) => QueueSource::Artist { id: a.id.clone() },
            Self::Playlist(p) => super::playlist_source(p),
        }
    }
}

/// How an entry is activated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Activation {
    /// Replace the queue and play (Enter).
    Play,
    /// Insert after the current song (Ctrl or Cmd+Enter).
    PlayNext,
    /// Append to the queue (Shift+Enter).
    AddToQueue,
}

impl Activation {
    /// The activation for the Enter key with these modifiers. Shift wins over Ctrl.
    pub fn from_enter(secondary: bool, shift: bool) -> Self {
        if shift {
            Self::AddToQueue
        } else if secondary {
            Self::PlayNext
        } else {
            Self::Play
        }
    }
}

enum Line {
    Heading(&'static str),
    Row(usize),
}

/// The palette entity. Create one per opening; drop it to close.
pub struct SearchPalette {
    services: Services,
    input: Entity<InputState>,
    tab: usize,
    entries: Vec<Entry>,
    lines: Vec<Line>,
    selected: usize,
    searched: bool,
    scroll: ScrollHandle,
    _task: Option<gpui_kit::Task<()>>,
    _subscription: gpui_kit::Subscription,
}

impl SearchPalette {
    /// Open the palette with an empty query and focus its text field.
    pub fn new(services: Services, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("Search the library"));
        let subscription = cx.subscribe_in(
            &input,
            window,
            |this, _, event: &InputEvent, _window, cx| match event {
                InputEvent::Change => this.schedule(cx),
                InputEvent::PressEnter { secondary, shift } => {
                    this.activate(Activation::from_enter(*secondary, *shift), cx)
                }
                _ => {}
            },
        );
        input.update(cx, |input, cx| input.focus(window, cx));
        cx.observe(&services.covers, |_, _, cx| cx.notify())
            .detach();
        Self {
            services,
            input,
            tab: 0,
            entries: Vec::new(),
            lines: Vec::new(),
            selected: 0,
            searched: false,
            scroll: ScrollHandle::new(),
            _task: None,
            _subscription: subscription,
        }
    }

    fn query(&self, cx: &gpui_kit::App) -> String {
        self.input.read(cx).value().trim().to_owned()
    }

    /// Search for the current text after the debounce, dropping any search in flight.
    fn schedule(&mut self, cx: &mut Context<Self>) {
        let query = self.query(cx);
        if query.is_empty() {
            self._task = None;
            self.entries.clear();
            self.lines.clear();
            self.searched = false;
            self.selected = 0;
            cx.notify();
            return;
        }
        let kind = match self.tab {
            1 => SearchKind::Songs,
            2 => SearchKind::Albums,
            3 => SearchKind::Artists,
            4 => SearchKind::Playlists,
            _ => SearchKind::All,
        };
        let limit = if kind == SearchKind::All {
            6
        } else {
            TAB_LIMIT
        };
        let library = self.services.core.library();
        let filter = ndp_library::LibraryFilter {
            library_ids: self.services.model.read(cx).library.filter.clone(),
        };
        let tab = self.tab;
        self._task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(DEBOUNCE).await;
            let found = cx
                .background_spawn(async move { library.search(&query, &filter, kind, limit) })
                .await;
            this.update(cx, |this, cx| match found {
                Ok(results) => this.apply(tab, results, cx),
                Err(error) => tracing::warn!(%error, "search failed"),
            })
            .ok();
        }));
    }

    fn apply(&mut self, tab: usize, results: ndp_library::SearchResults, cx: &mut Context<Self>) {
        let all = tab == 0;
        let take = |n: usize, index: usize| if all { n.min(ALL_LIMITS[index]) } else { n };
        self.entries.clear();
        self.lines.clear();
        let group = |label: &'static str, entries: Vec<Entry>, this: &mut Self| {
            if entries.is_empty() {
                return;
            }
            this.lines.push(Line::Heading(label));
            for entry in entries {
                this.lines.push(Line::Row(this.entries.len()));
                this.entries.push(entry);
            }
        };
        let songs = results.songs.into_iter().map(Entry::Song);
        let songs: Vec<_> = songs.take(take(usize::MAX, 0)).collect();
        group("Songs", songs, self);
        let albums: Vec<_> = results
            .albums
            .into_iter()
            .map(Entry::Album)
            .take(take(usize::MAX, 1))
            .collect();
        group("Albums", albums, self);
        let artists: Vec<_> = results
            .artists
            .into_iter()
            .map(Entry::Artist)
            .take(take(usize::MAX, 2))
            .collect();
        group("Artists", artists, self);
        let playlists: Vec<_> = results
            .playlists
            .into_iter()
            .map(Entry::Playlist)
            .take(take(usize::MAX, 3))
            .collect();
        group("Playlists", playlists, self);
        self.selected = 0;
        self.searched = true;
        cx.notify();
    }

    fn move_selection(&mut self, delta: isize, cx: &mut Context<Self>) {
        if self.entries.is_empty() {
            return;
        }
        let last = self.entries.len() as isize - 1;
        self.selected = (self.selected as isize + delta).clamp(0, last) as usize;
        if let Some(line) = self
            .lines
            .iter()
            .position(|l| matches!(l, Line::Row(i) if *i == self.selected))
        {
            // Keep the group heading in view above the first row of a group.
            let target = if matches!(self.lines.get(line.wrapping_sub(1)), Some(Line::Heading(_))) {
                line - 1
            } else {
                line
            };
            self.scroll.scroll_to_item(target);
        }
        cx.notify();
    }

    /// Run `how` on the selected entry and close the palette.
    pub fn activate(&mut self, how: Activation, cx: &mut Context<Self>) {
        let Some(entry) = self.entries.get(self.selected).cloned() else {
            return;
        };
        self.activate_entry(&entry, how, cx);
    }

    fn activate_entry(&mut self, entry: &Entry, how: Activation, cx: &mut Context<Self>) {
        let source = entry.source();
        let core = &self.services.core;
        match how {
            Activation::Play => {
                core.dispatch(QueueCommand::Replace {
                    source,
                    start_index: 0,
                    play: true,
                });
                self.services
                    .nav
                    .update(cx, |nav, cx| nav.go(Route::NowPlaying, cx));
            }
            Activation::PlayNext => core.dispatch(QueueCommand::AddNext { source }),
            Activation::AddToQueue => core.dispatch(QueueCommand::AddLast { source }),
        }
        self.services
            .nav
            .update(cx, |nav, cx| nav.set_search(false, cx));
    }

    fn row(&self, line: usize, index: usize, entry: &Entry, cx: &mut Context<Self>) -> AnyElement {
        let t = cx.tokens();
        let selected = index == self.selected;
        let (title, detail, tail, cover_id, seed): (
            String,
            String,
            String,
            Option<String>,
            String,
        ) = match entry {
            Entry::Song(s) => (
                s.title.clone(),
                s.album
                    .clone()
                    .or_else(|| s.artist.clone())
                    .unwrap_or_default(),
                s.duration
                    .map(|d| fmt::clock_ms((d.max(0.0) * 1000.0) as u64))
                    .unwrap_or_default(),
                song_cover_id(s),
                s.album_id.clone().unwrap_or_else(|| s.id.clone()),
            ),
            Entry::Album(a) => (
                a.name.clone(),
                a.artist.clone().unwrap_or_default(),
                "↗".to_owned(),
                AlbumInfo::from(a).cover_id,
                a.id.clone(),
            ),
            Entry::Artist(a) => (
                a.name.clone(),
                "Artist".to_owned(),
                "↗".to_owned(),
                a.cover_art.clone(),
                a.id.clone(),
            ),
            Entry::Playlist(p) => (
                p.name.clone(),
                fmt::count(p.song_count, "song", "songs"),
                "↗".to_owned(),
                None,
                p.id.clone(),
            ),
        };
        let lead: AnyElement = if matches!(entry, Entry::Playlist(_)) {
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(31.0))
                .rounded(px(radius::XS))
                .bg(t.accent_surface)
                .text_color(t.accent)
                .child(Icon::new("rules").size(px(18.0)))
                .into_any_element()
        } else {
            let mut cover = Cover::new(seed).size(31.0).radius(radius::XS);
            if let Some(path) = cover_path(cx, cover_id.as_deref(), SIZE_THUMB) {
                cover = cover.path(path);
            }
            cover.into_any_element()
        };
        let entry = entry.clone();
        div()
            .id(("search-row", line))
            .flex()
            .items_center()
            .gap(px(10.0))
            .w_full()
            .min_h(px(45.0))
            .px(px(8.0))
            .py(px(4.0))
            .rounded(px(5.0))
            .border_1()
            .cursor_pointer()
            .map(|el| {
                if selected {
                    el.bg(t.raised).border_color(t.line)
                } else {
                    el.border_color(gpui_kit::transparent_black())
                        .hover(move |s| s.bg(t.raised))
                }
            })
            .on_click({
                let entry = entry.clone();
                cx.listener(move |this, event: &gpui_kit::ClickEvent, _, cx| {
                    let mods = event.modifiers();
                    let how = Activation::from_enter(mods.secondary(cx), mods.shift);
                    this.activate_entry(&entry, how, cx);
                })
            })
            .on_mouse_down(
                gpui_kit::MouseButton::Right,
                cx.listener(move |this, event: &gpui_kit::MouseDownEvent, _, cx| {
                    let target = match &entry {
                        Entry::Song(s) => Some(MenuTarget::song(s.id.clone())),
                        Entry::Album(a) => Some(MenuTarget::Album { id: a.id.clone() }),
                        _ => None,
                    };
                    if let Some(target) = target {
                        let position = event.position;
                        this.services
                            .overlay
                            .update(cx, |o, cx| o.open_menu(position, target, cx));
                    }
                }),
            )
            .child(lead)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .text_size(px(font_size::BODY))
                            .font_weight(weight::SEMIBOLD)
                            .text_color(t.ink)
                            .child(title),
                    )
                    .child(
                        div()
                            .truncate()
                            .mt(px(2.0))
                            .text_size(px(font_size::SMALL))
                            .text_color(t.muted)
                            .child(detail),
                    ),
            )
            .child(
                div()
                    .flex_none()
                    .text_size(px(font_size::SMALL))
                    .font_family(FONT_MONO)
                    .text_color(t.muted)
                    .child(tail),
            )
            .into_any_element()
    }
}

impl Render for SearchPalette {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.tokens();
        let nav = self.services.nav.clone();
        let modifier = if cfg!(target_os = "macos") {
            "⌘"
        } else {
            "Ctrl"
        };

        let mut body: Vec<AnyElement> = Vec::new();
        let lines = std::mem::take(&mut self.lines);
        for (line_index, line) in lines.iter().enumerate() {
            match line {
                Line::Heading(label) => body.push(
                    div()
                        .mt(px(10.0))
                        .mb(px(4.0))
                        .text_size(px(font_size::CAPTION))
                        .text_color(t.muted)
                        .child(*label)
                        .into_any_element(),
                ),
                Line::Row(index) => {
                    let entry = self.entries[*index].clone();
                    body.push(self.row(line_index, *index, &entry, cx));
                }
            }
        }
        self.lines = lines;
        let query_empty = self.query(cx).is_empty();
        let message = if query_empty {
            Some("Type to search songs, albums, artists and playlists.")
        } else if self.searched && self.entries.is_empty() {
            Some("No results match your search.")
        } else {
            None
        };

        Dialog::new()
            .id("search-dialog")
            .width(660.0)
            .padding(0.0)
            .gap(0.0)
            .take_focus(false)
            .on_close({
                let nav = nav.clone();
                move |_, cx| nav.update(cx, |nav, cx| nav.set_search(false, cx))
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .h(px(560.0))
                    .max_h_full()
                    .capture_action(cx.listener(|this, _: &MoveDown, _, cx| {
                        this.move_selection(1, cx);
                        cx.stop_propagation();
                    }))
                    .capture_action(cx.listener(|this, _: &MoveUp, _, cx| {
                        this.move_selection(-1, cx);
                        cx.stop_propagation();
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(12.0))
                            .mx(px(15.0))
                            .mt(px(13.0))
                            .mb(px(5.0))
                            .text_color(t.accent)
                            .child(Icon::new("search").size(px(24.0)))
                            .child(
                                div().flex_1().text_size(px(19.0)).text_color(t.ink).child(
                                    Input::new(&self.input)
                                        .appearance(false)
                                        .bordered(false)
                                        .focus_bordered(false),
                                ),
                            )
                            .child(
                                IconButton::new("search-close", "close", "Close search").on_click(
                                    move |_, cx| {
                                        nav.update(cx, |nav, cx| nav.set_search(false, cx))
                                    },
                                ),
                            ),
                    )
                    .child(div().mx(px(15.0)).mb(px(7.0)).child(
                        Tabs::new("search-tabs", TABS, self.tab).on_select(cx.processor(
                            |this, tab: usize, _, cx| {
                                this.tab = tab;
                                this.schedule(cx);
                            },
                        )),
                    ))
                    .child(
                        div()
                            .id("search-results")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .track_scroll(&self.scroll)
                            .px(px(15.0))
                            .pb(px(10.0))
                            .children(body)
                            .children(message.map(|m| {
                                div()
                                    .py(px(18.0))
                                    .text_size(px(font_size::BODY))
                                    .text_color(t.muted)
                                    .child(m)
                            })),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_x(px(15.0))
                            .gap_y(px(8.0))
                            .min_h(px(42.0))
                            .px(px(15.0))
                            .py(px(6.0))
                            .border_t_1()
                            .border_color(t.line)
                            .text_size(px(font_size::SMALL))
                            .text_color(t.muted)
                            .child(hint(vec!["↑", "↓"], "Move"))
                            .child(hint(vec!["Enter"], "Play"))
                            .child(hint(vec![modifier, "↵"], "Play next"))
                            .child(hint(vec!["Shift", "↵"], "Add to queue")),
                    ),
            )
    }
}

fn hint(keys: Vec<&'static str>, label: &'static str) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .children(keys.into_iter().map(Kbd::new))
        .child(label)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enter_modifiers_pick_the_action() {
        assert_eq!(Activation::from_enter(false, false), Activation::Play);
        assert_eq!(Activation::from_enter(true, false), Activation::PlayNext);
        assert_eq!(Activation::from_enter(false, true), Activation::AddToQueue);
    }

    #[test]
    fn entries_queue_the_right_source() {
        let song = SongRow {
            id: "s1".into(),
            ..SongRow::default()
        };
        assert_eq!(
            Entry::Song(song).source(),
            QueueSource::Songs {
                ids: vec!["s1".into()],
                name: None
            }
        );
        let album = AlbumRow {
            id: "a1".into(),
            ..AlbumRow::default()
        };
        assert_eq!(
            Entry::Album(album).source(),
            QueueSource::Album { id: "a1".into() }
        );
    }
}
