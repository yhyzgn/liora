//! Progress module.
//!
//! This public module implements the Liora linear and circular progress indicators. It keeps the reusable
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

use crate::motion::{MotionDuration, MotionEasing, motion_animation};
use gpui::{
    AnimationExt, App, FontWeight, Hsla, IntoElement, ParentElement, PathBuilder, Pixels, Point,
    RenderOnce, SharedString, Styled, Window, canvas, div, linear_color_stop, linear_gradient,
    point, prelude::*, px,
};
use liora_core::Config;
use liora_icons::Icon;
use liora_icons_lucide::IconName;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
/// Options that control progress type behavior.
pub enum ProgressType {
    #[default]
    /// Renders progress as a horizontal line.
    Line,
    /// Uses circular geometry.
    Circle,
    /// Renders a 270-degree open-arc dashboard gauge dial with bottom opening.
    Dashboard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Options that control progress status behavior.
pub enum ProgressStatus {
    /// Uses success semantic color tokens.
    Success,
    /// Uses warning semantic color tokens.
    Warning,
    /// Marks progress with exception/error styling.
    Exception,
}

/// Fluent native GPUI component for rendering Liora progress.
pub struct Progress {
    site: &'static std::panic::Location<'static>,
    unknown: bool,
    percentage: f32,
    type_: ProgressType,
    stroke_width: Pixels,
    status: Option<ProgressStatus>,
    color: Option<Hsla>,
    gradient: Option<Vec<Hsla>>,
    complete_color: Option<Hsla>,
    show_text: bool,
    text_inside: bool,
    text_inside_center: bool,
    animated: bool,
    circle_size: Pixels,
    track_color: Option<Hsla>,
    circle_inner_color: Option<Hsla>,
    text: Option<SharedString>,
    subtitle: Option<SharedString>,
    text_color: Option<Hsla>,
    text_size: Option<Pixels>,
    text_weight: FontWeight,
    thresholds: Vec<(f32, Hsla)>,
}

impl Progress {
    /// Creates a determinate indicator with a percentage bounded to 0 through 100.
    /// NaN falls back to zero so layout and path coordinates remain finite.
    #[track_caller]
    pub fn new(percentage: f32) -> Self {
        Self {
            site: std::panic::Location::caller(),
            unknown: false,
            percentage: if percentage.is_nan() {
                0.0
            } else {
                percentage.clamp(0.0, 100.0)
            },
            type_: ProgressType::Line,
            stroke_width: px(6.0),
            status: None,
            color: None,
            gradient: None,
            complete_color: None,
            show_text: true,
            text_inside: false,
            text_inside_center: false,
            animated: true,
            circle_size: px(120.0),
            track_color: None,
            circle_inner_color: None,
            text: None,
            subtitle: None,
            text_color: None,
            text_size: None,
            text_weight: FontWeight::BOLD,
            thresholds: Vec::new(),
        }
    }

    /// Shows ongoing work whose total size is not yet available.
    /// Replace this with `Progress::new` once the host can report a percentage.
    #[track_caller]
    pub fn indeterminate() -> Self {
        Self {
            unknown: true,
            ..Self::new(0.)
        }
    }

    /// Selects the type used by the component.
    pub fn type_(mut self, t: ProgressType) -> Self {
        self.type_ = t;
        self
    }

    /// Sets the line value used by the component.
    pub fn line(mut self) -> Self {
        self.type_ = ProgressType::Line;
        self
    }

    /// Uses circular shape or clipping.
    pub fn circle(mut self) -> Self {
        self.type_ = ProgressType::Circle;
        self.stroke_width = px(8.0);
        self
    }

    /// Renders a 270-degree open-arc dashboard gauge dial suited for telemetry
    /// metrics such as CPU, temperature, or memory pressure.
    pub fn dashboard(mut self) -> Self {
        self.type_ = ProgressType::Dashboard;
        self.stroke_width = px(10.0);
        self
    }

    /// Adds a compact secondary label beneath the centered value in `Circle`
    /// and `Dashboard` progress modes.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Configures percentage threshold color stops `(min_percentage, color)` so
    /// the indicator automatically shifts color as load rises (e.g. green -> amber -> red).
    pub fn thresholds(mut self, stops: impl IntoIterator<Item = (f32, Hsla)>) -> Self {
        let mut parsed: Vec<(f32, Hsla)> = stops
            .into_iter()
            .filter(|(limit, _)| limit.is_finite())
            .collect();
        parsed.sort_by(|a, b| a.0.total_cmp(&b.0));
        self.thresholds = parsed;
        self
    }

    /// Sets the stroke width used for rendered chart paths.
    pub fn stroke_width(mut self, w: impl Into<Pixels>) -> Self {
        self.stroke_width = w.into();
        self
    }

    /// Sets the ring width value used by the component.
    pub fn ring_width(self, width: impl Into<Pixels>) -> Self {
        self.stroke_width(width)
    }

