//! Now Playing: big cover, love and rating, audio quality and synced lyrics.

use std::sync::Arc;

use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::prelude::*;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, Render, ScrollHandle,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use ndp_core::{Lyrics, SongCommand};
use ndp_ui::components::{Cover, EmptyNote, Icon, IconButton, PageTitle, StarRating};
use ndp_ui::theme::{ActiveTokens, font_size, weight};

use crate::bridge::Services;
use crate::covers::{SIZE_LARGE, cover_path};
use crate::fmt;

enum LyricsState {
    Loading,
    Unavailable,
    Ready(Arc<Lyrics>),
}

/// The Now Playing page.
pub struct NowPlayingView {
    services: Services,
    /// Song whose lyrics `lyrics` holds.
    lyrics_for: Option<String>,
    lyrics: LyricsState,
    scroll: ScrollHandle,
    last_line: Option<usize>,
    _load: Option<gpui_kit::Task<()>>,
}

impl NowPlayingView {
    /// Create the page.
    pub fn new(services: Services, cx: &mut Context<Self>) -> Self {
        cx.observe(&services.model, |this, _, cx| this.sync_lyrics(cx))
            .detach();
        // Redraw with the position clock so the current line follows the playhead.
        let clock = services.model.read(cx).clock.clone();
        cx.observe(&clock, |_, _, cx| cx.notify()).detach();
        cx.observe(&services.covers, |_, _, cx| cx.notify())
            .detach();
        let mut view = Self {
            services,
            lyrics_for: None,
            lyrics: LyricsState::Unavailable,
            scroll: ScrollHandle::new(),
            last_line: None,
            _load: None,
        };
        view.sync_lyrics(cx);
        view
    }

    /// Fetch lyrics when the playing song changes.
    fn sync_lyrics(&mut self, cx: &mut Context<Self>) {
        let song_id = self
            .services
            .model
            .read(cx)
            .now_playing
            .song
            .as_ref()
            .map(|s| s.id.clone());
        if song_id == self.lyrics_for {
            return;
        }
        self.lyrics_for = song_id.clone();
        self.last_line = None;
        self.scroll.set_offset(gpui_kit::point(px(0.0), px(0.0)));
        let Some(id) = song_id else {
            self.lyrics = LyricsState::Unavailable;
            self._load = None;
            return;
        };
        self.lyrics = LyricsState::Loading;
        let core = self.services.core.clone();
        self._load = Some(cx.spawn(async move |this, cx| {
            let lyrics = core.lyrics(&id).await;
            this.update(cx, |this, cx| {
                if this.lyrics_for.as_deref() != Some(id.as_str()) {
                    return;
                }
                this.lyrics = match lyrics {
                    Some(l) if !l.lines.is_empty() => LyricsState::Ready(Arc::new(l)),
                    _ => LyricsState::Unavailable,
                };
                cx.notify();
            })
            .ok();
        }));
    }
}

