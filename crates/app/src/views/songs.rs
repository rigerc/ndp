//! Songs: a virtual table over the whole library.
//!
//! Rows load in pages of [`PAGE`] from `Library::songs(.., offset, limit)` on a
//! background task as the list scrolls, so 100,000 songs cost only the rows near the
//! viewport. Changing the sort or a filter drops the pages and counts again.
//!
//! **Playing from a row.** `QueueSource::Songs` needs explicit ids, and the table only
//! holds pages. Double-click or Enter therefore fetches the clicked song plus the
//! [`PLAY_WINDOW`] - 1 songs after it in the current sort and filter, and queues those.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::prelude::*;
use gpui_kit::{
    ClickEvent, Context, ElementId, FocusHandle, InteractiveElement, IntoElement, MouseButton,
    MouseDownEvent, ParentElement, Render, ScrollStrategy, StatefulInteractiveElement, Styled,
    UniformListScrollHandle, Window, deferred, div, px, uniform_list,
};
use ndp_core::{QueueSource, SettingsCommand};
use ndp_library::{ItemFilter, Library, LibraryFilter, SongRow, SongSort, SongSortKey};
use ndp_ui::components::{ActionButton, Cover, EmptyNote, FilterBar, FilterField, Icon, PageTitle};
use ndp_ui::theme::{ActiveTokens, FONT_MONO, font_size, menu_shadow, radius, weight};

use super::DataKey;
use crate::actions::{
    ActivateSelected, SONGS_CONTEXT, SelectNext, SelectPageDown, SelectPageUp, SelectPrev,
};
use crate::bridge::Services;
use crate::covers::{SIZE_THUMB, cover_path, song_cover_id};
use crate::fmt;
use crate::overlay::MenuTarget;

/// Rows per page.
pub const PAGE: usize = 200;
/// The clicked song and this many songs in total are queued when a row is played.
pub const PLAY_WINDOW: usize = 500;
const ROW_HEIGHT: f32 = 40.0;
const KEEP_PAGES: usize = 24;

/// One column of the table.
#[derive(Clone, Copy, Debug)]
pub struct Column {
    /// Persisted key.
    pub key: &'static str,
    /// Header text.
    pub label: &'static str,
    sort: SongSortKey,
    /// Fixed width in pixels, or `None` to share the remaining space.
    width: Option<f32>,
    right: bool,
}

impl Column {
    /// Fixed width in pixels, or `None` when the column shares the remaining space.
    pub fn width(&self) -> Option<f32> {
        self.width
    }

    /// Whether the column's text is right-aligned.
    pub fn is_right(&self) -> bool {
        self.right
    }
}

/// Every column, in display order. The first (title) is always shown.
pub const COLUMNS: [Column; 10] = [
    Column {
        key: "title",
        label: "Title",
        sort: SongSortKey::Title,
        width: None,
        right: false,
    },
    Column {
        key: "artist",
        label: "Artist",
        sort: SongSortKey::Artist,
        width: None,
        right: false,
    },
    Column {
        key: "album",
        label: "Album",
        sort: SongSortKey::Album,
        width: None,
        right: false,
    },
    Column {
        key: "year",
        label: "Year",
        sort: SongSortKey::Year,
        width: Some(56.0),
        right: false,
    },
    Column {
        key: "genre",
        label: "Genre",
        sort: SongSortKey::Genre,
        width: Some(110.0),
        right: false,
    },
    Column {
        key: "format",
        label: "Format",
        sort: SongSortKey::Suffix,
        width: Some(104.0),
        right: false,
    },
    Column {
        key: "duration",
        label: "Time",
        sort: SongSortKey::Duration,
        width: Some(60.0),
        right: true,
    },
    Column {
        key: "plays",
        label: "Plays",
        sort: SongSortKey::PlayCount,
        width: Some(56.0),
        right: true,
    },
    Column {
        key: "rating",
        label: "Rating",
        sort: SongSortKey::Rating,
        width: Some(84.0),
        right: false,
    },
    Column {
        key: "sample_rate",
        label: "Sample rate",
        sort: SongSortKey::SampleRate,
        width: Some(96.0),
        right: true,
    },
];

