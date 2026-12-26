//! Scrollable Mask module.
//!
//! This public module implements the Liora scrollable-mask visual wrapper for edge-fade scroll affordances. It keeps the reusable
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
    AnyElement, App, Background, Bounds, ElementId, Hsla, InteractiveElement, IntoElement, Pixels,
    RenderOnce, ScrollHandle, Styled, ViewElement as Component, Window, div, fill,
    linear_color_stop, linear_gradient, point, prelude::*, px,
};
use liora_core::Config;

#[cfg(test)]
use std::{cell::RefCell, rc::Rc};

const FADE_ANGLE: f32 = 180.0;
const FADE_OPACITY: f32 = 0.62;

/// Scroll container with subtle top/bottom mask indicators.
pub struct ScrollableMask {
    id: ElementId,
    child: AnyElement,
    height: Option<Pixels>,
    fade: Pixels,
    #[cfg(test)]
    observer: Option<Rc<RefCell<Option<ScrollHandle>>>>,
}

impl ScrollableMask {
    /// Wraps a child element in a scroll container with a stable retained-state ID.
    pub fn new(id: impl Into<ElementId>, child: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            child: child.into_any_element(),
            height: None,
            fade: px(18.0),
            #[cfg(test)]
            observer: None,
        }
    }

    /// Sets a fixed viewport height for the scrollable region.
    pub fn height(mut self, height: impl Into<Pixels>) -> Self {
        self.height = Some(height.into());
        self
    }

    /// Sets the height of the top and bottom fade masks.
    pub fn fade(mut self, fade: impl Into<Pixels>) -> Self {
        self.fade = fade.into().max(px(0.0));
        self
    }
}

impl IntoElement for ScrollableMask {
    type Element = Component<Self>;

    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

fn fade_background(color: Hsla, top: bool) -> Background {
    let strong = color.opacity(FADE_OPACITY);
    let clear = color.opacity(0.0);
    if top {
        linear_gradient(
            FADE_ANGLE,
            linear_color_stop(strong, 0.0),
            linear_color_stop(clear, 1.0),
        )
    } else {
        linear_gradient(
            FADE_ANGLE,
            linear_color_stop(clear, 0.0),
            linear_color_stop(strong, 1.0),
        )
    }
}

fn paint_fade(window: &mut Window, bounds: Bounds<Pixels>, fade: Pixels, color: Hsla, top: bool) {
    let height = fade.min(bounds.size.height);
    if height <= px(0.0) {
        return;
    }
    let fade_bounds = if top {
        Bounds::from_corners(
            point(bounds.left(), bounds.top()),
            point(bounds.right(), bounds.top() + height),
        )
    } else {
        Bounds::from_corners(
            point(bounds.left(), bounds.bottom() - height),
            point(bounds.right(), bounds.bottom()),
        )
    };
    window.paint_quad(fill(fade_bounds, fade_background(color, top)));
}

impl RenderOnce for ScrollableMask {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = cx.global::<Config>().theme.neutral.card;
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| ScrollHandle::new());
        let scroll = state.read(cx).clone();
        #[cfg(test)]
        if let Some(observer) = self.observer {
            *observer.borrow_mut() = Some(scroll.clone());
        }
        let containment_scroll = scroll.clone();
        let paint_scroll = scroll.clone();
        let fade = self.fade;

