//! The player bar: track link, transport, waveform seek, volume and output name.

use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, Render, StatefulInteractiveElement,
    Styled, Window, div, px, relative,
};
use ndp_core::{PlayStatus, PlayerCommand, RepeatMode};
use ndp_ui::components::{Cover, Icon, TrackMeta, Transport, VolumeSlider, WaveSeek};
use ndp_ui::theme::{ActiveTokens, FONT_MONO, font_size, radius, spacing};

use crate::bridge::Services;
use crate::covers::{SIZE_THUMB, cover_path};
use crate::fmt;
use crate::nav::Route;

/// The next repeat mode when the repeat button is pressed: off, all, one, off.
pub fn next_repeat(mode: RepeatMode) -> RepeatMode {
    match mode {
        RepeatMode::Off => RepeatMode::All,
        RepeatMode::All => RepeatMode::One,
        RepeatMode::One => RepeatMode::Off,
    }
}

/// The bar along the bottom of the window.
pub struct PlayerBar {
    services: Services,
    /// Where the user is dragging the seek bar (a fraction), until released.
    scrub: Option<f32>,
}

impl PlayerBar {
    /// Create the bar and follow the model and the position clock.
    pub fn new(services: Services, cx: &mut Context<Self>) -> Self {
        cx.observe(&services.model, |_, _, cx| cx.notify()).detach();
        let clock = services.model.read(cx).clock.clone();
        cx.observe(&clock, |_, _, cx| cx.notify()).detach();
        cx.observe(&services.covers, |_, _, cx| cx.notify())
            .detach();
        Self {
            services,
            scrub: None,
        }
    }
}

