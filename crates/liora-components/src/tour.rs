//! Tour module.
//!
//! This public module implements the Liora guided tour overlay component. It keeps the reusable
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

use crate::gpui_compat::element_id;
use crate::motion::{fade_in, pop_in};
use crate::{Anchor, Button};
use gpui::{
    AnyWindowHandle, App, Bounds, Context, Entity, FocusHandle, Focusable, KeyBinding, MouseButton,
    Pixels, Render, SharedString, WeakFocusHandle, Window, actions, div, point, prelude::*, px,
};
use liora_core::{ActiveModal, Config};
use liora_icons::Icon;
use liora_icons_lucide::IconName;
use std::sync::Arc;

actions!(
    tour,
    [
        #[doc = "Keyboard action that closes the active guided tour overlay."]
        TourClose
    ]
);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
/// Options that control tour placement behavior.
pub enum TourPlacement {
    /// Places the overlay above the anchor.
    Top,
    #[default]
    /// Places the overlay below the anchor.
    Bottom,
    /// Places the overlay to the left of the anchor.
    Left,
    /// Places the overlay to the right of the anchor.
    Right,
    /// Places the element at the center position.
    Center,
}

#[derive(Clone)]
/// Fluent native GPUI component for rendering Liora tour step.
pub struct TourStep {
    /// Primary heading or title text displayed by the component.
    pub title: SharedString,
    /// Supporting descriptive text shown near the primary label.
    pub description: SharedString,
    /// Element id targeted by a guided tour step.
    pub target: Option<SharedString>,
    /// Preferred placement relative to the trigger or anchor.
    pub placement: TourPlacement,
}

impl TourStep {
    /// Creates `TourStep` initialized from the supplied title, and description.
    pub fn new(title: impl Into<SharedString>, description: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            target: None,
            placement: TourPlacement::Bottom,
        }
    }

    /// Sets the target element id or navigation target.
    pub fn target(mut self, target: impl Into<SharedString>) -> Self {
        self.target = Some(target.into());
        self
    }

    /// Selects the popup, label, or overlay placement.
    pub fn placement(mut self, placement: TourPlacement) -> Self {
        self.placement = placement;
        self
    }
}

type ChangeCallback = dyn Fn(usize, &mut Window, &mut App) + 'static;
type CloseCallback = dyn Fn(&mut Window, &mut App) + 'static;

/// Fluent native GPUI component for rendering Liora tour.
pub struct Tour {
    id: SharedString,
    anchor: Option<Entity<Anchor>>,
    steps: Vec<TourStep>,
    active_index: usize,
    open: bool,
    show_mask: bool,
    show_progress: bool,
    close_on_click_outside: bool,
    close_on_escape: bool,
    card_width: Pixels,
    finish_text: SharedString,
    next_text: SharedString,
    previous_text: SharedString,
    on_change: Option<Arc<ChangeCallback>>,
    on_close: Option<Arc<CloseCallback>>,
    on_finish: Option<Arc<CloseCallback>>,
}

/// Fluent native GPUI component for rendering Liora tour view.
pub struct TourView {
    id: SharedString,
    focus_handle: FocusHandle,
    close_focus: FocusHandle,
    previous_focus: FocusHandle,
    primary_focus: FocusHandle,
    opener_focus: Option<(AnyWindowHandle, WeakFocusHandle)>,
    focus_requested: bool,
    _target_changes: Option<gpui::Subscription>,
    anchor: Option<Entity<Anchor>>,
    steps: Vec<TourStep>,
    active_index: usize,
    show_mask: bool,
    show_progress: bool,
    close_on_click_outside: bool,
    close_on_escape: bool,
    card_width: Pixels,
    finish_text: SharedString,
    next_text: SharedString,
    previous_text: SharedString,
    on_change: Option<Arc<ChangeCallback>>,
    on_close: Option<Arc<CloseCallback>>,
    on_finish: Option<Arc<CloseCallback>>,
}

impl Tour {
    /// Registers GPUI key bindings required for keyboard interaction.
    pub fn register_key_bindings(cx: &mut App) {
        cx.bind_keys([KeyBinding::new("escape", TourClose, None)]);
    }

