//! Area Chart module.
//!
//! This public module implements the Liora area chart primitives for time-series and stacked trend visualization. It keeps the reusable
//! component logic inside `liora-components` rather than host applications so
//! downstream GPUI applications can compose the same behavior with their own
//! app state, assets, and release policy.
//!
//! ## Usage model
//!
//! Components in this module render native GPUI element trees. Stateless builder
//! values can be constructed inline, while controls with focus, selection,
//! popup, drag, or editing state should be stored as `gpui::Entity<T>` fields in
//! the parent view so state survives GPUI render passes.
//!
//! ## Design contract
//!
//! The implementation should use Liora theme tokens from `liora-core` and
//! `liora-theme`, keep accessibility-oriented keyboard/pointer behavior close to
//! the component, and avoid app-specific host-application resources in this SDK
//! crate.

use crate::chart::{
    ChartBoundsTracker, ChartOptions, ChartPalette, ChartSeries, ChartValueLabelContent,
    ChartValueLabelPlacement, collect_axis_labels, downsample_index_range,
    downsample_indexed_values, finite_stack_sum, format_hit_tooltip, format_value_label,
    has_chart_data, label_domain_len, nearest_cartesian_hit_point, normalized_domain_with_baseline,
    series_total, sparse_indices, stacked_domain,
};
use crate::chart_frame::{ChartFrameParams, paint_chart_frame, paint_chart_label_aligned};
use crate::chart_scale::{ScaleLinear, ScalePoint};
use crate::chart_shape::{
    area_path, finite_line_points, line_path, line_soft_edge_path, smooth_area_path,
    smooth_line_path,
};
use crate::{Empty, Space, Text};
use gpui::{
    App, AppContext, Bounds, ElementId, InteractiveElement, IntoElement, ParentElement, Pixels,
    RenderOnce, SharedString, Styled, ViewElement as Component, Window, canvas, div, point, px,
    size,
};
use liora_core::{Config, Placement, TooltipData, clear_tooltip, set_active_tooltip, unique_id};
use std::cell::Cell;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Options that control area chart mode behavior.
pub enum AreaChartMode {
    /// Draws series on top of each other over a shared baseline.
    Overlay,
    /// Stacks bars from each series within the same category band.
    Stacked,
}

#[derive(Clone)]
/// Fluent native GPUI component for rendering Liora area chart.
pub struct AreaChart {
    series: Vec<ChartSeries>,
    options: ChartOptions,
    mode: AreaChartMode,
    line_stroke: bool,
    smooth: bool,
    stroke_width: Pixels,
}

impl AreaChart {
    /// Creates `AreaChart` that renders the supplied series collection.
    pub fn new(series: impl IntoIterator<Item = ChartSeries>) -> Self {
        Self {
            series: series.into_iter().collect(),
            options: ChartOptions {
                id: unique_id("area-chart"),
                ..ChartOptions::default()
            },
            mode: AreaChartMode::Overlay,
            line_stroke: true,
            smooth: false,
            stroke_width: px(2.0),
        }
    }

    /// Assigns a stable element id used by GPUI state, hit testing, and automated interaction tests.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.options.id = id.into();
        self
    }

    /// Sets the component height token used during GPUI layout.
    pub fn height(mut self, height: impl Into<Pixels>) -> Self {
        self.options.height = height.into();
        self
    }

    /// Configures whether grid is visible in the rendered component.
    pub fn show_grid(mut self, show: bool) -> Self {
        self.options.show_grid = show;
        self
    }

    /// Configures whether axis is visible in the rendered component.
    pub fn show_axis(mut self, show: bool) -> Self {
        self.options.show_axis = show;
        self
    }

    /// Configures whether legend is visible in the rendered component.
    pub fn show_legend(mut self, show: bool) -> Self {
        self.options.show_legend = show;
        self
    }

    /// Overrides automatic y-axis bounds with an explicit numeric domain.
    pub fn y_domain(mut self, min: f64, max: f64) -> Self {
        self.options.y_domain = Some((min, max));
        self
    }

    /// Installs the formatter used for y-axis tick labels and tooltip values.
    pub fn y_format(mut self, formatter: fn(f64) -> SharedString) -> Self {
        self.options.y_format = Some(formatter);
        self
    }

    /// Configures whether value labels is visible in the rendered component.
    pub fn show_value_labels(mut self, show: bool) -> Self {
        self.options.show_value_labels = show;
        self
    }

    /// Configures whether tooltip is visible in the rendered component.
    pub fn show_tooltip(mut self, show: bool) -> Self {
        self.options.show_tooltip = show;
        self
    }

    /// Sets the pointer distance used when resolving chart tooltip hits.
    pub fn tooltip_hit_radius(mut self, radius: impl Into<Pixels>) -> Self {
        self.options.tooltip_hit_radius = radius.into().max(px(0.0));
        self
    }

    /// Chooses whether value labels show raw values, percentages, or both.
    pub fn value_label_content(mut self, content: ChartValueLabelContent) -> Self {
        self.options.value_label_options.content = content;
        self
    }

    /// Chooses where value labels are positioned relative to chart marks.
    pub fn value_label_placement(mut self, placement: ChartValueLabelPlacement) -> Self {
        self.options.value_label_options.placement = placement;
        self
    }

    /// Sets the number of fractional digits used for percentage labels.
    pub fn percentage_decimals(mut self, decimals: usize) -> Self {
        self.options.value_label_options.percentage_decimals = decimals.min(4);
        self
    }

    /// Toggles smoothed curve interpolation for line and area paths.
    pub fn smooth(mut self, enabled: bool) -> Self {
        self.smooth = enabled;
        self
    }

    /// Sets the stroke width used for rendered chart paths.
    pub fn stroke_width(mut self, width: impl Into<Pixels>) -> Self {
        self.stroke_width = width.into();
        self
    }

    /// Caps the number of rendered chart points after downsampling.
    pub fn max_render_points(mut self, max_points: usize) -> Self {
        self.options.max_render_points = Some(max_points.max(3));
        self
    }

    /// Caps axis labels to keep dense charts readable.
    pub fn max_axis_labels(mut self, max_labels: usize) -> Self {
        self.options.max_axis_labels = max_labels.max(2);
        self
    }

    /// Caps value labels to avoid chart text collisions.
    pub fn max_value_labels(mut self, max_labels: usize) -> Self {
        self.options.max_value_labels = max_labels.max(2);
        self
    }

    /// Disables chart point downsampling for exact rendering.
    pub fn disable_downsampling(mut self) -> Self {
        self.options.max_render_points = None;
        self
    }

    /// Uses overlay chart rendering where series share the same baseline.
    pub fn overlay(mut self) -> Self {
        self.mode = AreaChartMode::Overlay;
        self
    }

    /// Uses stacked chart or area layout.
    pub fn stacked(mut self) -> Self {
        self.mode = AreaChartMode::Stacked;
        self
    }

    /// Selects the rendering mode used by this component.
    pub fn mode(mut self, mode: AreaChartMode) -> Self {
        self.mode = mode;
        self
    }

    /// Sets the stroke color used for the overlaid line path.
    pub fn line_stroke(mut self, enabled: bool) -> Self {
        self.line_stroke = enabled;
        self
    }

    /// Performs the series operation used by this component.
    pub fn series(&self) -> &[ChartSeries] {
        &self.series
    }

    /// Performs the options operation used by this component.
    pub fn options(&self) -> &ChartOptions {
        &self.options
    }

    /// Performs the area mode operation used by this component.
    pub fn area_mode(&self) -> AreaChartMode {
        self.mode
    }
}

