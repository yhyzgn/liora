//! Live Chart module.
//!
//! This public module implements a real-time streaming waveform and telemetry
//! curve chart with bounded ring-buffer series, smooth/linear/stepped curves,
//! translucent area fills, live latest-point pulse indicator, and interactive
//! hover crosshair readouts.
//!
//! ## Usage model
//!
//! `LiveChart` is a stateful GPUI view stored as `gpui::Entity<LiveChart>`.
//! Host applications push new telemetry samples via [`LiveChart::push_sample`]
//! or [`LiveChart::push_frame`], optionally pause streaming without losing the
//! buffered window, and render either a full telemetry card or a compact
//! multi-core tile grid.
//!
//! ## Design contract
//!
//! All surfaces, gridlines, crosshairs, and series accents derive from
//! `liora-theme` tokens so light and dark modes maintain clear contrast without
//! hardcoded light backgrounds.

use crate::chart::ChartLineStyle;
use crate::chart_scale::{ScaleLinear, expand_flat_domain};
use crate::chart_shape::{
    area_path, line_path_with_style, smooth_area_path, smooth_line_path_with_style,
};
use gpui::{
    Background, Bounds, Context, Hsla, IntoElement, MouseMoveEvent, PathBuilder, Pixels, Point,
    Render, SharedString, Window, canvas, div, fill, point, prelude::*, px, size,
};
use liora_core::{Config, unique_id};
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
/// Interpolation style used to connect consecutive samples in [`LiveChart`].
///
/// Choose [`LiveChartCurve::Smooth`] for fluid real-time telemetry,
/// [`LiveChartCurve::Linear`] for exact point-to-point segments, or
/// [`LiveChartCurve::Step`] for discrete historical bucket intervals.
pub enum LiveChartCurve {
    #[default]
    /// Smooth cubic spline curve between consecutive samples.
    Smooth,
    /// Direct straight segments between consecutive samples.
    Linear,
    /// Horizontal-then-vertical step transitions suited for sampled buckets.
    Step,
}

#[derive(Clone, Debug)]
/// Single bounded time-series channel displayed inside a [`LiveChart`].
///
/// Retains at most `capacity` finite samples in chronological order (oldest to
/// newest) together with stroke and translucent area fill styling.
pub struct LiveChartSeries {
    name: SharedString,
    samples: VecDeque<f64>,
    color: Option<Hsla>,
    fill_opacity: f32,
    stroke_width: Pixels,
    line_style: ChartLineStyle,
}

impl LiveChartSeries {
    /// Creates an empty telemetry series with the given display name.
    ///
    /// Uses the chart theme palette automatically unless [`Self::color`] is set.
    pub fn new(name: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            samples: VecDeque::new(),
            color: None,
            fill_opacity: 0.20,
            stroke_width: px(1.8),
            line_style: ChartLineStyle::Solid,
        }
    }

    /// Seeds the series with initial chronological values, skipping non-finite
    /// entries so scaling always remains bounded.
    pub fn samples(mut self, values: impl IntoIterator<Item = f64>) -> Self {
        self.samples = values.into_iter().filter(|v| v.is_finite()).collect();
        self
    }

    /// Overrides the series accent color used for stroke, fill, and indicator dot.
    ///
    /// When omitted, `LiveChart` assigns a theme-calibrated palette color by index.
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    /// Sets the translucent area-fill opacity in `[0.0, 1.0]`.
    ///
    /// Values outside `[0.0, 1.0]` are clamped so dark and light surfaces stay legible.
    pub fn fill_opacity(mut self, opacity: f32) -> Self {
        self.fill_opacity = opacity.clamp(0.0, 1.0);
        self
    }

    /// Sets the stroke width in logical pixels for the curve path.
    ///
    /// Defaults to `1.8px` for crisp rendering on both standard and HiDPI displays.
    pub fn stroke_width(mut self, width: Pixels) -> Self {
        self.stroke_width = width;
        self
    }

    /// Renders this series with a dashed stroke, useful for secondary channels
    /// such as kernel time or upload traffic.
    pub fn dashed(mut self) -> Self {
        self.line_style = ChartLineStyle::Dashed;
        self
    }

    /// Returns the series display label.
    ///
    /// Used in the chart header and hover crosshair readout.
    pub fn name(&self) -> &SharedString {
        &self.name
    }

    /// Returns the most recent finite sample value, if any.
    ///
    /// Returns `None` when the ring buffer is empty.
    pub fn latest(&self) -> Option<f64> {
        self.samples.back().copied()
    }

    /// Returns the current number of retained samples in the ring buffer.
    ///
    /// Never exceeds the parent [`LiveChart`] capacity after normalization.
    pub fn len(&self) -> usize {
        self.samples.len()
    }

    /// Returns `true` when no samples have been pushed yet.
    ///
    /// Empty series are skipped gracefully during path construction.
    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }

    fn push_bounded(&mut self, value: f64, capacity: usize) {
        if !value.is_finite() || capacity == 0 {
            return;
        }
        while self.samples.len() >= capacity {
            self.samples.pop_front();
        }
        self.samples.push_back(value);
    }

    fn trim_to(&mut self, capacity: usize) {
        while self.samples.len() > capacity {
            self.samples.pop_front();
        }
    }
}

