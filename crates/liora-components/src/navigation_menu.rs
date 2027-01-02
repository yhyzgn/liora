//! Navigation NavigationMenu module.
//!
//! This public module implements the Liora navigation menu component with items, groups, and submenus. Interactive rows retain native Tab focus and activate with Enter or Space. It keeps the reusable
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
use crate::{Popover, motion::pop_in};
use gpui::{
    AnyElement, App, Context, IntoElement, MouseButton, Render, SharedString, Window, div,
    prelude::*, px,
};
use liora_core::{Config, Placement};
use liora_icons::Icon;
use liora_icons_lucide::IconName;
use std::{collections::HashSet, rc::Rc};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
/// Options that control menu mode behavior.
pub enum NavigationMenuMode {
    #[default]
    /// Lays out content in the vertical direction.
    Vertical,
    /// Lays out content in the horizontal direction.
    Horizontal,
}

#[derive(Clone, PartialEq, Eq)]
/// Options that control menu node behavior.
pub enum NavigationMenuNode {
    /// Uses the `Item` option for `NavigationMenuNode`.
    Item(NavigationMenuItem),
    /// Uses the `NavigationSubMenu` option for `NavigationMenuNode`.
    NavigationSubMenu(NavigationSubMenu),
    /// Uses the `Group` option for `NavigationMenuNode`.
    Group(NavigationMenuGroup),
}

#[derive(Clone, PartialEq, Eq)]
/// Data model used by menu item rendering.
pub struct NavigationMenuItem {
    /// Stable identifier used for GPUI state, callbacks, and automation.
    pub id: SharedString,
    /// User-facing label rendered for this item.
    pub label: SharedString,
    /// Optional icon rendered with the item.
    pub icon: Option<IconName>,
}

#[derive(Clone, PartialEq, Eq)]
/// Fluent native GPUI component for rendering Liora navigation sub menu.
pub struct NavigationSubMenu {
    /// Stable identifier used for GPUI state, callbacks, and automation.
    pub id: SharedString,
    /// User-facing label rendered for this item.
    pub label: SharedString,
    /// Optional icon rendered with the item.
    pub icon: Option<IconName>,
    /// Nested child items rendered beneath this item.
    pub children: Vec<NavigationMenuNode>,
}

#[derive(Clone, PartialEq, Eq)]
/// Fluent native GPUI component for rendering Liora navigation menu item group.
pub struct NavigationMenuGroup {
    /// Primary heading or title text displayed by the component.
    pub title: SharedString,
    /// Nested child items rendered beneath this item.
    pub children: Vec<NavigationMenuNode>,
}

/// Fluent native GPUI component for rendering Liora navigation menu.
pub struct NavigationMenu {
    id: SharedString,
    mode: NavigationMenuMode,
    scrollable: bool,
    is_collapsed: bool,
    active_index: Option<SharedString>,
    opened_submenus: HashSet<SharedString>,
    items: Vec<NavigationMenuNode>,
    on_select: Option<Rc<dyn Fn(SharedString, &mut Window, &mut App) + 'static>>,
    close_on_escape: bool,
}

impl NavigationMenu {
    /// Creates `NavigationMenu` with default theme-driven styling and no optional callbacks attached.
    pub fn new() -> Self {
        Self {
            id: liora_core::unique_id("menu"),
            mode: NavigationMenuMode::Vertical,
            scrollable: false,
            is_collapsed: false,
            active_index: None,
            opened_submenus: HashSet::new(),
            items: vec![],
            on_select: None,
            close_on_escape: true,
        }
    }

