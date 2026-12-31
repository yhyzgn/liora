use gpui::{
    Bounds, Context, Entity, FocusHandle, Focusable, Pixels, Render, TestAppContext,
    VisualTestContext, Window, div, point, prelude::*, px, rgb, size,
};
use liora_components::{
    AppWindowFrame, Dialog, FocusTrap, Input, MessageBox, PortalLayer, Text, Tour, TourPlacement,
    TourStep, WindowFrameMode, init_liora,
};
use liora_core::{ActiveModal, Config, push_passive_portal, push_portal};
use std::{
    cell::{Cell, RefCell},
    error::Error,
    rc::Rc,
};

type TestResult = Result<(), Box<dyn Error>>;

struct OverlayHost(Rc<Cell<usize>>);

impl Render for OverlayHost {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        liora_core::render_active_modal_in_window(window, cx);
        let background = self.0.clone();
        AppWindowFrame::new(
            "Overlay behavior",
            div()
                .relative()
                .size_full()
                .child(
                    div()
                        .size_full()
                        .on_mouse_down(gpui::MouseButton::Left, move |_, _, _| {
                            background.set(background.get() + 1)
                        }),
                )
                .child(PortalLayer),
        )
        .mode(WindowFrameMode::System)
    }
}

fn redraw(window: &mut VisualTestContext) {
    window.update(|window, cx| {
        window.refresh();
        window.draw(cx);
    });
}

fn click(window: &mut VisualTestContext, position: gpui::Point<Pixels>) {
    window.update(|window, cx| {
        for event in [
            gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
                position,
                ..Default::default()
            }),
            gpui::PlatformInput::MouseDown(gpui::MouseDownEvent {
                position,
                button: gpui::MouseButton::Left,
                click_count: 1,
                ..Default::default()
            }),
            gpui::PlatformInput::MouseUp(gpui::MouseUpEvent {
                position,
                button: gpui::MouseButton::Left,
                click_count: 1,
                ..Default::default()
            }),
        ] {
            window.dispatch_event(event, cx);
        }
    });
}

fn release(window: &mut VisualTestContext, key: &str) -> TestResult {
    window.update(|window, cx| {
        let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os)?;
        window.dispatch_event(
            gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
            cx,
        );
        Ok(())
    })
}

fn primary_button(window: &mut VisualTestContext) -> Result<Bounds<Pixels>, Box<dyn Error>> {
    window.update(|window, cx| {
        let primary = cx.global::<Config>().theme.color_by_variant(
            liora_theme::ButtonVariant::Primary,
            false,
            true,
            true,
        );
        let quad = window
            .painted_quads()
            .into_iter()
            .find(|quad| {
                quad.background.as_solid().is_some_and(|color| {
                    [primary.bg, primary.hover_bg, primary.active_bg].contains(&color)
                })
            })
            .ok_or("primary action must paint")?;
        let scale = window.scale_factor();
        Ok(Bounds::new(
            point(
                px(quad.bounds.left().0 / scale),
                px(quad.bounds.top().0 / scale),
            ),
            size(
                px(quad.bounds.size.width.0 / scale),
                px(quad.bounds.size.height.0 / scale),
            ),
        ))
    })
}

fn modal_ids(window: &mut VisualTestContext) -> Vec<String> {
    window.update(|_, cx| {
        cx.global::<ActiveModal>()
            .0
            .iter()
            .map(|entry| entry.id.to_string())
            .collect()
    })
}

struct PolicyHost {
    policy: FocusTrap,
    first: Entity<Input>,
    last: Entity<Input>,
    outside: FocusHandle,
}

impl Render for PolicyHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        AppWindowFrame::new(
            "Focus policy data",
            div()
                .flex()
                .flex_col()
                .child(Text::new(format!(
                    "trap={}, restore={}, esc={}",
                    self.policy.enabled, self.policy.restore_focus, self.policy.close_on_escape
                )))
                .child(self.first.clone())
                .child(self.last.clone())
                .child(
                    div()
                        .id("outside-policy")
                        .track_focus(&self.outside)
                        .child("Outside policy preview"),
                ),
        )
        .mode(WindowFrameMode::System)
    }
}

