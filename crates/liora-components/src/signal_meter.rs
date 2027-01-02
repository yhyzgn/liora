//! Signal Meter module.
//!
//! This public module implements the Liora signal strength meter component with threshold coloring. It keeps the reusable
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

use gpui::{
    App, Background, BorderStyle, Bounds, Corners, Edges, Hsla, IntoElement, PathBuilder, Pixels,
    RenderOnce, ViewElement as Component, Window, point, prelude::*, px, quad, size,
};
use liora_core::Config;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
/// Options that control signal meter kind behavior.
pub enum SignalMeterKind {
    #[default]
    /// Renders cellular signal-style bars.
    Mobile,
    /// Renders Wi-Fi signal-style arcs.
    Wifi,
}

#[derive(Clone, Copy, Debug, PartialEq)]
/// Fluent native GPUI component for rendering Liora signal level color.
pub struct SignalLevelColor {
    /// Signal or progress level represented by this item.
    pub level: usize,
    /// Color token or explicit color applied to the visual element.
    pub color: Hsla,
}

impl SignalLevelColor {
    /// Creates `SignalLevelColor` initialized from the supplied level, and color.
    pub fn new(level: usize, color: Hsla) -> Self {
        Self { level, color }
    }
}

#[derive(Clone)]
/// Fluent native GPUI component for rendering Liora signal meter.
pub struct SignalMeter {
    level: usize,
    max_level: usize,
    kind: SignalMeterKind,
    active_color: Option<Hsla>,
    inactive_color: Option<Hsla>,
    level_colors: Vec<Hsla>,
    threshold_colors: Vec<SignalLevelColor>,
    bar_width: Pixels,
    gap: Pixels,
    height: Pixels,
}

impl SignalMeter {
    /// Creates `SignalMeter` initialized from the supplied level.
    pub fn new(level: usize) -> Self {
        Self {
            level,
            max_level: 4,
            kind: SignalMeterKind::Mobile,
            active_color: None,
            inactive_color: None,
            level_colors: Vec::new(),
            threshold_colors: Vec::new(),
            bar_width: px(6.0),
            gap: px(4.0),
            height: px(32.0),
        }
    }
    /// Sets the maximum level limit.
    pub fn max_level(mut self, max_level: usize) -> Self {
        self.max_level = max_level.max(1);
        self.level = self.level.min(self.max_level);
        self
    }

    /// Sets the total signals value used by the component.
    pub fn total_signals(self, total: usize) -> Self {
        self.max_level(total)
    }

    /// Sets the signal count value used by the component.
    pub fn signal_count(self, count: usize) -> Self {
        self.max_level(count)
    }
    /// Sets the wifi value used by the component.
    pub fn wifi(mut self) -> Self {
        self.kind = SignalMeterKind::Wifi;
        self
    }
    /// Sets the mobile value used by the component.
    pub fn mobile(mut self) -> Self {
        self.kind = SignalMeterKind::Mobile;
        self
    }
    /// Sets the active color used by the rendered component.
    pub fn active_color(mut self, color: Hsla) -> Self {
        self.active_color = Some(color);
        self
    }
    /// Sets the inactive color used by the rendered component.
    pub fn inactive_color(mut self, color: Hsla) -> Self {
        self.inactive_color = Some(color);
        self
    }

    /// Sets the level colors value used by the component.
    pub fn level_colors(mut self, colors: impl IntoIterator<Item = Hsla>) -> Self {
        self.level_colors = colors.into_iter().collect();
        self
    }

    /// Sets the signal colors value used by the component.
    pub fn signal_colors(self, colors: impl IntoIterator<Item = Hsla>) -> Self {
        self.level_colors(colors)
    }

    /// Sets the threshold colors value used by the component.
    pub fn threshold_colors(mut self, colors: impl IntoIterator<Item = SignalLevelColor>) -> Self {
        self.threshold_colors = colors.into_iter().collect();
        self.threshold_colors
            .sort_by_key(|threshold| threshold.level);
        self
    }

    /// Performs the level threshold colors operation used by this component.
    pub fn level_threshold_colors(
        self,
        colors: impl IntoIterator<Item = SignalLevelColor>,
    ) -> Self {
        self.threshold_colors(colors)
    }

