//! Virtualized Tree module.
//!
//! This public module implements the Liora virtualized tree component for large hierarchical data sets. It keeps the reusable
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

use crate::VirtualScrollbar;
use crate::gpui_compat::element_id;
use crate::tree::{
    TreeCheckState, TreeCheckStrategy, TreeNode, render_tree_checkbox_indicator,
    resolve_tree_checks, seed_raw_checked_from_initial, toggle_tree_check,
};
use gpui::{
    App, ClickEvent, Context, Entity, FocusHandle, Focusable, IntoElement, KeyDownEvent,
    ListAlignment, ListState, MouseButton, Pixels, Render, SharedString, Window, div, list,
    prelude::*, px,
};
use liora_core::Config;
use liora_icons::Icon;
use liora_icons_lucide::IconName;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

type NodeCallback = dyn Fn(SharedString, &mut Window, &mut App) + 'static;

/// Visible tree row produced from the expanded tree model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VirtualTreeItem {
    /// Stable identifier used for GPUI state, callbacks, and automation.
    pub id: SharedString,
    /// User-facing label rendered for this item.
    pub label: SharedString,
    /// Tree depth used for indentation.
    pub depth: u32,
    /// Whether the tree node has child nodes or can expand.
    pub has_children: bool,
}

/// Virtualized tree for large hierarchical datasets.
///
/// The component stores tree data and lightweight visible-node metadata only.
/// It never stores rendered GPUI elements across frames; rows are generated from
/// the flattened visible model inside GPUI's virtual `list` callback.
pub struct VirtualizedTree {
    data: Vec<TreeNode>,
    expanded_keys: HashSet<SharedString>,
    raw_checked_keys: HashSet<SharedString>,
    selected_keys: HashSet<SharedString>,
    half_checked_keys: HashSet<SharedString>,
    check_states: HashMap<SharedString, TreeCheckState>,
    check_strategy: TreeCheckStrategy,
    active_key: Option<SharedString>,
    flattened: Vec<VirtualTreeItem>,
    list_state: ListState,
    focus_handle: FocusHandle,
    multiple: bool,
    indent: Pixels,
    row_height: Pixels,
    height: Pixels,
    overdraw: Pixels,
    show_checkbox: bool,
    on_node_click: Option<Arc<NodeCallback>>,
    // Measure actual list callbacks separately from the flattened model size.
    #[cfg(test)]
    row_builds: std::cell::Cell<usize>,
}

impl VirtualizedTree {
    /// Creates `VirtualizedTree` that renders the supplied data collection.
    pub fn new(data: Vec<TreeNode>, cx: &mut Context<Self>) -> Self {
        let flattened = flatten_visible(&data, &HashSet::new());
        let active_key = flattened.first().map(|item| item.id.clone());
        let overdraw = px(640.0);
        let list_state = ListState::new(flattened.len(), ListAlignment::Top, overdraw);
        let focus_handle = cx.focus_handle().tab_stop(true).tab_index(0);
        Self {
            data,
            expanded_keys: HashSet::new(),
            raw_checked_keys: HashSet::new(),
            selected_keys: HashSet::new(),
            half_checked_keys: HashSet::new(),
            check_states: HashMap::new(),
            check_strategy: TreeCheckStrategy::default(),
            active_key,
            flattened,
            list_state,
            focus_handle,
            multiple: false,
            indent: px(18.0),
            row_height: px(34.0),
            height: px(360.0),
            overdraw,
            show_checkbox: false,
            on_node_click: None,
            #[cfg(test)]
            row_builds: std::cell::Cell::new(0),
        }
    }

