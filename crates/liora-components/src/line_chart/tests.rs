use super::*;

fn sample_series() -> Vec<ChartSeries> {
    vec![ChartSeries::new(
        "CPU",
        [
            ChartPoint::new("10:00", 20.0),
            ChartPoint::new("10:05", 35.0),
            ChartPoint::new("10:10", 28.0),
        ],
    )]
}

use crate::chart::ChartPoint;
use gpui::AppContext;

struct LegendColorFixture;

impl gpui::Render for LegendColorFixture {
    fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        div().w(px(760.0)).child(
            LineChart::new([
                ChartSeries::new("Stroke", [ChartPoint::new("A", 20.0)]).stroke_color(gpui::red()),
                ChartSeries::new("Color", [ChartPoint::new("B", 30.0)]).color(gpui::blue()),
                ChartSeries::new("Both", [ChartPoint::new("C", 40.0)])
                    .color(gpui::blue())
                    .stroke_color(gpui::green()),
                ChartSeries::new("Fallback", [ChartPoint::new("D", 50.0)]),
            ])
            .height(px(240.0))
            .show_value_labels(false),
        )
    }
}

#[gpui::test]
fn line_legend_uses_the_rendered_stroke_color(cx: &mut gpui::TestAppContext) {
    cx.update(crate::init_liora);
    let fallback = cx.update(|cx| ChartPalette::from_config(cx.global::<Config>()).series_color(3));
    let expected = [gpui::red(), gpui::blue(), gpui::green(), fallback].map(Background::from);
    let handle = cx.add_window(|_, _| LegendColorFixture);
    let result = cx.update_window(handle.into(), |_, window, cx| {
        window.draw(cx);
        let swatch_size = 10.0 * window.scale_factor();
        let swatches = window
            .painted_quads()
            .into_iter()
            .filter(|quad| {
                quad.bounds.size.width.0 == swatch_size && quad.bounds.size.height.0 == swatch_size
            })
            .map(|quad| quad.background)
            .collect::<Vec<_>>();
        assert_eq!(swatches, expected);
    });
    assert!(result.is_ok(), "Legend window update failed: {result:?}");
}

#[gpui::test]
fn point_markers_toggle_rendered_points(cx: &mut gpui::TestAppContext) {
    let result = point_markers_toggle_rendered_points_inner(cx);
    assert!(result.is_ok(), "line chart marker test failed: {result:?}");
}

#[gpui::test]
fn max_render_points_limits_marker_count(cx: &mut gpui::TestAppContext) {
    struct DownsampleFixture {
        disable: Rc<Cell<bool>>,
    }

    impl gpui::Render for DownsampleFixture {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            let points =
                (0..9).map(|index| ChartPoint::new(index.to_string(), (index * 10) as f64));
            let chart = LineChart::new([ChartSeries::new("CPU", points).stroke_color(gpui::red())])
                .id("line-downsample-fixture")
                .height(px(240.0))
                .show_axis(false)
                .show_grid(false)
                .show_legend(false)
                .show_value_labels(false)
                .show_tooltip(false)
                .area_fill(false)
                .point_markers(true);
            if self.disable.get() {
                chart.disable_downsampling()
            } else {
                chart.max_render_points(3)
            }
        }
    }

    cx.update(crate::init_liora);
    let disable = Rc::new(Cell::new(false));
    let handle = cx.open_window(gpui::size(px(640.0), px(480.0)), |_, _| DownsampleFixture {
        disable: disable.clone(),
    });
    let mut window = gpui::VisualTestContext::from_window(handle.into(), cx);
    let marker_color = Background::from(gpui::red());
    let marker_count = |window: &mut gpui::VisualTestContext| {
        window.update(|window, cx| {
            window.refresh();
            window.draw(cx);
            window
                .painted_quads()
                .into_iter()
                .filter(|quad| quad.background == marker_color)
                .count()
        })
    };
    assert_eq!(marker_count(&mut window), 3);
    disable.set(true);
    assert_eq!(marker_count(&mut window), 9);
}

