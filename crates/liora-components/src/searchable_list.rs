//! Searchable list module.
//!
//! `SearchableList` is the shared filtering and option-list primitive used by
//! higher-level controls such as [`crate::Select::searchable`]. It intentionally keeps
//! query matching, grouping, disabled rows, empty states, and selection visuals
//! in one SDK component so application controls do not duplicate list logic.

use crate::{Input, gpui_compat::element_id};
use gpui::{
    App, Context, Entity, Hsla, IntoElement, MouseButton, Pixels, Render, RenderOnce, SharedString,
    ViewElement as Component, Window, div, prelude::*, px,
};
use liora_core::Config;
use liora_icons::Icon;
use liora_icons_lucide::IconName;
use std::sync::Arc;

/// Data model rendered by [`SearchableList`] and reused by [`crate::Select::searchable`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchableListItem {
    /// Stable machine value used by callbacks, forms, and persistence.
    pub value: SharedString,
    /// User-facing primary label.
    pub label: SharedString,
    /// Optional secondary text rendered at the row end.
    pub description: Option<SharedString>,
    /// Optional group header used for grouped rendering.
    pub group: Option<SharedString>,
    /// Whether this row is visible but cannot be selected.
    pub disabled: bool,
}

impl SearchableListItem {
    /// Creates an item whose label and value are the same text.
    pub fn new(value: impl Into<SharedString>) -> Self {
        let value = value.into();
        Self {
            label: value.clone(),
            value,
            description: None,
            group: None,
            disabled: false,
        }
    }

    /// Creates an item with separate value and label fields.
    pub fn labeled(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            description: None,
            group: None,
            disabled: false,
        }
    }

    /// Adds a secondary description to this item.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Assigns the item to a display group.
    pub fn group(mut self, group: impl Into<SharedString>) -> Self {
        self.group = Some(group.into());
        self
    }

    /// Toggles disabled state for this row.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    fn matches_query(&self, query: &str) -> bool {
        if query.is_empty() {
            return true;
        }
        // Plain-value rows share their label and need only one normalization.
        self.value.to_lowercase().contains(query)
            || (self.label != self.value && self.label.to_lowercase().contains(query))
            || self
                .description
                .as_ref()
                .is_some_and(|text| text.to_lowercase().contains(query))
            || self
                .group
                .as_ref()
                .is_some_and(|text| text.to_lowercase().contains(query))
    }
}

pub(crate) struct ListKeyboard {
    pub(crate) active: Option<SharedString>,
    query: SharedString,
    pub(crate) scroll: gpui::ScrollHandle,
    focus: gpui::FocusHandle,
}

impl ListKeyboard {
    pub(crate) fn new(cx: &mut Context<Self>) -> Self {
        Self {
            active: None,
            query: SharedString::default(),
            scroll: gpui::ScrollHandle::new(),
            focus: cx.focus_handle().tab_stop(true),
        }
    }

    pub(crate) fn sync(&mut self, items: &[SearchableListItem], query: &SharedString) {
        if self.query != *query
            || self.active.as_ref().is_some_and(|active| {
                !items
                    .iter()
                    .any(|item| !item.disabled && item.value == *active)
            })
        {
            self.active = None;
            self.query = query.clone();
            // Supersede any outstanding scroll request from the old result set.
            self.scroll.set_offset(Default::default());
            self.scroll.scroll_to_item(0);
        }
    }