        div()
            .relative()
            .overflow_hidden()
            .when_some(self.height, |s, h| s.h(h))
            .child(
                div()
                    .id(self.id)
                    .overflow_y_scroll()
                    .on_scroll(move |_, _, cx| {
                        if containment_scroll.max_offset().y > px(0.0) {
                            cx.stop_propagation();
                        }
                    })
                    .track_scroll(&scroll)
                    .size_full()
                    .child(self.child),
            )
            .child(
                gpui::canvas(
                    |_, _, _| (),
                    move |bounds, (), window, _| {
                        let max = paint_scroll.max_offset().y;
                        if max <= px(0.0) {
                            return;
                        }
                        let offset = paint_scroll.offset().y;
                        if offset < px(0.0) {
                            paint_fade(window, bounds, fade, color, true);
                        }
                        if offset > -max {
                            paint_fade(window, bounds, fade, color, false);
                        }
                    },
                )
                .absolute()
                .inset(px(0.0)),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{
        Context, Render, ScrollDelta, ScrollEvent, Size, TestAppContext, VisualTestContext, div,
    };

    type Observer = Rc<RefCell<Option<ScrollHandle>>>;

    struct MaskSurface {
        reverse: bool,
        child_height: Pixels,
        viewport_height: Pixels,
        fade: Pixels,
        left_observer: Observer,
        right_observer: Observer,
    }

    impl MaskSurface {
        fn mask(
            id: &'static str,
            child_height: Pixels,
            viewport_height: Pixels,
            fade: Pixels,
            observer: Observer,
        ) -> AnyElement {
            let mut mask = ScrollableMask::new(id, div().w_full().h(child_height).flex_shrink_0())
                .height(viewport_height)
                .fade(fade);
            mask.observer = Some(observer);
            mask.into_any_element()
        }
    }

    impl Render for MaskSurface {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let ids = if self.reverse {
                [
                    ("mask-b", self.right_observer.clone()),
                    ("mask-a", self.left_observer.clone()),
                ]
            } else {
                [
                    ("mask-a", self.left_observer.clone()),
                    ("mask-b", self.right_observer.clone()),
                ]
            };
            div()
                .flex()
                .w(px(240.0))
                .h(self.viewport_height)
                .children(ids.into_iter().map(|(id, observer)| {
                    div()
                        .w(px(120.0))
                        .h(self.viewport_height)
                        .flex_shrink_0()
                        .child(Self::mask(
                            id,
                            self.child_height,
                            self.viewport_height,
                            self.fade,
                            observer,
                        ))
                }))
        }
    }

    struct NestedSurface {
        outer: ScrollHandle,
        inner_observer: Observer,
        inner_height: Pixels,
    }