    /// Creates `Tour` with default theme-driven styling and no optional callbacks attached.
    pub fn new(steps: Vec<TourStep>) -> Self {
        Self {
            id: liora_core::unique_id("tour"),
            anchor: None,
            steps,
            active_index: 0,
            open: true,
            show_mask: true,
            show_progress: true,
            close_on_click_outside: false,
            close_on_escape: true,
            card_width: px(360.0),
            finish_text: "Finish".into(),
            next_text: "Next".into(),
            previous_text: "Previous".into(),
            on_change: None,
            on_close: None,
            on_finish: None,
        }
    }

    /// Assigns a stable element id used by GPUI state, hit testing, and automated interaction tests.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = id.into();
        self
    }

    /// Resolves step target names against the painted AnchorTarget elements in this window.
    /// A hidden or removed target dismisses the tour. Without an anchor, names remain labels.
    pub fn anchor(mut self, anchor: Entity<Anchor>) -> Self {
        self.anchor = Some(anchor);
        self
    }

    /// Sets the current active index state.
    pub fn active_index(mut self, index: usize) -> Self {
        self.active_index = index;
        self
    }

    /// Sets the current open state.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Configures whether mask is visible in the rendered component.
    pub fn show_mask(mut self, show: bool) -> Self {
        self.show_mask = show;
        self
    }

    /// Configures whether progress is visible in the rendered component.
    pub fn show_progress(mut self, show: bool) -> Self {
        self.show_progress = show;
        self
    }

    /// Toggles whether the popup closes when click outside occurs.
    pub fn close_on_click_outside(mut self, close: bool) -> Self {
        self.close_on_click_outside = close;
        self
    }

    /// Toggles whether the popup closes when escape occurs.
    pub fn close_on_escape(mut self, close: bool) -> Self {
        self.close_on_escape = close;
        self
    }

    /// Sets the card width value used by the component.
    pub fn card_width(mut self, width: impl Into<Pixels>) -> Self {
        self.card_width = width.into();
        self
    }

    /// Sets the finish text value used by the component.
    pub fn finish_text(mut self, text: impl Into<SharedString>) -> Self {
        self.finish_text = text.into();
        self
    }

    /// Sets the next text value used by the component.
    pub fn next_text(mut self, text: impl Into<SharedString>) -> Self {
        self.next_text = text.into();
        self
    }

    /// Sets the previous text value used by the component.
    pub fn previous_text(mut self, text: impl Into<SharedString>) -> Self {
        self.previous_text = text.into();
        self
    }

    /// Registers a callback that runs when change occurs.
    pub fn on_change(mut self, cb: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Arc::new(cb));
        self
    }

    /// Registers a callback that runs when close occurs.
    pub fn on_close(mut self, cb: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Arc::new(cb));
        self
    }

    /// Registers a callback that runs when finish occurs.
    pub fn on_finish(mut self, cb: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_finish = Some(Arc::new(cb));
        self
    }

    /// Performs the step count operation used by this component.
    pub fn step_count(&self) -> usize {
        self.steps.len()
    }

    /// Returns the active carousel index after clamping it to available items.
    pub fn resolved_active_index(&self) -> Option<usize> {
        (!self.steps.is_empty()).then(|| self.active_index.min(self.steps.len() - 1))
    }

    /// Returns the carousel index reached by moving one item forward.
    pub fn next_index(&self) -> Option<usize> {
        self.resolved_active_index()
            .and_then(|idx| (idx + 1 < self.steps.len()).then_some(idx + 1))
    }

    /// Returns the previous step index, or `None` at the first step or for an empty tour.
    pub fn previous_index(&self) -> Option<usize> {
        self.resolved_active_index()
            .and_then(|idx| idx.checked_sub(1))
    }

    /// Show the tour as a top-level modal overlay in the active window.
    ///
    /// This is the primary Tour API. It renders above the window through Liora's
    /// active modal layer instead of taking space in the normal page layout.
    pub fn show(self, cx: &mut App) {
        if !self.open || self.steps.is_empty() {
            return;
        }
        let owner_window = cx.active_window();
        let id = self.id;
        let id_for_view = id.clone();
        let view = cx.new(move |cx| TourView {
            id: id_for_view,
            focus_handle: cx.focus_handle(),
            close_focus: cx.focus_handle().tab_stop(true),
            previous_focus: cx.focus_handle().tab_stop(true),
            primary_focus: cx.focus_handle().tab_stop(true),
            opener_focus: None,
            focus_requested: false,
            _target_changes: self
                .anchor
                .as_ref()
                .map(|anchor| cx.observe(anchor, |_, _, cx| cx.notify())),
            anchor: self.anchor,
            steps: self.steps,
            active_index: self.active_index,
            show_mask: self.show_mask,
            show_progress: self.show_progress,
            close_on_click_outside: self.close_on_click_outside,
            close_on_escape: self.close_on_escape,
            card_width: self.card_width,
            finish_text: self.finish_text,
            next_text: self.next_text,
            previous_text: self.previous_text,
            on_change: self.on_change,
            on_close: self.on_close,
            on_finish: self.on_finish,
        });
        liora_core::set_active_modal_in_window(id, view.into(), owner_window, cx);
        cx.refresh_windows();
    }

    /// Performs the close operation used by this component.
    pub fn close(cx: &mut App) {
        liora_core::clear_active_modal(cx);
    }

    /// Performs the close id operation used by this component.
    pub fn close_id(id: impl Into<SharedString>, cx: &mut App) {
        liora_core::clear_modal(&id.into(), cx);
    }
}