    pub(crate) fn key_down(
        &mut self,
        event: &gpui::KeyDownEvent,
        items: &[SearchableListItem],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<SearchableListItem> {
        if event.keystroke.modifiers != gpui::Modifiers::none() {
            return None;
        }
        let key = event.keystroke.key.as_str();
        if !matches!(key, "up" | "down" | "home" | "end" | "enter") {
            return None;
        }
        window.prevent_default();
        cx.stop_propagation();
        if key == "enter" {
            return (!event.is_held)
                .then(|| {
                    self.active.as_ref().and_then(|active| {
                        items
                            .iter()
                            .find(|item| !item.disabled && item.value == *active)
                            .cloned()
                    })
                })
                .flatten();
        }
        let current = self
            .active
            .as_ref()
            .and_then(|active| items.iter().position(|item| item.value == *active));
        let next = match key {
            "home" => items.iter().position(|item| !item.disabled),
            "end" => items.iter().rposition(|item| !item.disabled),
            "up" => (0..current.unwrap_or(items.len()))
                .rev()
                .find(|&index| !items[index].disabled)
                .or(current),
            _ => (current.map_or(0, |index| index + 1)..items.len())
                .find(|&index| !items[index].disabled)
                .or(current),
        };
        self.active = next.map(|index| items[index].value.clone());
        if let Some(index) = next {
            let mut group = None;
            let mut headers = 0;
            for item in &items[..=index] {
                if item.group != group {
                    headers += usize::from(item.group.is_some());
                    group = item.group.clone();
                }
            }
            self.scroll.scroll_to_item(index + headers);
        }
        cx.notify();
        None
    }
}

pub(crate) fn register_list_key_bindings(cx: &mut App) {
    for key in ["up", "down", "enter"] {
        cx.bind_keys([gpui::KeyBinding::new(
            key,
            gpui::NoAction,
            Some("LioraListKeyboard"),
        )]);
    }
    for key in ["home", "end"] {
        cx.bind_keys([gpui::KeyBinding::new(
            key,
            gpui::NoAction,
            Some("LioraListActive"),
        )]);
    }
    for key in ["up", "down", "home", "end", "enter"] {
        cx.bind_keys([gpui::KeyBinding::new(
            key,
            gpui::NoAction,
            Some("LioraListComposing"),
        )]);
    }
}

/// Stateful search panel that renders an input above [`SearchableList`].
///
/// Use [`SearchableList`] directly when a parent control already owns the query
/// (for example `Select::searchable`). Use `SearchableListPanel` when the list
/// itself should expose a visible search box and own the query state.
pub struct SearchableListPanel {
    id: SharedString,
    items: Vec<SearchableListItem>,
    query_input: Entity<Input>,
    matches: Option<(SharedString, Arc<[SearchableListItem]>)>,
    selected_values: Vec<SharedString>,
    empty_text: SharedString,
    max_items: usize,
    width: Option<Pixels>,
    max_height: Pixels,
    item_height: Pixels,
    placeholder: SharedString,
    background: Option<Hsla>,
    on_select: Option<Arc<dyn Fn(SearchableListItem, &mut Window, &mut App) + 'static>>,
    keyboard: Entity<ListKeyboard>,
}

impl SearchableListPanel {
    /// Creates a searchable panel with a visible input and a filtered list.
    pub fn new(items: Vec<SearchableListItem>, cx: &mut Context<Self>) -> Self {
        Self {
            id: "liora-searchable-list-panel".into(),
            items,
            matches: None,
            query_input: cx.new(|cx| Input::new("", cx).placeholder("Search...").clearable(true)),
            selected_values: Vec::new(),
            empty_text: "No matching results".into(),
            max_items: usize::MAX,
            width: None,
            max_height: px(260.0),
            item_height: px(44.0),
            placeholder: "Search...".into(),
            background: None,
            on_select: None,
            keyboard: cx.new(ListKeyboard::new),
        }
    }

    // The source and cap are fixed after construction. Drawing and navigation
    // share a single result set until the input actually changes.
    fn sync_matches(&mut self, cx: &mut Context<Self>) -> Arc<[SearchableListItem]> {
        let query = self.query_input.read(cx).value();
        if let Some((previous, rows)) = &self.matches
            && previous == &query
        {
            return rows.clone();
        }
        let rows: Arc<[_]> =
            SearchableList::filtered_items_for(&self.items, &query, self.max_items).into();
        self.keyboard
            .update(cx, |state, _| state.sync(&rows, &query));
        self.matches = Some((query, rows.clone()));
        rows
    }

    /// Creates a GPUI entity that preserves the input query across renders.
    pub fn entity(items: Vec<SearchableListItem>, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| Self::new(items, cx))
    }

    /// Assigns a stable id prefix for the input and list elements.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the input placeholder.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Marks a single value as selected.
    pub fn selected(mut self, value: impl Into<SharedString>) -> Self {
        self.selected_values = vec![value.into()];
        self
    }

    /// Marks multiple values as selected.
    pub fn selected_values(mut self, values: Vec<impl Into<SharedString>>) -> Self {
        self.selected_values = values.into_iter().map(Into::into).collect();
        self
    }

    /// Replaces the empty-state text.
    pub fn empty_text(mut self, text: impl Into<SharedString>) -> Self {
        self.empty_text = text.into();
        self
    }

