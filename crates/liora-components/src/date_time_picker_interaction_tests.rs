//! Exercise the same trigger and portal a host renders.
//! Synthetic gestures include release and a redraw between press and release.

use super::*;
use gpui::{Modifiers, VisualTestContext, point, size};
use std::{cell::RefCell, rc::Rc};

struct Page(Entity<DateTimePicker>, gpui::FocusHandle, gpui::FocusHandle);

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        crate::AppWindowFrame::new(
            "Date and time",
            div()
                .size_full()
                .child(div().id("before").size(px(20.)).track_focus(&self.2))
                .child(self.0.clone())
                .child(div().id("after").size(px(20.)).track_focus(&self.1))
                .child(crate::PortalLayer),
        )
    }
}

fn draw(w: &mut VisualTestContext) {
    w.update(|window, cx| {
        window.refresh();
        window.draw(cx);
        window.draw(cx);
    });
}

fn fixture(
    build: impl FnOnce(&mut Context<DateTimePicker>, gpui::FocusHandle) -> DateTimePicker,
) -> (
    gpui::TestAppContext,
    VisualTestContext,
    Entity<DateTimePicker>,
    gpui::FocusHandle,
    gpui::FocusHandle,
) {
    let mut app = gpui::TestAppContext::single();
    app.update(crate::init_liora);
    app.update(|cx| cx.set_reduce_motion(true));
    let after = app.update(|cx| cx.focus_handle().tab_stop(true));
    let before = app.update(|cx| cx.focus_handle().tab_stop(true));
    let picker = app.new(|cx| build(cx, after.clone()).id("dt"));
    let handle = app.open_window(size(px(1000.), px(800.)), |_, _| {
        Page(picker.clone(), after.clone(), before.clone())
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    draw(&mut window);
    (app, window, picker, after, before)
}

fn key(w: &mut VisualTestContext, key: &str) {
    // GPUI dispatches keyboard clicks on release of the activation key.
    w.simulate_keystrokes(key);
    w.update(|window, cx| {
        let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap();
        window.dispatch_event(
            gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
            cx,
        );
    });
    draw(w);
}

fn click(w: &mut VisualTestContext, target: &'static str) {
    let pos = w
        .debug_bounds(target)
        .unwrap_or_else(|| panic!("missing {target}"))
        .center();
    w.simulate_click(pos, Modifiers::none());
    draw(w);
}

fn drag_out(w: &mut VisualTestContext, target: &'static str) {
    let pos = w
        .debug_bounds(target)
        .unwrap_or_else(|| panic!("missing {target}"))
        .center();
    let outside = point(px(950.), px(750.));
    w.simulate_mouse_down(pos, MouseButton::Left, Modifiers::none());
    draw(w);
    w.simulate_mouse_move(outside, MouseButton::Left, Modifiers::none());
    w.simulate_mouse_up(outside, MouseButton::Left, Modifiers::none());
    draw(w);
}

#[test]
fn drag_out_leaves_trigger_calendar_time_and_footer_unchanged() {
    let (app, mut w, picker, _, _) = fixture(|_, _| DateTimePicker::new().minute_step(15));
    drag_out(&mut w, "dt-trigger");
    assert!(!picker.read_with(&app, |p, _| p.is_open));
    click(&mut w, "dt-trigger");
    for target in ["dt-day-1-5", "dt-minute-15", "dt-cancel", "dt-confirm"] {
        drag_out(&mut w, target);
        picker.read_with(&app, |p, _| {
            assert!(p.is_open, "{target}");
            assert_eq!(p.draft_date.day, 8);
            assert_eq!(p.draft_time.minute, 0);
            assert!(p.value_ref().is_none());
        });
    }
    app.quit();
}

#[test]
fn empty_picker_does_not_restore_cancelled_edits() {
    let (app, mut w, picker, _, _) = fixture(|_, _| DateTimePicker::new().minute_step(15));
    click(&mut w, "dt-trigger");
    click(&mut w, "dt-day-1-5");
    click(&mut w, "dt-minute-15");
    click(&mut w, "dt-cancel");
    click(&mut w, "dt-trigger");
    picker.read_with(&app, |p, _| {
        assert_eq!(p.draft_date.day, 8);
        assert_eq!(p.draft_time.minute, 0);
        assert!(p.value_ref().is_none());
    });
    app.quit();
}

#[test]
fn confirmation_releases_the_picker_before_both_notifications() {
    let calls = Rc::new(RefCell::new(Vec::new()));
    let (app, mut w, picker, after, _) = fixture(|cx, after| {
        let weak = cx.weak_entity();
        let first = calls.clone();
        let second = calls.clone();
        DateTimePicker::new()
            .on_change(move |value, window, cx| {
                // Host code can inspect or replace the same entity during notification.
                weak.update(cx, |picker, _| {
                    assert_eq!(picker.value_ref(), value);
                    assert!(!picker.is_open);
                    picker.value = None;
                })
                .unwrap();
                after.focus(window, cx);
                first.borrow_mut().push(("change", value));
            })
            .on_selection_change(move |selection, _, _| {
                let DateTimePickerSelection::Single(value) = selection else {
                    panic!("unexpected range")
                };
                second.borrow_mut().push(("selection", value));
            })
    });
    click(&mut w, "dt-trigger");
    click(&mut w, "dt-day-1-5");
    click(&mut w, "dt-confirm");
    let value = DateTimeValue::new(2026, 5, 9, 0, 0, 0);
    assert_eq!(&*calls.borrow(), &[("change", value), ("selection", value)]);
    assert!(picker.read_with(&app, |p, _| p.value_ref().is_none()));
    assert!(w.update(|window, _| after.is_focused(window)));
    app.quit();
}

#[test]
fn keyboard_moves_across_days_and_skips_the_hidden_seconds_column() {
    let calls = Rc::new(RefCell::new(Vec::new()));
    let (app, mut w, picker, after, before) = fixture(|_, _| {
        let calls = calls.clone();
        DateTimePicker::new()
            .without_seconds()
            .minute_step(15)
            .value(DateTimeValue::new(2026, 12, 31, 23, 30, 0).unwrap())
            .on_change(move |value, _, _| calls.borrow_mut().push(value.unwrap()))
    });
    w.update(|window, cx| before.focus(window, cx));
    draw(&mut w);
    for k in [
        "tab", "enter", "right", "space", "tab", "down", "tab", "end", "tab", "tab", "enter",
    ] {
        key(&mut w, k);
    }
    let value = DateTimeValue::new(2027, 1, 1, 0, 45, 0).unwrap();
    assert_eq!(*calls.borrow(), [value]);
    // Escape and reverse traversal leave the confirmed value untouched.
    for k in ["space", "right", "space", "escape", "enter", "shift-tab"] {
        key(&mut w, k);
    }
    assert!(w.update(|window, _| before.is_focused(window)));
    for k in ["tab", "space", "tab", "tab", "tab", "tab", "tab"] {
        key(&mut w, k);
    }
    assert!(w.update(|window, _| after.is_focused(window)));
    picker.read_with(&app, |p, _| {
        assert!(!p.is_open);
        assert_eq!(p.value_ref(), Some(value));
    });
    assert_eq!(calls.borrow().len(), 1);
    app.quit();
}

#[test]
fn moving_start_past_end_preserves_the_other_endpoint_and_edit_target() {
    let calls = Rc::new(RefCell::new(Vec::new()));
    let start = DateTimeValue::new(2026, 12, 30, 9, 0, 0).unwrap();
    let end = DateTimeValue::new(2026, 12, 31, 18, 0, 0).unwrap();
    let (app, mut w, picker, _, _) = fixture(|_, _| {
        let range = calls.clone();
        let all = calls.clone();
        DateTimePicker::new()
            .date_time_range()
            .range(start, end)
            .on_range_change(move |start, end, _, _| range.borrow_mut().push(("range", start, end)))
            .on_selection_change(move |selection, _, _| {
                let DateTimePickerSelection::Range { start, end } = selection else {
                    panic!("unexpected single value");
                };
                all.borrow_mut().push(("all", start, end));
            })
    });
    click(&mut w, "dt-trigger");
    click(&mut w, "dt-start-chip");
    // Move the start past the end, then continue editing the moved value.
    for k in ["tab", "tab", "right", "right", "enter", "tab", "down"] {
        key(&mut w, k);
    }
    assert!(calls.borrow().is_empty());
    assert_eq!(
        picker.read_with(&app, |p, _| p.range_ref()),
        (Some(start), Some(end))
    );
    click(&mut w, "dt-confirm");
    let moved = DateTimeValue::new(2027, 1, 1, 10, 0, 0);
    assert_eq!(
        *calls.borrow(),
        [("range", Some(end), moved), ("all", Some(end), moved)]
    );
    assert_eq!(
        picker.read_with(&app, |p, _| p.range_ref()),
        (Some(end), moved)
    );
    app.quit();
}

#[test]
fn disabled_trigger_skips_tab_and_ignores_pointer_activation() {
    let (app, mut w, picker, after, before) = fixture(|_, _| DateTimePicker::new().disabled(true));
    click(&mut w, "dt-trigger");
    w.update(|window, cx| before.focus(window, cx));
    draw(&mut w);
    key(&mut w, "tab");
    assert!(w.update(|window, _| after.is_focused(window)));
    assert!(!picker.read_with(&app, |p, _| p.is_open));
    app.quit();
}
