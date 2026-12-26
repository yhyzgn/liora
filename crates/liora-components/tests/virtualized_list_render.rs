use gpui::{
    Context, Entity, IntoElement, Render, TestAppContext, VisualTestContext, Window, div,
    prelude::*, px,
};
use liora_components::{VirtualizedList, init_liora};
use std::error::Error;

struct VirtualizedListHost(Entity<VirtualizedList>);

impl Render for VirtualizedListHost {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(self.0.clone())
    }
}

fn draw(window: &mut VisualTestContext) {
    window.update(|window, cx| window.draw(cx).clear(cx));
}

fn row_bounds(
    window: &mut VisualTestContext,
    index: usize,
) -> Result<Option<gpui::Bounds<gpui::Pixels>>, Box<dyn Error>> {
    let selector = match index {
        0 => "virtualized-row-0",
        3 => "virtualized-row-3",
        10 => "virtualized-row-10",
        13 => "virtualized-row-13",
        _ => {
            return Err(
                std::io::Error::other(format!("unsupported test row selector {index}")).into(),
            );
        }
    };
    Ok(window.debug_bounds(selector))
}

#[test]
fn public_list_renders_only_viewport_rows_and_updates_after_scroll() -> Result<(), Box<dyn Error>> {
    let mut app = TestAppContext::single();
    app.update(init_liora);

    let list = app.update(|cx| {
        VirtualizedList::entity(20, cx, |index, _, _| {
            div()
                .debug_selector(move || format!("virtualized-row-{index}"))
                .h(px(24.0))
                .into_any_element()
        })
    });
    list.update(&mut app, |list, _| {
        list.set_height(Some(px(96.0)));
        list.set_overdraw(px(0.0));
        list.measure_all_items_for_scrollbar();
    });

    let window_handle = app.add_window(|_, _| VirtualizedListHost(list.clone()));
    let mut window = VisualTestContext::from_window(window_handle.into(), &app);
    draw(&mut window);

    assert!(row_bounds(&mut window, 0)?.is_some());
    assert!(row_bounds(&mut window, 3)?.is_some());
    assert!(row_bounds(&mut window, 10)?.is_none());

    window.simulate_event(gpui::ScrollEvent {
        position: gpui::point(px(20.0), px(40.0)),
        delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.0), px(-240.0))),
        modifiers: Default::default(),
        touch_phase: gpui::TouchPhase::Moved,
        source: gpui::ScrollSource::Pointer,
    });
    draw(&mut window);

    assert!(row_bounds(&mut window, 0)?.is_none());
    assert!(row_bounds(&mut window, 10)?.is_some());

    app.quit();
    Ok(())
}
