//! Popover module
//!
//! This public module implements the Liora popover positioning and popup component. It keeps the reusable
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

use crate::{button::ButtonKeyboardActivate, gpui_compat::element_id, motion::pop_in};
use gpui::{
    AnyElement, App, Bounds, Context, ElementId, FocusHandle, GlobalElementId, InspectorElementId,
    IntoElement, KeyBinding, LayoutId, MouseButton, Pixels, Render, RenderOnce, SharedString,
    ViewElement as Component, WeakFocusHandle, Window, actions, div, point, prelude::*, px,
};
#[cfg(test)]
use liora_core::set_active_popover;
use liora_core::{
    Config, Placement, clear_popover, is_popover_active, set_active_popover_in_window,
    stable_unique_id,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

actions!(
    popover,
    [
        #[doc = "Keyboard action that closes the active popover."]
        PopoverClose
    ]
);

#[derive(Clone)]
enum PopoverContent {
    Plain(Arc<dyn Fn(&mut Window, &mut Context<PopoverView>) -> AnyElement>),
    WithReturnFocus(
        Arc<dyn Fn(Option<WeakFocusHandle>, &mut Window, &mut Context<PopoverView>) -> AnyElement>,
    ),
}

/// Fluent native GPUI component for rendering Liora popover
pub struct Popover {
    trigger: AnyElement,
    content: PopoverContent,
    placement: Placement,
    offset: Pixels,
    close_on_click_outside: bool,
    close_on_escape: bool,
    trigger_id: Option<ElementId>,
    content_padding: Option<Pixels>,
    open_on_hover: bool,
    capture_focus_before_mouse_down: bool,
    tab_into_content: bool,
}

/// Fluent native GPUI component for rendering Liora popover view
pub struct PopoverView {
    content: PopoverContent,
    anchor_bounds: Bounds<Pixels>,
    placement: Placement,
    offset: Pixels,
    close_on_click_outside: bool,
    close_on_escape: bool,
    id: SharedString,
    content_padding: Option<Pixels>,
    close_on_hover_outside: bool,
    content_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    on_close: Arc<dyn Fn(&mut Window, &mut App) + 'static>,
    focus_scope: Option<FocusHandle>,
    hover_escape_subscription: Option<gpui::Subscription>,
    return_focus: Option<WeakFocusHandle>,
}

impl PopoverView {
    /// Creates `PopoverView` with default theme-driven styling and no optional callbacks attached
    pub fn new(
        content: Arc<dyn Fn(&mut Window, &mut Context<Self>) -> AnyElement + 'static>,
        anchor_bounds: Bounds<Pixels>,
        placement: Placement,
        offset: Pixels,
        close_on_click_outside: bool,
        close_on_escape: bool,
        id: SharedString,
        content_padding: Option<Pixels>,
        on_close: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self::with_hover_close(
            PopoverContent::Plain(content),
            anchor_bounds,
            placement,
            offset,
            close_on_click_outside,
            close_on_escape,
            id,
            content_padding,
            false,
            on_close,
        )
    }

    fn with_hover_close(
        content: PopoverContent,
        anchor_bounds: Bounds<Pixels>,
        placement: Placement,
        offset: Pixels,
        close_on_click_outside: bool,
        close_on_escape: bool,
        id: SharedString,
        content_padding: Option<Pixels>,
        close_on_hover_outside: bool,
        on_close: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            content,
            anchor_bounds,
            placement,
            offset,
            close_on_click_outside,
            close_on_escape,
            id,
            content_padding,
            close_on_hover_outside,
            content_bounds: Rc::new(Cell::new(None)),
            on_close: Arc::new(on_close),
            focus_scope: None,
            hover_escape_subscription: None,
            return_focus: None,
        }
    }
}

