//! Date Picker module.
//!
//! This public module implements the Liora date picker popup for single date and date range selection. It keeps the reusable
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

use crate::calendar::{month_heading, weekday_labels, weekday_monday_based};
use crate::gpui_compat::element_id;
use crate::motion::pop_in;
use chrono::Datelike;
use gpui::{
    App, Bounds, Context, Element, ElementId, Entity, GlobalElementId, Hsla, InspectorElementId,
    IntoElement, LayoutId, MouseButton, Pixels, Render, SharedString, Window, actions, div,
    prelude::*, px,
};
use liora_core::{Config, LocalesContext, locales, push_passive_portal, tr};
use liora_icons::Icon;
use liora_icons_lucide::IconName;

actions!(
    date_picker,
    [
        #[doc = "Keyboard action that closes the active date picker popup."]
        DatePickerClose
    ]
);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
/// Fluent native GPUI component for rendering Liora date value.
pub struct DateValue {
    /// Signed proleptic Gregorian year, including year zero.
    pub year: i32,
    /// One-based calendar month.
    pub month: u32,
    /// One-based day within the month.
    pub day: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
/// Options that control date picker type behavior.
pub enum DatePickerType {
    #[default]
    /// Selects a single calendar date.
    Date,
    /// Selects a start and end calendar date.
    DateRange,
    /// Selects a single month.
    Month,
    /// Selects a start and end month.
    MonthRange,
    /// Selects a single year.
    Year,
    /// Selects a start and end year.
    YearRange,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Options that control date picker selection behavior.
pub enum DatePickerSelection {
    /// Stores a single selection value.
    Single(Option<DateValue>),
    /// Stores a range selection value.
    Range {
        /// Inclusive start date for the selected range.
        start: Option<DateValue>,
        /// Inclusive end date for the selected range.
        end: Option<DateValue>,
    },
}

/// Fluent native GPUI component for rendering Liora date picker.
pub struct DatePicker {
    id: SharedString,
    picker_type: DatePickerType,
    value: Option<DateValue>,
    range_start: Option<DateValue>,
    range_end: Option<DateValue>,
    view_year: i32,
    view_month: u32,
    is_open: bool,
    keyboard: Option<DateKeyboard>,
    placeholder: Option<SharedString>,
    display_format: Option<SharedString>,
    range_separator: Option<SharedString>,
    width: Option<Pixels>,
    disabled: bool,
    last_bounds: Option<Bounds<Pixels>>,
    close_on_click_outside: bool,
    close_on_escape: bool,
    on_change: Option<std::rc::Rc<dyn Fn(Option<DateValue>, &mut Window, &mut App) + 'static>>,
    on_range_change: Option<
        std::rc::Rc<dyn Fn(Option<DateValue>, Option<DateValue>, &mut Window, &mut App) + 'static>,
    >,
    on_selection_change:
        Option<std::rc::Rc<dyn Fn(DatePickerSelection, &mut Window, &mut App) + 'static>>,
}

struct DateKeyboard {
    trigger: gpui::FocusHandle,
    grid: gpui::FocusHandle,
    headers: [gpui::FocusHandle; 4],
    active: DateValue,
    activation: Option<(usize, &'static str)>,
    pointer_origin: Option<usize>,
}

impl DateValue {
    /// Creates `DateValue` initialized from the supplied year, month, and day.
    pub fn new(year: i32, month: u32, day: u32) -> Option<Self> {
        if !(1..=12).contains(&month) || day == 0 || day > days_in_month(year, month) {
            return None;
        }
        Some(Self { year, month, day })
    }

