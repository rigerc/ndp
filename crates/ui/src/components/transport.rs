use gpui_kit::prelude::*;
use gpui_kit::{App, IntoElement, ParentElement, RenderOnce, Styled, Window, div, px};

use super::{Handler, Icon, IconButton, handler};
use crate::theme::{ActiveTokens, spacing};

/// Shuffle, previous, play/pause, next, repeat.
#[derive(IntoElement, Default)]
pub struct Transport {
    playing: bool,
    shuffle: bool,
    repeat: bool,
    on_shuffle: Option<Handler>,
    on_prev: Option<Handler>,
    on_toggle_play: Option<Handler>,
    on_next: Option<Handler>,
    on_repeat: Option<Handler>,
}

macro_rules! callback {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        pub fn $name(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
            self.$name = Some(handler(f));
            self
        }
    };
}

impl Transport {
    /// A paused transport with shuffle and repeat off.
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether audio is playing (shows the pause glyph).
    pub fn playing(mut self, playing: bool) -> Self {
        self.playing = playing;
        self
    }

    /// Whether shuffle is on.
    pub fn shuffle(mut self, on: bool) -> Self {
        self.shuffle = on;
        self
    }

    /// Whether repeat is on.
    pub fn repeat(mut self, on: bool) -> Self {
        self.repeat = on;
        self
    }

    callback!(
        /// Shuffle was clicked.
        on_shuffle
    );
    callback!(
        /// Previous was clicked.
        on_prev
    );
    callback!(
        /// Play/pause was clicked.
        on_toggle_play
    );
    callback!(
        /// Next was clicked.
        on_next
    );
    callback!(
        /// Repeat was clicked.
        on_repeat
    );
}

impl RenderOnce for Transport {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.tokens();
        let label = if self.playing { "Pause" } else { "Play" };
        let glyph = if self.playing { "pause" } else { "play" };
        let toggle = self.on_toggle_play;
        let play = div()
            .id("transport-play")
            .flex()
            .items_center()
            .justify_center()
            .size(px(42.0))
            .rounded_full()
            .bg(t.accent)
            .text_color(t.accent_ink)
            .cursor_pointer()
            .hover(move |s| s.bg(t.accent_hover))
            .active(|s| s.opacity(0.85))
            .tooltip(move |window, cx| {
                gpui_kit::component::tooltip::Tooltip::new(label).build(window, cx)
            })
            .when_some(toggle, |el, on| el.on_click(move |_, w, cx| on(w, cx)))
            .child(Icon::new(glyph).size(px(21.0)).color(t.accent_ink));

        let button = |id: &'static str,
                      icon: &'static str,
                      label: &'static str,
                      pressed,
                      on: Option<Handler>| {
            let mut b = IconButton::new(id, icon, label).pressed(pressed);
            if let Some(on) = on {
                b = b.on_click(move |w, cx| on(w, cx));
            }
            b
        };

        div()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(spacing::XXS + 1.0))
            .child(button(
                "transport-shuffle",
                "shuffle",
                "Shuffle",
                self.shuffle,
                self.on_shuffle,
            ))
            .child(button(
                "transport-prev",
                "prev",
                "Previous track",
                false,
                self.on_prev,
            ))
            .child(play)
            .child(button(
                "transport-next",
                "next",
                "Next track",
                false,
                self.on_next,
            ))
            .child(button(
                "transport-repeat",
                "repeat",
                "Repeat",
                self.repeat,
                self.on_repeat,
            ))
    }
}