#[test]
fn focus_trap_policy_preview_does_not_install_focus_containment() -> TestResult {
    let mut app = TestAppContext::single();
    app.update(|cx| {
        init_liora(cx);
        cx.set_reduce_motion(true);
    });
    let first = app.new(|cx| Input::new("First", cx));
    let last = app.new(|cx| Input::new("Last", cx));
    let outside = app.update(|cx| cx.focus_handle().tab_stop(true));
    let handle = app.open_window(size(px(640.0), px(480.0)), |_, _| PolicyHost {
        policy: FocusTrap::new(),
        first: first.clone(),
        last: last.clone(),
        outside: outside.clone(),
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    for policy in [
        FocusTrap::new().restore_focus(false).close_on_escape(false),
        FocusTrap::new().disabled(),
    ] {
        handle.update(&mut app, |host, _, cx| {
            host.policy = policy;
            cx.notify();
        })?;
        redraw(&mut window);
        window.update(|window, cx| first.read(cx).focus_handle(cx).focus(window, cx));
        window.simulate_keystrokes("tab");
        window.update(|window, cx| assert!(last.read(cx).focus_handle(cx).is_focused(window)));
        window.simulate_keystrokes("tab");
        window.update(|window, _| assert!(outside.is_focused(window)));
        window.simulate_keystrokes("shift-tab");
        window.simulate_keystrokes("escape");
        window.update(|window, cx| assert!(last.read(cx).focus_handle(cx).is_focused(window)));
    }
    app.quit();
    Ok(())
}

#[test]
fn message_box_confirm_cancel_and_alert_use_live_dialog_controls() -> TestResult {
    let mut app = TestAppContext::single();
    app.update(|cx| {
        init_liora(cx);
        cx.set_reduce_motion(true);
    });
    let background = Rc::new(Cell::new(0));
    let handle = app.open_window(size(px(640.0), px(480.0)), |_, _| {
        OverlayHost(background.clone())
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    let confirmations = Rc::new(Cell::new(0));
    window.update(|_, cx| {
        let confirmations = confirmations.clone();
        MessageBox::new("Confirm removal", "Remove the selected item?")
            .close_on_escape(false)
            .close_on_click_outside(false)
            .confirm(
                move |_, cx| {
                    confirmations.set(confirmations.get() + 1);
                    assert!(cx.global::<ActiveModal>().0.is_empty());
                    Dialog::new().id("follow-up").title("Removed").show(cx);
                },
                cx,
            );
    });
    redraw(&mut window);
    let original = modal_ids(&mut window);
    assert!(!original.is_empty());
    window.simulate_keystrokes("escape");
    click(&mut window, point(px(4.0), px(4.0)));
    assert_eq!(modal_ids(&mut window), original);
    assert_eq!(background.get(), 0);
    let confirm = primary_button(&mut window)?;
    click(&mut window, confirm.center());
    assert_eq!(confirmations.get(), 1);
    assert_eq!(modal_ids(&mut window), ["follow-up"]);

    window.update(|_, cx| {
        Dialog::close_id("follow-up", cx);
        let confirmations = confirmations.clone();
        MessageBox::new("Cancel removal", "Keep the selected item?")
            .confirm(move |_, _| confirmations.set(confirmations.get() + 1), cx);
    });
    redraw(&mut window);
    window.simulate_keystrokes("tab tab");
    // Hold Enter until the explicit release below.
    window.simulate_event(gpui::KeyDownEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
        is_held: false,
        prefer_character_input: false,
    });
    assert!(
        !modal_ids(&mut window).is_empty(),
        "activation waits for release"
    );
    release(&mut window, "enter")?;
    assert!(modal_ids(&mut window).is_empty());
    assert_eq!(confirmations.get(), 1, "Cancel must not confirm");

    window.update(|_, cx| MessageBox::new("Notice", "The item was kept.").alert(cx));
    redraw(&mut window);
    let ok = primary_button(&mut window)?;
    click(&mut window, ok.center());
    assert!(modal_ids(&mut window).is_empty());
    assert_eq!(confirmations.get(), 1);
    app.quit();
    Ok(())
}

#[test]
fn portal_layer_stacks_active_above_passive_and_retires_one_shot_hitboxes() {
    let mut app = TestAppContext::single();
    app.update(|cx| {
        init_liora(cx);
        cx.set_reduce_motion(true);
    });
    let background = Rc::new(Cell::new(0));
    let passive = Rc::new(Cell::new(0));
    let active = Rc::new(Cell::new(0));
    let handle = app.open_window(size(px(640.0), px(480.0)), |_, _| {
        OverlayHost(background.clone())
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    window.update(|_, cx| {
        let passive = passive.clone();
        push_passive_portal(
            move |_, _| {
                div()
                    .id("passive-content")
                    .absolute()
                    .left(px(20.0))
                    .top(px(20.0))
                    .size(px(80.0))
                    .bg(rgb(0x00cc88))
                    .on_mouse_down(gpui::MouseButton::Left, move |_, _, cx| {
                        passive.set(passive.get() + 1);
                        cx.stop_propagation();
                    })
                    .into_any_element()
            },
            cx,
        );
        let active = active.clone();
        push_portal(
            move |_, _| {
                div()
                    .id("active-content")
                    .absolute()
                    .left(px(20.0))
                    .top(px(20.0))
                    .size(px(80.0))
                    .bg(rgb(0xcc0088))
                    .on_mouse_down(gpui::MouseButton::Left, move |_, _, cx| {
                        active.set(active.get() + 1);
                        cx.stop_propagation();
                    })
                    .into_any_element()
            },
            cx,
        );
    });
    redraw(&mut window);
    click(&mut window, point(px(40.0), px(40.0)));
    assert_eq!(active.get(), 1);
    assert_eq!(passive.get(), 0);
    assert_eq!(background.get(), 0);
    redraw(&mut window);
    click(&mut window, point(px(40.0), px(40.0)));
    assert_eq!(
        active.get(),
        1,
        "drained entry leaves no ghost input target"
    );
    assert_eq!(background.get(), 1);
    window.update(|_, cx| {
        let passive = passive.clone();
        push_passive_portal(
            move |_, _| {
                div()
                    .id("passive-reopened")
                    .absolute()
                    .left(px(20.0))
                    .top(px(20.0))
                    .size(px(80.0))
                    .on_mouse_down(gpui::MouseButton::Left, move |_, _, cx| {
                        passive.set(passive.get() + 1);
                        cx.stop_propagation();
                    })
                    .into_any_element()
            },
            cx,
        );
    });
    redraw(&mut window);
    click(&mut window, point(px(40.0), px(40.0)));
    assert_eq!(passive.get(), 1);
    click(&mut window, point(px(400.0), px(300.0)));
    assert_eq!(
        background.get(),
        2,
        "passive layer does not block outside input"
    );
    app.quit();
}

#[test]
fn tour_pointer_navigation_finishes_and_outside_close_uses_distinct_callbacks() -> TestResult {
    let mut app = TestAppContext::single();
    app.update(|cx| {
        init_liora(cx);
        cx.set_reduce_motion(true);
    });
    let background = Rc::new(Cell::new(0));
    let handle = app.open_window(size(px(640.0), px(480.0)), |_, _| {
        OverlayHost(background.clone())
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    let changes = Rc::new(RefCell::new(Vec::new()));
    let finishes = Rc::new(Cell::new(0));
    let closes = Rc::new(Cell::new(0));
    window.update(|_, cx| {
        let changes = changes.clone();
        let finishes = finishes.clone();
        let closes = closes.clone();
        Tour::new(vec![
            TourStep::new("Upload", "Choose a file").placement(TourPlacement::Center),
            TourStep::new("Review", "Check the upload").placement(TourPlacement::Center),
        ])
        .id("public-tour")
        .on_change(move |index, _, _| changes.borrow_mut().push(index))
        .on_finish(move |_, _| finishes.set(finishes.get() + 1))
        .on_close(move |_, _| closes.set(closes.get() + 1))
        .show(cx);
    });
    redraw(&mut window);
    let next = primary_button(&mut window)?;
    let previous = point(px(180.0), next.center().y);
    click(&mut window, previous);
    assert!(changes.borrow().is_empty(), "first Previous is disabled");
    click(&mut window, point(px(4.0), px(4.0)));
    assert_eq!(modal_ids(&mut window), ["public-tour"]);
    assert_eq!(background.get(), 0);
    click(&mut window, next.center());
    assert_eq!(*changes.borrow(), [1]);
    redraw(&mut window);
    let finish = primary_button(&mut window)?;
    click(&mut window, point(previous.x, finish.center().y));
    assert_eq!(*changes.borrow(), [1, 0]);
    redraw(&mut window);
    let next = primary_button(&mut window)?;
    click(&mut window, next.center());
    redraw(&mut window);
    let finish = primary_button(&mut window)?;
    click(&mut window, finish.center());
    assert_eq!(*changes.borrow(), [1, 0, 1]);
    assert_eq!(finishes.get(), 1);
    assert_eq!(closes.get(), 0, "Finish is not dismissal");
    assert!(modal_ids(&mut window).is_empty());

    window.update(|_, cx| {
        let closes = closes.clone();
        Tour::new(vec![TourStep::new("Dismiss", "Click outside")])
            .id("dismiss-tour")
            .close_on_click_outside(true)
            .on_close(move |_, _| closes.set(closes.get() + 1))
            .show(cx);
    });
    redraw(&mut window);
    click(&mut window, point(px(4.0), px(4.0)));
    assert!(modal_ids(&mut window).is_empty());
    assert_eq!(closes.get(), 1);
    assert_eq!(finishes.get(), 1);
    app.quit();
    Ok(())
}
