//! Tree module.
//!
//! This public module implements the Liora tree view component for hierarchical data. It keeps the reusable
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
use crate::motion::pop_in;
use gpui::{
    AnyElement, App, Context, IntoElement, Pixels, Render, SharedString, Window, div, prelude::*,
    px,
};
use liora_core::Config;
use liora_icons::Icon;
use liora_icons_lucide::IconName;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq)]
/// Fluent native GPUI component for rendering Liora tree node.
pub struct TreeNode {
    /// Stable identifier used for GPUI state, callbacks, and automation.
    pub id: SharedString,
    /// User-facing label rendered for this item.
    pub label: SharedString,
    /// Nested child items rendered beneath this item.
    pub children: Vec<TreeNode>,
}

/// Fluent native GPUI component for rendering Liora tree.
pub struct Tree {
    data: Vec<TreeNode>,
    // Keep exactly one keyboard target per visible row, including checkable rows.
    rows: Vec<(SharedString, gpui::FocusHandle)>,
    expanded_keys: HashSet<SharedString>,
    selected_keys: HashSet<SharedString>,
    multiple: bool,
    indent: Pixels,
    show_checkbox: bool,
    on_node_click: Option<Box<dyn Fn(SharedString, &mut Window, &mut App) + 'static>>,
}

impl TreeNode {
    /// Creates `TreeNode` initialized from the supplied id, and label.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            children: vec![],
        }
    }

    /// Adds a child element to the component body.
    pub fn child(mut self, child: TreeNode) -> Self {
        self.children.push(child);
        self
    }
}

impl Tree {
    /// Creates `Tree` that renders the supplied data collection.
    pub fn new(data: Vec<TreeNode>) -> Self {
        Self {
            data,
            rows: Vec::new(),
            expanded_keys: HashSet::new(),
            selected_keys: HashSet::new(),
            multiple: false,
            indent: px(18.0),
            show_checkbox: false,
            on_node_click: None,
        }
    }

    /// Sets the layout indent.
    pub fn indent(mut self, indent: impl Into<Pixels>) -> Self {
        self.indent = indent.into();
        self
    }

    /// Configures whether checkbox is visible in the rendered component.
    pub fn show_checkbox(mut self, show: bool) -> Self {
        self.show_checkbox = show;
        self
    }

    /// Enables multi-selection behavior.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// Registers a callback that runs when node click occurs.
    pub fn on_node_click(
        mut self,
        f: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_node_click = Some(Box::new(f));
        self
    }

    fn toggle_expand(&mut self, id: SharedString, cx: &mut Context<Self>) {
        if self.expanded_keys.contains(&id) {
            self.expanded_keys.remove(&id);
        } else {
            self.expanded_keys.insert(id);
        }
        cx.notify();
    }

