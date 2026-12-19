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

use crate::Button;
use crate::gpui_compat::element_id;
use crate::motion::{fade_in, pop_in};
use gpui::{
    AnyWindowHandle, App, Context, FocusHandle, Focusable, KeyBinding, MouseButton, Pixels, Render,
    SharedString, WeakFocusHandle, Window, actions, div, prelude::*, px,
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
    opener_focus: Option<(AnyWindowHandle, WeakFocusHandle)>,
    focus_requested: bool,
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
            opener_focus: None,
            focus_requested: false,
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

    fn set_active_index(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(max_index) = self.steps.len().checked_sub(1) else {
            self.close(window, cx);
            return;
        };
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
        let accessible_name = step.title.clone();
        let total = self.steps.len();
        let is_first = active_index == 0;
        let is_last = active_index + 1 == total;
        let entity = cx.entity().clone();
        let close_entity = entity.clone();
        let prev_entity = entity.clone();
        let next_entity = entity.clone();
        let finish_entity = entity.clone();
        let placement = step.placement;
        let id = self.id.clone();
        let close_on_click_outside = self.close_on_click_outside;
        let close_on_escape = self.close_on_escape;

        let card = div()
            .id(element_id(format!("{id}-card")))
            .rounded_lg()
            .border_1()
            .border_color(theme.neutral.border)
            .bg(theme.neutral.card)
            .shadow_xl()
            .p_4()
            .w(self.card_width)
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
                            .when_some(step.target.clone(), |s, target| {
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
                            .cursor_pointer()
                            .child(
                                Icon::new(IconName::X)
                                    .size(px(16.0))
                                    .color(theme.neutral.icon),
                            )
                            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                close_entity.update(cx, |tour, cx| tour.close(window, cx));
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
                    .child(if is_last {
                        Button::new(self.finish_text.clone())
                            .small()
                            .primary()
                            .on_click(move |_, window, cx| {
                                finish_entity.update(cx, |tour, cx| tour.finish(window, cx));
                            })
                            .into_any_element()
                    } else {
                        Button::new(self.next_text.clone())
                            .small()
                            .primary()
                            .on_click(move |_, window, cx| {
                                next_entity.update(cx, |tour, cx| {
                                    tour.set_active_index(active_index + 1, window, cx)
                                });
                            })
                            .into_any_element()
                    }),
            );

        let overlay = place_overlay_card(div(), placement)
            .id(id.clone())
            .track_focus(&focus_handle)
            .key_context("Tour")
            .role(gpui::Role::Dialog)
            .aria_label(accessible_name)
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .cursor_default()
            .occlude()
            .bg(if self.show_mask {
                theme.neutral.overlay
            } else {
                gpui::transparent_black()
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
            .child(pop_in(element_id(format!("{id}-card-motion")), card));

        fade_in(element_id(format!("{id}-overlay-motion")), overlay).into_any_element()
    }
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
            window.draw(cx).clear(cx);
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
            window.draw(cx).clear(cx);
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

    #[test]
    fn tour_exposes_modal_overlay_api() {
        let source = include_str!("tour.rs");

        assert!(source.contains("pub fn show(self, cx: &mut App)"));
        assert!(source.contains("set_active_modal"));
        assert!(source.contains("absolute()"));
        assert!(source.contains("size_full()"));
        assert!(source.contains("close_on_escape"));
        assert!(source.contains("close_on_click_outside"));
        assert!(source.contains("when(close_on_click_outside"));
        assert!(source.contains("when(close_on_escape"));
        assert!(source.contains("Tour::show(cx)"));
        let render_once_impl = ["impl RenderOnce", " for Tour"].concat();
        let into_element_impl = ["impl IntoElement", " for Tour"].concat();
        assert!(!source.contains(&render_once_impl));
        assert!(!source.contains(&into_element_impl));
    }
}