    /// Limits the number of visible matching rows.
    pub fn max_items(mut self, max: usize) -> Self {
        self.max_items = max.max(1);
        self
    }

    /// Sets a fixed panel width.
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// Sets the maximum list height below the search input.
    pub fn max_height(mut self, height: impl Into<Pixels>) -> Self {
        self.max_height = height.into().max(px(80.0));
        self
    }

    /// Sets row height for dense or relaxed lists.
    pub fn item_height(mut self, height: impl Into<Pixels>) -> Self {
        self.item_height = height.into().max(px(28.0));
        self
    }

    /// Overrides the list panel background.
    pub fn background(mut self, background: Hsla) -> Self {
        self.background = Some(background);
        self
    }

    /// Registers a callback invoked for enabled row selection.
    pub fn on_select(
        mut self,
        callback: impl Fn(SearchableListItem, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Arc::new(callback));
        self
    }
}

impl gpui::Focusable for SearchableListPanel {
    fn focus_handle(&self, cx: &App) -> gpui::FocusHandle {
        self.query_input.read(cx).focus_handle(cx)
    }
}

impl Render for SearchableListPanel {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let input = self.query_input.clone();
        let panel = cx.entity().downgrade();
        let placeholder = self.placeholder.clone();
        cx.update_entity(&input, |input, cx| {
            input.set_placeholder(placeholder, cx);
            input.set_width(self.width.unwrap_or(px(340.0)), cx);
            input.set_on_change(move |_, cx| {
                let _ = panel.update(cx, |_, cx| cx.notify());
            });
        });

        let items = self.sync_matches(cx);
        let composing = input.read(cx).is_composing();
        let active = self.keyboard.read(cx).active.is_some();
        div()
            .id(element_id(self.id.clone()))
            .flex()
            .flex_col()
            .gap_2()
            .when_some(self.width, |s, width| s.w(width))
            .when(!composing, |el| {
                el.key_context(if active {
                    "LioraListKeyboard LioraListActive"
                } else {
                    "LioraListKeyboard"
                })
            })
            .when(composing, |el| el.key_context("LioraListComposing"))
            .capture_key_down(
                cx.listener(move |this, event: &gpui::KeyDownEvent, window, cx| {
                    if this.query_input.read(cx).is_composing() {
                        return;
                    }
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
                        return;
                    }
                    let key = event.keystroke.key.as_str();
                    if modifiers != gpui::Modifiers::none()
                        || !matches!(key, "up" | "down" | "home" | "end" | "enter")
                    {
                        return;
                    }
                    // An edit and a key press can arrive before the next draw.
                    let items = this.sync_matches(cx);
                    if matches!(key, "home" | "end") && this.keyboard.read(cx).active.is_none() {
                        return;
                    }
                    let selected = this
                        .keyboard
                        .update(cx, |state, cx| state.key_down(event, &items, window, cx));
                    if let Some(item) = selected {
                        this.selected_values = vec![item.value.clone()];
                        if let Some(callback) = this.on_select.clone() {
                            window.defer(cx, move |window, cx| callback(item, window, cx));
                        }
                    }
                    cx.notify();
                }),
            )
            .child(input)
            .child(
                SearchableList::with_rows(ListRows::Filtered(items))
                    .id(format!("{}-list", self.id))
                    .keyboard(self.keyboard.clone())
                    .selected_values(self.selected_values.clone())
                    .empty_text(self.empty_text.clone())
                    .max_height(self.max_height)
                    .item_height(self.item_height)
                    .background(self.background.unwrap_or(theme.neutral.card))
                    .on_select({
                        let owner = cx.entity().downgrade();
                        move |item, window, cx| {
                            let _ = owner.update(cx, |this, cx| {
                                this.selected_values = vec![item.value.clone()];
                                cx.notify();
                                if let Some(callback) = this.on_select.clone() {
                                    window.defer(cx, move |window, cx| callback(item, window, cx));
                                }
                            });
                        }
                    }),
            )
    }
}

// A panel already synchronizes keyboard state with its capped result set.
enum ListRows {
    Source(Vec<SearchableListItem>),
    Filtered(Arc<[SearchableListItem]>),
}

