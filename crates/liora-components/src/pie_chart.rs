//! Pie Chart module.
//!
//! This public module implements the Liora pie and ring chart components. It keeps the reusable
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
    ChartBoundsTracker, ChartHitPoint, ChartPalette, ChartSeries, ChartValueLabelContent,
    ChartValueLabelOptions, ChartValueLabelPlacement, format_hit_tooltip, format_value_label,
    has_chart_data,
};
use crate::chart_frame::paint_chart_label_aligned;
use crate::{Empty, Space, Text};
use gpui::{
    App, Bounds, ElementId, Hsla, InteractiveElement, IntoElement, ParentElement, Pixels, Point,
    RenderOnce, SharedString, Styled, ViewElement as Component, Window, canvas, div, point, px,
    size,
};
use liora_core::{Config, Placement, TooltipData, clear_tooltip, set_active_tooltip, unique_id};
use std::cell::Cell;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq, Eq)]
/// Configuration options for pie chart label options rendering and interaction behavior.
pub struct PieChartLabelOptions {
    /// Machine-readable value represented by this item.
    pub value: ChartValueLabelOptions,
}

impl Default for PieChartLabelOptions {
    fn default() -> Self {
        Self {
            value: ChartValueLabelOptions {
                content: ChartValueLabelContent::ValueOverTotalAndPercentage,
                placement: ChartValueLabelPlacement::Auto,
                percentage_decimals: 1,
                outside_threshold_degrees: 28,
            },
        }
    }
}

#[derive(Clone)]
/// Fluent native GPUI component for rendering Liora pie chart.
pub struct PieChart {
    slices: Vec<ChartSeries>,
    id: SharedString,
    height: Pixels,
    show_legend: bool,
    show_value_labels: bool,
    label_options: PieChartLabelOptions,
    show_tooltip: bool,
    tooltip_hit_radius: Pixels,
}

#[derive(Clone)]
/// Fluent native GPUI component for rendering Liora ring chart.
pub struct RingChart {
    slices: Vec<ChartSeries>,
    id: SharedString,
    height: Pixels,
    show_legend: bool,
    show_value_labels: bool,
    label_options: PieChartLabelOptions,
    show_tooltip: bool,
    tooltip_hit_radius: Pixels,
    inner_ratio: f32,
    external_legend: Option<RingExternalLegendOptions>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Options that control ring external legend layout behavior.
pub enum RingExternalLegendLayout {
    /// Lays out content in the vertical direction.
    Vertical,
    /// Lays out content in the horizontal direction.
    Horizontal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Options that control ring external legend side behavior.
pub enum RingExternalLegendSide {
    /// Places the overlay to the left of the anchor.
    Left,
    /// Places the overlay to the right of the anchor.
    Right,
}

#[derive(Clone, Debug, PartialEq)]
/// Fluent native GPUI component for rendering Liora pie slice hit region.
pub struct PieSliceHitRegion {
    /// Index of the series associated with a chart hit target.
    pub series_index: usize,
    /// Display name of the chart series associated with a hit target.
    pub series_name: SharedString,
    /// User-facing label rendered for this item.
    pub label: SharedString,
    /// Machine-readable value represented by this item.
    pub value: f64,
    /// Starting angle of a pie or ring slice in degrees.
    pub start_deg: f32,
    /// Ending angle of a pie or ring slice in degrees.
    pub end_deg: f32,
    /// Inner radius of a ring slice in pixels.
    pub inner_radius: f32,
    /// Outer radius of a pie or ring slice in pixels.
    pub outer_radius: f32,
}

/// Performs the pie slice hit regions operation used by this component.
pub fn pie_slice_hit_regions(
    slices: &[ChartSeries],
    inner_ratio: f32,
    outer_radius: f32,
) -> Vec<PieSliceHitRegion> {
    if slices.is_empty() || !outer_radius.is_finite() || outer_radius <= 0.0 {
        return Vec::new();
    }

    let inner_radius = (outer_radius * inner_ratio.clamp(0.0, 0.95)).max(0.0);
    let mut regions = Vec::new();
    for (series_index, value, start, end) in slice_angles(slices) {
        let series = &slices[series_index];
        let label = series
            .finite_points()
            .next()
            .map(|point| point.label.clone())
            .unwrap_or_else(|| series.name.clone());
        regions.push(PieSliceHitRegion {
            series_index,
            series_name: series.name.clone(),
            label,
            value,
            start_deg: start,
            end_deg: end,
            inner_radius,
            outer_radius,
        });
    }
    regions
}

/// Finds the nearest pie slice hit point for pointer interaction.
pub fn nearest_pie_slice_hit_point(
    slices: &[ChartSeries],
    inner_ratio: f32,
    outer_radius: f32,
    center_x: f32,
    center_y: f32,
    pointer_x: f32,
    pointer_y: f32,
    hit_radius: f32,
) -> Option<ChartHitPoint> {
    if !center_x.is_finite()
        || !center_y.is_finite()
        || !pointer_x.is_finite()
        || !pointer_y.is_finite()
        || !hit_radius.is_finite()
        || hit_radius < 0.0
    {
        return None;
    }

    let dx = pointer_x - center_x;
    let dy = pointer_y - center_y;
    let radius = dx.hypot(dy);
    let mut angle = dy.atan2(dx).to_degrees();
    while angle < -90.0 {
        angle += 360.0;
    }
    while angle >= 270.0 {
        angle -= 360.0;
    }

    if !outer_radius.is_finite() || outer_radius <= 0.0 {
        return None;
    }
    // Every wedge shares the same radial bounds. Reject misses before scanning
    // series and avoid allocating a vector of labels for each pointer movement.
    let inner_radius = (outer_radius * inner_ratio.clamp(0.0, 0.95)).max(0.0);
    let distance = (inner_radius - radius).max(radius - outer_radius).max(0.0);
    if distance > hit_radius {
        return None;
    }
    let (series_index, value, start, end) =
        slice_angles(slices).find(|&(_, _, start, end)| angle >= start && angle <= end)?;
    let series = &slices[series_index];
    let point_index = series
        .points
        .iter()
        .position(|point| point.value.is_finite())?;
    let mid = ((start + end) * 0.5).to_radians();
    let midpoint = inner_radius + (outer_radius - inner_radius) * 0.5;
    Some(ChartHitPoint {
        series_index,
        point_index,
        series_name: series.name.clone(),
        label: series.points[point_index].label.clone(),
        value,
        x: center_x + midpoint * mid.cos(),
        y: center_y + midpoint * mid.sin(),
        distance,
    })
}

#[derive(Clone, Debug, PartialEq)]
/// Configuration options for ring external legend options rendering and interaction behavior.
pub struct RingExternalLegendOptions {
    layout: RingExternalLegendLayout,
    side: RingExternalLegendSide,
    content: ChartValueLabelContent,
    percentage_decimals: usize,
    max_items: Option<usize>,
}

impl Default for RingExternalLegendOptions {
    fn default() -> Self {
        Self {
            layout: RingExternalLegendLayout::Vertical,
            side: RingExternalLegendSide::Right,
            content: ChartValueLabelContent::ValueOverTotalAndPercentage,
            percentage_decimals: 1,
            max_items: None,
        }
    }
}

impl PieChart {
    /// Creates `PieChart` that renders the supplied slices collection.
    pub fn new(slices: impl IntoIterator<Item = ChartSeries>) -> Self {
        Self {
            slices: slices.into_iter().collect(),
            id: unique_id("pie-chart"),
            height: px(280.0),
            show_legend: true,
            show_value_labels: true,
            label_options: PieChartLabelOptions::default(),
            show_tooltip: true,
            tooltip_hit_radius: px(0.0),
        }
    }

