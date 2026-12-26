use gpui::{
    AnyElement, Background, Bounds, Context, Hsla, IntoElement, Modifiers, Pixels, Point, Render,
    TestAppContext, VisualTestContext, Window, WindowHandle, div, point, prelude::*, px, size,
};
use liora_components::{
    AreaChart, BarChart, CandlestickChart, CandlestickPoint, ChartOptions, ChartPoint, ChartSeries,
    PieChart, PortalLayer, ScaleLinear, ScalePoint, Sparkline, area_path, collect_labels,
    finite_line_points, init_liora, normalized_domain,
};
use liora_core::{ActiveTooltip, render_active_tooltip_in_window};
use std::error::Error;

type TestResult = Result<(), Box<dyn Error>>;

#[derive(Clone, Copy)]
enum ChartKind {
    Area,
    Bar,
    Candlestick,
    Pie,
    Sparkline { falling: bool, marker: bool },
}

struct ChartFixture(ChartKind);

fn sparse_series() -> ChartSeries {
    ChartSeries::new(
        "Visitors",
        [
            ChartPoint::new("Mon", 20.0),
            ChartPoint::new("Missing", f64::NAN),
            ChartPoint::new("Wed", 80.0),
            ChartPoint::new("Thu", 30.0),
        ],
    )
}

impl Render for ChartFixture {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        render_active_tooltip_in_window(window, cx);
        let chart: AnyElement = match self.0 {
            ChartKind::Area => AreaChart::new([sparse_series()])
                .id("behavior-area")
                .height(px(240.0))
                .y_domain(0.0, 100.0)
                .show_axis(false)
                .show_grid(false)
                .show_legend(false)
                .show_value_labels(false)
                .into_any_element(),
            ChartKind::Bar => BarChart::new([ChartSeries::new(
                "Profit",
                [
                    ChartPoint::new("Gain", 30.0),
                    ChartPoint::new("Loss", -20.0),
                ],
            )
            .color(gpui::red())])
            .id("behavior-bar")
            .height(px(240.0))
            .y_domain(-40.0, 40.0)
            .show_axis(false)
            .show_grid(false)
            .show_legend(false)
            .show_value_labels(false)
            .bar_radius(px(0.0))
            .into_any_element(),
            ChartKind::Candlestick => CandlestickChart::new([
                CandlestickPoint::new("Up", 20.0, 90.0, 10.0, 70.0).volume(123.0),
                CandlestickPoint::new("Invalid", 50.0, 40.0, 60.0, 70.0),
                CandlestickPoint::new("Down", 80.0, 95.0, 15.0, 40.0),
            ])
            .id("behavior-candle")
            .height(px(240.0))
            .y_domain(0.0, 100.0)
            .up_color(gpui::green())
            .down_color(gpui::red())
            .show_axis(false)
            .show_grid(false)
            .show_legend(false)
            .show_value_labels(false)
            .into_any_element(),
            ChartKind::Pie => PieChart::new([
                ChartSeries::new("Desktop", [ChartPoint::new("Web", 50.0)]),
                ChartSeries::new("Mobile", [ChartPoint::new("App", 50.0)]),
            ])
            .id("behavior-pie")
            .height(px(240.0))
            .show_legend(false)
            .show_value_labels(false)
            .into_any_element(),
            ChartKind::Sparkline { falling, marker } => Sparkline::new(if falling {
                [80.0, f64::NAN, 20.0, f64::NAN]
            } else {
                [10.0, f64::NAN, 80.0, f64::NAN]
            })
            .id("behavior-sparkline")
            .width(px(220.0))
            .height(px(64.0))
            .y_domain(0.0, 100.0)
            .trend_colors(gpui::blue(), gpui::red())
            .show_last_point(marker)
            .into_any_element(),
        };
        div()
            .relative()
            .size_full()
            .child(
                div()
                    .w(px(640.0))
                    .debug_selector(|| "chart-surface".to_owned())
                    .child(chart),
            )
            .child(PortalLayer)
    }
}

fn open_chart(
    app: &mut TestAppContext,
    kind: ChartKind,
) -> (WindowHandle<ChartFixture>, VisualTestContext) {
    app.update(init_liora);
    app.update(|cx| cx.set_reduce_motion(true));
    let handle = app.open_window(size(px(640.0), px(480.0)), |_, _| ChartFixture(kind));
    let mut window = VisualTestContext::from_window(handle.into(), app);
    redraw(&mut window);
    (handle, window)
}

fn redraw(window: &mut VisualTestContext) {
    window.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
}