impl Render for PopoverView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let anchor_bounds = self.anchor_bounds;
        let placement = self.placement;
        let offset = self.offset;
        let on_close = self.on_close.clone();
        let close_on_click_outside = self.close_on_click_outside;
        let close_on_escape = self.close_on_escape;
        let id = self.id.clone();
        let content_padding = self.content_padding;
        let close_on_hover_outside = self.close_on_hover_outside;
        let content_bounds = self.content_bounds.clone();

        let content = match &self.content {
            PopoverContent::Plain(content) => content(_window, cx),
            PopoverContent::WithReturnFocus(content) => {
                content(self.return_focus.clone(), _window, cx)
            }
        };
        let viewport_size = _window.viewport_size();
        let popover_anchor = popover_anchor_point(anchor_bounds, placement, offset);
        let popover_anchor_corner = popover_anchor_corner(placement);
        let viewport_margin = px(4.0);
        let max_w = (viewport_size.width - viewport_margin * 2.0).max(px(0.0));
        let glass = theme.glass_surface(liora_theme::GlassSurfaceKind::Popover);
        let popup_content = div()
            .id(element_id(format!("{}-content", id)))
            .when_some(self.focus_scope.as_ref(), |s, scope| s.track_focus(scope))
            .flex()
            .flex_col()
            .flex_none()
            .self_start()
            .cursor_default()
            .occlude()
            .max_w(max_w)
            // Hover exit shares mouse propagation with the backdrop's dismissal
            .when(!close_on_hover_outside, |s| {
                s.on_hover(|_, _, cx| {
                    cx.stop_propagation();
                })
            })
            .on_mouse_move(|_, _, cx| {
                cx.stop_propagation();
            })
            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                cx.stop_propagation();
            }) // Consume click so it doesn't trigger the background
            .bg(glass.background)
            .text_color(theme.neutral.text_1)
            .border_1()
            .border_color(glass.border)
            .rounded(px(glass.radius))
            .shadow(glass.shadows)
            .when_some(content_padding, |s, padding| s.p(padding))
            .child(content);
        #[cfg(test)]
        let popup_content = popup_content.debug_selector(|| "liora-popover-content".into());

        div()
            .id(id.clone())
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .cursor_default()
            .occlude()
            .bg(gpui::transparent_black())
            .when(!close_on_hover_outside, |s| {
                s.on_hover(|_, _, cx| {
                    cx.stop_propagation();
                })
                .on_mouse_move(|_, _, cx| {
                    cx.stop_propagation();
                })
            })
            .when(close_on_escape, |s| {
                let on_close = on_close.clone();
                s.on_action(move |_: &PopoverClose, window, cx| {
                    on_close(window, cx);
                })
            })
            .when(close_on_click_outside, |s| {
                let on_close = on_close.clone();
                s.on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |_, _, window, cx| {
                        on_close(window, cx);
                    }),
                )
            })
            .when(close_on_hover_outside, |s| {
                let on_close = on_close.clone();
                s.on_mouse_move(move |event, window, cx| {
                    if let Some(content_bounds) = content_bounds.get()
                        && !hover_popover_contains(anchor_bounds, content_bounds, event.position)
                    {
                        on_close(window, cx);
                    }
                })
            })
            .child(
                gpui::anchored()
                    .position(popover_anchor)
                    .anchor(popover_anchor_corner)
                    .snap_to_window_with_margin(viewport_margin)
                    .child(BoundsTracker {
                        child: pop_in(element_id(format!("{}-motion", id)), popup_content)
                            .into_any_element(),
                        bounds: self.content_bounds.clone(),
                        anchor: None,
                    }),
            )
    }
}

fn popover_anchor_point(
    anchor_bounds: Bounds<Pixels>,
    placement: Placement,
    offset: Pixels,
) -> gpui::Point<Pixels> {
    match placement {
        Placement::Top => point(
            anchor_bounds.left() + anchor_bounds.size.width / 2.0,
            anchor_bounds.top() - offset,
        ),
        Placement::TopStart => point(anchor_bounds.left(), anchor_bounds.top() - offset),
        Placement::TopEnd => point(anchor_bounds.right(), anchor_bounds.top() - offset),
        Placement::Bottom => point(
            anchor_bounds.left() + anchor_bounds.size.width / 2.0,
            anchor_bounds.bottom() + offset,
        ),
        Placement::BottomStart => point(anchor_bounds.left(), anchor_bounds.bottom() + offset),
        Placement::BottomEnd => point(anchor_bounds.right(), anchor_bounds.bottom() + offset),
        Placement::Left => point(
            anchor_bounds.left() - offset,
            anchor_bounds.top() + anchor_bounds.size.height / 2.0,
        ),
        Placement::LeftStart => point(anchor_bounds.left() - offset, anchor_bounds.top()),
        Placement::LeftEnd => point(anchor_bounds.left() - offset, anchor_bounds.bottom()),
        Placement::Right => point(
            anchor_bounds.right() + offset,
            anchor_bounds.top() + anchor_bounds.size.height / 2.0,
        ),
        Placement::RightStart => point(anchor_bounds.right() + offset, anchor_bounds.top()),
        Placement::RightEnd => point(anchor_bounds.right() + offset, anchor_bounds.bottom()),
    }
}

fn popover_anchor_corner(placement: Placement) -> gpui::Anchor {
    match placement {
        Placement::Top => gpui::Anchor::BottomCenter,
        Placement::TopStart => gpui::Anchor::BottomLeft,
        Placement::TopEnd => gpui::Anchor::BottomRight,
        Placement::Bottom => gpui::Anchor::TopCenter,
        Placement::BottomStart => gpui::Anchor::TopLeft,
        Placement::BottomEnd => gpui::Anchor::TopRight,
        Placement::Left => gpui::Anchor::RightCenter,
        Placement::LeftStart => gpui::Anchor::TopRight,
        Placement::LeftEnd => gpui::Anchor::BottomRight,
        Placement::Right => gpui::Anchor::LeftCenter,
        Placement::RightStart => gpui::Anchor::TopLeft,
        Placement::RightEnd => gpui::Anchor::BottomLeft,
    }
}

impl Popover {
    /// Creates `Popover` initialized from the supplied trigger
    pub fn new(trigger: impl IntoElement) -> Self {
        Self {
            trigger: trigger.into_any_element(),
            content: PopoverContent::Plain(Arc::new(|_, _| {
                div().child("Popover Content").into_any_element()
            })),
            placement: Placement::Bottom,
            offset: px(8.0),
            close_on_click_outside: true,
            close_on_escape: true,
            trigger_id: None,
            content_padding: Some(px(16.0)),
            open_on_hover: false,
            capture_focus_before_mouse_down: false,
            tab_into_content: false,
        }
    }

    /// Sets the rendered content element or text for this component
    pub fn content<F, E>(mut self, f: F) -> Self
    where
        F: Fn(&mut Window, &mut Context<PopoverView>) -> E + 'static,
        E: IntoElement,
    {
        self.content =
            PopoverContent::Plain(Arc::new(move |window, cx| f(window, cx).into_any_element()));
        self
    }

