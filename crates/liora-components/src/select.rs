//! Select module.
//!
//! This public module implements the Liora select dropdown component with keyboard-aware popup behavior. It keeps the reusable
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
use crate::searchable_list::ListKeyboard;
use crate::{Input, SearchableList, SearchableListItem};
use gpui::{
    AnyElement, App, Bounds, Context, ElementId, Entity, FocusHandle, Focusable, GlobalElementId,
    Hsla, InspectorElementId, IntoElement, LayoutId, MouseButton, Pixels, Render, SharedString,
    Style, Window, actions, div, prelude::*, px, relative,
};
use liora_core::{Config, push_passive_portal};
use liora_icons::Icon;
use liora_icons_lucide::IconName;
use std::sync::Arc;

actions!(
    select,
    [
        #[doc = "Keyboard action that closes the active select popup."]
        SelectClose
    ]
);

/// Selection/search policy for [`Select`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SelectMode {
    /// Classic fixed-option select with no text filtering.
    #[default]
    Plain,
    /// Searchable single-select popup.
    Searchable,
    /// Searchable multi-select popup.
    Multiple,
}

// Thirteen rows exceed the height limit even with only the vertical padding.
// Shorter menus retain their intrinsic height, including wrapped option labels.
const PANEL_HEIGHT: f32 = 200.0;
const ROW_PADDING: f32 = 8.0;

#[derive(Clone)]
enum PlainScroll {
    Short(gpui::ScrollHandle),
    Long(gpui::ListState),
}

impl PlainScroll {
    fn new(count: usize) -> Self {
        if count > (PANEL_HEIGHT / (ROW_PADDING * 2.0)) as usize {
            Self::Long(gpui::ListState::new(
                count,
                gpui::ListAlignment::Top,
                px(40.0),
            ))
        } else {
            Self::Short(gpui::ScrollHandle::new())
        }
    }

    fn reveal(&self, index: usize) {
        match self {
            Self::Short(scroll) => scroll.scroll_to_item(index),
            Self::Long(state) => state.scroll_to_reveal_item(index),
        }
    }
}

/// Fluent native GPUI component for rendering Liora select.
pub struct Select {
    id: Option<SharedString>,
    options: Vec<SharedString>,
    // Count actual row construction, including offscreen measurement passes.
    #[cfg(test)]
    plain_rows_built: std::cell::Cell<usize>,
    items: Vec<SearchableListItem>,
    selected_idx: Option<usize>,
    selected_values: Vec<SharedString>,
    mode: SelectMode,
    input: Option<Entity<Input>>,
    is_open: bool,
    active_idx: Option<usize>,
    list_keyboard: Option<Entity<ListKeyboard>>,
    // Allocate list metadata on first open and reuse it until options change.
    plain_scroll: Option<PlainScroll>,
    focus_handle: FocusHandle,
    last_bounds: Option<Bounds<Pixels>>,
    on_change: Option<Arc<dyn Fn(usize, &mut Window, &mut App) + 'static>>,
    on_values_change: Option<Arc<dyn Fn(Vec<SharedString>, &mut Window, &mut App) + 'static>>,
    footer: Option<Arc<dyn Fn(&mut Window, &mut App) -> AnyElement + 'static>>,
    placeholder: SharedString,
    empty_text: SharedString,
    max_items: usize,
    disabled: bool,
    border_none: bool,
    radius_none: bool,
    radius_left_none: bool,
    radius_right_none: bool,
    width: Option<Pixels>,
    text_size: Option<Pixels>,
    text_color: Option<Hsla>,
    padding_x: Option<Pixels>,
    close_on_click_outside: bool,
    close_on_escape: bool,
}

impl Select {
    /// Creates `Select` with default theme-driven styling and no optional callbacks attached.
    /// An out-of-range initial index is treated as no selection.
    pub fn new(
        options: Vec<impl Into<SharedString>>,
        selected_idx: Option<usize>,
        cx: &mut Context<Self>,
    ) -> Self {
        let selected_idx = selected_idx.filter(|&idx| idx < options.len());
        Self {
            id: None,
            options: options.into_iter().map(|o| o.into()).collect(),
            #[cfg(test)]
            plain_rows_built: std::cell::Cell::new(0),
            items: Vec::new(),
            selected_idx,
            selected_values: Vec::new(),
            mode: SelectMode::Plain,
            input: None,
            is_open: false,
            active_idx: None,
            list_keyboard: None,
            plain_scroll: None,
            focus_handle: cx.focus_handle().tab_stop(true),
            last_bounds: None,
            on_change: None,
            on_values_change: None,
            footer: None,
            placeholder: "Search or select".into(),
            empty_text: "No matching options".into(),
            max_items: 8,
            disabled: false,
            border_none: false,
            radius_none: false,
            radius_left_none: false,
            radius_right_none: false,
            width: None,
            text_size: None,
            text_color: None,
            padding_x: None,
            close_on_click_outside: true,
            close_on_escape: true,
        }
    }
    /// Assigns a stable root element ID for automation and interaction isolation.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Creates a searchable select from reusable list items.
    pub fn searchable(items: Vec<SearchableListItem>, cx: &mut Context<Self>) -> Self {
        let mut this = Self::new(Vec::<SharedString>::new(), None, cx);
        this.items = items;
        this.mode = SelectMode::Searchable;
        this.width = Some(px(300.0));
        this.list_keyboard = Some(cx.new(ListKeyboard::new));
        this.input = Some(cx.new(|cx| {
            Input::new("", cx)
                .clearable(true)
                .icon_suffix(IconName::ChevronDown)
        }));
        this
    }

    /// Creates a searchable select from plain values.
    pub fn searchable_values(values: Vec<impl Into<SharedString>>, cx: &mut Context<Self>) -> Self {
        Self::searchable(
            values.into_iter().map(SearchableListItem::new).collect(),
            cx,
        )
    }

    /// Switches into searchable multiple-selection mode.
    pub fn multiple(self) -> Self {
        self.mode(SelectMode::Multiple)
    }

