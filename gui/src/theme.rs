use gpui::{FontWeight, Global, Hsla, Pixels, hsla, px};

/// The full set of semantic color tokens for one visual theme.
///
/// Components never name raw colors. Each reads a role from the [`Theme`]
/// installed as a gpui global, so the whole palette swaps by installing a
/// different token set. Only color varies between light and dark, so this
/// struct carries the colors and the per-sender [`Theme::name_palette`],
/// while the theme-independent scales (typography, spacing, radius) live as
/// constants on [`Theme`] and in the [`space`] and [`radius`] modules.
///
/// See also:
/// - [`Theme::dark`] for the primary palette and the accent rationale.
/// - [`Theme::light`] for the second token set.
#[derive(Clone)]
pub struct Theme {
    /// Deepest background, behind every pane.
    pub bg_base: Hsla,
    /// Raised panel fill behind the app rail, composer, and search field.
    pub bg_surface: Hsla,
    /// Fill for an interactive row or button under the pointer.
    pub bg_hover: Hsla,
    /// Fill for the selected chat row, an accent-tinted surface rather than the raw accent.
    pub bg_selected: Hsla,
    /// The single brand accent, used for badges, ticks, and the active app-rail indicator.
    pub accent: Hsla,
    /// Primary reading color for names and message bodies.
    pub text_primary: Hsla,
    /// Muted color for previews, timestamps, and subtitles.
    pub text_secondary: Hsla,
    /// Neutral surface fill for incoming message bubbles.
    pub bubble_in: Hsla,
    /// Deep accent-tinted fill for outgoing message bubbles, kept dark
    /// enough that [`Theme::text_primary`] stays legible on it.
    pub bubble_out: Hsla,
    /// Unread-count badge fill for active chats.
    pub badge: Hsla,
    /// Gray unread-count badge fill for muted chats, so they read as quiet.
    pub badge_muted: Hsla,
    /// Presence dot for online contacts.
    pub online: Hsla,
    /// Hairline separator between rows and regions.
    pub divider: Hsla,

    /// Per-sender name colors for group chats, indexed by a sender's color
    /// index. Every entry is tuned to stay legible on the theme's surfaces;
    /// callers index modulo the length so any sender count is safe.
    pub name_palette: Vec<Hsla>,
}

/// One role in the type scale, pairing a size, weight, and line height.
///
/// Line height travels with size so callers set a consistent vertical
/// rhythm without re-deriving it. For single-line roles it matches the row
/// the text sits in.
#[derive(Clone, Copy)]
pub struct TextToken {
    pub size: Pixels,
    pub weight: FontWeight,
    pub line_height: Pixels,
}

impl Global for Theme {}

impl Theme {
    /// Chat name in a list row.
    pub const CHAT_NAME: TextToken = TextToken {
        size: px(15.),
        weight: FontWeight::SEMIBOLD,
        line_height: px(20.),
    };
    /// Single-line last-message preview in a list row.
    pub const PREVIEW: TextToken = TextToken {
        size: px(13.),
        weight: FontWeight::NORMAL,
        line_height: px(18.),
    };
    /// Timestamps in rows and in message metadata.
    pub const TIMESTAMP: TextToken = TextToken {
        size: px(12.),
        weight: FontWeight::NORMAL,
        line_height: px(16.),
    };
    /// Message body text, at a comfortable size and line height for reading.
    pub const BODY: TextToken = TextToken {
        size: px(14.),
        weight: FontWeight::NORMAL,
        line_height: px(20.),
    };
    /// Fine print for in-bubble time and tick state.
    pub const METADATA: TextToken = TextToken {
        size: px(11.),
        weight: FontWeight::MEDIUM,
        line_height: px(14.),
    };

