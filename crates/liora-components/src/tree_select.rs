//! Tree Select module.
//!
//! This public module implements the Liora tree-backed selection popup component. It keeps the reusable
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

use crate::Input;
use crate::gpui_compat::element_id;
use crate::tree::{
    CheckableNode, TreeCheckState, TreeCheckStrategy, render_tree_checkbox_indicator,
    resolve_tree_checks, seed_raw_checked_from_initial, toggle_tree_check,
};
use gpui::{
    App, Context, Entity, FocusHandle, Focusable, Render, ScrollHandle, SharedString, Window, div,
    prelude::*, px,
};
use liora_core::Config;
use liora_icons::Icon;
use liora_icons_lucide::IconName;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// Fluent native GPUI component for rendering Liora tree select.
pub struct TreeSelect {
    nodes: Vec<TreeSelectNode>,
    raw_checked_keys: HashSet<SharedString>,
    selected_keys: HashSet<SharedString>,
    half_checked_keys: HashSet<SharedString>,
    check_states: HashMap<SharedString, TreeCheckState>,
    check_strategy: TreeCheckStrategy,
    // Store only collapsed branches so existing trees start fully expanded.
    collapsed_keys: HashSet<SharedString>,
    disabled_keys: HashSet<SharedString>,
    multiple: bool,
    filterable: bool,
    filter_input: Entity<Input>,
    filter_query: SharedString,
    placeholder: SharedString,
    is_open: bool,
    focus_handle: FocusHandle,
    active_key: Option<SharedString>,
    panel_scroll: ScrollHandle,
    reveal_after_layout: bool,
    max_panel_height: gpui::Pixels,
    on_change: Option<Rc<dyn Fn(Vec<SharedString>, &mut Window, &mut App) + 'static>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
/// Fluent native GPUI component for rendering Liora tree select node.
pub struct TreeSelectNode {
    /// Stable identifier used for GPUI state, callbacks, and automation.
    pub id: SharedString,
    /// User-facing label rendered for this item.
    pub label: SharedString,
    /// Nested child items rendered beneath this item.
    pub children: Vec<TreeSelectNode>,
}

impl TreeSelectNode {
    /// Creates `TreeSelectNode` initialized from the supplied id, and label.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            children: Vec::new(),
        }
    }

    /// Adds a child element to the component body.
    pub fn child(mut self, child: TreeSelectNode) -> Self {
        self.children.push(child);
        self
    }
}

impl CheckableNode for TreeSelectNode {
    fn node_id(&self) -> &SharedString {
        &self.id
    }

    fn node_children(&self) -> &[Self] {
        &self.children
    }
}

impl TreeSelect {
    /// Creates `TreeSelect` that renders the supplied nodes collection.
    pub fn new(nodes: Vec<TreeSelectNode>, cx: &mut Context<Self>) -> Self {
        let view = cx.weak_entity();
        Self {
            nodes,
            raw_checked_keys: HashSet::new(),
            selected_keys: HashSet::new(),
            half_checked_keys: HashSet::new(),
            check_states: HashMap::new(),
            check_strategy: TreeCheckStrategy::default(),
            collapsed_keys: HashSet::new(),
            disabled_keys: HashSet::new(),
            multiple: false,
            filterable: false,
            filter_input: cx.new(move |cx| {
                Input::new("", cx)
                    .placeholder("Search tree...")
                    .on_change(move |value, cx| {
                        let _ = view
                            .update(cx, |view, cx| view.set_filter_query(value.to_string(), cx));
                    })
            }),
            filter_query: SharedString::default(),
            placeholder: "Select node".into(),
            is_open: false,
            focus_handle: cx.focus_handle().tab_stop(true),
            active_key: None,
            panel_scroll: ScrollHandle::new(),
            reveal_after_layout: false,
            max_panel_height: px(280.0),
            on_change: None,
        }
    }

