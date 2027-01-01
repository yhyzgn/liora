//! Date Time Picker module.
//!
//! This public module implements the Liora date-time picker popup for combined calendar and time selection. It keeps the reusable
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

use std::rc::Rc;

use crate::gpui_compat::element_id;
use crate::motion::pop_in;
use gpui::{
    App, Bounds, Context, Element, ElementId, Entity, FocusHandle, GlobalElementId, Hsla,
    InspectorElementId, IntoElement, KeyDownEvent, LayoutId, MouseButton, Pixels, Render,
    ScrollHandle, SharedString, Window, actions, div, prelude::*, px,
};
use liora_core::{Config, push_passive_portal};
use liora_icons::Icon;
use liora_icons_lucide::IconName;

actions!(
    date_time_picker,
    [
        #[doc = "Keyboard action that closes the active date-time picker popup."]
        DateTimePickerClose
    ]
);

use crate::{DateValue, TimeValue};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
/// Fluent native GPUI component for rendering Liora date time value.
pub struct DateTimeValue {
    /// Calendar date associated with this value.
    pub date: DateValue,
    /// Clock time associated with this value.
    pub time: TimeValue,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
/// Options that control date time picker type behavior.
pub enum DateTimePickerType {
    #[default]
    /// Selects a single date and time value.
    DateTime,
    /// Selects a start and end date-time value.
    DateTimeRange,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Options that control date time picker selection behavior.
pub enum DateTimePickerSelection {
    /// Stores a single selection value.
    Single(Option<DateTimeValue>),
    /// Stores a range selection value.
    Range {
        /// Inclusive start date-time for the selected range.
        start: Option<DateTimeValue>,
        /// Inclusive end date-time for the selected range.
        end: Option<DateTimeValue>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RangeEndpoint {
    Start,
    End,
}

// Keep the seed stable for an empty field across cancellation and reopening.
const EMPTY_DATE_TIME: DateTimeValue = DateTimeValue {
    date: DateValue {
        year: 2026,
        month: 5,
        day: 8,
    },
    time: TimeValue {
        hour: 0,
        minute: 0,
        second: 0,
    },
};

type ChangeHandler = Rc<dyn Fn(Option<DateTimeValue>, &mut Window, &mut App)>;
type RangeHandler = Rc<dyn Fn(Option<DateTimeValue>, Option<DateTimeValue>, &mut Window, &mut App)>;
type SelectionHandler = Rc<dyn Fn(DateTimePickerSelection, &mut Window, &mut App)>;

// Keep portal focus separate from the host tab order. Each region is a single
// stop, while arrows navigate the individual cells or change a time value.
struct PickerFocus {
    trigger: FocusHandle,
    date: FocusHandle,
    time: [FocusHandle; 3],
    endpoints: [FocusHandle; 2],
    cancel: FocusHandle,
    confirm: FocusHandle,
    active_date: DateValue,
    scrolls: [ScrollHandle; 3],
}

impl PickerFocus {
    fn new(cx: &App) -> Self {
        let stop = || cx.focus_handle();
        Self {
            trigger: stop().tab_stop(true),
            date: stop(),
            time: std::array::from_fn(|_| stop()),
            endpoints: std::array::from_fn(|_| stop()),
            cancel: stop(),
            confirm: stop(),
            active_date: EMPTY_DATE_TIME.date,
            scrolls: std::array::from_fn(|_| ScrollHandle::new()),
        }
    }
}

/// Provides a shared date and time draft in a native popup.
/// Confirmation commits the draft and cancellation preserves the prior selection.
pub struct DateTimePicker {
    id: SharedString,
    picker_type: DateTimePickerType,
    value: Option<DateTimeValue>,
    range_start: Option<DateTimeValue>,
    range_end: Option<DateTimeValue>,
    editing_endpoint: RangeEndpoint,
    editing_existing_endpoint: bool,
    view_year: i32,
    view_month: u32,
    draft_date: DateValue,
    draft_time: TimeValue,
    draft_range: (Option<DateTimeValue>, Option<DateTimeValue>),
    is_open: bool,
    placeholder: SharedString,
    display_format: SharedString,
    range_separator: SharedString,
    width: Option<Pixels>,
    disabled: bool,
    minute_step: u32,
    second_step: u32,
    show_seconds: bool,
    last_bounds: Option<Bounds<Pixels>>,
    close_on_click_outside: bool,
    close_on_escape: bool,
    on_change: Option<ChangeHandler>,
    on_range_change: Option<RangeHandler>,
    on_selection_change: Option<SelectionHandler>,
    focus: Option<PickerFocus>,
}

impl DateTimeValue {
    /// Creates `DateTimeValue` with default theme-driven styling and no optional callbacks attached.
    pub fn new(
        year: i32,
        month: u32,
        day: u32,
        hour: u32,
        minute: u32,
        second: u32,
    ) -> Option<Self> {
        Some(Self {
            date: DateValue::new(year, month, day)?,
            time: TimeValue::new(hour, minute, second)?,
        })
    }

    /// Creates this value from parts.
    pub fn from_parts(date: DateValue, time: TimeValue) -> Self {
        Self { date, time }
    }

    /// Performs the format operation used by this component.
    pub fn format(&self) -> String {
        format!("{} {}", self.date.format(), self.time.format())
    }
}

impl DateTimePicker {
    /// Creates `DateTimePicker` with default theme-driven styling and no optional callbacks attached.
    pub fn new() -> Self {
        Self {
            id: liora_core::unique_id("date-time-picker"),
            picker_type: DateTimePickerType::DateTime,
            value: None,
            range_start: None,
            range_end: None,
            editing_endpoint: RangeEndpoint::Start,
            editing_existing_endpoint: false,
            view_year: EMPTY_DATE_TIME.date.year,
            view_month: EMPTY_DATE_TIME.date.month,
            draft_date: EMPTY_DATE_TIME.date,
            draft_time: EMPTY_DATE_TIME.time,
            draft_range: (None, None),
            is_open: false,
            placeholder: "请选择日期时间".into(),
            display_format: "YYYY-MM-DD HH:mm:ss".into(),
            range_separator: " 至 ".into(),
            width: None,
            disabled: false,
            minute_step: 1,
            second_step: 1,
            show_seconds: true,
            last_bounds: None,
            close_on_click_outside: true,
            close_on_escape: true,
            on_change: None,
            on_range_change: None,
            on_selection_change: None,
            focus: None,
        }
    }

    /// Assigns a stable element id used by GPUI state, hit testing, and automated interaction tests.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = id.into();
        self
    }

    /// Selects single-date or range picking behavior.
    pub fn picker_type(mut self, picker_type: DateTimePickerType) -> Self {
        self.picker_type = picker_type;
        if picker_type.is_range() && self.placeholder == SharedString::from("请选择日期时间")
        {
            self.placeholder = "请选择日期时间范围".into();
        }
        self
    }

    /// Sets the date time value used by the component.
    pub fn date_time(self) -> Self {
        self.picker_type(DateTimePickerType::DateTime)
    }

    /// Sets the date time range value used by the component.
    pub fn date_time_range(self) -> Self {
        self.picker_type(DateTimePickerType::DateTimeRange)
    }

    /// Returns the serialized value used by forms, configuration, or persistence.
    pub fn value(mut self, value: DateTimeValue) -> Self {
        self.view_year = value.date.year;
        self.view_month = value.date.month;
        self.draft_date = value.date;
        self.draft_time = value.time;
        self.value = Some(value);
        self
    }

    /// Sets the range value used by the component.
    pub fn range(mut self, start: DateTimeValue, end: DateTimeValue) -> Self {
        let (start, end) = ordered_pair(start, end);
        self.view_year = start.date.year;
        self.view_month = start.date.month;
        self.draft_date = start.date;
        self.draft_time = start.time;
        self.range_start = Some(start);
        self.range_end = Some(end);
        self.editing_endpoint = RangeEndpoint::End;
        self
    }

    /// Uses the supplied placeholder text when the value is empty.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Sets the format displayed or consumed by the component.
    pub fn format(mut self, format: impl Into<SharedString>) -> Self {
        self.display_format = format.into();
        self
    }

    /// Sets the text displayed between range endpoints.
    pub fn range_separator(mut self, separator: impl Into<SharedString>) -> Self {
        self.range_separator = separator.into();
        self
    }

    /// Sets the component width token used during GPUI layout.
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// Applies the predefined width md sizing preset.
    pub fn width_md(self) -> Self {
        self.width(px(280.0))
    }

    /// Applies the predefined width lg sizing preset.
    pub fn width_lg(self) -> Self {
        self.width(px(460.0))
    }

    /// Toggles the disabled state and suppresses user interaction when enabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets minute increments shown by the picker.
    pub fn minute_step(mut self, step: u32) -> Self {
        self.minute_step = step.clamp(1, 60);
        self
    }

    /// Sets second increments shown by the picker.
    pub fn second_step(mut self, step: u32) -> Self {
        self.second_step = step.clamp(1, 60);
        self
    }

    /// Hides seconds from the time selection UI.
    pub fn without_seconds(mut self) -> Self {
        self.show_seconds = false;
        self.display_format = "YYYY-MM-DD HH:mm".into();
        self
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
        cx.bind_keys([gpui::KeyBinding::new("escape", DateTimePickerClose, None)]);
    }

    fn close_on_escape_action(
        &mut self,
        _: &DateTimePickerClose,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.close_on_escape && self.is_open {
            self.dismiss(window, cx);
            cx.stop_propagation();
        }
    }

    /// Registers the host callback for a committed single value.
    /// The picker can be read or updated from this callback.
    pub fn on_change(
        mut self,
        f: impl Fn(Option<DateTimeValue>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Registers the host callback for a committed range value.
    /// The picker can be read or updated from this callback.
    pub fn on_range_change(
        mut self,
        f: impl Fn(Option<DateTimeValue>, Option<DateTimeValue>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_range_change = Some(Rc::new(f));
        self
    }

    /// Registers the host callback for a committed selection value.
    /// The picker can be read or updated from this callback.
    pub fn on_selection_change(
        mut self,
        f: impl Fn(DateTimePickerSelection, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selection_change = Some(Rc::new(f));
        self
    }

    /// Performs the value ref operation used by this component.
    pub fn value_ref(&self) -> Option<DateTimeValue> {
        self.value
    }

    /// Returns the committed range, excluding unconfirmed edits in the popup.
    pub fn range_ref(&self) -> (Option<DateTimeValue>, Option<DateTimeValue>) {
        (self.range_start, self.range_end)
    }

    fn is_range(&self) -> bool {
        self.picker_type.is_range()
    }

    fn has_display_value(&self) -> bool {
        if self.is_range() {
            self.range_start.is_some()
        } else {
            self.value.is_some()
        }
    }

    fn display_text(&self) -> String {
        if self.is_range() {
            match (self.range_start, self.range_end) {
                (Some(start), Some(end)) => format!(
                    "{}{}{}",
                    self.format_value(start),
                    self.range_separator,
                    self.format_value(end)
                ),
                (Some(start), None) => {
                    format!("{}{}", self.format_value(start), self.range_separator)
                }
                _ => self.placeholder.to_string(),
            }
        } else {
            self.value
                .map(|value| self.format_value(value))
                .unwrap_or_else(|| self.placeholder.to_string())
        }
    }

    fn format_value(&self, value: DateTimeValue) -> String {
        format_date_time_value(value, self.display_format.as_ref())
    }

    fn toggle_open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        if self.is_open {
            self.dismiss(window, cx);
        } else {
            self.is_open = true;
            self.sync_draft_from_value();
            self.reveal_time_rows();
            if let Some(focus) = &self.focus {
                let first = if self.is_range() {
                    &focus.endpoints[0]
                } else {
                    &focus.date
                };
                first.focus(window, cx);
            }
            cx.notify();
        }
    }

    fn dismiss(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close(cx);
        if let Some(focus) = &self.focus {
            focus.trigger.focus(window, cx);
        }
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        if self.is_open {
            self.is_open = false;
            cx.notify();
        }
    }

    fn sync_draft_from_value(&mut self) {
        self.editing_existing_endpoint = false;
        let seed = if self.is_range() {
            self.draft_range = self.range_ref();
            let (start, end) = self.draft_range;
            self.editing_endpoint = if end.is_some() {
                RangeEndpoint::End
            } else {
                RangeEndpoint::Start
            };
            end.or(start)
        } else {
            self.value
        };
        // An empty picker must not inherit an abandoned draft or browsed month.
        self.show_draft(seed.unwrap_or(EMPTY_DATE_TIME));
    }

    fn show_draft(&mut self, value: DateTimeValue) {
        self.draft_date = value.date;
        self.draft_time = value.time;
        self.show_date(value.date);
    }

    fn show_date(&mut self, date: DateValue) {
        self.view_year = date.year;
        self.view_month = date.month;
        if let Some(focus) = &mut self.focus {
            focus.active_date = date;
        }
    }

    fn reveal_time_rows(&self) {
        if let Some(focus) = &self.focus {
            for (scroll, index) in focus.scrolls.iter().zip([
                self.draft_time.hour,
                self.draft_time.minute / self.minute_step,
                self.draft_time.second / self.second_step,
            ]) {
                scroll.scroll_to_item(index as usize);
            }
        }
    }

    fn select_date(&mut self, date: DateValue, cx: &mut Context<Self>) {
        let next = DateTimeValue::from_parts(date, self.draft_time);
        if self.is_range() {
            if self.editing_existing_endpoint {
                self.write_active_endpoint(next);
            } else {
                // A fresh calendar gesture fills the two endpoints in sequence.
                self.editing_endpoint = match self.draft_range {
                    (Some(_), None) => RangeEndpoint::End,
                    _ => {
                        self.draft_range = (None, None);
                        RangeEndpoint::Start
                    }
                };
                self.write_active_endpoint(next);
            }
        }
        self.show_draft(next);
        cx.notify();
    }

    fn select_time(&mut self, time: TimeValue, cx: &mut Context<Self>) {
        self.draft_time = time;
        if self.is_range() {
            self.write_active_endpoint(DateTimeValue::from_parts(self.draft_date, time));
        }
        cx.notify();
    }

    fn write_active_endpoint(&mut self, next: DateTimeValue) {
        match self.editing_endpoint {
            RangeEndpoint::Start => self.draft_range.0 = Some(next),
            RangeEndpoint::End => self.draft_range.1 = Some(next),
        }
        if let (Some(start), Some(end)) = self.draft_range {
            if start > end {
                self.draft_range = (Some(end), Some(start));
                // Continue editing the value the user just moved across the other endpoint.
                self.editing_endpoint = match self.editing_endpoint {
                    RangeEndpoint::Start => RangeEndpoint::End,
                    RangeEndpoint::End => RangeEndpoint::Start,
                };
            }
        }
    }

    fn edit_endpoint(&mut self, endpoint: RangeEndpoint, cx: &mut Context<Self>) {
        self.editing_endpoint = endpoint;
        self.editing_existing_endpoint = true;
        if let Some(value) = match endpoint {
            RangeEndpoint::Start => self.draft_range.0,
            RangeEndpoint::End => self.draft_range.1,
        } {
            self.show_draft(value);
            self.reveal_time_rows();
        }
        cx.notify();
    }

    fn commit_draft(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> DateTimePickerSelection {
        let selection = if self.is_range() {
            (self.range_start, self.range_end) = self.draft_range;
            DateTimePickerSelection::Range {
                start: self.range_start,
                end: self.range_end,
            }
        } else {
            self.value = Some(DateTimeValue::from_parts(self.draft_date, self.draft_time));
            DateTimePickerSelection::Single(self.value)
        };
        self.dismiss(window, cx);
        selection
    }

    fn confirm(picker: &Entity<Self>, window: &mut Window, cx: &mut App) {
        // Snapshot callbacks and the committed value before returning the entity
        // borrow. Both callbacks see this confirmation even if the first writes back.
        let change = picker.update(cx, |picker, cx| {
            if !picker.is_open || picker.disabled {
                return None;
            }
            let selection = picker.commit_draft(window, cx);
            Some((
                selection,
                picker.on_change.clone(),
                picker.on_range_change.clone(),
                picker.on_selection_change.clone(),
            ))
        });
        if let Some((selection, change, range, all)) = change {
            match selection {
                DateTimePickerSelection::Single(value) => {
                    if let Some(change) = change {
                        change(value, window, cx);
                    }
                }
                DateTimePickerSelection::Range { start, end } => {
                    if let Some(range) = range {
                        range(start, end, window, cx);
                    }
                }
            }
            if let Some(all) = all {
                all(selection, window, cx);
            }
        }
    }

    fn shift_month(&mut self, delta: i32, cx: &mut Context<Self>) {
        let current = self.focus.as_ref().unwrap().active_date;
        if let Some(next) = crate::date_picker::shift_date_month(current, delta) {
            self.show_date(next);
            cx.notify();
        }
    }

    fn panel_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let stroke = &event.keystroke;
        let m = stroke.modifiers;
        if !self.is_open || self.disabled || m.alt || m.control || m.platform || m.function {
            return;
        }
        let focus = self.focus.as_ref().unwrap();
        let key = stroke.key.as_str();
        if key == "tab" {
            // Portal order is unrelated to the trigger's position in the host.
            // Walk only visible regions, then leave from the original tab stop.
            let stops = [
                self.is_range().then_some(&focus.endpoints[0]),
                self.is_range().then_some(&focus.endpoints[1]),
                Some(&focus.date),
                Some(&focus.time[0]),
                Some(&focus.time[1]),
                self.show_seconds.then_some(&focus.time[2]),
                Some(&focus.cancel),
                Some(&focus.confirm),
            ];
            let visible = || stops.iter().copied().flatten();
            let Some(i) = visible().position(|stop| stop.is_focused(window)) else {
                return;
            };
            let next = if m.shift {
                i.checked_sub(1)
            } else {
                Some(i + 1)
            };
            if let Some(stop) = next.and_then(|i| visible().nth(i)) {
                stop.focus(window, cx);
            } else {
                self.dismiss(window, cx);
                if m.shift {
                    window.focus_prev(cx);
                } else {
                    window.focus_next(cx);
                }
            }
        } else if m.shift {
            return;
        } else if focus.date.is_focused(window) {
            let current = focus.active_date;
            let weekday =
                crate::calendar::weekday_monday_based(current.year, current.month, current.day)
                    as i32;
            use crate::date_picker::{shift_date, shift_date_month};
            let next = match key {
                "left" => shift_date(current, -1),
                "right" => shift_date(current, 1),
                "up" => shift_date(current, -7),
                "down" => shift_date(current, 7),
                "home" => shift_date(current, -weekday),
                "end" => shift_date(current, 6 - weekday),
                "pageup" => shift_date_month(current, -1),
                "pagedown" => shift_date_month(current, 1),
                _ => return,
            };
            if let Some(next) = next {
                self.show_date(next);
                cx.notify();
            }
        } else if let Some(i) = focus.time.iter().position(|stop| stop.is_focused(window)) {
            let mut time = self.draft_time;
            let (value, step, limit) = match i {
                0 => (&mut time.hour, 1, 24),
                1 => (&mut time.minute, self.minute_step, 60),
                _ => (&mut time.second, self.second_step, 60),
            };
            // Snap off-step host values in the direction of travel.
            let last = (limit - 1) / step * step;
            *value = match key {
                "home" => 0,
                "end" => last,
                "up" if *value == 0 => last,
                "up" => (*value - 1) / step * step,
                "down" if *value >= last => 0,
                "down" => (*value / step + 1) * step,
                _ => return,
            };
            focus.scrolls[i].scroll_to_item((*value / step) as usize);
            self.select_time(time, cx);
        } else {
            return;
        }
        window.prevent_default();
        cx.stop_propagation();
    }
}

impl DateTimePickerType {
    fn is_range(self) -> bool {
        matches!(self, DateTimePickerType::DateTimeRange)
    }
}

impl Render for DateTimePicker {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let focus = self.focus.get_or_insert_with(|| PickerFocus::new(cx));
        let trigger = focus.trigger.clone();
        let entity = cx.entity().clone();
        let display = self.display_text();
        let range_start_text = self.range_start.map(|value| self.format_value(value));
        let range_end_text = self.range_end.map(|value| self.format_value(value));
        let range_separator = self.range_separator.clone();
        let is_range = self.is_range();
        let has_value = self.has_display_value();
        let border_color = if self.is_open {
            theme.primary.base
        } else {
            theme.neutral.border
        };

        if self.is_open {
            let entity = entity.clone();
            let picker_id = self.id.clone();
            let close_on_click_outside = self.close_on_click_outside;
            push_passive_portal(
                move |window, cx| {
                    // Read the trigger after prepaint and let GPUI flip the measured panel.
                    let Some(bounds) = entity.read(cx).last_bounds else {
                        return div().into_any_element();
                    };
                    let close_entity = entity.clone();
                    let width = bounds
                        .size
                        .width
                        .max(px(620.))
                        .min((window.viewport_size().width - px(16.)).max(px(1.)));
                    let popup = div()
                        .w(width)
                        .when(close_on_click_outside, |panel| {
                            panel.on_mouse_down_out(move |event, _, cx| {
                                if event.button == MouseButton::Left
                                    && !bounds.contains(&event.position)
                                {
                                    close_entity.update(cx, |picker, cx| picker.close(cx));
                                }
                            })
                        })
                        .child(render_date_time_panel(picker_id.clone(), entity, cx));
                    gpui::anchored()
                        .attach(bounds, gpui::Anchor::BottomLeft)
                        .offset(gpui::point(px(0.), px(4.)))
                        .snap_to_window_with_margin(px(8.))
                        .child(pop_in(
                            element_id(format!("{}-panel-motion", picker_id)),
                            popup,
                        ))
                        .into_any_element()
                },
                cx,
            );
        }

        div()
            .relative()
            .when_some(self.width, |s, width| s.w(width))
            .when(self.width.is_none(), |s| s.w(px(260.0)))
            .h(px(34.0))
            .id(element_id(format!("{}-trigger", self.id)))
            .debug_selector(|| format!("{}-trigger", self.id))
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
            .role(gpui::Role::Button)
            .aria_label(display.clone())
            .aria_expanded(self.is_open)
            .when(!self.disabled, |s| {
                s.track_focus(&trigger)
                    .focus_visible(|s| s.border_color(theme.primary.base))
                    .cursor_pointer()
                    .hover(|s| s.border_color(theme.primary.base))
                    .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.toggle_open(window, cx);
                        cx.stop_propagation();
                    }))
            })
            .child(div().flex_1().min_w(px(0.0)).child(if is_range {
                render_range_trigger_text(
                    range_start_text,
                    range_end_text,
                    range_separator,
                    self.placeholder.clone(),
                    has_value,
                    &theme,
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
                    .child(DateTimePickerBoundsCapturer { picker: entity }),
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
) -> gpui::AnyElement {
    if !has_value {
        return div()
            .text_size(px(theme.font_size.md))
            .text_color(theme.neutral.placeholder)
            .child(placeholder)
            .into_any_element();
    }

    let start = start.unwrap_or_default();
    let end = end.unwrap_or_else(|| "请选择结束".to_string());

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

fn render_date_time_panel(
    id: SharedString,
    picker: Entity<DateTimePicker>,
    cx: &mut App,
) -> gpui::AnyElement {
    let theme = cx.global::<Config>().theme.clone();
    let is_range = picker.read(cx).is_range();
    let keys = picker.clone();
    let escape = picker.clone();

    div()
        .id(element_id(format!("{}-panel", id)))
        .cursor_default()
        .occlude()
        .on_key_down(move |event, window, cx| {
            keys.update(cx, |picker, cx| picker.panel_key(event, window, cx));
        })
        .on_action(move |action: &DateTimePickerClose, window, cx| {
            escape.update(cx, |picker, cx| {
                picker.close_on_escape_action(action, window, cx)
            });
        })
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
        .child(if is_range {
            render_range_summary(id.clone(), picker.clone(), cx, &theme).into_any_element()
        } else {
            div().into_any_element()
        })
        .child(
            div()
                .flex()
                .gap_3()
                .child(render_calendar_panel(id.clone(), picker.clone(), cx))
                .child(render_time_panel(id.clone(), picker.clone(), cx)),
        )
        .child(render_footer(id, picker, &theme, cx))
        .into_any_element()
}

fn render_range_summary(
    id: SharedString,
    picker: Entity<DateTimePicker>,
    cx: &mut App,
    theme: &liora_theme::Theme,
) -> impl IntoElement {
    let (start, end, editing, format, separator) = picker.read_with(cx, |picker, _| {
        (
            picker.draft_range.0,
            picker.draft_range.1,
            picker.editing_endpoint,
            picker.display_format.clone(),
            picker.range_separator.clone(),
        )
    });
    let focus = &picker.read(cx).focus.as_ref().unwrap().endpoints;
    let start_picker = picker.clone();
    let end_picker = picker.clone();

    div()
        .flex()
        .items_center()
        .gap_2()
        .child(endpoint_chip(
            format!("{}-start-chip", id),
            "开始",
            start
                .map(|v| format_date_time_value(v, format.as_ref()))
                .unwrap_or_else(|| "未选择".to_string()),
            editing == RangeEndpoint::Start,
            theme.clone(),
            start_picker,
            RangeEndpoint::Start,
            &focus[0],
        ))
        .child(
            div()
                .px_2()
                .py_1()
                .rounded(px(theme.radius.sm))
                .bg(theme.neutral.hover)
                .text_xs()
                .text_color(theme.neutral.text_3)
                .child(separator),
        )
        .child(endpoint_chip(
            format!("{}-end-chip", id),
            "结束",
            end.map(|v| format_date_time_value(v, format.as_ref()))
                .unwrap_or_else(|| "未选择".to_string()),
            editing == RangeEndpoint::End,
            theme.clone(),
            end_picker,
            RangeEndpoint::End,
            &focus[1],
        ))
}

fn endpoint_chip(
    id: impl Into<SharedString>,
    label: &'static str,
    value: String,
    active: bool,
    theme: liora_theme::Theme,
    picker: Entity<DateTimePicker>,
    endpoint: RangeEndpoint,
    focus: &FocusHandle,
) -> impl IntoElement {
    let id = id.into();
    div()
        .debug_selector(|| id.to_string())
        .id(id)
        .track_focus(focus)
        .focus_visible(|s| s.border_color(theme.neutral.text_1))
        .flex_1()
        .min_w(px(0.0))
        .cursor_pointer()
        .rounded(px(theme.radius.md))
        .border_1()
        .border_color(if active {
            theme.primary.base
        } else {
            theme.neutral.border
        })
        .bg(if active {
            theme.primary.light_9
        } else {
            theme.neutral.body
        })
        .px_3()
        .py_2()
        .hover(|s| s.cursor_pointer().border_color(theme.primary.base))
        .on_click(move |_, _, cx| {
            picker.update(cx, |picker, cx| picker.edit_endpoint(endpoint, cx));
        })
        .child(
            div()
                .text_xs()
                .text_color(theme.neutral.text_3)
                .child(label),
        )
        .child(
            div()
                .text_sm()
                .text_color(theme.neutral.text_1)
                .child(value),
        )
}

fn render_calendar_panel(
    id: SharedString,
    picker: Entity<DateTimePicker>,
    cx: &mut App,
) -> gpui::AnyElement {
    let theme = cx.global::<Config>().theme.clone();
    let (view_year, view_month, selected, range_start, range_end) =
        picker.read_with(cx, |picker, _| {
            (
                picker.view_year,
                picker.view_month,
                (!picker.is_range()).then_some(picker.draft_date),
                picker.draft_range.0.map(|value| value.date),
                picker.draft_range.1.map(|value| value.date),
            )
        });
    let focus = picker.read(cx).focus.as_ref().unwrap();
    let active = focus.active_date;
    let date_focus = focus.date.clone();
    let days = calendar_cells(view_year, view_month);
    let picker_prev_year = picker.clone();
    let picker_prev_month = picker.clone();
    let picker_next_month = picker.clone();
    let picker_next_year = picker.clone();
    let weekdays = ["一", "二", "三", "四", "五", "六", "日"];

    div()
        .w(px(292.0))
        .flex()
        .flex_col()
        .gap_3()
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
                            format!("{}-prev-year", id),
                            IconName::ChevronsLeft,
                            theme.neutral.icon,
                            theme.neutral.hover,
                            picker_prev_year,
                            |picker, cx| picker.shift_month(-12, cx),
                        ))
                        .child(nav_button(
                            format!("{}-prev-month", id),
                            IconName::ChevronLeft,
                            theme.neutral.icon,
                            theme.neutral.hover,
                            picker_prev_month,
                            |picker, cx| picker.shift_month(-1, cx),
                        )),
                )
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.neutral.text_1)
                        .child(format!("{} 年 {:02} 月", view_year, view_month)),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(nav_button(
                            format!("{}-next-month", id),
                            IconName::ChevronRight,
                            theme.neutral.icon,
                            theme.neutral.hover,
                            picker_next_month,
                            |picker, cx| picker.shift_month(1, cx),
                        ))
                        .child(nav_button(
                            format!("{}-next-year", id),
                            IconName::ChevronsRight,
                            theme.neutral.icon,
                            theme.neutral.hover,
                            picker_next_year,
                            |picker, cx| picker.shift_month(12, cx),
                        )),
                ),
        )
        .child(div().flex().children(weekdays.into_iter().map(|day| {
            div()
                .flex_1()
                .h(px(28.0))
                .flex()
                .items_center()
                .justify_center()
                .text_xs()
                .text_color(theme.neutral.text_3)
                .child(day)
        })))
        .child(
            div()
                .flex()
                .flex_col()
                .children(days.chunks(7).enumerate().map(|(week_idx, week)| {
                    let id = id.clone();
                    let week_picker = picker.clone();
                    let week_theme = theme.clone();
                    let date_focus = date_focus.clone();
                    div()
                        .flex()
                        .children(week.iter().enumerate().map(move |(day_idx, cell)| {
                            let Some(cell) = cell else {
                                return div().flex_1().h(px(34.0)).into_any_element();
                            };
                            let is_current_month = cell.month == view_month;
                            let is_selected = selected == Some(*cell)
                                || range_start == Some(*cell)
                                || range_end == Some(*cell);
                            let in_range = is_between(*cell, range_start, range_end);
                            let picker = week_picker.clone();
                            let date = *cell;
                            selectable_date_cell(
                                format!("{}-day-{}-{}", id, week_idx, day_idx),
                                cell.day.to_string(),
                                is_selected,
                                in_range,
                                is_current_month,
                                week_theme.clone(),
                                picker,
                                date,
                                (date == active).then_some(&date_focus),
                            )
                            .into_any_element()
                        }))
                })),
        )
        .into_any_element()
}

fn render_time_panel(
    id: SharedString,
    picker: Entity<DateTimePicker>,
    cx: &mut App,
) -> gpui::AnyElement {
    let theme = cx.global::<Config>().theme.clone();
    let (selected, minute_step, second_step, show_seconds) = picker.read_with(cx, |picker, _| {
        (
            picker.draft_time,
            picker.minute_step,
            picker.second_step,
            picker.show_seconds,
        )
    });
    let focus = picker.read(cx).focus.as_ref().unwrap();
    let hours: Vec<u32> = (0..24).collect();
    let minutes = stepped_values(minute_step);
    let seconds = stepped_values(second_step);
    let preview = if show_seconds {
        format!(
            "{:02}:{:02}:{:02}",
            selected.hour, selected.minute, selected.second
        )
    } else {
        format!("{:02}:{:02}", selected.hour, selected.minute)
    };

    div()
        .w(px(if show_seconds { 276.0 } else { 208.0 }))
        .flex()
        .flex_col()
        .gap_2()
        .p_2()
        .rounded(px(theme.radius.lg))
        .border_1()
        .border_color(theme.neutral.border)
        .bg(theme.neutral.body)
        .child(
            div()
                .h(px(34.0))
                .flex()
                .items_center()
                .justify_between()
                .px_1()
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.neutral.text_1)
                        .child("时间"),
                )
                .child(
                    div()
                        .px_2()
                        .py_1()
                        .rounded(px(theme.radius.sm))
                        .bg(theme.primary.light_9)
                        .text_sm()
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.primary.base)
                        .child(preview),
                ),
        )
        .child(
            div()
                .flex()
                .gap_1()
                .p_1()
                .rounded(px(theme.radius.md))
                .border_1()
                .border_color(theme.neutral.border)
                .bg(theme.neutral.card)
                .child(time_column(
                    format!("{}-hour", id),
                    "时",
                    hours,
                    selected.hour,
                    &focus.time[0],
                    &focus.scrolls[0],
                    &theme,
                    picker.clone(),
                    move |current, hour| TimeValue { hour, ..current },
                ))
                .child(time_column(
                    format!("{}-minute", id),
                    "分",
                    minutes,
                    selected.minute,
                    &focus.time[1],
                    &focus.scrolls[1],
                    &theme,
                    picker.clone(),
                    move |current, minute| TimeValue { minute, ..current },
                ))
                .when(show_seconds, |s| {
                    s.child(time_column(
                        format!("{}-second", id),
                        "秒",
                        seconds,
                        selected.second,
                        &focus.time[2],
                        &focus.scrolls[2],
                        &theme,
                        picker.clone(),
                        move |current, second| TimeValue { second, ..current },
                    ))
                }),
        )
        .into_any_element()
}