    /// Assigns a stable element id used by GPUI state, hit testing, and automated interaction tests.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the component height token used during GPUI layout.
    pub fn height(mut self, height: impl Into<Pixels>) -> Self {
        self.height = height.into();
        self
    }

    /// Configures whether legend is visible in the rendered component.
    pub fn show_legend(mut self, show: bool) -> Self {
        self.show_legend = show;
        self
    }

    /// Configures whether value labels is visible in the rendered component.
    pub fn show_value_labels(mut self, show: bool) -> Self {
        self.show_value_labels = show;
        self
    }

    /// Configures whether tooltip is visible in the rendered component.
    pub fn show_tooltip(mut self, show: bool) -> Self {
        self.show_tooltip = show;
        self
    }

    /// Sets the pointer distance used when resolving chart tooltip hits.
    pub fn tooltip_hit_radius(mut self, radius: impl Into<Pixels>) -> Self {
        self.tooltip_hit_radius = radius.into().max(px(0.0));
        self
    }

    /// Configures whether percentage labels is visible in the rendered component.
    pub fn show_percentage_labels(mut self, show: bool) -> Self {
        self.label_options.value.content = if show {
            ChartValueLabelContent::ValueOverTotalAndPercentage
        } else {
            ChartValueLabelContent::ValueOverTotal
        };
        self
    }

    /// Chooses whether value labels show raw values, percentages, or both.
    pub fn value_label_content(mut self, content: ChartValueLabelContent) -> Self {
        self.label_options.value.content = content;
        self
    }

    /// Chooses where value labels are positioned relative to chart marks.
    pub fn value_label_placement(mut self, placement: ChartValueLabelPlacement) -> Self {
        self.label_options.value.placement = placement;
        self
    }

    /// Sets the number of fractional digits used for percentage labels.
    pub fn percentage_decimals(mut self, decimals: usize) -> Self {
        self.label_options.value.percentage_decimals = decimals.min(4);
        self
    }

    /// Sets the outside label threshold degrees value used by the component.
    pub fn outside_label_threshold_degrees(mut self, degrees: u16) -> Self {
        self.label_options.value.outside_threshold_degrees = degrees.min(120);
        self
    }

    /// Returns the label configuration currently used by the chart.
    pub fn label_options(&self) -> &PieChartLabelOptions {
        &self.label_options
    }

    /// Returns the immutable slice data rendered by the chart.
    pub fn slices(&self) -> &[ChartSeries] {
        &self.slices
    }
}

impl RingChart {
    /// Creates `RingChart` that renders the supplied slices collection.
    pub fn new(slices: impl IntoIterator<Item = ChartSeries>) -> Self {
        Self {
            slices: slices.into_iter().collect(),
            id: unique_id("ring-chart"),
            height: px(280.0),
            show_legend: true,
            show_value_labels: true,
            label_options: PieChartLabelOptions::default(),
            show_tooltip: true,
            tooltip_hit_radius: px(0.0),
            inner_ratio: 0.62,
            external_legend: None,
        }
    }

    /// Assigns a stable element id used by GPUI state, hit testing, and automated interaction tests.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the component height token used during GPUI layout.
    pub fn height(mut self, height: impl Into<Pixels>) -> Self {
        self.height = height.into();
        self
    }

    /// Configures whether legend is visible in the rendered component.
    pub fn show_legend(mut self, show: bool) -> Self {
        self.show_legend = show;
        self
    }

    /// Configures whether value labels is visible in the rendered component.
    pub fn show_value_labels(mut self, show: bool) -> Self {
        self.show_value_labels = show;
        self
    }

    /// Configures whether tooltip is visible in the rendered component.
    pub fn show_tooltip(mut self, show: bool) -> Self {
        self.show_tooltip = show;
        self
    }

    /// Sets the pointer distance used when resolving chart tooltip hits.
    pub fn tooltip_hit_radius(mut self, radius: impl Into<Pixels>) -> Self {
        self.tooltip_hit_radius = radius.into().max(px(0.0));
        self
    }

    /// Configures whether percentage labels is visible in the rendered component.
    pub fn show_percentage_labels(mut self, show: bool) -> Self {
        self.label_options.value.content = if show {
            ChartValueLabelContent::ValueOverTotalAndPercentage
        } else {
            ChartValueLabelContent::ValueOverTotal
        };
        self
    }

    /// Chooses whether value labels show raw values, percentages, or both.
    pub fn value_label_content(mut self, content: ChartValueLabelContent) -> Self {
        self.label_options.value.content = content;
        self
    }

    /// Chooses where value labels are positioned relative to chart marks.
    pub fn value_label_placement(mut self, placement: ChartValueLabelPlacement) -> Self {
        self.label_options.value.placement = placement;
        self
    }

    /// Sets the number of fractional digits used for percentage labels.
    pub fn percentage_decimals(mut self, decimals: usize) -> Self {
        self.label_options.value.percentage_decimals = decimals.min(4);
        self
    }

    /// Sets the outside label threshold degrees value used by the component.
    pub fn outside_label_threshold_degrees(mut self, degrees: u16) -> Self {
        self.label_options.value.outside_threshold_degrees = degrees.min(120);
        self
    }

    /// Returns the label configuration currently used by the chart.
    pub fn label_options(&self) -> &PieChartLabelOptions {
        &self.label_options
    }

    /// Sets the inner ratio value used by the component.
    pub fn inner_ratio(mut self, ratio: f32) -> Self {
        self.inner_ratio = ratio.clamp(0.2, 0.9);
        self
    }

    /// Sets the external legend value used by the component.
    pub fn external_legend(mut self, options: RingExternalLegendOptions) -> Self {
        self.external_legend = Some(options);
        self.show_value_labels = false;
        self.show_legend = false;
        self
    }

    /// Sets the external vertical legend value used by the component.
    pub fn external_vertical_legend(self) -> Self {
        self.external_legend(RingExternalLegendOptions::default())
    }

    /// Sets the external horizontal legend value used by the component.
    pub fn external_horizontal_legend(self) -> Self {
        self.external_legend(
            RingExternalLegendOptions::default().layout(RingExternalLegendLayout::Horizontal),
        )
    }

    /// Sets the external legend side value used by the component.
    pub fn external_legend_side(mut self, side: RingExternalLegendSide) -> Self {
        let mut options = self.external_legend.unwrap_or_default();
        options.side = side;
        self.external_legend = Some(options);
        self
    }

    /// Sets the external legend left value used by the component.
    pub fn external_legend_left(self) -> Self {
        self.external_legend_side(RingExternalLegendSide::Left)
    }

    /// Sets the external legend right value used by the component.
    pub fn external_legend_right(self) -> Self {
        self.external_legend_side(RingExternalLegendSide::Right)
    }

    /// Sets the external legend max items value used by the component.
    pub fn external_legend_max_items(mut self, max_items: usize) -> Self {
        let mut options = self.external_legend.unwrap_or_default();
        options.max_items = Some(max_items.max(1));
        self.external_legend = Some(options);
        self
    }

    /// Sets the external legend content value used by the component.
    pub fn external_legend_content(mut self, content: ChartValueLabelContent) -> Self {
        let mut options = self.external_legend.unwrap_or_default();
        options.content = content;
        self.external_legend = Some(options);
        self
    }