    /// Sets the level color used by the rendered component.
    pub fn level_color(mut self, level: usize, color: Hsla) -> Self {
        self.threshold_colors
            .push(SignalLevelColor::new(level, color));
        self.threshold_colors
            .sort_by_key(|threshold| threshold.level);
        self
    }
    /// Sets a fixed bar width instead of automatic band sizing.
    pub fn bar_width(mut self, width: impl Into<Pixels>) -> Self {
        self.bar_width = width.into().max(px(2.0));
        self
    }
    /// Sets the spacing between child elements.
    pub fn gap(mut self, gap: impl Into<Pixels>) -> Self {
        self.gap = gap.into().max(px(0.0));
        self
    }
    /// Sets the component height token used during GPUI layout.
    pub fn height(mut self, height: impl Into<Pixels>) -> Self {
        self.height = height.into().max(px(12.0));
        self
    }
}

impl RenderOnce for SignalMeter {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let disconnected = theme.neutral.text_2;
        let active = self.active_color.unwrap_or(theme.success.base);
        let inactive = self
            .inactive_color
            .unwrap_or(theme.neutral.border.opacity(0.55));
        let total_width = self.bar_width * self.max_level as f32
            + self.gap * self.max_level.saturating_sub(1) as f32;
        let max_level = self.max_level;
        let level = self.level.min(max_level);
        let kind = self.kind;
        let bar_width = self.bar_width;
        let gap = self.gap;
        let height = self.height;
        let level_colors = self.level_colors;
        let threshold_color = self
            .threshold_colors
            .iter()
            .rfind(|threshold| level >= threshold.level)
            .map(|threshold| threshold.color);
        gpui::canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                for index in 0..max_level {
                    let color = if index < level {
                        threshold_color
                            .or_else(|| level_colors.get(index).copied())
                            .unwrap_or(active)
                    } else {
                        inactive
                    };
                    match kind {
                        SignalMeterKind::Mobile => {
                            let ratio = (index + 1) as f32 / max_level as f32;
                            let bar_h = height.as_f32() * (0.28 + ratio * 0.72);
                            let x = bounds.left() + (bar_width + gap) * index as f32;
                            let y = bounds.bottom() - px(bar_h);
                            let rect = Bounds::new(point(x, y), size(bar_width, px(bar_h)));
                            window.paint_quad(quad(
                                rect,
                                Corners::all(bar_width / 2.0).clamp_radii_for_quad_size(rect.size),
                                Background::from(color),
                                Edges::all(px(0.0)),
                                gpui::transparent_black(),
                                BorderStyle::Solid,
                            ));
                        }
                        SignalMeterKind::Wifi => {
                            // Fit the configured band widths and gaps into concentric quarter-ellipses.
                            let inner = (bar_width + gap) * index as f32 / total_width;
                            let outer =
                                ((bar_width + gap) * index as f32 + bar_width) / total_width;
                            let center = point(px(0.0), px(0.0));
                            let radii = point(px(1.0), px(1.0));
                            let edge = std::f32::consts::FRAC_1_SQRT_2;
                            let mut builder = PathBuilder::fill();
                            builder.move_to(
                                center + point(-radii.x * outer * edge, -radii.y * outer * edge),
                            );
                            // An explicit apex keeps curve approximation inside the layout's top edge.
                            builder.arc_to(
                                radii * outer,
                                px(0.0),
                                false,
                                true,
                                center + point(px(0.0), -radii.y * outer),
                            );
                            builder.arc_to(
                                radii * outer,
                                px(0.0),
                                false,
                                true,
                                center + point(radii.x * outer * edge, -radii.y * outer * edge),
                            );
                            if index == 0 {
                                builder.line_to(center);
                            } else {
                                builder.line_to(
                                    center + point(radii.x * inner * edge, -radii.y * inner * edge),
                                );
                                builder.arc_to(
                                    radii * inner,
                                    px(0.0),
                                    false,
                                    false,
                                    center + point(px(0.0), -radii.y * inner),
                                );
                                builder.arc_to(
                                    radii * inner,
                                    px(0.0),
                                    false,
                                    false,
                                    center
                                        + point(-radii.x * inner * edge, -radii.y * inner * edge),
                                );
                            }
                            builder.close();
                            // Lyon's SVG adapter recomputes a polar start angle; build circles before scaling.
                            builder.transform(gpui::Transform::scale(
                                bounds.size.width.as_f32() / 2.0,
                                bounds.size.height.as_f32(),
                            ));
                            builder.translate(point(bounds.center().x, bounds.bottom()));
                            if let Ok(path) = builder.build() {
                                paint_meter_path(window, bounds, path, color);
                            }
                        }
                    }
                }
                // A slash distinguishes disconnection even if both level colors coincide.
                // Keep the line inside the existing bounds without adding a layout element.
                if level == 0 {
                    let inset = (bounds.size.width.min(bounds.size.height) * 0.1).min(px(2.));
                    let mut slash = PathBuilder::stroke(inset * 1.25);
                    slash.move_to(bounds.origin + point(inset, inset));
                    slash.line_to(bounds.bottom_right() - point(inset, inset));
                    if let Ok(path) = slash.build() {
                        paint_meter_path(window, bounds, path, disconnected);
                    }
                }
            },
        )
        .w(total_width)
        .h(self.height)
    }
}