fn render_footer(
    id: SharedString,
    picker: Entity<DateTimePicker>,
    theme: &liora_theme::Theme,
    cx: &App,
) -> impl IntoElement {
    let focus = picker.read(cx).focus.as_ref();
    let confirm_picker = picker.clone();
    let cancel_picker = picker.clone();
    div()
        .flex()
        .items_center()
        .justify_end()
        .gap_2()
        .pt_2()
        .child(
            div()
                .id(element_id(format!("{}-cancel", id)))
                .debug_selector(|| format!("{id}-cancel"))
                .border_1()
                .border_color(gpui::transparent_black())
                .when_some(focus, |s, f| {
                    s.track_focus(&f.cancel)
                        .focus_visible(|s| s.border_color(theme.neutral.text_1))
                })
                .cursor_pointer()
                .px_3()
                .py_1()
                .rounded(px(theme.radius.sm))
                .text_sm()
                .text_color(theme.neutral.text_2)
                .hover(|s| s.cursor_pointer().bg(theme.neutral.hover))
                .on_click(move |_, window, cx| {
                    cancel_picker.update(cx, |picker, cx| picker.dismiss(window, cx));
                })
                .child("取消"),
        )
        .child(
            div()
                .id(element_id(format!("{}-confirm", id)))
                .debug_selector(|| format!("{id}-confirm"))
                .border_1()
                .border_color(gpui::transparent_black())
                .when_some(focus, |s, f| {
                    s.track_focus(&f.confirm).focus_visible(|s| {
                        s.border_color(crate::filled_foreground_or(
                            theme.primary.base,
                            theme.neutral.inverted,
                        ))
                    })
                })
                .cursor_pointer()
                .px_3()
                .py_1()
                .rounded(px(theme.radius.sm))
                .bg(theme.primary.base)
                .text_sm()
                .text_color(crate::filled_foreground_or(
                    theme.primary.base,
                    theme.neutral.inverted,
                ))
                .hover(|s| {
                    s.cursor_pointer().bg(theme.primary.hover).text_color(
                        crate::filled_foreground_or(theme.primary.hover, theme.neutral.inverted),
                    )
                })
                .on_click(move |_, window, cx| {
                    DateTimePicker::confirm(&confirm_picker, window, cx);
                })
                .child("确定"),
        )
}