    /// Sets the thick value used by the component.
    pub fn thick(self) -> Self {
        self.stroke_width(px(20.0))
    }

    /// Sets the status value used by the component.
    pub fn status(mut self, s: ProgressStatus) -> Self {
        self.status = Some(s);
        self
    }

    /// Applies an explicit color instead of the theme-derived default.
    pub fn color(mut self, c: Hsla) -> Self {
        self.color = Some(c);
        self.gradient = None;
        self.complete_color = None;
        self
    }

    /// Applies the primary semantic visual variant.
    pub fn primary(mut self) -> Self {
        self.color = None;
        self.gradient = None;
        self.complete_color = None;
        self.status = None;
        self
    }

    /// Sets the gradient value used by the component.
    pub fn gradient(mut self, colors: Vec<Hsla>) -> Self {
        self.gradient = if colors.is_empty() {
            None
        } else {
            Some(colors)
        };
        self.color = None;
        self
    }

    /// Sets the complete color used by the rendered component.
    pub fn complete_color(mut self, color: Hsla) -> Self {
        self.complete_color = Some(color);
        self
    }

    /// Configures whether text is visible in the rendered component.
    pub fn show_text(mut self, show: bool) -> Self {
        self.show_text = show;
        self
    }

    /// Sets the text inside value used by the component.
    pub fn text_inside(mut self, inside: bool) -> Self {
        self.text_inside = inside;
        self
    }

    /// Sets the text inside center value used by the component.
    pub fn text_inside_center(mut self, center: bool) -> Self {
        self.text_inside_center = center;
        self
    }

    /// Sets the text inside centered value used by the component.
    pub fn text_inside_centered(mut self) -> Self {
        self.text_inside = true;
        self.text_inside_center = true;
        self
    }

    /// Enables animation for progress or motion visuals.
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }

    /// Sets the circle size value used by the component.
    pub fn circle_size(mut self, size: impl Into<Pixels>) -> Self {
        self.circle_size = size.into();
        self
    }

    /// Sets the track color used by the rendered component.
    pub fn track_color(mut self, color: Hsla) -> Self {
        self.track_color = Some(color);
        self
    }

    /// Sets the ring color used by the rendered component.
    pub fn ring_color(self, color: Hsla) -> Self {
        self.track_color(color)
    }

    /// Sets the progress color used by the rendered component.
    pub fn progress_color(self, color: Hsla) -> Self {
        self.color(color)
    }

    /// Sets the circle inner color used by the rendered component.
    pub fn circle_inner_color(mut self, color: Hsla) -> Self {
        self.circle_inner_color = Some(color);
        self
    }

    /// Sets the inner color used by the rendered component.
    pub fn inner_color(self, color: Hsla) -> Self {
        self.circle_inner_color(color)
    }

    /// Applies the text-only visual variant.
    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = Some(text.into());
        self
    }

    /// Sets the center text value used by the component.
    pub fn center_text(self, text: impl Into<SharedString>) -> Self {
        self.text(text)
    }

    /// Applies the foreground text color.
    pub fn text_color(mut self, color: Hsla) -> Self {
        self.text_color = Some(color);
        self
    }

    /// Sets the font size used for text content.
    pub fn text_size(mut self, size: impl Into<Pixels>) -> Self {
        self.text_size = Some(size.into());
        self
    }

    /// Sets the text weight value used by the component.
    pub fn text_weight(mut self, weight: FontWeight) -> Self {
        self.text_weight = weight;
        self
    }
}

fn render_gradient_segments(
    mut bar: gpui::Div,
    colors: Vec<Hsla>,
    complete_color: Option<Hsla>,
    progress: f32,
) -> gpui::Div {
    if progress >= 1.0 {
        if let Some(color) = complete_color.or_else(|| colors.last().copied()) {
            return bar.bg(color);
        }
    }

    if colors.len() == 1 {
        return bar.bg(colors[0]);
    }

    bar = bar.flex().flex_row();
    for pair in colors.windows(2) {
        bar = bar.child(div().h_full().flex_1().bg(linear_gradient(
            90.0,
            linear_color_stop(pair[0], 0.0),
            linear_color_stop(pair[1], 1.0),
        )));
    }
    bar
}

impl RenderOnce for Progress {
    fn render(mut self, _: &mut Window, _: &mut App) -> impl IntoElement {
        // Only the entrance has a timeline. New values, labels and colors must not
        // reset its clock. Hosts can scope repeated call sites with a keyed parent.
        let id = gpui::ElementId::CodeLocation(*self.site);
        if self.unknown && self.status == Some(ProgressStatus::Success) {
            self.unknown = false;
            self.percentage = 100.;
        }
        let terminal = matches!(
            self.status,
            Some(ProgressStatus::Success | ProgressStatus::Exception)
        );
        let animate = self.animated
            && !terminal
            && (self.unknown || (self.percentage > 0. && self.percentage < 100.));
        let phase = if self.unknown { 0. } else { 1. };
        let frame = ProgressFrame {
            progress: self,
            phase,
        };
        if !animate {
            return frame.into_any_element();
        }
        let animation = if frame.progress.unknown {
            motion_animation(MotionDuration::Slow, MotionEasing::Linear).repeat_synced()
        } else {
            motion_animation(MotionDuration::Normal, MotionEasing::EaseOut)
        };
        frame
            .with_animation(id, animation, |mut frame, phase| {
                frame.phase = phase;
                frame
            })
            .into_any_element()
    }
}

