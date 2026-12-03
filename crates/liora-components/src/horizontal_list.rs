//! Horizontal List module.
//!
//! This public module implements the Liora horizontally scrollable and optionally draggable list component. It keeps the reusable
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

use crate::draggable::{DragAxis, DragState, drag_handle, reorder_indices};
use gpui::{
    AnyElement, App, Bounds, Context, DispatchPhase, Element, Entity, IntoElement, MouseButton,
    MouseMoveEvent, Pixels, Point, Render, Size, Window, deferred, div, prelude::*, px,
};
use liora_core::Config;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

type RenderItem = dyn Fn(usize) -> AnyElement + 'static;
type RenderDivider = dyn Fn(usize) -> AnyElement + 'static;
type ReorderCallback = dyn Fn(usize, usize, &mut Window, &mut Context<HorizontalList>) + 'static;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum DragPress {
    #[default]
    Idle,
    Armed,
    Cancelled,
}

/// Horizontal scroll list with custom item/divider rendering and native item reordering.
///
/// Items are rendered from an internal order vector so drag-to-reorder works even when
/// the caller supplies a purely functional item renderer. The reorder callback receives
/// display positions (`from_index`, `to_index`) after the internal order has changed.
pub struct HorizontalList {
    item_count: usize,
    order: Vec<usize>,
    render_item: Arc<RenderItem>,
    render_divider: Option<Arc<RenderDivider>>,
    on_reorder: Option<Arc<ReorderCallback>>,
    draggable: bool,
    disabled: bool,
    item_gap: Pixels,
    padding: Pixels,
    height: Option<Pixels>,
    drag_state: DragState,
    drag_session: Option<gpui::WeakEntity<ListDragPreview>>,
    drag_press: DragPress,
    paint_lifetime: std::rc::Weak<()>,
    item_bounds: Rc<RefCell<Vec<Option<Bounds<Pixels>>>>>,
    drag_reference_bounds: Vec<Option<Bounds<Pixels>>>,
}

impl HorizontalList {
    /// Creates `HorizontalList` initialized from the supplied item count, and render item.
    pub fn new(item_count: usize, render_item: impl Fn(usize) -> AnyElement + 'static) -> Self {
        Self {
            item_count,
            order: (0..item_count).collect(),
            render_item: Arc::new(render_item),
            render_divider: None,
            on_reorder: None,
            draggable: false,
            disabled: false,
            item_gap: px(8.0),
            padding: px(4.0),
            height: None,
            drag_state: DragState::default(),
            drag_session: None,
            drag_press: DragPress::Idle,
            paint_lifetime: std::rc::Weak::new(),
            item_bounds: Rc::new(RefCell::new(vec![None; item_count])),
            drag_reference_bounds: vec![None; item_count],
        }
    }

    /// Creates a GPUI entity that owns this component state across render passes.
    pub fn entity(
        item_count: usize,
        cx: &mut App,
        render_item: impl Fn(usize) -> AnyElement + 'static,
    ) -> Entity<Self> {
        cx.new(|_| Self::new(item_count, render_item))
    }

    /// Updates the stored item count value and keeps the existing component identity.
    pub fn set_item_count(&mut self, item_count: usize) {
        if self.item_count == item_count {
            return;
        }
        self.item_count = item_count;
        self.order = (0..item_count).collect();
        self.clear_drag();
        *self.item_bounds.borrow_mut() = vec![None; item_count];
        self.drag_reference_bounds = vec![None; item_count];
    }

    /// Updates the stored render item value and keeps the existing component identity.
    pub fn set_render_item(&mut self, render_item: impl Fn(usize) -> AnyElement + 'static) {
        self.render_item = Arc::new(render_item);
    }

    /// Updates the stored divider value and keeps the existing component identity.
    pub fn set_divider(&mut self, divider: impl Fn(usize) -> AnyElement + 'static) {
        self.render_divider = Some(Arc::new(divider));
    }

    /// Clears the current divider state.
    pub fn clear_divider(&mut self) {
        self.render_divider = None;
    }

    /// Updates the stored draggable value and keeps the existing component identity.
    pub fn set_draggable(&mut self, draggable: bool) {
        self.draggable = draggable;
        if !draggable {
            self.clear_drag();
        }
    }

    /// Updates the stored disabled value and keeps the existing component identity.
    pub fn set_disabled(&mut self, disabled: bool) {
        self.disabled = disabled;
        if disabled {
            self.clear_drag();
        }
    }

    /// Updates the stored on reorder value and keeps the existing component identity.
    pub fn set_on_reorder(
        &mut self,
        callback: impl Fn(usize, usize, &mut Window, &mut Context<HorizontalList>) + 'static,
    ) {
        self.on_reorder = Some(Arc::new(callback));
    }

    /// Updates the stored item gap value and keeps the existing component identity.
    pub fn set_item_gap(&mut self, gap: impl Into<Pixels>) {
        self.item_gap = gap.into().max(px(0.0));
    }

    /// Updates the stored padding value and keeps the existing component identity.
    pub fn set_padding(&mut self, padding: impl Into<Pixels>) {
        self.padding = padding.into().max(px(0.0));
    }

    /// Updates the stored height value and keeps the existing component identity.
    pub fn set_height(&mut self, height: Option<Pixels>) {
        self.height = height;
    }

