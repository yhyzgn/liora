//! Rate module.
//!
//! This public module implements the Liora rating component for star-like score selection. It keeps the reusable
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
use gpui::{App, Context, FocusHandle, Focusable, Render, WeakEntity, Window, prelude::*, px};
use liora_core::Config;
use liora_icons::Icon;
use liora_icons_lucide::IconName;
use std::rc::Rc;

type ChangeHandler = Rc<dyn Fn(f32, &mut Window, &mut App)>;

/// A star rating with distinct preview and committed values.
/// Only a completed click or an explicit keyboard activation commits a change.
pub struct Rate {
    value: f32,
    max: usize,
    hover_value: Option<f32>,
    keyboard_value: Option<f32>,
    disabled: bool,
    focus_handle: FocusHandle,
    on_change: Option<ChangeHandler>,
}

impl Rate {
    /// Creates `Rate` initialized from the supplied value.
    pub fn new(value: f32, cx: &mut Context<Self>) -> Self {
        Self {
            value,
            max: 5,
            hover_value: None,
            keyboard_value: None,
            disabled: false,
            focus_handle: cx.focus_handle().tab_stop(true).tab_index(0),
            on_change: None,
        }
    }

    /// Sets the upper numeric boundary.
    pub fn max(mut self, max: usize) -> Self {
        self.max = max;
        self
    }
    /// Toggles the disabled state and suppresses user interaction when enabled.
    pub fn disabled(mut self, d: bool) -> Self {
        self.disabled = d;
        self.focus_handle = self.focus_handle.clone().tab_stop(!d);
        self
    }

    /// Runs after the new rating is stored and the entity update ends.
    /// A callback can read or update the same retained Rate.
    pub fn on_change(mut self, cb: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(cb));
        self
    }

    /// Returns the committed rating for display or storage.
    /// Pointer hover and pending keyboard previews leave this value unchanged.
    pub fn value(&self) -> f32 {
        self.value
    }

    fn commit(&mut self, value: f32, cx: &mut Context<Self>) -> Option<(f32, ChangeHandler)> {
        if (value - self.value).abs() > f32::EPSILON || (self.value.is_nan() && !value.is_nan()) {
            self.value = value;
            cx.notify();
            return self.on_change.clone().map(|callback| (value, callback));
        }
        None
    }

    fn dispatch(change: Option<(f32, ChangeHandler)>, window: &mut Window, cx: &mut App) {
        // Transactional updates complete before host code can reread the same entity.
        if let Some((value, callback)) = change {
            callback(value, window, cx);
        }
    }

    fn pointer_commit(owner: &WeakEntity<Self>, value: f32, window: &mut Window, cx: &mut App) {
        let Ok(change) = owner.update(cx, |rate, cx| {
            if rate.disabled {
                return None;
            }
            rate.keyboard_value = None;
            rate.commit(value, cx)
        }) else {
            return;
        };
        Self::dispatch(change, window, cx);
    }
    fn set_keyboard_value(&mut self, value: f32, cx: &mut Context<Self>) {
        if self.keyboard_value != Some(value) {
            self.keyboard_value = Some(value);
            cx.notify();
        }
    }
    fn active_value(&self, window: &Window) -> f32 {
        let keyboard_value = self.keyboard_value.unwrap_or(self.value);
        if self.focus_handle.is_focused(window) && window.last_input_was_keyboard() {
            keyboard_value
        } else {
            self.hover_value.unwrap_or(self.value)
        }
    }

    fn handle_key_down(
        &mut self,
        event: &gpui::KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<(f32, ChangeHandler)> {
        if self.disabled {
            return None;
        }

        let key = event.keystroke.key.as_str();
        let modifiers = event.keystroke.modifiers;
        if key == "tab" {
            if !modifiers.control && !modifiers.alt && !modifiers.platform && !modifiers.function {
                if self.keyboard_value.take().is_some() {
                    cx.notify();
                }
                if modifiers.shift {
                    window.focus_prev(cx);
                } else {
                    window.focus_next(cx);
                }
                cx.stop_propagation();
            }
            return None;
        }
        if modifiers.modified() {
            return None;
        }

        match key {
            "left" | "down" | "right" | "up" | "home" | "end" if self.max > 0 => {
                let max = self.max as f32;
                let current = self.keyboard_value.unwrap_or(self.value);
                let active = if current.is_nan() {
                    0.0
                } else {
                    current.floor().clamp(0.0, max)
                };
                let next = match key {
                    "left" | "down" if active == 0.0 => 0.0,
                    "left" | "down" => (active - 1.0).max(1.0),
                    "right" | "up" if active == 0.0 => 1.0,
                    "right" | "up" => (active + 1.0).min(max),
                    "home" => 1.0,
                    "end" => max,
                    _ => unreachable!(),
                };
                self.set_keyboard_value(next, cx);
                cx.stop_propagation();
            }
            "enter" | "space" => {
                cx.stop_propagation();
                return self.commit(self.keyboard_value.unwrap_or(self.value), cx);
            }
            "escape" if self.keyboard_value.take().is_some() => {
                cx.notify();
                cx.stop_propagation();
            }
            _ => {}
        }
        None
    }
}