fn paint_meter_path(window: &mut Window, _bounds: Bounds<Pixels>, path: gpui::Path, color: Hsla) {
    #[cfg(test)]
    tests::EMITTED_PATHS.with_borrow_mut(|paths| {
        paths.push((_bounds, path.clone(), color));
    });
    window.paint_path(path, color);
}

impl IntoElement for SignalMeter {
    type Element = Component<Self>;
    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{
        InteractiveElement, ParentElement, Point, Render, Styled, TestAppContext,
        VisualTestContext, div,
    };
    use std::cell::RefCell;

    thread_local! {
        // Actual Canvas output before paint_path; not a final Scene or raster observation.
        pub(super) static EMITTED_PATHS: RefCell<Vec<(Bounds<Pixels>, gpui::Path, Hsla)>> = const { RefCell::new(Vec::new()) };
    }

    struct MeterSurface(SignalMeter);

    impl Render for MeterSurface {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            div().size_full().child(self.0.clone())
        }
    }

    fn covers(curves: &[gpui::PathCurve], sample: Point<Pixels>) -> bool {
        // Each GPUI quadratic runs downward. Bisect its y coordinate to count
        // ray crossings, including only one endpoint where two curves meet.
        let y = sample.y.as_f32();
        curves
            .iter()
            .filter(|curve| {
                if y < curve.p0.y || y >= curve.p1.y {
                    return false;
                }
                let (mut low, mut high) = (0.0, 1.0);
                for _ in 0..24 {
                    let t = (low + high) / 2.0;
                    if curve.p0.y + t * (curve.b.y + t * curve.a.y) < y {
                        low = t;
                    } else {
                        high = t;
                    }
                }
                curve.p0.x + high * (curve.b.x + high * curve.a.x) < sample.x.as_f32()
            })
            .count()
            % 2
            == 1
    }

    #[test]
    fn wifi_emits_curved_bands_with_configured_levels_colors_and_bounds() {
        for (total, level, width, gap, height, thresholds) in [
            (4, 0, 6.0, 4.0, 32.0, true),
            (4, 2, 6.0, 4.0, 32.0, true),
            (4, 4, 6.0, 4.0, 32.0, true),
            (4, 9, 6.0, 4.0, 32.0, true),
            (6, 5, 7.0, 5.0, 44.0, false),
            (3, 1, 2.0, 1.0, 12.0, true),
            (1, 9, 30.0, 0.0, 12.0, false),
            (5, 3, 8.0, 0.0, 24.0, false),
        ] {
            let mut app = TestAppContext::single();
            app.update(crate::init_liora);
            let mut meter = SignalMeter::new(level)
                .signal_count(total)
                .wifi()
                .bar_width(px(width))
                .gap(px(gap))
                .height(px(height))
                .active_color(gpui::green())
                .inactive_color(gpui::black())
                .level_colors([gpui::blue(), gpui::red()]);
            if thresholds {
                meter = meter
                    .level_color(4, gpui::red())
                    .level_color(2, gpui::yellow());
            }
            let handle = app.add_window(|_, _| MeterSurface(meter));
            let mut window = VisualTestContext::from_window(handle.into(), &app);
            EMITTED_PATHS.with_borrow_mut(Vec::clear);
            window.update(|window, cx| window.draw(cx));
            window.update(|window, _| assert!(window.painted_quads().is_empty()));
            EMITTED_PATHS.with_borrow(|paths| {
                assert_eq!(
                    paths.len(),
                    total + usize::from(level == 0),
                    "Wi-Fi emits one band per signal and a slash only when disconnected"
                );
                let span = width * total as f32 + gap * (total - 1) as f32;
                for (index, (bounds, path, color)) in paths.iter().take(total).enumerate() {
                    assert!((bounds.size.width.as_f32() - span).abs() < 0.001);
                    assert!((bounds.size.height.as_f32() - height).abs() < 0.001);
                    let expected = if index >= level.min(total) {
                        gpui::black()
                    } else if thresholds && level.min(total) >= 4 {
                        gpui::red()
                    } else if thresholds && level.min(total) >= 2 {
                        gpui::yellow()
                    } else {
                        [gpui::blue(), gpui::red()]
                            .get(index)
                            .copied()
                            .unwrap_or(gpui::green())
                    };
                    assert_eq!(*color, expected);
                    let (painted, curves) = crate::path_test_support::geometry(path);
                    assert!(painted.left() >= bounds.left() - px(0.01));
                    assert!(painted.right() <= bounds.right() + px(0.01));
                    assert!(painted.top() >= bounds.top() - px(0.01));
                    assert!(painted.bottom() <= bounds.bottom() + px(0.01));
                    let mid = (index as f32 * (width + gap) + width / 2.0) / span;
                    let center = point(bounds.center().x, bounds.bottom());
                    assert!(covers(
                        &curves,
                        center + point(px(0.0), -bounds.size.height * mid)
                    ));
                    assert!(covers(
                        &curves,
                        center
                            + point(
                                bounds.size.width * mid * 0.25,
                                -bounds.size.height * mid * 0.8660254
                            )
                    ));
                    let outer = (index as f32 * (width + gap) + width) / span;
                    assert!(
                        !covers(
                            &curves,
                            center
                                + point(
                                    bounds.size.width * outer * 0.3,
                                    -bounds.size.height * outer * 0.98
                                )
                        ),
                        "curved outer edge must not fill its bounding rectangle"
                    );
                    if index > 0 && gap > 0.0 {
                        let between = (index as f32 * (width + gap) - gap / 2.0) / span;
                        assert!(
                            !covers(
                                &curves,
                                center + point(px(0.0), -bounds.size.height * between)
                            ),
                            "configured gap must remain empty"
                        );
                    }
                }
            });
            app.quit();
        }

        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let handle = app.add_window(|_, _| {
            MeterSurface(
                SignalMeter::new(2)
                    .mobile()
                    .max_level(4)
                    .bar_width(px(6.0))
                    .gap(px(4.0))
                    .height(px(100.0))
                    .active_color(gpui::green())
                    .inactive_color(gpui::black())
                    .level_colors([gpui::blue()])
                    .level_color(2, gpui::yellow()),
            )
        });
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        EMITTED_PATHS.with_borrow_mut(Vec::clear);
        window.update(|window, cx| window.draw(cx));
        EMITTED_PATHS.with_borrow(|paths| assert!(paths.is_empty()));
        window.update(|window, _| {
            let scale = window.scale_factor();
            let quads = window.painted_quads();
            // GPUI may split a rounded bar into masked strips and an interior.
            // Each piece retains the original bounds, but only strips have radii.
            let mut rounded = [false; 4];
            for quad in quads {
                let index = (quad.bounds.left().0 / (10.0 * scale)).round() as usize;
                let height = [46.0, 64.0, 82.0, 100.0][index];
                assert!((quad.bounds.left().0 - index as f32 * 10.0 * scale).abs() < 0.001);
                assert!((quad.bounds.size.width.0 - 6.0 * scale).abs() < 0.001);
                assert!((quad.bounds.size.height.0 - height * scale).abs() < 0.001);
                assert!((quad.bounds.bottom().0 - 100.0 * scale).abs() < 0.001);
                if quad.corner_radii.top_left.0 != 0.0 {
                    assert_eq!(quad.corner_radii.top_left.0, 3.0 * scale);
                    rounded[index] = true;
                }
                assert_eq!(
                    quad.background,
                    Background::from(if index < 2 {
                        gpui::yellow()
                    } else {
                        gpui::black()
                    })
                );
            }
            assert_eq!(rounded, [true; 4]);
        });
        app.quit();
    }

    #[test]
    fn signal_meter_clamps_levels() {
        let meter = SignalMeter::new(9)
            .max_level(5)
            .total_signals(6)
            .wifi()
            .bar_width(px(8.0))
            .gap(px(3.0))
            .height(px(24.0))
            .level_colors([gpui::red(), gpui::yellow(), gpui::green()])
            .threshold_colors([
                SignalLevelColor::new(2, gpui::red()),
                SignalLevelColor::new(3, gpui::yellow()),
                SignalLevelColor::new(5, gpui::green()),
            ]);
        assert_eq!(meter.level, 5);
        assert_eq!(meter.max_level, 6);
        assert_eq!(meter.kind, SignalMeterKind::Wifi);
        assert_eq!(meter.bar_width, px(8.0));
        assert_eq!(meter.level_colors.len(), 3);
        assert_eq!(meter.threshold_colors.len(), 3);
    }

    #[test]
    fn signal_meter_threshold_colors_sort_by_level() {
        let meter = SignalMeter::new(4)
            .total_signals(5)
            .level_color(5, gpui::green())
            .level_color(2, gpui::red())
            .level_color(3, gpui::yellow());
        let levels = meter
            .threshold_colors
            .iter()
            .map(|threshold| threshold.level)
            .collect::<Vec<_>>();
        assert_eq!(levels, vec![2, 3, 5]);
    }

    #[test]
    fn signal_meter_clamps_public_dimensions_in_a_real_window() -> Result<(), &'static str> {
        struct Surface;
        impl Render for Surface {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().flex().items_start().child(
                    div()
                        .flex_none()
                        .debug_selector(|| "signal-meter-clamped".to_string())
                        .child(
                            SignalMeter::new(1)
                                .max_level(1)
                                .bar_width(px(0.0))
                                .gap(px(-5.0))
                                .height(px(1.0)),
                        ),
                )
            }
        }

        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let handle = app.add_window(|_, _| Surface);
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.draw(cx));
        let bounds = window
            .debug_bounds("signal-meter-clamped")
            .ok_or("SignalMeter wrapper bounds are missing after draw")?;
        assert_eq!(bounds.size.width, px(2.0));
        assert_eq!(bounds.size.height, px(12.0));
        app.quit();
        Ok(())
    }

    #[gpui::test]
    fn mounted_meter_updates_at_both_threshold_edges_and_only_slashes_zero(
        cx: &mut TestAppContext,
    ) {
        use std::{cell::Cell, rc::Rc};
        struct Page(Rc<Cell<usize>>, bool);
        impl Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let meter = SignalMeter::new(self.0.get())
                    .active_color(gpui::blue())
                    .inactive_color(gpui::black())
                    .level_color(2, gpui::red());
                div()
                    .size_full()
                    .child(if self.1 { meter.wifi() } else { meter.mobile() })
            }
        }
        cx.update(crate::init_liora);
        for wifi in [false, true] {
            let level = Rc::new(Cell::new(0));
            let handle = cx.add_window(|_, _| Page(level.clone(), wifi));
            let mut window = VisualTestContext::from_window(handle.into(), cx);
            for current in [0, 1, 2, 3, 2, 1, 0] {
                level.set(current);
                EMITTED_PATHS.with_borrow_mut(Vec::clear);
                window.update(|window, cx| {
                    window.refresh();
                    window.draw(cx);
                });
                EMITTED_PATHS.with_borrow(|paths| {
                    let bands = if wifi { 4 } else { 0 };
                    assert_eq!(paths.len(), bands + usize::from(current == 0));
                    for (index, (_, _, color)) in paths.iter().take(bands).enumerate() {
                        assert_eq!(
                            *color,
                            if index >= current {
                                gpui::black()
                            } else if current >= 2 {
                                gpui::red()
                            } else {
                                gpui::blue()
                            }
                        );
                    }
                    if current == 0 {
                        let (bounds, slash, _) = &paths[bands];
                        let (painted, curves) = crate::path_test_support::geometry(slash);
                        assert!(painted.size.width > bounds.size.width * 0.75);
                        assert!(painted.size.height > bounds.size.height * 0.75);
                        assert!(!curves.is_empty() && curves.len() <= 8);
                    }
                });
            }
        }
    }
}
