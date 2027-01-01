use super::Tooltip;
use crate::{AppWindowFrame, Button, Input, PortalLayer};
use gpui::{
    AppContext, Context, Entity, Focusable, IntoElement, Modifiers, Render, TestAppContext,
    VisualTestContext, Window, WindowHandle, div, point, prelude::*, px,
};
use liora_core::{ActiveTooltip, Placement};
use std::{cell::Cell, rc::Rc, time::Duration};

struct Surface {
    input: Entity<Input>,
    clicks: Rc<Cell<usize>>,
    escapes: Rc<Cell<usize>>,
    content: &'static str,
    button_offset: Option<gpui::Pixels>,
    button_delay: Option<Duration>,
    cover: bool,
}

impl Render for Surface {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        liora_core::render_active_tooltip_in_window(window, cx);
        if self.cover {
            liora_core::push_portal(
                |_, _| {
                    gpui::deferred(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .size_full()
                            .occlude()
                            .bg(gpui::rgb(0x151515))
                            .debug_selector(|| "tooltip-occluding-portal".into()),
                    )
                    .with_priority(1)
                    .into_any_element()
                },
                cx,
            );
        }
        let clicks = self.clicks.clone();
        let escapes = self.escapes.clone();
        let content = div()
            .relative()
            .size_full()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap_4()
                    .p_8()
                    .on_key_down(move |event, _, _| {
                        if event.keystroke.key == "escape" {
                            escapes.set(escapes.get() + 1);
                        }
                    })
                    .child(Button::new("Before").id("tooltip-before"))
                    .when_some(self.button_offset, |column, offset| {
                        column.child(
                            div().ml(offset).child(
                                Tooltip::new(
                                    Button::new("Help")
                                        .id("tooltip-button")
                                        .on_click(move |_, _, _| clicks.set(clicks.get() + 1)),
                                )
                                .when_some(self.button_delay, |tip, delay| tip.hover_delay(delay))
                                .id("button-tip")
                                .content(self.content)
                                .placement(Placement::Bottom),
                            ),
                        )
                    })
                    .child(
                        Tooltip::new(
                            div()
                                .debug_selector(|| "tooltip-input-anchor".into())
                                .child(self.input.clone()),
                        )
                        .id("input-tip")
                        .content("Input help")
                        .placement(Placement::Right),
                    )
                    .child(Button::new("After").id("tooltip-after")),
            )
            .child(PortalLayer);
        // Input delegates Tab traversal to the host, unlike Button's own Tab handler.
        AppWindowFrame::new("Tooltip interactions", content)
    }
}

