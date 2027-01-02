//! Line Chart streaming submodule.
//!
//! This public module implements a silky 60fps real-time streaming waveform and
//! telemetry curve chart with bounded ring-buffer series, continuous sub-pixel
//! horizontal gliding between samples, automatic pause-on-hover inspection,
//! vertical crosshair scrubbing, and a Liquid Glass floating readout tooltip.
//!
//! ## Usage model
//!
//! `LineChartStream` is a stateful GPUI view stored as `gpui::Entity<LineChartStream>`.
//! Host applications configure [`LineChartStream::sample_interval`] to match their
//! sampling cadence and push new values via [`LineChartStream::push_sample`] or
//! [`LineChartStream::push_frame`]. Hovering over the plot automatically freezes both
//! incoming samples and horizontal scroll so users can inspect exact per-series
//! values along the crosshair, then resumes seamlessly when the pointer leaves.
//!
//! ## Design contract
//!
//! All surfaces, gridlines, crosshairs, floating tooltips, and series accents
//! derive from `liora-theme` tokens (including `Theme::glass_surface`) so both
//! light and dark modes maintain crisp legibility without hardcoded light fills.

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
use liora_theme::GlassSurfaceKind;
use std::collections::VecDeque;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
/// Interpolation style used to connect consecutive samples in [`LineChartStream`].
///
/// Choose [`LineChartStreamCurve::Smooth`] for fluid real-time telemetry,
/// [`LineChartStreamCurve::Linear`] for exact point-to-point segments, or
/// [`LineChartStreamCurve::Step`] for discrete historical bucket intervals.
pub enum LineChartStreamCurve {
    #[default]
    /// Smooth cubic spline curve between consecutive samples.
    Smooth,
    /// Direct straight segments between consecutive samples.
    Linear,
    /// Horizontal-then-vertical step transitions suited for sampled buckets.
    Step,
}

#[derive(Clone, Debug)]
/// Single bounded time-series channel displayed inside a [`LineChartStream`].
///
/// Retains chronological finite samples (oldest to newest) together with
/// stroke and translucent area fill styling.
pub struct LineChartStreamSeries {
    name: SharedString,
    samples: VecDeque<f64>,
    color: Option<Hsla>,
    fill_opacity: f32,
    stroke_width: Pixels,
    line_style: ChartLineStyle,
}

impl LineChartStreamSeries {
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
    /// When omitted, `LineChartStream` assigns a theme-calibrated palette color by index.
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
    /// Used in the chart header and hover tooltip readout.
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
    /// May retain one extra guard sample beyond visible capacity for seamless left-edge scrolling.
    pub fn len(&self) -> usize {
        self.samples.len()
    }

    /// Returns `true` when no samples have been pushed yet.
    ///
    /// Empty series are skipped gracefully during path construction.
    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }

    fn push_bounded(&mut self, value: f64, max_retained: usize) {
        if !value.is_finite() || max_retained == 0 {
            return;
        }
        while self.samples.len() >= max_retained {
            self.samples.pop_front();
        }
        self.samples.push_back(value);
    }

    fn trim_to(&mut self, max_retained: usize) {
        while self.samples.len() > max_retained {
            self.samples.pop_front();
        }
    }
}

/// Real-time streaming waveform and telemetry curve chart.
///
/// Maintains bounded ring-buffer channels with continuous sub-pixel horizontal
/// gliding between samples, automatic pause-on-hover inspection, crosshair
/// scrubbing, and a Liquid Glass floating readout tooltip.
pub struct LineChartStream {
    id: SharedString,
    title: Option<SharedString>,
    unit: SharedString,
    capacity: usize,
    series: Vec<LineChartStreamSeries>,
    curve: LineChartStreamCurve,
    height: Pixels,
    width: Option<Pixels>,
    y_domain: Option<(f64, f64)>,
    show_grid: bool,
    show_area: bool,
    show_latest_dot: bool,
    show_header: bool,
    compact: bool,
    paused: bool,
    pause_on_hover: bool,
    hovered: bool,
    hover_index: Option<usize>,
    hover_x_ratio: Option<f32>,
    hover_local_y: Option<f32>,
    sample_interval: Option<Duration>,
    last_sample_at: Instant,
    frozen_scroll_phase: f32,
    last_plot_bounds: Option<Bounds<Pixels>>,
}

