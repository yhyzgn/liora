use super::*;
use gpui::{Bounds, Modifiers, Pixels, TestAppContext, VisualTestContext, point, px, size};
use liora_components::{AppWindowFrame, WindowFrameMode};

struct Page(AnyView);

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        AppWindowFrame::new("Backtop caller", self.0.clone()).mode(WindowFrameMode::System)
    }
}

fn buttons(window: &mut VisualTestContext) -> Vec<Bounds<Pixels>> {
    // Visibility is discovered in paint and exposed by the requested follow-up frame.
    window.update(|window, cx| {
        window.refresh();
        window.draw(cx);
        window.run_next_frame_callbacks(cx);
        window.draw(cx);
        let scale = window.scale_factor();
        let mut bounds: Vec<_> = window
            .painted_quads()
            .into_iter()
            .filter(|quad| {
                quad.bounds.size == size(px(40.0).scale(scale), px(40.0).scale(scale))
                    && quad.border_widths.top > px(0.0).scale(scale)
            })
            .map(|quad| Bounds {
                origin: point(
                    px(quad.bounds.left().0 / scale),
                    px(quad.bounds.top().0 / scale),
                ),
                size: size(px(40.0), px(40.0)),
            })
            .collect();
        bounds.sort_by(|a, b| f32::from(a.left()).total_cmp(&f32::from(b.left())));
        // A rounded button can span several masked edge strips.
        bounds.dedup();
        bounds
    })
}

#[test]
fn real_backtop_factory_pointer_returns_both_shared_snippets_to_top()
-> Result<(), Box<dyn std::error::Error>> {
    let mut app = TestAppContext::single();
    app.update(liora_components::init_liora);
    app.update(|cx| cx.set_reduce_motion(true));
    let handle = app.open_window(size(px(1000.0), px(900.0)), |_, cx| Page(render(cx)));
    let demo = handle
        .update(&mut app, |page, _, _| {
            page.0.clone().downcast::<BacktopDemo>()
        })?
        .map_err(|_| "Gallery did not mount BacktopDemo")?;
    let scroll = demo.read_with(&app, |demo, _| demo.scroll_handle.clone());
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    assert!(buttons(&mut window).is_empty());

    scroll.set_offset(point(px(0.0), px(-99.0)));
    assert!(buttons(&mut window).is_empty());
    scroll.set_offset(point(px(0.0), px(-100.0)));
    let primary = buttons(&mut window);
    assert_eq!(
        primary.len(),
        1,
        "only the basic snippet has a 100px threshold"
    );
    window.simulate_click(primary[0].center(), Modifiers::none());
    assert_eq!(scroll.offset(), point(px(0.0), px(0.0)));
    assert!(buttons(&mut window).is_empty());

    for index in [0, 1] {
        scroll.set_offset(point(px(0.0), px(-200.0)));
        let visible = buttons(&mut window);
        assert_eq!(
            visible.len(),
            2,
            "both retained snippet instances must paint"
        );
        assert_eq!(visible[1].left() - visible[0].left(), px(60.0));
        assert_eq!(visible[0].top(), visible[1].top());
        assert!(!visible[0].intersects(&visible[1]));
        window.simulate_click(visible[index].center(), Modifiers::none());
        assert_eq!(scroll.offset(), point(px(0.0), px(0.0)));
        assert!(buttons(&mut window).is_empty());
        scroll.set_offset(point(px(0.0), px(-50.0)));
        assert!(buttons(&mut window).is_empty());
        window.simulate_click(visible[index].center(), Modifiers::none());
        assert_eq!(scroll.offset().y, px(-50.0), "retired hitbox must be inert");
    }
    app.quit();
    Ok(())
}