    pub(crate) fn content_with_return_focus<F, E>(mut self, f: F) -> Self
    where
        F: Fn(Option<WeakFocusHandle>, &mut Window, &mut Context<PopoverView>) -> E + 'static,
        E: IntoElement,
    {
        self.content = PopoverContent::WithReturnFocus(Arc::new(move |target, window, cx| {
            f(target, window, cx).into_any_element()
        }));
        self
    }

    /// Selects the popup, label, or overlay placement
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Sets the pixel offset used when positioning the component
    pub fn offset(mut self, offset: impl Into<Pixels>) -> Self {
        self.offset = offset.into();
        self
    }

    /// Applies the predefined offset lg sizing preset
    pub fn offset_lg(self) -> Self {
        self.offset(px(20.0))
    }

    /// Toggles whether the popup closes when click outside occurs
    pub fn close_on_click_outside(mut self, c: bool) -> Self {
        self.close_on_click_outside = c;
        self
    }

    /// Toggles whether the popup closes when escape occurs
    pub fn close_on_escape(mut self, c: bool) -> Self {
        self.close_on_escape = c;
        self
    }
    /// Captures the pre-click focus so composite menu commands return to their prior editor
    pub(crate) fn capture_focus_before_mouse_down(mut self) -> Self {
        self.capture_focus_before_mouse_down = true;
        self
    }

    // Composite previews may live after unrelated controls in portal order.
    pub(crate) fn tab_into_content(mut self) -> Self {
        self.tab_into_content = true;
        self
    }

    /// Removes the shared content padding so composite popup bodies can own their spacing
    pub fn flush_content(mut self) -> Self {
        self.content_padding = None;
        self
    }

    /// Overrides the shared content padding applied around plain popover bodies
    pub fn content_padding(mut self, padding: impl Into<Pixels>) -> Self {
        self.content_padding = Some(padding.into());
        self
    }

    /// Opens the popover when the pointer hovers the trigger. Click behavior remains available
    pub fn open_on_hover(mut self, open: bool) -> Self {
        self.open_on_hover = open;
        self
    }

    /// Registers GPUI key bindings required for keyboard interaction
    pub fn register_key_bindings(cx: &mut App) {
        cx.bind_keys([KeyBinding::new("escape", PopoverClose, None)]);
    }

    /// Assigns a stable element id used by GPUI state, hit testing, and automated interaction tests
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.trigger_id = Some(ElementId::from(id.into()));
        self
    }
}

impl RenderOnce for Popover {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let placement = self.placement;
        let offset = self.offset;
        let close_on_click_outside = self.close_on_click_outside;
        let close_on_escape = self.close_on_escape;
        let content_padding = self.content_padding;
        let open_on_hover = self.open_on_hover;
        let capture_focus_before_mouse_down = self.capture_focus_before_mouse_down;
        let content = self.content.clone();
        let trigger_id = self.trigger_id.unwrap_or_else(|| {
            stable_unique_id("popover-trigger", "popover-trigger", _window, _cx).into()
        });
        let popover_id = match &trigger_id {
            ElementId::Name(name) => name.clone(),
            _ => SharedString::from(format!("popover-{:?}", trigger_id)),
        };

        let bounds_cell = Rc::new(Cell::new(None));
        let hover_bounds_cell = bounds_cell.clone();
        let click_bounds_cell = bounds_cell.clone();
        let hover_content = content.clone();
        let hover_popover_id = popover_id.clone();
        let click_popover_id = popover_id.clone();
        let keyboard_bounds_cell = bounds_cell.clone();
        let keyboard_content = content.clone();
        let keyboard_popover_id = popover_id.clone();
        let escape_popover_id = popover_id.clone();
        // Frame-owned state releases the popup even when its view is retained elsewhere
        let anchor = _window.with_global_id(trigger_id.clone(), |global_id, window| {
            window.with_element_state::<gpui::Entity<PopoverAnchor>, _>(global_id, |previous, _| {
                let state = previous.unwrap_or_else(|| {
                    _cx.new(|cx| {
                        cx.on_release(|anchor: &mut PopoverAnchor, cx| {
                            if let Some(view) = anchor.view.as_ref().and_then(|view| view.upgrade())
                            {
                                let id = view.read(cx).id.clone();
                                if cx.try_global::<liora_core::ActivePopover>().is_some_and(
                                    |active| {
                                        active.0.iter().any(|entry| {
                                            entry.id == id
                                                && entry.view.entity_id() == view.entity_id()
                                        })
                                    },
                                ) {
                                    clear_popover(&id, cx);
                                }
                            }
                        })
                        .detach();
                        PopoverAnchor {
                            view: None,
                            pointer_focus: None,
                        }
                    })
                });
                (state.clone(), state)
            })
        });
        let hover_anchor = anchor.clone();
        let click_anchor = anchor.clone();
        let keyboard_anchor = anchor.clone();
        let restore_subscription = _window.with_global_id(trigger_id.clone(), |global_id, window| {
            window.with_element_state::<Rc<RefCell<Option<(gpui::EntityId, gpui::Subscription)>>>, _>(global_id, |previous, _| {
                let state = previous.unwrap_or_else(|| Rc::new(RefCell::new(None)));
                (state.clone(), state)
            })
        });
        let hover_restore_subscription = restore_subscription.clone();
        let click_restore_subscription = restore_subscription.clone();
        let keyboard_restore_subscription = restore_subscription.clone();

