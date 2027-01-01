use super::*;
use gpui::{FocusHandle, VisualTestContext};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

struct Page {
    before: FocusHandle,
    after: FocusHandle,
    pickers: [Entity<TimePicker>; 2],
    modified: Rc<Cell<usize>>,
    second_at_bottom: bool,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let modified = self.modified.clone();
        div()
            .size_full()
            .flex()
            .flex_col()
            .on_key_down(move |event, window, cx| {
                let m = event.keystroke.modifiers;
                if m.control
                    || m.alt
                    || m.platform
                    || m.function
                    || (m.shift && event.keystroke.key != "tab")
                {
                    modified.set(modified.get() + 1);
                } else if event.keystroke.key == "tab" {
                    if m.shift {
                        window.focus_prev(cx);
                    } else {
                        window.focus_next(cx);
                    }
                }
            })
            .child(div().id("before").size(px(20.0)).track_focus(&self.before))
            .child(self.pickers[0].clone())
            // Place the second trigger against the viewport edge for placement regressions.
            .child(
                div()
                    .when(self.second_at_bottom, |slot| {
                        slot.absolute().left_0().bottom_0()
                    })
                    .child(self.pickers[1].clone()),
            )
            .child(
                div()
                    .id("after")
                    .debug_selector(|| "after".into())
                    .absolute()
                    .top_0()
                    .left(px(400.0))
                    .size(px(30.0))
                    .track_focus(&self.after),
            )
            .child(crate::PortalLayer)
    }
}

fn draw(w: &mut VisualTestContext) {
    w.update(|w, cx| {
        w.refresh();
        w.draw(cx);
        w.draw(cx);
    });
}

fn key(w: &mut VisualTestContext, key: &str) {
    w.simulate_keystrokes(key);
    w.update(|w, cx| {
        let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap();
        w.dispatch_event(
            gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
            cx,
        );
    });
    draw(w);
}

fn mouse(
    w: &mut VisualTestContext,
    selector: &'static str,
) -> Result<(), Box<dyn std::error::Error>> {
    gesture(w, selector, selector)
}

// Redraw between events so a premature toggle can replace the hit target.
fn gesture(
    w: &mut VisualTestContext,
    selector: &'static str,
    release: &'static str,
) -> Result<(), Box<dyn std::error::Error>> {
    let end = w
        .debug_bounds(release)
        .ok_or_else(|| format!("missing release target: {release}"))?
        .center();
    let position = w
        .debug_bounds(selector)
        .ok_or_else(|| format!("missing time picker mouse target bounds: {selector}"))?
        .center();
    w.update(|w, cx| {
        w.dispatch_event(
            gpui::PlatformInput::MouseDown(gpui::MouseDownEvent {
                position,
                button: MouseButton::Left,
                modifiers: gpui::Modifiers::none(),
                click_count: 1,
                first_mouse: false,
            }),
            cx,
        );
    });
    draw(w);
    w.update(|w, cx| {
        w.dispatch_event(
            gpui::PlatformInput::MouseUp(gpui::MouseUpEvent {
                position: end,
                button: MouseButton::Left,
                modifiers: gpui::Modifiers::none(),
                click_count: 1,
            }),
            cx,
        );
    });
    draw(w);
    Ok(())
}

fn time(hour: u32, minute: u32, second: u32) -> TimeValue {
    TimeValue::new(hour, minute, second).unwrap()
}

fn record_commits(
    owner: gpui::WeakEntity<TimePicker>,
    calls: Rc<RefCell<Vec<TimeValue>>>,
) -> impl Fn(Option<TimeValue>, &mut Window, &mut App) {
    move |value, _, cx| {
        let committed = owner.upgrade().map(|picker| picker.read(cx).value_ref());
        assert_eq!(committed, Some(value));
        calls.borrow_mut().push(value.unwrap());
    }
}

fn fixture(tab_stops: bool) -> TimePickerFixture {
    fixture_with_placement(tab_stops, false)
}