/// Real-time streaming waveform and telemetry curve chart.
///
/// Maintains bounded ring-buffer channels with smooth, linear, or stepped
/// interpolation, translucent area fills, optional gridlines, a latest-sample
/// indicator, and hover crosshair scrubbing.
pub struct LiveChart {
    id: SharedString,
    title: Option<SharedString>,
    unit: SharedString,
    capacity: usize,
    series: Vec<LiveChartSeries>,
    curve: LiveChartCurve,
    height: Pixels,
    width: Option<Pixels>,
    y_domain: Option<(f64, f64)>,
    show_grid: bool,
    show_area: bool,
    show_latest_dot: bool,
    show_header: bool,
    compact: bool,
    paused: bool,
    hover_index: Option<usize>,
    last_plot_bounds: Option<Bounds<Pixels>>,
}

impl LiveChart {
    /// Creates a new streaming `LiveChart` retaining up to `capacity` samples
    /// per series (clamped to at least 2).
    pub fn new(capacity: usize, _cx: &mut Context<Self>) -> Self {
        Self {
            id: unique_id("live-chart"),
            title: None,
            unit: SharedString::default(),
            capacity: capacity.max(2),
            series: Vec::new(),
            curve: LiveChartCurve::Smooth,
            height: px(140.0),
            width: None,
            y_domain: None,
            show_grid: true,
            show_area: true,
            show_latest_dot: true,
            show_header: true,
            compact: false,
            paused: false,
            hover_index: None,
            last_plot_bounds: None,
        }
    }

    /// Assigns a stable element ID for GPUI state isolation and testing.
    ///
    /// Host views hosting multiple charts should supply unique IDs.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets an optional title displayed in the top-left of the chart header.
    ///
    /// Also shown as a subtle corner label in [`Self::compact`] tile mode.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the unit suffix appended to formatted numeric readouts (e.g. `"%"`
    /// or `" MB/s"`).
    pub fn unit(mut self, unit: impl Into<SharedString>) -> Self {
        self.unit = unit.into();
        self
    }

    /// Appends a [`LiveChartSeries`] channel and trims any seed samples to the
    /// configured ring-buffer capacity.
    pub fn series(mut self, mut series: LiveChartSeries) -> Self {
        series.trim_to(self.capacity);
        self.series.push(series);
        self
    }

    /// Selects the curve interpolation style (`Smooth`, `Linear`, or `Step`).
    ///
    /// Defaults to [`LiveChartCurve::Smooth`].
    pub fn curve(mut self, curve: LiveChartCurve) -> Self {
        self.curve = curve;
        self
    }

    /// Sets the canvas plot height in logical pixels.
    ///
    /// Defaults to `140px` in standard mode and `72px` when [`Self::compact`] is used.
    pub fn height(mut self, height: Pixels) -> Self {
        self.height = height;
        self
    }