// Consume the builder once after GPUI has resolved the clock or reduced-motion
// endpoint. Static and animated paths use exactly the same fill and label rules.
#[derive(gpui::IntoElement)]
struct ProgressFrame {
    progress: Progress,
    phase: f32,
}

impl RenderOnce for ProgressFrame {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = &cx.global::<Config>().theme;
        let progress = self.progress;
        let phase = self.phase;
        let target = if progress.unknown {
            0.25
        } else {
            progress.percentage / 100.
        };
        let threshold_color = progress
            .thresholds
            .iter()
            .rfind(|(limit, _)| progress.percentage >= *limit)
            .or_else(|| progress.thresholds.first())
            .map(|(_, color)| *color);
        let status_color = match progress.status {
            Some(ProgressStatus::Success) => theme.success.base,
            Some(ProgressStatus::Warning) => theme.warning.base,
            Some(ProgressStatus::Exception) => theme.danger.base,
            None => progress
                .color
                .or(threshold_color)
                .unwrap_or(theme.primary.base),
        };
        let gradient = if progress.status.is_none() {
            progress.gradient
        } else {
            None
        };
        let percent_text = progress.text.unwrap_or_else(|| {
            if progress.unknown {
                "…".into()
            } else {
                // Rounding a partial report up to 100 would contradict the track.
                let percent = if progress.percentage >= 100. {
                    100
                } else {
                    progress.percentage.round().min(99.) as i32
                };
                format!("{percent}%").into()
            }
        });

        if progress.type_ == ProgressType::Line {
            let inside_center = progress.show_text
                && progress.text_inside
                && (progress.text_inside_center || progress.unknown);
            // Pick a WCAG-legible foreground for the active fill so dark-mode bars stay readable.
            let inside_fg = crate::filled_foreground_or(status_color, theme.neutral.inverted);
            let center_text_color = if progress.percentage >= 50.0 {
                inside_fg
            } else {
                theme.neutral.text_2
            };
            let bar = div()
                .h_full()
                .rounded_full()
                .overflow_hidden()
                .when(gradient.is_none(), |s| s.bg(status_color))
                .when_some(gradient, |s, colors| {
                    render_gradient_segments(s, colors, progress.complete_color, target)
                })
                .when(
                    progress.show_text
                        && progress.text_inside
                        && !progress.text_inside_center
                        && progress.percentage > 0.0,
                    |s| {
                        s.min_w(px(36.0))
                            .flex()
                            .items_center()
                            .justify_end()
                            .px_2()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(inside_fg)
                                    .whitespace_nowrap()
                                    .child(percent_text.clone()),
                            )
                    },
                );

            let bar = if progress.unknown {
                // A moving segment has no meaningful leading edge or percent label.
                let offset = gpui::pulsating_between(0., 1. - target)(phase);
                bar.absolute()
                    .left(gpui::relative(offset))
                    .w(gpui::relative(target))
            } else {
                bar.w(gpui::relative(target * phase))
            };