fn point_markers_toggle_rendered_points_inner(
    cx: &mut gpui::TestAppContext,
) -> Result<(), Box<dyn std::error::Error>> {
    struct MarkerFixture(Rc<Cell<bool>>);

    impl gpui::Render for MarkerFixture {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            LineChart::new(
                sample_series()
                    .into_iter()
                    .map(|series| series.stroke_color(gpui::red())),
            )
            .id("line-marker-fixture")
            .height(px(240.0))
            .show_axis(false)
            .show_grid(false)
            .show_legend(false)
            .show_value_labels(false)
            .show_tooltip(false)
            .area_fill(false)
            .point_markers(self.0.get())
        }
    }

    cx.update(crate::init_liora);
    let show_markers = Rc::new(Cell::new(true));
    let handle = cx.open_window(gpui::size(px(640.0), px(480.0)), |_, _| {
        MarkerFixture(show_markers.clone())
    });
    let mut window = gpui::VisualTestContext::from_window(handle.into(), cx);
    let marker_color = Background::from(gpui::red());
    let mut render_markers = |enabled| -> Result<_, Box<dyn std::error::Error>> {
        show_markers.set(enabled);
        let markers = window.update(|window, cx| {
            window.refresh();
            window.draw(cx);
            window
                .painted_quads()
                .into_iter()
                .filter(|quad| quad.background == marker_color)
                .map(|quad| quad.bounds)
                .collect::<Vec<_>>()
        });
        let bounds = window
            .debug_bounds("line-chart-tooltip-canvas")
            .ok_or_else(|| std::io::Error::other("line chart canvas bounds are missing"))?;
        Ok((markers, bounds))
    };

    let (enabled, canvas_bounds) = render_markers(true)?;
    assert_eq!(enabled.len(), 3);
    assert!(
        enabled
            .iter()
            .all(|bounds| bounds.size.width.0 > 0.0 && bounds.size.height.0 > 0.0)
    );
    assert!(
        enabled
            .windows(2)
            .all(|pair| pair[0].right() < pair[1].left())
    );

    let (disabled, disabled_bounds) = render_markers(false)?;
    assert!(disabled.is_empty());
    assert_eq!(disabled_bounds, canvas_bounds);
    assert_eq!(render_markers(true)?, (enabled, canvas_bounds));
    Ok(())
}

#[test]
fn line_chart_builder_tracks_options() {
    let chart = LineChart::new(sample_series())
        .id("cpu-line")
        .height(px(320.0))
        .show_grid(false)
        .show_axis(false)
        .show_legend(false)
        .y_domain(0.0, 100.0)
        .point_markers(false)
        .show_value_labels(false)
        .show_tooltip(false)
        .tooltip_hit_radius(px(18.0))
        .value_label_content(ChartValueLabelContent::ValueAndPercentage)
        .value_label_placement(ChartValueLabelPlacement::OutsideFree)
        .percentage_decimals(2)
        .stroke_width(px(3.0))
        .max_render_points(1200)
        .max_axis_labels(6)
        .max_value_labels(10);

    assert_eq!(chart.options().id, SharedString::from("cpu-line"));
    assert_eq!(chart.options().height, px(320.0));
    assert!(!chart.options().show_grid);
    assert!(!chart.options().show_axis);
    assert!(!chart.options().show_legend);
    assert_eq!(chart.options().y_domain, Some((0.0, 100.0)));
    assert!(!chart.point_markers);
    assert!(!chart.options().show_value_labels);
    assert!(!chart.options().show_tooltip);
    assert_eq!(chart.options().tooltip_hit_radius, px(18.0));
    assert_eq!(
        chart.options().value_label_options.content,
        ChartValueLabelContent::ValueAndPercentage
    );
    assert_eq!(
        chart.options().value_label_options.placement,
        ChartValueLabelPlacement::OutsideFree
    );
    assert_eq!(chart.options().value_label_options.percentage_decimals, 2);
    assert_eq!(chart.stroke_width, px(3.0));
    assert_eq!(chart.options().max_render_points, Some(1200));
    assert_eq!(chart.options().max_axis_labels, 6);
    assert_eq!(chart.options().max_value_labels, 10);
}

#[test]
fn line_chart_keeps_series_data() {
    let chart = LineChart::new(sample_series());
    assert_eq!(chart.series().len(), 1);
    assert_eq!(chart.series()[0].name, SharedString::from("CPU"));
    assert_eq!(chart.series()[0].points.len(), 3);
}

struct TooltipFixture {
    show_tooltip: Rc<Cell<bool>>,
}

impl gpui::Render for TooltipFixture {
    fn render(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        liora_core::render_active_tooltip_in_window(window, cx);
        div()
            .relative()
            .size_full()
            .child(
                LineChart::new(sample_series())
                    .id("line-hover-fixture")
                    .height(px(240.0))
                    .y_domain(0.0, 100.0)
                    .show_axis(false)
                    .show_grid(false)
                    .show_legend(false)
                    .show_value_labels(false)
                    .show_tooltip(self.show_tooltip.get()),
            )
            .child(crate::PortalLayer)
    }
}

