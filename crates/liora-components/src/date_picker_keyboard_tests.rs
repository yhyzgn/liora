use super::*;
use gpui::{FocusHandle, Render, VisualTestContext};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
struct Page {
    before: FocusHandle,
    after: FocusHandle,
    pickers: [Entity<DatePicker>; 2],
    modified: Rc<Cell<usize>>,
    anchor: gpui::Point<Pixels>,
    custom_frame: bool,
}
impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let modified = self.modified.clone();
        crate::AppWindowFrame::new(
            "DatePicker keyboard test",
            div()
                .size_full()
                .flex()
                .pl(self.anchor.x)
                .pt(self.anchor.y)
                .flex_col()
                .on_key_down(move |event, _, _| {
                    let m = event.keystroke.modifiers;
                    if m.control
                        || m.alt
                        || m.platform
                        || m.function
                        || (m.shift && event.keystroke.key != "tab")
                    {
                        modified.set(modified.get() + 1);
                    }
                })
                .child(div().id("before").size(px(20.0)).track_focus(&self.before))
                .children(self.pickers.iter().cloned())
                .child(
                    div()
                        .id("after")
                        .debug_selector(|| "after".into())
                        .absolute()
                        .top_0()
                        .left(px(400.0))
                        .size(px(30.0))
                        .track_focus(&self.after)
                        .on_mouse_down(MouseButton::Left, {
                            let after = self.after.clone();
                            move |_, window, cx| after.focus(window, cx)
                        }),
                )
                .child(crate::PortalLayer),
        )
        .mode(if self.custom_frame {
            crate::WindowFrameMode::Custom
        } else {
            crate::WindowFrameMode::System
        })
    }
}
fn date(day: u32) -> DateValue {
    DateValue::new(2026, 6, day).unwrap()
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

fn raw_key_down(w: &mut VisualTestContext, key: &str, is_held: bool) {
    w.update(|w, cx| {
        let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap();
        w.dispatch_event(
            gpui::PlatformInput::KeyDown(gpui::KeyDownEvent {
                keystroke,
                is_held,
                prefer_character_input: false,
            }),
            cx,
        );
    });
}

fn raw_key_up(w: &mut VisualTestContext, key: &str) {
    w.update(|w, cx| {
        let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap();
        w.dispatch_event(
            gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
            cx,
        );
    });
    draw(w);
}

fn draw(w: &mut VisualTestContext) {
    w.update(|w, cx| {
        w.refresh();
        w.draw(cx);
        w.draw(cx);
    });
}
fn fixture() -> (
    gpui::TestAppContext,
    VisualTestContext,
    [Entity<DatePicker>; 2],
    Rc<RefCell<Vec<DateValue>>>,
    Rc<Cell<usize>>,
    FocusHandle,
    FocusHandle,
) {
    let mut app = gpui::TestAppContext::single();
    app.update(crate::init_liora);
    let before = app.update(|cx| cx.focus_handle().tab_stop(true));
    let after = app.update(|cx| cx.focus_handle().tab_stop(true));
    let calls = Rc::new(RefCell::new(Vec::new()));
    let modified = Rc::new(Cell::new(0));
    let pickers = app.update(|cx| {
        std::array::from_fn(|i| {
            let calls = calls.clone();
            cx.new(|_| {
                DatePicker::new()
                    .id(format!("picker-{i}"))
                    .value(date(15))
                    .on_change(move |v, _, _| calls.borrow_mut().push(v.unwrap()))
            })
        })
    });
    let handle = app.add_window(|_, _| Page {
        before: before.clone(),
        after: after.clone(),
        pickers: pickers.clone(),
        modified: modified.clone(),
        anchor: gpui::point(px(0.0), px(0.0)),
        custom_frame: false,
    });
    let mut w = VisualTestContext::from_window(handle.into(), &app);
    draw(&mut w);
    w.update(|w, cx| before.focus(w, cx));
    (app, w, pickers, calls, modified, before, after)
}
#[test]
fn dispatched_entry_navigation_commit_and_sibling_identity() {
    let (app, mut w, p, calls, modified, before, after) = fixture();
    key(&mut w, "tab");
    let trigger = w.update(|w, cx| w.focused(cx)).unwrap();
    assert_ne!(trigger, before);
    assert_ne!(trigger, after);
    key(&mut w, "enter");
    w.update(|_, cx| assert!(p[0].read(cx).is_open));
    for k in ["right", "down", "home", "end", "left", "up"] {
        key(&mut w, k)
    }
    assert!(calls.borrow().is_empty());
    w.update(|_, cx| assert_eq!(p[0].read(cx).value_ref(), Some(date(15))));
    for k in [
        "ctrl-right",
        "shift-left",
        "alt-enter",
        "cmd-space",
        "fn-home",
    ] {
        key(&mut w, k)
    }
    assert_eq!(modified.get(), 5);
    draw(&mut w);
    key(&mut w, "space");
    assert_eq!(*calls.borrow(), [date(20)]);
    w.update(|w, cx| {
        assert!(!p[0].read(cx).is_open);
        assert_eq!(w.focused(cx), Some(trigger.clone()));
    });
    key(&mut w, "tab");
    key(&mut w, "space");
    w.update(|_, cx| {
        assert!(!p[0].read(cx).is_open);
        assert!(p[1].read(cx).is_open)
    });
    key(&mut w, "enter");
    assert_eq!(*calls.borrow(), [date(20), date(15)]);
    app.quit();
}
#[test]
fn activation_preserves_held_press_and_rejects_focus_aba() {
    let (app, mut w, p, _, _, before, _) = fixture();
    key(&mut w, "tab");
    raw_key_down(&mut w, "enter", false);
    raw_key_down(&mut w, "enter", true);
    raw_key_up(&mut w, "enter");
    w.update(|_, cx| assert!(p[0].read(cx).is_open));
    key(&mut w, "escape");

    let trigger = w.update(|_, cx| p[0].read(cx).keyboard.as_ref().unwrap().trigger.clone());
    w.update(|w, cx| {
        let enter = gpui::Keystroke::parse_with_os("enter", cx.platform_info().os).unwrap();
        w.dispatch_event(
            gpui::PlatformInput::KeyDown(gpui::KeyDownEvent {
                keystroke: enter.clone(),
                is_held: false,
                prefer_character_input: false,
            }),
            cx,
        );
        before.focus(w, cx);
        trigger.focus(w, cx);
        w.dispatch_event(
            gpui::PlatformInput::KeyDown(gpui::KeyDownEvent {
                keystroke: enter.clone(),
                is_held: true,
                prefer_character_input: false,
            }),
            cx,
        );
        w.dispatch_event(
            gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke: enter }),
            cx,
        );
    });
    draw(&mut w);
    w.update(|_, cx| assert!(!p[0].read(cx).is_open));
    key(&mut w, "space");
    w.update(|_, cx| assert!(p[0].read(cx).is_open));
    app.quit();
}
#[test]
fn header_reanchor_policies_tab_exit_and_retirement() {
    let (app, mut w, p, calls, _, before, after) = fixture();
    key(&mut w, "tab");
    key(&mut w, "enter");
    key(&mut w, "shift-tab"); // next-year header
    key(&mut w, "space");
    w.update(|_, cx| assert_eq!(p[0].read(cx).view_year, 2027));
    key(&mut w, "tab");
    key(&mut w, "enter");
    assert_eq!(*calls.borrow(), [DateValue::new(2027, 6, 1).unwrap()]);
    key(&mut w, "enter");
    key(&mut w, "escape");
    w.update(|_, cx| assert!(!p[0].read(cx).is_open));
    w.update(|_, cx| p[0].update(cx, |p, _| p.close_on_escape = false));
    key(&mut w, "space");
    key(&mut w, "escape");
    w.update(|_, cx| assert!(p[0].read(cx).is_open));
    key(&mut w, "tab");
    w.update(|_, cx| assert!(!p[0].read(cx).is_open)); // next sibling trigger
    key(&mut w, "space");
    key(&mut w, "tab");
    w.update(|w, _| assert!(after.is_focused(w)));
    key(&mut w, "shift-tab");
    key(&mut w, "enter");
    for _ in 0..5 {
        key(&mut w, "shift-tab");
    } // through four header stops to trigger
    key(&mut w, "shift-tab"); // first picker trigger
    key(&mut w, "space");
    w.update(|window, cx| p[0].update(cx, |p, cx| p.set_disabled(true, window, cx)));
    draw(&mut w);
    w.update(|_, cx| assert!(!p[0].read(cx).is_open));
    assert_eq!(calls.borrow().len(), 1);
    w.update(|w, cx| before.focus(w, cx));
    key(&mut w, "tab");
    key(&mut w, "space");
    w.update(|_, cx| assert!(p[1].read(cx).is_open));
    app.quit();
}

