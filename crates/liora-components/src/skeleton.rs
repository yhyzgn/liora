//! Skeleton module
//!
//! This public module implements the Liora skeleton loading placeholder components. It keeps the reusable
//! component logic inside `liora-components` rather than host applications so
//! downstream GPUI applications can compose the same behavior with their own
//! app state, assets, and release policy
//!
//! ## Usage model
//!
//! Components in this module render native GPUI element trees. Stateless builder
//! values can be constructed inline, while controls with focus, selection,
//! popup, drag, or editing state should be stored as `gpui::Entity<T>` fields in
//! the parent view so state survives GPUI render passes
//!
//! ## Design contract
//!
//! The implementation should use Liora theme tokens from `liora-core` and
//! `liora-theme`, keep accessibility-oriented keyboard/pointer behavior close to
//! the component, and avoid app-specific host-application resources in this SDK
//! crate

use crate::motion::pulse;
use gpui::{
    Animation, AnimationExt, AnyElement, App, DefiniteLength, IntoElement, RenderOnce, Window, div,
    linear_color_stop, linear_gradient, prelude::*, px,
};
use liora_core::Config;
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
/// Options that control skeleton variant behavior
pub enum SkeletonVariant {
    #[default]
    /// Renders a paragraph-shaped skeleton placeholder
    Paragraph,
    /// Uses circular geometry
    Circle,
    /// Uses square geometry
    Square,
    /// Reports a image failure
    Image,
}

/// Data model used by skeleton item rendering
pub struct SkeletonItem {
    variant: SkeletonVariant,
    width: Option<DefiniteLength>,
}

/// Fluent native GPUI component for rendering Liora skeleton
pub struct Skeleton {
    loading: bool,
    rows: u32,
    animated: bool,
    shimmer: bool,
    template: Option<Box<dyn Fn(&mut Window, &mut App) -> AnyElement + 'static>>,
    child: Option<AnyElement>,
}

impl SkeletonItem {
    /// Creates `SkeletonItem` initialized from the supplied variant
    pub fn new(variant: SkeletonVariant) -> Self {
        Self {
            variant,
            width: None,
        }
    }

    /// Sets the component width token used during GPUI layout
    pub fn width(mut self, width: impl Into<DefiniteLength>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// Applies the predefined width 2 5 sizing preset
    pub fn width_2_5(self) -> Self {
        self.width(gpui::relative(0.4))
    }
}

impl Skeleton {
    /// Creates `Skeleton` with default theme-driven styling and no optional callbacks attached
    pub fn new() -> Self {
        Self {
            loading: true,
            rows: 3,
            animated: true,
            shimmer: false,
            template: None,
            child: None,
        }
    }

    /// Toggles the loading state and associated spinner treatment
    pub fn loading(mut self, l: bool) -> Self {
        self.loading = l;
        self
    }

    /// Sets the visible row count for editor-like controls
    pub fn rows(mut self, r: u32) -> Self {
        self.rows = r;
        self
    }

    /// Enables animation for progress or motion visuals
    pub fn animated(mut self, a: bool) -> Self {
        self.animated = a;
        self
    }

    /// Enables a sweeping translucent shimmer sheen across placeholder rows
    /// instead of a uniform opacity pulse (respects `reduce_motion`).
    pub fn shimmer(mut self, shimmer: bool) -> Self {
        self.shimmer = shimmer;
        self
    }

    /// Sets the template value used by the component
    pub fn template<F>(mut self, f: F) -> Self
    where
        F: Fn(&mut Window, &mut App) -> AnyElement + 'static,
    {
        self.template = Some(Box::new(f));
        self
    }

    /// Adds a child element to the component body
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.child = Some(child.into_any_element());
        self
    }
}

impl RenderOnce for SkeletonItem {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = &cx.global::<Config>().theme;
        let skeleton_bg = theme.neutral.hover;

        let item = match self.variant {
            SkeletonVariant::Circle => div().w(px(40.0)).h(px(40.0)).bg(skeleton_bg).rounded_full(),
            SkeletonVariant::Square => div()
                .w_full()
                .h(px(40.0))
                .bg(skeleton_bg)
                .rounded(px(theme.radius.sm)),
            SkeletonVariant::Paragraph => {
                div().w_full().h(px(16.0)).bg(skeleton_bg).rounded(px(4.0))
            }
            SkeletonVariant::Image => div()
                .w(px(200.0))
                .h(px(150.0))
                .bg(skeleton_bg)
                .rounded(px(theme.radius.sm)),
        };

        item.when_some(self.width, |s, width| s.w(width))
    }
}

