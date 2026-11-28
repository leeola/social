use crate::{
    app_state::AppState,
    assets::icon,
    avatar::avatar_circle,
    message::typing_dots,
    mock_data::{Author, Chat, ChatKind, MediaKind, MessageBody},
    theme::{Theme, radius, space},
};
use gpui::{
    AnyElement, Context, Entity, FontWeight, Hsla, InteractiveElement, IntoElement, ParentElement,
    Render, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
    uniform_list, white,
};
use std::ops::Range;

/// The chat-list pane.
///
/// A fixed-width column with a visual search field over a scrollable list of
/// chat rows. Clicking a row selects that chat in [`AppState`].
pub struct ChatList {
    app_state: Entity<AppState>,
}

impl ChatList {
    pub fn new(app_state: Entity<AppState>, cx: &mut Context<'_, Self>) -> Self {
        cx.observe(&app_state, |_, _, cx| cx.notify()).detach();
        Self { app_state }
    }

    fn render_row(&self, ix: usize, cx: &mut Context<'_, Self>) -> AnyElement {
        let theme = cx.global::<Theme>();
        let state = self.app_state.read(cx);
        let chat = &state.chats[ix];
        let selected = chat.id == state.selected_chat_id;
        let chat_id = chat.id;
        let app_state = self.app_state.clone();
        let ring = if selected {
            theme.bg_selected
        } else {
            theme.bg_base
        };

        div()
            .id(ix)
            .flex()
            .items_center()
            .gap(space::SM)
            .h(px(72.))
            .px(space::MD)
            .cursor_pointer()
            .when(selected, |el| el.bg(theme.bg_selected))
            .when(!selected, |el| el.hover(|style| style.bg(theme.bg_hover)))
            .child(avatar_column(chat, ring, theme))
            .child(middle_column(chat, theme))
            .child(meta_column(chat, theme))
            .on_click(move |_event, _window, cx| {
                app_state.update(cx, |state, cx| {
                    state.select_chat(chat_id);
                    cx.notify();
                });
            })
            .into_any_element()
    }
}

impl Render for ChatList {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let theme = cx.global::<Theme>();
        let count = self.app_state.read(cx).chats.len();

        div()
            .w(px(300.))
            .h_full()
            .bg(theme.bg_base)
            .border_r_1()
            .border_color(theme.divider)
            .flex()
            .flex_col()
            .child(search_field(theme))
            .child(
                uniform_list(
                    "chats",
                    count,
                    cx.processor(|this, range: Range<usize>, _window, cx| {
                        range.map(|ix| this.render_row(ix, cx)).collect()
                    }),
                )
                .flex_1(),
            )
    }
}

fn avatar_column(chat: &Chat, ring: Hsla, theme: &Theme) -> impl IntoElement + use<> {
    let online = matches!(chat.kind, ChatKind::Dm { online: true, .. });

    div()
        .relative()
        .flex_none()
        .child(avatar_circle(&chat.avatar, px(48.)))
        .when(online, |el| {
            el.child(
                div()
                    .absolute()
                    .bottom(px(0.))
                    .right(px(0.))
                    .size(px(14.))
                    .rounded(radius::PILL)
                    .bg(theme.online)
                    .border_2()
                    .border_color(ring),
            )
        })
}

fn middle_column(chat: &Chat, theme: &Theme) -> impl IntoElement + use<> {
    div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(3.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(5.))
                .child(
                    div()
                        .min_w(px(0.))
                        .text_color(theme.text_primary)
                        .text_size(Theme::CHAT_NAME.size)
                        .font_weight(Theme::CHAT_NAME.weight)
                        .whitespace_nowrap()
                        .truncate()
                        .child(chat.name),
                )
                .when(chat.muted, |el| {
                    el.child(
                        icon("bell-slash")
                            .w(px(14.))
                            .h(px(14.))
                            .flex_none()
                            .text_color(theme.text_secondary),
                    )
                }),
        )
        .child(if chat.typing {
            typing_dots(theme.accent).into_any_element()
        } else {
            div()
                .text_color(theme.text_secondary)
                .text_size(Theme::PREVIEW.size)
                .whitespace_nowrap()
                .truncate()
                .child(last_message_preview(chat))
                .into_any_element()
        })
}

fn meta_column(chat: &Chat, theme: &Theme) -> impl IntoElement + use<> {
    div()
        .flex_none()
        .flex()
        .flex_col()
        .items_end()
        .gap(px(6.))
        .child(
            div()
                .text_color(theme.text_secondary)
                .text_size(Theme::TIMESTAMP.size)
                .child(row_timestamp(chat)),
        )
        .child(if chat.unread > 0 {
            unread_badge(chat.unread, chat.muted, theme).into_any_element()
        } else if chat.pinned {
            icon("pin")
                .w(px(14.))
                .h(px(14.))
                .text_color(theme.text_secondary)
                .into_any_element()
        } else {
            div().h(px(20.)).into_any_element()
        })
}

fn unread_badge(count: u32, muted: bool, theme: &Theme) -> impl IntoElement + use<> {
    div()
        .min_w(px(20.))
        .h(px(20.))
        .px(px(6.))
        .rounded(radius::PILL)
        .flex()
        .items_center()
        .justify_center()
        .bg(if muted {
            theme.badge_muted
        } else {
            theme.badge
        })
        .text_color(white())
        .text_size(Theme::METADATA.size)
        .font_weight(FontWeight::SEMIBOLD)
        .child(format!("{count}"))
}

fn row_timestamp(chat: &Chat) -> &'static str {
    match chat.messages.last() {
        Some(msg) if msg.timestamp.day_label == "Today" => msg.timestamp.time,
        Some(msg) => msg.timestamp.day_label,
        None => "",
    }
}

fn last_message_preview(chat: &Chat) -> String {
    let Some(msg) = chat.messages.last() else {
        return String::new();
    };

    let body = match &msg.body {
        MessageBody::Text(text) => text.as_str(),
        MessageBody::Media {
            kind: MediaKind::Photo,
            ..
        } => "Photo",
        MessageBody::Media {
            kind: MediaKind::Video,
            ..
        } => "Video",
        MessageBody::System(text) => return text.to_string(),
    };

    match &msg.author {
        Author::Me => format!("You: {body}"),
        Author::Other { name } => match chat.kind {
            ChatKind::Group { .. } => format!("{name}: {body}"),
            _ => body.to_string(),
        },
    }
}

fn search_field(theme: &Theme) -> impl IntoElement + use<> {
    div().px(space::MD).py(space::SM).child(
        div()
            .flex()
            .items_center()
            .gap(space::SM)
            .h(px(36.))
            .px(space::SM)
            .rounded(radius::MD)
            .bg(theme.bg_surface)
            .hover(|style| style.bg(theme.bg_hover))
            .child(
                icon("search")
                    .w(px(16.))
                    .h(px(16.))
                    .text_color(theme.text_secondary),
            )
            .child(
                div()
                    .text_color(theme.text_secondary)
                    .text_size(Theme::PREVIEW.size)
                    .child("Search"),
            ),
    )
}
