use crate::{app_state::Module, assets::icon, theme::Theme};
use gpui::{App, IntoElement, ParentElement, RenderOnce, Styled, Window, div, px};

/// The empty state for a module that has no UI yet.
///
/// Fills the content area with a centered, dimmed icon and the module's
/// name, so the non-Chat rail entries lead somewhere intentional rather
/// than a blank pane.
#[derive(IntoElement)]
pub struct Placeholder {
    module: Module,
}

impl Placeholder {
    pub fn new(module: Module) -> Self {
        Self { module }
    }
}

impl RenderOnce for Placeholder {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Theme>();

        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_2()
            .child(
                icon(self.module.icon_name())
                    .w(px(48.))
                    .h(px(48.))
                    .text_color(theme.text_secondary)
                    .opacity(0.55),
            )
            .child(
                div()
                    .text_color(theme.text_primary)
                    .child(self.module.title()),
            )
            .child(
                div()
                    .text_color(theme.text_secondary)
                    .text_sm()
                    .child("Coming soon"),
            )
    }
}