impl IntoElement for SkeletonItem {
    type Element = gpui::ViewElement<Self>;
    fn into_element(self) -> Self::Element {
        gpui::ViewElement::new(self)
    }
}

impl RenderOnce for Skeleton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if !self.loading {
            return div()
                .child(self.child.unwrap_or_else(|| div().into_any_element()))
                .into_any_element();
        }

        if let Some(template) = self.template {
            return (template)(window, cx).into_any_element();
        }

        // All rows share one opacity change. Keep custom templates outside this
        // branch so nested placeholders never inherit a second pulse.
        let paragraph = div()
            .flex()
            .flex_col()
            .gap_3()
            .w_full()
            .children((0..self.rows).map(|i| {
                let width = if i == self.rows - 1 && self.rows > 1 {
                    gpui::relative(0.6)
                } else {
                    gpui::relative(1.0)
                };
                let row = div()
                    .w(width)
                    .child(SkeletonItem::new(SkeletonVariant::Paragraph));
                #[cfg(test)]
                let row = row.debug_selector(move || format!("skeleton-row-{i}"));

                row
            }));

        if self.animated && self.rows != 0 {
            if self.shimmer && !cx.reduce_motion() {
                let theme = &cx.global::<Config>().theme;
                let sheen = if theme.is_dark() {
                    gpui::white().opacity(0.10)
                } else {
                    gpui::white().opacity(0.55)
                };
                let clear = sheen.opacity(0.0);
                div()
                    .relative()
                    .w_full()
                    .overflow_hidden()
                    .child(paragraph)
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .w(gpui::relative(0.45))
                            .bg(linear_gradient(
                                90.0,
                                linear_color_stop(clear, 0.0),
                                linear_color_stop(sheen, 0.5),
                            ))
                            .with_animation(
                                "liora-skeleton-shimmer",
                                Animation::new(Duration::from_millis(1400))
                                    .repeat()
                                    .with_easing(gpui::ease_in_out),
                                |band, delta| band.left(gpui::relative(-0.45 + delta * 1.45)),
                            ),
                    )
                    .into_any_element()
            } else {
                pulse("liora-skeleton-paragraph", paragraph).into_any_element()
            }
        } else {
            paragraph.into_any_element()
        }
    }
}

