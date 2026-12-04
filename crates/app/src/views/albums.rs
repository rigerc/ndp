//! Albums: a virtualised grid with genre, decade and format filters.

use std::sync::Arc;

use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::prelude::*;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, Render, Styled,
    UniformListScrollHandle, Window, div, px, uniform_list,
};
use ndp_core::AlbumInfo;
use ndp_library::{AlbumRow, AlbumSort, AlbumSortKey, Facet, ItemFilter, Library};
use ndp_ui::components::{AlbumCard, EmptyNote, FilterBar, FilterField, PageTitle, SelectField};
use ndp_ui::theme::spacing;

use super::{DataKey, grid_columns, play_album};
use crate::bridge::Services;
use crate::covers::{SIZE_CARD, cover_path};
use crate::fmt;
use crate::overlay::MenuTarget;

const GAP: f32 = 14.0;
const MIN_CARD: f32 = 150.0;
/// Pixels under the cover: gap, title, secondary line and padding.
const CARD_TEXT: f32 = 8.0 + 35.0 + 4.0;
const SORTS: [&str; 3] = ["Recently added", "Album title", "Release year"];

/// Facet values and the albums for one query.
struct AlbumsData {
    albums: Vec<AlbumRow>,
    genres: Vec<Facet>,
    decades: Vec<Facet>,
    formats: Vec<Facet>,
}

/// The Albums page.
pub struct AlbumsView {
    services: Services,
    scroll: UniformListScrollHandle,
    albums: Arc<Vec<AlbumRow>>,
    genres: Vec<String>,
    decades: Vec<i64>,
    formats: Vec<String>,
    genre: usize,
    decade: usize,
    format: usize,
    hi_res: bool,
    sort: usize,
    loaded: bool,
    key: Option<DataKey>,
    _load: Option<gpui_kit::Task<()>>,
}

impl AlbumsView {
    /// Create the page and load the first query.
    pub fn new(services: Services, cx: &mut Context<Self>) -> Self {
        cx.observe(&services.model, |this, _, cx| this.maybe_reload(cx))
            .detach();
        cx.observe(&services.covers, |_, _, cx| cx.notify())
            .detach();
        let mut view = Self {
            services,
            scroll: UniformListScrollHandle::new(),
            albums: Arc::default(),
            genres: Vec::new(),
            decades: Vec::new(),
            formats: Vec::new(),
            genre: 0,
            decade: 0,
            format: 0,
            hi_res: false,
            sort: 0,
            loaded: false,
            key: None,
            _load: None,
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
            decade: self
                .decade
                .checked_sub(1)
                .and_then(|i| self.decades.get(i))
                .copied(),
            suffix: self
                .format
                .checked_sub(1)
                .and_then(|i| self.formats.get(i))
                .cloned(),
            hi_res: self.hi_res,
        }
    }

    fn album_sort(&self) -> AlbumSort {
        match self.sort {
            1 => AlbumSort {
                key: AlbumSortKey::Title,
                descending: false,
            },
            2 => AlbumSort {
                key: AlbumSortKey::Year,
                descending: true,
            },
            _ => AlbumSort::recently_added(),
        }
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
        let Some(key) = self.key.clone() else { return };
        let library: Arc<Library> = self.services.core.library();
        let item = self.item_filter();
        let sort = self.album_sort();
        self._load = Some(cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_spawn(async move {
                    let filter = key.library_filter();
                    let albums = library.albums(&filter, &item, sort, 0, 200_000)?;
                    Ok::<_, ndp_library::Error>(AlbumsData {
                        albums,
                        genres: library.genres(&filter)?,
                        decades: library.decades(&filter)?,
                        formats: library.formats(&filter)?,
                    })
                })
                .await;
            this.update(cx, |this, cx| {
                match loaded {
                    Ok(data) => {
                        this.albums = Arc::new(data.albums);
                        this.genres = data.genres.into_iter().map(|f| f.value).collect();
                        this.decades = data
                            .decades
                            .iter()
                            .filter_map(|f| f.value.parse().ok())
                            .collect();
                        this.formats = data.formats.into_iter().map(|f| f.value).collect();
                        // A facet that vanished (after a library change) resets to "All".
                        this.genre = this.genre.min(this.genres.len());
                        this.decade = this.decade.min(this.decades.len());
                        this.format = this.format.min(this.formats.len());
                        this.loaded = true;
                    }
                    Err(error) => tracing::warn!(%error, "could not load albums"),
                }
                cx.notify();
            })
            .ok();
        }));
    }

    fn reset_filters(&mut self, cx: &mut Context<Self>) {
        self.genre = 0;
        self.decade = 0;
        self.format = 0;
        self.hi_res = false;
        self.reload(cx);
    }
}