            let track = div()
                .relative()
                .flex_1()
                .h(progress.stroke_width)
                .bg(progress.track_color.unwrap_or(theme.neutral.hover))
                .rounded_full()
                .overflow_hidden()
                .child(bar)
                .when(inside_center, |s| {
                    s.child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .size_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_xs()
                            .text_color(center_text_color)
                            .whitespace_nowrap()
                            .child(percent_text.clone()),
                    )
                });

            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_2()
                .w_full()
                .child(track)
                .when(progress.show_text && !progress.text_inside, |s| {
                    s.child(
                        div()
                            .flex()
                            .items_center()
                            .justify_start()
                            .w(px(40.0))
                            .child(match progress.status {
                                Some(ProgressStatus::Success) => Icon::new(IconName::CircleCheck)
                                    .size(px(16.0))
                                    .color(theme.success.base)
                                    .into_any_element(),
                                Some(ProgressStatus::Exception) => Icon::new(IconName::CircleX)
                                    .size(px(16.0))
                                    .color(theme.danger.base)
                                    .into_any_element(),
                                _ => div()
                                    .text_xs()
                                    .text_color(theme.neutral.text_2)
                                    .child(percent_text)
                                    .into_any_element(),
                            }),
                    )
                })
                .into_any_element()
        } else {
            let track_color = progress.track_color.unwrap_or(theme.neutral.hover);
            let inner_color = progress.circle_inner_color.unwrap_or(theme.neutral.card);
            let text_color = progress.text_color.unwrap_or(theme.neutral.text_1);
            let text_size = progress.text_size.unwrap_or(px(theme.font_size.xl));
            let show_text = progress.show_text;
            let text_weight = progress.text_weight;

            let base = div()
                .relative()
                .flex_none()
                .w(progress.circle_size)
                .h(progress.circle_size);

            let start = if progress.unknown { phase } else { 0. };
            let length = if progress.unknown {
                target
            } else {
                target * phase
            };
            let is_dashboard = progress.type_ == ProgressType::Dashboard;
            // Dashboard mode sweeps 270 degrees (0.75 turns) from bottom-left (0.625) to bottom-right (1.375).
            let (track_range, value_range) = if is_dashboard {
                let sweep = 0.75_f32;
                let base_angle = 0.625_f32;
                (
                    base_angle..(base_angle + sweep),
                    (base_angle + start * sweep)..(base_angle + (start + length) * sweep),
                )
            } else {
                (0.0..1.0, start..(start + length))
            };
            let base = base.child(render_circle_canvas(
                track_range,
                value_range,
                progress.circle_size,
                progress.stroke_width,
                track_color,
                resolved_progress_color(
                    status_color,
                    gradient.as_deref(),
                    progress.complete_color,
                    target,
                ),
                gradient,
                progress.complete_color,
                inner_color,
            ));
            let subtitle_color = theme.neutral.text_3;
            let subtitle = progress.subtitle;
            base.when(show_text, |base| {
                base.child(render_circle_center_text(
                    percent_text,
                    subtitle,
                    text_color,
                    subtitle_color,
                    text_size,
                    text_weight,
                ))
            })
            .into_any_element()
        }
    }
}

fn render_circle_center_text(
    text: SharedString,
    subtitle: Option<SharedString>,
    text_color: Hsla,
    subtitle_color: Hsla,
    text_size: Pixels,
    text_weight: FontWeight,
) -> impl IntoElement {
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(2.0))
        .child(
            div()
                .text_color(text_color)
                .text_size(text_size)
                .font_weight(text_weight)
                .whitespace_nowrap()
                .child(text),
        )
        .when_some(subtitle, |s, sub| {
            s.child(
                div()
                    .text_color(subtitle_color)
                    .text_size(px((f32::from(text_size) * 0.62).max(10.0)))
                    .whitespace_nowrap()
                    .child(sub),
            )
        })
}

fn render_circle_canvas(
    track_arc: std::ops::Range<f32>,
    arc: std::ops::Range<f32>,
    size: Pixels,
    stroke_width: Pixels,
    track_color: Hsla,
    progress_color: Hsla,
    gradient: Option<Vec<Hsla>>,
    complete_color: Option<Hsla>,
    inner_color: Hsla,
) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let width = bounds.right() - bounds.left();
            let height = bounds.bottom() - bounds.top();
            let outer_radius = (width.min(height).as_f32() / 2.0).max(1.0);
            let ring_width = stroke_width.as_f32().clamp(1.0, outer_radius);
            let inner_radius = (outer_radius - ring_width).max(0.0);
            let center = point(bounds.left() + width / 2.0, bounds.top() + height / 2.0);

            // Fill annular geometry instead of stroking an arc.  GPUI path strokes
            // can expose hard pixel stair-steps on circular caps; polygonal ring
            // fills with sub-pixel feather layers produce noticeably smoother edges
            // while staying fully native to the GPUI renderer.
            paint_smooth_annular_sector(
                window,
                center,
                outer_radius,
                inner_radius,
                track_arc.start,
                track_arc.end,
                track_color,
            );
            if let Some(colors) = gradient.as_deref() {
                paint_gradient_annular_sector(
                    window,
                    center,
                    outer_radius,
                    inner_radius,
                    arc.clone(),
                    colors,
                    complete_color,
                );
            } else {
                paint_smooth_annular_sector(
                    window,
                    center,
                    outer_radius,
                    inner_radius,
                    arc.start,
                    arc.end,
                    progress_color,
                );
            }

            if inner_radius > 0.0 {
                paint_smooth_circle(window, center, inner_radius, inner_color);
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .w(size)
    .h(size)
}

fn resolved_progress_color(
    fallback: Hsla,
    gradient: Option<&[Hsla]>,
    complete_color: Option<Hsla>,
    target: f32,
) -> Hsla {
    if target >= 1.0 {
        complete_color
            .or_else(|| gradient.and_then(|colors| colors.last().copied()))
            .unwrap_or(fallback)
    } else {
        gradient
            .and_then(|colors| colors.first().copied())
            .unwrap_or(fallback)
    }
}

