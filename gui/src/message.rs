use crate::{
    assets::icon,
    mock_data::{Author, Chat, MediaKind, Message, MessageBody, ReadState, Reply},
    theme::{Theme, radius, space},
};
use gpui::{
    Animation, AnimationExt, AnyElement, FontWeight, Hsla, IntoElement, ParentElement, Styled, div,
    hsla, linear, linear_color_stop, linear_gradient, prelude::FluentBuilder, px, white,
};
use std::{f32::consts::PI, time::Duration};

/// A single row in the message list.
///
/// A chat's messages are flattened into rows with date separators spliced in
/// wherever the day changes, so the list element, its bottom-scroll
/// anchoring, and consecutive-message grouping all work on one flat index.
pub enum Row {
    Message(Message),
    DateSeparator(&'static str),
    System(&'static str),
}

/// Flatten a chat's messages into display rows, inserting a date separator
/// each time the day label changes.
pub fn build_rows(chat: &Chat) -> Vec<Row> {
    let mut rows = Vec::new();
    let mut day: Option<&'static str> = None;

    for message in &chat.messages {
        let label = message.timestamp.day_label;
        if day != Some(label) {
            rows.push(Row::DateSeparator(label));
            day = Some(label);
        }
        match &message.body {
            MessageBody::System(text) => rows.push(Row::System(text)),
            _ => rows.push(Row::Message(message.clone())),
        }
    }

    rows
}

/// Render the row at `ix` as a date separator or a message bubble.
///
/// `is_group` enables the per-sender name and avatar on incoming messages.
pub fn render_message_row(rows: &[Row], ix: usize, is_group: bool, theme: &Theme) -> AnyElement {
    match &rows[ix] {
        Row::DateSeparator(label) => date_separator(label, theme),
        Row::System(text) => system_pill(text, theme),
        Row::Message(message) => {
            let (first, last) = grouping(rows, ix);
            message_bubble(message, first, last, is_group, theme)
        },
    }
}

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

fn grouping(rows: &[Row], ix: usize) -> (bool, bool) {
    let author = match &rows[ix] {
        Row::Message(message) => &message.author,
        Row::DateSeparator(_) | Row::System(_) => return (true, true),
    };

    let same = |row: Option<&Row>| matches!(row, Some(Row::Message(m)) if &m.author == author);
    let first = ix == 0 || !same(rows.get(ix - 1));
    let last = !same(rows.get(ix + 1));
    (first, last)
}

fn date_separator(label: &'static str, theme: &Theme) -> AnyElement {
    div()
        .flex()
        .justify_center()
        .py(px(10.))
        .child(
            div()
                .px(space::SM)
                .py(px(3.))
                .rounded(radius::PILL)
                .bg(theme.bg_surface)
                .text_size(Theme::METADATA.size)
                .text_color(theme.text_secondary)
                .child(label),
        )
        .into_any_element()
}

fn message_bubble(
    message: &Message,
    first: bool,
    last: bool,
    is_group: bool,
    theme: &Theme,
) -> AnyElement {
    let outgoing = matches!(message.author, Author::Me);
    let sender = match &message.author {
        Author::Other { name } => Some(*name),
        Author::Me => None,
    };

    let mut bubble = div()
        .max_w(px(440.))
        .flex()
        .flex_col()
        .gap(px(2.))
        .px(space::SM)
        .py(px(6.))
        .rounded(radius::LG)
        .bg(if outgoing {
            theme.bubble_out
        } else {
            theme.bubble_in
        });

    if last {
        bubble = if outgoing {
            bubble.rounded_br(radius::TAIL)
        } else {
            bubble.rounded_bl(radius::TAIL)
        };
    }

    if is_group
        && first
        && !outgoing
        && let Some(name) = sender
    {
        bubble = bubble.child(
            div()
                .text_size(Theme::METADATA.size)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(name_color(name, theme))
                .child(name),
        );
    }

    bubble = bubble.children(
        message
            .reply
            .as_ref()
            .map(|reply| reply_block(reply, theme)),
    );

    bubble = bubble
        .child(message_body(message, theme))
        .child(metadata_row(message, outgoing, theme));

    let pad_top = if first { px(12.) } else { px(2.) };

    if outgoing {
        div()
            .flex()
            .justify_end()
            .px(space::MD)
            .pt(pad_top)
            .child(bubble)
            .into_any_element()
    } else {
        let mut row = div()
            .flex()
            .items_end()
            .gap(space::XS)
            .px(space::MD)
            .pt(pad_top);
        if is_group {
            row = row.child(if last {
                sender_avatar(sender, theme)
            } else {
                div().w(px(28.)).flex_none().into_any_element()
            });
        }
        row.child(bubble).into_any_element()
    }
}

fn message_body(message: &Message, theme: &Theme) -> AnyElement {
    match &message.body {
        MessageBody::Text(text) => div()
            .text_size(Theme::BODY.size)
            .line_height(Theme::BODY.line_height)
            .text_color(theme.text_primary)
            .child(text.clone())
            .into_any_element(),
        MessageBody::Media { kind, caption } => media_bubble(message.id, *kind, *caption, theme),
        MessageBody::System(text) => div()
            .text_color(theme.text_secondary)
            .child(*text)
            .into_any_element(),
    }
}

fn metadata_row(message: &Message, outgoing: bool, theme: &Theme) -> AnyElement {
    div()
        .flex()
        .items_center()
        .justify_end()
        .gap(px(4.))
        .child(
            div()
                .text_size(Theme::METADATA.size)
                .text_color(theme.text_secondary)
                .child(message.timestamp.time),
        )
        .when(outgoing, |el| {
            el.child(tick_icon(message.read_state, theme))
        })
        .into_any_element()
}

fn tick_icon(read: ReadState, theme: &Theme) -> AnyElement {
    let (name, color) = match read {
        ReadState::Sent => ("check-single", theme.text_secondary),
        ReadState::Delivered => ("check-double", theme.text_secondary),
        ReadState::Read => ("check-double", theme.accent),
    };

    icon(name)
        .w(px(15.))
        .h(px(15.))
        .text_color(color)
        .into_any_element()
}

fn sender_avatar(name: Option<&str>, theme: &Theme) -> AnyElement {
    let (initial, color) = match name {
        Some(name) => (
            name.chars()
                .next()
                .unwrap_or('?')
                .to_uppercase()
                .collect::<String>(),
            name_color(name, theme),
        ),
        None => ("?".to_string(), theme.text_secondary),
    };

    div()
        .size(px(28.))
        .flex_none()
        .rounded(radius::PILL)
        .flex()
        .items_center()
        .justify_center()
        .bg(color)
        .text_color(white())
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(initial)
        .into_any_element()
}

fn name_color(name: &str, theme: &Theme) -> Hsla {
    let hash = name.bytes().fold(0u32, |acc, byte| {
        acc.wrapping_mul(31).wrapping_add(u32::from(byte))
    });
    let palette = &theme.name_palette;
    palette[hash as usize % palette.len()]
}

fn reply_block(reply: &Reply, theme: &Theme) -> AnyElement {
    let accent = name_color(reply.sender_name, theme);

    div()
        .flex()
        .gap(px(6.))
        .py(px(1.))
        .child(div().w(px(2.)).flex_none().rounded(radius::PILL).bg(accent))
        .child(
            div()
                .flex()
                .flex_col()
                .min_w(px(0.))
                .child(
                    div()
                        .text_size(Theme::METADATA.size)
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(accent)
                        .child(reply.sender_name),
                )
                .child(
                    div()
                        .text_size(Theme::METADATA.size)
                        .text_color(theme.text_secondary)
                        .whitespace_nowrap()
                        .truncate()
                        .child(reply.excerpt),
                ),
        )
        .into_any_element()
}

fn media_bubble(
    id: u32,
    kind: MediaKind,
    caption: Option<&'static str>,
    theme: &Theme,
) -> AnyElement {
    let (hue_a, hue_b) = media_hues(id);
    let glyph = match kind {
        MediaKind::Photo => "image",
        MediaKind::Video => "play",
    };

    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(
            div()
                .w(px(240.))
                .h(px(150.))
                .rounded(radius::MD)
                .overflow_hidden()
                .flex()
                .items_center()
                .justify_center()
                .bg(linear_gradient(
                    135.,
                    linear_color_stop(hsla(hue_a / 360.0, 0.55, 0.5, 1.0), 0.),
                    linear_color_stop(hsla(hue_b / 360.0, 0.55, 0.42, 1.0), 1.),
                ))
                .child(
                    icon(glyph)
                        .w(px(40.))
                        .h(px(40.))
                        .text_color(white().opacity(0.9)),
                ),
        )
        .children(caption.map(|text| {
            div()
                .text_size(Theme::BODY.size)
                .text_color(theme.text_primary)
                .child(text)
        }))
        .into_any_element()
}

fn media_hues(id: u32) -> (f32, f32) {
    let base = (id.wrapping_mul(53) % 360) as f32;
    (base, (base + 40.0) % 360.0)
}

fn system_pill(text: &'static str, theme: &Theme) -> AnyElement {
    div()
        .flex()
        .justify_center()
        .py(px(6.))
        .child(
            div()
                .px(space::SM)
                .py(px(3.))
                .rounded(radius::PILL)
                .bg(theme.bg_surface)
                .text_size(Theme::METADATA.size)
                .text_color(theme.text_secondary)
                .child(text),
        )
        .into_any_element()
}
