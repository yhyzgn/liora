use gpui::{
    Background, Bounds, Context, Hsla, Modifiers, Point, Render, ScaledPixels, SharedString,
    TestAppContext, VisualTestContext, Window, div, point, prelude::*, px, size,
};
use liora_components::{CandlestickChart, CandlestickPoint, ChartOptions, PortalLayer, init_liora};
use liora_core::ActiveTooltip;
use std::{cell::Cell, error::Error, rc::Rc};

type TestResult = Result<(), Box<dyn Error>>;

const CHART_ID: &str = "public-candlestick-chart-regression";
const CHART_TOOLTIP_ID: &str = "public-candlestick-chart-regression-tooltip";

struct CandlestickSurface;

impl Render for CandlestickSurface {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        liora_core::render_active_tooltip_in_window(window, cx);
        div()
            .relative()
            .size_full()
            .child(
                div()
                    .debug_selector(|| "candlestick-chart-fixture".to_string())
                    .w(px(480.0))
                    .child(public_candlestick_chart()),
            )
            .child(PortalLayer)
    }
}

fn two_decimals(value: f64) -> SharedString {
    format!("{value:.2}").into()
}

fn public_candlestick_chart() -> CandlestickChart {
    CandlestickChart::new([
        CandlestickPoint::new("Mon", 20.0, 60.0, 10.0, 50.0).volume(1_000.0),
        CandlestickPoint::new("Tue", 50.0, 70.0, 25.0, 30.0).volume(1_200.0),
        CandlestickPoint::new("Wed", 30.0, 80.0, 25.0, 75.0),
    ])
    .id(CHART_ID)
    .height(px(240.0))
    .y_domain(0.0, 100.0)
    .y_format(two_decimals)
    .show_grid(false)
    .show_axis(false)
    .show_legend(false)
    .show_value_labels(false)
    .show_tooltip(true)
    .tooltip_hit_radius(px(6.0))
    .up_color(gpui::green())
    .down_color(gpui::red())
    .body_width(px(8.0))
    .wick_width(px(2.0))
}

#[derive(Clone)]
struct DenseCandlestickSurface {
    uncapped: Rc<Cell<bool>>,
}

impl Render for DenseCandlestickSurface {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        liora_core::render_active_tooltip_in_window(window, cx);
        let uncapped = self.uncapped.get();
        let points = [
            CandlestickPoint::new("D1", 20.0, 30.0, 10.0, 25.0),
            CandlestickPoint::new("D2", 25.0, 35.0, 15.0, 30.0),
            CandlestickPoint::new("D3", 30.0, 40.0, 20.0, 35.0),
            CandlestickPoint::new("D4", 35.0, 45.0, 25.0, 40.0),
            CandlestickPoint::new("D5", 40.0, 50.0, 30.0, 45.0),
            CandlestickPoint::new("D6", 45.0, 55.0, 35.0, 50.0),
            CandlestickPoint::new("D7", 50.0, 60.0, 40.0, 55.0),
        ];
        let chart = CandlestickChart::new(points)
            .id(CHART_ID)
            .height(px(260.0))
            .y_domain(0.0, 70.0)
            .y_format(two_decimals)
            .show_axis(false)
            .show_grid(false)
            .show_legend(false)
            .show_value_labels(false)
            .show_tooltip(true)
            .tooltip_hit_radius(px(6.0))
            .up_color(gpui::green())
            .down_color(gpui::red())
            .body_width(px(8.0))
            .when(!uncapped, |chart| chart.max_render_points(3))
            .when(uncapped, CandlestickChart::disable_downsampling);

        div()
            .relative()
            .size_full()
            .child(div().w(px(480.0)).child(chart))
            .child(PortalLayer)
    }
}

#[derive(Clone, Copy, Debug)]
struct LogicalRect {
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
}

impl LogicalRect {
    fn from_scaled(bounds: Bounds<ScaledPixels>, scale: f32) -> Self {
        Self {
            left: bounds.left().0 / scale,
            top: bounds.top().0 / scale,
            right: bounds.right().0 / scale,
            bottom: bounds.bottom().0 / scale,
        }
    }

    fn width(self) -> f32 {
        self.right - self.left
    }

    fn center_x(self) -> f32 {
        (self.left + self.right) / 2.0
    }

    fn center(self) -> Point<gpui::Pixels> {
        point(
            px((self.left + self.right) / 2.0),
            px((self.top + self.bottom) / 2.0),
        )
    }
}

struct CandleQuads {
    up_bodies: Vec<LogicalRect>,
    down_bodies: Vec<LogicalRect>,
    up_wicks: Vec<LogicalRect>,
    down_wicks: Vec<LogicalRect>,
}