impl Render for AlbumsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let available =
            f32::from(window.viewport_size().width) - spacing::SIDEBAR_WIDTH - 52.0 - 8.0;
        let columns = grid_columns(available, MIN_CARD, GAP, 2, 8);
        let card_w = (available - GAP * (columns as f32 - 1.0)) / columns as f32;
        let row_count = self.albums.len().div_ceil(columns);

        let decade_labels: Vec<String> = std::iter::once("All years".to_owned())
            .chain(self.decades.iter().map(|d| format!("{d}s")))
            .collect();
        let genre_labels =
            std::iter::once("All genres".to_owned()).chain(self.genres.iter().cloned());
        let format_labels = std::iter::once("All formats".to_owned())
            .chain(self.formats.iter().map(|f| f.to_uppercase()));

        let filters = FilterBar::new(
            "album-filters",
            vec![
                FilterField::new("Genre", genre_labels, self.genre),
                FilterField::new("Decade", decade_labels, self.decade),
                FilterField::new("Format", format_labels, self.format),
            ],
        )
        .checkbox("24-bit only", self.hi_res)
        .on_change(
            cx.processor(|this, (field, option): (usize, usize), _, cx| {
                match field {
                    0 => this.genre = option,
                    1 => this.decade = option,
                    _ => this.format = option,
                }
                this.reload(cx);
            }),
        )
        .on_toggle(cx.processor(|this, on: bool, _, cx| {
            this.hi_res = on;
            this.reload(cx);
        }))
        .on_reset({
            let this = cx.entity();
            move |_, cx| this.update(cx, |this, cx| this.reset_filters(cx))
        });

        let sort = SelectField::new("albums-sort", SORTS, self.sort)
            .label("Sort by")
            .width(160.0)
            .on_change(cx.processor(|this, option: usize, _, cx| {
                this.sort = option;
                this.reload(cx);
            }));

        let list = if !self.loaded {
            div().into_any_element()
        } else if self.albums.is_empty() {
            EmptyNote::new("No albums match these filters.").into_any_element()
        } else {
            let albums = self.albums.clone();
            let services = self.services.clone();
            let overlay = services.overlay.clone();
            let row_h = card_w + CARD_TEXT + GAP;
            uniform_list("albums-grid", row_count, move |range, _window, cx| {
                range
                    .map(|row| {
                        let cards = (row * columns..((row + 1) * columns).min(albums.len()))
                            .map(|index| {
                                let album = &albums[index];
                                let info = AlbumInfo::from(album);
                                let cover = cover_path(cx, info.cover_id.as_deref(), SIZE_CARD);
                                let id = album.id.clone();
                                let services = services.clone();
                                let secondary = match album.year {
                                    Some(y) => format!(
                                        "{} · {y}",
                                        album.artist.clone().unwrap_or_default()
                                    ),
                                    None => album.artist.clone().unwrap_or_default(),
                                };
                                let mut card = AlbumCard::new(
                                    ("album", index),
                                    album.id.clone(),
                                    album.name.clone(),
                                    secondary,
                                )
                                .on_click(move |_, cx| play_album(&services, &id, cx))
                                .on_context_menu({
                                    let overlay = overlay.clone();
                                    let id = album.id.clone();
                                    move |position, _, cx| {
                                        let target = MenuTarget::Album { id: id.clone() };
                                        overlay
                                            .update(cx, |o, cx| o.open_menu(position, target, cx));
                                    }
                                });
                                if let Some(path) = cover {
                                    card = card.cover_path(path);
                                }
                                div().w(px(card_w)).flex_none().child(card)
                            })
                            .collect::<Vec<_>>();
                        div()
                            .flex()
                            .gap(px(GAP))
                            .h(px(row_h))
                            .pb(px(GAP))
                            .children(cards)
                    })
                    .collect()
            })
            .track_scroll(&self.scroll)
            .size_full()
            .into_any_element()
        };

        div()
            .size_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex_none()
                    .px(px(26.0))
                    .pt(px(23.0))
                    .child(PageTitle::new("Albums").readout(fmt::count(
                        self.albums.len() as i64,
                        "album",
                        "albums",
                    )))
                    .child(
                        div()
                            .flex()
                            .items_end()
                            .justify_between()
                            .gap(px(14.0))
                            .mb(px(19.0))
                            .child(filters)
                            .child(sort),
                    ),
            )
            .child(
                div()
                    .id("albums-list")
                    .flex_1()
                    .min_h_0()
                    .relative()
                    .pl(px(26.0))
                    .pr(px(18.0))
                    .child(list)
                    .vertical_scrollbar(&self.scroll),
            )
    }
}