/// Fluent native GPUI component for rendering searchable, grouped option lists.
pub struct SearchableList {
    id: SharedString,
    items: ListRows,
    query: SharedString,
    selected_values: Vec<SharedString>,
    empty_text: SharedString,
    max_items: usize,
    width: Option<Pixels>,
    max_height: Pixels,
    item_height: Pixels,
    background: Option<Hsla>,
    on_select: Option<Arc<dyn Fn(SearchableListItem, &mut Window, &mut App) + 'static>>,
    keyboard: Option<Entity<ListKeyboard>>,
}

impl SearchableList {
    /// Creates a searchable list from item data.
    pub fn new(items: Vec<SearchableListItem>) -> Self {
        Self::with_rows(ListRows::Source(items))
    }

    fn with_rows(items: ListRows) -> Self {
        Self {
            id: "liora-searchable-list".into(),
            items,
            query: SharedString::default(),
            selected_values: Vec::new(),
            empty_text: "No matching results".into(),
            max_items: usize::MAX,
            width: None,
            max_height: px(260.0),
            item_height: px(44.0),
            background: None,
            on_select: None,
            keyboard: None,
        }
    }

    /// Creates items from plain string values.
    pub fn from_values(values: Vec<impl Into<SharedString>>) -> Self {
        Self::new(values.into_iter().map(SearchableListItem::new).collect())
    }

    /// Assigns a stable element id used by GPUI state and tests.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the active query used to filter rendered rows.
    pub fn query(mut self, query: impl Into<SharedString>) -> Self {
        self.query = query.into();
        self
    }

    /// Marks a single value as selected.
    pub fn selected(mut self, value: impl Into<SharedString>) -> Self {
        self.selected_values = vec![value.into()];
        self
    }

    /// Marks multiple values as selected.
    pub fn selected_values(mut self, values: Vec<impl Into<SharedString>>) -> Self {
        self.selected_values = values.into_iter().map(Into::into).collect();
        self
    }

    /// Replaces the empty-state text.
    pub fn empty_text(mut self, text: impl Into<SharedString>) -> Self {
        self.empty_text = text.into();
        self
    }

    /// Limits the number of visible matching rows.
    pub fn max_items(mut self, max: usize) -> Self {
        self.max_items = max.max(1);
        self
    }

    /// Sets a fixed list width.
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// Sets the maximum list height before clipping/scrolling.
    pub fn max_height(mut self, height: impl Into<Pixels>) -> Self {
        self.max_height = height.into().max(px(80.0));
        self
    }

    /// Sets row height for dense or relaxed lists.
    pub fn item_height(mut self, height: impl Into<Pixels>) -> Self {
        self.item_height = height.into().max(px(28.0));
        self
    }

    /// Overrides the list panel background.
    pub fn background(mut self, background: Hsla) -> Self {
        self.background = Some(background);
        self
    }

    /// Registers a callback invoked for enabled row selection.
    pub fn on_select(
        mut self,
        callback: impl Fn(SearchableListItem, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Arc::new(callback));
        self
    }

    pub(crate) fn keyboard(mut self, keyboard: Entity<ListKeyboard>) -> Self {
        self.keyboard = Some(keyboard);
        self
    }

    /// Returns the filtered rows without rendering. This keeps matching behavior
    /// testable and lets composite controls reuse the exact same query logic.
    pub fn filtered_items_for(
        items: &[SearchableListItem],
        query: &str,
        max_items: usize,
    ) -> Vec<SearchableListItem> {
        // Normalize once even when the result cap requires scanning every row.
        let query = query.trim().to_lowercase();
        items
            .iter()
            .filter(|item| item.matches_query(&query))
            .take(max_items.max(1))
            .cloned()
            .collect()
    }

    /// Returns whether a value is selected.
    pub fn is_value_selected(&self, value: &str) -> bool {
        self.selected_values
            .iter()
            .any(|selected| selected == value)
    }
}

impl RenderOnce for SearchableList {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();

        let selected_values = self.selected_values.clone();
        let on_select = self.on_select.clone();
        let mut previous_group: Option<SharedString> = None;
        let standalone = self.keyboard.is_none();
        let keyboard = self.keyboard.unwrap_or_else(|| {
            _window.use_keyed_state(element_id(format!("{}-keyboard", self.id)), cx, |_, cx| {
                ListKeyboard::new(cx)
            })
        });
        let items = match self.items {
            ListRows::Filtered(rows) => rows,
            ListRows::Source(items) => {
                let rows = Self::filtered_items_for(&items, &self.query, self.max_items);
                keyboard.update(cx, |state, _| state.sync(&rows, &self.query));
                rows.into()
            }
        };
        let active = keyboard.read(cx).active.clone();

