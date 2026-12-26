use gpui::{
    Background, Bounds, Context, Render, TestAppContext, VisualTestContext, Window, canvas, div,
    fill, point, prelude::*, px, size,
};
use liora_components::{
    ChartBoundsTracker, ChartOptions, ChartPadding, ChartPoint, ChartSeries, ScaleLinear,
    ScalePoint, format_hit_tooltip, init_liora, nearest_cartesian_hit_point, normalized_domain,
};
use std::{cell::Cell, error::Error, rc::Rc};

type TestResult = Result<(), Box<dyn Error>>;

const CHART_BOUNDS_FIXTURE: &str = "chart-bounds-fixture";

struct BoundsFixture {
    bounds: Rc<Cell<Bounds<gpui::Pixels>>>,
    series: Vec<ChartSeries>,
    options: ChartOptions,
}

impl Render for BoundsFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let bounds = self.bounds.clone();
        let series = self.series[0].clone();
        let options = self.options.clone();
        div()
            .size_full()
            .pt(px(24.0))
            .pl(px(16.0))
            .pr(px(20.0))
            .child(
                div()
                    .debug_selector(|| CHART_BOUNDS_FIXTURE.to_string())
                    .w_full()
                    .h(px(180.0))
                    .child(ChartBoundsTracker::new(
                        canvas(
                            |_, _, _| (),
                            move |bounds, _, window, _cx| {
                                let padding = options.padding;
                                let left = bounds.left() + padding.left;
                                let top = bounds.top() + padding.top;
                                let width =
                                    (bounds.size.width - padding.left - padding.right).max(px(1.0));
                                let height = (bounds.size.height - padding.top - padding.bottom)
                                    .max(px(1.0));
                                let domain = normalized_domain(
                                    options.y_domain,
                                    std::slice::from_ref(&series),
                                );
                                let x = ScalePoint::from_len(
                                    series.points.len(),
                                    (0.0, width.as_f32()),
                                );
                                let y = ScaleLinear::new(domain, (height.as_f32(), 0.0));
                                let point_index = 1;
                                let Some(x_pos) = x.tick_index(point_index) else {
                                    return;
                                };
                                let y_pos = y.tick(series.points[point_index].value);
                                let color = series.resolved_stroke_color(gpui::blue());
                                window.paint_quad(fill(
                                    Bounds::new(
                                        point(
                                            left + px(x_pos) - px(3.0),
                                            top + px(y_pos) - px(3.0),
                                        ),
                                        size(px(6.0), px(6.0)),
                                    ),
                                    Background::from(color),
                                ));
                            },
                        )
                        .size_full(),
                        bounds,
                    )),
            )
    }
}

fn marker_center(bounds: Bounds<gpui::Pixels>, options: &ChartOptions) -> (f32, f32) {
    let plot_left = bounds.left().as_f32() + options.padding.left.as_f32();
    let plot_top = bounds.top().as_f32() + options.padding.top.as_f32();
    let plot_width =
        bounds.size.width.as_f32() - options.padding.left.as_f32() - options.padding.right.as_f32();
    let plot_height = bounds.size.height.as_f32()
        - options.padding.top.as_f32()
        - options.padding.bottom.as_f32();
    let x = plot_width / 2.0;
    let y = plot_height * (1.0 - 0.75);
    (plot_left + x, plot_top + y)
}

fn assert_marker_paint(
    window: &mut VisualTestContext,
    bounds: Bounds<gpui::Pixels>,
    options: &ChartOptions,
) -> TestResult {
    let (expected_x, expected_y) = marker_center(bounds, options);
    let scale = window.update(|window, _| window.scale_factor());
    let quads = window.update(|window, _| {
        window
            .painted_quads()
            .into_iter()
            .filter(|quad| quad.background.as_solid() == Some(gpui::red()))
            .map(|quad| quad.bounds)
            .collect::<Vec<_>>()
    });
    assert_eq!(quads.len(), 1, "expected one painted marker quad");
    let quad = quads[0];
    let left = quad.left().0 / scale;
    let right = quad.right().0 / scale;
    let top = quad.top().0 / scale;
    let bottom = quad.bottom().0 / scale;
    let center_x = (left + right) / 2.0;
    let center_y = (top + bottom) / 2.0;
    assert!(
        (center_x - expected_x).abs() <= 0.75,
        "marker x: expected {expected_x}, got {center_x}"
    );
    assert!(
        (center_y - expected_y).abs() <= 0.75,
        "marker y: expected {expected_y}, got {center_y}"
    );
    assert!(
        ((right - left) - 6.0).abs() <= 0.75 && ((bottom - top) - 6.0).abs() <= 0.75,
        "marker size: expected 6x6, got {}x{}",
        right - left,
        bottom - top
    );
    Ok(())
}