    /// Performs the order operation used by this component.
    pub fn order(&self) -> &[usize] {
        &self.order
    }

    /// Sets the draggable value used by the component.
    pub fn draggable(mut self, draggable: bool) -> Self {
        self.set_draggable(draggable);
        self
    }

    /// Toggles the disabled state and suppresses user interaction when enabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.set_disabled(disabled);
        self
    }

    /// Sets the divider value used by the component.
    pub fn divider(mut self, divider: impl Fn(usize) -> AnyElement + 'static) -> Self {
        self.set_divider(divider);
        self
    }

    /// Registers a callback that runs when reorder occurs.
    pub fn on_reorder(
        mut self,
        callback: impl Fn(usize, usize, &mut Window, &mut Context<HorizontalList>) + 'static,
    ) -> Self {
        self.set_on_reorder(callback);
        self
    }

    /// Sets the item gap value used by the component.
    pub fn item_gap(mut self, gap: impl Into<Pixels>) -> Self {
        self.set_item_gap(gap);
        self
    }

    /// Sets inner padding on all sides of the component.
    pub fn padding(mut self, padding: impl Into<Pixels>) -> Self {
        self.set_padding(padding);
        self
    }

    /// Sets the component height token used during GPUI layout.
    pub fn height(mut self, height: impl Into<Pixels>) -> Self {
        self.set_height(Some(height.into()));
        self
    }

    fn start_drag(&mut self, index: usize, position: gpui::Point<Pixels>, cx: &mut Context<Self>) {
        if !self.draggable || self.disabled {
            return;
        }
        let bounds = self.item_bounds.borrow().get(index).copied().flatten();
        self.drag_reference_bounds = self.item_bounds.borrow().clone();
        self.drag_state.start_at(index, position, bounds);
        cx.notify();
    }

    fn update_drag_target_from_position(
        &mut self,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        let Some(active) = self.drag_state.active_index() else {
            return;
        };
        if self.drag_reference_bounds.is_empty() {
            return;
        }

        let mut target = active.min(self.drag_reference_bounds.len().saturating_sub(1));
        let mut nearest_distance = Pixels::MAX;
        for (index, item_bounds) in self.drag_reference_bounds.iter().enumerate() {
            let Some(item_bounds) = item_bounds else {
                continue;
            };
            if item_bounds.contains(&position) {
                target = index;
                break;
            }

            let distance = (position.x - item_bounds.center().x).abs();
            if distance < nearest_distance {
                nearest_distance = distance;
                target = index;
            }
        }

        if self.drag_state.over_index() != Some(target) {
            self.drag_state.set_over(target);
            cx.notify();
        }
    }

    fn hover_drag(
        &mut self,
        index: usize,
        event: &MouseMoveEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.drag_state.update_position(event.position);
        let Some(active) = self.drag_state.active_index() else {
            return;
        };
        if event.pressed_button != Some(MouseButton::Left) {
            return;
        }
        if index >= self.order.len() || index == active {
            return;
        }
        self.update_drag_target_from_position(event.position, cx);
    }

    fn update_drag_position(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        if self.drag_state.active_index().is_none() {
            return;
        }
        if event.pressed_button != Some(MouseButton::Left) {
            self.cancel_drag(cx);
            return;
        }
        self.drag_state.update_position(event.position);
        self.update_drag_target_from_position(event.position, cx);
        cx.notify();
    }

    fn finish_drag(
        &mut self,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        self.drag_session = None;
        // The floating shell may paint outside the list; only a measured item is a drop target.
        let target = self.drag_reference_bounds.iter().position(|bounds| {
            bounds
                .as_ref()
                .is_some_and(|bounds| bounds.contains(&position))
        });
        let Some(target) = target else {
            self.cancel_drag(cx);
            return false;
        };
        self.drag_state.set_over(target);
        let Some((from, to)) = self.drag_state.finish() else {
            self.drag_reference_bounds.clear();
            cx.notify();
            return false;
        };
        self.drag_reference_bounds.clear();
        let reordered = reorder_indices(&mut self.order, from, to);
        if reordered {
            if let Some(callback) = self.on_reorder.clone() {
                callback(from, to, window, cx);
            }
        }
        cx.notify();
        reordered
    }

    fn is_drag_owned(&self) -> bool {
        self.native_session_live()
            && self.paint_lifetime.strong_count() != 0
            && self.drag_state.active_index().is_some()
    }

    fn native_session_live(&self) -> bool {
        self.drag_session
            .as_ref()
            .is_some_and(|session| session.is_upgradable())
    }

    fn clear_drag(&mut self) {
        if self.drag_press == DragPress::Armed {
            self.drag_press = DragPress::Cancelled;
        }
        self.drag_session = None;
        self.drag_state.cancel();
        self.drag_reference_bounds.clear();
    }

    fn cancel_drag(&mut self, cx: &mut Context<Self>) {
        self.clear_drag();
        cx.notify();
    }
}

struct ListDrag {
    owner: gpui::EntityId,
}

// Its weak handle identifies the exact app-owned native drag without prolonging it.
struct ListDragPreview;

impl Render for ListDragPreview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

struct ListInput {
    owner: gpui::WeakEntity<HorizontalList>,
    child: AnyElement,
}

