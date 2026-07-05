use crate::theme::radius;
use gpui::{Animation, AnimationExt, Hsla, IntoElement, ParentElement, Styled, div, linear, px};
use std::{f32::consts::PI, time::Duration};

/// An animated three-dot "typing..." indicator.
///
/// Three dots pulse in a staggered wave, the standard cue that someone is
/// composing a message. Reused wherever that state appears (the chat header,
/// the chat-row preview, and inside the message region). The caller passes
/// the dot `color` so it can match the surrounding text.
pub fn typing_dots(color: Hsla) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(4.))
        .children((0..3).map(move |index| typing_dot(index, color)))
}

fn typing_dot(index: usize, color: Hsla) -> impl IntoElement {
    let phase = index as f32 / 3.0;

    div()
        .size(px(6.))
        .rounded(radius::PILL)
        .bg(color)
        .with_animation(
            ("typing-dot", index),
            Animation::new(Duration::from_millis(1200))
                .repeat()
                .with_easing(linear),
            move |dot, delta| {
                let t = (delta + phase).rem_euclid(1.0);
                dot.opacity(0.35 + 0.65 * (PI * t).sin())
            },
        )
}
