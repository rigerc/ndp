//! The window root: sidebar, top bar, page, queue panel and player bar.

use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, Entity, FocusHandle, InteractiveElement, IntoElement, ParentElement,
    Render, StatefulInteractiveElement, Styled, Subscription, Window, deferred, div, img, px,
};
use ndp_core::{AccountState, LibraryCommand, LoadStatus, PlayerCommand};
use ndp_library::PlaylistRow;
use ndp_ui::assets::LOGO_HORIZONTAL;
use ndp_ui::components::{CapsLabel, Icon, IconButton, Kbd, SideLink, StatusDot};
use ndp_ui::theme::{ActiveTokens, font_size, menu_shadow, radius, spacing};

use crate::actions::{OpenSearch, SHELL_CONTEXT, TogglePlayback};
use crate::bridge::Services;
use crate::media::MediaBridge;
use crate::nav::{Nav, NavEvent, Route};
use crate::overlay::MenuTarget;
use crate::player_bar::PlayerBar;
use crate::queue_panel::QueuePanel;
use crate::views::albums::AlbumsView;
use crate::views::connect::ConnectView;
use crate::views::editor::EditorView;
use crate::views::home::HomeView;
use crate::views::now_playing::NowPlayingView;
use crate::views::playlist::PlaylistView;
use crate::views::remote::RemoteView;
use crate::views::search::SearchPalette;
use crate::views::settings::SettingsView;
use crate::views::songs::SongsView;
use crate::views::{DataKey, new_smart_playlist, open_playlist};

/// The label under the sidebar: load progress or connection state.
pub fn load_label(
    account: &AccountState,
    load: &LoadStatus,
    loaded_at: Option<&str>,
) -> (String, bool) {
    match (account, load) {
        (AccountState::Offline { .. }, _) => ("Offline".to_owned(), false),
        (AccountState::Connecting { .. }, _) => ("Connecting…".to_owned(), false),
        (AccountState::Disconnected | AccountState::Error { .. }, _) => {
            ("Not signed in".to_owned(), false)
        }
        (_, LoadStatus::Loading { done, total, .. }) => (
            match total {
                Some(total) => format!("Loading… {done} of {total}"),
                None => format!("Loading… {done}"),
            },
            true,
        ),
        (_, LoadStatus::Idle) => match loaded_at.and_then(loaded_time) {
            Some(time) => (format!("Loaded {time}"), true),
            None => ("Not loaded".to_owned(), true),
        },
    }
}

/// `14:32` in the system time zone, from the ISO-8601 UTC load timestamp.
fn loaded_time(loaded_at: &str) -> Option<String> {
    loaded_time_in(loaded_at, jiff::tz::TimeZone::system())
}

/// `14:32` in `tz` from an ISO-8601 UTC timestamp, when it parses.
fn loaded_time_in(loaded_at: &str, tz: jiff::tz::TimeZone) -> Option<String> {
    let at: jiff::Timestamp = loaded_at.parse().ok()?;
    Some(at.to_zoned_datetime(tz).strftime("%H:%M").to_string())
}

/// The text of the library picker: "All libraries" or the chosen library's name.
pub fn library_label(libraries: &[ndp_core::LibraryInfo], filter: Option<&[i64]>) -> String {
    match filter {
        None => "All libraries".to_owned(),
        Some([]) => "No libraries".to_owned(),
        Some([id]) => libraries
            .iter()
            .find(|l| l.id == *id)
            .map_or_else(|| "1 library".to_owned(), |l| l.name.clone()),
        Some(ids) => format!("{} libraries", ids.len()),
    }
}

/// The window root view.
pub struct Shell {
    services: Services,
    focus: FocusHandle,
    player: Entity<PlayerBar>,
    queue: Entity<QueuePanel>,
    home: Option<Entity<HomeView>>,
    albums: Option<Entity<AlbumsView>>,
    songs: Option<Entity<SongsView>>,
    now_playing: Option<Entity<NowPlayingView>>,
    playlist: Option<Entity<PlaylistView>>,
    editor: Option<Entity<EditorView>>,
    settings: Option<Entity<SettingsView>>,
    remote: Option<Entity<RemoteView>>,
    connect: Option<Entity<ConnectView>>,
    search: Option<Entity<SearchPalette>>,
    playlists: Vec<PlaylistRow>,
    playlists_key: Option<DataKey>,
    library_menu: bool,
    _media: Option<Entity<MediaBridge>>,
    _playlists_load: Option<gpui_kit::Task<()>>,
    _subscriptions: Vec<Subscription>,
}

