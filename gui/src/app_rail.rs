use crate::{
    app_state::{AppState, Module},
    assets::icon,
    theme::{Theme, radius, space},
};
use gpui::{
    Animation, AnimationExt, Context, Entity, InteractiveElement, IntoElement, ParentElement,
    Render, StatefulInteractiveElement, Styled, Window, div, ease_out_quint, linear_color_stop,
    linear_gradient, prelude::FluentBuilder, px,
};
use std::time::Duration;

const RAIL_MODULES: [Module; 4] = [Module::Chat, Module::Gifs, Module::Wiki, Module::Calendar];

/// The left app-module rail.
///
/// A fixed-width vertical strip of module buttons with the active module
/// filled, and a settings button plus the user's avatar pinned to the
/// bottom. Clicking a button switches the active module in [`AppState`].
pub struct AppRail {
    app_state: Entity<AppState>,
}

impl AppRail {
    pub fn new(app_state: Entity<AppState>, cx: &mut Context<'_, Self>) -> Self {
        cx.observe(&app_state, |_, _, cx| cx.notify()).detach();
        Self { app_state }
    }

    fn module_button(&self, module: Module, active: bool, theme: &Theme) -> impl IntoElement {
        let app_state = self.app_state.clone();
        let icon_color = if active {
            theme.accent
        } else {
            theme.text_secondary
        };

        div()
            .id(module.icon_name())
            .relative()
            .size(px(44.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(radius::MD)
            .cursor_pointer()
            .when(!active, |el| el.hover(|style| style.bg(theme.bg_hover)))
            .active(|style| style.opacity(0.7))
            .when(active, |el| el.child(active_indicator(module, theme)))
            .child(
                icon(module.icon_name())
                    .w(px(22.))
                    .h(px(22.))
                    .text_color(icon_color),
            )
            .on_click(move |_event, _window, cx| {
                app_state.update(cx, |state, cx| state.set_module(module, cx));
            })
    }

    fn footer(&self, theme: &Theme) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(space::SM)
            .child(
                div()
                    .id("settings")
                    .size(px(44.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(radius::MD)
                    .cursor_pointer()
                    .hover(|style| style.bg(theme.bg_hover))
                    .active(|style| style.opacity(0.7))
                    .child(
                        icon("settings")
                            .w(px(22.))
                            .h(px(22.))
                            .text_color(theme.text_secondary),
                    ),
            )
            .child(
                div()
                    .size(px(34.))
                    .rounded(radius::PILL)
                    .bg(linear_gradient(
                        135.,
                        linear_color_stop(theme.accent, 0.),
                        linear_color_stop(theme.name_palette[5], 1.),
                    )),
            )
    }
}

impl Render for AppRail {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let active = self.app_state.read(cx).active_module;
        let theme = cx.global::<Theme>();

        div()
            .w(px(64.))
            .h_full()
            .bg(theme.bg_surface)
            .flex()
            .flex_col()
            .items_center()
            .py(space::SM)
            .gap(space::XS)
            .children(
                RAIL_MODULES
                    .into_iter()
                    .map(|module| self.module_button(module, module == active, theme)),
            )
            .child(div().flex_1())
            .child(self.footer(theme))
    }
}

/// The filled accent backing behind the active module's icon.
///
/// Keyed by module so switching modules mounts a fresh element, replaying the
/// fade-in "pop" on the newly active button. It sits behind the icon, and
/// everything else in the rail stays quiet so this is the one moving detail.
fn active_indicator(module: Module, theme: &Theme) -> impl IntoElement + use<> {
    let index = match module {
        Module::Chat => 0usize,
        Module::Gifs => 1,
        Module::Wiki => 2,
        Module::Calendar => 3,
    };

    div()
        .absolute()
        .size_full()
        .rounded(radius::MD)
        .bg(theme.bg_selected)
        .with_animation(
            ("rail-active", index),
            Animation::new(Duration::from_millis(200)).with_easing(ease_out_quint()),
            |indicator, delta| indicator.opacity(delta),
        )
}