impl Render for NowPlayingView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.tokens();
        let (song, format, position) = {
            let model = self.services.model.read(cx);
            (
                model.now_playing.song.clone(),
                model.playback.format.clone(),
                model.position(),
            )
        };
        let Some(song) = song else {
            return div()
                .id("now-playing")
                .size_full()
                .overflow_y_scrollbar()
                .child(
                    super::page_column()
                        .child(PageTitle::new("Now Playing"))
                        .child(EmptyNote::new(
                            "Nothing is playing. Pick an album, or press Ctrl K to search.",
                        )),
                );
        };

        let quality = format
            .as_ref()
            .map(fmt::quality)
            .or_else(|| fmt::song_quality(&song))
            .unwrap_or_default();
        let mut cover =
            Cover::new(song.album_id.clone().unwrap_or_else(|| song.id.clone())).radius(8.0);
        if let Some(path) = cover_path(cx, song.cover_id.as_deref(), SIZE_LARGE) {
            cover = cover.path(path);
        }

        let wide = f32::from(window.viewport_size().width) > 1000.0;
        let loved = song.loved;
        let rating = song.rating.clamp(0, 5) as u8;
        let song_id = song.id.clone();
        let love_id = song_id.clone();
        let rate_id = song_id.clone();
        let core = self.services.core.clone();
        let rate_core = core.clone();

        // Lyrics column.
        let lyrics_body = match &self.lyrics {
            LyricsState::Loading => EmptyNote::new("Loading lyrics…").into_any_element(),
            LyricsState::Unavailable => {
                EmptyNote::new("Lyrics are unavailable for this track.").into_any_element()
            }
            LyricsState::Ready(lyrics) => {
                let current = lyrics.current_line(position);
                if current != self.last_line {
                    self.last_line = current;
                    if let Some(line) = current {
                        self.scroll.scroll_to_top_of_item(line.saturating_sub(2));
                    }
                }
                div()
                    .id("lyrics-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .children(lyrics.lines.iter().enumerate().map(|(index, line)| {
                        let active = current == Some(index);
                        div()
                            .mb(px(12.0))
                            .pl(px(10.0))
                            .border_l_2()
                            .border_color(if active {
                                t.accent
                            } else {
                                gpui_kit::transparent_black()
                            })
                            .text_size(px(if active { 28.0 } else { 19.0 }))
                            .font_weight(if active {
                                weight::BOLD
                            } else {
                                weight::REGULAR
                            })
                            .text_color(if active { t.accent_hover } else { t.subtle })
                            .child(if line.text.is_empty() {
                                "♪".to_owned()
                            } else {
                                line.text.clone()
                            })
                    }))
                    .into_any_element()
            }
        };

        let record = div()
            .flex()
            .flex_col()
            .min_w_0()
            .child(div().w_full().max_w(px(470.0)).child(cover))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(10.0))
                    .mt(px(12.0))
                    .w_full()
                    .max_w(px(470.0))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .text_size(px(34.0))
                                    .line_height(px(38.0))
                                    .font_weight(weight::BOLD)
                                    .text_color(t.ink)
                                    .child(song.title.clone()),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .mt(px(4.0))
                                    .text_size(px(font_size::BASE))
                                    .text_color(t.muted)
                                    .child(fmt::artist_album(
                                        song.artist.as_deref(),
                                        song.album.as_deref(),
                                    )),
                            ),
                    )
                    .child(
                        IconButton::new(
                            "now-love",
                            "heart",
                            if loved { "Remove love" } else { "Love track" },
                        )
                        .pressed(loved)
                        .on_click(move |_, _| {
                            if loved {
                                core.dispatch(SongCommand::Unlove {
                                    song_id: love_id.clone(),
                                });
                            } else {
                                core.dispatch(SongCommand::Love {
                                    song_id: love_id.clone(),
                                });
                            }
                        }),
                    ),
            )
            .child(
                div()
                    .mt(px(10.0))
                    .child(
                        StarRating::new("now-rating", rating).on_rate(move |star, _, _| {
                            // Clicking the current rating clears it.
                            let rating = if star == rating { 0 } else { star };
                            rate_core.dispatch(SongCommand::Rate {
                                song_id: rate_id.clone(),
                                rating,
                            });
                        }),
                    ),
            );

        let lyrics = div()
            .flex()
            .flex_col()
            .min_w_0()
            .min_h_0()
            .py(px(8.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .mb(px(22.0))
                    .text_size(px(font_size::BASE))
                    .text_color(t.muted)
                    .child(Icon::new("lyrics").size(px(18.0)))
                    .child("Lyrics"),
            )
            .child(lyrics_body);

        div()
            .id("now-playing")
            .size_full()
            .overflow_y_scrollbar()
            .child(
                super::page_column()
                    .child(PageTitle::new("Now Playing").readout(quality))
                    .child(
                        div()
                            .mt(px(22.0))
                            .flex()
                            .gap(px(36.0))
                            .when(!wide, |el| el.flex_col())
                            .child(div().flex_1().min_w_0().child(record))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .h(px(if wide { 560.0 } else { 420.0 }))
                                    .child(lyrics),
                            ),
                    ),
            )
    }
}