impl IntoElement for AreaChart {
    type Element = Component<Self>;

    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

impl RenderOnce for AreaChart {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let palette = ChartPalette::from_config(cx.global::<Config>());
        let has_data = has_chart_data(&self.series);
        let height = self.options.height;
        let id = self.options.id.clone();
        let tooltip_id: SharedString = format!("{}-tooltip", id).into();
        _window.with_global_id(ElementId::from(id.clone()), |global_id, window| {
            window.with_element_state::<gpui::Entity<()>, _>(global_id, |previous, _| {
                let state = previous.unwrap_or_else(|| {
                    let tooltip_id = tooltip_id.clone();
                    cx.new(|cx| {
                        cx.on_release(move |_, cx| clear_tooltip(&tooltip_id, cx))
                            .detach();
                    })
                });
                (state.clone(), state)
            })
        });
        if !self.options.show_tooltip {
            clear_tooltip(&tooltip_id, cx);
        }

        let mut shell = div()
            .id(ElementId::from(id.clone()))
            .flex()
            .flex_col()
            .gap_2()
            .w_full()
            .p_3()
            .rounded_md()
            .border_1()
            .border_color(theme.neutral.border)
            .bg(theme.neutral.card);

        if !has_data {
            return shell
                .h(height)
                .items_center()
                .justify_center()
                .child(Empty::new().description("暂无图表数据"))
                .into_any_element();
        }

        if self.options.show_legend {
            shell = shell.child(render_legend(&self.series, &palette));
        }

        shell
            .child(render_area_canvas(
                self.series,
                self.options,
                palette,
                self.mode,
                self.line_stroke,
                self.smooth,
                self.stroke_width,
            ))
            .into_any_element()
    }
}

fn render_legend(series: &[ChartSeries], palette: &ChartPalette) -> impl IntoElement {
    Space::new()
        .wrap()
        .gap_md()
        .children(series.iter().enumerate().map(|(index, series)| {
            let color = series.color.unwrap_or_else(|| palette.series_color(index));
            Space::new()
                .gap_xs()
                .align_center()
                .child(
                    div()
                        .w(px(10.0))
                        .h(px(10.0))
                        .rounded_sm()
                        .bg(color.opacity(0.72)),
                )
                .child(Text::new(series.name.clone()).size(px(12.0)))
        }))
}

fn render_area_canvas(
    series: Vec<ChartSeries>,
    options: ChartOptions,
    palette: ChartPalette,
    mode: AreaChartMode,
    line_stroke: bool,
    smooth: bool,
    stroke_width: Pixels,
) -> impl IntoElement {
    let height = options.height;
    let bounds_cell: Rc<Cell<Bounds<Pixels>>> = Rc::new(Cell::new(Bounds::default()));
    let tooltip_bounds = bounds_cell.clone();
    // Both closures observe one immutable data set. Resolve its domain once
    // and share the original samples so pointer moves do not rescan the range.
    let domain = if mode == AreaChartMode::Stacked {
        options
            .y_domain
            .or_else(|| stacked_domain(&series))
            .map(|domain| normalized_domain_with_baseline(Some(domain), &[], true))
            .unwrap_or_else(|| normalized_domain_with_baseline(None, &series, true))
    } else {
        normalized_domain_with_baseline(options.y_domain, &series, true)
    };
    let series = Rc::new(series);
    let tooltip_series = series.clone();
    let tooltip_options = options.clone();
    let tooltip_mode = mode;
    let tooltip_id: SharedString = format!("{}-tooltip", options.id).into();
    let move_id = tooltip_id.clone();
    let chart = canvas(
        |_, _, _| (),
        move |bounds, _, window, cx| {
            let domain_len = label_domain_len(&series);
            if domain_len == 0 {
                return;
            }
            let axis_labels = collect_axis_labels(&series, options.max_axis_labels);

            let padding = options.padding;
            let left = bounds.left() + padding.left;
            let right = bounds.right() - padding.right;
            let top = bounds.top() + padding.top;
            let bottom = bounds.bottom() - padding.bottom;
            let width = (right - left).max(px(1.0));
            let plot_height = (bottom - top).max(px(1.0));

            let x = ScalePoint::from_len(domain_len, (0.0, width.as_f32()));
            let y = ScaleLinear::new(domain, (plot_height.as_f32(), 0.0));
            if options.show_grid || options.show_axis {
                paint_chart_frame(
                    &ChartFrameParams {
                        left,
                        top,
                        width,
                        height: plot_height,
                        labels: &axis_labels,
                        x: &x,
                        y: &y,
                        palette: &palette,
                        options: &options,
                    },
                    window,
                    cx,
                );
            }

            let paint_params = AreaPaintParams {
                left,
                top,
                plot_height,
                series: &series,
                x: &x,
                y: &y,
                palette: &palette,
                options: &options,
                line_stroke,
                smooth,
                stroke_width,
            };
            match mode {
                AreaChartMode::Overlay => paint_overlay_areas(&paint_params, window, cx),
                AreaChartMode::Stacked => paint_stacked_areas(&paint_params, window, cx),
            }
        },
    )
    .w_full()
    .h(height);

    div()
        .relative()
        .w_full()
        .h(height)
        .on_mouse_move(move |event, _, cx| {
            if !tooltip_options.show_tooltip || tooltip_mode != AreaChartMode::Overlay {
                clear_tooltip(&move_id, cx);
                return;
            }
            let bounds = tooltip_bounds.get();
            if bounds.size.width <= px(0.0) || bounds.size.height <= px(0.0) {
                clear_tooltip(&move_id, cx);
                return;
            }
            let padding = tooltip_options.padding;
            let plot_width =
                (bounds.size.width.as_f32() - padding.left.as_f32() - padding.right.as_f32())
                    .max(1.0);
            let plot_height =
                (bounds.size.height.as_f32() - padding.top.as_f32() - padding.bottom.as_f32())
                    .max(1.0);
            let local_x = (event.position.x - bounds.left() - padding.left).as_f32();
            let local_y = (event.position.y - bounds.top() - padding.top).as_f32();
            let Some(hit) = nearest_cartesian_hit_point(
                &tooltip_series,
                domain,
                plot_width,
                plot_height,
                local_x,
                local_y,
                tooltip_options.tooltip_hit_radius.as_f32(),
            ) else {
                clear_tooltip(&move_id, cx);
                return;
            };
            set_active_tooltip(
                TooltipData {
                    id: move_id.clone(),
                    content: format_hit_tooltip(&hit, tooltip_options.y_format),
                    anchor_bounds: Bounds::new(
                        point(event.position.x - px(1.0), event.position.y - px(1.0)),
                        size(px(2.0), px(2.0)),
                    ),
                    placement: Placement::Top,
                    offset: px(8.0),
                },
                cx,
            );
        })
        .child(ChartBoundsTracker::new(chart, bounds_cell).with_tooltip_id(tooltip_id))
}

