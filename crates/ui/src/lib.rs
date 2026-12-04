//! Shared desktop views and components for Segue.
//!
//! - [`theme`]: design tokens, applied to the gpui-component theme by [`init`].
//! - [`assets`]: bundled Inter fonts, logos and icons, layered over gpui-kit's assets.
//! - [`components`]: stateless Segue components.
//! - [`generate`]: pure seeded generators for waveforms and placeholder covers.
//! - [`gallery`]: a window that shows every component.

pub mod assets;
pub mod components;
pub mod gallery;
pub mod generate;
pub mod theme;

use gpui_kit::{App, Context, IntoElement, Render, Styled, Window, div};

use crate::theme::{ActiveTokens, FONT_SANS, Tokens};

/// Register fonts and apply the Segue theme. Call after `gpui_kit::init`.
pub fn init(cx: &mut App) {
    assets::register_fonts(cx);
    theme::apply(Tokens::dark(), cx);
    components::init(cx);
}

/// The desktop window root. The shell is built in a later package.
pub struct Desktop;

impl Render for Desktop {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.tokens();
        div()
            .size_full()
            .bg(t.canvas)
            .text_color(t.ink)
            .font_family(FONT_SANS)
    }
}
