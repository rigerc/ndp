//! Bundled assets: Inter fonts, Segue logos, and the Segue icon set.
//!
//! [`Assets`] layers these over gpui-kit's default assets. Segue files are served under
//! the `segue/` prefix (`segue/icons/play.svg`, `segue/logo/symbol-small.svg`) so they
//! never shadow the Lucide icons that gpui-component widgets load from `icons/`.

use std::borrow::Cow;

use gpui_kit::{App, AssetSource, Result, SharedString};
use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "assets"]
struct Embedded;

/// Prefix under which Segue assets are served.
pub const PREFIX: &str = "segue/";

/// Logo with wordmark for dark backgrounds.
pub const LOGO_HORIZONTAL: &str = "segue/logo/horizontal-on-dark.svg";
/// Small single-colour symbol.
pub const LOGO_SYMBOL: &str = "segue/logo/symbol-small.svg";
/// Favicon-sized symbol.
pub const LOGO_FAVICON: &str = "segue/logo/favicon.svg";

/// Inter faces that are registered with the text system, as `(asset path)`.
pub const FONT_FILES: [&str; 4] = [
    "segue/fonts/Inter-Regular.ttf",
    "segue/fonts/Inter-Medium.ttf",
    "segue/fonts/Inter-SemiBold.ttf",
    "segue/fonts/Inter-Bold.ttf",
];

/// Path of the Segue icon `name` (without extension).
pub fn icon_path(name: &str) -> SharedString {
    format!("{PREFIX}icons/{name}.svg").into()
}

/// The asset source: Segue assets first, then gpui-kit's defaults.
#[derive(Clone, Copy, Debug, Default)]
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if let Some(rest) = path.strip_prefix(PREFIX) {
            return Ok(Embedded::get(rest).map(|file| file.data));
        }
        gpui_kit::assets::Assets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut found: Vec<SharedString> = Embedded::iter()
            .map(|name| format!("{PREFIX}{name}"))
            .filter(|name| name.starts_with(path))
            .map(Into::into)
            .collect();
        found.extend(gpui_kit::assets::Assets.list(path)?);
        Ok(found)
    }
}

/// Register the bundled Inter faces with the text system.
pub fn register_fonts(cx: &App) {
    let mut fonts = Vec::new();
    for path in FONT_FILES {
        match Assets.load(path) {
            Ok(Some(data)) => fonts.push(data),
            _ => tracing::warn!(path, "bundled font is missing"),
        }
    }
    if let Err(error) = cx.text_system().add_fonts(fonts) {
        tracing::warn!(%error, "could not register Inter");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_from_the_mockup_is_bundled() {
        for name in [
            "album", "arrow", "back", "camera", "check", "chevron", "close", "clock", "columns",
            "desktop", "down", "filter", "heart", "home", "library", "lyrics", "music", "next",
            "pause", "phone", "play", "plus", "prev", "queue", "repeat", "rules", "search",
            "settings", "shuffle", "trash", "volume", "wave",
        ] {
            let path = icon_path(name);
            let data = Assets.load(&path).unwrap();
            assert!(data.is_some(), "missing icon {name}");
        }
    }

    #[test]
    fn fonts_and_logos_are_bundled() {
        for path in FONT_FILES
            .iter()
            .chain([&LOGO_SYMBOL, &LOGO_HORIZONTAL, &LOGO_FAVICON])
        {
            assert!(Assets.load(path).unwrap().is_some(), "missing {path}");
        }
    }

    #[test]
    fn icons_follow_the_house_style() {
        let data = Assets.load(&icon_path("search")).unwrap().unwrap();
        let svg = std::str::from_utf8(&data).unwrap();
        assert!(svg.contains("viewBox=\"0 0 24 24\""));
        assert!(svg.contains("stroke=\"currentColor\""));
        assert!(svg.contains("stroke-linecap=\"round\""));
    }
}
