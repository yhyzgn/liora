use super::*;
use std::error::Error;

struct GroupHost {
    demo: Entity<ButtonGroupDemo>,
}

impl Render for GroupHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.demo.clone()
    }
}

fn key_event(
    window: &mut gpui::VisualTestContext,
    key: &str,
    down: bool,
) -> Result<(), Box<dyn Error>> {
    window.update(|window, cx| -> Result<(), Box<dyn Error>> {
        let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os)?;
        let event = if down {
            gpui::PlatformInput::KeyDown(gpui::KeyDownEvent {
                keystroke,
                is_held: false,
                prefer_character_input: false,
            })
        } else {
            gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke })
        };
        window.dispatch_event(event, cx);
        window.draw(cx);
        Ok(())
    })
}

fn press(window: &mut gpui::VisualTestContext, key: &str) -> Result<(), Box<dyn Error>> {
    key_event(window, key, true)?;
    key_event(window, key, false)
}

fn assert_actions(
    app: &gpui::TestAppContext,
    demo: &Entity<ButtonGroupDemo>,
    expected: &[&'static str],
) {
    app.read(|cx| {
        let demo = demo.read(cx);
        assert_eq!(demo.callback_log, expected);
        assert_eq!(
            demo.last_action,
            match expected.last() {
                Some(action) => *action,
                None => "None",
            }
        );
    });
}

fn button_centers(
    window: &mut gpui::VisualTestContext,
    expected: usize,
) -> Result<Vec<gpui::Point<gpui::Pixels>>, Box<dyn Error>> {
    window.update(|window, cx| {
        window.draw(cx);
        // GPUI splits transparent border quads into clipped strips sharing one root rectangle.
        // Trailing grouped buttons omit their duplicate left border; square-cornered middle
        // buttons sit in the exact span between the two outer-rounded buttons on the same row.
        let mut outer_bounds: Vec<_> = window
            .painted_quads()
            .into_iter()
            .filter(|quad| {
                quad.border_widths.top.0 > 0.0
                    && quad.border_widths.right.0 > 0.0
                    && quad.border_widths.bottom.0 > 0.0
            })
            .map(|quad| quad.bounds)
            .collect();
        outer_bounds.sort_by(|left, right| {
            left.origin
                .y
                .0
                .total_cmp(&right.origin.y.0)
                .then_with(|| left.origin.x.0.total_cmp(&right.origin.x.0))
        });
        outer_bounds.dedup();
        let mut bounds: Vec<gpui::Bounds<gpui::ScaledPixels>> = Vec::with_capacity(expected);
        for rect in outer_bounds {
            if let Some(prev) = bounds.last().copied()
                && (prev.origin.y.0 - rect.origin.y.0).abs() <= 1.0
                && rect.left().0 > prev.right().0 + 1.0
            {
                bounds.push(gpui::Bounds::new(
                    gpui::point(prev.right(), prev.top()),
                    gpui::size(rect.left() - prev.right(), prev.size.height),
                ));
            }
            bounds.push(rect);
        }
        if bounds.len() != expected {
            return Err(format!(
                "Expected {expected} painted button border boxes, found {}: {bounds:?}",
                bounds.len()
            )
            .into());
        }
        let scale = window.scale_factor();
        Ok(bounds
            .into_iter()
            .map(|bounds| {
                let center = bounds.center();
                gpui::point(gpui::px(center.x.0 / scale), gpui::px(center.y.0 / scale))
            })
            .collect())
    })
}

struct LoadingGroupDemo {
    loading: bool,
    activations: usize,
}

impl Render for LoadingGroupDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ButtonGroup::new().button(
            Button::new("Save")
                .loading(self.loading)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.activations += 1;
                    cx.notify();
                })),
        )
    }
}