    /// Assigns a stable element id used by GPUI state, hit testing, and automated interaction tests.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = id.into();
        self
    }

    /// Selects the rendering mode used by this component.
    pub fn mode(mut self, mode: NavigationMenuMode) -> Self {
        self.mode = mode;
        self
    }

    /// Enables an internal vertical scroll region.
    ///
    /// Leave this disabled when the menu is hosted by [`crate::Sidebar`], which
    /// already owns the scrollable content region. This avoids nested scroll
    /// hitboxes and keeps pointer/scroll dispatch on a single owner.
    pub fn scrollable(mut self) -> Self {
        self.scrollable = true;
        self
    }

    /// Sets the collapse value used by the component.
    pub fn collapse(mut self, collapsed: bool) -> Self {
        self.is_collapsed = collapsed;
        self
    }

    /// Sets the initially active menu item.
    pub fn default_active(mut self, index: impl Into<SharedString>) -> Self {
        self.active_index = Some(index.into());
        self
    }

    /// Registers a callback that runs when select occurs.
    pub fn on_select(mut self, f: impl Fn(SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }

    /// Replaces the rendered menu items while preserving focus, callbacks, and submenu state.
    pub fn set_items(&mut self, items: Vec<NavigationMenuNode>, cx: &mut Context<Self>) {
        if self.items == items {
            return;
        }
        self.items = items;
        cx.notify();
    }

    /// Updates the active item without rebuilding the menu entity.
    pub fn set_active_index(&mut self, index: impl Into<SharedString>, cx: &mut Context<Self>) {
        let index = index.into();
        if self.active_index.as_ref() == Some(&index) {
            return;
        }
        self.active_index = Some(index);
        cx.notify();
    }

    /// Toggles whether the popup closes when escape occurs.
    pub fn close_on_escape(mut self, close: bool) -> Self {
        self.close_on_escape = close;
        self
    }

    /// Replaces all menu nodes while constructing a menu.
    pub fn with_items(mut self, items: Vec<NavigationMenuNode>) -> Self {
        self.items = items;
        self
    }

    /// Performs the item operation used by this component.
    pub fn item(
        mut self,
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        icon: Option<IconName>,
    ) -> Self {
        self.items
            .push(NavigationMenuNode::Item(NavigationMenuItem {
                id: id.into(),
                label: label.into(),
                icon,
            }));
        self
    }

    /// Creates a tray menu submenu item specification.
    pub fn submenu<F>(
        mut self,
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        icon: Option<IconName>,
        f: F,
    ) -> Self
    where
        F: FnOnce(SubMenuBuilder) -> SubMenuBuilder,
    {
        let builder = SubMenuBuilder {
            id: id.into(),
            label: label.into(),
            icon,
            children: vec![],
        };
        let result = f(builder);
        self.items
            .push(NavigationMenuNode::NavigationSubMenu(NavigationSubMenu {
                id: result.id,
                label: result.label,
                icon: result.icon,
                children: result.children,
            }));
        self
    }

    /// Sets the group value used by the component.
    pub fn group<F>(mut self, title: impl Into<SharedString>, f: F) -> Self
    where
        F: FnOnce(MenuGroupBuilder) -> MenuGroupBuilder,
    {
        let builder = MenuGroupBuilder {
            title: title.into(),
            children: vec![],
        };
        let result = f(builder);
        self.items
            .push(NavigationMenuNode::Group(NavigationMenuGroup {
                title: result.title,
                children: result.children,
            }));
        self
    }

    fn toggle_submenu(&mut self, id: SharedString, cx: &mut Context<Self>) {
        if self.opened_submenus.contains(&id) {
            self.opened_submenus.remove(&id);
        } else {
            self.opened_submenus.insert(id);
        }
        cx.notify();
    }

    fn select_item(
        menu: &gpui::Entity<Self>,
        id: &SharedString,
        window: &mut Window,
        cx: &mut App,
    ) {
        let on_select = menu.update(cx, |this, cx| {
            this.set_active_index(id.clone(), cx);
            this.on_select.clone()
        });
        // Controlled callers may read or update this menu during selection.
        if let Some(on_select) = on_select {
            on_select(id.clone(), window, cx);
        }
    }

    fn selectable_row(
        row: gpui::Stateful<gpui::Div>,
        id: SharedString,
        cx: &Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let menu = cx.weak_entity();
        // Commit inline menu activation on primary release (or keyboard/touch)
        // so dragging out of the row cancels selection like native desktop menus.
        row.on_click(move |event, window, cx| {
            let is_primary_or_keyboard = match event {
                gpui::ClickEvent::Mouse(mouse) => {
                    mouse.down.button == MouseButton::Left && mouse.up.button == MouseButton::Left
                }
                gpui::ClickEvent::Keyboard(_) | gpui::ClickEvent::Touch(_) => true,
            };
            if !is_primary_or_keyboard {
                return;
            }
            if let Some(menu) = menu.upgrade() {
                Self::select_item(&menu, &id, window, cx);
            }
            cx.stop_propagation();
        })
    }

    fn focusable_row(
        id: gpui::ElementId,
        label: SharedString,
        window: &mut Window,
        cx: &mut App,
    ) -> gpui::Stateful<gpui::Div> {
        let focus = window.with_global_id(id.clone(), |global_id, window| {
            window.with_element_state::<gpui::FocusHandle, _>(global_id, |previous, _| {
                let focus =
                    previous.unwrap_or_else(|| cx.focus_handle().tab_stop(true).tab_index(0));
                (focus.clone(), focus)
            })
        });
        let focus_border = cx.global::<Config>().theme.primary.base;
        div()
            .id(id)
            .role(gpui::Role::Button)
            .aria_label(label)
            .track_focus(&focus)
            .tab_index(0)
            // Reserve a transparent 2 px outline so keyboard navigation has a clear,
            // non-shifting focus indicator without appearing on mouse clicks.
            .border_2()
            .border_color(gpui::transparent_black())
            .focus_visible(move |style| style.border_color(focus_border))
            .on_key_down(|event, window, cx| {
                let modifiers = event.keystroke.modifiers;
                if event.keystroke.key == "tab"
                    && !modifiers.control
                    && !modifiers.alt
                    && !modifiers.platform
                    && !modifiers.function
                {
                    if modifiers.shift {
                        window.focus_prev(cx);
                    } else {
                        window.focus_next(cx);
                    }
                    window.prevent_default();
                    cx.stop_propagation();
                } else if !modifiers.modified()
                    && matches!(event.keystroke.key.as_str(), "enter" | "space")
                {
                    // Native key-up synthesizes the single activation click.
                    cx.stop_propagation();
                }
            })
    }

    fn activate_popover(event: &gpui::ClickEvent, window: &mut Window, cx: &mut App) {
        if matches!(event, gpui::ClickEvent::Keyboard(_)) {
            if let Some(origin) = window.focused(cx) {
                origin.dispatch_action(
                    &crate::button::ButtonKeyboardActivate {
                        origin: origin.clone(),
                    },
                    window,
                    cx,
                );
            }
            cx.stop_propagation();
        }
    }

    fn find_submenu<'a>(
        items: &'a [NavigationMenuNode],
        id: &SharedString,
    ) -> Option<&'a NavigationSubMenu> {
        items.iter().find_map(|node| match node {
            NavigationMenuNode::NavigationSubMenu(submenu) if submenu.id == *id => Some(submenu),
            NavigationMenuNode::NavigationSubMenu(submenu) => {
                Self::find_submenu(&submenu.children, id)
            }
            NavigationMenuNode::Group(group) => Self::find_submenu(&group.children, id),
            NavigationMenuNode::Item(_) => None,
        })
    }

    // Popup contents remain vertical and expanded independently of the outer menu mode.
    fn render_popup_node(
        node: &NavigationMenuNode,
        depth: u32,
        theme: &liora_theme::Theme,
        menu: &gpui::Entity<Self>,
        popover_id: &SharedString,
        window: &mut Window,
        cx: &mut Context<crate::popover::PopoverView>,
    ) -> AnyElement {
        match node {
            NavigationMenuNode::Item(item) => {
                let id = item.id.clone();
                let is_active = menu.read(cx).active_index.as_ref() == Some(&id);
                let item_color = if is_active {
                    theme.primary.base
                } else {
                    theme.neutral.text_1
                };
                let menu = menu.clone();
                let popover_id = popover_id.clone();
                Self::focusable_row(
                    element_id(format!("{}-item-{}", popover_id, id)),
                    item.label.clone(),
                    window,
                    cx,
                )
                .when(is_active, |s| {
                    s.a11y_synthetic_children(|builder| {
                        builder
                            .parent_node()
                            .set_aria_current(gpui::accesskit::AriaCurrent::Page);
                    })
                })
                .debug_selector({
                    let label = item.label.clone();
                    move || label.to_string()
                })
                .cursor_pointer()
                .block_mouse_except_scroll()
                .flex()
                .flex_none()
                .flex_row()
                .items_center()
                .gap_2()
                .w_full()
                .px_3()
                .pl(px(12.0 + depth as f32 * 20.0))
                .py_2()
                .rounded(px(theme.radius.sm))
                .text_color(item_color)
                .bg(if is_active {
                    theme.primary.base.opacity(0.1)
                } else {
                    gpui::transparent_black()
                })
                .hover(|s| s.bg(theme.neutral.hover))
                .on_click(move |event, window, cx| {
                    Self::select_item(&menu, &id, window, cx);
                    liora_core::clear_popover(&popover_id, cx);
                    if matches!(event, gpui::ClickEvent::Keyboard(_)) {
                        cx.stop_propagation();
                    }
                })
                .when_some(item.icon, |s, icon| {
                    s.child(Icon::new(icon).size(px(16.0)).color(item_color))
                })
                .child(div().text_sm().child(item.label.clone()))
                .into_any_element()
            }
            NavigationMenuNode::NavigationSubMenu(submenu) => {
                let id = submenu.id.clone();
                let is_open = menu.read(cx).opened_submenus.contains(&id);
                let toggle_menu = menu.clone();
                div()
                    .flex()
                    .flex_none()
                    .flex_col()
                    .child(
                        Self::focusable_row(
                            element_id(format!("{}-submenu-{}", popover_id, id)),
                            submenu.label.clone(),
                            window,
                            cx,
                        )
                        .aria_expanded(is_open)
                        .debug_selector({
                            let label = submenu.label.clone();
                            move || label.to_string()
                        })
                        .cursor_pointer()
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap_2()
                        .w_full()
                        .px_3()
                        .pl(px(12.0 + depth as f32 * 20.0))
                        .py_2()
                        .rounded(px(theme.radius.sm))
                        .text_color(theme.neutral.text_1)
                        .hover(|s| s.bg(theme.neutral.hover))
                        .on_click(cx.listener(move |_, event, _, cx| {
                            toggle_menu.update(cx, |this, cx| this.toggle_submenu(id.clone(), cx));
                            cx.notify();
                            if matches!(event, gpui::ClickEvent::Keyboard(_)) {
                                cx.stop_propagation();
                            }
                        }))
                        .when_some(submenu.icon, |s, icon| {
                            s.child(Icon::new(icon).size(px(16.0)).color(theme.neutral.text_1))
                        })
                        .child(div().flex_1().text_sm().child(submenu.label.clone()))
                        .child(
                            Icon::new(if is_open {
                                IconName::ChevronDown
                            } else {
                                IconName::ChevronRight
                            })
                            .size(px(12.0))
                            .color(theme.neutral.text_1),
                        ),
                    )
                    .when(is_open, |s| {
                        s.child(pop_in(
                            element_id(format!("{}-submenu-motion-{}", popover_id, submenu.id)),
                            div()
                                .flex()
                                .flex_col()
                                .children(submenu.children.iter().map(|node| {
                                    Self::render_popup_node(
                                        node,
                                        depth + 1,
                                        theme,
                                        menu,
                                        popover_id,
                                        window,
                                        cx,
                                    )
                                })),
                        ))
                    })
                    .into_any_element()
            }
            NavigationMenuNode::Group(group) => div()
                .flex()
                .flex_none()
                .flex_col()
                .child(
                    div()
                        .debug_selector({
                            let title = group.title.clone();
                            move || title.to_string()
                        })
                        .pl(px(12.0 + depth as f32 * 20.0))
                        .py_2()
                        .text_xs()
                        .text_color(theme.neutral.text_3)
                        .child(group.title.clone()),
                )
                .children(group.children.iter().map(|node| {
                    Self::render_popup_node(node, depth, theme, menu, popover_id, window, cx)
                }))
                .into_any_element(),
        }
    }

    fn render_node(
        &self,
        node: &NavigationMenuNode,
        depth: u32,
        theme: &liora_theme::Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        match self.mode {
            NavigationMenuMode::Vertical => match node {
                NavigationMenuNode::Item(item) => {
                    self.render_vertical_item(item, depth, theme, window, cx)
                }
                NavigationMenuNode::NavigationSubMenu(submenu) => {
                    self.render_vertical_submenu(submenu, depth, theme, window, cx)
                }
                NavigationMenuNode::Group(group) => {
                    self.render_vertical_group(group, depth, theme, window, cx)
                }
            },
            NavigationMenuMode::Horizontal => match node {
                NavigationMenuNode::Item(item) => {
                    self.render_horizontal_item(item, theme, window, cx)
                }
                NavigationMenuNode::NavigationSubMenu(submenu) => {
                    self.render_horizontal_submenu(submenu, theme, window, cx)
                }
                NavigationMenuNode::Group(group) => {
                    self.render_vertical_group(group, depth, theme, window, cx)
                }
            },
        }
    }

    fn render_vertical_item(
        &self,
        item: &NavigationMenuItem,
        depth: u32,
        theme: &liora_theme::Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = item.id.clone();
        let is_active = self.active_index.as_ref() == Some(&id);
        let item_color = if is_active {
            theme.primary.base
        } else {
            theme.neutral.text_1
        };
        let padding_left = if self.is_collapsed {
            px(0.0)
        } else {
            px(20.0 + (depth as f32 * 20.0))
        };

        Self::focusable_row(
            element_id(format!("{}-item-{}", self.id, id)),
            item.label.clone(),
            window,
            cx,
        )
        .when(is_active, |s| {
            s.a11y_synthetic_children(|builder| {
                builder
                    .parent_node()
                    .set_aria_current(gpui::accesskit::AriaCurrent::Page);
            })
        })
        .cursor_pointer()
        .block_mouse_except_scroll()
        .flex()
        .flex_none()
        .flex_row()
        .items_center()
        .justify_center()
        .when(!self.is_collapsed, |s| s.justify_start())
        .w_full()
        .h(px(50.0))
        .pl(padding_left)
        .pr(if self.is_collapsed { px(0.0) } else { px(16.0) })
        .text_color(item_color)
        .bg(if is_active {
            theme.primary.base.opacity(0.1)
        } else {
            gpui::transparent_black()
        })
        .hover(|s| s.bg(theme.neutral.hover))
        .map(|row| Self::selectable_row(row, id, cx))
        .when_some(item.icon, |s, icon| {
            s.child(Icon::new(icon).size(px(18.0)).color(item_color))
        })
        .when(!self.is_collapsed, |s| {
            s.child(div().ml_2().text_sm().child(item.label.clone()))
        })
        .into_any_element()
    }

    fn render_vertical_submenu(
        &self,
        submenu: &NavigationSubMenu,
        depth: u32,
        theme: &liora_theme::Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = submenu.id.clone();
        let is_open = self.opened_submenus.contains(&id);
        let submenu_color = theme.neutral.text_1;
        let padding_left = if self.is_collapsed {
            px(0.0)
        } else {
            px(20.0 + (depth as f32 * 20.0))
        };

        if self.is_collapsed {
            let menu_handle = cx.entity().clone();
            let popover_id: SharedString = format!("{}-collapsed-popover-{}", self.id, id).into();
            let is_expanded = liora_core::is_popover_active(&popover_id, cx);
            Popover::new(
                Self::focusable_row(
                    element_id(format!("{}-collapsed-submenu-{}", self.id, id)),
                    submenu.label.clone(),
                    window,
                    cx,
                )
                .aria_expanded(is_expanded)
                .on_click(Self::activate_popover)
                .cursor_pointer()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .w_full()
                .h(px(50.0))
                .text_color(submenu_color)
                .hover(|s| s.bg(theme.neutral.hover))
                .when_some(submenu.icon, |s, icon| {
                    s.child(Icon::new(icon).size(px(18.0)).color(submenu_color))
                })
                .when(submenu.icon.is_none(), |s| {
                    s.child(
                        div().text_sm().child(
                            submenu
                                .label
                                .clone()
                                .to_string()
                                .chars()
                                .next()
                                .unwrap_or('?')
                                .to_string(),
                        ),
                    )
                }),
            )
            .id(popover_id.clone())
            .close_on_escape(self.close_on_escape)
            .placement(Placement::RightStart)
            .flush_content()
            .content({
                move |_window, _cx| {
                    let children = Self::find_submenu(&menu_handle.read(_cx).items, &id)
                        .map(|submenu| submenu.children.clone())
                        .unwrap_or_default();
                    let theme = _cx.global::<Config>().theme.clone();
                    let menu_handle = menu_handle.clone();
                    div()
                        .id(element_id(format!(
                            "menu-sub-popover-content-{}",
                            menu_handle.entity_id()
                        )))
                        .cursor_default()
                        .occlude()
                        .on_hover(|_, _, cx| {
                            cx.stop_propagation();
                        })
                        .on_mouse_move(|_, _, cx| {
                            cx.stop_propagation();
                        })
                        .flex()
                        .flex_col()
                        .p_1()
                        .min_w(px(160.0))
                        .children(children.iter().map(|node| {
                            Self::render_popup_node(
                                node,
                                0,
                                &theme,
                                &menu_handle,
                                &popover_id,
                                _window,
                                _cx,
                            )
                        }))
                }
            })
            .into_any_element()
        } else {
            let toggle_id = id.clone();
            div()
                .flex()
                .flex_none()
                .flex_col()
                .child(
                    Self::focusable_row(
                        element_id(format!("{}-submenu-{}", self.id, id)),
                        submenu.label.clone(),
                        window,
                        cx,
                    )
                    .aria_expanded(is_open)
                    .cursor_pointer()
                    .flex()
                    .flex_none()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .w_full()
                    .h(px(50.0))
                    .pl(padding_left)
                    .pr_4()
                    .text_color(submenu_color)
                    .hover(|s| s.bg(theme.neutral.hover))
                    .on_click(cx.listener(move |this, event, _, cx| {
                        this.toggle_submenu(toggle_id.clone(), cx);
                        if matches!(event, gpui::ClickEvent::Keyboard(_)) {
                            cx.stop_propagation();
                        }
                    }))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .when_some(submenu.icon, |s, icon| {
                                s.child(Icon::new(icon).size(px(18.0)).color(submenu_color))
                            })
                            .child(div().text_sm().child(submenu.label.clone())),
                    )
                    .child(
                        Icon::new(if is_open {
                            IconName::ChevronDown
                        } else {
                            IconName::ChevronRight
                        })
                        .size(px(14.0))
                        .color(submenu_color),
                    ),
                )
                .when(is_open, |s| {
                    s.child(pop_in(
                        element_id(format!("{}-submenu-motion-{}", self.id, id)),
                        div().flex().flex_col().children(
                            submenu
                                .children
                                .iter()
                                .map(|child| self.render_node(child, depth + 1, theme, window, cx)),
                        ),
                    ))
                })
                .into_any_element()
        }
    }

    fn render_vertical_group(
        &self,
        group: &NavigationMenuGroup,
        depth: u32,
        theme: &liora_theme::Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if self.is_collapsed {
            return div().into_any_element();
        }
        let padding_left = px(20.0 + (depth as f32 * 20.0));

        div()
            .flex()
            .flex_none()
            .flex_col()
            .child(
                div()
                    .flex_none()
                    .h(px(30.0))
                    .pl(padding_left)
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.neutral.text_3)
                            .child(group.title.clone()),
                    ),
            )
            .children(
                group
                    .children
                    .iter()
                    .map(|child| self.render_node(child, depth, theme, window, cx)),
            )
            .into_any_element()
    }

    fn render_horizontal_item(
        &self,
        item: &NavigationMenuItem,
        theme: &liora_theme::Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = item.id.clone();
        let is_active = self.active_index.as_ref() == Some(&id);
        let item_color = if is_active {
            theme.primary.base
        } else {
            theme.neutral.text_1
        };

        Self::focusable_row(
            element_id(format!("{}-horizontal-item-{}", self.id, id)),
            item.label.clone(),
            window,
            cx,
        )
        .when(is_active, |s| {
            s.a11y_synthetic_children(|builder| {
                builder
                    .parent_node()
                    .set_aria_current(gpui::accesskit::AriaCurrent::Page);
            })
        })
        .cursor_pointer()
        .block_mouse_except_scroll()
        .flex()
        .flex_row()
        .items_center()
        .gap_2()
        .h(px(60.0))
        .px_5()
        .text_color(item_color)
        .border_b_2()
        .border_color(if is_active {
            theme.primary.base
        } else {
            gpui::transparent_black()
        })
        .hover(|s| s.bg(theme.neutral.hover))
        .map(|row| Self::selectable_row(row, id, cx))
        .when_some(item.icon, |s, icon| {
            s.child(Icon::new(icon).size(px(18.0)).color(item_color))
        })
        .child(div().text_sm().child(item.label.clone()))
        .into_any_element()
    }

    fn render_horizontal_submenu(
        &self,
        submenu: &NavigationSubMenu,
        theme: &liora_theme::Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = submenu.id.clone();
        let menu_handle = cx.entity().clone();
        let submenu_color = theme.neutral.text_1;
        let popover_id: SharedString = format!("{}-horizontal-popover-{}", self.id, id).into();
        let is_expanded = liora_core::is_popover_active(&popover_id, cx);

        Popover::new(
            Self::focusable_row(
                element_id(format!("{}-horizontal-submenu-{}", self.id, id)),
                submenu.label.clone(),
                window,
                cx,
            )
            .aria_expanded(is_expanded)
            .on_click(Self::activate_popover)
            .cursor_pointer()
            .flex()
            .flex_row()
            .items_center()
            .gap_1()
            .h(px(60.0))
            .px_5()
            .text_color(submenu_color)
            .hover(|s| s.bg(theme.neutral.hover))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .when_some(submenu.icon, |s, icon| {
                        s.child(Icon::new(icon).size(px(18.0)).color(submenu_color))
                    })
                    .child(div().text_sm().child(submenu.label.clone()))
                    .child(
                        Icon::new(IconName::ChevronDown)
                            .size(px(12.0))
                            .color(submenu_color),
                    ),
            ),
        )
        .id(popover_id.clone())
        .close_on_escape(self.close_on_escape)
        .placement(Placement::BottomStart)
        .flush_content()
        .content({
            move |_window, _cx| {
                let children = Self::find_submenu(&menu_handle.read(_cx).items, &id)
                    .map(|submenu| submenu.children.clone())
                    .unwrap_or_default();
                let theme = _cx.global::<Config>().theme.clone();
                let menu_handle = menu_handle.clone();
                div()
                    .id(element_id(format!(
                        "menu-horiz-popover-content-{}",
                        menu_handle.entity_id()
                    )))
                    .cursor_default()
                    .occlude()
                    .on_hover(|_, _, cx| {
                        cx.stop_propagation();
                    })
                    .on_mouse_move(|_, _, cx| {
                        cx.stop_propagation();
                    })
                    .flex()
                    .flex_col()
                    .p_1()
                    .min_w(px(160.0))
                    .children(children.iter().map(|node| {
                        Self::render_popup_node(
                            node,
                            0,
                            &theme,
                            &menu_handle,
                            &popover_id,
                            _window,
                            _cx,
                        )
                    }))
            }
        })
        .into_any_element()
    }
}

