use super::*;
use crate::Button;
use gpui::{
    Context, KeyDownEvent, KeyUpEvent, Keystroke, MouseButton, MouseDownEvent, MouseUpEvent,
    Render, TestAppContext, VisualTestContext, size,
};
use std::{cell::Cell, error::Error, rc::Rc};

struct Surface {
    description: &'static str,
    image_variant: bool,
    activations: Rc<Cell<usize>>,
}

impl Render for Surface {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let activations = self.activations.clone();
        let (width, height, image_selector) = if self.image_variant {
            (120., 100., "empty-illustration-next")
        } else {
            (80., 60., "empty-illustration")
        };
        Empty::new()
            .description(self.description)
            .image(
                div()
                    .w(px(width))
                    .h(px(height))
                    .debug_selector(move || image_selector.into()),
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
fn custom_illustration_replacement_retires_the_previous_element() -> Result<(), Box<dyn Error>> {
    let mut app = TestAppContext::single();
    app.update(crate::init_liora);
    let activations = Rc::new(Cell::new(0));
    let recorded = activations.clone();
    let handle = app.open_window(size(px(600.), px(500.)), move |_, _| Surface {
        description: "No results",
        image_variant: false,
        activations: recorded,
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, cx| window.draw(cx));
    let before = window
        .debug_bounds("empty-illustration")
        .ok_or("initial image missing")?;
    assert_eq!(before.size, size(px(80.), px(60.)));
    assert!(window.debug_bounds("empty-illustration-next").is_none());

    handle.update(&mut app, |surface, _, cx| {
        surface.image_variant = true;
        cx.notify();
    })?;
    window.update(|window, cx| window.draw(cx));
    assert!(window.debug_bounds("empty-illustration").is_none());
    let after = window
        .debug_bounds("empty-illustration-next")
        .ok_or("replacement image missing")?;
    assert_eq!(after.size, size(px(120.), px(100.)));
    assert_eq!(after.center(), before.center());
    let action = window
        .debug_bounds("empty-retry")
        .ok_or("footer missing after image replacement")?;
    assert!(action.top() > after.bottom());
    assert_eq!(activations.get(), 0);
    window.simulate_click(action.center(), gpui::Modifiers::none());
    assert_eq!(activations.get(), 1);
    app.quit();
    Ok(())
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
        image_variant: false,
        activations: recorded,
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, cx| {
        window.draw(cx);
        window.focus_next(cx);
        window.draw(cx);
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
    window.update(|window, cx| window.draw(cx));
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
    window.update(|window, cx| window.draw(cx));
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

#[gpui::test]
fn narrow_default_fits_above_the_action_and_unmounts_the_footer(cx: &mut TestAppContext) {
    struct Search(bool, Rc<Cell<usize>>);
    impl Render for Search {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let built = self.1.clone();
            // The host owns the search results. Only mount the entire empty branch
            // when it is needed, even while the surrounding view keeps updating.
            div().w(px(156.)).when(self.0, |s| {
                s.child(
                    Empty::new()
                        .description("没有匹配的文档，请修改筛选条件再试。")
                        .extra(move |_, _| {
                            built.set(built.get() + 1);
                            Button::new("清除筛选")
                                .id("reset-filter")
                                .into_any_element()
                        }),
                )
            })
        }
    }

    cx.update(crate::init_liora);
    let builds = Rc::new(Cell::new(0));
    let handle = cx.open_window(size(px(400.), px(500.)), |_, _| {
        Search(true, builds.clone())
    });
    let mut visual = VisualTestContext::from_window(handle.into(), cx);
    visual.update(|window, cx| window.draw(cx));
    let action = visual.debug_bounds("reset-filter").unwrap();
    assert!(action.bottom() <= px(216.), "{action:?}");
    assert_eq!(action.center().x, px(78.));
    let before = builds.get();
    assert!(before > 0);
    handle
        .update(cx, |host, _, cx| {
            host.0 = false;
            cx.notify();
        })
        .unwrap();
    for _ in 0..100 {
        visual.update(|window, cx| {
            window.refresh();
            window.draw(cx);
        });
    }
    assert_eq!(builds.get(), before);
    assert!(visual.debug_bounds("reset-filter").is_none());
}
