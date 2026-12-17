use gpui::{
    AppContext, Context, Element, Entity, Focusable, IntoElement, Modifiers, MouseButton, Render,
    TestAppContext, VisualTestContext, Window,
    accesskit::{Node, Toggled},
    div, point,
    prelude::*,
    px,
};
use liora_components::{Checkbox, CheckboxChanged, init_liora};
use std::{cell::RefCell, error::Error, rc::Rc};

type TestResult = Result<(), Box<dyn Error>>;

struct CheckboxCallerHost {
    first: Entity<Checkbox>,
    second: Entity<Checkbox>,
    locked: Entity<Checkbox>,
}

impl Render for CheckboxCallerHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .w_full()
            .h_full()
            .p_4()
            .flex()
            .flex_col()
            .items_start()
            .gap_3()
            .child(
                div()
                    .debug_selector(|| "checkbox-first".into())
                    .child(self.first.clone()),
            )
            .child(
                div()
                    .debug_selector(|| "checkbox-second".into())
                    .child(self.second.clone()),
            )
            .child(
                div()
                    .debug_selector(|| "checkbox-locked".into())
                    .child(self.locked.clone()),
            )
    }
}

fn draw(window: &mut VisualTestContext) {
    window.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
}

fn press(window: &mut VisualTestContext, key: &str) -> TestResult {
    window.simulate_keystrokes(key);
    window.update(|window, cx| -> TestResult {
        let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os)?;
        window.dispatch_event(
            gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
            cx,
        );
        window.draw(cx).clear(cx);
        Ok(())
    })
}

fn a11y_state(
    checkbox: &Entity<Checkbox>,
    window: &mut VisualTestContext,
) -> Result<(String, Toggled), Box<dyn Error>> {
    window.update(|window, cx| {
        checkbox.update(cx, |checkbox, cx| {
            let element = checkbox.render(window, cx).into_element();
            assert_eq!(element.a11y_role(), Some(gpui::Role::CheckBox));
            let mut node = Node::new(gpui::Role::CheckBox);
            element.write_a11y_info(&mut node);
            let label = node
                .label()
                .ok_or("checkbox accessible name is missing")?
                .to_owned();
            let toggled = node.toggled().ok_or("checkbox toggled state is missing")?;
            Ok((label, toggled))
        })
    })
}

