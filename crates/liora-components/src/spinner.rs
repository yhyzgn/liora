//! Spinner module
//!
//! This public module implements the Liora inline loading spinner component. It keeps the reusable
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

use crate::motion::spin_icon;
use gpui::{
    App, Hsla, IntoElement, ParentElement, Pixels, RenderOnce, Styled, ViewElement as Component,
    Window, div, px,
};
use liora_core::{Config, stable_unique_id};
use liora_icons::Icon;
use liora_icons_lucide::IconName;

/// Fluent native GPUI component for rendering a compact inline loading spinner
pub struct Spinner {
    size: Pixels,
    color: Option<Hsla>,
    icon: IconName,
}

impl Spinner {
    /// Creates `Spinner` with theme-primary color and medium size
    pub fn new() -> Self {
        Self {
            size: px(16.0),
            color: None,
            icon: IconName::LoaderCircle,
        }
    }

    /// Sets the spinner icon size
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = size.into().max(px(8.0));
        self
    }

    /// Applies an explicit spinner color instead of the theme primary color
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    /// Uses a custom Lucide icon while preserving the spin motion
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = icon;
        self
    }

    /// Applies the small sizing preset
    pub fn small(self) -> Self {
        self.size(px(12.0))
    }

    /// Applies the large sizing preset
    pub fn large(self) -> Self {
        self.size(px(24.0))
    }
}

impl RenderOnce for Spinner {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self
            .color
            .unwrap_or(cx.global::<Config>().theme.primary.base);
        let motion_id = stable_unique_id(
            format!(
                "liora-spinner-motion:{:?}:{:?}:{:?}",
                self.icon, self.size, color
            ),
            "liora-spinner-motion",
            _window,
            cx,
        );

        // GPUI supersamples the SVG mask at the final layout bounds.
        // Keep the icon at its slot size so flex layout cannot shrink it before scaling.
        div()
            .flex_none()
            .w(self.size)
            .h(self.size)
            .flex()
            .items_center()
            .justify_center()
            .child(spin_icon(
                motion_id,
                Icon::new(self.icon).size(self.size).color(color),
            ))
    }
}

impl IntoElement for Spinner {
    type Element = Component<Self>;
    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

impl Default for Spinner {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spinner_builders_track_state() {
        let spinner = Spinner::new().large().icon(IconName::RefreshCw);

        assert_eq!(spinner.size, px(24.0));
        assert_eq!(spinner.icon, IconName::RefreshCw);
    }

    use gpui::{
        Context, InteractiveElement, ParentElement, Render, Styled, TestAppContext,
        VisualTestContext, Window, size,
    };
    use std::error::Error;

    struct SpinnerMotionConsumer;

    impl Render for SpinnerMotionConsumer {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().child(Spinner::new())
        }
    }

    fn draw(
        window: &gpui::WindowHandle<SpinnerMotionConsumer>,
        cx: &mut TestAppContext,
    ) -> Result<(), Box<dyn Error>> {
        let window: gpui::AnyWindowHandle = (*window).into();
        window.update(cx, |_, window, cx| {
            window.refresh();
            window.draw(cx);
        })?;
        Ok(())
    }

    fn next_animation_frame(
        window: &gpui::WindowHandle<SpinnerMotionConsumer>,
        cx: &mut TestAppContext,
    ) -> Result<usize, Box<dyn Error>> {
        let window: gpui::AnyWindowHandle = (*window).into();
        let callbacks = window.update(cx, |_, window, cx| window.run_next_frame_callbacks(cx))?;
        cx.run_until_parked();
        Ok(callbacks)
    }