#[test]
fn loading_transition_cancels_pending_pointer_activation() -> Result<(), Box<dyn Error>> {
    let mut app = gpui::TestAppContext::single();
    app.update(liora_components::init_liora);
    let handle = app.add_window(|_, _| LoadingGroupDemo {
        loading: false,
        activations: 0,
    });
    let demo = handle.entity(&app)?;
    let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
    let position = button_centers(&mut window, 1)?[0];

    window.update(|window, cx| {
        window.dispatch_event(
            gpui::PlatformInput::MouseDown(gpui::MouseDownEvent {
                position,
                button: gpui::MouseButton::Left,
                click_count: 1,
                ..Default::default()
            }),
            cx,
        );
        window.draw(cx);
    });
    demo.update(&mut app, |demo, cx| {
        demo.loading = true;
        cx.notify();
    });
    window.update(|window, cx| window.draw(cx));
    window.update(|window, cx| {
        window.dispatch_event(
            gpui::PlatformInput::MouseUp(gpui::MouseUpEvent {
                position,
                button: gpui::MouseButton::Left,
                click_count: 1,
                ..Default::default()
            }),
            cx,
        );
        window.draw(cx);
    });
    assert_eq!(app.read(|cx| demo.read(cx).activations), 0);
    app.quit();
    Ok(())
}

#[test]
fn actual_group_demo_dispatches_once_skips_delete_and_retains_focus() -> Result<(), Box<dyn Error>>
{
    let mut app = gpui::TestAppContext::single();
    app.update(liora_components::init_liora);
    let entry = crate::demos::registry()
        .into_iter()
        .find(|entry| entry.name == "Button 按钮")
        .ok_or("missing Gallery Button page")?;
    let page = app
        .update(entry.render)
        .downcast::<ButtonDemo>()
        .map_err(|_| "Gallery Button entry constructed the wrong demo")?;
    let demo = app.read(|cx| page.read(cx).groups.clone());
    let handle = app.add_window(|_, _| GroupHost { demo: demo.clone() });
    let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
    let centers = button_centers(&mut window, 5)?;
    window.update(|window, cx| window.focus_next(cx));
    window.update(|window, cx| window.draw(cx));
    let mut expected = Vec::new();
    let mut owners = Vec::new();
    for (label, key) in [
        ("Previous", "enter"),
        ("Next", "space"),
        ("Edit", "enter"),
        ("Share", "space"),
    ] {
        let owner = window
            .update(|window, cx| window.focused(cx))
            .ok_or("Enabled group button did not receive focus")?;
        assert!(
            !owners.contains(&owner),
            "Tab must move to a distinct enabled button"
        );
        owners.push(owner.clone());
        key_event(&mut window, key, true)?;
        assert_actions(&app, &demo, &expected);
        key_event(&mut window, key, false)?;
        expected.push(label);
        assert_actions(&app, &demo, &expected);
        assert_eq!(
            window.update(|window, cx| window.focused(cx)),
            Some(owner.clone())
        );
        key_event(&mut window, key, false)?;
        assert_actions(&app, &demo, &expected);
        demo.update(&mut app, |_, cx| cx.notify());
        window.update(|window, cx| window.draw(cx));
        assert_eq!(window.update(|window, cx| window.focused(cx)), Some(owner));
        press(&mut window, "tab")?;
    }
    assert_eq!(
        window.update(|window, cx| window.focused(cx)),
        owners.first().cloned()
    );
    press(&mut window, "enter")?;
    expected.push("Previous");
    assert_actions(&app, &demo, &expected);
    press(&mut window, "shift-tab")?;
    assert_eq!(
        window.update(|window, cx| window.focused(cx)),
        owners.last().cloned()
    );
    press(&mut window, "space")?;
    expected.push("Share");
    assert_actions(&app, &demo, &expected);
    press(&mut window, "ctrl-enter")?;
    assert_actions(&app, &demo, &expected);
    for (index, label) in ["Previous", "Next", "Edit", "Share", "Delete"]
        .into_iter()
        .enumerate()
    {
        let position = *centers.get(index).ok_or("Missing painted button center")?;
        window.update(|window, cx| {
            window.dispatch_event(
                gpui::PlatformInput::MouseDown(gpui::MouseDownEvent {
                    position,
                    button: gpui::MouseButton::Left,
                    click_count: 1,
                    ..Default::default()
                }),
                cx,
            );
            window.draw(cx);
        });
        assert_actions(&app, &demo, &expected);
        window.update(|window, cx| {
            window.dispatch_event(
                gpui::PlatformInput::MouseUp(gpui::MouseUpEvent {
                    position,
                    button: gpui::MouseButton::Left,
                    click_count: 1,
                    ..Default::default()
                }),
                cx,
            );
            window.draw(cx);
        });
        if label != "Delete" {
            expected.push(label);
            assert_eq!(
                window.update(|window, cx| window.focused(cx)),
                owners.get(index).cloned()
            );
        }
        assert_actions(&app, &demo, &expected);
    }
    assert_eq!(button_centers(&mut window, 5)?, centers);
    app.quit();
    Ok(())
}