impl IntoElement for Skeleton {
    type Element = gpui::ViewElement<Self>;
    fn into_element(self) -> Self::Element {
        gpui::ViewElement::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skeleton_item_width_2_5_sets_fraction_width() {
        assert_eq!(
            SkeletonItem::new(SkeletonVariant::Paragraph)
                .width_2_5()
                .width,
            Some(gpui::relative(0.4))
        );
    }

    #[test]
    fn skeleton_template_renders_custom_content_in_a_real_window() {
        struct Surface;
        impl Render for Surface {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                Skeleton::new().rows(4).template(|_, _| {
                    div()
                        .debug_selector(|| "skeleton-template".to_string())
                        .w(px(64.0))
                        .h(px(18.0))
                        .into_any_element()
                })
            }
        }

        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let handle = app.add_window(|_, _| Surface);
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.draw(cx));
        let bounds = window
            .debug_bounds("skeleton-template")
            .expect("Skeleton template should render its custom element");
        assert_eq!(bounds.size, size(px(64.0), px(18.0)));
        assert!(window.debug_bounds("skeleton-row-0").is_none());
        app.quit();
    }

    use gpui::{Context, Render, TestAppContext, VisualTestContext, size};
    use std::{error::Error, time::Duration};

    struct SkeletonSurface {
        animated: bool,
        loading: bool,
    }

    impl Render for SkeletonSurface {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            if self.loading {
                Skeleton::new().rows(3).animated(self.animated)
            } else {
                Skeleton::new().loading(false).child(
                    div()
                        .debug_selector(|| "skeleton-loaded-child".into())
                        .w(px(48.0))
                        .h(px(24.0)),
                )
            }
        }
    }

    fn assert_painted_opacity(actual: [f32; 3], expected: f32, phase: &str) {
        for (index, opacity) in actual.iter().enumerate() {
            assert!(
                (*opacity - expected).abs() < 0.000_01,
                "{phase}: row {index} expected opacity {expected:.6}, got {opacity:.6}"
            );
        }
    }

    fn painted_rows(
        window: &mut VisualTestContext,
    ) -> Result<([gpui::Bounds<gpui::Pixels>; 3], [f32; 3]), Box<dyn Error>> {
        window.update(|window, cx| {
            window.refresh();
            window.draw(cx);
        });
        let rows = [
            window.debug_bounds("skeleton-row-0"),
            window.debug_bounds("skeleton-row-1"),
            window.debug_bounds("skeleton-row-2"),
        ];
        let [Some(first), Some(second), Some(last)] = rows else {
            return Err("expected all three Skeleton row bounds".into());
        };
        let bounds = [first, second, last];
        let opacity = window.update(|window, _| {
            let quads = window.painted_quads();
            let opacity_for = |bounds: gpui::Bounds<gpui::Pixels>| {
                let painted_bounds = bounds.scale(window.scale_factor());
                quads
                    .iter()
                    .find(|quad| quad.bounds == painted_bounds)
                    .and_then(|quad| quad.background.as_solid())
                    .map(|color| color.a)
            };
            [
                opacity_for(bounds[0]),
                opacity_for(bounds[1]),
                opacity_for(bounds[2]),
            ]
        });
        let [Some(first), Some(second), Some(last)] = opacity else {
            return Err("expected each Skeleton row to paint a solid quad".into());
        };
        Ok((bounds, [first, second, last]))
    }

    #[gpui::test]
    fn one_pulse_per_nonempty_paragraph(cx: &mut TestAppContext) {
        struct Paragraph(u32);
        impl Render for Paragraph {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                Skeleton::new().rows(self.0)
            }
        }

        cx.update(crate::init_liora);
        cx.update(|cx| cx.set_reduce_motion(false));
        let handle = cx.open_window(size(px(360.), px(400.)), |_, _| Paragraph(0));
        let mut visual = VisualTestContext::from_window(handle.into(), cx);
        for (rows, expected) in [(1, 1), (100, 1), (1000, 1), (0, 0)] {
            handle
                .update(cx, |paragraph, _, cx| {
                    paragraph.0 = rows;
                    cx.notify();
                })
                .unwrap();
            visual.update(|window, cx| {
                // Drain a queued frame from the old row count before measuring a single draw.
                window.run_next_frame_callbacks(cx);
                window.refresh();
                window.draw(cx);
                assert_eq!(window.run_next_frame_callbacks(cx), expected, "{rows} rows");
            });
        }
    }

    #[gpui::test]
    fn skeleton_stops_requesting_frames_when_animation_or_loading_is_disabled(
        cx: &mut TestAppContext,
    ) {
        let result = (|| -> Result<(), Box<dyn Error>> {
            cx.update(crate::init_liora);
            cx.update(|cx| cx.set_reduce_motion(false));
            let handle = cx.open_window(size(px(400.0), px(200.0)), |_, _| SkeletonSurface {
                animated: true,
                loading: true,
            });
            let mut window = VisualTestContext::from_window(handle.into(), &cx);
            // Observe queued callbacks, not draw counts or a native platform frame loop.
            let next_frame = |window: &mut VisualTestContext, cx: &mut TestAppContext| {
                let callbacks = window.update(|window, cx| window.run_next_frame_callbacks(cx));
                cx.run_until_parked();
                callbacks
            };
            painted_rows(&mut window)?;
            assert!(next_frame(&mut window, cx) > 0);

            handle.update(cx, |surface, _, cx| {
                surface.animated = false;
                cx.notify();
            })?;
            let (_, static_opacity) = painted_rows(&mut window)?;
            let fill_alpha = cx.update(|cx| cx.global::<Config>().theme.neutral.hover.a);
            assert_eq!(static_opacity, [fill_alpha; 3]);
            // A frame queued before the prop change may drain once, but cannot re-arm.
            let _ = next_frame(&mut window, cx);
            painted_rows(&mut window)?;
            assert_eq!(next_frame(&mut window, cx), 0);
            cx.advance_clock(Duration::from_secs(2));
            let (_, still_static) = painted_rows(&mut window)?;
            assert_eq!(still_static, static_opacity);
            assert_eq!(next_frame(&mut window, cx), 0);

            handle.update(cx, |surface, _, cx| {
                surface.animated = true;
                cx.notify();
            })?;
            painted_rows(&mut window)?;
            assert!(next_frame(&mut window, cx) > 0);
            handle.update(cx, |surface, _, cx| {
                surface.loading = false;
                cx.notify();
            })?;
            window.update(|window, cx| window.draw(cx));
            assert!(window.debug_bounds("skeleton-row-0").is_none());
            let child = window
                .debug_bounds("skeleton-loaded-child")
                .ok_or("loaded content must replace the active animated rows")?;
            assert_eq!(child.size, size(px(48.0), px(24.0)));
            let _ = next_frame(&mut window, cx);
            window.update(|window, cx| window.draw(cx));
            assert_eq!(next_frame(&mut window, cx), 0);
            cx.advance_clock(Duration::from_secs(2));
            window.update(|window, cx| window.draw(cx));
            assert_eq!(window.debug_bounds("skeleton-loaded-child"), Some(child));
            assert!(window.debug_bounds("skeleton-row-0").is_none());
            assert_eq!(next_frame(&mut window, cx), 0);
            cx.quit();
            Ok(())
        })();
        assert!(result.is_ok(), "{result:?}");
    }

    #[gpui::test]
    fn skeleton_rows_paint_layout_and_motion_policy(cx: &mut TestAppContext) {
        let result = (|| -> Result<(), Box<dyn Error>> {
            cx.update(crate::init_liora);
            cx.update(|cx| cx.set_reduce_motion(false));
            let animated = cx.open_window(size(px(400.0), px(200.0)), |_, _| SkeletonSurface {
                animated: true,
                loading: true,
            });
            let mut animated_window = VisualTestContext::from_window(animated.into(), &cx);
            let (initial_bounds, initial) = painted_rows(&mut animated_window)?;
            for (index, bounds) in initial_bounds.iter().enumerate() {
                assert_eq!(bounds.size.height, px(16.0));
                assert_eq!(bounds.size.width, [px(400.0), px(400.0), px(240.0)][index]);
            }
            assert!(initial_bounds[1].origin.y > initial_bounds[0].origin.y);
            assert!(initial_bounds[2].origin.y > initial_bounds[1].origin.y);
            let skeleton_alpha = cx.update(|cx| cx.global::<Config>().theme.neutral.hover.a);
            assert!(skeleton_alpha > 0.0, "Skeleton fill must be visible");
            // Painted alpha includes theme fill alpha; the sine pulse starts halfway up
            let initial_expected = skeleton_alpha * 0.81;
            assert_painted_opacity(initial, initial_expected, "initial pulse frame");

            // The 0/450/900 ms frames coincide, so quarter frames must prove motion
            let pulse = gpui::pulsating_between(0.0, 1.0);
            for (elapsed_ms, progress) in [(225, 0.25), (450, 0.5), (675, 0.75), (900, 1.0)] {
                cx.advance_clock(Duration::from_millis(225));
                let (_, opacity) = painted_rows(&mut animated_window)?;
                let expected = skeleton_alpha * (0.62 + pulse(gpui::ease_in_out(progress)) * 0.38);
                assert_painted_opacity(opacity, expected, &format!("{elapsed_ms} ms pulse frame"));
                if elapsed_ms == 225 {
                    assert!(opacity.iter().all(|opacity| *opacity > initial[0]));
                } else if elapsed_ms == 675 {
                    assert!(opacity.iter().all(|opacity| *opacity < initial[0]));
                }
            }

            cx.update(|cx| cx.set_reduce_motion(true));
            let (_, reduced_motion) = painted_rows(&mut animated_window)?;
            assert_painted_opacity(reduced_motion, initial_expected, "reduced-motion frame");
            cx.advance_clock(Duration::from_secs(2));
            let (_, still_reduced) = painted_rows(&mut animated_window)?;
            assert_eq!(still_reduced, reduced_motion);

            let static_rows = cx.open_window(size(px(400.0), px(200.0)), |_, _| SkeletonSurface {
                animated: false,
                loading: true,
            });
            let mut static_window = VisualTestContext::from_window(static_rows.into(), &cx);
            let (_, static_opacity) = painted_rows(&mut static_window)?;
            assert_eq!(static_opacity, [skeleton_alpha; 3]);

            animated.update(cx, |surface, _, cx| {
                surface.loading = false;
                cx.notify();
            })?;
            animated_window.update(|window, cx| window.draw(cx));
            assert!(animated_window.debug_bounds("skeleton-row-0").is_none());
            let child = animated_window
                .debug_bounds("skeleton-loaded-child")
                .ok_or("Skeleton should render its child when loading is false")?;
            assert_eq!(child.size, size(px(48.0), px(24.0)));
            cx.quit();
            Ok(())
        })();
        assert!(result.is_ok(), "{result:?}");
    }

    #[test]
    fn skeleton_shimmer_renders_cleanly_in_light_and_dark_themes() {
        struct ShimmerSurface;
        impl Render for ShimmerSurface {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                Skeleton::new().rows(3).shimmer(true)
            }
        }

        for theme in [liora_theme::Theme::light(), liora_theme::Theme::dark()] {
            let mut app = TestAppContext::single();
            app.update(|cx| liora_core::init_liora(cx, theme.clone()));
            let handle = app.add_window(|_, _| ShimmerSurface);
            let mut window = VisualTestContext::from_window(handle.into(), &app);
            window.update(|window, cx| {
                window.draw(cx);
                assert!(!window.painted_quads().is_empty());
            });
            app.quit();
        }
    }
}