    /// Performs the format operation used by this component.
    pub fn format(&self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl DatePicker {
    /// Creates an empty picker displaying the current local month, with no callbacks attached.
    /// Built-in labels follow the active locale at render time; dates and Monday-first layout do not change.
    pub fn new() -> Self {
        let today = chrono::Local::now();
        Self {
            id: liora_core::unique_id("date-picker"),
            picker_type: DatePickerType::Date,
            value: None,
            range_start: None,
            range_end: None,
            view_year: today.year(),
            view_month: today.month(),
            is_open: false,
            keyboard: None,
            placeholder: None,
            display_format: None,
            range_separator: None,
            width: None,
            disabled: false,
            last_bounds: None,
            close_on_click_outside: true,
            close_on_escape: true,
            on_change: None,
            on_range_change: None,
            on_selection_change: None,
        }
    }

    /// Assigns a stable element id used by GPUI state, hit testing, and automated interaction tests.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = id.into();
        self
    }

    /// Selects single-date or range picking behavior.
    pub fn picker_type(mut self, picker_type: DatePickerType) -> Self {
        self.picker_type = picker_type;
        self.value = self.value.map(|value| normalize_value(value, picker_type));
        if let (Some(start), Some(end)) = (self.range_start, self.range_end) {
            (self.range_start, self.range_end) = {
                let (start, end) = ordered_pair(
                    normalize_value(start, picker_type),
                    normalize_value(end, picker_type),
                );
                (Some(start), Some(end))
            };
        } else {
            self.range_start = self
                .range_start
                .map(|value| normalize_value(value, picker_type));
            self.range_end = self
                .range_end
                .map(|value| normalize_value(value, picker_type));
        }
        if let Some(value) = self.value.or(self.range_start).or(self.range_end) {
            self.view_year = value.year;
            self.view_month = value.month;
        }
        self
    }

    /// Sets the date value used by the component.
    pub fn date(self) -> Self {
        self.picker_type(DatePickerType::Date)
    }

    /// Sets the date range value used by the component.
    pub fn date_range(self) -> Self {
        self.picker_type(DatePickerType::DateRange)
    }

    /// Sets the month value used by the component.
    pub fn month(self) -> Self {
        self.picker_type(DatePickerType::Month)
    }

    /// Sets the month range value used by the component.
    pub fn month_range(self) -> Self {
        self.picker_type(DatePickerType::MonthRange)
    }

    /// Sets the year value used by the component.
    pub fn year(self) -> Self {
        self.picker_type(DatePickerType::Year)
    }

    /// Sets the year range value used by the component.
    pub fn year_range(self) -> Self {
        self.picker_type(DatePickerType::YearRange)
    }

    /// Returns the serialized value used by forms, configuration, or persistence.
    pub fn value(mut self, value: DateValue) -> Self {
        self.view_year = value.year;
        self.view_month = value.month;
        self.value = Some(normalize_value(value, self.picker_type));
        self
    }

    /// Sets the range value used by the component.
    pub fn range(mut self, start: DateValue, end: DateValue) -> Self {
        let (start, end) = ordered_pair(
            normalize_value(start, self.picker_type),
            normalize_value(end, self.picker_type),
        );
        self.view_year = start.year;
        self.view_month = start.month;
        self.range_start = Some(start);
        self.range_end = Some(end);
        self
    }

    /// Uses literal placeholder text, unchanged by locale or picker-type changes.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Sets the format displayed or consumed by the component.
    pub fn format(mut self, format: impl Into<SharedString>) -> Self {
        self.display_format = Some(format.into());
        self
    }

    /// Uses a literal range separator, unchanged by locale changes.
    pub fn range_separator(mut self, separator: impl Into<SharedString>) -> Self {
        self.range_separator = Some(separator.into());
        self
    }

    /// Sets the component width token used during GPUI layout.
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// Applies the predefined width md sizing preset.
    pub fn width_md(self) -> Self {
        self.width(px(260.0))
    }

    /// Applies the predefined width lg sizing preset.
    pub fn width_lg(self) -> Self {
        self.width(px(320.0))
    }

    /// Toggles the disabled state and suppresses user interaction when enabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Updates the disabled state without replacing the component entity.
    pub fn set_disabled(&mut self, disabled: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled == disabled {
            return;
        }
        self.disabled = disabled;
        if disabled {
            self.cancel_activation();
            self.close(cx);
            if let Some(keyboard) = &self.keyboard {
                if keyboard.trigger.is_focused(window)
                    || keyboard.grid.is_focused(window)
                    || keyboard
                        .headers
                        .iter()
                        .any(|handle| handle.is_focused(window))
                {
                    window.blur(cx);
                }
            }
        }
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
        cx.bind_keys([gpui::KeyBinding::new("escape", DatePickerClose, None)]);
    }

    fn close_on_escape_action(
        &mut self,
        _: &DatePickerClose,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.close_on_escape && self.is_open {
            self.close(cx);
            if !self.disabled {
                if let Some(keyboard) = &self.keyboard {
                    keyboard.trigger.focus(window, cx);
                }
            }
        } else {
            cx.propagate();
        }
    }

    /// Registers a callback that runs when change occurs.
    pub fn on_change(
        mut self,
        f: impl Fn(Option<DateValue>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(std::rc::Rc::new(f));
        self
    }

    /// Registers a callback that runs when range change occurs.
    pub fn on_range_change(
        mut self,
        f: impl Fn(Option<DateValue>, Option<DateValue>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_range_change = Some(std::rc::Rc::new(f));
        self
    }

    /// Registers a callback that runs when selection change occurs.
    pub fn on_selection_change(
        mut self,
        f: impl Fn(DatePickerSelection, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selection_change = Some(std::rc::Rc::new(f));
        self
    }

    /// Updates the stored on change value and keeps the existing component identity.
    pub fn set_on_change(
        &mut self,
        f: impl Fn(Option<DateValue>, &mut Window, &mut App) + 'static,
        _cx: &mut Context<Self>,
    ) {
        self.on_change = Some(std::rc::Rc::new(f));
    }

    /// Updates the stored on range change value and keeps the existing component identity.
    pub fn set_on_range_change(
        &mut self,
        f: impl Fn(Option<DateValue>, Option<DateValue>, &mut Window, &mut App) + 'static,
        _cx: &mut Context<Self>,
    ) {
        self.on_range_change = Some(std::rc::Rc::new(f));
    }

    /// Updates the stored on selection change value and keeps the existing component identity.
    pub fn set_on_selection_change(
        &mut self,
        f: impl Fn(DatePickerSelection, &mut Window, &mut App) + 'static,
        _cx: &mut Context<Self>,
    ) {
        self.on_selection_change = Some(std::rc::Rc::new(f));
    }

    /// Updates the stored value value and keeps the existing component identity.
    pub fn set_value(&mut self, value: Option<DateValue>, cx: &mut Context<Self>) {
        self.value = value.map(|value| normalize_value(value, self.picker_type));
        if let Some(value) = self.value {
            self.view_year = value.year;
            self.view_month = value.month;
        }
        self.cancel_activation();
        self.anchor_active();
        cx.notify();
    }

    /// Updates the stored range value and keeps the existing component identity.
    pub fn set_range(
        &mut self,
        start: Option<DateValue>,
        end: Option<DateValue>,
        cx: &mut Context<Self>,
    ) {
        let start = start.map(|value| normalize_value(value, self.picker_type));
        let end = end.map(|value| normalize_value(value, self.picker_type));
        match (start, end) {
            (Some(start), Some(end)) => {
                let (start, end) = ordered_pair(start, end);
                self.range_start = Some(start);
                self.range_end = Some(end);
            }
            (start, end) => {
                self.range_start = start;
                self.range_end = end;
            }
        }
        if let Some(value) = self.range_start.or(self.range_end) {
            self.view_year = value.year;
            self.view_month = value.month;
        }
        self.cancel_activation();
        self.anchor_active();
        cx.notify();
    }

    /// Performs the value ref operation used by this component.
    pub fn value_ref(&self) -> Option<DateValue> {
        self.value
    }

    /// Performs the range ref operation used by this component.
    pub fn range_ref(&self) -> (Option<DateValue>, Option<DateValue>) {
        (self.range_start, self.range_end)
    }

    fn display_text(&self, cx: &impl LocalesContext) -> String {
        if self.picker_type.is_range() {
            match (self.range_start, self.range_end) {
                (Some(start), Some(end)) => format!(
                    "{}{}{}",
                    self.format_value(start),
                    self.resolved_separator(cx),
                    self.format_value(end)
                ),
                (Some(start), None) => {
                    format!(
                        "{}{}",
                        self.format_value(start),
                        self.resolved_separator(cx)
                    )
                }
                _ => self.resolved_placeholder(cx).to_string(),
            }
        } else {
            self.value
                .map(|value| self.format_value(value))
                .unwrap_or_else(|| self.resolved_placeholder(cx).to_string())
        }
    }

    fn resolved_placeholder(&self, cx: &impl LocalesContext) -> SharedString {
        self.placeholder
            .clone()
            .unwrap_or_else(|| tr(cx, default_placeholder(self.picker_type)))
    }

    fn resolved_separator(&self, cx: &impl LocalesContext) -> SharedString {
        self.range_separator
            .clone()
            .unwrap_or_else(|| tr(cx, locales::date_picker::range_separator))
    }

    fn format_value(&self, value: DateValue) -> String {
        let format = self
            .display_format
            .as_ref()
            .map(|format| format.as_ref())
            .unwrap_or_else(|| default_format(self.picker_type));
        format_date_value(value, format)
    }

    fn has_display_value(&self) -> bool {
        if self.picker_type.is_range() {
            self.range_start.is_some()
        } else {
            self.value.is_some()
        }
    }

    fn anchor_active(&mut self) {
        let first_visible = || DateValue {
            year: if matches!(
                self.picker_type,
                DatePickerType::Year | DatePickerType::YearRange
            ) {
                year_page_start(self.view_year)
            } else {
                self.view_year
            },
            month: if matches!(
                self.picker_type,
                DatePickerType::Date | DatePickerType::DateRange
            ) {
                self.view_month
            } else {
                1
            },
            day: 1,
        };
        let active = if self.picker_type.is_range() {
            self.range_end
                .filter(|value| self.in_view(*value))
                .or_else(|| self.range_start.filter(|value| self.in_view(*value)))
                .unwrap_or_else(first_visible)
        } else {
            self.value
                .filter(|value| self.in_view(*value))
                .unwrap_or_else(first_visible)
        };
        if let Some(keyboard) = &mut self.keyboard {
            keyboard.active = active;
        }
    }

    fn in_view(&self, value: DateValue) -> bool {
        match self.picker_type {
            DatePickerType::Date | DatePickerType::DateRange => {
                value.year == self.view_year && value.month == self.view_month
            }
            DatePickerType::Month | DatePickerType::MonthRange => value.year == self.view_year,
            DatePickerType::Year | DatePickerType::YearRange => {
                let start = year_page_start(self.view_year);
                (start..=start + 11).contains(&value.year)
            }
        }
    }

    fn date_key(
        &mut self,
        event: &gpui::KeyDownEvent,
        origin: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.disabled {
            return;
        }
        let key = &event.keystroke;
        let m = key.modifiers;
        if m.control || m.alt || m.platform || m.function {
            return;
        }
        if key.key == "tab" && self.is_open {
            let keyboard = self.keyboard.as_ref().unwrap();
            let two_headers = !matches!(
                self.picker_type,
                DatePickerType::Date | DatePickerType::DateRange
            );
            match (origin, m.shift) {
                (5, false) => keyboard.headers[0].focus(window, cx),
                (4, true) => keyboard.headers[3].focus(window, cx),
                (4, false) => {
                    keyboard.trigger.focus(window, cx);
                    window.focus_next(cx);
                    self.close(cx);
                }
                (5, true) | (0, true) => {
                    keyboard.trigger.focus(window, cx);
                    window.focus_prev(cx);
                    self.close(cx);
                }
                (0, false) if two_headers => keyboard.headers[3].focus(window, cx),
                (0, false) => keyboard.headers[1].focus(window, cx),
                (3, false) => keyboard.grid.focus(window, cx),
                (3, true) if two_headers => keyboard.headers[0].focus(window, cx),
                (3, true) => keyboard.headers[2].focus(window, cx),
                (i @ 1..=2, false) => keyboard.headers[i + 1].focus(window, cx),
                (i @ 1..=2, true) => keyboard.headers[i - 1].focus(window, cx),
                _ => return,
            }
        } else if origin == 4 && self.is_open && !m.shift {
            let current = self.keyboard.as_ref().unwrap().active;
            let target = match self.picker_type {
                DatePickerType::Date | DatePickerType::DateRange => {
                    let weekday =
                        weekday_monday_based(current.year, current.month, current.day) as i32;
                    match key.key.as_str() {
                        "left" => shift_date(current, -1),
                        "right" => shift_date(current, 1),
                        "up" => shift_date(current, -7),
                        "down" => shift_date(current, 7),
                        "home" => shift_date(current, -weekday),
                        "end" => shift_date(current, 6 - weekday),
                        "pageup" => shift_date_month(current, -1),
                        "pagedown" => shift_date_month(current, 1),
                        _ => None,
                    }
                }
                DatePickerType::Month | DatePickerType::MonthRange => {
                    let index = current.month as i32 - 1;
                    let row_start = index / 3 * 3;
                    let target = match key.key.as_str() {
                        "left" => index - 1,
                        "right" => index + 1,
                        "up" => index - 3,
                        "down" => index + 3,
                        "home" => row_start,
                        "end" => row_start + 2,
                        _ => return,
                    };
                    let month_index = i64::from(current.year) * 12 + i64::from(current.month) - 1
                        + i64::from(target - index);
                    let year = match i32::try_from(month_index.div_euclid(12)) {
                        Ok(year) => year,
                        Err(_) => return,
                    };
                    Some(DateValue {
                        year,
                        month: month_index.rem_euclid(12) as u32 + 1,
                        day: 1,
                    })
                }
                DatePickerType::Year | DatePickerType::YearRange => {
                    let index = current.year - year_page_start(self.view_year);
                    let row_start = index / 4 * 4;
                    let target = match key.key.as_str() {
                        "left" => index - 1,
                        "right" => index + 1,
                        "up" => index - 4,
                        "down" => index + 4,
                        "home" => row_start,
                        "end" => row_start + 3,
                        _ => return,
                    };
                    let year =
                        match i32::try_from(i64::from(current.year) + i64::from(target - index)) {
                            Ok(year) => year,
                            Err(_) => return,
                        };
                    Some(DateValue {
                        year,
                        month: 1,
                        day: 1,
                    })
                }
            };
            if let Some(target) = target {
                self.view_year = target.year;
                self.view_month = target.month;
                self.keyboard.as_mut().unwrap().active = target;
                cx.notify();
            }
        } else {
            return;
        }
        window.prevent_default();
        cx.stop_propagation();
    }

    fn activation_down(&mut self, event: &gpui::KeyDownEvent, origin: usize) {
        let keyboard = self.keyboard.as_mut().unwrap();
        let key = match event.keystroke.key.as_str() {
            "enter" => "enter",
            "space" => "space",
            _ => {
                keyboard.activation = None;
                return;
            }
        };
        keyboard.pointer_origin = None;
        if self.disabled || event.keystroke.modifiers != gpui::Modifiers::none() {
            keyboard.activation = None;
        } else if !event.is_held {
            keyboard.activation = match keyboard.activation {
                Some(pending) if pending != (origin, key) => None,
                _ => Some((origin, key)),
            };
        }
    }
    fn activation_up(&mut self, event: &gpui::KeyUpEvent) {
        if matches!(event.keystroke.key.as_str(), "enter" | "space") {
            if let Some(keyboard) = &mut self.keyboard {
                keyboard.activation = None;
            }
        }
    }

    fn pointer_down(&mut self, origin: usize) {
        self.keyboard.as_mut().unwrap().activation = None;
        self.keyboard.as_mut().unwrap().pointer_origin = (!self.disabled).then_some(origin);
    }

    fn activation_click(&mut self, event: &gpui::ClickEvent, origin: usize) -> bool {
        let keyboard = self.keyboard.as_mut().unwrap();
        match event {
            gpui::ClickEvent::Keyboard(click) => {
                keyboard.pointer_origin = None;
                let key = match click.button {
                    gpui::KeyboardButton::Enter => "enter",
                    gpui::KeyboardButton::Space => "space",
                };
                keyboard.activation.take() == Some((origin, key)) && !self.disabled
            }
            gpui::ClickEvent::Mouse(click) => {
                keyboard.activation = None;
                keyboard.pointer_origin.take() == Some(origin)
                    && click.down.button == MouseButton::Left
                    && click.up.button == MouseButton::Left
                    && !self.disabled
            }
            gpui::ClickEvent::Touch(_) => {
                keyboard.activation = None;
                keyboard.pointer_origin.take() == Some(origin) && !self.disabled
            }
        }
    }

    fn toggle_open(&mut self, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        self.is_open = !self.is_open;
        self.cancel_activation();
        cx.notify();
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        if self.is_open {
            self.cancel_activation();
            self.is_open = false;
            cx.notify();
        }
    }

    fn select_value(&mut self, value: DateValue, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled || !self.is_open {
            return;
        }
        let value = normalize_value(value, self.picker_type);
        if self.picker_type.is_range() {
            match (self.range_start, self.range_end) {
                (None, _) | (Some(_), Some(_)) => {
                    self.range_start = Some(value);
                    self.range_end = None;
                }
                (Some(start), None) => {
                    let (start, end) = ordered_pair(start, value);
                    self.range_start = Some(start);
                    self.range_end = Some(end);
                    self.is_open = false;
                }
            }
        } else {
            self.value = Some(value);
            self.is_open = false;
        }
        self.view_year = value.year;
        self.view_month = value.month;
        if let Some(keyboard) = &mut self.keyboard {
            keyboard.active = value;
            keyboard.activation = None;
            if !self.is_open && !self.disabled {
                keyboard.trigger.focus(window, cx);
            } else if self.is_open {
                keyboard.grid.focus(window, cx);
            }
        }
        self.emit_change(window, cx);
        cx.notify();
    }

    fn emit_change(&self, window: &mut Window, cx: &mut App) {
        let selection = if self.picker_type.is_range() {
            DatePickerSelection::Range {
                start: self.range_start,
                end: self.range_end,
            }
        } else {
            DatePickerSelection::Single(self.value)
        };
        let on_change = self.on_change.clone();
        let on_range_change = self.on_range_change.clone();
        let on_selection_change = self.on_selection_change.clone();
        if (self.picker_type.is_range() && on_range_change.is_none()
            || !self.picker_type.is_range() && on_change.is_none())
            && on_selection_change.is_none()
        {
            return;
        }
        window.defer(cx, move |window, cx| {
            match selection {
                DatePickerSelection::Range { start, end } => {
                    if let Some(callback) = on_range_change {
                        callback(start, end, window, cx);
                    }
                }
                DatePickerSelection::Single(value) => {
                    if let Some(callback) = on_change {
                        callback(value, window, cx);
                    }
                }
            }
            if let Some(callback) = on_selection_change {
                callback(selection, window, cx);
            }
        });
    }

    fn cancel_activation(&mut self) {
        if let Some(keyboard) = &mut self.keyboard {
            keyboard.activation = None;
            keyboard.pointer_origin = None;
        }
    }

    fn shift_month(&mut self, delta: i32, cx: &mut Context<Self>) {
        let month_index = (i64::from(self.view_year) * 12 + i64::from(self.view_month) - 1
            + i64::from(delta))
        .clamp(i64::from(i32::MIN) * 12, i64::from(i32::MAX) * 12 + 11);
        self.view_year = month_index.div_euclid(12) as i32;
        self.view_month = month_index.rem_euclid(12) as u32 + 1;
        self.anchor_active();
        cx.notify();
    }

    fn shift_year(&mut self, delta: i32, cx: &mut Context<Self>) {
        self.view_year = self.view_year.saturating_add(delta);
        self.anchor_active();
        cx.notify();
    }
}

impl DatePickerType {
    fn is_range(self) -> bool {
        matches!(
            self,
            DatePickerType::DateRange | DatePickerType::MonthRange | DatePickerType::YearRange
        )
    }
}

impl Render for DatePicker {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        if self.keyboard.is_none() {
            self.keyboard = Some(DateKeyboard {
                trigger: cx.focus_handle().tab_stop(true),
                grid: cx.focus_handle().tab_stop(true),
                headers: std::array::from_fn(|_| cx.focus_handle().tab_stop(true)),
                active: normalize_value(
                    DateValue {
                        year: self.view_year,
                        month: self.view_month,
                        day: 1,
                    },
                    self.picker_type,
                ),
                activation: None,
                pointer_origin: None,
            });
            self.anchor_active();
        }
        if self.disabled {
            self.cancel_activation();
            if self.is_open {
                self.close(cx);
            }
            let keyboard = self.keyboard.as_ref().unwrap();
            if keyboard.trigger.is_focused(_window)
                || keyboard.grid.is_focused(_window)
                || keyboard
                    .headers
                    .iter()
                    .any(|handle| handle.is_focused(_window))
            {
                _window.blur(cx);
            }
        }
        let entity = cx.entity().clone();
        let display = self.display_text(cx);
        let range_start_text = self.range_start.map(|value| self.format_value(value));
        let range_end_text = self.range_end.map(|value| self.format_value(value));
        let range_separator = self.resolved_separator(cx);
        let is_range = self.picker_type.is_range();
        let has_value = self.has_display_value();
        let trigger_focus = self.keyboard.as_ref().unwrap().trigger.clone();
        let aria_display = if is_range && range_start_text.is_some() && range_end_text.is_none() {
            format!("{display}{}", tr(cx, locales::date_picker::select_end))
        } else {
            display.clone()
        };

        if self.is_open {
            let picker_id = self.id.clone();
            let bounds = self.last_bounds;
            let close_on_click_outside = self.close_on_click_outside;
            let popup_entity = entity.clone();
            push_passive_portal(
                move |_window, _cx| {
                    let popup = div()
                        .when(close_on_click_outside, |panel| {
                            let close_entity = popup_entity.clone();
                            panel.on_mouse_down_out(move |event, _, cx| {
                                if event.button == MouseButton::Left
                                    && !bounds.is_some_and(|b| b.contains(&event.position))
                                {
                                    close_entity.update(cx, |picker, cx| picker.close(cx));
                                }
                            })
                        })
                        .child(pop_in(
                            element_id(format!("{}-panel-motion", picker_id)),
                            div()
                                .when_some(bounds, |panel, bounds| {
                                    let max_width =
                                        (_window.viewport_size().width - px(16.0)).max(px(1.0));
                                    panel.w(bounds.size.width.max(px(300.0)).min(max_width))
                                })
                                .child(render_picker_panel(picker_id, popup_entity, _window, _cx)),
                        ));
                    if let Some(bounds) = bounds {
                        gpui::anchored()
                            .anchor(gpui::Anchor::TopLeft)
                            .attach(bounds, gpui::Anchor::BottomLeft)
                            .offset(gpui::point(px(0.0), px(4.0)))
                            .snap_to_window_with_margin(px(8.0))
                            .child(popup)
                            .into_any_element()
                    } else {
                        popup.into_any_element()
                    }
                },
                cx,
            );
        }

        let border_color = if self.is_open {
            theme.primary.base
        } else {
            theme.neutral.border
        };

        div()
            .relative()
            .when_some(self.width, |s, width| s.w(width))
            .when(self.width.is_none(), |s| s.w(px(220.0)))
            .h(px(34.0))
            .id(element_id(format!("{}-trigger", self.id)))
            .debug_selector({
                let id = self.id.clone();
                move || format!("{id}-trigger")
            })
            .when(!self.disabled, |trigger| {
                trigger.track_focus(&trigger_focus)
            })
            .role(gpui::Role::Button)
            .aria_label(aria_display)
            .aria_expanded(self.is_open)
            .when(self.disabled, |trigger| {
                trigger.a11y_synthetic_children(|builder| builder.parent_node().set_disabled())
            })
            // Highlight the existing 1 px border without widening it so keyboard focus
            // never shifts the trigger layout.
            .focus_visible(|style| style.border_color(theme.primary.base))
            .capture_key_down(|event, window, _| prevent_held_activation(event, window))
            .on_key_down(cx.listener(|this, event, window, cx| {
                this.activation_down(event, 5);
                this.date_key(event, 5, window, cx);
            }))
            .on_key_up(cx.listener(|this, event, _, _| this.activation_up(event)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.pointer_down(5)),
            )
            .on_click(cx.listener(|this, event, window, cx| {
                if this.activation_click(event, 5) {
                    this.toggle_open(cx);
                    if this.is_open {
                        this.anchor_active();
                        this.keyboard.as_ref().unwrap().grid.focus(window, cx);
                    }
                }
            }))
            .flex()
            .items_center()
            .gap_2()
            .px_3()
            .bg(if self.disabled {
                theme.neutral.hover
            } else {
                theme.neutral.card
            })
            .border_1()
            .border_color(border_color)
            .rounded(px(theme.radius.md))
            .cursor_pointer()
            .hover(|s| s.cursor_pointer().border_color(theme.primary.base))
            .child(div().flex_1().min_w(px(0.0)).child(if is_range {
                render_range_trigger_text(
                    range_start_text,
                    range_end_text,
                    range_separator,
                    self.resolved_placeholder(cx),
                    has_value,
                    &theme,
                    tr(cx, locales::date_picker::select_end),
                )
            } else {
                div()
                    .text_size(px(theme.font_size.md))
                    .text_color(if has_value {
                        theme.neutral.text_1
                    } else {
                        theme.neutral.placeholder
                    })
                    .child(display)
                    .into_any_element()
            }))
            .child(
                Icon::new(IconName::CalendarDays)
                    .size(px(16.0))
                    .color(theme.neutral.icon),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .child(DatePickerBoundsCapturer { picker: entity }),
            )
            .on_action(cx.listener(Self::close_on_escape_action))
    }
}

fn render_range_trigger_text(
    start: Option<String>,
    end: Option<String>,
    separator: SharedString,
    placeholder: SharedString,
    has_value: bool,
    theme: &liora_theme::Theme,
    pending_end: SharedString,
) -> gpui::AnyElement {
    if !has_value {
        return div()
            .text_size(px(theme.font_size.md))
            .text_color(theme.neutral.placeholder)
            .child(placeholder)
            .into_any_element();
    }

    let start = start.unwrap_or_default();
    let end = end.map(SharedString::from).unwrap_or(pending_end);

    div()
        .flex()
        .items_center()
        .gap_2()
        .w_full()
        .child(range_value_text(start, true, theme))
        .child(
            div()
                .flex_shrink_0()
                .px_2()
                .py_1()
                .rounded(px(theme.radius.sm))
                .bg(theme.neutral.hover)
                .text_xs()
                .text_color(theme.neutral.text_3)
                .child(separator),
        )
        .child(range_value_text(end, false, theme))
        .into_any_element()
}

fn range_value_text(
    text: impl Into<SharedString>,
    filled: bool,
    theme: &liora_theme::Theme,
) -> impl IntoElement {
    div()
        .flex_1()
        .min_w(px(0.0))
        .px_1()
        .text_size(px(theme.font_size.md))
        .text_color(if filled {
            theme.neutral.text_1
        } else {
            theme.neutral.text_3
        })
        .child(text.into())
}

fn render_picker_panel(
    id: SharedString,
    picker: Entity<DatePicker>,
    window: &Window,
    cx: &mut App,
) -> gpui::AnyElement {
    let picker_type = picker.update(cx, |picker, _| picker.picker_type);
    match picker_type {
        DatePickerType::Date | DatePickerType::DateRange => {
            render_date_panel(id, picker, window, cx)
        }
        DatePickerType::Month | DatePickerType::MonthRange => {
            render_month_panel(id, picker, window, cx)
        }
        DatePickerType::Year | DatePickerType::YearRange => {
            render_year_panel(id, picker, window, cx)
        }
    }
}

fn panel_shell(id: &SharedString, theme: &liora_theme::Theme) -> gpui::Stateful<gpui::Div> {
    div()
        .id(element_id(format!("{}-panel", id)))
        .debug_selector({
            let id = id.clone();
            move || format!("{id}-popup")
        })
        .cursor_default()
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| {
            cx.stop_propagation();
        })
        .flex()
        .flex_col()
        .p_3()
        .gap_3()
        .bg(theme.neutral.card)
        .border_1()
        .border_color(theme.neutral.border)
        .rounded(px(theme.radius.md))
        .shadow_lg()
}

fn render_date_panel(
    id: SharedString,
    picker: Entity<DatePicker>,
    window: &Window,
    cx: &mut App,
) -> gpui::AnyElement {
    let theme = cx.global::<Config>().theme.clone();
    let (view_year, view_month, selected, range_start, range_end, active, grid_focus) = picker
        .update(cx, |picker, _| {
            let keyboard = picker.keyboard.as_ref().unwrap();
            (
                picker.view_year,
                picker.view_month,
                picker.value,
                picker.range_start,
                picker.range_end,
                keyboard.active,
                keyboard.grid.clone(),
            )
        });
    let days = calendar_cells(view_year, view_month);
    let month_names = month_labels(cx);
    let weekday_names = weekday_full_labels(cx);
    let weekdays = weekday_labels(cx);
    let focus_visible = crate::keyboard_focus_visible(&grid_focus, window);
    let prev_year = picker.clone();
    let prev_month = picker.clone();
    let next_month = picker.clone();
    let next_year = picker.clone();
    let active_picker = picker.clone();
    let up_picker = picker.clone();
    panel_shell(&id, &theme)
        .on_action({
            let picker = picker.clone();
            move |action: &DatePickerClose, window, cx| {
                picker.update(cx, |picker, cx| {
                    picker.close_on_escape_action(action, window, cx)
                });
            }
        })
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(nav_button(
                            cx,
                            format!("{id}-prev-year"),
                            IconName::ChevronsLeft,
                            theme.neutral.icon,
                            theme.neutral.hover,
                            prev_year,
                            |p, cx| p.shift_year(-1, cx),
                        ))
                        .child(nav_button(
                            cx,
                            format!("{id}-prev-month"),
                            IconName::ChevronLeft,
                            theme.neutral.icon,
                            theme.neutral.hover,
                            prev_month,
                            |p, cx| p.shift_month(-1, cx),
                        )),
                )
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.neutral.text_1)
                        .child(month_heading(view_year, view_month, cx)),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(nav_button(
                            cx,
                            format!("{id}-next-month"),
                            IconName::ChevronRight,
                            theme.neutral.icon,
                            theme.neutral.hover,
                            next_month,
                            |p, cx| p.shift_month(1, cx),
                        ))
                        .child(nav_button(
                            cx,
                            format!("{id}-next-year"),
                            IconName::ChevronsRight,
                            theme.neutral.icon,
                            theme.neutral.hover,
                            next_year,
                            |p, cx| p.shift_year(1, cx),
                        )),
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .children(weekdays.into_iter().map(|day| {
                    div()
                        .flex_1()
                        .h(px(28.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_xs()
                        .text_color(theme.neutral.text_3)
                        .child(day)
                })),
        )
        .child(
            div()
                .id(format!("{id}-grid"))
                .track_focus(&grid_focus)
                .role(gpui::Role::Grid)
                .a11y_synthetic_children(|builder| builder.parent_node().set_read_only())
                .aria_label(month_heading(view_year, view_month, cx))
                .on_mouse_down(MouseButton::Left, {
                    let focus = grid_focus.clone();
                    move |_, window, cx| focus.focus(window, cx)
                })
                .capture_key_down(|event, window, _| prevent_held_activation(event, window))
                .on_key_down({
                    let picker = picker.clone();
                    move |event, window, cx| {
                        picker.update(cx, |picker, cx| {
                            picker.activation_down(event, 4);
                            picker.date_key(event, 4, window, cx);
                        });
                    }
                })
                .on_key_up(move |event, _, cx| {
                    up_picker.update(cx, |picker, _| picker.activation_up(event));
                })
                .on_click(move |event, window, cx| {
                    if matches!(event, gpui::ClickEvent::Keyboard(_)) {
                        active_picker.update(cx, |picker, cx| {
                            if picker.activation_click(event, 4) {
                                let active = picker.keyboard.as_ref().unwrap().active;
                                picker.select_value(active, window, cx);
                            }
                        });
                    }
                })
                .flex()
                .flex_col()
                .children(days.chunks(7).enumerate().map(|(week_idx, week)| {
                    let theme = &theme;
                    let month_names = &month_names;
                    let weekday_names = &weekday_names;
                    let cx = &*cx;
                    let id = &id;
                    let week_picker = &picker;
                    div()
                        .id(("date-picker-week", week_idx))
                        .role(gpui::Role::Row)
                        .flex()
                        .flex_row()
                        .children(week.iter().map(move |date| {
                            let Some(value) = *date else {
                                return div().flex_1().h(px(34.0)).into_any_element();
                            };
                            let is_selected = selected == Some(value)
                                || range_start == Some(value)
                                || range_end == Some(value);
                            let picker = week_picker.clone();
                            selectable_cell(
                                format!("{id}-day-{}", value.format()),
                                value.day.to_string(),
                                date_accessible_name(value, cx, month_names, weekday_names),
                                is_selected,
                                is_between(value, range_start, range_end),
                                value.month == view_month,
                                active == value,
                                focus_visible,
                                theme,
                                picker,
                                move |picker, window, cx| picker.select_value(value, window, cx),
                            )
                            .into_any_element()
                        }))
                })),
        )
        .into_any_element()
}

fn render_month_panel(
    id: SharedString,
    picker: Entity<DatePicker>,
    window: &Window,
    cx: &mut App,
) -> gpui::AnyElement {
    let theme = cx.global::<Config>().theme.clone();
    let (view_year, selected, range_start, range_end, active, grid_focus) =
        picker.update(cx, |picker, _| {
            let keyboard = picker.keyboard.as_ref().unwrap();
            (
                picker.view_year,
                picker.value,
                picker.range_start,
                picker.range_end,
                keyboard.active,
                keyboard.grid.clone(),
            )
        });
    let focus_visible = crate::keyboard_focus_visible(&grid_focus, window);
    let prev = picker.clone();
    let next = picker.clone();
    let keyboard_picker = picker.clone();
    let up_picker = picker.clone();
    let labels = month_labels(cx);
    panel_shell(&id, &theme)
        .on_action({
            let picker = picker.clone();
            move |action: &DatePickerClose, window, cx| {
                picker.update(cx, |picker, cx| {
                    picker.close_on_escape_action(action, window, cx)
                });
            }
        })
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(nav_button(
                    cx,
                    format!("{id}-prev-year"),
                    IconName::ChevronsLeft,
                    theme.neutral.icon,
                    theme.neutral.hover,
                    prev,
                    |p, cx| p.shift_year(-1, cx),
                ))
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.neutral.text_1)
                        .child(
                            tr(cx, locales::calendar::year_heading)
                                .replace("{year}", &view_year.to_string()),
                        ),
                )
                .child(nav_button(
                    cx,
                    format!("{id}-next-year"),
                    IconName::ChevronsRight,
                    theme.neutral.icon,
                    theme.neutral.hover,
                    next,
                    |p, cx| p.shift_year(1, cx),
                )),
        )
        .child(
            div()
                .id(format!("{id}-grid"))
                .track_focus(&grid_focus)
                .role(gpui::Role::Grid)
                .a11y_synthetic_children(|builder| builder.parent_node().set_read_only())
                .aria_label(
                    tr(cx, locales::calendar::year_heading)
                        .replace("{year}", &view_year.to_string()),
                )
                .on_mouse_down(MouseButton::Left, {
                    let focus = grid_focus.clone();
                    move |_, window, cx| focus.focus(window, cx)
                })
                .capture_key_down(|event, window, _| prevent_held_activation(event, window))
                .on_key_down({
                    let picker = picker.clone();
                    move |event, window, cx| {
                        picker.update(cx, |picker, cx| {
                            picker.activation_down(event, 4);
                            picker.date_key(event, 4, window, cx);
                        });
                    }
                })
                .on_key_up(move |event, _, cx| {
                    up_picker.update(cx, |picker, _| picker.activation_up(event));
                })
                .on_click(move |event, window, cx| {
                    if matches!(event, gpui::ClickEvent::Keyboard(_)) {
                        keyboard_picker.update(cx, |picker, cx| {
                            if picker.activation_click(event, 4) {
                                let active = picker.keyboard.as_ref().unwrap().active;
                                picker.select_value(active, window, cx);
                            }
                        });
                    }
                })
                .flex()
                .flex_col()
                .gap_2()
                .children(labels.chunks(3).enumerate().map(|(row_idx, row)| {
                    let id = &id;
                    let row_picker = &picker;
                    let row_theme = &theme;
                    div()
                        .id(("date-picker-month-row", row_idx))
                        .role(gpui::Role::Row)
                        .flex()
                        .flex_row()
                        .gap_2()
                        .children(row.iter().enumerate().map(move |(col_idx, label)| {
                            let month = (row_idx * 3 + col_idx + 1) as u32;
                            let value = DateValue {
                                year: view_year,
                                month,
                                day: 1,
                            };
                            let selected_cell = selected == Some(value)
                                || range_start == Some(value)
                                || range_end == Some(value);
                            let active_cell = active.year == view_year && active.month == month;
                            let picker = row_picker.clone();
                            selectable_cell(
                                format!("{id}-month-{view_year}-{month}"),
                                label.clone(),
                                format!("{} {}", label, view_year),
                                selected_cell,
                                is_between(value, range_start, range_end),
                                true,
                                active_cell,
                                focus_visible,
                                row_theme,
                                picker,
                                move |picker, window, cx| picker.select_value(value, window, cx),
                            )
                        }))
                })),
        )
        .into_any_element()
}

fn render_year_panel(
    id: SharedString,
    picker: Entity<DatePicker>,
    window: &Window,
    cx: &mut App,
) -> gpui::AnyElement {
    let theme = cx.global::<Config>().theme.clone();
    let (view_year, selected, range_start, range_end, active, grid_focus) =
        picker.update(cx, |picker, _| {
            let keyboard = picker.keyboard.as_ref().unwrap();
            (
                picker.view_year,
                picker.value,
                picker.range_start,
                picker.range_end,
                keyboard.active,
                keyboard.grid.clone(),
            )
        });
    let focus_visible = crate::keyboard_focus_visible(&grid_focus, window);
    let start_year = year_page_start(view_year);
    let prev = picker.clone();
    let next = picker.clone();
    let keyboard_picker = picker.clone();
    let up_picker = picker.clone();
    let years: [i32; 12] = std::array::from_fn(|index| start_year + index as i32);
    panel_shell(&id, &theme)
        .on_action({
            let picker = picker.clone();
            move |action: &DatePickerClose, window, cx| {
                picker.update(cx, |picker, cx| {
                    picker.close_on_escape_action(action, window, cx)
                });
            }
        })
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(nav_button(
                    cx,
                    format!("{id}-prev-years"),
                    IconName::ChevronsLeft,
                    theme.neutral.icon,
                    theme.neutral.hover,
                    prev,
                    |p, cx| p.shift_year(-12, cx),
                ))
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.neutral.text_1)
                        .child(format!("{} - {}", start_year, start_year + 11)),
                )
                .child(nav_button(
                    cx,
                    format!("{id}-next-years"),
                    IconName::ChevronsRight,
                    theme.neutral.icon,
                    theme.neutral.hover,
                    next,
                    |p, cx| p.shift_year(12, cx),
                )),
        )
        .child(
            div()
                .id(format!("{id}-grid"))
                .track_focus(&grid_focus)
                .role(gpui::Role::Grid)
                .a11y_synthetic_children(|builder| builder.parent_node().set_read_only())
                .aria_label(format!("{} - {}", start_year, start_year + 11))
                .on_mouse_down(MouseButton::Left, {
                    let focus = grid_focus.clone();
                    move |_, window, cx| focus.focus(window, cx)
                })
                .capture_key_down(|event, window, _| prevent_held_activation(event, window))
                .on_key_down({
                    let picker = picker.clone();
                    move |event, window, cx| {
                        picker.update(cx, |picker, cx| {
                            picker.activation_down(event, 4);
                            picker.date_key(event, 4, window, cx);
                        });
                    }
                })
                .on_key_up(move |event, _, cx| {
                    up_picker.update(cx, |picker, _| picker.activation_up(event));
                })
                .on_click(move |event, window, cx| {
                    if matches!(event, gpui::ClickEvent::Keyboard(_)) {
                        keyboard_picker.update(cx, |picker, cx| {
                            if picker.activation_click(event, 4) {
                                let active = picker.keyboard.as_ref().unwrap().active;
                                picker.select_value(active, window, cx);
                            }
                        });
                    }
                })
                .flex()
                .flex_col()
                .gap_2()
                .children(years.chunks(4).enumerate().map(|(row_idx, row)| {
                    let id = &id;
                    let row_picker = &picker;
                    let row_theme = &theme;
                    div()
                        .id(("date-picker-year-row", row_idx))
                        .role(gpui::Role::Row)
                        .flex()
                        .flex_row()
                        .gap_2()
                        .children(row.iter().map(move |year| {
                            let value = DateValue {
                                year: *year,
                                month: 1,
                                day: 1,
                            };
                            let selected_cell = selected == Some(value)
                                || range_start == Some(value)
                                || range_end == Some(value);
                            let picker = row_picker.clone();
                            selectable_cell(
                                format!("{id}-year-{year}"),
                                year.to_string(),
                                year.to_string(),
                                selected_cell,
                                is_between(value, range_start, range_end),
                                true,
                                active.year == *year,
                                focus_visible,
                                row_theme,
                                picker,
                                move |picker, window, cx| picker.select_value(value, window, cx),
                            )
                        }))
                })),
        )
        .into_any_element()
}