fn colored_quads(window: &mut VisualTestContext, color: Hsla) -> Vec<Bounds<Pixels>> {
    window.update(|window, _| {
        let scale = window.scale_factor();
        window
            .painted_quads()
            .into_iter()
            .filter(|quad| quad.background == Background::from(color))
            .map(|quad| {
                Bounds::new(
                    point(
                        px(quad.bounds.origin.x.0 / scale),
                        px(quad.bounds.origin.y.0 / scale),
                    ),
                    size(
                        px(quad.bounds.size.width.0 / scale),
                        px(quad.bounds.size.height.0 / scale),
                    ),
                )
            })
            .collect()
    })
}

fn hover_tooltip(
    window: &mut VisualTestContext,
    position: Point<Pixels>,
    id: &str,
    expected: Option<&str>,
) {
    window.simulate_mouse_move(position, None, Modifiers::default());
    redraw(window);
    let content = window.update(|_, cx| {
        cx.global::<ActiveTooltip>()
            .0
            .iter()
            .find(|tooltip| tooltip.id == id)
            .map(|tooltip| tooltip.content.clone())
    });
    assert_eq!(content.as_deref(), expected);
}

#[test]
fn area_hover_keeps_original_category_after_non_finite_gap() -> TestResult {
    let mut app = TestAppContext::single();
    let (_, mut window) = open_chart(&mut app, ChartKind::Area);
    let surface = window.debug_bounds("chart-surface").ok_or("area surface")?;
    let padding = ChartOptions::default().padding;
    // The public chart shell has a 12px inset and a 1px border on each side.
    let inset = px(13.0);
    let width = surface.size.width - inset * 2.0 - padding.left - padding.right;
    let height = px(240.0) - padding.top - padding.bottom;
    let origin = surface.origin + point(inset + padding.left, inset + padding.top);
    hover_tooltip(
        &mut window,
        origin + point(width * (2.0 / 3.0), height * 0.2),
        "behavior-area-tooltip",
        Some("Visitors · Wed: 80"),
    );
    assert!(
        window
            .debug_bounds("liora-tooltip-text:Visitors · Wed: 80")
            .is_some()
    );
    hover_tooltip(
        &mut window,
        origin + point(width / 3.0, height * 0.2),
        "behavior-area-tooltip",
        None,
    );
    app.quit();
    Ok(())
}

#[test]
fn signed_bars_paint_on_opposite_sides_of_zero_and_hover_the_painted_values() -> TestResult {
    let mut app = TestAppContext::single();
    let (_, mut window) = open_chart(&mut app, ChartKind::Bar);
    let bars = colored_quads(&mut window, gpui::red());
    let [gain, loss] = bars.as_slice() else {
        return Err(format!("expected gain and loss bars, got {bars:?}").into());
    };
    assert!(gain.left() < loss.left());
    assert!((gain.bottom() - loss.top()).as_f32().abs() < 0.01);
    assert!((gain.size.height / loss.size.height - 1.5).abs() < 0.01);
    hover_tooltip(
        &mut window,
        gain.center(),
        "behavior-bar-tooltip",
        Some("Profit · Gain: 30"),
    );
    hover_tooltip(
        &mut window,
        loss.center(),
        "behavior-bar-tooltip",
        Some("Profit · Loss: -20"),
    );
    assert!(
        window
            .debug_bounds("liora-tooltip-text:Profit · Loss: -20")
            .is_some()
    );
    hover_tooltip(
        &mut window,
        point(px(320.0), px(20.0)),
        "behavior-bar-tooltip",
        None,
    );
    app.quit();
    Ok(())
}

#[test]
fn candlesticks_paint_valid_bodies_and_hover_ohlc_and_volume() -> TestResult {
    let mut app = TestAppContext::single();
    let (_, mut window) = open_chart(&mut app, ChartKind::Candlestick);
    let up = colored_quads(&mut window, gpui::green());
    let down = colored_quads(&mut window, gpui::red());
    let ([up], [down]) = (up.as_slice(), down.as_slice()) else {
        return Err("expected one rising and one falling body after filtering invalid OHLC".into());
    };
    assert!(up.center().x < down.center().x);
    assert!((up.size.height / down.size.height - 1.25).abs() < 0.01);
    for (body, color) in [(up, gpui::green()), (down, gpui::red())] {
        let wicks = colored_quads(&mut window, color.opacity(0.78));
        let [wick] = wicks.as_slice() else {
            return Err("expected a wick for the painted candle body".into());
        };
        assert_eq!(body.center().x, wick.center().x);
        assert!(wick.top() < body.top());
        assert!(wick.bottom() > body.bottom());
    }
    hover_tooltip(
        &mut window,
        up.center(),
        "behavior-candle-tooltip",
        Some("Up\nO 20  H 90\nL 10  C 70\nVol 123"),
    );
    assert!(window.debug_bounds("liora-tooltip-text:Vol 123").is_some());
    hover_tooltip(
        &mut window,
        down.center(),
        "behavior-candle-tooltip",
        Some("Down\nO 80  H 95\nL 15  C 40"),
    );
    for selector in [
        "liora-tooltip-text:Down",
        "liora-tooltip-text:O 80  H 95",
        "liora-tooltip-text:L 15  C 40",
    ] {
        assert!(window.debug_bounds(selector).is_some());
    }
    hover_tooltip(
        &mut window,
        point(px(320.0), px(20.0)),
        "behavior-candle-tooltip",
        None,
    );
    app.quit();
    Ok(())
}