    /// Sets an explicit outer width in logical pixels; omit to fill available width.
    ///
    /// Useful for fixed-width sidebar sparkline cards or multi-core grid tiles.
    pub fn width(mut self, width: Pixels) -> Self {
        self.width = Some(width);
        self
    }

    /// Fixes the vertical value domain to `(min, max)` instead of auto-scaling.
    ///
    /// Non-finite or inverted domains are ignored in favor of automatic scaling.
    pub fn y_domain(mut self, min: f64, max: f64) -> Self {
        if min.is_finite() && max.is_finite() && max > min {
            self.y_domain = Some((min, max));
        }
        self
    }

    /// Toggles subtle horizontal and vertical background gridlines.
    ///
    /// Enabled by default for full telemetry charts.
    pub fn show_grid(mut self, show: bool) -> Self {
        self.show_grid = show;
        self
    }

    /// Toggles the translucent area fill beneath each waveform curve.
    ///
    /// Enabled by default for depth and instant visual scanning.
    pub fn show_area(mut self, show: bool) -> Self {
        self.show_area = show;
        self
    }

    /// Toggles the glowing latest-sample indicator dot on the right edge.
    ///
    /// Automatically hidden when hovering over historical points.
    pub fn show_latest_dot(mut self, show: bool) -> Self {
        self.show_latest_dot = show;
        self
    }

    /// Toggles the header row displaying the title and live/hovered readouts.
    ///
    /// Disable when embedding the curve inside a custom parent card header.
    pub fn show_header(mut self, show: bool) -> Self {
        self.show_header = show;
        self
    }

    /// Enables compact tile mode (reduced padding, subtle corner title, no
    /// heavy grid) suited for multi-core CPU grids and sidebar telemetry items.
    pub fn compact(mut self) -> Self {
        self.compact = true;
        self.show_grid = false;
        self.show_header = false;
        self.show_latest_dot = false;
        self.height = px(72.0);
        self
    }

    /// Appends a single finite sample to the series at `series_index`.
    ///
    /// Ignored when paused, out of bounds, or when `value` is non-finite.
    pub fn push_sample(&mut self, series_index: usize, value: f64, cx: &mut Context<Self>) {
        if self.paused || !value.is_finite() {
            return;
        }
        if let Some(series) = self.series.get_mut(series_index) {
            series.push_bounded(value, self.capacity);
            cx.notify();
        }
    }

    /// Appends one synchronized sample per series in a single notification pass.
    ///
    /// Ideal for periodic telemetry ticks where multiple channels update together.
    pub fn push_frame(&mut self, values: &[f64], cx: &mut Context<Self>) {
        if self.paused {
            return;
        }
        let mut changed = false;
        for (series, &value) in self.series.iter_mut().zip(values.iter()) {
            if value.is_finite() {
                series.push_bounded(value, self.capacity);
                changed = true;
            }
        }
        if changed {
            cx.notify();
        }
    }

    /// Pauses or resumes live sample ingestion without clearing buffered history.
    ///
    /// While paused, users can inspect historical samples via hover scrubbing.
    pub fn set_paused(&mut self, paused: bool, cx: &mut Context<Self>) {
        if self.paused == paused {
            return;
        }
        self.paused = paused;
        cx.notify();
    }

    /// Returns whether live ingestion is currently paused.
    ///
    /// Paused charts still render and allow hover crosshair inspection.
    pub fn is_paused(&self) -> bool {
        self.paused
    }

    /// Clears all buffered samples across every series and resets hover state.
    ///
    /// Preserves series metadata, colors, and capacity configuration.
    pub fn clear(&mut self, cx: &mut Context<Self>) {
        for series in &mut self.series {
            series.samples.clear();
        }
        self.hover_index = None;
        cx.notify();
    }