fn active_tour_for_window(cx: &App, window: AnyWindowHandle) -> Option<gpui::AnyView> {
    cx.try_global::<ActiveModal>()?
        .0
        .iter()
        .rev()
        .find(|entry| {
            liora_core::active_modal_owner(&entry.id, cx).is_none_or(|owner| owner == window)
        })
        .map(|entry| entry.view.clone())
}

impl Focusable for TourView {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl TourView {
    fn resolved_active_index(&self) -> Option<usize> {
        (!self.steps.is_empty()).then(|| self.active_index.min(self.steps.len() - 1))
    }

    fn navigate(
        &mut self,
        event: &gpui::KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !crate::window_frame::is_navigation_tab(&event.keystroke)
            || !active_tour_for_window(cx, window.window_handle())
                .is_some_and(|view| view.entity_id() == cx.entity_id())
        {
            return;
        }
        // Tour has a fixed action order. Skip Previous on step one and wrap before
        // GPUI can hand focus to another modal or the page behind the mask.
        let reverse = event.keystroke.modifiers.shift;
        let has_previous = self.resolved_active_index().is_some_and(|index| index > 0);
        let next = if self.previous_focus.is_focused(window) {
            if reverse {
                &self.close_focus
            } else {
                &self.primary_focus
            }
        } else if self.close_focus.is_focused(window) {
            if has_previous && !reverse {
                &self.previous_focus
            } else {
                &self.primary_focus
            }
        } else if self.primary_focus.is_focused(window) {
            if has_previous && reverse {
                &self.previous_focus
            } else {
                &self.close_focus
            }
        } else if reverse {
            &self.primary_focus
        } else {
            &self.close_focus
        };
        window.focus(next, cx);
        cx.stop_propagation();
    }

    fn set_active_index(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(max_index) = self.steps.len().checked_sub(1) else {
            self.close(window, cx);
            return;
        };
        // Previous becomes disabled on the first step. Keep focus inside the modal
        // before GPUI discards the outgoing button's focus handle.
        if index == 0 && self.previous_focus.is_focused(window) {
            window.focus(&self.primary_focus, cx);
        }
        self.active_index = index.min(max_index);
        if let Some(callback) = self.on_change.clone() {
            callback(self.active_index, window, cx);
        }
        cx.notify();
    }

    fn dismiss(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        callback: Option<Arc<CloseCallback>>,
    ) {
        let window_handle = window.window_handle();
        let Some(active) = active_tour_for_window(cx, window_handle) else {
            return;
        };
        if active.entity_id() != cx.entity_id() {
            return;
        }
        let restore = self
            .opener_focus
            .as_ref()
            .filter(|(owner, _)| *owner == window_handle)
            .and_then(|(_, opener)| {
                self.focus_handle
                    .contains_focused(window, cx)
                    .then(|| opener.clone().upgrade())
                    .flatten()
            });
        if let Some(callback) = callback {
            callback(window, cx);
        }
        let restore = restore.filter(|_| self.focus_handle.contains_focused(window, cx));
        // A close handler may have installed another tour under the same public ID.
        if !cx
            .global::<ActiveModal>()
            .0
            .iter()
            .any(|entry| entry.view.entity_id() == cx.entity_id())
        {
            return;
        }
        liora_core::clear_modal(&self.id, cx);
        if let Some(opener) = restore {
            window.focus(&opener, cx);
        }
        cx.refresh_windows();
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.dismiss(window, cx, self.on_close.clone());
    }