#[test]
fn pie_hover_selects_both_half_slices_and_clears_beyond_the_circle() -> TestResult {
    let mut app = TestAppContext::single();
    let (_, mut window) = open_chart(&mut app, ChartKind::Pie);
    let surface = window.debug_bounds("chart-surface").ok_or("pie surface")?;
    let center = surface.center();
    for (offset, expected) in [(40.0, "Desktop · Web: 50"), (-40.0, "Mobile · App: 50")] {
        hover_tooltip(
            &mut window,
            center + point(px(offset), px(0.0)),
            "behavior-pie-tooltip",
            Some(expected),
        );
    }
    assert!(
        window
            .debug_bounds("liora-tooltip-text:Mobile · App: 50")
            .is_some()
    );
    hover_tooltip(
        &mut window,
        center + point(px(200.0), px(0.0)),
        "behavior-pie-tooltip",
        None,
    );
    app.quit();
    Ok(())
}

#[test]
fn sparkline_marker_tracks_last_finite_sample_trend_and_visibility() -> TestResult {
    let mut app = TestAppContext::single();
    let (handle, mut window) = open_chart(
        &mut app,
        ChartKind::Sparkline {
            falling: false,
            marker: true,
        },
    );
    for (falling, color, value) in [(false, gpui::blue(), 80.0), (true, gpui::red(), 20.0)] {
        handle.update(&mut window, |fixture, _, cx| {
            fixture.0 = ChartKind::Sparkline {
                falling,
                marker: true,
            };
            cx.notify();
        })?;
        redraw(&mut window);
        let markers = colored_quads(&mut window, color);
        let [marker] = markers.as_slice() else {
            return Err(format!("expected a last-finite-sample marker, got {markers:?}").into());
        };
        let expected = point(
            px(4.0 + 212.0 * 2.0 / 3.0),
            px(4.0 + 56.0 * (1.0 - value / 100.0)),
        );
        let scale = window.update(|window, _| window.scale_factor());
        let expected = expected.map(|coordinate| px((coordinate.as_f32() * scale).round() / scale));
        assert_eq!(marker.center(), expected);
        assert_eq!(marker.size, size(px(8.0), px(8.0)));
    }
    handle.update(&mut window, |fixture, _, cx| {
        fixture.0 = ChartKind::Sparkline {
            falling: true,
            marker: false,
        };
        cx.notify();
    })?;
    redraw(&mut window);
    assert!(colored_quads(&mut window, gpui::red()).is_empty());
    assert!(colored_quads(&mut window, gpui::blue()).is_empty());
    app.quit();
    Ok(())
}

#[test]
fn public_chart_data_and_scales_tessellate_the_expected_area_across_a_gap() -> TestResult {
    let series = ChartSeries::new(
        "Ramp",
        [
            ChartPoint::new("Start", 0.0),
            ChartPoint::new("Gap", f64::NAN),
            ChartPoint::new("End", 100.0),
        ],
    );
    let labels = collect_labels(std::slice::from_ref(&series));
    let x = ScalePoint::new(labels, (0.0, 200.0));
    let domain = normalized_domain(None, std::slice::from_ref(&series));
    let y = ScaleLinear::new(domain, (100.0, 0.0));
    let points = finite_line_points(
        series
            .points
            .iter()
            .filter(|point| point.is_finite())
            .filter_map(|point| x.tick(&point.label).map(|x| (x, y.tick(point.value)))),
    );
    let path = area_path(&points, px(y.tick(0.0))).ok_or("ramp area did not tessellate")?;
    let area: f32 = path
        .vertices
        .chunks_exact(3)
        .map(|triangle| {
            let [a, b, c] =
                [&triangle[0], &triangle[1], &triangle[2]].map(|vertex| vertex.xy_position);
            ((b.x - a.x).as_f32() * (c.y - a.y).as_f32()
                - (b.y - a.y).as_f32() * (c.x - a.x).as_f32())
            .abs()
                / 2.0
        })
        .sum();
    assert!((area - 10_000.0).abs() < 0.01, "triangle area was {area}");
    assert_eq!(
        path.bounds,
        Bounds::new(point(px(0.0), px(0.0)), size(px(200.0), px(100.0)))
    );
    Ok(())
}