fn selectable_cell(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    accessible_name: impl Into<SharedString>,
    is_selected: bool,
    in_range: bool,
    is_current_scope: bool,
    is_active: bool,
    // Pointer navigation still updates the active cell for the next arrow key.
    grid_focus_visible: bool,
    theme: &liora_theme::Theme,
    picker: Entity<DatePicker>,
    action: impl Fn(&mut DatePicker, &mut Window, &mut Context<DatePicker>) + 'static,
) -> gpui::Stateful<gpui::Div> {
    let id = id.into();
    let hover_bg = theme.neutral.hover;
    div()
        .id(id.clone())
        .debug_selector(move || id.to_string())
        .role(gpui::Role::Cell)
        .aria_label(accessible_name)
        .aria_selected(is_selected)
        .when(is_active, |cell| cell.aria_active_descendant())
        .flex_1()
        .h(px(34.0))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .rounded(px(theme.radius.sm))
        .border_2()
        .border_color(if is_active && grid_focus_visible {
            // Use the selected label color to keep the ring visible against the accent fill.
            if is_selected {
                theme.neutral.card
            } else {
                theme.primary.base
            }
        } else {
            gpui::transparent_black()
        })
        .bg(if is_selected {
            theme.primary.base
        } else if in_range {
            theme.primary.light_9
        } else {
            theme.neutral.card
        })
        .text_color(if is_selected {
            theme.neutral.card
        } else if is_current_scope {
            theme.neutral.text_1
        } else {
            theme.neutral.text_3.opacity(0.55)
        })
        .hover(move |s| {
            if is_selected {
                s.cursor_pointer()
            } else {
                s.cursor_pointer().bg(hover_bg)
            }
        })
        .on_mouse_down(MouseButton::Left, {
            let picker = picker.clone();
            move |_, _, cx| picker.update(cx, |picker, _| picker.pointer_down(4))
        })
        .on_click(move |event, window, cx| {
            picker.update(cx, |picker, cx| {
                if picker.activation_click(event, 4) {
                    action(picker, window, cx);
                }
            })
        })
        .child(div().text_sm().child(label.into()))
}

