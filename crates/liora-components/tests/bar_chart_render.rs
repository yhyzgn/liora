use gpui::{
    Bounds, Context, Modifiers, Point, Render, ScaledPixels, TestAppContext, VisualTestContext,
    Window, div, point, prelude::*, px, size,
};
use liora_components::{
    BarChart, BarChartMode, ChartOptions, ChartPoint, ChartSeries, PortalLayer, init_liora,
};
use liora_core::ActiveTooltip;
use std::{cell::Cell, error::Error, rc::Rc};

type TestResult = Result<(), Box<dyn Error>>;

const CHART_ID: &str = "public-bar-chart-regression";
const CHART_TOOLTIP_ID: &str = "public-bar-chart-regression-tooltip";

struct BarChartSurface {
    mode: Rc<Cell<BarChartMode>>,
    tooltip_hit_radius: f32,
}

impl Render for BarChartSurface {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        liora_core::render_active_tooltip_in_window(window, cx);
        div()
            .relative()
            .size_full()
            .child(
                div()
                    .debug_selector(|| "bar-chart-fixture".to_string())
                    .w(px(480.0))
                    .child(public_bar_chart(self.mode.get(), self.tooltip_hit_radius)),
            )
            .child(PortalLayer)
    }
}

fn signed_series() -> [ChartSeries; 2] {
    [
        ChartSeries::new(
            "Gain",
            [ChartPoint::new("A", 4.0), ChartPoint::new("B", -2.0)],
        )
        .fill_color(gpui::red()),
        ChartSeries::new(
            "Loss",
            [ChartPoint::new("A", 1.0), ChartPoint::new("B", -3.0)],
        )
        .fill_color(gpui::blue()),
    ]
}

fn public_bar_chart(mode: BarChartMode, tooltip_hit_radius: f32) -> BarChart {
    BarChart::new(signed_series())
        .id(CHART_ID)
        .mode(mode)
        .height(px(240.0))
        .show_grid(false)
        .show_axis(false)
        .show_legend(false)
        .show_value_labels(false)
        .show_tooltip(true)
        .tooltip_hit_radius(px(tooltip_hit_radius))
}

fn draw(
    window: &mut VisualTestContext,
) -> (f32, Vec<Bounds<ScaledPixels>>, Vec<Bounds<ScaledPixels>>) {
    window.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        let scale = window.scale_factor();
        let quads = window.painted_quads();
        let red = quads
            .iter()
            .filter(|quad| quad.background.as_solid() == Some(gpui::red()))
            .map(|quad| quad.bounds)
            .collect::<Vec<_>>();
        let blue = quads
            .iter()
            .filter(|quad| quad.background.as_solid() == Some(gpui::blue()))
            .map(|quad| quad.bounds)
            .collect::<Vec<_>>();
        (scale, red, blue)
    })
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

    fn center(self) -> Point<gpui::Pixels> {
        point(
            px((self.left + self.right) / 2.0),
            px((self.top + self.bottom) / 2.0),
        )
    }
}

fn sort_rects(
    red: Vec<Bounds<ScaledPixels>>,
    blue: Vec<Bounds<ScaledPixels>>,
    scale: f32,
) -> (Vec<LogicalRect>, Vec<LogicalRect>) {
    let mut red = red
        .into_iter()
        .map(|bounds| LogicalRect::from_scaled(bounds, scale))
        .collect::<Vec<_>>();
    let mut blue = blue
        .into_iter()
        .map(|bounds| LogicalRect::from_scaled(bounds, scale))
        .collect::<Vec<_>>();
    red.sort_by(|a, b| a.left.total_cmp(&b.left));
    blue.sort_by(|a, b| a.left.total_cmp(&b.left));
    (red, blue)
}