fn mouse_down(w: &mut VisualTestContext, position: gpui::Point<Pixels>) {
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
}

#[test]
fn all_modes_mismatched_mouse_release_retires_trigger_header_and_cell_press() {
    for (mode, start, committed, cell_selector, header_selector, previous_year) in [
        (
            DatePickerType::Date,
            date(15),
            date(16),
            "picker-0-day-2026-06-16",
            "picker-0-prev-year",
            2025,
        ),
        (
            DatePickerType::DateRange,
            date(15),
            date(16),
            "picker-0-day-2026-06-16",
            "picker-0-prev-year",
            2025,
        ),
        (
            DatePickerType::Month,
            DateValue::new(2026, 6, 1).unwrap(),
            DateValue::new(2026, 7, 1).unwrap(),
            "picker-0-month-2026-7",
            "picker-0-prev-year",
            2025,
        ),
        (
            DatePickerType::MonthRange,
            DateValue::new(2026, 6, 1).unwrap(),
            DateValue::new(2026, 7, 1).unwrap(),
            "picker-0-month-2026-7",
            "picker-0-prev-year",
            2025,
        ),
        (
            DatePickerType::Year,
            DateValue::new(2026, 1, 1).unwrap(),
            DateValue::new(2027, 1, 1).unwrap(),
            "picker-0-year-2027",
            "picker-0-prev-years",
            2014,
        ),
        (
            DatePickerType::YearRange,
            DateValue::new(2026, 1, 1).unwrap(),
            DateValue::new(2027, 1, 1).unwrap(),
            "picker-0-year-2027",
            "picker-0-prev-years",
            2014,
        ),
    ] {
        for origin in ["trigger", "previous-year-header", "cell"] {
            let (app, mut w, p, _, _, _, _) = fixture();
            let events = Rc::new(RefCell::new(Vec::new()));
            w.update(|_, cx| {
                p[0].update(cx, |picker, cx| {
                    picker.picker_type = mode;
                    picker.set_value(Some(start), cx);
                    if mode.is_range() {
                        picker.set_range(Some(start), None, cx);
                    }
                    let log = events.clone();
                    picker.set_on_change(
                        move |value, _, _| {
                            log.borrow_mut()
                                .push(("specific", DatePickerSelection::Single(value)));
                        },
                        cx,
                    );
                    let log = events.clone();
                    picker.set_on_range_change(
                        move |start, end, _, _| {
                            log.borrow_mut()
                                .push(("specific", DatePickerSelection::Range { start, end }));
                        },
                        cx,
                    );
                    let log = events.clone();
                    picker.set_on_selection_change(
                        move |selection, _, _| log.borrow_mut().push(("selection", selection)),
                        cx,
                    );
                });
            });
            draw(&mut w);
            if origin != "trigger" {
                let trigger = w.debug_bounds("picker-0-trigger").unwrap().center();
                click(&mut w, trigger);
            }
            let (selector, pending_origin) = match origin {
                "trigger" => ("picker-0-trigger", 5),
                "previous-year-header" => (header_selector, 0),
                _ => (cell_selector, 4),
            };
            let point = w.debug_bounds(selector).unwrap().center();
            mouse_down(&mut w, point);
            w.update(|_, cx| {
                assert_eq!(
                    p[0].read(cx).keyboard.as_ref().unwrap().pointer_origin,
                    Some(pending_origin),
                    "{mode:?} {origin} down"
                );
            });
            // The mismatched up consumes the native pending down; the later Left up is inert.
            for button in [MouseButton::Right, MouseButton::Left] {
                w.simulate_mouse_up(point, button, gpui::Modifiers::none());
                draw(&mut w);
                w.update(|_, cx| {
                    let picker = p[0].read(cx);
                    assert_eq!(picker.is_open, origin != "trigger", "{mode:?} {origin}");
                    assert_eq!((picker.view_year, picker.view_month), (2026, start.month));
                    assert_eq!(picker.value_ref(), Some(start));
                    assert_eq!(picker.range_ref(), (mode.is_range().then_some(start), None));
                    let keyboard = picker.keyboard.as_ref().unwrap();
                    assert_eq!(keyboard.active, start);
                    assert_eq!(keyboard.pointer_origin, None);
                    assert_eq!(keyboard.activation, None);
                });
                assert!(events.borrow().is_empty(), "{mode:?} {origin} {button:?}");
            }
            click(&mut w, point);
            w.update(|_, cx| {
                let picker = p[0].read(cx);
                assert_eq!(
                    picker.is_open,
                    origin != "cell",
                    "{mode:?} {origin} recovery"
                );
                assert_eq!(
                    (picker.view_year, picker.view_month),
                    if origin == "previous-year-header" {
                        (previous_year, start.month)
                    } else if origin == "cell" {
                        (committed.year, committed.month)
                    } else {
                        (2026, start.month)
                    }
                );
                assert_eq!(
                    picker.value_ref(),
                    Some(if origin == "cell" && !mode.is_range() {
                        committed
                    } else {
                        start
                    })
                );
                assert_eq!(
                    picker.range_ref(),
                    (
                        mode.is_range().then_some(start),
                        (mode.is_range() && origin == "cell").then_some(committed)
                    )
                );
                assert_eq!(picker.keyboard.as_ref().unwrap().pointer_origin, None);
            });
            if origin == "cell" {
                let payload = if mode.is_range() {
                    DatePickerSelection::Range {
                        start: Some(start),
                        end: Some(committed),
                    }
                } else {
                    DatePickerSelection::Single(Some(committed))
                };
                assert_eq!(
                    *events.borrow(),
                    [("specific", payload), ("selection", payload)],
                    "{mode:?} {origin} recovery"
                );
            } else {
                assert!(events.borrow().is_empty(), "{mode:?} {origin} recovery");
            }
            app.quit();
        }
    }
}

