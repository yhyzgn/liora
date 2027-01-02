//! Range Navigator module.
//!
//! This public module implements a timeline overview brush and waveform range
//! navigator inspired by high-density telemetry history scrubbers. It renders
//! a full-range waveform minimap with an interactive selection window that users
//! can pan, resize from either edge, click-to-jump, double-click to reset, or
//! nudge via keyboard.
//!
//! ## Usage model
//!
//! Store `RangeNavigator` as a `gpui::Entity<RangeNavigator>` in the parent view
//! and subscribe to [`RangeNavigator::on_change`] or slice backing series with
//! [`RangeNavigator::visible_slice`] to drive a linked detail chart or table.
//!
//! ## Design contract
//!
//! All track fills, outside-window dim masks, active window borders, and grip
//! handles derive from `liora-theme` tokens so both light and dark modes stay
//! legible without hardcoded light backgrounds.

use crate::chart::ChartLineStyle;
use crate::chart_scale::{ScaleLinear, expand_flat_domain};
use crate::chart_shape::{area_path, line_path_with_style};
use gpui::{
    App, Background, Bounds, Context, FocusHandle, Focusable, Hsla, IntoElement, KeyDownEvent,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Render, SharedString,
    Window, canvas, div, fill, point, prelude::*, px, size,
};
use liora_core::{Config, unique_id};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq)]
enum DragMode {
    Move {
        anchor_ratio: f32,
        initial_start: f32,
        initial_end: f32,
    },
    ResizeLeft,
    ResizeRight,
}

/// Interactive timeline waveform minimap and range brush navigator.
///
/// Displays an overview waveform behind a draggable, resizable viewport window
/// normalized to `[0.0, 1.0]` with pointer, double-click reset, and keyboard
/// navigation support.
pub struct RangeNavigator {
    id: SharedString,
    samples: Vec<f64>,
    start: f32,
    end: f32,
    min_span: f32,
    height: Pixels,
    color: Option<Hsla>,
    stepped: bool,
    start_label: Option<SharedString>,
    end_label: Option<SharedString>,
    focus_handle: FocusHandle,
    drag: Option<DragMode>,
    last_track_bounds: Option<Bounds<Pixels>>,
    on_change: Option<Rc<dyn Fn(f32, f32, &mut Window, &mut App) + 'static>>,
}

impl RangeNavigator {
    /// Creates a `RangeNavigator` seeded with overview waveform `samples` and
    /// an initial full selection window `[0.0, 1.0]`.
    pub fn new(samples: impl IntoIterator<Item = f64>, cx: &mut Context<Self>) -> Self {
        Self {
            id: unique_id("range-navigator"),
            samples: samples.into_iter().filter(|v| v.is_finite()).collect(),
            start: 0.0,
            end: 1.0,
            min_span: 0.05,
            height: px(40.0),
            color: None,
            stepped: true,
            start_label: None,
            end_label: None,
            focus_handle: cx.focus_handle().tab_stop(true),
            drag: None,
            last_track_bounds: None,
            on_change: None,
        }
    }

    /// Assigns a stable element ID for GPUI state isolation and testing.
    ///
    /// Supply unique IDs when mounting multiple navigators in one view.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the initial normalized selection window `(start, end)` in `[0.0, 1.0]`.
    ///
    /// Out-of-order or overly narrow bounds are normalized to respect [`Self::min_span`].
    pub fn range(mut self, start: f32, end: f32) -> Self {
        let (s, e) = clamp_range(start, end, self.min_span);
        self.start = s;
        self.end = e;
        self
    }

    /// Sets the minimum allowed normalized span between `start` and `end`.
    ///
    /// Clamped to `[0.02, 1.0]` so handles always remain separable.
    pub fn min_span(mut self, min_span: f32) -> Self {
        self.min_span = min_span.clamp(0.02, 1.0);
        let (s, e) = clamp_range(self.start, self.end, self.min_span);
        self.start = s;
        self.end = e;
        self
    }