type TimePickerFixture = (
    gpui::TestAppContext,
    VisualTestContext,
    [Entity<TimePicker>; 2],
    Rc<RefCell<Vec<TimeValue>>>,
    Rc<Cell<usize>>,
    FocusHandle,
    FocusHandle,
);

// Exercise both layouts through the same GPUI dispatch path.
fn fixture_with_placement(tab_stops: bool, second_at_bottom: bool) -> TimePickerFixture {
    let mut app = gpui::TestAppContext::single();
    app.update(crate::init_liora);
    let before = app.update(|cx| cx.focus_handle().tab_stop(tab_stops));
    let after = app.update(|cx| cx.focus_handle().tab_stop(tab_stops));
    let calls = Rc::new(RefCell::new(Vec::new()));
    let modified = Rc::new(Cell::new(0));
    let pickers = app.update(|cx| {
        std::array::from_fn(|i| {
            let calls = calls.clone();
            cx.new(|cx| {
                let picker = TimePicker::new()
                    .id(format!("time-{i}"))
                    .minute_step(15)
                    .second_step(30)
                    .value(if i == 0 {
                        time(9, 30, 15)
                    } else {
                        time(18, 45, 17)
                    })
                    .on_change(record_commits(cx.weak_entity(), calls));
                if i == 1 {
                    picker.without_seconds()
                } else {
                    picker
                }
            })
        })
    });
    let handle = app.add_window(|_, _| Page {
        before: before.clone(),
        after: after.clone(),
        pickers: pickers.clone(),
        modified: modified.clone(),
        second_at_bottom,
    });
    let mut w = VisualTestContext::from_window(handle.into(), &app);
    draw(&mut w);
    w.update(|w, cx| before.focus(w, cx));
    (app, w, pickers, calls, modified, before, after)
}

#[test]
fn dispatched_navigation_previews_steps_and_commits_once() {
    let result = check_dispatched_navigation_previews_steps_and_commits_once();
    assert!(result.is_ok(), "{result:?}");
}

fn check_dispatched_navigation_previews_steps_and_commits_once()
-> Result<(), Box<dyn std::error::Error>> {
    let (app, mut w, p, calls, modified, before, after) = fixture(true);
    key(&mut w, "tab");
    let trigger = w
        .update(|w, cx| w.focused(cx))
        .ok_or_else(|| std::io::Error::other("time picker trigger must be focused"))?;
    assert_ne!(trigger, before);
    assert_ne!(trigger, after);
    key(&mut w, "enter");
    w.update(|w, cx| {
        assert!(p[0].read(cx).is_open);
        assert_ne!(w.focused(cx), Some(trigger.clone()));
    });
    for k in [
        "home", "up", "down", "end", "right", "home", "up", "down", "end", "right", "home", "up",
        "down", "end",
    ] {
        key(&mut w, k);
    }
    w.update(|_, cx| assert_eq!(p[0].read(cx).value_ref(), Some(time(9, 30, 15))));
    let last_hour = w
        .debug_bounds("time-0-hour-23")
        .ok_or_else(|| std::io::Error::other("last hour option must be visible"))?;
    let last_hour_center = last_hour.center();
    let last_hour_visible = w.update(|_, cx| {
        p[0].read(cx)
            .keyboard
            .as_ref()
            .map(|keyboard| keyboard.scrolls[0].bounds().contains(&last_hour_center))
    });
    assert_eq!(last_hour_visible, Some(true));
    assert!(calls.borrow().is_empty());
    for k in [
        "ctrl-right",
        "shift-left",
        "alt-enter",
        "cmd-space",
        "fn-home",
        "ctrl-tab",
        "ctrl-escape",
    ] {
        key(&mut w, k);
    }
    assert_eq!(modified.get(), 7);
    w.update(|_, cx| assert!(p[0].read(cx).is_open));
    key(&mut w, "space");
    assert_eq!(*calls.borrow(), [time(23, 45, 30)]);
    w.update(|w, cx| {
        assert!(!p[0].read(cx).is_open);
        assert_eq!(w.focused(cx), Some(trigger.clone()));
    });
    // A held activation must not reopen the just-committed control.
    w.update(|w, cx| {
        w.dispatch_event(
            gpui::PlatformInput::KeyDown(gpui::KeyDownEvent {
                keystroke: gpui::Keystroke::parse("space").unwrap(),
                is_held: true,
                prefer_character_input: false,
            }),
            cx,
        );
    });
    draw(&mut w);
    w.update(|_, cx| assert!(!p[0].read(cx).is_open));
    assert_eq!(calls.borrow().len(), 1);
    app.quit();
    Ok(())
}

