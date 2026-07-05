use crate::theme::Theme;
use gpui::{Context, IntoElement, Render, Styled, Window, div};

/// The message pane.
///
/// A minimal fill-the-remaining-space region for now. The header, message
/// list, and composer are added later.
pub struct ChatView;

impl Render for ChatView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let theme = cx.global::<Theme>();
        div().flex_1().h_full().bg(theme.bg_base)
    }
}