    /// Sets the external legend percentage decimals value used by the component.
    pub fn external_legend_percentage_decimals(mut self, decimals: usize) -> Self {
        let mut options = self.external_legend.unwrap_or_default();
        options.percentage_decimals = decimals.min(4);
        self.external_legend = Some(options);
        self
    }

    /// Returns the immutable slice data rendered by the chart.
    pub fn slices(&self) -> &[ChartSeries] {
        &self.slices
    }
}

impl RingExternalLegendOptions {
    /// Creates `RingExternalLegendOptions` with default theme-driven styling and no optional callbacks attached.
    pub fn new() -> Self {
        Self::default()
    }

    /// Selects the layout used by the component.
    pub fn layout(mut self, layout: RingExternalLegendLayout) -> Self {
        self.layout = layout;
        self
    }

    /// Uses vertical orientation or gradient direction.
    pub fn vertical(self) -> Self {
        self.layout(RingExternalLegendLayout::Vertical)
    }

    /// Uses horizontal orientation or gradient direction.
    pub fn horizontal(self) -> Self {
        self.layout(RingExternalLegendLayout::Horizontal)
    }

    /// Sets the side value used by the component.
    pub fn side(mut self, side: RingExternalLegendSide) -> Self {
        self.side = side;
        self
    }

    /// Applies the left preset.
    pub fn left(self) -> Self {
        self.side(RingExternalLegendSide::Left)
    }

    /// Applies the right preset.
    pub fn right(self) -> Self {
        self.side(RingExternalLegendSide::Right)
    }

    /// Sets the rendered content element or text for this component.
    pub fn content(mut self, content: ChartValueLabelContent) -> Self {
        self.content = content;
        self
    }

    /// Sets the number of fractional digits used for percentage labels.
    pub fn percentage_decimals(mut self, decimals: usize) -> Self {
        self.percentage_decimals = decimals.min(4);
        self
    }

