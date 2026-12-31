//! RadioGroup button style.

use gpui::{AppContext, Context, Render, Window};
use liora_components::{RadioGroup, Space};

fn city_radio_group(cx: &mut Context<RadioGroup>) -> RadioGroup {
    RadioGroup::new(
        vec!["New York", "Washington", "Los Angeles", "Chicago"],
        1,
        cx,
    )
    .button()
}

struct RadioButtonsDemo {
    large: gpui::Entity<RadioGroup>,
    default: gpui::Entity<RadioGroup>,
    small: gpui::Entity<RadioGroup>,
    stretch: gpui::Entity<RadioGroup>,
}

impl RadioButtonsDemo {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            large: cx.new(|cx| city_radio_group(cx).large()),
            default: cx.new(city_radio_group),
            small: cx.new(|cx| city_radio_group(cx).small()),
            stretch: cx.new(|cx| city_radio_group(cx).stretch(true)),
        }
    }
}

impl Render for RadioButtonsDemo {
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
        group: Entity<RadioGroup>,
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
    fn docs_radio_group_factory_arrows_change_once_and_disabled_group_stays_put()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut app = TestAppContext::single();
        app.update(liora_components::init_liora);
        let changes = Rc::new(RefCell::new(Vec::<usize>::new()));
        let enabled_changes = changes.clone();
        let handle = app.open_window(size(px(600.0), px(300.0)), move |_, cx| GroupHost {
            group: cx.new(|cx| {
                city_radio_group(cx)
                    .on_change(move |index, _, _| enabled_changes.borrow_mut().push(index))
            }),
        });
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            window.draw(cx);
            window.focus_next(cx);
            window.draw(cx);
        });
        press(&mut window, "right");
        press(&mut window, "left");
        press(&mut window, "up");
        assert_eq!(*changes.borrow(), [2, 1, 0]);
        app.quit();

        let mut disabled_app = TestAppContext::single();
        disabled_app.update(liora_components::init_liora);
        let disabled_changes = Rc::new(RefCell::new(Vec::<usize>::new()));
        let observed = disabled_changes.clone();
        let handle = disabled_app.open_window(size(px(600.0), px(300.0)), move |_, cx| GroupHost {
            group: cx.new(|cx| {
                city_radio_group(cx)
                    .disabled(true)
                    .on_change(move |index, _, _| observed.borrow_mut().push(index))
            }),
        });
        let mut window = VisualTestContext::from_window(handle.into(), &disabled_app);
        window.update(|window, cx| {
            window.draw(cx);
            window.focus_next(cx);
            window.draw(cx);
        });
        press(&mut window, "right");
        assert!(disabled_changes.borrow().is_empty());
        disabled_app.quit();
        Ok(())
    }
}
