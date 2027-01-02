//! Hotkey Input module.
//!
//! This public module implements an interactive desktop keyboard shortcut
//! recorder that captures modifier-plus-key combinations, renders them as crisp
//! keycaps, supports Escape-to-cancel and optional clearing, and notifies the
//! host view when bindings change.
//!
//! ## Usage model
//!
//! Store `HotkeyInput` as a `gpui::Entity<HotkeyInput>` in a settings view.
//! Click the control or press Enter/Space while focused to enter recording
//! mode, then press the desired shortcut combination.
//!
//! ## Design contract
//!
//! Uses `liora-theme` tokens and `liora-icons` consistently across light and
//! dark modes, keeps keyboard focus feedback layout-stable, and releases the
//! entity borrow before invoking `on_change`.

use gpui::{
    App, Context, FocusHandle, Focusable, IntoElement, KeyDownEvent, Keystroke, MouseButton,
    Render, SharedString, Window, div, prelude::*, px,
};
use liora_core::{Config, unique_id};
use liora_icons::Icon;
use liora_icons_lucide::IconName;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq, Eq)]
/// Normalized keyboard shortcut combination captured by [`HotkeyInput`].
///
/// Stores explicit modifier flags alongside a normalized non-modifier key name
/// so host applications can serialize, compare, or bind shortcuts cleanly.
pub struct HotkeyBinding {
    /// Whether the Control modifier is held.
    pub control: bool,
    /// Whether the Alt / Option modifier is held.
    pub alt: bool,
    /// Whether the Shift modifier is held.
    pub shift: bool,
    /// Whether the Command / Super / Windows platform modifier is held.
    pub platform: bool,
    /// Normalized primary key name (for example `"K"`, `"F12"`, `"Space"`).
    pub key: SharedString,
}

impl HotkeyBinding {
    /// Creates a shortcut binding with the given primary key and no modifiers.
    ///
    /// Chain [`Self::control`], [`Self::alt`], [`Self::shift`], or
    /// [`Self::platform`] to add modifier keys.
    pub fn new(key: impl Into<SharedString>) -> Self {
        Self {
            control: false,
            alt: false,
            shift: false,
            platform: false,
            key: normalize_key_label(&key.into()),
        }
    }

    /// Sets the Control modifier flag on this binding.
    ///
    /// Returns the updated binding for fluent construction.
    pub fn control(mut self) -> Self {
        self.control = true;
        self
    }

    /// Sets the Alt / Option modifier flag on this binding.
    ///
    /// Returns the updated binding for fluent construction.
    pub fn alt(mut self) -> Self {
        self.alt = true;
        self
    }

    /// Sets the Shift modifier flag on this binding.
    ///
    /// Returns the updated binding for fluent construction.
    pub fn shift(mut self) -> Self {
        self.shift = true;
        self
    }

    /// Sets the Command / Super platform modifier flag on this binding.
    ///
    /// Returns the updated binding for fluent construction.
    pub fn platform(mut self) -> Self {
        self.platform = true;
        self
    }

    /// Returns `true` when at least one modifier key is active on this binding.
    ///
    /// Used when `require_modifier` is enabled on [`HotkeyInput`].
    pub fn has_modifier(&self) -> bool {
        self.control || self.alt || self.shift || self.platform
    }

    /// Converts a GPUI [`Keystroke`] into a [`HotkeyBinding`], returning `None`
    /// for bare modifier presses or reserved cancellation keys (`escape`).
    pub fn from_keystroke(keystroke: &Keystroke) -> Option<Self> {
        let raw = keystroke.key.as_str();
        if raw.is_empty() || is_modifier_key(raw) || raw.eq_ignore_ascii_case("escape") {
            return None;
        }
        Some(Self {
            control: keystroke.modifiers.control,
            alt: keystroke.modifiers.alt,
            shift: keystroke.modifiers.shift,
            platform: keystroke.modifiers.platform,
            key: normalize_key_label(raw),
        })
    }

