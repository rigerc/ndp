use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};

use super::{Handler, Icon, ValueHandler, handler, value_handler};
use crate::theme::{ActiveTokens, FONT_MONO, font_size, radius, spacing, weight};

/// A small coloured dot: green when online, muted otherwise.
#[derive(IntoElement)]
pub struct StatusDot {
    online: bool,
}

impl StatusDot {
    /// A dot for an online or offline state.
    pub fn new(online: bool) -> Self {
        Self { online }
    }
}

impl RenderOnce for StatusDot {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.tokens();
        div()
            .flex_none()
            .size(px(7.0))
            .rounded_full()
            .bg(if self.online { t.green } else { t.control_line })
    }
}

/// A keyboard shortcut chip.
#[derive(IntoElement)]
pub struct Kbd {
    keys: SharedString,
}

impl Kbd {
    /// A chip showing `keys`, such as `Ctrl K`.
    pub fn new(keys: impl Into<SharedString>) -> Self {
        Self { keys: keys.into() }
    }
}

impl RenderOnce for Kbd {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.tokens();
        div()
            .flex_none()
            .px(px(5.0))
            .py(px(2.0))
            .border_1()
            .border_color(t.line)
            .rounded(px(radius::XS))
            .text_color(t.muted)
            .text_size(px(font_size::SMALL))
            .font_family(FONT_MONO)
            .child(self.keys)
    }
}

/// A raised container with an optional heading.
#[derive(IntoElement)]
pub struct Panel {
    title: Option<SharedString>,
    children: Vec<AnyElement>,
}

impl Panel {
    /// An empty panel.
    pub fn new() -> Self {
        Self {
            title: None,
            children: Vec::new(),
        }
    }

    /// A heading shown above the content.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }
}

impl Default for Panel {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for Panel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Panel {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.tokens();
        div()
            .flex()
            .flex_col()
            .min_w_0()
            .p(px(22.0))
            .bg(t.surface)
            .border_1()
            .border_color(t.line)
            .rounded(px(radius::PANEL))
            .when_some(self.title, |el, title| {
                el.child(
                    div()
                        .mb(px(spacing::SM))
                        .text_size(px(font_size::H2))
                        .font_weight(weight::SEMIBOLD)
                        .text_color(t.ink)
                        .child(title),
                )
            })
            .children(self.children)
    }
}

/// A row of round colour swatches where exactly one is selected.
#[derive(IntoElement)]
pub struct Swatches {
    id: ElementId,
    items: Vec<(SharedString, u32)>,
    selected: usize,
    on_select: Option<ValueHandler<usize>>,
}

impl Swatches {
    /// Swatches for `(label, 0xRRGGBB)` items with `selected` marked.
    pub fn new(
        id: impl Into<ElementId>,
        items: impl IntoIterator<Item = (impl Into<SharedString>, u32)>,
        selected: usize,
    ) -> Self {
        Self {
            id: id.into(),
            items: items.into_iter().map(|(l, c)| (l.into(), c)).collect(),
            selected,
            on_select: None,
        }
    }

    /// Called with the index of the clicked swatch.
    pub fn on_select(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(value_handler(f));
        self
    }
}

impl RenderOnce for Swatches {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.tokens();
        let id = self.id;
        let selected_label = self.items.get(self.selected).map(|(l, _)| l.clone());
        div()
            .flex()
            .items_center()
            .gap(px(10.0))
            .children(
                self.items
                    .into_iter()
                    .enumerate()
                    .map(|(index, (_label, hex))| {
                        let on_select = self.on_select.clone();
                        let chosen = index == self.selected;
                        div()
                            .id(ElementId::NamedInteger(
                                format!("{id}-swatch").into(),
                                index as u64,
                            ))
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(32.0))
                            .rounded_full()
                            .border_2()
                            .border_color(if chosen {
                                t.ink
                            } else {
                                gpui_kit::transparent_black()
                            })
                            .cursor_pointer()
                            .when(!chosen, |el| {
                                el.hover(move |s| s.border_color(t.control_line))
                            })
                            .when_some(on_select, |el, on| {
                                el.on_click(move |_, w, cx| on(index, w, cx))
                            })
                            .child(div().size(px(22.0)).rounded_full().bg(gpui_kit::rgb(hex)))
                    }),
            )
            .children(selected_label.map(|label| {
                div()
                    .ml(px(4.0))
                    .text_size(px(font_size::CAPTION))
                    .text_color(t.muted)
                    .child(label)
            }))
    }
}

/// A pill group where exactly one tab is pressed.
#[derive(IntoElement)]
pub struct Tabs {
    id: ElementId,
    labels: Vec<SharedString>,
    selected: usize,
    on_select: Option<ValueHandler<usize>>,
}

impl Tabs {
    /// Tabs labelled `labels` with `selected` pressed.
    pub fn new(
        id: impl Into<ElementId>,
        labels: impl IntoIterator<Item = impl Into<SharedString>>,
        selected: usize,
    ) -> Self {
        Self {
            id: id.into(),
            labels: labels.into_iter().map(Into::into).collect(),
            selected,
            on_select: None,
        }
    }

