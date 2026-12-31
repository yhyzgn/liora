//! CheckboxGroup button style.

use gpui::{AppContext, Context, Render, Window};
use liora_components::{CheckboxGroup, Space};

fn city_checkbox_group(cx: &mut Context<CheckboxGroup>) -> CheckboxGroup {
    CheckboxGroup::new(
        vec!["New York", "Washington", "Los Angeles", "Chicago"],
        vec![1],
        cx,
    )
    .button()
}

struct CheckboxButtonsDemo {
    large: gpui::Entity<CheckboxGroup>,
    default: gpui::Entity<CheckboxGroup>,
    small: gpui::Entity<CheckboxGroup>,
    stretch: gpui::Entity<CheckboxGroup>,
}

impl CheckboxButtonsDemo {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            large: cx.new(|cx| city_checkbox_group(cx).large()),
            default: cx.new(city_checkbox_group),
            small: cx.new(|cx| city_checkbox_group(cx).small()),
            stretch: cx.new(|cx| city_checkbox_group(cx).stretch(true)),
        }
    }
}

impl Render for CheckboxButtonsDemo {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl gpui::IntoElement {
        Space::new()
            .vertical()
            .gap_md()
            .child(self.large.clone())
            .child(self.default.clone())
            .child(self.small.clone())
            .child(self.stretch.clone())
    }
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{
        Context, Entity, IntoElement, ParentElement, Render, TestAppContext, VisualTestContext,
        Window, div, px, size,
    };
    use std::{cell::RefCell, rc::Rc};

    struct GroupHost {
        group: Entity<CheckboxGroup>,
    }

    impl Render for GroupHost {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div().child(self.group.clone())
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
            // GPUI completes frame cleanup inside draw before the next interaction.
            window.draw(cx);
        });
    }

    #[test]
    fn docs_checkbox_group_factory_keyboard_changes_once_and_disabled_group_stays_put()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut app = TestAppContext::single();
        app.update(liora_components::init_liora);
        let changes = Rc::new(RefCell::new(Vec::<Vec<usize>>::new()));
        let enabled_changes = changes.clone();
        let handle = app.open_window(size(px(600.0), px(300.0)), move |_, cx| GroupHost {
            group: cx.new(|cx| {
                city_checkbox_group(cx)
                    .on_change(move |selected, _, _| enabled_changes.borrow_mut().push(selected))
            }),
        });
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            window.draw(cx);
            window.focus_next(cx);
            window.draw(cx);
        });
        press(&mut window, "space");
        press(&mut window, "enter");
        assert_eq!(*changes.borrow(), [vec![0, 1], vec![1]]);

        app.quit();

        let mut disabled_app = TestAppContext::single();
        disabled_app.update(liora_components::init_liora);
        let disabled_changes = Rc::new(RefCell::new(Vec::<Vec<usize>>::new()));
        let observed = disabled_changes.clone();
        let handle = disabled_app.open_window(size(px(600.0), px(300.0)), move |_, cx| GroupHost {
            group: cx.new(|cx| {
                city_checkbox_group(cx)
                    .disabled(true, cx)
                    .on_change(move |selected, _, _| observed.borrow_mut().push(selected))
            }),
        });
        let mut window = VisualTestContext::from_window(handle.into(), &disabled_app);
        window.update(|window, cx| {
            window.draw(cx);
            window.focus_next(cx);
            window.draw(cx);
        });
        press(&mut window, "space");
        assert!(disabled_changes.borrow().is_empty());
        disabled_app.quit();
        Ok(())
    }
}
