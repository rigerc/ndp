use std::path::PathBuf;

use gpui_kit::prelude::*;
use gpui_kit::{
    App, IntoElement, ObjectFit, ParentElement, RenderOnce, SharedString, Styled, StyledImage,
    Window, div, hsla, img, linear_color_stop, linear_gradient, px,
};

use crate::generate::cover_spec;
use crate::theme::radius;

/// Album art: an image file, or a gradient generated from `seed` when there is none.
#[derive(IntoElement)]
pub struct Cover {
    seed: SharedString,
    path: Option<PathBuf>,
    size: Option<f32>,
    radius: f32,
}

impl Cover {
    /// A cover seeded by `seed` (an album id or title). Fills the width of its parent
    /// as a square unless [`Cover::size`] is set.
    pub fn new(seed: impl Into<SharedString>) -> Self {
        Self {
            seed: seed.into(),
            path: None,
            size: None,
            radius: radius::SM,
        }
    }

    /// Show the image at `path` instead of the generated placeholder.
    pub fn path(mut self, path: impl Into<PathBuf>) -> Self {
        self.path = Some(path.into());
        self
    }

    /// Fixed square size in pixels.
    pub fn size(mut self, size: f32) -> Self {
        self.size = Some(size);
        self
    }

    /// Corner radius in pixels.
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }
}

impl RenderOnce for Cover {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let spec = cover_spec(&self.seed);
        let from = hsla(spec.hue_a, spec.saturation, spec.light_a, 1.0);
        let to = hsla(spec.hue_b, spec.saturation, spec.light_b, 1.0);
        let base = div()
            .flex_none()
            .overflow_hidden()
            .rounded(px(self.radius))
            .bg(linear_gradient(
                spec.angle,
                linear_color_stop(from, 0.0),
                linear_color_stop(to, 1.0),
            ))
            .map(|el| match self.size {
                Some(size) => el.size(px(size)),
                None => el.w_full().aspect_square(),
            });
        match self.path {
            Some(path) => base.child(img(path).size_full().object_fit(ObjectFit::Cover)),
            None => base,
        }
    }
}