impl Shell {
    /// Build the shell and focus it so shortcuts work.
    pub fn new(
        services: Services,
        media: Option<Entity<MediaBridge>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        let player = cx.new(|cx| PlayerBar::new(services.clone(), cx));
        let queue = cx.new(|cx| QueuePanel::new(services.clone(), cx));
        let subscriptions = vec![
            cx.observe(&services.model, |this, _, cx| {
                this.reload_playlists(cx);
                cx.notify();
            }),
            cx.subscribe_in(
                &services.nav,
                window,
                |this, _: &Entity<Nav>, event: &NavEvent, window, cx| {
                    match event {
                        NavEvent::Search(true) => {
                            let services = this.services.clone();
                            this.search =
                                Some(cx.new(|cx| SearchPalette::new(services, window, cx)));
                        }
                        NavEvent::Search(false) => {
                            this.search = None;
                            window.focus(&this.focus, cx);
                        }
                        NavEvent::Route(_) => this.library_menu = false,
                    }
                    cx.notify();
                },
            ),
        ];
        window.focus(&focus, cx);
        let mut shell = Self {
            services,
            focus,
            player,
            queue,
            home: None,
            albums: None,
            songs: None,
            now_playing: None,
            playlist: None,
            editor: None,
            settings: None,
            remote: None,
            connect: None,
            search: None,
            playlists: Vec::new(),
            playlists_key: None,
            library_menu: false,
            _media: media,
            _playlists_load: None,
            _subscriptions: subscriptions,
        };
        shell.reload_playlists(cx);
        shell
    }

    fn reload_playlists(&mut self, cx: &mut Context<Self>) {
        let key = DataKey::of(self.services.model.read(cx));
        if self.playlists_key.as_ref() == Some(&key) {
            return;
        }
        self.playlists_key = Some(key);
        let library = self.services.core.library();
        self._playlists_load = Some(cx.spawn(async move |this, cx| {
            let playlists = cx
                .background_spawn(async move { library.playlists() })
                .await;
            this.update(cx, |this, cx| {
                match playlists {
                    Ok(list) => this.playlists = list,
                    Err(error) => tracing::warn!(%error, "could not load playlists"),
                }
                cx.notify();
            })
            .ok();
        }));
    }

    /// Whether the sign-in page replaces the library.
    fn needs_sign_in(&self, cx: &gpui_kit::App) -> bool {
        let model = self.services.model.read(cx);
        match &*model.account {
            AccountState::Disconnected | AccountState::Error { .. } => true,
            AccountState::Connecting { .. } => model.settings.account.is_none(),
            AccountState::Connected(_) | AccountState::Offline { .. } => false,
        }
    }

    fn page(&mut self, route: Route, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let services = self.services.clone();
        match route {
            Route::Home => self
                .home
                .get_or_insert_with(|| cx.new(|cx| HomeView::new(services, cx)))
                .clone()
                .into_any_element(),
            Route::Albums => self
                .albums
                .get_or_insert_with(|| cx.new(|cx| AlbumsView::new(services, cx)))
                .clone()
                .into_any_element(),
            Route::Songs => self
                .songs
                .get_or_insert_with(|| cx.new(|cx| SongsView::new(services, cx)))
                .clone()
                .into_any_element(),
            Route::NowPlaying => self
                .now_playing
                .get_or_insert_with(|| cx.new(|cx| NowPlayingView::new(services, cx)))
                .clone()
                .into_any_element(),
            Route::Playlist => self
                .playlist
                .get_or_insert_with(|| cx.new(|cx| PlaylistView::new(services, cx)))
                .clone()
                .into_any_element(),
            Route::Editor => self
                .editor
                .get_or_insert_with(|| cx.new(|cx| EditorView::new(services, window, cx)))
                .clone()
                .into_any_element(),
            Route::Settings => self
                .settings
                .get_or_insert_with(|| cx.new(|cx| SettingsView::new(services, cx)))
                .clone()
                .into_any_element(),
            Route::Remote => self
                .remote
                .get_or_insert_with(|| cx.new(|cx| RemoteView::new(services, window, cx)))
                .clone()
                .into_any_element(),
        }
    }

    fn sidebar(&self, route: Route, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let t = cx.tokens();
        let (account, load, loaded_at) = {
            let model = self.services.model.read(cx);
            (
                model.account.clone(),
                model.library.load.clone(),
                model.library.loaded_at.clone(),
            )
        };
        let (status, online) = load_label(&account, &load, loaded_at.as_deref());
        let nav = self.services.nav.clone();
        let link = |id: &'static str, icon: &'static str, label: &'static str, target: Route| {
            let nav = nav.clone();
            SideLink::new(id, icon, label)
                .active(route == target)
                .on_click(move |_, cx| nav.update(cx, |nav, cx| nav.go(target, cx)))
        };