    /// Returns ordered keycap labels suitable for rendering individual key badges.
    ///
    /// Modifiers appear in canonical order (`Ctrl`, `Alt`, `Shift`, `Cmd/Win`)
    /// followed by the primary key.
    pub fn keycaps(&self) -> Vec<SharedString> {
        let mut caps = Vec::with_capacity(5);
        if self.control {
            caps.push("Ctrl".into());
        }
        if self.alt {
            caps.push("Alt".into());
        }
        if self.shift {
            caps.push("Shift".into());
        }
        if self.platform {
            caps.push(if cfg!(target_os = "macos") {
                "⌘".into()
            } else {
                "Win".into()
            });
        }
        caps.push(self.key.clone());
        caps
    }

    /// Formats the binding as a human-readable `"+"`-joined string such as
    /// `"Ctrl+Shift+K"`.
    pub fn display_string(&self) -> String {
        self.keycaps()
            .into_iter()
            .map(|cap| cap.to_string())
            .collect::<Vec<_>>()
            .join("+")
    }
}

fn is_modifier_key(key: &str) -> bool {
    matches!(
        key.to_ascii_lowercase().as_str(),
        "control" | "ctrl" | "shift" | "alt" | "option" | "meta" | "super" | "cmd" | "command"
    )
}

fn normalize_key_label(raw: &str) -> SharedString {
    match raw.to_ascii_lowercase().as_str() {
        "space" | " " => "Space".into(),
        "enter" | "return" => "Enter".into(),
        "tab" => "Tab".into(),
        "backspace" => "Backspace".into(),
        "delete" => "Delete".into(),
        "up" => "↑".into(),
        "down" => "↓".into(),
        "left" => "←".into(),
        "right" => "→".into(),
        other if other.len() == 1 => other.to_ascii_uppercase().into(),
        other if other.starts_with('f') && other[1..].chars().all(|c| c.is_ascii_digit()) => {
            other.to_ascii_uppercase().into()
        }
        _ => raw.to_string().into(),
    }
}

/// Interactive desktop shortcut recorder control.
///
/// Captures modifier+key combinations when armed, renders active bindings as
/// tactile keycaps, and emits changes through [`HotkeyInput::on_change`].
pub struct HotkeyInput {
    id: SharedString,
    binding: Option<HotkeyBinding>,
    placeholder: SharedString,
    recording_prompt: SharedString,
    require_modifier: bool,
    clearable: bool,
    disabled: bool,
    recording: bool,
    focus_handle: FocusHandle,
    on_change: Option<Rc<dyn Fn(Option<&HotkeyBinding>, &mut Window, &mut App) + 'static>>,
}