    /// Sets the select mode explicitly, preserving the configured choices and selection.
    pub fn mode(mut self, mode: SelectMode) -> Self {
        if self.mode == SelectMode::Plain && mode != SelectMode::Plain {
            if self.items.is_empty() {
                self.items = self
                    .options
                    .iter()
                    .cloned()
                    .map(SearchableListItem::new)
                    .collect();
            }
            if let Some(index) = self.selected_idx {
                self.selected_values = self
                    .items
                    .get(index)
                    .map(|item| vec![item.value.clone()])
                    .unwrap_or_default();
            }
        } else if self.mode != SelectMode::Plain && mode == SelectMode::Plain {
            self.plain_scroll = None;
            self.options = self.items.iter().map(|item| item.label.clone()).collect();
            self.selected_idx = self.selected_values.first().and_then(|value| {
                self.items
                    .iter()
                    .position(|item| item.value == *value && !item.disabled)
            });
        }
        if mode == SelectMode::Searchable {
            self.selected_values.truncate(1);
        }
        self.mode = mode;
        self
    }

    /// Sets the selected value for searchable single-select mode.
    pub fn selected(mut self, value: impl Into<SharedString>) -> Self {
        self.selected_values = vec![value.into()];
        self
    }

    /// Sets selected values for searchable multi-select mode.
    pub fn selected_values(mut self, values: Vec<impl Into<SharedString>>) -> Self {
        self.selected_values = values.into_iter().map(Into::into).collect();
        self
    }

    /// Uses the supplied placeholder text when no search is active.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Replaces the empty-state text rendered when filtering yields no rows.
    pub fn empty_text(mut self, text: impl Into<SharedString>) -> Self {
        self.empty_text = text.into();
        self
    }

    /// Toggles disabled state and suppresses interaction when enabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Limits how many matching rows are displayed in the searchable popup.
    pub fn max_items(mut self, max: usize) -> Self {
        self.max_items = max.max(1);
        self
    }

    /// Adds a footer element rendered below searchable options.
    pub fn footer(
        mut self,
        footer: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.footer = Some(Arc::new(footer));
        self
    }

    /// Registers a callback for searchable single/multiple selected values.
    pub fn on_values_change(
        mut self,
        callback: impl Fn(Vec<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_values_change = Some(Arc::new(callback));
        self
    }

    /// Returns selected values in their persisted order.
    pub fn selected_values_ref(&self) -> &[SharedString] {
        &self.selected_values
    }

    /// Returns matching items for a query using the shared searchable-list logic.
    pub fn matching_items_for(
        items: &[SearchableListItem],
        query: &str,
        max: usize,
    ) -> Vec<SearchableListItem> {
        SearchableList::filtered_items_for(items, query, max)
    }

    /// Removes the visible border treatment.
    pub fn borderless(mut self) -> Self {
        self.border_none = true;
        self
    }
    /// Sets the radius none value used by the component.
    pub fn radius_none(mut self) -> Self {
        self.radius_none = true;
        self
    }
    /// Sets the radius left none value used by the component.
    pub fn radius_left_none(mut self) -> Self {
        self.radius_left_none = true;
        self
    }
    /// Sets the radius right none value used by the component.
    pub fn radius_right_none(mut self) -> Self {
        self.radius_right_none = true;
        self
    }
    /// Sets the component width token used during GPUI layout.
    pub fn width(mut self, w: impl Into<Pixels>) -> Self {
        self.width = Some(w.into());
        self
    }

    /// Applies the predefined width xs sizing preset.
    pub fn width_xs(self) -> Self {
        self.width(gpui::px(90.0))
    }

    /// Sets the font size used for text content.
    pub fn text_size(mut self, s: impl Into<Pixels>) -> Self {
        self.text_size = Some(s.into());
        self
    }

    /// Applies the predefined text sm sizing preset.
    pub fn text_sm(self) -> Self {
        self.text_size(gpui::px(14.0))
    }
    /// Applies the foreground text color.
    pub fn text_color(mut self, c: Hsla) -> Self {
        self.text_color = Some(c);
        self
    }
    /// Sets the component horizontal padding token used during GPUI layout.
    pub fn padding_x(mut self, p: impl Into<Pixels>) -> Self {
        self.padding_x = Some(p.into());
        self
    }

    /// Applies the predefined padding x sm sizing preset.
    pub fn padding_x_sm(self) -> Self {
        self.padding_x(gpui::px(8.0))
    }

    /// Updates the stored borderless value and keeps the existing component identity.
    pub fn set_borderless(&mut self, b: bool, cx: &mut Context<Self>) {
        if self.border_none == b {
            return;
        }
        self.border_none = b;
        cx.notify();
    }

    /// Updates the stored radius none value and keeps the existing component identity.
    pub fn set_radius_none(&mut self, r: bool, cx: &mut Context<Self>) {
        if self.radius_none == r {
            return;
        }
        self.radius_none = r;
        cx.notify();
    }

    /// Updates the stored radius left none value and keeps the existing component identity.
    pub fn set_radius_left_none(&mut self, r: bool, cx: &mut Context<Self>) {
        if self.radius_left_none == r {
            return;
        }
        self.radius_left_none = r;
        cx.notify();
    }

    /// Updates the stored radius right none value and keeps the existing component identity.
    pub fn set_radius_right_none(&mut self, r: bool, cx: &mut Context<Self>) {
        if self.radius_right_none == r {
            return;
        }
        self.radius_right_none = r;
        cx.notify();
    }

    /// Updates the stored width value and keeps the existing component identity.
    pub fn set_width(&mut self, w: impl Into<Pixels>, cx: &mut Context<Self>) {
        let w = w.into();
        if self.width == Some(w) {
            return;
        }
        self.width = Some(w);
        cx.notify();
    }

    /// Updates the stored text size value and keeps the existing component identity.
    pub fn set_text_size(&mut self, s: impl Into<Pixels>, cx: &mut Context<Self>) {
        let s = s.into();
        if self.text_size == Some(s) {
            return;
        }
        self.text_size = Some(s);
        cx.notify();
    }

    /// Updates the stored text color value and keeps the existing component identity.
    pub fn set_text_color(&mut self, c: Hsla, cx: &mut Context<Self>) {
        if self.text_color == Some(c) {
            return;
        }
        self.text_color = Some(c);
        cx.notify();
    }

    /// Updates the stored padding x value and keeps the existing component identity.
    pub fn set_padding_x(&mut self, p: impl Into<Pixels>, cx: &mut Context<Self>) {
        let p = p.into();
        if self.padding_x == Some(p) {
            return;
        }
        self.padding_x = Some(p);
        cx.notify();
    }

    /// Updates the stored options value and keeps the existing component identity.
    pub fn set_options(&mut self, options: Vec<SharedString>, cx: &mut Context<Self>) {
        if self.options == options {
            return;
        }
        self.options = options;
        self.active_idx = self.active_idx.filter(|&index| index < self.options.len());
        if let Some(idx) = self.selected_idx
            && idx >= self.options.len()
        {
            self.selected_idx = None;
        }
        // Even equal-length replacements can change individual row heights.
        self.plain_scroll = None;
        if self.is_open && self.mode == SelectMode::Plain {
            self.reveal_plain_cursor();
        } else if let Some(state) = &self.list_keyboard {
            state.read(cx).scroll.scroll_to_item(0);
        }
        cx.notify();
    }

    /// Sets the plain option index, clearing selection for `None` or an out-of-range index.
    pub fn set_selected_idx(&mut self, idx: Option<usize>, cx: &mut Context<Self>) {
        let idx = idx.filter(|&idx| idx < self.options.len());
        if self.selected_idx == idx {
            return;
        }
        self.selected_idx = idx;
        cx.notify();
    }

    /// Toggles whether the popup closes when escape occurs.
    pub fn close_on_escape(mut self, close: bool) -> Self {
        self.close_on_escape = close;
        self
    }

    /// Toggles whether the popup closes when click outside occurs.
    pub fn close_on_click_outside(mut self, close: bool) -> Self {
        self.close_on_click_outside = close;
        self
    }

    /// Registers GPUI key bindings required for keyboard interaction.
    pub fn register_key_bindings(cx: &mut App) {
        cx.bind_keys([gpui::KeyBinding::new("escape", SelectClose, None)]);
        crate::searchable_list::register_list_key_bindings(cx);
        for key in ["space", "enter", "up", "down", "home", "end"] {
            cx.bind_keys([gpui::KeyBinding::new(
                key,
                gpui::NoAction,
                Some("LioraSelectPlain"),
            )]);
        }
    }

    fn close_on_escape_action(&mut self, _: &SelectClose, _: &mut Window, cx: &mut Context<Self>) {
        if self
            .input
            .as_ref()
            .is_some_and(|input| input.read(cx).is_composing())
        {
            return;
        }
        if self.close_on_escape && self.is_open {
            if self.mode == SelectMode::Plain {
                // Discard the uncommitted cursor when cancelling or tabbing away.
                self.active_idx = self.selected_idx;
                self.is_open = false;
            } else {
                self.close_searchable(cx);
            }
            cx.notify();
        }
    }

    /// Registers a callback that runs when change occurs.
    pub fn on_change(mut self, cb: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Arc::new(cb));
        self
    }