fn nav_button(
    cx: &App,
    id: impl Into<SharedString>,
    icon: IconName,
    icon_color: Hsla,
    hover_bg: Hsla,
    picker: Entity<DatePicker>,
    action: impl Fn(&mut DatePicker, &mut Context<DatePicker>) + 'static,
) -> impl IntoElement {
    let origin = match icon {
        IconName::ChevronsLeft => 0,
        IconName::ChevronLeft => 1,
        IconName::ChevronRight => 2,
        _ => 3,
    };
    let keyboard = picker.read(cx).keyboard.as_ref().unwrap().headers[origin].clone();
    let label = match icon {
        IconName::ChevronsLeft
            if matches!(
                picker.read(cx).picker_type,
                DatePickerType::Year | DatePickerType::YearRange
            ) =>
        {
            tr(cx, locales::date_picker::previous_years)
        }
        IconName::ChevronsLeft => tr(cx, locales::date_picker::previous_year),
        IconName::ChevronLeft => tr(cx, locales::date_picker::previous_month),
        IconName::ChevronRight => tr(cx, locales::date_picker::next_month),
        IconName::ChevronsRight
            if matches!(
                picker.read(cx).picker_type,
                DatePickerType::Year | DatePickerType::YearRange
            ) =>
        {
            tr(cx, locales::date_picker::next_years)
        }
        _ => tr(cx, locales::date_picker::next_year),
    };
    let key_picker = picker.clone();
    let click_picker = picker.clone();
    let up_picker = picker.clone();
    let down_picker = picker;
    let id = id.into();
    div()
        .id(id.clone())
        .debug_selector(move || id.to_string())
        .track_focus(&keyboard)
        .role(gpui::Role::Button)
        .aria_label(label)
        // Reserve the 2 px border slot up front so keyboard focus never shifts the header buttons.
        .border_2()
        .border_color(gpui::transparent_black())
        .focus_visible(move |style| style.border_color(icon_color))
        .on_mouse_down(MouseButton::Left, move |_, _, cx| {
            down_picker.update(cx, |picker, _| picker.pointer_down(origin))
        })
        .capture_key_down(|event, window, _| prevent_held_activation(event, window))
        .on_key_down(move |event, window, cx| {
            key_picker.update(cx, |picker, cx| {
                picker.activation_down(event, origin);
                picker.date_key(event, origin, window, cx);
            });
        })
        .on_key_up(move |event, _, cx| {
            up_picker.update(cx, |picker, _| picker.activation_up(event));
        })
        .on_click(move |event, _, cx| {
            click_picker.update(cx, |picker, cx| {
                if picker.activation_click(event, origin) && picker.is_open {
                    action(picker, cx);
                }
            });
        })
        .cursor_pointer()
        .p_1()
        .rounded(px(4.0))
        .hover(move |s| s.cursor_pointer().bg(hover_bg))
        .child(Icon::new(icon).size(px(18.0)).color(icon_color))
}

