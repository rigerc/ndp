use gpui_kit::{
    App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, px,
};

use crate::theme::{ActiveTokens, font_size, weight};

/// A title with a secondary line beneath it. Both truncate with an ellipsis.
#[derive(IntoElement)]
pub struct TrackMeta {
    title: SharedString,
    secondary: SharedString,
}

impl TrackMeta {
    /// A title line and a secondary line (usually "artist - album").
    pub fn new(title: impl Into<SharedString>, secondary: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            secondary: secondary.into(),
        }
    }
}

impl RenderOnce for TrackMeta {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.tokens();
        div()
            .flex()
            .flex_col()
            .min_w_0()
            .child(
                div()
                    .truncate()
                    .text_color(t.ink)
                    .text_size(px(font_size::BODY))
                    .font_weight(weight::SEMIBOLD)
                    .child(self.title),
            )
            .child(
                div()
                    .truncate()
                    .mt(px(2.0))
                    .text_color(t.muted)
                    .text_size(px(font_size::SMALL))
                    .child(self.secondary),
            )
    }
}