fn paint_gradient_annular_sector(
    window: &mut Window,
    center: Point<Pixels>,
    outer_radius: f32,
    inner_radius: f32,
    arc: std::ops::Range<f32>,
    colors: &[Hsla],
    complete_color: Option<Hsla>,
) {
    let progress = (arc.end - arc.start).clamp(0., 1.);
    if progress <= f32::EPSILON || colors.is_empty() {
        return;
    }
    if colors.len() == 1 {
        let color = if progress >= 1.0 {
            complete_color.unwrap_or(colors[0])
        } else {
            colors[0]
        };
        paint_smooth_annular_sector(
            window,
            center,
            outer_radius,
            inner_radius,
            arc.start,
            arc.end,
            color,
        );
        return;
    }
    let segment_count = colors.len().saturating_sub(1).max(1);
    for index in 0..segment_count {
        let start = index as f32 / segment_count as f32;
        let end = (index + 1) as f32 / segment_count as f32;
        if start >= progress {
            break;
        }
        let segment_end = end.min(progress);
        let color = if progress >= 1.0 && index + 1 == segment_count {
            complete_color.unwrap_or(colors[index + 1])
        } else {
            colors[index].blend(colors[index + 1].opacity(0.62))
        };
        paint_smooth_annular_sector(
            window,
            center,
            outer_radius,
            inner_radius,
            arc.start + start,
            arc.start + segment_end,
            color,
        );
    }
}
fn paint_smooth_annular_sector(
    window: &mut Window,
    center: Point<Pixels>,
    outer_radius: f32,
    inner_radius: f32,
    start_progress: f32,
    end_progress: f32,
    color: Hsla,
) {
    // An indeterminate arc crosses twelve o'clock. Limit its sweep, not its
    // absolute end angle, to keep both caps moving across the seam.
    let start = start_progress;
    let end = end_progress.min(start + 1.);
    if end <= start || outer_radius <= 0.0 || outer_radius <= inner_radius {
        return;
    }

    // Use lyon's native arc commands with a tighter tessellation tolerance instead
    // of a hand-sampled polygon. This keeps the ring boundary curved at the GPU
    // geometry level and avoids visible segment stair-steps on the circular edge.
    if let Some(path) = annular_sector_arc_path(center, outer_radius, inner_radius, start, end) {
        window.paint_path(path, color);
    }

    // A very thin translucent fringe blends the final raster edge into the
    // surrounding pixels. It is intentionally tiny so it smooths without making
    // the ring look blurry or changing the requested ring width.
    let feather = 0.45;
    if let Some(path) = annular_sector_arc_path(
        center,
        outer_radius + feather,
        outer_radius.max(inner_radius + 0.1),
        start,
        end,
    ) {
        window.paint_path(path, color.opacity(0.16));
    }
    if inner_radius > feather {
        if let Some(path) = annular_sector_arc_path(
            center,
            inner_radius,
            (inner_radius - feather).max(0.0),
            start,
            end,
        ) {
            window.paint_path(path, color.opacity(0.10));
        }
    }
}

fn paint_smooth_circle(window: &mut Window, center: Point<Pixels>, radius: f32, color: Hsla) {
    if let Some(path) = circle_fill_path(center, radius) {
        window.paint_path(path, color);
    }
    if let Some(path) = annular_sector_arc_path(center, radius + 0.45, radius, 0.0, 1.0) {
        window.paint_path(path, color.opacity(0.24));
    }
}

fn annular_sector_arc_path(
    center: Point<Pixels>,
    outer_radius: f32,
    inner_radius: f32,
    start_progress: f32,
    end_progress: f32,
) -> Option<gpui::Path> {
    if !outer_radius.is_finite()
        || !inner_radius.is_finite()
        || outer_radius <= 0.0
        || inner_radius < 0.0
        || outer_radius <= inner_radius
    {
        return None;
    }

    let start_deg = -90.0 + start_progress * 360.0;
    let end_deg = -90.0 + end_progress * 360.0;
    let sweep_deg = (end_deg - start_deg).clamp(0.0, 360.0);
    if sweep_deg <= f32::EPSILON {
        return None;
    }

    if sweep_deg >= 359.999 {
        return ring_fill_path(center, outer_radius, inner_radius);
    }

    let outer_start = polar_degrees(center, outer_radius, start_deg);
    let outer_end = polar_degrees(center, outer_radius, end_deg);
    let inner_start = polar_degrees(center, inner_radius, start_deg);
    let inner_end = polar_degrees(center, inner_radius, end_deg);
    let large_arc = sweep_deg > 180.0;
    let mut builder = PathBuilder::fill();
    builder.move_to(outer_start);
    builder.arc_to(
        point(px(outer_radius), px(outer_radius)),
        px(0.0),
        large_arc,
        true,
        outer_end,
    );
    builder.line_to(inner_end);
    builder.arc_to(
        point(px(inner_radius), px(inner_radius)),
        px(0.0),
        large_arc,
        false,
        inner_start,
    );
    builder.close();
    builder.build().ok()
}

