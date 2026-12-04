use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement, IntoElement, MouseButton, ParentElement,
    Pixels, Point, RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};

use super::{Cover, Handler, Icon, StatusDot, TrackMeta, ValueHandler, handler, value_handler};
use crate::theme::{ActiveTokens, font_size, radius, spacing, weight};

/// An album tile: cover, title, artist. The parent decides the width.
#[derive(IntoElement)]
pub struct AlbumCard {
    id: ElementId,
    seed: SharedString,
    title: SharedString,
    artist: SharedString,
    cover: Option<std::path::PathBuf>,
    on_click: Option<Handler>,
    on_context_menu: Option<ValueHandler<Point<Pixels>>>,
}

impl AlbumCard {
    /// A card for the album `seed` (id) with its `title` and `artist`.
    pub fn new(
        id: impl Into<ElementId>,
        seed: impl Into<SharedString>,
        title: impl Into<SharedString>,
        artist: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            seed: seed.into(),
            title: title.into(),
            artist: artist.into(),
            cover: None,
            on_click: None,
            on_context_menu: None,
        }
    }

    /// Called with the window position when the card is right-clicked.
    pub fn on_context_menu(
        mut self,
        f: impl Fn(Point<Pixels>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_context_menu = Some(value_handler(f));
        self
    }

    /// Use the image at `path` instead of the placeholder.
    pub fn cover_path(mut self, path: impl Into<std::path::PathBuf>) -> Self {
        self.cover = Some(path.into());
        self
    }

    /// Called when the card is clicked.
    pub fn on_click(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(handler(f));
        self
    }
}

impl RenderOnce for AlbumCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut cover = Cover::new(self.seed).radius(radius::SM);
        if let Some(path) = self.cover {
            cover = cover.path(path);
        }
        div()
            .id(self.id)
            .flex()
            .flex_col()
            .gap(px(spacing::SM))
            .min_w_0()
            .pb(px(4.0))
            .cursor_pointer()
            .hover(|s| s.opacity(0.92))
            .when_some(self.on_click, |el, on| {
                el.on_click(move |_, w, cx| on(w, cx))
            })
            .when_some(self.on_context_menu, |el, on| {
                el.on_mouse_down(MouseButton::Right, move |event, w, cx| {
                    on(event.position, w, cx)
                })
            })
            .child(cover)
            .child(TrackMeta::new(self.title, self.artist))
    }
}

/// A smart-playlist row: tinted icon tile, title, description, chevron.
#[derive(IntoElement)]
pub struct PlaylistRow {
    id: ElementId,
    icon: SharedString,
    title: SharedString,
    description: SharedString,
    on_click: Option<Handler>,
}

impl PlaylistRow {
    /// A row with a leading `icon`.
    pub fn new(
        id: impl Into<ElementId>,
        icon: impl Into<SharedString>,
        title: impl Into<SharedString>,
        description: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            icon: icon.into(),
            title: title.into(),
            description: description.into(),
            on_click: None,
        }
    }

    /// Called when the row is clicked.
    pub fn on_click(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(handler(f));
        self
    }
}

impl RenderOnce for PlaylistRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.tokens();
        div()
            .id(self.id)
            .flex()
            .items_center()
            .gap(px(10.0))
            .w_full()
            .min_w_0()
            .min_h(px(57.0))
            .px(px(9.0))
            .py(px(7.0))
            .border_1()
            .border_color(t.line)
            .rounded(px(radius::CONTROL))
            .bg(t.surface)
            .cursor_pointer()
            .hover(move |s| s.bg(t.raised))
            .when_some(self.on_click, |el, on| {
                el.on_click(move |_, w, cx| on(w, cx))
            })
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(px(34.0))
                    .rounded(px(radius::MD))
                    .bg(t.accent_surface)
                    .text_color(t.accent)
                    .child(Icon::new(self.icon).size(px(20.0)).color(t.accent)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(TrackMeta::new(self.title, self.description)),
            )
            .child(Icon::new("chevron").size(px(20.0)).color(t.muted))
    }
}

/// A paired device: name, detail line, online dot, and an optional trailing action.
#[derive(IntoElement)]
pub struct DeviceRow {
    name: SharedString,
    detail: SharedString,
    online: bool,
    separator: bool,
    action: Option<AnyElement>,
}

impl DeviceRow {
    /// A device row.
    pub fn new(name: impl Into<SharedString>, detail: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            detail: detail.into(),
            online: false,
            separator: false,
            action: None,
        }
    }

    /// Whether the device is connected.
    pub fn online(mut self, online: bool) -> Self {
        self.online = online;
        self
    }

    /// Draw a hairline above the row (for every row after the first).
    pub fn separator(mut self, separator: bool) -> Self {
        self.separator = separator;
        self
    }

    /// A trailing control such as a button.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }
}

impl RenderOnce for DeviceRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.tokens();
        div()
            .flex()
            .items_center()
            .gap(px(10.0))
            .min_h(px(62.0))
            .w_full()
            .when(self.separator, |el| el.border_t_1().border_color(t.line))
            .child(StatusDot::new(self.online))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .text_size(px(font_size::BODY))
                            .font_weight(weight::SEMIBOLD)
                            .text_color(t.ink)
                            .child(self.name),
                    )
                    .child(
                        div()
                            .mt(px(3.0))
                            .text_size(px(font_size::SMALL))
                            .text_color(t.muted)
                            .child(self.detail),
                    ),
            )
            .children(self.action)
    }
}