#[test]
fn dispatched_pointer_open_focuses_grid_and_restores_trigger()
-> Result<(), Box<dyn std::error::Error>> {
    let (app, mut w, p, calls, _, _, _) = fixture();
    // Compare settled colors without the panel entrance fading the grid.
    app.update(|cx| cx.set_reduce_motion(true));
    let position = w
        .debug_bounds("picker-0-trigger")
        .ok_or("date picker trigger bounds")?
        .center();
    click(&mut w, position);
    w.update(|w, cx| {
        let picker = p[0].read(cx);
        assert!(picker.is_open);
        assert!(picker.keyboard.as_ref().unwrap().grid.is_focused(w));
    });
    // Opening with the pointer focuses the grid silently until the first arrow key.
    let has_outline = |w: &mut VisualTestContext| {
        w.update(|w, cx| {
            w.painted_quads().iter().any(|quad| {
                quad.border_widths.top.0 == 2. * w.scale_factor()
                    && quad.border_color == cx.global::<liora_core::Config>().theme.primary.base
            })
        })
    };
    assert!(!has_outline(&mut w));
    key(&mut w, "right");
    assert!(has_outline(&mut w));
    key(&mut w, "enter");
    assert_eq!(*calls.borrow(), [date(16)]);
    w.update(|w, cx| {
        let picker = p[0].read(cx);
        assert!(!picker.is_open);
        assert!(picker.keyboard.as_ref().unwrap().trigger.is_focused(w));
    });
    click(&mut w, position);
    key(&mut w, "escape");
    w.update(|w, cx| {
        let picker = p[0].read(cx);
        assert!(!picker.is_open);
        assert!(picker.keyboard.as_ref().unwrap().trigger.is_focused(w));
    });
    assert_eq!(*calls.borrow(), [date(16)]);
    click(&mut w, position);
    let day = w.debug_bounds("picker-0-day-2026-06-17").unwrap().center();
    mouse_down(&mut w, day);
    w.simulate_mouse_up(day, MouseButton::Left, gpui::Modifiers::none());
    draw(&mut w);
    assert_eq!(*calls.borrow(), [date(16), date(17)]);
    w.update(|w, cx| {
        let picker = p[0].read(cx);
        assert!(!picker.is_open);
        assert!(picker.keyboard.as_ref().unwrap().trigger.is_focused(w));
    });
    click(&mut w, position);
    click(&mut w, position);
    w.update(|w, cx| {
        let picker = p[0].read(cx);
        assert!(!picker.is_open);
        assert!(picker.keyboard.as_ref().unwrap().trigger.is_focused(w));
    });
    assert_eq!(*calls.borrow(), [date(16), date(17)]);
    app.quit();
    Ok(())
}
#[test]
fn pointer_release_outside_and_disable_reenable_cancel_pending_press() {
    let (app, mut w, p, calls, _, _, _) = fixture();
    let trigger = w.debug_bounds("picker-0-trigger").unwrap().center();
    let outside = w.debug_bounds("after").unwrap().center();
    mouse_down(&mut w, trigger);
    w.simulate_mouse_up(outside, MouseButton::Left, gpui::Modifiers::none());
    draw(&mut w);
    w.update(|_, cx| assert!(!p[0].read(cx).is_open));

    mouse_down(&mut w, trigger);
    w.update(|window, cx| p[0].update(cx, |picker, cx| picker.set_disabled(true, window, cx)));
    w.update(|window, cx| p[0].update(cx, |picker, cx| picker.set_disabled(false, window, cx)));
    w.simulate_mouse_up(trigger, MouseButton::Left, gpui::Modifiers::none());
    draw(&mut w);
    assert!(calls.borrow().is_empty());
    w.update(|_, cx| assert!(!p[0].read(cx).is_open));

    click(&mut w, trigger);
    let header = w.debug_bounds("picker-0-prev-year").unwrap().center();
    let original_year = w.update(|_, cx| p[0].read(cx).view_year);
    mouse_down(&mut w, header);
    w.simulate_mouse_up(outside, MouseButton::Left, gpui::Modifiers::none());
    draw(&mut w);
    w.update(|_, cx| assert_eq!(p[0].read(cx).view_year, original_year));
    mouse_down(&mut w, header);
    w.update(|window, cx| p[0].update(cx, |picker, cx| picker.set_disabled(true, window, cx)));
    w.update(|window, cx| p[0].update(cx, |picker, cx| picker.set_disabled(false, window, cx)));
    w.simulate_mouse_up(header, MouseButton::Left, gpui::Modifiers::none());
    draw(&mut w);
    w.update(|_, cx| {
        assert_eq!(p[0].read(cx).view_year, original_year);
        assert!(!p[0].read(cx).is_open);
    });
    app.quit();
}

