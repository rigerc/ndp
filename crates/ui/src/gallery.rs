//! The component gallery: every Segue component with sample data from the mockups.

use gpui_kit::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, Render, SharedString,
    StatefulInteractiveElement, Styled, Window, div, img, px,
};

use crate::assets::{LOGO_HORIZONTAL, LOGO_SYMBOL};
use crate::components::{
    ActionButton, AlbumCard, Cover, DeviceRow, Dialog, FilterBar, FilterField, Icon, IconButton,
    Kbd, Panel, PlaylistRow, SelectField, SideLink, StarRating, StatusDot, Swatches, Tabs,
    TrackMeta, Transport, VolumeSlider, WaveSeek,
};
use crate::theme::{Accent, ActiveTokens, Background, FONT_SANS, Look, font_size, weight};

/// The mockups' fictional albums: `(title, artist)`.
pub const ALBUMS: [(&str, &str); 6] = [
    ("Night Ferry", "The Low Tides"),
    ("Paper Planets", "Ines Morrow"),
    ("Slow Weather", "Kestrel"),
    ("Copper Line", "Ada Venn Trio"),
    ("Small Hours", "Oren Field"),
    ("Glass Coast", "Mira Hale"),
];

/// Icons in the Segue set, in the order the gallery shows them.
pub const ICONS: [&str; 31] = [
    "album", "arrow", "back", "camera", "check", "chevron", "close", "clock", "columns", "desktop",
    "down", "filter", "heart", "home", "library", "lyrics", "music", "next", "pause", "phone",
    "play", "plus", "prev", "queue", "repeat", "rules", "search", "shuffle", "star", "volume",
    "wave",
];

/// Gallery state: the host-owned values the stateless components display.
pub struct Gallery {
    playing: bool,
    shuffle: bool,
    repeat: bool,
    loved: bool,
    volume: f32,
    progress: f32,
    rating: u8,
    tab: usize,
    side: usize,
    genre: usize,
    year: usize,
    unplayed: bool,
    dialog: bool,
    accent: Accent,
    background: Background,
}

impl Default for Gallery {
    fn default() -> Self {
        Self {
            playing: true,
            shuffle: false,
            repeat: true,
            loved: true,
            volume: 0.72,
            progress: 0.38,
            rating: 4,
            tab: 0,
            side: 0,
            genre: 0,
            year: 0,
            unplayed: false,
            dialog: false,
            accent: Accent::default(),
            background: Background::default(),
        }
    }
}

impl Gallery {
    /// Install the chosen preset as the active theme and redraw.
    fn apply_look(&self, cx: &mut Context<Self>) {
        let look = Look {
            accent: self.accent,
            background: self.background,
            ..Look::default()
        };
        crate::theme::apply(look.tokens(), cx);
        cx.refresh_windows();
        cx.notify();
    }

    /// A gallery with the mockup's initial values.
    pub fn new() -> Self {
        Self::default()
    }
}

fn section(title: &'static str, cx: &gpui_kit::App, body: impl IntoElement) -> impl IntoElement {
    let t = cx.tokens();
    div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .text_size(px(font_size::LABEL))
                .font_weight(weight::SEMIBOLD)
                .text_color(t.subtle)
                .child(SharedString::from(title.to_uppercase())),
        )
        .child(body)
}

fn row() -> gpui_kit::Div {
    div().flex().flex_wrap().items_center().gap(px(12.0))
}

impl Render for Gallery {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.tokens();
        let this = cx.entity();
        let toggle = |f: fn(&mut Gallery)| {
            let this = this.clone();
            move |_: &mut Window, cx: &mut gpui_kit::App| {
                this.update(cx, |g, cx| {
                    f(g);
                    cx.notify();
                })
            }
        };

        let identity = row()
            .gap(px(24.0))
            .child(img(LOGO_HORIZONTAL).h(px(48.0)).w(px(137.0)))
            .child(img(LOGO_SYMBOL).size(px(44.0)))
            .child(
                div().flex().gap(px(8.0)).children(
                    [
                        t.violet, t.indigo, t.magenta, t.cyan, t.accent, t.surface, t.raised,
                    ]
                    .map(|c| {
                        div()
                            .size(px(36.0))
                            .rounded(px(8.0))
                            .bg(c)
                            .border_1()
                            .border_color(t.line)
                    }),
                ),
            );