    /// Updates the stored on change value and keeps the existing component identity.
    pub fn set_on_change(&mut self, cb: impl Fn(usize, &mut Window, &mut App) + 'static) {
        self.on_change = Some(Arc::new(cb));
    }

    /// Returns the currently selected item index, if any.
    pub fn selected_index(&self) -> Option<usize> {
        self.selected_idx
    }

    fn plain_scroll(&mut self) -> &PlainScroll {
        let count = self.options.len();
        self.plain_scroll
            .get_or_insert_with(|| PlainScroll::new(count))
    }

    fn reveal_plain_cursor(&mut self) {
        let count = self.options.len();
        let index = self.active_idx.unwrap_or(0);
        if count > 0 {
            self.plain_scroll().reveal(index);
        }
    }

    fn toggle_open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        self.active_idx = self.selected_idx;
        self.is_open = !self.is_open;
        if self.is_open {
            // Reopening after a cancelled preview must show the committed value.
            self.reveal_plain_cursor();
            window.focus(&self.focus_handle, cx);
        }
        cx.notify();
    }

    fn select_option(&mut self, idx: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled || self.items.get(idx).is_some_and(|item| item.disabled) {
            return;
        }
        if idx >= self.options.len() {
            return;
        }
        self.selected_idx = Some(idx);
        if let Some(item) = self.items.get(idx) {
            self.selected_values = vec![item.value.clone()];
        }
        self.is_open = false;
        cx.notify();
        if let Some(cb) = self.on_change.clone() {
            window.defer(cx, move |window, cx| cb(idx, window, cx));
        }
    }

    fn query(&self, cx: &App) -> SharedString {
        self.input
            .as_ref()
            .map(|input| input.read(cx).value())
            .unwrap_or_default()
    }

    fn display_value_for(&self, value: &SharedString) -> SharedString {
        self.items
            .iter()
            .find(|item| &item.value == value)
            .map(|item| item.label.clone())
            .unwrap_or_else(|| value.clone())
    }

    fn summary(&self) -> SharedString {
        match self.selected_values.as_slice() {
            [] => SharedString::default(),
            [value] => self.display_value_for(value),
            values => format!("{} selected", values.len()).into(),
        }
    }

    fn set_input_value_silently(&mut self, value: SharedString, cx: &mut Context<Self>) {
        if let Some(input) = &self.input {
            if input.read(cx).value() == value {
                return;
            }
            input.update(cx, |input, cx| input.set_value(value, cx));
        }
    }

    fn clear_search_query(&mut self, cx: &mut Context<Self>) {
        self.set_input_value_silently(SharedString::default(), cx);
    }

    fn restore_selected_display_value(&mut self, cx: &mut Context<Self>) {
        self.set_input_value_silently(self.summary(), cx);
    }

    fn close_searchable(&mut self, cx: &mut Context<Self>) {
        self.is_open = false;
        if let Some(state) = &self.list_keyboard {
            state.update(cx, |state, _| state.active = None);
        }
        self.restore_selected_display_value(cx);
    }

    fn clear_selected_values_from_input_clear(
        &mut self,
        window: gpui::AnyWindowHandle,
        cx: &mut Context<Self>,
    ) {
        self.is_open = false;
        if !self.selected_values.is_empty() {
            self.selected_values.clear();
            if let Some(callback) = self.on_values_change.clone() {
                let values = Vec::new();
                // Input owns the current update; deliver this event's snapshot after it returns.
                cx.defer(move |cx| {
                    let _ = window.update(cx, |_, window, cx| callback(values, window, cx));
                });
            }
        }
        cx.notify();
    }

    fn select_item(
        &mut self,
        item: SearchableListItem,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if item.disabled {
            return;
        }

        match self.mode {
            SelectMode::Plain => {}
            SelectMode::Searchable => {
                self.selected_values = vec![item.value.clone()];
                self.close_searchable(cx);
            }
            SelectMode::Multiple => {
                if let Some(index) = self
                    .selected_values
                    .iter()
                    .position(|value| value == &item.value)
                {
                    self.selected_values.remove(index);
                } else {
                    self.selected_values.push(item.value.clone());
                }
                self.clear_search_query(cx);
            }
        }

        cx.notify();
        if let Some(callback) = self.on_values_change.clone() {
            let values = self.selected_values.clone();
            window.defer(cx, move |window, cx| callback(values, window, cx));
        }
    }

    fn key_down(
        &mut self,
        event: &gpui::KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.disabled {
            return;
        }
        if self
            .input
            .as_ref()
            .is_some_and(|input| input.read(cx).is_composing())
        {
            if matches!(
                event.keystroke.key.as_str(),
                "up" | "down" | "home" | "end" | "enter"
            ) {
                window.prevent_default();
                cx.stop_propagation();
            }
            return;
        }
        let modifiers = event.keystroke.modifiers;
        let key = event.keystroke.key.as_str();
        if key == "tab"
            && !modifiers.control
            && !modifiers.alt
            && !modifiers.platform
            && !modifiers.function
        {
            if self.mode == SelectMode::Plain {
                // Discard the uncommitted cursor when cancelling or tabbing away.
                self.active_idx = self.selected_idx;
                self.is_open = false;
            } else {
                self.close_searchable(cx);
            }
            if modifiers.shift {
                window.focus_prev(cx);
            } else {
                window.focus_next(cx);
            }
            window.prevent_default();
            cx.stop_propagation();
            cx.notify();
            return;
        }
        if modifiers != gpui::Modifiers::none() {
            return;
        }
        if self.mode != SelectMode::Plain {
            if !matches!(key, "up" | "down" | "home" | "end" | "enter") {
                return;
            }
            let Some(state) = self.list_keyboard.clone() else {
                return;
            };
            if matches!(key, "home" | "end") && state.read(cx).active.is_none() {
                return;
            }
            if !self.is_open {
                if event.is_held {
                    window.prevent_default();
                    cx.stop_propagation();
                    return;
                }
                self.is_open = true;
                self.clear_search_query(cx);
            }
            let query = self.query(cx);
            let items = Self::matching_items_for(&self.items, &query, self.max_items);
            let selected = state.update(cx, |state, cx| {
                state.sync(&items, &query);
                state.key_down(event, &items, window, cx)
            });
            if let Some(item) = selected {
                self.select_item(item, window, cx);
            }
            cx.notify();
            return;
        }
        if matches!(key, "enter" | "space") {
            window.prevent_default();
            cx.stop_propagation();
            if event.is_held {
                return;
            }
            if self.is_open {
                if let Some(index) = self.active_idx {
                    self.select_option(index, window, cx);
                }
            } else {
                self.toggle_open(window, cx);
            }
            return;
        }
        if !matches!(key, "up" | "down" | "home" | "end") {
            return;
        }
        if !self.is_open {
            self.is_open = true;
            self.active_idx = self.selected_idx;
        }
        let count = self.options.len();
        let enabled = |index: usize| !self.items.get(index).is_some_and(|item| item.disabled);
        self.active_idx = match key {
            "home" => (0..count).find(|&index| enabled(index)),
            "end" => (0..count).rev().find(|&index| enabled(index)),
            "up" => (0..self.active_idx.unwrap_or(count))
                .rev()
                .find(|&index| enabled(index))
                .or(self.active_idx),
            _ => (self.active_idx.map_or(0, |index| index + 1)..count)
                .find(|&index| enabled(index))
                .or(self.active_idx),
        };
        self.reveal_plain_cursor();
        window.prevent_default();
        cx.stop_propagation();
        cx.notify();
    }

    fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        if !self.is_open {
            self.is_open = true;
            self.clear_search_query(cx);
        }
        if let Some(input) = &self.input {
            window.focus(&input.read(cx).focus_handle(cx), cx);
        }
        cx.notify();
    }
}

