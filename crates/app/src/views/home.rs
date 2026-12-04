//! Home: the featured album, recently added albums and playlists.

use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::prelude::*;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ObjectFit, ParentElement, Render, Styled,
    StyledImage, Window, div, img, linear_color_stop, linear_gradient, px,
};
use ndp_core::AlbumInfo;
use ndp_library::{AlbumRow, PlaylistRow};
use ndp_ui::components::{
    ActionButton, AlbumCard, CapsLabel, EmptyNote, PageTitle, PlaylistRow as PlaylistTile,
    SectionTitle,
};
use ndp_ui::theme::{ActiveTokens, FONT_MONO, font_size, spacing, weight};

use super::{DataKey, grid_columns, new_smart_playlist, open_playlist, page_column, play_album};
use crate::bridge::Services;
use crate::covers::{SIZE_CARD, SIZE_LARGE, cover_path};
use crate::fmt;
use crate::nav::Route;
use crate::overlay::MenuTarget;

/// How many recent albums to fetch: one to feature and a row to show.
const RECENT: u32 = 24;
const SHOWN: usize = 5;

struct HomeData {
    featured: Option<AlbumRow>,
    recent: Vec<AlbumRow>,
    playlists: Vec<PlaylistRow>,
}

/// The Home page.
pub struct HomeView {
    services: Services,
    data: Option<HomeData>,
    key: Option<DataKey>,
    _load: Option<gpui_kit::Task<()>>,
}

impl HomeView {
    /// Create the page and load its data.
    pub fn new(services: Services, cx: &mut Context<Self>) -> Self {
        cx.observe(&services.model, |this, _, cx| this.maybe_reload(cx))
            .detach();
        cx.observe(&services.covers, |_, _, cx| cx.notify())
            .detach();
        let mut view = Self {
            services,
            data: None,
            key: None,
            _load: None,
        };
        view.maybe_reload(cx);
        view
    }

    fn maybe_reload(&mut self, cx: &mut Context<Self>) {
        let key = DataKey::of(self.services.model.read(cx));
        if self.key.as_ref() == Some(&key) {
            return;
        }
        self.key = Some(key.clone());
        let library = self.services.core.library();
        self._load = Some(cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_spawn(async move {
                    let filter = key.library_filter();
                    let recent = library.recently_added_albums(&filter, RECENT)?;
                    let playlists = library.playlists()?;
                    Ok::<_, ndp_library::Error>((recent, playlists))
                })
                .await;
            this.update(cx, |this, cx| {
                match loaded {
                    Ok((mut recent, playlists)) => {
                        let featured = recent
                            .iter()
                            .position(|a| a.cover_art.as_deref().is_some_and(|c| !c.is_empty()))
                            .or(if recent.is_empty() { None } else { Some(0) })
                            .map(|at| recent.remove(at));
                        this.data = Some(HomeData {
                            featured,
                            recent,
                            playlists,
                        });
                    }
                    Err(error) => tracing::warn!(%error, "could not load Home"),
                }
                cx.notify();
            })
            .ok();
        }));
    }
}

