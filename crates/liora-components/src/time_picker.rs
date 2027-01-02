//! Time Picker module.
//!
//! This public module implements the Liora time picker popup component. It keeps the reusable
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
    App, Bounds, Context, Element, ElementId, Entity, FocusHandle, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, MouseButton, Pixels, Render, ScrollHandle,
    SharedString, Window, actions, div, prelude::*, px,
};
use liora_core::{Config, push_passive_portal};
use liora_icons::Icon;
use liora_icons_lucide::IconName;
use std::rc::Rc;

actions!(
    time_picker,
    [
        #[doc = "Keyboard action that closes the active time picker popup."]
        TimePickerClose
    ]
);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
/// Fluent native GPUI component for rendering Liora time value.
pub struct TimeValue {
    /// Hour component in 24-hour time.
    pub hour: u32,
    /// Minute component within the hour.
    pub minute: u32,
    /// Second component within the minute.
    pub second: u32,
}

type TimeChange = Rc<dyn Fn(Option<TimeValue>, &mut Window, &mut App)>;

/// Fluent native GPUI component for rendering Liora time picker.
pub struct TimePicker {
    id: SharedString,
    value: Option<TimeValue>,
    is_open: bool,
    placeholder: SharedString,
    display_format: SharedString,
    width: Option<Pixels>,
    disabled: bool,
    minute_step: u32,
    second_step: u32,
    show_seconds: bool,
    last_bounds: Option<Bounds<Pixels>>,
    close_on_click_outside: bool,
    close_on_escape: bool,
    on_change: Option<TimeChange>,
    keyboard: Option<TimeKeyboard>,
}

struct TimeKeyboard {
    trigger: FocusHandle,
    panel: FocusHandle,
    scrolls: [ScrollHandle; 3],
    preview: TimeValue,
    column: usize,
}

impl TimeValue {
    /// Creates `TimeValue` initialized from the supplied hour, minute, and second.
    pub fn new(hour: u32, minute: u32, second: u32) -> Option<Self> {
        if hour > 23 || minute > 59 || second > 59 {
            return None;
        }
        Some(Self {
            hour,
            minute,
            second,
        })
    }

    /// Performs the format operation used by this component.
    pub fn format(&self) -> String {
        format!("{:02}:{:02}:{:02}", self.hour, self.minute, self.second)
    }
}

impl TimePicker {
    /// Creates `TimePicker` with default theme-driven styling and no optional callbacks attached.
    pub fn new() -> Self {
        Self {
            id: liora_core::unique_id("time-picker"),
            value: None,
            is_open: false,
            placeholder: "请选择时间".into(),
            display_format: "HH:mm:ss".into(),
            width: None,
            disabled: false,
            minute_step: 1,
            second_step: 1,
            show_seconds: true,
            last_bounds: None,
            close_on_click_outside: true,
            close_on_escape: true,
            on_change: None,
            keyboard: None,
        }
    }

