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
                // Fix the clock to exercise a selected, disabled today during redraws.
                .today(self.date)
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
    window.update(|window, cx| window.draw(cx));
}

#[test]
fn disabling_cancels_native_pointer_press_without_replacing_calendar_focus() -> Result<(), String> {
    for (day, selector) in [
        (1, "calendar-cell-2026-06-01"),
        (18, "calendar-cell-2026-06-18"),
    ] {
        for release_while_disabled in [false, true] {
            let date = CalendarDate::new(2026, 6, day)
                .ok_or_else(|| format!("invalid test date: June {day}"))?;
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
            window.update(|window, cx| window.draw(cx));
            let position = window
                .debug_bounds(selector)
                .ok_or_else(|| format!("missing enabled date cell for June {day}"))?
                .center();
            pointer(&mut window, position, true);
            let focus = window
                .update(|window, cx| window.focused(cx))
                .ok_or_else(|| "pointer did not focus composite Calendar".to_string())?;
            // Clicking retains the selected date's thin border. Navigation adds a thicker cue.
            let has_outline = |window: &mut VisualTestContext, opacity| {
                window.update(|window, cx| {
                    window.painted_quads().iter().any(|quad| {
                        quad.border_widths.top.0 == 2. * window.scale_factor()
                            && quad.border_color
                                == cx.global::<Config>().theme.primary.base.opacity(opacity)
                    })
                })
            };
            assert!(!has_outline(&mut window, 1.));
            handle
                .update(&mut app, |surface, _, cx| {
                    surface.disabled = true;
                    cx.notify();
                })
                .map_err(|_| "failed to disable Calendar date".to_string())?;
            window.update(|window, cx| window.draw(cx));
            window.simulate_keystrokes("right left enter");
            window.update(|window, cx| window.draw(cx));
            // The disabled cell attenuates the entire subtree, including its outline.
            assert!(has_outline(&mut window, 0.55));
            assert!(selections.borrow().is_empty(), "disabled activation");
            if release_while_disabled {
                pointer(&mut window, position, false);
            }
            handle
                .update(&mut app, |surface, _, cx| {
                    surface.disabled = false;
                    cx.notify();
                })
                .map_err(|_| "failed to re-enable Calendar date".to_string())?;
            window.update(|window, cx| window.draw(cx));
            if release_while_disabled {
                let other = window
                    .debug_bounds("calendar-cell-2026-06-02")
                    .ok_or_else(|| "missing another enabled date".to_string())?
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
    Ok(())
}

#[test]
fn initially_disabled_date_pointer_activation_is_ignored() -> Result<(), String> {
    let disabled_date = CalendarDate::new(2026, 6, 18)
        .ok_or_else(|| "invalid disabled-date test fixture".to_string())?;
    let enabled_date = CalendarDate::new(2026, 6, 15)
        .ok_or_else(|| "invalid enabled-date test fixture".to_string())?;
    let mut app = gpui::TestAppContext::single();
    app.update(crate::init_liora);
    let selections = Rc::new(RefCell::new(Vec::new()));
    let handle = app.add_window({
        let selections = selections.clone();
        move |_, _| CalendarUpdates {
            date: disabled_date,
            disabled: true,
            events: Vec::new(),
            selections,
        }
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, cx| window.draw(cx));
    let disabled_position = window
        .debug_bounds("calendar-cell-2026-06-18")
        .ok_or_else(|| "missing initially disabled date cell".to_string())?
        .center();
    pointer(&mut window, disabled_position, true);
    pointer(&mut window, disabled_position, false);
    assert!(
        selections.borrow().is_empty(),
        "an initially disabled date must not invoke the selection callback"
    );
    handle
        .update(&mut app, |surface, _, cx| {
            surface.date = enabled_date;
            surface.disabled = false;
            cx.notify();
        })
        .map_err(|_| "failed to enable Calendar control date".to_string())?;
    window.update(|window, cx| window.draw(cx));
    let enabled_position = window
        .debug_bounds("calendar-cell-2026-06-15")
        .ok_or_else(|| "missing enabled date cell".to_string())?
        .center();
    pointer(&mut window, enabled_position, true);
    pointer(&mut window, enabled_position, false);
    assert_eq!(
        *selections.borrow(),
        [enabled_date],
        "fresh enabled click invokes the callback with the clicked date"
    );
    app.quit();
    Ok(())
}

#[test]
fn every_event_has_layout_after_redraw_and_disabled_updates() -> Result<(), String> {
    let date = CalendarDate::new(2026, 6, 18)
        .ok_or_else(|| "invalid event-date test fixture".to_string())?;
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
    window.simulate_accessibility_activation();
    for disabled in [false, true, false] {
        handle
            .update(&mut app, |surface, _, cx| {
                surface.disabled = disabled;
                cx.notify();
            })
            .map_err(|_| "failed to update Calendar disabled state".to_string())?;
        window.update(|window, cx| window.draw(cx));
        // Query the published tree so the synthetic properties are included.
        window.update(|window, cx| {
            let localized = date_name(date, cx);
            let tree = window.last_a11y_tree_update().expect("Calendar a11y tree");
            let (_, node) = tree
                .nodes
                .iter()
                .find(|(_, node)| {
                    node.role() == gpui::Role::Cell && node.label() == Some(localized.as_ref())
                })
                .expect("augmented Calendar date node");
            assert_eq!(
                node.aria_current(),
                Some(gpui::accesskit::AriaCurrent::Date)
            );
            assert_eq!(node.is_selected(), Some(true));
            assert_eq!(node.is_disabled(), disabled);
            assert_eq!(
                node.description(),
                Some("Design review\nTeam sync\n发布说明\nFourth event")
            );
        });
        let cell = window
            .debug_bounds("calendar-cell-2026-06-18")
            .ok_or_else(|| "missing event date cell".to_string())?;
        let marker = window
            .debug_bounds("calendar-today-2026-06-18")
            .ok_or_else(|| "missing today marker after redraw".to_string())?;
        assert!(marker.origin.y >= cell.origin.y);
        let mut bottom = marker.bottom();
        for selector in [
            "calendar-event-2026-06-18-0",
            "calendar-event-2026-06-18-1",
            "calendar-event-2026-06-18-2",
            "calendar-event-2026-06-18-3",
        ] {
            let event = window
                .debug_bounds(selector)
                .ok_or_else(|| format!("missing event layout for {selector}"))?;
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
        .map_err(|_| "failed to clear Calendar events".to_string())?;
    window.update(|window, cx| window.draw(cx));
    assert!(window.debug_bounds("calendar-event-2026-06-18-0").is_none());
    app.quit();
    Ok(())
}

#[test]
fn date_cell_native_metadata_keeps_localized_name_selection_and_all_event_labels()
-> Result<(), String> {
    let date = CalendarDate::new(2026, 6, 15)
        .ok_or_else(|| "invalid accessibility-date test fixture".to_string())?;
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
                let id = Element::id(&cell)
                    .ok_or_else(|| "date cell did not expose an identity".to_string())?;
                assert_eq!(identity.get_or_insert(id.clone()), &id);
                // Exercise the production Element hook, not a fabricated a11y tree
                let role = cell
                    .a11y_role()
                    .ok_or_else(|| "date cell did not expose an accessibility role".to_string())?;
                let mut node = gpui::accesskit::Node::new(role);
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
                        _ => return Err("unexpected event fixture length".to_string()),
                    }
                );
            }
        }
    }
    Ok(())
}

#[test]
fn pointer_target_becomes_the_date_activated_by_the_next_keyboard_event() -> Result<(), String> {
    let selected = CalendarDate::new(2026, 6, 15)
        .ok_or_else(|| "invalid selected-date test fixture".to_string())?;
    let clicked = CalendarDate::new(2026, 6, 18)
        .ok_or_else(|| "invalid clicked-date test fixture".to_string())?;
    let mut app = gpui::TestAppContext::single();
    app.update(crate::init_liora);
    let selections = Rc::new(RefCell::new(Vec::new()));
    let handle = app.add_window({
        let selections = selections.clone();
        move |_, _| CalendarUpdates {
            date: selected,
            disabled: false,
            events: Vec::new(),
            selections,
        }
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, cx| window.draw(cx));
    let clicked_position = window
        .debug_bounds("calendar-cell-2026-06-18")
        .ok_or_else(|| "missing clicked Calendar date".to_string())?
        .center();
    pointer(&mut window, clicked_position, true);
    pointer(&mut window, clicked_position, false);
    assert_eq!(*selections.borrow(), [clicked]);

    window.simulate_keystrokes("enter");
    window.update(|window, cx| window.draw(cx));
    assert_eq!(
        *selections.borrow(),
        [clicked, clicked],
        "keyboard activation after pointer selection must use the clicked date"
    );
    app.quit();
    Ok(())
}

#[test]
fn local_today_marker_is_visible_inside_the_selected_event_cell() -> Result<(), String> {
    use chrono::Datelike;

    let local = chrono::Local::now().date_naive();
    let date = CalendarDate::new(local.year(), local.month(), local.day())
        .ok_or_else(|| "local date must fit the calendar".to_string())?;
    let mut app = gpui::TestAppContext::single();
    app.update(crate::init_liora);
    let handle = app.add_window(move |_, _| TodayCalendar { date });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, cx| window.draw(cx));
    let suffix = date.format();
    // The marker occupies its own space between the number and the event row.
    let mut bounds = |name: &str| {
        window
            .update(|window, _| window.debug_bounds(&format!("calendar-{name}")))
            .ok_or_else(|| format!("missing Calendar {name}"))
    };
    let day = bounds(&format!("day-{suffix}"))?;
    let marker = bounds(&format!("today-{suffix}"))?;
    let event = bounds(&format!("event-{suffix}-0"))?;
    assert!(marker.size.width > px(0.0));
    assert!(marker.size.height > px(0.0));
    assert!(day.bottom() <= marker.origin.y);
    assert!(marker.bottom() <= event.origin.y);
    app.quit();
    Ok(())
}

struct TodayCalendar {
    date: CalendarDate,
}

impl Render for TodayCalendar {
    fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        Calendar::new(self.date.year, self.date.month)
            .selected(self.date)
            .events([CalendarEvent::new(self.date, "Release")])
    }
}
