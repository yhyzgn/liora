use gpui::{
    Context, IntoElement, Render, TestAppContext, VisualTestContext, Window, div, prelude::*, px,
    rgb,
};
use liora_components::{Timeline, TimelineItem, TimelineMode, init_liora};
use std::error::Error;

type TestResult = Result<(), Box<dyn Error>>;

struct TimelineSurface {
    mode: TimelineMode,
}

impl Render for TimelineSurface {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(400.)).child(
            Timeline::new()
                .mode(self.mode)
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
                ),
        )
    }
}

fn draw(window: &mut VisualTestContext) {
    window.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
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
    let handle = app.add_window(|_, _| TimelineSurface { mode });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    draw(&mut window);

    let markers = [
        marker_bounds(&mut window, rgb(0xd94774).into())?,
        marker_bounds(&mut window, rgb(0x2476b8).into())?,
    ];
    for (index, (&marker, &right)) in markers.iter().zip(expected_right).enumerate() {
        let selector = ["timeline-item-0", "timeline-item-1"][index];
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
    assert_mode(TimelineMode::Left, &[false, false])?;
    assert_mode(TimelineMode::Right, &[true, true])?;
    assert_mode(TimelineMode::Alternate, &[false, true])
}