impl Element for ListInput {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<gpui::ElementId> {
        Some("liora-horizontal-list-input".into())
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&gpui::GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (gpui::LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&gpui::GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let _ = self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        id: Option<&gpui::GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        // Only frame element state owns this lease; retaining the list cannot retain it.
        window.with_element_state::<Rc<()>, _>(id.expect("ListInput has an id"), |lease, _| {
            let lease = lease.unwrap_or_else(|| Rc::new(()));
            self.owner
                .update(cx, |this, _| this.paint_lifetime = Rc::downgrade(&lease))
                .ok();
            ((), lease)
        });
        self.child.paint(window, cx);

        let owner = self.owner.clone();
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
            if phase != DispatchPhase::Capture {
                return;
            }
            owner
                .update(cx, |this, cx| {
                    let native_owned = this.native_session_live();
                    let foreign_drag = cx.has_active_drag() && !native_owned;
                    if event.pressed_button != Some(MouseButton::Left)
                        || !this.draggable
                        || this.disabled
                    {
                        if native_owned {
                            cx.stop_active_drag(window);
                        }
                        if this.drag_press != DragPress::Idle
                            || this.drag_state.active_index().is_some()
                        {
                            this.cancel_drag(cx);
                        }
                        if native_owned {
                            cx.stop_propagation();
                        }
                    }
                    // Keep a cancelled native pending press from reviving on a later held move.
                    if this.drag_press == DragPress::Cancelled && !foreign_drag {
                        cx.stop_propagation();
                    }
                })
                .ok();
        });

        let owner = self.owner.clone();
        window.on_mouse_event(move |_: &gpui::MouseUpEvent, phase, _, cx| {
            if phase == DispatchPhase::Bubble {
                // Native capture already cleared its pending press; never commit or consume here.
                owner
                    .update(cx, |this, _| this.drag_press = DragPress::Idle)
                    .ok();
            }
        });
    }
}

impl Render for HorizontalList {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.paint_lifetime.strong_count() == 0 {
            self.clear_drag();
            self.drag_press = DragPress::Idle;
        }
        let theme = cx.global::<Config>().theme.clone();
        let render_item = self.render_item.clone();
        let render_divider = self.render_divider.clone();
        let item_gap = self.item_gap;
        let drag_state = self.drag_state.clone();
        let draggable = self.draggable && !self.disabled;
        let drag_active = drag_state.active_index().is_some();
        let active_item = drag_state
            .origin_index()
            .and_then(|index| self.order.get(index).copied());
        let mut display_order = self.order.clone();
        if let (Some(active), Some(over)) = (drag_state.active_index(), drag_state.over_index()) {
            reorder_indices(&mut display_order, active, over);
        }
        let drag_reference_bounds = self.drag_reference_bounds.clone();
        let item_bounds_store = self.item_bounds.clone();
        let active_size = drag_state
            .origin_index()
            .and_then(|index| drag_reference_bounds.get(index).copied().flatten())
            .map(|bounds| bounds.size);