#[test]
fn outside_dismissal_optout_and_pointer_adjacent_semantics() {
    let (app, mut w, p, calls, _, _, after) = fixture();
    key(&mut w, "tab");
    key(&mut w, "enter");
    w.update(|w, cx| {
        assert!(p[0].read(cx).keyboard.as_ref().unwrap().grid.is_focused(w));
        assert!(!after.is_focused(w));
    });
    let destination = w.debug_bounds("after").unwrap().center();
    mouse_down(&mut w, destination);
    w.simulate_mouse_up(destination, MouseButton::Left, gpui::Modifiers::none());
    draw(&mut w);
    w.update(|w, cx| {
        assert!(!p[0].read(cx).is_open);
        assert!(after.is_focused(w));
    });
    assert!(calls.borrow().is_empty());
    w.update(|_, cx| p[0].update(cx, |p, _| p.close_on_click_outside = false));
    key(&mut w, "shift-tab");
    key(&mut w, "shift-tab");
    key(&mut w, "space");
    mouse_down(&mut w, destination);
    w.simulate_mouse_up(destination, MouseButton::Left, gpui::Modifiers::none());
    draw(&mut w);
    w.update(|w, cx| {
        assert!(p[0].read(cx).is_open);
        assert!(after.is_focused(w));
    });
    // June 2026's fifth week, third cell is adjacent July 1: pointer selection remains legal.
    let position = w
        .debug_bounds("picker-0-day-2026-07-01")
        .expect("adjacent July date")
        .center();
    mouse_down(&mut w, position);
    w.simulate_mouse_up(position, MouseButton::Left, gpui::Modifiers::none());
    draw(&mut w);
    assert_eq!(*calls.borrow(), [DateValue::new(2026, 7, 1).unwrap()]);
    w.update(|_, cx| assert!(!p[0].read(cx).is_open));
    app.quit();
}
#[test]
fn all_modes_escape_and_outside_dismissal_preserve_focus_policy() {
    for mode in [
        DatePickerType::Date,
        DatePickerType::DateRange,
        DatePickerType::Month,
        DatePickerType::MonthRange,
        DatePickerType::Year,
        DatePickerType::YearRange,
    ] {
        let (app, mut w, p, _, _, before, after) = fixture();
        w.update(|_, cx| {
            p[0].update(cx, |picker, cx| {
                picker.picker_type = mode;
                picker.set_value(Some(date(15)), cx);
            })
        });
        key(&mut w, "tab");
        key(&mut w, "enter");
        let destination = w.debug_bounds("after").unwrap().center();
        mouse_down(&mut w, destination);
        w.simulate_mouse_up(destination, MouseButton::Left, gpui::Modifiers::none());
        draw(&mut w);
        w.update(|w, cx| {
            assert!(!p[0].read(cx).is_open);
            assert!(after.is_focused(w));
        });

        w.update(|w, cx| before.focus(w, cx));
        key(&mut w, "tab");
        key(&mut w, "enter");
        w.update(|_, cx| {
            p[0].update(cx, |picker, cx| {
                picker.close_on_click_outside = false;
                cx.notify();
            })
        });
        draw(&mut w);
        mouse_down(&mut w, destination);
        w.simulate_mouse_up(destination, MouseButton::Left, gpui::Modifiers::none());
        draw(&mut w);
        w.update(|w, cx| {
            assert!(p[0].read(cx).is_open);
            assert!(after.is_focused(w));
        });
        key(&mut w, "escape");
        w.update(|w, cx| {
            assert!(p[0].read(cx).is_open);
            assert!(after.is_focused(w));
            let grid = p[0].read(cx).keyboard.as_ref().unwrap().grid.clone();
            grid.focus(w, cx);
        });
        key(&mut w, "escape");
        w.update(|w, cx| {
            assert!(!p[0].read(cx).is_open);
            assert!(
                p[0].read(cx)
                    .keyboard
                    .as_ref()
                    .unwrap()
                    .trigger
                    .is_focused(w)
            );
            p[0].update(cx, |picker, _| picker.close_on_escape = false);
        });
        key(&mut w, "enter");
        key(&mut w, "escape");
        w.update(|w, cx| {
            assert!(p[0].read(cx).is_open);
            assert!(p[0].read(cx).keyboard.as_ref().unwrap().grid.is_focused(w));
        });
        app.quit();
    }
}
#[test]
fn locale_labels_pending_range_and_cell_metadata_are_stable() {
    for (
        locale,
        date_name,
        month_name,
        date_heading,
        year_heading,
        previous_years,
        next_years,
        pending_end,
    ) in [
        (
            "en-US",
            "Monday, June 15, 2026",
            "June 2026",
            "2026-06",
            "2026",
            "Previous 12 years",
            "Next 12 years",
            "Select end",
        ),
        (
            "zh-CN",
            "2026年六月15日 星期一",
            "六月 2026",
            "2026年 06月",
            "2026年",
            "前12年",
            "后12年",
            "请选择结束",
        ),
    ] {
        let (app, mut w, p, _, _, _, _) = fixture();
        w.update(|window, cx| {
            cx.global_mut::<Config>()
                .set_locales_config(liora_core::LocalesConfig::system().with_locale(locale));
            assert_eq!(month_heading(2026, 6, cx), date_heading);
            assert_eq!(
                tr(cx, locales::calendar::year_heading).replace("{year}", "2026"),
                year_heading
            );
            let theme = cx.global::<Config>().theme.clone();
            for mode in [
                DatePickerType::Date,
                DatePickerType::DateRange,
                DatePickerType::Month,
                DatePickerType::MonthRange,
                DatePickerType::Year,
                DatePickerType::YearRange,
            ] {
                p[0].update(cx, |picker, cx| {
                    picker.picker_type = mode;
                    if mode.is_range() {
                        picker.set_range(Some(date(15)), None, cx);
                    } else {
                        picker.set_value(Some(date(15)), cx);
                    }
                });
                let (name, active) = match mode {
                    DatePickerType::Date | DatePickerType::DateRange => (date_name, date(15)),
                    DatePickerType::Month | DatePickerType::MonthRange => {
                        (month_name, DateValue::new(2026, 6, 1).unwrap())
                    }
                    DatePickerType::Year | DatePickerType::YearRange => {
                        ("2026", DateValue::new(2026, 1, 1).unwrap())
                    }
                };
                assert_eq!(p[0].read(cx).keyboard.as_ref().unwrap().active, active);
                let actual_name = match mode {
                    DatePickerType::Date | DatePickerType::DateRange => date_accessible_name(
                        active,
                        cx,
                        &month_labels(cx),
                        &weekday_full_labels(cx),
                    ),
                    DatePickerType::Month | DatePickerType::MonthRange => {
                        format!("{} {}", month_labels(cx)[5], 2026).into()
                    }
                    DatePickerType::Year | DatePickerType::YearRange => SharedString::from("2026"),
                };
                let cell = selectable_cell(
                    "metadata-cell",
                    "selected",
                    actual_name,
                    true,
                    false,
                    true,
                    true,
                    true,
                    &theme,
                    p[0].clone(),
                    |_, _, _| {},
                )
                .into_element();
                assert_eq!(cell.a11y_role(), Some(gpui::Role::Cell));
                let mut cell_node = gpui::accesskit::Node::new(gpui::Role::Cell);
                cell.write_a11y_info(&mut cell_node);
                assert_eq!(cell_node.label(), Some(name));
                assert_eq!(cell_node.is_selected(), Some(true));
                assert!(cell_node.supports_action(gpui::accesskit::Action::Click));
                if mode.is_range() {
                    p[0].update(cx, |picker, cx| {
                        let trigger = picker.render(window, cx).into_element();
                        assert_eq!(trigger.a11y_role(), Some(gpui::Role::Button));
                        let mut trigger_node = gpui::accesskit::Node::new(gpui::Role::Button);
                        trigger.write_a11y_info(&mut trigger_node);
                        assert!(trigger_node.label().unwrap().contains(pending_end));
                        assert_eq!(trigger_node.is_expanded(), Some(false));
                    });
                }
                if matches!(mode, DatePickerType::Year | DatePickerType::YearRange) {
                    for (icon, expected) in [
                        (IconName::ChevronsLeft, previous_years),
                        (IconName::ChevronsRight, next_years),
                    ] {
                        let header = nav_button(
                            cx,
                            "metadata-header",
                            icon,
                            theme.neutral.icon,
                            theme.neutral.hover,
                            p[0].clone(),
                            |_, _| {},
                        )
                        .into_element();
                        assert_eq!(header.a11y_role(), Some(gpui::Role::Button));
                        let mut header_node = gpui::accesskit::Node::new(gpui::Role::Button);
                        header.write_a11y_info(&mut header_node);
                        assert_eq!(header_node.label(), Some(expected));
                    }
                }
            }
        });
        app.quit();
    }
}

fn click(w: &mut VisualTestContext, position: gpui::Point<Pixels>) {
    w.simulate_click(position, gpui::Modifiers::none());
    draw(w);
}

#[test]
fn all_modes_traverse_visible_headers_and_exit_both_directions() {
    for mode in [
        DatePickerType::Date,
        DatePickerType::DateRange,
        DatePickerType::Month,
        DatePickerType::MonthRange,
        DatePickerType::Year,
        DatePickerType::YearRange,
    ] {
        let (app, mut w, p, _, modified, before, _) = fixture();
        w.update(|_, cx| {
            p[0].update(cx, |p, cx| {
                p.picker_type = mode;
                p.set_value(Some(date(15)), cx);
            })
        });
        key(&mut w, "tab");
        key(&mut w, "enter");
        let headers: &[usize] = if matches!(mode, DatePickerType::Date | DatePickerType::DateRange)
        {
            &[3, 2, 1, 0]
        } else {
            &[3, 0]
        };
        for &index in headers {
            key(&mut w, "shift-tab");
            w.update(|window, cx| {
                assert!(
                    p[0].read(cx).keyboard.as_ref().unwrap().headers[index].is_focused(window),
                    "{mode:?} header {index}"
                )
            });
        }
        key(&mut w, "shift-tab");
        w.update(|window, cx| {
            assert!(before.is_focused(window));
            assert!(!p[0].read(cx).is_open);
        });
        key(&mut w, "tab");
        key(&mut w, "space");
        for _ in headers {
            key(&mut w, "shift-tab");
        }
        for &index in headers.iter().rev().skip(1) {
            key(&mut w, "tab");
            w.update(|window, cx| {
                assert!(p[0].read(cx).keyboard.as_ref().unwrap().headers[index].is_focused(window))
            });
        }
        key(&mut w, "tab");
        w.update(|window, cx| {
            assert!(
                p[0].read(cx)
                    .keyboard
                    .as_ref()
                    .unwrap()
                    .grid
                    .is_focused(window)
            )
        });
        key(&mut w, "ctrl-tab");
        assert_eq!(modified.get(), 1);
        key(&mut w, "tab");
        w.update(|window, cx| {
            assert!(!p[0].read(cx).is_open);
            assert!(
                p[1].read(cx)
                    .keyboard
                    .as_ref()
                    .unwrap()
                    .trigger
                    .is_focused(window)
            );
        });
        app.quit();
    }
}

