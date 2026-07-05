use gpui::{
    App, AppContext, Application, Bounds, SharedString, TitlebarOptions, WindowBounds,
    WindowOptions, px, size,
};

pub mod app_rail;
pub mod app_state;
pub mod assets;
pub mod avatar;
pub mod chat_list;
pub mod chat_view;
pub mod composer;
pub mod message;
pub mod mock_data;
pub mod placeholder;
pub mod root;
pub mod theme;

use app_state::AppState;
use assets::Assets;
use root::Root;
use theme::Theme;

pub fn run() {
    Application::new().with_assets(Assets).run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        composer::bind_keys(cx);

        let app_state = cx.new(|_cx| AppState::new());

        let bounds = Bounds::centered(None, size(px(1100.0), px(740.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(720.0), px(500.0))),
                titlebar: Some(TitlebarOptions {
                    title: Some(SharedString::from("social")),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |_window, cx| cx.new(|cx| Root::new(app_state.clone(), cx)),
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
