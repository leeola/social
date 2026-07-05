use crate::{
    app_state::AppState,
    assets::icon,
    theme::{Theme, radius, space},
};
use gpui::{
    AnyElement, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px, uniform_list,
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
        let (chat_id, name, selected) = {
            let state = self.app_state.read(cx);
            let chat = &state.chats[ix];
            (chat.id, chat.name, chat.id == state.selected_chat_id)
        };

        let theme = cx.global::<Theme>();
        let app_state = self.app_state.clone();

        div()
            .id(ix)
            .flex()
            .items_center()
            .h(px(64.))
            .px(space::MD)
            .cursor_pointer()
            .when(selected, |el| el.bg(theme.bg_selected))
            .when(!selected, |el| el.hover(|style| style.bg(theme.bg_hover)))
            .child(
                div()
                    .text_color(theme.text_primary)
                    .text_size(Theme::CHAT_NAME.size)
                    .font_weight(Theme::CHAT_NAME.weight)
                    .child(name),
            )
            .on_click(move |_event, _window, cx| {
                app_state.update(cx, |state, cx| state.select_chat(chat_id, cx));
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

fn search_field(theme: &Theme) -> impl IntoElement {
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
