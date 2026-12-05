use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{
    App, Bounds, CursorStyle, DispatchPhase, ElementId, InteractiveElement, IntoElement,
    MouseButton, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, RenderOnce, SharedString,
    StatefulInteractiveElement, Styled, Window, canvas, div, px, relative,
};

use super::{ValueHandler, value_handler};
use crate::generate::wave_bars;
use crate::theme::{ActiveTokens, font_size, radius};

/// Where `x` falls between `left` and `left + width`, clamped to `0.0..=1.0`.
pub fn fraction_in(left: f32, width: f32, x: f32) -> f32 {
    if width <= 0.0 {
        return 0.0;
    }
    ((x - left) / width).clamp(0.0, 1.0)
}

/// Shared state of one seekable element: its last painted bounds and whether a drag
/// that started on it is still in progress.
#[derive(Clone, Default)]
struct DragCell {
    bounds: Rc<Cell<Bounds<Pixels>>>,
    dragging: Rc<Cell<bool>>,
}

impl DragCell {
    fn fraction(&self, x: Pixels) -> f32 {
        let b = self.bounds.get();
        fraction_in(f32::from(b.left()), f32::from(b.size.width), f32::from(x))
    }
}

/// Wire click and drag on `el` to report the pointer position as a fraction of its width.
///
/// A drag keeps tracking the pointer while the button is held, even outside the element
/// or the window: after a press, window-level mouse listeners are registered until the
/// button is released. `on_change` fires for the press and every move; `on_commit` fires
/// once on release with the final fraction.
fn seekable<E: InteractiveElement + StatefulInteractiveElement + ParentElement + Styled>(
    el: E,
    id: &ElementId,
    on_change: Option<ValueHandler<f32>>,
    on_commit: Option<ValueHandler<f32>>,
    window: &mut Window,
    cx: &mut App,
) -> E {
    let cell = window
        .use_keyed_state(id.clone(), cx, |_, _| DragCell::default())
        .read(cx)
        .clone();
    let tracker = {
        let cell = cell.clone();
        let on_change = on_change.clone();
        let on_commit = on_commit.clone();
        canvas(
            {
                let cell = cell.clone();
                move |bounds, _, _| cell.bounds.set(bounds)
            },
            move |_, _, window, _| {
                if !cell.dragging.get() {
                    return;
                }
                {
                    let cell = cell.clone();
                    let on_change = on_change.clone();
                    let on_commit = on_commit.clone();
                    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                        if phase != DispatchPhase::Capture || !cell.dragging.get() {
                            return;
                        }
                        let value = cell.fraction(event.position.x);
                        if event.pressed_button == Some(MouseButton::Left) {
                            if let Some(on_change) = &on_change {
                                on_change(value, window, cx);
                            }
                        } else {
                            // The release happened where we could not see it.
                            cell.dragging.set(false);
                            if let Some(on_commit) = &on_commit {
                                on_commit(value, window, cx);
                            }
                        }
                    });
                }
                let cell = cell.clone();
                let on_commit = on_commit.clone();
                window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                    if phase != DispatchPhase::Capture
                        || event.button != MouseButton::Left
                        || !cell.dragging.replace(false)
                    {
                        return;
                    }
                    if let Some(on_commit) = &on_commit {
                        on_commit(cell.fraction(event.position.x), window, cx);
                    }
                });
            },
        )
        .absolute()
        .size_full()
    };
    let el = el.child(tracker);
    if on_change.is_none() && on_commit.is_none() {
        return el;
    }
    el.on_mouse_down(MouseButton::Left, move |event, window, cx| {
        cell.dragging.set(true);
        if let Some(on_change) = &on_change {
            on_change(cell.fraction(event.position.x), window, cx);
        }
        // Repaint so the drag listeners are registered.
        window.refresh();
    })
}

/// A horizontal volume slider with a percentage label.
#[derive(IntoElement)]
pub struct VolumeSlider {
    id: ElementId,
    value: f32,
    width: f32,
    icon: bool,
    text: Option<SharedString>,
    on_change: Option<ValueHandler<f32>>,
}

impl VolumeSlider {
    /// A slider at `value` (`0.0..=1.0`).
    pub fn new(id: impl Into<ElementId>, value: f32) -> Self {
        Self {
            id: id.into(),
            value: value.clamp(0.0, 1.0),
            width: 104.0,
            icon: true,
            text: None,
            on_change: None,
        }
    }

    /// Track width in pixels. Defaults to 104.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Hides the speaker icon, for sliders that are not about volume.
    pub fn without_icon(mut self) -> Self {
        self.icon = false;
        self
    }