        div()
            .id(trigger_id)
            .when(self.tab_into_content, |s| {
                let anchor = anchor.clone();
                s.capture_key_down(move |event, window, cx| {
                    if !crate::window_frame::is_navigation_tab(&event.keystroke)
                        || event.keystroke.modifiers.shift
                    {
                        return;
                    }
                    // The portal is ordered after unrelated page controls. Enter
                    // through its own scope only while this anchor still owns it.
                    let Some(view) = anchor.read(cx).view.as_ref().and_then(|v| v.upgrade()) else {
                        return;
                    };
                    if !cx
                        .global::<liora_core::ActivePopover>()
                        .0
                        .iter()
                        .any(|entry| entry.view.entity_id() == view.entity_id())
                    {
                        return;
                    }
                    if let Some(scope) = view.read(cx).focus_scope.clone() {
                        let opener = window.focused(cx);
                        scope.focus(window, cx);
                        window.focus_next(cx);
                        if scope.contains_focused(window, cx) {
                            cx.stop_propagation();
                        } else if let Some(opener) = opener {
                            // Read-only previews leave Tab to the trigger's normal handler.
                            opener.focus(window, cx);
                            let close = view.read(cx).on_close.clone();
                            close(window, cx);
                        }
                    }
                })
            })
            .when(capture_focus_before_mouse_down, |s| {
                let anchor = anchor.clone();
                s.capture_any_mouse_down(move |event, window, cx| {
                    anchor.update(cx, |anchor, cx| {
                        anchor.pointer_focus = if event.button == MouseButton::Left {
                            window.focused(cx).map(|handle| handle.downgrade())
                        } else {
                            None
                        };
                    });
                })
            })
            .child(BoundsTracker {
                child: self.trigger,
                bounds: bounds_cell,
                anchor: Some(anchor),
            })
            .when(open_on_hover, |s| {
                s.on_hover(move |hovered, _window, cx| {
                    if *hovered {
                        open_popover_view(OpenPopoverRequest {
                            id: hover_popover_id.clone(),
                            anchor_bounds: hover_bounds_cell.get(),
                            content: hover_content.clone(),
                            placement,
                            offset,
                            close_on_click_outside,
                            close_on_escape,
                            content_padding,
                            close_on_hover_outside: true,
                            return_focus: None,
                            cx,
                            window: _window,
                            restore_subscription: hover_restore_subscription.clone(),
                            anchor: Some(hover_anchor.clone()),
                        });
                    }
                })
            })
            .on_click(move |event, _window, cx| {
                let pointer_focus = if capture_focus_before_mouse_down {
                    click_anchor.update(cx, |anchor, _| anchor.pointer_focus.take())
                } else {
                    None
                };
                if is_popover_active(&click_popover_id, cx) {
                    clear_popover(&click_popover_id, cx);
                    return;
                }
                let return_focus = if capture_focus_before_mouse_down
                    && matches!(event, gpui::ClickEvent::Mouse(_))
                {
                    pointer_focus
                } else {
                    _window.focused(cx).map(|handle| handle.downgrade())
                };

                open_popover_view(OpenPopoverRequest {
                    id: click_popover_id.clone(),
                    anchor_bounds: click_bounds_cell.get(),
                    content: content.clone(),
                    placement,
                    offset,
                    close_on_click_outside,
                    close_on_escape,
                    content_padding,
                    close_on_hover_outside: false,
                    return_focus,
                    restore_subscription: click_restore_subscription.clone(),
                    anchor: Some(click_anchor.clone()),
                    window: _window,
                    cx,
                });
            })
            .on_action(move |activation: &ButtonKeyboardActivate, window, cx| {
                if capture_focus_before_mouse_down {
                    keyboard_anchor.update(cx, |anchor, _| anchor.pointer_focus = None);
                }
                if is_popover_active(&keyboard_popover_id, cx) {
                    clear_popover(&keyboard_popover_id, cx);
                    return;
                }
                open_popover_view(OpenPopoverRequest {
                    id: keyboard_popover_id.clone(),
                    anchor_bounds: keyboard_bounds_cell.get(),
                    content: keyboard_content.clone(),
                    placement,
                    offset,
                    close_on_click_outside,
                    close_on_escape,
                    content_padding,
                    close_on_hover_outside: false,
                    return_focus: Some(activation.origin.downgrade()),
                    restore_subscription: keyboard_restore_subscription.clone(),
                    anchor: Some(keyboard_anchor.clone()),
                    window,
                    cx,
                });
            })
            .on_action(move |_: &PopoverClose, window, cx| {
                let view = cx
                    .global::<liora_core::ActivePopover>()
                    .0
                    .iter()
                    .find(|entry| entry.id == escape_popover_id)
                    .and_then(|entry| entry.view.clone().downcast::<PopoverView>().ok());
                let Some(view) = view else {
                    cx.propagate();
                    return;
                };
                let view = view.read(cx);
                if view.close_on_escape {
                    let on_close = view.on_close.clone();
                    on_close(window, cx);
                }
            })
    }
}

struct OpenPopoverRequest<'a> {
    id: SharedString,
    anchor_bounds: Option<Bounds<Pixels>>,
    content: PopoverContent,
    placement: Placement,
    offset: Pixels,
    close_on_click_outside: bool,
    close_on_escape: bool,
    content_padding: Option<Pixels>,
    close_on_hover_outside: bool,
    window: &'a mut Window,
    return_focus: Option<WeakFocusHandle>,
    restore_subscription: Rc<RefCell<Option<(gpui::EntityId, gpui::Subscription)>>>,
    anchor: Option<gpui::Entity<PopoverAnchor>>,
    cx: &'a mut App,
}