/// The columns to show for the persisted `keys`, in canonical order. Title always leads.
pub fn visible_columns(keys: &[String]) -> Vec<Column> {
    COLUMNS
        .iter()
        .copied()
        .filter(|c| c.key == "title" || keys.iter().any(|k| k == c.key))
        .collect()
}

/// The persisted key list after toggling `key`, in canonical order. Title stays.
pub fn toggled_columns(keys: &[String], key: &str) -> Vec<String> {
    COLUMNS
        .iter()
        .filter(|c| {
            let on = c.key == "title" || keys.iter().any(|k| k == c.key);
            if c.key == key && key != "title" {
                !on
            } else {
                on
            }
        })
        .map(|c| c.key.to_owned())
        .collect()
}

enum Page {
    Loading,
    Ready(Vec<SongRow>),
}

/// The Songs page.
pub struct SongsView {
    services: Services,
    scroll: UniformListScrollHandle,
    focus: FocusHandle,
    count: usize,
    pages: HashMap<usize, Page>,
    generation: u64,
    sort: SongSortKey,
    descending: bool,
    genres: Vec<String>,
    genre: usize,
    hi_res: bool,
    columns_open: bool,
    selected: Option<usize>,
    visible: Range<usize>,
    key: Option<DataKey>,
    _count: Option<gpui_kit::Task<()>>,
}

impl SongsView {
    /// Create the page and count the songs.
    pub fn new(services: Services, cx: &mut Context<Self>) -> Self {
        cx.observe(&services.model, |this, _, cx| this.maybe_reload(cx))
            .detach();
        cx.observe(&services.covers, |_, _, cx| cx.notify())
            .detach();
        let mut view = Self {
            services,
            scroll: UniformListScrollHandle::new(),
            focus: cx.focus_handle(),
            count: 0,
            pages: HashMap::new(),
            generation: 0,
            sort: SongSortKey::Title,
            descending: false,
            genres: Vec::new(),
            genre: 0,
            hi_res: false,
            columns_open: false,
            selected: None,
            visible: 0..0,
            key: None,
            _count: None,
        };
        view.maybe_reload(cx);
        view
    }

    fn maybe_reload(&mut self, cx: &mut Context<Self>) {
        let key = DataKey::of(self.services.model.read(cx));
        if self.key.as_ref() != Some(&key) {
            self.key = Some(key);
            self.reload(cx);
        }
    }

    fn item_filter(&self) -> ItemFilter {
        ItemFilter {
            genre: self
                .genre
                .checked_sub(1)
                .and_then(|i| self.genres.get(i))
                .cloned(),
            hi_res: self.hi_res,
            ..ItemFilter::default()
        }
    }

    fn library_filter(&self) -> LibraryFilter {
        self.key
            .as_ref()
            .map(DataKey::library_filter)
            .unwrap_or_default()
    }

    fn song_sort(&self) -> SongSort {
        SongSort {
            key: self.sort,
            descending: self.descending,
        }
    }

