//! Shared desktop views and components.

use gpui_kit::{Context, IntoElement, Render, Styled, Window, div};

pub struct Desktop;

impl Render for Desktop {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full()
    }
}
