//! Top-level portal host for Drawer, Modal, Popover, and other overlays.

use gpui::{App, IntoElement, RenderOnce, ViewElement as Component, Window, div, prelude::*};
use liora_core::{PassivePortal, Portal};

/// Consumes Liora's global portal queues and paints them above application content.
/// Mount once at the window root or in Shell::overlay. Prepaint includes global
/// messages and overlays registered by virtual-list children in the same frame.
pub struct PortalLayer;

impl IntoElement for PortalLayer {
    type Element = Component<Self>;

    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

impl RenderOnce for PortalLayer {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        gpui::canvas(
            |_, window, cx| {
                // List items render in prepaint; draining during request_layout misses them.
                let mut root = portal_root(window, cx);
                // A corner-pinned Shell overlay may have zero intrinsic size and a
                // nonzero origin. Portal coordinates always belong to the viewport.
                root.prepaint_as_root(
                    gpui::Point::default(),
                    window.viewport_size().into(),
                    window,
                    cx,
                );
                root
            },
            |_, mut root, window, cx| root.paint(window, cx),
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }
}

fn portal_root(window: &mut Window, cx: &mut App) -> gpui::AnyElement {
    // Register after the host render so manual presenters share this queue drain.
    crate::message::render_messages(cx);
    let passive = if cx.has_global::<PassivePortal>() {
        std::mem::take(&mut cx.global_mut::<PassivePortal>().entries)
    } else {
        Vec::new()
    };
    let active = if cx.has_global::<Portal>() {
        std::mem::take(&mut cx.global_mut::<Portal>().entries)
    } else {
        Vec::new()
    };
    let viewport = window.viewport_size();
    let mut root = div().relative().w(viewport.width).h(viewport.height);
    if !passive.is_empty() {
        let mut layer = div()
            .id("liora-passive-portal-layer")
            .absolute()
            .top_0()
            .left_0()
            .size_full();
        for entry in passive {
            layer = layer.child((entry.render)(window, cx));
        }
        root = root.child(layer);
    }
    if !active.is_empty() {
        let mut layer = div()
            .id("liora-portal-layer")
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .cursor_default()
            .occlude()
            .bg(gpui::transparent_black())
            .on_hover(|_, _, cx| cx.stop_propagation())
            .on_mouse_move(|_, _, cx| cx.stop_propagation());
        for entry in active {
            layer = layer.child((entry.render)(window, cx));
        }
        root = root.child(layer);
    }
    root.into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{AppContext, Context, Entity, Render, px};
    use std::{cell::Cell, rc::Rc};

    struct VirtualSelectSurface(Entity<crate::VirtualizedList>);

    struct PortalOrderSurface;

    impl Render for PortalOrderSurface {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().relative().size_full().child(PortalLayer)
        }
    }

    impl Render for VirtualSelectSurface {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .relative()
                .size_full()
                .child(self.0.clone())
                .child(PortalLayer)
        }
    }

    fn click(window: &mut Window, cx: &mut App, position: gpui::Point<gpui::Pixels>) {
        window.dispatch_event(
            gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
                position,
                ..Default::default()
            }),
            cx,
        );
        window.dispatch_event(
            gpui::PlatformInput::MouseDown(gpui::MouseDownEvent {
                position,
                button: gpui::MouseButton::Left,
                click_count: 1,
                ..Default::default()
            }),
            cx,
        );
        window.dispatch_event(
            gpui::PlatformInput::MouseUp(gpui::MouseUpEvent {
                position,
                button: gpui::MouseButton::Left,
                click_count: 1,
                ..Default::default()
            }),
            cx,
        );
    }

    #[test]
    fn active_portals_dispatch_pointer_input_in_insertion_order() {
        use gpui::VisualTestContext;

        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let clicked = Rc::new(Cell::new(None));
        let handle = app.open_window(gpui::size(px(400.0), px(300.0)), |_, _| PortalOrderSurface);
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        let first_clicked = clicked.clone();
        app.update(|cx| {
            liora_core::push_portal(
                move |_, _| {
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .w(px(180.0))
                        .h(px(48.0))
                        .child(crate::Button::new("First").on_click(move |_, _, _| {
                            first_clicked.set(Some("first"));
                        }))
                        .into_any_element()
                },
                cx,
            );
            let second_clicked = clicked.clone();
            liora_core::push_portal(
                move |_, _| {
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .w(px(180.0))
                        .h(px(48.0))
                        .child(crate::Button::new("Second").on_click(move |_, _, _| {
                            second_clicked.set(Some("second"));
                        }))
                        .into_any_element()
                },
                cx,
            );
        });
        window.update(|window, cx| window.draw(cx).clear(cx));
        window.update(|window, cx| click(window, cx, gpui::point(px(20.0), px(24.0))));
        assert_eq!(clicked.get(), Some("first"));
        app.quit();
    }

    #[test]
    fn virtualized_select_selects_and_dismisses_without_queued_ghosts() {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let select =
            app.new(|cx| crate::Select::new(vec!["Apple", "Banana", "Orange"], Some(0), cx));
        let trigger = Rc::new(Cell::new(None));
        let list = app.new(|cx| {
            let select = select.clone();
            let trigger = trigger.clone();
            crate::VirtualizedList::new(1, cx, move |_, _, _| {
                let trigger = trigger.clone();
                div()
                    .w(px(200.0))
                    .child(select.clone())
                    .on_children_prepainted(move |bounds, _, _| {
                        trigger.set(bounds.into_iter().next())
                    })
                    .into_any_element()
            })
        });
        let window = app.open_window(gpui::size(px(400.0), px(300.0)), |_, _| {
            VirtualSelectSurface(list)
        });
        app.update_window(window.into(), |_, window, cx| {
            window.draw(cx).clear(cx);
            let bounds = trigger.get().expect("virtualized Select must be laid out");
            click(window, cx, bounds.center());
            window.draw(cx).clear(cx);
            assert!(
                cx.try_global::<PassivePortal>()
                    .is_none_or(|portal| portal.entries.is_empty())
                    && cx
                        .try_global::<Portal>()
                        .is_none_or(|portal| portal.entries.is_empty()),
                "same-frame popup queue must be drained"
            );
            let second_option =
                gpui::point(bounds.left() + px(20.0), bounds.bottom() + px(4.0 + 50.0));
            click(window, cx, second_option);
            assert_eq!(
                select.read(cx).selected_index(),
                Some(1),
                "portal option must receive native dispatch"
            );
            for _ in 0..3 {
                window.refresh();
                window.draw(cx).clear(cx);
                assert!(
                    cx.try_global::<PassivePortal>()
                        .is_none_or(|portal| portal.entries.is_empty())
                        && cx
                            .try_global::<Portal>()
                            .is_none_or(|portal| portal.entries.is_empty()),
                    "closed popup must not leave stale entries"
                );
            }
            click(window, cx, bounds.center());
            window.draw(cx).clear(cx);
            click(
                window,
                cx,
                gpui::point(bounds.left() + px(20.0), bounds.bottom() + px(4.0 + 85.0)),
            );
            assert_eq!(
                select.read(cx).selected_index(),
                Some(2),
                "reopen after redraw must use fresh options"
            );
            window.draw(cx).clear(cx);
            assert!(
                cx.try_global::<PassivePortal>()
                    .is_none_or(|portal| portal.entries.is_empty())
                    && cx
                        .try_global::<Portal>()
                        .is_none_or(|portal| portal.entries.is_empty())
            );
        })
        .unwrap();
        app.quit();
    }
}
