use std::{cell::RefCell, rc::Rc};

use gpui::{
    AppContext, Context, Entity, FocusHandle, Focusable, InteractiveElement, IntoElement,
    ParentElement, Render, Styled, TestAppContext, VisualTestContext,
};
use liora_components::{AppWindowFrame, Input, Textarea};

struct Surface {
    before: FocusHandle,
    input: Entity<Input>,
    textarea: Entity<Textarea>,
    after: FocusHandle,
}

impl Render for Surface {
    fn render(&mut self, _: &mut gpui::Window, _: &mut Context<Self>) -> impl IntoElement {
        AppWindowFrame::new(
            "Input and Textarea dispatch",
            gpui::div()
                .flex()
                .flex_col()
                .child(
                    gpui::div()
                        .id("before")
                        .track_focus(&self.before)
                        .tab_index(0),
                )
                .child(self.input.clone())
                .child(self.textarea.clone())
                .child(
                    gpui::div()
                        .id("after")
                        .track_focus(&self.after)
                        .tab_index(0),
                ),
        )
    }
}

#[test]
fn same_window_focus_routes_rejected_edits_and_preserves_each_editor_anchor() {
    let mut app = TestAppContext::single();
    app.update(liora_components::init_liora);
    let changes = Rc::new(RefCell::new(Vec::new()));
    let input = app.new(|cx| {
        let changes = changes.clone();
        Input::new("猫🙂ab", cx)
            .filter(|value| value.chars().count() != 3 && !value.contains('X'))
            .on_change(move |value, _| changes.borrow_mut().push(value.to_owned()))
    });
    let textarea = app.new(|cx| Textarea::new("猫🙂ab", cx).rows(3).max_length(2));
    let before = app.update(|cx| cx.focus_handle().tab_stop(true));
    let after = app.update(|cx| cx.focus_handle().tab_stop(true));
    let handle = app.add_window(|_, _| Surface {
        before: before.clone(),
        input: input.clone(),
        textarea: textarea.clone(),
        after: after.clone(),
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, cx| {
        window.focus(&before, cx);
        window.draw(cx).clear(cx);
    });

    window.simulate_keystrokes("tab");
    window.update(|window, cx| assert!(input.focus_handle(cx).is_focused(window)));
    window.simulate_keystrokes("end backspace");
    window.update(|_, cx| assert_eq!(input.read(cx).value().as_ref(), "猫🙂ab"));
    assert!(changes.borrow().is_empty());
    window.simulate_keystrokes("shift-home");
    window.simulate_input("X");
    window.update(|_, cx| assert_eq!(input.read(cx).value().as_ref(), "猫🙂ab"));
    assert!(changes.borrow().is_empty());
    window.simulate_input("猫");
    window.update(|window, cx| {
        assert_eq!(input.read(cx).value().as_ref(), "猫");
        assert!(input.focus_handle(cx).is_focused(window));
        assert_eq!(textarea.read(cx).value(cx).as_ref(), "猫🙂ab");
    });
    assert_eq!(*changes.borrow(), ["猫"]);

    window.simulate_keystrokes("tab");
    window.update(|window, cx| assert!(textarea.focus_handle(cx).is_focused(window)));
    window.simulate_keystrokes("end backspace");
    window.update(|_, cx| assert_eq!(textarea.read(cx).value(cx).as_ref(), "猫🙂ab"));
    window.simulate_keystrokes("shift-home");
    window.simulate_input("🙂");
    window.update(|window, cx| {
        assert_eq!(textarea.read(cx).value(cx).as_ref(), "🙂");
        assert!(textarea.focus_handle(cx).is_focused(window));
        assert_eq!(input.read(cx).value().as_ref(), "猫");
    });
    assert_eq!(*changes.borrow(), ["猫"]);

    window.simulate_keystrokes("tab");
    window.update(|window, _| assert!(after.is_focused(window)));
    window.simulate_keystrokes("shift-tab");
    window.update(|window, cx| assert!(textarea.focus_handle(cx).is_focused(window)));
    window.simulate_input("T");
    window.simulate_input("Z");
    window.simulate_keystrokes("shift-tab");
    window.update(|window, cx| {
        assert!(input.focus_handle(cx).is_focused(window));
        assert!(!textarea.focus_handle(cx).is_focused(window));
        assert_eq!(textarea.read(cx).value(cx).as_ref(), "🙂T");
    });
    window.simulate_input("I");
    window.simulate_input("Z");
    window.update(|window, cx| {
        window.draw(cx).clear(cx);
        assert!(input.focus_handle(cx).is_focused(window));
        assert_eq!(input.read(cx).value().as_ref(), "猫I");
        assert_eq!(textarea.read(cx).value(cx).as_ref(), "🙂T");
    });
    assert_eq!(*changes.borrow(), ["猫", "猫I"]);
    app.quit();
}