impl Focusable for Select {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        if self.mode != SelectMode::Plain {
            if let Some(input) = &self.input {
                return input.read(cx).focus_handle(cx);
            }
        }
        self.focus_handle.clone()
    }
}

struct BoundsCapturer {
    select: Entity<Select>,
}

impl Element for BoundsCapturer {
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
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.size.width = relative(1.0).into();
        style.size.height = relative(1.0).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _window: &mut Window,
        cx: &mut App,
    ) -> () {
        self.select.update(cx, |this, _| {
            // The absolute child measures the content box, excluding the trigger border.
            this.last_bounds = Some(if this.mode == SelectMode::Plain && !this.border_none {
                bounds.dilate(px(1.0))
            } else {
                bounds
            });
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        _window: &mut Window,
        _: &mut App,
    ) {
    }
}

impl Select {
    fn render_searchable(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.global::<Config>().theme.clone();
        let entity = cx.entity().clone();
        let disabled = self.disabled;
        let placeholder = self.placeholder.clone();
        let window = _window.window_handle();
        let suffix_icon = if self.is_open {
            IconName::ChevronUp
        } else {
            IconName::ChevronDown
        };

        if self.input.is_none() {
            let focus_handle = self.focus_handle.clone();
            self.input = Some(cx.new(|cx| {
                Input::new("", cx)
                    .with_focus_handle(focus_handle)
                    .clearable(true)
                    .icon_suffix(IconName::ChevronDown)
            }));
        }
        if !self.is_open && !self.selected_values.is_empty() {
            self.restore_selected_display_value(cx);
        }
        if self.list_keyboard.is_none() {
            self.list_keyboard = Some(cx.new(ListKeyboard::new));
        }
        let keyboard = self.list_keyboard.as_ref().unwrap().clone();
        let query = self.query(cx);
        let matches = Self::matching_items_for(&self.items, &query, self.max_items);
        keyboard.update(cx, |state, _| state.sync(&matches, &query));
        let composing = self
            .input
            .as_ref()
            .is_some_and(|input| input.read(cx).is_composing());
        let active = keyboard.read(cx).active.is_some();
        if let Some(input) = &self.input {
            input.update(cx, |input, cx| {
                input.set_placeholder(placeholder, cx);
                input.set_disabled(disabled, cx);
                input.set_clearable(!disabled, cx);
                input.set_icon_suffix(Some(suffix_icon), cx);
                input.set_on_change({
                    let entity = entity.downgrade();
                    move |_, cx| {
                        let _ = entity.update(cx, |this, cx| {
                            this.is_open = true;
                            cx.notify();
                        });
                    }
                });
                input.set_on_clear({
                    let entity = entity.downgrade();
                    move |cx| {
                        let _ = entity.update(cx, |this, cx| {
                            this.clear_selected_values_from_input_clear(window, cx);
                        });
                    }
                });
            });
        }

        if self.is_open && !self.disabled {
            let bounds = self.last_bounds;
            let query = self.query(cx);
            let items = self.items.clone();
            let selected_values = self.selected_values.clone();
            let max_items = self.max_items;
            let empty_text = self.empty_text.clone();
            let footer = self.footer.clone();
            let close_on_click_outside = self.close_on_click_outside;
            let entity = entity.clone();
            let portal_keyboard = keyboard.clone();

            push_passive_portal(
                move |window, cx| {
                    let viewport = window.viewport_size();
                    let margin = px(8.0);
                    let estimated_height = px(280.0);
                    let (top, left, width) = bounds
                        .map(|b| {
                            let width = b
                                .size
                                .width
                                .min((viewport.width - margin * 2.0).max(px(120.0)));
                            let max_left = (viewport.width - width - margin).max(margin);
                            let left = b.left().clamp(margin, max_left);
                            let below = b.bottom() + px(4.0);
                            let fits_below = below + estimated_height <= viewport.height - margin;
                            let top = if fits_below || b.top() < viewport.height - b.bottom() {
                                below.min((viewport.height - estimated_height - margin).max(margin))
                            } else {
                                (b.top() - estimated_height - px(4.0)).max(margin)
                            };
                            (top, left, width)
                        })
                        .unwrap_or((px(120.0), px(120.0), px(300.0)));
                    let theme = &cx.global::<Config>().theme;
                    let glass = theme.glass_surface(liora_theme::GlassSurfaceKind::Popover);
                    let border_color = theme.neutral.border;
                    let entity_for_list = entity.clone();
                    let mut panel = div()
                        .absolute()
                        .top(top)
                        .left(left)
                        .w(width)
                        .overflow_hidden()
                        .rounded(px(glass.radius))
                        .bg(glass.background)
                        .border_1()
                        .border_color(glass.border)
                        .shadow(glass.shadows)
                        .occlude();

                    panel = panel.when(close_on_click_outside, |panel| {
                        panel.on_mouse_down_out({
                            let entity = entity.clone();
                            move |event, _, cx| {
                                entity.update(cx, |this, cx| {
                                    if this
                                        .last_bounds
                                        .is_some_and(|bounds| bounds.contains(&event.position))
                                    {
                                        return;
                                    }
                                    this.close_searchable(cx);
                                    cx.notify();
                                });
                            }
                        })
                    });

                    // Move owned values directly into SearchableList inside this
                    // FnOnce portal closure instead of cloning the full item list twice.
                    let list = SearchableList::new(items)
                        .id("liora-select-searchable-options")
                        .keyboard(portal_keyboard)
                        .query(query)
                        .selected_values(selected_values)
                        .empty_text(empty_text)
                        .max_items(max_items)
                        .width(width)
                        .on_select(move |item, window, cx| {
                            entity_for_list
                                .update(cx, |this, cx| this.select_item(item, window, cx));
                        });

                    panel = panel.child(list);
                    if let Some(footer) = footer {
                        panel = panel.child(
                            div()
                                .border_t_1()
                                .border_color(border_color)
                                .p_2()
                                .child(footer(window, cx)),
                        );
                    }

                    pop_in(element_id("liora-select-searchable-panel"), panel).into_any_element()
                },
                cx,
            );
        }

        div()
            .debug_selector(|| "select-searchable-trigger".into())
            .relative()
            .when(!disabled && !composing, |el| {
                el.key_context(if active {
                    "LioraListKeyboard LioraListActive"
                } else {
                    "LioraListKeyboard"
                })
            })
            .when(composing, |el| el.key_context("LioraListComposing"))
            .capture_key_down(cx.listener(Self::key_down))
            .when_some(self.width, |s, width| s.w(width))
            .when(self.width.is_none(), |s| s.w_full())
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .child(BoundsCapturer {
                        select: cx.entity().clone(),
                    }),
            )
            .children(self.input.iter().cloned())
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| this.open(window, cx)),
            )
            .on_action(cx.listener(Self::close_on_escape_action))
            .into_any_element()
    }
}