    fn select_node(&mut self, id: SharedString, window: &mut Window, cx: &mut Context<Self>) {
        if self.multiple {
            if self.selected_keys.contains(&id) {
                self.selected_keys.remove(&id);
            } else {
                self.selected_keys.insert(id.clone());
            }
        } else {
            self.selected_keys.clear();
            self.selected_keys.insert(id.clone());
        }

        if let Some(ref on_click) = self.on_node_click {
            (on_click)(id, window, cx);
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
        if has_children {
            if self.expanded_keys.contains(&id) {
                self.expanded_keys.remove(&id);
            } else {
                self.expanded_keys.insert(id.clone());
            }
        }
        self.select_node(id, window, cx);
    }

    fn render_node(
        &self,
        node: &TreeNode,
        depth: u32,
        parent: Option<usize>,
        rows: &mut VisibleRows,
        theme: &liora_theme::Theme,
        cx: &Context<Self>,
    ) -> AnyElement {
        let id = node.id.clone();
        let (index, focus) = rows.next_focus(&id, cx);
        let is_expanded = self.expanded_keys.contains(&id);
        let is_selected = self.selected_keys.contains(&id);
        let has_children = !node.children.is_empty();
        let padding_left = px(f32::from(self.indent) * depth as f32);

        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .id(id.clone())
                    .debug_selector({
                        let row_id = id.clone();
                        move || format!("tree-row-{row_id}")
                    })
                    .when(!self.show_checkbox, |row| {
                        row.track_focus(&focus)
                            .role(gpui::Role::TreeItem)
                            .aria_label(node.label.clone())
                            .aria_selected(is_selected)
                            .when(has_children, |row| row.aria_expanded(is_expanded))
                            .border_1()
                            .border_color(gpui::transparent_black())
                            .rounded_sm()
                            .focus_visible(|style| style.border_color(theme.primary.base))
                    })
                    .on_key_down(cx.listener(
                        move |this, event: &gpui::KeyDownEvent, window, cx| {
                            let key = &event.keystroke;
                            if key.key == "tab" {
                                crate::window_frame::handle_unhandled_tab(key, window, cx);
                                return;
                            }
                            if key.modifiers.modified() {
                                return;
                            }
                            let Some((id, _)) = this.rows.get(index) else {
                                return;
                            };
                            // Consecutive key events can arrive before the next paint.
                            let expanded_now = this.expanded_keys.contains(id);
                            let target = match key.key.as_str() {
                                "left" if expanded_now => {
                                    this.toggle_expand(id.clone(), cx);
                                    None
                                }
                                "left" => parent,
                                "right" if has_children && !expanded_now => {
                                    this.toggle_expand(id.clone(), cx);
                                    None
                                }
                                "right" if !has_children || !is_expanded => None,
                                "right" | "down" => Some(index + 1),
                                "up" => index.checked_sub(1),
                                "home" => Some(0),
                                "end" => this.rows.len().checked_sub(1),
                                "enter" | "space" => None,
                                _ => return,
                            };
                            if let Some((_, handle)) = target.and_then(|i| this.rows.get(i)) {
                                handle.focus(window, cx);
                            }
                            cx.stop_propagation();
                        },
                    ))
                    .cursor_pointer()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_1()
                    .h(px(32.0))
                    .pl(padding_left)
                    .pr_4()
                    .text_color(if is_selected {
                        theme.primary.base
                    } else {
                        theme.neutral.text_1
                    })
                    .bg(if is_selected {
                        theme.primary.base.opacity(0.1)
                    } else {
                        gpui::transparent_black()
                    })
                    .hover(|s| s.bg(theme.neutral.hover))
                    .child(
                        // Expand Icon
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            // The full disclosure gutter expands without selecting the row,
                            // including the space above and below the 14 px chevron.
                            .w(px(20.0))
                            .h_full()
                            .flex_shrink_0()
                            .id(element_id(format!("expand-{}", id.clone())))
                            .when(has_children, |s| {
                                s.on_click(cx.listener({
                                    let id = id.clone();
                                    let focus = focus.clone();
                                    move |this, event, window, cx| {
                                        if let gpui::ClickEvent::Mouse(click) = event
                                            && click.down.button != click.up.button
                                        {
                                            // Let the containing row discard its pending press too.
                                            return;
                                        }
                                        // Return focus before removing the old descendant targets.
                                        focus.focus(window, cx);
                                        this.toggle_expand(id.clone(), cx);
                                        cx.stop_propagation();
                                    }
                                }))
                                .child(
                                    Icon::new(if is_expanded {
                                        IconName::ChevronDown
                                    } else {
                                        IconName::ChevronRight
                                    })
                                    .size(px(14.0))
                                    .color(theme.neutral.text_3),
                                )
                            }),
                    )
                    .when(self.show_checkbox, |s| {
                        s.child(
                            div()
                                .id(element_id(format!("tree-checkbox-{}", id)))
                                .debug_selector(|| format!("tree-checkbox-{}", id))
                                .role(gpui::Role::CheckBox)
                                .aria_label(node.label.clone())
                                .aria_toggled(gpui::Toggled::from(is_selected))
                                .track_focus(&focus)
                                .border_1()
                                .border_color(gpui::transparent_black())
                                .rounded_sm()
                                .focus_visible(|style| style.border_color(theme.primary.base))
                                .flex()
                                .items_center()
                                .justify_center()
                                .size(px(20.0))
                                .child(
                                    Icon::new(if is_selected {
                                        IconName::Check
                                    } else {
                                        IconName::Square
                                    })
                                    .size(px(15.0))
                                    .color(if is_selected {
                                        theme.primary.base
                                    } else {
                                        theme.neutral.text_3
                                    }),
                                )
                                .on_click(cx.listener({
                                    let id = id.clone();
                                    move |this, event, window, cx| {
                                        if let gpui::ClickEvent::Mouse(event) = event
                                            && event.down.button != event.up.button
                                        {
                                            // Let the row consume the rejected release and clear its native press.
                                            return;
                                        }
                                        if !this.multiple && this.selected_keys.remove(&id) {
                                            if let Some(on_click) = &this.on_node_click {
                                                on_click(id.clone(), window, cx);
                                            }
                                            cx.notify();
                                        } else {
                                            this.select_node(id.clone(), window, cx);
                                        }
                                        cx.stop_propagation();
                                    }
                                })),
                        )
                    })
                    .on_click(cx.listener({
                        let id = id.clone();
                        move |this, event, window, cx| {
                            if let gpui::ClickEvent::Mouse(event) = event
                                && event.down.button != event.up.button
                            {
                                cx.stop_propagation();
                                return;
                            }
                            focus.focus(window, cx);
                            this.click_node(id.clone(), has_children, window, cx);
                        }
                    }))
                    .child(
                        div()
                            .flex_1()
                            .id(element_id(format!("content-{}", id.clone())))
                            .child(div().text_sm().child(node.label.clone())),
                    ),
            )
            .when(is_expanded && has_children, |s| {
                s.child(pop_in(
                    element_id(format!("tree-children-motion-{}", id)),
                    div()
                        .flex()
                        .flex_col()
                        .children(node.children.iter().map(|child| {
                            self.render_node(child, depth + 1, Some(index), rows, theme, cx)
                        })),
                ))
            })
            .into_any_element()
    }
}