    /// Creates a GPUI entity that owns this component state across render passes.
    pub fn entity(nodes: Vec<TreeSelectNode>, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| Self::new(nodes, cx))
    }

    /// Sets the current selected state.
    pub fn selected(mut self, ids: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        let initial: HashSet<SharedString> = ids.into_iter().map(Into::into).collect();
        self.raw_checked_keys = seed_raw_checked_from_initial(
            &self.nodes,
            &initial,
            &self.disabled_keys,
            self.check_strategy,
        );
        self.selected_keys = initial;
        self.sync_check_resolution();
        self
    }

    /// Sets the disabled keys value used by the component.
    pub fn disabled_keys(mut self, ids: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.disabled_keys = ids.into_iter().map(Into::into).collect();
        self.raw_checked_keys = seed_raw_checked_from_initial(
            &self.nodes,
            &self.selected_keys,
            &self.disabled_keys,
            self.check_strategy,
        );
        self.sync_check_resolution();
        self
    }

    /// Enables multi-selection behavior.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self.sync_check_resolution();
        self
    }

    /// Configures how hierarchical checkboxes cascade and whether intermediate
    /// ancestor nodes count as selected in reported keys.
    pub fn check_strategy(mut self, strategy: TreeCheckStrategy) -> Self {
        self.check_strategy = strategy;
        self.sync_check_resolution();
        self
    }

    /// Convenience builder toggling whether partially checked intermediate
    /// ancestor nodes are included in `selected_keys()`.
    pub fn include_half_checked(self, include: bool) -> Self {
        self.check_strategy(if include {
            TreeCheckStrategy::AllWithHalfChecked
        } else {
            TreeCheckStrategy::All
        })
    }

    /// Convenience builder decoupling parent and child checkboxes when true.
    pub fn check_strictly(self, strictly: bool) -> Self {
        self.check_strategy(if strictly {
            TreeCheckStrategy::Independent
        } else {
            TreeCheckStrategy::All
        })
    }

    /// Updates the hierarchical checkbox strategy at runtime and recomputes
    /// selected and half-checked key sets immediately.
    pub fn set_check_strategy(&mut self, strategy: TreeCheckStrategy, cx: &mut Context<Self>) {
        if self.check_strategy == strategy {
            return;
        }
        self.check_strategy = strategy;
        self.sync_check_resolution();
        cx.notify();
    }

    /// Returns the visual tri-state check status for a node.
    pub fn check_state(&self, id: &SharedString) -> TreeCheckState {
        if self.multiple {
            self.check_states
                .get(id)
                .copied()
                .unwrap_or(TreeCheckState::Unchecked)
        } else if self.selected_keys.contains(id) {
            TreeCheckState::Checked
        } else {
            TreeCheckState::Unchecked
        }
    }

    /// Returns the currently half-checked (indeterminate) intermediate ancestor keys.
    pub fn half_checked_keys(&self) -> Vec<SharedString> {
        let mut keys = self.half_checked_keys.iter().cloned().collect::<Vec<_>>();
        keys.sort();
        keys
    }

    fn sync_check_resolution(&mut self) {
        if !self.multiple {
            self.half_checked_keys.clear();
            self.check_states.clear();
            return;
        }
        let resolved = resolve_tree_checks(
            &self.nodes,
            &self.raw_checked_keys,
            &self.disabled_keys,
            self.check_strategy,
        );
        self.check_states = resolved.states;
        self.selected_keys = resolved.selected_keys;
        self.half_checked_keys = resolved.half_checked_keys;
    }

    /// Enables built-in filtering behavior.
    pub fn filterable(mut self, filterable: bool) -> Self {
        self.filterable = filterable;
        self
    }

    /// Uses the supplied placeholder text when the value is empty.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Sets the maximum panel height limit.
    pub fn max_panel_height(mut self, height: impl Into<gpui::Pixels>) -> Self {
        self.max_panel_height = height.into().max(px(120.0));
        self
    }

    /// Registers a callback that runs when change occurs.
    pub fn on_change(
        mut self,
        cb: impl Fn(Vec<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(cb));
        self
    }

    /// Performs the selected keys operation used by this component.
    pub fn selected_keys(&self) -> Vec<SharedString> {
        let mut keys = self.selected_keys.iter().cloned().collect::<Vec<_>>();
        keys.sort();
        keys
    }

    /// Updates the stored filter query value and keeps the existing component identity.
    pub fn set_filter_query(&mut self, query: impl Into<SharedString>, cx: &mut Context<Self>) {
        let query = query.into();
        if self.filter_query == query {
            return;
        }
        self.filter_query = query;
        self.active_key = None;
        self.panel_scroll.scroll_to_item(0);
        cx.notify();
    }

    fn toggle_open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.is_open = !self.is_open;
        self.reveal_after_layout = self.is_open;
        let keys = self.navigable_keys();
        self.active_key = keys
            .iter()
            .find(|id| self.selected_keys.contains(*id))
            .or_else(|| keys.first())
            .cloned();
        self.focus_handle.focus(window, cx);
        cx.notify();
    }

    fn navigable_keys(&self) -> Vec<SharedString> {
        let mut keys = self.rendered_keys();
        keys.retain(|id| !self.disabled_keys.contains(id));
        keys
    }

    fn reveal_active(&self) {
        if let Some(index) = self
            .active_key
            .as_ref()
            .and_then(|active| self.rendered_keys().iter().position(|id| id == active))
        {
            self.panel_scroll
                .scroll_to_item(index + usize::from(self.filterable));
        }
    }

    fn rendered_keys(&self) -> Vec<SharedString> {
        self.visible_rows()
            .into_iter()
            .map(|(node, _)| node.id.clone())
            .collect()
    }

    fn filtering(&self) -> bool {
        !self.filter_query.trim().is_empty()
    }

    // Search temporarily reveals matching descendants. Rendering, navigation
    // and scroll positioning share the same visible order.
    fn visible_rows(&self) -> Vec<(&TreeSelectNode, usize)> {
        fn walk<'a>(
            tree: &'a TreeSelect,
            nodes: &'a [TreeSelectNode],
            depth: usize,
            rows: &mut Vec<(&'a TreeSelectNode, usize)>,
        ) {
            for node in nodes
                .iter()
                .filter(|node| node_matches_filter(node, &tree.filter_query))
            {
                rows.push((node, depth));
                if tree.filtering() || !tree.collapsed_keys.contains(&node.id) {
                    walk(tree, &node.children, depth + 1, rows);
                }
            }
        }
        let mut rows = Vec::new();
        walk(self, &self.nodes, 0, &mut rows);
        rows
    }

    fn set_branch_expanded(
        &mut self,
        id: SharedString,
        expanded: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.filtering() {
            return;
        }
        if expanded {
            self.collapsed_keys.remove(&id);
        } else {
            self.collapsed_keys.insert(id.clone());
        }
        // Move the active row to the branch or another visible option. A
        // disabled parent can still disclose children without becoming active.
        let keys = self.navigable_keys();
        self.active_key = keys
            .iter()
            .find(|key| **key == id)
            .or_else(|| {
                self.active_key
                    .as_ref()
                    .and_then(|active| keys.iter().find(|key| *key == active))
            })
            .or_else(|| keys.first())
            .cloned();
        self.reveal_after_layout = true;
        self.focus_handle.focus(window, cx);
        cx.notify();
    }

    // Return the selection to the caller after GPUI releases the tree's mutable borrow.
    fn selection_listener<E>(
        cx: &Context<Self>,
        handle: impl Fn(&mut Self, &E, &mut Window, &mut Context<Self>) -> bool + 'static,
    ) -> impl Fn(&E, &mut Window, &mut App) + 'static {
        let tree = cx.weak_entity();
        move |event, window, cx| {
            let Some(tree) = tree.upgrade() else {
                return;
            };
            let change = tree.update(cx, |tree, cx| {
                if !handle(tree, event, window, cx) {
                    return None;
                }
                Some((tree.on_change.clone()?, tree.selected_keys()))
            });
            if let Some((on_change, keys)) = change {
                on_change(keys, window, cx);
            }
        }
    }

    fn key_down(
        &mut self,
        event: &gpui::KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        self.handle_key(
            event.keystroke.key.as_str(),
            event.keystroke.modifiers,
            event.is_held,
            window,
            cx,
        )
    }

    fn handle_key(
        &mut self,
        key: &str,
        modifiers: gpui::Modifiers,
        held: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if modifiers.control || modifiers.alt || modifiers.platform || modifiers.function {
            return false;
        }
        let mut selected = false;
        let on_trigger = self.focus_handle.is_focused(window);
        if key == "tab" {
            if (on_trigger && (modifiers.shift || !self.filterable))
                || (!on_trigger && !modifiers.shift)
            {
                self.is_open = false;
                cx.notify();
            } else if on_trigger {
                self.panel_scroll.scroll_to_item(0);
                cx.notify();
            }
            if modifiers.shift {
                window.focus_prev(cx);
            } else {
                window.focus_next(cx);
            }
        } else if modifiers.shift {
            return false;
        } else {
            match key {
                "enter" | "space" if on_trigger || (self.is_open && key == "enter") => {
                    if !held {
                        if self.is_open {
                            if let Some(id) = self
                                .active_key
                                .clone()
                                .filter(|id| self.navigable_keys().contains(id))
                            {
                                selected = self.select_node(id, window, cx);
                            }
                        } else {
                            self.toggle_open(window, cx);
                        }
                    }
                }
                "escape" if self.is_open => {
                    self.is_open = false;
                    self.focus_handle.focus(window, cx);
                    cx.notify();
                }
                // Only the trigger owns horizontal tree navigation so the
                // search input retains its caret movement and editing keys.
                "left" | "right" if self.is_open && on_trigger && !self.filtering() => {
                    if let Some(id) = self.active_key.clone().filter(|id| {
                        self.visible_rows()
                            .iter()
                            .any(|(node, _)| node.id == *id && !node.children.is_empty())
                    }) {
                        self.set_branch_expanded(id, key == "right", window, cx);
                    }
                }
                "up" | "down" | "home" | "end"
                    if self.is_open && (on_trigger || matches!(key, "up" | "down")) =>
                {
                    let keys = self.navigable_keys();
                    let index = self
                        .active_key
                        .as_ref()
                        .and_then(|id| keys.iter().position(|key| key == id));
                    self.active_key = match key {
                        "home" => keys.first(),
                        "end" => keys.last(),
                        "up" => keys.get(
                            index.map_or(keys.len().saturating_sub(1), |i| i.saturating_sub(1)),
                        ),
                        _ => {
                            keys.get(index.map_or(0, |i| (i + 1).min(keys.len().saturating_sub(1))))
                        }
                    }
                    .cloned();
                    self.reveal_active();
                    cx.notify();
                }
                _ => return false,
            }
        }
        window.prevent_default();
        cx.stop_propagation();
        selected
    }

    fn select_node(
        &mut self,
        id: SharedString,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.disabled_keys.contains(&id) {
            return false;
        }
        self.active_key = Some(id.clone());
        self.focus_handle.focus(window, cx);
        if self.multiple {
            let resolved = toggle_tree_check(
                &self.nodes,
                &mut self.raw_checked_keys,
                &self.disabled_keys,
                &id,
                self.check_strategy,
            );
            self.check_states = resolved.states;
            self.selected_keys = resolved.selected_keys;
            self.half_checked_keys = resolved.half_checked_keys;
        } else {
            self.selected_keys.clear();
            self.selected_keys.insert(id);
            self.is_open = false;
        }
        cx.notify();
        true
    }

    fn selected_label(&self) -> SharedString {
        let labels = node_label_map(&self.nodes);
        if self.selected_keys.is_empty() {
            return self.placeholder.clone();
        }
        let mut selected = self
            .selected_keys
            .iter()
            .filter_map(|id| labels.get(id).cloned())
            .collect::<Vec<_>>();
        selected.sort();
        SharedString::from(selected.join(if self.multiple { ", " } else { "" }))
    }

    fn render_node_row(
        &self,
        node: &TreeSelectNode,
        depth: usize,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let theme = cx.global::<Config>().theme.clone();
        let id = node.id.clone();
        let selected = self.selected_keys.contains(&id);
        let disabled = self.disabled_keys.contains(&id);
        let has_children = !node.children.is_empty();
        let multiple = self.multiple;
        let expanded = if self.filtering() {
            node.children
                .iter()
                .any(|child| node_matches_filter(child, &self.filter_query))
        } else {
            !self.collapsed_keys.contains(&id)
        };
        // Disclosure and selection use separate hitboxes so clicking an arrow
        // leaves both the selection and its change callback untouched.
        let arrow = || {
            Icon::new(match (has_children, expanded) {
                (true, true) => IconName::ChevronDown,
                (true, false) => IconName::ChevronRight,
                (false, _) => IconName::Minus,
            })
            .size(px(13.0))
            .color(theme.neutral.text_3)
        };
        let disclosure = has_children && !self.filtering();
        let option = div()
            .id("option")
            .flex_1()
            .min_w_0()
            .min_h(px(28.0))
            .flex()
            .items_center()
            .gap_2()
            .when(!disclosure, |option| {
                option.child(
                    div()
                        .w(px(20.0))
                        .flex_none()
                        .flex()
                        .justify_center()
                        .child(arrow()),
                )
            })
            .when(!disabled, |option| {
                option.on_click(Self::selection_listener(cx, {
                    let id = id.clone();
                    move |this, _, window, cx| this.select_node(id.clone(), window, cx)
                }))
            });
        let row = div().id(element_id(format!("tree-select-node-{}", id)));
        #[cfg(test)]
        let row = row.debug_selector({
            let id = id.clone();
            move || format!("tree-select-node-{id}")
        });
        row.when(self.active_key.as_ref() == Some(&id), |row| {
            row.debug_selector(|| "tree-select-active-row".to_string())
        })
        .flex()
        .items_center()
        .gap_2()
        .min_h(px(30.0))
        .pl(px(10.0 + depth as f32 * 18.0))
        .pr_3()
        .rounded_sm()
        .border_1()
        // Keep the logical active row for keyboard resumption without a pointer focus ring.
        .border_color(
            if window.last_input_was_keyboard() && self.active_key.as_ref() == Some(&id) {
                theme.primary.base
            } else {
                gpui::transparent_black()
            },
        )
        .text_color(if disabled {
            theme.neutral.text_disabled
        } else if selected {
            theme.primary.base
        } else {
            theme.neutral.text_1
        })
        .bg(if selected {
            theme.primary.base.opacity(0.1)
        } else {
            gpui::transparent_black()
        })
        .when(!disabled, |s| {
            s.cursor_pointer().hover(|s| s.bg(theme.neutral.hover))
        })
        .when(disabled, |s| s.cursor_not_allowed().opacity(0.58))
        .when(disclosure, |row| {
            row.child(
                div()
                    .id("disclosure")
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(20.0))
                    .min_h(px(28.0))
                    .debug_selector({
                        let id = id.clone();
                        move || format!("tree-select-disclosure-{id}")
                    })
                    .role(gpui::Role::Button)
                    .aria_expanded(expanded)
                    .aria_label(format!(
                        "{} {}",
                        if expanded { "Collapse" } else { "Expand" },
                        node.label
                    ))
                    .cursor_pointer()
                    .rounded_sm()
                    .hover(|style| style.bg(theme.neutral.hover))
                    .child(arrow())
                    .on_click(cx.listener({
                        let id = id.clone();
                        move |this, _, window, cx| {
                            this.set_branch_expanded(id.clone(), !expanded, window, cx);
                        }
                    })),
            )
        })
        .child(
            option
                .when(multiple, |s| {
                    let check_state = self.check_state(&id);
                    s.child(render_tree_checkbox_indicator(
                        check_state,
                        disabled,
                        &theme,
                    ))
                })
                .when(!multiple && selected, |s| {
                    s.child(
                        Icon::new(IconName::Check)
                            .size(px(15.0))
                            .color(theme.primary.base),
                    )
                })
                .child(div().flex_1().text_sm().child(node.label.clone())),
        )
        .into_any_element()
    }
}