// Match the hit test at explicit domain edges and keep both sides of a
// stacked band inside the plot even when a cumulative value overflows it.
fn area_y(y: &ScaleLinear, height: Pixels, value: f64) -> f32 {
    y.tick(value).clamp(0.0, height.as_f32())
}

fn sampled_point_indices(
    labels_len: usize,
    series: &[ChartSeries],
    max_points: Option<usize>,
) -> Vec<usize> {
    let comparison_scale = series
        .iter()
        .flat_map(|series| series.points.iter())
        .filter(|point| point.is_finite())
        .map(|point| point.value.abs())
        .fold(1.0_f64, f64::max);
    downsample_index_range(
        labels_len,
        |index| {
            series
                .iter()
                .filter_map(|series| series.points.get(index))
                .filter(|point| point.is_finite())
                .map(|point| point.value.abs() / comparison_scale)
                .sum::<f64>()
        },
        max_points,
    )
    .into_iter()
    .map(|(index, _)| index)
    .collect()
}

/// Shared geometry and styling parameters for overlay and stacked area painting.
///
/// Bundling these fields avoids excessive positional arguments on internal paint helpers.
struct AreaPaintParams<'a> {
    left: Pixels,
    top: Pixels,
    plot_height: Pixels,
    series: &'a [ChartSeries],
    x: &'a ScalePoint,
    y: &'a ScaleLinear,
    palette: &'a ChartPalette,
    options: &'a ChartOptions,
    line_stroke: bool,
    smooth: bool,
    stroke_width: Pixels,
}

fn paint_overlay_areas(params: &AreaPaintParams<'_>, window: &mut Window, cx: &mut App) {
    let AreaPaintParams {
        left,
        top,
        plot_height,
        series,
        x,
        y,
        palette,
        options,
        line_stroke,
        smooth,
        stroke_width,
    } = *params;
    let baseline = y.tick(0.0).clamp(0.0, plot_height.as_f32());
    for (series_index, current) in series.iter().enumerate() {
        let fallback = palette.series_color(series_index);
        let color = current.resolved_stroke_color(fallback);
        let fill_color = current.resolved_fill_color(fallback);
        let current_smooth = current.smooth.unwrap_or(smooth);
        let current_stroke_width = current.stroke_width.unwrap_or(stroke_width);
        let sampled_values = downsample_indexed_values(
            &current.points,
            |chart_point| chart_point.value,
            options.max_render_points,
        );
        let point_data = sampled_values
            .into_iter()
            .filter_map(|(index, value)| {
                let x_pos = x.tick_index(index)?;
                Some((
                    gpui::point(left + px(x_pos), top + px(area_y(y, plot_height, value))),
                    value,
                ))
            })
            .collect::<Vec<_>>();
        let points = point_data
            .iter()
            .map(|(position, _)| *position)
            .collect::<Vec<_>>();
        let area = if current_smooth {
            smooth_area_path(&points, top + px(baseline))
        } else {
            area_path(&points, top + px(baseline))
        };
        if let Some(path) = area {
            window.paint_path(path, fill_color.opacity(0.26));
        }
        if line_stroke {
            if let Some(path) = line_soft_edge_path(&points, current_stroke_width, current_smooth) {
                window.paint_path(path, color.opacity(0.20));
            }
            let line = if current_smooth {
                smooth_line_path(&points, current_stroke_width)
            } else {
                line_path(&points, current_stroke_width)
            };
            if let Some(path) = line {
                window.paint_path(path, color);
            }
        }
        if options.show_value_labels {
            let value_label_indices = sparse_indices(point_data.len(), options.max_value_labels);
            for (position, value) in value_label_indices
                .into_iter()
                .filter_map(|index| point_data.get(index))
            {
                paint_chart_label_aligned(
                    format_value_label(
                        *value,
                        series_total(current),
                        options.y_format,
                        &options.value_label_options,
                    ),
                    gpui::point(position.x - px(18.0), position.y - px(20.0)),
                    palette.label,
                    gpui::TextAlign::Center,
                    Some(px(36.0)),
                    window,
                    cx,
                );
            }
        }
    }
}