#[test]
fn separate_windows_keep_group_callbacks_and_focus_owned() -> Result<(), Box<dyn Error>> {
    let mut app = gpui::TestAppContext::single();
    app.update(liora_components::init_liora);
    let a = app.update(render_groups);
    let b = app.update(render_groups);
    let handle_a = app.add_window(|_, _| GroupHost { demo: a.clone() });
    let handle_b = app.add_window(|_, _| GroupHost { demo: b.clone() });
    let mut window_a = gpui::VisualTestContext::from_window(handle_a.into(), &app);
    let mut window_b = gpui::VisualTestContext::from_window(handle_b.into(), &app);
    let centers_a = button_centers(&mut window_a, 5)?;
    let centers_b = button_centers(&mut window_b, 5)?;
    let focus =
        |window: &mut gpui::VisualTestContext| window.update(|window, cx| window.focused(cx));
    assert_actions(&app, &a, &[]);
    assert_actions(&app, &b, &[]);
    assert_eq!(focus(&mut window_a), None);
    assert_eq!(focus(&mut window_b), None);

    window_a.simulate_click(centers_a[0], gpui::Modifiers::none());
    let previous_a = focus(&mut window_a).ok_or("A's Previous did not receive focus")?;
    assert_actions(&app, &a, &["Previous"]);
    assert_actions(&app, &b, &[]);
    assert_eq!(focus(&mut window_b), None);

    window_b.simulate_click(centers_b[3], gpui::Modifiers::none());
    let share_b = focus(&mut window_b).ok_or("B's Share did not receive focus")?;
    assert_ne!(previous_a, share_b);
    assert_eq!(focus(&mut window_a), Some(previous_a.clone()));
    assert_actions(&app, &a, &["Previous"]);
    assert_actions(&app, &b, &["Share"]);

    window_a.update(|window, cx| window.draw(cx));
    window_b.update(|window, cx| window.draw(cx));
    assert_eq!(focus(&mut window_a), Some(previous_a.clone()));
    assert_eq!(focus(&mut window_b), Some(share_b.clone()));
    assert_actions(&app, &a, &["Previous"]);
    assert_actions(&app, &b, &["Share"]);

    press(&mut window_a, "enter")?;
    assert_actions(&app, &a, &["Previous", "Previous"]);
    assert_actions(&app, &b, &["Share"]);
    assert_eq!(focus(&mut window_a), Some(previous_a.clone()));
    assert_eq!(focus(&mut window_b), Some(share_b.clone()));

    press(&mut window_b, "space")?;
    assert_actions(&app, &a, &["Previous", "Previous"]);
    assert_actions(&app, &b, &["Share", "Share"]);
    assert_eq!(focus(&mut window_a), Some(previous_a));
    assert_eq!(focus(&mut window_b), Some(share_b));
    app.quit();
    Ok(())
}

struct Pair {
    first: Entity<ButtonGroupDemo>,
    second: Option<Entity<ButtonGroupDemo>>,
}

impl Render for Pair {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let groups = Space::new().vertical().child(self.first.clone());
        match &self.second {
            Some(second) => groups.child(second.clone()),
            None => groups,
        }
    }
}