#[test]
fn chart_bounds_tracker_measures_repaints_and_maps_shared_hit_geometry() -> TestResult {
    let mut app = TestAppContext::single();
    app.update(init_liora);
    app.update(|cx| cx.set_reduce_motion(true));

    let bounds = Rc::new(Cell::new(Bounds::default()));
    let options = ChartOptions {
        id: "shared-chart-bounds".into(),
        height: px(180.0),
        padding: ChartPadding {
            top: px(12.0),
            right: px(20.0),
            bottom: px(28.0),
            left: px(36.0),
        },
        y_domain: Some((0.0, 100.0)),
        y_format: Some(|value| format!("{value:.1}%").into()),
        ..ChartOptions::default()
    };
    let series = vec![
        ChartSeries::new(
            "CPU",
            [
                ChartPoint::new("A", 10.0),
                ChartPoint::new("B", 75.0),
                ChartPoint::new("C", 40.0),
            ],
        )
        .stroke_color(gpui::red()),
    ];
    let handle = app.add_window(|_, _| BoundsFixture {
        bounds: bounds.clone(),
        series: series.clone(),
        options: options.clone(),
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);

    window.simulate_resize(size(px(640.0), px(420.0)));
    window.update(|window, cx| {
        window.draw(cx).clear(cx);
    });

    let fixture_bounds = window
        .debug_bounds(CHART_BOUNDS_FIXTURE)
        .ok_or("chart bounds fixture did not paint")?;
    let tracked_bounds = bounds.get();
    assert_eq!(tracked_bounds, fixture_bounds);
    assert_marker_paint(&mut window, tracked_bounds, &options)?;

    let plot_width = tracked_bounds.size.width.as_f32()
        - options.padding.left.as_f32()
        - options.padding.right.as_f32();
    let plot_height = tracked_bounds.size.height.as_f32()
        - options.padding.top.as_f32()
        - options.padding.bottom.as_f32();
    let domain = normalized_domain(options.y_domain, &series);
    let hit = nearest_cartesian_hit_point(
        &series,
        domain,
        plot_width,
        plot_height,
        plot_width / 2.0,
        plot_height * 0.25,
        options.tooltip_hit_radius.as_f32(),
    )
    .ok_or("shared chart hit test did not find the painted point")?;
    assert_eq!(hit.series_index, 0);
    assert_eq!(hit.point_index, 1);
    assert_eq!(hit.series_name, "CPU");
    assert_eq!(hit.label, "B");
    assert_eq!(hit.value, 75.0);
    assert!((hit.x - plot_width / 2.0).abs() <= f32::EPSILON);
    assert!((hit.y - plot_height * 0.25).abs() <= f32::EPSILON);
    assert_eq!(format_hit_tooltip(&hit, options.y_format), "CPU · B: 75.0%");

    window.simulate_resize(size(px(720.0), px(420.0)));
    window.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    let resized_fixture = window
        .debug_bounds(CHART_BOUNDS_FIXTURE)
        .ok_or("resized chart bounds fixture did not paint")?;
    let resized_bounds = bounds.get();
    assert_eq!(resized_bounds, resized_fixture);
    assert!(
        resized_bounds.size.width > tracked_bounds.size.width,
        "tracked width {}, resized width {}",
        tracked_bounds.size.width,
        resized_bounds.size.width
    );
    assert_eq!(resized_bounds.size.height, tracked_bounds.size.height);
    assert_marker_paint(&mut window, resized_bounds, &options)?;
    Ok(())
}