    fn finish(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.dismiss(window, cx, self.on_finish.clone());
    }
}

impl Render for TourView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let window_handle = window.window_handle();
        let view_id = cx.entity_id();
        if !self.focus_requested
            && active_tour_for_window(cx, window_handle)
                .is_some_and(|modal| modal.entity_id() == view_id)
        {
            self.focus_requested = true;
            let view = cx.weak_entity();
            window.defer(cx, move |window, cx| {
                if active_tour_for_window(cx, window_handle)
                    .is_some_and(|modal| modal.entity_id() == view_id)
                    && let Some(view) = view.upgrade()
                {
                    view.update(cx, |tour, cx| {
                        tour.opener_focus = window
                            .focused(cx)
                            .map(|focus| (window_handle, focus.downgrade()));
                        window.focus(&tour.focus_handle, cx);
                    });
                }
            });
        }
        let focus_handle = self.focus_handle.clone();
        let theme = cx.global::<Config>().theme.clone();
        let Some(active_index) = self.resolved_active_index() else {
            return div().into_any_element();
        };
        let step = self.steps[active_index].clone();
        let target = if let (Some(anchor), Some(name)) = (&self.anchor, &step.target) {
            let Some(bounds) = anchor.read(cx).visible_target(name, window, cx) else {
                // The portal renders before paint. A newly mounted target may register later
                // in this frame, so recheck both the step and the lease after paint.
                let view = cx.weak_entity();
                let name = name.clone();
                let previous_focus = window
                    .focused(cx)
                    .filter(|handle| focus_handle.contains(handle, window));
                window.defer(cx, move |window, cx| {
                    let _ = view.update(cx, |tour, cx| {
                        if tour.resolved_active_index() == Some(active_index)
                            && tour.anchor.as_ref().is_some_and(|anchor| {
                                anchor.read(cx).visible_target(&name, window, cx).is_none()
                            })
                        {
                            // The removed card no longer has a dispatch subtree. Recover its
                            // scope only if focus has not moved to a different control.
                            if previous_focus.is_some()
                                && window.focused(cx) == previous_focus
                                && active_tour_for_window(cx, window_handle)
                                    .is_some_and(|modal| modal.entity_id() == view_id)
                            {
                                window.focus(&tour.focus_handle, cx);
                            }
                            tour.close(window, cx);
                        }
                    });
                });
                return div().track_focus(&focus_handle).into_any_element();
            };
            Some(bounds)
        } else {
            None
        };
        let accessible_name = step.title.clone();
        let total = self.steps.len();
        let is_first = active_index == 0;
        let is_last = active_index + 1 == total;
        let entity = cx.entity().clone();
        let close_entity = entity.clone();
        let prev_entity = entity.clone();
        let primary_entity = entity.clone();
        let placement = step.placement;
        let id = self.id.clone();
        let close_on_click_outside = self.close_on_click_outside;
        let close_on_escape = self.close_on_escape;