struct DatePickerBoundsCapturer {
    picker: Entity<DatePicker>,
}

impl Element for DatePickerBoundsCapturer {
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
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = gpui::Style::default();
        style.size.width = gpui::relative(1.0).into();
        style.size.height = gpui::relative(1.0).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _id2: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _rl: &mut Self::RequestLayoutState,
        _window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        self.picker.update(cx, |picker, cx| {
            if picker.last_bounds != Some(bounds) {
                picker.last_bounds = Some(bounds);
                if picker.is_open {
                    cx.notify();
                    _window.request_animation_frame();
                }
            }
        });
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _id2: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _rl: &mut Self::RequestLayoutState,
        _ps: &mut Self::PrepaintState,
        _window: &mut Window,
        _cx: &mut App,
    ) {
    }
}

fn prevent_held_activation(event: &gpui::KeyDownEvent, window: &mut Window) {
    if event.is_held
        && event.keystroke.modifiers == gpui::Modifiers::none()
        && matches!(event.keystroke.key.as_str(), "enter" | "space")
    {
        window.prevent_default();
    }
}
fn default_placeholder(picker_type: DatePickerType) -> liora_core::Locales {
    use locales::date_picker::*;
    match picker_type {
        DatePickerType::Date => select_date(),
        DatePickerType::DateRange => select_date_range(),
        DatePickerType::Month => select_month(),
        DatePickerType::MonthRange => select_month_range(),
        DatePickerType::Year => select_year(),
        DatePickerType::YearRange => select_year_range(),
    }
}

