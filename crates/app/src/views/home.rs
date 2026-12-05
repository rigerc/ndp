//! Home: the sections the user chose, in their order. Each section is the featured
//! album, an album shelf (recently added, recently played and so on) or playlists.

use std::collections::HashMap;

use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::switch::Switch;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, InteractiveElement, IntoElement, ObjectFit, ParentElement, Render,
    Styled, StyledImage, Window, div, img, linear_color_stop, linear_gradient, px,
};
use ndp_core::{AlbumInfo, HomeSection, HomeSectionSetting, SettingsCommand};
use ndp_library::{AlbumRow, AlbumShelf, LibraryFilter, PlaylistRow};
use ndp_ui::components::{
    ActionButton, AlbumCard, CapsLabel, EmptyNote, IconButton, PageTitle, Panel,
    PlaylistRow as PlaylistTile, SectionTitle,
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
/// How many albums to fetch for the other shelves: the widest row.
const SHELF: u32 = 12;

/// The album shelves Home can show, and the query behind each.
const SHELVES: [(HomeSection, AlbumShelf); 6] = [
    (HomeSection::RecentlyAdded, AlbumShelf::RecentlyAdded),
    (HomeSection::RecentlyPlayed, AlbumShelf::RecentlyPlayed),
    (HomeSection::MostPlayed, AlbumShelf::MostPlayed),
    (HomeSection::Favourites, AlbumShelf::Favourites),
    (HomeSection::TopRated, AlbumShelf::TopRated),
    (HomeSection::Random, AlbumShelf::Random),
];

/// The heading of a section.
pub fn section_label(section: HomeSection) -> &'static str {
    match section {
        HomeSection::Featured => "Featured album",
        HomeSection::RecentlyAdded => "Recently added",
        HomeSection::RecentlyPlayed => "Recently played",
        HomeSection::MostPlayed => "Most played",
        HomeSection::Favourites => "Favourite albums",
        HomeSection::TopRated => "Top rated",
        HomeSection::Random => "Random albums",
        HomeSection::Playlists => "Playlists",
    }
}

/// What an empty section says.
fn empty_note(section: HomeSection) -> &'static str {
    match section {
        HomeSection::RecentlyAdded | HomeSection::Random | HomeSection::Featured => {
            "No albums yet. They appear after the library loads."
        }
        HomeSection::RecentlyPlayed | HomeSection::MostPlayed => "Albums you play show up here.",
        HomeSection::Favourites => "Albums marked as favourites in Navidrome show up here.",
        HomeSection::TopRated => "Albums rated four stars or more show up here.",
        HomeSection::Playlists => "No playlists yet.",
    }
}

/// A stable element id prefix for a section's cards.
fn element_key(section: HomeSection) -> &'static str {
    match section {
        HomeSection::Featured => "home-featured",
        HomeSection::RecentlyAdded => "home-recently-added",
        HomeSection::RecentlyPlayed => "home-recently-played",
        HomeSection::MostPlayed => "home-most-played",
        HomeSection::Favourites => "home-favourites",
        HomeSection::TopRated => "home-top-rated",
        HomeSection::Random => "home-random",
        HomeSection::Playlists => "home-playlists",
    }
}

/// `sections` with the entry at `index` moved by `delta` places. Out-of-range
/// moves return the list unchanged.
pub fn moved(
    sections: &[HomeSectionSetting],
    index: usize,
    delta: isize,
) -> Vec<HomeSectionSetting> {
    let mut next = sections.to_vec();
    if let Some(target) = index.checked_add_signed(delta)
        && index < next.len()
        && target < next.len()
    {
        next.swap(index, target);
    }
    next
}

/// `sections` with the entry at `index` shown or hidden.
pub fn with_visibility(
    sections: &[HomeSectionSetting],
    index: usize,
    visible: bool,
) -> Vec<HomeSectionSetting> {
    let mut next = sections.to_vec();
    if let Some(entry) = next.get_mut(index) {
        entry.visible = visible;
    }
    next
}

struct HomeData {
    featured: Option<AlbumRow>,
    shelves: HashMap<HomeSection, Vec<AlbumRow>>,
    playlists: Vec<PlaylistRow>,
}