        let card = div()
            .id(element_id(format!("{id}-card")))
            .debug_selector(|| "tour-card".to_string())
            .rounded_lg()
            .border_1()
            .border_color(theme.neutral.border)
            .bg(theme.neutral.card)
            .shadow_md()
            .p_4()
            .w(self
                .card_width
                .min((window.viewport_size().width - px(16.)).max(px(0.))))
            .cursor_default()
            .flex()
            .flex_col()
            .gap_3()
            .on_mouse_move(|_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .flex()
                    .items_start()
                    .justify_between()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(theme.neutral.text_1)
                                    .child(step.title),
                            )
                            .when_some(step.target.filter(|_| target.is_none()), |s, target| {
                                s.child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.primary.base)
                                        .child(format!("Target: {target}")),
                                )
                            }),
                    )
                    .child(
                        div()
                            .id(element_id(format!("{id}-close")))
                            .debug_selector(|| "tour-close".to_string())
                            .role(gpui::Role::Button)
                            .aria_label("Close tour")
                            .track_focus(&self.close_focus)
                            .tab_index(0)
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(24.))
                            .rounded_md()
                            .border_2()
                            .border_color(gpui::transparent_black())
                            .focus_visible(move |style| style.border_color(theme.primary.base))
                            .hover(move |style| style.bg(theme.neutral.hover))
                            .active(move |style| style.bg(theme.neutral.border))
                            .cursor_pointer()
                            .child(
                                Icon::new(IconName::X)
                                    .size(px(16.0))
                                    .color(theme.neutral.icon),
                            )
                            // A press can still be cancelled by dragging away from the close icon.
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .on_key_down(|event, _, cx| {
                                if !event.keystroke.modifiers.modified()
                                    && matches!(event.keystroke.key.as_str(), "enter" | "space")
                                {
                                    cx.stop_propagation();
                                }
                            })
                            .on_click(move |_, window, cx| {
                                close_entity.update(cx, |tour, cx| tour.close(window, cx));
                                cx.stop_propagation();
                            }),
                    ),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(theme.neutral.text_2)
                    .child(step.description),
            )
            .when(self.show_progress, |s| {
                s.child(
                    div()
                        .text_xs()
                        .text_color(theme.neutral.text_3)
                        .child(format!(
                            "Step {} / {} · {:?}",
                            active_index + 1,
                            total,
                            placement
                        )),
                )
            })
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .gap_2()
                    .child(
                        Button::new(self.previous_text.clone())
                            .id(element_id(format!("{id}-previous")))
                            .track_focus(&self.previous_focus)
                            .small()
                            .disabled(is_first)
                            .on_click(move |_, window, cx| {
                                if !is_first {
                                    prev_entity.update(cx, |tour, cx| {
                                        tour.set_active_index(active_index - 1, window, cx)
                                    });
                                }
                            }),
                    )
                    .child(
                        Button::new(if is_last {
                            self.finish_text.clone()
                        } else {
                            self.next_text.clone()
                        })
                        .id(element_id(format!("{id}-primary")))
                        .track_focus(&self.primary_focus)
                        .small()
                        .primary()
                        .on_click(move |_, window, cx| {
                            primary_entity.update(cx, |tour, cx| {
                                if is_last {
                                    tour.finish(window, cx);
                                } else {
                                    tour.set_active_index(active_index + 1, window, cx);
                                }
                            });
                        }),
                    ),
            );

        let card = pop_in(element_id(format!("{id}-card-motion")), card);
        let card = match target.and_then(|bounds| attached_card(bounds, placement)) {
            Some(position) => position.child(card).into_any_element(),
            None => card.into_any_element(),
        };
        let overlay = place_overlay_card(div(), placement)
            .id(id.clone())
            .track_focus(&focus_handle)
            .key_context("Tour")
            .capture_key_down(cx.listener(Self::navigate))
            .role(gpui::Role::Dialog)
            .aria_label(accessible_name)
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .cursor_default()
            .occlude()
            // Only the paint has a hole. The full modal hitbox still protects the target.
            .when(self.show_mask, |overlay| match target {
                Some(bounds) => overlay.child(spotlight(bounds, theme.neutral.overlay)),
                None => overlay.bg(theme.neutral.overlay),
            })
            .on_mouse_move(|_, _, cx| cx.stop_propagation())
            .when(close_on_click_outside, |s| {
                let entity = entity.clone();
                s.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    entity.update(cx, |tour, cx| tour.close(window, cx));
                })
            })
            .when(close_on_escape, |s| {
                let entity = entity.clone();
                s.on_action(move |_: &TourClose, window, cx| {
                    entity.update(cx, |tour, cx| tour.close(window, cx));
                })
            })
            .child(card);

        fade_in(element_id(format!("{id}-overlay-motion")), overlay).into_any_element()
    }
}

fn attached_card(bounds: Bounds<Pixels>, placement: TourPlacement) -> Option<gpui::Anchored> {
    use gpui::Anchor::{BottomCenter, LeftCenter, RightCenter, TopCenter};
    let gap = px(10.);
    let (target, card, offset) = match placement {
        TourPlacement::Top => (TopCenter, BottomCenter, point(px(0.), -gap)),
        TourPlacement::Bottom => (BottomCenter, TopCenter, point(px(0.), gap)),
        TourPlacement::Left => (LeftCenter, RightCenter, point(-gap, px(0.))),
        TourPlacement::Right => (RightCenter, LeftCenter, point(gap, px(0.))),
        TourPlacement::Center => return None,
    };
    // GPUI flips both the attachment and the gap when the preferred side overflows.
    Some(
        gpui::anchored()
            .attach(bounds, target)
            .anchor(card)
            .offset(offset)
            .snap_to_window_with_margin(px(8.)),
    )
}

