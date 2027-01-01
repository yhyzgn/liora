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

use crate::motion::MotionDuration;
use gpui::{
    App, Hsla, IntoElement, ParentElement, Pixels, RenderOnce, Styled, ViewElement as Component,
    Window, div, px,
};
use liora_core::Config;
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
        // Let GPUI rotate the final SVG sprite on its shared presentation clock.
        // A fully clipped sprite never enters the scene's animation list, and a
        // visible one needs no per-view redraws or retained element IDs.
        let rotation = gpui::TimedTransformation::rotation(
            MotionDuration::Slow.as_duration(),
            gpui::Transformation::default(),
        );
        div()
            .flex_none()
            .w(self.size)
            .h(self.size)
            .flex()
            .items_center()
            .justify_center()
            .child(
                gpui::svg()
                    .path(self.icon.svg_path())
                    .size(self.size)
                    .text_color(color)
                    .with_timed_transformation(rotation),
            )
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
pub(crate) mod tests {
    use super::*;

    #[test]
    fn spinner_builders_track_state() {
        let spinner = Spinner::new().large().icon(IconName::RefreshCw);

        assert_eq!(spinner.size, px(24.0));
        assert_eq!(spinner.icon, IconName::RefreshCw);
    }

    use gpui::{
        BgraImage, DevicePixels, HeadlessAtlas, PlatformAtlas, PlatformHeadlessRenderer, Scene,
        Size, SpriteAnimationId,
    };
    use gpui::{
        Context, InteractiveElement, ParentElement, Render, Styled, TestAppContext,
        VisualTestContext, Window, size,
    };
    use std::{cell::Cell, rc::Rc, sync::Arc};

    pub(crate) fn inspect_sprites() -> (TestAppContext, Rc<Cell<(usize, usize)>>) {
        // GPUI animates an existing scene without calling the host's next-frame hooks.
        // Inspect the submitted sprites as well so a missing icon cannot look like a win.
        struct Inspect(Rc<Cell<(usize, usize)>>);
        impl PlatformHeadlessRenderer for Inspect {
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
                let icons = &scene.monochrome_sprites;
                self.0.set((
                    icons.len(),
                    icons
                        .iter()
                        .filter(|icon| icon.animation != SpriteAnimationId::NONE)
                        .count(),
                ));
                BgraImage::from_bgra(1, 1, vec![0; 4])
            }
        }
        let counts = Rc::new(Cell::new((0, 0)));
        let result = counts.clone();
        let app = TestAppContext::builder()
            .with_assets(Arc::new(liora_icons::IconAssetSource))
            .with_renderer_factory(move || Ok(Some(Box::new(Inspect(counts.clone())))))
            .build();
        (app, result)
    }

    // Even an animated scene should stay idle on the view side. Count the
    // submitted icons separately so reduced motion cannot hide the spinner.
    pub(crate) fn table_sprites(
        window: &mut VisualTestContext,
        result: &Cell<(usize, usize)>,
    ) -> (usize, usize) {
        window.update(|window, cx| {
            window.run_next_frame_callbacks(cx);
            window.refresh();
            window.draw(cx);
            window.render_to_image().unwrap();
            assert_eq!(window.run_next_frame_callbacks(cx), 0);
            result.get()
        })
    }

    #[test]
    fn fully_clipped_spinner_stops_requesting_frames_and_resumes_on_return() {
        struct Clipped(f32);
        impl Render for Clipped {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div()
                    .relative()
                    .size(px(40.))
                    .overflow_hidden()
                    .child(div().absolute().top(px(self.0)).child(Spinner::new()))
            }
        }
        let (mut app, result) = inspect_sprites();
        app.update(|cx| {
            crate::init_liora(cx);
            cx.set_reduce_motion(false);
        });
        let handle = app.open_window(size(px(180.), px(180.)), |_, _| Clipped(0.));
        let host = handle.update(&mut app, |_, _, cx| cx.entity()).unwrap();
        let mut visual = VisualTestContext::from_window(handle.into(), &app);
        let mut sprites = |offset, reduced| {
            visual.update(|window, cx| {
                cx.set_reduce_motion(reduced);
                window.run_next_frame_callbacks(cx);
                host.update(cx, |host, cx| {
                    host.0 = offset;
                    cx.notify();
                });
                window.refresh();
                window.draw(cx);
                window.render_to_image().unwrap();
                assert_eq!(window.run_next_frame_callbacks(cx), 0);
                result.get()
            })
        };
        assert_eq!(sprites(0., false), (1, 1));
        assert_eq!(sprites(39., false), (1, 1));
        assert_eq!(sprites(40., false), (0, 0));
        assert_eq!(sprites(-16., false), (0, 0));
        assert_eq!(sprites(-15., false), (1, 1));
        assert_eq!(sprites(12., true), (1, 0));
        assert_eq!(sprites(12., false), (1, 1));
        app.quit();
    }

    #[test]
    fn spinner_paints_the_requested_size_without_a_second_scale() -> gpui::Result<()> {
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