    impl Render for NestedSurface {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let mut inner = ScrollableMask::new(
                "nested-inner",
                div().w_full().h(self.inner_height).flex_shrink_0(),
            )
            .height(px(100.0));
            inner.observer = Some(self.inner_observer.clone());
            div()
                .id("nested-outer")
                .w(px(240.0))
                .h(px(180.0))
                .overflow_y_scroll()
                .track_scroll(&self.outer)
                .child(div().h(px(400.0)).flex_shrink_0().child(inner))
        }
    }

    fn current(observer: &Observer) -> ScrollHandle {
        observer
            .borrow()
            .as_ref()
            .expect("ScrollableMask observer was not populated")
            .clone()
    }

    fn redraw(window: &mut VisualTestContext) {
        window.update(|window, cx| window.draw(cx).clear(cx));
    }

    fn gradient_quads(
        window: &mut VisualTestContext,
        top: Background,
        bottom: Background,
        viewport_x: gpui::ScaledPixels,
    ) -> Vec<gpui::Quad> {
        let mut quads = window.update(|window, _| window.painted_quads());
        quads.retain(|quad| {
            (quad.background == top || quad.background == bottom)
                && quad.bounds.origin.x == viewport_x
        });
        quads
    }

    fn assert_gradient_edges(
        window: &mut VisualTestContext,
        observer: &Observer,
        top: Background,
        bottom: Background,
        expect_top: bool,
        expect_bottom: bool,
    ) {
        let scale = window.update(|window, _| window.scale_factor());
        let viewport = current(observer).bounds().scale(scale);
        let viewport_bottom = viewport.origin.y + viewport.size.height;
        let quads = gradient_quads(window, top, bottom, viewport.origin.x);
        assert_eq!(
            quads.iter().filter(|quad| quad.background == top).count(),
            if expect_top { 1 } else { 0 }
        );
        assert_eq!(
            quads
                .iter()
                .filter(|quad| quad.background == bottom)
                .count(),
            if expect_bottom { 1 } else { 0 }
        );
        for quad in quads {
            assert_eq!(quad.bounds.origin.x, viewport.origin.x);
            assert_eq!(quad.bounds.size.width, viewport.size.width);
            if quad.background == top {
                assert_eq!(quad.bounds.origin.y, viewport.origin.y);
                assert!(quad.bounds.size.height > gpui::ScaledPixels::default());
                assert!(quad.bounds.origin.y + quad.bounds.size.height <= viewport_bottom);
            } else {
                assert!(quad.bounds.origin.y >= viewport.origin.y);
                assert_eq!(
                    quad.bounds.origin.y + quad.bounds.size.height,
                    viewport_bottom
                );
                assert!(quad.bounds.size.height > gpui::ScaledPixels::default());
            }
        }
    }

    fn surface(
        cx: &mut TestAppContext,
        left: Observer,
        right: Observer,
    ) -> gpui::WindowHandle<MaskSurface> {
        cx.add_window(move |_, _| MaskSurface {
            reverse: false,
            child_height: px(420.0),
            viewport_height: px(120.0),
            fade: px(18.0),
            left_observer: left,
            right_observer: right,
        })
    }

    #[gpui::test]
    fn scrollable_mask_keeps_siblings_across_reorder(cx: &mut TestAppContext) {
        cx.update(crate::init_liora);
        let left = Rc::new(RefCell::new(None));
        let right = Rc::new(RefCell::new(None));
        let handle = surface(cx, left.clone(), right.clone());
        let mut window = VisualTestContext::from_window(handle.into(), cx);
        redraw(&mut window);
        assert!(current(&left).max_offset().y > px(0.0));
        assert!(current(&right).max_offset().y > px(0.0));

        window.simulate_event(ScrollEvent {
            position: point(px(60.0), px(60.0)),
            delta: ScrollDelta::Pixels(point(px(0.0), px(-40.0))),
            ..Default::default()
        });
        redraw(&mut window);
        assert!(current(&left).offset().y < px(0.0));
        assert_eq!(current(&right).offset().y, px(0.0));

        handle
            .update(cx, |surface, _window, cx| {
                surface.reverse = true;
                cx.notify();
            })
            .unwrap();
        redraw(&mut window);
        assert!(current(&left).offset().y < px(0.0));
        assert_eq!(current(&right).offset().y, px(0.0));
        assert!(current(&left).max_offset().y > px(0.0));
        assert!(current(&right).max_offset().y > px(0.0));
    }

    #[gpui::test]
    fn scrollable_mask_paints_directional_gradients_and_handles_resize(cx: &mut TestAppContext) {
        cx.update(crate::init_liora);
        let left = Rc::new(RefCell::new(None));
        let right = Rc::new(RefCell::new(None));
        let handle = surface(cx, left.clone(), right.clone());
        let mut window = VisualTestContext::from_window(handle.into(), cx);
        let color = window.update(|_, cx| cx.global::<Config>().theme.neutral.card);
        redraw(&mut window);
        let top = linear_gradient(
            180.0,
            linear_color_stop(color.opacity(FADE_OPACITY), 0.0),
            linear_color_stop(color.opacity(0.0), 1.0),
        );
        let bottom = linear_gradient(
            180.0,
            linear_color_stop(color.opacity(0.0), 0.0),
            linear_color_stop(color.opacity(FADE_OPACITY), 1.0),
        );
        assert_gradient_edges(&mut window, &left, top, bottom, false, true);
        assert_gradient_edges(&mut window, &right, top, bottom, false, true);

        current(&left).set_offset(point(px(0.0), px(-80.0)));
        redraw(&mut window);
        assert_gradient_edges(&mut window, &left, top, bottom, true, true);
        assert_gradient_edges(&mut window, &right, top, bottom, false, true);

        let left_handle = current(&left);
        left_handle.set_offset(point(px(0.0), -left_handle.max_offset().y));
        let right_handle = current(&right);
        right_handle.set_offset(point(px(0.0), -right_handle.max_offset().y));
        redraw(&mut window);
        assert_gradient_edges(&mut window, &left, top, bottom, true, false);
        assert_gradient_edges(&mut window, &right, top, bottom, true, false);

        handle
            .update(cx, |surface, _window, cx| {
                surface.viewport_height = px(480.0);
                cx.notify();
            })
            .unwrap();
        window.simulate_resize(Size::new(px(240.0), px(480.0)));
        redraw(&mut window);
        for observer in [&left, &right] {
            assert_eq!(current(observer).max_offset().y, px(0.0));
            assert_eq!(current(observer).offset().y, px(0.0));
            assert_gradient_edges(&mut window, observer, top, bottom, false, false);
        }

        handle
            .update(cx, |surface, _window, cx| {
                surface.viewport_height = px(120.0);
                surface.fade = px(0.0);
                cx.notify();
            })
            .unwrap();
        window.simulate_resize(Size::new(px(240.0), px(120.0)));
        redraw(&mut window);
        for observer in [&left, &right] {
            assert!(current(observer).max_offset().y > px(0.0));
            assert_gradient_edges(&mut window, observer, top, bottom, false, false);
        }
    }

    #[gpui::test]
    fn scrollable_mask_contains_inner_wheel_at_boundaries_and_bubbles_outer_area(
        cx: &mut TestAppContext,
    ) {
        cx.update(crate::init_liora);
        let outer = ScrollHandle::new();
        let inner = Rc::new(RefCell::new(None));
        let handle = {
            let inner = inner.clone();
            let outer = outer.clone();
            cx.add_window(move |_, _| NestedSurface {
                outer,
                inner_observer: inner,
                inner_height: px(420.0),
            })
        };
        let mut window = VisualTestContext::from_window(handle.into(), cx);
        redraw(&mut window);
        assert!(current(&inner).max_offset().y > px(0.0));
        assert_eq!(outer.offset().y, px(0.0));

        window.simulate_event(ScrollEvent {
            position: point(px(60.0), px(60.0)),
            delta: ScrollDelta::Pixels(point(px(0.0), px(-40.0))),
            ..Default::default()
        });
        redraw(&mut window);
        assert!(current(&inner).offset().y < px(0.0));
        assert_eq!(outer.offset().y, px(0.0));

        let inner_handle = current(&inner);
        inner_handle.set_offset(point(px(0.0), -inner_handle.max_offset().y));
        redraw(&mut window);
        window.simulate_event(ScrollEvent {
            position: point(px(60.0), px(60.0)),
            delta: ScrollDelta::Pixels(point(px(0.0), px(-40.0))),
            ..Default::default()
        });
        redraw(&mut window);
        assert_eq!(outer.offset().y, px(0.0));

        window.simulate_event(ScrollEvent {
            position: point(px(60.0), px(150.0)),
            delta: ScrollDelta::Pixels(point(px(0.0), px(-40.0))),
            ..Default::default()
        });
        redraw(&mut window);
        assert!(outer.offset().y < px(0.0));
    }

    #[gpui::test]
    fn scrollable_mask_bubbles_inside_wheel_without_inner_overflow(cx: &mut TestAppContext) {
        cx.update(crate::init_liora);
        let outer = ScrollHandle::new();
        let inner = Rc::new(RefCell::new(None));
        let handle = {
            let inner = inner.clone();
            let outer = outer.clone();
            cx.add_window(move |_, _| NestedSurface {
                outer,
                inner_observer: inner,
                inner_height: px(80.0),
            })
        };
        let mut window = VisualTestContext::from_window(handle.into(), cx);
        redraw(&mut window);
        assert_eq!(current(&inner).max_offset().y, px(0.0));
        window.simulate_event(ScrollEvent {
            position: point(px(60.0), px(60.0)),
            delta: ScrollDelta::Pixels(point(px(0.0), px(-40.0))),
            ..Default::default()
        });
        redraw(&mut window);
        assert!(outer.offset().y < px(0.0));
    }

    #[gpui::test]
    fn negative_fade_disables_masks_without_affecting_scroll_extent(cx: &mut TestAppContext) {
        cx.update(crate::init_liora);
        let left = Rc::new(RefCell::new(None));
        let right = Rc::new(RefCell::new(None));
        let handle = surface(cx, left.clone(), right.clone());
        let mut window = VisualTestContext::from_window(handle.into(), cx);
        let color = window.update(|_, cx| cx.global::<Config>().theme.neutral.card);
        redraw(&mut window);
        handle
            .update(cx, |surface, _window, cx| {
                surface.fade = px(-8.0);
                cx.notify();
            })
            .unwrap();
        redraw(&mut window);

        let top = linear_gradient(
            180.0,
            linear_color_stop(color.opacity(FADE_OPACITY), 0.0),
            linear_color_stop(color.opacity(0.0), 1.0),
        );
        let bottom = linear_gradient(
            180.0,
            linear_color_stop(color.opacity(0.0), 0.0),
            linear_color_stop(color.opacity(FADE_OPACITY), 1.0),
        );
        assert!(current(&left).max_offset().y > px(0.0));
        assert_gradient_edges(&mut window, &left, top, bottom, false, false);
    }
}