impl Render for Select {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let config = cx.global::<Config>();
        let theme = config.theme.clone();

        if self.mode != SelectMode::Plain {
            return self.render_searchable(_window, cx).into_any_element();
        }
        let display_text = self
            .selected_idx
            .and_then(|i| self.options.get(i).cloned())
            .unwrap_or_else(|| "Select...".into());

        // The open panel keeps its trigger highlighted even when the pointer owns input.
        let border_color = if self.is_open {
            theme.primary.base
        } else {
            theme.neutral.border
        };
        let text_size = self.text_size.unwrap_or(gpui::px(theme.font_size.md));
        let text_color = self.text_color.unwrap_or(theme.neutral.text_1);
        let h_px = self.padding_x.unwrap_or(gpui::px(12.0));

        let trigger_content = gpui::div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .w_full()
            .h(gpui::px(34.0))
            .px(h_px)
            .child(
                gpui::div()
                    .text_size(text_size)
                    .text_color(text_color)
                    .child(display_text),
            )
            .child(
                Icon::new(if self.is_open {
                    IconName::ChevronUp
                } else {
                    IconName::ChevronDown
                })
                .size(gpui::px(14.0))
                .color(theme.neutral.icon),
            );

        let close_on_click_outside = self.close_on_click_outside;

        if self.is_open {
            let count = self.options.len();
            let scroll = self.plain_scroll().clone();
            let entity = cx.entity().clone();
            let theme_portal = theme.clone();
            let trigger_bounds = self.last_bounds;

            push_passive_portal(
                move |_window, _cx| {
                    let (top, left, width) = if let Some(b) = trigger_bounds {
                        (b.bottom() + gpui::px(4.0), b.left(), b.size.width)
                    } else {
                        (gpui::px(100.0), gpui::px(100.0), gpui::px(200.0))
                    };

                    let entity = entity.clone();
                    let theme = theme_portal.clone();
                    let outside_entity = entity.clone();

                    let panel = gpui::div()
                        .id(element_id(format!(
                            "liora-select-options-{}",
                            entity.entity_id()
                        )))
                        // Report the viewport separately from rows which may be clipped.
                        .debug_selector(|| "select-plain-panel".into())
                        .absolute()
                        .top(top)
                        .left(left)
                        .w(width)
                        .max_h(px(PANEL_HEIGHT))
                        .bg(theme.neutral.card)
                        .rounded(gpui::px(theme.radius.md))
                        .border_1()
                        .border_color(theme.neutral.border)
                        .shadow(vec![gpui::BoxShadow {
                            color: theme.neutral.border,
                            offset: gpui::point(gpui::px(0.0), gpui::px(4.0)),
                            blur_radius: gpui::px(12.0),
                            spread_radius: gpui::px(0.0),
                            inset: false,
                        }])
                        .occlude()
                        .when(close_on_click_outside, move |panel| {
                            let entity = outside_entity.clone();
                            panel.on_mouse_down_out(move |event, _, cx| {
                                entity.update(cx, |this, cx| {
                                    if this
                                        .last_bounds
                                        .is_some_and(|bounds| bounds.contains(&event.position))
                                    {
                                        return;
                                    }
                                    this.is_open = false;
                                    cx.notify();
                                });
                            })
                        });

                    // Read each label only when GPUI requests that row. A portal may
                    // still hold a previous frame's count after options are replaced.
                    let owner = entity.clone();
                    let render_row = move |idx: usize, window: &mut Window, cx: &mut App| {
                        let select = owner.read(cx);
                        let Some(label) = select.options.get(idx).cloned() else {
                            return div().into_any_element();
                        };
                        #[cfg(test)]
                        select.plain_rows_built.update(|count| count + 1);
                        let is_selected = Some(idx) == select.selected_idx;
                        let highlight =
                            Some(idx) == select.active_idx && window.last_input_was_keyboard();
                        let disabled = select.items.get(idx).is_some_and(|item| item.disabled);
                        let entity = owner.clone();

                        gpui::div()
                            .id(element_id(format!("select-option-{}", idx)))
                            .debug_selector(move || format!("select-option-{idx}"))
                            .relative()
                            .when(highlight, |row| {
                                row.child(
                                    div()
                                        .absolute()
                                        .inset_0()
                                        .border_1()
                                        .border_color(theme.primary.base),
                                )
                            })
                            .px(gpui::px(12.0))
                            .py(px(ROW_PADDING))
                            .when(!disabled, |row| {
                                row.cursor_pointer().hover(move |s| {
                                    s.cursor_pointer().bg(if is_selected {
                                        theme.neutral.text_3.opacity(0.16)
                                    } else {
                                        theme.neutral.hover
                                    })
                                })
                            })
                            .when(disabled, |row| row.cursor_not_allowed())
                            .bg(if is_selected {
                                theme.primary.base.opacity(0.1)
                            } else {
                                theme.neutral.card
                            })
                            .child(
                                gpui::div()
                                    .text_size(gpui::px(theme.font_size.md))
                                    .text_color(if disabled {
                                        theme.neutral.text_disabled
                                    } else if is_selected {
                                        theme.primary.base
                                    } else {
                                        theme.neutral.text_1
                                    })
                                    .child(label),
                            )
                            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                cx.stop_propagation();
                            })
                            .on_click(move |_, window, cx| {
                                if !disabled {
                                    entity.update(cx, |this, cx| {
                                        this.select_option(idx, window, cx);
                                    });
                                }
                            })
                            .into_any_element()
                    };
                    let panel = match &scroll {
                        PlainScroll::Short(handle) => panel
                            .overflow_y_scroll()
                            .track_scroll(handle)
                            .children((0..count).map(|idx| render_row(idx, _window, _cx))),
                        PlainScroll::Long(state) => panel
                            .h(px(PANEL_HEIGHT))
                            .overflow_hidden()
                            .child(gpui::list(state.clone(), render_row).size_full()),
                    };

                    pop_in(
                        element_id(format!("liora-select-panel-motion-{}", entity.entity_id())),
                        panel,
                    )
                    .into_any_element()
                },
                cx,
            );
        }

        let mut el = gpui::div()
            .debug_selector(|| "select-plain-trigger".into())
            .relative()
            .when(!self.disabled, |el| {
                el.track_focus(&self.focus_handle)
                    .key_context("LioraSelectPlain")
            })
            .capture_key_down(cx.listener(Self::key_down))
            .when_some(self.width, |s, w| s.w(w))
            .when(self.width.is_none(), |s| s.w_full())
            .bg(theme.neutral.card)
            .when(!self.border_none, |s| {
                s.border_1()
                    .border_color(border_color)
                    .focus_visible(|style| style.border_color(theme.primary.base))
            });

        if self.disabled {
            el = el.cursor_not_allowed();
        } else {
            el = el.cursor_pointer().hover(|s| {
                let s = s.cursor_pointer();
                if self.border_none {
                    s
                } else {
                    s.border_color(theme.primary.base)
                }
            });
        }

        if !self.radius_none {
            if self.radius_left_none {
                el = el.rounded_r(gpui::px(theme.radius.md));
            } else if self.radius_right_none {
                el = el.rounded_l(gpui::px(theme.radius.md));
            } else {
                el = el.rounded(gpui::px(theme.radius.md));
            }
        }

        let mut element = el
            .child(
                gpui::div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .child(BoundsCapturer {
                        select: cx.entity().clone(),
                    }),
            )
            .child(trigger_content);

        if !self.disabled {
            element = element.on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.toggle_open(window, cx);
                }),
            );
        }

        let element = element
            .on_action(cx.listener(Self::close_on_escape_action))
            .into_any_element();
        element
    }
}