fn paint_stacked_areas(params: &AreaPaintParams<'_>, window: &mut Window, cx: &mut App) {
    let AreaPaintParams {
        left,
        top,
        plot_height,
        series,
        x,
        y,
        palette,
        options,
        line_stroke,
        smooth: _smooth,
        stroke_width,
    } = *params;
    let labels_len = series
        .iter()
        .map(|series| series.points.len())
        .max()
        .unwrap_or(0);
    let sampled_indices = sampled_point_indices(labels_len, series, options.max_render_points);
    let mut previous = vec![(0.0_f64, 0.0_f64); labels_len];
    for (series_index, current) in series.iter().enumerate() {
        let fallback = palette.series_color(series_index);
        let color = current.resolved_stroke_color(fallback);
        let fill_color = current.resolved_fill_color(fallback);
        let current_stroke_width = current.stroke_width.unwrap_or(stroke_width);
        let mut lower = Vec::new();
        let mut upper = Vec::new();
        for (point_index, from, to) in stacked_area_bands(current, &sampled_indices, &mut previous)
        {
            if let Some(x_pos) = x.tick_index(point_index) {
                lower.push((
                    left.as_f32() + x_pos,
                    top.as_f32() + area_y(y, plot_height, from),
                ));
                upper.push((
                    left.as_f32() + x_pos,
                    top.as_f32() + area_y(y, plot_height, to),
                ));
            }
        }
        let lower = finite_line_points(lower);
        let upper = finite_line_points(upper);
        if let Some(path) = stacked_area_path(&lower, &upper) {
            window.paint_path(path, fill_color.opacity(0.32));
        }
        if line_stroke {
            if let Some(path) = line_soft_edge_path(&upper, current_stroke_width, false) {
                window.paint_path(path, color.opacity(0.20));
            }
            if let Some(path) = line_path(&upper, current_stroke_width) {
                window.paint_path(path, color);
            }
        }
        if options.show_value_labels {
            let value_label_indices = sparse_indices(upper.len(), options.max_value_labels);
            for sample_index in value_label_indices {
                let Some(position) = upper.get(sample_index) else {
                    continue;
                };
                let Some(&point_index) = sampled_indices.get(sample_index) else {
                    continue;
                };
                let value = current
                    .points
                    .get(point_index)
                    .filter(|point| point.is_finite())
                    .map(|point| point.value)
                    .unwrap_or(0.0);
                paint_chart_label_aligned(
                    format_value_label(
                        value,
                        series_total(current),
                        options.y_format,
                        &options.value_label_options,
                    ),
                    gpui::point(position.x - px(18.0), position.y - px(20.0)),
                    palette.label,
                    gpui::TextAlign::Center,
                    Some(px(36.0)),
                    window,
                    cx,
                );
            }
        }
    }
}

fn stacked_area_bands<'a>(
    current: &'a ChartSeries,
    sampled_indices: &'a [usize],
    previous: &'a mut [(f64, f64)],
) -> impl Iterator<Item = (usize, f64, f64)> + 'a {
    sampled_indices.iter().map(move |&point_index| {
        let value = current
            .points
            .get(point_index)
            .filter(|point| point.is_finite())
            .map(|point| point.value)
            .unwrap_or(0.0);
        let base = if value >= 0.0 {
            &mut previous[point_index].0
        } else {
            &mut previous[point_index].1
        };
        let from = *base;
        *base = finite_stack_sum(*base, value);
        (point_index, from, *base)
    })
}