fn assert_close(actual: f32, expected: f32, label: &str) {
    // Painted quads snap to the 2x test window's physical pixel grid.
    assert!(
        (actual - expected).abs() <= 0.75,
        "{label}: expected {expected}, got {actual}"
    );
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

fn hover(
    window: &mut VisualTestContext,
    position: Point<gpui::Pixels>,
    expected: &str,
) -> TestResult {
    window.simulate_mouse_move(position, None, Modifiers::default());
    assert_eq!(active_tooltips(window), vec![expected.to_string()]);
    window.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
    let selector = match expected {
        "Gain · A: 4" => "liora-tooltip-text:Gain · A: 4",
        "Loss · A: 1" => "liora-tooltip-text:Loss · A: 1",
        "Gain · B: -2" => "liora-tooltip-text:Gain · B: -2",
        "Loss · B: -3" => "liora-tooltip-text:Loss · B: -3",
        other => return Err(format!("unexpected tooltip expectation: {other}").into()),
    };
    assert!(
        window.debug_bounds(selector).is_some(),
        "tooltip text was not painted: {expected}"
    );
    Ok(())
}

fn assert_gap_clears_tooltip(
    window: &mut VisualTestContext,
    left_group_right_edge: f32,
    right_group_left_edge: f32,
    y: f32,
) -> TestResult {
    let gap_position = point(
        px((left_group_right_edge + right_group_left_edge) / 2.0),
        px(y),
    );
    window.simulate_mouse_move(gap_position, None, Modifiers::default());
    assert!(active_tooltips(window).is_empty());
    window.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
    assert!(
        window
            .debug_bounds("liora-tooltip-text:Gain · A: 4")
            .is_none()
    );
    Ok(())
}

#[test]
fn bar_chart_public_signed_groups_and_stacks_paint_and_hover_tooltips() -> TestResult {
    let mut app = TestAppContext::single();
    app.update(init_liora);
    app.update(|cx| cx.set_reduce_motion(true));
    let mode = Rc::new(Cell::new(BarChartMode::Grouped));
    let handle = app.add_window(|_, _| BarChartSurface {
        mode: mode.clone(),
        tooltip_hit_radius: 12.0,
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, cx| {
        window.resize(size(px(640.0), px(420.0)));
        window.draw(cx).clear(cx);
    });

    let fixture_bounds = window
        .debug_bounds("bar-chart-fixture")
        .ok_or("bar chart fixture did not paint")?;
    let padding = ChartOptions::default().padding;
    let shell_inset = 12.0 + 1.0;
    let plot_top = fixture_bounds.top().as_f32() + shell_inset + padding.top.as_f32();
    let plot_height = 240.0 - padding.top.as_f32() - padding.bottom.as_f32();
    assert_eq!(fixture_bounds.size.width.as_f32(), 480.0);
    assert_eq!(
        fixture_bounds.size.height.as_f32(),
        240.0 + shell_inset * 2.0
    );

    let (scale, red, blue) = draw(&mut window);
    let (red, blue) = sort_rects(red, blue, scale);
    assert_eq!((red.len(), blue.len()), (2, 2), "grouped bar quads");
    let [gain_a, gain_b] = [red[0], red[1]];
    let [loss_a, loss_b] = [blue[0], blue[1]];
    let grouped_span = 7.0;
    let grouped_baseline = plot_top + plot_height * (4.0 / grouped_span);
    assert_close(gain_a.top, plot_top, "grouped gain A top");
    assert_close(
        gain_a.bottom - gain_a.top,
        plot_height * 4.0 / grouped_span,
        "grouped gain A height",
    );
    assert_close(gain_a.bottom, grouped_baseline, "grouped gain A baseline");
    assert_close(
        loss_a.bottom - loss_a.top,
        plot_height / grouped_span,
        "grouped loss A height",
    );
    assert_close(loss_a.bottom, grouped_baseline, "grouped loss A baseline");
    assert_close(gain_b.top, grouped_baseline, "grouped gain B baseline");
    assert_close(
        gain_b.bottom - gain_b.top,
        plot_height * 2.0 / grouped_span,
        "grouped gain B height",
    );
    assert_close(loss_b.top, grouped_baseline, "grouped loss B baseline");
    assert_close(
        loss_b.bottom - loss_b.top,
        plot_height * 3.0 / grouped_span,
        "grouped loss B height",
    );
    assert!(
        gain_a.right < loss_a.left && loss_a.right < gain_b.left && gain_b.right < loss_b.left,
        "grouped bars should be ordered side by side: {gain_a:?} {loss_a:?} {gain_b:?} {loss_b:?}"
    );
    hover(&mut window, gain_a.center(), "Gain · A: 4")?;
    hover(&mut window, loss_a.center(), "Loss · A: 1")?;
    hover(&mut window, gain_b.center(), "Gain · B: -2")?;
    hover(&mut window, loss_b.center(), "Loss · B: -3")?;
    let grouped_gap_left = gain_a.right.max(loss_a.right);
    let grouped_gap_right = gain_b.left.min(loss_b.left);
    assert_gap_clears_tooltip(
        &mut window,
        grouped_gap_left,
        grouped_gap_right,
        grouped_baseline,
    )?;

    mode.set(BarChartMode::Stacked);
    let (scale, red, blue) = draw(&mut window);
    let (red, blue) = sort_rects(red, blue, scale);
    assert_eq!((red.len(), blue.len()), (2, 2), "stacked bar quads");
    let [gain_a, gain_b] = [red[0], red[1]];
    let [loss_a, loss_b] = [blue[0], blue[1]];
    let stacked_baseline = plot_top + plot_height * 0.5;
    let stacked_unit = plot_height / 10.0;
    assert_close(gain_a.left, loss_a.left, "stacked A left alignment");
    assert_close(gain_a.right, loss_a.right, "stacked A right alignment");
    assert_close(gain_b.left, loss_b.left, "stacked B left alignment");
    assert_close(gain_b.right, loss_b.right, "stacked B right alignment");
    assert!(
        loss_a.right < gain_b.left,
        "stacked categories should not overlap: {loss_a:?} {gain_b:?}"
    );
    assert_close(gain_a.bottom, stacked_baseline, "stacked gain A baseline");
    assert_close(
        gain_a.bottom - gain_a.top,
        stacked_unit * 4.0,
        "stacked gain A height",
    );
    assert_close(
        loss_a.bottom - loss_a.top,
        stacked_unit,
        "stacked loss A height",
    );
    assert_close(loss_a.bottom, gain_a.top, "stacked A segments contiguous");
    assert_close(loss_a.top, plot_top, "stacked A top");
    assert_close(gain_b.top, stacked_baseline, "stacked gain B baseline");
    assert_close(
        gain_b.bottom - gain_b.top,
        stacked_unit * 2.0,
        "stacked gain B height",
    );
    assert_close(
        loss_b.bottom - loss_b.top,
        stacked_unit * 3.0,
        "stacked loss B height",
    );
    assert_close(loss_b.top, gain_b.bottom, "stacked B segments contiguous");
    assert_close(loss_b.bottom, plot_top + plot_height, "stacked B bottom");
    hover(&mut window, gain_a.center(), "Gain · A: 4")?;
    hover(&mut window, loss_a.center(), "Loss · A: 1")?;
    hover(&mut window, gain_b.center(), "Gain · B: -2")?;
    hover(&mut window, loss_b.center(), "Loss · B: -3")?;
    assert_gap_clears_tooltip(&mut window, gain_a.right, gain_b.left, stacked_baseline)?;
    Ok(())
}

#[test]
fn public_tooltip_hit_radius_extends_beyond_painted_bar_and_clears_outside() -> TestResult {
    let mut app = TestAppContext::single();
    app.update(init_liora);
    app.update(|cx| cx.set_reduce_motion(true));
    let mode = Rc::new(Cell::new(BarChartMode::Grouped));
    let handle = app.add_window(|_, _| BarChartSurface {
        mode: mode.clone(),
        tooltip_hit_radius: 16.0,
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, cx| {
        window.resize(size(px(640.0), px(420.0)));
        window.draw(cx).clear(cx);
    });

    let (scale, red, _) = draw(&mut window);
    let (red, _) = sort_rects(red, Vec::new(), scale);
    let first_bar = red
        .first()
        .ok_or("grouped chart did not paint its first bar")?;
    let center_y = (first_bar.top + first_bar.bottom) / 2.0;
    hover(
        &mut window,
        point(px(first_bar.left - 14.0), px(center_y)),
        "Gain · A: 4",
    )?;

    window.simulate_mouse_move(
        point(px(first_bar.left - 18.0), px(center_y)),
        None,
        Modifiers::default(),
    );
    assert!(active_tooltips(&mut window).is_empty());
    Ok(())
}
