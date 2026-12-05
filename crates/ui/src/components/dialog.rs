use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement, IntoElement, KeyBinding, MouseButton,
    ParentElement, RenderOnce, SharedString, Styled, Window, actions, deferred, div, px,
};

use super::{Handler, handler};
use crate::theme::{ActiveTokens, dialog_shadow, font_size, radius, weight};

actions!(
    segue_dialog,
    [
        /// Close the topmost dialog (bound to Escape inside a [`Dialog`]).
        Dismiss
    ]
);

/// Key context of a [`Dialog`]; bind extra dialog keys against it.
pub const DIALOG_CONTEXT: &str = "Dialog";

/// Register the dialog key bindings. Called by [`crate::init`].
pub(crate) fn init(cx: &mut App) {
    cx.bind_keys([KeyBinding::new("escape", Dismiss, Some(DIALOG_CONTEXT))]);
}

/// A modal panel centred over a scrim. Place it as the last child of a `relative`
/// full-size container (usually the window root); it draws above everything else.
///
/// Escape and a click on the scrim call `on_close`. The dialog takes keyboard focus when
/// it first appears so that Escape works at once; hosts with a text field inside turn that
/// off with [`Dialog::take_focus`] and focus the field themselves. Closing the dialog is
/// up to the host, which should restore focus to its own root.
#[derive(IntoElement)]
pub struct Dialog {
    title: Option<SharedString>,
    width: f32,
    children: Vec<AnyElement>,
    on_close: Option<Handler>,
    id: ElementId,
    take_focus: bool,
    padding: f32,
    gap: f32,
}

impl Dialog {
    /// An empty dialog.
    pub fn new() -> Self {
        Self {
            title: None,
            width: 440.0,
            children: Vec::new(),
            on_close: None,
            id: "segue-dialog".into(),
            take_focus: true,
            padding: 22.0,
            gap: 12.0,
        }
    }

    /// Inner padding in pixels. Defaults to 22; the search palette uses 0 and pads its rows.
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = padding;
        self
    }

    /// Space between children in pixels. Defaults to 12.
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// An id that keeps this dialog's focus state apart from other dialogs.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Whether the dialog grabs keyboard focus when it appears. Defaults to true.
    pub fn take_focus(mut self, take: bool) -> Self {
        self.take_focus = take;
        self
    }

    /// A heading.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Dialog width in pixels. Defaults to 440.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Called when the scrim is clicked or Escape is pressed.
    pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(handler(f));
        self
    }
}

impl Default for Dialog {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for Dialog {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Dialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.tokens();
        let on_close = self.on_close;
        let focus = window
            .use_keyed_state(self.id.clone(), cx, |_, cx| (cx.focus_handle(), false))
            .read(cx)
            .0
            .clone();
        if self.take_focus {
            let appeared = window.use_keyed_state(
                ElementId::NamedChild(std::sync::Arc::new(self.id.clone()), "appeared".into()),
                cx,
                |_, _| false,
            );
            if !*appeared.read(cx) {
                appeared.update(cx, |flag, _| *flag = true);
                window.focus(&focus, cx);
            }
        }
        let escape = on_close.clone();
        deferred(
            div()
                .id(self.id.clone())
                .key_context(DIALOG_CONTEXT)
                .track_focus(&focus)
                .on_action(move |_: &Dismiss, window, cx| {
                    if let Some(close) = &escape {
                        close(window, cx);
                    }
                })
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .bg(t.scrim)
                .occlude()
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    if let Some(close) = &on_close {
                        close(window, cx);
                    }
                })
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(self.gap))
                        .w(px(self.width))
                        .max_w_full()
                        .p(px(self.padding))
                        .bg(t.surface_solid)
                        .border_1()
                        .border_color(t.control_line)
                        .rounded(px(radius::PANEL))
                        .shadow(dialog_shadow())
                        .text_color(t.ink)
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .when_some(self.title, |el, title| {
                            el.child(
                                div()
                                    .text_size(px(font_size::H2))
                                    .font_weight(weight::SEMIBOLD)
                                    .child(title),
                            )
                        })
                        .children(self.children),
                ),
        )
        .with_priority(10)
    }
}