/// Fluent native GPUI component for rendering Liora sub menu builder.
pub struct SubMenuBuilder {
    /// Stable identifier used for GPUI state, callbacks, and automation.
    pub id: SharedString,
    /// User-facing label rendered for this item.
    pub label: SharedString,
    /// Optional icon rendered with the item.
    pub icon: Option<IconName>,
    /// Nested child items rendered beneath this item.
    pub children: Vec<NavigationMenuNode>,
}

impl SubMenuBuilder {
    /// Replaces all child menu nodes while constructing a submenu.
    pub fn with_items(mut self, items: Vec<NavigationMenuNode>) -> Self {
        self.children = items;
        self
    }

    /// Performs the item operation used by this component.
    pub fn item(
        mut self,
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        icon: Option<IconName>,
    ) -> Self {
        self.children
            .push(NavigationMenuNode::Item(NavigationMenuItem {
                id: id.into(),
                label: label.into(),
                icon,
            }));
        self
    }

    /// Creates a tray menu submenu item specification.
    pub fn submenu<F>(
        mut self,
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        icon: Option<IconName>,
        f: F,
    ) -> Self
    where
        F: FnOnce(SubMenuBuilder) -> SubMenuBuilder,
    {
        let builder = SubMenuBuilder {
            id: id.into(),
            label: label.into(),
            icon,
            children: vec![],
        };
        let result = f(builder);
        self.children
            .push(NavigationMenuNode::NavigationSubMenu(NavigationSubMenu {
                id: result.id,
                label: result.label,
                icon: result.icon,
                children: result.children,
            }));
        self
    }

