use crate::{
    app_state::AppState,
    assets::icon,
    avatar::avatar_circle,
    message::typing_dots,
    mock_data::{Chat, ChatKind},
    theme::{Theme, radius, space},
};
use gpui::{
    AnyElement, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Window, div, px,
};

/// The message pane for the selected chat.
///
/// Fills the space to the right of the chat list. The selected chat's header
/// sits at the top of the pane.
pub struct ChatView {
    app_state: Entity<AppState>,
}

impl ChatView {
    pub fn new(app_state: Entity<AppState>, cx: &mut Context<'_, Self>) -> Self {
        cx.observe(&app_state, |_, _, cx| cx.notify()).detach();
        Self { app_state }
    }
}

impl Render for ChatView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let theme = cx.global::<Theme>();
        let chat = self.app_state.read(cx).selected_chat();

        div()
            .flex_1()
            .h_full()
            .flex()
            .flex_col()
            .bg(theme.bg_base)
            .child(header(chat, theme))
    }
}

fn header(chat: &Chat, theme: &Theme) -> impl IntoElement + use<> {
    div()
        .flex()
        .items_center()
        .gap(space::SM)
        .h(px(64.))
        .px(space::MD)
        .border_b_1()
        .border_color(theme.divider)
        .child(avatar_circle(&chat.avatar, px(40.)))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .flex_col()
                .gap(px(1.))
                .child(
                    div()
                        .text_color(theme.text_primary)
                        .text_size(Theme::CHAT_NAME.size)
                        .font_weight(Theme::CHAT_NAME.weight)
                        .whitespace_nowrap()
                        .truncate()
                        .child(chat.name),
                )
                .child(subtitle(chat, theme)),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(2.))
                .child(header_icon_button("search", theme))
                .child(header_icon_button("phone", theme))
                .child(header_icon_button("more", theme)),
        )
}

fn subtitle(chat: &Chat, theme: &Theme) -> AnyElement {
    if chat.typing {
        return div()
            .flex()
            .items_center()
            .gap(px(6.))
            .child(
                div()
                    .text_size(Theme::PREVIEW.size)
                    .text_color(theme.accent)
                    .child("typing"),
            )
            .child(typing_dots(theme.accent))
            .into_any_element();
    }

    let (text, online) = match &chat.kind {
        ChatKind::Dm { online: true, .. } => ("online".to_string(), true),
        ChatKind::Dm {
            online: false,
            last_seen,
        } => (last_seen.to_string(), false),
        ChatKind::Group { members, online } => {
            (format!("{members} members, {online} online"), false)
        },
        ChatKind::Channel { subscribers } => (subscribers.to_string(), false),
    };

    div()
        .text_size(Theme::PREVIEW.size)
        .text_color(if online {
            theme.accent
        } else {
            theme.text_secondary
        })
        .child(text)
        .into_any_element()
}

fn header_icon_button(name: &'static str, theme: &Theme) -> impl IntoElement + use<> {
    div()
        .id(name)
        .size(px(40.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(radius::MD)
        .cursor_pointer()
        .hover(|style| style.bg(theme.bg_hover))
        .active(|style| style.opacity(0.7))
        .child(
            icon(name)
                .w(px(20.))
                .h(px(20.))
                .text_color(theme.text_secondary),
        )
}
