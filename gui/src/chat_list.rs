use crate::theme::Theme;
use gpui::{Context, IntoElement, Render, Styled, Window, div, px};

/// The chat-list pane.
///
/// A minimal fixed-width column for now. The search field and chat rows are
/// added later.
pub struct ChatList;

impl Render for ChatList {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let theme = cx.global::<Theme>();
        div()
            .w(px(300.))
            .h_full()
            .bg(theme.bg_base)
            .border_r_1()
            .border_color(theme.divider)
    }
}