#[test]
fn dispatched_hidden_seconds_and_latest_callback_are_preserved() {
    let (app, mut w, p, calls, _, _, _) = fixture(true);
    key(&mut w, "tab");
    key(&mut w, "tab");
    key(&mut w, "space");
    w.update(|_, cx| assert!(p[1].read(cx).is_open));
    // Left wraps to minutes, not the hidden seconds segment.
    key(&mut w, "left");
    key(&mut w, "up");
    let replacement = Rc::new(RefCell::new(Vec::new()));
    w.update(|_, cx| {
        p[1].update(cx, |p, cx| {
            p.set_on_change(record_commits(cx.weak_entity(), replacement.clone()), cx);
        })
    });
    key(&mut w, "enter");
    assert!(calls.borrow().is_empty());
    assert_eq!(*replacement.borrow(), [time(18, 30, 17)]);
    w.update(|_, cx| assert_eq!(p[1].read(cx).display_text(), "18:30"));
    app.quit();
}

#[test]
fn dispatched_escape_and_bidirectional_tab_exit_cancel_preview() {
    let (app, mut w, p, calls, _, before, after) = fixture(true);
    key(&mut w, "tab");
    let trigger = w.update(|w, cx| w.focused(cx)).unwrap();
    key(&mut w, "space");
    key(&mut w, "down");
    key(&mut w, "escape");
    w.update(|w, cx| {
        assert!(!p[0].read(cx).is_open);
        assert_eq!(w.focused(cx), Some(trigger));
    });
    key(&mut w, "enter");
    key(&mut w, "down");
    key(&mut w, "shift-tab");
    w.update(|w, cx| {
        assert!(before.is_focused(w));
        assert!(!p[0].read(cx).is_open);
    });
    key(&mut w, "tab");
    key(&mut w, "enter");
    key(&mut w, "tab");
    key(&mut w, "space");
    w.update(|_, cx| assert!(p[1].read(cx).is_open));
    key(&mut w, "tab");
    w.update(|w, _| assert!(after.is_focused(w)));
    assert!(calls.borrow().is_empty());
    w.update(|_, cx| assert_eq!(p[0].read(cx).value_ref(), Some(time(9, 30, 15))));
    app.quit();
}

#[test]
fn dispatched_disabled_and_dismissal_opt_outs_stay_inactive()
-> Result<(), Box<dyn std::error::Error>> {
    let (app, mut w, p, calls, _, before, _) = fixture(true);
    w.update(|_, cx| {
        p[0].update(cx, |p, cx| {
            p.close_on_escape = false;
            p.close_on_click_outside = false;
            cx.notify();
        })
    });
    key(&mut w, "tab");
    key(&mut w, "enter");
    key(&mut w, "escape");
    mouse(&mut w, "after")?;
    w.update(|_, cx| assert!(p[0].read(cx).is_open));
    w.update(|_, cx| {
        p[0].update(cx, |p, cx| {
            p.disabled = true;
            cx.notify();
        })
    });
    draw(&mut w);
    w.update(|_, cx| assert!(!p[0].read(cx).is_open));
    w.update(|w, cx| before.focus(w, cx));
    key(&mut w, "tab");
    key(&mut w, "space");
    w.update(|_, cx| {
        assert!(!p[0].read(cx).is_open);
        assert!(p[1].read(cx).is_open);
    });
    assert!(calls.borrow().is_empty());
    app.quit();
    Ok(())
}

