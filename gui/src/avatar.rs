use crate::{mock_data::Avatar, theme::radius};
use gpui::{
    FontWeight, Hsla, IntoElement, ParentElement, Pixels, Styled, div, hsla, linear_color_stop,
    linear_gradient, white,
};

/// A circular avatar for a chat or sender.
///
/// Renders initials on a solid hue-derived color, or a two-stop gradient
/// standing in for a photo. The hues come from mock data. This maps them to
/// display colors at a fixed saturation and lightness so avatars share a
/// consistent vividness.
pub fn avatar_circle(avatar: &Avatar, size: Pixels) -> impl IntoElement + use<> {
    let base = div()
        .size(size)
        .flex_none()
        .rounded(radius::PILL)
        .overflow_hidden()
        .flex()
        .items_center()
        .justify_center();

    match avatar {
        Avatar::Initials { initials, hue } => base
            .bg(avatar_color(*hue))
            .text_color(white())
            .text_size(size * 0.38)
            .font_weight(FontWeight::SEMIBOLD)
            .child(*initials),
        Avatar::Gradient { start_hue, end_hue } => base.bg(linear_gradient(
            135.,
            linear_color_stop(avatar_color(*start_hue), 0.),
            linear_color_stop(avatar_color(*end_hue), 1.),
        )),
    }
}

fn avatar_color(hue: f32) -> Hsla {
    hsla(hue / 360.0, 0.5, 0.55, 1.0)
}