fn setup() -> (TestAppContext, WindowHandle<Surface>, VisualTestContext) {
    let mut app = TestAppContext::single();
    app.update(crate::init_liora);
    app.update(|cx| cx.set_reduce_motion(true));
    let handle = app.open_window(gpui::size(px(640.0), px(480.0)), |_, cx| Surface {
        input: cx.new(|cx| Input::new("", cx).id("tooltip-input")),
        clicks: Rc::new(Cell::new(0)),
        escapes: Rc::new(Cell::new(0)),
        content: "Button help",
        button_offset: Some(px(0.0)),
        button_delay: None,
        cover: false,
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    window.simulate_mouse_move(point(px(620.0), px(460.0)), None, Modifiers::none());
    draw(&mut window);
    (app, handle, window)
}

fn draw(window: &mut VisualTestContext) {
    window.update(|window, cx| window.draw(cx));
    // Deliver only callbacks actually requested by GPUI; never force a second draw.
    for _ in 0..4 {
        let pending = window.update(|window, cx| window.run_next_frame_callbacks(cx));
        if pending == 0 {
            return;
        }
        window.update(|window, cx| window.draw(cx));
    }
    panic!("Tooltip scheduled an unbounded idle repaint loop");
}

fn active(window: &mut VisualTestContext) -> Vec<(String, String)> {
    window.update(|_, cx| {
        cx.global::<ActiveTooltip>()
            .0
            .iter()
            .map(|tip| (tip.id.to_string(), tip.content.to_string()))
            .collect()
    })
}

fn press(window: &mut VisualTestContext, key: &str) {
    let keystroke =
        window.update(|_, cx| gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap());
    // Physical key presses must not fall back to IME insertion of a literal tab.
    window.simulate_event(gpui::KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    window.simulate_event(gpui::KeyUpEvent { keystroke });
    draw(window);
}

fn elapse(window: &mut VisualTestContext, millis: u64) {
    window.advance_clock(Duration::from_millis(millis));
    window.run_until_parked();
    draw(window);
}

#[test]
fn rapid_hover_shows_only_the_last_target_after_the_full_delay() {
    let (mut app, handle, mut window) = setup();
    let button = window.debug_bounds("tooltip-button").unwrap().center();
    let input = window
        .debug_bounds("tooltip-input-anchor")
        .unwrap()
        .center();
    // Crossing two controls repeatedly must never publish the old help.
    for _ in 0..10 {
        for point in [button, input] {
            window.simulate_mouse_move(point, None, Modifiers::none());
            elapse(&mut window, 75);
            assert!(active(&mut window).is_empty());
        }
    }
    elapse(&mut window, 424);
    assert!(active(&mut window).is_empty());
    elapse(&mut window, 1);
    assert_eq!(
        active(&mut window),
        [("input-tip".to_string(), "Input help".to_string())]
    );
    window.simulate_mouse_move(button, None, Modifiers::none());
    draw(&mut window);
    assert!(active(&mut window).is_empty());
    handle
        .update(&mut app, |view, _, cx| {
            view.button_offset = None;
            cx.notify();
        })
        .unwrap();
    draw(&mut window);
    elapse(&mut window, 600);
    assert!(active(&mut window).is_empty(), "retired trigger reappeared");
    app.quit();
}

#[test]
fn changing_to_immediate_hover_retires_the_previous_timer() {
    let (mut app, handle, mut window) = setup();
    let point = window.debug_bounds("tooltip-button").unwrap().center();
    window.simulate_mouse_move(point, None, Modifiers::none());
    elapse(&mut window, 250);
    assert!(active(&mut window).is_empty());
    handle
        .update(&mut app, |view, _, cx| {
            view.button_delay = Some(Duration::ZERO);
            cx.notify();
        })
        .unwrap();
    draw(&mut window);
    assert_eq!(active(&mut window)[0].0, "button-tip");
    press(&mut window, "escape");
    elapse(&mut window, 500);
    assert!(active(&mut window).is_empty());
    app.quit();
}

#[test]
fn pending_hover_does_not_steal_escape_or_override_new_keyboard_help() {
    let (app, handle, mut window) = setup();
    window.update(|window, cx| window.focus_next(cx));
    let button = window.debug_bounds("tooltip-button").unwrap().center();
    let input = window
        .debug_bounds("tooltip-input-anchor")
        .unwrap()
        .center();
    window.simulate_mouse_move(button, None, Modifiers::none());
    elapse(&mut window, 100);
    press(&mut window, "escape");
    assert_eq!(
        handle
            .read_with(&app, |view, _| view.escapes.get())
            .unwrap(),
        1
    );
    elapse(&mut window, 600);
    assert!(active(&mut window).is_empty());
    window.simulate_mouse_move(input, None, Modifiers::none());
    elapse(&mut window, 100);
    press(&mut window, "tab");
    assert_eq!(active(&mut window)[0].0, "button-tip");
    elapse(&mut window, 600);
    assert_eq!(active(&mut window)[0].0, "button-tip");
    app.quit();
}

#[test]
fn keyboard_focus_escape_and_reentry_preserve_original_button_actions()
-> Result<(), Box<dyn std::error::Error>> {
    let (mut app, handle, mut window) = setup();
    window.update(|window, cx| window.focus_next(cx));
    press(&mut window, "tab");
    assert_eq!(
        active(&mut window),
        [("button-tip".to_string(), "Button help".to_string())]
    );
    let origin = window
        .update(|window, cx| window.focused(cx))
        .ok_or("tooltip button focus")?;
    press(&mut window, "escape");
    assert!(active(&mut window).is_empty());
    assert!(window.update(|window, _| origin.is_focused(window)));
    handle.update(&mut app, |_, _, cx| cx.notify())?;
    app.advance_clock(Duration::from_secs(1));
    window.run_until_parked();
    draw(&mut window);
    assert!(
        active(&mut window).is_empty(),
        "continuous focus must not reopen on render or timer"
    );
    press(&mut window, "enter");
    press(&mut window, "space");
    assert_eq!(handle.read_with(&app, |view, _| view.clicks.get())?, 2);
    assert!(window.update(|window, _| origin.is_focused(window)));
    press(&mut window, "tab");
    assert_eq!(
        active(&mut window),
        [("input-tip".to_string(), "Input help".to_string())]
    );
    press(&mut window, "shift-tab");
    assert_eq!(
        active(&mut window),
        [("button-tip".to_string(), "Button help".to_string())]
    );
    assert!(
        window.update(|window, _| origin.is_focused(window)),
        "no extra wrapper tab stop"
    );
    app.quit();
    Ok(())
}

#[test]
fn hover_crosses_offset_to_content_and_escape_stays_dismissed_until_exit()
-> Result<(), Box<dyn std::error::Error>> {
    let (app, handle, mut window) = setup();
    let trigger = window
        .debug_bounds("tooltip-button")
        .ok_or("Tooltip trigger must be painted before crossing into hover content")?;
    window.simulate_mouse_move(trigger.center(), None, Modifiers::none());
    elapse(&mut window, 500);
    assert_eq!(
        active(&mut window),
        [("button-tip".to_string(), "Button help".to_string())]
    );
    let gap = point(trigger.center().x, trigger.bottom() + px(4.0));
    let content = point(trigger.center().x, trigger.bottom() + px(12.0));
    for position in [gap, content] {
        window.simulate_mouse_move(position, None, Modifiers::none());
        draw(&mut window);
        assert_eq!(
            active(&mut window),
            [("button-tip".to_string(), "Button help".to_string())]
        );
    }
    // A hover tooltip must dismiss even when focus is on an unrelated control.
    window.update(|window, cx| window.focus_next(cx));
    let origin = window
        .update(|window, cx| window.focused(cx))
        .ok_or("unrelated control must receive focus before dismissing hovered help")?;
    press(&mut window, "escape");
    assert!(active(&mut window).is_empty());
    assert!(window.update(|window, _| origin.is_focused(window)));
    window.simulate_mouse_move(trigger.center(), None, Modifiers::none());
    draw(&mut window);
    assert!(
        active(&mut window).is_empty(),
        "the same continuous hover session stays dismissed"
    );
    app.advance_clock(Duration::from_secs(1));
    window.run_until_parked();
    draw(&mut window);
    assert!(active(&mut window).is_empty());
    window.simulate_mouse_move(point(px(620.0), px(460.0)), None, Modifiers::none());
    draw(&mut window);
    window.simulate_mouse_move(trigger.center(), None, Modifiers::none());
    elapse(&mut window, 500);
    assert_eq!(
        active(&mut window),
        [("button-tip".to_string(), "Button help".to_string())]
    );
    window.simulate_click(trigger.center(), Modifiers::none());
    draw(&mut window);
    assert_eq!(
        handle.read_with(&app, |view, _| view.clicks.get()).unwrap(),
        1
    );
    app.quit();
    Ok(())
}

#[test]
fn focused_input_keeps_native_typing_and_unrelated_escape_propagates()
-> Result<(), Box<dyn std::error::Error>> {
    let (app, handle, mut window) = setup();
    window.update(|window, cx| window.focus_next(cx));
    press(&mut window, "tab");
    press(&mut window, "tab");
    assert_eq!(
        active(&mut window),
        [("input-tip".to_string(), "Input help".to_string())]
    );
    let origin = window
        .update(|window, cx| window.focused(cx))
        .ok_or("Input must receive focus before typing with Tooltip help")?;
    window.simulate_input("typed help");
    draw(&mut window);
    let input = handle
        .read_with(&app, |view, _| view.input.clone())
        .unwrap();
    assert_eq!(
        input.read_with(&app, |input, _| input.value()),
        "typed help"
    );
    press(&mut window, "escape");
    assert!(active(&mut window).is_empty());
    assert!(window.update(|window, _| origin.is_focused(window)));
    press(&mut window, "tab");
    assert!(
        !window.update(|window, _| origin.is_focused(window)),
        "Tab must leave Input"
    );
    assert_eq!(
        input.read_with(&app, |input, _| input.value()),
        "typed help"
    );
    assert!(active(&mut window).is_empty());
    let escapes = handle
        .read_with(&app, |view, _| view.escapes.get())
        .unwrap();
    press(&mut window, "escape");
    assert_eq!(
        handle
            .read_with(&app, |view, _| view.escapes.get())
            .unwrap(),
        escapes + 1
    );
    app.quit();
    Ok(())
}

#[test]
fn stationary_pointer_refreshes_reused_trigger_content() -> Result<(), Box<dyn std::error::Error>> {
    let (mut app, handle, mut window) = setup();
    let trigger = window
        .debug_bounds("tooltip-button")
        .ok_or("Tooltip trigger must be painted before refreshing stationary hover content")?;
    window.simulate_mouse_move(trigger.center(), None, Modifiers::none());
    elapse(&mut window, 500);
    assert_eq!(
        active(&mut window),
        [("button-tip".to_string(), "Button help".to_string())]
    );
    handle
        .update(&mut app, |view, _, cx| {
            view.content = "Recycled help";
            cx.notify();
        })
        .unwrap();
    draw(&mut window);
    assert_eq!(
        active(&mut window),
        [("button-tip".to_string(), "Recycled help".to_string())]
    );
    window.simulate_mouse_move(point(px(620.0), px(460.0)), None, Modifiers::none());
    draw(&mut window);
    assert!(active(&mut window).is_empty());
    app.quit();
    Ok(())
}

#[test]
fn stationary_hover_tracks_a_moving_anchor_and_releases_unmounted_help()
-> Result<(), Box<dyn std::error::Error>> {
    let (mut app, handle, mut window) = setup();
    window.update(|window, cx| window.focus_next(cx));
    let trigger = window
        .debug_bounds("tooltip-button")
        .ok_or("tooltip trigger must be painted before hovering")?;
    window.simulate_mouse_move(trigger.center(), None, Modifiers::none());
    elapse(&mut window, 500);
    let panel = window
        .debug_bounds("liora-tooltip-panel")
        .ok_or("hovered tooltip panel must be painted before moving its anchor")?;

    handle
        .update(&mut app, |view, _, cx| {
            view.button_offset = Some(px(12.0));
            cx.notify();
        })
        .unwrap();
    draw(&mut window);
    let moved_trigger = window
        .debug_bounds("tooltip-button")
        .ok_or("moved tooltip trigger must be painted")?;
    let moved_panel = window
        .debug_bounds("liora-tooltip-panel")
        .ok_or("tooltip panel must remain painted after moving its anchor")?;
    assert!(
        moved_trigger.contains(&trigger.center()),
        "the pointer must still be over the moved trigger"
    );
    assert_eq!(moved_trigger.left() - trigger.left(), px(12.0));
    assert_eq!(moved_panel.left() - panel.left(), px(12.0));

    window.simulate_mouse_move(moved_panel.center(), None, Modifiers::none());
    draw(&mut window);
    assert_eq!(
        window.debug_bounds("liora-tooltip-panel"),
        Some(moved_panel)
    );
    handle
        .update(&mut app, |view, _, cx| {
            view.button_offset = None;
            cx.notify();
        })
        .unwrap();
    draw(&mut window);
    assert!(window.debug_bounds("tooltip-button").is_none());
    assert!(active(&mut window).is_empty());
    assert!(window.debug_bounds("liora-tooltip-panel").is_none());
    press(&mut window, "escape");
    assert_eq!(
        handle
            .read_with(&app, |view, _| view.escapes.get())
            .unwrap(),
        1
    );

    handle
        .update(&mut app, |view, _, cx| {
            view.button_offset = Some(px(200.0));
            view.content = "Remounted help";
            cx.notify();
        })
        .unwrap();
    draw(&mut window);
    let remounted = window
        .debug_bounds("tooltip-button")
        .ok_or("remounted tooltip trigger must be painted")?;
    assert!(!remounted.contains(&moved_panel.center()));
    assert!(active(&mut window).is_empty());
    assert!(window.debug_bounds("liora-tooltip-panel").is_none());
    window.simulate_mouse_move(remounted.center(), None, Modifiers::none());
    elapse(&mut window, 500);
    assert_eq!(
        active(&mut window),
        [("button-tip".to_string(), "Remounted help".to_string())]
    );
    press(&mut window, "escape");
    assert!(active(&mut window).is_empty());
    assert_eq!(
        handle
            .read_with(&app, |view, _| view.escapes.get())
            .unwrap(),
        1,
        "only the newly hovered owner consumes Escape after remount"
    );
    app.quit();
    Ok(())
}

#[test]
fn stationary_pointer_releases_help_when_the_trigger_moves_away_and_rearms_on_return()
-> Result<(), Box<dyn std::error::Error>> {
    let (mut app, handle, mut window) = setup();
    window.update(|window, cx| window.focus_next(cx));
    let trigger = window
        .debug_bounds("tooltip-button")
        .ok_or("tooltip trigger must be painted before hovering")?;
    window.simulate_mouse_move(trigger.center(), None, Modifiers::none());
    elapse(&mut window, 500);
    let panel = window
        .debug_bounds("liora-tooltip-panel")
        .ok_or("hovered tooltip panel must be painted before moving its trigger away")?;
    assert_eq!(
        active(&mut window),
        [("button-tip".to_string(), "Button help".to_string())]
    );

    handle
        .update(&mut app, |view, _, cx| {
            view.button_offset = Some(px(200.0));
            cx.notify();
        })
        .unwrap();
    draw(&mut window);
    let moved = window
        .debug_bounds("tooltip-button")
        .ok_or("tooltip trigger must remain painted after moving away from the pointer")?;
    assert!(!moved.contains(&trigger.center()));
    assert!(!panel.contains(&trigger.center()));
    assert_eq!(
        window.update(|window, _| window.mouse_position()),
        trigger.center()
    );
    assert!(active(&mut window).is_empty());
    assert!(window.debug_bounds("liora-tooltip-panel").is_none());
    press(&mut window, "escape");
    assert_eq!(
        handle
            .read_with(&app, |view, _| view.escapes.get())
            .unwrap(),
        1,
        "the moved-away trigger must release its Escape interceptor"
    );

    handle
        .update(&mut app, |view, _, cx| {
            view.button_offset = Some(px(0.0));
            view.content = "Returned help";
            cx.notify();
        })
        .unwrap();
    draw(&mut window);
    assert_eq!(window.debug_bounds("tooltip-button"), Some(trigger));
    elapse(&mut window, 500);
    assert_eq!(
        active(&mut window),
        [("button-tip".to_string(), "Returned help".to_string())]
    );
    assert!(window.debug_bounds("liora-tooltip-panel").is_some());
    app.quit();
    Ok(())
}

#[test]
fn focused_trigger_tracks_layout_and_remount_does_not_restore_old_focus_ownership()
-> Result<(), Box<dyn std::error::Error>> {
    for dismissed in [false, true] {
        let (mut app, handle, mut window) = setup();
        window.update(|window, cx| window.focus_next(cx));
        press(&mut window, "tab");
        let focused = window
            .update(|window, cx| window.focused(cx))
            .ok_or("Tooltip trigger must receive focus after Tab")?;
        let pointer = window.update(|window, _| window.mouse_position());
        let trigger = window
            .debug_bounds("tooltip-button")
            .ok_or("focused Tooltip trigger must be painted before moving")?;
        let panel = window
            .debug_bounds("liora-tooltip-panel")
            .ok_or("focused Tooltip panel must be painted before dismissal or movement")?;
        if dismissed {
            press(&mut window, "escape");
        }

        handle
            .update(&mut app, |view, _, cx| {
                view.button_offset = Some(px(160.0));
                cx.notify();
            })
            .unwrap();
        draw(&mut window);
        let moved = window
            .debug_bounds("tooltip-button")
            .ok_or("focused Tooltip trigger must remain painted after moving")?;
        assert_eq!(moved.left() - trigger.left(), px(160.0));
        assert_eq!(window.update(|window, _| window.mouse_position()), pointer);
        assert!(window.update(|window, _| focused.is_focused(window)));
        if dismissed {
            assert!(active(&mut window).is_empty());
            assert!(window.debug_bounds("liora-tooltip-panel").is_none());
        } else {
            let moved_panel = window
                .debug_bounds("liora-tooltip-panel")
                .ok_or("undismissed focused Tooltip panel must remain painted after moving")?;
            assert_eq!(moved_panel.left() - panel.left(), px(160.0));
            assert_eq!(moved_panel.top(), panel.top());
            window.update(|_, cx| {
                let active = &cx.global::<ActiveTooltip>().0;
                assert_eq!(active.len(), 1);
                assert_eq!(active[0].anchor_bounds, moved);
            });
        }

        handle
            .update(&mut app, |view, _, cx| {
                view.button_offset = None;
                cx.notify();
            })
            .unwrap();
        draw(&mut window);
        assert!(window.debug_bounds("tooltip-button").is_none());
        assert!(active(&mut window).is_empty());
        assert!(window.debug_bounds("liora-tooltip-panel").is_none());

        handle
            .update(&mut app, |view, _, cx| {
                view.button_offset = Some(px(160.0));
                view.content = "Fresh focused help";
                cx.notify();
            })
            .unwrap();
        draw(&mut window);
        assert!(
            active(&mut window).is_empty(),
            "remount is not a focus entry"
        );
        assert!(window.debug_bounds("liora-tooltip-panel").is_none());
        let before = window
            .debug_bounds("tooltip-before")
            .ok_or("preceding button must be painted for a fresh Tooltip focus entry")?;
        window.simulate_click(before.center(), Modifiers::none());
        draw(&mut window);
        press(&mut window, "tab");
        assert_eq!(
            active(&mut window),
            [("button-tip".to_string(), "Fresh focused help".to_string())]
        );
        assert!(window.debug_bounds("liora-tooltip-panel").is_some());
        app.quit();
    }
    Ok(())
}

#[test]
fn escape_rearms_only_after_both_focus_and_hover_leave() -> Result<(), Box<dyn std::error::Error>> {
    let (app, _, mut window) = setup();
    window.update(|window, cx| window.focus_next(cx));
    press(&mut window, "tab");
    let trigger = window
        .debug_bounds("tooltip-button")
        .ok_or("Tooltip trigger must be painted before combining focus and hover")?;
    window.simulate_mouse_move(trigger.center(), None, Modifiers::none());
    draw(&mut window);
    press(&mut window, "escape");
    window.simulate_mouse_move(point(px(620.0), px(460.0)), None, Modifiers::none());
    draw(&mut window);
    assert!(active(&mut window).is_empty(), "focus is still continuous");
    window.simulate_mouse_move(trigger.center(), None, Modifiers::none());
    draw(&mut window);
    assert!(active(&mut window).is_empty());
    press(&mut window, "tab");
    assert_eq!(
        active(&mut window),
        [("input-tip".to_string(), "Input help".to_string())]
    );
    press(&mut window, "shift-tab");
    assert!(active(&mut window).is_empty(), "hover is still continuous");
    window.simulate_mouse_move(point(px(620.0), px(460.0)), None, Modifiers::none());
    draw(&mut window);
    press(&mut window, "tab");
    press(&mut window, "shift-tab");
    assert_eq!(
        active(&mut window),
        [("button-tip".to_string(), "Button help".to_string())]
    );
    app.quit();
    Ok(())
}

#[test]
fn native_window_exit_hides_hover_help_and_reentry_rearms_it()
-> Result<(), Box<dyn std::error::Error>> {
    let (app, _, mut window) = setup();
    let trigger = window
        .debug_bounds("tooltip-button")
        .ok_or("Tooltip trigger must be painted before testing window exit and reentry")?;
    window.simulate_mouse_move(trigger.center(), None, Modifiers::none());
    elapse(&mut window, 500);
    assert_eq!(
        active(&mut window),
        [("button-tip".to_string(), "Button help".to_string())]
    );
    window.simulate_event(gpui::MouseExitEvent {
        position: point(px(-1.0), px(-1.0)),
        ..Default::default()
    });
    draw(&mut window);
    assert!(
        active(&mut window).is_empty(),
        "MouseExited need not include a final MouseMove"
    );
    window.simulate_mouse_move(trigger.center(), None, Modifiers::none());
    elapse(&mut window, 500);
    assert_eq!(
        active(&mut window),
        [("button-tip".to_string(), "Button help".to_string())]
    );
    app.quit();
    Ok(())
}

// These panel-selector assertions belong to the product delta, not the baseline RED patch.
#[test]
fn rendered_panel_keeps_multiline_content_bounds_and_reduced_motion_hover()
-> Result<(), Box<dyn std::error::Error>> {
    let (mut app, handle, mut window) = setup();
    app.update(|cx| cx.set_reduce_motion(true));
    handle
        .update(&mut app, |view, _, cx| {
            view.content = "First line\nSecond line";
            cx.notify();
        })
        .unwrap();
    draw(&mut window);
    let trigger = window
        .debug_bounds("tooltip-button")
        .ok_or("Tooltip trigger must be painted before hovering multiline help")?;
    window.simulate_mouse_move(trigger.center(), None, Modifiers::none());
    elapse(&mut window, 500);
    assert_eq!(
        active(&mut window),
        [(
            "button-tip".to_string(),
            "First line\nSecond line".to_string()
        )]
    );
    let panel = window
        .debug_bounds("liora-tooltip-panel")
        .ok_or("multiline Tooltip panel must be painted after hovering its trigger")?;
    assert_eq!(panel.top(), trigger.bottom() + px(8.0));
    assert!(panel.size.height > px(12.0));
    window.simulate_mouse_move(panel.center(), None, Modifiers::none());
    draw(&mut window);
    assert_eq!(window.debug_bounds("liora-tooltip-panel"), Some(panel));
    window.simulate_mouse_move(point(px(620.0), px(460.0)), None, Modifiers::none());
    draw(&mut window);
    assert!(active(&mut window).is_empty());
    assert!(window.debug_bounds("liora-tooltip-panel").is_none());
    app.quit();
    Ok(())
}

#[test]
fn escape_in_another_window_does_not_dismiss_the_visible_help_owner()
-> Result<(), Box<dyn std::error::Error>> {
    let (mut app, _, mut window) = setup();
    let trigger = window
        .debug_bounds("tooltip-button")
        .ok_or("owner Tooltip trigger must be painted before testing Escape in another window")?;
    window.simulate_mouse_move(trigger.center(), None, Modifiers::none());
    elapse(&mut window, 500);
    let other = app.open_window(gpui::size(px(640.0), px(480.0)), |_, cx| Surface {
        input: cx.new(|cx| Input::new("", cx).id("tooltip-input")),
        clicks: Rc::new(Cell::new(0)),
        escapes: Rc::new(Cell::new(0)),
        content: "Other window help",
        button_offset: Some(px(0.0)),
        button_delay: None,
        cover: false,
    });
    let mut other_window = VisualTestContext::from_window(other.into(), &app);
    other_window.update(|window, _| window.activate_window());
    draw(&mut other_window);
    other_window.update(|window, cx| window.focus_next(cx));
    press(&mut other_window, "escape");
    assert_eq!(
        active(&mut window),
        [("button-tip".to_string(), "Button help".to_string())]
    );
    return_to_hover(&mut window, trigger.center());
    assert_eq!(
        active(&mut window),
        [("button-tip".to_string(), "Button help".to_string())]
    );
    press(&mut window, "escape");
    assert!(active(&mut window).is_empty());
    app.quit();
    Ok(())
}

#[test]
fn closing_the_owner_retires_help_without_another_render() -> Result<(), Box<dyn std::error::Error>>
{
    let (mut app, _, mut owner) = setup();
    let mut other = app.add_empty_window();
    let trigger = owner
        .debug_bounds("tooltip-button")
        .ok_or("owner Tooltip trigger must be painted before testing window closure")?;
    owner.simulate_mouse_move(trigger.center(), None, Modifiers::none());
    elapse(&mut owner, 500);
    assert!(owner.debug_bounds("liora-tooltip-panel").is_some());
    assert_eq!(
        active(&mut other),
        [("button-tip".to_string(), "Button help".to_string())]
    );

    owner.update(|window, _| window.remove_window());

    assert!(
        active(&mut other).is_empty(),
        "the last owner frame cannot clean up after its window closes"
    );
    app.quit();
    Ok(())
}

#[test]
fn stable_renders_do_not_notify_tooltip_global_observers() -> Result<(), Box<dyn std::error::Error>>
{
    let (mut app, handle, mut window) = setup();
    let trigger = window
        .debug_bounds("tooltip-button")
        .ok_or("Tooltip trigger must be painted before observing stable renders")?;
    window.simulate_mouse_move(trigger.center(), None, Modifiers::none());
    elapse(&mut window, 500);
    let notices = Rc::new(Cell::new(0));
    let counted = notices.clone();
    let _observer = window.update(|window, cx| {
        window.observe_global::<ActiveTooltip>(cx, move |window, _| {
            counted.set(counted.get() + 1);
            window.refresh();
        })
    });
    for _ in 0..3 {
        handle.update(&mut app, |_, _, cx| cx.notify()).unwrap();
        draw(&mut window);
    }
    assert_eq!(
        notices.get(),
        0,
        "read-only rendering must not publish NotifyGlobalObservers"
    );
    handle
        .update(&mut app, |view, _, cx| {
            view.content = "Changed help";
            cx.notify();
        })
        .unwrap();
    draw(&mut window);
    assert_eq!(
        notices.get(),
        1,
        "a real content change must still notify observers"
    );
    press(&mut window, "escape");
    let after_close = notices.get();
    for _ in 0..3 {
        draw(&mut window);
    }
    assert_eq!(
        notices.get(),
        after_close,
        "empty stable rendering must also be read-only"
    );
    app.quit();
    Ok(())
}

#[test]
fn occluding_portal_releases_hover_help_without_eating_escape()
-> Result<(), Box<dyn std::error::Error>> {
    let (mut app, handle, mut window) = setup();
    window.update(|window, cx| window.focus_next(cx));
    let trigger = window
        .debug_bounds("tooltip-button")
        .ok_or("Tooltip trigger must be painted before testing an occluding portal")?;
    window.simulate_mouse_move(trigger.center(), None, Modifiers::none());
    elapse(&mut window, 500);
    window.simulate_mouse_move(
        point(trigger.center().x, trigger.bottom() + px(4.0)),
        None,
        Modifiers::none(),
    );
    draw(&mut window);
    assert_eq!(
        active(&mut window),
        [("button-tip".to_string(), "Button help".to_string())]
    );
    handle
        .update(&mut app, |view, _, cx| {
            view.cover = true;
            cx.notify();
        })
        .unwrap();
    draw(&mut window);
    assert!(window.debug_bounds("tooltip-occluding-portal").is_some());
    assert!(
        active(&mut window).is_empty(),
        "a real blocking portal must end the covered hover session"
    );
    let before = handle
        .read_with(&app, |view, _| view.escapes.get())
        .unwrap();
    press(&mut window, "escape");
    assert_eq!(
        handle
            .read_with(&app, |view, _| view.escapes.get())
            .unwrap(),
        before + 1
    );
    handle
        .update(&mut app, |view, _, cx| {
            view.cover = false;
            cx.notify();
        })
        .unwrap();
    draw(&mut window);
    window.simulate_mouse_move(trigger.center(), None, Modifiers::none());
    elapse(&mut window, 500);
    assert_eq!(
        active(&mut window),
        [("button-tip".to_string(), "Button help".to_string())]
    );
    press(&mut window, "escape");
    assert!(active(&mut window).is_empty());
    assert_eq!(
        handle
            .read_with(&app, |view, _| view.escapes.get())
            .unwrap(),
        before + 1,
        "uncovered positive control must still consume Tooltip Escape"
    );
    app.quit();
    Ok(())
}

struct OverlaySurface {
    input: Entity<Input>,
    leaked_escape: Rc<Cell<usize>>,
    popup_escape: bool,
    blocker: Option<gpui::Bounds<gpui::Pixels>>,
}

fn overlay_content(input: Entity<Input>) -> impl IntoElement {
    div().flex().flex_col().gap_4().child(input).child(
        Tooltip::new(Button::new("Hover help").id("nested-help"))
            .id("nested-tip")
            .content("Nested help")
            .placement(Placement::Right),
    )
}

impl Render for OverlaySurface {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        liora_core::render_active_modal_in_window(window, cx);
        liora_core::render_active_popover_in_window(window, cx);
        liora_core::render_active_tooltip_in_window(window, cx);
        if let Some(bounds) = self.blocker {
            liora_core::push_portal(
                move |_, _| {
                    gpui::deferred(
                        div()
                            .absolute()
                            .top(bounds.top())
                            .left(bounds.left())
                            .w(bounds.size.width)
                            .h(bounds.size.height)
                            .occlude()
                            .bg(gpui::rgb(0x151515))
                            .debug_selector(|| "tooltip-partial-blocker".into()),
                    )
                    .with_priority(1)
                    .into_any_element()
                },
                cx,
            );
        }
        let input = self.input.clone();
        let leaked = self.leaked_escape.clone();
        let content = div()
            .relative()
            .size_full()
            .on_key_down(move |event, _, _| {
                if event.keystroke.key == "escape" {
                    leaked.set(leaked.get() + 1);
                }
            })
            .child(
                crate::Popover::new(Button::new("Open").id("nested-open"))
                    .id("nested-popup")
                    .close_on_escape(self.popup_escape)
                    .content(move |_, _| overlay_content(input.clone())),
            )
            .child(PortalLayer);
        AppWindowFrame::new("Tooltip overlays", content)
    }
}

fn overlay_setup(
    core_only: bool,
    popup_escape: bool,
) -> (
    TestAppContext,
    WindowHandle<OverlaySurface>,
    VisualTestContext,
) {
    let mut app = TestAppContext::single();
    app.update(|cx| {
        if core_only {
            liora_core::init_liora(cx, liora_theme::Theme::light());
            Input::register_key_bindings(cx);
        } else {
            crate::init_liora(cx);
        }
        cx.set_reduce_motion(true);
    });
    let handle = app.open_window(gpui::size(px(640.0), px(480.0)), |_, cx| OverlaySurface {
        input: cx.new(|cx| Input::new("keep", cx).id("nested-input")),
        leaked_escape: Rc::new(Cell::new(0)),
        popup_escape,
        blocker: None,
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    window.simulate_mouse_move(point(px(620.0), px(460.0)), None, Modifiers::none());
    draw(&mut window);
    (app, handle, window)
}

struct OtherInput(Entity<Input>);
impl Render for OtherInput {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(self.0.clone())
    }
}

fn unrelated_active_input(
    app: &mut TestAppContext,
) -> (WindowHandle<OtherInput>, VisualTestContext) {
    let other = app.open_window(gpui::size(px(320.0), px(200.0)), |_, cx| {
        OtherInput(cx.new(|cx| Input::new("other", cx)))
    });
    let mut window = VisualTestContext::from_window(other.into(), app);
    window.update(|window, _| window.activate_window());
    draw(&mut window);
    window.update(|window, cx| window.focus_next(cx));
    (other, window)
}

fn unrelated_window_escape(
    app: &TestAppContext,
    other: WindowHandle<OtherInput>,
    window: &mut VisualTestContext,
) {
    assert!(window.update(|window, cx| cx.active_window() == Some(window.window_handle())));
    press(window, "escape");
    assert_eq!(
        other
            .read_with(app, |view, cx| view.0.read(cx).value())
            .unwrap(),
        "other"
    );
}

fn return_to_hover(window: &mut VisualTestContext, position: gpui::Point<gpui::Pixels>) {
    window.update(|window, _| window.activate_window());
    window.run_until_parked();
    assert!(window.update(|window, cx| cx.active_window() == Some(window.window_handle())));
    // Activation resamples the cursor, but TestWindow::mouse_position always returns (0, 0).
    window.simulate_mouse_move(position, None, Modifiers::none());
    elapse(window, 500);
}

#[test]
fn hover_help_precedes_dialog_escape_with_core_only_and_full_init()
-> Result<(), Box<dyn std::error::Error>> {
    for core_only in [true, false] {
        for dismiss in [true, false] {
            let (mut app, handle, mut window) = overlay_setup(core_only, true);
            let input = handle
                .read_with(&app, |view, _| view.input.clone())
                .unwrap();
            let calls = Rc::new(Cell::new(0));
            window.update(|window, cx| {
                let input = input.clone();
                let counted = calls.clone();
                crate::Dialog::new()
                    .id("tooltip-dialog")
                    .animated(false)
                    .close_on_escape(dismiss)
                    .on_close(move |_, _| counted.set(counted.get() + 1))
                    .content(move |_, _| overlay_content(input.clone()))
                    .show_in_window(window, cx);
                // Public installation remains idempotent after show auto-installs it.
                crate::Dialog::register_key_bindings(cx);
                crate::Dialog::register_key_bindings(cx);
            });
            draw(&mut window);
            window.update(|window, cx| window.focus(&input.read(cx).focus_handle(cx), cx));
            draw(&mut window);
            let focus = window.update(|window, cx| window.focused(cx).unwrap());
            let dialog = window.update(|_, cx| {
                cx.global::<liora_core::ActiveModal>()
                    .0
                    .last()
                    .unwrap()
                    .view
                    .entity_id()
            });
            // Finish any activation-driven cursor reset before establishing hover.
            let (other, mut other_window) = unrelated_active_input(&mut app);
            let trigger = window.debug_bounds("nested-help").ok_or(
                "Dialog Tooltip trigger must be painted before checking cross-window Escape",
            )?;
            window.simulate_mouse_move(trigger.center(), None, Modifiers::none());
            elapse(&mut window, 500);
            assert_eq!(
                active(&mut window),
                [("nested-tip".to_string(), "Nested help".to_string())]
            );
            unrelated_window_escape(&app, other, &mut other_window);
            assert_eq!(
                active(&mut window),
                [("nested-tip".to_string(), "Nested help".to_string())]
            );
            window.update(|_, cx| {
                assert_eq!(
                    cx.global::<liora_core::ActiveModal>()
                        .0
                        .last()
                        .map(|modal| modal.view.entity_id()),
                    Some(dialog)
                )
            });
            return_to_hover(&mut window, trigger.center());
            assert_eq!(
                active(&mut window),
                [("nested-tip".to_string(), "Nested help".to_string())]
            );
            press(&mut window, "escape");
            assert!(active(&mut window).is_empty());
            assert!(window.update(|window, _| focus.is_focused(window)));
            window.update(|_, cx| {
                assert_eq!(
                    cx.global::<liora_core::ActiveModal>()
                        .0
                        .last()
                        .map(|modal| modal.view.entity_id()),
                    Some(dialog)
                )
            });
            assert_eq!(calls.get(), 0);
            draw(&mut window);
            assert!(
                active(&mut window).is_empty(),
                "continuous hover remains latched"
            );
            press(&mut window, "escape");
            window.update(|_, cx| {
                assert_eq!(cx.global::<liora_core::ActiveModal>().0.is_empty(), dismiss)
            });
            assert_eq!(calls.get(), usize::from(dismiss));
            assert_eq!(input.read_with(&app, |input, _| input.value()), "keep");
            assert_eq!(
                handle
                    .read_with(&app, |view, _| view.leaked_escape.get())
                    .unwrap(),
                0,
                "modal Escape must not reach Input/raw background key handlers"
            );
            if !dismiss {
                assert!(window.update(|window, _| focus.is_focused(window)));
            }
            app.quit();
        }
    }
    Ok(())
}

#[test]
fn hover_help_precedes_real_popover_escape_under_each_policy()
-> Result<(), Box<dyn std::error::Error>> {
    for dismiss in [true, false] {
        let (mut app, handle, mut window) = overlay_setup(false, dismiss);
        let open = window
            .debug_bounds("nested-open")
            .ok_or("Popover opener must be painted before the hover-help Escape policy case")?;
        window.simulate_click(open.center(), Modifiers::none());
        draw(&mut window);
        let popover = window.update(|_, cx| {
            cx.global::<liora_core::ActivePopover>()
                .0
                .last()
                .unwrap()
                .view
                .entity_id()
        });
        let input = handle
            .read_with(&app, |view, _| view.input.clone())
            .unwrap();
        window.update(|window, cx| window.focus(&input.read(cx).focus_handle(cx), cx));
        draw(&mut window);
        let focus = window.update(|window, cx| window.focused(cx).unwrap());
        let (other, mut other_window) = unrelated_active_input(&mut app);
        let trigger = window
            .debug_bounds("nested-help")
            .ok_or("Popover Tooltip trigger must be painted before checking cross-window Escape")?;
        window.simulate_mouse_move(trigger.center(), None, Modifiers::none());
        elapse(&mut window, 500);
        assert_eq!(
            active(&mut window),
            [("nested-tip".to_string(), "Nested help".to_string())]
        );
        unrelated_window_escape(&app, other, &mut other_window);
        assert_eq!(
            active(&mut window),
            [("nested-tip".to_string(), "Nested help".to_string())]
        );
        window.update(|_, cx| {
            assert_eq!(
                cx.global::<liora_core::ActivePopover>()
                    .0
                    .last()
                    .map(|popover| popover.view.entity_id()),
                Some(popover)
            )
        });
        return_to_hover(&mut window, trigger.center());
        assert_eq!(
            active(&mut window),
            [("nested-tip".to_string(), "Nested help".to_string())]
        );
        press(&mut window, "escape");
        assert!(active(&mut window).is_empty());
        assert!(window.update(|window, _| focus.is_focused(window)));
        window.update(|_, cx| {
            assert_eq!(
                cx.global::<liora_core::ActivePopover>()
                    .0
                    .last()
                    .map(|popover| popover.view.entity_id()),
                Some(popover)
            )
        });
        assert_eq!(
            handle
                .read_with(&app, |view, _| view.leaked_escape.get())
                .unwrap(),
            0
        );
        draw(&mut window);
        assert!(active(&mut window).is_empty());
        press(&mut window, "escape");
        window.update(|_, cx| {
            assert_eq!(
                cx.global::<liora_core::ActivePopover>().0.is_empty(),
                dismiss
            )
        });
        assert_eq!(input.read_with(&app, |input, _| input.value()), "keep");
        if !dismiss {
            assert!(window.update(|window, _| focus.is_focused(window)));
            window.update(|_, cx| {
                assert_eq!(
                    cx.global::<liora_core::ActivePopover>()
                        .0
                        .last()
                        .map(|popover| popover.view.entity_id()),
                    Some(popover)
                )
            });
        }
        app.quit();
    }
    Ok(())
}

#[test]
fn focused_help_finishes_fade_and_stops_frames_when_reduced_motion_is_enabled()
-> Result<(), Box<dyn std::error::Error>> {
    fn panel_alpha(window: &mut VisualTestContext) -> Result<f32, Box<dyn std::error::Error>> {
        let panel = window
            .debug_bounds("liora-tooltip-panel")
            .ok_or("focused help panel missing")?;
        window.update(|window, cx| {
            let fill = cx.global::<liora_core::Config>().theme.neutral.text_1;
            let bounds = panel.scale(window.scale_factor());
            window
                .painted_quads()
                .into_iter()
                .find_map(|quad| {
                    let color = quad.background.as_solid()?;
                    (quad.bounds == bounds
                        && color.h == fill.h
                        && color.s == fill.s
                        && color.l == fill.l
                        && !quad.bounds.intersect(&quad.content_mask.bounds).is_empty())
                    .then_some(color.a)
                })
                .ok_or_else(|| "focused help background missing".into())
        })
    }

    let (app, handle, mut window) = setup();
    app.update(|cx| cx.set_reduce_motion(false));
    window.update(|window, cx| {
        window.focus_next(cx);
        window.focus_next(cx);
        window.draw(cx);
    });
    assert!(window.update(|window, cx| window.run_next_frame_callbacks(cx)) > 0);
    window.update(|window, cx| window.draw(cx));
    let focus = window
        .update(|window, cx| window.focused(cx))
        .ok_or("Help button must retain focus")?;
    app.advance_clock(Duration::from_millis(80));
    window.run_until_parked();
    window.update(|window, cx| window.draw(cx));
    let alpha = panel_alpha(&mut window)?;
    assert!(alpha > 0.0 && alpha < 1.0, "normal fade alpha: {alpha}");
    assert!(window.update(|window, cx| window.run_next_frame_callbacks(cx)) > 0);
    let panel = window
        .debug_bounds("liora-tooltip-panel")
        .ok_or("normal-motion help panel missing")?;

    for reduced in [true, false] {
        app.update(|cx| cx.set_reduce_motion(reduced));
        window.update(|window, cx| window.draw(cx));
        assert_eq!(panel_alpha(&mut window)?, 1.0);
        let pending = window.update(|window, cx| window.run_next_frame_callbacks(cx));
        assert!(
            pending <= 1,
            "reduced={reduced}: unexpected frame backlog {pending}"
        );
        if pending == 1 {
            window.update(|window, cx| window.draw(cx));
            assert_eq!(panel_alpha(&mut window)?, 1.0);
        }
        assert_eq!(
            window.update(|window, cx| window.run_next_frame_callbacks(cx)),
            0,
            "reduced={reduced}: settled help must stop requesting frames"
        );
        assert_eq!(
            active(&mut window),
            [("button-tip".to_string(), "Button help".to_string())]
        );
        assert_eq!(window.debug_bounds("liora-tooltip-panel"), Some(panel));
        assert!(
            window
                .debug_bounds("liora-tooltip-text:Button help")
                .is_some()
        );
        assert!(window.update(|window, _| focus.is_focused(window)));
        assert_eq!(
            handle.read_with(&app, |view, _| (view.clicks.get(), view.escapes.get()))?,
            (0, 0)
        );
        // Let the original entrance deadline pass before restoring normal motion.
        app.advance_clock(Duration::from_secs(1));
        window.run_until_parked();
        window.update(|window, cx| window.draw(cx));
        assert_eq!(panel_alpha(&mut window)?, 1.0);
        assert_eq!(
            window.update(|window, cx| window.run_next_frame_callbacks(cx)),
            0
        );
    }

    press(&mut window, "enter");
    assert_eq!(handle.read_with(&app, |view, _| view.clicks.get())?, 1);
    press(&mut window, "escape");
    assert!(active(&mut window).is_empty());
    assert!(window.debug_bounds("liora-tooltip-panel").is_none());
    assert!(window.update(|window, _| focus.is_focused(window)));
    assert_eq!(
        handle.read_with(&app, |view, _| (view.clicks.get(), view.escapes.get()))?,
        (1, 0)
    );
    assert_eq!(
        window.update(|window, cx| window.run_next_frame_callbacks(cx)),
        0
    );
    app.quit();
    Ok(())
}

#[test]
fn stationary_parent_update_requests_one_frame_and_replaces_rendered_text_and_size()
-> Result<(), Box<dyn std::error::Error>> {
    for reduced in [true, false] {
        let (mut app, handle, mut window) = setup();
        app.update(|cx| cx.set_reduce_motion(reduced));
        let trigger = window
            .debug_bounds("tooltip-button")
            .ok_or("Tooltip trigger must be painted before a stationary parent update")?;
        window.simulate_mouse_move(trigger.center(), None, Modifiers::none());
        // Start the fade after the dwell time, then advance its own clock before
        // checking that the settled tooltip stops requesting frames.
        window.advance_clock(Duration::from_millis(500));
        window.run_until_parked();
        window.update(|window, cx| window.draw(cx));
        app.advance_clock(Duration::from_secs(1));
        window.run_until_parked();
        draw(&mut window);
        assert_eq!(
            window.update(|window, cx| window.run_next_frame_callbacks(cx)),
            0
        );
        let old_panel = window
            .debug_bounds("liora-tooltip-panel")
            .ok_or("Tooltip panel must be painted before changing parent content")?;
        assert!(
            window
                .debug_bounds("liora-tooltip-text:Button help")
                .is_some()
        );
        handle
            .update(&mut app, |view, _, cx| {
                view.content = "Stationary parent changed this help\nSecond line";
                cx.notify();
            })
            .unwrap();
        // Exactly one parent update/initial draw. A follow-up is permitted only
        // if the SDK really scheduled it; v1's dropped paint refresh schedules none.
        window.update(|window, cx| window.draw(cx));
        assert_eq!(
            window.update(|window, cx| window.run_next_frame_callbacks(cx)),
            1,
            "one real mutation needs one bounded native follow-up frame"
        );
        window.update(|window, cx| window.draw(cx));
        assert!(
            window
                .debug_bounds("liora-tooltip-text:Button help")
                .is_none()
        );
        assert!(
            window
                .debug_bounds("liora-tooltip-text:Stationary parent changed this help")
                .is_some()
        );
        assert!(
            window
                .debug_bounds("liora-tooltip-text:Second line")
                .is_some()
        );
        let panel = window
            .debug_bounds("liora-tooltip-panel")
            .ok_or("Tooltip panel must remain painted after the scheduled content update")?;
        assert!(panel.size.width > old_panel.size.width);
        assert!(panel.size.height > old_panel.size.height);
        assert_eq!(
            window.update(|window, cx| window.run_next_frame_callbacks(cx)),
            0,
            "the settled tooltip must not request another idle frame"
        );
        app.quit();
    }
    Ok(())
}

#[test]
fn clipped_dialog_trigger_keeps_help_across_the_actual_portaled_gap()
-> Result<(), Box<dyn std::error::Error>> {
    let (app, handle, mut window) = overlay_setup(false, true);
    let input = handle
        .read_with(&app, |view, _| view.input.clone())
        .unwrap();
    let closed = Rc::new(Cell::new(0));
    window.update(|window, cx| {
        let input = input.clone();
        let closed = closed.clone();
        crate::Dialog::new()
            .id("clipped-tooltip-dialog")
            .animated(false)
            .on_close(move |_, _| closed.set(closed.get() + 1))
            .content(move |_, _| {
                div().flex().flex_col().gap_4().child(input.clone()).child(
                    div()
                        .w(px(220.0))
                        .h(px(48.0))
                        .overflow_hidden()
                        .debug_selector(|| "tooltip-trigger-clip".into())
                        .flex()
                        .justify_end()
                        .items_center()
                        .child(
                            Tooltip::new(Button::new("Clipped help").id("clipped-help"))
                                .id("clipped-tip")
                                .content("Clipped help")
                                .placement(Placement::Right),
                        ),
                )
            })
            .show_in_window(window, cx);
    });
    draw(&mut window);
    window.update(|window, cx| window.focus(&input.read(cx).focus_handle(cx), cx));
    draw(&mut window);
    let focus = window.update(|window, cx| window.focused(cx).unwrap());
    let dialog = window.update(|_, cx| {
        cx.global::<liora_core::ActiveModal>()
            .0
            .last()
            .unwrap()
            .view
            .entity_id()
    });
    let trigger = window
        .debug_bounds("clipped-help")
        .ok_or("clipped Tooltip trigger must be painted before hovering")?;
    let clip = window
        .debug_bounds("tooltip-trigger-clip")
        .ok_or("Tooltip trigger clip must be painted before checking its edge")?;
    assert!(
        (clip.right() - trigger.right()).abs() < px(1.0),
        "trigger must touch the real ancestor clip edge"
    );
    window.simulate_mouse_move(trigger.center(), None, Modifiers::none());
    elapse(&mut window, 500);
    assert_eq!(
        active(&mut window),
        [("clipped-tip".to_string(), "Clipped help".to_string())]
    );
    let panel = window
        .debug_bounds("liora-tooltip-panel")
        .ok_or("clipped Tooltip panel must be painted before crossing the portal gap")?;
    assert!(
        panel.left() > clip.right(),
        "the measured panel must be beyond the trigger clip"
    );
    let gap = point((trigger.right() + panel.left()) / 2.0, trigger.center().y);
    assert!(
        gap.x > clip.right() && gap.x < panel.left(),
        "exercise the real open offset, not either endpoint"
    );
    for position in [gap, panel.center()] {
        window.simulate_mouse_move(position, None, Modifiers::none());
        draw(&mut window);
        assert_eq!(
            active(&mut window),
            [("clipped-tip".to_string(), "Clipped help".to_string())]
        );
        assert!(window.debug_bounds("liora-tooltip-panel").is_some());
        assert!(window.update(|window, _| focus.is_focused(window)));
    }
    press(&mut window, "escape");
    assert!(active(&mut window).is_empty());
    assert!(window.update(|window, _| focus.is_focused(window)));
    assert_eq!(closed.get(), 0);
    window.update(|_, cx| {
        assert_eq!(
            cx.global::<liora_core::ActiveModal>()
                .0
                .last()
                .map(|modal| modal.view.entity_id()),
            Some(dialog)
        )
    });
    window.simulate_mouse_move(gap, None, Modifiers::none());
    draw(&mut window);
    window.simulate_mouse_move(trigger.center(), None, Modifiers::none());
    draw(&mut window);
    assert!(
        active(&mut window).is_empty(),
        "escaping while on the panel must not rearm inside the same portal bridge"
    );
    window.simulate_mouse_move(point(px(620.0), px(460.0)), None, Modifiers::none());
    draw(&mut window);
    window.simulate_mouse_move(trigger.center(), None, Modifiers::none());
    elapse(&mut window, 500);
    assert_eq!(
        active(&mut window),
        [("clipped-tip".to_string(), "Clipped help".to_string())]
    );
    assert_eq!(input.read_with(&app, |input, _| input.value()), "keep");
    assert_eq!(closed.get(), 0);
    app.quit();
    Ok(())
}

#[test]
fn panel_occlusion_preserves_help_first_for_actual_focus_or_hover_sources()
-> Result<(), Box<dyn std::error::Error>> {
    for dialog in [true, false] {
        for owner_focus in [false, true] {
            for fully_covered in [false, true] {
                let (mut app, handle, mut window) = overlay_setup(false, true);
                let input = handle
                    .read_with(&app, |view, _| view.input.clone())
                    .unwrap();
                let closed = Rc::new(Cell::new(0));
                if dialog {
                    window.update(|window, cx| {
                        let input = input.clone();
                        let closed = closed.clone();
                        crate::Dialog::new()
                            .id("partly-covered-dialog")
                            .animated(false)
                            .on_close(move |_, _| closed.set(closed.get() + 1))
                            .content(move |_, _| overlay_content(input.clone()))
                            .show_in_window(window, cx);
                    });
                } else {
                    let open = window.debug_bounds("nested-open").ok_or(
                        "Popover opener must be painted before the Tooltip occlusion case",
                    )?;
                    window.simulate_click(open.center(), Modifiers::none());
                }
                draw(&mut window);
                let container = window.update(|_, cx| {
                    if dialog {
                        cx.global::<liora_core::ActiveModal>()
                            .0
                            .last()
                            .unwrap()
                            .view
                            .entity_id()
                    } else {
                        cx.global::<liora_core::ActivePopover>()
                            .0
                            .last()
                            .unwrap()
                            .view
                            .entity_id()
                    }
                });
                window.update(|window, cx| window.focus(&input.read(cx).focus_handle(cx), cx));
                draw(&mut window);
                if owner_focus {
                    press(&mut window, "tab");
                    assert_eq!(
                        active(&mut window),
                        [("nested-tip".to_string(), "Nested help".to_string())],
                        "actual keyboard focus must open this tooltip without a pointer hover"
                    );
                    assert!(
                        !window.update(|window, cx| input
                            .read(cx)
                            .focus_handle(cx)
                            .is_focused(window))
                    );
                }
                let focus = window
                    .update(|window, cx| window.focused(cx))
                    .ok_or("Tooltip occlusion source must retain focus after its input action")?;
                let trigger = window
                    .debug_bounds("nested-help")
                    .ok_or("Tooltip trigger must be painted before applying panel occlusion")?;
                if !owner_focus {
                    window.simulate_mouse_move(trigger.center(), None, Modifiers::none());
                    elapse(&mut window, 500);
                }
                let panel = window
                    .debug_bounds("liora-tooltip-panel")
                    .ok_or("Tooltip panel must be painted before applying panel occlusion")?;
                let edge = point(panel.left() + px(2.0), panel.center().y);
                if owner_focus {
                    let pointer = window.update(|window, _| window.mouse_position());
                    assert!(
                        !trigger.union(&panel).contains(&pointer),
                        "focus case must have no source, panel, or bridge hover"
                    );
                }
                let cover = if fully_covered {
                    gpui::Bounds {
                        origin: gpui::Point::default(),
                        size: window.update(|window, _| window.viewport_size()),
                    }
                } else {
                    gpui::Bounds {
                        origin: point(panel.left() + panel.size.width / 4.0, panel.top()),
                        size: gpui::size(panel.size.width / 2.0, panel.size.height),
                    }
                };
                handle
                    .update(&mut app, |view, _, cx| {
                        view.blocker = Some(cover);
                        cx.notify();
                    })
                    .unwrap();
                draw(&mut window);
                let blocker = window.debug_bounds("tooltip-partial-blocker").ok_or(
                    "Tooltip blocker must be painted before checking real panel occlusion",
                )?;
                assert!(
                    blocker.contains(&panel.center()),
                    "the real high-priority portal must cover the center"
                );
                if fully_covered {
                    assert!(
                        blocker.contains(&edge) && blocker.contains(&trigger.center()),
                        "full-cover negative control must actually occlude every hover source"
                    );
                } else {
                    assert!(
                        !blocker.contains(&edge),
                        "the measured panel edge must remain outside the blocker"
                    );
                    if !owner_focus {
                        window.simulate_mouse_move(edge, None, Modifiers::none());
                        draw(&mut window);
                    }
                }
                if !owner_focus && fully_covered {
                    assert!(
                        active(&mut window).is_empty(),
                        "unfocused help must retire when real occlusion removes all hover sources"
                    );
                } else {
                    assert_eq!(
                        active(&mut window),
                        [("nested-tip".to_string(), "Nested help".to_string())]
                    );
                    assert!(window.debug_bounds("liora-tooltip-panel").is_some());
                    press(&mut window, "escape");
                    assert!(active(&mut window).is_empty());
                    assert!(window.update(|window, _| focus.is_focused(window)));
                    window.update(|_, cx| {
                        let current = if dialog {
                            cx.global::<liora_core::ActiveModal>()
                                .0
                                .last()
                                .map(|modal| modal.view.entity_id())
                        } else {
                            cx.global::<liora_core::ActivePopover>()
                                .0
                                .last()
                                .map(|popover| popover.view.entity_id())
                        };
                        assert_eq!(
                            current,
                            Some(container),
                            "first Escape must retain the same real container"
                        );
                    });
                    assert_eq!(closed.get(), 0);
                    assert_eq!(input.read_with(&app, |input, _| input.value()), "keep");
                    draw(&mut window);
                    assert!(
                        active(&mut window).is_empty(),
                        "continuous focus or exposed-edge hover stays dismissed"
                    );
                }
                press(&mut window, "escape");
                window.update(|_, cx| {
                    if dialog {
                        assert!(cx.global::<liora_core::ActiveModal>().0.is_empty());
                    } else {
                        assert!(cx.global::<liora_core::ActivePopover>().0.is_empty());
                    }
                });
                assert_eq!(closed.get(), usize::from(dialog));
                assert_eq!(
                    handle
                        .read_with(&app, |view, _| view.leaked_escape.get())
                        .unwrap(),
                    0
                );
                app.quit();
            }
        }
    }
    Ok(())
}