fn selectable_date_cell(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    is_selected: bool,
    in_range: bool,
    is_current_scope: bool,
    theme: liora_theme::Theme,
    picker: Entity<DateTimePicker>,
    date: DateValue,
    active: Option<&FocusHandle>,
) -> impl IntoElement {
    let id = id.into();
    let focus_color = if is_selected {
        crate::filled_foreground_or(theme.primary.base, theme.neutral.card)
    } else {
        theme.neutral.text_1
    };
    div()
        .debug_selector(|| id.to_string())
        .id(id)
        // Reserve the same layout for focused and unfocused dates.
        .border_2()
        .border_color(gpui::transparent_black())
        .when_some(active, |s, focus| {
            s.track_focus(focus)
                .focus_visible(|s| s.border_color(focus_color))
        })
        .flex_1()
        .h(px(34.0))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .rounded(px(theme.radius.sm))
        .bg(if is_selected {
            theme.primary.base
        } else if in_range {
            theme.primary.light_9
        } else {
            theme.neutral.card
        })
        .text_color(if is_selected {
            crate::filled_foreground_or(theme.primary.base, theme.neutral.card)
        } else if is_current_scope {
            theme.neutral.text_1
        } else {
            theme.neutral.text_3.opacity(0.55)
        })
        .hover(|s| {
            if is_selected {
                s.cursor_pointer()
            } else {
                s.cursor_pointer().bg(theme.neutral.hover)
            }
        })
        .on_click(move |_, window, cx| {
            picker.update(cx, |picker, cx| {
                picker.select_date(date, cx);
                picker.focus.as_ref().unwrap().date.focus(window, cx);
            });
        })
        .child(div().text_sm().child(label.into()))
}