impl Focusable for Rate {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for Rate {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.focus_handle.is_focused(window) {
            self.keyboard_value = None;
        }
        let theme = &cx.global::<Config>().theme;
        let icon_sz = 20.0;

        let view_id = cx.entity().entity_id().as_u64();

        let mut row = gpui::div()
            .id(element_id(format!("rate-container-{view_id}")))
            // Match the focus ring to the stars even in a stretching form column.
            .self_start()
            .relative()
            .flex()
            .flex_row()
            .items_center()
            .gap_1();
        let focus_handle = self.focus_handle.clone();
        let focus_color = theme.primary.base;
        let focus_ring = gpui::canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                if focus_handle.is_focused(window) && window.last_input_was_keyboard() {
                    window.paint_quad(
                        gpui::outline(
                            bounds.dilate(px(2.0)),
                            focus_color,
                            gpui::BorderStyle::default(),
                        )
                        .border_widths(px(2.0))
                        .corner_radii(px(2.0)),
                    );
                }
            },
        )
        .absolute()
        .inset(-px(2.0));

        if !self.disabled {
            row = row
                .track_focus(&self.focus_handle)
                .tab_index(0)
                .on_key_down({
                    let owner = cx.weak_entity();
                    move |event, window, cx| {
                        let Ok(change) =
                            owner.update(cx, |rate, cx| rate.handle_key_down(event, window, cx))
                        else {
                            return;
                        };
                        Self::dispatch(change, window, cx);
                    }
                })
                .on_hover(cx.listener(|this, hovered, _, cx| {
                    if !hovered && this.hover_value.is_some() {
                        this.hover_value = None;
                        cx.notify();
                    }
                }));
        }

        // Every star observes the same committed or preview value in this frame.
        let active_val = self.active_value(window);
        for i in 1..=self.max {
            let is_active = i as f32 <= active_val;

            let color = if is_active {
                theme.warning.base
            } else {
                theme.neutral.border
            };

            let mut star = gpui::div()
                .id(element_id(format!("rate-star-{view_id}-{i}")))
                .flex()
                .items_center()
                .justify_center()
                .child({
                    let icon = Icon::new(IconName::Star).size(px(icon_sz)).color(color);
                    let icon_shell = gpui::div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icon);
                    if is_active {
                        pop_in(
                            element_id(format!("rate-star-motion-{view_id}-{i}")),
                            icon_shell,
                        )
                        .into_any_element()
                    } else {
                        icon_shell.into_any_element()
                    }
                });

            if !self.disabled {
                star = star
                    .cursor_pointer()
                    .on_hover(cx.listener(move |this, hovered, _, cx| {
                        let hover_value = Some(i as f32);
                        match (*hovered, this.hover_value == hover_value) {
                            (true, false) => {
                                this.hover_value = hover_value;
                                cx.notify();
                            }
                            (false, true) => {
                                this.hover_value = None;
                                cx.notify();
                            }
                            _ => {}
                        }
                    }))
                    // GPUI cancels a press released outside the star's hitbox.
                    .active(|style| style.opacity(0.72))
                    .on_click({
                        let owner = cx.weak_entity();
                        move |_, window, cx| {
                            Self::pointer_commit(&owner, i as f32, window, cx);
                            cx.stop_propagation();
                        }
                    });
            } else {
                star = star.cursor_not_allowed();
            }

            row = row.child(star);
        }

        row.child(focus_ring)
    }
}
#[cfg(test)]
#[path = "rate_keyboard_tests.rs"]
mod keyboard_tests;