#[test]
fn all_modes_commit_normalized_values_and_reentrant_callbacks_in_order() {
    for (mode, start, committed) in [
        (DatePickerType::Date, date(15), date(16)),
        (DatePickerType::DateRange, date(15), date(16)),
        (
            DatePickerType::Month,
            DateValue::new(2026, 6, 1).unwrap(),
            DateValue::new(2026, 7, 1).unwrap(),
        ),
        (
            DatePickerType::MonthRange,
            DateValue::new(2026, 6, 1).unwrap(),
            DateValue::new(2026, 7, 1).unwrap(),
        ),
        (
            DatePickerType::Year,
            DateValue::new(2026, 1, 1).unwrap(),
            DateValue::new(2027, 1, 1).unwrap(),
        ),
        (
            DatePickerType::YearRange,
            DateValue::new(2026, 1, 1).unwrap(),
            DateValue::new(2027, 1, 1).unwrap(),
        ),
    ] {
        let (app, mut w, p, _, _, _, _) = fixture();
        let events = Rc::new(RefCell::new(Vec::new()));
        w.update(|_, cx| {
            p[0].update(cx, |picker, cx| {
                picker.picker_type = mode;
                if mode.is_range() {
                    picker.set_range(Some(start), None, cx);
                } else {
                    picker.set_value(Some(start), cx);
                }
                let entity = p[0].downgrade();
                let log = events.clone();
                picker.set_on_change(
                    move |value, _, cx| {
                        log.borrow_mut()
                            .push(("specific", DatePickerSelection::Single(value)));
                        let replacement_log = log.clone();
                        entity
                            .update(cx, |picker, cx| {
                                assert_eq!(picker.value_ref(), value);
                                picker.set_value(Some(DateValue::new(1999, 1, 1).unwrap()), cx);
                                picker.set_on_selection_change(
                                    move |payload, _, _| {
                                        replacement_log.borrow_mut().push(("replacement", payload));
                                    },
                                    cx,
                                );
                            })
                            .unwrap();
                    },
                    cx,
                );
                let entity = p[0].downgrade();
                let log = events.clone();
                picker.set_on_range_change(
                    move |start, end, _, cx| {
                        log.borrow_mut()
                            .push(("specific", DatePickerSelection::Range { start, end }));
                        let replacement_log = log.clone();
                        entity
                            .update(cx, |picker, cx| {
                                assert_eq!(picker.range_ref(), (start, end));
                                picker.set_range(
                                    Some(DateValue::new(1999, 1, 1).unwrap()),
                                    Some(DateValue::new(1999, 1, 2).unwrap()),
                                    cx,
                                );
                                picker.set_on_selection_change(
                                    move |payload, _, _| {
                                        replacement_log.borrow_mut().push(("replacement", payload));
                                    },
                                    cx,
                                );
                            })
                            .unwrap();
                    },
                    cx,
                );
                let log = events.clone();
                picker.set_on_selection_change(
                    move |payload, _, _| {
                        log.borrow_mut().push(("original", payload));
                    },
                    cx,
                );
            });
        });
        assert!(events.borrow().is_empty());
        key(&mut w, "tab");
        key(&mut w, "enter");
        key(&mut w, "right");
        w.update(|_, cx| assert_eq!(p[0].read(cx).keyboard.as_ref().unwrap().active, committed));
        key(&mut w, "space");
        let payload = if mode.is_range() {
            DatePickerSelection::Range {
                start: Some(start),
                end: Some(committed),
            }
        } else {
            DatePickerSelection::Single(Some(committed))
        };
        assert_eq!(
            *events.borrow(),
            [("specific", payload), ("original", payload)],
            "{mode:?}"
        );
        w.update(|window, cx| {
            let picker = p[0].read(cx);
            assert!(!picker.is_open);
            assert!(picker.keyboard.as_ref().unwrap().trigger.is_focused(window));
            if mode.is_range() {
                assert_eq!(
                    picker.range_ref().0,
                    Some(DateValue::new(1999, 1, 1).unwrap())
                );
            } else {
                assert_eq!(
                    picker.value_ref(),
                    Some(DateValue::new(1999, 1, 1).unwrap())
                );
            }
        });
        app.quit();
    }
}
#[test]
fn selection_callback_keeps_original_snapshot_after_mutation_and_replacement() {
    let (app, mut w, p, _, _, _, _) = fixture();
    let old_payloads = Rc::new(RefCell::new(Vec::new()));
    let replacement_payloads = Rc::new(RefCell::new(Vec::new()));
    let order = Rc::new(RefCell::new(Vec::new()));
    w.update(|_, cx| {
        p[0].update(cx, |picker, cx| {
            let entity = p[0].downgrade();
            let replacement_payloads_for_callback = replacement_payloads.clone();
            let order_for_callback = order.clone();
            picker.set_on_change(
                move |value, _, cx| {
                    order_for_callback.borrow_mut().push("on_change");
                    let changed = Some(DateValue::new(1999, 1, 1).unwrap());
                    let replacement_payloads = replacement_payloads_for_callback.clone();
                    entity
                        .update(cx, |picker, cx| {
                            assert_eq!(picker.value_ref(), value);
                            picker.set_value(changed, cx);
                            picker.set_on_selection_change(
                                move |selection, _, _| {
                                    replacement_payloads.borrow_mut().push(selection)
                                },
                                cx,
                            );
                        })
                        .unwrap();
                },
                cx,
            );
            let old_payloads = old_payloads.clone();
            let order_for_selection = order.clone();
            picker.set_on_selection_change(
                move |selection, _, _| {
                    order_for_selection.borrow_mut().push("old_selection");
                    old_payloads.borrow_mut().push(selection);
                },
                cx,
            );
        })
    });
    key(&mut w, "tab");
    key(&mut w, "enter");
    key(&mut w, "right");
    key(&mut w, "enter");
    let selected = DateValue::new(2026, 6, 16).unwrap();
    assert_eq!(
        *old_payloads.borrow(),
        [DatePickerSelection::Single(Some(selected))]
    );
    assert!(replacement_payloads.borrow().is_empty());
    assert_eq!(*order.borrow(), ["on_change", "old_selection"]);
    w.update(|_, cx| {
        assert_eq!(
            p[0].read(cx).value_ref(),
            Some(DateValue::new(1999, 1, 1).unwrap())
        );
    });
    app.quit();
}

#[test]
fn signed_year_navigation_and_controlled_updates_remain_non_notifying() {
    for (from, to) in [
        ((-1, 12, 31), (0, 1, 1)),
        ((0, 2, 28), (0, 2, 29)),
        ((-400, 2, 28), (-400, 2, 29)),
    ] {
        let (app, mut w, p, calls, _, _, _) = fixture();
        let from = DateValue::new(from.0, from.1, from.2).unwrap();
        let to = DateValue::new(to.0, to.1, to.2).unwrap();
        w.update(|_, cx| p[0].update(cx, |p, cx| p.set_value(Some(from), cx)));
        key(&mut w, "tab");
        key(&mut w, "enter");
        key(&mut w, "right");
        assert!(calls.borrow().is_empty());
        w.update(|_, cx| assert_eq!(p[0].read(cx).keyboard.as_ref().unwrap().active, to));
        key(&mut w, "enter");
        assert_eq!(*calls.borrow(), [to]);
        assert_eq!(shift_date(to, -1), Some(from));
        app.quit();
    }
    assert_eq!(
        shift_date(DateValue::new(i32::MAX, 12, 31).unwrap(), 1),
        None
    );
    assert_eq!(
        shift_date(DateValue::new(i32::MIN, 1, 1).unwrap(), -1),
        None
    );
}
#[test]
fn range_active_endpoint_uses_visible_start_across_all_range_modes() {
    for (mode, view, visible, outside, first) in [
        (
            DatePickerType::DateRange,
            (2026, 6),
            date(15),
            DateValue::new(2026, 7, 10).unwrap(),
            date(1),
        ),
        (
            DatePickerType::MonthRange,
            (2026, 6),
            DateValue::new(2026, 6, 1).unwrap(),
            DateValue::new(2027, 1, 1).unwrap(),
            DateValue::new(2026, 1, 1).unwrap(),
        ),
        (
            DatePickerType::YearRange,
            (2020, 1),
            DateValue::new(2020, 1, 1).unwrap(),
            DateValue::new(2030, 1, 1).unwrap(),
            DateValue::new(2016, 1, 1).unwrap(),
        ),
    ] {
        let (app, mut w, p, _, _, _, _) = fixture();
        for (start, end, expected) in [
            (Some(visible), Some(outside), visible),
            (Some(outside), Some(visible), visible),
            (Some(outside), Some(outside), first),
            (None, None, first),
        ] {
            w.update(|_, cx| {
                p[0].update(cx, |picker, cx| {
                    picker.picker_type = mode;
                    picker.range_start = start;
                    picker.range_end = end;
                    picker.view_year = view.0;
                    picker.view_month = view.1;
                    picker.anchor_active();
                    assert_eq!(
                        picker.keyboard.as_ref().unwrap().active,
                        expected,
                        "{mode:?}"
                    );
                    cx.notify();
                });
            });
        }
        app.quit();
    }
}