#[test]
fn dispatched_pointer_selection_preserves_uncommitted_keyboard_preview()
-> Result<(), Box<dyn std::error::Error>> {
    let (app, mut w, p, calls, _, _, _) = fixture(true);
    key(&mut w, "tab");
    let trigger = w.update(|w, cx| w.focused(cx)).unwrap();
    key(&mut w, "enter");
    key(&mut w, "down");
    w.update(|_, cx| assert_eq!(p[0].read(cx).value_ref(), Some(time(9, 30, 15))));
    assert!(calls.borrow().is_empty());
    mouse(&mut w, "time-0-minute-0")?;
    assert_eq!(*calls.borrow(), [time(10, 0, 15)]);
    w.update(|w, cx| {
        assert_eq!(p[0].read(cx).value_ref(), Some(time(10, 0, 15)));
        assert!(!p[0].read(cx).is_open);
        assert_eq!(w.focused(cx), Some(trigger));
    });
    app.quit();
    Ok(())
}

#[test]
fn dispatched_open_controlled_replacement_scrolls_each_selected_column() {
    let (app, mut w, p, calls, _, _, _) = fixture(true);
    key(&mut w, "tab");
    key(&mut w, "enter");
    w.update(|_, cx| assert!(p[0].read(cx).is_open));

    w.update(|_, cx| {
        p[0].update(cx, |picker, cx| {
            picker.set_value(Some(time(23, 45, 30)), cx);
        });
    });
    draw(&mut w);

    let option_centers = ["time-0-hour-23", "time-0-minute-45", "time-0-second-30"]
        .map(|selector| w.debug_bounds(selector).unwrap().center());
    w.update(|_, cx| {
        let picker = p[0].read(cx);
        let keyboard = picker.keyboard.as_ref().unwrap();
        for (scroll, option) in keyboard.scrolls.iter().zip(option_centers) {
            assert!(
                scroll.bounds().contains(&option),
                "controlled value option should remain visible after replacement"
            );
        }
        assert_eq!(picker.value_ref(), Some(time(23, 45, 30)));
    });
    assert!(calls.borrow().is_empty());
    app.quit();
}

#[test]
fn dispatched_pointer_open_selection_toggle_and_outside_focus()
-> Result<(), Box<dyn std::error::Error>> {
    let (app, mut w, p, calls, _, _, after) = fixture(true);
    mouse(&mut w, "time-0-trigger")?;
    w.update(|_, cx| assert!(p[0].read(cx).is_open));
    key(&mut w, "down");
    key(&mut w, "enter");
    assert_eq!(*calls.borrow(), [time(10, 30, 15)]);
    mouse(&mut w, "time-0-trigger")?;
    mouse(&mut w, "time-0-minute-0")?;
    assert_eq!(*calls.borrow(), [time(10, 30, 15), time(10, 0, 15)]);
    mouse(&mut w, "time-0-trigger")?;
    mouse(&mut w, "time-0-trigger")?;
    w.update(|_, cx| assert!(!p[0].read(cx).is_open));
    mouse(&mut w, "time-0-trigger")?;
    mouse(&mut w, "after")?;
    w.update(|w, cx| {
        assert!(!p[0].read(cx).is_open);
        assert!(after.is_focused(w));
    });
    assert_eq!(calls.borrow().len(), 2);
    app.quit();
    Ok(())
}

