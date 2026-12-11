use super::*;
use crate::Button;
use gpui::{
    Context, KeyDownEvent, KeyUpEvent, Keystroke, MouseButton, MouseDownEvent, MouseUpEvent,
    Render, TestAppContext, VisualTestContext, size,
};
use std::{cell::Cell, error::Error, rc::Rc};

struct Surface {
    description: &'static str,
    activations: Rc<Cell<usize>>,
}

impl Render for Surface {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let activations = self.activations.clone();
        Empty::new()
            .description(self.description)
            .image(
                div()
                    .w(px(80.))
                    .h(px(60.))
                    .debug_selector(|| "empty-illustration".into()),
            )
            .extra(move |_, _| {
                let activations = activations.clone();
                Button::new("Retry")
                    .id("empty-retry")
                    .on_click(move |_, _, _| activations.set(activations.get() + 1))
                    .into_any_element()
            })
    }
}

#[test]
fn extra_action_keeps_focus_and_activation_after_description_redraw() -> Result<(), Box<dyn Error>>
{
    let mut app = TestAppContext::single();
    app.update(crate::init_liora);
    let activations = Rc::new(Cell::new(0));
    let recorded = activations.clone();
    let handle = app.open_window(size(px(600.), px(500.)), move |_, _| Surface {
        description: "No results",
        activations: recorded,
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, cx| {
        window.draw(cx).clear(cx);
        window.focus_next(cx);
        window.draw(cx).clear(cx);
    });
    let focus = window
        .update(|window, cx| window.focused(cx))
        .ok_or("Retry action did not receive focus")?;
    let illustration = window
        .debug_bounds("empty-illustration")
        .ok_or("Custom illustration did not render")?;
    let action = window
        .debug_bounds("empty-retry")
        .ok_or("Extra action did not render")?;
    assert_eq!(illustration.size, size(px(80.), px(60.)));
    assert!(action.top() > illustration.bottom());
    assert!((action.center().x - illustration.center().x).abs() <= px(1.));
    assert_eq!(activations.get(), 0);

    handle.update(&mut app, |surface, _, cx| {
        surface.description = "No matching entries are available";
        cx.notify();
    })?;
    window.update(|window, cx| window.draw(cx).clear(cx));
    assert!(window.update(|window, _| focus.is_focused(window)));
    assert_eq!(
        window.debug_bounds("empty-illustration"),
        Some(illustration)
    );
    let action = window
        .debug_bounds("empty-retry")
        .ok_or("Extra action disappeared after redraw")?;
    assert!(action.top() > illustration.bottom());
    let enter = window.update(|_, cx| Keystroke::parse_with_os("enter", cx.platform_info().os))?;
    window.simulate_event(KeyDownEvent {
        keystroke: enter.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    assert_eq!(activations.get(), 0);
    window.update(|window, cx| window.draw(cx).clear(cx));
    window.simulate_event(KeyUpEvent { keystroke: enter });
    assert_eq!(activations.get(), 1);
    window.simulate_event(MouseDownEvent {
        position: action.center(),
        button: MouseButton::Left,
        click_count: 1,
        ..Default::default()
    });
    window.simulate_event(MouseUpEvent {
        position: action.center(),
        button: MouseButton::Left,
        click_count: 1,
        ..Default::default()
    });
    assert_eq!(activations.get(), 2);
    app.quit();
    Ok(())
}
