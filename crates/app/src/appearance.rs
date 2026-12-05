//! Applies the saved appearance: tokens, window background and a redraw.
//!
//! Core stores plain enums; this module maps them to the UI crate's types
//! ([`ndp_ui::theme::Look`]) and keeps the theme in step with the settings slice.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::{App, Entity};
use ndp_core::{Accent, AppearanceSettings, BackgroundTone};
use ndp_ui::theme::{self, Look};

use crate::bridge::CoreModel;

/// The UI look for the saved appearance.
pub fn look_of(appearance: &AppearanceSettings) -> Look {
    let (bar_opacity, bar_blur) = appearance.player_bar_look();
    Look {
        accent: match appearance.accent {
            Accent::Violet => theme::Accent::Violet,
            Accent::Cyan => theme::Accent::Cyan,
            Accent::Magenta => theme::Accent::Magenta,
            Accent::Green => theme::Accent::Green,
            Accent::Amber => theme::Accent::Amber,
        },
        background: match appearance.background {
            BackgroundTone::Midnight => theme::Background::Midnight,
            BackgroundTone::Neutral => theme::Background::Neutral,
            BackgroundTone::Black => theme::Background::Black,
        },
        opacity: appearance.opacity.clamp(50, 100),
        blur: appearance.blur,
        bar_opacity: bar_opacity.clamp(50, 100),
        bar_blur,
    }
}

/// Install the look's tokens, set every open window's background and redraw.
pub fn apply(look: Look, cx: &mut App) {
    theme::apply(look.tokens(), cx);
    let background = look.window_background();
    for handle in cx.windows() {
        handle
            .update(cx, |_, window, _| {
                window.set_background_appearance(background)
            })
            .ok();
    }
    cx.refresh_windows();
}

/// Apply the look the model holds now (before the first window opens, so there is no
/// flash of the default theme), then re-apply whenever the appearance changes.
/// Returns the startup look, which the window options use for their background.
pub fn install(model: &Entity<CoreModel>, cx: &mut App) -> Look {
    let current = look_of(&model.read(cx).settings.appearance);
    theme::apply(current.tokens(), cx);
    let applied = Rc::new(Cell::new(current));
    cx.observe(model, move |model, cx| {
        let look = look_of(&model.read(cx).settings.appearance);
        if applied.replace(look) != look {
            apply(look, cx);
        }
    })
    .detach();
    current
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_settings_map_to_the_default_look() {
        assert_eq!(look_of(&AppearanceSettings::default()), Look::default());
    }

    #[test]
    fn the_player_bar_gets_its_own_look_once_set_apart() {
        let mut a = AppearanceSettings {
            opacity: 70,
            blur: true,
            ..Default::default()
        };
        let look = look_of(&a);
        assert_eq!((look.bar_opacity, look.bar_blur), (70, true));
        a.player_bar = ndp_core::PlayerBarAppearance {
            match_window: false,
            opacity: 85,
            blur: false,
        };
        let look = look_of(&a);
        assert_eq!((look.opacity, look.blur), (70, true));
        assert_eq!((look.bar_opacity, look.bar_blur), (85, false));
    }

    #[gpui_kit::test]
    fn a_see_through_look_clears_the_window_root(cx: &mut gpui_kit::TestAppContext) {
        use gpui_kit::component::ActiveTheme as _;
        cx.update(|cx| {
            gpui_kit::init(cx);
            let opaque = Look::default();
            theme::apply(opaque.tokens(), cx);
            assert_eq!(cx.theme().tokens.background.color, opaque.tokens().canvas);
            let bar_only = Look {
                bar_opacity: 70,
                ..Look::default()
            };
            theme::apply(bar_only.tokens(), cx);
            assert_eq!(cx.theme().tokens.background.color.a, 0.0);
            theme::apply(opaque.tokens(), cx);
            assert_eq!(cx.theme().tokens.background.color, opaque.tokens().canvas);
        });
    }

    #[test]
    fn every_core_preset_maps_to_a_distinct_ui_preset() {
        let accents = [
            Accent::Violet,
            Accent::Cyan,
            Accent::Magenta,
            Accent::Green,
            Accent::Amber,
        ];
        for (core, ui) in accents.into_iter().zip(theme::Accent::ALL) {
            let a = AppearanceSettings {
                accent: core,
                ..Default::default()
            };
            assert_eq!(look_of(&a).accent, ui);
        }
        let tones = [
            BackgroundTone::Midnight,
            BackgroundTone::Neutral,
            BackgroundTone::Black,
        ];
        for (core, ui) in tones.into_iter().zip(theme::Background::ALL) {
            let a = AppearanceSettings {
                background: core,
                ..Default::default()
            };
            assert_eq!(look_of(&a).background, ui);
        }
    }
}