    /// Creates a GPUI entity that owns this component state across render passes.
    pub fn entity(data: Vec<TreeNode>, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| Self::new(data, cx))
    }

    /// Sets the component height token used during GPUI layout.
    pub fn height(mut self, height: impl Into<Pixels>) -> Self {
        self.height = height.into();
        self
    }

    /// Sets the fixed row height used by virtualized layout.
    pub fn row_height(mut self, height: impl Into<Pixels>) -> Self {
        self.row_height = height.into();
        self.list_state.reset(self.flattened.len());
        self
    }

    /// Sets the layout indent.
    pub fn indent(mut self, indent: impl Into<Pixels>) -> Self {
        self.indent = indent.into();
        self
    }

    /// Sets how many extra virtual rows are rendered outside the viewport.
    pub fn overdraw(mut self, overdraw: impl Into<Pixels>) -> Self {
        self.overdraw = overdraw.into();
        self.rebuild_list_state();
        self
    }

    /// Enables multi-selection behavior.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self.sync_check_resolution();
        self
    }

    /// Configures whether checkbox is visible in the rendered component.
    pub fn show_checkbox(mut self, show: bool) -> Self {
        self.show_checkbox = show;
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

    /// Sets which tree nodes start expanded.
    pub fn default_expanded_keys(mut self, keys: impl IntoIterator<Item = SharedString>) -> Self {
        self.expanded_keys = keys.into_iter().collect();
        self.rebuild_flattened();
        self
    }

    /// Sets which tree nodes start selected.
    pub fn default_selected_keys(mut self, keys: impl IntoIterator<Item = SharedString>) -> Self {
        let initial: HashSet<SharedString> = keys.into_iter().collect();
        let empty_disabled = HashSet::new();
        self.raw_checked_keys = seed_raw_checked_from_initial(
            &self.data,
            &initial,
            &empty_disabled,
            self.check_strategy,
        );
        self.selected_keys = initial;
        self.sync_check_resolution();
        self
    }

    /// Sets the expand all value used by the component.
    pub fn expand_all(mut self) -> Self {
        let mut keys = HashSet::new();
        collect_parent_keys(&self.data, &mut keys);
        self.expanded_keys = keys;
        self.rebuild_flattened();
        self
    }

    /// Registers a callback that runs when node click occurs.
    pub fn on_node_click(
        mut self,
        callback: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_node_click = Some(Arc::new(callback));
        self
    }

    /// Performs the visible len operation used by this component.
    pub fn visible_len(&self) -> usize {
        self.flattened.len()
    }

    /// Returns whether expanded is currently true for this value.
    pub fn is_expanded(&self, id: &SharedString) -> bool {
        self.expanded_keys.contains(id)
    }

    /// Returns whether selected is currently true for this value.
    pub fn is_selected(&self, id: &SharedString) -> bool {
        self.selected_keys.contains(id)
    }

    /// Returns the visual tri-state check status for a node.
    pub fn check_state(&self, id: &SharedString) -> TreeCheckState {
        if self.uses_hierarchical_checks() {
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

    /// Returns the currently selected keys according to the active check strategy.
    pub fn selected_keys(&self) -> &HashSet<SharedString> {
        &self.selected_keys
    }

    /// Returns the currently half-checked (indeterminate) intermediate ancestor keys.
    pub fn half_checked_keys(&self) -> &HashSet<SharedString> {
        &self.half_checked_keys
    }

    fn uses_hierarchical_checks(&self) -> bool {
        self.show_checkbox && self.multiple
    }

    fn sync_check_resolution(&mut self) {
        if !self.uses_hierarchical_checks() {
            self.half_checked_keys.clear();
            self.check_states.clear();
            return;
        }
        let empty_disabled = HashSet::new();
        let resolved = resolve_tree_checks(
            &self.data,
            &self.raw_checked_keys,
            &empty_disabled,
            self.check_strategy,
        );
        self.check_states = resolved.states;
        self.selected_keys = resolved.selected_keys;
        self.half_checked_keys = resolved.half_checked_keys;
    }

    /// Performs the list state operation used by this component.
    pub fn list_state(&self) -> ListState {
        self.list_state.clone()
    }

    /// Returns the currently focused/active visible node id, if any.
    ///
    /// Tracks keyboard navigation separately from selection so users can move
    /// across rows with arrow keys before committing a selection.
    pub fn active_key(&self) -> Option<&SharedString> {
        self.active_key.as_ref()
    }

    fn rebuild_flattened(&mut self) {
        let next = flatten_visible(&self.data, &self.expanded_keys);
        let prefix = self
            .flattened
            .iter()
            .zip(&next)
            .take_while(|(old, new)| old == new)
            .count();
        let suffix = self.flattened[prefix..]
            .iter()
            .rev()
            .zip(next[prefix..].iter().rev())
            .take_while(|(old, new)| old == new)
            .count();
        self.list_state.splice(
            prefix..self.flattened.len() - suffix,
            next.len() - prefix - suffix,
        );
        self.flattened = next;
        // Keep active_key pointing to a visible row after collapse or rebuild.
        if !self
            .active_key
            .as_ref()
            .is_some_and(|key| self.flattened.iter().any(|item| &item.id == key))
        {
            self.active_key = self.flattened.first().map(|item| item.id.clone());
        }
    }

    fn rebuild_list_state(&mut self) {
        self.list_state = ListState::new(self.flattened.len(), ListAlignment::Top, self.overdraw);
    }

    fn toggle_expand(&mut self, id: SharedString, cx: &mut Context<Self>) {
        if self.expanded_keys.contains(&id) {
            self.expanded_keys.remove(&id);
        } else {
            self.expanded_keys.insert(id);
        }
        self.rebuild_flattened();
        cx.notify();
    }

    fn select_node(&mut self, id: SharedString, window: &mut Window, cx: &mut Context<Self>) {
        if self.uses_hierarchical_checks() {
            let empty_disabled = HashSet::new();
            let resolved = toggle_tree_check(
                &self.data,
                &mut self.raw_checked_keys,
                &empty_disabled,
                &id,
                self.check_strategy,
            );
            self.check_states = resolved.states;
            self.selected_keys = resolved.selected_keys;
            self.half_checked_keys = resolved.half_checked_keys;
        } else if self.multiple {
            if self.selected_keys.contains(&id) {
                self.selected_keys.remove(&id);
            } else {
                self.selected_keys.insert(id.clone());
            }
        } else {
            self.selected_keys.clear();
            self.selected_keys.insert(id.clone());
        }

        if let Some(callback) = self.on_node_click.clone() {
            callback(id, window, cx);
        }
        cx.notify();
    }

    fn click_node(
        &mut self,
        id: SharedString,
        has_children: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.active_key = Some(id.clone());
        if has_children {
            if self.expanded_keys.contains(&id) {
                self.expanded_keys.remove(&id);
            } else {
                self.expanded_keys.insert(id.clone());
            }
            self.rebuild_flattened();
        }
        self.select_node(id, window, cx);
    }

    fn set_active_index(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(item) = self.flattened.get(index) {
            self.active_key = Some(item.id.clone());
            self.list_state.scroll_to_reveal_item(index);
            cx.notify();
        }
    }

    fn handle_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.flattened.is_empty() {
            return;
        }
        let mods = &event.keystroke.modifiers;
        if mods.control || mods.alt || mods.platform || mods.function {
            return;
        }
        let current_index = self
            .active_key
            .as_ref()
            .and_then(|key| self.flattened.iter().position(|item| &item.id == key))
            .unwrap_or(0);
        match event.keystroke.key.as_str() {
            "down" => {
                let next = (current_index + 1).min(self.flattened.len() - 1);
                self.set_active_index(next, cx);
                cx.stop_propagation();
            }
            "up" => {
                let prev = current_index.saturating_sub(1);
                self.set_active_index(prev, cx);
                cx.stop_propagation();
            }
            "home" => {
                self.set_active_index(0, cx);
                cx.stop_propagation();
            }
            "end" => {
                self.set_active_index(self.flattened.len() - 1, cx);
                cx.stop_propagation();
            }
            "right" => {
                let item = self.flattened[current_index].clone();
                if item.has_children {
                    if !self.expanded_keys.contains(&item.id) {
                        self.toggle_expand(item.id, cx);
                    } else if let Some(next) = self.flattened.get(current_index + 1)
                        && next.depth > item.depth
                    {
                        self.set_active_index(current_index + 1, cx);
                    }
                }
                cx.stop_propagation();
            }
            "left" => {
                let item = self.flattened[current_index].clone();
                if item.has_children && self.expanded_keys.contains(&item.id) {
                    self.toggle_expand(item.id, cx);
                } else if item.depth > 0 {
                    // Jump focus up to the nearest preceding ancestor row.
                    if let Some(parent_index) = (0..current_index)
                        .rev()
                        .find(|&idx| self.flattened[idx].depth < item.depth)
                    {
                        self.set_active_index(parent_index, cx);
                    }
                }
                cx.stop_propagation();
            }
            "enter" | "space" => {
                let id = self.flattened[current_index].id.clone();
                self.active_key = Some(id.clone());
                self.select_node(id, window, cx);
                cx.stop_propagation();
            }
            _ => {}
        }
    }
}

impl Focusable for VirtualizedTree {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

fn is_primary_or_keyboard_click(event: &ClickEvent) -> bool {
    match event {
        ClickEvent::Mouse(click) => {
            click.down.button == MouseButton::Left && click.up.button == MouseButton::Left
        }
        ClickEvent::Keyboard(_) | ClickEvent::Touch(_) => true,
    }
}

impl Render for VirtualizedTree {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = &cx.global::<Config>().theme;
        let radius_md = theme.radius.md;
        let border_color = theme.neutral.border;
        let card_bg = theme.neutral.card;
        let primary = theme.primary.base;
        let text_1 = theme.neutral.text_1;
        let text_3 = theme.neutral.text_3;
        let hover_bg = theme.neutral.hover;
        let font_size_sm = theme.font_size.sm;
        let indent = self.indent;
        let row_height = self.row_height;
        let show_checkbox = self.show_checkbox;
        let entity = cx.entity().clone();
        let list_state = self.list_state.clone();
        let focus_handle = self.focus_handle.clone();

        div()
            .id(("virtualized-tree", cx.entity_id()))
            .relative()
            .w_full()
            .h(self.height)
            .overflow_hidden()
            .rounded(px(radius_md))
            .border_1()
            .border_color(border_color)
            .bg(card_bg)
            .track_focus(&focus_handle)
            .role(gpui::Role::Tree)
            .focus_visible(move |s| s.border_color(primary))
            .on_key_down(cx.listener(Self::handle_key_down))
            .child(
                list(list_state.clone(), move |index, _window, _cx| {
                    let tree = entity.read(_cx);
                    #[cfg(test)]
                    tree.row_builds.set(tree.row_builds.get() + 1);
                    let Some(item) = tree.flattened.get(index).cloned() else {
                        return div().into_any_element();
                    };
                    let id = item.id.clone();
                    let is_expanded = tree.expanded_keys.contains(&id);
                    let is_selected = tree.selected_keys.contains(&id);
                    let check_state = tree.check_state(&id);
                    let is_active = tree.active_key.as_ref() == Some(&id);
                    let has_children = item.has_children;
                    let padding_left = px(f32::from(indent) * item.depth as f32);
                    let expand_entity = entity.clone();
                    let click_entity = entity.clone();
                    let expand_id = id.clone();
                    let click_id = id.clone();

                    div()
                        .id(element_id(format!("virtual-tree-row-{}", id)))
                        .role(gpui::Role::TreeItem)
                        .cursor_pointer()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_1()
                        .w_full()
                        .min_h(row_height)
                        .pl(padding_left)
                        .pr_4()
                        .text_color(if is_selected { primary } else { text_1 })
                        .bg(if is_selected {
                            primary.opacity(0.1)
                        } else if is_active {
                            hover_bg.opacity(0.6)
                        } else {
                            gpui::transparent_black()
                        })
                        .hover(move |s| s.bg(hover_bg))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_center()
                                // Keep the entire gutter separate from row selection, even
                                // when a wrapped label makes the row taller than its minimum.
                                .w(px(22.0))
                                .flex_shrink_0()
                                .self_stretch()
                                .id("expand")
                                .when(has_children, |s| {
                                    s.on_click(move |event, _, cx| {
                                        if !is_primary_or_keyboard_click(event) {
                                            return;
                                        }
                                        expand_entity.update(cx, |tree, cx| {
                                            tree.toggle_expand(expand_id.clone(), cx);
                                        });
                                        cx.stop_propagation();
                                    })
                                    .child(
                                        Icon::new(if is_expanded {
                                            IconName::ChevronDown
                                        } else {
                                            IconName::ChevronRight
                                        })
                                        .size(px(14.0))
                                        .color(text_3),
                                    )
                                }),
                        )
                        .when(show_checkbox, |s| {
                            let theme = &_cx.global::<Config>().theme;
                            s.child(render_tree_checkbox_indicator(check_state, false, theme))
                        })
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_size(px(font_size_sm))
                                .child(item.label.clone()),
                        )
                        .on_click(move |event, window, cx| {
                            if !is_primary_or_keyboard_click(event) {
                                return;
                            }
                            click_entity.update(cx, |tree, cx| {
                                tree.click_node(click_id.clone(), has_children, window, cx);
                            });
                        })
                        .into_any_element()
                })
                .size_full(),
            )
            .child(VirtualScrollbar::new(list_state))
    }
}

