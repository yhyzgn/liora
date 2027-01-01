use gpui::{AnyView, App, Context, Render, Window, prelude::*};
use liora_components::{Button, Popconfirm, Space, toast_success, toast_warning};
use liora_core::Placement;

use liora_components::layout_helpers::{page, row, row_md, section};

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|_| PopconfirmDemo).into()
}

struct PopconfirmDemo;

impl Render for PopconfirmDemo {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        page(
            "Popconfirm 气泡确认框",
            "点击按钮出现气泡确认框。",
            Space::new()
                .vertical()
                .gap_lg()
                .child(section(
                    "Basic 基础用法",
                    "点击按钮出现气泡确认框。",
                    row(vec![
                        Popconfirm::new(Button::new("Delete").danger())
                            .id("popconfirm-demo-delete")
                            // Name the consequence before asking for destructive confirmation.
                            .title("Delete this task permanently?")
                            .confirm_text("Delete")
                            .cancel_text("Keep task")
                            .on_confirm(|_, _| toast_success!("Deleted"))
                            .on_cancel(|_, _| toast_warning!("Cancelled")),
                        Popconfirm::new(Button::new("Archive"))
                            .id("popconfirm-demo-archive")
                            .title("Archive this item?")
                            .confirm_text("Yes")
                            .cancel_text("No"),
                    ]),
                ))
                .child(section(
                    "Placements 位置",
                    "Popconfirm 继承 Popover 的定位能力。",
                    row_md(vec![
                        confirm_at("Top", Placement::Top),
                        confirm_at("Bottom", Placement::Bottom),
                        confirm_at("Left", Placement::Left),
                        confirm_at("Right", Placement::Right),
                        confirm_at("BottomEnd", Placement::BottomEnd),
                    ]),
                ))
                .child(section(
                    "Custom text & close policy 自定义文案与关闭策略",
                    "可自定义确认/取消按钮文本，也可禁用 ESC 和点击外部关闭。",
                    row(vec![
                        Popconfirm::new(Button::new("Publish").success())
                            .id("popconfirm-demo-publish")
                            .title("Publish current draft?")
                            .confirm_text("Publish")
                            .cancel_text("Keep editing")
                            .placement(Placement::Top),
                        Popconfirm::new(Button::new("Danger action").danger())
                            .id("popconfirm-demo-danger-action")
                            .title("This action cannot be undone.")
                            .confirm_text("I understand")
                            .cancel_text("Abort")
                            .close_on_escape(false)
                            .close_on_click_outside(false)
                            .placement(Placement::BottomStart),
                    ]),
                )),
        )
    }
}

fn confirm_at(label: &'static str, placement: Placement) -> Popconfirm {
    Popconfirm::new(Button::new(label).small())
        .id(format!("popconfirm-demo-placement-{}", label))
        .title(format!("Confirm at {:?}?", placement))
        .placement(placement)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, Entity, Render, TestAppContext, VisualTestContext, px as pixels, size};

    struct Host {
        demo: Entity<PopconfirmDemo>,
    }

    impl Render for Host {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            liora_core::render_active_popover_in_window(window, cx);
            Space::new()
                .child(self.demo.clone())
                .child(liora_components::PortalLayer)
        }
    }

    fn press(window: &mut VisualTestContext, key: &str) {
        window.simulate_keystrokes(key);
        window.update(|window, cx| {
            let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os)
                .expect("test keystroke must parse");
            window.dispatch_event(
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                cx,
            );
            window.draw(cx);
        });
    }

    #[test]
    fn gallery_popconfirm_opens_and_escape_closes_the_real_demo_action()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut app = TestAppContext::single();
        app.update(liora_components::init_liora);
        let handle = app.open_window(size(pixels(1100.0), pixels(800.0)), |_, cx| Host {
            demo: cx.new(|_| PopconfirmDemo),
        });
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            window.draw(cx);
            window.focus_next(cx);
            window.draw(cx);
        });

        press(&mut window, "enter");
        assert!(window.update(|_, cx| {
            liora_core::is_popover_active(&"popconfirm-demo-delete".into(), cx)
        }));
        press(&mut window, "escape");
        assert!(!window.update(|_, cx| {
            liora_core::is_popover_active(&"popconfirm-demo-delete".into(), cx)
        }));
        app.quit();
        Ok(())
    }
}