impl Render for PlayerBar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.tokens();
        let (playback, song, position) = {
            let model = self.services.model.read(cx);
            (
                model.playback.clone(),
                model.now_playing.song.clone(),
                model.position(),
            )
        };
        let duration_ms = playback
            .duration_ms
            .or(song.as_ref().and_then(|s| s.duration_ms));
        let fraction = match (self.scrub, duration_ms) {
            (Some(f), _) => f,
            (None, Some(d)) if d > 0 => (position.as_millis() as f32 / d as f32).clamp(0.0, 1.0),
            _ => 0.0,
        };
        let shown = match (self.scrub, duration_ms) {
            (Some(f), Some(d)) => std::time::Duration::from_millis((f * d as f32) as u64),
            _ => position,
        };
        let wide = f32::from(window.viewport_size().width) > 1400.0;
        let core = self.services.core.clone();
        let nav = self.services.nav.clone();
        let playing = playback.status == PlayStatus::Playing;

        let track = {
            let (title, secondary, seed, cover_id) = match &song {
                Some(s) => (
                    s.title.clone(),
                    fmt::artist_album(s.artist.as_deref(), s.album.as_deref()),
                    s.album_id.clone().unwrap_or_else(|| s.id.clone()),
                    s.cover_id.clone(),
                ),
                None => (
                    "Nothing playing".to_owned(),
                    String::new(),
                    "empty".to_owned(),
                    None,
                ),
            };
            let mut cover = Cover::new(seed).size(48.0).radius(radius::XS);
            if let Some(path) = cover_path(cx, cover_id.as_deref(), SIZE_THUMB) {
                cover = cover.path(path);
            }
            div()
                .id("player-track")
                .flex()
                .items_center()
                .gap(px(11.0))
                .min_w_0()
                .flex_basis(relative(0.0))
                .flex_grow(1.05)
                .flex_shrink(1.0)
                .min_w(px(160.0))
                .cursor_pointer()
                .on_click(move |_, _, cx| nav.update(cx, |nav, cx| nav.go(Route::NowPlaying, cx)))
                .child(cover)
                .child(div().min_w_0().child(TrackMeta::new(title, secondary)))
        };

        let transport = {
            let (a, b, c, d, e) = (
                core.clone(),
                core.clone(),
                core.clone(),
                core.clone(),
                core.clone(),
            );
            let shuffle = playback.shuffle;
            let repeat = playback.repeat;
            Transport::new()
                .playing(playing)
                .shuffle(shuffle)
                .repeat(repeat != RepeatMode::Off)
                .on_shuffle(move |_, _| a.dispatch(PlayerCommand::SetShuffle { enabled: !shuffle }))
                .on_prev(move |_, _| b.dispatch(PlayerCommand::Previous))
                .on_toggle_play(move |_, _| c.dispatch(PlayerCommand::Toggle))
                .on_next(move |_, _| d.dispatch(PlayerCommand::Next))
                .on_repeat(move |_, _| {
                    e.dispatch(PlayerCommand::SetRepeat {
                        mode: next_repeat(repeat),
                    })
                })
        };

        let progress = {
            let this = cx.entity();
            let commit_core = core.clone();
            let seed = song.as_ref().map(|s| s.id.clone()).unwrap_or_default();
            div()
                .flex()
                .items_center()
                .gap(px(9.0))
                .min_w(px(160.0))
                .flex_basis(relative(0.0))
                .flex_grow(1.8)
                .flex_shrink(1.0)
                .text_size(px(font_size::SMALL))
                .font_family(FONT_MONO)
                .text_color(t.muted)
                .child(div().w(px(36.0)).flex_none().child(fmt::clock(shown)))
                .child(
                    div().flex_1().min_w_0().child(
                        WaveSeek::new("player-seek", seed, fraction)
                            .bars(if wide { 96 } else { 64 })
                            .on_seek({
                                let this = this.clone();
                                move |value, _, cx| {
                                    this.update(cx, |this, cx| {
                                        this.scrub = Some(value);
                                        cx.notify();
                                    })
                                }
                            })
                            .on_commit(move |value, _, cx| {
                                this.update(cx, |this, cx| {
                                    this.scrub = None;
                                    cx.notify();
                                });
                                if let Some(ms) = duration_ms {
                                    commit_core.dispatch(PlayerCommand::Seek {
                                        position_ms: (value * ms as f32) as u64,
                                    });
                                }
                            }),
                    ),
                )
                .child(
                    div().w(px(36.0)).flex_none().child(
                        duration_ms
                            .map(fmt::clock_ms)
                            .unwrap_or_else(|| "0:00".to_owned()),
                    ),
                )
        };

        let output = {
            let volume_core = core.clone();
            let device = playback
                .output
                .name
                .clone()
                .unwrap_or_else(|| "Default output".to_owned());
            div()
                .flex()
                .flex_col()
                .items_end()
                .gap(px(3.0))
                .min_w(px(145.0))
                .flex_basis(relative(0.0))
                .flex_grow(0.75)
                .flex_shrink(1.0)
                .child(
                    VolumeSlider::new("player-volume", f32::from(playback.volume) / 100.0)
                        .width(if wide { 104.0 } else { 70.0 })
                        .on_change(move |value, _, _| {
                            volume_core.dispatch(PlayerCommand::SetVolume {
                                volume: (value * 100.0).round() as u8,
                            })
                        }),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(5.0))
                        .max_w_full()
                        .text_size(px(font_size::LABEL))
                        .font_family(FONT_MONO)
                        .text_color(t.muted)
                        .child(Icon::new("desktop").size(px(14.0)))
                        .child(div().truncate().child(device)),
                )
        };

        div()
            .flex()
            .items_center()
            .gap(px(spacing::XL))
            .h(px(spacing::PLAYER_HEIGHT))
            .flex_none()
            .px(px(18.0))
            .border_t_1()
            .border_color(t.line)
            .bg(t.player_bar)
            .child(track)
            .child(transport)
            .child(progress)
            .child(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeat_cycles_through_all_modes() {
        assert_eq!(next_repeat(RepeatMode::Off), RepeatMode::All);
        assert_eq!(next_repeat(RepeatMode::All), RepeatMode::One);
        assert_eq!(next_repeat(RepeatMode::One), RepeatMode::Off);
    }
}