// Reuse the existing order without hashing on ordinary redraws. Only the
// suffix following an expanded or collapsed branch can have shifted.
struct VisibleRows {
    index: usize,
    shifted: HashMap<SharedString, gpui::FocusHandle>,
    order: Vec<(SharedString, gpui::FocusHandle)>,
}

impl VisibleRows {
    fn next_focus(&mut self, id: &SharedString, cx: &App) -> (usize, gpui::FocusHandle) {
        let index = self.index;
        self.index += 1;
        if let Some((previous, focus)) = self.order.get(index) {
            if previous == id {
                return (index, focus.clone());
            }
            self.shifted.extend(self.order.drain(index..));
        }
        let focus = self
            .shifted
            .remove(id)
            .unwrap_or_else(|| cx.focus_handle().tab_stop(true));
        self.order.push((id.clone(), focus.clone()));
        (index, focus)
    }
}

impl Render for Tree {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();

        let mut rows = VisibleRows {
            index: 0,
            shifted: HashMap::new(),
            order: std::mem::take(&mut self.rows),
        };
        let body = div()
            .id("tree")
            .role(gpui::Role::Tree)
            .flex()
            .flex_col()
            .w_full()
            .children(
                self.data
                    .iter()
                    .map(|node| self.render_node(node, 0, None, &mut rows, &theme, cx)),
            );
        // Closing the last branch can remove a suffix without shifting any rows.
        rows.order.truncate(rows.index);
        self.rows = rows.order;
        body
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::RefCell, rc::Rc};

    fn key(window: &mut gpui::VisualTestContext, key: &str, down: bool, is_held: bool) {
        window.update(|window, cx| {
            window.draw(cx);
            let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap();
            let event = if down {
                gpui::PlatformInput::KeyDown(gpui::KeyDownEvent {
                    keystroke,
                    is_held,
                    prefer_character_input: false,
                })
            } else {
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke })
            };
            window.dispatch_event(event, cx);
            window.draw(cx);
        });
    }

    #[test]
    fn deep_branches_only_mount_visible_rows_and_restore_parent_focus()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        for checkable in [false, true] {
            let branch = (0..128)
                .rev()
                .fold(TreeNode::new("leaf", "Leaf"), |node, i| {
                    TreeNode::new(format!("branch-{i}"), "Branch").child(node)
                });
            let handle = app.add_window(move |_, _| {
                Tree::new(vec![branch, TreeNode::new("sibling", "Sibling")])
                    .show_checkbox(checkable)
            });
            let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
            window.update(|window, cx| {
                window.draw(cx);
                window.focus_next(cx);
            });
            let check = |window: &mut gpui::VisualTestContext, expected: &str, count| {
                handle.update(window, |tree, window, _| {
                    assert_eq!(tree.rows.len(), count);
                    let row = tree.rows.iter().find(|(_, focus)| focus.is_focused(window));
                    assert_eq!(row.map(|(id, _)| id.as_ref()), Some(expected));
                })
            };
            let press = |window: &mut gpui::VisualTestContext, name| {
                key(window, name, true, false);
                key(window, name, false, false);
            };
            check(&mut window, "branch-0", 2)?;
            press(&mut window, "end");
            let sibling = window
                .update(|window, cx| window.focused(cx))
                .ok_or("missing sibling")?;
            press(&mut window, "home");
            // Expand only a small prefix of a much deeper chain.
            for i in 0..8 {
                press(&mut window, "right");
                check(&mut window, &format!("branch-{i}"), i + 3)?;
                press(&mut window, "right");
                check(&mut window, &format!("branch-{}", i + 1), i + 3)?;
            }
            press(&mut window, "left");
            check(&mut window, "branch-7", 10)?;
            press(&mut window, "left");
            check(&mut window, "branch-7", 9)?;
            press(&mut window, "down");
            check(&mut window, "sibling", 9)?;
            assert!(window.update(|window, _| sibling.is_focused(window)));
            press(&mut window, "up");
            check(&mut window, "branch-7", 9)?;
            let bounds = window
                .debug_bounds("tree-row-branch-0")
                .ok_or("missing root")?;
            let arrow = gpui::point(bounds.left() + px(10.), bounds.top() + px(4.));
            // Releasing a different button cannot close the branch or select the row.
            window.simulate_mouse_down(arrow, gpui::MouseButton::Left, gpui::Modifiers::none());
            window.simulate_mouse_up(arrow, gpui::MouseButton::Right, gpui::Modifiers::none());
            window.simulate_mouse_up(arrow, gpui::MouseButton::Left, gpui::Modifiers::none());
            window.update(|window, cx| window.draw(cx));
            assert!(window.debug_bounds("tree-row-branch-1").is_some());
            window.simulate_click(arrow, gpui::Modifiers::none());
            window.update(|window, cx| window.draw(cx));
            check(&mut window, "branch-0", 2)?;
            assert!(window.debug_bounds("tree-row-branch-1").is_none());
            handle.update(&mut window, |tree, _, _| {
                assert!(tree.selected_keys.is_empty())
            })?;
            press(&mut window, "space");
            handle.update(&mut window, |tree, _, _| {
                assert!(tree.selected_keys.contains("branch-0"));
                assert_eq!(tree.expanded_keys.contains("branch-0"), !checkable);
            })?;
        }
        app.quit();
        Ok(())
    }

    #[gpui::test]
    fn checkbox_click_toggles_selection_once_without_expanding(cx: &mut gpui::TestAppContext) {
        let result = check_checkbox_click_toggles_selection_once_without_expanding(cx);
        assert!(result.is_ok(), "{result:?}");
    }

    fn check_checkbox_click_toggles_selection_once_without_expanding(
        cx: &mut gpui::TestAppContext,
    ) -> Result<(), Box<dyn std::error::Error>> {
        cx.update(crate::init_liora);
        for multiple in [false, true] {
            let clicks = Rc::new(RefCell::new(Vec::new()));
            let handle = cx.add_window({
                let clicks = clicks.clone();
                move |_, _| {
                    Tree::new(vec![
                        TreeNode::new("parent", "Parent").child(TreeNode::new("child", "Child")),
                        TreeNode::new("other", "Other"),
                    ])
                    .show_checkbox(true)
                    .multiple(multiple)
                    .on_node_click(move |id, _, _| clicks.borrow_mut().push(id))
                }
            });
            let mut window = gpui::VisualTestContext::from_window(handle.into(), cx);
            window.update(|window, cx| {
                window.draw(cx);
                window.focus_next(cx);
                window.draw(cx);
            });
            let first_focus = window
                .update(|window, cx| window.focused(cx))
                .ok_or_else(|| std::io::Error::other("first checkbox must be focused"))?;
            for activation in ["enter", "space"] {
                key(&mut window, activation, true, false);
                key(&mut window, "tab", true, false);
                key(&mut window, "tab", false, false);
                assert_ne!(
                    window
                        .update(|window, cx| window.focused(cx))
                        .ok_or_else(|| std::io::Error::other("checkbox must be focused"))?,
                    first_focus
                );
                key(&mut window, activation, true, true);
                key(&mut window, activation, false, false);
                handle.update(&mut window, |tree, _, _| {
                    assert!(tree.selected_keys.is_empty());
                    assert!(tree.expanded_keys.is_empty());
                })?;
                assert!(clicks.borrow().is_empty());

                for checked in [true, false] {
                    key(&mut window, activation, true, false);
                    key(&mut window, activation, false, false);
                    handle.update(&mut window, |tree, _, _| {
                        assert_eq!(tree.selected_keys.contains("other"), checked);
                        assert_eq!(tree.selected_keys.len(), usize::from(checked));
                        assert!(tree.expanded_keys.is_empty());
                    })?;
                }
                assert_eq!(*clicks.borrow(), ["other", "other"]);
                clicks.borrow_mut().clear();
                key(&mut window, "shift-tab", true, false);
                key(&mut window, "shift-tab", false, false);
                assert_eq!(
                    window
                        .update(|window, cx| window.focused(cx))
                        .ok_or_else(|| std::io::Error::other("checkbox must be focused"))?,
                    first_focus
                );
            }

            let parent = window
                .debug_bounds("tree-checkbox-parent")
                .ok_or_else(|| std::io::Error::other("parent checkbox must be visible"))?;
            for right_down in [false, true] {
                window.simulate_mouse_down(
                    parent.center(),
                    gpui::MouseButton::Left,
                    gpui::Modifiers::none(),
                );
                if right_down {
                    window.simulate_mouse_down(
                        parent.center(),
                        gpui::MouseButton::Right,
                        gpui::Modifiers::none(),
                    );
                }
                window.simulate_mouse_up(
                    parent.center(),
                    gpui::MouseButton::Right,
                    gpui::Modifiers::none(),
                );
                handle.update(&mut window, |tree, _, _| {
                    assert!(tree.selected_keys.is_empty());
                    assert!(tree.expanded_keys.is_empty());
                })?;
                assert!(clicks.borrow().is_empty());
                // Do not redraw between releases: the row must consume its rejected click too.
                window.simulate_mouse_up(
                    parent.center(),
                    gpui::MouseButton::Left,
                    gpui::Modifiers::none(),
                );
                window.update(|window, cx| window.draw(cx));
                handle.update(&mut window, |tree, _, _| {
                    assert!(tree.selected_keys.is_empty());
                    assert!(tree.expanded_keys.is_empty());
                })?;
                assert!(clicks.borrow().is_empty());

                for checked in [true, false] {
                    window.simulate_click(parent.center(), gpui::Modifiers::none());
                    window.update(|window, cx| window.draw(cx));
                    handle.update(&mut window, |tree, _, _| {
                        assert_eq!(tree.selected_keys.contains("parent"), checked);
                        assert_eq!(tree.selected_keys.len(), usize::from(checked));
                        assert!(tree.expanded_keys.is_empty());
                    })?;
                }
                assert_eq!(*clicks.borrow(), ["parent", "parent"]);
                clicks.borrow_mut().clear();
            }
            for (node, traversal) in [
                ("parent", None),
                ("other", Some("tab")),
                ("parent", Some("shift-tab")),
            ] {
                if let Some(key) = traversal {
                    window.simulate_keystrokes(key);
                    window.update(|window, cx| window.draw(cx));
                }
                for (key, checked) in [("space", true), ("enter", false)] {
                    window.simulate_keystrokes(key);
                    window.update(|window, cx| {
                        let keystroke =
                            gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap();
                        window.dispatch_event(
                            gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                            cx,
                        );
                        window.draw(cx);
                    });
                    handle.update(&mut window, |tree, _, _| {
                        assert_eq!(tree.selected_keys.contains(node), checked);
                        assert_eq!(tree.selected_keys.len(), usize::from(checked));
                        assert!(tree.expanded_keys.is_empty());
                    })?;
                }
            }

            for (selector, expected) in [
                ("tree-checkbox-parent", vec!["parent"]),
                ("tree-checkbox-parent", vec![]),
                ("tree-checkbox-other", vec!["other"]),
                (
                    "tree-checkbox-parent",
                    if multiple {
                        vec!["other", "parent"]
                    } else {
                        vec!["parent"]
                    },
                ),
            ] {
                let bounds = window
                    .debug_bounds(selector)
                    .ok_or_else(|| std::io::Error::other("checkbox must be visible"))?;
                window.simulate_click(bounds.center(), gpui::Modifiers::none());
                window.update(|window, cx| window.draw(cx));
                handle.update(&mut window, |tree, _, _| {
                    let mut selected = tree
                        .selected_keys
                        .iter()
                        .map(|id| id.as_ref())
                        .collect::<Vec<_>>();
                    selected.sort_unstable();
                    assert_eq!(selected, expected);
                    assert!(
                        tree.expanded_keys.is_empty(),
                        "checkbox must not expand the parent"
                    );
                    assert!(
                        !tree.selected_keys.contains("child"),
                        "selection must not cascade"
                    );
                })?;
            }
            assert_eq!(
                *clicks.borrow(),
                [
                    "parent", "parent", "other", "other", "parent", "parent", "parent", "parent",
                    "other", "parent"
                ]
            );
        }
        Ok(())
    }
}
