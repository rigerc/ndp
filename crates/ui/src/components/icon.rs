use gpui_kit::{App, Hsla, IntoElement, Pixels, RenderOnce, SharedString, Styled, Window, px, svg};

use crate::assets::icon_path;
use crate::theme::ActiveTokens;

/// A Segue icon: a 24x24 stroked glyph tinted with the current text colour.
#[derive(IntoElement)]
pub struct Icon {
    name: SharedString,
    size: Pixels,
    color: Option<Hsla>,
}

impl Icon {
    /// The icon called `name`, such as `"play"`. See `assets/icons` for the set.
    pub fn new(name: impl AsRef<str>) -> Self {
        Self {
            name: icon_path(name.as_ref()),
            size: px(20.0),
            color: None,
        }
    }

    /// Square size in pixels. Defaults to 20.
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = size.into();
        self
    }

    /// Override the colour. The default is the primary text colour.
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
}

impl RenderOnce for Icon {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        // An SVG does not inherit its parent's text colour, so the default is explicit.
        let color = self.color.unwrap_or_else(|| cx.tokens().ink);
        svg()
            .path(self.name)
            .size(self.size)
            .flex_none()
            .text_color(color)
    }
}
