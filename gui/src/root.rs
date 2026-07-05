use crate::{
    app_rail::AppRail,
    app_state::{AppState, Module},
    assets::icon,
    chat_list::ChatList,
    chat_view::ChatView,
    theme::Theme,
};
use gpui::{
    AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div, px,
};

/// The window's root view.
///
/// Owns the shared [`AppState`] and the three pane entities, laying them out
/// left to right as the rail followed by either the chat panes or a module
/// placeholder. It observes [`AppState`] so switching modules re-renders the
/// layout.
pub struct Root {
    app_state: Entity<AppState>,
    app_rail: Entity<AppRail>,
    chat_list: Entity<ChatList>,
    chat_view: Entity<ChatView>,
}

impl Root {
    pub fn new(app_state: Entity<AppState>, cx: &mut Context<'_, Self>) -> Self {
        cx.observe(&app_state, |_, _, cx| cx.notify()).detach();

        let app_rail = cx.new(|_| AppRail);
        let chat_list = cx.new(|_| ChatList);
        let chat_view = cx.new(|_| ChatView);

        Self {
            app_state,
            app_rail,
            chat_list,
            chat_view,
        }
    }
}

impl Render for Root {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let module = self.app_state.read(cx).active_module;
        let theme = cx.global::<Theme>();

        let content = if module == Module::Chat {
            div()
                .flex()
                .flex_1()
                .child(self.chat_list.clone())
                .child(self.chat_view.clone())
                .into_any_element()
        } else {
            module_placeholder(module, theme).into_any_element()
        };

        div()
            .flex()
            .size_full()
            .bg(theme.bg_base)
            .text_color(theme.text_primary)
            .child(self.app_rail.clone())
            .child(content)
    }
}

fn module_placeholder(module: Module, theme: &Theme) -> impl IntoElement {
    div()
        .flex_1()
        .h_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_3()
        .child(
            icon(module.icon_name())
                .w(px(44.))
                .h(px(44.))
                .text_color(theme.text_secondary),
        )
        .child(div().text_color(theme.text_primary).child(module.title()))
        .child(
            div()
                .text_color(theme.text_secondary)
                .text_sm()
                .child("Coming soon"),
        )
}
