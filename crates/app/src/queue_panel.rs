//! The queue column on Home and Now Playing: current song and what comes next.

use std::ops::Range;

use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::prelude::*;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, Render, StatefulInteractiveElement,
    Styled, Window, div, px, uniform_list,
};
use ndp_core::{PlayStatus, QueueCommand, SourceKind};
use ndp_ui::components::{ActionButton, CapsLabel, Cover, EmptyNote, Icon, TrackMeta};
use ndp_ui::theme::{ActiveTokens, FONT_MONO, font_size, radius, spacing};

use crate::bridge::Services;
use crate::covers::{SIZE_THUMB, cover_path};
use crate::fmt;

const ROW_HEIGHT: f32 = 46.0;

/// The queue panel.
pub struct QueuePanel {
    services: Services,
    scroll: gpui_kit::UniformListScrollHandle,
}

impl QueuePanel {
    /// Create the panel.
    pub fn new(services: Services, cx: &mut Context<Self>) -> Self {
        cx.observe(&services.model, |_, _, cx| cx.notify()).detach();
        cx.observe(&services.covers, |_, _, cx| cx.notify())
            .detach();
        Self {
            services,
            scroll: gpui_kit::UniformListScrollHandle::new(),
        }
    }

    fn rows(
        &mut self,
        range: Range<usize>,
        first: usize,
        cx: &mut Context<Self>,
    ) -> Vec<gpui_kit::AnyElement> {
        let t = cx.tokens();
        let queue = self.services.model.read(cx).queue.clone();
        range
            .filter_map(|n| {
                let index = first + n;
                let item = queue.items.get(index)?;
                let core = self.services.core.clone();
                Some(
                    div()
                        .id(("queue-row", index))
                        .w_full()
                        .flex()
                        .items_center()
                        .gap(px(9.0))
                        .h(px(ROW_HEIGHT))
                        .px(px(4.0))
                        .border_b_1()
                        .border_color(t.line)
                        .cursor_pointer()
                        .hover(move |s| s.bg(t.raised))
                        .on_click(move |_, _, _| {
                            core.dispatch(QueueCommand::JumpTo { index });
                        })
                        .child(
                            div()
                                .w(px(20.0))
                                .flex_none()
                                .text_size(px(font_size::SMALL))
                                .font_family(FONT_MONO)
                                .text_color(t.muted)
                                .child(format!("{:02}", n + 1)),
                        )
                        .child(div().flex_1().min_w_0().child(TrackMeta::new(
                            item.title.clone(),
                            item.artist.clone().unwrap_or_default(),
                        )))
                        .child(
                            div()
                                .flex_none()
                                .text_size(px(font_size::SMALL))
                                .font_family(FONT_MONO)
                                .text_color(t.muted)
                                .child(item.duration_ms.map(fmt::clock_ms).unwrap_or_default()),
                        )
                        .into_any_element(),
                )
            })
            .collect()
    }
}

impl Render for QueuePanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.tokens();
        let (queue, playback, song) = {
            let model = self.services.model.read(cx);
            (
                model.queue.clone(),
                model.playback.clone(),
                model.now_playing.song.clone(),
            )
        };
        let first = queue.current.map_or(0, |c| c + 1);
        let upcoming = queue.items.len().saturating_sub(first);
        let core = self.services.core.clone();

        let current = song.map(|song| {
            let mut cover = Cover::new(song.album_id.clone().unwrap_or_else(|| song.id.clone()))
                .size(39.0)
                .radius(radius::XS);
            if let Some(path) = cover_path(cx, song.cover_id.as_deref(), SIZE_THUMB) {
                cover = cover.path(path);
            }
            div()
                .flex()
                .items_center()
                .gap(px(11.0))
                .p(px(9.0))
                .min_w_0()
                .bg(t.raised)
                .relative()
                .border_1()
                .border_color(t.line)
                .rounded(px(radius::CONTROL))
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .top_0()
                        .bottom_0()
                        .w(px(2.0))
                        .bg(t.accent),
                )
                .child(cover)
                .child(
                    div()
                        .min_w_0()
                        .child(
                            CapsLabel::new(if playback.status == PlayStatus::Playing {
                                "Now playing"
                            } else {
                                "Paused"
                            })
                            .accent(true),
                        )
                        .child(TrackMeta::new(
                            song.title.clone(),
                            song.artist.clone().unwrap_or_default(),
                        )),
                )
        });

        let source = queue
            .source
            .as_ref()
            .filter(|s| s.kind != SourceKind::Restored)
            .and_then(|s| s.name.clone().map(|name| (s.kind, name)));

        div()
            .flex()
            .flex_col()
            .w(px(spacing::QUEUE_WIDTH))
            .flex_none()
            .h_full()
            .px(px(17.0))
            .pt(px(25.0))
            .pb(px(18.0))
            .bg(t.surface)
            .border_l_1()
            .border_color(t.line)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .mb(px(12.0))
                    .child(
                        div()
                            .text_size(px(font_size::H2))
                            .font_weight(ndp_ui::theme::weight::SEMIBOLD)
                            .text_color(t.ink)
                            .child("Up next"),
                    )
                    .when(!queue.items.is_empty(), |el| {
                        el.child(
                            ActionButton::new("queue-clear", "Clear")
                                .subtle()
                                .on_click(move |_, _| core.dispatch(QueueCommand::Clear)),
                        )
                    }),
            )
            .children(current)
            .child(
                div()
                    .id("queue-list")
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .mt(px(8.0))
                    .child(if upcoming == 0 {
                        EmptyNote::new("The queue is empty.").into_any_element()
                    } else {
                        uniform_list(
                            "queue-rows",
                            upcoming,
                            cx.processor(move |this, range: Range<usize>, _, cx| {
                                this.rows(range, first, cx)
                            }),
                        )
                        .track_scroll(&self.scroll)
                        .size_full()
                        .into_any_element()
                    })
                    .vertical_scrollbar(&self.scroll),
            )
            .children(source.map(|(kind, name)| {
                div()
                    .mt(px(13.0))
                    .pt(px(14.0))
                    .border_t_1()
                    .border_color(t.line)
                    .child(CapsLabel::new(match kind {
                        SourceKind::Album => "Playing album",
                        SourceKind::Artist => "Playing artist",
                        _ => "Playing from",
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(9.0))
                            .min_h(px(40.0))
                            .text_size(px(font_size::CAPTION))
                            .text_color(t.ink)
                            .child(Icon::new("rules").size(px(17.0)).color(t.accent))
                            .child(div().truncate().child(name)),
                    )
            }))
    }
}
