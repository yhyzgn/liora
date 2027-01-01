//! Shows committed time with callback-backed feedback in Gallery and Docs.
//! Keyboard previews and canceled pointer gestures leave that feedback unchanged.

use gpui::{App, Context, Entity, IntoElement, Render, Window, prelude::*};
use liora_components::{Paragraph, Space, Text, TimePicker, TimeValue};

pub fn basic_time_picker() -> TimePicker {
    TimePicker::new().id("docs-time-picker-basic").width_md()
}

pub fn basic_time_picker_demo(cx: &mut App) -> Entity<BasicTimePickerDemo> {
    cx.new(|cx| {
        let demo = cx.entity().downgrade();
        let picker = cx.new(|_| {
            basic_time_picker().on_change(move |value, _, cx| {
                let _ = demo.update(cx, |demo: &mut BasicTimePickerDemo, cx| {
                    demo.selected = value;
                    cx.notify();
                });
            })
        });
        BasicTimePickerDemo {
            picker,
            selected: None,
        }
    })
}

pub struct BasicTimePickerDemo {
    picker: Entity<TimePicker>,
    selected: Option<TimeValue>,
}

impl BasicTimePickerDemo {
    fn selected_text(&self) -> String {
        self.selected
            .map(|value| value.format())
            .unwrap_or_else(|| "尚未选择".to_string())
    }
}

impl Render for BasicTimePickerDemo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Space::new()
            .vertical()
            .gap_md()
            .child(self.picker.clone())
            .child(Text::new(format!("当前选择：{}", self.selected_text())))
            .child(Paragraph::with_text(
                "Tab 聚焦，Enter / Space 打开；Left / Right 切换时、分、秒列，Up / Down 按步进循环预览，Home / End 选择当前列首项 / 末项。",
            ))
            .child(Paragraph::with_text(
                "Enter / Space 确认并返回触发器；Escape 取消预览并返回触发器；Tab / Shift+Tab 放弃预览，移至触发器之后 / 之前的控件。鼠标在同一选项内按下并释放才提交，拖出后释放可取消。",
            ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::Cell, rc::Rc};

    struct Surface(Entity<BasicTimePickerDemo>, gpui::FocusHandle);

    impl Render for Surface {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let content = Space::new()
                .vertical()
                .child(
                    gpui::div()
                        .id("before-time-picker")
                        .size(gpui::px(20.0))
                        .track_focus(&self.1),
                )
                .child(self.0.clone())
                .child(liora_components::PortalLayer);
            liora_components::AppWindowFrame::new("TimePicker keyboard feedback", content)
        }
    }

    fn press(window: &mut gpui::VisualTestContext, key: &str) {
        window.simulate_keystrokes(key);
        window.update(|window, cx| {
            let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os)
                .expect("valid test keystroke");
            window.dispatch_event(
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                cx,
            );
            // GPUI completes frame cleanup inside draw before the next interaction.
            window.draw(cx);
        });
    }

    #[test]
    fn keyboard_commit_notifies_feedback_and_escape_preserves_it() {
        let mut app = gpui::TestAppContext::single();
        app.update(liora_components::init_liora);
        let before = app.update(|cx| cx.focus_handle().tab_stop(true));
        let demo = app.update(basic_time_picker_demo);
        let notifications = Rc::new(Cell::new(0));
        let observed = notifications.clone();
        let _subscription =
            app.update(|cx| cx.observe(&demo, move |_, _| observed.set(observed.get() + 1)));
        let handle = app.add_window(|_, _| Surface(demo.clone(), before.clone()));
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            window.draw(cx);
            before.focus(window, cx);
        });

        press(&mut window, "tab");
        window.update(|window, cx| {
            assert!(window.focused(cx).is_some());
            assert_ne!(
                window.focused(cx),
                Some(before.clone()),
                "Tab must enter the picker from the host sentinel"
            );
        });
        for key in ["enter", "end", "right", "end", "right", "end"] {
            press(&mut window, key);
        }
        assert_eq!(
            demo.read_with(&app, |demo, _| demo.selected_text()),
            "尚未选择"
        );
        assert_eq!(notifications.get(), 0, "preview must not publish feedback");

        press(&mut window, "space");
        assert_eq!(
            demo.read_with(&app, |demo, _| demo.selected_text()),
            "23:59:59"
        );
        assert_eq!(
            notifications.get(),
            1,
            "commit must notify the feedback owner once"
        );

        for key in ["space", "home", "escape"] {
            press(&mut window, key);
        }
        assert_eq!(
            demo.read_with(&app, |demo, _| demo.selected_text()),
            "23:59:59"
        );
        assert_eq!(
            notifications.get(),
            1,
            "cancel must preserve committed feedback"
        );
        app.quit();
    }
}
