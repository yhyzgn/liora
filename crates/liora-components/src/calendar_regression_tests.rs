use super::*;
use gpui::{Element, Render, VisualTestContext};
use std::{cell::RefCell, rc::Rc};

struct CalendarUpdates {
    date: CalendarDate,
    disabled: bool,
    events: Vec<CalendarEvent>,
    selections: Rc<RefCell<Vec<CalendarDate>>>,
}

impl Render for CalendarUpdates {
    fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        let selections = self.selections.clone();
        div().id("calendar-host").w(px(800.0)).child(
            Calendar::new(2026, 6)
                .id("calendar-updates")
                .selected(self.date)
                .disabled_dates(self.disabled.then_some(self.date))
                .events(self.events.clone())
                .on_select(move |date, _, _| selections.borrow_mut().push(date)),
        )
    }
}

fn pointer(window: &mut VisualTestContext, position: gpui::Point<gpui::Pixels>, down: bool) {
    if down {
        window.simulate_mouse_down(position, gpui::MouseButton::Left, gpui::Modifiers::none());
    } else {
        window.simulate_mouse_up(position, gpui::MouseButton::Left, gpui::Modifiers::none());
    }
    window.update(|window, cx| window.draw(cx).clear(cx));
}

#[test]
fn disabling_cancels_native_pointer_press_without_replacing_calendar_focus() {
    for (day, selector) in [
        (1, "calendar-cell-2026-06-01"),
        (18, "calendar-cell-2026-06-18"),
    ] {
        for release_while_disabled in [false, true] {
            let date = CalendarDate::new(2026, 6, day).unwrap();
            let mut app = gpui::TestAppContext::single();
            app.update(crate::init_liora);
            let selections = Rc::new(RefCell::new(Vec::new()));
            let handle = app.add_window({
                let selections = selections.clone();
                move |_, _| CalendarUpdates {
                    date,
                    disabled: false,
                    events: Vec::new(),
                    selections,
                }
            });
            let mut window = VisualTestContext::from_window(handle.into(), &app);
            window.update(|window, cx| window.draw(cx).clear(cx));
            let position = window
                .debug_bounds(selector)
                .expect("enabled date cell")
                .center();
            pointer(&mut window, position, true);
            let focus = window
                .update(|window, cx| window.focused(cx))
                .expect("pointer focuses composite Calendar");
            handle
                .update(&mut app, |surface, _, cx| {
                    surface.disabled = true;
                    cx.notify();
                })
                .unwrap();
            window.update(|window, cx| window.draw(cx).clear(cx));
            window.simulate_keystrokes("right left enter");
            window.update(|window, cx| window.draw(cx).clear(cx));
            assert!(selections.borrow().is_empty(), "disabled activation");
            if release_while_disabled {
                pointer(&mut window, position, false);
            }
            handle
                .update(&mut app, |surface, _, cx| {
                    surface.disabled = false;
                    cx.notify();
                })
                .unwrap();
            window.update(|window, cx| window.draw(cx).clear(cx));
            if release_while_disabled {
                let other = window
                    .debug_bounds("calendar-cell-2026-06-02")
                    .expect("another enabled date")
                    .center();
                pointer(&mut window, other, true);
            }
            pointer(&mut window, position, false);
            assert!(
                selections.borrow().is_empty(),
                "disabled interval must cancel the old press, day={day}, released={release_while_disabled}"
            );
            window.update(|window, _| assert!(focus.is_focused(window)));
            pointer(&mut window, position, true);
            pointer(&mut window, position, false);
            assert_eq!(*selections.borrow(), [date], "fresh click activates once");
            window.simulate_keystrokes("enter");
            assert_eq!(
                *selections.borrow(),
                [date, date],
                "retained active date remains keyboard-activatable after re-enabling"
            );
            app.quit();
        }
    }
}

#[test]
fn every_event_has_layout_after_redraw_and_disabled_updates() {
    let date = CalendarDate::new(2026, 6, 18).unwrap();
    let mut app = gpui::TestAppContext::single();
    app.update(crate::init_liora);
    let handle = app.add_window(move |_, _| CalendarUpdates {
        date,
        disabled: false,
        events: ["Design review", "Team sync", "发布说明", "Fourth event"]
            .map(|label| CalendarEvent::new(date, label))
            .to_vec(),
        selections: Rc::new(RefCell::new(Vec::new())),
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    for disabled in [false, true, false] {
        handle
            .update(&mut app, |surface, _, cx| {
                surface.disabled = disabled;
                cx.notify();
            })
            .unwrap();
        window.update(|window, cx| window.draw(cx).clear(cx));
        let cell = window
            .debug_bounds("calendar-cell-2026-06-18")
            .expect("event date cell");
        let mut bottom = cell.origin.y;
        for selector in [
            "calendar-event-2026-06-18-0",
            "calendar-event-2026-06-18-1",
            "calendar-event-2026-06-18-2",
            "calendar-event-2026-06-18-3",
        ] {
            let event = window
                .debug_bounds(selector)
                .expect("every supplied event must be laid out, including third and fourth");
            assert!(event.size.height > px(0.0));
            assert!(event.origin.y >= bottom, "event rows must not overlap");
            bottom = event.bottom();
            assert!(bottom <= cell.bottom(), "cell must grow to contain events");
        }
    }
    handle
        .update(&mut app, |surface, _, cx| {
            surface.events.clear();
            cx.notify();
        })
        .unwrap();
    window.update(|window, cx| window.draw(cx).clear(cx));
    assert!(window.debug_bounds("calendar-event-2026-06-18-0").is_none());
    app.quit();
}

#[test]
fn date_cell_native_metadata_keeps_localized_name_selection_and_all_event_labels() {
    let date = CalendarDate::new(2026, 6, 15).unwrap();
    let events = ["Design review", "Team sync", "发布说明", "Fourth event"]
        .map(|label| CalendarEvent::new(date, label));
    let mut identity = None;
    for (locale, name) in [
        ("en-US", "Monday, June 15, 2026"),
        ("zh-CN", "2026年六月15日 星期一"),
    ] {
        let cx = liora_core::LocalesConfig::system().with_locale(locale);
        for selected in [false, true] {
            for supplied in [&events[..], &events[..1], &events[..0]] {
                let cell = date_cell(date, selected, supplied, &cx);
                let id = Element::id(&cell).expect("date cell identity");
                assert_eq!(identity.get_or_insert(id.clone()), &id);
                // Exercise the production Element hook, not a fabricated a11y tree.
                let mut node = gpui::accesskit::Node::new(cell.a11y_role().unwrap());
                cell.write_a11y_info(&mut node);
                assert_eq!(node.role(), gpui::Role::Cell);
                assert_eq!(node.label(), Some(name));
                assert_eq!(node.is_selected(), Some(selected));
                assert_eq!(
                    node.description(),
                    match supplied.len() {
                        4 => Some("Design review\nTeam sync\n发布说明\nFourth event"),
                        1 => Some("Design review"),
                        0 => None,
                        _ => unreachable!(),
                    }
                );
            }
        }
    }
}