        let mut children = Vec::new();
        let mut child_positions = Vec::new();
        for (position, item_index) in display_order.iter().copied().enumerate() {
            if position > 0 {
                let divider = render_divider
                    .as_ref()
                    .map(|render| render(position - 1))
                    .unwrap_or_else(|| default_divider(theme.neutral.border));
                children.push(divider);
                child_positions.push(None);
            }

            let is_dragging = active_item == Some(item_index);
            let is_over = drag_state.over_index() == Some(position) && !is_dragging;
            let item = (render_item)(item_index);
            let mut item_shell = div()
                .flex_none()
                .flex()
                .flex_row()
                .items_center()
                .rounded_md()
                .border_1()
                .border_color(if is_over {
                    theme.primary.base
                } else {
                    gpui::transparent_black()
                })
                .debug_selector(move || {
                    if is_dragging {
                        "hl-dragged-item".into()
                    } else {
                        format!("hl-item-{position}")
                    }
                })
                .opacity(if is_dragging { 0.94 } else { 1.0 });

            if draggable && !is_dragging {
                item_shell = item_shell
                    .on_mouse_move(cx.listener(move |this, event, window, cx| {
                        this.hover_drag(position, event, window, cx);
                    }))
                    .on_drag_move::<ListDrag>(cx.listener(
                        move |this, event: &gpui::DragMoveEvent<ListDrag>, _, cx| {
                            if this.is_drag_owned()
                                && event.drag(cx).owner == cx.entity_id()
                                && event.bounds.contains(&event.event.position)
                            {
                                this.drag_state.update_position(event.event.position);
                                this.update_drag_target_from_position(event.event.position, cx);
                                cx.notify();
                            }
                        },
                    ))
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(move |this, event: &gpui::MouseUpEvent, window, cx| {
                            if this.is_drag_owned()
                                && cx.has_active_drag()
                                && this.finish_drag(event.position, window, cx)
                            {
                                cx.stop_propagation();
                            }
                        }),
                    )
                    .child(
                        drag_handle(theme.neutral.text_3, false, px(28.0))
                            .id(("liora-horizontal-list-grip", position))
                            .debug_selector(move || format!("hl-grip-{position}"))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, window, cx| {
                                    if this.native_session_live() {
                                        cx.stop_active_drag(window);
                                    }
                                    this.clear_drag();
                                    this.drag_press = DragPress::Armed;
                                }),
                            )
                            .on_drag(
                                ListDrag {
                                    owner: cx.entity_id(),
                                },
                                {
                                    let owner = cx.weak_entity();
                                    move |_, _, window, cx| {
                                        let preview = cx.new(|_| ListDragPreview);
                                        let session = preview.entity_id();
                                        owner
                                            .update(cx, |this, cx| {
                                                this.drag_press = DragPress::Idle;
                                                this.drag_session = Some(preview.downgrade());
                                                this.start_drag(
                                                    position,
                                                    window.mouse_position(),
                                                    cx,
                                                );
                                                cx.observe_release(&preview, move |this, _, cx| {
                                                    if this.drag_session.as_ref().is_some_and(
                                                        |active| active.entity_id() == session,
                                                    ) {
                                                        this.cancel_drag(cx);
                                                    }
                                                })
                                                .detach();
                                            })
                                            .ok();
                                        preview
                                    }
                                },
                            ),
                    )
                    .child(item);
            } else if draggable {
                item_shell = item_shell
                    .child(drag_handle(theme.neutral.text_3, true, px(28.0)))
                    .child(item);
            } else {
                item_shell = item_shell.child(item);
            }

            let item_element = if is_dragging {
                let (drag_dx, drag_dy) = drag_state.offset_from_bounds(
                    DragAxis::Horizontal,
                    drag_reference_bounds.get(position).copied().flatten(),
                );
                let placeholder = drag_placeholder(active_size, theme.neutral.hover)
                    .border_color(theme.primary.base)
                    .child(
                        deferred(
                            item_shell
                                .absolute()
                                .left(drag_dx)
                                .top(drag_dy)
                                .shadow_lg()
                                .on_mouse_up(
                                    MouseButton::Left,
                                    cx.listener(
                                        move |this, event: &gpui::MouseUpEvent, window, cx| {
                                            if this.is_drag_owned()
                                                && cx.has_active_drag()
                                                && this.finish_drag(event.position, window, cx)
                                            {
                                                cx.stop_propagation();
                                            }
                                        },
                                    ),
                                ),
                        )
                        .with_priority(1000),
                    )
                    .into_any_element();
                placeholder
            } else {
                item_shell.into_any_element()
            };
            children.push(item_element);
            child_positions.push(Some(position));
        }

        let child = div()
            .id("liora-horizontal-list-scroll")
            .w_full()
            .when_some(self.height, |s, height| s.h(height))
            .overflow_x_scroll()
            .when(draggable, |s| {
                s.on_mouse_move(cx.listener(|this, event, _, cx| {
                    this.update_drag_position(event, cx);
                }))
            })
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(item_gap)
                    .p(self.padding)
                    .children(children)
                    .on_children_prepainted(move |bounds, _, _| {
                        if drag_active {
                            return;
                        }
                        let mut item_bounds = vec![None; display_order.len()];
                        for (child_index, bounds) in bounds.into_iter().enumerate() {
                            let Some(Some(position)) = child_positions.get(child_index) else {
                                continue;
                            };
                            if *position < item_bounds.len() {
                                item_bounds[*position] = Some(bounds);
                            }
                        }
                        *item_bounds_store.borrow_mut() = item_bounds;
                    }),
            )
            .into_any_element();
        ListInput {
            owner: cx.weak_entity(),
            child,
        }
    }
}

fn default_divider(color: gpui::Hsla) -> AnyElement {
    div()
        .flex_none()
        .w(px(1.0))
        .h(px(32.0))
        .bg(color)
        .into_any_element()
}