    /// Drop the loaded pages and count the rows again.
    fn reload(&mut self, cx: &mut Context<Self>) {
        self.generation += 1;
        self.pages.clear();
        let generation = self.generation;
        let library: Arc<Library> = self.services.core.library();
        let filter = self.library_filter();
        let item = self.item_filter();
        self._count = Some(cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_spawn(async move {
                    let count = library.count_songs(&filter, &item)?;
                    let genres = library.genres(&filter)?;
                    Ok::<_, ndp_library::Error>((count, genres))
                })
                .await;
            this.update(cx, |this, cx| {
                if this.generation != generation {
                    return;
                }
                match loaded {
                    Ok((count, genres)) => {
                        this.count = count.max(0) as usize;
                        this.genres = genres.into_iter().map(|f| f.value).collect();
                        this.genre = this.genre.min(this.genres.len());
                        this.selected = this.selected.filter(|&i| i < this.count);
                    }
                    Err(error) => tracing::warn!(%error, "could not count songs"),
                }
                cx.notify();
            })
            .ok();
        }));
    }

    /// Start loading the pages that cover `range`.
    fn ensure_pages(&mut self, range: &Range<usize>, cx: &mut Context<Self>) {
        if range.is_empty() {
            return;
        }
        for page in range.start / PAGE..=(range.end - 1) / PAGE {
            if self.pages.contains_key(&page) {
                continue;
            }
            self.pages.insert(page, Page::Loading);
            let generation = self.generation;
            let library = self.services.core.library();
            let filter = self.library_filter();
            let item = self.item_filter();
            let sort = self.song_sort();
            cx.spawn(async move |this, cx| {
                let rows = cx
                    .background_spawn(async move {
                        library.songs(&filter, &item, sort, (page * PAGE) as u32, PAGE as u32)
                    })
                    .await;
                this.update(cx, |this, cx| {
                    if this.generation != generation {
                        return;
                    }
                    match rows {
                        Ok(rows) => {
                            this.pages.insert(page, Page::Ready(rows));
                            this.evict(page);
                        }
                        Err(error) => {
                            tracing::warn!(%error, page, "could not load songs");
                            this.pages.remove(&page);
                        }
                    }
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
    }

    /// Keep only the pages nearest to `centre`.
    fn evict(&mut self, centre: usize) {
        while self.pages.len() > KEEP_PAGES {
            let Some(far) = self
                .pages
                .keys()
                .copied()
                .max_by_key(|p| p.abs_diff(centre))
            else {
                return;
            };
            self.pages.remove(&far);
        }
    }

    fn row(&self, index: usize) -> Option<&SongRow> {
        match self.pages.get(&(index / PAGE))? {
            Page::Ready(rows) => rows.get(index % PAGE),
            Page::Loading => None,
        }
    }

    fn sort_by(&mut self, column: &Column, cx: &mut Context<Self>) {
        if self.sort == column.sort {
            self.descending = !self.descending;
        } else {
            self.sort = column.sort;
            self.descending = false;
        }
        self.reload(cx);
    }

    fn select(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.count == 0 {
            return;
        }
        let index = index.min(self.count - 1);
        self.selected = Some(index);
        self.scroll.scroll_to_item(index, ScrollStrategy::Nearest);
        cx.notify();
    }

    fn move_selection(&mut self, delta: isize, cx: &mut Context<Self>) {
        let next = match self.selected {
            Some(current) => current.saturating_add_signed(delta),
            None => 0,
        };
        self.select(next, cx);
    }

    /// Queue the song at `index` and the ones after it, and start playing.
    fn play_from(&mut self, index: usize, cx: &mut Context<Self>) {
        let services = self.services.clone();
        let library = services.core.library();
        let filter = self.library_filter();
        let item = self.item_filter();
        let sort = self.song_sort();
        cx.spawn(async move |_, cx| {
            let rows = cx
                .background_spawn(async move {
                    library.songs(&filter, &item, sort, index as u32, PLAY_WINDOW as u32)
                })
                .await;
            let Ok(rows) = rows else { return };
            if rows.is_empty() {
                return;
            }
            let ids = rows.into_iter().map(|r| r.id).collect();
            cx.update(|_| {
                super::start_source(
                    &services,
                    QueueSource::Songs {
                        ids,
                        name: Some("Songs".to_owned()),
                    },
                    0,
                );
            })
        })
        .detach();
    }

    fn set_columns(&self, keys: Vec<String>) {
        self.services
            .core
            .dispatch(SettingsCommand::SetSongColumns { columns: keys });
    }

    fn render_rows(
        &mut self,
        range: Range<usize>,
        columns: &[Column],
        playing: Option<&str>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<gpui_kit::AnyElement> {
        self.visible = range.clone();
        self.ensure_pages(&range, cx);
        let t = cx.tokens();
        range
            .map(|index| {
                let row = self.row(index).cloned();
                let is_playing = row.as_ref().is_some_and(|r| playing == Some(r.id.as_str()));
                let is_selected = self.selected == Some(index);
                let cells: Vec<_> = columns
                    .iter()
                    .map(|column| song_cell(column, row.as_ref(), is_playing, cx))
                    .collect();
                div()
                    .id(("song-row", index))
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
                    .border_l_2()
                    .when(is_selected, |el| el.border_color(t.accent))
                    .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                        window.focus(&this.focus, cx);
                        this.selected = Some(index);
                        if event.click_count() >= 2 {
                            this.play_from(index, cx);
                        }
                        cx.notify();
                    }))
                    .on_mouse_down(MouseButton::Right, {
                        let id = row.as_ref().map(|r| r.id.clone());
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
                        })
                    })
                    .children(cells)
                    .into_any_element()
            })
            .collect()
    }
}

