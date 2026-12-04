use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{
    App, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px,
};

use super::{Handler, Icon, handler};
use crate::theme::{ActiveTokens, font_size, radius, spacing, weight};

/// A square icon button with a pressed state and a tooltip.
#[derive(IntoElement)]
pub struct IconButton {
    id: ElementId,
    icon: SharedString,
    label: SharedString,
    pressed: bool,
    size: (f32, f32),
    icon_size: f32,
    on_click: Option<Handler>,
}

impl IconButton {
    /// A button showing `icon`; `label` is the tooltip and accessible name.
    pub fn new(
        id: impl Into<ElementId>,
        icon: impl Into<SharedString>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            icon: icon.into(),
            label: label.into(),
            pressed: false,
            size: (spacing::CONTROL_HEIGHT, spacing::CONTROL_HEIGHT),
            icon_size: 20.0,
            on_click: None,
        }
    }

    /// Whether the button is toggled on (shown in the accent colour).
    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = pressed;
        self
    }

    /// Width and height in pixels. Defaults to 36 by 36.
    pub fn dimensions(mut self, width: f32, height: f32) -> Self {
        self.size = (width, height);
        self
    }

    /// Glyph size in pixels. Defaults to 20.
    pub fn icon_size(mut self, size: f32) -> Self {
        self.icon_size = size;
        self
    }

    /// Called when the button is clicked.
    pub fn on_click(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(handler(f));
        self
    }
}

impl RenderOnce for IconButton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.tokens();
        let color = if self.pressed { t.accent } else { t.muted };
        let label = self.label.clone();
        div()
            .id(self.id)
            .flex()
            .items_center()
            .justify_center()
            .flex_none()
            .w(px(self.size.0))
            .h(px(self.size.1))
            .rounded(px(radius::CONTROL))
            .text_color(color)
            .cursor_pointer()
            .hover(move |s| s.bg(t.accent_surface).text_color(t.ink))
            .active(|s| s.opacity(0.8))
            .tooltip(move |window, cx| Tooltip::new(label.clone()).build(window, cx))
            .when_some(self.on_click, |el, on_click| {
                el.on_click(move |_, window, cx| on_click(window, cx))
            })
            .child(Icon::new(self.icon).size(px(self.icon_size)).color(color))
    }
}

/// Visual weight of an [`ActionButton`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ActionVariant {
    /// Filled with the accent colour.
    Primary,
    /// Raised surface with a control border.
    #[default]
    Default,
    /// No fill and no border.
    Subtle,
}

/// A text button with an optional leading icon.
#[derive(IntoElement)]
pub struct ActionButton {
    id: ElementId,
    label: SharedString,
    variant: ActionVariant,
    icon: Option<SharedString>,
    on_click: Option<Handler>,
}

impl ActionButton {
    /// A button called `label`.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            variant: ActionVariant::Default,
            icon: None,
            on_click: None,
        }
    }

    /// Choose the variant.
    pub fn variant(mut self, variant: ActionVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Shorthand for the primary variant.
    pub fn primary(self) -> Self {
        self.variant(ActionVariant::Primary)
    }

    /// Shorthand for the subtle variant.
    pub fn subtle(self) -> Self {
        self.variant(ActionVariant::Subtle)
    }

    /// Add a leading icon.
    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Called when the button is clicked.
    pub fn on_click(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(handler(f));
        self
    }
}

impl RenderOnce for ActionButton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.tokens();
        let clear = gpui_kit::transparent_black();
        let (bg, fg, border, font_weight) = match self.variant {
            ActionVariant::Primary => (t.accent, t.accent_ink, t.accent, weight::BOLD),
            ActionVariant::Default => (t.raised, t.ink, t.control_line, weight::SEMIBOLD),
            ActionVariant::Subtle => (clear, t.muted, clear, weight::SEMIBOLD),
        };
        let variant = self.variant;
        div()
            .id(self.id)
            .flex()
            .items_center()
            .justify_center()
            .gap(px(spacing::SM))
            .flex_none()
            .min_h(px(spacing::CONTROL_HEIGHT))
            .px(px(spacing::MD))
            .py(px(6.0))
            .rounded(px(radius::CONTROL))
            .border_1()
            .border_color(border)
            .bg(bg)
            .text_color(fg)
            .text_size(px(font_size::BODY))
            .font_weight(font_weight)
            .whitespace_nowrap()
            .cursor_pointer()
            .hover(move |s| match variant {
                ActionVariant::Primary => s.bg(t.accent_hover),
                _ => s.bg(t.accent_surface).text_color(t.ink),
            })
            .active(|s| s.opacity(0.85))
            .when_some(self.on_click, |el, on_click| {
                el.on_click(move |_, window, cx| on_click(window, cx))
            })
            .when_some(self.icon, |el, icon| {
                el.child(Icon::new(icon).size(px(18.0)).color(fg))
            })
            .child(self.label)
    }
}
