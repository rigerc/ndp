//! Segue design tokens.
//!
//! The values come from the brand palette in `docs/mockups-v2/assets/segue/tokens.css`
//! and the layout rules in `docs/mockups-v2/styles.css`. Colours are kept as plain
//! `0xRRGGBB` integers in [`palette`] so they can be tested without a GPUI context;
//! [`Tokens`] resolves them to GPUI colours for one [`Mode`].
//!
//! Call [`apply`] once after `gpui_kit::init` to install the tokens as a global and
//! to retheme the built-in gpui-component widgets. Components read the active
//! tokens through [`ActiveTokens::tokens`].

use gpui_kit::component::{Theme, ThemeMode};
use gpui_kit::{App, BoxShadow, FontWeight, Global, Hsla, Pixels, Rgba, hsla, point, px, rgb};

/// Brand and surface colours as `0xRRGGBB` values.
pub mod palette {
    /// Brand violet.
    pub const VIOLET: u32 = 0x8B5CF6;
    /// Brand indigo.
    pub const INDIGO: u32 = 0x4F46E5;
    /// Brand magenta.
    pub const MAGENTA: u32 = 0xD85AF5;
    /// Brand cyan.
    pub const CYAN: u32 = 0x48C8FF;
    /// Darkest brand colour, the dark canvas.
    pub const MIDNIGHT: u32 = 0x0B0F2B;
    /// Dark surface.
    pub const SURFACE: u32 = 0x171A35;
    /// Raised dark surface.
    pub const SURFACE_RAISED: u32 = 0x222543;
    /// Pale violet used for hover fills and emphasis text.
    pub const LAVENDER: u32 = 0xE8E4FF;
    /// Silver text.
    pub const SILVER: u32 = 0xCBD5E1;
    /// Near-white text.
    pub const WHITE: u32 = 0xFAFAFF;
    /// Dark ink, used on accent fills.
    pub const INK: u32 = 0x111124;
    /// Light surface.
    pub const LIGHT_SURFACE: u32 = 0xFFFFFF;
    /// Muted text on light surfaces.
    pub const LIGHT_MUTED: u32 = 0x55566D;
    /// Action colour on light surfaces.
    pub const ACTION_LIGHT: u32 = 0x5932C8;
    /// Action colour on dark surfaces.
    pub const ACTION_DARK: u32 = 0xB9A5FF;
    /// Focus ring colour.
    pub const FOCUS: u32 = 0xB9A5FF;
    /// Hairline borders (dark).
    pub const LINE: u32 = 0x363A60;
    /// Control borders (dark).
    pub const CONTROL_LINE: u32 = 0x74789D;
    /// Tertiary text (dark).
    pub const SUBTLE: u32 = 0xAAB0CD;
    /// Sidebar background: midnight mixed 86% with black.
    pub const SIDEBAR: u32 = 0x090D25;
    /// Accent tint: violet 18% over the raised surface.
    pub const ACCENT_SURFACE: u32 = 0x352F63;
    /// Online / success green.
    pub const GREEN: u32 = 0xA3C79B;
    /// Danger red used for destructive actions.
    pub const DANGER: u32 = 0xF0788C;
}

/// Spacing scale and fixed layout metrics, in logical pixels.
pub mod spacing {
    /// 2px.
    pub const XXS: f32 = 2.0;
    /// 4px.
    pub const XS: f32 = 4.0;
    /// 8px.
    pub const SM: f32 = 8.0;
    /// 12px.
    pub const MD: f32 = 12.0;
    /// 16px.
    pub const LG: f32 = 16.0;
    /// 24px.
    pub const XL: f32 = 24.0;
    /// 32px.
    pub const XXL: f32 = 32.0;
    /// Width of the desktop sidebar.
    pub const SIDEBAR_WIDTH: f32 = 214.0;
    /// Height of the desktop top bar.
    pub const TOPBAR_HEIGHT: f32 = 64.0;
    /// Height of the desktop player bar.
    pub const PLAYER_HEIGHT: f32 = 84.0;
    /// Width of the queue column.
    pub const QUEUE_WIDTH: f32 = 268.0;
    /// Standard control height.
    pub const CONTROL_HEIGHT: f32 = 36.0;
}

/// Corner radii, in logical pixels.
pub mod radius {
    /// Small corners (cover thumbnails, kbd).
    pub const XS: f32 = 4.0;
    /// Album art corners.
    pub const SM: f32 = 5.0;
    /// Side links.
    pub const MD: f32 = 6.0;
    /// Buttons, inputs, and tabs.
    pub const CONTROL: f32 = 8.0;
    /// Panels, dialogs.
    pub const PANEL: f32 = 14.0;
}