impl HotkeyInput {
    /// Creates an empty `HotkeyInput` ready to record modifier+key shortcuts.
    ///
    /// Defaults to requiring at least one modifier key and allowing clear.
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            id: unique_id("hotkey-input"),
            binding: None,
            placeholder: "点击录制快捷键".into(),
            recording_prompt: "请按下组合键… (Esc 取消)".into(),
            require_modifier: true,
            clearable: true,
            disabled: false,
            recording: false,
            focus_handle: cx.focus_handle().tab_stop(true),
            on_change: None,
        }
    }

    /// Assigns a stable element ID for GPUI state isolation and testing.
    ///
    /// Provide unique IDs when mounting multiple recorders on one page.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = id.into();
        self
    }

    /// Seeds the initial shortcut binding displayed in the input.
    ///
    /// Can also be updated at runtime via [`Self::set_value`].
    pub fn value(mut self, binding: HotkeyBinding) -> Self {
        self.binding = Some(binding);
        self
    }

    /// Sets the placeholder text shown when no shortcut is currently bound.
    ///
    /// Defaults to `"点击录制快捷键"`.
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = text.into();
        self
    }

    /// Controls whether captured shortcuts must include at least one modifier
    /// key (such as `Ctrl`, `Alt`, `Shift`, or `Cmd/Win`).
    pub fn require_modifier(mut self, require: bool) -> Self {
        self.require_modifier = require;
        self
    }

    /// Controls whether a clear button (`×`) and Backspace-to-clear are enabled.
    ///
    /// Enabled by default.
    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    /// Disables pointer and keyboard recording when `true`.
    ///
    /// Removes the control from the Tab focus ring while disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self.recording = false;
        self.focus_handle = self.focus_handle.tab_stop(!disabled);
        self
    }

    /// Registers a callback invoked whenever a new shortcut is committed or
    /// the current shortcut is cleared.
    pub fn on_change(
        mut self,
        callback: impl Fn(Option<&HotkeyBinding>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(callback));
        self
    }

    /// Returns the currently bound shortcut, if any.
    ///
    /// Returns `None` when unbound or cleared.
    pub fn binding(&self) -> Option<&HotkeyBinding> {
        self.binding.as_ref()
    }

    /// Returns whether the control is currently armed and waiting for a keystroke.
    ///
    /// Recording exits automatically once a valid shortcut is captured or Escape is pressed.
    pub fn is_recording(&self) -> bool {
        self.recording
    }

    /// Programmatically updates or clears the current binding without firing `on_change`.
    ///
    /// Also cancels any active recording state.
    pub fn set_value(&mut self, binding: Option<HotkeyBinding>, cx: &mut Context<Self>) {
        self.binding = binding;
        self.recording = false;
        cx.notify();
    }

    fn commit_binding(
        owner: &gpui::WeakEntity<Self>,
        next: Option<HotkeyBinding>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(entity) = owner.upgrade() else {
            return;
        };
        let payload = entity.update(cx, |this, cx| {
            this.recording = false;
            if this.binding == next {
                cx.notify();
                return None;
            }
            this.binding = next.clone();
            cx.notify();
            this.on_change.clone().map(|cb| (cb, next))
        });
        if let Some((cb, binding)) = payload {
            cb(binding.as_ref(), window, cx);
        }
    }

    fn handle_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.disabled {
            return;
        }
        let key = event.keystroke.key.as_str();
        let mods = event.keystroke.modifiers;

        if !self.recording {
            if !mods.modified() && (key == "enter" || key == "space") {
                self.recording = true;
                cx.stop_propagation();
                cx.notify();
            }
            return;
        }

        // Recording mode intercepts all keystrokes except Tab navigation.
        if key == "tab" && !mods.control && !mods.alt && !mods.platform {
            self.recording = false;
            cx.notify();
            return;
        }

        cx.stop_propagation();
        if key == "escape" {
            self.recording = false;
            cx.notify();
            return;
        }

        if self.clearable && !mods.modified() && (key == "backspace" || key == "delete") {
            let owner = cx.weak_entity();
            window.defer(cx, move |window, cx| {
                Self::commit_binding(&owner, None, window, cx);
            });
            return;
        }

        let Some(candidate) = HotkeyBinding::from_keystroke(&event.keystroke) else {
            return;
        };
        if self.require_modifier && !candidate.has_modifier() {
            return;
        }
        let owner = cx.weak_entity();
        window.defer(cx, move |window, cx| {
            Self::commit_binding(&owner, Some(candidate), window, cx);
        });
    }
}

impl Focusable for HotkeyInput {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for HotkeyInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let focus_visible = crate::keyboard_focus_visible(&self.focus_handle, window);
        let disabled = self.disabled;
        let recording = self.recording;
        let owner = cx.weak_entity();
        let clear_owner = owner.clone();

        let border_color = if disabled {
            theme.neutral.border
        } else if recording || focus_visible {
            theme.primary.base
        } else {
            theme.neutral.border
        };
        let bg = if disabled {
            theme.neutral.hover
        } else if recording {
            theme.primary.base.opacity(0.08)
        } else {
            theme.neutral.card
        };

        let mut content = div().flex().flex_row().items_center().gap_1p5().flex_1();
        if recording {
            content = content.child(
                div()
                    .text_size(px(theme.font_size.sm))
                    .text_color(theme.primary.base)
                    .whitespace_nowrap()
                    .child(self.recording_prompt.clone()),
            );
        } else if let Some(binding) = &self.binding {
            for cap in binding.keycaps() {
                content = content.child(
                    div()
                        .px_1p5()
                        .py(px(2.0))
                        .rounded(px(theme.radius.sm))
                        .border_1()
                        .border_color(theme.neutral.border)
                        .bg(theme.neutral.hover)
                        .text_size(px(theme.font_size.xs))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(if disabled {
                            theme.neutral.text_disabled
                        } else {
                            theme.neutral.text_1
                        })
                        .child(cap),
                );
            }
        } else {
            content = content.child(
                div()
                    .text_size(px(theme.font_size.sm))
                    .text_color(theme.neutral.placeholder)
                    .whitespace_nowrap()
                    .child(self.placeholder.clone()),
            );
        }

