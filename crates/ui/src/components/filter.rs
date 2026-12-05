use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::prelude::*;
use gpui_kit::{
    App, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce, SharedString,
    StatefulInteractiveElement, Styled, Window, deferred, div, px,
};

use super::{ActionButton, Handler, Icon, ValueHandler, handler, value_handler};
use crate::theme::{ActiveTokens, font_size, menu_shadow, radius};

/// A labelled drop-down. The host owns the selection; this keeps only the open flag.
#[derive(IntoElement)]
pub struct SelectField {
    id: ElementId,
    label: Option<SharedString>,
    options: Vec<SharedString>,
    selected: usize,
    width: f32,
    fill: bool,
    height: f32,
    headings: Vec<(usize, SharedString)>,
    menu_height: Option<f32>,
    on_change: Option<ValueHandler<usize>>,
}

impl SelectField {
    /// A select over `options` with `selected` chosen.
    pub fn new(
        id: impl Into<ElementId>,
        options: impl IntoIterator<Item = impl Into<SharedString>>,
        selected: usize,
    ) -> Self {
        Self {
            id: id.into(),
            label: None,
            options: options.into_iter().map(Into::into).collect(),
            selected,
            width: 150.0,
            fill: false,
            height: 37.0,
            headings: Vec::new(),
            menu_height: None,
            on_change: None,
        }
    }

    /// Fill the width of the parent instead of a fixed width.
    pub fn fill(mut self) -> Self {
        self.fill = true;
        self
    }

    /// A shorter control, for rows of rules.
    pub fn compact(mut self) -> Self {
        self.height = 32.0;
        self
    }

    /// A group heading shown above option `index` in the open menu.
    pub fn heading_before(mut self, index: usize, heading: impl Into<SharedString>) -> Self {
        self.headings.push((index, heading.into()));
        self
    }

    /// Scroll the open menu when it would be taller than `height` pixels.
    pub fn menu_height(mut self, height: f32) -> Self {
        self.menu_height = Some(height);
        self
    }

    /// A caption above the select.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Width in pixels. Defaults to 150.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Called with the chosen option index.
    pub fn on_change(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(value_handler(f));
        self
    }
}

impl RenderOnce for SelectField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.tokens();
        let open = window.use_keyed_state(self.id.clone(), cx, |_, _| false);
        let is_open = *open.read(cx);
        let current = self.options.get(self.selected).cloned().unwrap_or_default();

        let toggle = open.clone();
        let field = div()
            .id(self.id.clone())
            .flex()
            .items_center()
            .justify_between()
            .gap(px(6.0))
            .when(self.fill, |el| el.w_full())
            .when(!self.fill, |el| el.w(px(self.width)))
            .min_h(px(self.height))
            .px(px(8.0))
            .rounded(px(radius::CONTROL))
            .border_1()
            .border_color(if is_open { t.accent } else { t.control_line })
            .bg(t.canvas_solid)
            .text_color(t.ink)
            .text_size(px(font_size::BODY))
            .cursor_pointer()
            .on_click(move |_, _, cx| {
                toggle.update(cx, |o, cx| {
                    *o = !*o;
                    cx.notify();
                })
            })
            .child(div().truncate().child(current))
            .child(Icon::new("down").size(px(16.0)).color(t.muted));

        let menu = is_open.then(|| {
            let close = open.clone();
            deferred(
                div()
                    .id(ElementId::NamedChild(
                        std::sync::Arc::new(self.id.clone()),
                        "menu".into(),
                    ))
                    .absolute()
                    .top(px(self.height + 3.0))
                    .left_0()
                    .when(self.fill, |el| el.w_full().min_w(px(self.width)))
                    .when(!self.fill, |el| el.w(px(self.width)))
                    .when_some(self.menu_height, |el, h| {
                        el.max_h(px(h)).overflow_y_scroll()
                    })
                    .p(px(4.0))
                    .bg(t.raised)
                    .border_1()
                    .border_color(t.line)
                    .rounded(px(radius::CONTROL))
                    .shadow(menu_shadow())
                    .occlude()
                    .on_mouse_down_out({
                        let close = close.clone();
                        move |_, _, cx| {
                            close.update(cx, |o, cx| {
                                *o = false;
                                cx.notify();
                            })
                        }
                    })
                    .children(self.options.iter().cloned().enumerate().flat_map(
                        |(index, option)| {
                            let heading = self
                                .headings
                                .iter()
                                .find(|(at, _)| *at == index)
                                .map(|(_, text)| text.clone());
                            let heading = heading.map(|text| {
                                div()
                                    .px(px(8.0))
                                    .pt(px(8.0))
                                    .pb(px(3.0))
                                    .text_size(px(font_size::LABEL))
                                    .text_color(t.muted)
                                    .child(text.to_uppercase())
                                    .into_any_element()
                            });
                            let close = close.clone();
                            let on_change = self.on_change.clone();
                            let selected = index == self.selected;
                            let row = div()
                                .id(ElementId::NamedInteger(
                                    "select-option".into(),
                                    index as u64,
                                ))
                                .flex()
                                .items_center()
                                .min_h(px(31.0))
                                .px(px(8.0))
                                .rounded(px(radius::XS))
                                .text_size(px(font_size::CAPTION))
                                .cursor_pointer()
                                .text_color(if selected { t.accent } else { t.ink })
                                .hover(move |s| s.bg(t.accent_surface))
                                .on_click(move |_, window, cx| {
                                    close.update(cx, |o, cx| {
                                        *o = false;
                                        cx.notify();
                                    });
                                    if let Some(on_change) = &on_change {
                                        on_change(index, window, cx);
                                    }
                                })
                                .child(option)
                                .into_any_element();
                            heading.into_iter().chain(std::iter::once(row))
                        },
                    )),
            )
            .with_priority(5)
        });

        div()
            .flex()
            .flex_col()
            .gap(px(5.0))
            .when_some(self.label, |el, label| {
                el.child(
                    div()
                        .text_size(px(font_size::CAPTION))
                        .text_color(t.muted)
                        .child(label),
                )
            })
            .child(div().relative().child(field).children(menu))
    }
}