/// Font sizes, in logical pixels.
pub mod font_size {
    /// Uppercase labels.
    pub const LABEL: f32 = 10.0;
    /// Monospace readouts and secondary lines.
    pub const SMALL: f32 = 11.0;
    /// Dense controls.
    pub const CAPTION: f32 = 12.0;
    /// Buttons and track titles.
    pub const BODY: f32 = 13.0;
    /// Default text.
    pub const BASE: f32 = 14.0;
    /// Section headings.
    pub const H2: f32 = 20.0;
    /// Page titles.
    pub const H1: f32 = 34.0;
}

/// Font weights. The bundled Inter faces are 400, 500, 600 and 700, so the
/// mockup's fractional weights map to the nearest bundled one.
pub mod weight {
    use gpui_kit::FontWeight;
    /// Body text.
    pub const REGULAR: FontWeight = FontWeight(400.0);
    /// Labels.
    pub const MEDIUM: FontWeight = FontWeight(500.0);
    /// Button text and titles.
    pub const SEMIBOLD: FontWeight = FontWeight(600.0);
    /// Primary buttons and headings.
    pub const BOLD: FontWeight = FontWeight(700.0);
}

/// The family name of the bundled Inter faces.
pub const FONT_SANS: &str = "Inter";
/// Monospace family for readouts; falls back through the platform.
pub const FONT_MONO: &str = "DejaVu Sans Mono";

/// Light or dark appearance.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Mode {
    /// The dark theme the mockups use.
    #[default]
    Dark,
    /// The light theme. Provisional: colours follow the brand tokens but have not been designed.
    Light,
}

fn c(hex: u32) -> Hsla {
    rgb(hex).into()
}

fn c_alpha(hex: u32, alpha: f32) -> Hsla {
    let mut color: Rgba = rgb(hex);
    color.a = alpha;
    color.into()
}

/// Resolved colour tokens for one [`Mode`].
#[derive(Clone, Debug)]
pub struct Tokens {
    /// Which mode these tokens describe.
    pub mode: Mode,
    /// Main content background.
    pub canvas: Hsla,
    /// Sidebar background.
    pub sidebar: Hsla,
    /// Panel and bar surface.
    pub surface: Hsla,
    /// Raised surface (hover rows, controls).
    pub raised: Hsla,
    /// Hairline border.
    pub line: Hsla,
    /// Control border.
    pub control_line: Hsla,
    /// Primary text.
    pub ink: Hsla,
    /// Secondary text.
    pub muted: Hsla,
    /// Tertiary text.
    pub subtle: Hsla,
    /// Action colour: pressed icons, links, filled primary buttons.
    pub accent: Hsla,
    /// Text on an accent fill.
    pub accent_ink: Hsla,
    /// Tinted accent surface (pressed tabs, tile icons).
    pub accent_surface: Hsla,
    /// Hover colour of filled primary buttons.
    pub accent_hover: Hsla,
    /// Focus ring.
    pub focus: Hsla,
    /// Online / success.
    pub green: Hsla,
    /// Destructive.
    pub danger: Hsla,
    /// Modal scrim.
    pub scrim: Hsla,
    /// Brand violet.
    pub violet: Hsla,
    /// Brand indigo.
    pub indigo: Hsla,
    /// Brand magenta.
    pub magenta: Hsla,
    /// Brand cyan.
    pub cyan: Hsla,
}

impl Tokens {
    /// Tokens for `mode`.
    pub fn for_mode(mode: Mode) -> Self {
        match mode {
            Mode::Dark => Self::dark(),
            Mode::Light => Self::light(),
        }
    }

    /// The dark theme from the mockups.
    pub fn dark() -> Self {
        Self {
            mode: Mode::Dark,
            canvas: c(palette::MIDNIGHT),
            sidebar: c(palette::SIDEBAR),
            surface: c(palette::SURFACE),
            raised: c(palette::SURFACE_RAISED),
            line: c(palette::LINE),
            control_line: c(palette::CONTROL_LINE),
            ink: c(palette::WHITE),
            muted: c(palette::SILVER),
            subtle: c(palette::SUBTLE),
            accent: c(palette::ACTION_DARK),
            accent_ink: c(palette::INK),
            accent_surface: c(palette::ACCENT_SURFACE),
            accent_hover: c(palette::LAVENDER),
            focus: c(palette::FOCUS),
            green: c(palette::GREEN),
            danger: c(palette::DANGER),
            scrim: c_alpha(palette::MIDNIGHT, 0.8),
            violet: c(palette::VIOLET),
            indigo: c(palette::INDIGO),
            magenta: c(palette::MAGENTA),
            cyan: c(palette::CYAN),
        }
    }

