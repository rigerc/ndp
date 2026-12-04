use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, px,
};

use crate::theme::{ActiveTokens, FONT_MONO, font_size, weight};

/// A small uppercase caption such as `LIBRARY` or `NOW PLAYING`.
#[derive(IntoElement)]
pub struct CapsLabel {
    text: SharedString,
    accent: bool,
}

impl CapsLabel {
    /// A caption. It is upper-cased for display.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            accent: false,
        }
    }

    /// Draw in the accent colour instead of the tertiary text colour.
    pub fn accent(mut self, accent: bool) -> Self {
        self.accent = accent;
        self
    }
}

impl RenderOnce for CapsLabel {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.tokens();
        div()
            .text_size(px(font_size::LABEL))
            .font_weight(weight::SEMIBOLD)
            .text_color(if self.accent { t.accent } else { t.subtle })
            .child(self.text.to_uppercase())
    }
}

/// A page heading with an optional right-aligned count or quality readout.
#[derive(IntoElement)]
pub struct PageTitle {
    title: SharedString,
    readout: Option<SharedString>,
    trailing: Option<AnyElement>,
}

impl PageTitle {
    /// A heading.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            readout: None,
            trailing: None,
        }
    }

    /// A monospace readout on the right, such as `128 albums`.
    pub fn readout(mut self, readout: impl Into<SharedString>) -> Self {
        self.readout = Some(readout.into());
        self
    }

    /// Any element on the right, after the readout.
    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing = Some(element.into_any_element());
        self
    }
}

impl RenderOnce for PageTitle {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.tokens();
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.0))
            .min_h(px(42.0))
            .mb(px(15.0))
            .child(
                div()
                    .truncate()
                    .text_size(px(font_size::H1))
                    .font_weight(weight::SEMIBOLD)
                    .text_color(t.ink)
                    .child(self.title),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .when_some(self.readout, |el, readout| {
                        el.child(
                            div()
                                .whitespace_nowrap()
                                .text_size(px(font_size::SMALL))
                                .font_family(FONT_MONO)
                                .text_color(t.muted)
                                .child(readout),
                        )
                    })
                    .children(self.trailing),
            )
    }
}

/// A section heading with an optional trailing element (a link or button).
#[derive(IntoElement)]
pub struct SectionTitle {
    title: SharedString,
    trailing: Option<AnyElement>,
}

impl SectionTitle {
    /// A heading.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            trailing: None,
        }
    }

    /// An element on the right.
    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing = Some(element.into_any_element());
        self
    }
}

impl RenderOnce for SectionTitle {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.tokens();
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.0))
            .mb(px(10.0))
            .child(
                div()
                    .text_size(px(font_size::H2))
                    .font_weight(weight::SEMIBOLD)
                    .text_color(t.ink)
                    .child(self.title),
            )
            .children(self.trailing)
    }
}

/// A muted one-line note for empty lists.
#[derive(IntoElement)]
pub struct EmptyNote {
    text: SharedString,
}

impl EmptyNote {
    /// A note, such as "The queue is empty."
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self { text: text.into() }
    }
}

impl RenderOnce for EmptyNote {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.tokens();
        div()
            .py(px(18.0))
            .text_size(px(font_size::BODY))
            .text_color(t.muted)
            .child(self.text)
    }
}