    /// Returns the configured maximum number of samples retained per series.
    ///
    /// Always at least 2.
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Returns a read-only slice of all configured series channels.
    ///
    /// Useful for host summaries and automated regression assertions.
    pub fn series_slice(&self) -> &[LiveChartSeries] {
        &self.series
    }

    fn resolved_y_domain(&self) -> (f64, f64) {
        if let Some(domain) = self.y_domain {
            return domain;
        }
        let mut min_v = f64::INFINITY;
        let mut max_v = f64::NEG_INFINITY;
        for series in &self.series {
            for &v in &series.samples {
                if v.is_finite() {
                    min_v = min_v.min(v);
                    max_v = max_v.max(v);
                }
            }
        }
        if !min_v.is_finite() || !max_v.is_finite() {
            return (0.0, 100.0);
        }
        let (lo, hi) = expand_flat_domain(min_v.min(0.0), max_v);
        let pad = (hi - lo) * 0.08;
        (lo, hi + pad)
    }

    fn max_sample_len(&self) -> usize {
        self.series
            .iter()
            .map(|s| s.samples.len())
            .max()
            .unwrap_or(0)
    }

    fn update_hover(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(bounds) = self.last_plot_bounds else {
            return;
        };
        let inside = position.x >= bounds.left()
            && position.x <= bounds.right()
            && position.y >= bounds.top()
            && position.y <= bounds.bottom();
        let next = if inside && bounds.size.width > px(0.0) {
            let max_len = self.max_sample_len();
            if max_len == 0 {
                None
            } else {
                let ratio = ((position.x - bounds.left()) / bounds.size.width).clamp(0.0, 1.0);
                let slot_count = self.capacity.max(2) - 1;
                let slot = (ratio * slot_count as f32).round() as usize;
                let start_slot = self.capacity.saturating_sub(max_len);
                if slot >= start_slot {
                    Some((slot - start_slot).min(max_len - 1))
                } else {
                    None
                }
            }
        } else {
            None
        };
        if self.hover_index != next {
            self.hover_index = next;
            cx.notify();
        }
    }
}

fn series_palette_color(index: usize, theme: &liora_theme::Theme) -> Hsla {
    match index % 5 {
        0 => theme.info.base,
        1 => theme.primary.base,
        2 => theme.warning.base,
        3 => theme.danger.base,
        _ => theme.success.suppl,
    }
}

fn step_points(points: &[Point<Pixels>]) -> Vec<Point<Pixels>> {
    if points.len() <= 1 {
        return points.to_vec();
    }
    let mut stepped = Vec::with_capacity(points.len() * 2 - 1);
    stepped.push(points[0]);
    for pair in points.windows(2) {
        stepped.push(point(pair[1].x, pair[0].y));
        stepped.push(pair[1]);
    }
    stepped
}

fn build_step_area(points: &[Point<Pixels>], baseline_y: Pixels) -> Option<gpui::Path> {
    let stepped = step_points(points);
    if stepped.len() < 2 {
        return None;
    }
    let mut builder = PathBuilder::fill();
    builder.move_to(point(stepped[0].x, baseline_y));
    for &pt in &stepped {
        builder.line_to(pt);
    }
    builder.line_to(point(stepped.last()?.x, baseline_y));
    builder.close();
    builder.build().ok()
}

fn format_readout(value: f64, unit: &str) -> String {
    let formatted = if value.abs() >= 100.0 {
        format!("{value:.0}")
    } else if value.abs() >= 10.0 {
        format!("{value:.1}")
    } else {
        format!("{value:.2}")
    };
    if unit.is_empty() {
        formatted
    } else {
        format!("{formatted}{unit}")
    }
}

impl Render for LiveChart {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let (y_min, y_max) = self.resolved_y_domain();
        let capacity = self.capacity;
        let curve = self.curve;
        let show_grid = self.show_grid;
        let show_area = self.show_area;
        let show_latest_dot = self.show_latest_dot;
        let hover_index = self.hover_index;
        let max_len = self.max_sample_len();
        let unit = self.unit.clone();
        let owner = cx.weak_entity();