    /// A provisional light theme derived from the brand light tokens.
    pub fn light() -> Self {
        Self {
            mode: Mode::Light,
            canvas: c(palette::LIGHT_SURFACE),
            sidebar: c(0xF4F2FF),
            surface: c(0xF8F7FF),
            raised: c(0xEEEBFB),
            line: c(0xD9D6EE),
            control_line: c(0x9A9BB5),
            ink: c(palette::INK),
            muted: c(palette::LIGHT_MUTED),
            subtle: c(0x6E6F88),
            accent: c(palette::ACTION_LIGHT),
            accent_ink: c(palette::WHITE),
            accent_surface: c(0xE6DFFB),
            accent_hover: c(0x4724A8),
            focus: c(palette::ACTION_LIGHT),
            green: c(0x3F7D4A),
            danger: c(0xB3261E),
            scrim: c_alpha(palette::INK, 0.5),
            violet: c(palette::VIOLET),
            indigo: c(palette::INDIGO),
            magenta: c(palette::MAGENTA),
            cyan: c(palette::CYAN),
        }
    }
}

/// Soft brand glow, `0 0 20px #8B5CF644`.
pub fn glow() -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: c_alpha(palette::VIOLET, 0x44 as f32 / 255.0),
        offset: point(px(0.0), px(0.0)),
        blur_radius: px(20.0),
        spread_radius: px(0.0),
        inset: false,
    }]
}

/// Dialog shadow, `0 16px 72px #0009`.
pub fn dialog_shadow() -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: hsla(0.0, 0.0, 0.0, 0x99 as f32 / 255.0),
        offset: point(px(0.0), px(16.0)),
        blur_radius: px(72.0),
        spread_radius: px(0.0),
        inset: false,
    }]
}

/// Menu shadow, `0 12px 32px #0007`.
pub fn menu_shadow() -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: hsla(0.0, 0.0, 0.0, 0x77 as f32 / 255.0),
        offset: point(px(0.0), px(12.0)),
        blur_radius: px(32.0),
        spread_radius: px(0.0),
        inset: false,
    }]
}

/// Shorthand for a pixel size from a token constant.
pub fn px_of(value: f32) -> Pixels {
    px(value)
}

/// Global holder for the active tokens.
#[derive(Clone, Debug)]
pub struct ActiveSegueTokens(pub Tokens);

impl Global for ActiveSegueTokens {}

/// Access to the active tokens from an [`App`].
pub trait ActiveTokens {
    /// The tokens installed by [`apply`], or the dark tokens if none were installed.
    fn tokens(&self) -> Tokens;
}

impl ActiveTokens for App {
    fn tokens(&self) -> Tokens {
        self.try_global::<ActiveSegueTokens>()
            .map(|active| active.0.clone())
            .unwrap_or_else(Tokens::dark)
    }
}