fn nav_button(
    id: impl Into<SharedString>,
    icon: IconName,
    icon_color: Hsla,
    hover_bg: Hsla,
    picker: Entity<DateTimePicker>,
    action: impl Fn(&mut DateTimePicker, &mut Context<DateTimePicker>) + 'static,
) -> impl IntoElement {
    let id = id.into();
    div()
        .debug_selector(|| id.to_string())
        .id(id)
        .cursor_pointer()
        .p_1()
        .rounded(px(4.0))
        .hover(move |s| s.cursor_pointer().bg(hover_bg))
        .on_click(move |_, window, cx| {
            picker.update(cx, |picker, cx| {
                action(picker, cx);
                picker.focus.as_ref().unwrap().date.focus(window, cx);
            });
        })
        .child(Icon::new(icon).size(px(18.0)).color(icon_color))
}

fn time_column(
    id: impl Into<SharedString>,
    title: &'static str,
    values: Vec<u32>,
    selected: u32,
    focus: &FocusHandle,
    scroll: &ScrollHandle,
    theme: &liora_theme::Theme,
    picker: Entity<DateTimePicker>,
    build_value: impl Fn(TimeValue, u32) -> TimeValue + Clone + 'static,
) -> impl IntoElement {
    let id = id.into();
    div()
        .flex_1()
        .min_w(px(58.0))
        .flex()
        .flex_col()
        .child(
            div()
                .h(px(24.0))
                .flex()
                .items_center()
                .justify_center()
                .text_xs()
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(theme.neutral.text_3)
                .child(title),
        )
        .child(
            div()
                .id(element_id(format!("{}-scroll", id)))
                .track_focus(focus)
                .track_scroll(scroll)
                .border_1()
                .border_color(gpui::transparent_black())
                .focus_visible(|s| s.border_color(theme.primary.base))
                .max_h(px(210.0))
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .gap_1()
                .children(values.into_iter().map(move |value| {
                    let is_selected = selected == value;
                    let picker = picker.clone();
                    let build_value = build_value.clone();
                    time_option(
                        format!("{}-{}", id, value),
                        value,
                        is_selected,
                        theme.clone(),
                        picker,
                        build_value,
                    )
                })),
        )
}

