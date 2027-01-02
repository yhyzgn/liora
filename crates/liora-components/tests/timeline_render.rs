use gpui::{
    Context, IntoElement, Render, TestAppContext, VisualTestContext, Window, div, prelude::*, px,
    rgb,
};
use liora_components::{Timeline, TimelineItem, TimelineMode, init_liora};
use std::error::Error;

type TestResult = Result<(), Box<dyn Error>>;

struct TimelineSurface {
    mode: TimelineMode,
    reverse: bool,
}

impl Render for TimelineSurface {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(400.)).child(
            Timeline::new()
                .mode(self.mode)
                .reverse(self.reverse)
                .item(
                    TimelineItem::new().color(rgb(0xd94774).into()).content(
                        div()
                            .debug_selector(|| "timeline-item-0".into())
                            .w(px(120.))
                            .h(px(24.)),
                    ),
                )
                .item(
                    TimelineItem::new().color(rgb(0x2476b8).into()).content(
                        div()
                            .debug_selector(|| "timeline-item-1".into())
                            .w(px(120.))
                            .h(px(24.)),
                    ),
                )
                .item(
                    TimelineItem::new().color(rgb(0x25834c).into()).content(
                        div()
                            .debug_selector(|| "timeline-item-2".into())
                            .w(px(120.))
                            .h(px(24.)),
                    ),
                ),
        )
    }
}

fn draw(window: &mut VisualTestContext) {
    window.update(|window, cx| {
        window.refresh();
        window.draw(cx);
    });
}

fn marker_bounds(
    window: &mut VisualTestContext,
    color: gpui::Hsla,
) -> Result<gpui::Bounds<gpui::ScaledPixels>, Box<dyn Error>> {
    let scale = window.update(|window, _| window.scale_factor());
    window
        .update(|window, _| {
            window
                .painted_quads()
                .iter()
                .filter(|quad| quad.background.as_solid() == Some(color))
                .map(|quad| quad.bounds)
                .find(|bounds| {
                    bounds.size.width == px(12.).scale(scale)
                        && bounds.size.height == px(12.).scale(scale)
                })
        })
        .ok_or_else(|| std::io::Error::other("Timeline marker paint missing").into())
}