fn open_popover_view(request: OpenPopoverRequest<'_>) {
    let Some(anchor_bounds) = request.anchor_bounds else {
        return;
    };

    let content = request.content;
    let popover_id_for_close = request.id.clone();
    let popover_id_for_view = request.id.clone();
    let id = request.id.clone();
    let window_handle = request.window.window_handle();
    let target = request.return_focus;
    let restore_subscription = request.restore_subscription.clone();
    let focus_scope = request.cx.focus_handle();
    let view = request.cx.new(|cx| {
        let view_id = cx.entity_id();
        let mut view = PopoverView::with_hover_close(
            content,
            anchor_bounds,
            request.placement,
            request.offset,
            request.close_on_click_outside,
            request.close_on_escape,
            popover_id_for_view,
            request.content_padding,
            request.close_on_hover_outside,
            move |_window, cx| {
                if cx
                    .global::<liora_core::ActivePopover>()
                    .0
                    .iter()
                    .any(|entry| {
                        entry.id == popover_id_for_close && entry.view.entity_id() == view_id
                    })
                {
                    clear_popover(&popover_id_for_close, cx);
                }
            },
        );
        view.return_focus = target.clone();
        view.focus_scope = Some(focus_scope.clone());
        if request.close_on_hover_outside && request.close_on_escape {
            // Hover leaves focus outside the popup, so focused-node actions cannot dismiss it
            view.hover_escape_subscription = Some(cx.observe_keystrokes(
                move |view: &mut PopoverView, event, window, cx| {
                    if window.window_handle() == window_handle
                        && event.keystroke.key == "escape"
                        && !event.keystroke.modifiers.modified()
                    {
                        (view.on_close.clone())(window, cx);
                    }
                },
            ));
        }
        view
    });
    let view_id = view.entity_id();
    if let Some(anchor) = request.anchor {
        anchor.update(request.cx, |anchor, _| anchor.view = Some(view.downgrade()));
    }
    if let Some(target) = target {
        let slot = Rc::downgrade(&restore_subscription);
        let subscription = request
            .cx
            .observe_global::<liora_core::ActivePopover>(move |cx| {
                if let Some(entry) = cx
                    .global::<liora_core::ActivePopover>()
                    .0
                    .iter()
                    .find(|entry| entry.id == id)
                {
                    if entry.view.entity_id() == view_id {
                        return;
                    }
                } else if let Some(target) = target.upgrade() {
                    let _ = window_handle.update(cx, |_, window, cx| {
                        if focus_scope.contains_focused(window, cx) {
                            target.focus(window, cx);
                        }
                    });
                }
                if let Some(slot) = slot.upgrade() {
                    cx.defer(move |_| {
                        let mut slot = slot.borrow_mut();
                        if slot.as_ref().is_some_and(|(id, _)| *id == view_id) {
                            slot.take();
                        }
                    });
                }
            });
        *restore_subscription.borrow_mut() = Some((view_id, subscription));
    }
    set_active_popover_in_window(request.id, view.into(), Some(window_handle), request.cx);
}

fn hover_popover_contains(
    anchor: Bounds<Pixels>,
    card: Bounds<Pixels>,
    position: gpui::Point<Pixels>,
) -> bool {
    if anchor.contains(&position) || card.contains(&position) {
        return true;
    }
    // A wide card can span several adjacent triggers. Bridge only the gap
    // between facing edges, leaving the rest of the trigger row available.
    let span = anchor.union(&card);
    let between = |p, a, b| a <= p && p <= b;
    let vertical_gap = between(position.y, anchor.bottom(), card.top())
        || between(position.y, card.bottom(), anchor.top());
    let horizontal_gap = between(position.x, anchor.right(), card.left())
        || between(position.x, card.right(), anchor.left());
    (vertical_gap || horizontal_gap) && span.inset(px(-12.)).contains(&position)
}