    #[gpui::test]
    fn spinner_animation_stops_scheduling_frames_when_reduce_motion_is_enabled(
        cx: &mut TestAppContext,
    ) {
        let result = (|| -> Result<(), Box<dyn Error>> {
            cx.update(crate::init_liora);
            cx.update(|cx| cx.set_reduce_motion(false));
            let window = cx.open_window(size(px(100.0), px(100.0)), |_, _| SpinnerMotionConsumer);
            cx.run_until_parked();

            assert!(next_animation_frame(&window, cx)? > 0);
            draw(&window, cx)?;
            assert!(next_animation_frame(&window, cx)? > 0);

            cx.update(|cx| cx.set_reduce_motion(true));
            draw(&window, cx)?;
            let _pending_frames = next_animation_frame(&window, cx)?;
            draw(&window, cx)?;
            assert_eq!(next_animation_frame(&window, cx)?, 0);
            Ok(())
        })();
        assert!(result.is_ok(), "{result:?}");
    }

    #[test]
    fn spinner_paints_the_requested_size_without_a_second_scale() -> gpui::Result<()> {
        use gpui::{
            BgraImage, DevicePixels, HeadlessAtlas, PlatformAtlas, PlatformHeadlessRenderer, Scene,
            Size,
        };
        use std::{rc::Rc, sync::Arc};

        const SIZES: [f32; 6] = [8.0, 12.0, 14.0, 16.0, 24.0, 32.0];
        struct Surface;
        impl Render for Surface {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().flex().children(
                    SIZES.map(|value| Spinner::new().icon(IconName::RefreshCw).size(px(value))),
                )
            }
        }

        // Inspect the final SVG sprites, since a correctly sized wrapper can hide a paint transform.
        struct InspectSprites;
        impl PlatformHeadlessRenderer for InspectSprites {
            fn sprite_atlas(&self) -> Rc<dyn PlatformAtlas> {
                Rc::new(HeadlessAtlas::default())
            }

            fn render_scene(&mut self, _: &Scene, _: Size<DevicePixels>) -> gpui::Result<()> {
                Ok(())
            }

            fn render_scene_to_image(
                &mut self,
                scene: &Scene,
                _: Size<DevicePixels>,
            ) -> gpui::Result<BgraImage> {
                assert_eq!(scene.monochrome_sprites.len(), SIZES.len());
                for (sprite, expected) in scene.monochrome_sprites.iter().zip(SIZES) {
                    assert_eq!(sprite.bounds.size.width.0, expected);
                    assert_eq!(sprite.bounds.size.height.0, expected);
                    for [x, y] in sprite.transformation.rotation_scale {
                        assert!((x.hypot(y) - 1.0).abs() < 1e-5, "scaled {expected}px icon");
                    }
                }
                // No GPU is needed to check the drawing commands.
                BgraImage::from_bgra(1, 1, vec![0; 4])
            }
        }

        let mut app = TestAppContext::builder()
            .with_assets(Arc::new(liora_icons::IconAssetSource))
            .with_renderer_factory(|| Ok(Some(Box::new(InspectSprites))))
            .build();
        app.update(crate::init_liora);
        app.update(|cx| cx.set_reduce_motion(true));
        let handle = app.add_window(|_, _| Surface);
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        // Use a 1x display so the asserted sprite bounds match logical units.
        window.simulate_scale_factor_change(1.0);
        window.update(|window, cx| {
            window.draw(cx);
            window.render_to_image()
        })?;
        app.quit();
        Ok(())
    }

    #[test]
    fn spinner_clamps_public_size_in_a_real_window() -> Result<(), &'static str> {
        struct Surface;
        impl Render for Surface {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().size_full().flex().items_start().child(
                    div()
                        .flex_none()
                        .debug_selector(|| "spinner-clamped".to_string())
                        .child(Spinner::new().size(px(1.0))),
                )
            }
        }

        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let handle = app.add_window(|_, _| Surface);
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.draw(cx));
        let bounds = window
            .debug_bounds("spinner-clamped")
            .ok_or("Spinner wrapper bounds are missing after draw")?;
        assert_eq!(bounds.size.width, px(8.0));
        assert_eq!(bounds.size.height, px(8.0));
        app.quit();
        Ok(())
    }
}