#[cfg(test)]
mod searchable_select_tests {
    use super::*;

    fn items() -> Vec<SearchableListItem> {
        vec![
            SearchableListItem::labeled("rust", "Rust").group("Language"),
            SearchableListItem::labeled("gpui", "GPUI")
                .description("Native UI")
                .group("Framework"),
        ]
    }

    #[test]
    fn select_reuses_searchable_list_matching_for_combobox_capabilities() {
        let matches = Select::matching_items_for(&items(), "native", 8);
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].value, "gpui");
    }

    #[test]
    fn plain_select_does_not_keep_an_out_of_range_selected_index() {
        let mut app = gpui::TestAppContext::single();
        let select = app.new(|cx| Select::new(vec!["Apple"], Some(1), cx));

        select.update(&mut app, |select, cx| {
            assert_eq!(select.selected_index(), None);

            select.set_selected_idx(Some(0), cx);
            assert_eq!(select.selected_index(), Some(0));

            select.set_selected_idx(Some(1), cx);
            assert_eq!(select.selected_index(), None);

            select.set_options(vec!["Apple".into(), "Banana".into()], cx);
            assert_eq!(select.selected_index(), None);

            select.set_selected_idx(Some(1), cx);
            assert_eq!(select.selected_index(), Some(1));
        });
        app.quit();
    }

    #[test]
    fn plain_select_ignores_invalid_option_selection_callbacks() {
        use std::cell::Cell;
        use std::rc::Rc;

        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let callback_idx = Rc::new(Cell::new(None));
        let callback_idx_for_select = callback_idx.clone();
        let select = app.new(|cx| {
            Select::new(vec!["Apple", "Banana"], Some(0), cx)
                .on_change(move |idx, _, _| callback_idx_for_select.set(Some(idx)))
        });
        let window = app.open_window(gpui::size(gpui::px(240.0), gpui::px(100.0)), |_, _| {
            SelectSurface(select.clone())
        });

        app.update_window(window.into(), |_, window, cx| {
            select.update(cx, |select, cx| {
                select.set_options(vec!["Apple".into()], cx);
                // An option from the previous frame can still be clicked.
                select.select_option(1, window, cx);
            });
            assert_eq!(callback_idx.get(), None);
            assert_eq!(select.read(cx).selected_index(), Some(0));
        })
        .unwrap();
        app.quit();
    }

    struct SelectSurface(Entity<Select>);

    impl Render for SelectSurface {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().w_full().h_full().child(self.0.clone())
        }
    }

    #[test]
    fn searchable_select_releases_after_window_removal_with_retained_input() {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let select = app.new(|cx| Select::searchable(items(), cx).selected("rust"));
        let weak = select.downgrade();
        let handle = app.add_window(move |_, _| SelectSurface(select));
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.draw(cx));
        let input = weak
            .read_with(&app, |select, _| {
                assert!(
                    select.last_bounds.is_some(),
                    "Select must render and install callbacks"
                );
                select.input.clone().expect("searchable Input")
            })
            .unwrap();

        window.update(|window, _| window.remove_window());
        drop(window);
        app.run_until_parked();

        assert!(
            weak.upgrade().is_none(),
            "Input callbacks must not retain Select after window removal"
        );
        input.update(&mut app, |input, cx| {
            input.set_value("gpui", cx);
            input.clear(cx);
        });
        assert!(weak.upgrade().is_none());
        drop(input);
        app.quit();
    }

    #[test]
    fn disabled_plain_select_click_does_not_open_or_change_selection() {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let select = app
            .new(|cx| Select::new(vec!["Apple", "Banana", "Orange"], Some(1), cx).disabled(true));
        let window = app.open_window(gpui::size(gpui::px(240.0), gpui::px(100.0)), |_, _| {
            SelectSurface(select.clone())
        });

        app.update_window(window.into(), |_, window, cx| {
            window.draw(cx);
            let position = select
                .read(cx)
                .last_bounds
                .expect("Select trigger should have bounds")
                .center();
            window.dispatch_event(
                gpui::PlatformInput::MouseDown(gpui::MouseDownEvent {
                    position,
                    button: gpui::MouseButton::Left,
                    click_count: 1,
                    ..Default::default()
                }),
                cx,
            );

            let select = select.read(cx);
            assert!(!select.is_open);
            assert_eq!(select.selected_idx, Some(1));
        })
        .unwrap();
        app.quit();
    }

    #[test]
    fn searchable_clear_click_notifies_once_without_query_selection_changes() {
        use std::{cell::RefCell, rc::Rc};

        for multiple in [false, true] {
            let mut app = gpui::TestAppContext::single();
            app.update(crate::init_liora);
            let events = Rc::new(RefCell::new(Vec::<Vec<SharedString>>::new()));
            let observed = events.clone();
            let select = app.new(|cx| {
                let select = Select::searchable(items(), cx).width(px(300.0));
                let select = if multiple {
                    select.multiple().selected_values(vec!["rust", "gpui"])
                } else {
                    select.selected("rust")
                };
                select.on_values_change(move |values, _, _| observed.borrow_mut().push(values))
            });
            let root = select.clone();
            let handle = app.add_window(move |_, _| SelectSurface(root));
            let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
            window.update(|window, cx| window.draw(cx));
            assert!(events.borrow().is_empty());
            let input = select.read_with(&app, |select, _| select.input.clone().unwrap());
            let selected = select.read_with(&app, |select, _| select.selected_values.clone());
            window.update(|window, cx| window.focus(&input.read(cx).focus_handle(cx), cx));
            window.simulate_keystrokes("ctrl-a");
            window.simulate_input("g");
            window.simulate_keystrokes("backspace");
            window.update(|window, cx| window.draw(cx));
            assert_eq!(
                select.read_with(&app, |select, _| select.selected_values.clone()),
                selected
            );
            assert!(
                events.borrow().is_empty(),
                "editing/deleting a query must preserve selection"
            );
            window.simulate_keystrokes("escape");
            window.update(|window, cx| window.draw(cx));
            // Input's trailing X precedes its 16px suffix icon and 12px padding.
            let clear_position = gpui::point(px(264.0), px(17.0));
            window.simulate_click(clear_position, gpui::Modifiers::none());
            window.update(|window, cx| window.draw(cx));
            assert!(select.read_with(&app, |select, _| select.selected_values.is_empty()));
            assert_eq!(
                *events.borrow(),
                vec![Vec::<SharedString>::new()],
                "multiple={multiple}"
            );

            window.simulate_click(gpui::point(px(12.0), px(17.0)), gpui::Modifiers::none());
            window.update(|window, cx| window.draw(cx));
            assert!(select.read_with(&app, |select, _| select.is_open));
            window.update(|window, cx| window.focus(&input.read(cx).focus_handle(cx), cx));
            window.simulate_input("rust");
            window.update(|window, cx| window.draw(cx));
            assert_eq!(
                input.read_with(&app, |input, _| input.value()).as_ref(),
                "rust"
            );
            assert_eq!(
                events.borrow().len(),
                1,
                "typing a query must not change selection"
            );
            window.simulate_click(clear_position, gpui::Modifiers::none());
            window.update(|window, cx| window.draw(cx));
            assert!(input.read_with(&app, |input, _| input.value().is_empty()));
            assert_eq!(
                events.borrow().len(),
                1,
                "clearing only a query must not emit"
            );
            window.update(|_, cx| input.update(cx, |input, cx| input.clear(cx)));
            assert_eq!(events.borrow().len(), 1, "empty clear must not emit");

            window.update(|_, cx| {
                select.update(cx, |select, cx| {
                    select.selected_values = vec!["rust".into()];
                    select.restore_selected_display_value(cx);
                });
            });
            assert_eq!(
                events.borrow().len(),
                1,
                "programmatic display sync must not emit"
            );
            window.update(|_, cx| {
                input.update(cx, |input, cx| input.clear(cx));
                // A later mutation in the same effect cycle must not rewrite the queued event.
                select.update(cx, |select, _| select.selected_values = vec!["gpui".into()]);
            });
            assert_eq!(
                *events.borrow(),
                vec![Vec::<SharedString>::new(), Vec::new()]
            );
            app.quit();
        }
    }

    struct CallbackSelectSurface(Entity<Select>);

    impl Render for CallbackSelectSurface {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .relative()
                .size_full()
                .child(self.0.clone())
                .child(crate::PortalLayer)
        }
    }

    #[test]
    fn selection_callbacks_can_read_and_update_their_select() {
        use std::{cell::Cell, rc::Rc};

        for mode in [
            SelectMode::Plain,
            SelectMode::Searchable,
            SelectMode::Multiple,
        ] {
            let mut app = gpui::TestAppContext::single();
            app.update(crate::init_liora);
            let calls = Rc::new(Cell::new(0));
            let observed = calls.clone();
            let select = app.new(|cx| {
                let owner = cx.weak_entity();
                match mode {
                    SelectMode::Plain => Select::new(vec!["Apple", "Banana"], Some(1), cx)
                        .width(px(300.0))
                        .on_change(move |index, _, cx| {
                            let select = owner.upgrade().unwrap();
                            assert_eq!(index, 0);
                            assert_eq!(select.read(cx).selected_index(), Some(0));
                            assert!(!select.read(cx).is_open);
                            select.update(cx, |this, cx| {
                                this.set_options(vec!["Replacement".into()], cx);
                                this.set_selected_idx(None, cx);
                            });
                            observed.set(observed.get() + 1);
                        }),
                    SelectMode::Searchable | SelectMode::Multiple => {
                        Select::searchable_values(vec!["Apple", "Banana"], cx)
                            .mode(mode)
                            .on_values_change(move |values, _, cx| {
                                let select = owner.upgrade().unwrap();
                                assert_eq!(values, vec![SharedString::from("Apple")]);
                                assert_eq!(select.read(cx).selected_values_ref(), values);
                                assert_eq!(select.read(cx).is_open, mode == SelectMode::Multiple);
                                assert_eq!(
                                    select.read(cx).query(cx).as_ref(),
                                    if mode == SelectMode::Multiple {
                                        ""
                                    } else {
                                        "Apple"
                                    }
                                );
                                select.update(cx, |this, cx| {
                                    this.selected_values = vec!["Banana".into()];
                                    cx.notify();
                                });
                                observed.set(observed.get() + 1);
                            })
                    }
                }
            });
            let root = select.clone();
            let handle = app.add_window(move |_, _| CallbackSelectSurface(root));
            let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
            window.update(|window, _| window.activate_window());
            window.run_until_parked();
            window.update(|window, cx| window.draw(cx));
            window.simulate_click(gpui::point(px(12.0), px(12.0)), gpui::Modifiers::none());
            window.update(|window, cx| window.draw(cx));
            let bounds = select.read_with(&app, |this, _| {
                assert!(this.is_open);
                this.last_bounds.unwrap()
            });
            window.simulate_click(
                gpui::point(bounds.left() + px(20.0), bounds.bottom() + px(20.0)),
                gpui::Modifiers::none(),
            );
            window.run_until_parked();
            window.update(|window, cx| window.draw(cx));
            assert_eq!(calls.get(), 1, "mode={mode:?}");
            select.read_with(&app, |this, _| {
                if mode == SelectMode::Plain {
                    assert_eq!(this.options, vec![SharedString::from("Replacement")]);
                    assert_eq!(this.selected_index(), None);
                } else {
                    assert_eq!(this.selected_values_ref(), &[SharedString::from("Banana")]);
                }
            });
            assert_eq!(calls.get(), 1, "redraw must not repeat the callback");
            app.quit();
        }
    }

    #[test]
    fn escape_closes_focused_select_and_respects_close_policy_in_both_modes() {
        for (mode, close_on_escape, expected_open) in [
            (SelectMode::Plain, true, false),
            (SelectMode::Searchable, true, false),
            (SelectMode::Plain, false, true),
            (SelectMode::Searchable, false, true),
        ] {
            let mut app = gpui::TestAppContext::single();
            app.update(crate::init_liora);
            let select = app.new(|cx| match mode {
                SelectMode::Plain => Select::new(vec!["Apple", "Banana"], Some(0), cx)
                    .close_on_escape(close_on_escape),
                SelectMode::Searchable => {
                    Select::searchable(items(), cx).close_on_escape(close_on_escape)
                }
                SelectMode::Multiple => unreachable!(),
            });
            let root = select.clone();
            let handle = app.add_window(move |_, _| SelectSurface(root));
            let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);

            window.update(|window, cx| window.draw(cx));
            window.simulate_click(gpui::point(px(8.0), px(8.0)), gpui::Modifiers::none());
            window.update(|window, cx| window.draw(cx));
            assert!(select.read_with(&app, |select, _| select.is_open));

            window.simulate_keystrokes("escape");
            window.update(|window, cx| window.draw(cx));
            assert_eq!(
                select.read_with(&app, |select, _| select.is_open),
                expected_open,
                "mode={mode:?}, close_on_escape={close_on_escape}"
            );
            app.quit();
        }
    }
}

#[cfg(test)]
#[path = "select_keyboard_tests.rs"]
mod keyboard_tests;