fn sort_by_left(rects: &mut Vec<LogicalRect>) {
    rects.sort_by(|left, right| left.left.total_cmp(&right.left));
}

fn draw(window: &mut VisualTestContext, up: Hsla, down: Hsla) -> CandleQuads {
    window.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        let scale = window.scale_factor();
        let mut quads = CandleQuads {
            up_bodies: Vec::new(),
            down_bodies: Vec::new(),
            up_wicks: Vec::new(),
            down_wicks: Vec::new(),
        };
        for quad in window.painted_quads() {
            let rect = LogicalRect::from_scaled(quad.bounds, scale);
            if quad.background == Background::from(up) {
                quads.up_bodies.push(rect);
            } else if quad.background == Background::from(down) {
                quads.down_bodies.push(rect);
            } else if quad.background == Background::from(up.opacity(0.78)) {
                quads.up_wicks.push(rect);
            } else if quad.background == Background::from(down.opacity(0.78)) {
                quads.down_wicks.push(rect);
            }
        }
        sort_by_left(&mut quads.up_bodies);
        sort_by_left(&mut quads.down_bodies);
        sort_by_left(&mut quads.up_wicks);
        sort_by_left(&mut quads.down_wicks);
        quads
    })
}

fn assert_close(actual: f32, expected: f32, label: &str) {
    // Painted quads snap to the 2x test window's physical pixel grid.
    assert!(
        (actual - expected).abs() <= 0.75,
        "{label}: expected {expected}, got {actual}"
    );
}

fn assert_candle_geometry(
    body: LogicalRect,
    wick: LogicalRect,
    expected_center_x: f32,
    open: f64,
    high: f64,
    low: f64,
    close: f64,
    plot_top: f32,
    plot_height: f32,
    label: &str,
) {
    let y = |value: f64| plot_top + (1.0 - value as f32 / 100.0) * plot_height;
    assert_close(
        body.center_x(),
        expected_center_x,
        &format!("{label} body center"),
    );
    assert_close(
        wick.center_x(),
        expected_center_x,
        &format!("{label} wick center"),
    );
    assert_close(body.width(), 8.0, &format!("{label} body width"));
    assert_close(wick.width(), 2.0, &format!("{label} wick width"));
    assert_close(body.top, y(open.max(close)), &format!("{label} body top"));
    assert_close(
        body.bottom,
        y(open.min(close)),
        &format!("{label} body bottom"),
    );
    assert_close(wick.top, y(high), &format!("{label} wick top"));
    assert_close(wick.bottom, y(low), &format!("{label} wick bottom"));
}

fn active_tooltips(window: &mut VisualTestContext) -> Vec<String> {
    window.update(|_, cx| {
        cx.global::<ActiveTooltip>()
            .0
            .iter()
            .filter(|tooltip| tooltip.id == CHART_TOOLTIP_ID)
            .map(|tooltip| tooltip.content.to_string())
            .collect()
    })
}

#[test]
fn dense_sampling_and_uncapped_restore_keep_visible_candles_and_tooltips_aligned() -> TestResult {
    let mut app = TestAppContext::single();
    app.update(init_liora);
    app.update(|cx| cx.set_reduce_motion(true));
    let uncapped = Rc::new(Cell::new(false));
    let handle = app.add_window({
        let uncapped = uncapped.clone();
        move |_, _| DenseCandlestickSurface { uncapped }
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, cx| {
        window.resize(size(px(640.0), px(420.0)));
        window.draw(cx).clear(cx);
    });
    let up = gpui::green();
    let down = gpui::red();
    let sampled = draw(&mut window, up, down);
    assert_eq!(
        sampled.up_bodies.len() + sampled.down_bodies.len(),
        3,
        "rendered body count follows the public max_render_points(3) cap"
    );
    let sampled = [
        (
            sampled.up_bodies[0],
            "D1",
            "20.00",
            "30.00",
            "10.00",
            "25.00",
        ),
        (
            sampled.up_bodies[1],
            "D4",
            "35.00",
            "45.00",
            "25.00",
            "40.00",
        ),
        (
            sampled.up_bodies[2],
            "D7",
            "50.00",
            "60.00",
            "40.00",
            "55.00",
        ),
    ];
    for (body, label, open, high, low, close) in sampled {
        window.simulate_mouse_move(body.center(), None, Modifiers::default());
        assert_eq!(
            active_tooltips(&mut window),
            vec![format!("{label}\nO {open}  H {high}\nL {low}  C {close}")],
            "sampled painted candle must resolve its exact retained public tooltip"
        );
        window.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        });
        assert!(
            window.debug_bounds("liora-tooltip-panel").is_some(),
            "sampled candle tooltip must be visibly painted"
        );
    }

    uncapped.set(true);
    window.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
    let restored = draw(&mut window, up, down);
    assert_eq!(
        restored.up_bodies.len() + restored.down_bodies.len(),
        7,
        "disable_downsampling restores every public candle"
    );
    let restored_only = restored.up_bodies[4];
    window.simulate_mouse_move(restored_only.center(), None, Modifiers::default());
    assert_eq!(
        active_tooltips(&mut window),
        vec!["D5\nO 40.00  H 50.00\nL 30.00  C 45.00".to_string()],
        "restored-only rendered candle must resolve matching OHLC values"
    );
    window.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
    assert!(window.debug_bounds("liora-tooltip-panel").is_some());
    Ok(())
}