    /// Sets the waveform track height in logical pixels.
    ///
    /// Defaults to `40px`.
    pub fn height(mut self, height: Pixels) -> Self {
        self.height = height;
        self
    }

    /// Overrides the waveform stroke and active selection frame accent color.
    ///
    /// Defaults to `theme.info.base`.
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    /// Chooses stepped bucket waveform rendering (`true`) or straight segments (`false`).
    ///
    /// Defaults to `true` to match discrete telemetry history windows.
    pub fn stepped(mut self, stepped: bool) -> Self {
        self.stepped = stepped;
        self
    }

    /// Sets flanking labels shown on the left and right edges of the navigator
    /// bar (for example start and end dates).
    pub fn labels(mut self, start: impl Into<SharedString>, end: impl Into<SharedString>) -> Self {
        self.start_label = Some(start.into());
        self.end_label = Some(end.into());
        self
    }

    /// Registers a callback invoked whenever the normalized `(start, end)`
    /// selection window changes via pointer drag, reset, or keyboard input.
    pub fn on_change(
        mut self,
        callback: impl Fn(f32, f32, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(callback));
        self
    }

    /// Returns the current normalized selection window `(start, end)` in `[0.0, 1.0]`.
    ///
    /// Always satisfies `0.0 <= start < end <= 1.0`.
    pub fn selected_range(&self) -> (f32, f32) {
        (self.start, self.end)
    }

    /// Programmatically updates the normalized selection window without invoking
    /// `on_change`.
    pub fn set_range(&mut self, start: f32, end: f32, cx: &mut Context<Self>) {
        let (s, e) = clamp_range(start, end, self.min_span);
        if (self.start - s).abs() < f32::EPSILON && (self.end - e).abs() < f32::EPSILON {
            return;
        }
        self.start = s;
        self.end = e;
        cx.notify();
    }

    /// Replaces the overview waveform samples and triggers a redraw.
    ///
    /// Non-finite entries are filtered out automatically.
    pub fn set_samples(&mut self, samples: impl IntoIterator<Item = f64>, cx: &mut Context<Self>) {
        self.samples = samples.into_iter().filter(|v| v.is_finite()).collect();
        cx.notify();
    }