fn stacked_area_path(
    lower: &[gpui::Point<Pixels>],
    upper: &[gpui::Point<Pixels>],
) -> Option<gpui::Path> {
    let first = *upper.first()?;
    if lower.is_empty() || upper.len() != lower.len() {
        return None;
    }
    let mut builder = gpui::PathBuilder::fill();
    builder.move_to(first);
    for point in upper.iter().skip(1) {
        builder.line_to(*point);
    }
    for point in lower.iter().rev() {
        builder.line_to(*point);
    }
    builder.close();
    builder.build().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chart::ChartPoint;

    #[test]
    fn dense_area_fill_respects_the_plot_and_sample_budget() {
        let y = ScaleLinear::new((-10.0, 10.0), (120.0, 0.0));
        for len in [1_000, 10_000, 100_000] {
            let x = ScalePoint::from_len(len, (0.0, 480.0));
            // Force clipping on both sides while keeping the endpoints and
            // the source length independent of the path complexity.
            let series = ChartSeries::new(
                "overlay",
                (0..len).map(|i| ChartPoint::new("sample", if i % 2 == 0 { 50.0 } else { -50.0 })),
            );
            let points = downsample_indexed_values(&series.points, |p| p.value, Some(48))
                .into_iter()
                .map(|(i, value)| {
                    point(
                        px(x.tick_index(i).unwrap()),
                        px(area_y(&y, px(120.0), value)),
                    )
                })
                .collect::<Vec<_>>();
            assert!(points.len() <= 48);
            let path = area_path(&points, px(60.0)).unwrap();
            let (bounds, curves) = crate::path_test_support::geometry(&path);
            assert_eq!((bounds.top(), bounds.bottom()), (px(0.0), px(120.0)));
            assert!(curves.len() <= points.len() + 3);
        }
    }

    #[test]
    fn stacked_sampling_retains_cancelling_spike_and_overflowing_endpoints()
    -> Result<(), Box<dyn std::error::Error>> {
        let series = [1.0, -1.0].map(|sign| {
            ChartSeries::new(
                "signed",
                (0..100).map(|index| {
                    let value = if index == 50 { 1e308 } else { 1.0 };
                    ChartPoint::new("sample", sign * value)
                }),
            )
        });
        let indices = sampled_point_indices(100, &series, Some(8));
        assert!(indices.len() <= 8);
        assert_eq!(indices.first(), Some(&0));
        assert_eq!(indices.last(), Some(&99));
        assert!(indices.contains(&50));
        let extremes = [1.0, 1.0, -1.0, -1.0].map(|sign| {
            ChartSeries::new(
                "extreme",
                [
                    ChartPoint::new("a", sign * 1e308),
                    ChartPoint::new("b", sign * 1e308),
                ],
            )
        });
        assert_eq!(sampled_point_indices(2, &extremes, Some(8)), [0, 1]);
        let mut previous = [(0.0, 0.0); 2];
        let domain =
            stacked_domain(&extremes).ok_or("extreme stacked series should have a domain")?;
        let scale = ScaleLinear::new(domain, (100.0, 0.0));
        for current in &extremes {
            let bands = stacked_area_bands(current, &[0, 1], &mut previous).collect::<Vec<_>>();
            let lower = bands
                .iter()
                .map(|(index, from, _)| point(px(*index as f32 * 100.0), px(scale.tick(*from))))
                .collect::<Vec<_>>();
            let upper = bands
                .iter()
                .map(|(index, _, to)| point(px(*index as f32 * 100.0), px(scale.tick(*to))))
                .collect::<Vec<_>>();
            let path = stacked_area_path(&lower, &upper)
                .ok_or("extreme stacked bands should form an area path")?;
            let (bounds, _) = crate::path_test_support::geometry(&path);
            assert!(bounds.top() >= px(0.0));
            assert!(bounds.bottom() <= px(100.0));
            assert!(bounds.size.height > px(0.0));
        }
        assert_eq!(previous, [(f64::MAX, -f64::MAX); 2]);
        Ok(())
    }

    #[test]
    fn stacked_sampling_retains_cancelling_spike_after_common_scaling() {
        let series = [1.0, -1.0].map(|sign| {
            ChartSeries::new(
                "signed",
                (0..100).map(|index| {
                    let magnitude = if index == 50 { f64::MAX } else { 1e308 };
                    ChartPoint::new("sample", sign * magnitude)
                }),
            )
        });
        assert_eq!(
            sampled_point_indices(100, &series, Some(8)),
            [0, 1, 34, 50, 67, 99]
        );
    }

    fn signed_series() -> Vec<ChartSeries> {
        vec![
            ChartSeries::new(
                "Positive",
                [ChartPoint::new("A", 10.0), ChartPoint::new("B", 8.0)],
            ),
            ChartSeries::new(
                "Negative",
                [ChartPoint::new("A", -5.0), ChartPoint::new("B", -3.0)],
            ),
            ChartSeries::new(
                "More positive",
                [ChartPoint::new("A", 2.0), ChartPoint::new("B", 4.0)],
            ),
        ]
    }

    #[test]
    fn stacked_area_bands_keep_signed_render_boundaries() {
        let series = signed_series();
        let mut previous = [(0.0, 0.0); 2];
        let indices = [0, 1];
        let domain = stacked_domain(&series).unwrap();
        let x = ScalePoint::from_len(2, (0.0, 100.0));
        let y = ScaleLinear::new(domain, (170.0, 0.0));
        for (series_index, (current, expected)) in series
            .iter()
            .zip([
                [(0, 0.0, 10.0), (1, 0.0, 8.0)],
                [(0, 0.0, -5.0), (1, 0.0, -3.0)],
                [(0, 10.0, 12.0), (1, 8.0, 12.0)],
            ])
            .enumerate()
        {
            let bands = stacked_area_bands(current, &indices, &mut previous).collect::<Vec<_>>();
            assert_eq!(bands.as_slice(), &expected);
            let lower = bands
                .iter()
                .map(|(index, from, _)| point(px(x.tick_index(*index).unwrap()), px(y.tick(*from))))
                .collect::<Vec<_>>();
            let upper = bands
                .iter()
                .map(|(index, _, to)| point(px(x.tick_index(*index).unwrap()), px(y.tick(*to))))
                .collect::<Vec<_>>();
            let path = stacked_area_path(&lower, &upper).unwrap();
            let (bounds, _) = crate::path_test_support::geometry(&path);
            if series_index == 1 {
                assert_eq!(bounds.top(), px(y.tick(0.0)));
                assert_eq!(bounds.bottom(), px(y.tick(-5.0)));
            } else {
                assert!(bounds.bottom() <= px(y.tick(0.0)));
            }
        }
        assert_eq!(previous, [(12.0, -5.0), (12.0, -3.0)]);
        assert_eq!(domain, (-5.0, 12.0));
    }

    #[test]
    fn stacked_area_bands_preserve_indices_and_missing_nonfinite_zero_policy() {
        let series = [
            ChartSeries::new(
                "Base",
                [10.0, 20.0, 30.0, 40.0]
                    .into_iter()
                    .map(|value| ChartPoint::new("base", value)),
            ),
            ChartSeries::new(
                "Negative",
                [-5.0, f64::NAN, f64::NEG_INFINITY, -2.0]
                    .into_iter()
                    .map(|value| ChartPoint::new("different label", value)),
            ),
            ChartSeries::new(
                "Mixed",
                [2.0, f64::NAN, -4.0]
                    .into_iter()
                    .map(|value| ChartPoint::new("mixed", value)),
            ),
            ChartSeries::new(
                "Short",
                [f64::NAN, 3.0, f64::INFINITY]
                    .into_iter()
                    .map(|value| ChartPoint::new("short", value)),
            ),
            ChartSeries::new(
                "Zero",
                [0.0, 0.0, -0.0, 0.0]
                    .into_iter()
                    .map(|value| ChartPoint::new("zero", value)),
            ),
        ];
        let indices = [0, 2, 3];
        let mut previous = [(0.0, 0.0); 4];
        for (current, expected) in series.iter().zip([
            [(0, 0.0, 10.0), (2, 0.0, 30.0), (3, 0.0, 40.0)],
            [(0, 0.0, -5.0), (2, 30.0, 30.0), (3, 0.0, -2.0)],
            [(0, 10.0, 12.0), (2, 0.0, -4.0), (3, 40.0, 40.0)],
            [(0, 12.0, 12.0), (2, 30.0, 30.0), (3, 40.0, 40.0)],
            [(0, 12.0, 12.0), (2, 30.0, 30.0), (3, 40.0, 40.0)],
        ]) {
            assert_eq!(
                stacked_area_bands(current, &indices, &mut previous)
                    .collect::<Vec<_>>()
                    .as_slice(),
                &expected
            );
        }
        assert_eq!(
            previous,
            [(12.0, -5.0), (0.0, 0.0), (30.0, -4.0), (40.0, -2.0)]
        );
    }

    #[test]
    fn stacked_area_bands_accumulate_negative_only_and_leave_empty_samples_alone() {
        let series = [
            ChartSeries::new(
                "First",
                [ChartPoint::new("A", -2.0), ChartPoint::new("B", -3.0)],
            ),
            ChartSeries::new(
                "Second",
                [ChartPoint::new("A", -4.0), ChartPoint::new("B", -1.0)],
            ),
        ];
        let mut previous = [(0.0, 0.0); 2];
        assert_eq!(
            stacked_area_bands(&series[0], &[0, 1], &mut previous).collect::<Vec<_>>(),
            [(0, 0.0, -2.0), (1, 0.0, -3.0)]
        );
        assert_eq!(
            stacked_area_bands(&series[1], &[0, 1], &mut previous).collect::<Vec<_>>(),
            [(0, -2.0, -6.0), (1, -3.0, -4.0)]
        );
        assert!(
            stacked_area_bands(&series[0], &[], &mut previous)
                .next()
                .is_none()
        );
        assert_eq!(previous, [(0.0, -6.0), (0.0, -4.0)]);
    }

    struct SignedAreaCanvasFixture {
        mode: AreaChartMode,
    }

    impl gpui::Render for SignedAreaCanvasFixture {
        fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
            let mut options = ChartOptions::default();
            options.id = "signed-area-policy".into();
            options.height = px(240.0);
            options.y_domain = Some((-5.0, 12.0));
            options.show_axis = false;
            options.show_grid = false;
            options.show_value_labels = false;
            let palette = ChartPalette::from_config(cx.global::<Config>());
            div()
                .w(px(640.0))
                .h(px(240.0))
                .debug_selector(|| "signed-area-canvas".to_string())
                .child(render_area_canvas(
                    signed_series(),
                    options,
                    palette,
                    self.mode,
                    true,
                    false,
                    px(2.0),
                ))
        }
    }

    #[gpui::test]
    fn signed_area_keeps_overlay_hover_and_stacked_tooltip_exclusion(
        cx: &mut gpui::TestAppContext,
    ) {
        let result = signed_area_keeps_overlay_hover_and_stacked_tooltip_exclusion_inner(cx);
        assert!(
            result.is_ok(),
            "signed area tooltip test failed: {result:?}"
        );
    }

    fn signed_area_keeps_overlay_hover_and_stacked_tooltip_exclusion_inner(
        cx: &mut gpui::TestAppContext,
    ) -> Result<(), Box<dyn std::error::Error>> {
        cx.update(crate::init_liora);
        for mode in [AreaChartMode::Overlay, AreaChartMode::Stacked] {
            let handle = cx.add_window(|_, _| SignedAreaCanvasFixture { mode });
            let mut window = gpui::VisualTestContext::from_window(handle.into(), cx);
            window.update(|window, cx| window.draw(cx));
            let bounds = window
                .debug_bounds("signed-area-canvas")
                .ok_or("signed area canvas bounds are missing")?;
            let padding = ChartOptions::default().padding;
            let plot_height = (bounds.size.height - padding.top - padding.bottom).as_f32();
            let y = ScaleLinear::new((-5.0, 12.0), (plot_height, 0.0));
            let position = bounds.origin + point(padding.left, padding.top + px(y.tick(10.0)));
            window.simulate_mouse_move(position, None, gpui::Modifiers::default());
            let tooltip = window.update(|_, cx| {
                cx.global::<liora_core::ActiveTooltip>()
                    .0
                    .iter()
                    .find(|tooltip| tooltip.id == "signed-area-policy-tooltip")
                    .map(|tooltip| tooltip.content.clone())
            });
            match mode {
                AreaChartMode::Overlay => assert!(
                    tooltip
                        .as_ref()
                        .is_some_and(|content| content.contains("Positive"))
                ),
                AreaChartMode::Stacked => assert!(tooltip.is_none()),
            }
        }
        Ok(())
    }

    fn sample_series() -> Vec<ChartSeries> {
        vec![ChartSeries::new(
            "Visitors",
            [ChartPoint::new("Mon", 120.0), ChartPoint::new("Tue", 180.0)],
        )]
    }

    #[test]
    fn area_chart_builder_tracks_options_and_mode() {
        let chart = AreaChart::new(sample_series())
            .id("traffic-area")
            .height(px(320.0))
            .show_grid(false)
            .show_axis(false)
            .show_legend(false)
            .y_domain(0.0, 500.0)
            .line_stroke(false)
            .show_value_labels(false)
            .show_tooltip(false)
            .tooltip_hit_radius(px(20.0))
            .value_label_content(ChartValueLabelContent::Percentage)
            .value_label_placement(ChartValueLabelPlacement::OutsideFree)
            .percentage_decimals(2)
            .smooth(true)
            .stroke_width(px(3.0))
            .max_render_points(600)
            .max_axis_labels(6)
            .max_value_labels(10)
            .stacked();

        assert_eq!(chart.options().id, SharedString::from("traffic-area"));
        assert_eq!(chart.options().height, px(320.0));
        assert!(!chart.options().show_grid);
        assert!(!chart.options().show_axis);
        assert!(!chart.options().show_legend);
        assert_eq!(chart.options().y_domain, Some((0.0, 500.0)));
        assert!(!chart.options().show_value_labels);
        assert!(!chart.options().show_tooltip);
        assert_eq!(chart.options().tooltip_hit_radius, px(20.0));
        assert_eq!(
            chart.options().value_label_options.content,
            ChartValueLabelContent::Percentage
        );
        assert_eq!(
            chart.options().value_label_options.placement,
            ChartValueLabelPlacement::OutsideFree
        );
        assert_eq!(chart.options().value_label_options.percentage_decimals, 2);
        assert_eq!(chart.area_mode(), AreaChartMode::Stacked);
        assert!(!chart.line_stroke);
        assert!(chart.smooth);
        assert_eq!(chart.stroke_width, px(3.0));
        assert_eq!(chart.options().max_render_points, Some(600));
        assert_eq!(chart.options().max_axis_labels, 6);
        assert_eq!(chart.options().max_value_labels, 10);
    }

    #[test]
    fn area_chart_keeps_series_data() {
        let chart = AreaChart::new(sample_series());
        assert_eq!(chart.series().len(), 1);
        assert_eq!(chart.series()[0].name, SharedString::from("Visitors"));
    }

    struct PublicAreaChartFixture {
        chart: Option<AreaChart>,
    }

    impl gpui::Render for PublicAreaChartFixture {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            div().size_full().child(self.chart.clone().map_or_else(
                || div().into_any_element(),
                |chart| {
                    div()
                        .debug_selector(|| "public-area-chart-fixture".to_string())
                        .child(
                            chart
                                .id("public-area-tooltip-regression")
                                .height(px(240.0))
                                .show_axis(false)
                                .show_grid(false)
                                .show_legend(false)
                                .show_value_labels(false)
                                .into_any_element(),
                        )
                        .into_any_element()
                },
            ))
        }
    }

    fn public_area_chart(mode: AreaChartMode, values: [f64; 3], color: gpui::Hsla) -> AreaChart {
        let points = ["A", "B", "C"]
            .into_iter()
            .zip(values)
            .map(|(label, value)| crate::ChartPoint::new(label, value));
        let series = ChartSeries::new("Revenue", points)
            .stroke_color(color)
            .fill_color(color.opacity(0.8));
        let second = ChartSeries::new(
            "Costs",
            [
                ChartPoint::new("A", 10.0),
                ChartPoint::new("B", 15.0),
                ChartPoint::new("C", 8.0),
            ],
        )
        .stroke_color(gpui::blue())
        .fill_color(gpui::blue().opacity(0.8));
        AreaChart::new([series, second])
            .id("public-area-tooltip-regression")
            .mode(mode)
            .height(px(240.0))
            .y_domain(0.0, 100.0)
            .show_tooltip(true)
    }

    #[gpui::test]
    fn public_area_chart_tooltip_tracks_data_mode_and_removal(cx: &mut gpui::TestAppContext) {
        let result = public_area_chart_tooltip_tracks_data_mode_and_removal_inner(cx);
        assert!(
            result.is_ok(),
            "public area chart tooltip test failed: {result:?}"
        );
    }

    fn public_area_chart_tooltip_tracks_data_mode_and_removal_inner(
        cx: &mut gpui::TestAppContext,
    ) -> Result<(), Box<dyn std::error::Error>> {
        cx.update(crate::init_liora);
        let handle = cx.add_window(|_, _| PublicAreaChartFixture {
            chart: Some(public_area_chart(
                AreaChartMode::Overlay,
                [20.0, 80.0, 35.0],
                gpui::red(),
            )),
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), cx);
        window.update(|window, cx| {
            window.resize(gpui::size(px(640.0), px(300.0)));
            window.draw(cx);
        });
        let chart_bounds = window
            .debug_bounds("public-area-chart-fixture")
            .ok_or("public area chart fixture bounds are missing")?;
        let padding = ChartOptions::default().padding;
        let shell_inset = px(12.0) + px(1.0);
        let plot_height = px(240.0) - padding.top - padding.bottom;
        let y_domain = normalized_domain_with_baseline(
            Some((0.0, 100.0)),
            &[ChartSeries::new(
                "Revenue",
                [20.0, 80.0, 35.0]
                    .into_iter()
                    .enumerate()
                    .map(|(index, value)| crate::ChartPoint::new(["A", "B", "C"][index], value)),
            )],
            true,
        );
        let y = ScaleLinear::new(y_domain, (plot_height.as_f32(), 0.0));
        let hover_position = chart_bounds.origin
            + point(
                shell_inset + padding.left,
                shell_inset + padding.top + px(y.tick(20.0)),
            );
        window.simulate_mouse_move(hover_position, None, gpui::Modifiers::default());
        let original_tooltip = window.update(|_, cx| {
            cx.global::<liora_core::ActiveTooltip>()
                .0
                .iter()
                .find(|tooltip| tooltip.id == "public-area-tooltip-regression-tooltip")
                .map(|tooltip| tooltip.content.clone())
        });
        assert!(
            original_tooltip
                .as_deref()
                .is_some_and(|content| content.contains("20"))
        );

        handle.update(&mut window, |fixture, _, cx| {
            fixture.chart = Some(public_area_chart(
                AreaChartMode::Overlay,
                [70.0, 25.0, 90.0],
                gpui::red(),
            ));
            cx.notify();
        })?;
        window.update(|window, cx| window.draw(cx));
        let away_position = chart_bounds.origin + point(px(1.0), px(1.0));
        let refreshed_hover_position = chart_bounds.origin
            + point(
                shell_inset + padding.left,
                shell_inset + padding.top + px(y.tick(70.0)),
            );
        window.simulate_mouse_move(away_position, None, gpui::Modifiers::default());
        window.simulate_mouse_move(refreshed_hover_position, None, gpui::Modifiers::default());
        let changed_data_tooltip = window.update(|_, cx| {
            cx.global::<liora_core::ActiveTooltip>()
                .0
                .iter()
                .find(|tooltip| tooltip.id == "public-area-tooltip-regression-tooltip")
                .map(|tooltip| tooltip.content.clone())
        });
        assert!(
            changed_data_tooltip
                .as_deref()
                .is_some_and(|content| content.contains("70"))
        );
        let tooltip_before_stacked_mode = window.update(|_, cx| {
            cx.global::<liora_core::ActiveTooltip>()
                .0
                .iter()
                .any(|tooltip| tooltip.id == "public-area-tooltip-regression-tooltip")
        });
        assert!(tooltip_before_stacked_mode);

        handle.update(&mut window, |fixture, _, cx| {
            fixture.chart = Some(public_area_chart(
                AreaChartMode::Stacked,
                [70.0, 25.0, 90.0],
                gpui::red(),
            ));
            cx.notify();
        })?;
        window.update(|window, cx| window.draw(cx));
        window.simulate_mouse_move(hover_position, None, gpui::Modifiers::default());
        let stacked_tooltip = window.update(|_, cx| {
            cx.global::<liora_core::ActiveTooltip>()
                .0
                .iter()
                .find(|tooltip| tooltip.id == "public-area-tooltip-regression-tooltip")
                .map(|tooltip| tooltip.content.clone())
        });
        assert!(stacked_tooltip.is_none());

        handle.update(&mut window, |fixture, _, cx| {
            fixture.chart = Some(public_area_chart(
                AreaChartMode::Overlay,
                [70.0, 25.0, 90.0],
                gpui::red(),
            ));
            cx.notify();
        })?;
        window.update(|window, cx| window.draw(cx));
        window.simulate_mouse_move(away_position, None, gpui::Modifiers::default());
        window.simulate_mouse_move(refreshed_hover_position, None, gpui::Modifiers::default());
        let tooltip_before_removal = window.update(|_, cx| {
            cx.global::<liora_core::ActiveTooltip>()
                .0
                .iter()
                .find(|tooltip| tooltip.id == "public-area-tooltip-regression-tooltip")
                .map(|tooltip| tooltip.content.clone())
        });
        assert!(tooltip_before_removal.is_some());
        let active_tooltip_before_removal = window.update(|_, cx| {
            cx.global::<liora_core::ActiveTooltip>()
                .0
                .iter()
                .any(|tooltip| tooltip.id == "public-area-tooltip-regression-tooltip")
        });
        assert!(active_tooltip_before_removal);

        handle.update(&mut window, |fixture, _, cx| {
            fixture.chart = None;
            cx.notify();
        })?;
        window.update(|window, cx| window.draw(cx));
        let tooltip_after_removal = window.update(|_, cx| {
            cx.global::<liora_core::ActiveTooltip>()
                .0
                .iter()
                .any(|tooltip| tooltip.id == "public-area-tooltip-regression-tooltip")
        });
        assert!(!tooltip_after_removal);
        assert!(window.debug_bounds("public-area-chart-fixture").is_none());
        window.simulate_mouse_move(refreshed_hover_position, None, gpui::Modifiers::default());
        assert!(window.update(|_, cx| { cx.global::<liora_core::ActiveTooltip>().0.is_empty() }));

        handle.update(&mut window, |fixture, _, cx| {
            fixture.chart = Some(public_area_chart(
                AreaChartMode::Overlay,
                [70.0, 25.0, 90.0],
                gpui::red(),
            ));
            cx.notify();
        })?;
        window.update(|window, cx| window.draw(cx));
        assert!(window.debug_bounds("public-area-chart-fixture").is_some());
        window.simulate_mouse_move(away_position, None, gpui::Modifiers::default());
        window.simulate_mouse_move(refreshed_hover_position, None, gpui::Modifiers::default());
        assert!(window.update(|_, cx| {
            cx.global::<liora_core::ActiveTooltip>()
                .0
                .iter()
                .any(|tooltip| tooltip.id == "public-area-tooltip-regression-tooltip")
        }));
        Ok(())
    }

    #[gpui::test]
    fn disabling_area_chart_tooltip_clears_active_tooltip(cx: &mut gpui::TestAppContext) {
        let result = disabling_area_chart_tooltip_clears_active_tooltip_inner(cx);
        assert!(
            result.is_ok(),
            "disabling area chart tooltip test failed: {result:?}"
        );
    }

    fn disabling_area_chart_tooltip_clears_active_tooltip_inner(
        cx: &mut gpui::TestAppContext,
    ) -> Result<(), Box<dyn std::error::Error>> {
        cx.update(crate::init_liora);
        let handle = cx.add_window(|_, _| PublicAreaChartFixture {
            chart: Some(public_area_chart(
                AreaChartMode::Overlay,
                [20.0, 80.0, 35.0],
                gpui::red(),
            )),
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), cx);
        window.update(|window, cx| {
            window.resize(gpui::size(px(640.0), px(300.0)));
            window.draw(cx);
        });
        let chart_bounds = window
            .debug_bounds("public-area-chart-fixture")
            .ok_or("public area chart fixture bounds are missing")?;
        let padding = ChartOptions::default().padding;
        let shell_inset = px(12.0) + px(1.0);
        let plot_height = px(240.0) - padding.top - padding.bottom;
        let y_domain = normalized_domain_with_baseline(
            Some((0.0, 100.0)),
            &[ChartSeries::new(
                "Revenue",
                [20.0, 80.0, 35.0]
                    .into_iter()
                    .enumerate()
                    .map(|(index, value)| crate::ChartPoint::new(["A", "B", "C"][index], value)),
            )],
            true,
        );
        let y = ScaleLinear::new(y_domain, (plot_height.as_f32(), 0.0));
        let hover_position = chart_bounds.origin
            + point(
                shell_inset + padding.left,
                shell_inset + padding.top + px(y.tick(20.0)),
            );
        window.simulate_mouse_move(hover_position, None, gpui::Modifiers::default());
        assert!(window.update(|_, cx| {
            cx.global::<liora_core::ActiveTooltip>()
                .0
                .iter()
                .any(|tooltip| tooltip.id == "public-area-tooltip-regression-tooltip")
        }));

        handle.update(&mut window, |fixture, _, cx| {
            fixture.chart = Some(
                public_area_chart(AreaChartMode::Overlay, [20.0, 80.0, 35.0], gpui::red())
                    .show_tooltip(false),
            );
            cx.notify();
        })?;
        window.update(|window, cx| window.draw(cx));

        assert!(!window.update(|_, cx| {
            cx.global::<liora_core::ActiveTooltip>()
                .0
                .iter()
                .any(|tooltip| tooltip.id == "public-area-tooltip-regression-tooltip")
        }));
        Ok(())
    }

    #[test]
    fn stacked_area_samples_indices_from_total_series_shape() {
        let series = [
            ChartSeries::new(
                "a",
                (0..1_000).map(|index| ChartPoint::new(format!("T{index}"), index as f64)),
            ),
            ChartSeries::new(
                "b",
                (0..1_000).map(|index| {
                    let value = if index == 500 { 10_000.0 } else { 1.0 };
                    ChartPoint::new(format!("T{index}"), value)
                }),
            ),
        ];
        let indices = sampled_point_indices(1_000, &series, Some(80));

        assert!(indices.len() <= 80);
        assert_eq!(indices.first(), Some(&0));
        assert_eq!(indices.last(), Some(&999));
        assert!(indices.contains(&500));
    }
}
