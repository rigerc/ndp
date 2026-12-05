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
use gpui_kit::{
    App, BoxShadow, FontWeight, Global, Hsla, Pixels, Rgba, WindowBackgroundAppearance, hsla,
    point, px, rgb,
};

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
    /// Main content background. Translucent when the window opacity is below 100.
    pub canvas: Hsla,
    /// Sidebar background. Translucent when the window opacity is below 100.
    pub sidebar: Hsla,
    /// Panel and bar surface. Translucent when the window opacity is below 100.
    pub surface: Hsla,
    /// Player bar background. Translucent when the bar's opacity is below 100.
    pub player_bar: Hsla,
    /// The canvas colour, always opaque. For inputs and other small controls.
    pub canvas_solid: Hsla,
    /// The surface colour, always opaque. For dialogs and inputs.
    pub surface_solid: Hsla,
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
            player_bar: c(palette::SURFACE),
            canvas_solid: c(palette::MIDNIGHT),
            surface_solid: c(palette::SURFACE),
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
            player_bar: c(0xF8F7FF),
            canvas_solid: c(palette::LIGHT_SURFACE),
            surface_solid: c(0xF8F7FF),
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

/// An accent colour preset.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Accent {
    /// The brand violet.
    #[default]
    Violet,
    /// Cyan.
    Cyan,
    /// Magenta.
    Magenta,
    /// Green.
    Green,
    /// Amber.
    Amber,
}

/// The colours an [`Accent`] contributes, as `0xRRGGBB`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AccentColours {
    /// The saturated brand hue; tinted into `accent_surface`.
    pub brand: u32,
    /// The action colour for text, icons and fills on dark surfaces.
    pub action: u32,
    /// The pale hover colour of filled primary buttons.
    pub hover: u32,
}

impl Accent {
    /// Every preset, in display order.
    pub const ALL: [Accent; 5] = [
        Accent::Violet,
        Accent::Cyan,
        Accent::Magenta,
        Accent::Green,
        Accent::Amber,
    ];

    /// The preset's name.
    pub fn label(self) -> &'static str {
        match self {
            Accent::Violet => "Violet",
            Accent::Cyan => "Cyan",
            Accent::Magenta => "Magenta",
            Accent::Green => "Green",
            Accent::Amber => "Amber",
        }
    }

    /// The preset's colours.
    pub fn colours(self) -> AccentColours {
        let (brand, action, hover) = match self {
            Accent::Violet => (palette::VIOLET, palette::ACTION_DARK, palette::LAVENDER),
            Accent::Cyan => (palette::CYAN, 0x6FD6FF, 0xD4F3FF),
            Accent::Magenta => (palette::MAGENTA, 0xE79BFF, 0xF8E1FF),
            Accent::Green => (0x4CC38A, 0x7EE0AE, 0xD9F7E8),
            Accent::Amber => (0xF5A524, 0xFFC857, 0xFFEFC8),
        };
        AccentColours {
            brand,
            action,
            hover,
        }
    }
}

/// A background tone preset.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Background {
    /// The brand midnight blue.
    #[default]
    Midnight,
    /// A desaturated grey-blue.
    Neutral,
    /// Near black, for OLED screens.
    Black,
}

/// The neutral colours a [`Background`] contributes, as `0xRRGGBB`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BackgroundColours {
    /// Main content background.
    pub canvas: u32,
    /// Panel and bar surface.
    pub surface: u32,
    /// Raised surface.
    pub raised: u32,
    /// Hairline border.
    pub line: u32,
    /// Control border.
    pub control_line: u32,
    /// Secondary text.
    pub muted: u32,
    /// Tertiary text.
    pub subtle: u32,
}

impl Background {
    /// Every preset, in display order.
    pub const ALL: [Background; 3] = [Background::Midnight, Background::Neutral, Background::Black];

