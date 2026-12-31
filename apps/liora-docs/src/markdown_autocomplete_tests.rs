use super::*;
use gpui::{Bounds, Focusable, Pixels, TestAppContext, VisualTestContext};
use std::{cell::Cell, rc::Rc};

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

struct Page {
    host: Entity<LiveDemoHost>,
    clicks: Rc<Cell<usize>>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let clicks = self.clicks.clone();
        AppWindowFrame::new(
            "Autocomplete custom caller",
            div()
                .relative()
                .size_full()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(self.host.clone())
                        .child(div().h(px(300.0)))
                        .child(
                            div()
                                .debug_selector(|| "autocomplete-custom-neighbor".to_string())
                                .child(
                                    Button::new("Neighbor")
                                        .on_click(move |_, _, _| clicks.set(clicks.get() + 1)),
                                ),
                        ),
                )
                .child(PortalLayer),
        )
        .mode(liora_components::WindowFrameMode::System)
    }
}

fn draw(window: &mut VisualTestContext) {
    // Focus changes schedule the passive portal for the next frame. Flush that
    // frame before inspecting suggestions, including after dismissal.
    window.update(|window, cx| {
        window.refresh();
        window.draw(cx);
        window.run_next_frame_callbacks(cx);
        window.refresh();
        window.draw(cx);
    });
}

fn popup(window: &mut VisualTestContext) -> Option<Bounds<Pixels>> {
    window.update(|window, cx| {
        let color = cx.global::<Config>().theme.neutral.card;
        let scale = window.scale_factor();
        let mut panels = window
            .painted_quads()
            .into_iter()
            .filter(|quad| {
                quad.background.as_solid() == Some(color)
                    && (quad.bounds.size.width.0 / scale - 320.0).abs() < 1.0
                    && quad.bounds.size.height.0 / scale > 50.0
                    && quad.bounds.size.height.0 / scale < 238.0
            })
            .map(|quad| {
                Bounds::new(
                    gpui::point(
                        px(quad.bounds.left().0 / scale),
                        px(quad.bounds.top().0 / scale),
                    ),
                    gpui::size(
                        px(quad.bounds.size.width.0 / scale),
                        px(quad.bounds.size.height.0 / scale),
                    ),
                )
            })
            .collect::<Vec<_>>();
        // A rounded suggestion panel uses multiple masked primitives.
        panels.dedup();
        assert!(
            panels.len() <= 1,
            "ambiguous custom suggestion panel: {panels:?}"
        );
        panels.first().copied()
    })
}

#[test]
fn registered_docs_custom_autocomplete_retains_opt_out_popup_and_commits_route_value() -> TestResult
{
    let mut app = TestAppContext::single();
    app.update(liora_components::init_liora);
    let document = MarkdownDocument::parse(AUTOCOMPLETE_DOC);
    assert!(document.blocks().iter().any(|block| matches!(block, Block::LiveDemo { component } if component.as_ref() == "AutocompleteCustom")));
    let page = app.new(|cx| DocsPageView::new(AUTOCOMPLETE_DOC, cx));
    let host = page.read_with(&app, |page, cx| {
        page.live_demos
            .iter()
            .find(|host| host.read(cx).component.as_ref() == "AutocompleteCustom")
            .expect("registered retained custom Autocomplete host")
            .clone()
    });
    let control = host.read_with(&app, |host, cx| host.demo.read(cx).autocompletes[0].clone());
    let focus = control.read_with(&app, |control, cx| control.focus_handle(cx));
    let clicks = Rc::new(Cell::new(0));
    let handle = app.add_window({
        let clicks = clicks.clone();
        move |_, _| Page { host, clicks }
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    window.simulate_resize(gpui::size(px(700.0), px(650.0)));
    window.update(|window, _| window.activate_window());
    window.run_until_parked();
    draw(&mut window);
    window.update(|window, cx| focus.focus(window, cx));
    window.run_until_parked();
    draw(&mut window);
    let initial = popup(&mut window).ok_or("authored custom suggestions did not open")?;
    window.simulate_keystrokes("escape");
    draw(&mut window);
    assert_eq!(
        popup(&mut window),
        Some(initial),
        "the actual caller opts out of Escape dismissal"
    );
    let neighbor = window
        .debug_bounds("autocomplete-custom-neighbor")
        .ok_or("measured adjacent Button")?;
    assert!(!initial.contains(&neighbor.center()));
    window.simulate_click(neighbor.center(), gpui::Modifiers::none());
    draw(&mut window);
    assert_eq!(
        clicks.get(),
        1,
        "the retained passive popup must not swallow the neighboring click"
    );
    assert_eq!(
        popup(&mut window),
        Some(initial),
        "the actual caller opts out of outside-click dismissal"
    );
    assert_eq!(
        control
            .read_with(&app, |control, cx| control.value(cx))
            .as_ref(),
        ""
    );
    window.update(|window, cx| focus.focus(window, cx));
    draw(&mut window);
    for key in ["down", "down", "enter"] {
        window.simulate_keystrokes(key);
        draw(&mut window);
    }
    assert_eq!(
        control
            .read_with(&app, |control, cx| control.value(cx))
            .as_ref(),
        "/settings",
        "commit the authored route value, not its Settings display label"
    );
    assert!(
        popup(&mut window).is_none(),
        "selection must dismiss even when automatic dismissal is disabled"
    );
    assert_eq!(clicks.get(), 1);
    app.quit();
    Ok(())
}