        let mut list = div()
            .id(element_id(self.id.clone()))
            .flex()
            .flex_col()
            .overflow_hidden()
            .overflow_y_scroll()
            .max_h(self.max_height)
            .rounded(px(theme.radius.md))
            .bg(self.background.unwrap_or(theme.neutral.card))
            .border_1()
            .border_color(theme.neutral.border)
            .when_some(self.width, |s, width| s.w(width));
        list = list.track_scroll(&keyboard.read(cx).scroll);
        if standalone {
            let focus_border = theme.primary.base;
            list = list
                .track_focus(&keyboard.read(cx).focus)
                // Recolor the existing 1 px frame on keyboard focus without shifting layout.
                .focus_visible(move |style| style.border_color(focus_border))
                .key_context("LioraListKeyboard LioraListActive");
        }

        if items.is_empty() {
            list = list.child(
                div()
                    .px_3()
                    .py_3()
                    .text_sm()
                    .text_color(theme.neutral.text_3)
                    .child(self.empty_text),
            );
        } else {
            for (index, item) in items.iter().enumerate() {
                if item.group != previous_group {
                    if let Some(group) = item.group.clone() {
                        list = list.child(
                            div()
                                .px_3()
                                .pt_2()
                                .pb_1()
                                .text_xs()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(theme.neutral.text_3)
                                .child(group),
                        );
                    }
                    previous_group = item.group.clone();
                }

                let selected = selected_values.iter().any(|value| *value == item.value);
                let disabled = item.disabled;
                let row_item = item.clone();
                let callback = on_select.clone();
                let id = format!("{}-item-{}", self.id, index);
                let row_bg = if selected || active.as_ref() == Some(&item.value) {
                    theme.primary.base.opacity(0.10)
                } else {
                    theme.neutral.card
                };
                let hover_bg = if selected {
                    theme.primary.base.opacity(0.14)
                } else {
                    theme.neutral.hover
                };
                let row_text = if disabled {
                    theme.neutral.text_disabled
                } else if selected {
                    theme.primary.base
                } else {
                    theme.neutral.text_1
                };
                let description_text = if disabled {
                    theme.neutral.text_disabled
                } else {
                    theme.neutral.text_3
                };

                let mut row = div()
                    .id(element_id(id))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .min_h(self.item_height)
                    .px_3()
                    .py_2()
                    .bg(row_bg)
                    .text_color(row_text)
                    .when(!disabled, |s| {
                        s.cursor_pointer()
                            .hover(move |s| s.cursor_pointer().bg(hover_bg))
                    })
                    .when(disabled, |s| s.cursor_not_allowed())
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(div().text_sm().child(item.label.clone()))
                            .when_some(item.description.clone(), |s, description| {
                                s.child(
                                    div()
                                        .text_xs()
                                        .text_color(description_text)
                                        .child(description),
                                )
                            }),
                    )
                    .child(
                        div()
                            .w(px(18.0))
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_end()
                            .when(selected, |s| {
                                s.child(
                                    Icon::new(IconName::Check)
                                        .size(px(14.0))
                                        .color(theme.primary.base),
                                )
                            }),
                    );

                if !disabled {
                    // Commit selection on primary release so pressing and dragging
                    // outside the row cancels selection cleanly.
                    row = row.on_click(move |event, window, cx| {
                        let is_primary_or_keyboard = match event {
                            gpui::ClickEvent::Mouse(mouse) => {
                                mouse.down.button == MouseButton::Left
                                    && mouse.up.button == MouseButton::Left
                            }
                            gpui::ClickEvent::Keyboard(_) | gpui::ClickEvent::Touch(_) => true,
                        };
                        if !is_primary_or_keyboard {
                            return;
                        }
                        if let Some(callback) = &callback {
                            callback(row_item.clone(), window, cx);
                        }
                        cx.stop_propagation();
                    });
                }

                list = list.child(row);
            }
        }

        if standalone {
            let state = keyboard.clone();
            let callback = on_select.clone();
            list = list.capture_key_down(move |event, window, cx| {
                let selected =
                    state.update(cx, |state, cx| state.key_down(event, &items, window, cx));
                if let (Some(item), Some(callback)) = (selected, callback.clone()) {
                    window.defer(cx, move |window, cx| callback(item, window, cx));
                }
            });
        }

        list.into_any_element()
    }
}