#[test]
fn duplicate_checkboxes_own_pointer_keyboard_callbacks_and_disable_contracts() -> TestResult {
    let mut app = TestAppContext::single();
    app.update(init_liora);
    let changes = Rc::new(RefCell::new(Vec::<(&'static str, bool)>::new()));

    let first = app.new({
        let changes = changes.clone();
        move |cx| {
            Checkbox::new(false, cx)
                .label("Duplicate")
                .on_change(move |checked, _, _| changes.borrow_mut().push(("first", checked)))
        }
    });
    let second = app.new({
        let changes = changes.clone();
        move |cx| {
            Checkbox::new(true, cx)
                .label("Duplicate")
                .aria_label("Second")
                .on_change(move |checked, _, _| changes.borrow_mut().push(("second", checked)))
        }
    });
    let locked = app.new({
        let changes = changes.clone();
        move |cx| {
            Checkbox::new(true, cx)
                .label("Locked")
                .disabled(true)
                .on_change(move |checked, _, _| changes.borrow_mut().push(("locked", checked)))
        }
    });

    let _subscriptions = app.update(|cx| {
        let first_log = changes.clone();
        let first_sub = cx.subscribe(&first, move |_, event: &CheckboxChanged, _| {
            first_log.borrow_mut().push(("event-first", event.0));
        });
        let second_log = changes.clone();
        let second_sub = cx.subscribe(&second, move |_, event: &CheckboxChanged, _| {
            second_log.borrow_mut().push(("event-second", event.0));
        });
        let locked_log = changes.clone();
        let locked_sub = cx.subscribe(&locked, move |_, event: &CheckboxChanged, _| {
            locked_log.borrow_mut().push(("event-locked", event.0));
        });
        (first_sub, second_sub, locked_sub)
    });

    let host = CheckboxCallerHost {
        first: first.clone(),
        second: second.clone(),
        locked: locked.clone(),
    };
    let handle = app.add_window(move |_, _| host);
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    draw(&mut window);

    let first_bounds = window
        .debug_bounds("checkbox-first")
        .ok_or("first checkbox was not painted")?;
    let second_bounds = window
        .debug_bounds("checkbox-second")
        .ok_or("second checkbox was not painted")?;
    let locked_bounds = window
        .debug_bounds("checkbox-locked")
        .ok_or("locked checkbox was not painted")?;
    assert_ne!(first_bounds.origin, second_bounds.origin);
    assert_ne!(second_bounds.origin, locked_bounds.origin);
    assert!(first_bounds.size.width > px(0.0) && first_bounds.size.height > px(0.0));
    let first_hit = first_bounds.origin + point(px(8.0), px(8.0));
    let locked_hit = locked_bounds.origin + point(px(8.0), px(8.0));

    let first_focus = first.read_with(&app, |checkbox, cx| checkbox.focus_handle(cx));
    let second_focus = second.read_with(&app, |checkbox, cx| checkbox.focus_handle(cx));
    let locked_focus = locked.read_with(&app, |checkbox, cx| checkbox.focus_handle(cx));
    assert!(first_focus.tab_stop);
    assert!(second_focus.tab_stop);
    assert!(!locked_focus.tab_stop);
    assert_ne!(first_focus, second_focus);
    assert_ne!(first_focus, locked_focus);

    window.update(|window, cx| {
        let first_id = first.update(cx, |checkbox, cx| {
            checkbox.render(window, cx).into_element().id()
        });
        let second_id = second.update(cx, |checkbox, cx| {
            checkbox.render(window, cx).into_element().id()
        });
        let locked_id = locked.update(cx, |checkbox, cx| {
            checkbox.render(window, cx).into_element().id()
        });
        assert_ne!(first_id, second_id);
        assert_ne!(first_id, locked_id);
        assert_ne!(second_id, locked_id);
    });
    assert_eq!(
        a11y_state(&first, &mut window)?,
        ("Duplicate".to_owned(), Toggled::False)
    );
    assert_eq!(
        a11y_state(&second, &mut window)?,
        ("Second".to_owned(), Toggled::True)
    );
    assert_eq!(
        a11y_state(&locked, &mut window)?,
        ("Locked".to_owned(), Toggled::True)
    );
    assert!(changes.borrow().is_empty());

    // A press alone is inert; release inside activates only the owning entity.
    window.simulate_mouse_down(first_hit, MouseButton::Left, Modifiers::none());
    draw(&mut window);
    assert!(changes.borrow().is_empty());
    window.simulate_mouse_up(first_hit, MouseButton::Left, Modifiers::none());
    draw(&mut window);
    assert_eq!(*changes.borrow(), [("first", true), ("event-first", true)]);
    assert_eq!(
        a11y_state(&first, &mut window)?,
        ("Duplicate".to_owned(), Toggled::True)
    );
    assert_eq!(
        a11y_state(&second, &mut window)?,
        ("Second".to_owned(), Toggled::True)
    );
    changes.borrow_mut().clear();

    // Disabled checkboxes ignore pointer activation and keep their checked state.
    window.simulate_mouse_down(locked_hit, MouseButton::Left, Modifiers::none());
    draw(&mut window);
    window.simulate_mouse_up(locked_hit, MouseButton::Left, Modifiers::none());
    draw(&mut window);
    window.simulate_click(locked_hit, Modifiers::none());
    draw(&mut window);
    assert!(changes.borrow().is_empty());
    assert_eq!(
        a11y_state(&locked, &mut window)?,
        ("Locked".to_owned(), Toggled::True)
    );

    // Programmatic focus still cannot activate a disabled checkbox by keyboard.
    window.update(|window, cx| window.focus(&locked_focus, cx));
    draw(&mut window);
    window.update(|window, _| assert!(locked_focus.is_focused(window)));
    press(&mut window, "space")?;
    press(&mut window, "enter")?;
    assert!(changes.borrow().is_empty());
    assert_eq!(
        a11y_state(&locked, &mut window)?,
        ("Locked".to_owned(), Toggled::True)
    );

    // Enabled duplicates traverse in order; the disabled instance has no tab stop.
    window.update(|window, cx| window.focus(&first_focus, cx));
    draw(&mut window);
    press(&mut window, "tab")?;
    window.update(|window, _| {
        assert!(second_focus.is_focused(window));
        assert!(!locked_focus.is_focused(window));
    });
    press(&mut window, "tab")?;
    window.update(|window, _| assert!(first_focus.is_focused(window)));
    press(&mut window, "shift-tab")?;
    window.update(|window, _| assert!(second_focus.is_focused(window)));
    press(&mut window, "shift-tab")?;
    window.update(|window, _| assert!(first_focus.is_focused(window)));

    // Space and Enter toggle the focused entity once with the new payload.
    press(&mut window, "space")?;
    assert_eq!(
        *changes.borrow(),
        [("first", false), ("event-first", false)]
    );
    assert_eq!(
        a11y_state(&first, &mut window)?,
        ("Duplicate".to_owned(), Toggled::False)
    );
    changes.borrow_mut().clear();
    press(&mut window, "enter")?;
    assert_eq!(*changes.borrow(), [("first", true), ("event-first", true)]);
    assert_eq!(
        a11y_state(&first, &mut window)?,
        ("Duplicate".to_owned(), Toggled::True)
    );
    changes.borrow_mut().clear();

    window.update(|window, cx| window.focus(&second_focus, cx));
    draw(&mut window);
    press(&mut window, "space")?;
    assert_eq!(
        *changes.borrow(),
        [("second", false), ("event-second", false)]
    );
    assert_eq!(
        a11y_state(&second, &mut window)?,
        ("Second".to_owned(), Toggled::False)
    );
    assert_eq!(
        a11y_state(&first, &mut window)?,
        ("Duplicate".to_owned(), Toggled::True)
    );
    changes.borrow_mut().clear();
    press(&mut window, "enter")?;
    assert_eq!(
        *changes.borrow(),
        [("second", true), ("event-second", true)]
    );
    assert_eq!(
        a11y_state(&second, &mut window)?,
        ("Second".to_owned(), Toggled::True)
    );
    changes.borrow_mut().clear();

    // Re-enabling preserves focus identity, restores tab order, and allows activation.
    let locked_before = locked.read_with(&app, |checkbox, cx| checkbox.focus_handle(cx));
    app.update(|cx| {
        locked.update(cx, |checkbox, cx| checkbox.set_disabled(false, cx));
    });
    let locked_after = locked.read_with(&app, |checkbox, cx| checkbox.focus_handle(cx));
    assert_eq!(locked_after, locked_before);
    assert!(locked_after.tab_stop);
    draw(&mut window);
    window.simulate_click(locked_hit, Modifiers::none());
    draw(&mut window);
    assert_eq!(
        *changes.borrow(),
        [("locked", false), ("event-locked", false)]
    );
    assert_eq!(
        a11y_state(&locked, &mut window)?,
        ("Locked".to_owned(), Toggled::False)
    );
    changes.borrow_mut().clear();

    window.update(|window, cx| window.focus(&second_focus, cx));
    draw(&mut window);
    press(&mut window, "tab")?;
    window.update(|window, _| assert!(locked_focus.is_focused(window)));
    press(&mut window, "space")?;
    assert_eq!(
        *changes.borrow(),
        [("locked", true), ("event-locked", true)]
    );
    assert_eq!(
        a11y_state(&locked, &mut window)?,
        ("Locked".to_owned(), Toggled::True)
    );

    app.quit();
    Ok(())
}
