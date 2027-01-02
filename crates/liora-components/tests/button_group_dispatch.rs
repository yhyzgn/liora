use gpui::{
    Bounds, ClickEvent, Context, IntoElement, KeyDownEvent, KeyUpEvent, KeyboardButton, Keystroke,
    Modifiers, MouseButton, Pixels, PlatformInput, Point, Render, TestAppContext,
    VisualTestContext, Window, div, point, prelude::*, px,
};
use liora_components::{Button, ButtonGroup, init_liora};
use std::{cell::RefCell, error::Error, rc::Rc};

#[derive(Debug, PartialEq)]
enum Activation {
    Mouse(&'static str, Point<Pixels>, MouseButton, usize),
    Keyboard(&'static str, KeyboardButton, Bounds<Pixels>),
    Touch(&'static str),
}

struct GroupHost {
    disabled: bool,
    activations: Rc<RefCell<Vec<Activation>>>,
}

impl Render for GroupHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let mut group = ButtonGroup::new();
        for (id, disabled) in [("save", self.disabled), ("blocked", true), ("after", false)] {
            let activations = self.activations.clone();
            group = group.button(Button::new("Action").id(id).disabled(disabled).on_click(
                move |event, _, _| {
                    activations.borrow_mut().push(match event {
                        ClickEvent::Mouse(event) => Activation::Mouse(
                            id,
                            event.up.position,
                            event.up.button,
                            event.up.click_count,
                        ),
                        ClickEvent::Keyboard(event) => {
                            Activation::Keyboard(id, event.button, event.bounds)
                        }
                        ClickEvent::Touch(_) => Activation::Touch(id),
                    });
                },
            ));
        }
        div()
            .flex()
            .p_4()
            .child(group)
            .child(Button::new("Outside").id("outside"))
    }
}

fn key(
    window: &mut VisualTestContext,
    name: &str,
    down: bool,
    held: bool,
) -> Result<(), Box<dyn Error>> {
    window.update(|window, cx| {
        let keystroke = Keystroke::parse_with_os(name, cx.platform_info().os)?;
        window.dispatch_event(
            if down {
                PlatformInput::KeyDown(KeyDownEvent {
                    keystroke,
                    is_held: held,
                    prefer_character_input: false,
                })
            } else {
                PlatformInput::KeyUp(KeyUpEvent { keystroke })
            },
            cx,
        );
        window.draw(cx);
        Ok(())
    })
}

#[test]
fn disabled_group_child_cancels_held_keys_and_reenables_without_stealing_sibling_focus()
-> Result<(), Box<dyn Error>> {
    let mut app = TestAppContext::single();
    app.update(init_liora);
    let activations = Rc::new(RefCell::new(Vec::new()));
    let handle = app.add_window({
        let activations = activations.clone();
        move |_, _| GroupHost {
            disabled: false,
            activations,
        }
    });
    let root = handle.entity(&app)?;
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    let (save, blocked, after) = window.update(|window, cx| {
        window.draw(cx);
        let scale = window.scale_factor();
        let to_logical = |quad: &gpui::Quad| {
            Bounds::new(
                point(
                    px(quad.bounds.left().0 / scale),
                    px(quad.bounds.top().0 / scale),
                ),
                gpui::size(
                    px(quad.bounds.size.width.0 / scale),
                    px(quad.bounds.size.height.0 / scale),
                ),
            )
        };
        let quads = window.painted_quads();
        let mut rounded_buttons: Vec<_> = quads
            .iter()
            .filter(|quad| quad.border_widths.top.0 > 0.0)
            .map(to_logical)
            .collect();
        rounded_buttons.sort_by(|a, b| f32::from(a.left()).total_cmp(&f32::from(b.left())));
        rounded_buttons.dedup();
        // Middle grouped buttons have square corners and 3-sided joined borders, which
        // GPUI paints as 1 px edge strips rather than a rounded border quad.
        let [save, after, _outside] = rounded_buttons.as_slice() else {
            panic!("expected three rounded Button bounds (first, last, outside), found {rounded_buttons:?}");
        };
        let blocked = Bounds::new(
            point(save.right(), save.top()),
            gpui::size(after.left() - save.right(), save.size.height),
        );
        assert!(
            blocked.size.width > px(0.0),
            "middle grouped button should occupy the span between first and last buttons"
        );
        (*save, blocked, *after)
    });
    let save_position = save.center();
    window.simulate_click(save_position, Modifiers::none());
    window.update(|window, cx| window.draw(cx));
    let mut expected = vec![Activation::Mouse(
        "save",
        save_position,
        MouseButton::Left,
        1,
    )];
    assert_eq!(*activations.borrow(), expected);

    for (name, button) in [
        ("enter", KeyboardButton::Enter),
        ("space", KeyboardButton::Space),
    ] {
        let save_owner = window
            .update(|window, cx| window.focused(cx))
            .ok_or("enabled child did not receive focus")?;
        key(&mut window, name, true, false)?;
        key(&mut window, name, true, true)?;
        assert_eq!(
            *activations.borrow(),
            expected,
            "held {name} activated before release"
        );

        // A strong observer handle would keep the removed disabled focus owner alive.
        drop(save_owner);
        root.update(&mut app, |host, cx| {
            host.disabled = true;
            cx.notify();
        });
        window.update(|window, cx| window.draw(cx));
        key(&mut window, name, false, false)?;
        for position in [save_position, blocked.center()] {
            window.simulate_click(position, Modifiers::none());
            window.update(|window, cx| window.draw(cx));
        }
        assert_eq!(*activations.borrow(), expected, "disabled child activated");

        key(&mut window, "tab", true, false)?;
        key(&mut window, "tab", false, false)?;
        let after_owner = window
            .update(|window, cx| window.focused(cx))
            .ok_or("Tab did not reach the enabled sibling")?;
        key(&mut window, "enter", true, false)?;
        assert_eq!(*activations.borrow(), expected);
        key(&mut window, "enter", false, false)?;
        expected.push(Activation::Keyboard("after", KeyboardButton::Enter, after));
        assert_eq!(*activations.borrow(), expected);

        root.update(&mut app, |host, cx| {
            host.disabled = false;
            cx.notify();
        });
        window.update(|window, cx| window.draw(cx));
        assert_eq!(
            window.update(|window, cx| window.focused(cx)),
            Some(after_owner.clone())
        );
        key(&mut window, "shift-tab", true, false)?;
        key(&mut window, "shift-tab", false, false)?;
        let restored_owner = window
            .update(|window, cx| window.focused(cx))
            .ok_or("Shift+Tab did not reach the re-enabled child")?;
        key(&mut window, name, true, false)?;
        key(&mut window, name, true, true)?;
        assert_eq!(*activations.borrow(), expected);
        key(&mut window, name, false, false)?;
        expected.push(Activation::Keyboard("save", button, save));
        assert_eq!(*activations.borrow(), expected);
        key(&mut window, name, false, false)?;
        assert_eq!(
            *activations.borrow(),
            expected,
            "duplicate key-up repeated callback"
        );
        assert_eq!(
            window.update(|window, cx| window.focused(cx)),
            Some(restored_owner.clone())
        );
        for _ in 0..2 {
            key(&mut window, "tab", true, false)?;
            key(&mut window, "tab", false, false)?;
        }
        let outside_owner = window
            .update(|window, cx| window.focused(cx))
            .ok_or("Tab did not reach the standalone control")?;
        assert_ne!(outside_owner, after_owner);
        assert_ne!(outside_owner, restored_owner);
        key(&mut window, "tab", true, false)?;
        key(&mut window, "tab", false, false)?;
        assert_eq!(
            window.update(|window, cx| window.focused(cx)),
            Some(restored_owner)
        );
        assert_eq!(*activations.borrow(), expected, "Tab activated a button");
    }
    app.quit();
    Ok(())
}