#[test]
fn dispatched_off_grid_steps_and_programmatic_replacement_use_current_value() {
    for step in [1, 7, 15, 60] {
        let (app, mut w, p, calls, _, _, _) = fixture(true);
        w.update(|_, cx| {
            p[0].update(cx, |p, cx| {
                p.minute_step = step;
                p.second_step = step;
                p.set_value(Some(time(2, 13, 17)), cx);
            })
        });
        draw(&mut w);
        key(&mut w, "tab");
        key(&mut w, "enter");
        key(&mut w, "right");
        key(&mut w, "down");
        let last = 59 / step * step;
        let next = if 13 / step * step + step > last {
            0
        } else {
            13 / step * step + step
        };
        w.update(|_, cx| {
            assert_eq!(
                p[0].read(cx).keyboard.as_ref().unwrap().preview,
                time(2, next, 17)
            )
        });
        key(&mut w, "end");
        key(&mut w, "down");
        w.update(|_, cx| assert_eq!(p[0].read(cx).keyboard.as_ref().unwrap().preview.minute, 0));
        key(&mut w, "up");
        w.update(|_, cx| {
            assert_eq!(
                p[0].read(cx).keyboard.as_ref().unwrap().preview.minute,
                last
            )
        });
        key(&mut w, "right");
        key(&mut w, "end");
        key(&mut w, "down");
        w.update(|_, cx| assert_eq!(p[0].read(cx).keyboard.as_ref().unwrap().preview.second, 0));
        key(&mut w, "right");
        w.update(|_, cx| assert_eq!(p[0].read(cx).keyboard.as_ref().unwrap().column, 0));
        // Replacing a controlled value while open invalidates the old preview.
        w.update(|_, cx| p[0].update(cx, |p, cx| p.set_value(Some(time(4, 5, 6)), cx)));
        key(&mut w, "right");
        key(&mut w, "end");
        key(&mut w, "right");
        key(&mut w, "home");
        key(&mut w, "up");
        assert!(calls.borrow().is_empty());
        key(&mut w, "enter");
        assert_eq!(*calls.borrow(), [time(4, last, last)]);
        app.quit();
    }
}

#[test]
fn dispatched_tab_wrap_skips_the_retiring_panel() {
    let (app, mut w, p, calls, _, _, _) = fixture(false);
    w.update(|_, cx| {
        p[1].update(cx, |p, cx| {
            p.disabled = true;
            cx.notify();
        })
    });
    draw(&mut w);
    key(&mut w, "tab");
    let trigger = w.update(|w, cx| w.focused(cx)).unwrap();
    for exit in ["tab", "shift-tab"] {
        key(&mut w, "enter");
        key(&mut w, exit);
        w.update(|w, cx| {
            assert!(!p[0].read(cx).is_open);
            assert_eq!(w.focused(cx), Some(trigger.clone()));
        });
    }
    assert!(calls.borrow().is_empty());
    app.quit();
}

#[test]
fn dispatched_panel_click_recovers_focus_after_outside_opt_out()
-> Result<(), Box<dyn std::error::Error>> {
    let (app, mut w, p, calls, _, _, after) = fixture(true);
    w.update(|_, cx| {
        p[0].update(cx, |p, cx| {
            p.close_on_click_outside = false;
            cx.notify();
        })
    });
    key(&mut w, "tab");
    key(&mut w, "enter");
    mouse(&mut w, "after")?;
    w.update(|w, _| assert!(after.is_focused(w)));
    mouse(&mut w, "time-0-heading")?;
    w.update(|w, cx| assert!(p[0].read(cx).keyboard.as_ref().unwrap().panel.is_focused(w)));
    key(&mut w, "down");
    key(&mut w, "enter");
    assert_eq!(*calls.borrow(), [time(10, 30, 15)]);
    app.quit();
    Ok(())
}

#[test]
fn dispatched_trigger_drag_out_preserves_visibility_and_focus()
-> Result<(), Box<dyn std::error::Error>> {
    let (app, mut w, p, calls, _, before, _) = fixture(true);
    gesture(&mut w, "time-0-trigger", "after")?;
    w.update(|w, cx| {
        assert!(!p[0].read(cx).is_open);
        assert!(before.is_focused(w));
    });
    mouse(&mut w, "time-0-trigger")?;
    gesture(&mut w, "time-0-trigger", "after")?;
    w.update(|w, cx| {
        let picker = p[0].read(cx);
        assert!(picker.is_open);
        assert!(picker.keyboard.as_ref().unwrap().panel.is_focused(w));
    });
    assert!(calls.borrow().is_empty());
    app.quit();
    Ok(())
}

