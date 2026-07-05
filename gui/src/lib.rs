use gpui::{
    App, AppContext, Application, Bounds, Context, IntoElement, ParentElement, Render,
    SharedString, Styled, TitlebarOptions, Window, WindowBounds, WindowOptions, div, px, size,
};

pub mod assets;
pub mod mock_data;
pub mod theme;

use assets::Assets;
use theme::Theme;

struct HelloWorld;

impl Render for HelloWorld {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let theme = cx.global::<Theme>();
        let bg = theme.bg_base;
        let text = theme.text_primary;

        div()
            .flex()
            .size_full()
            .items_center()
            .justify_center()
            .bg(bg)
            .text_color(text)
            .child("Hello, world!")
    }
}

pub fn run() {
    Application::new().with_assets(Assets).run(|cx: &mut App| {
        cx.set_global(Theme::dark());

        let bounds = Bounds::centered(None, size(px(600.0), px(400.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some(SharedString::from("social")),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |_window, cx| cx.new(|_cx| HelloWorld),
        )
        .expect("open root window");

        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        cx.activate(true);
    });
}