    /// Replaces the percentage label, for sliders whose track does not map
    /// straight to 0–100%.
    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = Some(text.into());
        self
    }

    /// Called with the new value while the user clicks or drags.
    pub fn on_change(mut self, f: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(value_handler(f));
        self
    }

    /// The label shown next to the slider, such as `72%`.
    pub fn label(value: f32) -> SharedString {
        format!("{}%", (value.clamp(0.0, 1.0) * 100.0).round() as u32).into()
    }
}

impl RenderOnce for VolumeSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.tokens();
        let value = self.value;
        let track = div()
            .id(self.id.clone())
            .relative()
            .flex()
            .items_center()
            .w(px(self.width))
            .h(px(16.0))
            .cursor(CursorStyle::PointingHand)
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .h(px(4.0))
                    .rounded(px(4.0))
                    .bg(t.control_line),
            )
            .child(
                div()
                    .absolute()
                    .left_0()
                    .w(relative(value))
                    .h(px(4.0))
                    .rounded(px(4.0))
                    .bg(t.accent),
            )
            .child(
                div()
                    .absolute()
                    .left(relative(value))
                    .ml(px(-5.5))
                    .size(px(11.0))
                    .rounded_full()
                    .bg(t.accent),
            );
        let track = seekable(track, &self.id, self.on_change, None, window, cx);
        div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .text_color(t.muted)
            .when(self.icon, |el| {
                el.child(super::Icon::new("volume").size(px(18.0)).color(t.muted))
            })
            .child(track)
            .child(
                div()
                    .w(px(30.0))
                    .text_size(px(font_size::LABEL))
                    .font_family(crate::theme::FONT_MONO)
                    .child(self.text.unwrap_or_else(|| Self::label(value))),
            )
    }
}

/// A waveform progress bar. Bars are seeded by the song id; click or drag to seek.
#[derive(IntoElement)]
pub struct WaveSeek {
    id: ElementId,
    seed: SharedString,
    progress: f32,
    bars: usize,
    height: f32,
    on_seek: Option<ValueHandler<f32>>,
    on_commit: Option<ValueHandler<f32>>,
}

impl WaveSeek {
    /// A waveform for the song `seed` at `progress` (`0.0..=1.0`).
    pub fn new(id: impl Into<ElementId>, seed: impl Into<SharedString>, progress: f32) -> Self {
        Self {
            id: id.into(),
            seed: seed.into(),
            progress: progress.clamp(0.0, 1.0),
            bars: 64,
            height: 38.0,
            on_seek: None,
            on_commit: None,
        }
    }

    /// Number of bars. Defaults to 64.
    pub fn bars(mut self, bars: usize) -> Self {
        self.bars = bars;
        self
    }

    /// Height in pixels. Defaults to 38.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Called with the target fraction of the song while the user clicks or drags.
    /// Dragging continues while the button is held outside the element.
    pub fn on_seek(mut self, f: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_seek = Some(value_handler(f));
        self
    }

    /// Called once with the final fraction when the button is released. Hosts that
    /// should not seek on every move (audio) apply the position here and use
    /// [`WaveSeek::on_seek`] only to preview it.
    pub fn on_commit(mut self, f: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_commit = Some(value_handler(f));
        self
    }
}

impl RenderOnce for WaveSeek {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.tokens();
        let heard = (self.progress * self.bars as f32).round() as usize;
        let bars = wave_bars(&self.seed, self.bars);
        let row = div()
            .flex()
            .items_center()
            .gap(px(2.0))
            .size_full()
            .children(bars.into_iter().enumerate().map(|(i, height)| {
                div()
                    .flex_1()
                    .min_w(px(1.0))
                    .h(relative(height))
                    .rounded(px(radius::XS / 2.0))
                    .bg(if i < heard { t.accent } else { t.control_line })
            }));
        let root = div()
            .id(self.id.clone())
            .relative()
            .h(px(self.height))
            .min_w_0()
            .w_full()
            .cursor(CursorStyle::ResizeLeftRight)
            .child(row)
            .child(
                div()
                    .absolute()
                    .top(px(4.0))
                    .bottom(px(4.0))
                    .left(relative(self.progress))
                    .w(px(1.0))
                    .bg(t.ink),
            );
        seekable(root, &self.id, self.on_seek, self.on_commit, window, cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fraction_is_clamped() {
        assert_eq!(fraction_in(100.0, 200.0, 100.0), 0.0);
        assert_eq!(fraction_in(100.0, 200.0, 200.0), 0.5);
        assert_eq!(fraction_in(100.0, 200.0, 50.0), 0.0);
        assert_eq!(fraction_in(100.0, 200.0, 900.0), 1.0);
        assert_eq!(fraction_in(0.0, 0.0, 5.0), 0.0);
    }

    #[test]
    fn volume_label_rounds() {
        assert_eq!(VolumeSlider::label(0.724).as_ref(), "72%");
        assert_eq!(VolumeSlider::label(2.0).as_ref(), "100%");
    }
}