fn assert_mode(mode: TimelineMode, expected_right: &[bool]) -> TestResult {
    let mut app = TestAppContext::single();
    app.update(init_liora);
    let handle = app.add_window(|_, _| TimelineSurface {
        mode,
        reverse: false,
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    draw(&mut window);

    let markers = [
        marker_bounds(&mut window, rgb(0xd94774).into())?,
        marker_bounds(&mut window, rgb(0x2476b8).into())?,
        marker_bounds(&mut window, rgb(0x25834c).into())?,
    ];
    for (index, (&marker, &right)) in markers.iter().zip(expected_right).enumerate() {
        let selector = ["timeline-item-0", "timeline-item-1", "timeline-item-2"][index];
        let scale = window.update(|window, _| window.scale_factor());
        let content = window
            .debug_bounds(selector)
            .ok_or_else(|| format!("Timeline content bounds missing for item {index}"))?
            .scale(scale);
        if right {
            assert!(
                marker.left() > content.right(),
                "item {index} marker should be right of content"
            );
        } else {
            assert!(
                marker.right() < content.left(),
                "item {index} marker should be left of content"
            );
        }
    }
    app.quit();
    Ok(())
}

#[test]
fn timeline_mode_places_axis_left_right_and_alternates() -> TestResult {
    assert_mode(TimelineMode::Left, &[false, false, false])?;
    assert_mode(TimelineMode::Right, &[true, true, true])?;
    assert_mode(TimelineMode::Alternate, &[false, true, false])
}

#[test]
fn timeline_alternate_mode_aligns_all_markers_on_one_center_axis() -> TestResult {
    let mut app = TestAppContext::single();
    app.update(init_liora);
    let handle = app.add_window(|_, _| TimelineSurface {
        mode: TimelineMode::Alternate,
        reverse: false,
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    draw(&mut window);

    let markers = [
        marker_bounds(&mut window, rgb(0xd94774).into())?,
        marker_bounds(&mut window, rgb(0x2476b8).into())?,
        marker_bounds(&mut window, rgb(0x25834c).into())?,
    ];
    // Every alternating item must share the same horizontal axis center so connectors form a
    // continuous vertical spine instead of jumping between opposite edges.
    assert_eq!(markers[0].left(), markers[1].left());
    assert_eq!(markers[1].left(), markers[2].left());
    app.quit();
    Ok(())
}

#[test]
fn appending_extends_the_previous_tail_without_moving_the_reading_position() -> TestResult {
    struct Feed {
        count: usize,
        scroll: gpui::ScrollHandle,
    }
    impl Render for Feed {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let mut timeline = Timeline::new();
            for index in 0..self.count {
                timeline = timeline.item(
                    TimelineItem::new().content(
                        div()
                            .h(px(24.))
                            .debug_selector(move || format!("event-{index}")),
                    ),
                );
            }
            div()
                .id("timeline-viewport")
                .w(px(300.))
                .h(px(144.))
                .overflow_y_scroll()
                .track_scroll(&self.scroll)
                .child(timeline)
        }
    }
    let mut app = TestAppContext::single();
    app.update(init_liora);
    let scroll = gpui::ScrollHandle::new();
    let handle = app.add_window(|_, _| Feed {
        count: 4,
        scroll: scroll.clone(),
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    draw(&mut window);
    // Start at the old end, then leave the appended event below the viewport.
    let offset = gpui::point(px(0.), px(-24.));
    scroll.set_offset(offset);
    draw(&mut window);
    let tail = window.debug_bounds("event-3").ok_or("missing tail")?;
    let has_connector = |window: &mut VisualTestContext, row: gpui::Bounds<gpui::Pixels>| {
        window.update(|window, _| {
            let scale = window.scale_factor();
            let top = (row.top() + px(16.)).scale(scale);
            window.painted_quads().iter().any(|quad| {
                quad.bounds.size.width == px(2.).scale(scale)
                    && quad.bounds.top() == top
                    && quad.bounds.bottom() == (row.top() + px(48.)).scale(scale)
            })
        })
    };
    assert!(!has_connector(&mut window, tail));
    handle.update(&mut window, |feed, _, cx| {
        feed.count += 1;
        cx.notify();
    })?;
    draw(&mut window);
    assert_eq!(scroll.offset(), offset);
    assert_eq!(window.debug_bounds("event-3"), Some(tail));
    assert!(has_connector(&mut window, tail));
    scroll.set_offset(gpui::point(px(0.), -scroll.max_offset().y));
    draw(&mut window);
    let last = window
        .debug_bounds("event-4")
        .ok_or("missing appended item")?;
    assert_eq!(last, tail);
    assert!(!has_connector(&mut window, last));
    app.quit();
    Ok(())
}

#[test]
fn timeline_reverse_updates_retained_event_order_and_restores_it() -> TestResult {
    let mut app = TestAppContext::single();
    app.update(init_liora);
    let handle = app.add_window(|_, _| TimelineSurface {
        mode: TimelineMode::Alternate,
        reverse: false,
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    for reverse in [false, true, false] {
        handle.update(&mut window, |view, _, cx| {
            view.reverse = reverse;
            cx.notify();
        })?;
        draw(&mut window);
        let bounds = ["timeline-item-0", "timeline-item-1", "timeline-item-2"]
            .map(|selector| window.debug_bounds(selector));
        let [Some(first), Some(second), Some(third)] = bounds else {
            return Err("Timeline caller content bounds are missing".into());
        };
        let ordered = if reverse {
            [third, second, first]
        } else {
            [first, second, third]
        };
        assert!(
            ordered[0].top() < ordered[1].top() && ordered[1].top() < ordered[2].top(),
            "reverse={reverse}: caller event order {ordered:?}"
        );
    }
    app.quit();
    Ok(())
}