    /// The preset's name.
    pub fn label(self) -> &'static str {
        match self {
            Background::Midnight => "Midnight",
            Background::Neutral => "Neutral",
            Background::Black => "Black",
        }
    }

    /// The preset's colours.
    pub fn colours(self) -> BackgroundColours {
        match self {
            Background::Midnight => BackgroundColours {
                canvas: palette::MIDNIGHT,
                surface: palette::SURFACE,
                raised: palette::SURFACE_RAISED,
                line: palette::LINE,
                control_line: palette::CONTROL_LINE,
                muted: palette::SILVER,
                subtle: palette::SUBTLE,
            },
            Background::Neutral => BackgroundColours {
                canvas: 0x14171C,
                surface: 0x1D2128,
                raised: 0x292E37,
                line: 0x383E49,
                control_line: 0x737A88,
                muted: palette::SILVER,
                subtle: 0xA6ADBB,
            },
            Background::Black => BackgroundColours {
                canvas: 0x050507,
                surface: 0x111115,
                raised: 0x1C1C22,
                line: 0x2D2D35,
                control_line: 0x6E6E7A,
                muted: palette::SILVER,
                subtle: 0xA2A2AE,
            },
        }
    }
}

/// Mixes `a` and `b` per channel: `wa` of `a` plus `1 - wa` of `b`, rounded.
pub fn mix(a: u32, b: u32, wa: f64) -> u32 {
    let channel = |shift: u32| {
        let x = f64::from((a >> shift) & 0xFF);
        let y = f64::from((b >> shift) & 0xFF);
        (x * wa + y * (1.0 - wa)).round() as u32
    };
    (channel(16) << 16) | (channel(8) << 8) | channel(0)
}

/// How much brand colour tints `accent_surface`.
const ACCENT_TINT: f64 = 0.18;
/// How much of the canvas remains in the sidebar (the rest is black).
const SIDEBAR_KEEP: f64 = 0.86;

/// The user's colour, transparency and blur choices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    /// Accent preset.
    pub accent: Accent,
    /// Background tone preset.
    pub background: Background,
    /// Window opacity in percent, `50..=100`.
    pub opacity: u8,
    /// Blur behind a translucent window.
    pub blur: bool,
    /// Player bar opacity in percent, `50..=100`.
    pub bar_opacity: u8,
    /// Blur behind a translucent player bar.
    pub bar_blur: bool,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            accent: Accent::default(),
            background: Background::default(),
            opacity: 100,
            blur: false,
            bar_opacity: 100,
            bar_blur: false,
        }
    }
}

impl Look {
    /// The tokens for this look, with the opacity applied.
    pub fn tokens(self) -> Tokens {
        Tokens::from_options(self.accent, self.background)
            .with_opacity(self.opacity)
            .with_bar_opacity(self.bar_opacity)
    }

    /// The window background the platform should use. The system blurs the whole
    /// window at once, so blur is on when any see-through part asks for it.
    pub fn window_background(self) -> WindowBackgroundAppearance {
        let window_blur = self.opacity < 100 && self.blur;
        let bar_blur = self.bar_opacity < 100 && self.bar_blur;
        window_background(self.opacity.min(self.bar_opacity), window_blur || bar_blur)
    }
}

/// The window background for an opacity percentage: opaque at 100, otherwise
/// blurred when `blur` is on and plain transparent when it is off.
pub fn window_background(opacity: u8, blur: bool) -> WindowBackgroundAppearance {
    if opacity >= 100 {
        WindowBackgroundAppearance::Opaque
    } else if blur {
        WindowBackgroundAppearance::Blurred
    } else {
        WindowBackgroundAppearance::Transparent
    }
}

impl Tokens {
    /// The dark tokens for an accent and a background tone. The default options give
    /// exactly [`Tokens::dark`].
    pub fn from_options(accent: Accent, background: Background) -> Self {
        let a = accent.colours();
        let b = background.colours();
        let sidebar = mix(b.canvas, 0x000000, SIDEBAR_KEEP);
        let accent_surface = mix(a.brand, b.raised, ACCENT_TINT);
        Self {
            canvas: c(b.canvas),
            sidebar: c(sidebar),
            surface: c(b.surface),
            player_bar: c(b.surface),
            canvas_solid: c(b.canvas),
            surface_solid: c(b.surface),
            raised: c(b.raised),
            line: c(b.line),
            control_line: c(b.control_line),
            muted: c(b.muted),
            subtle: c(b.subtle),
            accent: c(a.action),
            accent_surface: c(accent_surface),
            accent_hover: c(a.hover),
            focus: c(a.action),
            scrim: c_alpha(b.canvas, 0.8),
            ..Self::dark()
        }
    }