/// Performs the flatten visible operation used by this component.
pub fn flatten_visible(
    data: &[TreeNode],
    expanded_keys: &HashSet<SharedString>,
) -> Vec<VirtualTreeItem> {
    let mut output = Vec::new();
    for node in data {
        flatten_node(node, 0, expanded_keys, &mut output);
    }
    output
}

fn flatten_node(
    node: &TreeNode,
    depth: u32,
    expanded_keys: &HashSet<SharedString>,
    output: &mut Vec<VirtualTreeItem>,
) {
    let has_children = !node.children.is_empty();
    output.push(VirtualTreeItem {
        id: node.id.clone(),
        label: node.label.clone(),
        depth,
        has_children,
    });
    if has_children && expanded_keys.contains(&node.id) {
        for child in &node.children {
            flatten_node(child, depth + 1, expanded_keys, output);
        }
    }
}

fn collect_parent_keys(data: &[TreeNode], output: &mut HashSet<SharedString>) {
    for node in data {
        if !node.children.is_empty() {
            output.insert(node.id.clone());
            collect_parent_keys(&node.children, output);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::MouseButton;

    fn sample_tree() -> Vec<TreeNode> {
        vec![
            TreeNode::new("root", "Root")
                .child(TreeNode::new("a", "A"))
                .child(TreeNode::new("b", "B").child(TreeNode::new("b1", "B1"))),
            TreeNode::new("other", "Other"),
        ]
    }

    #[test]
    fn flatten_visible_only_includes_expanded_descendants() {
        let tree = sample_tree();
        let collapsed = flatten_visible(&tree, &HashSet::new());
        assert_eq!(
            collapsed
                .iter()
                .map(|item| item.id.as_ref())
                .collect::<Vec<_>>(),
            vec!["root", "other"]
        );

        let expanded = HashSet::from([SharedString::from("root")]);
        let visible = flatten_visible(&tree, &expanded);
        assert_eq!(
            visible
                .iter()
                .map(|item| item.id.as_ref())
                .collect::<Vec<_>>(),
            vec!["root", "a", "b", "other"]
        );

        let expanded = HashSet::from([SharedString::from("root"), SharedString::from("b")]);
        let visible = flatten_visible(&tree, &expanded);
        assert_eq!(
            visible
                .iter()
                .map(|item| item.id.as_ref())
                .collect::<Vec<_>>(),
            vec!["root", "a", "b", "b1", "other"]
        );
    }

    #[test]
    fn large_expansions_keep_the_anchor_and_bound_row_builds()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        for count in [1_000, 10_000, 100_000] {
            // Expand a large branch above a partially visible root. A second
            // small branch inside the viewport exercises a local splice too.
            let mut first = TreeNode::new("first", "First");
            first.children = (0..count - 101)
                .map(|i| TreeNode::new(format!("leaf-{i}"), "Leaf"))
                .collect();
            let mut data = vec![first];
            for index in 1..100 {
                let mut root = TreeNode::new(format!("root-{index}"), "Root");
                if index == 52 {
                    root = root.child(TreeNode::new("child", "Child"));
                }
                data.push(root);
            }
            let tree = app.add_window(move |_, cx| {
                VirtualizedTree::new(data, cx)
                    .height(px(202.))
                    .row_height(px(40.))
                    .overdraw(px(40.))
            });
            let mut window = gpui::VisualTestContext::from_window(tree.into(), &app);
            let state = tree.update(&mut window, |tree, _, _| tree.list_state())?;
            state.scroll_to(gpui::ListOffset {
                item_ix: 50,
                offset_in_item: px(7.),
            });
            for (toggle, expected, index) in [
                (None, 100, 50),
                (Some("first"), count - 1, count - 51),
                (Some("root-52"), count, count - 51),
                (Some("root-52"), count - 1, count - 51),
                (Some("first"), 100, 50),
            ] {
                tree.update(&mut window, |tree, _, cx| {
                    tree.row_builds.set(0);
                    if let Some(id) = toggle {
                        tree.toggle_expand(id.into(), cx);
                    }
                    assert_eq!(tree.visible_len(), expected);
                    assert_eq!(tree.flattened[index].id.as_ref(), "root-50");
                })?;
                window.update(|window, cx| {
                    window.refresh();
                    window.draw(cx);
                });
                let anchor = state.logical_scroll_top();
                assert_eq!(state.item_count(), expected);
                assert_eq!(anchor.item_ix, index);
                assert_eq!(anchor.offset_in_item, px(7.));
                let built = tree.update(&mut window, |tree, _, _| tree.row_builds.get())?;
                // Five rows, one partial row, one overdraw row on each side.
                assert!(
                    (6..=8).contains(&built),
                    "{count} nodes, {toggle:?}, {built} builds"
                );
            }
        }
        app.quit();
        Ok(())
    }

    #[test]
    fn virtualized_tree_expansion_preserves_scrolled_branch_and_list_handle() {
        let mut app = gpui::TestAppContext::single();
        let tree = app.new(|cx| {
            VirtualizedTree::new(
                (0..40)
                    .map(|index| {
                        TreeNode::new(format!("branch-{index}"), format!("Branch {index}"))
                            .child(TreeNode::new(format!("leaf-{index}"), "Leaf"))
                    })
                    .collect(),
                cx,
            )
        });
        tree.update(&mut app, |tree, cx| {
            let handle = tree.list_state();
            handle.scroll_to(gpui::ListOffset {
                item_ix: 20,
                offset_in_item: px(7.0),
            });

            tree.toggle_expand("branch-21".into(), cx);
            assert_eq!(tree.list_state().logical_scroll_top().item_ix, 20);
            assert_eq!(
                tree.list_state().logical_scroll_top().offset_in_item,
                px(7.0)
            );
            assert_eq!(handle.item_count(), 41);

            tree.toggle_expand("branch-21".into(), cx);
            assert_eq!(tree.list_state().logical_scroll_top().item_ix, 20);
            assert_eq!(
                tree.list_state().logical_scroll_top().offset_in_item,
                px(7.0)
            );
            assert_eq!(handle.item_count(), 40);

            tree.toggle_expand("branch-0".into(), cx);
            assert_eq!(tree.list_state().logical_scroll_top().item_ix, 21);
            assert_eq!(
                tree.list_state().logical_scroll_top().offset_in_item,
                px(7.0)
            );
            assert_eq!(tree.flattened[21].id.as_ref(), "branch-20");
            assert_eq!(handle.item_count(), 41);

            tree.toggle_expand("branch-0".into(), cx);
            assert_eq!(tree.list_state().logical_scroll_top().item_ix, 20);
            assert_eq!(
                tree.list_state().logical_scroll_top().offset_in_item,
                px(7.0)
            );
            assert_eq!(handle.item_count(), 40);
        });
        app.quit();
    }

    #[gpui::test]
    fn public_tree_expander_does_not_select_but_child_pointer_click_reports_selection(
        cx: &mut gpui::TestAppContext,
    ) {
        let result =
            public_tree_expander_does_not_select_but_child_pointer_click_reports_selection_inner(
                cx,
            );
        assert!(
            result.is_ok(),
            "tree pointer selection test failed: {result:?}"
        );
    }

    fn public_tree_expander_does_not_select_but_child_pointer_click_reports_selection_inner(
        cx: &mut gpui::TestAppContext,
    ) -> Result<(), Box<dyn std::error::Error>> {
        cx.update(crate::init_liora);
        let clicks = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let tree = cx.add_window({
            let clicks = clicks.clone();
            move |_, cx| {
                VirtualizedTree::new(
                    vec![TreeNode::new("root", "Root").child(TreeNode::new("child", "Child"))],
                    cx,
                )
                .height(px(120.0))
                .overdraw(px(0.0))
                .on_node_click(move |id, _, _| clicks.borrow_mut().push(id))
            }
        });
        let mut window = gpui::VisualTestContext::from_window(tree.into(), cx);
        window.update(|window, cx| window.draw(cx));
        let list_state = tree
            .update(&mut window, |tree, _, _| tree.list_state())
            .unwrap();
        let root_bounds = list_state
            .bounds_for_item(0)
            .ok_or("root tree item bounds are missing")?;
        let expander = gpui::point(root_bounds.left() + px(11.0), root_bounds.top() + px(3.0));
        // A press dragged outside the row must not expand or dispatch selection.
        window.simulate_mouse_down(expander, MouseButton::Left, gpui::Modifiers::none());
        assert_eq!(list_state.item_count(), 1);
        window.simulate_mouse_up(
            gpui::point(px(12.), px(110.)),
            MouseButton::Left,
            gpui::Modifiers::none(),
        );
        assert_eq!(list_state.item_count(), 1);
        assert!(clicks.borrow().is_empty());
        window.simulate_mouse_down(expander, MouseButton::Left, gpui::Modifiers::none());
        window.simulate_mouse_up(expander, MouseButton::Left, gpui::Modifiers::none());
        window.update(|window, cx| window.draw(cx));
        tree.update(&mut window, |tree, _, _| {
            assert!(tree.is_expanded(&"root".into()));
            assert!(!tree.is_selected(&"root".into()));
        })
        .unwrap();
        assert!(clicks.borrow().is_empty());
        assert_eq!(list_state.item_count(), 2);

        let child = list_state.bounds_for_item(1).unwrap().center();
        window.simulate_mouse_down(child, MouseButton::Left, gpui::Modifiers::none());
        window.simulate_mouse_up(child, MouseButton::Left, gpui::Modifiers::none());
        window.update(|window, cx| window.draw(cx));
        tree.update(&mut window, |tree, _, _| {
            assert!(tree.is_selected(&"child".into()));
            assert!(!tree.is_selected(&"root".into()));
        })
        .unwrap();
        assert_eq!(
            clicks
                .borrow()
                .iter()
                .map(|id| id.as_ref())
                .collect::<Vec<_>>(),
            ["child"]
        );
        Ok(())
    }

    #[gpui::test]
    fn virtualized_tree_mounted_rows_follow_expansion_and_selection(cx: &mut gpui::TestAppContext) {
        cx.update(crate::init_liora);
        for multiple in [false, true] {
            for show_checkbox in [false, true] {
                let clicks = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
                let tree = cx.add_window({
                    let clicks = clicks.clone();
                    move |_, cx| {
                        VirtualizedTree::new(sample_tree(), cx)
                            .height(px(180.0))
                            .overdraw(px(0.0))
                            .multiple(multiple)
                            .show_checkbox(show_checkbox)
                            .default_expanded_keys(["root".into()])
                            .on_node_click(move |id, _, _| clicks.borrow_mut().push(id))
                    }
                });
                let mut window = gpui::VisualTestContext::from_window(tree.into(), cx);
                window.update(|window, cx| window.draw(cx));
                let state = tree
                    .update(&mut window, |tree, _, _| tree.list_state())
                    .unwrap();
                let click_row = |window: &mut gpui::VisualTestContext, index| {
                    let position = state.bounds_for_item(index).unwrap().center();
                    window.simulate_mouse_down(
                        position,
                        MouseButton::Left,
                        gpui::Modifiers::none(),
                    );
                    window.simulate_mouse_up(position, MouseButton::Left, gpui::Modifiers::none());
                    window.update(|window, cx| window.draw(cx));
                };
                click_row(&mut window, 1);
                click_row(&mut window, 1);
                tree.update(&mut window, |tree, _, _| {
                    assert_eq!(tree.is_selected(&"a".into()), !multiple);
                })
                .unwrap();
                click_row(&mut window, 0);
                assert_eq!(state.item_count(), 2);
                click_row(&mut window, 1);
                click_row(&mut window, 0);
                assert_eq!(state.item_count(), 4);
                click_row(&mut window, 2);
                assert_eq!(state.item_count(), 5);
                tree.update(&mut window, |tree, _, _| {
                    assert!(!tree.is_selected(&"a".into()));
                    assert!(tree.is_selected(&"b".into()));
                    assert_eq!(tree.is_selected(&"other".into()), multiple);
                    assert!(!tree.is_selected(&"root".into()));
                    assert!(tree.is_expanded(&"b".into()));
                })
                .unwrap();
                assert_eq!(
                    clicks
                        .borrow()
                        .iter()
                        .map(|id| id.as_ref())
                        .collect::<Vec<_>>(),
                    ["a", "a", "root", "other", "root", "b"],
                );
            }
        }
    }

    #[gpui::test]
    fn keyboard_navigation_expands_collapses_selects_and_ignores_right_click(
        cx: &mut gpui::TestAppContext,
    ) {
        cx.update(crate::init_liora);
        let clicks = std::rc::Rc::new(std::cell::RefCell::new(Vec::<SharedString>::new()));
        let data = vec![
            TreeNode::new("root", "Root")
                .child(TreeNode::new("a", "Child A"))
                .child(TreeNode::new("b", "Child B").child(TreeNode::new("b1", "Leaf B1"))),
            TreeNode::new("other", "Other"),
        ];
        let tree = cx.open_window(gpui::size(px(360.0), px(240.0)), {
            let clicks = clicks.clone();
            move |_, cx| {
                VirtualizedTree::new(data, cx)
                    .height(px(240.0))
                    .on_node_click(move |id, _, _| clicks.borrow_mut().push(id))
            }
        });
        let mut window = gpui::VisualTestContext::from_window(tree.into(), cx);
        window.update(|window, cx| window.draw(cx));

        // Right-clicking a row must neither expand nor select it.
        let state = tree
            .update(&mut window, |tree, _, _| tree.list_state())
            .unwrap();
        let root_pos = state.bounds_for_item(0).unwrap().center();
        window.simulate_mouse_down(root_pos, MouseButton::Right, gpui::Modifiers::none());
        window.simulate_mouse_up(root_pos, MouseButton::Right, gpui::Modifiers::none());
        window.update(|window, cx| window.draw(cx));
        tree.update(&mut window, |tree, _, _| {
            assert!(!tree.is_expanded(&"root".into()));
            assert!(!tree.is_selected(&"root".into()));
        })
        .unwrap();
        assert!(clicks.borrow().is_empty());

        // Focus tree and navigate with Right (expand -> child), Down, End, Home, Left, Enter.
        let focus = tree
            .update(&mut window, |tree, _, cx| tree.focus_handle(cx))
            .unwrap();
        window.update(|window, cx| {
            window.focus(&focus, cx);
            window.draw(cx);
        });
        window.simulate_keystrokes("right");
        window.update(|window, cx| window.draw(cx));
        tree.update(&mut window, |tree, _, _| {
            assert!(tree.is_expanded(&"root".into()));
            assert_eq!(tree.active_key().map(|k| k.as_ref()), Some("root"));
        })
        .unwrap();

        window.simulate_keystrokes("right");
        window.update(|window, cx| window.draw(cx));
        tree.update(&mut window, |tree, _, _| {
            assert_eq!(tree.active_key().map(|k| k.as_ref()), Some("a"));
        })
        .unwrap();

        window.simulate_keystrokes("enter");
        window.update(|window, cx| window.draw(cx));
        tree.update(&mut window, |tree, _, _| {
            assert!(tree.is_selected(&"a".into()));
        })
        .unwrap();
        assert_eq!(clicks.borrow().as_slice(), &[SharedString::from("a")]);

        // Left on a leaf jumps back to its parent ("root"), then Left again collapses it.
        window.simulate_keystrokes("left");
        window.update(|window, cx| window.draw(cx));
        tree.update(&mut window, |tree, _, _| {
            assert_eq!(tree.active_key().map(|k| k.as_ref()), Some("root"));
            assert!(tree.is_expanded(&"root".into()));
        })
        .unwrap();
        window.simulate_keystrokes("left");
        window.update(|window, cx| window.draw(cx));
        tree.update(&mut window, |tree, _, _| {
            assert!(!tree.is_expanded(&"root".into()));
        })
        .unwrap();

        window.simulate_keystrokes("end");
        window.update(|window, cx| window.draw(cx));
        tree.update(&mut window, |tree, _, _| {
            assert_eq!(tree.active_key().map(|k| k.as_ref()), Some("other"));
        })
        .unwrap();
        window.simulate_keystrokes("home");
        window.update(|window, cx| window.draw(cx));
        tree.update(&mut window, |tree, _, _| {
            assert_eq!(tree.active_key().map(|k| k.as_ref()), Some("root"));
        })
        .unwrap();
    }
}