    /// Sets the group value used by the component.
    pub fn group<F>(mut self, title: impl Into<SharedString>, f: F) -> Self
    where
        F: FnOnce(MenuGroupBuilder) -> MenuGroupBuilder,
    {
        let builder = MenuGroupBuilder {
            title: title.into(),
            children: vec![],
        };
        let result = f(builder);
        self.children
            .push(NavigationMenuNode::Group(NavigationMenuGroup {
                title: result.title,
                children: result.children,
            }));
        self
    }
}

/// Fluent native GPUI component for rendering Liora menu group builder.
pub struct MenuGroupBuilder {
    /// Primary heading or title text displayed by the component.
    pub title: SharedString,
    /// Nested child items rendered beneath this item.
    pub children: Vec<NavigationMenuNode>,
}

impl MenuGroupBuilder {
    /// Replaces all child menu nodes while constructing a menu group.
    pub fn with_items(mut self, items: Vec<NavigationMenuNode>) -> Self {
        self.children = items;
        self
    }

    /// Performs the item operation used by this component.
    pub fn item(
        mut self,
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        icon: Option<IconName>,
    ) -> Self {
        self.children
            .push(NavigationMenuNode::Item(NavigationMenuItem {
                id: id.into(),
                label: label.into(),
                icon,
            }));
        self
    }