    /// These tokens with the window opacity applied as alpha to the large backgrounds
    /// only: `canvas`, `sidebar` and `surface`. Everything else, including the `*_solid`
    /// copies, stays opaque. 100 changes nothing.
    pub fn with_opacity(mut self, percent: u8) -> Self {
        if percent < 100 {
            let alpha = f32::from(percent) / 100.0;
            self.canvas.a = alpha;
            self.sidebar.a = alpha;
            self.surface.a = alpha;
        }
        self
    }

    /// These tokens with the player bar's opacity applied to `player_bar`.
    /// 100 changes nothing.
    pub fn with_bar_opacity(mut self, percent: u8) -> Self {
        if percent < 100 {
            self.player_bar.a = f32::from(percent) / 100.0;
        }
        self
    }

    /// Whether any background is see-through.
    pub fn translucent(&self) -> bool {
        [self.canvas, self.sidebar, self.surface, self.player_bar]
            .iter()
            .any(|color| color.a < 1.0)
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
    // `Theme::update` copies each edited colour into the theme's render tokens;
    // editing through `global_mut` would leave those at the stock theme.
    Theme::update(cx, |theme| retheme(theme, &t));
    // The window root paints `tokens.background` under the whole shell. Every shell
    // region paints its own background, so a see-through look clears the root
    // instead of stacking a second layer of alpha under each region.
    if t.translucent() {
        Theme::global_mut(cx).tokens.background = gpui_kit::transparent_black().into();
    }
    cx.set_global(ActiveSegueTokens(tokens));
}

/// Copy the Segue tokens onto the gpui-component theme.
fn retheme(theme: &mut Theme, t: &Tokens) {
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
}

/// The default text weight constant, re-exported for convenience.
pub const DEFAULT_WEIGHT: FontWeight = weight::REGULAR;

#[cfg(test)]
mod tests {
    use super::*;

    fn hex_of(color: Hsla) -> u32 {
        let rgba: Rgba = color.into();
        let byte = |v: f32| (v * 255.0).round() as u32;
        (byte(rgba.r) << 16) | (byte(rgba.g) << 8) | byte(rgba.b)
    }

