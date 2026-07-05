use crate::theme::Theme;
use gpui::{Context, IntoElement, Render, Styled, Window, div, px};

/// The left app-module rail.
///
/// A minimal fixed-width surface bar for now. The module buttons and active
/// indicator are added later.
pub struct AppRail;

impl Render for AppRail {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let theme = cx.global::<Theme>();
        div().w(px(64.)).h_full().bg(theme.bg_surface)
    }
}
