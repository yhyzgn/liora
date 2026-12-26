use gpui::{Modifiers, TestAppContext, VisualTestContext, div, prelude::*, px, size};
use liora_components::{Watermark, init_liora};
use std::rc::Rc;
use std::{cell::Cell, error::Error};

struct WatermarkHost {
    clicks: Rc<Cell<usize>>,
}

impl gpui::Render for WatermarkHost {
    fn render(
        &mut self,
        _window: &mut gpui::Window,
        _cx: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        let clicks = self.clicks.clone();
        Watermark::new(
            div()
                .id("watermark-action")
                .debug_selector(|| "watermark-action".into())
                .w(px(240.0))
                .h(px(100.0))
                .on_mouse_down(gpui::MouseButton::Left, move |_, _, _| {
                    clicks.set(clicks.get() + 1);
                }),
            "LIORA CONFIDENTIAL",
        )
        .id("watermark-behavior")
        .density(2, 2)
        .gap(px(16.0), px(16.0))
    }
}

fn draw(window: &mut VisualTestContext) {
    window.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
}

#[test]
fn watermark_allows_pointer_events_to_reach_public_content() -> Result<(), Box<dyn Error>> {
    let mut app = TestAppContext::single();
    app.update(init_liora);
    let clicks = Rc::new(Cell::new(0));
    let clicks_for_host = clicks.clone();
    let handle = app.open_window(size(px(360.0), px(180.0)), move |_, _| WatermarkHost {
        clicks: clicks_for_host,
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);

    draw(&mut window);
    let action = window
        .debug_bounds("watermark-action")
        .ok_or_else(|| std::io::Error::other("watermark content should be laid out"))?;
    window.simulate_click(action.center(), Modifiers::none());

    assert_eq!(clicks.get(), 1);
    app.quit();
    Ok(())
}