impl IntoElement for Popover {
    type Element = Component<Self>;
    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

struct PopoverAnchor {
    view: Option<gpui::WeakEntity<PopoverView>>,
    // Keep the pre-press editor across a render between native mouse down and click
    pointer_focus: Option<WeakFocusHandle>,
}

struct BoundsTracker {
    child: AnyElement,
    bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    anchor: Option<gpui::Entity<PopoverAnchor>>,
}

impl gpui::Element for BoundsTracker {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _id2: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _id2: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _rl: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> () {
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _id2: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _rl: &mut (),
        _ps: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.bounds.set(Some(bounds));
        if let Some(view) = self
            .anchor
            .as_ref()
            .and_then(|anchor| anchor.read(cx).view.as_ref())
            .and_then(|view| view.upgrade())
            && view.read(cx).anchor_bounds != bounds
        {
            window.defer(cx, move |_, cx| {
                view.update(cx, |view, cx| {
                    view.anchor_bounds = bounds;
                    cx.notify();
                });
            });
        }
        self.child.paint(window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn menu_bar_focuses_its_trigger_for_escape_and_keyboard_activation()
    -> Result<(), Box<dyn std::error::Error>> {
        use crate::{Menu, MenuBar, MenuItem};
        use gpui::{Context, Focusable, MouseButton, Render, VisualTestContext};
        use std::{
            cell::{Cell, RefCell},
            rc::Rc,
        };

        fn origin_id(
            origin: &RefCell<Option<SharedString>>,
        ) -> Result<SharedString, Box<dyn std::error::Error>> {
            origin
                .borrow()
                .clone()
                .ok_or_else(|| std::io::Error::other("popover origin was not recorded").into())
        }

        struct FocusWindow {
            input: gpui::Entity<crate::Input>,
            bar: MenuBar,
        }
        impl Render for FocusWindow {
            fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                liora_core::render_active_popover_in_window(window, cx);
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .items_start()
                    .on_key_down(|event, window, cx| {
                        if event.keystroke.key == "tab" && !event.keystroke.modifiers.control {
                            if event.keystroke.modifiers.shift {
                                window.focus_prev(cx);
                            } else {
                                window.focus_next(cx);
                            }
                            window.prevent_default();
                            cx.stop_propagation();
                        }
                    })
                    .child(
                        div()
                            .w(px(200.0))
                            .debug_selector(|| "menu-focus-input".into())
                            .child(self.input.clone()),
                    )
                    .child(
                        div()
                            .flex()
                            .debug_selector(|| "menu-focus-bar".into())
                            .child(self.bar.clone()),
                    )
                    .child(crate::PortalLayer)
            }
        }
        fn press(
            window: &mut VisualTestContext,
            key: &str,
        ) -> Result<(), Box<dyn std::error::Error>> {
            window.update(|window, cx| window.run_next_frame_callbacks(cx));
            window.simulate_keystrokes(key);
            window.update(|window, cx| {
                let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os)?;
                window.dispatch_event(
                    gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                    cx,
                );
                Ok(())
            })
        }

        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let input = app.new(|cx| crate::Input::new("icon", cx));
        let origin = Rc::new(RefCell::new(None::<SharedString>));
        let selected = Rc::new(Cell::new(0));
        let replacement = app.new(|_| gpui::EmptyView);
        let replacement_id = replacement.entity_id();
        let callback_input = input.clone();
        let callback_origin = origin.clone();
        let callback_errors = Rc::new(RefCell::new(None::<String>));
        let callback_errors_on_select = callback_errors.clone();
        let callback_selected = selected.clone();
        let bar = MenuBar::new([Menu::new("File").item(MenuItem::new("leaf", "Leaf"))]).on_select(
            move |_, item, window, cx| {
                if item.id == "leaf" {
                    assert!(callback_input.read(cx).focus_handle(cx).is_focused(window));
                    window.dispatch_action(Box::new(crate::input::SelectAll), cx);
                }
                let Some(id) = callback_origin.borrow().clone() else {
                    *callback_errors_on_select.borrow_mut() =
                        Some("popover origin was not recorded before selection".into());
                    return;
                };
                assert!(!liora_core::is_popover_active(&id, cx));
                liora_core::set_active_popover(id, replacement.clone().into(), cx);
                callback_selected.set(callback_selected.get() + 1);
            },
        );
        let view_input = input.clone();
        let handle = app.add_window(move |_, _| FocusWindow {
            input: view_input,
            bar,
        });
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.draw(cx));
        let input_bounds = window
            .debug_bounds("menu-focus-input")
            .ok_or_else(|| std::io::Error::other("menu focus input did not render"))?;
        window.simulate_click(input_bounds.center(), gpui::Modifiers::none());
        window.update(|window, cx| assert!(input.read(cx).focus_handle(cx).is_focused(window)));
        let initial_range = window.update(|_, cx| input.read(cx).selected_range());
        let bar = window
            .debug_bounds("menu-focus-bar")
            .ok_or_else(|| std::io::Error::other("menu focus bar did not render"))?;
        window.simulate_mouse_down(bar.center(), MouseButton::Left, gpui::Modifiers::none());
        handle.update(&mut app, |_, _, cx| cx.notify())?;
        window.update(|window, cx| window.draw(cx));
        window.simulate_mouse_up(bar.center(), MouseButton::Left, gpui::Modifiers::none());
        window.update(|window, cx| {
            let entries = &cx.global::<liora_core::ActivePopover>().0;
            assert_eq!(entries.len(), 1);
            *origin.borrow_mut() = Some(entries[0].id.clone());
            window.draw(cx);
        });
        press(&mut window, "escape")?;
        window.update(|window, cx| {
            assert!(cx.global::<liora_core::ActivePopover>().0.is_empty());
            assert_eq!(input.read(cx).value().as_ref(), "icon");
            assert_eq!(input.read(cx).selected_range(), initial_range);
            assert!(input.read(cx).focus_handle(cx).is_focused(window));
        });
        press(&mut window, "tab")?;
        let trigger_focus = window.update(|window, cx| {
            window
                .focused(cx)
                .ok_or_else(|| std::io::Error::other("menu trigger did not receive focus"))
        })?;
        let expected_origin = origin_id(&origin)?;
        for key in ["enter", "space"] {
            press(&mut window, key)?;
            window.update(|window, cx| {
                assert!(liora_core::is_popover_active(&expected_origin, cx));
                window.draw(cx);
            });
            press(&mut window, "escape")?;
            window.update(|window, cx| {
                assert!(cx.global::<liora_core::ActivePopover>().0.is_empty());
                assert!(trigger_focus.is_focused(window));
                assert_eq!(input.read(cx).value().as_ref(), "icon");
                assert_eq!(input.read(cx).selected_range(), initial_range);
            });
            assert_eq!(selected.get(), 0);
        }
        for (button, key) in [(MouseButton::Left, "enter"), (MouseButton::Right, "space")] {
            window.update(|window, cx| {
                let input_focus = input.read(cx).focus_handle(cx);
                window.focus(&input_focus, cx);
            });
            window.simulate_mouse_down(bar.center(), button, gpui::Modifiers::none());
            handle.update(&mut app, |_, _, cx| cx.notify())?;
            window.update(|window, cx| window.draw(cx));
            let release = if button == MouseButton::Left {
                input_bounds.center()
            } else {
                bar.center()
            };
            window.simulate_mouse_up(release, button, gpui::Modifiers::none());
            window.update(|window, cx| {
                assert!(cx.global::<liora_core::ActivePopover>().0.is_empty());
                window.focus(&trigger_focus, cx);
            });
            press(&mut window, key)?;
            window.update(|window, cx| {
                assert!(liora_core::is_popover_active(&expected_origin, cx));
                window.draw(cx);
            });
            press(&mut window, "escape")?;
            window.update(|window, cx| {
                assert!(cx.global::<liora_core::ActivePopover>().0.is_empty());
                assert!(trigger_focus.is_focused(window));
                assert_eq!(input.read(cx).value().as_ref(), "icon");
                assert_eq!(input.read(cx).selected_range(), initial_range);
            });
        }
        window.update(|window, cx| {
            let input_focus = input.read(cx).focus_handle(cx);
            window.focus(&input_focus, cx);
        });
        window.simulate_mouse_down(bar.center(), MouseButton::Left, gpui::Modifiers::none());
        handle.update(&mut app, |_, _, cx| cx.notify())?;
        window.update(|window, cx| window.draw(cx));
        window.simulate_mouse_up(bar.center(), MouseButton::Left, gpui::Modifiers::none());
        window.update(|window, cx| window.draw(cx));
        let row = window.update(|_, cx| {
            let entry = cx
                .global::<liora_core::ActivePopover>()
                .0
                .first()
                .ok_or_else(|| std::io::Error::other("popover did not open"))?;
            let view =
                entry.view.clone().downcast::<PopoverView>().map_err(|_| {
                    std::io::Error::other("active popover view had an unexpected type")
                })?;
            view.read(cx)
                .content_bounds
                .get()
                .ok_or_else(|| std::io::Error::other("popover content was not laid out"))
        })?;
        window.update(|_, cx| assert!(input.read(cx).selected_range().is_empty()));
        window.simulate_click(row.center(), gpui::Modifiers::none());
        let expected_origin = origin_id(&origin)?;
        window.update(|window, cx| {
            let entries = &cx.global::<liora_core::ActivePopover>().0;
            assert_eq!(entries.len(), 1);
            assert_eq!(&entries[0].id, &expected_origin);
            assert_eq!(entries[0].view.entity_id(), replacement_id);
            assert_eq!(input.read(cx).value().as_ref(), "icon");
            assert_eq!(input.read(cx).selected_range(), 0..4);
            assert!(input.read(cx).focus_handle(cx).is_focused(window));
        });
        assert_eq!(selected.get(), 1);
        if let Some(error) = callback_errors.borrow_mut().take() {
            return Err(std::io::Error::other(error).into());
        }
        app.quit();
        Ok(())
    }