impl Focusable for TreeSelect {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for TreeSelect {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let filter_input = self.filter_input.clone();

        let label = self.selected_label();
        div()
            .id(("tree-select", cx.entity().entity_id()))
            .capture_key_down(Self::selection_listener(cx, Self::key_down))
            .relative()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .id("tree-select-trigger")
                    .role(gpui::Role::Button)
                    .aria_label(label.clone())
                    .aria_expanded(self.is_open)
                    .track_focus(&self.focus_handle)
                    // Keep the base 1 px border width stable on keyboard focus.
                    .focus_visible(|style| style.border_color(theme.primary.base))
                    .flex()
                    .items_center()
                    .justify_between()
                    .min_h(px(34.0))
                    .rounded_md()
                    .border_1()
                    .border_color(if self.is_open {
                        theme.primary.base
                    } else {
                        theme.neutral.border
                    })
                    .bg(theme.neutral.card)
                    .px_3()
                    .cursor_pointer()
                    .child(
                        div()
                            .truncate()
                            .text_sm()
                            .text_color(if self.selected_keys.is_empty() {
                                theme.neutral.text_3
                            } else {
                                theme.neutral.text_1
                            })
                            .child(label),
                    )
                    .child(
                        Icon::new(if self.is_open {
                            IconName::ChevronUp
                        } else {
                            IconName::ChevronDown
                        })
                        .size(px(16.0))
                        .color(theme.neutral.icon),
                    )
                    // GPUI commits only when the pointer releases over the trigger.
                    .on_click(cx.listener(|this, _, window, cx| this.toggle_open(window, cx))),
            )
            .when(self.is_open, |s| {
                s.child(
                    div()
                        .when(self.reveal_after_layout, |panel| {
                            let view = cx.weak_entity();
                            panel.on_children_prepainted(move |_, window, cx| {
                                let _ = view.update(cx, |this, _| {
                                    if this.is_open && std::mem::take(&mut this.reveal_after_layout)
                                    {
                                        // Queue after panel bounds/overflow initialize, then demand the reveal frame.
                                        this.reveal_active();
                                        window.request_animation_frame();
                                    }
                                });
                            })
                        })
                        .id("tree-select-panel")
                        .debug_selector(|| "tree-select-panel".to_string())
                        // Input bindings dispatch before raw key listeners.
                        .capture_action(cx.listener(
                            |this, _: &crate::input::InputUp, window, cx| {
                                this.handle_key("up", gpui::Modifiers::none(), false, window, cx);
                            },
                        ))
                        .capture_action(cx.listener(
                            |this, _: &crate::input::InputDown, window, cx| {
                                this.handle_key("down", gpui::Modifiers::none(), false, window, cx);
                            },
                        ))
                        .capture_action(Self::selection_listener(
                            cx,
                            |this, _: &crate::input::Enter, window, cx| {
                                this.handle_key("enter", gpui::Modifiers::none(), false, window, cx)
                            },
                        ))
                        .rounded(px(theme
                            .glass_surface(liora_theme::GlassSurfaceKind::Popover)
                            .radius))
                        .border_1()
                        .border_color(
                            theme
                                .glass_surface(liora_theme::GlassSurfaceKind::Popover)
                                .border,
                        )
                        .bg(theme
                            .glass_surface(liora_theme::GlassSurfaceKind::Popover)
                            .background)
                        .shadow(
                            theme
                                .glass_surface(liora_theme::GlassSurfaceKind::Popover)
                                .shadows,
                        )
                        .p_2()
                        .max_h(self.max_panel_height)
                        .overflow_y_scroll()
                        .track_scroll(&self.panel_scroll)
                        .flex()
                        .flex_col()
                        .gap_1()
                        .when(self.filterable, |s| s.child(filter_input))
                        .children(
                            self.visible_rows()
                                .into_iter()
                                .map(|(node, depth)| self.render_node_row(node, depth, window, cx)),
                        ),
                )
            })
    }
}