    /// Called with the index of the clicked tab.
    pub fn on_select(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(value_handler(f));
        self
    }
}

impl RenderOnce for Tabs {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.tokens();
        let id = self.id;
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(6.0))
            .children(self.labels.into_iter().enumerate().map(|(index, label)| {
                let pressed = index == self.selected;
                let on_select = self.on_select.clone();
                div()
                    .id(ElementId::NamedInteger(
                        format!("{id}-tab").into(),
                        index as u64,
                    ))
                    .flex()
                    .items_center()
                    .min_h(px(35.0))
                    .px(px(10.0))
                    .py(px(4.0))
                    .rounded(px(radius::CONTROL))
                    .border_1()
                    .text_size(px(font_size::CAPTION))
                    .cursor_pointer()
                    .map(|el| {
                        if pressed {
                            el.bg(t.accent_surface)
                                .text_color(t.accent)
                                .border_color(t.accent)
                                .font_weight(weight::SEMIBOLD)
                        } else {
                            el.text_color(t.muted)
                                .border_color(t.control_line)
                                .hover(move |s| s.bg(t.raised))
                        }
                    })
                    .when_some(on_select, |el, on| {
                        el.on_click(move |_, w, cx| on(index, w, cx))
                    })
                    .child(label)
            }))
    }
}

/// A one-to-five star rating. Clicking a star reports its value.
#[derive(IntoElement)]
pub struct StarRating {
    id: ElementId,
    value: u8,
    on_rate: Option<ValueHandler<u8>>,
}

impl StarRating {
    /// A rating of `value` (0 for unrated, 1 to 5).
    pub fn new(id: impl Into<ElementId>, value: u8) -> Self {
        Self {
            id: id.into(),
            value: value.min(5),
            on_rate: None,
        }
    }

    /// Called with the clicked star (1 to 5).
    pub fn on_rate(mut self, f: impl Fn(u8, &mut Window, &mut App) + 'static) -> Self {
        self.on_rate = Some(value_handler(f));
        self
    }
}

impl RenderOnce for StarRating {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.tokens();
        let id = self.id;
        div().flex().gap(px(2.0)).children((1..=5u8).map(|star| {
            let rated = star <= self.value;
            let on_rate = self.on_rate.clone();
            div()
                .id(ElementId::NamedInteger(
                    format!("{id}-star").into(),
                    u64::from(star),
                ))
                .flex()
                .items_center()
                .justify_center()
                .w(px(26.0))
                .h(px(34.0))
                .cursor_pointer()
                .text_color(if rated { t.accent } else { t.subtle })
                .hover(move |s| s.text_color(t.accent))
                .when_some(on_rate, |el, on| {
                    el.on_click(move |_, w, cx| on(star, w, cx))
                })
                .child(Icon::new("star").size(px(19.0)).color(if rated {
                    t.accent
                } else {
                    t.subtle
                }))
        }))
    }
}

/// A sidebar navigation link.
#[derive(IntoElement)]
pub struct SideLink {
    id: ElementId,
    icon: SharedString,
    label: SharedString,
    active: bool,
    small: bool,
    on_click: Option<Handler>,
}

impl SideLink {
    /// A link with an icon and label.
    pub fn new(
        id: impl Into<ElementId>,
        icon: impl Into<SharedString>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            icon: icon.into(),
            label: label.into(),
            active: false,
            small: false,
            on_click: None,
        }
    }

    /// Whether this is the current page.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Use the compact 12px text size (playlist links).
    pub fn small(mut self, small: bool) -> Self {
        self.small = small;
        self
    }

    /// Called when the link is clicked.
    pub fn on_click(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(handler(f));
        self
    }
}

impl RenderOnce for SideLink {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.tokens();
        div()
            .id(self.id)
            .relative()
            .flex()
            .items_center()
            .gap(px(11.0))
            .w_full()
            .min_h(px(40.0))
            .px(px(9.0))
            .rounded(px(radius::MD))
            .whitespace_nowrap()
            .cursor_pointer()
            .text_size(px(if self.small {
                font_size::CAPTION
            } else {
                font_size::BODY
            }))
            .map(|el| {
                if self.active {
                    el.bg(t.raised).text_color(t.ink)
                } else {
                    el.text_color(t.muted)
                        .hover(move |s| s.bg(t.raised).text_color(t.ink))
                }
            })
            .when(self.active, |el| {
                el.child(
                    div()
                        .absolute()
                        .left_0()
                        .top(px(9.0))
                        .bottom(px(9.0))
                        .w(px(2.0))
                        .bg(t.accent),
                )
            })
            .when_some(self.on_click, |el, on| {
                el.on_click(move |_, w, cx| on(w, cx))
            })
            .child(Icon::new(self.icon).size(px(20.0)).color(if self.active {
                t.accent
            } else {
                t.muted
            }))
            .child(div().truncate().child(self.label))
    }
}
