use crate::{
    app_rail::AppRail,
    app_state::{AppState, Module},
    chat_list::ChatList,
    chat_view::ChatView,
    placeholder::Placeholder,
    theme::Theme,
};
use gpui::{AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div};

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

        let app_rail = cx.new(|cx| AppRail::new(app_state.clone(), cx));
        let chat_list = cx.new(|cx| ChatList::new(app_state.clone(), cx));
        let chat_view = cx.new(|cx| ChatView::new(app_state.clone(), cx));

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
            Placeholder::new(module).into_any_element()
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