/// Plain data for one select in a [`FilterBar`].
pub struct FilterField {
    /// Caption above the select.
    pub label: SharedString,
    /// Option labels.
    pub options: Vec<SharedString>,
    /// Index of the chosen option.
    pub selected: usize,
}

impl FilterField {
    /// A field with its options and current choice.
    pub fn new(
        label: impl Into<SharedString>,
        options: impl IntoIterator<Item = impl Into<SharedString>>,
        selected: usize,
    ) -> Self {
        Self {
            label: label.into(),
            options: options.into_iter().map(Into::into).collect(),
            selected,
        }
    }
}

/// Labelled selects, an optional checkbox, and a reset button.
#[derive(IntoElement)]
pub struct FilterBar {
    id: ElementId,
    fields: Vec<FilterField>,
    checkbox: Option<(SharedString, bool)>,
    on_change: Option<ValueHandler<(usize, usize)>>,
    on_toggle: Option<ValueHandler<bool>>,
    on_reset: Option<Handler>,
}

impl FilterBar {
    /// A bar over `fields`.
    pub fn new(id: impl Into<ElementId>, fields: Vec<FilterField>) -> Self {
        Self {
            id: id.into(),
            fields,
            checkbox: None,
            on_change: None,
            on_toggle: None,
            on_reset: None,
        }
    }

    /// Add a checkbox with `label`.
    pub fn checkbox(mut self, label: impl Into<SharedString>, checked: bool) -> Self {
        self.checkbox = Some((label.into(), checked));
        self
    }

    /// Called with `(field index, option index)` when a select changes.
    pub fn on_change(
        mut self,
        f: impl Fn((usize, usize), &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(value_handler(f));
        self
    }

    /// Called with the new checkbox state.
    pub fn on_toggle(mut self, f: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(value_handler(f));
        self
    }

    /// Called when Reset is clicked.
    pub fn on_reset(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_reset = Some(handler(f));
        self
    }
}

impl RenderOnce for FilterBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let id = self.id;
        let on_change = self.on_change;
        div()
            .flex()
            .flex_wrap()
            .items_end()
            .gap_x(px(12.0))
            .gap_y(px(8.0))
            .children(self.fields.into_iter().enumerate().map(|(index, field)| {
                let on_change = on_change.clone();
                let mut select = SelectField::new(
                    ElementId::NamedInteger(format!("{id}-field").into(), index as u64),
                    field.options,
                    field.selected,
                )
                .label(field.label);
                if let Some(on_change) = on_change {
                    select =
                        select.on_change(move |option, w, cx| on_change((index, option), w, cx));
                }
                select
            }))
            .when_some(self.checkbox, |el, (label, checked)| {
                let on_toggle = self.on_toggle.clone();
                el.child(
                    div().min_h(px(36.0)).flex().items_center().child(
                        Checkbox::new(ElementId::NamedChild(
                            std::sync::Arc::new(id.clone()),
                            "check".into(),
                        ))
                        .label(label)
                        .checked(checked)
                        .on_click(move |checked, w, cx| {
                            if let Some(on) = &on_toggle {
                                on(*checked, w, cx);
                            }
                        }),
                    ),
                )
            })
            .child({
                let mut reset = ActionButton::new(
                    ElementId::NamedChild(std::sync::Arc::new(id), "reset".into()),
                    "Reset",
                )
                .subtle();
                if let Some(on) = self.on_reset {
                    reset = reset.on_click(move |w, cx| on(w, cx));
                }
                reset
            })
    }
}
