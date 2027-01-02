//! A native loading indicator for inline and full-screen layouts.
//! Hosts own task completion, input blocking and the lifetime of each indicator.

use crate::{Spinner, motion::fade_in};
use gpui::{
    App, ElementId, IntoElement, RenderOnce, SharedString, ViewElement as Component, Window, div,
    prelude::*, px,
};
use liora_core::Config;
use std::{panic::Location, sync::Arc, time::Duration};

// The keyed state drops the pending task when its element disappears. Rendering
// a waiting indicator never polls the clock or schedules animation frames.
struct Reveal {
    delay: Duration,
    pending: Option<gpui::Task<()>>,
}

impl Reveal {
    fn new(delay: Duration, cx: &mut gpui::Context<Self>) -> Self {
        let timer = cx.background_executor().timer(delay);
        let pending = cx.spawn(async move |owner, cx| {
            timer.await;
            let _ = owner.update(cx, |state, cx| {
                state.pending = None;
                cx.notify();
            });
        });
        Self {
            delay,
            pending: Some(pending),
        }
    }
}

/// Fluent native GPUI component for rendering Liora loading.
///
/// Uses [`Spinner`]'s scene-clock rotation so visible indicators rotate without
/// per-view redraw callbacks and clipped indicators incur zero animation work.
pub struct Loading {
    text: Option<SharedString>,
    full_screen: bool,
    reveal: Option<(ElementId, Duration)>,
    location: &'static Location<'static>,
}

impl Loading {
    /// Creates `Loading` with default theme-driven styling and no optional callbacks attached.
    ///
    /// Captures the caller location so sibling inline or fullscreen indicators get
    /// distinct fade animation IDs without requiring an explicit key.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            text: None,
            full_screen: false,
            reveal: None,
            location: Location::caller(),
        }
    }

    /// Applies the text-only visual variant
    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = Some(text.into());
        self
    }

    /// Waits before painting the indicator and mask, without delaying the host task.
    /// Use one stable key per operation. Removing it cancels the pending reveal.
    pub fn delay(mut self, id: impl Into<gpui::ElementId>, duration: Duration) -> Self {
        self.reveal = (!duration.is_zero()).then(|| (id.into(), duration));
        self
    }

    /// Covers the positioned container without changing focus or blocking input.
    /// Mount in an active portal when the host needs to intercept background clicks.
    pub fn full_screen(mut self) -> Self {
        self.full_screen = true;
        self
    }
}

impl RenderOnce for Loading {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let fade_parent_id = if let Some((id, delay)) = self.reveal {
            let reveal = window.use_keyed_state(id.clone(), cx, |_, cx| Reveal::new(delay, cx));
            if reveal.read(cx).delay != delay {
                reveal.update(cx, |state, cx| *state = Reveal::new(delay, cx));
            }
            if reveal.read(cx).pending.is_some() {
                return div().absolute().into_any_element();
            }
            id
        } else {
            ElementId::CodeLocation(*self.location)
        };
        let theme = &cx.global::<Config>().theme;
        let primary = theme.primary.base;
        let mask = theme.neutral.mask;

        // Reuse Spinner's GPU/scene-clock rotation so Loading requires zero
        // per-frame view redraws once its entrance fade settles.
        let spinner_icon = Spinner::new().size(px(32.0)).color(primary);

        let spinner = div()
            .debug_selector(|| "loading-indicator".into())
            .flex()
            .flex_col()
            .items_center()
            .gap_2()
            .child(spinner_icon)
            .when_some(self.text, |s, t| {
                s.child(div().text_sm().text_color(primary).child(t))
            });

        if self.full_screen {
            fade_in(
                ElementId::NamedChild(Arc::new(fade_parent_id), "liora-loading-fullscreen".into()),
                div()
                    .absolute()
                    .size_full()
                    .bg(mask)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(spinner),
            )
        } else {
            fade_in(
                ElementId::NamedChild(Arc::new(fade_parent_id), "liora-loading-inline".into()),
                spinner,
            )
        }
        .into_any_element()
    }
}

impl IntoElement for Loading {
    type Element = Component<Self>;
    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{
        Bounds, Context, Hsla, Pixels, Quad, Render, TestAppContext, VisualTestContext, point, rgb,
        size,
    };
    use std::{error::Error, time::Duration};