#[test]
fn mixed_activation_release_does_not_commit_and_disabling_retires_focus() {
    let (app, mut w, p, calls, _, _, _) = fixture();
    key(&mut w, "tab");
    key(&mut w, "enter");
    w.update(|window, cx| {
        let space = gpui::Keystroke::parse_with_os("space", cx.platform_info().os).unwrap();
        let enter = gpui::Keystroke::parse_with_os("enter", cx.platform_info().os).unwrap();
        window.dispatch_event(
            gpui::PlatformInput::KeyDown(gpui::KeyDownEvent {
                keystroke: space,
                is_held: false,
                prefer_character_input: false,
            }),
            cx,
        );
        window.dispatch_event(
            gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke: enter }),
            cx,
        );
    });
    assert!(calls.borrow().is_empty());
    w.update(|window, cx| p[0].update(cx, |p, cx| p.set_disabled(true, window, cx)));
    draw(&mut w);
    w.update(|window, cx| {
        assert!(!p[0].read(cx).is_open);
        assert!(
            !p[0]
                .read(cx)
                .keyboard
                .as_ref()
                .unwrap()
                .grid
                .is_focused(window)
        );
    });
    app.quit();
}

#[test]
fn moved_open_trigger_demands_one_followup_frame_then_settles() {
    let (app, mut w, p, _, _, _, _) = fixture();
    w.update(|_, cx| cx.set_reduce_motion(true));
    key(&mut w, "tab");
    key(&mut w, "enter");
    w.update(|window, cx| {
        window.run_next_frame_callbacks(cx);
    });
    draw(&mut w);
    let original = w.update(|_, cx| p[0].read(cx).last_bounds.unwrap());
    w.update(|window, cx| {
        p[0].update(cx, |p, cx| {
            p.width = Some(px(270.0));
            cx.notify();
        });
        window.draw(cx);
        assert_ne!(p[0].read(cx).last_bounds.unwrap(), original);
        assert_eq!(window.run_next_frame_callbacks(cx), 1);
        window.draw(cx);
        assert_eq!(window.run_next_frame_callbacks(cx), 0);
    });
    app.quit();
}

#[test]
fn signed_gregorian_grids_match_independent_chrono_dates() {
    for year in [-400, -100, -1, 0, 1, 1900, 2000] {
        for month in [1, 2, 3, 12] {
            let cells = calendar_cells(year, month);
            let values: Vec<_> = cells.into_iter().flatten().collect();
            let mut seen = std::collections::BTreeSet::new();
            let mut previous: Option<chrono::NaiveDate> = None;
            for (index, value) in cells.into_iter().enumerate() {
                let value = value.expect("representable signed date must not create padding");
                assert!(seen.insert((value.year, value.month, value.day)));
                let expected =
                    chrono::NaiveDate::from_ymd_opt(value.year, value.month, value.day).unwrap();
                assert_eq!(
                    index % 7,
                    expected.weekday().num_days_from_monday() as usize
                );
                if let Some(previous) = previous {
                    assert_eq!(expected, previous.succ_opt().unwrap());
                }
                previous = Some(expected);
            }
            let present: Vec<_> = values
                .into_iter()
                .filter(|value| value.year == year && value.month == month)
                .map(|value| value.day)
                .collect();
            assert_eq!(
                present,
                (1..=31)
                    .filter(|day| chrono::NaiveDate::from_ymd_opt(year, month, *day).is_some())
                    .collect::<Vec<_>>()
            );
        }
    }
    for year in [i32::MIN, i32::MAX] {
        let month = if year == i32::MIN { 1 } else { 12 };
        let cells = calendar_cells(year, month);
        let values: Vec<_> = cells.into_iter().flatten().collect();
        let offset = chrono::NaiveDate::from_ymd_opt(year.rem_euclid(400), month, 1)
            .unwrap()
            .weekday()
            .num_days_from_monday() as usize;
        for day in 1..=31 {
            assert_eq!(
                cells[offset + day - 1],
                Some(DateValue::new(year, month, day as u32).unwrap())
            );
        }
        if year == i32::MIN {
            assert!(cells[..offset].iter().all(Option::is_none));
        } else {
            assert!(cells[offset + 31..].iter().all(Option::is_none));
        }
        assert!(values.windows(2).all(|pair| pair[0] < pair[1]));
        let mut seen = std::collections::BTreeSet::new();
        let mut present = Vec::new();
        for value in values {
            assert!(DateValue::new(value.year, value.month, value.day).is_some());
            assert!(seen.insert((value.year, value.month, value.day)));
            if value.year == year && value.month == month {
                present.push(value.day);
            }
        }
        assert_eq!(present, (1..=31).collect::<Vec<_>>());
    }
}

#[test]
fn popup_reanchors_and_stays_inside_resized_viewport() {
    let (app, mut w, p, _, _, _, _) = fixture();
    w.simulate_resize(gpui::size(px(900.0), px(760.0)));
    w.update(|window, cx| {
        cx.set_reduce_motion(true);
        window
            .root::<Page>()
            .flatten()
            .unwrap()
            .update(cx, |page, cx| {
                page.custom_frame = true;
                page.anchor = gpui::point(px(675.0), px(620.0));
                cx.notify();
            });
    });
    draw(&mut w);
    key(&mut w, "tab");
    key(&mut w, "enter");
    let original_trigger = w.debug_bounds("picker-0-trigger").unwrap();
    let original_popup = w.debug_bounds("picker-0-popup").unwrap();
    assert!(original_trigger.origin.x > px(670.0));
    assert!(original_trigger.origin.y > px(620.0));
    assert!(original_popup.origin.x >= px(0.0));
    assert!(original_popup.origin.x + original_popup.size.width <= px(900.0));
    assert!(original_popup.origin.y >= px(0.0));
    assert!(original_popup.origin.y + original_popup.size.height <= px(760.0));
    w.update(|window, cx| {
        window
            .root::<Page>()
            .flatten()
            .unwrap()
            .update(cx, |page, cx| {
                page.anchor = gpui::point(px(180.0), px(120.0));
                cx.notify();
            });
    });
    draw(&mut w);
    w.update(|window, cx| {
        window.run_next_frame_callbacks(cx);
    });
    draw(&mut w);
    let moved_trigger = w.debug_bounds("picker-0-trigger").unwrap();
    let moved_popup = w.debug_bounds("picker-0-popup").unwrap();
    assert_ne!(moved_trigger.origin, original_trigger.origin);
    assert_ne!(moved_popup.origin, original_popup.origin);
    assert!(moved_popup.origin.x >= px(0.0));
    assert!(moved_popup.origin.x + moved_popup.size.width <= px(900.0));
    assert!(moved_popup.origin.y >= px(0.0));
    assert!(moved_popup.origin.y + moved_popup.size.height <= px(760.0));
    w.update(|window, cx| {
        window
            .root::<Page>()
            .flatten()
            .unwrap()
            .update(cx, |page, cx| {
                page.anchor = gpui::point(px(0.0), px(180.0));
                cx.notify();
            });
    });
    w.simulate_resize(gpui::size(px(280.0), px(600.0)));
    draw(&mut w);
    w.update(|window, cx| {
        window.run_next_frame_callbacks(cx);
    });
    draw(&mut w);
    let popup = w.debug_bounds("picker-0-popup").unwrap();
    let trigger = w.debug_bounds("picker-0-trigger").unwrap();
    assert!(trigger.origin.y > px(180.0));
    assert!(trigger.origin.x >= px(0.0));
    assert!(trigger.origin.x + trigger.size.width <= px(280.0));
    assert!(popup.origin.x >= px(0.0));
    assert!(popup.origin.x + popup.size.width <= px(280.0));
    assert!(popup.origin.y >= px(0.0));
    assert!(popup.origin.y + popup.size.height <= px(600.0));
    w.update(|_, cx| assert!(p[0].read(cx).is_open));
    key(&mut w, "right");
    key(&mut w, "enter");
    app.quit();
}

