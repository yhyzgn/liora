//! Minimal GPUI + Liora window bootstrap.
//! Keep window creation alive after the application callback returns.

use gpui::{
    App, AppContext, Bounds, Context, Render, TaskExt, Window, WindowBounds, WindowOptions, px,
    size,
};
use liora_components::init_liora;

struct RootView;

impl Render for RootView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl gpui::IntoElement {
        liora_components::Title::new("Liora Native Demo").h2()
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        // 1. Initialize Liora core/theme state, component services, and key bindings.
        init_liora(cx);

        // Optional: choose an explicit startup mode instead.
        // liora_components::init_liora_with_mode(cx, liora_components::ThemeMode::Dark);

        // 2. Open the native window and mount a root GPUI View.
        // Detach the task so dropping it cannot cancel window creation.
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: gpui::Point::default(),
                    size: size(px(1100.0), px(760.0)),
                })),
                titlebar: Some(gpui::TitlebarOptions {
                    title: Some("Liora Native Demo".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |_, cx| cx.new(|_| RootView),
        )
        .detach_and_log_err(cx);
    });
}