fn month_labels(cx: &impl LocalesContext) -> [SharedString; 12] {
    use locales::calendar::*;
    [
        january(),
        february(),
        march(),
        april(),
        may(),
        june(),
        july(),
        august(),
        september(),
        october(),
        november(),
        december(),
    ]
    .map(|key| tr(cx, key))
}
fn weekday_full_labels(cx: &impl LocalesContext) -> [SharedString; 7] {
    use locales::calendar::*;
    [
        monday_full(),
        tuesday_full(),
        wednesday_full(),
        thursday_full(),
        friday_full(),
        saturday_full(),
        sunday_full(),
    ]
    .map(|key| tr(cx, key))
}

fn date_accessible_name(
    value: DateValue,
    cx: &impl LocalesContext,
    months: &[SharedString; 12],
    weekdays: &[SharedString; 7],
) -> SharedString {
    tr(cx, locales::calendar::full_date)
        .replace(
            "{weekday}",
            &weekdays[weekday_monday_based(value.year, value.month, value.day) as usize],
        )
        .replace("{month}", &months[value.month as usize - 1])
        .replace("{day}", &value.day.to_string())
        .replace("{year}", &value.year.to_string())
        .into()
}

fn default_format(picker_type: DatePickerType) -> &'static str {
    match picker_type {
        DatePickerType::Date | DatePickerType::DateRange => "YYYY-MM-DD",
        DatePickerType::Month | DatePickerType::MonthRange => "YYYY-MM",
        DatePickerType::Year | DatePickerType::YearRange => "YYYY",
    }
}

