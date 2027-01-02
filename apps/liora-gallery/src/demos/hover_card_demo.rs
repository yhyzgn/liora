use gpui::{AnyView, App, Context, Render, Window, prelude::*};
use liora_components::Space;
use liora_components::layout_helpers::{page, section};

#[path = "../../../liora-docs/content/snippets/hover_card/basic.rs"]
mod hover_card_basic_example;

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|_| HoverCardDemo).into()
}

struct HoverCardDemo;

impl Render for HoverCardDemo {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        page(
            "HoverCard 悬停卡片",
            "基于 Popover 的轻量预览 facade，适合 profile、链接预览和上下文摘要。",
            Space::new().vertical().gap_xl().child(section(
                "基础预览",
                "移入卡片或直接滑到相邻预览。按 Enter 打开个人资料，Tab 进入关闭按钮，Esc 返回。",
                hover_card_basic_example::hover_card_basic(),
            )),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{TestAppContext, VisualTestContext, px};

    #[gpui::test]
    fn shared_example_opens_each_preview_from_keyboard(app: &mut TestAppContext) {
        struct Surface;
        impl Render for Surface {
            fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                liora_core::render_active_popover_in_window(window, cx);
                gpui::div()
                    .size_full()
                    .p_4()
                    .child(hover_card_basic_example::hover_card_basic())
                    .child(liora_components::PortalLayer)
            }
        }

        app.update(|cx| {
            liora_components::init_liora(cx);
            // Keep entrance animation out of this keyboard-ownership test.
            cx.set_reduce_motion(true);
        });
        let handle = app.add_window(|_, _| Surface);
        let mut window = VisualTestContext::from_window(handle.into(), app);
        window.update(|window, cx| {
            window.resize(gpui::size(px(600.0), px(300.0)));
            window.draw(cx);
        });
        let press = |window: &mut VisualTestContext, key: &str| {
            window.simulate_keystrokes(key);
            window.update(|window, cx| {
                let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap();
                window.dispatch_event(
                    gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                    cx,
                );
                window.refresh();
                window.draw(cx);
            });
        };

        for (key, id) in [
            ("enter", "hover-card-profile"),
            ("space", "hover-card-link"),
        ] {
            let popover_id = id.into();
            press(&mut window, "tab");
            let focus = window.update(|window, cx| window.focused(cx).unwrap());
            press(&mut window, key);
            window.update(|window, cx| {
                assert!(liora_core::is_popover_active(&popover_id, cx));
                assert!(focus.is_focused(window));
            });
            let popup_is_painted = window.update(|window, cx| {
                let background = gpui::Background::from(
                    cx.global::<liora_core::Config>()
                        .theme
                        .glass_surface(liora_theme::GlassSurfaceKind::Popover)
                        .background,
                );
                window.painted_quads().into_iter().any(|quad| {
                    quad.background == background
                        && quad.bounds.size.width.0 > 0.0
                        && quad.bounds.size.height.0 > 0.0
                })
            });
            assert!(popup_is_painted);
            if id == "hover-card-profile" {
                // The next page trigger sits before the popup in portal order.
                press(&mut window, "tab");
                press(&mut window, "space");
                window.update(|window, cx| {
                    assert!(!liora_core::is_popover_active(&popover_id, cx));
                    assert!(focus.is_focused(window));
                });
                press(&mut window, "enter");
            } else {
                // A read-only card must not linger over the next page control.
                press(&mut window, "tab");
                window.update(|_, cx| assert!(!liora_core::is_popover_active(&popover_id, cx)));
                press(&mut window, "shift-tab");
                press(&mut window, "space");
            }
            press(&mut window, "escape");
            window.update(|window, cx| {
                assert!(!liora_core::is_popover_active(&popover_id, cx));
                assert!(focus.is_focused(window));
            });
        }
    }
}