/// Install `tokens` globally and retheme the gpui-component widgets to match.
///
/// Call after `gpui_kit::init(cx)`.
pub fn apply(tokens: Tokens, cx: &mut App) {
    let mode = match tokens.mode {
        Mode::Dark => ThemeMode::Dark,
        Mode::Light => ThemeMode::Light,
    };
    Theme::change(mode, None, cx);
    let t = tokens.clone();
    let theme = Theme::global_mut(cx);
    theme.font_family = FONT_SANS.into();
    theme.mono_font_family = FONT_MONO.into();
    theme.font_size = px(font_size::BASE);
    theme.radius = px(radius::CONTROL);
    theme.radius_lg = px(radius::PANEL);
    theme.shadow = false;
    theme.focus_ring = true;

    let colors = &mut theme.colors;
    colors.background = t.canvas;
    colors.foreground = t.ink;
    colors.border = t.line;
    colors.input = t.control_line;
    colors.ring = t.focus;
    colors.caret = t.accent;
    colors.selection = t.accent_surface;
    colors.muted = t.raised;
    colors.muted_foreground = t.muted;
    colors.accent = t.raised;
    colors.accent_foreground = t.ink;
    colors.popover = t.raised;
    colors.popover_foreground = t.ink;
    colors.primary = t.accent;
    colors.primary_hover = t.accent_hover;
    colors.primary_active = t.accent_hover;
    colors.primary_foreground = t.accent_ink;
    colors.secondary = t.raised;
    colors.secondary_hover = t.accent_surface;
    colors.secondary_active = t.accent_surface;
    colors.secondary_foreground = t.ink;
    colors.link = t.accent;
    colors.link_hover = t.accent_hover;
    colors.link_active = t.accent_hover;
    colors.list = t.canvas;
    colors.list_even = t.canvas;
    colors.list_hover = t.raised;
    colors.list_active = t.accent_surface;
    colors.list_active_border = t.accent;
    colors.list_head = t.raised;
    colors.sidebar = t.sidebar;
    colors.sidebar_foreground = t.muted;
    colors.sidebar_border = t.line;
    colors.sidebar_accent = t.raised;
    colors.sidebar_accent_foreground = t.ink;
    colors.sidebar_primary = t.accent;
    colors.sidebar_primary_foreground = t.accent_ink;
    colors.slider_bar = t.accent;
    colors.slider_thumb = t.accent;
    colors.progress_bar = t.accent;
    colors.switch = t.control_line;
    colors.switch_thumb = t.ink;
    colors.tab = t.canvas;
    colors.tab_active = t.accent_surface;
    colors.tab_active_foreground = t.accent;
    colors.tab_foreground = t.muted;
    colors.tab_bar = t.canvas;
    colors.table = t.canvas;
    colors.table_even = t.canvas;
    colors.table_head = t.raised;
    colors.table_head_foreground = t.muted;
    colors.table_hover = t.raised;
    colors.table_active = t.accent_surface;
    colors.table_active_border = t.accent;
    colors.table_row_border = t.line;
    colors.title_bar = t.sidebar;
    colors.title_bar_border = t.line;
    colors.scrollbar = Hsla { a: 0.0, ..t.canvas };
    colors.scrollbar_thumb = t.line;
    colors.scrollbar_thumb_hover = t.control_line;
    colors.success = t.green;
    colors.danger = t.danger;
    colors.drag_border = t.accent;
    colors.drop_target = t.accent_surface;
    colors.skeleton = t.raised;
    colors.group_box = t.surface;
    colors.button = t.raised;
    colors.button_hover = t.accent_surface;
    colors.button_active = t.accent_surface;
    colors.button_foreground = t.ink;
    colors.button_primary = t.accent;
    colors.button_primary_hover = t.accent_hover;
    colors.button_primary_active = t.accent_hover;
    colors.button_primary_foreground = t.accent_ink;
    cx.set_global(ActiveSegueTokens(tokens));
}

/// The default text weight constant, re-exported for convenience.
pub const DEFAULT_WEIGHT: FontWeight = weight::REGULAR;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brand_palette_matches_tokens_css() {
        assert_eq!(palette::VIOLET, 0x8B5CF6);
        assert_eq!(palette::MIDNIGHT, 0x0B0F2B);
        assert_eq!(palette::SURFACE, 0x171A35);
        assert_eq!(palette::SURFACE_RAISED, 0x222543);
        assert_eq!(palette::ACTION_DARK, 0xB9A5FF);
        assert_eq!(palette::FOCUS, 0xB9A5FF);
        assert_eq!(palette::WHITE, 0xFAFAFF);
    }

    #[test]
    fn derived_colours_match_mockup_mixes() {
        // sidebar = midnight 86% + black 14%
        let mix = |v: u32| (v as f32 * 0.86).round() as u32;
        let expected = (mix(0x0B) << 16) | (mix(0x0F) << 8) | mix(0x2B);
        assert_eq!(palette::SIDEBAR, expected);
        // accent surface = violet 18% + raised 82%
        let blend = |a: u32, b: u32| (a as f32 * 0.18 + b as f32 * 0.82).round() as u32;
        let expected = (blend(0x8B, 0x22) << 16) | (blend(0x5C, 0x25) << 8) | blend(0xF6, 0x43);
        assert_eq!(palette::ACCENT_SURFACE, expected);
    }

    #[test]
    fn dark_tokens_use_dark_canvas() {
        let t = Tokens::dark();
        assert_eq!(t.mode, Mode::Dark);
        assert!(t.canvas.l < 0.2);
        assert!(t.ink.l > 0.9);
        assert_eq!(Tokens::for_mode(Mode::Light).mode, Mode::Light);
        assert!(Tokens::light().canvas.l > 0.9);
    }

    #[test]
    fn scale_is_monotonic() {
        let scale = [
            spacing::XXS,
            spacing::XS,
            spacing::SM,
            spacing::MD,
            spacing::LG,
            spacing::XL,
            spacing::XXL,
        ];
        assert!(scale.windows(2).all(|pair| pair[0] < pair[1]));
        assert_eq!(radius::CONTROL, 8.0);
        assert_eq!(radius::PANEL, 14.0);
    }

    #[test]
    fn shadows_follow_mockup() {
        assert_eq!(glow()[0].blur_radius, px(20.0));
        assert_eq!(dialog_shadow()[0].blur_radius, px(72.0));
        assert_eq!(menu_shadow()[0].offset.y, px(12.0));
    }
}