fn ring_fill_path(
    center: Point<Pixels>,
    outer_radius: f32,
    inner_radius: f32,
) -> Option<gpui::Path> {
    if outer_radius <= 0.0 || inner_radius < 0.0 || outer_radius <= inner_radius {
        return None;
    }

    let outer_top = polar_degrees(center, outer_radius, -90.0);
    let outer_bottom = polar_degrees(center, outer_radius, 90.0);
    let inner_top = polar_degrees(center, inner_radius, -90.0);
    let inner_bottom = polar_degrees(center, inner_radius, 90.0);

    // GPUI's even-odd fill keeps the counter-rotating inner contour hollow.
    let mut builder = PathBuilder::fill();
    builder.move_to(outer_top);
    builder.arc_to(
        point(px(outer_radius), px(outer_radius)),
        px(0.0),
        false,
        true,
        outer_bottom,
    );
    builder.arc_to(
        point(px(outer_radius), px(outer_radius)),
        px(0.0),
        false,
        true,
        outer_top,
    );
    builder.line_to(inner_top);
    builder.arc_to(
        point(px(inner_radius), px(inner_radius)),
        px(0.0),
        false,
        false,
        inner_bottom,
    );
    builder.arc_to(
        point(px(inner_radius), px(inner_radius)),
        px(0.0),
        false,
        false,
        inner_top,
    );
    builder.close();
    builder.build().ok()
}

fn circle_fill_path(center: Point<Pixels>, radius: f32) -> Option<gpui::Path> {
    if radius <= 0.0 || !radius.is_finite() {
        return None;
    }

    let top = polar_degrees(center, radius, -90.0);
    let bottom = polar_degrees(center, radius, 90.0);
    let mut builder = PathBuilder::fill();
    builder.move_to(top);
    builder.arc_to(point(px(radius), px(radius)), px(0.0), false, true, bottom);
    builder.arc_to(point(px(radius), px(radius)), px(0.0), false, true, top);
    builder.close();
    builder.build().ok()
}

fn polar_degrees(center: Point<Pixels>, radius: f32, degrees: f32) -> Point<Pixels> {
    let radians = degrees.to_radians();
    point(
        center.x + px(radius * radians.cos()),
        center.y + px(radius * radians.sin()),
    )
}

impl IntoElement for Progress {
    type Element = gpui::ViewElement<Self>;
    fn into_element(self) -> Self::Element {
        gpui::ViewElement::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_thick_sets_stroke_width() {
        assert_eq!(Progress::new(42.0).thick().stroke_width, px(20.0));
    }

    #[test]
    fn progress_circle_builder_tracks_shape_size_and_ring_styles() {
        let progress = Progress::new(42.0)
            .circle()
            .circle_size(px(144.0))
            .ring_width(px(12.0))
            .ring_color(gpui::black())
            .progress_color(gpui::white())
            .inner_color(gpui::white().opacity(0.5))
            .gradient(vec![gpui::blue(), gpui::green()])
            .complete_color(gpui::green());
        assert_eq!(progress.type_, ProgressType::Circle);
        assert_eq!(progress.circle_size, px(144.0));
        assert_eq!(progress.stroke_width, px(12.0));
        assert_eq!(progress.track_color, Some(gpui::black()));
        assert_eq!(progress.gradient, Some(vec![gpui::blue(), gpui::green()]));
        assert_eq!(progress.complete_color, Some(gpui::green()));
        assert_eq!(
            progress.circle_inner_color,
            Some(gpui::white().opacity(0.5))
        );
    }

    #[test]
    fn progress_animation_defaults_on_and_can_disable() {
        assert!(Progress::new(42.0).animated);
        assert!(!Progress::new(42.0).animated(false).animated);
    }

    #[test]
    fn progress_clamps_percentage_to_valid_range() {
        assert_eq!(Progress::new(f32::NAN).percentage, 0.0);
        assert_eq!(Progress::new(-12.0).percentage, 0.0);
        assert_eq!(Progress::new(128.0).percentage, 100.0);
    }
    #[gpui::test]
    fn dense_reports_keep_the_latest_fill_and_terminal_states_stop(cx: &mut gpui::TestAppContext) {
        struct Reports(f32, Option<ProgressStatus>);
        impl gpui::Render for Reports {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let mut bar = Progress::new(self.0).show_text(false);
                let mut ring = Progress::new(self.0).circle().show_text(false);
                if let Some(status) = self.1 {
                    bar = bar.status(status);
                    ring = ring.status(status);
                }
                div().flex().flex_col().w(px(400.)).child(bar).child(ring)
            }
        }
        cx.update(crate::init_liora);
        cx.update(|cx| cx.set_reduce_motion(false));
        let handle = cx.open_window(gpui::size(px(400.), px(240.)), |_, _| Reports(20., None));
        let mut visual = gpui::VisualTestContext::from_window(handle.into(), cx);
        let draw = |visual: &mut gpui::VisualTestContext| {
            visual.update(|window, cx| {
                window.run_next_frame_callbacks(cx);
                window.refresh();
                window.draw(cx);
                let primary = cx.global::<Config>().theme.primary.base;
                let width = window
                    .painted_quads()
                    .into_iter()
                    .find(|quad| quad.background.as_solid() == Some(primary))
                    .map_or(0., |quad| quad.bounds.size.width.0 / window.scale_factor());
                (width, window.run_next_frame_callbacks(cx))
            })
        };
        assert!(draw(&mut visual).1 > 0);
        cx.advance_clock(std::time::Duration::from_millis(400));
        assert_eq!(draw(&mut visual), (80., 0));
        // Simulate bursty forward and backward reports faster than the entrance animation.
        for i in 0..200 {
            let value = (i * 17 % 97 + 1) as f32;
            handle
                .update(cx, |host, _, cx| {
                    host.0 = value;
                    cx.notify();
                })
                .unwrap();
            let (width, callbacks) = draw(&mut visual);
            assert!(
                (width - value * 4.).abs() < 0.1,
                "{value}% was drawn at {width}px"
            );
            assert_eq!(callbacks, 0);
        }
        for (value, status) in [
            (100., None),
            (30., Some(ProgressStatus::Exception)),
            (100., Some(ProgressStatus::Success)),
        ] {
            handle
                .update(cx, |host, _, cx| {
                    *host = Reports(value, status);
                    cx.notify();
                })
                .unwrap();
            assert_eq!(draw(&mut visual).1, 0);
        }
    }