fn redraw_tooltip_host(window: &mut gpui::VisualTestContext) {
    window.update(|window, cx| {
        window.refresh();
        window.draw(cx);
    });
}

fn tooltip_window(
    cx: &mut gpui::TestAppContext,
) -> Result<
    (
        gpui::VisualTestContext,
        Rc<Cell<bool>>,
        gpui::Point<Pixels>,
        Bounds<Pixels>,
        gpui::Size<Pixels>,
    ),
    String,
> {
    let show_tooltip = Rc::new(Cell::new(true));
    let handle = cx.open_window(gpui::size(px(640.0), px(480.0)), |_, _| TooltipFixture {
        show_tooltip: show_tooltip.clone(),
    });
    let mut window = gpui::VisualTestContext::from_window(handle.into(), cx);
    window.update(|window, cx| window.draw(cx));
    let bounds = window
        .debug_bounds("line-chart-tooltip-canvas")
        .ok_or_else(|| "line chart tooltip canvas bounds were not recorded".to_owned())?;
    let viewport = window.update(|window, _| window.viewport_size());
    let padding = ChartOptions::default().padding;
    let plot_width =
        (bounds.size.width.as_f32() - padding.left.as_f32() - padding.right.as_f32()).max(1.0);
    let plot_height =
        (bounds.size.height.as_f32() - padding.top.as_f32() - padding.bottom.as_f32()).max(1.0);
    let position = bounds.origin
        + point(
            padding.left + px(plot_width / 2.0),
            padding.top + px(plot_height * 0.65),
        );
    Ok((window, show_tooltip, position, bounds, viewport))
}

fn owned_tooltip(window: &mut gpui::VisualTestContext) -> Option<SharedString> {
    window.update(|_, cx| {
        cx.global::<liora_core::ActiveTooltip>()
            .0
            .iter()
            .find(|tooltip| tooltip.content == "CPU · 10:05: 35")
            .map(|tooltip| tooltip.content.clone())
    })
}

#[gpui::test]
fn line_hover_shows_known_point_and_clears_outside(cx: &mut gpui::TestAppContext) {
    cx.update(crate::init_liora);
    cx.update(|cx| cx.set_reduce_motion(true));
    let window_result = tooltip_window(cx);
    assert!(
        window_result.is_ok(),
        "line chart canvas bounds are missing"
    );
    let Ok((mut window, _, position, chart_bounds, viewport)) = window_result else {
        return;
    };
    window.simulate_mouse_move(position, None, gpui::Modifiers::default());
    redraw_tooltip_host(&mut window);
    assert_eq!(owned_tooltip(&mut window), Some("CPU · 10:05: 35".into()));
    assert!(
        window
            .debug_bounds("liora-tooltip-text:CPU · 10:05: 35")
            .is_some()
    );

    let empty_host_position = point(
        chart_bounds.center().x,
        (chart_bounds.bottom() + viewport.height) / 2.0,
    );
    assert!(empty_host_position.y > chart_bounds.bottom());
    assert!(empty_host_position.y < viewport.height);
    window.simulate_mouse_move(empty_host_position, None, gpui::Modifiers::default());
    redraw_tooltip_host(&mut window);
    assert_eq!(owned_tooltip(&mut window), None);
    assert!(
        window
            .debug_bounds("liora-tooltip-text:CPU · 10:05: 35")
            .is_none()
    );
}