    #[test]
    fn delay_survives_redraws_but_not_unmount_or_a_new_operation() {
        struct Host(Option<usize>);
        impl Render for Host {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().size_full().when_some(self.0, |root, operation| {
                    root.child(
                        Loading::new()
                            .full_screen()
                            .text("Preparing")
                            .delay(("load", operation), Duration::from_millis(200)),
                    )
                })
            }
        }

        let mut app = TestAppContext::single();
        app.update(|cx| {
            crate::init_liora(cx);
            cx.set_reduce_motion(true);
        });
        let handle = app.add_window(|_, _| Host(Some(0)));
        let mut visual = VisualTestContext::from_window(handle.into(), &app);
        let host = handle.update(&mut app, |_, _, cx| cx.entity()).unwrap();
        let change = |visual: &mut VisualTestContext, operation| {
            visual.update(|window, cx| {
                host.update(cx, |host, cx| {
                    host.0 = operation;
                    cx.notify();
                });
                window.draw(cx);
            });
        };
        let visible =
            |visual: &mut VisualTestContext| visual.debug_bounds("loading-indicator").is_some();
        draw(&mut visual);
        assert!(!visible(&mut visual));
        app.advance_clock(Duration::from_millis(100));
        change(&mut visual, None);
        app.advance_clock(Duration::from_millis(150));
        app.run_until_parked_with_frame();
        assert!(!visible(&mut visual));
        // Remounting even the same key starts with a fresh delay.
        change(&mut visual, Some(0));
        app.advance_clock(Duration::from_millis(120));
        draw(&mut visual);
        assert!(!visible(&mut visual));
        app.advance_clock(Duration::from_millis(79));
        app.run_until_parked_with_frame();
        assert!(!visible(&mut visual));
        app.advance_clock(Duration::from_millis(1));
        app.run_until_parked_with_frame();
        assert!(visible(&mut visual));
        change(&mut visual, Some(1));
        assert!(!visible(&mut visual));
        app.update(|cx| cx.set_reduce_motion(false));
        app.advance_clock(Duration::from_millis(240));
        app.run_until_parked_with_frame();
        assert!(visible(&mut visual));
        change(&mut visual, None);
        app.run_until_parked_with_frame();
        draw(&mut visual);
        assert!(!visible(&mut visual));
        assert_eq!(
            visual.update(|window, cx| window.run_next_frame_callbacks(cx)),
            0
        );
        app.quit();
    }

    struct LoadingSurface {
        full_screen: bool,
        text: Option<&'static str>,
    }

    impl Render for LoadingSurface {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let loading = match self.text {
                Some(text) => Loading::new().text(text),
                None => Loading::new(),
            };
            let content = if self.full_screen {
                loading.full_screen().into_any_element()
            } else {
                div()
                    .debug_selector(|| "loading-inline-slot".into())
                    .flex()
                    .flex_none()
                    .child(loading)
                    .into_any_element()
            };
            // Inherited text decoration measures the real label inside Loading's fade
            div()
                .relative()
                .size_full()
                .flex()
                .items_start()
                .line_height(px(20.0))
                .text_bg(rgb(0xff00ff))
                .child(content)
        }
    }

    fn open_loading(
        cx: &mut TestAppContext,
        full_screen: bool,
        text: Option<&'static str>,
    ) -> VisualTestContext {
        let window = cx.open_window(size(px(320.0), px(240.0)), |_, _| LoadingSurface {
            full_screen,
            text,
        });
        VisualTestContext::from_window(window.into(), cx)
    }

    fn draw(window: &mut VisualTestContext) -> Vec<Quad> {
        window.update(|window, cx| {
            window.refresh();
            window.draw(cx);
            window.painted_quads()
        })
    }

    fn quad_for(quads: &[Quad], color: Hsla) -> Result<&Quad, Box<dyn Error>> {
        quads
            .iter()
            .find(|quad| {
                quad.background.as_solid().is_some_and(|painted| {
                    (painted.h, painted.s, painted.l) == (color.h, color.s, color.l)
                })
            })
            .ok_or_else(|| format!("Loading did not paint a quad for {color:?}").into())
    }

    fn assert_painted_loading(
        window: &mut VisualTestContext,
        full_screen: bool,
    ) -> Result<f32, Box<dyn Error>> {
        let quads = draw(window);
        assert_eq!(quads.len(), 1 + usize::from(full_screen));
        let label = quad_for(&quads, rgb(0xff00ff).into())?;
        let alpha = label
            .background
            .as_solid()
            .ok_or("label fill is not solid")?
            .a;
        let (scale, viewport, mask) = window.update(|window, cx| {
            (
                window.scale_factor(),
                window.viewport_size(),
                cx.global::<Config>().theme.neutral.mask,
            )
        });
        assert!(label.bounds.size.width > px(32.0).scale(scale));
        assert_eq!(label.bounds.size.height, px(20.0).scale(scale));
        if full_screen {
            let overlay = quad_for(&quads, mask)?;
            let bounds = Bounds::new(point(px(0.0), px(0.0)), viewport).scale(scale);
            assert_eq!(overlay.bounds, bounds);
            let mask_alpha = overlay
                .background
                .as_solid()
                .ok_or("mask fill is not solid")?
                .a;
            assert!(mask.a > 0.0, "the theme mask must be visible");
            assert!((mask_alpha - mask.a * alpha).abs() < 0.000_01);
            assert!((label.bounds.center().x.0 - bounds.center().x.0).abs() <= scale);
            assert!((label.bounds.top().0 - px(130.0).scale(scale).0).abs() <= scale);
        } else {
            let slot = window
                .debug_bounds("loading-inline-slot")
                .ok_or("missing inline bounds")?;
            assert_eq!(slot.origin, point(px(0.0), px(0.0)));
            assert_eq!(slot.size.height, px(60.0));
            assert!((slot.size.width.scale(scale).0 - label.bounds.size.width.0).abs() <= scale);
            assert_eq!(label.bounds.top(), px(40.0).scale(scale));
        }
        Ok(alpha)
    }

    #[gpui::test]
    fn loading_inline_and_fullscreen_paint_initial_intermediate_and_final_fades(
        cx: &mut TestAppContext,
    ) {
        let result = (|| -> Result<(), Box<dyn Error>> {
            cx.update(crate::init_liora);
            cx.update(|cx| cx.set_reduce_motion(false));
            for full_screen in [false, true] {
                let mut window = open_loading(cx, full_screen, Some("Preparing workspace"));
                // Fully transparent quads may be culled rather than retained at alpha zero
                assert!(draw(&mut window).iter().all(|quad| {
                    quad.background
                        .as_solid()
                        .is_some_and(|color| color.a == 0.0)
                }));
                cx.advance_clock(Duration::from_millis(80));
                let first = assert_painted_loading(&mut window, full_screen)?;
                assert!(first > 0.0 && first < 1.0);
                cx.advance_clock(Duration::from_millis(60));
                let later = assert_painted_loading(&mut window, full_screen)?;
                assert!(later > first && later < 1.0);
                cx.advance_clock(Duration::from_millis(80));
                assert_eq!(assert_painted_loading(&mut window, full_screen)?, 1.0);
                cx.advance_clock(Duration::from_secs(1));
                assert_eq!(assert_painted_loading(&mut window, full_screen)?, 1.0);
            }
            Ok(())
        })();
        assert!(result.is_ok(), "{result:?}");
    }

    #[gpui::test]
    fn loading_reduced_motion_finishes_active_and_new_inline_and_fullscreen_fades(
        cx: &mut TestAppContext,
    ) {
        let result = (|| -> Result<(), Box<dyn Error>> {
            cx.update(crate::init_liora);
            for full_screen in [false, true] {
                cx.update(|cx| cx.set_reduce_motion(false));
                let mut active = open_loading(cx, full_screen, Some("Preparing workspace"));
                draw(&mut active);
                cx.advance_clock(Duration::from_millis(80));
                let moving = assert_painted_loading(&mut active, full_screen)?;
                assert!(moving > 0.0 && moving < 1.0);
                cx.update(|cx| cx.set_reduce_motion(true));
                assert_eq!(assert_painted_loading(&mut active, full_screen)?, 1.0);
                let mut reduced = open_loading(cx, full_screen, Some("Preparing workspace"));
                assert_eq!(assert_painted_loading(&mut reduced, full_screen)?, 1.0);
                cx.advance_clock(Duration::from_secs(1));
                assert_eq!(assert_painted_loading(&mut active, full_screen)?, 1.0);
                assert_eq!(assert_painted_loading(&mut reduced, full_screen)?, 1.0);
            }
            Ok(())
        })();
        assert!(result.is_ok(), "{result:?}");
    }

    #[test]
    fn spinner_uses_scene_clock_rotation_with_zero_view_frame_callbacks_after_fade() {
        for full_screen in [false, true] {
            let (mut app, sprites) = crate::spinner::tests::inspect_sprites();
            app.update(crate::init_liora);
            app.update(|cx| cx.set_reduce_motion(false));
            let mut window = open_loading(&mut app, full_screen, None);
            draw(&mut window);
            app.advance_clock(Duration::from_secs(1));
            // Once the entrance fade settles, Spinner rotates on GPUI's scene
            // presentation clock without scheduling view frame callbacks.
            assert_eq!(
                crate::spinner::tests::table_sprites(&mut window, &sprites),
                (1, 1)
            );

            app.update(|cx| cx.set_reduce_motion(true));
            assert_eq!(
                crate::spinner::tests::table_sprites(&mut window, &sprites),
                (1, 0)
            );
            app.quit();
        }
    }

    #[gpui::test]
    fn fullscreen_loading_does_not_intercept_background_clicks(cx: &mut TestAppContext) {
        use crate::Button;
        use std::{cell::Cell, rc::Rc};

        struct Surface(Rc<Cell<usize>>);

        impl Render for Surface {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let clicks = self.0.clone();
                div()
                    .relative()
                    .size_full()
                    .child(
                        div()
                            .absolute()
                            .top_4()
                            .left_4()
                            .debug_selector(|| "loading-background".into())
                            .child(Button::new("Background").on_click(move |_, _, _| {
                                clicks.set(clicks.get() + 1);
                            })),
                    )
                    .child(Loading::new().full_screen())
            }
        }

        let result = (|| -> Result<(), Box<dyn Error>> {
            cx.update(crate::init_liora);
            cx.update(|cx| cx.set_reduce_motion(true));
            let clicks = Rc::new(Cell::new(0));
            let handle = cx.open_window(size(px(320.0), px(240.0)), |_, _| Surface(clicks.clone()));
            let mut window = VisualTestContext::from_window(handle.into(), cx);
            let quads = draw(&mut window);
            let (mask, bounds, scale) = window.update(|window, cx| {
                (
                    cx.global::<Config>().theme.neutral.mask,
                    Bounds::new(point(px(0.0), px(0.0)), window.viewport_size()),
                    window.scale_factor(),
                )
            });
            assert!(
                quads.iter().any(|quad| {
                    quad.bounds == bounds.scale(scale) && quad.background.as_solid() == Some(mask)
                }),
                "the visible Loading mask must cover the background button"
            );
            let position = window
                .debug_bounds("loading-background")
                .ok_or("background button bounds")?
                .center();
            assert!(bounds.contains(&position));
            window.simulate_mouse_move(position, None, Default::default());
            window.simulate_click(position, Default::default());
            assert_eq!(
                clicks.get(),
                1,
                "Loading itself must not block background input"
            );
            Ok(())
        })();
        assert!(result.is_ok(), "{result:?}");
    }

    #[gpui::test]
    fn loading_without_text_and_with_empty_text_paints_no_label(cx: &mut TestAppContext) {
        let result = (|| -> Result<(), Box<dyn Error>> {
            cx.update(crate::init_liora);
            cx.update(|cx| cx.set_reduce_motion(true));
            for full_screen in [false, true] {
                for text in [None, Some("")] {
                    let mut window = open_loading(cx, full_screen, text);
                    let quads = draw(&mut window);
                    assert_eq!(quads.len(), usize::from(full_screen));
                    if full_screen {
                        window.update(|window, cx| {
                            let mask = cx.global::<Config>().theme.neutral.mask;
                            let quad = quad_for(&quads, mask)?;
                            let bounds =
                                Bounds::new(point(px(0.0), px(0.0)), window.viewport_size());
                            assert_eq!(quad.bounds, bounds.scale(window.scale_factor()));
                            assert_eq!(quad.background.as_solid(), Some(mask));
                            Ok::<(), Box<dyn Error>>(())
                        })?;
                    } else if text.is_none() {
                        let slot: Bounds<Pixels> = window
                            .debug_bounds("loading-inline-slot")
                            .ok_or("missing inline spinner bounds")?;
                        assert_eq!(slot.size, size(px(32.0), px(32.0)));
                    }
                }
            }
            Ok(())
        })();
        assert!(result.is_ok(), "{result:?}");
    }
}