fn spotlight(target: Bounds<Pixels>, color: gpui::Hsla) -> impl IntoElement {
    gpui::canvas(
        |_, _, _| (),
        move |viewport, _, window, _| {
            // Use disjoint strips to avoid double blending at the four corners.
            let hole = target.dilate(px(4.)).intersect(&viewport);
            for (start, end) in [
                (viewport.origin, point(viewport.right(), hole.top())),
                (
                    point(viewport.left(), hole.bottom()),
                    viewport.bottom_right(),
                ),
                (point(viewport.left(), hole.top()), hole.bottom_left()),
                (hole.top_right(), point(viewport.right(), hole.bottom())),
            ] {
                let strip = Bounds::from_corners(start, end);
                if !strip.is_empty() {
                    window.paint_quad(gpui::fill(strip, color));
                }
            }
        },
    )
    .absolute()
    .inset(px(0.))
}

fn place_overlay_card(mut overlay: gpui::Div, placement: TourPlacement) -> gpui::Div {
    overlay = overlay.p_8();
    match placement {
        TourPlacement::Top => overlay.flex().flex_col().items_center().justify_start(),
        TourPlacement::Bottom => overlay.flex().flex_col().items_center().justify_end(),
        TourPlacement::Left => overlay.flex().flex_row().items_center().justify_start(),
        TourPlacement::Right => overlay.flex().flex_row().items_center().justify_end(),
        TourPlacement::Center => overlay.flex().items_center().justify_center(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{TestAppContext, VisualTestContext, size};
    use std::{
        cell::{Cell, RefCell},
        rc::Rc,
    };

    struct TourLauncherHost {
        close_count: Rc<Cell<usize>>,
        opener_focus: Rc<RefCell<Option<FocusHandle>>>,
    }

    impl Render for TourLauncherHost {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            liora_core::render_active_modal_in_window(window, cx);
            let close_count = self.close_count.clone();
            let opener_focus = self.opener_focus.clone();
            div()
                .size_full()
                .child(Button::new("Open Tour").id("tour-launcher").on_click(
                    move |_, window, cx| {
                        *opener_focus.borrow_mut() = window.focused(cx);
                        let close_count = close_count.clone();
                        Tour::new(vec![TourStep::new("Step", "Description")])
                            .id("tour-diagnostic")
                            .on_close(move |_, _| close_count.set(close_count.get() + 1))
                            .show(cx);
                    },
                ))
                .child(crate::PortalLayer)
        }
    }

    fn draw(window: &mut VisualTestContext) {
        window.update(|window, cx| {
            window.refresh();
            window.draw(cx);
        });
    }

    #[test]
    fn launcher_escape_closes_tour_once_and_restores_focus() {
        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let close_count = Rc::new(Cell::new(0));
        let opener_focus = Rc::new(RefCell::new(None));
        let handle = app.open_window(size(px(640.0), px(480.0)), {
            let close_count = close_count.clone();
            let opener_focus = opener_focus.clone();
            move |_, _| TourLauncherHost {
                close_count,
                opener_focus,
            }
        });
        let mut window = VisualTestContext::from_window(handle.into(), &app);

        window.update(|window, cx| {
            window.activate_window();
            window.draw(cx);
        });
        let launcher = window
            .debug_bounds("tour-launcher")
            .expect("real Tour launcher button should paint");
        assert!(launcher.size.width > px(0.0) && launcher.size.height > px(0.0));
        window.simulate_click(launcher.center(), gpui::Modifiers::none());
        assert!(
            opener_focus.borrow().is_some(),
            "the clicked launcher must own focus"
        );
        draw(&mut window);
        assert_eq!(window.update(|_, cx| cx.global::<ActiveModal>().0.len()), 1);
        let focused_by_tour = window
            .update(|window, cx| window.focused(cx))
            .expect("Tour must retain a focused destination after opening");
        assert!(
            opener_focus
                .borrow()
                .as_ref()
                .is_some_and(|opener| focused_by_tour != opener.clone())
        );

        window.simulate_keystrokes("escape");
        draw(&mut window);
        assert_eq!(close_count.get(), 1);
        assert!(window.update(|_, cx| cx.global::<ActiveModal>().0.is_empty()));
        assert!(
            window.update(|window, _| opener_focus.borrow().as_ref().unwrap().is_focused(window))
        );
        app.quit();
    }

    // Keep the target mounted while moving it through a clipped viewport.
    struct TargetHost {
        anchor: gpui::Entity<crate::Anchor>,
        x: Option<f32>,
        clicks: Rc<Cell<usize>>,
    }

    impl Render for TargetHost {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            liora_core::render_active_modal_in_window(window, cx);
            let clicks = self.clicks.clone();
            div()
                .size_full()
                .child(
                    div()
                        .relative()
                        .w(px(600.))
                        .h(px(460.))
                        .overflow_hidden()
                        .when_some(self.x, |host, x| {
                            host.child(crate::AnchorTarget::new(
                                "file",
                                self.anchor.clone(),
                                div()
                                    .absolute()
                                    .left(px(x))
                                    .top(px(60.))
                                    .w(px(80.))
                                    .h(px(36.))
                                    .on_mouse_down(MouseButton::Left, move |_, _, _| {
                                        clicks.set(clicks.get() + 1)
                                    }),
                            ))
                        })
                        .child(crate::AnchorTarget::new(
                            "footer",
                            self.anchor.clone(),
                            div()
                                .absolute()
                                .left(px(140.))
                                .top(px(414.))
                                .w(px(80.))
                                .h(px(32.)),
                        )),
                )
                .child(crate::PortalLayer)
        }
    }

    #[test]
    fn attached_tour_follows_visible_bounds_and_releases_the_modal() {
        let mut app = TestAppContext::single();
        app.update(|cx| {
            crate::init_liora(cx);
            cx.set_reduce_motion(true);
        });
        let clicks = Rc::new(Cell::new(0));
        let closes = Rc::new(Cell::new(0));
        let anchor = app.new(|_| crate::Anchor::new(gpui::ScrollHandle::new()));
        let handle = app.open_window(size(px(640.), px(480.)), |_, _| TargetHost {
            anchor: anchor.clone(),
            x: Some(160.),
            clicks: clicks.clone(),
        });
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        let opener = app.update(|cx| cx.focus_handle());
        window.update(|window, cx| {
            window.activate_window();
            window.focus(&opener, cx);
            window.draw(cx);
        });
        let open = |window: &mut VisualTestContext| {
            let closes = closes.clone();
            window.update(|_, cx| {
                Tour::new(vec![
                    TourStep::new("File", "Open file").target("file"),
                    TourStep::new("Footer", "Review").target("footer"),
                ])
                .id("attached")
                .anchor(anchor.clone())
                .card_width(px(240.))
                .on_close(move |_, _| closes.set(closes.get() + 1))
                .show(cx);
            });
            draw(window);
        };
        let host = handle.update(&mut app, |_, _, cx| cx.entity()).unwrap();
        let move_target = |window: &mut VisualTestContext, x| {
            window.update(|window, cx| {
                host.update(cx, |host, cx| {
                    host.x = x;
                    cx.notify();
                });
                window.refresh();
            });
            draw(window);
            draw(window);
        };
        open(&mut window);
        let card = window.debug_bounds("tour-card").unwrap();
        assert_eq!(card.center().x, px(200.));
        assert!(card.top() >= px(96.));
        window.simulate_click(gpui::point(px(200.), px(76.)), gpui::Modifiers::none());
        assert_eq!(clicks.get(), 0, "the spotlight remains modal");
        move_target(&mut window, Some(260.));
        assert_eq!(
            window.debug_bounds("tour-card").unwrap().center().x,
            px(300.)
        );
        move_target(&mut window, Some(580.));
        window.update(|window, cx| {
            assert_eq!(
                anchor
                    .read(cx)
                    .visible_target("file", window, cx)
                    .unwrap()
                    .size
                    .width,
                px(20.)
            );
        });
        let card = window.debug_bounds("tour-card").unwrap();
        assert!(card.right() <= px(640.));
        window.simulate_click(
            gpui::point(card.right() - px(36.), card.bottom() - px(30.)),
            gpui::Modifiers::none(),
        );
        draw(&mut window);
        let flipped = window.debug_bounds("tour-card").unwrap();
        assert_eq!(flipped.center().x, px(180.));
        assert!(flipped.bottom() <= px(414.), "flip above the footer");
        window.simulate_click(
            gpui::point(flipped.left() + px(42.), flipped.bottom() - px(30.)),
            gpui::Modifiers::none(),
        );
        draw(&mut window);
        assert_eq!(window.debug_bounds("tour-card").unwrap(), card);
        move_target(&mut window, Some(610.));
        assert_eq!(closes.get(), 1);
        assert!(window.update(
            |window, cx| opener.is_focused(window) && cx.global::<ActiveModal>().0.is_empty()
        ));
        move_target(&mut window, Some(160.));
        open(&mut window);
        move_target(&mut window, None);
        assert_eq!(closes.get(), 2);
        assert!(window.update(
            |window, cx| opener.is_focused(window) && cx.global::<ActiveModal>().0.is_empty()
        ));
        app.quit();
    }

    #[test]
    fn tour_cycles_enabled_actions_and_commits_close_only_on_release() {
        let mut app = TestAppContext::single();
        app.update(|cx| {
            crate::init_liora(cx);
            cx.set_reduce_motion(true);
        });
        let closes = Rc::new(Cell::new(0));
        let handle = app.open_window(size(px(640.), px(480.)), |_, _| TourLauncherHost {
            close_count: closes.clone(),
            opener_focus: Rc::default(),
        });
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        let changes = Rc::new(RefCell::new(Vec::new()));
        let finished = Rc::new(Cell::new(0));
        let open = |window: &mut VisualTestContext| {
            window.update(|window, cx| {
                window.activate_window();
                let changes = changes.clone();
                let finished = finished.clone();
                let closes = closes.clone();
                Tour::new(vec![
                    TourStep::new("File", "Open"),
                    TourStep::new("Next", "Review"),
                ])
                .id("controls")
                .close_on_escape(false)
                .close_on_click_outside(true)
                .on_change(move |i, _, _| changes.borrow_mut().push(i))
                .on_finish(move |_, _| finished.set(finished.get() + 1))
                .on_close(move |_, _| closes.set(closes.get() + 1))
                .show(cx);
            });
            draw(window);
        };
        open(&mut window);
        let press = |window: &mut VisualTestContext, key: &str| {
            window.simulate_keystrokes(key);
            draw(window);
            window.update(|window, cx| window.focused(cx))
        };
        let close = press(&mut window, "tab").unwrap();
        let forward = press(&mut window, "tab").unwrap();
        assert_ne!(close, forward);
        assert_eq!(press(&mut window, "tab"), Some(close.clone()));
        assert_eq!(press(&mut window, "shift-tab"), Some(forward.clone()));
        assert_eq!(press(&mut window, "enter"), Some(forward.clone()));
        assert_eq!(*changes.borrow(), [1]);
        let previous = press(&mut window, "shift-tab").unwrap();
        assert_ne!(previous, close);
        assert_ne!(previous, forward);
        assert_eq!(press(&mut window, "space"), Some(forward.clone()));
        assert_eq!(*changes.borrow(), [1, 0]);
        assert_eq!(press(&mut window, "escape"), Some(forward));
        assert_eq!(press(&mut window, "tab"), Some(close));
        press(&mut window, "space");
        assert_eq!(closes.get(), 1);
        open(&mut window);
        let position = window.debug_bounds("tour-close").unwrap().center();
        window.simulate_mouse_down(position, MouseButton::Left, gpui::Modifiers::none());
        assert_eq!(closes.get(), 1);
        let away = point(px(10.), px(10.));
        window.simulate_mouse_move(away, MouseButton::Left, gpui::Modifiers::none());
        window.simulate_mouse_up(away, MouseButton::Left, gpui::Modifiers::none());
        draw(&mut window);
        assert_eq!(closes.get(), 1);
        window.simulate_click(position, gpui::Modifiers::none());
        assert_eq!(closes.get(), 2);
        open(&mut window);
        press(&mut window, "shift-tab");
        press(&mut window, "enter");
        press(&mut window, "enter");
        assert_eq!(finished.get(), 1);
        assert_eq!(closes.get(), 2);
        assert!(window.update(|_, cx| cx.global::<ActiveModal>().0.is_empty()));
        app.quit();
    }

    fn tour() -> Tour {
        Tour::new(vec![
            TourStep::new("A", "a"),
            TourStep::new("B", "b"),
            TourStep::new("C", "c"),
        ])
    }

    #[test]
    fn tour_resolves_navigation_indices() {
        let tour = tour().active_index(1);
        assert_eq!(tour.previous_index(), Some(0));
        assert_eq!(tour.next_index(), Some(2));
    }

    #[test]
    fn tour_first_step_has_no_previous_index() {
        assert_eq!(tour().previous_index(), None);
    }

    #[test]
    fn empty_tour_has_no_previous_index() {
        assert_eq!(Tour::new(Vec::new()).previous_index(), None);
    }

    #[test]
    fn tour_clamps_active_index() {
        let tour = tour().active_index(99);
        assert_eq!(tour.resolved_active_index(), Some(2));
        assert_eq!(tour.next_index(), None);
    }
}