#[test]
fn unmounted_group_ignores_pending_release_and_fresh_click() -> Result<(), Box<dyn Error>> {
    let mut app = gpui::TestAppContext::single();
    app.update(liora_components::init_liora);
    let a = app.update(render_groups);
    let b = app.update(render_groups);
    let handle = app.add_window(|_, _| Pair {
        first: a.clone(),
        second: Some(b.clone()),
    });
    let pair = handle.entity(&app)?;
    let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
    let centers = button_centers(&mut window, 10)?;
    let previous_b = centers[5];
    let share_b = centers[8];
    window.simulate_click(previous_b, gpui::Modifiers::none());
    let previous_focus = window
        .update(|window, cx| window.focused(cx))
        .ok_or("B's Previous did not receive focus")?;
    let assert_unchanged = |app: &gpui::TestAppContext| {
        assert_actions(app, &a, &[]);
        assert_actions(app, &b, &["Previous"]);
    };
    assert_unchanged(&app);
    window.update(|window, cx| {
        window.dispatch_event(
            gpui::PlatformInput::MouseDown(gpui::MouseDownEvent {
                position: share_b,
                button: gpui::MouseButton::Left,
                click_count: 1,
                ..Default::default()
            }),
            cx,
        );
        window.draw(cx);
    });
    assert_unchanged(&app);

    let pressed_focus = window
        .update(|window, cx| window.focused(cx))
        .ok_or("B's Share did not receive focus on mouse-down")?;
    assert_ne!(pressed_focus, previous_focus);

    // Keep B alive so that a stale listener would still reach its callback log.
    pair.update(&mut app, |pair, cx| {
        pair.second = None;
        cx.notify();
    });
    let remaining = button_centers(&mut window, 5)?;
    assert_eq!(remaining, &centers[..5]);
    window.update(|window, cx| {
        window.dispatch_event(
            gpui::PlatformInput::MouseUp(gpui::MouseUpEvent {
                position: share_b,
                button: gpui::MouseButton::Left,
                click_count: 1,
                ..Default::default()
            }),
            cx,
        );
        window.draw(cx);
    });
    assert_unchanged(&app);
    window.simulate_click(share_b, gpui::Modifiers::none());
    assert_unchanged(&app);
    window.simulate_click(remaining[3], gpui::Modifiers::none());
    assert_actions(&app, &a, &["Share"]);
    assert_actions(&app, &b, &["Previous"]);
    app.quit();
    Ok(())
}

#[test]
fn sibling_group_demos_isolate_focus_clicks_and_held_space() -> Result<(), Box<dyn Error>> {
    let mut app = gpui::TestAppContext::single();
    app.update(liora_components::init_liora);
    let a = app.update(render_groups);
    let b = app.update(render_groups);
    let handle = app.add_window(|_, _| Pair {
        first: a.clone(),
        second: Some(b.clone()),
    });
    let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
    let centers = button_centers(&mut window, 10)?;
    let click = |window: &mut gpui::VisualTestContext, index: usize| {
        window.simulate_click(centers[index], gpui::Modifiers::none());
        window.update(|window, cx| window.draw(cx));
    };
    let focus = |window: &mut gpui::VisualTestContext| {
        window
            .update(|window, cx| window.focused(cx))
            .ok_or("missing button focus")
    };

    click(&mut window, 3);
    let share_a = focus(&mut window)?;
    assert_actions(&app, &a, &["Share"]);
    assert_actions(&app, &b, &[]);
    press(&mut window, "tab")?;
    let previous_b = focus(&mut window)?;
    assert_ne!(previous_b, share_a);
    press(&mut window, "enter")?;
    assert_actions(&app, &a, &["Share"]);
    assert_actions(&app, &b, &["Previous"]);

    // Releasing a key armed in B must not activate either instance after focus moves to A.
    key_event(&mut window, "space", true)?;
    assert_eq!(focus(&mut window)?, previous_b);
    assert_actions(&app, &a, &["Share"]);
    assert_actions(&app, &b, &["Previous"]);
    click(&mut window, 0);
    let previous_a = focus(&mut window)?;
    assert_ne!(previous_a, previous_b);
    assert_ne!(previous_a, share_a);
    assert_actions(&app, &a, &["Share", "Previous"]);
    assert_actions(&app, &b, &["Previous"]);
    key_event(&mut window, "space", false)?;
    assert_eq!(focus(&mut window)?, previous_a);
    assert_actions(&app, &a, &["Share", "Previous"]);
    assert_actions(&app, &b, &["Previous"]);

    click(&mut window, 5);
    assert_eq!(focus(&mut window)?, previous_b);
    assert_actions(&app, &b, &["Previous", "Previous"]);
    press(&mut window, "space")?;
    assert_eq!(focus(&mut window)?, previous_b);
    assert_actions(&app, &a, &["Share", "Previous"]);
    assert_actions(&app, &b, &["Previous", "Previous", "Previous"]);
    press(&mut window, "shift-tab")?;
    assert_eq!(focus(&mut window)?, share_a);
    assert_actions(&app, &a, &["Share", "Previous"]);
    assert_actions(&app, &b, &["Previous", "Previous", "Previous"]);
    app.quit();
    Ok(())
}