fn time_option(
    id: impl Into<SharedString>,
    value: u32,
    is_selected: bool,
    theme: liora_theme::Theme,
    picker: Entity<DateTimePicker>,
    build_value: impl Fn(TimeValue, u32) -> TimeValue + 'static,
) -> impl IntoElement {
    let id = id.into();
    div()
        .debug_selector(|| id.to_string())
        .id(id)
        .flex_shrink_0()
        .h(px(30.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(theme.radius.sm))
        .cursor_pointer()
        .bg(if is_selected {
            theme.primary.base
        } else {
            gpui::transparent_black()
        })
        .text_color(if is_selected {
            crate::filled_foreground_or(theme.primary.base, theme.neutral.card)
        } else {
            theme.neutral.text_1
        })
        .hover(|s| {
            if is_selected {
                s.cursor_pointer()
                    .bg(theme.primary.hover)
                    .text_color(crate::filled_foreground_or(
                        theme.primary.hover,
                        theme.neutral.card,
                    ))
            } else {
                s.cursor_pointer().bg(theme.neutral.hover)
            }
        })
        .on_click(move |_, _, cx| {
            picker.update(cx, |picker, cx| {
                let next = build_value(picker.draft_time, value);
                picker.select_time(next, cx);
            });
        })
        .child(
            div()
                .text_sm()
                .font_weight(if is_selected {
                    gpui::FontWeight::BOLD
                } else {
                    gpui::FontWeight::NORMAL
                })
                .child(format!("{:02}", value)),
        )
}

fn stepped_values(step: u32) -> Vec<u32> {
    let step = step.clamp(1, 60) as usize;
    (0..60).step_by(step).collect()
}

fn ordered_pair(a: DateTimeValue, b: DateTimeValue) -> (DateTimeValue, DateTimeValue) {
    if a <= b { (a, b) } else { (b, a) }
}

fn is_between(value: DateValue, start: Option<DateValue>, end: Option<DateValue>) -> bool {
    matches!((start, end), (Some(start), Some(end)) if value > start && value < end)
}

fn format_date_time_value(value: DateTimeValue, format: &str) -> String {
    format
        .replace("YYYY", &format!("{:04}", value.date.year))
        .replace("YY", &format!("{:02}", value.date.year.rem_euclid(100)))
        .replace("MM", &format!("{:02}", value.date.month))
        .replace("M", &value.date.month.to_string())
        .replace("DD", &format!("{:02}", value.date.day))
        .replace("D", &value.date.day.to_string())
        .replace("HH", &format!("{:02}", value.time.hour))
        .replace("H", &value.time.hour.to_string())
        .replace("mm", &format!("{:02}", value.time.minute))
        .replace("m", &value.time.minute.to_string())
        .replace("ss", &format!("{:02}", value.time.second))
        .replace("s", &value.time.second.to_string())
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

struct DateTimePickerBoundsCapturer {
    picker: Entity<DateTimePicker>,
}

impl Element for DateTimePickerBoundsCapturer {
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
        self.picker.update(cx, |picker, _| {
            picker.last_bounds = Some(bounds);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn date_time_value_validates_date_and_time_parts() {
        assert_eq!(
            DateTimeValue::new(2024, 2, 29, 23, 59, 59).map(|value| value.format()),
            Some("2024-02-29 23:59:59".into())
        );
        assert!(DateTimeValue::new(2023, 2, 29, 12, 0, 0).is_none());
        assert!(DateTimeValue::new(2024, 2, 29, 24, 0, 0).is_none());
    }

    #[test]
    fn selected_date_time_cells_preserve_translucent_card_foreground() {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let picker = app.new(|_| DateTimePicker::new());
        let date = DateValue::new(2026, 5, 8).expect("valid test date");
        app.add_empty_window().update(|_, _| {
            for alpha in [1.0, 0.5, 0.0] {
                let mut theme = liora_theme::Theme::dark();
                theme.primary.base = gpui::white().opacity(alpha);
                for selected in [true, false] {
                    let mut day = selectable_date_cell(
                        "contrast-day",
                        "8",
                        selected,
                        false,
                        true,
                        theme.clone(),
                        picker.clone(),
                        date,
                        None,
                    )
                    .into_any_element();
                    let mut time = time_option(
                        "contrast-time",
                        8,
                        selected,
                        theme.clone(),
                        picker.clone(),
                        |time, _| time,
                    )
                    .into_any_element();
                    let expected = if !selected {
                        theme.neutral.text_1
                    } else if alpha == 1.0 {
                        gpui::black()
                    } else {
                        theme.neutral.card
                    };
                    for element in [&mut day, &mut time] {
                        let element = element
                            .downcast_mut::<gpui::Stateful<gpui::Div>>()
                            .expect("selected date/time cell root");
                        assert_eq!(element.style().text.color, Some(expected));
                    }
                }
            }
        });
        app.quit();
    }

    struct FilledDateTimeSurface {
        picker: Entity<DateTimePicker>,
        footer: bool,
    }

    impl Render for FilledDateTimeSurface {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let theme = &cx.global::<Config>().theme;
            div().p_4().underline().child(if self.footer {
                render_footer("contrast".into(), self.picker.clone(), theme, cx).into_any_element()
            } else {
                time_option(
                    "contrast-time",
                    8,
                    true,
                    theme.clone(),
                    self.picker.clone(),
                    |time, _| time,
                )
                .into_any_element()
            })
        }
    }

    #[test]
    fn date_time_confirm_and_selected_time_check_hover_alpha_independently() {
        for footer in [true, false] {
            for (normal_alpha, hover_alpha) in [(1.0, 1.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.0)] {
                let mut app = gpui::TestAppContext::single();
                let mut theme = liora_theme::Theme::dark();
                theme.primary.base = gpui::white().opacity(normal_alpha);
                theme.primary.hover = gpui::black().opacity(hover_alpha);
                theme.neutral.inverted = gpui::rgb(0xe3aaff).into();
                let legacy = if footer {
                    theme.neutral.inverted
                } else {
                    theme.neutral.card
                };
                app.update(|cx| liora_core::init_liora(cx, theme));
                let picker = app.new(|_| DateTimePicker::new());
                let handle = app.open_window(gpui::size(px(220.0), px(100.0)), |_, _| {
                    FilledDateTimeSurface { picker, footer }
                });
                let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
                let assert_ink = |window: &mut gpui::VisualTestContext, expected| {
                    window.update(|window, cx| {
                        window.draw(cx);
                        // The confirmation text is rightmost; selected time is the only text.
                        let line = window
                            .painted_underlines()
                            .into_iter()
                            .max_by(|a, b| {
                                a.bounds.origin.x.partial_cmp(&b.bounds.origin.x).unwrap()
                            })
                            .expect("the actual filled control must paint text");
                        assert_eq!(line.color, expected, "footer={footer}");
                        let center = line.bounds.center();
                        gpui::point(
                            px(center.x.0 / window.scale_factor()),
                            px(center.y.0 / window.scale_factor()),
                        )
                    })
                };
                let target = assert_ink(
                    &mut window,
                    if normal_alpha == 1.0 {
                        gpui::black()
                    } else {
                        legacy
                    },
                );
                window.simulate_mouse_move(target, None, gpui::Modifiers::none());
                assert_ink(
                    &mut window,
                    if hover_alpha == 1.0 {
                        gpui::white()
                    } else {
                        legacy
                    },
                );
                app.quit();
            }
        }
    }

    #[test]
    fn date_time_picker_width_helpers_set_demo_widths() {
        assert_eq!(DateTimePicker::new().width_md().width, Some(px(280.0)));
        assert_eq!(DateTimePicker::new().width_lg().width, Some(px(460.0)));
    }
    #[test]
    fn date_time_calendar_accepts_signed_gregorian_dates() {
        for year in [-400, -100, -1, 0, 1, 1900, 2000] {
            for month in [1, 2, 3, 12] {
                let mut previous: Option<chrono::NaiveDate> = None;
                let mut current_days = Vec::new();
                for (index, value) in calendar_cells(year, month).into_iter().enumerate() {
                    let value = value.expect("signed Gregorian padding must be representable");
                    let expected =
                        chrono::NaiveDate::from_ymd_opt(value.year, value.month, value.day)
                            .unwrap();
                    assert_eq!(
                        index % 7,
                        chrono::Datelike::weekday(&expected).num_days_from_monday() as usize
                    );
                    if let Some(previous) = previous {
                        assert_eq!(expected, previous.succ_opt().unwrap());
                    }
                    previous = Some(expected);
                    if value.year == year && value.month == month {
                        current_days.push(value.day);
                    }
                }
                assert_eq!(
                    current_days,
                    (1..=31)
                        .filter(|day| chrono::NaiveDate::from_ymd_opt(year, month, *day).is_some())
                        .collect::<Vec<_>>()
                );
            }
        }
    }

    #[test]
    fn date_time_calendar_extreme_years_do_not_wrap_or_duplicate() -> Result<(), &'static str> {
        for (year, month) in [(i32::MIN, 1), (i32::MAX, 12)] {
            let cells = calendar_cells(year, month);
            let first = chrono::NaiveDate::from_ymd_opt(year.rem_euclid(400), month, 1)
                .ok_or("invalid reference month for extreme-year calendar fixture")?;
            let offset = chrono::Datelike::weekday(&first).num_days_from_monday() as usize;
            for day in 1..=31 {
                assert_eq!(
                    cells[offset + day - 1],
                    DateValue::new(year, month, day as u32)
                );
            }
            if year == i32::MIN {
                assert!(cells[..offset].iter().all(Option::is_none));
            } else {
                assert!(cells[offset + 31..].iter().all(Option::is_none));
            }
            let values: Vec<_> = cells.into_iter().flatten().collect();
            assert!(values.windows(2).all(|pair| pair[0] < pair[1]));
            for value in values {
                assert!(DateValue::new(value.year, value.month, value.day).is_some());
            }
        }
        Ok(())
    }

    #[test]
    fn date_time_range_commits_edits_only_on_confirm() -> Result<(), &'static str> {
        let start = DateTimeValue::new(2026, 5, 8, 9, 0, 0).ok_or("invalid test start")?;
        let end = DateTimeValue::new(2026, 5, 10, 10, 0, 0).ok_or("invalid test end")?;
        let replacement = DateTimeValue::new(2026, 5, 12, 11, 0, 0).ok_or("invalid test edit")?;
        let original_range = (Some(start), Some(end));
        let mut app = gpui::TestAppContext::single();
        let picker = app.new(|_| DateTimePicker::new().date_time_range().range(start, end));

        app.add_empty_window().update(|window, cx| {
            picker.update(cx, |picker, cx| {
                picker.toggle_open(window, cx);
                picker.select_date(replacement.date, cx);
                picker.close(cx);
                assert_eq!(
                    picker.range_ref(),
                    original_range,
                    "Cancel must keep the old range"
                );

                picker.toggle_open(window, cx);
                picker.edit_endpoint(RangeEndpoint::End, cx);
                picker.select_time(replacement.time, cx);
                assert_eq!(picker.range_ref(), original_range);
                picker.commit_draft(window, cx);
                let edited_end = DateTimeValue {
                    time: replacement.time,
                    ..end
                };
                assert_eq!(picker.range_ref(), (Some(start), Some(edited_end)));
            });
        });
        app.quit();
        Ok(())
    }
}

#[cfg(test)]
#[path = "date_time_picker_interaction_tests.rs"]
mod interaction_tests;
