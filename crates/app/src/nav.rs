//! Which page is showing.

use gpui_kit::{Context, EventEmitter};

/// A page of the main area.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Route {
    /// Featured album, recently added, playlists.
    #[default]
    Home,
    /// All albums.
    Albums,
    /// All songs.
    Songs,
    /// The playing song with lyrics.
    NowPlaying,
    /// One regular playlist; [`Nav::target`] is its id.
    Playlist,
    /// The smart playlist editor; [`Nav::target`] is the playlist id, or `None` for a new one.
    Editor,
    /// Account, libraries, playback.
    Settings,
    /// Phone remote: pairing and paired devices.
    Remote,
}

impl Route {
    /// The page title, also used by the breadcrumb.
    pub fn title(self) -> &'static str {
        match self {
            Self::Home => "Home",
            Self::Albums => "Albums",
            Self::Songs => "Songs",
            Self::NowPlaying => "Now Playing",
            Self::Playlist => "Playlist",
            Self::Editor => "Smart playlist",
            Self::Settings => "Settings",
            Self::Remote => "Phone remote",
        }
    }

    /// Whether the queue panel is shown beside the page.
    pub fn shows_queue(self) -> bool {
        matches!(self, Self::Home | Self::NowPlaying)
    }
}

/// Navigation state shared by the shell and the views.
#[derive(Default)]
pub struct Nav {
    route: Route,
    target: Option<String>,
    search_open: bool,
}

/// Emitted when the route, its target or the search palette changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavEvent {
    /// The page changed.
    Route(Route),
    /// The search palette opened or closed.
    Search(bool),
}

impl EventEmitter<NavEvent> for Nav {}

impl Nav {
    /// The current page.
    pub fn route(&self) -> Route {
        self.route
    }

    /// Whether the search palette is open.
    pub fn search_open(&self) -> bool {
        self.search_open
    }

    /// The playlist a [`Route::Playlist`] or [`Route::Editor`] page shows.
    pub fn target(&self) -> Option<&str> {
        self.target.as_deref()
    }

    /// Go to `route`.
    pub fn go(&mut self, route: Route, cx: &mut Context<Self>) {
        if self.route != route {
            self.route = route;
            self.target = None;
            cx.emit(NavEvent::Route(route));
            cx.notify();
        }
    }

    /// Open `route` for the playlist `target` (`None` for a new smart playlist). Unlike
    /// [`Nav::go`] this always emits [`NavEvent::Route`], so a page that is already
    /// showing loads the new target.
    pub fn open(&mut self, route: Route, target: Option<String>, cx: &mut Context<Self>) {
        self.route = route;
        self.target = target;
        cx.emit(NavEvent::Route(route));
        cx.notify();
    }

    /// Open or close the search palette.
    pub fn set_search(&mut self, open: bool, cx: &mut Context<Self>) {
        if self.search_open != open {
            self.search_open = open;
            cx.emit(NavEvent::Search(open));
            cx.notify();
        }
    }
}