fn drag_placeholder(size: Option<Size<Pixels>>, background: gpui::Hsla) -> gpui::Div {
    div()
        .relative()
        .flex_none()
        .when_some(size, |s, size| s.w(size.width).h(size.height))
        .rounded_md()
        .border_1()
        .bg(background)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reorder_indices_moves_items() {
        let mut items = vec![0, 1, 2, 3];
        assert!(reorder_indices(&mut items, 0, 2));
        assert_eq!(items, vec![1, 2, 0, 3]);
        assert!(reorder_indices(&mut items, 3, 1));
        assert_eq!(items, vec![1, 3, 2, 0]);
    }

    #[test]
    fn reorder_indices_rejects_invalid_moves() {
        let mut items = vec![0, 1, 2];
        assert!(!reorder_indices(&mut items, 1, 1));
        assert!(!reorder_indices(&mut items, 4, 1));
        assert!(!reorder_indices(&mut items, 1, 4));
        assert_eq!(items, vec![0, 1, 2]);
    }

    #[test]
    fn draggable_item_shell_centers_handle_vertically() {
        let source = include_str!("horizontal_list.rs")
            .split("#[cfg(test)]")
            .next()
            .unwrap();
        let shell_start = source
            .find("let mut item_shell = div()")
            .expect("draggable shell should be present");
        let shell_end = source[shell_start..]
            .find(".rounded_md()")
            .expect("shell layout should include rounded styling");
        let shell_layout = &source[shell_start..shell_start + shell_end];

        assert!(shell_layout.contains(".flex_row()"));
        assert!(shell_layout.contains(".items_center()"));
        assert!(!shell_layout.contains(".items_start()"));
    }

    use gpui::{AppContext, TestAppContext, VisualTestContext, point};
    use std::cell::Cell;

    type Events = Rc<RefCell<Vec<(usize, usize)>>>;

    fn fixture_list(events: Events) -> HorizontalList {
        HorizontalList::new(3, |index| {
            div()
                .w(px(80.0))
                .h(px(40.0))
                .child(format!("item {index}"))
                .into_any_element()
        })
        .draggable(true)
        .item_gap(px(0.0))
        .padding(px(0.0))
        .height(px(40.0))
        .on_reorder(move |from, to, _, _| events.borrow_mut().push((from, to)))
    }

    struct DragHost {
        list: Entity<HorizontalList>,
        other: Option<Entity<HorizontalList>>,
        visible: bool,
        ups: Rc<Cell<usize>>,
        moves: Rc<Cell<usize>>,
    }

    impl Render for DragHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let ups = self.ups.clone();
            let moves = self.moves.clone();
            div()
                .size_full()
                .flex()
                .flex_col()
                .on_mouse_move(move |_, _, _| moves.set(moves.get() + 1))
                .on_mouse_up(MouseButton::Left, move |_, _, _| ups.set(ups.get() + 1))
                .when(self.visible, |root| root.child(self.list.clone()))
                .when_some(self.other.clone(), |root, other| root.child(other))
        }
    }

    struct Fixture {
        app: TestAppContext,
        window: VisualTestContext,
        host: Entity<DragHost>,
        list: Entity<HorizontalList>,
        events: Events,
        ups: Rc<Cell<usize>>,
        moves: Rc<Cell<usize>>,
    }

    impl Fixture {
        fn new() -> Self {
            let mut app = TestAppContext::single();
            app.update(crate::init_liora);
            let events: Events = Rc::new(RefCell::new(Vec::new()));
            let observed = events.clone();
            let ups = Rc::new(Cell::new(0));
            let moves = Rc::new(Cell::new(0));
            let handle = app.add_window(|_, cx| DragHost {
                list: cx.new(|_| fixture_list(observed)),
                other: None,
                visible: true,
                ups: ups.clone(),
                moves: moves.clone(),
            });
            let host = handle.root(&mut app).unwrap();
            let list = host.read_with(&app, |host, _| host.list.clone());
            let window = VisualTestContext::from_window(handle.into(), &app);
            let mut fixture = Self {
                app,
                window,
                host,
                list,
                events,
                ups,
                moves,
            };
            fixture.draw();
            fixture
        }

        fn draw(&mut self) {
            self.window.update(|window, cx| window.draw(cx).clear(cx));
        }

        fn add_other(&mut self) -> (Entity<HorizontalList>, Events) {
            let events: Events = Rc::new(RefCell::new(Vec::new()));
            let other = self.app.new(|_| fixture_list(events.clone()));
            self.host.update(&mut self.app, |host, cx| {
                host.other = Some(other.clone());
                cx.notify();
            });
            self.draw();
            (other, events)
        }

        fn start(&mut self) -> Point<Pixels> {
            let grip = self.window.debug_bounds("hl-grip-0").unwrap().center();
            let target = self.window.debug_bounds("hl-item-2").unwrap().center();
            let modifiers = gpui::Modifiers::none();
            self.window
                .simulate_mouse_down(grip, MouseButton::Left, modifiers);
            self.window.simulate_mouse_move(
                grip + point(px(12.0), px(0.0)),
                MouseButton::Left,
                modifiers,
            );
            self.draw();
            self.window
                .simulate_mouse_move(target, MouseButton::Left, modifiers);
            self.draw();
            assert!(
                self.list
                    .read_with(&self.app, |list, _| list.is_drag_owned())
            );
            target
        }

        fn release(&mut self, point: Point<Pixels>, button: MouseButton) {
            self.window
                .simulate_mouse_up(point, button, gpui::Modifiers::none());
            self.draw();
        }

        fn assert_cancelled(&self) {
            assert!(self.events.borrow().is_empty());
            self.list.read_with(&self.app, |list, _| {
                assert_eq!(list.order(), &[0, 1, 2]);
                assert_eq!(list.drag_state.active_index(), None);
                assert!(list.drag_session.is_none());
            });
        }
    }

    #[test]
    fn native_grip_threshold_and_release_commit_once() {
        let mut fx = Fixture::new();
        let grip = fx.window.debug_bounds("hl-grip-0").unwrap().center();
        let modifiers = gpui::Modifiers::none();
        fx.window
            .simulate_mouse_down(grip, MouseButton::Left, modifiers);
        fx.assert_cancelled();
        fx.window
            .simulate_mouse_move(grip + point(px(1.0), px(0.0)), MouseButton::Left, modifiers);
        fx.assert_cancelled();
        fx.release(grip, MouseButton::Left);
        assert_eq!(fx.ups.get(), 1);

        let target = fx.start();
        fx.release(target, MouseButton::Left);
        assert_eq!(fx.events.borrow().as_slice(), &[(0, 2)]);
        fx.list
            .read_with(&fx.app, |list, _| assert_eq!(list.order(), &[1, 2, 0]));
        assert_eq!(fx.ups.get(), 1, "only a committed reorder consumes release");
        fx.release(target, MouseButton::Left);
        assert_eq!(fx.events.borrow().as_slice(), &[(0, 2)]);
        assert_eq!(fx.ups.get(), 2, "idle release must bubble");
    }

    #[test]
    fn cancelled_releases_leave_no_reorder_and_allow_a_fresh_drag() {
        for location in ["row", "floating", "outside"] {
            let mut fx = Fixture::new();
            let target = fx.start();
            let release = match location {
                "floating" => fx.window.debug_bounds("hl-dragged-item").unwrap().center(),
                "outside" => {
                    let outside = point(px(480.0), target.y);
                    fx.window.simulate_mouse_move(
                        outside,
                        MouseButton::Left,
                        gpui::Modifiers::none(),
                    );
                    fx.draw();
                    outside
                }
                _ => target,
            };
            fx.release(
                release,
                if location == "outside" {
                    MouseButton::Left
                } else {
                    MouseButton::Right
                },
            );
            fx.assert_cancelled();
            fx.release(target, MouseButton::Left);
            fx.assert_cancelled();
            fx.window
                .simulate_mouse_move(target, None, gpui::Modifiers::none());
            fx.draw();
            fx.assert_cancelled();

            let fresh = fx.start();
            fx.release(fresh, MouseButton::Left);
            assert_eq!(fx.events.borrow().as_slice(), &[(0, 2)]);
            fx.list
                .read_with(&fx.app, |list, _| assert_eq!(list.order(), &[1, 2, 0]));
        }
    }

    #[test]
    fn unpaint_and_setters_cancel_stale_releases_before_a_fresh_gesture() {
        for action in ["unpaint", "disabled", "draggable", "count"] {
            let mut fx = Fixture::new();
            let target = fx.start();
            if action == "unpaint" {
                fx.host.update(&mut fx.app, |host, cx| {
                    host.visible = false;
                    cx.notify();
                });
            } else {
                fx.list.update(&mut fx.app, |list, cx| {
                    match action {
                        "disabled" => list.set_disabled(true),
                        "draggable" => list.set_draggable(false),
                        _ => list.set_item_count(2),
                    }
                    cx.notify();
                });
            }
            fx.draw();
            if action == "unpaint" {
                assert!(fx.window.debug_bounds("hl-item-2").is_none());
            }
            fx.release(target, MouseButton::Left);
            fx.host.update(&mut fx.app, |host, cx| {
                host.visible = true;
                cx.notify();
            });
            fx.list.update(&mut fx.app, |list, cx| {
                list.set_disabled(false);
                list.set_draggable(true);
                list.set_item_count(3);
                cx.notify();
            });
            fx.draw();
            fx.release(target, MouseButton::Left);
            fx.window
                .simulate_mouse_move(target, None, gpui::Modifiers::none());
            fx.draw();
            fx.assert_cancelled();

            let fresh = fx.start();
            fx.release(fresh, MouseButton::Left);
            assert_eq!(fx.events.borrow().as_slice(), &[(0, 2)]);
            fx.list
                .read_with(&fx.app, |list, _| assert_eq!(list.order(), &[1, 2, 0]));
        }
    }

    #[test]
    fn release_without_redraw_only_commits_owned_left_drop() {
        for button in [MouseButton::Left, MouseButton::Right] {
            let mut fx = Fixture::new();
            let grip = fx.window.debug_bounds("hl-grip-0").unwrap().center();
            let target = fx.window.debug_bounds("hl-item-2").unwrap().center();
            let modifiers = gpui::Modifiers::none();
            fx.window
                .simulate_mouse_down(grip, MouseButton::Left, modifiers);
            fx.window
                .simulate_mouse_move(target, MouseButton::Left, modifiers);
            fx.window.simulate_mouse_up(target, button, modifiers);
            fx.draw();
            if button == MouseButton::Left {
                assert_eq!(fx.events.borrow().as_slice(), &[(0, 2)]);
                fx.list
                    .read_with(&fx.app, |list, _| assert_eq!(list.order(), &[1, 2, 0]));
            } else {
                fx.assert_cancelled();
            }
            fx.release(target, MouseButton::Left);
            if button == MouseButton::Left {
                assert_eq!(fx.events.borrow().as_slice(), &[(0, 2)]);
            } else {
                fx.assert_cancelled();
            }
        }
    }

    #[test]
    fn foreign_list_release_bubbles_then_its_own_fresh_drag_commits() {
        struct TwoLists {
            a: Entity<HorizontalList>,
            b: Entity<HorizontalList>,
            show_b: bool,
            ups: Rc<Cell<usize>>,
        }
        impl Render for TwoLists {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let ups = self.ups.clone();
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .on_mouse_up(MouseButton::Left, move |_, _, _| ups.set(ups.get() + 1))
                    .child(self.a.clone())
                    .when(self.show_b, |root| root.child(self.b.clone()))
            }
        }
        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let events = Rc::new(RefCell::new(Vec::new()));
        let ups = Rc::new(Cell::new(0));
        let handle = app.add_window(|_, cx| {
            let mut list = |name| {
                let events = events.clone();
                cx.new(|_| {
                    HorizontalList::new(3, |_| div().w(px(80.0)).h(px(40.0)).into_any_element())
                        .draggable(true)
                        .padding(px(0.0))
                        .item_gap(px(0.0))
                        .height(px(40.0))
                        .on_reorder(move |from, to, _, _| {
                            events.borrow_mut().push((name, from, to))
                        })
                })
            };
            TwoLists {
                a: list("a"),
                b: list("b"),
                show_b: false,
                ups: ups.clone(),
            }
        });
        let root = handle.root(&mut app).unwrap();
        let (a, b) = root.read_with(&app, |host, _| (host.a.clone(), host.b.clone()));
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        let draw =
            |window: &mut VisualTestContext| window.update(|window, cx| window.draw(cx).clear(cx));
        draw(&mut window);
        let a_grip = window.debug_bounds("hl-grip-0").unwrap().center();
        root.update(&mut app, |host, cx| {
            host.show_b = true;
            cx.notify();
        });
        draw(&mut window);
        let b_grip = window.debug_bounds("hl-grip-0").unwrap().center();
        let b_target = window.debug_bounds("hl-item-2").unwrap().center();
        assert!(b_grip.y > a_grip.y);
        let modifiers = gpui::Modifiers::none();
        window.simulate_mouse_down(a_grip, MouseButton::Left, modifiers);
        window.simulate_mouse_move(
            a_grip + point(px(12.0), px(0.0)),
            MouseButton::Left,
            modifiers,
        );
        draw(&mut window);
        window.simulate_mouse_move(b_target, MouseButton::Left, modifiers);
        draw(&mut window);
        window.simulate_mouse_up(b_target, MouseButton::Left, modifiers);
        draw(&mut window);
        assert!(events.borrow().is_empty());
        assert_eq!(ups.get(), 1);
        a.read_with(&app, |list, _| {
            assert_eq!(list.order(), &[0, 1, 2]);
            assert!(list.drag_session.is_none());
        });
        b.read_with(&app, |list, _| assert_eq!(list.order(), &[0, 1, 2]));

        window.simulate_mouse_down(b_grip, MouseButton::Left, modifiers);
        window.simulate_mouse_move(
            b_grip + point(px(12.0), px(0.0)),
            MouseButton::Left,
            modifiers,
        );
        draw(&mut window);
        window.simulate_mouse_move(b_target, MouseButton::Left, modifiers);
        draw(&mut window);
        window.simulate_mouse_up(b_target, MouseButton::Left, modifiers);
        draw(&mut window);
        assert_eq!(events.borrow().as_slice(), &[("b", 0, 2)]);
        assert_eq!(ups.get(), 1);
        b.read_with(&app, |list, _| assert_eq!(list.order(), &[1, 2, 0]));
        a.read_with(&app, |list, _| assert_eq!(list.order(), &[0, 1, 2]));
    }

    #[test]
    fn cancelled_native_owner_cannot_commit_a_foreign_live_drag_before_release_effects() {
        for target_kind in ["row", "floating"] {
            let mut fx = Fixture::new();
            let a_target = fx.start();
            let row = fx.window.debug_bounds("hl-item-1").unwrap().center();
            let (b, b_events) = fx.add_other();
            let b_grip = fx.window.debug_bounds("hl-grip-0").unwrap().center();
            let b_target = fx.window.debug_bounds("hl-item-2").unwrap().center();
            assert!(b_grip.y > a_target.y);
            let floating = fx.window.debug_bounds("hl-dragged-item").unwrap();
            assert!(!floating.contains(&row));
            let release = if target_kind == "floating" {
                floating.center()
            } else {
                row
            };
            let a = fx.list.clone();
            let a_events = fx.events.clone();
            let modifiers = gpui::Modifiers::none();
            fx.window.update(|window, cx| {
                assert!(cx.stop_active_drag(window));
                assert!(!a.read(cx).is_drag_owned());
                assert!(
                    a.read(cx).drag_session.is_some(),
                    "release effects have not run"
                );
                window.dispatch_event(
                    gpui::PlatformInput::MouseDown(gpui::MouseDownEvent {
                        position: b_grip,
                        modifiers,
                        button: MouseButton::Left,
                        click_count: 1,
                        first_mouse: false,
                    }),
                    cx,
                );
                window.dispatch_event(
                    gpui::PlatformInput::MouseMove(MouseMoveEvent {
                        position: b_grip + point(px(12.0), px(0.0)),
                        modifiers,
                        pressed_button: Some(MouseButton::Left),
                    }),
                    cx,
                );
                assert!(cx.has_active_drag());
                assert!(b.read(cx).is_drag_owned());
                window.dispatch_event(
                    gpui::PlatformInput::MouseMove(MouseMoveEvent {
                        position: release,
                        modifiers,
                        pressed_button: Some(MouseButton::Left),
                    }),
                    cx,
                );
                assert!(b.read(cx).is_drag_owned(), "A must not cancel B");
                window.dispatch_event(
                    gpui::PlatformInput::MouseUp(gpui::MouseUpEvent {
                        position: release,
                        modifiers,
                        button: MouseButton::Left,
                        click_count: 1,
                    }),
                    cx,
                );
                assert_eq!(a.read(cx).order(), &[0, 1, 2]);
                assert_eq!(b.read(cx).order(), &[0, 1, 2]);
                assert!(a_events.borrow().is_empty());
                assert!(b_events.borrow().is_empty());
            });
            fx.draw();
            fx.assert_cancelled();
            assert!(fx.window.debug_bounds("hl-dragged-item").is_none());
            assert_eq!(fx.ups.get(), 1, "foreign release must bubble");

            fx.window
                .simulate_mouse_down(b_grip, MouseButton::Left, modifiers);
            fx.window.simulate_mouse_move(
                b_grip + point(px(12.0), px(0.0)),
                MouseButton::Left,
                modifiers,
            );
            fx.draw();
            fx.window
                .simulate_mouse_move(b_target, MouseButton::Left, modifiers);
            fx.draw();
            fx.release(b_target, MouseButton::Left);
            assert_eq!(b_events.borrow().as_slice(), &[(0, 2)]);
            b.read_with(&fx.app, |list, _| assert_eq!(list.order(), &[1, 2, 0]));
            fx.assert_cancelled();
            assert_eq!(fx.ups.get(), 1, "only B's committed drop consumes release");
        }
    }

    #[test]
    fn non_left_moves_cancel_pending_and_active_native_drags_without_reviving() {
        for active in [false, true] {
            for button in [None, Some(MouseButton::Right)] {
                let mut fx = Fixture::new();
                let grip = fx.window.debug_bounds("hl-grip-0").unwrap().center();
                let target = fx.window.debug_bounds("hl-item-2").unwrap().center();
                let modifiers = gpui::Modifiers::none();
                let invalid_position = if active {
                    fx.start();
                    point(target.x, target.y + px(120.0))
                } else {
                    fx.window
                        .simulate_mouse_down(grip, MouseButton::Left, modifiers);
                    target
                };
                fx.window
                    .simulate_mouse_move(invalid_position, button, modifiers);
                fx.assert_cancelled();
                assert!(!fx.window.update(|_, cx| cx.has_active_drag()));
                fx.draw();
                assert!(fx.window.debug_bounds("hl-dragged-item").is_none());

                fx.window
                    .simulate_mouse_move(target, MouseButton::Left, modifiers);
                fx.assert_cancelled();
                assert!(!fx.window.update(|_, cx| cx.has_active_drag()));
                fx.draw();
                assert!(fx.window.debug_bounds("hl-dragged-item").is_none());
                fx.release(target, MouseButton::Left);
                fx.assert_cancelled();
                assert_eq!(fx.ups.get(), 1);

                let moves = fx.moves.get();
                fx.window.simulate_mouse_move(target, button, modifiers);
                assert_eq!(fx.moves.get(), moves + 1, "idle moves must bubble");
                let fresh = fx.start();
                fx.release(fresh, MouseButton::Left);
                assert_eq!(fx.events.borrow().as_slice(), &[(0, 2)]);
                fx.list
                    .read_with(&fx.app, |list, _| assert_eq!(list.order(), &[1, 2, 0]));
                assert_eq!(fx.ups.get(), 1);
            }
        }
    }

    #[test]
    fn hidden_frame_invalidates_ownership_before_show_and_old_release() {
        let mut fx = Fixture::new();
        let target = fx.start();
        fx.host.update(&mut fx.app, |host, cx| {
            host.visible = false;
            cx.notify();
        });
        fx.draw();
        assert!(fx.window.debug_bounds("hl-item-2").is_none());
        assert!(fx.window.update(|_, cx| cx.has_active_drag()));
        fx.list.read_with(&fx.app, |list, _| {
            assert!(!list.is_drag_owned());
            assert_eq!(list.paint_lifetime.strong_count(), 0);
        });
        fx.host.update(&mut fx.app, |host, cx| {
            host.visible = true;
            cx.notify();
        });
        fx.draw();
        fx.assert_cancelled();
        assert!(fx.window.debug_bounds("hl-dragged-item").is_none());
        fx.release(target, MouseButton::Left);
        fx.assert_cancelled();
        assert_eq!(fx.ups.get(), 1);
        let fresh = fx.start();
        fx.release(fresh, MouseButton::Left);
        assert_eq!(fx.events.borrow().as_slice(), &[(0, 2)]);
        fx.list
            .read_with(&fx.app, |list, _| assert_eq!(list.order(), &[1, 2, 0]));
        assert_eq!(fx.ups.get(), 1);
    }

    #[test]
    fn same_position_native_drop_is_a_noop_and_bubbles() {
        let mut fx = Fixture::new();
        let origin = fx.window.debug_bounds("hl-item-0").unwrap().center();
        fx.start();
        fx.window
            .simulate_mouse_move(origin, MouseButton::Left, gpui::Modifiers::none());
        fx.draw();
        assert!(fx.list.read_with(&fx.app, |list, _| list.is_drag_owned()));
        fx.release(origin, MouseButton::Left);
        fx.assert_cancelled();
        assert_eq!(fx.ups.get(), 1, "same-position release must bubble");
        let fresh = fx.start();
        fx.release(fresh, MouseButton::Left);
        assert_eq!(fx.events.borrow().as_slice(), &[(0, 2)]);
        fx.list
            .read_with(&fx.app, |list, _| assert_eq!(list.order(), &[1, 2, 0]));
        assert_eq!(fx.ups.get(), 1);
    }
}
