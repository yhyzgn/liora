use gpui::{AnyView, App, Context, Entity, Render, Window, prelude::*};
use liora_components::{Alert, AlertType, Button, Space, Title};

use liora_components::layout_helpers::page;

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|cx| AlertDemo {
        closable: cx.new(|_| ClosableAlertDemo { visible: [true; 2] }),
    })
    .into()
}

struct AlertDemo {
    closable: Entity<ClosableAlertDemo>,
}

impl Render for AlertDemo {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        page(
            "Alert 警告",
            "用于页面中展示重要的提示信息。",
            Space::new()
                .vertical()
                .gap_lg()
                .child(
                    Space::new()
                        .vertical()
                        .gap_md()
                        .child(Alert::new("Info Alert").alert_type(AlertType::Info))
                        .child(Alert::new("Success Alert").alert_type(AlertType::Success))
                        .child(Alert::new("Warning Alert").alert_type(AlertType::Warning))
                        .child(Alert::new("Error Alert").alert_type(AlertType::Error)),
                )
                .child(Title::new("辅助性文字").h3())
                .child(
                    // Keep severity explicit even when the user cannot distinguish the tint.
                    Alert::new("警告 · 文件尚未同步")
                        .alert_type(AlertType::Warning)
                        .description(
                            "本地修改已保存。连接网络后再试一次，避免覆盖其他设备上的版本。",
                        ),
                )
                .child(Title::new("关闭与恢复").h3())
                .child(self.closable.clone()),
        )
    }
}

pub fn render_closable(cx: &mut App) -> AnyView {
    cx.new(|_| ClosableAlertDemo { visible: [true; 2] }).into()
}

struct ClosableAlertDemo {
    visible: [bool; 2],
}

impl Render for ClosableAlertDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        gpui::div()
            .flex()
            .flex_col()
            .gap_3()
            .children(self.visible.iter().enumerate().map(|(index, visible)| {
                let view = cx.entity().clone();
                if *visible {
                    Alert::new("Dismissible warning")
                        .id(("dismissible-alert", index))
                        .alert_type(AlertType::Warning)
                        .description("Close this alert, then restore it using the button.")
                        .closable(true)
                        .on_close(move |_, cx| {
                            view.update(cx, |this, cx| {
                                this.visible[index] = false;
                                cx.notify();
                            });
                        })
                        .into_any_element()
                } else {
                    Button::new(format!("Restore alert {}", index + 1))
                        .on_click(move |_, _, cx| {
                            view.update(cx, |this, cx| {
                                this.visible[index] = true;
                                cx.notify();
                            });
                        })
                        .into_any_element()
                }
            }))
    }
}

#[cfg(test)]
mod keyboard_lifecycle_tests {
    use super::*;
    use gpui::{
        IntoElement, KeyUpEvent, Keystroke, PlatformInput, TestAppContext, VisualTestContext,
    };
    use liora_components::AppWindowFrame;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    struct Page(Entity<ClosableAlertDemo>);

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            AppWindowFrame::new("Alert lifecycle", self.0.clone())
                .mode(liora_components::WindowFrameMode::System)
        }
    }

    fn release(window: &mut VisualTestContext, key: &str) -> TestResult {
        window.update(|window, cx| -> TestResult {
            let keystroke = Keystroke::parse_with_os(key, cx.platform_info().os)?;
            window.dispatch_event(PlatformInput::KeyUp(KeyUpEvent { keystroke }), cx);
            window.draw(cx);
            Ok(())
        })
    }

    #[test]
    fn real_alert_demo_keyboard_dismissal_traversal_and_restore() -> TestResult {
        let mut app = TestAppContext::single();
        app.update(liora_components::init_liora);
        let handle =
            app.add_window(|_, cx| Page(cx.new(|_| ClosableAlertDemo { visible: [true; 2] })));
        let demo = handle.update(&mut app, |page, _, _| page.0.clone())?;
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            window.draw(cx);
            window.focus_next(cx);
            window.draw(cx);
        });
        window.simulate_keystrokes("tab");
        window.update(|window, cx| window.draw(cx));
        let removed_focus = window.update(|window, cx| {
            window
                .focused(cx)
                .map(|focus| focus.downgrade())
                .ok_or_else(|| std::io::Error::other("second close has no focus"))
        })?;
        window.simulate_event(gpui::KeyDownEvent {
            keystroke: gpui::Keystroke::parse("enter").unwrap(),
            is_held: false,
            prefer_character_input: false,
        });
        assert_eq!(demo.read_with(&app, |demo, _| demo.visible), [true, true]);
        release(&mut window, "enter")?;
        assert_eq!(demo.read_with(&app, |demo, _| demo.visible), [true, false]);

        window.simulate_keystrokes("tab");
        window.update(|window, cx| window.draw(cx));
        let first_focus = window.update(|window, cx| {
            window
                .focused(cx)
                .map(|focus| focus.downgrade())
                .ok_or_else(|| std::io::Error::other("Tab has no live focus"))
        })?;
        assert_ne!(first_focus, removed_focus);
        window.simulate_keystrokes("shift-tab");
        window.update(|window, cx| window.draw(cx));
        let restore_focus = window.update(|window, cx| {
            window
                .focused(cx)
                .map(|focus| focus.downgrade())
                .ok_or_else(|| std::io::Error::other("Restore has no focus"))
        })?;
        assert_ne!(restore_focus, removed_focus);
        assert_ne!(restore_focus, first_focus);
        window.simulate_event(gpui::KeyDownEvent {
            keystroke: gpui::Keystroke::parse("enter").unwrap(),
            is_held: false,
            prefer_character_input: false,
        });
        assert_eq!(demo.read_with(&app, |demo, _| demo.visible), [true, false]);
        release(&mut window, "enter")?;
        assert_eq!(demo.read_with(&app, |demo, _| demo.visible), [true, true]);

        window.simulate_keystrokes("tab");
        window.update(|window, cx| window.draw(cx));
        let returned_first_focus = window.update(|window, cx| {
            window
                .focused(cx)
                .map(|focus| focus.downgrade())
                .ok_or_else(|| std::io::Error::other("restored page has no first close focus"))
        })?;
        assert_eq!(returned_first_focus, first_focus);
        window.simulate_keystrokes("tab");
        window.update(|window, cx| window.draw(cx));
        let replacement_focus = window.update(|window, cx| {
            window
                .focused(cx)
                .map(|focus| focus.downgrade())
                .ok_or_else(|| std::io::Error::other("replacement close has no focus"))
        })?;
        assert_ne!(replacement_focus, first_focus);
        assert_ne!(replacement_focus, restore_focus);
        release(&mut window, "enter")?;
        assert_eq!(
            demo.read_with(&app, |demo, _| demo.visible),
            [true, true],
            "a release without a new keydown must not activate a replacement close control"
        );
        let after_unarmed_release = window.update(|window, cx| {
            window
                .focused(cx)
                .map(|focus| focus.downgrade())
                .ok_or_else(|| std::io::Error::other("unarmed release lost replacement focus"))
        })?;
        assert_eq!(after_unarmed_release, replacement_focus);
        window.simulate_event(gpui::KeyDownEvent {
            keystroke: gpui::Keystroke::parse("enter").unwrap(),
            is_held: false,
            prefer_character_input: false,
        });
        assert_eq!(demo.read_with(&app, |demo, _| demo.visible), [true, true]);
        release(&mut window, "enter")?;
        assert_eq!(
            demo.read_with(&app, |demo, _| demo.visible),
            [true, false],
            "the same replacement close must respond to a paired Enter activation"
        );
        app.quit();
        Ok(())
    }
}