impl Render for HomeView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.tokens();
        let services = self.services.clone();
        let queue_visible = Route::Home.shows_queue();
        let available = f32::from(window.viewport_size().width)
            - spacing::SIDEBAR_WIDTH
            - 52.0
            - if queue_visible {
                spacing::QUEUE_WIDTH
            } else {
                0.0
            };
        let columns = grid_columns(available, 120.0, 14.0, 2, 5);

        let Some(data) = &self.data else {
            return div()
                .id("home")
                .size_full()
                .child(page_column().child(PageTitle::new("Home")))
                .into_any_element();
        };

        let featured =
            data.featured.as_ref().map(|album| {
                let info = AlbumInfo::from(album);
                let cover = cover_path(cx, info.cover_id.as_deref(), SIZE_LARGE);
                let mut detail = Vec::new();
                if let Some(year) = album.year {
                    detail.push(year.to_string());
                }
                if let Some(genre) = album.genre.as_deref().filter(|g| !g.is_empty()) {
                    detail.push(genre.to_owned());
                }
                detail.push(fmt::count(album.song_count, "track", "tracks"));
                let id = album.id.clone();
                let services = services.clone();
                div()
                    .relative()
                    .flex()
                    .items_center()
                    .overflow_hidden()
                    .min_h(px(264.0))
                    .rounded(px(14.0))
                    .border_1()
                    .border_color(t.line)
                    .bg(t.surface)
                    .child(
                        // The art fills the right half; the copy sits over a fade.
                        div()
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .right_0()
                            .w(px(300.0))
                            .child(match cover {
                                Some(path) => img(path)
                                    .size_full()
                                    .object_fit(ObjectFit::Cover)
                                    .into_any_element(),
                                None => ndp_ui::components::Cover::new(album.id.clone())
                                    .radius(0.0)
                                    .into_any_element(),
                            }),
                    )
                    .child(div().absolute().top_0().bottom_0().left_0().right_0().bg(
                        linear_gradient(
                            90.0,
                            linear_color_stop(t.surface, 0.5),
                            linear_color_stop(gpui_kit::transparent_black(), 0.95),
                        ),
                    ))
                    .child(
                        div()
                            .relative()
                            .flex()
                            .flex_col()
                            .items_start()
                            .gap(px(6.0))
                            .p(px(32.0))
                            .max_w(px(520.0))
                            .child(CapsLabel::new("Featured album").accent(true))
                            .child(
                                div()
                                    .text_size(px(44.0))
                                    .line_height(px(48.0))
                                    .font_weight(weight::BOLD)
                                    .text_color(t.ink)
                                    .child(album.name.clone()),
                            )
                            .child(
                                div()
                                    .text_size(px(17.0))
                                    .text_color(t.accent_hover)
                                    .child(album.artist.clone().unwrap_or_default()),
                            )
                            .child(
                                div()
                                    .text_size(px(font_size::SMALL))
                                    .font_family(FONT_MONO)
                                    .text_color(t.muted)
                                    .child(detail.join(" · ")),
                            )
                            .child(
                                div().mt(px(10.0)).child(
                                    ActionButton::new("home-play-featured", "Play album")
                                        .primary()
                                        .icon("play")
                                        .on_click(move |_, cx| play_album(&services, &id, cx)),
                                ),
                            ),
                    )
            });

        let overlay = services.overlay.clone();
        let albums = data
            .recent
            .iter()
            .take(SHOWN.max(columns))
            .take(columns)
            .enumerate()
            .map(|(index, album)| {
                let info = AlbumInfo::from(album);
                let cover = cover_path(cx, info.cover_id.as_deref(), SIZE_CARD);
                let id = album.id.clone();
                let services = services.clone();
                let secondary = match album.year {
                    Some(year) => format!("{} · {year}", album.artist.clone().unwrap_or_default()),
                    None => album.artist.clone().unwrap_or_default(),
                };
                let mut card = AlbumCard::new(
                    ("home-album", index),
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
                        overlay.update(cx, |o, cx| o.open_menu(position, target, cx));
                    }
                });
                if let Some(path) = cover {
                    card = card.cover_path(path);
                }
                card
            });

        let playlists = data
            .playlists
            .iter()
            .take(9)
            .enumerate()
            .map(|(index, playlist)| {
                let row = playlist.clone();
                let services = services.clone();
                PlaylistTile::new(
                    ("home-playlist", index),
                    if playlist.smart { "rules" } else { "queue" },
                    playlist.name.clone(),
                    fmt::count(playlist.song_count, "song", "songs"),
                )
                .on_click(move |_, cx| open_playlist(&services, &row, cx))
            });

        let nav_albums = services.nav.clone();
        div()
            .id("home")
            .size_full()
            .overflow_y_scrollbar()
            .child(
                page_column()
                    .child(PageTitle::new("Home"))
                    .children(featured)
                    .child(
                        div()
                            .mt(px(16.0))
                            .child(
                                SectionTitle::new("Recently added").trailing(
                                    ActionButton::new("home-all-albums", "All albums")
                                        .subtle()
                                        .icon("arrow")
                                        .on_click(move |_, cx| {
                                            nav_albums
                                                .update(cx, |nav, cx| nav.go(Route::Albums, cx))
                                        }),
                                ),
                            )
                            .child(if data.recent.is_empty() {
                                EmptyNote::new(
                                    "No albums yet. They appear after the library loads.",
                                )
                                .into_any_element()
                            } else {
                                div()
                                    .grid()
                                    .grid_cols(columns as u16)
                                    .gap(px(14.0))
                                    .children(albums)
                                    .into_any_element()
                            }),
                    )
                    .child(
                        div()
                            .mt(px(16.0))
                            .child(
                                SectionTitle::new("Playlists").trailing(
                                    ActionButton::new("home-new-playlist", "New smart playlist")
                                        .icon("plus")
                                        .on_click({
                                            let services = services.clone();
                                            move |_, cx| new_smart_playlist(&services, cx)
                                        }),
                                ),
                            )
                            .child(if data.playlists.is_empty() {
                                EmptyNote::new("No playlists yet.").into_any_element()
                            } else {
                                div()
                                    .grid()
                                    .grid_cols(if columns >= 4 { 3 } else { 1 })
                                    .gap(px(10.0))
                                    .children(playlists)
                                    .into_any_element()
                            }),
                    ),
            )
            .into_any_element()
    }
}