        let icons = row().gap(px(6.0)).children(ICONS.map(|name| {
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(4.0))
                .w(px(64.0))
                .text_color(t.muted)
                .child(Icon::new(name).size(px(22.0)))
                .child(div().text_size(px(10.0)).child(name))
        }));

        let buttons = row()
            .child(IconButton::new("g-ib1", "search", "Search"))
            .child(
                IconButton::new("g-ib2", "heart", "Love")
                    .pressed(self.loved)
                    .on_click(toggle(|g| g.loved = !g.loved)),
            )
            .child(IconButton::new("g-ib3", "queue", "Queue").pressed(true))
            .child(
                ActionButton::new("g-ab1", "Play album")
                    .primary()
                    .icon("play"),
            )
            .child(ActionButton::new("g-ab2", "Add to queue").icon("plus"))
            .child(ActionButton::new("g-ab3", "Cancel").subtle());

        let track = row()
            .gap(px(11.0))
            .child(Cover::new("Night Ferry").size(48.0).radius(4.0))
            .child(div().w(px(220.0)).child(TrackMeta::new(
                "Harbour Lights",
                "The Low Tides - Night Ferry",
            )))
            .child(div().w(px(120.0)).child(TrackMeta::new(
                "A very long track title that must truncate with an ellipsis",
                "An equally long secondary line for the same track",
            )));

        let covers = row()
            .gap(px(14.0))
            .children(ALBUMS.map(|(title, _)| Cover::new(title).size(88.0)));

        let player = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(28.0))
            .child(
                Transport::new()
                    .playing(self.playing)
                    .shuffle(self.shuffle)
                    .repeat(self.repeat)
                    .on_toggle_play(toggle(|g| g.playing = !g.playing))
                    .on_shuffle(toggle(|g| g.shuffle = !g.shuffle))
                    .on_repeat(toggle(|g| g.repeat = !g.repeat)),
            )
            .child({
                let this = this.clone();
                VolumeSlider::new("g-volume", self.volume).on_change(move |v, _, cx| {
                    this.update(cx, |g, cx| {
                        g.volume = v;
                        cx.notify();
                    })
                })
            });

        let wave = row()
            .child(
                div()
                    .text_size(px(font_size::SMALL))
                    .text_color(t.muted)
                    .font_family(crate::theme::FONT_MONO)
                    .child("1:38"),
            )
            .child(div().flex_1().min_w(px(240.0)).child({
                let this = this.clone();
                WaveSeek::new("g-wave", "Harbour Lights", self.progress).on_seek(move |f, _, cx| {
                    this.update(cx, |g, cx| {
                        g.progress = f;
                        cx.notify();
                    })
                })
            }))
            .child(
                div()
                    .text_size(px(font_size::SMALL))
                    .text_color(t.muted)
                    .font_family(crate::theme::FONT_MONO)
                    .child("4:17"),
            );

        let albums = row()
            .gap(px(14.0))
            .items_start()
            .children(ALBUMS.iter().enumerate().map(|(i, (title, artist))| {
                div()
                    .w(px(150.0))
                    .child(AlbumCard::new(("g-album", i), *title, *title, *artist))
            }));

        let playlists = div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .w(px(420.0))
            .child(PlaylistRow::new(
                "g-pl1",
                "rules",
                "Unplayed 70s jazz",
                "Jazz · 1970–1979 · never played",
            ))
            .child(PlaylistRow::new(
                "g-pl2",
                "clock",
                "Recently added",
                "Added in the last 30 days",
            ))
            .child(PlaylistRow::new(
                "g-pl3",
                "heart",
                "Forgotten favourites",
                "Loved · last played over a year ago",
            ));

        let filters = {
            let this_change = this.clone();
            let this_toggle = this.clone();
            let this_reset = this.clone();
            FilterBar::new(
                "g-filters",
                vec![
                    FilterField::new(
                        "Genre",
                        ["All genres", "Jazz", "Indie", "Electronic", "Folk"],
                        self.genre,
                    ),
                    FilterField::new("Year", ["Any year", "1970s", "2020s"], self.year),
                ],
            )
            .checkbox("Unplayed only", self.unplayed)
            .on_change(move |(field, option), _, cx| {
                this_change.update(cx, |g, cx| {
                    if field == 0 {
                        g.genre = option
                    } else {
                        g.year = option
                    }
                    cx.notify();
                })
            })
            .on_toggle(move |on, _, cx| {
                this_toggle.update(cx, |g, cx| {
                    g.unplayed = on;
                    cx.notify();
                })
            })
            .on_reset(move |_, cx| {
                this_reset.update(cx, |g, cx| {
                    g.genre = 0;
                    g.year = 0;
                    g.unplayed = false;
                    cx.notify();
                })
            })
        };

        let panels = row().items_start().gap(px(15.0)).child(
            div().w(px(420.0)).child(
                Panel::new()
                    .title("Devices")
                    .child(
                        DeviceRow::new("Pixel 8", "Paired 3 days ago · Android 15")
                            .online(true)
                            .action(ActionButton::new("g-dev1", "Disconnect").subtle()),
                    )
                    .child(
                        DeviceRow::new("Galaxy Tab", "Last seen yesterday")
                            .separator(true)
                            .action(ActionButton::new("g-dev2", "Forget").subtle()),
                    ),
            ),
        );

        let tabs = {
            let this = this.clone();
            Tabs::new("g-tabs", ["All", "Songs", "Albums", "Artists"], self.tab).on_select(
                move |i, _, cx| {
                    this.update(cx, |g, cx| {
                        g.tab = i;
                        cx.notify();
                    })
                },
            )
        };

        let presets = {
            let accents = {
                let this = this.clone();
                Swatches::new(
                    "g-accent",
                    Accent::ALL.map(|a| (a.label(), a.colours().action)),
                    Accent::ALL
                        .iter()
                        .position(|a| *a == self.accent)
                        .unwrap_or(0),
                )
                .on_select(move |i, _, cx| {
                    this.update(cx, |g, cx| {
                        g.accent = Accent::ALL[i];
                        g.apply_look(cx);
                    })
                })
            };
            let backgrounds = {
                let this = this.clone();
                Tabs::new(
                    "g-background",
                    Background::ALL.map(Background::label),
                    Background::ALL
                        .iter()
                        .position(|b| *b == self.background)
                        .unwrap_or(0),
                )
                .on_select(move |i, _, cx| {
                    this.update(cx, |g, cx| {
                        g.background = Background::ALL[i];
                        g.apply_look(cx);
                    })
                })
            };
            div()
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(accents)
                .child(backgrounds)
        };

        let rating = {
            let this = this.clone();
            StarRating::new("g-rating", self.rating).on_rate(move |v, _, cx| {
                this.update(cx, |g, cx| {
                    g.rating = v;
                    cx.notify();
                })
            })
        };

        let side = div().w(px(190.0)).flex().flex_col().gap(px(2.0)).children(
            [
                ("home", "Home"),
                ("library", "Library"),
                ("wave", "Now Playing"),
                ("phone", "Devices"),
            ]
            .into_iter()
            .enumerate()
            .map(|(i, (icon, label))| {
                let this = this.clone();
                SideLink::new(("g-side", i), icon, label)
                    .active(self.side == i)
                    .on_click(move |_, cx| {
                        this.update(cx, |g, cx| {
                            g.side = i;
                            cx.notify();
                        })
                    })
            }),
        );

        let misc = row()
            .gap(px(20.0))
            .child(
                row().gap(px(8.0)).child(StatusDot::new(true)).child(
                    div()
                        .text_size(px(12.0))
                        .text_color(t.muted)
                        .child("Connected"),
                ),
            )
            .child(
                row().gap(px(8.0)).child(StatusDot::new(false)).child(
                    div()
                        .text_size(px(12.0))
                        .text_color(t.muted)
                        .child("Offline"),
                ),
            )
            .child(Kbd::new("Ctrl K"))
            .child(SelectField::new("g-select", ["Newest", "Oldest", "A to Z"], 0).label("Sort by"))
            .child(side);

        let body = div()
            .flex()
            .flex_col()
            .gap(px(28.0))
            .p(px(26.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(font_size::H1))
                            .font_weight(weight::SEMIBOLD)
                            .child("Segue components"),
                    )
                    .child(
                        ActionButton::new("g-open-dialog", "Open dialog")
                            .icon("search")
                            .on_click(toggle(|g| g.dialog = true)),
                    ),
            )
            .child(section("Identity", cx, identity))
            .child(section("Icons", cx, icons))
            .child(section("Buttons", cx, buttons))
            .child(section(
                "Track meta and covers",
                cx,
                div()
                    .flex()
                    .flex_col()
                    .gap(px(14.0))
                    .child(track)
                    .child(covers),
            ))
            .child(section("Transport and volume", cx, player))
            .child(section("Colour presets", cx, presets))
            .child(section("Wave seek", cx, wave))
            .child(section("Album cards", cx, albums))
            .child(section("Playlist rows", cx, playlists))
            .child(section("Filter bar", cx, filters))
            .child(section(
                "Tabs and rating",
                cx,
                div()
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(tabs)
                    .child(rating),
            ))
            .child(section("Panel and devices", cx, panels))
            .child(section("Status, keys, select, side links", cx, misc));

        let dialog = self.dialog.then(|| {
            let this = this.clone();
            let close = {
                let this = this.clone();
                move |_: &mut Window, cx: &mut gpui_kit::App| {
                    this.update(cx, |g, cx| {
                        g.dialog = false;
                        cx.notify();
                    })
                }
            };
            Dialog::new()
                .title("Search your library")
                .on_close(close.clone())
                .child(
                    div()
                        .text_size(px(font_size::BODY))
                        .text_color(t.muted)
                        .child("Dialogs sit over a scrim. Click outside to close."),
                )
                .child(
                    div().flex().justify_end().child(
                        ActionButton::new("g-close", "Close")
                            .primary()
                            .on_click(close),
                    ),
                )
        });

        let _: Option<AnyElement> = None;
        div()
            .relative()
            .size_full()
            .bg(t.canvas)
            .text_color(t.ink)
            .font_family(FONT_SANS)
            .text_size(px(font_size::BASE))
            .child(
                div()
                    .id("gallery-scroll")
                    .size_full()
                    .overflow_y_scroll()
                    .child(body),
            )
            .children(dialog)
    }
}