    /// Creates a tray menu submenu item specification.
    pub fn submenu<F>(
        mut self,
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        icon: Option<IconName>,
        f: F,
    ) -> Self
    where
        F: FnOnce(SubMenuBuilder) -> SubMenuBuilder,
    {
        let builder = SubMenuBuilder {
            id: id.into(),
            label: label.into(),
            icon,
            children: vec![],
        };
        let result = f(builder);
        self.children
            .push(NavigationMenuNode::NavigationSubMenu(NavigationSubMenu {
                id: result.id,
                label: result.label,
                icon: result.icon,
                children: result.children,
            }));
        self
    }
}

impl Render for NavigationMenu {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();

        match self.mode {
            NavigationMenuMode::Vertical => div()
                .id(self.id.clone())
                .role(gpui::Role::Navigation)
                .flex()
                .flex_col()
                .w_full()
                .min_h_0()
                .when(self.scrollable, |s| {
                    s.flex_1()
                        .overflow_y_scroll()
                        .on_scroll(|_, _, cx| cx.stop_propagation())
                })
                .bg(theme.neutral.card)
                .children(
                    self.items
                        .iter()
                        .map(|node| self.render_node(node, 0, &theme, _window, cx)),
                )
                .into_any_element(),
            NavigationMenuMode::Horizontal => div()
                .id(self.id.clone())
                .role(gpui::Role::Navigation)
                .flex()
                .w_full()
                .bg(theme.neutral.card)
                .border_b_1()
                .border_color(theme.neutral.border)
                .flex_row()
                .children(
                    self.items
                        .iter()
                        .map(|node| self.render_node(node, 0, &theme, _window, cx)),
                )
                .into_any_element(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_nodes_are_comparable_so_item_refreshes_can_skip_noops() {
        let items = vec![NavigationMenuNode::Item(NavigationMenuItem {
            id: "one".into(),
            label: "One".into(),
            icon: None,
        })];

        assert!(items == items.clone());
    }

    #[test]
    fn navigation_menu_scroll_builder_is_explicit() {
        assert!(!NavigationMenu::new().scrollable);
        assert!(NavigationMenu::new().scrollable().scrollable);
    }

    struct PopupSurface {
        menu: gpui::Entity<NavigationMenu>,
    }

    impl Render for PopupSurface {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            liora_core::render_active_popover_in_window(window, cx);
            div()
                .relative()
                .size_full()
                .child(
                    div()
                        .w(px(180.0))
                        .debug_selector(|| "navigation-popup-trigger".into())
                        .child(self.menu.clone()),
                )
                .child(crate::PortalLayer)
        }
    }

    fn verify_open_popup_item_replacement(
        mode: NavigationMenuMode,
        collapsed: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        use std::cell::RefCell;

        let mut app = gpui::TestAppContext::single();
        app.update(|cx| crate::init_liora_with_mode(cx, liora_core::ThemeMode::Light));
        let selected = Rc::new(RefCell::new(Vec::new()));
        let callback_selected = selected.clone();
        let menu = app.new(|_| {
            NavigationMenu::new()
                .id("refresh-menu")
                .mode(mode)
                .collapse(collapsed)
                .default_active("keep")
                .submenu("parent", "Parent", None, |submenu| {
                    submenu
                        .item("retired", "Retired item", None)
                        .group("Old group", |group| group.item("keep", "Old label", None))
                })
                .on_select(move |id, _, _| callback_selected.borrow_mut().push(id))
        });
        let root = app.open_window(gpui::size(px(700.0), px(500.0)), |_, _| PopupSurface {
            menu: menu.clone(),
        });
        let mut visual = gpui::VisualTestContext::from_window(root.into(), &app);
        visual.update(|window, cx| window.draw(cx));
        let trigger = visual
            .debug_bounds("navigation-popup-trigger")
            .ok_or("refresh popup trigger missing")?;
        visual.simulate_click(trigger.center(), gpui::Modifiers::none());
        // The entrance animation starts when the popup is first drawn.
        visual.run_until_parked_with_frame();
        visual.advance_clock(std::time::Duration::from_secs(1));
        visual.run_until_parked();
        visual.update(|window, cx| window.draw(cx));
        let retired = visual
            .debug_bounds("Retired item")
            .ok_or("original popup item missing")?;
        let popup = visual.update(|_, cx| {
            cx.global::<liora_core::ActivePopover>().0[0]
                .view
                .entity_id()
        });
        visual.update(|_, cx| {
            menu.update(cx, |menu, cx| {
                menu.set_items(
                    vec![NavigationMenuNode::NavigationSubMenu(NavigationSubMenu {
                        id: "parent".into(),
                        label: "Parent".into(),
                        icon: None,
                        children: vec![
                            NavigationMenuNode::Item(NavigationMenuItem {
                                id: "replacement".into(),
                                label: "Replacement item".into(),
                                icon: None,
                            }),
                            NavigationMenuNode::Group(NavigationMenuGroup {
                                title: "New group".into(),
                                children: vec![NavigationMenuNode::Item(NavigationMenuItem {
                                    id: "keep".into(),
                                    label: "Updated label".into(),
                                    icon: None,
                                })],
                            }),
                        ],
                    })],
                    cx,
                );
            })
        });
        visual.update(|window, cx| window.draw(cx));
        assert!(
            visual.debug_bounds("Retired item").is_none(),
            "removed popup item remains rendered"
        );
        assert!(visual.debug_bounds("Old label").is_none());
        assert!(visual.debug_bounds("Old group").is_none());
        let replacement = visual
            .debug_bounds("Replacement item")
            .ok_or("new item must render in the already-open popup")?;
        let updated = visual
            .debug_bounds("Updated label")
            .ok_or("same-ID item label must refresh inside its group")?;
        assert!(visual.debug_bounds("New group").is_some());
        assert!(
            replacement.contains(&retired.center()),
            "the stale hit position now belongs to the new item"
        );
        visual.update(|window, cx| {
            assert_eq!(
                cx.global::<liora_core::ActivePopover>().0[0]
                    .view
                    .entity_id(),
                popup
            );
            let color =
                gpui::Background::from(cx.global::<Config>().theme.primary.base.opacity(0.1));
            assert!(
                window.painted_quads().iter().any(|quad| {
                    quad.bounds == updated.scale(window.scale_factor())
                        && quad.background == color
                        && !quad.bounds.intersect(&quad.content_mask.bounds).is_empty()
                }),
                "the retained active item must paint with its updated row"
            );
        });
        assert!(
            selected.borrow().is_empty(),
            "replacing items must not select anything"
        );
        visual.simulate_click(retired.center(), gpui::Modifiers::none());
        visual.update(|window, cx| {
            assert_eq!(menu.read(cx).active_index.as_deref(), Some("replacement"));
            assert!(cx.global::<liora_core::ActivePopover>().0.is_empty());
            window.draw(cx);
        });
        assert_eq!(
            selected.borrow().as_slice(),
            &[SharedString::from("replacement")]
        );

        visual.simulate_click(trigger.center(), gpui::Modifiers::none());
        visual.update(|window, cx| window.draw(cx));
        let replacement = visual
            .debug_bounds("Replacement item")
            .ok_or("replacement item missing on reopen")?;
        visual.simulate_mouse_down(
            replacement.center(),
            MouseButton::Left,
            gpui::Modifiers::none(),
        );
        visual.simulate_mouse_up(
            gpui::point(px(650.0), px(450.0)),
            MouseButton::Left,
            gpui::Modifiers::none(),
        );
        // Hold Space across the update to exercise cancellation before key-up.
        visual.simulate_event(crate::gpui_compat::key_down("space"));
        let popup = visual.update(|_, cx| {
            cx.global::<liora_core::ActivePopover>().0[0]
                .view
                .entity_id()
        });
        visual.update(|window, cx| {
            menu.update(cx, |menu, cx| {
                menu.set_items(
                    vec![NavigationMenuNode::NavigationSubMenu(NavigationSubMenu {
                        id: "parent".into(),
                        label: "Parent".into(),
                        icon: None,
                        children: vec![NavigationMenuNode::Item(NavigationMenuItem {
                            id: "keep".into(),
                            label: "Updated label".into(),
                            icon: None,
                        })],
                    })],
                    cx,
                )
            });
            window.draw(cx);
            assert_eq!(
                cx.global::<liora_core::ActivePopover>().0[0]
                    .view
                    .entity_id(),
                popup
            );
        });
        assert!(visual.debug_bounds("Replacement item").is_none());
        let keystroke = visual
            .update(|_, cx| gpui::Keystroke::parse_with_os("space", cx.platform_info().os))?;
        visual.update(|window, cx| {
            window.dispatch_event(
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                cx,
            );
            window.draw(cx);
            assert_eq!(
                cx.global::<liora_core::ActivePopover>().0[0]
                    .view
                    .entity_id(),
                popup
            );
        });
        assert_eq!(
            selected.borrow().as_slice(),
            &[SharedString::from("replacement")],
            "releasing held Space must not activate a removed popup row or its replacement"
        );
        let updated = visual
            .debug_bounds("Updated label")
            .ok_or("remaining item missing after held-key removal")?;
        visual.simulate_mouse_down(updated.center(), MouseButton::Left, gpui::Modifiers::none());
        visual.simulate_mouse_up(
            gpui::point(px(650.0), px(450.0)),
            MouseButton::Left,
            gpui::Modifiers::none(),
        );
        visual.simulate_keystrokes("enter");
        let keystroke = visual
            .update(|_, cx| gpui::Keystroke::parse_with_os("enter", cx.platform_info().os))?;
        visual.update(|window, cx| {
            window.dispatch_event(
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                cx,
            );
            window.draw(cx);
            assert_eq!(menu.read(cx).active_index.as_deref(), Some("keep"));
            assert!(cx.global::<liora_core::ActivePopover>().0.is_empty());
        });
        assert_eq!(
            selected.borrow().as_slice(),
            &[
                SharedString::from("replacement"),
                SharedString::from("keep")
            ]
        );
        app.quit();
        Ok(())
    }

    #[test]
    fn horizontal_open_popup_uses_replaced_items() -> Result<(), Box<dyn std::error::Error>> {
        verify_open_popup_item_replacement(NavigationMenuMode::Horizontal, false)
    }

    #[test]
    fn collapsed_open_popup_uses_replaced_items() -> Result<(), Box<dyn std::error::Error>> {
        verify_open_popup_item_replacement(NavigationMenuMode::Vertical, true)
    }

    #[test]
    fn popup_preserves_nested_submenus_and_groups() -> Result<(), Box<dyn std::error::Error>> {
        use std::{cell::RefCell, rc::Rc};

        for (mode, collapsed, popover_id) in [
            (
                NavigationMenuMode::Horizontal,
                false,
                "nested-menu-horizontal-popover-parent",
            ),
            (
                NavigationMenuMode::Vertical,
                true,
                "nested-menu-collapsed-popover-parent",
            ),
        ] {
            let mut app = gpui::TestAppContext::single();
            app.update(|cx| crate::init_liora_with_mode(cx, liora_core::ThemeMode::Light));
            let selected = Rc::new(RefCell::new(Vec::new()));
            let callback_selected = selected.clone();
            let menu = app.new(|_| {
                NavigationMenu::new()
                    .id("nested-menu")
                    .mode(mode)
                    .collapse(collapsed)
                    .submenu("parent", "Parent", None, |s| {
                        s.item("direct", "Direct", None)
                            .submenu("nested", "Nested", None, |s| {
                                s.item("nested-leaf", "Nested leaf", None)
                            })
                            .group("Group", |g| g.item("group-leaf", "Grouped leaf", None))
                    })
                    .on_select(move |id, _, _| callback_selected.borrow_mut().push(id))
            });
            let retained_menu = menu.clone();
            let root = app.open_window(gpui::size(px(700.0), px(500.0)), |_, _| PopupSurface {
                menu,
            });
            let mut visual = gpui::VisualTestContext::from_window(root.into(), &app);
            visual.update(|window, cx| window.draw(cx));

            for (label, id) in [
                ("Direct", "direct"),
                ("Nested leaf", "nested-leaf"),
                ("Grouped leaf", "group-leaf"),
            ] {
                let trigger = visual
                    .debug_bounds("navigation-popup-trigger")
                    .ok_or("navigation popup trigger missing")?;
                visual.simulate_click(trigger.center(), gpui::Modifiers::none());
                visual.update(|window, cx| window.draw(cx));
                assert!(visual.debug_bounds("Direct").is_some());
                let nested = visual
                    .debug_bounds("Nested")
                    .ok_or("nested submenu must render inside the popup")?;
                assert!(visual.debug_bounds("Group").is_some());
                assert!(visual.debug_bounds("Grouped leaf").is_some());
                if id == "direct" {
                    let popover_identity = visual.update(|_, cx| {
                        retained_menu.update(cx, |menu, cx| menu.set_active_index("direct", cx));
                        cx.global::<liora_core::ActivePopover>().0[0]
                            .view
                            .entity_id()
                    });
                    visual.simulate_mouse_move(nested.center(), None, gpui::Modifiers::none());
                    for mode in [
                        liora_core::ThemeMode::Light,
                        liora_core::ThemeMode::Dark,
                        liora_core::ThemeMode::Light,
                    ] {
                        visual.update(|window, cx| {
                            liora_core::apply_theme_mode(window, cx, mode);
                        });
                        visual.advance_clock(std::time::Duration::from_secs(1));
                        visual.run_until_parked();
                        visual.update(|window, cx| window.draw(cx));
                        let active = visual
                            .debug_bounds("Direct")
                            .ok_or("active popup row missing after theme change")?;
                        let hovered = visual
                            .debug_bounds("Nested")
                            .ok_or("hovered popup row missing after theme change")?;
                        visual.update(|window, cx| {
                            assert_eq!(
                                cx.global::<liora_core::ActivePopover>().0[0]
                                    .view
                                    .entity_id(),
                                popover_identity,
                                "theme changes must retain the same open popup"
                            );
                            let theme = &cx.global::<Config>().theme;
                            let quads = window.painted_quads();
                            for (bounds, color) in [
                                (active, theme.primary.base.opacity(0.1)),
                                (hovered, theme.neutral.hover),
                            ] {
                                assert!(
                                    quads.iter().any(|quad| {
                                        quad.bounds == bounds.scale(window.scale_factor())
                                            && quad.background == gpui::Background::from(color)
                                            && !quad
                                                .bounds
                                                .intersect(&quad.content_mask.bounds)
                                                .is_empty()
                                    }),
                                    "{mode:?}: retained popup row did not paint its current theme"
                                );
                            }
                            assert!(selected.borrow().is_empty());
                        });
                    }
                    // TestPlatform quads cannot observe text or icon ink; native pixel checks are required
                }
                if id == "nested-leaf" {
                    assert!(visual.debug_bounds("Nested leaf").is_none());
                    visual.simulate_click(nested.center(), gpui::Modifiers::none());
                    visual.update(|window, cx| window.draw(cx));
                }
                let leaf = visual.debug_bounds(label).ok_or("popup leaf must render")?;
                visual.simulate_click(leaf.center(), gpui::Modifiers::none());
                visual.update(|window, cx| {
                    assert_eq!(retained_menu.read(cx).active_index.as_deref(), Some(id));
                    assert!(!liora_core::is_popover_active(&popover_id.into(), cx));
                    window.draw(cx);
                });
                assert_eq!(selected.borrow().last().map(|id| id.as_ref()), Some(id));
            }
            assert_eq!(
                selected
                    .borrow()
                    .iter()
                    .map(|id| id.as_ref())
                    .collect::<Vec<_>>(),
                ["direct", "nested-leaf", "group-leaf"],
                "each popup click must select exactly once"
            );
            app.quit();
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "navigation_menu_keyboard_tests.rs"]
mod keyboard_tests;