#[test]
fn controlled_open_reanchors_do_not_emit_and_pointer_commits_all_modes() {
    for mode in [
        DatePickerType::Date,
        DatePickerType::DateRange,
        DatePickerType::Month,
        DatePickerType::MonthRange,
        DatePickerType::Year,
        DatePickerType::YearRange,
    ] {
        let (app, mut w, p, calls, _, _, _) = fixture();
        let selections = Rc::new(RefCell::new(Vec::new()));
        w.update(|_, cx| {
            p[0].update(cx, |p, cx| {
                p.picker_type = mode;
                p.set_value(Some(date(15)), cx);
                let selections = selections.clone();
                p.set_on_selection_change(move |v, _, _| selections.borrow_mut().push(v), cx);
            })
        });
        key(&mut w, "tab");
        key(&mut w, "enter");
        raw_key_down(&mut w, "space", false);
        let target = DateValue::new(2040, 2, 29).unwrap();
        w.update(|_, cx| {
            p[0].update(cx, |p, cx| {
                if mode.is_range() {
                    p.set_range(Some(target), None, cx);
                } else {
                    p.set_value(Some(target), cx);
                }
            })
        });
        draw(&mut w);
        raw_key_up(&mut w, "space");
        w.update(|window, cx| {
            let p = p[0].read(cx);
            assert!(p.is_open);
            assert_eq!(
                p.keyboard.as_ref().unwrap().active,
                match mode {
                    DatePickerType::Date | DatePickerType::DateRange => target,
                    DatePickerType::Month | DatePickerType::MonthRange =>
                        DateValue::new(2040, 2, 1).unwrap(),
                    DatePickerType::Year | DatePickerType::YearRange =>
                        DateValue::new(2040, 1, 1).unwrap(),
                }
            );
            assert!(p.keyboard.as_ref().unwrap().grid.is_focused(window));
        });
        assert!(calls.borrow().is_empty());
        assert!(selections.borrow().is_empty());
        let selector = match mode {
            DatePickerType::Date | DatePickerType::DateRange => "picker-0-day-2040-02-28",
            DatePickerType::Month | DatePickerType::MonthRange => "picker-0-month-2040-3",
            DatePickerType::Year | DatePickerType::YearRange => "picker-0-year-2041",
        };
        let point = w.debug_bounds(selector).unwrap().center();
        click(&mut w, point);
        let expected = match mode {
            DatePickerType::Date | DatePickerType::DateRange => {
                DateValue::new(2040, 2, 28).unwrap()
            }
            DatePickerType::Month | DatePickerType::MonthRange => {
                DateValue::new(2040, 3, 1).unwrap()
            }
            DatePickerType::Year | DatePickerType::YearRange => DateValue::new(2041, 1, 1).unwrap(),
        };
        let expected = if mode.is_range() {
            let anchor = match mode {
                DatePickerType::DateRange => target,
                DatePickerType::MonthRange => DateValue::new(2040, 2, 1).unwrap(),
                DatePickerType::YearRange => DateValue::new(2040, 1, 1).unwrap(),
                _ => unreachable!(),
            };
            let start = std::cmp::min(anchor, expected);
            let end = std::cmp::max(anchor, expected);
            DatePickerSelection::Range {
                start: Some(start),
                end: Some(end),
            }
        } else {
            DatePickerSelection::Single(Some(expected))
        };
        assert_eq!(*selections.borrow(), [expected]);
        w.update(|_, cx| assert!(!p[0].read(cx).is_open));
        app.quit();
    }
}

#[test]
fn header_pointer_first_range_endpoint_returns_to_grid_for_keyboard_end() {
    for (mode, selector, first, second) in [
        (
            DatePickerType::DateRange,
            "picker-0-day-2026-06-16",
            date(16),
            date(17),
        ),
        (
            DatePickerType::MonthRange,
            "picker-0-month-2026-7",
            DateValue::new(2026, 7, 1).unwrap(),
            DateValue::new(2026, 8, 1).unwrap(),
        ),
        (
            DatePickerType::YearRange,
            "picker-0-year-2026",
            DateValue::new(2026, 1, 1).unwrap(),
            DateValue::new(2027, 1, 1).unwrap(),
        ),
    ] {
        let (app, mut w, p, _, _, _, _) = fixture();
        let events = Rc::new(RefCell::new(Vec::new()));
        w.update(|_, cx| {
            p[0].update(cx, |picker, cx| {
                picker.picker_type = mode;
                picker.set_range(None, None, cx);
                let events = events.clone();
                picker.set_on_selection_change(
                    move |selection, _, _| events.borrow_mut().push(selection),
                    cx,
                );
            })
        });
        key(&mut w, "tab");
        key(&mut w, "enter");
        key(&mut w, "shift-tab");
        w.update(|window, cx| {
            assert!(p[0].read(cx).keyboard.as_ref().unwrap().headers[3].is_focused(window))
        });
        let point = w.debug_bounds(selector).unwrap().center();
        click(&mut w, point);
        w.update(|window, cx| {
            let picker = p[0].read(cx);
            assert_eq!(picker.range_ref(), (Some(first), None));
            assert!(picker.is_open);
            assert!(picker.keyboard.as_ref().unwrap().grid.is_focused(window));
        });
        key(&mut w, "right");
        key(&mut w, "enter");
        assert_eq!(
            *events.borrow(),
            [
                DatePickerSelection::Range {
                    start: Some(first),
                    end: None
                },
                DatePickerSelection::Range {
                    start: Some(first),
                    end: Some(second)
                }
            ]
        );
        w.update(|window, cx| {
            assert!(
                p[0].read(cx)
                    .keyboard
                    .as_ref()
                    .unwrap()
                    .trigger
                    .is_focused(window)
            )
        });
        app.quit();
    }
}

#[test]
fn grid_and_header_held_activation_preserve_native_focus_generation() {
    for header in [false, true] {
        for aba in [false, true] {
            let (app, mut w, p, calls, _, before, _) = fixture();
            key(&mut w, "tab");
            key(&mut w, "enter");
            if header {
                key(&mut w, "shift-tab");
            }
            let focus = w.update(|_, cx| {
                let keyboard = p[0].read(cx).keyboard.as_ref().unwrap();
                if header {
                    keyboard.headers[3].clone()
                } else {
                    keyboard.grid.clone()
                }
            });
            raw_key_down(&mut w, "enter", false);
            w.update(|window, cx| {
                if aba {
                    before.focus(window, cx);
                    focus.focus(window, cx);
                }
                let keystroke =
                    gpui::Keystroke::parse_with_os("enter", cx.platform_info().os).unwrap();
                window.dispatch_event(
                    gpui::PlatformInput::KeyDown(gpui::KeyDownEvent {
                        keystroke: keystroke.clone(),
                        is_held: true,
                        prefer_character_input: false,
                    }),
                    cx,
                );
                window.dispatch_event(
                    gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                    cx,
                );
            });
            draw(&mut w);
            if aba {
                assert!(calls.borrow().is_empty());
                w.update(|_, cx| {
                    assert!(p[0].read(cx).is_open);
                    assert_eq!(p[0].read(cx).view_year, 2026);
                });
                key(&mut w, "space");
            }
            if header {
                w.update(|_, cx| assert_eq!(p[0].read(cx).view_year, 2027));
                assert!(calls.borrow().is_empty());
            } else {
                assert_eq!(*calls.borrow(), [date(15)]);
                w.update(|_, cx| assert!(!p[0].read(cx).is_open));
            }
            app.quit();
        }
    }
}