/// One cell of a song row. `row` is `None` while its page loads (a placeholder bar is
/// drawn). Used by the Songs table and by the playlist pages, so both look the same.
pub fn song_cell(
    column: &Column,
    row: Option<&SongRow>,
    playing: bool,
    cx: &mut gpui_kit::App,
) -> gpui_kit::Div {
    let t = cx.tokens();
    let cell = div().flex().items_center().min_w_0().overflow_hidden();
    let cell = match column.width {
        Some(w) => cell.w(px(w)).flex_none(),
        None => cell
            .flex_1()
            .when(column.key == "title", |c| c.min_w(px(200.0))),
    };
    let cell = if column.right {
        cell.justify_end()
    } else {
        cell
    };
    let Some(row) = row else {
        // Placeholder bar while the page loads.
        return cell.child(div().h(px(10.0)).w(px(48.0)).rounded(px(4.0)).bg(t.raised));
    };
    match column.key {
        "title" => {
            let cover = cover_path(cx, song_cover_id(row).as_deref(), SIZE_THUMB);
            let mut thumb = Cover::new(row.album_id.clone().unwrap_or_else(|| row.id.clone()))
                .size(28.0)
                .radius(radius::XS);
            if let Some(path) = cover {
                thumb = thumb.path(path);
            }
            cell.gap(px(10.0)).child(thumb).child(
                div()
                    .truncate()
                    .text_size(px(font_size::BODY))
                    .font_weight(if playing {
                        weight::SEMIBOLD
                    } else {
                        weight::REGULAR
                    })
                    .text_color(if playing { t.accent } else { t.ink })
                    .child(row.title.clone()),
            )
        }
        key => {
            let text = match key {
                "artist" => row.artist.clone().unwrap_or_default(),
                "album" => row.album.clone().unwrap_or_default(),
                "year" => row
                    .year
                    .filter(|y| *y > 0)
                    .map(|y| y.to_string())
                    .unwrap_or_default(),
                "genre" => row.genre.clone().unwrap_or_default(),
                "format" => fmt::format_cell(row),
                "duration" => row
                    .duration
                    .map(|s| fmt::clock_ms((s.max(0.0) * 1000.0) as u64))
                    .unwrap_or_default(),
                "plays" => row.play_count.to_string(),
                "rating" => {
                    if row.rating > 0 {
                        "★".repeat(row.rating.clamp(0, 5) as usize)
                    } else {
                        "–".to_owned()
                    }
                }
                "sample_rate" => row
                    .sample_rate
                    .filter(|r| *r > 0)
                    .map(|r| fmt::khz(r as u32))
                    .unwrap_or_default(),
                _ => String::new(),
            };
            let mono = matches!(
                key,
                "duration" | "plays" | "year" | "format" | "sample_rate"
            );
            cell.child(
                div()
                    .truncate()
                    .text_size(px(if mono {
                        font_size::SMALL
                    } else {
                        font_size::CAPTION
                    }))
                    .when(mono, |d| d.font_family(FONT_MONO))
                    .text_color(if key == "rating" { t.accent } else { t.muted })
                    .child(text),
            )
        }
    }
}