impl LineChartStream {
    /// Creates a new streaming `LineChartStream` displaying up to `capacity` visible
    /// samples per series (clamped to at least 2).
    pub fn new(capacity: usize, _cx: &mut Context<Self>) -> Self {
        Self {
            id: unique_id("live-chart"),
            title: None,
            unit: SharedString::default(),
            capacity: capacity.max(2),
            series: Vec::new(),
            curve: LineChartStreamCurve::Smooth,
            height: px(140.0),
            width: None,
            y_domain: None,
            show_grid: true,
            show_area: true,
            show_latest_dot: true,
            show_header: true,
            compact: false,
            paused: false,
            pause_on_hover: true,
            hovered: false,
            hover_index: None,
            hover_x_ratio: None,
            hover_local_y: None,
            sample_interval: None,
            last_sample_at: Instant::now(),
            frozen_scroll_phase: 1.0,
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

    /// Configures the expected sampling interval for silky 60fps continuous
    /// sub-pixel horizontal gliding between incoming samples.
    ///
    /// When set to match the host's push timer (for example `600ms`), the curve
    /// glides smoothly leftward across each interval instead of jumping in discrete steps.
    pub fn sample_interval(mut self, interval: Duration) -> Self {
        if !interval.is_zero() {
            self.sample_interval = Some(interval);
            self.last_sample_at = Instant::now();
            self.frozen_scroll_phase = 1.0;
        }
        self
    }

    /// Controls whether hovering the pointer over the plot automatically pauses
    /// incoming sample ingestion and smooth scrolling for precise inspection.
    ///
    /// Enabled by default (`true`).
    pub fn pause_on_hover(mut self, pause: bool) -> Self {
        self.pause_on_hover = pause;
        self
    }

    /// Appends a [`LineChartStreamSeries`] channel and trims any seed samples to the
    /// configured ring-buffer capacity.
    pub fn series(mut self, mut series: LineChartStreamSeries) -> Self {
        series.trim_to(self.retained_capacity());
        self.series.push(series);
        self
    }

    /// Selects the curve interpolation style (`Smooth`, `Linear`, or `Step`).
    ///
    /// Defaults to [`LineChartStreamCurve::Smooth`].
    pub fn curve(mut self, curve: LineChartStreamCurve) -> Self {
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

    fn retained_capacity(&self) -> usize {
        // Keep one extra guard sample when smooth-scrolling so the leftmost
        // segment glides cleanly off the clip boundary without popping.
        if self.sample_interval.is_some() {
            self.capacity + 1
        } else {
            self.capacity
        }
    }

    /// Appends a single finite sample to the series at `series_index`.
    ///
    /// Ignored when manually paused, hover-paused, out of bounds, or non-finite.
    pub fn push_sample(&mut self, series_index: usize, value: f64, cx: &mut Context<Self>) {
        if self.is_effectively_paused() || !value.is_finite() {
            return;
        }
        let cap = self.retained_capacity();
        if let Some(series) = self.series.get_mut(series_index) {
            series.push_bounded(value, cap);
            self.last_sample_at = Instant::now();
            self.frozen_scroll_phase = 0.0;
            cx.notify();
        }
    }

    /// Appends one synchronized sample per series in a single notification pass.
    ///
    /// Ideal for periodic telemetry ticks where multiple channels update together.
    pub fn push_frame(&mut self, values: &[f64], cx: &mut Context<Self>) {
        if self.is_effectively_paused() {
            return;
        }
        let cap = self.retained_capacity();
        let mut changed = false;
        for (series, &value) in self.series.iter_mut().zip(values.iter()) {
            if value.is_finite() {
                series.push_bounded(value, cap);
                changed = true;
            }
        }
        if changed {
            self.last_sample_at = Instant::now();
            self.frozen_scroll_phase = 0.0;
            cx.notify();
        }
    }

    /// Pauses or resumes live sample ingestion without clearing buffered history.
    ///
    /// Freezes the current sub-pixel scroll phase on pause so the waveform stays still.
    pub fn set_paused(&mut self, paused: bool, cx: &mut Context<Self>) {
        if self.paused == paused {
            return;
        }
        if paused {
            self.frozen_scroll_phase = self.live_scroll_phase(Instant::now());
        } else {
            self.resume_clock_from_frozen();
        }
        self.paused = paused;
        cx.notify();
    }

    /// Returns whether manual pause has been enabled via [`Self::set_paused`].
    ///
    /// Use [`Self::is_effectively_paused`] to also include automatic hover-pause.
    pub fn is_paused(&self) -> bool {
        self.paused
    }

    /// Returns `true` when sampling is temporarily paused because the pointer is
    /// hovering over the plot with [`Self::pause_on_hover`] enabled.
    pub fn is_hover_paused(&self) -> bool {
        self.pause_on_hover && self.hovered
    }

    /// Returns `true` when either manual pause or hover-pause is active.
    ///
    /// While `true`, incoming samples and horizontal scroll animation are frozen.
    pub fn is_effectively_paused(&self) -> bool {
        self.paused || self.is_hover_paused()
    }

    /// Clears all buffered samples across every series and resets hover state.
    ///
    /// Preserves series metadata, colors, and capacity configuration.
    pub fn clear(&mut self, cx: &mut Context<Self>) {
        for series in &mut self.series {
            series.samples.clear();
        }
        self.hover_index = None;
        self.hover_x_ratio = None;
        self.hover_local_y = None;
        self.hovered = false;
        cx.notify();
    }

    /// Returns the configured maximum number of visible samples per series.
    ///
    /// Always at least 2.
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Returns a read-only slice of all configured series channels.
    ///
    /// Useful for host summaries and automated regression assertions.
    pub fn series_slice(&self) -> &[LineChartStreamSeries] {
        &self.series
    }

    fn live_scroll_phase(&self, now: Instant) -> f32 {
        let Some(interval) = self.sample_interval else {
            return 1.0;
        };
        if self.is_effectively_paused() {
            return self.frozen_scroll_phase;
        }
        let elapsed = now.saturating_duration_since(self.last_sample_at);
        (elapsed.as_secs_f32() / interval.as_secs_f32()).clamp(0.0, 1.0)
    }

    fn resume_clock_from_frozen(&mut self) {
        if let Some(interval) = self.sample_interval {
            let elapsed = Duration::from_secs_f32(
                interval.as_secs_f32() * self.frozen_scroll_phase.clamp(0.0, 1.0),
            );
            self.last_sample_at = Instant::now()
                .checked_sub(elapsed)
                .unwrap_or_else(Instant::now);
        }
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

    fn sample_x_ratio(&self, index: usize, sample_len: usize, scroll_phase: f32) -> f32 {
        let slots = (self.capacity.max(2) - 1) as f32;
        if self.sample_interval.is_some() && sample_len >= 2 {
            // Position the newest sample at `(capacity - 1) + (1.0 - scroll_phase)` so
            // it glides seamlessly from one slot past the right edge into the right edge.
            let right_slot = slots + (1.0 - scroll_phase);
            let dist_from_latest = (sample_len - 1).saturating_sub(index) as f32;
            (right_slot - dist_from_latest) / slots
        } else {
            let start_slot = self.capacity.saturating_sub(sample_len);
            (start_slot + index) as f32 / slots
        }
    }

    fn set_hovered(&mut self, hovered: bool, cx: &mut Context<Self>) {
        if self.hovered == hovered {
            return;
        }
        if hovered {
            if self.pause_on_hover && !self.paused {
                self.frozen_scroll_phase = self.live_scroll_phase(Instant::now());
            }
            self.hovered = true;
        } else {
            self.hovered = false;
            self.hover_index = None;
            self.hover_x_ratio = None;
            self.hover_local_y = None;
            if self.pause_on_hover && !self.paused {
                self.resume_clock_from_frozen();
            }
        }
        cx.notify();
    }

    fn update_hover(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(bounds) = self.last_plot_bounds else {
            return;
        };
        let inside = position.x >= bounds.left()
            && position.x <= bounds.right()
            && position.y >= bounds.top()
            && position.y <= bounds.bottom();
        if !inside || bounds.size.width <= px(0.0) {
            self.set_hovered(false, cx);
            return;
        }
        if !self.hovered {
            self.set_hovered(true, cx);
        }
        let max_len = self.max_sample_len();
        if max_len == 0 {
            return;
        }
        let ratio = ((position.x - bounds.left()) / bounds.size.width).clamp(0.0, 1.0);
        let phase = self.live_scroll_phase(Instant::now());

        // Pick the sample whose rendered X ratio is closest to the cursor.
        let mut best_idx = 0usize;
        let mut best_dist = f32::INFINITY;
        let mut best_ratio = ratio;
        for idx in 0..max_len {
            let sr = self.sample_x_ratio(idx, max_len, phase);
            if sr < -0.02 || sr > 1.02 {
                continue;
            }
            let dist = (sr - ratio).abs();
            if dist < best_dist {
                best_dist = dist;
                best_idx = idx;
                best_ratio = sr.clamp(0.0, 1.0);
            }
        }

        let local_y =
            f32::from(position.y - bounds.top()).clamp(0.0, f32::from(bounds.size.height));
        if self.hover_index != Some(best_idx)
            || self
                .hover_x_ratio
                .map(|r| (r - best_ratio).abs() > 1e-4)
                .unwrap_or(true)
            || self
                .hover_local_y
                .map(|y| (y - local_y).abs() > 1.0)
                .unwrap_or(true)
        {
            self.hover_index = Some(best_idx);
            self.hover_x_ratio = Some(best_ratio);
            self.hover_local_y = Some(local_y);
            cx.notify();
        }
    }

    fn hover_age_label(&self, hover_idx: usize, max_len: usize) -> String {
        let steps_ago = max_len.saturating_sub(1).saturating_sub(hover_idx);
        if steps_ago == 0 {
            return "最新采样".to_string();
        }
        if let Some(interval) = self.sample_interval {
            let secs = interval.as_secs_f32() * steps_ago as f32;
            if secs >= 60.0 {
                format!("-{:.1}m", secs / 60.0)
            } else {
                format!("-{secs:.1}s")
            }
        } else {
            format!("-{steps_ago}")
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

impl Render for LineChartStream {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let (y_min, y_max) = self.resolved_y_domain();
        let capacity = self.capacity;
        let curve = self.curve;
        let show_grid = self.show_grid;
        let show_area = self.show_area;
        let show_latest_dot = self.show_latest_dot;
        let hover_index = self.hover_index;
        let hover_x_ratio = self.hover_x_ratio;
        let max_len = self.max_sample_len();
        let unit = self.unit.clone();
        let owner = cx.weak_entity();
        let reduce_motion = cx.reduce_motion();
        let now = Instant::now();
        let scroll_phase = if reduce_motion {
            1.0
        } else {
            self.live_scroll_phase(now)
        };
        let smooth_scroll = self.sample_interval.is_some() && !reduce_motion;

        // Drive silky 60fps horizontal gliding while actively streaming between samples.
        if smooth_scroll && !self.is_effectively_paused() && max_len >= 2 && scroll_phase < 1.0 {
            window.request_animation_frame();
        }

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

        // Collect per-series values for the hovered sample to render the floating tooltip.
        let tooltip_rows: Vec<(SharedString, Hsla, String)> = if let Some(hi) = hover_index {
            self.series
                .iter()
                .enumerate()
                .filter_map(|(idx, series)| {
                    let offset = max_len.saturating_sub(series.samples.len());
                    let val = hi
                        .checked_sub(offset)
                        .and_then(|i| series.samples.get(i).copied())?;
                    let color = series
                        .color
                        .unwrap_or_else(|| series_palette_color(idx, &theme));
                    Some((
                        series.name.clone(),
                        color,
                        format_readout(val, unit.as_ref()),
                    ))
                })
                .collect()
        } else {
            Vec::new()
        };

        let grid_color = theme.neutral.divider;
        let crosshair_color = theme.neutral.text_3.opacity(0.65);
        let card_bg = theme.neutral.card;
        let border_color = theme.neutral.border;
        let glass = theme.glass_surface(GlassSurfaceKind::Tooltip);

        let mut plot = div()
            .id(SharedString::from(format!("{}-plot", self.id)))
            .relative()
            .w_full()
            .h(self.height)
            .overflow_hidden()
            .on_hover(cx.listener(|this, hovered: &bool, _window, cx| {
                if !*hovered {
                    this.set_hovered(false, cx);
                }
            }))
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
                        let slots = (capacity.max(2) - 1) as f32;

                        for (samples, color, fill_opacity, stroke_width, line_style) in &prepared {
                            if samples.is_empty() {
                                continue;
                            }
                            let pts: Vec<Point<Pixels>> = samples
                                .iter()
                                .enumerate()
                                .map(|(i, &val)| {
                                    let ratio = if smooth_scroll && samples.len() >= 2 {
                                        let right_slot = slots + (1.0 - scroll_phase);
                                        let dist = (samples.len() - 1).saturating_sub(i) as f32;
                                        (right_slot - dist) / slots
                                    } else {
                                        let start_slot = capacity.saturating_sub(samples.len());
                                        (start_slot + i) as f32 / slots
                                    };
                                    let x = plot_left + plot_width * ratio;
                                    let y = px(y_scale.tick(val.clamp(y_min, y_max)));
                                    point(x, y)
                                })
                                .collect();

                            if pts.len() >= 2 {
                                if show_area && *fill_opacity > 0.0 {
                                    let area = match curve {
                                        LineChartStreamCurve::Smooth => {
                                            smooth_area_path(&pts, plot_bottom)
                                        }
                                        LineChartStreamCurve::Linear => {
                                            area_path(&pts, plot_bottom)
                                        }
                                        LineChartStreamCurve::Step => {
                                            build_step_area(&pts, plot_bottom)
                                        }
                                    };
                                    if let Some(path) = area {
                                        window.paint_path(
                                            path,
                                            Background::from(color.opacity(*fill_opacity)),
                                        );
                                    }
                                }

                                let line = match curve {
                                    LineChartStreamCurve::Smooth => smooth_line_path_with_style(
                                        &pts,
                                        *stroke_width,
                                        *line_style,
                                        None,
                                    ),
                                    LineChartStreamCurve::Linear => {
                                        line_path_with_style(&pts, *stroke_width, *line_style, None)
                                    }
                                    LineChartStreamCurve::Step => {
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
                                if pt.x >= plot_left - px(4.0) && pt.x <= plot_right + px(4.0) {
                                    let halo = px(10.0);
                                    let dot = px(5.5);
                                    window.paint_quad(
                                        fill(
                                            Bounds::new(
                                                point(pt.x - halo / 2.0, pt.y - halo / 2.0),
                                                size(halo, halo),
                                            ),
                                            color.opacity(0.30),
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
                        }

                        // Vertical crosshair hairline when scrubbing historical points.
                        if let Some(ratio) = hover_x_ratio {
                            let x = plot_left + plot_width * ratio.clamp(0.0, 1.0);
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

        // Floating Liquid Glass tooltip anchored directly beside the paused crosshair & cursor.
        if let (Some(hi), Some(ratio)) = (hover_index, hover_x_ratio) {
            if !tooltip_rows.is_empty() {
                let plot_w = self
                    .last_plot_bounds
                    .map(|b| f32::from(b.size.width))
                    .unwrap_or(320.0);
                let plot_h = self
                    .last_plot_bounds
                    .map(|b| f32::from(b.size.height))
                    .unwrap_or_else(|| f32::from(self.height));
                let crosshair_x = 2.0 + (plot_w - 4.0).max(1.0) * ratio.clamp(0.0, 1.0);
                let est_w = if self.compact { 88.0 } else { 136.0 };
                let est_h =
                    (if self.compact { 14.0 } else { 30.0 }) + tooltip_rows.len() as f32 * 20.0;
                // Place 12px to the right of the crosshair, flipping left near the right edge.
                let tip_left = if crosshair_x + 12.0 + est_w <= plot_w - 4.0 {
                    crosshair_x + 12.0
                } else {
                    (crosshair_x - 12.0 - est_w).max(4.0)
                };
                let anchor_y = self.hover_local_y.unwrap_or(plot_h * 0.35);
                let tip_top = (anchor_y - est_h * 0.5).clamp(4.0, (plot_h - est_h - 4.0).max(4.0));

                let age_label = self.hover_age_label(hi, max_len);
                let mut tip = div()
                    .absolute()
                    .left(px(tip_left))
                    .top(px(tip_top))
                    .px_2p5()
                    .py_1p5()
                    .rounded(px(glass.radius.min(8.0)))
                    .border_1()
                    .border_color(glass.border)
                    .bg(glass.background)
                    .shadow(glass.shadows)
                    .flex()
                    .flex_col()
                    .gap_1();

                if !self.compact {
                    tip = tip.child(
                        div()
                            .text_size(px(10.0))
                            .text_color(theme.neutral.text_3)
                            .child(age_label),
                    );
                }

                for (name, color, value_text) in tooltip_rows {
                    tip = tip.child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .child(div().w(px(6.0)).h(px(6.0)).rounded_full().bg(color))
                                    .child(
                                        div()
                                            .text_size(px(theme.font_size.xs))
                                            .text_color(theme.neutral.text_2)
                                            .whitespace_nowrap()
                                            .child(name),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(theme.font_size.xs))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(theme.neutral.text_1)
                                    .whitespace_nowrap()
                                    .child(value_text),
                            ),
                    );
                }

                plot = plot.child(tip);
            }
        }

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
                        .child("已暂停"),
                );
            } else if self.is_hover_paused() {
                left = left.child(
                    div()
                        .px_1p5()
                        .py(px(1.0))
                        .rounded(px(theme.radius.sm))
                        .bg(theme.info.light_9)
                        .text_size(px(theme.font_size.xs))
                        .text_color(theme.info.base)
                        .child("悬停暂停"),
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
            LineChartStream::new(4, cx).series(LineChartStreamSeries::new("CPU").samples([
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
    fn paused_and_hover_paused_charts_ignore_push_frame_until_resumed() {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let chart = app.new(|cx| {
            LineChartStream::new(8, cx)
                .sample_interval(Duration::from_millis(600))
                .series(LineChartStreamSeries::new("P-Core").samples([12.0, 18.0]))
                .series(LineChartStreamSeries::new("E-Core").samples([6.0, 9.0]))
        });

        // Hover pauses ingestion automatically while pause_on_hover is true.
        chart.update(&mut app, |c, cx| {
            c.set_hovered(true, cx);
            c.push_frame(&[99.0, 88.0], cx);
        });
        chart.read_with(&app, |c, _| {
            assert!(c.is_hover_paused());
            assert!(c.is_effectively_paused());
            assert_eq!(c.series_slice()[0].latest(), Some(18.0));
            assert_eq!(c.series_slice()[1].latest(), Some(9.0));
        });

        // Leaving hover resumes ingestion immediately.
        chart.update(&mut app, |c, cx| {
            c.set_hovered(false, cx);
            c.push_frame(&[42.0, 21.0], cx);
        });
        chart.read_with(&app, |c, _| {
            assert!(!c.is_effectively_paused());
            assert_eq!(c.series_slice()[0].latest(), Some(42.0));
            assert_eq!(c.series_slice()[1].latest(), Some(21.0));
        });

        // Manual pause also blocks ingestion.
        chart.update(&mut app, |c, cx| {
            c.set_paused(true, cx);
            c.push_frame(&[77.0, 66.0], cx);
        });
        chart.read_with(&app, |c, _| {
            assert!(c.is_paused());
            assert_eq!(c.series_slice()[0].latest(), Some(42.0));
        });
    }

    #[test]
    fn line_chart_stream_renders_cleanly_in_light_and_dark_themes() {
        for theme in [liora_theme::Theme::light(), liora_theme::Theme::dark()] {
            let mut app = gpui::TestAppContext::single();
            app.update(|cx| {
                liora_core::init_liora(cx, theme.clone());
                crate::init_liora(cx);
            });
            let handle = app.add_window(|_, cx| {
                LineChartStream::new(16, cx)
                    .title("CPU Utilization")
                    .unit("%")
                    .sample_interval(Duration::from_millis(600))
                    .y_domain(0.0, 100.0)
                    .curve(LineChartStreamCurve::Step)
                    .series(
                        LineChartStreamSeries::new("Total").samples([18.0, 24.0, 62.0, 41.0, 35.0]),
                    )
                    .series(
                        LineChartStreamSeries::new("Kernel")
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