#[test]
fn dispatched_cross_row_release_cancels_then_host_can_replace_selection()
-> Result<(), Box<dyn std::error::Error>> {
    let (app, mut w, p, calls, _, _, after) = fixture(true);
    let log = calls.clone();
    let target = after.clone();
    w.update(|_, cx| {
        p[0].update(cx, |picker, cx| {
            let owner = cx.weak_entity();
            picker.set_on_change(
                move |value, window, cx| {
                    // Host writes and focus changes must survive the rest of this click.
                    let owner = owner.upgrade().unwrap();
                    assert_eq!(owner.read(cx).value_ref(), value);
                    log.borrow_mut().push(value.unwrap());
                    owner.update(cx, |picker, cx| picker.set_value(Some(time(12, 45, 0)), cx));
                    target.focus(window, cx);
                },
                cx,
            );
        })
    });
    mouse(&mut w, "time-0-trigger")?;
    key(&mut w, "down");
    gesture(&mut w, "time-0-minute-0", "time-0-minute-15")?;
    w.update(|w, cx| {
        let picker = p[0].read(cx);
        assert!(picker.is_open);
        assert_eq!(picker.value_ref(), Some(time(9, 30, 15)));
        assert!(picker.keyboard.as_ref().unwrap().panel.is_focused(w));
    });
    assert!(calls.borrow().is_empty());
    mouse(&mut w, "time-0-minute-0")?;
    assert_eq!(*calls.borrow(), [time(10, 0, 15)]);
    w.update(|w, cx| {
        let picker = p[0].read(cx);
        assert!(!picker.is_open);
        assert_eq!(picker.value_ref(), Some(time(12, 45, 0)));
        assert!(after.is_focused(w));
    });
    app.quit();
    Ok(())
}

#[test]
fn dispatched_popup_fits_above_bottom_trigger_and_below_top_trigger()
-> Result<(), Box<dyn std::error::Error>> {
    let (app, mut w, p, calls, _, _, after) = fixture_with_placement(true, true);
    mouse(&mut w, "time-0-trigger")?;
    let top_trigger = w.debug_bounds("time-0-trigger").unwrap();
    let top_heading = w.debug_bounds("time-0-heading").unwrap();
    assert!(top_heading.top() > top_trigger.bottom());
    mouse(&mut w, "time-0-trigger")?;

    mouse(&mut w, "time-1-trigger")?;
    let trigger = w.debug_bounds("time-1-trigger").unwrap();
    let heading = w.debug_bounds("time-1-heading").unwrap();
    w.update(|w, cx| {
        assert_eq!(trigger.bottom(), w.viewport_size().height);
        let keyboard = p[1].read(cx).keyboard.as_ref().unwrap();
        assert!(keyboard.panel.is_focused(w));
        // Measure painted content and the scroll viewport to catch clipping below the trigger.
        assert!(heading.top() >= px(8.0));
        assert!(keyboard.scrolls[0].bounds().bottom() < trigger.top());
    });

    key(&mut w, "end");
    let last_hour = w.debug_bounds("time-1-hour-23").unwrap().center();
    w.update(|_, cx| {
        let keyboard = p[1].read(cx).keyboard.as_ref().unwrap();
        assert!(keyboard.scrolls[0].bounds().contains(&last_hour));
    });
    mouse(&mut w, "time-1-hour-23")?;
    assert_eq!(*calls.borrow(), [time(23, 45, 17)]);
    w.update(|w, cx| {
        assert!(
            p[1].read(cx)
                .keyboard
                .as_ref()
                .unwrap()
                .trigger
                .is_focused(w)
        )
    });

    key(&mut w, "enter");
    key(&mut w, "home");
    key(&mut w, "enter");
    assert_eq!(*calls.borrow(), [time(23, 45, 17), time(0, 45, 17)]);

    mouse(&mut w, "time-1-trigger")?;
    mouse(&mut w, "time-1-trigger")?;
    w.update(|_, cx| assert!(!p[1].read(cx).is_open));
    mouse(&mut w, "time-1-trigger")?;
    mouse(&mut w, "after")?;
    w.update(|w, cx| {
        assert!(!p[1].read(cx).is_open);
        assert!(after.is_focused(w));
    });
    assert_eq!(calls.borrow().len(), 2);
    app.quit();
    Ok(())
}