    /// The primary dark theme.
    ///
    /// The accent is an "iris" violet rather than the messaging-app default
    /// of Telegram/Signal blue. It sits deliberately off the ~200-degree
    /// blue convention while avoiding the warm-clay and acid-green tones
    /// common to generated palettes. Violet stays calm on near-black
    /// surfaces, reads as one ownable brand mark, and holds up both small
    /// (badges, ticks, the active app-rail indicator) and as a tinted bubble.
    pub fn dark() -> Self {
        Self {
            bg_base: hsl(228., 14., 10.),
            bg_surface: hsl(228., 13., 14.),
            bg_hover: hsl(228., 12., 20.),
            bg_selected: hsl(258., 38., 26.),
            accent: hsl(258., 70., 66.),
            text_primary: hsl(228., 18., 94.),
            text_secondary: hsl(228., 10., 62.),
            bubble_in: hsl(228., 12., 18.),
            bubble_out: hsl(258., 32., 30.),
            badge: hsl(258., 70., 66.),
            badge_muted: hsl(228., 8., 42.),
            online: hsl(145., 58., 50.),
            divider: hsl(228., 10., 22.),
            name_palette: vec![
                hsl(4., 70., 68.),
                hsl(32., 75., 62.),
                hsl(145., 52., 58.),
                hsl(190., 62., 60.),
                hsl(275., 66., 74.),
                hsl(322., 60., 70.),
                hsl(95., 44., 60.),
                hsl(215., 68., 68.),
            ],
        }
    }

    /// A light token set, provided so a future theme toggle is a second set
    /// of the same names rather than a rework. Not yet wired to a control.
    pub fn light() -> Self {
        Self {
            bg_base: hsl(228., 20., 98.),
            bg_surface: hsl(0., 0., 100.),
            bg_hover: hsl(228., 16., 93.),
            bg_selected: hsl(258., 52., 90.),
            accent: hsl(258., 60., 55.),
            text_primary: hsl(228., 24., 14.),
            text_secondary: hsl(228., 8., 44.),
            bubble_in: hsl(0., 0., 100.),
            bubble_out: hsl(258., 66., 90.),
            badge: hsl(258., 60., 55.),
            badge_muted: hsl(228., 8., 66.),
            online: hsl(145., 55., 42.),
            divider: hsl(228., 14., 88.),
            name_palette: vec![
                hsl(4., 62., 48.),
                hsl(32., 70., 42.),
                hsl(145., 50., 36.),
                hsl(190., 60., 40.),
                hsl(275., 56., 52.),
                hsl(322., 52., 48.),
                hsl(95., 42., 38.),
                hsl(215., 62., 50.),
            ],
        }
    }
}

/// Spacing scale, in pixels. Telegram-style density: tight steps for
/// in-row and intra-group gaps, wider steps for region padding.
pub mod space {
    use gpui::{Pixels, px};

    pub const XXS: Pixels = px(2.);
    pub const XS: Pixels = px(4.);
    pub const SM: Pixels = px(8.);
    pub const MD: Pixels = px(12.);
    pub const LG: Pixels = px(16.);
    pub const XL: Pixels = px(20.);
    pub const XXL: Pixels = px(24.);
}

/// Corner-radius scale, in pixels.
pub mod radius {
    use gpui::{Pixels, px};

    /// A subtle round for rows and buttons.
    pub const SM: Pixels = px(6.);
    pub const MD: Pixels = px(10.);
    /// Message bubbles.
    pub const LG: Pixels = px(16.);
    /// The reduced corner on the tail bubble of a message group.
    pub const TAIL: Pixels = px(4.);
    /// Fully round for avatars, pills, and unread badges.
    pub const PILL: Pixels = px(999.);
}

/// Build an opaque color from human-friendly HSL degrees and percentages.
///
/// gpui's [`hsla`] takes normalized 0..1 channels. Authoring the palette in
/// degrees (0..360) and percent (0..100) keeps the token table readable and
/// makes hover/selected variants easy to derive by eye.
fn hsl(h: f32, s: f32, l: f32) -> Hsla {
    hsla(h / 360.0, s / 100.0, l / 100.0, 1.0)
}
