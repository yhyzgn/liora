//! Exercise the registered views through GPUI's test window and input dispatch.
//! Component-specific activation and native platform behavior have separate coverage.

use super::registry;
use gpui::{
    AnyView, Context, FocusHandle, InteractiveElement, IntoElement, ParentElement, Render,
    ScrollHandle, Size, StatefulInteractiveElement, Styled, TestAppContext, VisualTestContext,
    Window, div, point, px, size,
};
use liora_components::{AppWindowFrame, PortalLayer};
use liora_core::{Config, ThemeMode, apply_theme_mode};

#[derive(Clone)]
struct HostHandles {
    before: FocusHandle,
    after: FocusHandle,
    scroll: ScrollHandle,
}

struct DemoWindow {
    demo: AnyView,
    host: HostHandles,
}

impl Render for DemoWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        liora_components::notification::render_notifications(cx);
        liora_components::image::render_image_preview(window, cx);
        liora_core::render_active_tooltip_in_window(window, cx);
        liora_core::render_active_popover_in_window(window, cx);
        liora_core::render_active_modal_in_window(window, cx);
        liora_core::render_active_drawer_in_window(window, cx);
        let theme = &cx.global::<Config>().theme;

        // A strip above the actual demo gives wheel input an unambiguous target,
        // even when the demo has its own nested scrolling region.
        let content = div()
            .id("registry-smoke-scroll")
            .size_full()
            .bg(theme.neutral.card)
            .overflow_y_scroll()
            .track_scroll(&self.host.scroll)
            .child(
                div()
                    .id("before-demo")
                    .h(px(24.))
                    .track_focus(&self.host.before),
            )
            .child(self.demo.clone())
            .child(
                div()
                    .id("after-demo")
                    .h(px(24.))
                    .track_focus(&self.host.after),
            );
        AppWindowFrame::new(
            "Gallery registry smoke",
            div().size_full().child(content).child(PortalLayer),
        )
    }
}

fn for_each_offline_demo(mut check: impl FnMut(&str, &mut VisualTestContext, &HostHandles)) {
    for entry in registry() {
        // These production examples fetch external images as part of painting.
        // Keep the registry test offline and leave remote loading to image tests.
        if matches!(entry.name, "Avatar 头像" | "Image 图片" | "Preview 预览") {
            eprintln!("registry smoke skipped {} (remote images)", entry.name);
            continue;
        }
        eprintln!("registry smoke checking {}", entry.name);
        let mut app = TestAppContext::single();
        app.update(liora_components::init_liora);
        let host = app.update(|cx| HostHandles {
            before: cx.focus_handle().tab_index(0).tab_stop(true),
            after: cx.focus_handle().tab_index(0).tab_stop(true),
            scroll: ScrollHandle::new(),
        });
        let root = app.add_window(|_, cx| DemoWindow {
            demo: (entry.render)(cx),
            host: host.clone(),
        });
        let mut window = VisualTestContext::from_window(root.into(), &app);
        check(entry.name, &mut window, &host);
        app.quit();
    }
}

fn draw_at(window: &mut VisualTestContext, mode: ThemeMode, size: Size<gpui::Pixels>) {
    window.simulate_resize(size);
    window.update(|window, cx| {
        apply_theme_mode(window, cx, mode);
        window.draw(cx);
    });
}

#[test]
fn registered_offline_demos_draw_at_wide_and_narrow_sizes_in_both_themes() {
    for_each_offline_demo(|name, window, host| {
        for viewport in [size(px(960.), px(640.)), size(px(420.), px(480.))] {
            let painted_colors = [ThemeMode::Light, ThemeMode::Dark].map(|mode| {
                draw_at(window, mode, viewport);
                window.update(|window, cx| {
                    let card = cx.global::<Config>().theme.neutral.card;
                    assert_eq!(window.viewport_size(), viewport, "{name} {mode:?}");
                    // The demo is the second child of the tracked scroll container.
                    let demo_bounds = host.scroll.bounds_for_item(1).expect("missing demo layout");
                    assert!(
                        demo_bounds.size.width > px(0.) && demo_bounds.size.height > px(0.),
                        "{name} {mode:?} has empty layout at {viewport:?}"
                    );
                    // Match the host's theme probe in the scene. Demo rendering is
                    // exercised by the draw even when it emits only text or paths.
                    assert!(
                        window
                            .painted_quads()
                            .iter()
                            .any(|quad| quad.background == card.into()),
                        "{name} {mode:?} did not paint the theme surface at {viewport:?}"
                    );
                    card
                })
            });
            assert_ne!(painted_colors[0], painted_colors[1], "{name} {viewport:?}");
        }
    });
}

#[test]
fn registered_offline_demos_allow_tab_and_shift_tab_from_surrounding_focus_stops() {
    for_each_offline_demo(|name, window, host| {
        draw_at(window, ThemeMode::Light, size(px(960.), px(640.)));
        for (start, key) in [(&host.before, "tab"), (&host.after, "shift-tab")] {
            window.update(|window, cx| {
                window.focus(start, cx);
                window.draw(cx);
            });
            window.simulate_keystrokes(key);
            window.update(|window, cx| {
                assert!(window.focused(cx).is_some(), "{name} {key} lost focus");
                assert!(!start.is_focused(window), "{name} {key} did not move focus");
            });
        }
    });
}

#[test]
fn registered_offline_demos_accept_wheel_input_in_the_narrow_viewport() {
    for_each_offline_demo(|name, window, host| {
        draw_at(window, ThemeMode::Dark, size(px(420.), px(320.)));
        let bounds = host.scroll.bounds();
        let maximum = host.scroll.max_offset().y;
        let start = host.scroll.offset().y;
        window.simulate_scroll(
            point(bounds.center().x, bounds.top() + px(12.)),
            point(px(0.), px(-96.)),
        );
        let end = host.scroll.offset().y;
        if maximum > px(0.) {
            assert!(
                end < start,
                "{name} wheel did not scroll the outer viewport"
            );
            assert!(end >= -maximum, "{name} wheel exceeded the scroll range");
        } else {
            assert_eq!(end, start, "{name} wheel moved non-overflowing content");
        }
    });
}