    #[gpui::test]
    fn unknown_work_moves_until_reduced_failed_or_unmounted(cx: &mut gpui::TestAppContext) {
        struct Job(Option<ProgressStatus>, bool);
        impl gpui::Render for Job {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let mut bar = Progress::indeterminate().show_text(false);
                let mut ring = Progress::indeterminate().circle().show_text(false);
                if let Some(status) = self.0 {
                    bar = bar.status(status);
                    ring = ring.status(status);
                }
                div()
                    .flex()
                    .flex_col()
                    .w(px(400.))
                    .when(self.1, |s| s.child(bar).child(ring))
            }
        }
        cx.update(crate::init_liora);
        cx.update(|cx| cx.set_reduce_motion(false));
        let handle = cx.open_window(gpui::size(px(400.), px(240.)), |_, _| Job(None, true));
        let mut visual = gpui::VisualTestContext::from_window(handle.into(), cx);
        let mut draw = |reduced| {
            visual.update(|window, cx| {
                cx.set_reduce_motion(reduced);
                window.run_next_frame_callbacks(cx);
                window.refresh();
                window.draw(cx);
                let theme = &cx.global::<Config>().theme;
                let fill = window
                    .painted_quads()
                    .into_iter()
                    .find(|quad| {
                        [theme.primary.base, theme.danger.base, theme.success.base]
                            .into_iter()
                            .any(|color| quad.background.as_solid() == Some(color))
                    })
                    .map(|quad| {
                        (
                            quad.bounds.origin.x.0 / window.scale_factor(),
                            quad.bounds.size.width.0 / window.scale_factor(),
                        )
                    });
                (fill, window.run_next_frame_callbacks(cx))
            })
        };
        // One quarter of the track moves without suggesting a measured percentage.
        assert_eq!(draw(false), (Some((150., 100.)), 2));
        cx.advance_clock(std::time::Duration::from_millis(225));
        assert_eq!(draw(false), (Some((300., 100.)), 2));
        assert_eq!(draw(true), (Some((150., 100.)), 0));
        for (status, width) in [
            (ProgressStatus::Exception, 100.),
            (ProgressStatus::Success, 400.),
        ] {
            handle
                .update(cx, |host, _, cx| {
                    host.0 = Some(status);
                    cx.notify();
                })
                .unwrap();
            let (fill, count) = draw(false);
            assert_eq!(fill.unwrap().1, width);
            assert_eq!(count, 0);
        }
        handle
            .update(cx, |host, _, cx| {
                *host = Job(None, true);
                cx.notify();
            })
            .unwrap();
        assert_eq!(draw(false).1, 2);
        handle
            .update(cx, |host, _, cx| {
                host.1 = false;
                cx.notify();
            })
            .unwrap();
        assert_eq!(draw(false), (None, 0));
    }

    struct ProgressPaintSurface;

    impl gpui::Render for ProgressPaintSurface {
        fn render(
            &mut self,
            _: &mut gpui::Window,
            _: &mut gpui::Context<Self>,
        ) -> impl IntoElement {
            div()
                .debug_selector(|| "progress-host".to_owned())
                .w(px(400.0))
                .child(
                    Progress::new(50.0)
                        .status(ProgressStatus::Warning)
                        .animated(false),
                )
        }
    }

    #[test]
    fn public_warning_progress_paints_half_value_with_semantic_color()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let handle = app.open_window(gpui::size(px(400.0), px(100.0)), |_, _| {
            ProgressPaintSurface
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.draw(cx));

        let host = window
            .debug_bounds("progress-host")
            .ok_or("public Progress host must render")?;
        assert_eq!(host.size.width, px(400.0));
        let warning = app.update(|cx| cx.global::<Config>().theme.warning.base);
        let (scale, fills) = window.update(|window, _| {
            let fills = window
                .painted_quads()
                .into_iter()
                .filter(|quad| quad.background.as_solid() == Some(warning))
                .collect::<Vec<_>>();
            (window.scale_factor(), fills)
        });

        // GPUI can partition a rounded fill into masked strips and an interior.
        // Verify the masks cover one bar while every piece keeps its full bounds.
        let bounds = fills.first().ok_or("missing warning progress fill")?.bounds;
        assert_eq!(bounds.size.width, px(176.0).scale(scale));
        assert_eq!(bounds.size.height, px(6.0).scale(scale));
        let mut covered = 0.0;
        for fill in fills {
            assert_eq!(fill.bounds, bounds);
            let visible = fill.content_mask.bounds.intersect(&bounds);
            covered += visible.size.width.0 * visible.size.height.0;
        }
        assert_eq!(covered, bounds.size.width.0 * bounds.size.height.0);
        app.quit();
        Ok(())
    }

    #[test]
    fn progress_gradient_complete_color_resolution_matches_completion_state() {
        let fallback = gpui::black();
        let colors = [gpui::blue(), gpui::green()];
        assert_eq!(
            resolved_progress_color(fallback, Some(&colors), Some(gpui::red()), 1.0),
            gpui::red()
        );
        assert_eq!(
            resolved_progress_color(fallback, Some(&colors), None, 1.0),
            gpui::green()
        );
        assert_eq!(
            resolved_progress_color(fallback, Some(&colors), Some(gpui::red()), 0.5),
            gpui::blue()
        );
    }
    #[test]
    fn line_gradient_completion_uses_solid_fills_and_preserves_gradient_rendering() {
        let colors = vec![gpui::blue(), gpui::green()];
        let complete = gpui::red();

        let mut explicit = render_gradient_segments(div(), colors.clone(), Some(complete), 1.0);
        assert_eq!(
            explicit.style().background,
            Some(gpui::Fill::from(complete))
        );

        let mut fallback = render_gradient_segments(div(), colors.clone(), None, 1.0);
        assert_eq!(
            fallback.style().background,
            Some(gpui::Fill::from(gpui::green()))
        );

        let mut in_progress = render_gradient_segments(div(), colors, Some(complete), 0.9999);
        assert!(in_progress.style().background.is_none());

        let mut single = render_gradient_segments(div(), vec![gpui::blue()], None, 0.5);
        assert_eq!(
            single.style().background,
            Some(gpui::Fill::from(gpui::blue()))
        );
    }

    #[test]
    fn progress_custom_text_tracks_style() {
        let progress = Progress::new(86.0)
            .circle()
            .center_text("Deploy")
            .text_color(gpui::white())
            .text_size(px(22.0))
            .text_weight(FontWeight::NORMAL);
        assert_eq!(
            progress.text.as_ref().map(|text| text.as_ref()),
            Some("Deploy")
        );
        assert_eq!(progress.text_size, Some(px(22.0)));
        assert_eq!(progress.text_weight, FontWeight::NORMAL);
    }

    #[test]
    fn progress_dashboard_tracks_thresholds_and_renders_in_light_and_dark() {
        let low = gpui::green();
        let mid = gpui::yellow();
        let high = gpui::red();
        let progress = Progress::new(72.0).dashboard().subtitle("CPU").thresholds([
            (85.0, high),
            (0.0, low),
            (60.0, mid),
        ]);
        assert_eq!(progress.type_, ProgressType::Dashboard);
        assert_eq!(progress.subtitle.as_deref(), Some("CPU"));
        assert_eq!(
            progress.thresholds,
            vec![(0.0, low), (60.0, mid), (85.0, high)]
        );

        struct DashboardSurface {
            theme: liora_theme::Theme,
        }
        impl gpui::Render for DashboardSurface {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                Progress::new(72.0)
                    .dashboard()
                    .subtitle("Package")
                    .thresholds([
                        (0.0, self.theme.success.base),
                        (60.0, self.theme.warning.base),
                        (85.0, self.theme.danger.base),
                    ])
                    .animated(false)
            }
        }

        for theme in [liora_theme::Theme::light(), liora_theme::Theme::dark()] {
            let mut app = gpui::TestAppContext::single();
            app.update(|cx| liora_core::init_liora(cx, theme.clone()));
            let handle = app.add_window(|_, _| DashboardSurface {
                theme: theme.clone(),
            });
            let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
            window.update(|window, cx| {
                window.draw(cx);
            });
            app.quit();
        }
    }
}