    /// Assigns a stable element id used by GPUI state, hit testing, and automated interaction tests.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = id.into();
        self
    }

    /// Returns the serialized value used by forms, configuration, or persistence.
    pub fn value(mut self, value: TimeValue) -> Self {
        self.value = Some(value);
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

    /// Sets the component width token used during GPUI layout.
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// Applies the predefined width md sizing preset.
    pub fn width_md(self) -> Self {
        self.width(px(240.0))
    }

    /// Applies the predefined width lg sizing preset.
    pub fn width_lg(self) -> Self {
        self.width(px(280.0))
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
        self.display_format = "HH:mm".into();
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
        cx.bind_keys([gpui::KeyBinding::new("escape", TimePickerClose, None)]);
    }

    fn close_on_escape_action(
        &mut self,
        _: &TimePickerClose,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.close_on_escape && self.is_open {
            self.close(cx);
            self.keyboard.as_ref().unwrap().trigger.focus(window, cx);
        } else {
            cx.propagate();
        }
    }

    /// Registers a callback that runs when change occurs.
    pub fn on_change(
        mut self,
        f: impl Fn(Option<TimeValue>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Updates the stored on change value and keeps the existing component identity.
    pub fn set_on_change(
        &mut self,
        f: impl Fn(Option<TimeValue>, &mut Window, &mut App) + 'static,
        _cx: &mut Context<Self>,
    ) {
        self.on_change = Some(Rc::new(f));
    }

    /// Updates the stored value value and keeps the existing component identity.
    pub fn set_value(&mut self, value: Option<TimeValue>, cx: &mut Context<Self>) {
        let changed = self.value != value;
        self.value = value;
        let preview = value.unwrap_or(TimeValue {
            hour: 0,
            minute: 0,
            second: 0,
        });
        let minute_step = self.minute_step;
        let second_step = self.second_step;
        let is_open = self.is_open;
        if let Some(keyboard) = &mut self.keyboard {
            keyboard.preview = preview;
            if changed && is_open {
                for (column, value, step) in [
                    (0, preview.hour, 1),
                    (1, preview.minute, minute_step),
                    (2, preview.second, second_step),
                ] {
                    keyboard.scrolls[column].scroll_to_item((value / step) as usize);
                }
            }
        }
        cx.notify();
    }

    /// Performs the value ref operation used by this component.
    pub fn value_ref(&self) -> Option<TimeValue> {
        self.value
    }

    fn display_text(&self) -> String {
        self.value
            .map(|value| format_time_value(value, self.display_format.as_ref()))
            .unwrap_or_else(|| self.placeholder.to_string())
    }

    fn toggle_open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        if self.is_open {
            self.close(cx);
            self.keyboard.as_ref().unwrap().trigger.focus(window, cx);
        } else {
            self.is_open = true;
            let keyboard = self.keyboard.as_mut().unwrap();
            keyboard.preview = self.value.unwrap_or(TimeValue {
                hour: 0,
                minute: 0,
                second: 0,
            });
            keyboard.column = 0;
            keyboard.panel.focus(window, cx);
            for (column, value, step) in [
                (0, keyboard.preview.hour, 1),
                (1, keyboard.preview.minute, self.minute_step),
                (2, keyboard.preview.second, self.second_step),
            ] {
                keyboard.scrolls[column].scroll_to_item((value / step) as usize);
            }
            cx.notify();
        }
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        if self.is_open {
            self.is_open = false;
            cx.notify();
        }
    }

    fn dispatch_selection(
        picker: &Entity<Self>,
        window: &mut Window,
        cx: &mut App,
        handle: impl FnOnce(&mut Self, &mut Window, &mut Context<Self>) -> Option<TimeValue>,
    ) {
        let change = picker.update(cx, |picker, cx| {
            let value = handle(picker, window, cx)?;
            picker.value = Some(value);
            picker.is_open = false;
            picker.keyboard.as_ref().unwrap().trigger.focus(window, cx);
            cx.notify();
            picker.on_change.clone().map(|callback| (callback, value))
        });
        if let Some((callback, value)) = change {
            callback(Some(value), window, cx);
        }
    }

    fn time_key(
        &mut self,
        event: &gpui::KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<TimeValue> {
        if self.disabled {
            return None;
        }
        let mut selection = None;
        let key = &event.keystroke;
        let modifiers = key.modifiers;
        if modifiers.control || modifiers.alt || modifiers.platform || modifiers.function {
            return None;
        }
        if self.is_open && key.key == "tab" {
            self.close(cx);
            self.keyboard.as_ref().unwrap().trigger.focus(window, cx);
            if modifiers.shift {
                window.focus_prev(cx);
            } else {
                window.focus_next(cx);
            }
        } else if modifiers.shift {
            return None;
        } else if matches!(key.key.as_str(), "enter" | "space") {
            if !event.is_held {
                if self.is_open {
                    selection = Some(self.keyboard.as_ref().unwrap().preview);
                } else {
                    self.toggle_open(window, cx);
                }
            }
        } else if self.is_open
            && matches!(
                key.key.as_str(),
                "left" | "right" | "up" | "down" | "home" | "end"
            )
        {
            let keyboard = self.keyboard.as_mut().unwrap();
            let columns = if self.show_seconds { 3 } else { 2 };
            match key.key.as_str() {
                "left" => keyboard.column = (keyboard.column + columns - 1) % columns,
                "right" => keyboard.column = (keyboard.column + 1) % columns,
                _ => {
                    let (value, step, limit) = match keyboard.column {
                        0 => (&mut keyboard.preview.hour, 1, 24),
                        1 => (&mut keyboard.preview.minute, self.minute_step, 60),
                        _ => (&mut keyboard.preview.second, self.second_step, 60),
                    };
                    let last = (limit - 1) / step * step;
                    *value = match key.key.as_str() {
                        "home" => 0,
                        "end" => last,
                        "up" => {
                            if *value == 0 {
                                last
                            } else {
                                (*value - 1) / step * step
                            }
                        }
                        _ => {
                            if *value / step * step + step > last {
                                0
                            } else {
                                *value / step * step + step
                            }
                        }
                    };
                    keyboard.scrolls[keyboard.column].scroll_to_item((*value / step) as usize);
                }
            }
            cx.notify();
        } else {
            return None;
        }
        window.prevent_default();
        cx.stop_propagation();
        selection
    }
}

impl Render for TimePicker {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        if self.keyboard.is_none() {
            self.keyboard = Some(TimeKeyboard {
                trigger: cx.focus_handle().tab_stop(true),
                panel: cx.focus_handle(),
                scrolls: std::array::from_fn(|_| ScrollHandle::new()),
                preview: self.value.unwrap_or(TimeValue {
                    hour: 0,
                    minute: 0,
                    second: 0,
                }),
                column: 0,
            });
        }
        if self.disabled && self.is_open {
            self.close(cx);
            let keyboard = self.keyboard.as_ref().unwrap();
            if keyboard.panel.is_focused(_window) || keyboard.trigger.is_focused(_window) {
                _window.blur(cx);
            }
        }
        let entity = cx.entity().clone();
        let display = self.display_text();
        let has_value = self.value.is_some();
        let border_color = if self.is_open {
            theme.primary.base
        } else {
            theme.neutral.border
        };

        if self.is_open {
            let entity = entity.clone();
            let picker_id = self.id.clone();
            let panel_min_width = if self.show_seconds {
                px(312.0)
            } else {
                px(232.0)
            };
            let close_on_click_outside = self.close_on_click_outside;
            push_passive_portal(
                move |window, cx| {
                    // The portal drains after trigger prepaint, including on resize.
                    let bounds = entity.read(cx).last_bounds;
                    let width =
                        bounds.map_or(panel_min_width, |b| b.size.width.max(panel_min_width));
                    let max_width = (window.viewport_size().width - px(16.0)).max(px(1.0));
                    let close_entity = entity.clone();

                    let popup = pop_in(
                        element_id(format!("{}-panel-motion", picker_id)),
                        div()
                            .w(width.min(max_width))
                            .when(close_on_click_outside, |panel| {
                                panel.on_mouse_down_out(move |event, _, cx| {
                                    if event.button == MouseButton::Left
                                        && !bounds
                                            .is_some_and(|bounds| bounds.contains(&event.position))
                                    {
                                        close_entity.update(cx, |picker, cx| picker.close(cx));
                                    }
                                })
                            })
                            .child(render_time_panel(picker_id, entity, cx)),
                    );
                    // GPUI flips the measured panel and its gap together near the bottom edge.
                    if let Some(bounds) = bounds {
                        gpui::anchored()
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
            .role(gpui::Role::Button)
            .aria_label(display.clone())
            .aria_expanded(self.is_open)
            .when(!self.disabled, |trigger| {
                let picker = entity.clone();
                trigger
                    .track_focus(&self.keyboard.as_ref().unwrap().trigger)
                    // Keep the base 1 px border width stable on keyboard focus.
                    .focus_visible(|style| style.border_color(theme.primary.base))
                    .on_key_down(move |event, window, cx| {
                        Self::dispatch_selection(&picker, window, cx, |picker, window, cx| {
                            picker.time_key(event, window, cx)
                        })
                    })
                    .on_mouse_down(MouseButton::Left, |_, window, _| {
                        // Keep the current focus until a completed click toggles the panel.
                        window.prevent_default();
                    })
                    .on_click(cx.listener(|this, event, window, cx| {
                        if is_pointer_activation(event) {
                            this.toggle_open(window, cx);
                            cx.stop_propagation();
                        }
                    }))
            })
            .flex()
            .items_center()
            .justify_between()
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
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .text_size(px(theme.font_size.md))
                    .text_color(if has_value {
                        theme.neutral.text_1
                    } else {
                        theme.neutral.placeholder
                    })
                    .child(display),
            )
            .child(
                Icon::new(IconName::Clock)
                    .size(px(16.0))
                    .color(theme.neutral.icon),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .child(TimePickerBoundsCapturer { picker: entity }),
            )
            .on_action(cx.listener(Self::close_on_escape_action))
    }
}

fn render_time_panel(
    id: SharedString,
    picker: Entity<TimePicker>,
    cx: &mut App,
) -> gpui::AnyElement {
    let theme = cx.global::<Config>().theme.clone();
    let (selected, minute_step, second_step, show_seconds, display_format) =
        picker.update(cx, |picker, _| {
            (
                Some(picker.keyboard.as_ref().unwrap().preview),
                picker.minute_step,
                picker.second_step,
                picker.show_seconds,
                picker.display_format.clone(),
            )
        });

    let hours = 0..24;
    let minutes = stepped_values(minute_step);
    let seconds = stepped_values(second_step);
    let preview = selected
        .map(|value| format_time_value(value, display_format.as_ref()))
        .unwrap_or_else(|| "--:--".to_string());
    let keyboard = picker.read(cx).keyboard.as_ref().unwrap();
    let panel_focus = keyboard.panel.clone();
    let column = keyboard.column;
    let scrolls = keyboard.scrolls.clone();
    let key_picker = picker.clone();
    let close_picker = picker.clone();
    let focus_picker = picker.clone();

    div()
        .id(element_id(format!("{}-panel", id)))
        .track_focus(&panel_focus)
        .role(gpui::Role::Group)
        .aria_label(format!("{} {}", ["时", "分", "秒"][column], preview))
        .on_key_down(move |event, window, cx| {
            TimePicker::dispatch_selection(&key_picker, window, cx, |picker, window, cx| {
                picker.time_key(event, window, cx)
            })
        })
        .on_action(move |action: &TimePickerClose, window, cx| {
            close_picker.update(cx, |picker, cx| {
                picker.close_on_escape_action(action, window, cx)
            })
        })
        .cursor_default()
        .occlude()
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            focus_picker.update(cx, |picker, cx| {
                if picker.is_open {
                    picker.keyboard.as_ref().unwrap().panel.focus(window, cx);
                    window.prevent_default();
                }
            });
            cx.stop_propagation();
        })
        .flex()
        .flex_col()
        .gap_2()
        .p_2()
        .bg(theme.neutral.card)
        .border_1()
        .border_color(theme.neutral.border)
        .rounded(px(theme.radius.lg))
        .shadow_lg()
        .child(
            div()
                .h(px(34.0))
                .debug_selector({
                    let id = id.clone();
                    move || format!("{id}-heading")
                })
                .flex()
                .items_center()
                .justify_between()
                .px_2()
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
                .bg(theme.neutral.body)
                .child(time_column(
                    format!("{}-hour", id),
                    "时",
                    hours,
                    selected.map(|value| value.hour),
                    &theme,
                    column == 0,
                    scrolls[0].clone(),
                    picker.clone(),
                    move |current, hour| TimeValue {
                        hour,
                        minute: current.map(|value| value.minute).unwrap_or(0),
                        second: current.map(|value| value.second).unwrap_or(0),
                    },
                ))
                .child(time_column(
                    format!("{}-minute", id),
                    "分",
                    minutes,
                    selected.map(|value| value.minute),
                    &theme,
                    column == 1,
                    scrolls[1].clone(),
                    picker.clone(),
                    move |current, minute| TimeValue {
                        hour: current.map(|value| value.hour).unwrap_or(0),
                        minute,
                        second: current.map(|value| value.second).unwrap_or(0),
                    },
                ))
                .when(show_seconds, |s| {
                    s.child(time_column(
                        format!("{}-second", id),
                        "秒",
                        seconds,
                        selected.map(|value| value.second),
                        &theme,
                        column == 2,
                        scrolls[2].clone(),
                        picker.clone(),
                        move |current, second| TimeValue {
                            hour: current.map(|value| value.hour).unwrap_or(0),
                            minute: current.map(|value| value.minute).unwrap_or(0),
                            second,
                        },
                    ))
                }),
        )
        .into_any_element()
}

fn time_column(
    id: impl Into<SharedString>,
    title: &'static str,
    values: impl Iterator<Item = u32>,
    selected: Option<u32>,
    theme: &liora_theme::Theme,
    active: bool,
    scroll: ScrollHandle,
    picker: Entity<TimePicker>,
    build_value: impl Fn(Option<TimeValue>, u32) -> TimeValue + Clone + 'static,
) -> impl IntoElement {
    let id = id.into();
    div()
        .flex_1()
        .min_w(px(64.0))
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
                .border_b_2()
                .border_color(if active {
                    theme.primary.base
                } else {
                    gpui::transparent_black()
                })
                .text_color(theme.neutral.text_3)
                .when(active, |title| title.text_color(theme.primary.base))
                .child(title),
        )
        .child(
            div()
                .id(element_id(format!("{}-scroll", id)))
                .max_h(px(210.0))
                .overflow_y_scroll()
                .track_scroll(&scroll)
                .flex()
                .flex_col()
                .gap_1()
                .children(values.into_iter().map(move |value| {
                    let is_selected = selected == Some(value);
                    let picker = picker.clone();
                    let build_value = build_value.clone();
                    time_option(
                        format!("{}-{}", id, value),
                        value,
                        is_selected,
                        theme,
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
    theme: &liora_theme::Theme,
    picker: Entity<TimePicker>,
    build_value: impl Fn(Option<TimeValue>, u32) -> TimeValue + 'static,
) -> impl IntoElement + 'static {
    let id = id.into();
    let hover_color = if is_selected {
        theme.primary.hover
    } else {
        theme.neutral.card
    };
    div()
        .id(id.clone())
        .debug_selector(move || id.to_string())
        .h(px(30.0))
        .flex_shrink_0()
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
            theme.neutral.card
        } else {
            theme.neutral.text_1
        })
        .hover(move |s| s.cursor_pointer().bg(hover_color))
        .on_click(move |event, window, cx| {
            if !is_pointer_activation(event) {
                return;
            }
            TimePicker::dispatch_selection(&picker, window, cx, |picker, _, _| {
                if !picker.is_open || picker.disabled {
                    return None;
                }
                let current = picker.keyboard.as_ref().map(|keyboard| keyboard.preview);
                Some(build_value(current.or(picker.value), value))
            });
            cx.stop_propagation();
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

fn is_pointer_activation(event: &gpui::ClickEvent) -> bool {
    // Keyboard activation is handled on key-down. GPUI routes mouse clicks by
    // the pressed button, so also verify that the primary button was released.
    match event {
        gpui::ClickEvent::Mouse(mouse) => mouse.up.button == MouseButton::Left,
        gpui::ClickEvent::Touch(_) => true,
        gpui::ClickEvent::Keyboard(_) => false,
    }
}

fn stepped_values(step: u32) -> impl Iterator<Item = u32> {
    (0..60).step_by(step.clamp(1, 60) as usize)
}

fn format_time_value(value: TimeValue, format: &str) -> String {
    format
        .replace("HH", &format!("{:02}", value.hour))
        .replace("H", &value.hour.to_string())
        .replace("mm", &format!("{:02}", value.minute))
        .replace("m", &value.minute.to_string())
        .replace("ss", &format!("{:02}", value.second))
        .replace("s", &value.second.to_string())
}

struct TimePickerBoundsCapturer {
    picker: Entity<TimePicker>,
}

impl Element for TimePickerBoundsCapturer {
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
    fn time_picker_width_helpers_set_demo_widths() {
        assert_eq!(TimePicker::new().width_md().width, Some(px(240.0)));
        assert_eq!(TimePicker::new().width_lg().width, Some(px(280.0)));
    }
}

#[cfg(test)]
#[path = "time_picker_keyboard_tests.rs"]
mod keyboard_tests;
