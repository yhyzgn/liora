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
    window.update(|window, cx| window.draw(cx));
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

#[test]
fn large_list_jumps_and_insertions_keep_the_same_visible_source_row() -> Result<(), Box<dyn Error>>
{
    use std::{cell::Cell, rc::Rc};

    for count in [1_000, 10_000, 100_000] {
        let mut app = TestAppContext::single();
        app.update(init_liora);
        let builds = Rc::new(Cell::new(0));
        let prefix = Rc::new(Cell::new(0));
        let list = app.update(|cx| {
            let builds = builds.clone();
            let prefix = prefix.clone();
            VirtualizedList::entity(count, cx, move |index, _, _| {
                builds.set(builds.get() + 1);
                let source_visible = index == count / 2 + prefix.get();
                div()
                    .h(px(22.))
                    .w(px(60.))
                    .when(source_visible, |row| {
                        row.debug_selector(|| "visible-source".into())
                    })
                    .into_any_element()
            })
        });
        let state = list.update(&mut app, |list, _| {
            list.set_height(Some(px(96.)));
            list.set_overdraw(px(48.));
            list.list_state()
        });
        let handle = app.add_window(|_, _| VirtualizedListHost(list.clone()));
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        let check_frame = |window: &mut VisualTestContext| {
            builds.set(0);
            window.update(|window, cx| {
                window.refresh();
                window.draw(cx);
            });
            // Up to five visible rows and two rows of overdraw on either side.
            assert!(
                (4..=10).contains(&builds.get()),
                "{count} rows built {} items",
                builds.get()
            );
        };
        check_frame(&mut window);
        for index in [count / 2, count - 100, 5, count / 2] {
            let offset = gpui::ListOffset {
                item_ix: index,
                offset_in_item: px(7.),
            };
            state.scroll_to(offset);
            check_frame(&mut window);
            assert_eq!(state.logical_scroll_top(), offset);
        }
        let before = window
            .debug_bounds("visible-source")
            .ok_or("missing visible source")?;
        let top = state.logical_scroll_top();
        list.update(&mut app, |list, cx| {
            list.set_item_count(count + 10);
            cx.notify();
        });
        check_frame(&mut window);
        assert_eq!(state.logical_scroll_top(), top);
        assert_eq!(window.debug_bounds("visible-source"), Some(before));

        // The host knows where it inserted data. A count alone only describes a tail resize.
        prefix.set(13);
        list.update(&mut app, |list, cx| {
            list.set_item_count(count + 10 + prefix.get());
            state.scroll_to(gpui::ListOffset {
                item_ix: top.item_ix + prefix.get(),
                ..top
            });
            cx.notify();
        });
        check_frame(&mut window);
        assert_eq!(window.debug_bounds("visible-source"), Some(before));
        app.quit();
    }
    Ok(())
}