    /// Sets the maximum items limit.
    pub fn max_items(mut self, max_items: usize) -> Self {
        self.max_items = Some(max_items.max(1));
        self
    }
}

impl IntoElement for PieChart {
    type Element = Component<Self>;

    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

impl IntoElement for RingChart {
    type Element = Component<Self>;

    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

impl RenderOnce for PieChart {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        render_shell(
            self.slices,
            self.id,
            self.height,
            self.show_legend,
            self.show_value_labels,
            self.label_options,
            self.show_tooltip,
            self.tooltip_hit_radius,
            0.0,
            None,
            cx,
        )
    }
}

impl RenderOnce for RingChart {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        render_shell(
            self.slices,
            self.id,
            self.height,
            self.show_legend,
            self.show_value_labels,
            self.label_options,
            self.show_tooltip,
            self.tooltip_hit_radius,
            self.inner_ratio,
            self.external_legend,
            cx,
        )
    }
}

fn render_shell(
    slices: Vec<ChartSeries>,
    id: SharedString,
    height: Pixels,
    show_legend: bool,
    show_value_labels: bool,
    label_options: PieChartLabelOptions,
    show_tooltip: bool,
    tooltip_hit_radius: Pixels,
    inner_ratio: f32,
    external_legend: Option<RingExternalLegendOptions>,
    cx: &mut App,
) -> impl IntoElement {
    let theme = cx.global::<Config>().theme.clone();
    let palette = ChartPalette::from_config(cx.global::<Config>());
    let has_data = has_chart_data(&slices);
    let tooltip_id: SharedString = format!("{}-tooltip", id).into();

    let mut shell = div()
        .id(ElementId::from(id))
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

    if show_legend {
        shell = shell.child(render_legend(&slices, &palette));
    }

    let canvas = render_canvas(
        slices.clone(),
        palette.clone(),
        theme.neutral.card,
        theme.neutral.inverted,
        inner_ratio,
        show_value_labels,
        label_options,
        tooltip_id,
        show_tooltip,
        tooltip_hit_radius,
        height,
    );

    match external_legend {
        Some(options) if options.layout == RingExternalLegendLayout::Vertical => {
            let legend = render_external_legend(&slices, &palette, options.clone());
            let content = div()
                .flex()
                .items_center()
                .gap_2()
                .children(match options.side {
                    RingExternalLegendSide::Left => vec![
                        legend.into_any_element(),
                        div().flex_none().w(height).child(canvas).into_any_element(),
                    ],
                    RingExternalLegendSide::Right => vec![
                        div().flex_none().w(height).child(canvas).into_any_element(),
                        legend.into_any_element(),
                    ],
                });
            shell.child(content).into_any_element()
        }
        Some(options) => shell
            .child(canvas)
            .child(render_external_legend(&slices, &palette, options))
            .into_any_element(),
        None => shell.child(canvas).into_any_element(),
    }
}

fn render_legend(series: &[ChartSeries], palette: &ChartPalette) -> impl IntoElement {
    Space::new()
        .wrap()
        .gap_md()
        .children(series.iter().enumerate().map(|(index, series)| {
            let color = series.resolved_fill_color(palette.series_color(index));
            Space::new()
                .gap_xs()
                .align_center()
                .child(div().w(px(10.0)).h(px(10.0)).rounded_sm().bg(color))
                .child(Text::new(series.name.clone()).size(px(12.0)))
        }))
}

fn render_external_legend(
    series: &[ChartSeries],
    palette: &ChartPalette,
    options: RingExternalLegendOptions,
) -> impl IntoElement {
    let totals = SliceLabelTotals::new(series);
    let items = series
        .iter()
        .enumerate()
        .filter_map(|(index, series)| {
            let value = series_value(series).max(0.0);
            (value > 0.0).then_some((index, series, value))
        })
        // Empty series must not consume visible legend slots.
        .take(options.max_items.unwrap_or(usize::MAX))
        .map(|(index, series, value)| {
            let color = series.resolved_fill_color(palette.series_color(index));
            let text = totals.format(
                value,
                &ChartValueLabelOptions {
                    content: options.content,
                    placement: ChartValueLabelPlacement::OutsideAligned,
                    percentage_decimals: options.percentage_decimals,
                    outside_threshold_degrees: 0,
                },
            );
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_3()
                .min_w(px(160.0))
                .child(
                    Space::new()
                        .gap_xs()
                        .align_center()
                        .child(div().w(px(10.0)).h(px(10.0)).rounded_full().bg(color))
                        .child(Text::new(series.name.clone()).size(px(12.0))),
                )
                .child(Text::new(text).size(px(12.0)))
        });

    match options.layout {
        RingExternalLegendLayout::Vertical => div()
            .flex()
            .flex_col()
            .gap_2()
            .flex_none()
            .w(px(180.0))
            .children(items),
        RingExternalLegendLayout::Horizontal => div()
            .flex()
            .gap_2()
            .w_full()
            .flex_row()
            .flex_wrap()
            .gap_4()
            .children(items),
    }
}

fn render_canvas(
    slices: Vec<ChartSeries>,
    palette: ChartPalette,
    hole_color: Hsla,
    label_on_fill: Hsla,
    inner_ratio: f32,
    show_value_labels: bool,
    label_options: PieChartLabelOptions,
    tooltip_id: SharedString,
    show_tooltip: bool,
    tooltip_hit_radius: Pixels,
    height: Pixels,
) -> impl IntoElement {
    let bounds_cell: Rc<Cell<Bounds<Pixels>>> = Rc::new(Cell::new(Bounds::default()));
    let tooltip_bounds = bounds_cell.clone();
    let tooltip_slices = slices.clone();
    let move_id = tooltip_id.clone();
    let chart = canvas(
        |_, _, _| (),
        move |bounds, _, window, cx| {
            let inset = if show_value_labels {
                px(56.0)
            } else {
                px(18.0)
            };
            let width = (bounds.right() - bounds.left() - inset * 2.0).max(px(1.0));
            let height = (bounds.bottom() - bounds.top() - inset * 2.0).max(px(1.0));
            let radius = (width.min(height).as_f32() / 2.0).max(1.0);
            let center = point(
                bounds.left() + width / 2.0 + inset,
                bounds.top() + height / 2.0 + inset,
            );

            let mut angles = slice_angles(&slices).peekable();
            if angles.peek().is_none() {
                return;
            }

            let mut slice_labels = Vec::new();
            for (index, value, start, end) in angles {
                let series = &slices[index];
                let color = series.resolved_fill_color(palette.series_color(index));
                if let Some(path) = pie_slice_path(center, radius, start, end) {
                    window.paint_path(path, color);
                }
                if show_value_labels {
                    slice_labels.push(SliceLabel {
                        start_deg: start,
                        end_deg: end,
                        value,
                        color,
                    });
                }
            }

            if inner_ratio > 0.0 {
                let hole_radius = (radius * inner_ratio).max(0.0);
                if let Some(path) = circle_path(center, hole_radius) {
                    window.paint_path(path, hole_color);
                }
            }

            if show_value_labels {
                let totals = SliceLabelTotals::new(&slices);
                for label in slice_labels {
                    paint_slice_value_label(
                        center,
                        radius,
                        inner_ratio,
                        label,
                        &totals,
                        &label_options,
                        &palette,
                        label_on_fill,
                        window,
                        cx,
                    );
                }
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
            if !show_tooltip {
                clear_tooltip(&move_id, cx);
                return;
            }
            let bounds = tooltip_bounds.get();
            if bounds.size.width <= px(0.0) || bounds.size.height <= px(0.0) {
                clear_tooltip(&move_id, cx);
                return;
            }
            let inset = if show_value_labels {
                px(56.0)
            } else {
                px(18.0)
            };
            let width = (bounds.right() - bounds.left() - inset * 2.0).max(px(1.0));
            let chart_height = (bounds.bottom() - bounds.top() - inset * 2.0).max(px(1.0));
            let radius = (width.min(chart_height).as_f32() / 2.0).max(1.0);
            let center = point(
                bounds.left() + width / 2.0 + inset,
                bounds.top() + chart_height / 2.0 + inset,
            );
            let Some(hit) = nearest_pie_slice_hit_point(
                &tooltip_slices,
                inner_ratio,
                radius,
                center.x.as_f32(),
                center.y.as_f32(),
                event.position.x.as_f32(),
                event.position.y.as_f32(),
                tooltip_hit_radius.as_f32(),
            ) else {
                clear_tooltip(&move_id, cx);
                return;
            };
            set_active_tooltip(
                TooltipData {
                    id: move_id.clone(),
                    content: format_hit_tooltip(&hit, None),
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

fn slice_angles(slices: &[ChartSeries]) -> impl Iterator<Item = (usize, f64, f32, f32)> + '_ {
    let scale = slices.iter().map(series_value).fold(0.0_f64, f64::max);
    let scaled_total = if scale > 0.0 {
        slices
            .iter()
            .map(|series| series_value(series) / scale)
            .sum::<f64>()
    } else {
        0.0
    };
    let mut cumulative = 0.0_f64;
    let mut start = -90.0_f32;
    slices
        .iter()
        .enumerate()
        .filter_map(move |(index, series)| {
            let value = series_value(series);
            if value <= 0.0 {
                return None;
            }
            // Round shared boundaries only once so the last edge closes at 270°.
            // A collapsed wedge has neither an independent label nor a hit region.
            cumulative += value / scale;
            let end = ((cumulative / scaled_total) * 360.0 - 90.0) as f32;
            if end <= start {
                return None;
            }
            let angles = (index, value, start, end);
            start = end;
            Some(angles)
        })
}

fn series_value(series: &ChartSeries) -> f64 {
    series
        .finite_points()
        .next()
        .map(|point| point.value.max(0.0))
        .unwrap_or(0.0)
}

fn series_total(series: &[ChartSeries]) -> f64 {
    series.iter().map(series_value).sum()
}

#[derive(Clone, Copy)]
struct SliceLabelTotals {
    total: f64,
    scale: f64,
    scaled_total: f64,
}

impl SliceLabelTotals {
    fn new(slices: &[ChartSeries]) -> Self {
        let total = series_total(slices);
        let (scale, scaled_total) = if total.is_infinite() {
            let scale = slices.iter().map(series_value).fold(0.0_f64, f64::max);
            let scaled_total = slices
                .iter()
                .map(|series| series_value(series) / scale)
                .sum();
            (scale, scaled_total)
        } else {
            (1.0, total)
        };
        Self {
            total,
            scale,
            scaled_total,
        }
    }

    fn format(self, value: f64, options: &ChartValueLabelOptions) -> SharedString {
        if self.total.is_finite()
            || matches!(
                options.content,
                ChartValueLabelContent::Value | ChartValueLabelContent::ValueOverTotal
            )
        {
            return format_value_label(value, self.total, None, options);
        }
        let mut percentage_options = *options;
        percentage_options.content = ChartValueLabelContent::Percentage;
        let percentage = format_value_label(
            value / self.scale,
            self.scaled_total,
            None,
            &percentage_options,
        );
        if options.content == ChartValueLabelContent::Percentage {
            return percentage;
        }
        let mut value_options = *options;
        value_options.content = match options.content {
            ChartValueLabelContent::ValueAndPercentage => ChartValueLabelContent::Value,
            _ => ChartValueLabelContent::ValueOverTotal,
        };
        let text = format_value_label(value, self.total, None, &value_options);
        format!("{text} ({percentage})").into()
    }
}

#[derive(Clone, Copy)]
struct SliceLabel {
    start_deg: f32,
    end_deg: f32,
    value: f64,
    color: Hsla,
}

fn paint_slice_value_label(
    center: Point<Pixels>,
    radius: f32,
    inner_ratio: f32,
    label: SliceLabel,
    totals: &SliceLabelTotals,
    options: &PieChartLabelOptions,
    palette: &ChartPalette,
    label_on_fill: Hsla,
    window: &mut Window,
    cx: &mut App,
) {
    let sweep = (label.end_deg - label.start_deg).abs();
    if sweep <= f32::EPSILON {
        return;
    }

    let mid_deg = (label.start_deg + label.end_deg) * 0.5;
    let text = totals.format(label.value, &options.value);
    let force_outside = matches!(
        options.value.placement,
        ChartValueLabelPlacement::OutsideFree | ChartValueLabelPlacement::OutsideAligned
    );
    if force_outside || sweep < options.value.outside_threshold_degrees as f32 {
        paint_outside_slice_label(
            center,
            radius,
            mid_deg,
            text,
            label.color,
            palette,
            options.value.placement,
            window,
            cx,
        );
        return;
    }

    let label_radius = if inner_ratio > 0.0 {
        radius * (inner_ratio + 1.0) * 0.5
    } else {
        radius * 0.62
    };
    let position = polar_point(center, label_radius, mid_deg);
    paint_chart_label_aligned(
        text,
        point(position.x - px(36.0), position.y - px(7.0)),
        label_on_fill,
        gpui::TextAlign::Center,
        Some(px(72.0)),
        window,
        cx,
    );
}

fn paint_outside_slice_label(
    center: Point<Pixels>,
    radius: f32,
    mid_deg: f32,
    text: SharedString,
    color: Hsla,
    palette: &ChartPalette,
    placement: ChartValueLabelPlacement,
    window: &mut Window,
    cx: &mut App,
) {
    let edge = polar_point(center, radius, mid_deg);
    let elbow = polar_point(center, radius + 14.0, mid_deg);
    let right_side = mid_deg.to_radians().cos() >= 0.0;
    let label_anchor = if placement == ChartValueLabelPlacement::OutsideAligned {
        point(
            center.x
                + if right_side {
                    px(radius + 62.0)
                } else {
                    px(-(radius + 62.0))
                },
            elbow.y,
        )
    } else {
        point(
            elbow.x + if right_side { px(34.0) } else { px(-34.0) },
            elbow.y,
        )
    };

    if let Some(path) = leader_line_path(edge, elbow, label_anchor) {
        window.paint_path(path, color.opacity(0.82));
    }

    let (origin, align) = if right_side {
        (
            point(label_anchor.x + px(4.0), label_anchor.y - px(7.0)),
            gpui::TextAlign::Left,
        )
    } else {
        (
            point(label_anchor.x - px(76.0), label_anchor.y - px(7.0)),
            gpui::TextAlign::Right,
        )
    };
    paint_chart_label_aligned(
        text,
        origin,
        palette.label,
        align,
        Some(px(72.0)),
        window,
        cx,
    );
}

fn leader_line_path(
    edge: Point<Pixels>,
    elbow: Point<Pixels>,
    label_anchor: Point<Pixels>,
) -> Option<gpui::Path> {
    let mut builder = gpui::PathBuilder::stroke(px(1.2));
    builder.move_to(edge);
    builder.line_to(elbow);
    builder.line_to(label_anchor);
    builder.build().ok()
}

fn pie_slice_path(
    center: Point<Pixels>,
    radius: f32,
    start_deg: f32,
    end_deg: f32,
) -> Option<gpui::Path> {
    if radius <= 0.0 || !radius.is_finite() || !start_deg.is_finite() || !end_deg.is_finite() {
        return None;
    }

    let sweep_deg = end_deg - start_deg;
    if sweep_deg.abs() >= 359.999 {
        return circle_path(center, radius);
    }

    let start = polar_point(center, radius, start_deg);
    let mut builder = gpui::PathBuilder::fill();
    builder.move_to(center);
    builder.line_to(start);
    append_arc(&mut builder, center, radius, start_deg, end_deg);
    builder.line_to(center);
    builder.close();
    Some(builder.build().ok()?)
}

fn circle_path(center: Point<Pixels>, radius: f32) -> Option<gpui::Path> {
    if radius <= 0.0 || !radius.is_finite() {
        return None;
    }

    let start = polar_point(center, radius, -90.0);
    let mid = polar_point(center, radius, 90.0);
    let mut builder = gpui::PathBuilder::fill();
    builder.move_to(start);
    builder.arc_to(point(px(radius), px(radius)), px(0.0), false, true, mid);
    builder.arc_to(point(px(radius), px(radius)), px(0.0), false, true, start);
    builder.close();
    builder.build().ok()
}

fn append_arc(
    builder: &mut gpui::PathBuilder,
    center: Point<Pixels>,
    radius: f32,
    start_deg: f32,
    end_deg: f32,
) {
    let sweep_deg = end_deg - start_deg;
    let large_arc = sweep_deg.abs() > 180.0;
    let sweep = sweep_deg >= 0.0;
    let end = polar_point(center, radius, end_deg);
    builder.arc_to(
        point(px(radius), px(radius)),
        px(0.0),
        large_arc,
        sweep,
        end,
    );
}

fn polar_point(center: Point<Pixels>, radius: f32, deg: f32) -> Point<Pixels> {
    let radians = deg.to_radians();
    point(
        center.x + px(radius * radians.cos()),
        center.y + px(radius * radians.sin()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chart::ChartPoint;

    fn styled_slices() -> Vec<ChartSeries> {
        vec![
            ChartSeries::new("Fill", [ChartPoint::new("A", 30.0)]).fill_color(gpui::red()),
            ChartSeries::new("Color", [ChartPoint::new("B", 20.0)]).color(gpui::blue()),
            ChartSeries::new("Both", [ChartPoint::new("C", 40.0)])
                .color(gpui::blue())
                .fill_color(gpui::green()),
            ChartSeries::new("Fallback", [ChartPoint::new("D", 10.0)]),
        ]
    }

    struct StyledChartFixture {
        ring: bool,
        height: Pixels,
        show_legend: bool,
        external_legend: Option<RingExternalLegendOptions>,
    }

    impl gpui::Render for StyledChartFixture {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            let chart = if self.ring {
                let mut chart = RingChart::new(styled_slices())
                    .id("styled-chart-fixture")
                    .height(self.height)
                    .show_legend(self.show_legend)
                    .show_value_labels(false);
                if let Some(options) = &self.external_legend {
                    chart = chart.external_legend(options.clone());
                }
                chart.into_any_element()
            } else {
                PieChart::new(styled_slices())
                    .id("styled-chart-fixture")
                    .height(self.height)
                    .show_legend(self.show_legend)
                    .show_value_labels(false)
                    .into_any_element()
            };
            div().flex().flex_col().items_start().child(
                div()
                    .debug_selector(|| "styled-chart-fixture".to_string())
                    .w(px(760.0))
                    .child(chart),
            )
        }
    }

    fn styled_chart_window(
        cx: &mut gpui::TestAppContext,
        ring: bool,
        height: Pixels,
        show_legend: bool,
        external_legend: Option<RingExternalLegendOptions>,
    ) -> gpui::VisualTestContext {
        let handle = cx.add_window(|_, _| StyledChartFixture {
            ring,
            height,
            show_legend,
            external_legend,
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), cx);
        window.update(|window, cx| window.draw(cx));
        window
    }

    #[gpui::test]
    fn custom_fill_colors_reach_ordinary_and_external_legend_swatches(
        cx: &mut gpui::TestAppContext,
    ) {
        cx.update(crate::init_liora);
        let fallback =
            cx.update(|cx| ChartPalette::from_config(cx.global::<Config>()).series_color(3));
        let expected =
            [gpui::red(), gpui::blue(), gpui::green(), fallback].map(gpui::Background::from);
        for (ring, legend) in [
            (false, None),
            (true, None),
            (true, Some(RingExternalLegendOptions::new().left())),
            (true, Some(RingExternalLegendOptions::new().right())),
            (
                true,
                Some(RingExternalLegendOptions::new().layout(RingExternalLegendLayout::Horizontal)),
            ),
        ] {
            let mut window = styled_chart_window(cx, ring, px(240.0), true, legend);
            let swatches = window.update(|window, _| {
                let swatch_size = 10.0 * window.scale_factor();
                window
                    .painted_quads()
                    .into_iter()
                    .filter(|quad| {
                        quad.bounds.size.width.0 == swatch_size
                            && quad.bounds.size.height.0 == swatch_size
                    })
                    .map(|quad| quad.background)
                    .collect::<Vec<_>>()
            });
            assert_eq!(swatches, expected);
        }

        let styled = styled_slices();
        let plain = styled
            .iter()
            .cloned()
            .map(|mut series| {
                series.color = None;
                series.fill_color = None;
                series
            })
            .collect::<Vec<_>>();
        for inner_ratio in [0.0, 0.62] {
            let regions = pie_slice_hit_regions(&styled, inner_ratio, 100.0);
            assert_eq!(regions, pie_slice_hit_regions(&plain, inner_ratio, 100.0));
            for region in regions {
                let position = polar_point(
                    point(px(0.0), px(0.0)),
                    (region.inner_radius + region.outer_radius) / 2.0,
                    (region.start_deg + region.end_deg) / 2.0,
                );
                let hit = nearest_pie_slice_hit_point(
                    &styled,
                    inner_ratio,
                    100.0,
                    0.0,
                    0.0,
                    position.x.as_f32(),
                    position.y.as_f32(),
                    0.0,
                );
                assert_eq!(
                    hit.map(|hit| (hit.series_index, hit.value)),
                    Some((region.series_index, region.value))
                );
            }
        }
    }

    struct EmptyPieFixture {
        height: Pixels,
    }

    impl gpui::Render for EmptyPieFixture {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            div()
                .id("empty-public-pie-surface")
                .debug_selector(|| "empty-public-pie-surface".to_string())
                .w(px(760.0))
                .child(
                    PieChart::new([
                        ChartSeries::new("zero", [ChartPoint::new("value", 0.0)]),
                        ChartSeries::new("invalid", [ChartPoint::new("value", f64::NAN)]),
                    ])
                    .id("empty-public-pie")
                    .height(self.height)
                    .show_tooltip(false),
                )
        }
    }

    #[gpui::test]
    fn empty_public_pie_chart_renders_without_value_labels_for_nonpositive_data(
        cx: &mut gpui::TestAppContext,
    ) {
        cx.update(crate::init_liora);
        let height = px(180.0);
        let handle = cx.add_window(|_, _| EmptyPieFixture { height });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), cx);
        window.update(|window, cx| window.draw(cx));

        let bounds = window
            .debug_bounds("empty-public-pie-surface")
            .expect("public empty PieChart surface");
        assert!(bounds.size.height > px(0.0));
        assert!(bounds.size.width > px(0.0));
        assert!(
            window
                .update(|window, _| window.painted_underlines())
                .is_empty(),
            "empty data must not paint value-label text"
        );
    }

    #[gpui::test]
    fn vertical_external_legend_preserves_configured_canvas_height(cx: &mut gpui::TestAppContext) {
        cx.update(crate::init_liora);
        let mut previous: Option<(Pixels, Pixels)> = None;
        for height in [px(240.0), px(340.0), px(420.0)] {
            let mut plain = styled_chart_window(cx, true, height, false, None);
            let expected = plain
                .debug_bounds("styled-chart-fixture")
                .unwrap()
                .size
                .height;
            if let Some((old_height, old_bounds)) = previous {
                assert_eq!(expected - old_bounds, height - old_height);
            }
            previous = Some((height, expected));
            for side in [RingExternalLegendSide::Left, RingExternalLegendSide::Right] {
                let mut external = styled_chart_window(
                    cx,
                    true,
                    height,
                    false,
                    Some(RingExternalLegendOptions::new().side(side)),
                );
                assert_eq!(
                    external
                        .debug_bounds("styled-chart-fixture")
                        .unwrap()
                        .size
                        .height,
                    expected,
                    "height={height:?}, side={side:?}"
                );
            }
        }
    }

    #[gpui::test]
    fn configured_external_ring_height_keeps_hover_and_hole_geometry_consistent(
        cx: &mut gpui::TestAppContext,
    ) {
        cx.update(crate::init_liora);
        let height = px(420.0);
        let mut window = styled_chart_window(
            cx,
            true,
            height,
            false,
            Some(RingExternalLegendOptions::new().right()),
        );
        let bounds = window.debug_bounds("styled-chart-fixture").unwrap();
        let center = bounds.origin + point(height / 2.0, height / 2.0);
        let position = polar_point(center, height.as_f32() * 0.38, -36.0);
        window.simulate_mouse_move(position, None, gpui::Modifiers::default());
        let content = window.update(|_, cx| {
            cx.global::<liora_core::ActiveTooltip>()
                .0
                .iter()
                .find(|tooltip| tooltip.id == "styled-chart-fixture-tooltip")
                .map(|tooltip| tooltip.content.clone())
        });
        assert_eq!(content, Some("Fill · A: 30".into()));
        window.simulate_mouse_move(center, None, gpui::Modifiers::default());
        window.update(|_, cx| {
            assert!(
                cx.global::<liora_core::ActiveTooltip>()
                    .0
                    .iter()
                    .all(|tooltip| tooltip.id != "styled-chart-fixture-tooltip")
            );
        });
    }

    fn slices() -> Vec<ChartSeries> {
        vec![
            ChartSeries::new("A", [ChartPoint::new("A", 30.0)]),
            ChartSeries::new("B", [ChartPoint::new("B", 20.0)]),
            ChartSeries::new("C", [ChartPoint::new("C", 50.0)]),
        ]
    }

    #[test]
    fn pie_chart_tracks_slices() {
        let chart = PieChart::new(slices())
            .id("pie")
            .height(px(240.0))
            .show_legend(false)
            .show_value_labels(false)
            .show_tooltip(false)
            .tooltip_hit_radius(px(6.0))
            .show_percentage_labels(false)
            .percentage_decimals(2)
            .outside_label_threshold_degrees(36);
        assert_eq!(chart.slices().len(), 3);
        assert!(!chart.show_value_labels);
        assert!(!chart.show_tooltip);
        assert_eq!(chart.tooltip_hit_radius, px(6.0));
        assert!(!matches!(
            chart.label_options().value.content,
            ChartValueLabelContent::ValueOverTotalAndPercentage
        ));
        assert_eq!(chart.label_options().value.percentage_decimals, 2);
        assert_eq!(chart.label_options().value.outside_threshold_degrees, 36);
    }

    #[test]
    fn ring_chart_tracks_inner_ratio() {
        let chart = RingChart::new(slices())
            .inner_ratio(0.5)
            .show_value_labels(false)
            .show_tooltip(false)
            .tooltip_hit_radius(px(8.0))
            .percentage_decimals(3);
        assert_eq!(chart.slices().len(), 3);
        assert!(chart.inner_ratio >= 0.2 && chart.inner_ratio <= 0.9);
        assert!(!chart.show_value_labels);
        assert!(!chart.show_tooltip);
        assert_eq!(chart.tooltip_hit_radius, px(8.0));
        assert_eq!(chart.label_options().value.percentage_decimals, 3);
    }

    #[test]
    fn ring_chart_external_legend_disables_inline_labels() {
        let chart = RingChart::new(slices())
            .external_horizontal_legend()
            .external_legend_content(ChartValueLabelContent::Percentage)
            .external_legend_percentage_decimals(2);
        assert!(!chart.show_legend);
        assert!(!chart.show_value_labels);
        let options = chart.external_legend.unwrap();
        assert_eq!(options.layout, RingExternalLegendLayout::Horizontal);
        assert_eq!(options.side, RingExternalLegendSide::Right);
        assert_eq!(options.content, ChartValueLabelContent::Percentage);
        assert_eq!(options.percentage_decimals, 2);
    }

    #[test]
    fn ring_chart_external_legend_tracks_side_and_limit() {
        let chart = RingChart::new(slices())
            .external_vertical_legend()
            .external_legend_left()
            .external_legend_max_items(2);
        let options = chart.external_legend.unwrap();
        assert_eq!(options.layout, RingExternalLegendLayout::Vertical);
        assert_eq!(options.side, RingExternalLegendSide::Left);
        assert_eq!(options.max_items, Some(2));
    }

    #[test]
    fn slice_labels_use_value_total_and_configurable_percentage_precision() {
        let totals = SliceLabelTotals::new(&[
            ChartSeries::new("A", [ChartPoint::new("A", 1.0)]),
            ChartSeries::new("B", [ChartPoint::new("B", 2.0)]),
        ]);
        let options = PieChartLabelOptions {
            value: ChartValueLabelOptions {
                percentage_decimals: 2,
                ..PieChartLabelOptions::default().value
            },
        };
        assert_eq!(
            totals.format(1.0, &options.value),
            SharedString::from("1 / 3 (33.33%)")
        );

        let options = PieChartLabelOptions {
            value: ChartValueLabelOptions {
                content: ChartValueLabelContent::ValueOverTotal,
                ..PieChartLabelOptions::default().value
            },
        };
        assert_eq!(
            totals.format(1.0, &options.value),
            SharedString::from("1 / 3")
        );
    }

    #[test]
    fn overflowing_slice_totals_keep_percentage_labels_proportional() {
        for weights in [
            [1e308, 1e308],
            [f64::MAX, f64::MAX],
            [f64::MAX, f64::MAX / 2.0],
        ] {
            let slices = weights
                .map(|weight| ChartSeries::new("weight", [ChartPoint::new("value", weight)]));
            let totals = SliceLabelTotals::new(&slices);
            let expected = if weights[0] == weights[1] {
                "50.00%"
            } else {
                "66.67%"
            };
            for content in [
                ChartValueLabelContent::Percentage,
                ChartValueLabelContent::ValueAndPercentage,
                ChartValueLabelContent::ValueOverTotalAndPercentage,
            ] {
                let options = ChartValueLabelOptions {
                    content,
                    percentage_decimals: 2,
                    ..PieChartLabelOptions::default().value
                };
                let label = totals.format(weights[0], &options);
                if content == ChartValueLabelContent::Percentage {
                    assert_eq!(label.as_ref(), expected);
                } else {
                    let raw_options = ChartValueLabelOptions {
                        content: if content == ChartValueLabelContent::ValueAndPercentage {
                            ChartValueLabelContent::Value
                        } else {
                            ChartValueLabelContent::ValueOverTotal
                        },
                        ..options
                    };
                    let raw = format_value_label(weights[0], f64::INFINITY, None, &raw_options);
                    assert_eq!(label.as_ref(), format!("{raw} ({expected})"));
                }
            }
        }
    }

    #[test]
    fn slice_percentage_labels_preserve_finite_and_first_finite_weight_rules() {
        for weights in [
            [1.0, 3.0],
            [1e-20, 3e-20],
            [f64::from_bits(1), f64::from_bits(3)],
        ] {
            let slices = [
                ChartSeries::new(
                    "ignored",
                    [
                        ChartPoint::new("first", -1.0),
                        ChartPoint::new("later", 50.0),
                    ],
                ),
                ChartSeries::new(
                    "quarter",
                    [
                        ChartPoint::new("invalid", f64::NAN),
                        ChartPoint::new("selected", weights[0]),
                    ],
                ),
                ChartSeries::new("rest", [ChartPoint::new("rest", weights[1])]),
            ];
            let totals = SliceLabelTotals::new(&slices);
            let options = ChartValueLabelOptions {
                content: ChartValueLabelContent::Percentage,
                percentage_decimals: 2,
                ..PieChartLabelOptions::default().value
            };
            assert_eq!(totals.format(weights[0], &options).as_ref(), "25.00%");
            assert_eq!(totals.format(weights[1], &options).as_ref(), "75.00%");
        }
    }

    #[test]
    fn multiple_extreme_slice_percentages_keep_zero_and_non_finite_filtering() {
        let mut slices = vec![
            ChartSeries::new(
                "negative",
                [
                    ChartPoint::new("first", -1.0),
                    ChartPoint::new("later", f64::MAX),
                ],
            ),
            ChartSeries::new(
                "zero",
                [
                    ChartPoint::new("first", 0.0),
                    ChartPoint::new("later", f64::MAX),
                ],
            ),
            ChartSeries::new(
                "invalid",
                [
                    ChartPoint::new("nan", f64::NAN),
                    ChartPoint::new("infinity", f64::INFINITY),
                    ChartPoint::new("negative-infinity", f64::NEG_INFINITY),
                ],
            ),
        ];
        slices.extend((0..4).map(|index| {
            ChartSeries::new(
                format!("quarter-{index}"),
                [
                    ChartPoint::new("infinity", f64::INFINITY),
                    ChartPoint::new("selected", f64::MAX),
                ],
            )
        }));
        let totals = SliceLabelTotals::new(&slices);
        let options = ChartValueLabelOptions {
            content: ChartValueLabelContent::Percentage,
            percentage_decimals: 2,
            ..PieChartLabelOptions::default().value
        };
        for slice in &slices[3..] {
            assert_eq!(
                totals.format(series_value(slice), &options).as_ref(),
                "25.00%"
            );
        }
        for slice in &slices[..3] {
            assert_eq!(
                totals.format(series_value(slice), &options).as_ref(),
                "0.00%"
            );
        }
        let regions = pie_slice_hit_regions(&slices, 0.62, 100.0);
        assert_eq!(regions.len(), 4);
        for (index, region) in regions.iter().enumerate() {
            assert_eq!(region.series_index, index + 3);
            assert_eq!(region.end_deg - region.start_deg, 90.0);
        }
    }

    #[test]
    fn pie_slice_hit_testing_returns_slice_under_pointer() -> Result<(), Box<dyn std::error::Error>>
    {
        let regions = pie_slice_hit_regions(&slices(), 0.0, 100.0);
        assert_eq!(regions.len(), 3);
        assert_eq!(regions[0].series_name, SharedString::from("A"));
        assert_eq!(regions[0].start_deg, -90.0);
        assert!((regions[0].end_deg - 18.0).abs() < 0.001);

        let hit = nearest_pie_slice_hit_point(&slices(), 0.0, 100.0, 0.0, 0.0, 70.0, -70.0, 0.0)
            .ok_or("pointer inside first slice should hit")?;
        assert_eq!(hit.series_index, 0);
        assert_eq!(hit.series_name, SharedString::from("A"));
        assert_eq!(hit.label, SharedString::from("A"));
        assert_eq!(hit.value, 30.0);
        Ok(())
    }

    #[test]
    fn ring_slice_hit_testing_excludes_inner_hole_and_hits_ring_segment()
    -> Result<(), Box<dyn std::error::Error>> {
        assert_eq!(
            nearest_pie_slice_hit_point(&slices(), 0.62, 100.0, 0.0, 0.0, 0.0, 0.0, 0.0),
            None
        );

        let hit = nearest_pie_slice_hit_point(&slices(), 0.62, 100.0, 0.0, 0.0, 70.0, -70.0, 0.0)
            .ok_or("pointer inside ring segment should hit")?;
        assert_eq!(hit.series_index, 0);
        Ok(())
    }

    fn assert_weight_geometry(values: &[f64], expected: &[(usize, f32, f32)]) {
        let slices = values
            .iter()
            .enumerate()
            .map(|(index, value)| {
                ChartSeries::new(format!("slice-{index}"), [ChartPoint::new("value", *value)])
            })
            .collect::<Vec<_>>();
        let center = point(px(10.0), px(20.0));

        for inner_ratio in [0.0, 0.62] {
            let regions = pie_slice_hit_regions(&slices, inner_ratio, 100.0);
            assert_eq!(regions.len(), expected.len());
            let painted_angles = slice_angles(&slices).collect::<Vec<_>>();
            assert_eq!(
                painted_angles,
                regions
                    .iter()
                    .map(|region| (
                        region.series_index,
                        region.value,
                        region.start_deg,
                        region.end_deg,
                    ))
                    .collect::<Vec<_>>()
            );
            for (region, &(index, start_deg, end_deg)) in regions.iter().zip(expected) {
                assert_eq!(region.series_index, index);
                assert_eq!(region.value, values[index]);
                assert!((region.start_deg - start_deg).abs() < 0.001);
                assert!((region.end_deg - end_deg).abs() < 0.001);
                assert_eq!(region.inner_radius, 100.0 * inner_ratio);
                assert_eq!(region.outer_radius, 100.0);
                assert!(
                    pie_slice_path(center, 100.0, region.start_deg, region.end_deg).is_some(),
                    "each hit region must form a drawable slice"
                );

                let pointer = polar_point(center, 80.0, (start_deg + end_deg) * 0.5);
                let hit = nearest_pie_slice_hit_point(
                    &slices,
                    inner_ratio,
                    100.0,
                    10.0,
                    20.0,
                    pointer.x.as_f32(),
                    pointer.y.as_f32(),
                    0.0,
                );
                assert_eq!(
                    hit.map(|hit| (hit.series_index, hit.value)),
                    Some((index, values[index]))
                );
            }
            if expected.is_empty() || inner_ratio > 0.0 {
                assert!(
                    nearest_pie_slice_hit_point(
                        &slices,
                        inner_ratio,
                        100.0,
                        10.0,
                        20.0,
                        10.0,
                        20.0,
                        0.0,
                    )
                    .is_none()
                );
            }
        }
    }

    #[test]
    fn pie_chart_tiny_weights_have_drawable_hit_geometry() {
        for values in [[1.0e-20, 3.0e-20], [f64::from_bits(1), f64::from_bits(3)]] {
            assert_weight_geometry(&values, &[(0, -90.0, 0.0), (1, 0.0, 270.0)]);
        }
        assert_weight_geometry(&[f64::from_bits(1)], &[(0, -90.0, 270.0)]);
    }

    #[test]
    fn pie_chart_large_weights_have_drawable_hit_geometry() {
        for values in [[1.0e308, 1.0e308], [f64::MAX, f64::MAX]] {
            assert_weight_geometry(&values, &[(0, -90.0, 90.0), (1, 90.0, 270.0)]);
        }
    }

    #[test]
    fn pie_chart_geometry_ignores_non_positive_and_non_finite_weights() {
        assert_weight_geometry(
            &[
                f64::NAN,
                1.0e-20,
                f64::INFINITY,
                -1.0,
                3.0e-20,
                0.0,
                f64::NEG_INFINITY,
            ],
            &[(1, -90.0, 0.0), (4, 0.0, 270.0)],
        );
    }

    #[test]
    fn pie_chart_without_positive_weights_has_no_geometry() {
        for values in [
            vec![],
            vec![0.0, -0.0],
            vec![-1.0, -2.0],
            vec![f64::NAN, f64::INFINITY, f64::NEG_INFINITY],
        ] {
            assert_weight_geometry(&values, &[]);
        }
    }

    #[test]
    fn pie_chart_geometry_preserves_first_finite_point_selection() {
        let slices = [
            ChartSeries::new(
                "negative-first",
                [
                    ChartPoint::new("negative", -1.0),
                    ChartPoint::new("later", 9.0),
                ],
            ),
            ChartSeries::new(
                "invalid-first",
                [
                    ChartPoint::new("invalid", f64::NAN),
                    ChartPoint::new("selected", 1.0),
                ],
            ),
            ChartSeries::new(
                "first-only",
                [
                    ChartPoint::new("first", 3.0),
                    ChartPoint::new("later", 100.0),
                ],
            ),
        ];
        let angles = slice_angles(&slices).collect::<Vec<_>>();
        assert_eq!(angles, vec![(1, 1.0, -90.0, 0.0), (2, 3.0, 0.0, 270.0)]);
        let regions = pie_slice_hit_regions(&slices, 0.0, 100.0);
        assert_eq!(regions.len(), 2);
        assert_eq!(regions[0].label, SharedString::from("selected"));
        assert_eq!(regions[1].label, SharedString::from("first"));
    }

    #[test]
    fn thin_slice_spanning_zero_keeps_source_identity_and_closes_the_seam() {
        let slices = [
            ChartSeries::new("first", [ChartPoint::new("start", 89999.)]),
            ChartSeries::new(
                "peak",
                [
                    ChartPoint::new("missing", f64::NAN),
                    ChartPoint::new("selected", 2.),
                ],
            ),
            ChartSeries::new("rest", [ChartPoint::new("end", 269999.)]),
            ChartSeries::new(
                "collapsed",
                [ChartPoint::new("no duplicate label", f64::MIN_POSITIVE)],
            ),
        ];
        for ratio in [0., 0.62] {
            let regions = pie_slice_hit_regions(&slices, ratio, 100.);
            assert_eq!(regions.len(), 3);
            assert!(
                regions
                    .windows(2)
                    .all(|pair| pair[0].end_deg == pair[1].start_deg)
            );
            assert_eq!(regions.last().unwrap().end_deg, 270.);
            for (angle, expected) in [
                (-90.001, 2),
                (-89.999, 0),
                (-0.002, 0),
                (-0.0005, 1),
                (0., 1),
                (0.0005, 1),
                (0.002, 2),
            ] {
                let p = polar_point(point(px(0.), px(0.)), 80., angle);
                let hit = nearest_pie_slice_hit_point(
                    &slices,
                    ratio,
                    100.,
                    0.,
                    0.,
                    p.x.as_f32(),
                    p.y.as_f32(),
                    0.,
                )
                .unwrap();
                assert_eq!(hit.series_index, expected);
                if expected == 1 {
                    assert_eq!(hit.point_index, 1);
                    assert_eq!(hit.label.as_ref(), "selected");
                }
            }
        }
    }

    #[gpui::test]
    fn external_legend_limit_counts_visible_series_once(cx: &mut gpui::TestAppContext) {
        cx.update(crate::init_liora);
        struct Legend;
        impl gpui::Render for Legend {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let mut slices = styled_slices();
                slices[0].points[0].value = 0.;
                div().w(px(600.)).child(
                    RingChart::new(slices)
                        .external_vertical_legend()
                        .external_legend_max_items(2),
                )
            }
        }
        let handle = cx.add_window(|_, _| Legend);
        let mut window = gpui::VisualTestContext::from_window(handle.into(), cx);
        window.update(|window, cx| window.draw(cx));
        window.update(|window, _| {
            let size = px(10.).scale(window.scale_factor());
            let colors = window
                .painted_quads()
                .into_iter()
                .filter(|quad| quad.bounds.size.width == size && quad.bounds.size.height == size)
                .map(|quad| quad.background)
                .collect::<Vec<_>>();
            assert_eq!(
                colors,
                [gpui::blue(), gpui::green()].map(gpui::Background::from)
            );
        });
    }
}
