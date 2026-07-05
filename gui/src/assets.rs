use gpui::{AssetSource, Result, SharedString, Svg, svg};
use std::borrow::Cow;

/// The embedded icon set, keyed by name (no `icons/` prefix, no `.svg`
/// suffix). Each is a monochrome line SVG; gpui rasterizes it to an alpha
/// mask and tints it by `text_color`, so the authored stroke color is
/// irrelevant.
const ICONS: &[(&str, &[u8])] = &[
    ("chat", include_bytes!("../assets/icons/chat.svg")),
    ("gif", include_bytes!("../assets/icons/gif.svg")),
    ("wiki", include_bytes!("../assets/icons/wiki.svg")),
    ("calendar", include_bytes!("../assets/icons/calendar.svg")),
    ("settings", include_bytes!("../assets/icons/settings.svg")),
    ("search", include_bytes!("../assets/icons/search.svg")),
    ("phone", include_bytes!("../assets/icons/phone.svg")),
    ("more", include_bytes!("../assets/icons/more.svg")),
    ("paperclip", include_bytes!("../assets/icons/paperclip.svg")),
    ("smiley", include_bytes!("../assets/icons/smiley.svg")),
    ("send", include_bytes!("../assets/icons/send.svg")),
    ("mic", include_bytes!("../assets/icons/mic.svg")),
    ("pin", include_bytes!("../assets/icons/pin.svg")),
    (
        "check-single",
        include_bytes!("../assets/icons/check-single.svg"),
    ),
    (
        "check-double",
        include_bytes!("../assets/icons/check-double.svg"),
    ),
    (
        "bell-slash",
        include_bytes!("../assets/icons/bell-slash.svg"),
    ),
    ("play", include_bytes!("../assets/icons/play.svg")),
    ("image", include_bytes!("../assets/icons/image.svg")),
];

/// An [`AssetSource`] backed entirely by [`include_bytes!`], so the binary
/// carries its icons with no filesystem access at runtime.
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let name = path
            .strip_prefix("icons/")
            .and_then(|rest| rest.strip_suffix(".svg"));
        Ok(name
            .and_then(|name| ICONS.iter().find(|(key, _)| *key == name))
            .map(|(_, bytes)| Cow::Borrowed(*bytes)))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        Ok(ICONS
            .iter()
            .map(|(name, _)| SharedString::from(format!("icons/{name}.svg")))
            .filter(|asset_path| asset_path.starts_with(path))
            .collect())
    }
}

/// A tintable icon element for `name`, e.g. `icon("search")`.
///
/// Only the SVG path is set. The caller sizes the icon and sets its
/// `text_color`, which becomes the fill.
pub fn icon(name: &str) -> Svg {
    svg().path(format!("icons/{name}.svg"))
}
