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
        window.draw(cx).clear(cx);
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
) -> Result<Vec<gpui::Point<gpui::Pixels>>, Box<dyn Error>> {
    window.update(|window, cx| {
        window.draw(cx).clear(cx);
        // GPUI splits transparent border quads into clipped strips sharing one root rectangle
        let mut bounds: Vec<_> = window
            .painted_quads()
            .into_iter()
            .filter(|quad| {
                quad.border_widths.top.0 > 0.0
                    && quad.border_widths.right.0 > 0.0
                    && quad.border_widths.bottom.0 > 0.0
                    && quad.border_widths.left.0 > 0.0
            })
            .map(|quad| quad.bounds)
            .collect();
        bounds.sort_by(|left, right| {
            left.origin
                .y
                .0
                .total_cmp(&right.origin.y.0)
                .then_with(|| left.origin.x.0.total_cmp(&right.origin.x.0))
        });
        bounds.dedup();
        if bounds.len() != 5 {
            return Err(format!(
                "Expected exactly five painted button border boxes, found {}: {bounds:?}",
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
    let centers = button_centers(&mut window)?;
    window.update(|window, cx| window.focus_next(cx));
    window.update(|window, cx| window.draw(cx).clear(cx));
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
        window.update(|window, cx| window.draw(cx).clear(cx));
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
            window.draw(cx).clear(cx);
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
            window.draw(cx).clear(cx);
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
    assert_eq!(button_centers(&mut window)?, centers);
    app.quit();
    Ok(())
}