/// Performs the node label map operation used by this component.
pub fn node_label_map(nodes: &[TreeSelectNode]) -> HashMap<SharedString, String> {
    let mut map = HashMap::new();
    fn walk(node: &TreeSelectNode, map: &mut HashMap<SharedString, String>) {
        map.insert(node.id.clone(), node.label.to_string());
        for child in &node.children {
            walk(child, map);
        }
    }
    for node in nodes {
        walk(node, &mut map);
    }
    map
}

/// Returns whether node matches filter is currently enabled or available.
pub fn node_matches_filter(node: &TreeSelectNode, query: &str) -> bool {
    if query.trim().is_empty() {
        return true;
    }
    let query = query.to_lowercase();
    node.label.to_lowercase().contains(&query)
        || node.id.to_lowercase().contains(&query)
        || node
            .children
            .iter()
            .any(|child| node_matches_filter(child, &query))
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::MouseButton;
    use std::cell::RefCell;

    type SelectionHistory = Rc<RefCell<Vec<Vec<SharedString>>>>;
    fn nodes() -> Vec<TreeSelectNode> {
        vec![
            TreeSelectNode::new("notes", "Notes")
                .child(TreeSelectNode::new("quick-start", "Quick Start")),
            TreeSelectNode::new("charts", "Charts"),
        ]
    }
    #[test]
    fn tree_select_filter_keeps_matching_parents() {
        assert!(node_matches_filter(&nodes()[0], "quick"));
        assert!(!node_matches_filter(&nodes()[1], "quick"));
    }

    #[test]
    fn tree_select_releases_with_retained_filter_input() {
        use gpui::EntityInputHandler;

        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let handle = app.add_window(|_, cx| {
            let mut tree = TreeSelect::new(nodes(), cx).filterable(true);
            tree.is_open = true;
            tree
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.draw(cx));
        let (tree, input) = handle
            .update(&mut app, |tree, _, cx| {
                (cx.weak_entity(), tree.filter_input.clone())
            })
            .unwrap();
        window.update(|window, cx| {
            input.update(cx, |input, cx| {
                input.replace_text_in_range(None, "quick", window, cx);
            });
        });
        assert_eq!(
            tree.read_with(&app, |tree, _| tree.filter_query.clone())
                .unwrap(),
            "quick"
        );

        window.update(|window, _| window.remove_window());
        drop(window);
        app.run_until_parked();

        assert!(
            tree.upgrade().is_none(),
            "filter Input must not retain TreeSelect"
        );
        input.update(&mut app, |input, cx| input.clear(cx));
        drop(input);
        app.quit();
    }

    fn observed_tree(cx: &mut Context<TreeSelect>, changes: SelectionHistory) -> TreeSelect {
        let owner = cx.weak_entity();
        TreeSelect::new(nodes(), cx).on_change(move |keys, _, cx| {
            let tree = owner.upgrade();
            assert_eq!(
                tree.map(|tree| tree.read(cx).selected_keys()).as_ref(),
                Some(&keys)
            );
            changes.borrow_mut().push(keys);
        })
    }

    #[test]
    fn tree_select_keyboard_and_pointer_preserve_selection_contract() {
        for multiple in [false, true] {
            let mut app = gpui::TestAppContext::single();
            app.update(crate::init_liora);
            let changes = SelectionHistory::default();
            let observed = changes.clone();
            let handle = app.add_window(move |_, cx| {
                observed_tree(cx, observed)
                    .multiple(multiple)
                    .disabled_keys(["quick-start"])
            });
            let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
            window.update(|window, cx| window.draw(cx));
            // GPUI needs an initial focus owner before it can dispatch Tab.
            window.update(|window, cx| window.focus_next(cx));
            window.simulate_keystrokes("tab");
            window.update(|window, cx| window.draw(cx));
            handle
                .update(&mut app, |tree, window, _| {
                    assert!(tree.focus_handle.is_focused(window))
                })
                .unwrap();
            window.simulate_keystrokes("ctrl-enter");
            handle
                .update(&mut app, |tree, _, _| assert!(!tree.is_open))
                .unwrap();
            window.simulate_keystrokes("enter");
            window.update(|window, cx| window.draw(cx));
            handle
                .update(&mut app, |tree, _, _| {
                    assert!(tree.is_open);
                    assert_eq!(tree.active_key.as_deref(), Some("notes"));
                })
                .unwrap();
            window.simulate_keystrokes("down");
            handle
                .update(&mut app, |tree, _, _| {
                    assert_eq!(tree.active_key.as_deref(), Some("charts"))
                })
                .unwrap();
            window.simulate_keystrokes("space");
            window.update(|window, cx| window.draw(cx));
            handle
                .update(&mut app, |tree, window, _| {
                    assert_eq!(tree.selected_keys(), vec![SharedString::from("charts")]);
                    assert_eq!(tree.is_open, multiple);
                    assert!(tree.focus_handle.is_focused(window));
                })
                .unwrap();
            let mut expected = vec![vec![SharedString::from("charts")]];
            assert_eq!(*changes.borrow(), expected);
            if !multiple {
                window.simulate_keystrokes("space");
                window.update(|window, cx| window.draw(cx));
            }
            for key in ["home", "end", "up"] {
                window.simulate_keystrokes(key);
            }
            handle
                .update(&mut app, |tree, _, _| {
                    assert_eq!(tree.active_key.as_deref(), Some("notes"))
                })
                .unwrap();
            window.simulate_keystrokes("enter");
            window.update(|window, cx| window.draw(cx));
            expected.push(if multiple {
                vec!["charts".into(), "notes".into()]
            } else {
                vec!["notes".into()]
            });
            assert_eq!(*changes.borrow(), expected);
            if !multiple {
                window.simulate_keystrokes("enter");
                window.update(|window, cx| window.draw(cx));
            }
            window.simulate_keystrokes("escape");
            window.update(|window, cx| window.draw(cx));
            handle
                .update(&mut app, |tree, window, _| {
                    assert!(!tree.is_open);
                    assert!(tree.focus_handle.is_focused(window));
                })
                .unwrap();
            window.simulate_click(gpui::point(px(20.0), px(17.0)), gpui::Modifiers::none());
            window.update(|window, cx| window.draw(cx));
            handle
                .update(&mut app, |tree, _, _| assert!(tree.is_open))
                .unwrap();
            assert_eq!(*changes.borrow(), expected);
            window.simulate_click(gpui::point(px(60.0), px(65.0)), gpui::Modifiers::none());
            window.update(|window, cx| window.draw(cx));
            handle
                .update(&mut app, |tree, _, _| {
                    assert_eq!(tree.selected_keys.contains("notes"), !multiple);
                    assert_eq!(tree.is_open, multiple);
                })
                .unwrap();
            expected.push(vec![SharedString::from(if multiple {
                "charts"
            } else {
                "notes"
            })]);
            assert_eq!(*changes.borrow(), expected);
            app.quit();
        }
    }

    #[test]
    fn tree_select_keyboard_uses_filtered_enabled_rows_and_keeps_input_editable() {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let changes = SelectionHistory::default();
        let observed = changes.clone();
        let handle = app.add_window(move |_, cx| {
            observed_tree(cx, observed)
                .filterable(true)
                .disabled_keys(["notes"])
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.draw(cx));
        window.update(|window, cx| window.focus_next(cx));
        window.simulate_keystrokes("tab");
        window.simulate_keystrokes("enter");
        window.update(|window, cx| window.draw(cx));
        window.simulate_keystrokes("tab");
        window.update(|window, cx| window.draw(cx));
        window.simulate_input("quick");
        window.update(|window, cx| window.draw(cx));
        handle
            .update(&mut app, |tree, window, cx| {
                assert!(
                    tree.filter_input
                        .read(cx)
                        .focus_handle(cx)
                        .is_focused(window)
                );
                assert_eq!(tree.filter_query.as_ref(), "quick");
            })
            .unwrap();
        window.simulate_keystrokes("down");
        assert!(changes.borrow().is_empty());
        window.simulate_keystrokes("enter");
        let expected = [vec![SharedString::from("quick-start")]];
        assert_eq!(*changes.borrow(), expected);
        window.update(|window, cx| window.draw(cx));
        handle
            .update(&mut app, |tree, window, _| {
                assert_eq!(
                    tree.selected_keys(),
                    vec![SharedString::from("quick-start")]
                );
                assert!(!tree.is_open);
                assert!(tree.focus_handle.is_focused(window));
            })
            .unwrap();
        window.simulate_keystrokes("enter");
        window.update(|window, cx| window.draw(cx));
        window.simulate_keystrokes("tab");
        window.update(|window, cx| window.draw(cx));
        window.simulate_keystrokes("escape");
        handle
            .update(&mut app, |tree, window, _| {
                assert!(!tree.is_open);
                assert!(tree.focus_handle.is_focused(window));
            })
            .unwrap();
        assert_eq!(*changes.borrow(), expected);
        app.quit();
    }

    #[test]
    fn tree_select_keyboard_reveals_overflow_rows_after_layout_and_filtering()
    -> Result<(), Box<dyn std::error::Error>> {
        fn assert_visible(
            window: &mut gpui::VisualTestContext,
            id: &str,
        ) -> Result<(), &'static str> {
            window.update(|window, cx| window.draw(cx));
            let panel = window
                .debug_bounds("tree-select-panel")
                .ok_or("panel bounds")?;
            let row = window
                .debug_bounds("tree-select-active-row")
                .ok_or("active row bounds")?;
            assert!(row.size.height >= px(30.0));
            assert!(
                row.top() >= panel.top(),
                "{id} above panel: {row:?} / {panel:?}"
            );
            assert!(
                row.bottom() <= panel.bottom(),
                "{id} below panel: {row:?} / {panel:?}"
            );
            Ok(())
        }

        fn settle_open(window: &mut gpui::VisualTestContext) {
            window.update(|window, cx| {
                window.draw(cx);
                assert_eq!(
                    window.run_next_frame_callbacks(cx),
                    1,
                    "opening must demand one post-layout frame"
                );
            });
            window.update(|window, cx| {
                window.draw(cx);
                assert_eq!(
                    window.run_next_frame_callbacks(cx),
                    0,
                    "settled reveal must not keep scheduling frames"
                );
            });
        }

        for filterable in [false, true] {
            let mut app = gpui::TestAppContext::single();
            app.update(crate::init_liora);
            app.update(|cx| cx.set_reduce_motion(true));
            let handle = app.add_window(move |_, cx| {
                TreeSelect::new(
                    (0..40)
                        .map(|i| {
                            TreeSelectNode::new(
                                format!("row-{i}"),
                                format!("{} {i}", if i % 4 == 0 { "keep" } else { "other" }),
                            )
                        })
                        .collect(),
                    cx,
                )
                .filterable(filterable)
                .selected(["row-38"])
                .disabled_keys(["row-0", "row-20", "row-39"])
                .max_panel_height(px(160.0))
            });
            let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
            window.update(|window, cx| {
                window.draw(cx);
                window.focus_next(cx);
            });
            window.simulate_keystrokes("enter");
            settle_open(&mut window);
            assert_visible(&mut window, "row-38")?;
            handle
                .update(&mut app, |tree, _, _| {
                    assert_eq!(tree.active_key.as_deref(), Some("row-38"))
                })
                .unwrap();
            for (key, expected) in [
                ("end", "row-38"),
                ("up", "row-37"),
                ("home", "row-1"),
                ("down", "row-2"),
            ] {
                window.simulate_keystrokes(key);
                assert_visible(&mut window, expected)?;
                handle
                    .update(&mut app, |tree, _, _| {
                        assert_eq!(tree.active_key.as_deref(), Some(expected))
                    })
                    .unwrap();
            }
            window.simulate_keystrokes("escape");
            window.update(|window, cx| window.draw(cx));
            window.simulate_keystrokes("space");
            settle_open(&mut window);
            assert_visible(&mut window, "row-38")?;
            window.simulate_keystrokes("end");
            assert_visible(&mut window, "row-38")?;
            if filterable {
                window.simulate_keystrokes("tab");
                window.simulate_input("keep");
                window.update(|window, cx| window.draw(cx));
                handle
                    .update(&mut app, |tree, _, _| {
                        assert_eq!(tree.filter_query.as_ref(), "keep");
                        assert!(tree.active_key.is_none());
                    })
                    .unwrap();
                window.simulate_keystrokes("shift-tab");
                handle
                    .update(&mut app, |tree, window, _| {
                        assert!(tree.focus_handle.is_focused(window))
                    })
                    .unwrap();
                window.simulate_keystrokes("escape");
                window.update(|window, cx| window.draw(cx));
                window.simulate_keystrokes("enter");
                settle_open(&mut window);
                assert_visible(&mut window, "row-4")?;
                handle
                    .update(&mut app, |tree, _, _| {
                        assert_eq!(tree.filter_query.as_ref(), "keep");
                        assert_eq!(tree.active_key.as_deref(), Some("row-4"));
                        assert_eq!(tree.selected_keys(), vec![SharedString::from("row-38")]);
                    })
                    .unwrap();
                for (key, expected) in [("end", "row-36"), ("home", "row-4"), ("down", "row-8")] {
                    window.simulate_keystrokes(key);
                    assert_visible(&mut window, expected)?;
                    handle
                        .update(&mut app, |tree, _, _| {
                            assert_eq!(tree.active_key.as_deref(), Some(expected))
                        })
                        .unwrap();
                }
                window.simulate_keystrokes("enter");
                handle
                    .update(&mut app, |tree, _, _| {
                        assert_eq!(tree.selected_keys(), vec![SharedString::from("row-8")]);
                        assert!(!tree.is_open);
                    })
                    .unwrap();
            }
            app.quit();
        }
        Ok(())
    }

    #[test]
    fn tree_select_click_requires_release_inside_the_same_target()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let changes = SelectionHistory::default();
        let observed = changes.clone();
        let handle = app.add_window(move |_, cx| observed_tree(cx, observed));
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.draw(cx));
        let mods = gpui::Modifiers::none();
        let trigger = gpui::point(px(60.), px(17.));
        let outside = gpui::point(px(60.), px(250.));
        for target in [trigger, gpui::point(px(60.), px(65.))] {
            let open = target != trigger;
            window.simulate_mouse_down(target, MouseButton::Left, mods);
            assert_eq!(handle.update(&mut app, |tree, _, _| tree.is_open)?, open);
            window.simulate_mouse_move(outside, MouseButton::Left, mods);
            window.simulate_mouse_up(outside, MouseButton::Left, mods);
            assert!(changes.borrow().is_empty());
            assert_eq!(handle.update(&mut app, |tree, _, _| tree.is_open)?, open);
            window.simulate_click(target, mods);
            window.update(|window, cx| window.draw(cx));
        }
        assert_eq!(*changes.borrow(), [vec![SharedString::from("notes")]]);
        app.quit();
        Ok(())
    }

    #[test]
    fn tree_select_filter_temporarily_reveals_collapsed_selection()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let changes = SelectionHistory::default();
        let observed = changes.clone();
        let handle = app.add_window(move |_, cx| {
            observed_tree(cx, observed)
                .filterable(true)
                .selected(["quick-start"])
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            window.draw(cx);
            window.focus_next(cx);
        });
        window.simulate_keystrokes("enter");
        window.update(|window, cx| window.draw(cx));
        let arrow = window
            .debug_bounds("tree-select-disclosure-notes")
            .ok_or("missing disclosure")?
            .center();
        window.simulate_click(arrow, gpui::Modifiers::none());
        window.update(|window, cx| window.draw(cx));
        handle.update(&mut app, |tree, window, _| {
            assert!(tree.focus_handle.is_focused(window));
            assert_eq!(tree.active_key.as_deref(), Some("notes"));
            assert_eq!(tree.navigable_keys(), ["notes", "charts"]);
        })?;
        for query in ["quick", "charts", "", "quick", ""] {
            handle.update(&mut app, |tree, _, cx| tree.set_filter_query(query, cx))?;
            window.update(|window, cx| window.draw(cx));
            assert_eq!(
                window
                    .debug_bounds("tree-select-node-quick-start")
                    .is_some(),
                query == "quick"
            );
            handle.update(&mut app, |tree, _, _| {
                assert_eq!(tree.selected_keys(), ["quick-start"]);
                assert_eq!(tree.selected_label(), "Quick Start");
            })?;
        }
        for key in ["home", "right", "down"] {
            window.simulate_keystrokes(key);
        }
        handle.update(&mut app, |tree, _, _| {
            assert_eq!(tree.active_key.as_deref(), Some("quick-start"))
        })?;
        for key in ["up", "left", "down"] {
            window.simulate_keystrokes(key);
        }
        handle.update(&mut app, |tree, _, _| {
            assert_eq!(tree.active_key.as_deref(), Some("charts"))
        })?;
        assert!(changes.borrow().is_empty());
        app.quit();
        Ok(())
    }

    #[test]
    fn tree_select_disabled_pointer_row_is_inert() -> Result<(), Box<dyn std::error::Error>> {
        for multiple in [false, true] {
            let mut app = gpui::TestAppContext::single();
            app.update(crate::init_liora);
            let changes = SelectionHistory::default();
            let observed = changes.clone();
            let handle = app.add_window(move |_, cx| {
                TreeSelect::new(nodes(), cx)
                    .multiple(multiple)
                    .selected(["notes"])
                    .disabled_keys(["quick-start"])
                    .on_change(move |keys, _, _| observed.borrow_mut().push(keys))
            });
            let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
            window.update(|window, cx| {
                window.draw(cx);
                window.focus_next(cx);
            });
            window.simulate_keystrokes("enter");
            window.update(|window, cx| window.draw(cx));
            let panel = window
                .debug_bounds("tree-select-panel")
                .ok_or("missing panel bounds")?;
            let disabled = window
                .debug_bounds("tree-select-node-quick-start")
                .ok_or("missing disabled row bounds")?;
            assert!(panel.contains(&disabled.origin));
            assert!(panel.contains(&disabled.bottom_right()));
            window.simulate_click(disabled.center(), gpui::Modifiers::none());
            window.update(|window, cx| window.draw(cx));
            assert_eq!(
                handle.update(&mut app, |tree, _, _| tree.selected_keys())?,
                vec![SharedString::from("notes")]
            );
            assert!(window.debug_bounds("tree-select-panel").is_some());
            assert!(changes.borrow().is_empty());

            let enabled = window
                .debug_bounds("tree-select-node-charts")
                .ok_or("missing enabled row bounds")?;
            assert!(panel.contains(&enabled.origin));
            assert!(panel.contains(&enabled.bottom_right()));
            window.simulate_click(enabled.center(), gpui::Modifiers::none());
            window.update(|window, cx| window.draw(cx));
            let expected = if multiple {
                vec![SharedString::from("charts"), SharedString::from("notes")]
            } else {
                vec![SharedString::from("charts")]
            };
            assert_eq!(
                handle.update(&mut app, |tree, _, _| tree.selected_keys())?,
                expected
            );
            assert_eq!(*changes.borrow(), vec![expected]);
            assert_eq!(window.debug_bounds("tree-select-panel").is_some(), multiple);
            app.quit();
        }
        Ok(())
    }

    #[test]
    fn tree_select_label_map_flattens_tree() {
        let labels = node_label_map(&nodes());
        assert_eq!(
            labels.get("quick-start").map(String::as_str),
            Some("Quick Start")
        );
    }
}