        let prepared: Vec<(Vec<f64>, Hsla, f32, Pixels, ChartLineStyle)> = self
            .series
            .iter()
            .enumerate()
            .map(|(idx, s)| {
                (
                    s.samples.iter().copied().collect(),
                    s.color.unwrap_or_else(|| series_palette_color(idx, &theme)),
                    s.fill_opacity,
                    s.stroke_width,
                    s.line_style,
                )
            })
            .collect();

        let grid_color = theme.neutral.divider;
        let crosshair_color = theme.neutral.text_3.opacity(0.55);
        let card_bg = theme.neutral.card;
        let border_color = theme.neutral.border;

        let plot = div()
            .relative()
            .w_full()
            .h(self.height)
            .overflow_hidden()
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _window, cx| {
                this.update_hover(event.position, cx);
            }))
            .child(
                canvas(
                    move |bounds, _window, cx| {
                        if let Some(chart) = owner.upgrade() {
                            chart.update(cx, |this, _| {
                                this.last_plot_bounds = Some(bounds);
                            });
                        }
                        bounds
                    },
                    move |bounds, _, window, _cx| {
                        if bounds.size.width <= px(2.0) || bounds.size.height <= px(2.0) {
                            return;
                        }
                        let pad_y = px(6.0);
                        let plot_top = bounds.top() + pad_y;
                        let plot_bottom = (bounds.bottom() - px(2.0)).max(plot_top + px(1.0));
                        let plot_left = bounds.left() + px(2.0);
                        let plot_right = (bounds.right() - px(2.0)).max(plot_left + px(1.0));
                        let plot_width = plot_right - plot_left;

                        // Subtle horizontal and vertical reference gridlines.
                        if show_grid {
                            for step in 1..4 {
                                let frac = step as f32 / 4.0;
                                let y = plot_top + (plot_bottom - plot_top) * frac;
                                window.paint_quad(fill(
                                    Bounds::new(point(plot_left, y), size(plot_width, px(1.0))),
                                    grid_color,
                                ));
                            }
                            for step in 1..4 {
                                let frac = step as f32 / 4.0;
                                let x = plot_left + plot_width * frac;
                                window.paint_quad(fill(
                                    Bounds::new(
                                        point(x, plot_top),
                                        size(px(1.0), plot_bottom - plot_top),
                                    ),
                                    grid_color.opacity(0.65),
                                ));
                            }
                        }

                        let y_scale = ScaleLinear::new(
                            (y_min, y_max),
                            (f32::from(plot_bottom), f32::from(plot_top)),
                        );
                        let slots = capacity.max(2) - 1;

                        for (samples, color, fill_opacity, stroke_width, line_style) in &prepared {
                            if samples.is_empty() {
                                continue;
                            }
                            let start_slot = capacity.saturating_sub(samples.len());
                            let pts: Vec<Point<Pixels>> = samples
                                .iter()
                                .enumerate()
                                .map(|(i, &val)| {
                                    let slot = start_slot + i;
                                    let x = plot_left + plot_width * (slot as f32 / slots as f32);
                                    let y = px(y_scale.tick(val.clamp(y_min, y_max)));
                                    point(x, y)
                                })
                                .collect();

                            if pts.len() >= 2 {
                                if show_area && *fill_opacity > 0.0 {
                                    let area = match curve {
                                        LiveChartCurve::Smooth => {
                                            smooth_area_path(&pts, plot_bottom)
                                        }
                                        LiveChartCurve::Linear => area_path(&pts, plot_bottom),
                                        LiveChartCurve::Step => build_step_area(&pts, plot_bottom),
                                    };
                                    if let Some(path) = area {
                                        window.paint_path(
                                            path,
                                            Background::from(color.opacity(*fill_opacity)),
                                        );
                                    }
                                }

                                let line = match curve {
                                    LiveChartCurve::Smooth => smooth_line_path_with_style(
                                        &pts,
                                        *stroke_width,
                                        *line_style,
                                        None,
                                    ),
                                    LiveChartCurve::Linear => {
                                        line_path_with_style(&pts, *stroke_width, *line_style, None)
                                    }
                                    LiveChartCurve::Step => {
                                        let stepped = step_points(&pts);
                                        line_path_with_style(
                                            &stepped,
                                            *stroke_width,
                                            *line_style,
                                            None,
                                        )
                                    }
                                };
                                if let Some(path) = line {
                                    window.paint_path(path, Background::from(*color));
                                }
                            }

                            // Highlight either the hovered sample or the live right-edge point.
                            let active_pt = if let Some(hi) = hover_index {
                                let offset = max_len.saturating_sub(samples.len());
                                hi.checked_sub(offset).and_then(|idx| pts.get(idx).copied())
                            } else if show_latest_dot {
                                pts.last().copied()
                            } else {
                                None
                            };

                            if let Some(pt) = active_pt {
                                let halo = px(9.0);
                                let dot = px(5.0);
                                window.paint_quad(
                                    fill(
                                        Bounds::new(
                                            point(pt.x - halo / 2.0, pt.y - halo / 2.0),
                                            size(halo, halo),
                                        ),
                                        color.opacity(0.28),
                                    )
                                    .corner_radii(halo / 2.0),
                                );
                                window.paint_quad(
                                    fill(
                                        Bounds::new(
                                            point(pt.x - dot / 2.0, pt.y - dot / 2.0),
                                            size(dot, dot),
                                        ),
                                        *color,
                                    )
                                    .corner_radii(dot / 2.0),
                                );
                            }
                        }

                        // Vertical crosshair hairline when scrubbing historical points.
                        if let Some(hi) = hover_index {
                            let start_slot = capacity.saturating_sub(max_len);
                            let slot = (start_slot + hi).min(slots);
                            let x = plot_left + plot_width * (slot as f32 / slots as f32);
                            window.paint_quad(fill(
                                Bounds::new(
                                    point(x, plot_top),
                                    size(px(1.0), plot_bottom - plot_top),
                                ),
                                crosshair_color,
                            ));
                        }
                    },
                )
                .size_full(),
            )
            // Compact tile overlay label (e.g. "P0", "E1") like multi-core telemetry grids.
            .when(self.compact && self.title.is_some(), |s| {
                s.child(
                    div()
                        .absolute()
                        .top(px(4.0))
                        .left(px(6.0))
                        .text_size(px(theme.font_size.xs))
                        .text_color(theme.neutral.text_3)
                        .child(self.title.clone().unwrap_or_default()),
                )
            });

        let mut root = div()
            .id(self.id.clone())
            .flex()
            .flex_col()
            .rounded(px(if self.compact {
                theme.radius.md
            } else {
                theme.radius.lg
            }))
            .border_1()
            .border_color(border_color)
            .bg(card_bg)
            .when(self.compact, |s| s.p(px(4.0)))
            .when(!self.compact, |s| s.p_3().gap_2())
            .when_some(self.width, |s, width| s.w(width));

        if self.show_header {
            let mut header = div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_3();

            let mut left = div().flex().items_center().gap_2();
            if let Some(title) = &self.title {
                left = left.child(
                    div()
                        .text_size(px(theme.font_size.sm))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(theme.neutral.text_1)
                        .child(title.clone()),
                );
            }
            if self.paused {
                left = left.child(
                    div()
                        .px_1p5()
                        .py(px(1.0))
                        .rounded(px(theme.radius.sm))
                        .bg(theme.warning.light_9)
                        .text_size(px(theme.font_size.xs))
                        .text_color(theme.warning.base)
                        .child("PAUSED"),
                );
            }
            header = header.child(left);

            let mut readouts = div().flex().flex_row().items_center().gap_3();
            for (idx, series) in self.series.iter().enumerate() {
                let color = series
                    .color
                    .unwrap_or_else(|| series_palette_color(idx, &theme));
                let active_val = if let Some(hi) = hover_index {
                    let offset = max_len.saturating_sub(series.samples.len());
                    hi.checked_sub(offset)
                        .and_then(|i| series.samples.get(i).copied())
                } else {
                    series.latest()
                };
                let value_text = active_val
                    .map(|v| format_readout(v, unit.as_ref()))
                    .unwrap_or_else(|| "—".to_string());

                readouts = readouts.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1p5()
                        .child(div().w(px(7.0)).h(px(7.0)).rounded_full().bg(color))
                        .child(
                            div()
                                .text_size(px(theme.font_size.xs))
                                .text_color(theme.neutral.text_3)
                                .child(series.name.clone()),
                        )
                        .child(
                            div()
                                .text_size(px(theme.font_size.xs))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(theme.neutral.text_1)
                                .child(value_text),
                        ),
                );
            }
            header = header.child(readouts);
            root = root.child(header);
        }

        root.child(plot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{AppContext, VisualTestContext};

    #[test]
    fn ring_buffer_enforces_capacity_and_filters_non_finite_values() {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let chart = app.new(|cx| {
            LiveChart::new(4, cx).series(LiveChartSeries::new("CPU").samples([
                10.0,
                20.0,
                30.0,
                40.0,
                50.0,
                f64::NAN,
            ]))
        });

        chart.read_with(&app, |c, _| {
            assert_eq!(c.capacity(), 4);
            let vals: Vec<f64> = c.series_slice()[0].samples.iter().copied().collect();
            assert_eq!(vals, vec![20.0, 30.0, 40.0, 50.0]);
        });

        chart.update(&mut app, |c, cx| {
            c.push_sample(0, f64::INFINITY, cx);
            c.push_sample(0, 65.0, cx);
        });
        chart.read_with(&app, |c, _| {
            let vals: Vec<f64> = c.series_slice()[0].samples.iter().copied().collect();
            assert_eq!(vals, vec![30.0, 40.0, 50.0, 65.0]);
        });
    }

    #[test]
    fn paused_chart_ignores_push_frame_until_resumed() {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let chart = app.new(|cx| {
            LiveChart::new(8, cx)
                .series(LiveChartSeries::new("P-Core").samples([12.0, 18.0]))
                .series(LiveChartSeries::new("E-Core").samples([6.0, 9.0]))
        });

        chart.update(&mut app, |c, cx| {
            c.set_paused(true, cx);
            c.push_frame(&[99.0, 88.0], cx);
        });
        chart.read_with(&app, |c, _| {
            assert!(c.is_paused());
            assert_eq!(c.series_slice()[0].latest(), Some(18.0));
            assert_eq!(c.series_slice()[1].latest(), Some(9.0));
        });

        chart.update(&mut app, |c, cx| {
            c.set_paused(false, cx);
            c.push_frame(&[42.0, 21.0], cx);
        });
        chart.read_with(&app, |c, _| {
            assert_eq!(c.series_slice()[0].latest(), Some(42.0));
            assert_eq!(c.series_slice()[1].latest(), Some(21.0));
        });
    }

    #[test]
    fn live_chart_renders_cleanly_in_light_and_dark_themes() {
        for theme in [liora_theme::Theme::light(), liora_theme::Theme::dark()] {
            let mut app = gpui::TestAppContext::single();
            app.update(|cx| {
                liora_core::init_liora(cx, theme.clone());
                crate::init_liora(cx);
            });
            let handle = app.add_window(|_, cx| {
                LiveChart::new(16, cx)
                    .title("CPU Utilization")
                    .unit("%")
                    .y_domain(0.0, 100.0)
                    .curve(LiveChartCurve::Step)
                    .series(LiveChartSeries::new("Total").samples([18.0, 24.0, 62.0, 41.0, 35.0]))
                    .series(
                        LiveChartSeries::new("Kernel")
                            .dashed()
                            .samples([5.0, 8.0, 19.0, 12.0, 10.0]),
                    )
            });
            let mut window = VisualTestContext::from_window(handle.into(), &app);
            window.update(|window, cx| {
                window.draw(cx);
                assert!(!window.painted_quads().is_empty());
            });
            app.quit();
        }
    }
}
