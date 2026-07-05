use crate::{
    app_state::AppState,
    assets::icon,
    avatar::avatar_circle,
    composer::Composer,
    message::{Row, build_rows, render_message_row, typing_dots},
    mock_data::{Chat, ChatId, ChatKind},
    theme::{Theme, radius, space},
};
use gpui::{
    AnyElement, AppContext, Context, Entity, InteractiveElement, IntoElement, ListAlignment,
    ListState, ParentElement, Render, StatefulInteractiveElement, Styled, Window, div, list, px,
};

/// The message pane for the selected chat.
///
/// Fills the space to the right of the chat list. The header sits above a
/// bottom-anchored scrolling list of message bubbles, with the composer
/// pinned below.
pub struct ChatView {
    app_state: Entity<AppState>,
    composer: Entity<Composer>,
    list_state: ListState,
    rows: Vec<Row>,
    shown_chat: ChatId,
    shown_count: usize,
    is_group: bool,
}

impl ChatView {
    pub fn new(app_state: Entity<AppState>, cx: &mut Context<'_, Self>) -> Self {
        cx.observe(&app_state, |this, _, cx| this.sync(cx)).detach();

        let (rows, shown_chat, shown_count, is_group) = {
            let chat = app_state.read(cx).selected_chat();
            (
                build_rows(chat),
                chat.id,
                chat.messages.len(),
                matches!(chat.kind, ChatKind::Group { .. }),
            )
        };
        let list_state = ListState::new(rows.len(), ListAlignment::Bottom, px(240.));
        let composer = cx.new(|cx| Composer::new(app_state.clone(), cx));

        Self {
            app_state,
            composer,
            list_state,
            rows,
            shown_chat,
            shown_count,
            is_group,
        }
    }

    /// Rebuild the row list and re-anchor to the bottom when the selected
    /// chat, or its message count, has changed since the last render.
    fn sync(&mut self, cx: &mut Context<'_, Self>) {
        let (chat_id, count, is_group) = {
            let chat = self.app_state.read(cx).selected_chat();
            (
                chat.id,
                chat.messages.len(),
                matches!(chat.kind, ChatKind::Group { .. }),
            )
        };

        if self.shown_chat != chat_id || self.shown_count != count {
            self.rows = {
                let chat = self.app_state.read(cx).selected_chat();
                build_rows(chat)
            };
            self.shown_chat = chat_id;
            self.shown_count = count;
            self.is_group = is_group;
            self.list_state.reset(self.rows.len());
            if !self.rows.is_empty() {
                self.list_state.scroll_to_reveal_item(self.rows.len() - 1);
            }
        }

        cx.notify();
    }
}

impl Render for ChatView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let theme = cx.global::<Theme>();
        let header_row = header(self.app_state.read(cx).selected_chat(), theme);

        div()
            .flex_1()
            .h_full()
            .flex()
            .flex_col()
            .bg(theme.bg_base)
            .child(header_row)
            .child(
                list(
                    self.list_state.clone(),
                    cx.processor(|this, ix: usize, _window, cx| {
                        render_message_row(&this.rows, ix, this.is_group, cx.global::<Theme>())
                    }),
                )
                .flex_1(),
            )
            .child(self.composer.clone())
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