fn format_date_value(value: DateValue, format: &str) -> String {
    format
        .replace("YYYY", &format!("{:04}", value.year))
        .replace("YY", &format!("{:02}", value.year.rem_euclid(100)))
        .replace("MM", &format!("{:02}", value.month))
        .replace("M", &value.month.to_string())
        .replace("DD", &format!("{:02}", value.day))
        .replace("D", &value.day.to_string())
}

fn normalize_value(value: DateValue, picker_type: DatePickerType) -> DateValue {
    match picker_type {
        DatePickerType::Date | DatePickerType::DateRange => value,
        DatePickerType::Month | DatePickerType::MonthRange => DateValue {
            year: value.year,
            month: value.month,
            day: 1,
        },
        DatePickerType::Year | DatePickerType::YearRange => DateValue {
            year: value.year,
            month: 1,
            day: 1,
        },
    }
}

fn ordered_pair(a: DateValue, b: DateValue) -> (DateValue, DateValue) {
    if a <= b { (a, b) } else { (b, a) }
}

fn is_between(value: DateValue, start: Option<DateValue>, end: Option<DateValue>) -> bool {
    matches!((start, end), (Some(start), Some(end)) if value > start && value < end)
}

fn calendar_cells(year: i32, month: u32) -> [Option<DateValue>; 42] {
    crate::calendar::calendar_grid(year, month).map(|date| {
        date.map(|date| DateValue {
            year: date.year,
            month: date.month,
            day: date.day,
        })
    })
}