impl Render for SongsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.tokens();
        let (keys, playing) = {
            let model = self.services.model.read(cx);
            (
                model.settings.song_columns.clone(),
                model.now_playing.song.as_ref().map(|s| s.id.clone()),
            )
        };
        let columns = visible_columns(&keys);

        let genre_labels =
            std::iter::once("All genres".to_owned()).chain(self.genres.iter().cloned());
        let filters = FilterBar::new(
            "song-filters",
            vec![FilterField::new("Genre", genre_labels, self.genre)],
        )
        .checkbox("24-bit only", self.hi_res)
        .on_change(cx.processor(|this, (_, option): (usize, usize), _, cx| {
            this.genre = option;
            this.reload(cx);
        }))
        .on_toggle(cx.processor(|this, on: bool, _, cx| {
            this.hi_res = on;
            this.reload(cx);
        }))
        .on_reset({
            let this = cx.entity();
            move |_, cx| {
                this.update(cx, |this, cx| {
                    this.genre = 0;
                    this.hi_res = false;
                    this.reload(cx);
                })
            }
        });

        let menu = self.columns_open.then(|| {
            let this = cx.entity();
            deferred(
                div()
                    .id("columns-menu")
                    .absolute()
                    .top(px(40.0))
                    .right_0()
                    .w(px(190.0))
                    .p(px(8.0))
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .bg(t.raised)
                    .border_1()
                    .border_color(t.line)
                    .rounded(px(radius::CONTROL))
                    .shadow(menu_shadow())
                    .occlude()
                    .on_mouse_down_out({
                        let this = this.clone();
                        move |_, _, cx| {
                            this.update(cx, |this, cx| {
                                this.columns_open = false;
                                cx.notify();
                            })
                        }
                    })
                    .children(COLUMNS.iter().map(|column| {
                        let on = column.key == "title" || keys.iter().any(|k| k == column.key);
                        let this = this.clone();
                        let keys = keys.clone();
                        let key = column.key;
                        let row = div().min_h(px(28.0)).flex().items_center();
                        if key == "title" {
                            // The title column cannot be hidden.
                            return row
                                .gap(px(8.0))
                                .pl(px(2.0))
                                .text_size(px(font_size::BODY))
                                .text_color(t.muted)
                                .child(Icon::new("check").size(px(16.0)))
                                .child(column.label);
                        }
                        row.child(
                            Checkbox::new(ElementId::NamedChild(
                                Arc::new("columns".into()),
                                key.into(),
                            ))
                            .label(column.label)
                            .checked(on)
                            .on_click(move |_, _, cx| {
                                this.update(cx, |this, _| {
                                    this.set_columns(toggled_columns(&keys, key));
                                });
                            }),
                        )
                    })),
            )
            .with_priority(5)
        });

        let header = div()
            .flex()
            .items_center()
            .gap(px(12.0))
            .h(px(36.0))
            .px(px(12.0))
            .flex_none()
            .bg(t.raised)
            .rounded_t(px(radius::CONTROL))
            .children(columns.iter().enumerate().map(|(index, column)| {
                let active = self.sort == column.sort;
                let column = *column;
                let cell = div()
                    .id(("song-head", index))
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .min_w_0()
                    .cursor_pointer()
                    .text_size(px(font_size::CAPTION))
                    .font_weight(weight::SEMIBOLD)
                    .text_color(if active { t.ink } else { t.muted })
                    .hover(move |s| s.text_color(t.ink))
                    .on_click(cx.listener(move |this, _, _, cx| this.sort_by(&column, cx)))
                    .child(div().truncate().child(column.label))
                    .when(active, |el| {
                        el.child(
                            div()
                                .text_size(px(font_size::CAPTION))
                                .text_color(t.accent)
                                .child(if self.descending { "↓" } else { "↑" }),
                        )
                    });
                match column.width {
                    Some(w) => cell
                        .w(px(w))
                        .flex_none()
                        .when(column.right, |c| c.justify_end()),
                    None => cell
                        .flex_1()
                        .when(column.key == "title", |c| c.min_w(px(200.0))),
                }
            }));

        let count = self.count;
        let body = if count == 0 && self._count.is_some() {
            EmptyNote::new("No songs match these filters.").into_any_element()
        } else {
            let columns = columns.clone();
            uniform_list(
                "songs-list",
                count,
                cx.processor(move |this, range: Range<usize>, window, cx| {
                    this.render_rows(range, &columns, playing.as_deref(), window, cx)
                }),
            )
            .track_scroll(&self.scroll)
            .size_full()
            .into_any_element()
        };

        div()
            .size_full()
            .flex()
            .flex_col()
            .key_context(SONGS_CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &SelectNext, _, cx| this.move_selection(1, cx)))
            .on_action(cx.listener(|this, _: &SelectPrev, _, cx| this.move_selection(-1, cx)))
            .on_action(cx.listener(|this, _: &SelectPageDown, _, cx| {
                let page = this.visible.len().max(1) as isize;
                this.move_selection(page, cx)
            }))
            .on_action(cx.listener(|this, _: &SelectPageUp, _, cx| {
                let page = this.visible.len().max(1) as isize;
                this.move_selection(-page, cx)
            }))
            .on_action(cx.listener(|this, _: &ActivateSelected, _, cx| {
                if let Some(index) = this.selected {
                    this.play_from(index, cx);
                }
            }))
            .child(
                div()
                    .flex_none()
                    .px(px(26.0))
                    .pt(px(23.0))
                    .child(PageTitle::new("Songs").readout(fmt::count(
                        count as i64,
                        "song",
                        "songs",
                    )))
                    .child(
                        div()
                            .flex()
                            .items_end()
                            .justify_between()
                            .gap(px(14.0))
                            .mb(px(19.0))
                            .child(filters)
                            .child(
                                div()
                                    .relative()
                                    .child(
                                        ActionButton::new("columns-button", "Columns")
                                            .icon("columns")
                                            .on_click({
                                                let this = cx.entity();
                                                move |_, cx| {
                                                    this.update(cx, |this, cx| {
                                                        this.columns_open = !this.columns_open;
                                                        cx.notify();
                                                    })
                                                }
                                            }),
                                    )
                                    .children(menu),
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
                    .mb(px(18.0))
                    .border_1()
                    .border_color(t.line)
                    .rounded(px(radius::CONTROL))
                    .overflow_hidden()
                    .child(header)
                    .child(
                        div()
                            .id("songs-body")
                            .flex_1()
                            .min_h_0()
                            .relative()
                            .child(body)
                            .vertical_scrollbar(&self.scroll),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn title_is_always_visible() {
        let cols = visible_columns(&keys(&["artist"]));
        assert_eq!(cols[0].key, "title");
        assert_eq!(cols.len(), 2);
    }

    #[test]
    fn toggling_keeps_canonical_order_and_title() {
        let base = keys(&["title", "artist", "album", "duration"]);
        assert_eq!(
            toggled_columns(&base, "year"),
            keys(&["title", "artist", "album", "year", "duration"])
        );
        assert_eq!(
            toggled_columns(&base, "album"),
            keys(&["title", "artist", "duration"])
        );
        assert_eq!(toggled_columns(&base, "title"), base);
    }
}