#[test]
fn controlled_setters_cancel_pointer_press_without_callbacks() {
    for range in [false, true] {
        let (app, mut w, p, calls, _, _, _) = fixture();
        w.update(|_, cx| {
            p[0].update(cx, |picker, cx| {
                if range {
                    picker.picker_type = DatePickerType::DateRange;
                    picker.set_range(Some(date(15)), None, cx);
                }
            })
        });
        key(&mut w, "tab");
        key(&mut w, "enter");
        let point = w.debug_bounds("picker-0-day-2026-06-16").unwrap().center();
        mouse_down(&mut w, point);
        w.update(|_, cx| {
            p[0].update(cx, |picker, cx| {
                if range {
                    picker.set_range(Some(date(20)), None, cx);
                } else {
                    picker.set_value(Some(date(20)), cx);
                }
            })
        });
        w.simulate_mouse_up(point, MouseButton::Left, gpui::Modifiers::none());
        draw(&mut w);
        assert!(calls.borrow().is_empty());
        w.update(|_, cx| {
            let picker = p[0].read(cx);
            assert!(picker.is_open);
            assert_eq!(picker.keyboard.as_ref().unwrap().active, date(20));
            if range {
                assert_eq!(picker.range_ref(), (Some(date(20)), None));
            } else {
                assert_eq!(picker.value_ref(), Some(date(20)));
            }
        });
        app.quit();
    }
}

#[test]
fn cell_drag_out_and_disable_reenable_retire_pointer_press() {
    let (app, mut w, p, calls, _, _, _) = fixture();
    key(&mut w, "tab");
    key(&mut w, "enter");
    let point = w.debug_bounds("picker-0-day-2026-06-16").unwrap().center();
    let outside = w.debug_bounds("after").unwrap().center();
    mouse_down(&mut w, point);
    w.simulate_mouse_up(outside, MouseButton::Left, gpui::Modifiers::none());
    draw(&mut w);
    assert!(calls.borrow().is_empty());
    w.update(|_, cx| assert!(p[0].read(cx).is_open));
    mouse_down(&mut w, point);
    w.update(|window, cx| p[0].update(cx, |picker, cx| picker.set_disabled(true, window, cx)));
    w.update(|window, cx| p[0].update(cx, |picker, cx| picker.set_disabled(false, window, cx)));
    w.simulate_mouse_up(point, MouseButton::Left, gpui::Modifiers::none());
    draw(&mut w);
    assert!(calls.borrow().is_empty());
    w.update(|_, cx| {
        assert!(!p[0].read(cx).is_open);
        assert_eq!(p[0].read(cx).value_ref(), Some(date(15)));
    });
    app.quit();
}

#[test]
fn all_modes_mixed_trigger_releases_do_not_open_and_disabled_trigger_is_skipped() {
    for mode in [
        DatePickerType::Date,
        DatePickerType::DateRange,
        DatePickerType::Month,
        DatePickerType::MonthRange,
        DatePickerType::Year,
        DatePickerType::YearRange,
    ] {
        let (app, mut w, p, calls, _, before, _) = fixture();
        w.update(|_, cx| p[0].update(cx, |picker, _| picker.picker_type = mode));
        key(&mut w, "tab");
        for (down, up) in [("space", "enter"), ("enter", "space")] {
            raw_key_down(&mut w, down, false);
            raw_key_up(&mut w, up);
            w.update(|_, cx| assert!(!p[0].read(cx).is_open, "{mode:?} {down}/{up}"));
        }
        key(&mut w, "space");
        w.update(|_, cx| assert!(p[0].read(cx).is_open));
        key(&mut w, "escape");
        w.update(|window, cx| {
            p[0].update(cx, |picker, cx| picker.set_disabled(true, window, cx));
            before.focus(window, cx);
        });
        key(&mut w, "tab");
        w.update(|window, cx| {
            assert!(
                p[1].read(cx)
                    .keyboard
                    .as_ref()
                    .unwrap()
                    .trigger
                    .is_focused(window)
            );
            assert!(
                !p[0]
                    .read(cx)
                    .keyboard
                    .as_ref()
                    .unwrap()
                    .trigger
                    .is_focused(window)
            );
        });
        assert!(calls.borrow().is_empty());
        app.quit();
    }
}

#[test]
fn date_grid_pages_clamp_to_leap_day_and_escape_keeps_the_value() {
    let (app, mut w, p, calls, _, _, _) = fixture();
    let original = DateValue::new(2024, 1, 31).unwrap();
    // A shorter destination month clamps the active date while leaving the saved value untouched.
    w.update(|_, cx| p[0].update(cx, |picker, cx| picker.set_value(Some(original), cx)));
    for key_name in ["tab", "enter", "pagedown"] {
        key(&mut w, key_name);
    }
    w.update(|_, cx| {
        let picker = p[0].read(cx);
        assert_eq!(
            picker.keyboard.as_ref().unwrap().active,
            DateValue::new(2024, 2, 29).unwrap()
        );
        assert_eq!((picker.view_year, picker.view_month), (2024, 2));
    });
    key(&mut w, "pageup");
    w.update(|_, cx| {
        assert_eq!(
            p[0].read(cx).keyboard.as_ref().unwrap().active,
            DateValue::new(2024, 1, 29).unwrap()
        )
    });
    key(&mut w, "escape");
    w.update(|window, cx| {
        let picker = p[0].read(cx);
        assert!(!picker.is_open);
        assert!(picker.keyboard.as_ref().unwrap().trigger.is_focused(window));
        assert_eq!(picker.value_ref(), Some(original));
    });
    assert!(calls.borrow().is_empty());
    app.quit();
}

#[test]
fn cross_year_range_emits_one_pending_start_and_one_complete_pair() {
    let (app, mut w, p, _, _, _, _) = fixture();
    let december = DateValue::new(2026, 12, 31).unwrap();
    let january = DateValue::new(2027, 1, 1).unwrap();
    let changes = Rc::new(RefCell::new(Vec::new()));
    w.update(|_, cx| {
        let changes = changes.clone();
        p[0].update(cx, |picker, cx| {
            picker.picker_type = DatePickerType::DateRange;
            picker.set_range(Some(december), Some(january), cx);
            picker.set_on_range_change(
                move |start, end, _, _| changes.borrow_mut().push((start, end)),
                cx,
            );
        });
    });
    // Select backwards across the year boundary to check both ordering and notification count.
    for key_name in ["tab", "enter", "right", "space", "left"] {
        key(&mut w, key_name);
    }
    assert_eq!(*changes.borrow(), [(Some(january), None)]);
    key(&mut w, "enter");
    assert_eq!(
        *changes.borrow(),
        [(Some(january), None), (Some(december), Some(january))]
    );
    w.update(|window, cx| {
        let picker = p[0].read(cx);
        assert_eq!(picker.range_ref(), (Some(december), Some(january)));
        assert!(!picker.is_open);
        assert!(picker.keyboard.as_ref().unwrap().trigger.is_focused(window));
    });
    app.quit();
}
