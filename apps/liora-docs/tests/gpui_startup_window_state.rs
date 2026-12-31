//! Exercise the GPUI version actually linked by Docs.
//! Compositor timing and output selection require separate native checks.
use gpui::{AppContext, EmptyView, TestAppContext, WindowBounds, WindowOptions, px, size};

#[gpui::test]
fn startup_state_and_restore_geometry(cx: &mut TestAppContext) {
    let maximized =
        cx.update(|cx| liora_core::startup_maximized_window_bounds(cx, size(px(980.), px(720.))));
    let WindowBounds::Maximized(bounds) = maximized else {
        panic!("Docs must request maximization on startup");
    };
    for initial in [maximized, WindowBounds::Fullscreen(bounds)] {
        // Drive the public platform contract without reading a separate source snapshot.
        let handle = cx
            .application_handle()
            .open_window(
                WindowOptions {
                    window_bounds: Some(initial),
                    ..Default::default()
                },
                |_, cx| cx.new(|_| EmptyView),
            )
            .expect("open Docs test window");
        handle
            .update(cx, |_, window, _| {
                assert_eq!(window.window_bounds(), initial);
                assert_eq!(window.is_maximized(), initial == maximized);
                assert_eq!(window.is_fullscreen(), initial != maximized);
                if window.is_maximized() {
                    window.zoom_window();
                } else {
                    window.toggle_fullscreen();
                }
                assert_eq!(window.window_bounds(), WindowBounds::Windowed(bounds));
            })
            .expect("restore window");
    }
}