fn year_page_start(year: i32) -> i32 {
    (i64::from(year).div_euclid(12) * 12).clamp(i64::from(i32::MIN), i64::from(i32::MAX) - 11)
        as i32
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 30,
    }
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// Shifts by a signed number of months and clamps the day to fit.
/// Both date pickers use this rule when browsing with the keyboard.
pub(crate) fn shift_date_month(value: DateValue, delta: i32) -> Option<DateValue> {
    // Use a signed month index and clamp the day when the destination month is shorter.
    let month_index = i64::from(value.year) * 12 + i64::from(value.month) - 1 + i64::from(delta);
    let year = i32::try_from(month_index.div_euclid(12)).ok()?;
    let month = month_index.rem_euclid(12) as u32 + 1;
    DateValue::new(year, month, value.day.min(days_in_month(year, month)))
}

/// Moves one or more days across the signed Gregorian calendar.
/// Returns no date when the year would exceed the supported range.
pub(crate) fn shift_date(mut value: DateValue, days: i32) -> Option<DateValue> {
    for _ in 0..days.unsigned_abs() {
        if days > 0 {
            if value.day < days_in_month(value.year, value.month) {
                value.day += 1;
            } else {
                value.day = 1;
                if value.month == 12 {
                    value.year = value.year.checked_add(1)?;
                    value.month = 1;
                } else {
                    value.month += 1;
                }
            }
        } else if value.day > 1 {
            value.day -= 1;
        } else {
            if value.month == 1 {
                value.year = value.year.checked_sub(1)?;
                value.month = 12;
            } else {
                value.month -= 1;
            }
            value.day = days_in_month(value.year, value.month);
        }
    }
    Some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_defaults_and_literal_overrides_survive_switching() {
        let value = DateValue::new(2040, 2, 29).expect("valid fixture");
        let picker = DatePicker::new().date_range().range(value, value);
        let literal = DatePicker::new()
            .placeholder("请选择日期")
            .month()
            .year()
            .range_separator(" / ")
            .format("YYYY年M月D日");
        for (locale, placeholder, separator, pending) in [
            ("en-US", "Select date range", " to ", "Select end"),
            ("zh-CN", "请选择日期范围", " 至 ", "请选择结束"),
            ("en-US", "Select date range", " to ", "Select end"),
        ] {
            let cx = liora_core::LocalesConfig::system().with_locale(locale);
            assert_eq!(picker.resolved_placeholder(&cx).as_ref(), placeholder);
            assert_eq!(picker.resolved_separator(&cx).as_ref(), separator);
            assert_eq!(tr(&cx, locales::date_picker::select_end).as_ref(), pending);
            assert_eq!(literal.resolved_placeholder(&cx).as_ref(), "请选择日期");
            assert_eq!(literal.resolved_separator(&cx).as_ref(), " / ");
            assert_eq!(literal.format_value(value), "2040年2月29日");
            assert_eq!(
                picker.display_text(&cx),
                format!("2040-02-29{separator}2040-02-29")
            );
            assert_eq!(picker.range_ref(), (Some(value), Some(value)));
            assert_eq!((picker.view_year, picker.view_month), (2040, 2));
        }
    }

    #[test]
    fn retained_open_picker_renders_after_locale_switch_without_mutating_selection()
    -> Result<(), Box<dyn std::error::Error>> {
        struct Surface(Entity<DatePicker>);
        impl Render for Surface {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div()
                    .size_full()
                    .child(crate::Calendar::new(2040, 2))
                    .child(self.0.clone())
                    .child(crate::PortalLayer)
            }
        }
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let calls = std::rc::Rc::new(std::cell::Cell::new(0));
        let value = DateValue::new(2040, 2, 29).ok_or("valid fixture")?;
        let picker = app.update(|cx| {
            cx.new(|_| {
                let calls = calls.clone();
                let mut picker = DatePicker::new()
                    .date_range()
                    .range(value, value)
                    .on_selection_change(move |_, _, _| calls.set(calls.get() + 1));
                picker.range_end = None;
                picker.is_open = true;
                picker
            })
        });
        let handle = app.add_window({
            let picker = picker.clone();
            move |_, _| Surface(picker)
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        for (locale, placeholder) in [
            ("en-US", "Select date range"),
            ("zh-CN", "请选择日期范围"),
            ("en-US", "Select date range"),
        ] {
            window.update(|window, cx| {
                liora_core::apply_locale(window, cx, locale)?;
                window.draw(cx);
                let picker = picker.read(cx);
                assert_eq!(picker.resolved_placeholder(cx).as_ref(), placeholder);
                assert!(picker.is_open);
                assert_eq!(picker.range_ref(), (Some(value), None));
                assert_eq!((picker.view_year, picker.view_month), (2040, 2));
                assert!(cx.global::<liora_core::PassivePortal>().entries.is_empty());
                Ok::<_, Box<dyn std::error::Error>>(())
            })?;
            assert_eq!(calls.get(), 0);
        }
        app.quit();
        Ok(())
    }

    #[test]
    fn date_value_validates_leap_day_inputs() {
        assert!(DateValue::new(2024, 2, 29).is_some());
        assert!(DateValue::new(2023, 2, 29).is_none());
    }

    #[test]
    fn new_opens_on_the_current_month() {
        let before = chrono::Local::now();
        let picker = DatePicker::new();
        let after = chrono::Local::now();

        assert!(
            [
                (before.year(), before.month()),
                (after.year(), after.month())
            ]
            .contains(&(picker.view_year, picker.view_month)),
            "default view must use the local current month, got {}-{}",
            picker.view_year,
            picker.view_month,
        );
    }

    #[test]
    fn explicit_value_and_range_override_the_default_month() {
        let value = DateValue::new(2040, 2, 29).expect("valid date");
        let picker = DatePicker::new().value(value);
        assert_eq!((picker.view_year, picker.view_month), (2040, 2));
        assert_eq!(picker.value_ref(), Some(value));

        let start = DateValue::new(2039, 12, 31).expect("valid start");
        let picker = DatePicker::new().date_range().range(value, start);
        assert_eq!((picker.view_year, picker.view_month), (2039, 12));
        assert_eq!(picker.range_ref(), (Some(start), Some(value)));
    }

    #[test]
    fn date_picker_width_helpers_set_demo_widths() {
        assert_eq!(DatePicker::new().width_md().width, Some(px(260.0)));
        assert_eq!(DatePicker::new().width_lg().width, Some(px(320.0)));
    }
}

#[cfg(test)]
#[path = "date_picker_keyboard_tests.rs"]
mod keyboard_tests;