        let mut root = div()
            .id(self.id.clone())
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::handle_key_down))
            .min_w(px(220.0))
            .h(px(34.0))
            .px_2p5()
            .rounded(px(theme.radius.md))
            .border_1()
            .border_color(border_color)
            .bg(bg)
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap_2()
            .when(!disabled, |s| {
                s.cursor_pointer().on_click(move |event, window, cx| {
                    if matches!(event, gpui::ClickEvent::Mouse(click) if click.up.button == MouseButton::Left)
                    {
                        if let Some(input) = owner.upgrade() {
                            input.update(cx, |this, cx| {
                                window.focus(&this.focus_handle, cx);
                                this.recording = !this.recording;
                                cx.notify();
                            });
                        }
                    }
                })
            })
            .when(disabled, |s| s.cursor_not_allowed())
            .child(content);

        if self.clearable && !disabled && !recording && self.binding.is_some() {
            root = root.child(
                div()
                    .id(SharedString::from(format!("{}-clear", self.id)))
                    .cursor_pointer()
                    .p(px(2.0))
                    .rounded(px(theme.radius.sm))
                    .hover(|s| s.bg(theme.neutral.hover))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(move |event, window, cx| {
                        cx.stop_propagation();
                        if matches!(event, gpui::ClickEvent::Mouse(click) if click.up.button == MouseButton::Left)
                        {
                            Self::commit_binding(&clear_owner, None, window, cx);
                        }
                    })
                    .child(
                        Icon::new(IconName::X)
                            .size(px(13.0))
                            .color(theme.neutral.text_3),
                    ),
            );
        }

        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Modifiers, VisualTestContext};
    use std::cell::RefCell;

    #[test]
    fn hotkey_binding_formats_and_rejects_modifier_only_keystrokes() {
        let binding = HotkeyBinding::new("k").control().shift();
        assert_eq!(binding.display_string(), "Ctrl+Shift+K");
        assert!(binding.has_modifier());

        let modifier_only = Keystroke {
            modifiers: Modifiers::control(),
            key: "control".into(),
            key_char: None,
        };
        assert!(HotkeyBinding::from_keystroke(&modifier_only).is_none());

        let escape = Keystroke {
            modifiers: Modifiers::none(),
            key: "escape".into(),
            key_char: None,
        };
        assert!(HotkeyBinding::from_keystroke(&escape).is_none());
    }

    #[test]
    fn hotkey_input_records_shortcut_cancels_on_escape_and_clears() {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let observed = Rc::new(RefCell::new(Vec::<Option<String>>::new()));
        let observed_cb = observed.clone();
        let handle = app.add_window(|_, cx| {
            HotkeyInput::new(cx)
                .id("test-hotkey")
                .on_change(move |binding, _, _| {
                    observed_cb
                        .borrow_mut()
                        .push(binding.map(HotkeyBinding::display_string));
                })
        });
        let input = handle.root(&mut app).unwrap();
        let focus = input.read_with(&app, |h, cx| h.focus_handle(cx));
        let mut window = VisualTestContext::from_window(handle.into(), &app);

        window.update(|window, cx| {
            window.focus(&focus, cx);
            window.draw(cx);
        });
        // Press Enter to start recording, then Escape to cancel.
        window.simulate_keystrokes("enter");
        input.read_with(&app, |h, _| assert!(h.is_recording()));
        window.simulate_keystrokes("escape");
        input.read_with(&app, |h, _| {
            assert!(!h.is_recording());
            assert!(h.binding().is_none());
        });

        // Arm again and record Ctrl+Shift+P.
        window.simulate_keystrokes("enter");
        window.simulate_keystrokes("ctrl-shift-p");
        window.update(|window, cx| window.draw(cx));
        input.read_with(&app, |h, _| {
            assert!(!h.is_recording());
            assert_eq!(
                h.binding().map(HotkeyBinding::display_string).as_deref(),
                Some("Ctrl+Shift+P")
            );
        });
        assert_eq!(observed.borrow().as_slice(), &[Some("Ctrl+Shift+P".into())]);
        app.quit();
    }
}