impl IntoElement for SearchableList {
    type Element = Component<Self>;

    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wheel_scroll_reaches_capped_rows_and_preserves_offset_on_redraw() {
        use gpui::{ScrollDelta, ScrollEvent, TouchPhase, point};
        use std::{cell::RefCell, rc::Rc};

        struct Page(Rc<RefCell<Option<SharedString>>>);

        impl Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let selected = self.0.clone();
                div().size_full().child(
                    SearchableList::new(
                        (0..14)
                            .map(|index| {
                                SearchableListItem::new(format!("row-{index}"))
                                    .group(if index < 6 { "First" } else { "Second" })
                                    .disabled(index == 10)
                            })
                            .collect(),
                    )
                    .id("wheel-searchable-list")
                    .width(px(240.0))
                    .max_items(12)
                    .on_select(move |item, _, _| *selected.borrow_mut() = Some(item.value)),
                )
            }
        }

        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let selected = Rc::new(RefCell::new(None));
        let handle = app.add_window(|_, _| Page(selected.clone()));
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.draw(cx));

        let wheel = |x, delta| ScrollEvent {
            position: point(px(x), px(130.0)),
            delta: ScrollDelta::Pixels(point(px(0.0), px(delta))),
            modifiers: Default::default(),
            touch_phase: TouchPhase::Moved,
            source: gpui::ScrollSource::Pointer,
        };
        window.simulate_event(wheel(120.0, -2000.0));
        window.update(|window, cx| {
            window.refresh();
            window.draw(cx);
        });
        window.simulate_click(point(px(120.0), px(237.0)), Default::default());
        assert_eq!(selected.borrow().as_deref(), Some("row-11"));

        // The disabled penultimate row must stay inert after scrolling.
        window.simulate_click(point(px(120.0), px(193.0)), Default::default());
        assert_eq!(selected.borrow().as_deref(), Some("row-11"));

        window.simulate_event(wheel(300.0, 2000.0));
        window.update(|window, cx| {
            window.refresh();
            window.draw(cx);
        });
        *selected.borrow_mut() = None;
        window.simulate_click(point(px(120.0), px(237.0)), Default::default());
        assert_eq!(selected.borrow().as_deref(), Some("row-11"));

        window.simulate_event(wheel(120.0, 2000.0));
        window.update(|window, cx| window.draw(cx));
        window.simulate_click(point(px(120.0), px(50.0)), Default::default());
        assert_eq!(selected.borrow().as_deref(), Some("row-0"));
        app.quit();
    }

    fn sample_items() -> Vec<SearchableListItem> {
        vec![
            SearchableListItem::labeled("button", "Button").group("Basic"),
            SearchableListItem::labeled("select-search", "Select::searchable")
                .description("Searchable select")
                .group("Input"),
            SearchableListItem::labeled("status-bar", "StatusBar").group("Shell"),
        ]
    }

    #[test]
    fn filters_by_value_label_description_and_group() {
        let items = sample_items();
        assert_eq!(
            SearchableList::filtered_items_for(&items, "searchable", 8).len(),
            1
        );
        assert_eq!(
            SearchableList::filtered_items_for(&items, "select", 8).len(),
            1
        );
        assert_eq!(
            SearchableList::filtered_items_for(&items, "shell", 8).len(),
            1
        );
        assert_eq!(
            SearchableList::filtered_items_for(&items, "missing", 8).len(),
            0
        );
    }

    #[test]
    fn filtering_is_trimmed_case_insensitive_and_limited() {
        let items = sample_items();
        let matches = SearchableList::filtered_items_for(&items, "  BAR ", 1);
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].value, "status-bar");
    }

    #[test]
    fn selected_values_support_single_and_multiple_modes() {
        let list =
            SearchableList::new(sample_items()).selected_values(vec!["button", "select-search"]);
        assert!(list.is_value_selected("button"));
        assert!(list.is_value_selected("select-search"));
        assert!(!list.is_value_selected("status-bar"));
    }
}

#[cfg(test)]
#[path = "searchable_list_keyboard_tests.rs"]
mod keyboard_tests;