    fn luminance(hex: u32) -> f64 {
        let lin = |shift: u32| {
            let v = f64::from((hex >> shift) & 0xFF) / 255.0;
            if v <= 0.03928 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(16) + 0.7152 * lin(8) + 0.0722 * lin(0)
    }

    fn contrast(a: u32, b: u32) -> f64 {
        let (la, lb) = (luminance(a), luminance(b));
        (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
    }

    #[test]
    fn default_options_give_the_dark_tokens() {
        let a = Tokens::from_options(Accent::default(), Background::default());
        let b = Tokens::dark();
        assert_eq!(a.mode, b.mode);
        assert_eq!(a.canvas, b.canvas);
        assert_eq!(a.sidebar, b.sidebar);
        assert_eq!(a.surface, b.surface);
        assert_eq!(a.canvas_solid, b.canvas_solid);
        assert_eq!(a.surface_solid, b.surface_solid);
        assert_eq!(a.raised, b.raised);
        assert_eq!(a.line, b.line);
        assert_eq!(a.control_line, b.control_line);
        assert_eq!(a.ink, b.ink);
        assert_eq!(a.muted, b.muted);
        assert_eq!(a.subtle, b.subtle);
        assert_eq!(a.accent, b.accent);
        assert_eq!(a.accent_ink, b.accent_ink);
        assert_eq!(a.accent_surface, b.accent_surface);
        assert_eq!(a.accent_hover, b.accent_hover);
        assert_eq!(a.focus, b.focus);
        assert_eq!(a.green, b.green);
        assert_eq!(a.danger, b.danger);
        assert_eq!(a.scrim, b.scrim);
        assert_eq!(a.violet, b.violet);
        assert_eq!(a.indigo, b.indigo);
        assert_eq!(a.magenta, b.magenta);
        assert_eq!(a.cyan, b.cyan);
        assert_eq!(Look::default().tokens().canvas, b.canvas);
    }

    #[test]
    fn presets_derive_the_mockup_mixes() {
        for accent in Accent::ALL {
            for background in Background::ALL {
                let t = Tokens::from_options(accent, background);
                let (a, b) = (accent.colours(), background.colours());
                assert_eq!(hex_of(t.sidebar), mix(b.canvas, 0, 0.86));
                assert_eq!(hex_of(t.accent_surface), mix(a.brand, b.raised, 0.18));
                assert_eq!(hex_of(t.accent), a.action);
                assert_eq!(hex_of(t.focus), a.action);
            }
        }
    }

    #[test]
    fn every_preset_pair_is_readable() {
        for accent in Accent::ALL {
            for background in Background::ALL {
                let (a, b) = (accent.colours(), background.colours());
                let name = format!("{} on {}", accent.label(), background.label());
                assert!(
                    contrast(palette::INK, a.action) >= 4.5,
                    "ink on accent: {name}"
                );
                assert!(
                    contrast(a.action, b.canvas) >= 3.0,
                    "accent on canvas: {name}"
                );
                assert!(
                    contrast(a.action, b.surface) >= 3.0,
                    "accent on surface: {name}"
                );
                assert!(
                    contrast(palette::WHITE, b.canvas) >= 7.0,
                    "ink on canvas: {name}"
                );
                assert!(
                    contrast(palette::WHITE, b.surface) >= 7.0,
                    "ink on surface: {name}"
                );
                assert!(
                    contrast(b.muted, b.canvas) >= 7.0,
                    "muted on canvas: {name}"
                );
            }
        }
    }

    #[test]
    fn opacity_touches_only_the_large_backgrounds() {
        let base = Tokens::dark();
        let t = base.clone().with_opacity(60);
        assert_eq!(t.canvas.a, 0.6);
        assert_eq!(t.sidebar.a, 0.6);
        assert_eq!(t.surface.a, 0.6);
        assert_eq!(Hsla { a: 1.0, ..t.canvas }, base.canvas);
        assert_eq!(t.canvas_solid, base.canvas_solid);
        assert_eq!(t.surface_solid, base.surface_solid);
        assert_eq!(t.raised, base.raised);
        assert_eq!(t.line, base.line);
        assert_eq!(t.accent, base.accent);
        assert_eq!(t.scrim, base.scrim);
        assert_eq!(t.accent_surface, base.accent_surface);
    }

    #[test]
    fn full_opacity_changes_nothing() {
        let base = Tokens::dark();
        let t = base.clone().with_opacity(100);
        assert_eq!(t.canvas, base.canvas);
        assert_eq!(t.sidebar, base.sidebar);
        assert_eq!(t.surface, base.surface);
    }

    #[test]
    fn the_bar_opacity_touches_only_the_player_bar() {
        let base = Tokens::dark();
        let t = base.clone().with_opacity(60).with_bar_opacity(80);
        assert_eq!(t.player_bar.a, 0.8);
        assert_eq!(t.surface.a, 0.6);
        assert_eq!(
            Hsla {
                a: 1.0,
                ..t.player_bar
            },
            base.player_bar
        );
        let window_only = base.clone().with_opacity(60);
        assert_eq!(window_only.player_bar, base.player_bar);
        assert!(window_only.translucent());
        assert!(base.clone().with_bar_opacity(90).translucent());
        assert!(!base.translucent());
    }

    #[test]
    fn a_see_through_bar_or_window_sets_the_window_background() {
        let look = |opacity, blur, bar_opacity, bar_blur| {
            Look {
                opacity,
                blur,
                bar_opacity,
                bar_blur,
                ..Look::default()
            }
            .window_background()
        };
        use WindowBackgroundAppearance::{Blurred, Opaque, Transparent};
        assert_eq!(look(100, true, 100, true), Opaque);
        assert_eq!(look(100, false, 70, false), Transparent);
        assert_eq!(look(100, false, 70, true), Blurred);
        assert_eq!(look(80, false, 100, true), Transparent);
        assert_eq!(look(80, true, 100, false), Blurred);
        assert_eq!(look(80, false, 70, true), Blurred);
    }

    #[test]
    fn the_window_background_follows_opacity_and_blur() {
        assert_eq!(
            window_background(100, true),
            WindowBackgroundAppearance::Opaque
        );
        assert_eq!(
            window_background(100, false),
            WindowBackgroundAppearance::Opaque
        );
        assert_eq!(
            window_background(80, false),
            WindowBackgroundAppearance::Transparent
        );
        assert_eq!(
            window_background(80, true),
            WindowBackgroundAppearance::Blurred
        );
    }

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