        div()
            .flex()
            .flex_col()
            .gap(px(26.0))
            .w(px(spacing::SIDEBAR_WIDTH))
            .flex_none()
            .h_full()
            .px(px(12.0))
            .pt(px(24.0))
            .pb(px(14.0))
            .bg(t.sidebar)
            .border_r_1()
            .border_color(t.line)
            .child(
                div()
                    .px(px(8.0))
                    .py(px(5.0))
                    .min_h(px(44.0))
                    .child(img(LOGO_HORIZONTAL).w(px(137.0)).h(px(48.0))),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .child(
                        div()
                            .mx(px(8.0))
                            .mb(px(5.0))
                            .child(CapsLabel::new("Library")),
                    )
                    .child(link("side-home", "home", "Home", Route::Home))
                    .child(link("side-albums", "album", "Albums", Route::Albums))
                    .child(link("side-songs", "music", "Songs", Route::Songs))
                    .child(link("side-now", "wave", "Now Playing", Route::NowPlaying)),
            )
            .child(
                div()
                    .id("side-playlists")
                    .flex()
                    .flex_col()
                    .gap(px(14.0))
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(self.playlist_section(
                        "Smart playlists",
                        "side-new-smart",
                        "New smart playlist",
                        "side-smart",
                        true,
                        route,
                        cx,
                    ))
                    .child(self.playlist_section(
                        "Playlists",
                        "side-new-playlist",
                        "New playlist",
                        "side-regular",
                        false,
                        route,
                        cx,
                    )),
            )
            .child(
                div()
                    .flex_none()
                    .child(link("side-remote", "phone", "Phone remote", Route::Remote))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(9.0))
                            .mt(px(10.0))
                            .px(px(8.0))
                            .pt(px(16.0))
                            .pb(px(2.0))
                            .border_t_1()
                            .border_color(t.line)
                            .text_size(px(font_size::CAPTION))
                            .text_color(t.muted)
                            .child(StatusDot::new(online))
                            .child(div().truncate().child(status)),
                    ),
            )
    }

    /// One sidebar list: the smart playlists or the regular ones, with a + button.
    #[allow(clippy::too_many_arguments)]
    fn playlist_section(
        &self,
        title: &'static str,
        add_id: &'static str,
        add_label: &'static str,
        link_id: &'static str,
        smart: bool,
        route: Route,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let services = self.services.clone();
        let current = self.services.nav.read(cx).target().map(str::to_owned);
        let items: Vec<PlaylistRow> = self
            .playlists
            .iter()
            .filter(|p| p.smart == smart)
            .cloned()
            .collect();
        let on_add = {
            let services = services.clone();
            move |_: &mut Window, cx: &mut gpui_kit::App| {
                if smart {
                    new_smart_playlist(&services, cx);
                } else {
                    services.overlay.update(cx, |overlay, cx| {
                        overlay.open_new_playlist(
                            MenuTarget::Songs {
                                ids: Vec::new(),
                                name: None,
                            },
                            cx,
                        )
                    });
                }
            }
        };
        div()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .mx(px(8.0))
                    .mb(px(5.0))
                    .child(CapsLabel::new(title))
                    .child(
                        IconButton::new(add_id, "plus", add_label)
                            .dimensions(28.0, 24.0)
                            .icon_size(15.0)
                            .on_click(on_add),
                    ),
            )
            .children(items.into_iter().enumerate().map(|(index, playlist)| {
                let active = match route {
                    Route::Editor | Route::Playlist => {
                        current.as_deref() == Some(playlist.id.as_str())
                            && (route == Route::Editor) == playlist.smart
                    }
                    _ => false,
                };
                let services = services.clone();
                let row = playlist.clone();
                SideLink::new(
                    (link_id, index),
                    if smart { "rules" } else { "queue" },
                    playlist.name,
                )
                .small(true)
                .active(active)
                .on_click(move |_, cx| open_playlist(&services, &row, cx))
            }))
    }

    fn top_bar(&self, route: Route, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let t = cx.tokens();
        let (libraries, filter) = {
            let model = self.services.model.read(cx);
            (
                model.library.libraries.clone(),
                model.library.filter.clone(),
            )
        };
        let label = library_label(&libraries, filter.as_deref());
        let nav = self.services.nav.clone();
        let this = cx.entity();
        let hint = if cfg!(target_os = "macos") {
            "⌘ K"
        } else {
            "Ctrl K"
        };

        let menu = self.library_menu.then(|| {
            let options: Vec<(String, Option<Vec<i64>>)> =
                std::iter::once(("All libraries".to_owned(), None))
                    .chain(libraries.iter().map(|l| (l.name.clone(), Some(vec![l.id]))))
                    .collect();
            let core = self.services.core.clone();
            let close = this.clone();
            deferred(
                div()
                    .id("library-menu")
                    .absolute()
                    .top(px(28.0))
                    .left_0()
                    .min_w(px(200.0))
                    .p(px(4.0))
                    .bg(t.raised)
                    .border_1()
                    .border_color(t.line)
                    .rounded(px(radius::CONTROL))
                    .shadow(menu_shadow())
                    .occlude()
                    .on_mouse_down_out({
                        let close = close.clone();
                        move |_, _, cx| {
                            close.update(cx, |this, cx| {
                                this.library_menu = false;
                                cx.notify();
                            })
                        }
                    })
                    .children(options.into_iter().enumerate().map(|(index, (name, ids))| {
                        let selected = ids == filter;
                        let core = core.clone();
                        let close = close.clone();
                        div()
                            .id(("library-option", index))
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .min_h(px(31.0))
                            .px(px(8.0))
                            .rounded(px(radius::XS))
                            .text_size(px(font_size::CAPTION))
                            .cursor_pointer()
                            .text_color(if selected { t.accent } else { t.ink })
                            .hover(move |s| s.bg(t.accent_surface))
                            .on_click(move |_, _, cx| {
                                core.dispatch(LibraryCommand::SetFilter {
                                    library_ids: ids.clone(),
                                });
                                close.update(cx, |this, cx| {
                                    this.library_menu = false;
                                    cx.notify();
                                });
                            })
                            .child(name)
                    })),
            )
            .with_priority(5)
        });

        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(18.0))
            .h(px(spacing::TOPBAR_HEIGHT))
            .flex_none()
            .px(px(26.0))
            .border_b_1()
            .border_color(t.line)
            .bg(t.canvas)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .min_w_0()
                    .text_size(px(font_size::CAPTION))
                    .whitespace_nowrap()
                    .child(
                        div()
                            .relative()
                            .child(
                                div()
                                    .id("library-picker")
                                    .flex()
                                    .items_center()
                                    .gap(px(4.0))
                                    .cursor_pointer()
                                    .text_color(t.muted)
                                    .hover(move |s| s.text_color(t.ink))
                                    .on_click({
                                        let this = this.clone();
                                        move |_, _, cx| {
                                            this.update(cx, |this, cx| {
                                                this.library_menu = !this.library_menu;
                                                cx.notify();
                                            })
                                        }
                                    })
                                    .child(label)
                                    .child(Icon::new("down").size(px(14.0))),
                            )
                            .children(menu),
                    )
                    .child(Icon::new("chevron").size(px(14.0)).color(t.muted))
                    .child(div().text_color(t.ink).child(route.title())),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .child(
                        div()
                            .id("search-trigger")
                            .flex()
                            .items_center()
                            .gap(px(10.0))
                            .w(px(280.0))
                            .min_h(px(36.0))
                            .px(px(10.0))
                            .rounded(px(radius::CONTROL))
                            .border_1()
                            .border_color(t.control_line)
                            .bg(t.surface_solid)
                            .text_size(px(font_size::BODY))
                            .text_color(t.muted)
                            .cursor_pointer()
                            .hover(move |s| s.border_color(t.subtle).text_color(t.ink))
                            .on_click(move |_, _, cx| {
                                nav.update(cx, |nav, cx| nav.set_search(true, cx))
                            })
                            .child(Icon::new("search").size(px(18.0)))
                            .child(div().flex_1().child("Search library"))
                            .child(Kbd::new(hint)),
                    )
                    .child(
                        IconButton::new("open-settings", "settings", "Settings")
                            .pressed(route == Route::Settings)
                            .on_click({
                                let nav = self.services.nav.clone();
                                move |_, cx| nav.update(cx, |nav, cx| nav.go(Route::Settings, cx))
                            }),
                    ),
            )
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.tokens();
        let route = self.services.nav.read(cx).route();
        let signed_out = self.needs_sign_in(cx);
        let error = self.services.model.read(cx).error.clone();

        let root = div()
            .id("shell")
            .relative()
            .size_full()
            .flex()
            .flex_col()
            // No background here: each region paints its own token, so a translucent
            // window does not stack the same alpha twice.
            .text_color(t.ink)
            .font_family(ndp_ui::theme::FONT_SANS)
            .key_context(SHELL_CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &TogglePlayback, _, _| {
                this.services.core.dispatch(PlayerCommand::Toggle);
            }))
            .on_action(cx.listener(|this, _: &OpenSearch, _, cx| {
                this.services
                    .nav
                    .update(cx, |nav, cx| nav.set_search(true, cx));
            }));

        if signed_out {
            let connect = match &self.connect {
                Some(view) => view.clone(),
                None => {
                    let services = self.services.clone();
                    let view = cx.new(|cx| ConnectView::new(services, window, cx));
                    self.connect = Some(view.clone());
                    view
                }
            };
            return root.bg(t.canvas).child(connect);
        }

        let page = self.page(route, window, cx);
        let sidebar = self.sidebar(route, cx);
        let top_bar = self.top_bar(route, cx);
        let queue = route.shows_queue().then(|| self.queue.clone());

        root.child(
            div().flex().flex_1().min_h_0().child(sidebar).child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .child(top_bar)
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .min_h_0()
                            .overflow_hidden()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .h_full()
                                    .overflow_hidden()
                                    .bg(t.canvas)
                                    .child(page),
                            )
                            .children(queue),
                    ),
            ),
        )
        .child(self.player.clone())
        .children(error.map(|message| {
            let model = self.services.model.clone();
            div()
                .absolute()
                .right(px(18.0))
                .bottom(px(spacing::PLAYER_HEIGHT + 12.0))
                .flex()
                .items_center()
                .gap(px(10.0))
                .max_w(px(420.0))
                .p(px(12.0))
                .bg(t.raised)
                .border_1()
                .border_color(t.danger)
                .rounded(px(radius::CONTROL))
                .text_size(px(font_size::CAPTION))
                .text_color(t.ink)
                .child(div().flex_1().child(message))
                .child(
                    IconButton::new("error-dismiss", "close", "Dismiss")
                        .dimensions(24.0, 24.0)
                        .icon_size(14.0)
                        .on_click(move |_, cx| model.update(cx, |m, cx| m.dismiss_error(cx))),
                )
        }))
        .children(self.search.clone())
        .child(self.services.overlay.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ndp_core::LibraryInfo;

    #[test]
    fn the_load_time_is_shown_in_local_time() {
        use jiff::tz::{TimeZone, offset};
        assert_eq!(
            loaded_time_in("2026-12-05T14:32:07Z", TimeZone::fixed(offset(1))).as_deref(),
            Some("15:32")
        );
        assert_eq!(
            loaded_time_in("2026-12-05T23:30:00Z", TimeZone::fixed(offset(-5))).as_deref(),
            Some("18:30")
        );
        assert_eq!(loaded_time_in("not a time", TimeZone::UTC), None);
    }

    #[test]
    fn load_label_follows_account_and_load() {
        let connected = AccountState::Connected(ndp_core::ConnectedInfo {
            url: "u".into(),
            server_name: "Navidrome".into(),
            server_version: None,
            user: "me".into(),
            capabilities: Default::default(),
        });
        let local = loaded_time("2026-12-05T14:32:07Z").expect("a time");
        assert_eq!(
            load_label(&connected, &LoadStatus::Idle, Some("2026-12-05T14:32:07Z")),
            (format!("Loaded {local}"), true)
        );
        assert_eq!(
            load_label(&connected, &LoadStatus::Idle, None),
            ("Not loaded".into(), true)
        );
        let loading = LoadStatus::Loading {
            phase: "songs".into(),
            done: 40,
            total: Some(120),
        };
        assert_eq!(
            load_label(&connected, &loading, None),
            ("Loading… 40 of 120".into(), true)
        );
        let progress = LoadStatus::Loading {
            phase: "songs".into(),
            done: 7,
            total: None,
        };
        assert_eq!(
            load_label(&connected, &progress, None),
            ("Loading… 7".into(), true)
        );
        let offline = AccountState::Offline {
            url: "u".into(),
            user: "me".into(),
            message: "down".into(),
        };
        assert_eq!(
            load_label(&offline, &LoadStatus::Idle, Some("2026-12-05T14:32:07Z")),
            ("Offline".into(), false)
        );
    }

    #[test]
    fn library_label_names_the_choice() {
        let libs = vec![
            LibraryInfo {
                id: 1,
                name: "Music".into(),
            },
            LibraryInfo {
                id: 2,
                name: "Podcasts".into(),
            },
        ];
        assert_eq!(library_label(&libs, None), "All libraries");
        assert_eq!(library_label(&libs, Some(&[2])), "Podcasts");
        assert_eq!(library_label(&libs, Some(&[1, 2])), "2 libraries");
    }
}