    /// Slices any slice of backing data points to the currently selected window.
    ///
    /// Guarantees at least one element whenever `items` is non-empty.
    pub fn visible_slice<'a, T>(&self, items: &'a [T]) -> &'a [T] {
        if items.is_empty() {
            return items;
        }
        let len = items.len();
        let lo = ((self.start * len as f32).floor() as usize).min(len - 1);
        let hi = ((self.end * len as f32).ceil() as usize).clamp(lo + 1, len);
        &items[lo..hi]
    }

    fn ratio_at(&self, x: Pixels) -> Option<f32> {
        let bounds = self.last_track_bounds?;
        if bounds.size.width <= px(0.0) {
            return None;
        }
        Some(((x - bounds.left()) / bounds.size.width).clamp(0.0, 1.0))
    }

    fn commit_range(
        owner: &gpui::WeakEntity<Self>,
        start: f32,
        end: f32,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(entity) = owner.upgrade() else {
            return;
        };
        let change = entity.update(cx, |this, cx| {
            let (s, e) = clamp_range(start, end, this.min_span);
            if (this.start - s).abs() < 1e-4 && (this.end - e).abs() < 1e-4 {
                return None;
            }
            this.start = s;
            this.end = e;
            cx.notify();
            this.on_change.clone().map(|cb| (cb, s, e))
        });
        if let Some((cb, s, e)) = change {
            cb(s, e, window, cx);
        }
    }

    fn handle_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.focus(&self.focus_handle, cx);
        if event.click_count >= 2 {
            self.drag = None;
            let owner = cx.weak_entity();
            window.defer(cx, move |window, cx| {
                Self::commit_range(&owner, 0.0, 1.0, window, cx);
            });
            return;
        }
        let Some(bounds) = self.last_track_bounds else {
            return;
        };
        let Some(ratio) = self.ratio_at(event.position.x) else {
            return;
        };
        let handle_tol = (10.0 / f32::from(bounds.size.width).max(1.0)).clamp(0.015, 0.06);
        if (ratio - self.start).abs() <= handle_tol {
            self.drag = Some(DragMode::ResizeLeft);
        } else if (ratio - self.end).abs() <= handle_tol {
            self.drag = Some(DragMode::ResizeRight);
        } else if ratio >= self.start && ratio <= self.end {
            self.drag = Some(DragMode::Move {
                anchor_ratio: ratio,
                initial_start: self.start,
                initial_end: self.end,
            });
        } else {
            // Jump the viewport window so it centers on the clicked timestamp.
            let span = (self.end - self.start).max(self.min_span);
            let next_start = (ratio - span * 0.5).clamp(0.0, 1.0 - span);
            let next_end = (next_start + span).min(1.0);
            self.drag = Some(DragMode::Move {
                anchor_ratio: ratio,
                initial_start: next_start,
                initial_end: next_end,
            });
            let owner = cx.weak_entity();
            window.defer(cx, move |window, cx| {
                Self::commit_range(&owner, next_start, next_end, window, cx);
            });
        }
    }

    fn handle_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(mode) = self.drag else {
            return;
        };
        if !event.dragging() {
            self.drag = None;
            return;
        }
        let Some(ratio) = self.ratio_at(event.position.x) else {
            return;
        };
        let (next_start, next_end) = match mode {
            DragMode::ResizeLeft => (ratio.min(self.end - self.min_span).max(0.0), self.end),
            DragMode::ResizeRight => (self.start, ratio.max(self.start + self.min_span).min(1.0)),
            DragMode::Move {
                anchor_ratio,
                initial_start,
                initial_end,
            } => {
                let span = initial_end - initial_start;
                let delta = ratio - anchor_ratio;
                let s = (initial_start + delta).clamp(0.0, 1.0 - span);
                (s, s + span)
            }
        };
        let owner = cx.weak_entity();
        window.defer(cx, move |window, cx| {
            Self::commit_range(&owner, next_start, next_end, window, cx);
        });
    }

    fn handle_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let step = 0.05_f32;
        let span = self.end - self.start;
        let shift = event.keystroke.modifiers.shift;
        let next = match event.keystroke.key.as_str() {
            "left" if shift => {
                let new_end = (self.end - step).max(self.start + self.min_span);
                Some((self.start, new_end))
            }
            "right" if shift => {
                let new_end = (self.end + step).min(1.0);
                Some((self.start, new_end))
            }
            "left" => {
                let s = (self.start - step).max(0.0);
                Some((s, s + span))
            }
            "right" => {
                let e = (self.end + step).min(1.0);
                Some((e - span, e))
            }
            "home" | "0" => Some((0.0, 1.0)),
            _ => None,
        };
        if let Some((s, e)) = next {
            cx.stop_propagation();
            let owner = cx.weak_entity();
            window.defer(cx, move |window, cx| {
                Self::commit_range(&owner, s, e, window, cx);
            });
        }
    }
}