    #[test]
    fn popover_offset_lg_sets_demo_offset() {
        assert_eq!(Popover::new("trigger").offset_lg().offset, px(20.0));
    }

    #[test]
    fn popover_padding_builders_track_plain_and_composite_modes() {
        assert_eq!(Popover::new("trigger").content_padding, Some(px(16.0)));
        assert_eq!(
            Popover::new("trigger").flush_content().content_padding,
            None
        );
        assert_eq!(
            Popover::new("trigger")
                .content_padding(px(8.0))
                .content_padding,
            Some(px(8.0))
        );
    }

    #[test]
    fn popover_hover_builder_preserves_click_default() {
        assert!(!Popover::new("trigger").open_on_hover);
        assert!(Popover::new("trigger").open_on_hover(true).open_on_hover);
    }

    #[test]
    fn hover_safe_bounds_keeps_trigger_to_card_transition_open() {
        let anchor = Bounds {
            origin: point(px(20.0), px(20.0)),
            size: gpui::size(px(80.0), px(24.0)),
        };
        let content = Bounds {
            origin: point(px(20.0), px(52.0)),
            size: gpui::size(px(160.0), px(72.0)),
        };
        let safe = |x, y| hover_popover_contains(anchor, content, point(px(x), px(y)));
        assert!(safe(40., 44.));
        assert!(safe(40., 70.));
        assert!(!safe(260., 180.));
        assert!(!safe(120., 32.), "adjacent button is outside the gap");
        // A sideways preview leaves the next row's trigger available too.
        let right = Bounds::new(point(px(108.), px(20.)), gpui::size(px(120.), px(160.)));
        assert!(hover_popover_contains(
            anchor,
            right,
            point(px(104.), px(56.))
        ));
        assert!(!hover_popover_contains(
            anchor,
            right,
            point(px(60.), px(70.))
        ));
    }

    #[test]
    fn centered_placements_anchor_content_by_center_edges() {
        assert_eq!(
            popover_anchor_corner(Placement::Top),
            gpui::Anchor::BottomCenter
        );
        assert_eq!(
            popover_anchor_corner(Placement::Bottom),
            gpui::Anchor::TopCenter
        );
        assert_eq!(
            popover_anchor_corner(Placement::Left),
            gpui::Anchor::RightCenter
        );
        assert_eq!(
            popover_anchor_corner(Placement::Right),
            gpui::Anchor::LeftCenter
        );
    }

    struct OffsetSurface;