#[gpui::test]
fn disabled_same_id_chart_does_not_clear_another_window_tooltip(cx: &mut gpui::TestAppContext) {
    struct DisabledChartFixture;

    impl gpui::Render for DisabledChartFixture {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            LineChart::new(sample_series())
                .id("line-hover-fixture")
                .height(px(240.0))
                .show_tooltip(false)
        }
    }

    cx.update(crate::init_liora);
    cx.update(|cx| cx.set_reduce_motion(true));
    let window_result = tooltip_window(cx);
    assert!(
        window_result.is_ok(),
        "line chart canvas bounds are missing"
    );
    let Ok((mut window_a, _, position, _, _)) = window_result else {
        return;
    };
    window_a.simulate_mouse_move(position, None, gpui::Modifiers::default());
    redraw_tooltip_host(&mut window_a);
    assert_eq!(owned_tooltip(&mut window_a), Some("CPU · 10:05: 35".into()));
    assert!(
        window_a
            .debug_bounds("liora-tooltip-text:CPU · 10:05: 35")
            .is_some()
    );

    let handle = cx.open_window(gpui::size(px(640.0), px(480.0)), |_, _| {
        DisabledChartFixture
    });
    let mut window_b = gpui::VisualTestContext::from_window(handle.into(), cx);
    redraw_tooltip_host(&mut window_b);
    assert!(window_b.debug_bounds("line-chart-tooltip-canvas").is_some());
    assert_eq!(owned_tooltip(&mut window_a), Some("CPU · 10:05: 35".into()));
    redraw_tooltip_host(&mut window_a);
    assert!(
        window_a
            .debug_bounds("liora-tooltip-text:CPU · 10:05: 35")
            .is_some()
    );
}

#[gpui::test]
fn disabling_line_tooltip_clears_stationary_hover_on_redraw(cx: &mut gpui::TestAppContext) {
    cx.update(crate::init_liora);
    cx.update(|cx| cx.set_reduce_motion(true));
    let window_result = tooltip_window(cx);
    assert!(
        window_result.is_ok(),
        "line chart canvas bounds are missing"
    );
    let Ok((mut window, show_tooltip, position, _, _)) = window_result else {
        return;
    };
    window.simulate_mouse_move(position, None, gpui::Modifiers::default());
    redraw_tooltip_host(&mut window);
    assert_eq!(owned_tooltip(&mut window), Some("CPU · 10:05: 35".into()));
    assert!(
        window
            .debug_bounds("liora-tooltip-text:CPU · 10:05: 35")
            .is_some()
    );
    window.update(|_, cx| {
        set_active_tooltip(
            TooltipData {
                id: "unrelated-line-tooltip".into(),
                content: "Unrelated".into(),
                anchor_bounds: Bounds::new(
                    point(position.x - px(1.0), position.y - px(1.0)),
                    size(px(2.0), px(2.0)),
                ),
                placement: Placement::Top,
                offset: px(8.0),
            },
            cx,
        );
    });
    show_tooltip.set(false);
    redraw_tooltip_host(&mut window);
    assert_eq!(owned_tooltip(&mut window), None);
    assert!(
        window
            .debug_bounds("liora-tooltip-text:CPU · 10:05: 35")
            .is_none()
    );
    let unrelated = window.update(|_, cx| {
        cx.global::<liora_core::ActiveTooltip>()
            .0
            .iter()
            .find(|tooltip| tooltip.id == "unrelated-line-tooltip")
            .map(|tooltip| tooltip.content.clone())
    });
    assert_eq!(unrelated, Some("Unrelated".into()));
    assert!(
        window
            .debug_bounds("liora-tooltip-text:Unrelated")
            .is_some()
    );
}

#[test]
fn dense_line_preserves_extrema_and_targets_unsampled_source_points() {
    for len in [1_000, 10_000, 100_000] {
        // The two adjacent outliers share one bucket. The third point must
        // remain inspectable even though it contributes no painted marker.
        let peak = len / 3;
        let current = ChartSeries::new(
            "CPU",
            (0..len).map(|index| {
                let value = match index {
                    i if i == peak => 97.0,
                    i if i == peak + 1 => -63.0,
                    i if i == peak + 2 => 19.0,
                    _ => 0.0,
                };
                ChartPoint::new("sample", value)
            }),
        );
        let sampled = downsample_indexed_values(&current.points, |p| p.value, Some(64));
        assert!(sampled.len() <= 64);
        assert!(sampled.contains(&(peak, 97.0)));
        assert!(sampled.contains(&(peak + 1, -63.0)));
        assert!(!sampled.iter().any(|(i, _)| *i == peak + 2));
        let series = [current];
        let domain = normalized_domain(None, &series);
        let x = ScalePoint::from_len(len, (0.0, 512.0));
        let y = ScaleLinear::new(domain, (160.0, 0.0));
        for index in peak..=peak + 2 {
            let value = series[0].points[index].value;
            let hit = nearest_cartesian_hit_point(
                &series,
                domain,
                512.0,
                160.0,
                x.tick_index(index).unwrap(),
                y.tick(value),
                0.001,
            )
            .unwrap();
            assert_eq!((hit.point_index, hit.value), (index, value));
        }
    }
}