impl Focusable for RangeNavigator {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

fn clamp_range(start: f32, end: f32, min_span: f32) -> (f32, f32) {
    let min_span = min_span.clamp(0.02, 1.0);
    let mut s = if start.is_finite() {
        start.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let mut e = if end.is_finite() {
        end.clamp(0.0, 1.0)
    } else {
        1.0
    };
    if s > e {
        std::mem::swap(&mut s, &mut e);
    }
    if e - s < min_span {
        if s + min_span <= 1.0 {
            e = s + min_span;
        } else {
            s = (1.0 - min_span).max(0.0);
            e = 1.0;
        }
    }
    (s, e)
}

fn step_points(points: &[Point<Pixels>]) -> Vec<Point<Pixels>> {
    if points.len() <= 1 {
        return points.to_vec();
    }
    let mut out = Vec::with_capacity(points.len() * 2 - 1);
    out.push(points[0]);
    for pair in points.windows(2) {
        out.push(point(pair[1].x, pair[0].y));
        out.push(pair[1]);
    }
    out
}

impl Render for RangeNavigator {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let accent = self.color.unwrap_or(theme.info.base);
        let focus_visible = crate::keyboard_focus_visible(&self.focus_handle, window);
        let samples = self.samples.clone();
        let stepped = self.stepped;
        let sel_start = self.start;
        let sel_end = self.end;
        let dim_mask = if theme.is_dark() {
            gpui::black().opacity(0.45)
        } else {
            gpui::black().opacity(0.10)
        };
        let handle_fill = accent;
        let grip_color = crate::filled_foreground_or(accent, theme.neutral.inverted);
        let owner = cx.weak_entity();

        let track = div()
            .relative()
            .flex_1()
            .h(self.height)
            .rounded(px(theme.radius.lg))
            .overflow_hidden()
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, cx.listener(Self::handle_mouse_down))
            .on_mouse_move(cx.listener(Self::handle_mouse_move))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _: &MouseUpEvent, _, _| {
                    this.drag = None;
                }),
            )
            .child(
                canvas(
                    move |bounds, _window, cx| {
                        if let Some(nav) = owner.upgrade() {
                            nav.update(cx, |this, _| {
                                this.last_track_bounds = Some(bounds);
                            });
                        }
                        bounds
                    },
                    move |bounds, _, window, _cx| {
                        if bounds.size.width <= px(4.0) || bounds.size.height <= px(4.0) {
                            return;
                        }
                        let left = bounds.left();
                        let top = bounds.top();
                        let width = bounds.size.width;
                        let height = bounds.size.height;

                        // Draw the full overview waveform across the track.
                        if samples.len() >= 2 {
                            let min_v = samples.iter().copied().fold(f64::INFINITY, f64::min);
                            let max_v = samples.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                            let (lo, hi) = expand_flat_domain(min_v.min(0.0), max_v);
                            let y_scale = ScaleLinear::new(
                                (lo, hi),
                                (f32::from(top + height - px(4.0)), f32::from(top + px(6.0))),
                            );
                            let denom = (samples.len() - 1) as f32;
                            let raw_pts: Vec<Point<Pixels>> = samples
                                .iter()
                                .enumerate()
                                .map(|(i, &v)| {
                                    let x = left + width * (i as f32 / denom);
                                    let y = px(y_scale.tick(v));
                                    point(x, y)
                                })
                                .collect();
                            let pts = if stepped {
                                step_points(&raw_pts)
                            } else {
                                raw_pts
                            };
                            if let Some(area) = area_path(&pts, top + height - px(2.0)) {
                                window.paint_path(area, Background::from(accent.opacity(0.18)));
                            }
                            if let Some(line) =
                                line_path_with_style(&pts, px(1.5), ChartLineStyle::Solid, None)
                            {
                                window.paint_path(line, Background::from(accent));
                            }
                        }

                        // Dim regions outside the active selection window.
                        let x0 = left + width * sel_start;
                        let x1 = left + width * sel_end;
                        if x0 > left {
                            window.paint_quad(fill(
                                Bounds::new(point(left, top), size(x0 - left, height)),
                                dim_mask,
                            ));
                        }
                        if x1 < left + width {
                            window.paint_quad(fill(
                                Bounds::new(point(x1, top), size(left + width - x1, height)),
                                dim_mask,
                            ));
                        }

                        // Active viewport frame with subtle translucent wash and crisp accent border.
                        let win_w = (x1 - x0).max(px(12.0));
                        let win_bounds = Bounds::new(point(x0, top), size(win_w, height));
                        window.paint_quad(
                            fill(win_bounds, accent.opacity(0.08)).corner_radii(px(8.0)),
                        );
                        window.paint_quad(gpui::outline(
                            win_bounds,
                            accent,
                            gpui::BorderStyle::Solid,
                        ));
                        // Reinforce top/bottom edge to 2px for crisp Liquid Glass contrast.
                        window.paint_quad(fill(
                            Bounds::new(point(x0, top), size(win_w, px(2.0))),
                            accent,
                        ));
                        window.paint_quad(fill(
                            Bounds::new(point(x0, top + height - px(2.0)), size(win_w, px(2.0))),
                            accent,
                        ));

                        // Tactile left and right resize handles.
                        let handle_w = px(6.0);
                        let handle_h = (height * 0.48).max(px(14.0));
                        let handle_y = top + (height - handle_h) / 2.0;
                        for hx in [x0, (x1 - handle_w).max(x0)] {
                            window.paint_quad(
                                fill(
                                    Bounds::new(point(hx, handle_y), size(handle_w, handle_h)),
                                    handle_fill,
                                )
                                .corner_radii(px(3.0)),
                            );
                            window.paint_quad(fill(
                                Bounds::new(
                                    point(hx + px(2.5), handle_y + px(4.0)),
                                    size(px(1.0), (handle_h - px(8.0)).max(px(4.0))),
                                ),
                                grip_color.opacity(0.85),
                            ));
                        }
                    },
                )
                .size_full(),
            );

        div()
            .id(self.id.clone())
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::handle_key_down))
            .flex()
            .flex_row()
            .items_center()
            .gap_3()
            .px_3()
            .py_1p5()
            .rounded(px(theme.radius.lg))
            .border_1()
            .border_color(if focus_visible {
                theme.primary.base
            } else {
                theme.neutral.border
            })
            .bg(theme.neutral.card)
            .when_some(self.start_label.clone(), |s, label| {
                s.child(
                    div()
                        .text_size(px(theme.font_size.xs))
                        .text_color(theme.neutral.text_3)
                        .whitespace_nowrap()
                        .child(label),
                )
            })
            .child(track)
            .when_some(self.end_label.clone(), |s, label| {
                s.child(
                    div()
                        .text_size(px(theme.font_size.xs))
                        .text_color(theme.neutral.text_3)
                        .whitespace_nowrap()
                        .child(label),
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{AppContext, VisualTestContext};

    #[test]
    fn range_navigator_clamps_range_and_slices_backing_data() {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let nav = app.new(|cx| {
            RangeNavigator::new([10.0, 20.0, 80.0, 40.0, 15.0, 30.0, 70.0, 25.0], cx)
                .min_span(0.1)
                .range(0.75, 0.25)
        });

        nav.read_with(&app, |n, _| {
            assert_eq!(n.selected_range(), (0.25, 0.75));
            let data = [0, 1, 2, 3, 4, 5, 6, 7];
            assert_eq!(n.visible_slice(&data), &[2, 3, 4, 5]);
        });

        nav.update(&mut app, |n, cx| n.set_range(0.95, 0.98, cx));
        nav.read_with(&app, |n, _| {
            let (s, e) = n.selected_range();
            assert!((e - s) >= 0.099);
            assert!((e - 1.0).abs() < 1e-5);
        });
    }

    #[test]
    fn range_navigator_renders_cleanly_in_light_and_dark_themes() {
        for theme in [liora_theme::Theme::light(), liora_theme::Theme::dark()] {
            let mut app = gpui::TestAppContext::single();
            app.update(|cx| {
                liora_core::init_liora(cx, theme.clone());
                crate::init_liora(cx);
            });
            let handle = app.add_window(|_, cx| {
                RangeNavigator::new([12.0, 18.0, 76.0, 24.0, 15.0, 62.0, 19.0, 14.0], cx)
                    .labels("Nov 9", "Nov 12")
                    .range(0.2, 0.8)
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