/// What the random shelf was drawn for. It is drawn again only when this changes
/// or the user asks, so it does not reshuffle after every play.
#[derive(Clone, PartialEq, Eq)]
struct RandomKey {
    filter: LibraryFilter,
    loaded_at: Option<String>,
}

/// The Home page.
pub struct HomeView {
    services: Services,
    data: Option<HomeData>,
    key: Option<DataKey>,
    random: Vec<AlbumRow>,
    random_key: Option<RandomKey>,
    customising: bool,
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
            random: Vec::new(),
            random_key: None,
            customising: false,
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
        self.key = Some(key);
        self.reload(cx);
    }

    /// Draw a new random shelf.
    fn reshuffle(&mut self, cx: &mut Context<Self>) {
        self.random_key = None;
        self.reload(cx);
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
        let Some(key) = self.key.clone() else {
            return;
        };
        let filter = key.library_filter();
        let random_key = RandomKey {
            filter: filter.clone(),
            loaded_at: self.services.model.read(cx).library.loaded_at.clone(),
        };
        let draw_random = self.random_key.as_ref() != Some(&random_key) || self.random.is_empty();
        let library = self.services.core.library();
        self._load = Some(cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_spawn(async move {
                    let mut shelves = HashMap::new();
                    for (section, shelf) in SHELVES {
                        if shelf == AlbumShelf::Random && !draw_random {
                            continue;
                        }
                        let limit = if shelf == AlbumShelf::RecentlyAdded {
                            RECENT
                        } else {
                            SHELF
                        };
                        shelves.insert(section, library.album_shelf(&filter, shelf, limit)?);
                    }
                    let playlists = library.playlists()?;
                    Ok::<_, ndp_library::Error>((shelves, playlists))
                })
                .await;
            this.update(cx, |this, cx| {
                match loaded {
                    Ok((mut shelves, playlists)) => {
                        if let Some(random) = shelves.remove(&HomeSection::Random) {
                            this.random = random;
                            this.random_key = Some(random_key);
                        }
                        let recent = shelves.entry(HomeSection::RecentlyAdded).or_default();
                        let featured = recent
                            .iter()
                            .position(|a| a.cover_art.as_deref().is_some_and(|c| !c.is_empty()))
                            .or(if recent.is_empty() { None } else { Some(0) })
                            .map(|at| recent[at].clone());
                        this.data = Some(HomeData {
                            featured,
                            shelves,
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

    fn set_sections(&self, sections: Vec<HomeSectionSetting>) {
        self.services
            .core
            .dispatch(SettingsCommand::SetHomeSections { sections });
    }

    /// The panel that reorders and hides sections.
    fn customise_panel(
        &self,
        sections: &[HomeSectionSetting],
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let t = cx.tokens();
        let this = cx.entity();
        let last = sections.len().saturating_sub(1);
        let rows = sections
            .iter()
            .enumerate()
            .map(|(index, entry)| {
                let label = section_label(entry.section);
                let arrow =
                    |id: &'static str, icon: &'static str, name: &'static str, delta: isize| {
                        let enabled = if delta < 0 { index > 0 } else { index < last };
                        let this = this.clone();
                        let sections = sections.to_vec();
                        div().when(!enabled, |el| el.opacity(0.3)).child(
                            IconButton::new((id, index), icon, name)
                                .dimensions(28.0, 28.0)
                                .icon_size(16.0)
                                .on_click(move |_, cx| {
                                    if enabled {
                                        this.read(cx).set_sections(moved(&sections, index, delta));
                                    }
                                }),
                        )
                    };
                let toggle = {
                    let this = this.clone();
                    let sections = sections.to_vec();
                    Switch::new(("home-section-visible", index))
                        .checked(entry.visible)
                        .on_click(move |checked, _, cx| {
                            this.read(cx)
                                .set_sections(with_visibility(&sections, index, *checked));
                        })
                };
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .min_h(px(36.0))
                    .border_b_1()
                    .border_color(t.line)
                    .child(toggle)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(font_size::BODY))
                            .text_color(if entry.visible { t.ink } else { t.muted })
                            .child(label),
                    )
                    .child(arrow("home-section-up", "up", "Move up", -1))
                    .child(arrow("home-section-down", "down", "Move down", 1))
            })
            .collect::<Vec<_>>();
        let restore = {
            let this = this.clone();
            ActionButton::new("home-sections-reset", "Restore defaults")
                .subtle()
                .on_click(move |_, cx| {
                    this.read(cx)
                        .set_sections(ndp_core::default_home_sections());
                })
        };
        let done = ActionButton::new("home-sections-done", "Done")
            .primary()
            .on_click(move |_, cx| {
                this.update(cx, |this, cx| {
                    this.customising = false;
                    cx.notify();
                })
            });
        div()
            .mb(px(16.0))
            .child(
                Panel::new()
                    .title("Customise Home")
                    .child(
                        div()
                            .mb(px(6.0))
                            .text_size(px(font_size::CAPTION))
                            .text_color(t.muted)
                            .child("Turn sections on or off and move them up or down."),
                    )
                    .children(rows)
                    .child(
                        div()
                            .mt(px(14.0))
                            .flex()
                            .justify_end()
                            .gap(px(8.0))
                            .child(restore)
                            .child(done),
                    ),
            )
            .into_any_element()
    }

    fn featured(&self, album: &AlbumRow, cx: &mut Context<Self>) -> AnyElement {
        let t = cx.tokens();
        let services = self.services.clone();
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
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left_0()
                    .right_0()
                    .bg(linear_gradient(
                        90.0,
                        linear_color_stop(t.surface, 0.5),
                        linear_color_stop(gpui_kit::transparent_black(), 0.95),
                    )),
            )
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
            .into_any_element()
    }

    /// The trailing action of a section heading, if it has one.
    fn heading_action(&self, section: HomeSection, cx: &mut Context<Self>) -> Option<AnyElement> {
        match section {
            HomeSection::RecentlyAdded => {
                let nav = self.services.nav.clone();
                Some(
                    ActionButton::new("home-all-albums", "All albums")
                        .subtle()
                        .icon("arrow")
                        .on_click(move |_, cx| nav.update(cx, |nav, cx| nav.go(Route::Albums, cx)))
                        .into_any_element(),
                )
            }
            HomeSection::Random => {
                let this = cx.entity();
                Some(
                    ActionButton::new("home-reshuffle", "Shuffle")
                        .subtle()
                        .icon("shuffle")
                        .on_click(move |_, cx| this.update(cx, |this, cx| this.reshuffle(cx)))
                        .into_any_element(),
                )
            }
            HomeSection::Playlists => {
                let services = self.services.clone();
                Some(
                    ActionButton::new("home-new-playlist", "New smart playlist")
                        .icon("plus")
                        .on_click(move |_, cx| new_smart_playlist(&services, cx))
                        .into_any_element(),
                )
            }
            _ => None,
        }
    }

    fn album_grid(
        &self,
        section: HomeSection,
        albums: &[AlbumRow],
        columns: usize,
        cx: &mut App,
    ) -> AnyElement {
        let services = self.services.clone();
        let overlay = services.overlay.clone();
        let mut cards = Vec::new();
        for (index, album) in albums.iter().take(columns).enumerate() {
            let info = AlbumInfo::from(album);
            let cover = cover_path(cx, info.cover_id.as_deref(), SIZE_CARD);
            let id = album.id.clone();
            let services = services.clone();
            let secondary = match album.year {
                Some(year) => format!("{} · {year}", album.artist.clone().unwrap_or_default()),
                None => album.artist.clone().unwrap_or_default(),
            };
            let mut card = AlbumCard::new(
                (element_key(section), index),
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
            cards.push(card);
        }
        div()
            .grid()
            .grid_cols(columns as u16)
            .gap(px(14.0))
            .children(cards)
            .into_any_element()
    }

    fn playlist_grid(&self, playlists: &[PlaylistRow], columns: usize) -> AnyElement {
        let services = self.services.clone();
        let tiles = playlists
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
        div()
            .grid()
            .grid_cols(if columns >= 4 { 3 } else { 1 })
            .gap(px(10.0))
            .children(tiles)
            .into_any_element()
    }

    /// One visible section, or `None` when it has nothing to show and no heading.
    fn section(
        &self,
        section: HomeSection,
        data: &HomeData,
        columns: usize,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if section == HomeSection::Featured {
            return data.featured.as_ref().map(|album| self.featured(album, cx));
        }
        let body = match section {
            HomeSection::Playlists if data.playlists.is_empty() => None,
            HomeSection::Playlists => Some(self.playlist_grid(&data.playlists, columns)),
            _ => {
                let albums: &[AlbumRow] = if section == HomeSection::Random {
                    &self.random
                } else {
                    data.shelves.get(&section).map_or(&[], Vec::as_slice)
                };
                let albums = if section == HomeSection::RecentlyAdded {
                    // The featured album is already shown large above.
                    let featured = data.featured.as_ref().map(|a| a.id.as_str());
                    albums
                        .iter()
                        .filter(|a| Some(a.id.as_str()) != featured)
                        .cloned()
                        .collect::<Vec<_>>()
                } else {
                    albums.to_vec()
                };
                (!albums.is_empty()).then(|| self.album_grid(section, &albums, columns, cx))
            }
        };
        let mut title = SectionTitle::new(section_label(section));
        if let Some(action) = self.heading_action(section, cx) {
            title = title.trailing(action);
        }
        Some(
            div()
                .child(title)
                .child(
                    body.unwrap_or_else(|| EmptyNote::new(empty_note(section)).into_any_element()),
                )
                .into_any_element(),
        )
    }
}

impl Render for HomeView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
        let sections = self.services.model.read(cx).settings.home_sections.clone();

        let customise = {
            let this = cx.entity();
            ActionButton::new("home-customise", "Customise")
                .subtle()
                .icon("settings")
                .on_click(move |_, cx| {
                    this.update(cx, |this, cx| {
                        this.customising = !this.customising;
                        cx.notify();
                    })
                })
        };
        let mut column = page_column().child(PageTitle::new("Home").trailing(customise));
        if self.customising {
            column = column.child(self.customise_panel(&sections, cx));
        }

        if let Some(data) = self.data.take() {
            let shown: Vec<AnyElement> = sections
                .iter()
                .filter(|s| s.visible)
                .filter_map(|s| self.section(s.section, &data, columns, cx))
                .collect();
            self.data = Some(data);
            if shown.is_empty() && !self.customising {
                column = column.child(EmptyNote::new(
                    "Every section is hidden. Choose Customise to show some.",
                ));
            }
            for (index, element) in shown.into_iter().enumerate() {
                column = column.child(div().when(index > 0, |el| el.mt(px(16.0))).child(element));
            }
        }

        div()
            .id("home")
            .size_full()
            .overflow_y_scrollbar()
            .child(column)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn order(sections: &[HomeSectionSetting]) -> Vec<HomeSection> {
        sections.iter().map(|s| s.section).collect()
    }

    #[test]
    fn moving_a_section_swaps_it_with_its_neighbour() {
        let start = ndp_core::default_home_sections();
        let down = moved(&start, 0, 1);
        assert_eq!(down[0].section, start[1].section);
        assert_eq!(down[1].section, start[0].section);
        assert_eq!(order(&moved(&down, 1, -1)), order(&start));
    }

    #[test]
    fn moves_past_either_end_change_nothing() {
        let start = ndp_core::default_home_sections();
        assert_eq!(moved(&start, 0, -1), start);
        assert_eq!(moved(&start, start.len() - 1, 1), start);
        assert_eq!(moved(&start, 99, 1), start);
    }

    #[test]
    fn visibility_changes_only_the_chosen_section() {
        let start = ndp_core::default_home_sections();
        let hidden = with_visibility(&start, 2, false);
        assert!(!hidden[2].visible);
        assert_eq!(hidden[..2], start[..2]);
        assert_eq!(hidden[3..], start[3..]);
    }

    #[test]
    fn every_section_has_a_shelf_or_its_own_view() {
        for section in HomeSection::ALL {
            let shelf = SHELVES.iter().any(|(s, _)| *s == section);
            let own = matches!(section, HomeSection::Featured | HomeSection::Playlists);
            assert!(shelf != own, "{section:?}");
            assert!(!section_label(section).is_empty());
        }
    }
}