    impl Render for OffsetSurface {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            liora_core::render_active_popover_in_window(window, cx);
            div()
                .size_full()
                .child(
                    Popover::new(crate::Button::new("Open").id("offset-trigger"))
                        .id("offset-popover")
                        .placement(Placement::Bottom)
                        .offset(px(20.0))
                        .content(|_, _| div().w(px(140.0)).h(px(48.0)).child("Offset content")),
                )
                .child(crate::PortalLayer)
        }
    }

    #[test]
    fn public_offset_positions_popup_from_trigger_with_requested_gap()
    -> Result<(), Box<dyn std::error::Error>> {
        use gpui::{TestAppContext, VisualTestContext};

        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let handle = app.open_window(gpui::size(px(600.0), px(400.0)), |_, _| OffsetSurface);
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.draw(cx));
        let trigger = window
            .debug_bounds("offset-trigger")
            .ok_or_else(|| std::io::Error::other("offset trigger has no painted bounds"))?;

        window.simulate_click(trigger.center(), gpui::Modifiers::none());
        window.update(|window, cx| window.draw(cx));
        let popup = window
            .debug_bounds("liora-popover-content")
            .ok_or_else(|| std::io::Error::other("offset popup has no painted bounds"))?;
        assert_eq!(popup.top() - trigger.bottom(), px(20.0));
        assert_eq!(popup.center().x, trigger.center().x);
        app.quit();
        Ok(())
    }

    struct PopoverSurface;

    impl Render for PopoverSurface {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            liora_core::render_active_popover_in_window(window, cx);
            div().relative().size_full().child(crate::PortalLayer)
        }
    }

    #[test]
    fn stale_dispatched_close_does_not_clear_same_id_replacement()
    -> Result<(), Box<dyn std::error::Error>> {
        use crate::Button;

        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let handle = app.open_window(gpui::size(px(400.0), px(300.0)), |_, _| PopoverSurface);
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        let stale_close = std::rc::Rc::new(std::cell::RefCell::new(None));
        let old_content = PopoverContent::Plain(Arc::new(|_, _| div().into_any_element()));

        window.update(|window, cx| -> Result<(), Box<dyn std::error::Error>> {
            let anchor_bounds = Some(Bounds {
                origin: point(px(10.0), px(10.0)),
                size: gpui::size(px(80.0), px(24.0)),
            });
            open_popover_view(OpenPopoverRequest {
                id: "shared-popover".into(),
                anchor_bounds,
                content: old_content,
                placement: Placement::Bottom,
                offset: px(8.0),
                close_on_click_outside: true,
                close_on_escape: true,
                content_padding: None,
                close_on_hover_outside: false,
                return_focus: None,
                restore_subscription: Rc::new(RefCell::new(None)),
                anchor: None,
                window,
                cx,
            });
            let entry = cx
                .global::<liora_core::ActivePopover>()
                .0
                .first()
                .ok_or_else(|| std::io::Error::other("initial popover did not open"))?;
            let old_view = entry.view.clone().downcast::<PopoverView>().map_err(|_| {
                std::io::Error::other("initial popover view had an unexpected type")
            })?;
            *stale_close.borrow_mut() = Some(old_view.read(cx).on_close.clone());
            Ok(())
        })?;

        let stale_close_for_content = stale_close.clone();
        let clicked = std::rc::Rc::new(std::cell::Cell::new(false));
        let clicked_for_content = clicked.clone();
        let replacement_content = PopoverContent::Plain(Arc::new(move |_, _| {
            let stale_close_for_button = stale_close_for_content.clone();
            let clicked_for_button = clicked_for_content.clone();
            div()
                .debug_selector(|| "replacement-popover-content".into())
                .child(
                    Button::new("Invoke stale close").on_click(move |_, window, cx| {
                        clicked_for_button.set(true);
                        if let Some(close) = stale_close_for_button.borrow().as_ref() {
                            close(window, cx);
                        }
                    }),
                )
                .into_any_element()
        }));
        let replacement_id = window.update(|window, cx| {
            open_popover_view(OpenPopoverRequest {
                id: "shared-popover".into(),
                anchor_bounds: Some(Bounds {
                    origin: point(px(10.0), px(10.0)),
                    size: gpui::size(px(80.0), px(24.0)),
                }),
                content: replacement_content,
                placement: Placement::Bottom,
                offset: px(8.0),
                close_on_click_outside: true,
                close_on_escape: true,
                content_padding: None,
                close_on_hover_outside: false,
                return_focus: None,
                restore_subscription: Rc::new(RefCell::new(None)),
                anchor: None,
                window,
                cx,
            });
            cx.global::<liora_core::ActivePopover>()
                .0
                .first()
                .map(|entry| entry.view.entity_id())
                .ok_or_else(|| std::io::Error::other("replacement popover did not open"))
        })?;
        window.update(|window, cx| window.draw(cx));
        let close_button = window
            .debug_bounds("replacement-popover-content")
            .ok_or_else(|| std::io::Error::other("replacement action did not render"))?;
        window.simulate_click(close_button.center(), gpui::Modifiers::none());
        assert!(
            clicked.get(),
            "replacement Button callback did not receive the native click"
        );
        window.update(|window, cx| {
            let active = &cx.global::<liora_core::ActivePopover>().0;
            assert_eq!(
                active.len(),
                1,
                "stale dispatched close cleared replacement"
            );
            assert_eq!(active[0].view.entity_id(), replacement_id);
            window.draw(cx);
        });
        assert!(window.debug_bounds("replacement-popover-content").is_some());
        app.quit();
        Ok(())
    }
}

#[cfg(test)]
#[path = "popover_interaction_tests.rs"]
mod interaction_tests;