#[test]
fn candlestick_chart_paints_ohlc_geometry_and_hover_tooltip() -> TestResult {
    let mut app = TestAppContext::single();
    app.update(init_liora);
    app.update(|cx| cx.set_reduce_motion(true));
    let handle = app.add_window(|_, _| CandlestickSurface);
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, cx| {
        window.resize(size(px(640.0), px(420.0)));
        window.draw(cx).clear(cx);
    });

    let fixture_bounds = window
        .debug_bounds("candlestick-chart-fixture")
        .ok_or("candlestick chart fixture did not paint")?;
    let padding = ChartOptions::default().padding;
    let shell_inset = 12.0 + 1.0;
    let plot_left = fixture_bounds.left().as_f32() + shell_inset + padding.left.as_f32();
    let plot_top = fixture_bounds.top().as_f32() + shell_inset + padding.top.as_f32();
    let plot_width = fixture_bounds.size.width.as_f32()
        - shell_inset * 2.0
        - padding.left.as_f32()
        - padding.right.as_f32();
    let plot_height = 240.0 - padding.top.as_f32() - padding.bottom.as_f32();
    assert_close(fixture_bounds.size.width.as_f32(), 480.0, "fixture width");
    assert_close(
        fixture_bounds.size.height.as_f32(),
        240.0 + shell_inset * 2.0,
        "fixture height",
    );

    let up = gpui::green();
    let down = gpui::red();
    let quads = draw(&mut window, up, down);
    assert_eq!(
        (
            quads.up_bodies.len(),
            quads.down_bodies.len(),
            quads.up_wicks.len(),
            quads.down_wicks.len(),
        ),
        (2, 1, 2, 1),
        "painted candle bodies and wicks by rising/falling color"
    );

    let mon_body = quads.up_bodies[0];
    let wed_body = quads.up_bodies[1];
    let tue_body = quads.down_bodies[0];
    assert_candle_geometry(
        mon_body,
        quads.up_wicks[0],
        plot_left,
        20.0,
        60.0,
        10.0,
        50.0,
        plot_top,
        plot_height,
        "Mon",
    );
    assert_candle_geometry(
        tue_body,
        quads.down_wicks[0],
        plot_left + plot_width / 2.0,
        50.0,
        70.0,
        25.0,
        30.0,
        plot_top,
        plot_height,
        "Tue",
    );
    assert_candle_geometry(
        wed_body,
        quads.up_wicks[1],
        plot_left + plot_width,
        30.0,
        80.0,
        25.0,
        75.0,
        plot_top,
        plot_height,
        "Wed",
    );

    window.simulate_mouse_move(tue_body.center(), None, Modifiers::default());
    assert_eq!(
        active_tooltips(&mut window),
        vec!["Tue\nO 50.00  H 70.00\nL 25.00  C 30.00\nVol 1200.00".to_string(),]
    );
    window.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
    for line in [
        "liora-tooltip-text:Tue",
        "liora-tooltip-text:O 50.00  H 70.00",
        "liora-tooltip-text:L 25.00  C 30.00",
        "liora-tooltip-text:Vol 1200.00",
    ] {
        assert!(
            window.debug_bounds(line).is_some(),
            "tooltip line was not painted: {line}"
        );
    }

    let gap_x = (mon_body.right + tue_body.left) / 2.0;
    let gap_y = tue_body.center().y;
    window.simulate_mouse_move(point(px(gap_x), gap_y), None, Modifiers::default());
    assert!(active_tooltips(&mut window).is_empty());
    window.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
    assert!(
        window.debug_bounds("liora-tooltip-panel").is_none(),
        "gap hover must clear the painted tooltip"
    );
    Ok(())
}
