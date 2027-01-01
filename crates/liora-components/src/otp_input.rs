//! Otp Input module.
//!
//! This public module implements the Liora one-time-passcode input component. It keeps the reusable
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

use crate::Input;
use gpui::{
    App, Context, Entity, FocusHandle, Focusable, Hsla, IntoElement, MouseButton, Pixels, Render,
    SharedString, Task, Window, div, prelude::*, px,
};
use liora_core::Config;
use std::{ops::Range, time::Duration};

type OtpInputChangeCallback = Box<dyn Fn(SharedString, &mut Context<OtpInput>) + 'static>;

/// Visual state for one-time-passcode cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OtpInputStatus {
    /// Neutral/default state.
    Default,
    /// Success/verified state.
    Success,
    /// Warning state.
    Warning,
    /// Error/invalid state.
    Error,
}

/// Fluent native GPUI component for rendering and editing OTP/PIN entry cells.
pub struct OtpInput {
    input: Entity<Input>,
    // Compare committed codes after filtering separators and excess characters.
    last_value: SharedString,
    length: usize,
    gap: Pixels,
    cell_size: Pixels,
    masked: bool,
    disabled: bool,
    status: OtpInputStatus,
    on_change: Option<OtpInputChangeCallback>,
    cursor_visible: bool,
    blink_task: Option<Task<()>>,
}

impl OtpInput {
    /// Creates `OtpInput` with a six-cell default length.
    pub fn new(value: impl Into<SharedString>, cx: &mut Context<Self>) -> Self {
        let length = 6;
        let value = normalize_otp_value(value.into().as_ref(), length);
        let owner = cx.entity().downgrade();
        Self {
            last_value: value.clone(),
            input: cx.new(move |cx| {
                Input::new(value, cx)
                    .width(px(1.0))
                    .on_change(move |_, cx| {
                        let owner = owner.clone();
                        // Read text and selection together after the editor borrow ends.
                        // A later edit in this cycle may already have moved the caret.
                        cx.defer(move |cx| {
                            let _ = owner.update(cx, |otp, cx| otp.handle_input_change(cx));
                        });
                    })
            }),
            length,
            gap: px(8.0),
            cell_size: px(40.0),
            masked: false,
            disabled: false,
            status: OtpInputStatus::Default,
            on_change: None,
            cursor_visible: true,
            blink_task: None,
        }
    }

    /// Creates a GPUI entity that owns this component state across render passes.
    pub fn entity(value: impl Into<SharedString>, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| Self::new(value, cx))
    }

    /// Sets the number of rendered OTP cells.
    pub fn length(mut self, length: usize, cx: &mut Context<Self>) -> Self {
        let length = length.clamp(1, 12);
        self.length = length;
        self.sync_input_constraints(cx);
        self.last_value = self.value(cx);
        self
    }

    /// Sets spacing between cells.
    pub fn gap(mut self, gap: impl Into<Pixels>) -> Self {
        self.gap = gap.into().max(px(0.0));
        self
    }

    /// Sets square cell size.
    pub fn cell_size(mut self, size: impl Into<Pixels>) -> Self {
        self.cell_size = size.into().max(px(28.0));
        self
    }

    /// Masks filled cells with a bullet and prevents copying the selected PIN.
    pub fn masked(mut self, masked: bool) -> Self {
        self.masked = masked;
        self
    }

    /// Toggles disabled visual state and suppresses editing when enabled.
    pub fn disabled(mut self, disabled: bool, cx: &mut Context<Self>) -> Self {
        self.disabled = disabled;
        self.sync_input_constraints(cx);
        self
    }

    /// Applies success status styling.
    pub fn success(mut self) -> Self {
        self.status = OtpInputStatus::Success;
        self
    }

    /// Applies warning status styling.
    pub fn warning(mut self) -> Self {
        self.status = OtpInputStatus::Warning;
        self
    }

    /// Applies error status styling.
    pub fn error(mut self) -> Self {
        self.status = OtpInputStatus::Error;
        self
    }

    /// Registers a callback that runs when the normalized OTP value changes.
    /// Defer updates to this same OTP entity until GPUI releases its current borrow.
    pub fn on_change(mut self, cb: impl Fn(SharedString, &mut Context<Self>) + 'static) -> Self {
        self.on_change = Some(Box::new(cb));
        self
    }

    /// Updates the current change callback while preserving component identity.
    pub fn set_on_change(
        &mut self,
        cb: impl Fn(SharedString, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        self.on_change = Some(Box::new(cb));
        cx.notify();
    }

    /// Returns the current normalized value.
    pub fn value(&self, cx: &App) -> SharedString {
        self.input.read(cx).value()
    }

    /// Returns normalized OTP characters up to the configured length.
    pub fn cells(&self, cx: &App) -> Vec<Option<char>> {
        otp_cells(self.value(cx).as_ref(), self.length)
    }

    /// Returns the current caret/selection range in byte offsets.
    pub fn selected_range(&self, cx: &App) -> Range<usize> {
        self.input.read(cx).selected_range()
    }

    /// Sets the focused cell/caret position. Filled cells are selected so the next typed
    /// character replaces that cell instead of shifting the remaining code.
    pub fn set_active_index(&mut self, index: usize, cx: &mut Context<Self>) {
        let range = self.byte_range_for_index(index, cx);
        cx.update_entity(&self.input, |input, cx| {
            input.set_selection(range, cx);
        });
        self.reset_blink(cx);
        cx.notify();
    }

    fn byte_range_for_index(&self, index: usize, cx: &App) -> Range<usize> {
        let value = self.input.read(cx).value();
        let char_index = index.min(self.length);
        let start = value
            .char_indices()
            .nth(char_index)
            .map(|(offset, _)| offset)
            .unwrap_or(value.len());
        let end = value[start..]
            .chars()
            .next()
            .map(|ch| start + ch.len_utf8())
            .unwrap_or(start);
        start..end
    }

    fn sync_input_constraints(&mut self, cx: &mut Context<Self>) {
        let length = self.length;
        let disabled = self.disabled;
        let masked = self.masked;
        cx.update_entity(&self.input, |input, cx| {
            let normalized = normalize_otp_value(input.value().as_ref(), length);
            input.set_value(normalized, cx);
            input.set_disabled(disabled, cx);
            input.set_password_mode(masked, cx);
        });
    }

    fn handle_input_change(&mut self, cx: &mut Context<Self>) {
        let raw = self.value(cx);
        let normalized = normalize_otp_value(raw.as_ref(), self.length);
        if normalized != raw {
            cx.update_entity(&self.input, |input, cx| {
                // Rewriting the editor moves its caret to the end. Map both byte
                // offsets through the same filter so Backspace edits the pasted cell.
                let selection = input.selected_range();
                let offset = |end| normalize_otp_value(&raw[..end], self.length).len();
                let range = offset(selection.start)..offset(selection.end);
                input.set_value(normalized.clone(), cx);
                input.set_selection(range, cx);
            });
        }

        if self.last_value != normalized {
            self.last_value = normalized.clone();
            if let Some(on_change) = &self.on_change {
                on_change(normalized, cx);
            }
        }

        self.reset_blink(cx);
        cx.notify();
    }

    fn start_blink(&mut self, cx: &mut Context<Self>) {
        self.cursor_visible = true;
        let executor = cx.background_executor().clone();
        self.blink_task = Some(cx.spawn(async move |this, cx| {
            loop {
                executor.timer(Duration::from_millis(500)).await;
                let result = this.update(cx, |otp, cx| {
                    otp.cursor_visible = !otp.cursor_visible;
                    cx.notify();
                });
                if result.is_err() {
                    break;
                }
            }
        }));
    }

    fn reset_blink(&mut self, cx: &mut Context<Self>) {
        self.cursor_visible = true;
        if self.blink_task.is_none() {
            self.start_blink(cx);
        } else {
            cx.notify();
        }
    }

    fn status_color(&self, theme: &liora_theme::Theme) -> Hsla {
        match self.status {
            OtpInputStatus::Default => theme.neutral.border,
            OtpInputStatus::Success => theme.success.base,
            OtpInputStatus::Warning => theme.warning.base,
            OtpInputStatus::Error => theme.danger.base,
        }
    }
}

impl Focusable for OtpInput {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.input.read(cx).focus_handle(cx)
    }
}

impl Render for OtpInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let focused = self.focus_handle(cx).is_focused(window);
        if focused && self.blink_task.is_none() {
            self.start_blink(cx);
        } else if !focused && self.blink_task.is_some() {
            self.blink_task = None;
        }
        let value = self.input.read(cx).value();
        let selected_range = self.input.read(cx).selected_range();
        let active_offset = if selected_range.is_empty() {
            selected_range.end
        } else {
            selected_range.start
        };
        let active_index = byte_offset_to_cell_index(value.as_ref(), active_offset, self.length);
        let cells = otp_cells(value.as_ref(), self.length);
        let status_color = self.status_color(&theme);
        let focus_bg = theme.primary.light_9;
        let focus_caret_color = theme.primary.base.opacity(0.85);
        let disabled = self.disabled;
        let masked = self.masked;
        let cell_size = self.cell_size;
        let cursor_visible = self.cursor_visible;

        cx.update_entity(&self.input, |input, cx| {
            input.set_disabled(disabled, cx);
            input.set_password_mode(masked, cx);
        });

        let input = self.input.clone();

        let hidden_input = div()
            .absolute()
            .w(px(1.0))
            .h(px(1.0))
            .opacity(0.0)
            .child(input);

        div()
            .relative()
            .flex()
            .items_center()
            .gap(self.gap)
            .child(hidden_input)
            .children(cells.into_iter().enumerate().map(move |(index, value)| {
                let active = focused && active_index == index;
                let border_color = if disabled {
                    theme.neutral.border.opacity(0.5)
                } else if active || self.status != OtpInputStatus::Default {
                    status_color
                } else {
                    theme.neutral.border
                };
                let text = value.map(|ch| if masked { '•' } else { ch });
                let input = self.input.clone();
                let host = cx.entity().clone();
                let display_text = text.map(|ch| ch.to_string());

                let cell = div()
                    .w(cell_size)
                    .h(cell_size)
                    .rounded_md()
                    .border_1()
                    .border_color(border_color)
                    .bg(if disabled {
                        theme.neutral.hover
                    } else if active {
                        focus_bg
                    } else {
                        theme.neutral.card
                    })
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_lg()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(if disabled {
                        theme.neutral.text_disabled
                    } else {
                        theme.neutral.text_1
                    })
                    .when(!disabled, |s| {
                        s.cursor_text()
                            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                window.focus(&input.read(cx).focus_handle(cx), cx);
                                host.update(cx, |host, cx| {
                                    host.set_active_index(index, cx);
                                });
                                cx.stop_propagation();
                            })
                    })
                    .when(active, |s| s.shadow_sm());

                if let Some(text) = display_text {
                    cell.child(text)
                } else if active && cursor_visible {
                    cell.child(
                        div()
                            .w(px(2.0))
                            .h(cell_size * 0.48)
                            .rounded_full()
                            .bg(focus_caret_color),
                    )
                } else {
                    cell.child("·")
                }
            }))
    }
}

/// Normalizes an OTP string into fixed-length display cells.
pub fn otp_cells(value: &str, length: usize) -> Vec<Option<char>> {
    let mut chars = value.chars().filter(|ch| !ch.is_whitespace());
    (0..length.clamp(1, 12)).map(|_| chars.next()).collect()
}

/// Keeps only non-whitespace characters and caps the value to the configured OTP length.
pub fn normalize_otp_value(value: &str, length: usize) -> SharedString {
    SharedString::from(
        value
            .chars()
            .filter(|ch| !ch.is_whitespace())
            .take(length.clamp(1, 12))
            .collect::<String>(),
    )
}

/// Returns whether an edited candidate value can be accepted by the OTP input.
pub fn otp_candidate_is_valid(value: &str, length: usize) -> bool {
    value.chars().filter(|ch| !ch.is_whitespace()).count() <= length.clamp(1, 12)
}

fn byte_offset_to_cell_index(value: &str, offset: usize, length: usize) -> usize {
    let offset = offset.min(value.len());
    let mut count = 0;
    for (byte_offset, _) in value.char_indices() {
        if byte_offset >= offset {
            break;
        }
        count += 1;
    }
    count.min(length.saturating_sub(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_non_bmp_cell_replacement_preserves_suffix_focus_and_callback() {
        use gpui::{TestAppContext, VisualTestContext};
        use std::{cell::RefCell, rc::Rc};

        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let changes = Rc::new(RefCell::new(Vec::new()));
        let observed = changes.clone();
        let handle = app.add_window(|_, cx| {
            OtpInput::new("A\u{1D11E}B", cx)
                .length(3, cx)
                .on_change(move |value, _| observed.borrow_mut().push(value))
        });
        let otp = handle.root(&mut app).unwrap();
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            otp.update(cx, |otp, cx| {
                otp.set_active_index(1, cx);
                window.focus(&otp.focus_handle(cx), cx);
            });
            window.draw(cx);
            assert!(otp.focus_handle(cx).is_focused(window));
            assert_eq!(otp.read(cx).value(cx).as_ref(), "A\u{1D11E}B");
            assert_eq!(otp.read(cx).selected_range(cx), 1..5);
        });
        assert!(changes.borrow().is_empty());

        window.simulate_input("7");
        window.update(|window, cx| {
            assert!(otp.focus_handle(cx).is_focused(window));
            assert_eq!(otp.read(cx).value(cx).as_ref(), "A7B");
            assert_eq!(otp.read(cx).selected_range(cx), 2..2);
        });
        assert_eq!(changes.borrow().as_slice(), [SharedString::from("A7B")]);
        app.quit();
    }

    fn assert_copy_policy(masked: bool, unmask: bool, disabled: bool) {
        use gpui::{ClipboardItem, TestAppContext, VisualTestContext};

        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let handle = app.add_window(|_, cx| {
            let otp = OtpInput::new("1234", cx)
                .masked(masked)
                .masked(masked && !unmask);
            if disabled {
                otp.disabled(true, cx)
            } else {
                otp
            }
        });
        let otp = handle.root(&mut app).unwrap();
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            otp.update(cx, |otp, cx| {
                otp.input
                    .update(cx, |input, cx| input.set_selection(0..4, cx));
                window.focus(&otp.focus_handle(cx), cx);
            });
            window.draw(cx);
            cx.write_clipboard(
                gpui::ClipboardKind::Standard,
                ClipboardItem::new_string("sentinel".into()),
            );
        });
        window.simulate_keystrokes("ctrl-c");
        window.update(|_, cx| {
            assert_eq!(
                cx.read_clipboard(gpui::ClipboardKind::Standard)
                    .and_then(|item| item.text())
                    .as_deref(),
                Some(if disabled || (masked && !unmask) {
                    "sentinel"
                } else {
                    "1234"
                })
            );
            assert_eq!(otp.read(cx).value(cx).as_ref(), "1234");
            assert_eq!(otp.read(cx).selected_range(cx), 0..4);
        });
        if disabled {
            window.simulate_keystrokes("backspace");
            window.simulate_keystrokes("ctrl-v");
            window.simulate_input("9");
            window.update(|_, cx| assert_eq!(otp.read(cx).value(cx).as_ref(), "1234"));
        }
        app.quit();
    }

    #[test]
    fn masked_selected_copy_preserves_clipboard() {
        assert_copy_policy(true, false, false);
    }

    #[test]
    fn unmasked_selected_copy_copies_value() {
        assert_copy_policy(false, false, false);
    }

    #[test]
    fn final_unmasked_builder_allows_selected_copy() {
        assert_copy_policy(true, true, false);
    }

    #[test]
    fn disabled_suppresses_selected_copy_and_edit() {
        assert_copy_policy(false, false, true);
    }

    #[test]
    fn public_active_cell_replaces_unicode_and_emits_normalized_changes()
    -> Result<(), Box<dyn std::error::Error>> {
        use std::{cell::RefCell, rc::Rc};

        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let calls = Rc::new(RefCell::new(Vec::new()));
        let recorded = calls.clone();
        let handle = app.add_window(move |_, cx| {
            OtpInput::new("Aé7", cx)
                .length(4, cx)
                .on_change(move |value, _| recorded.borrow_mut().push(value))
        });
        let otp = handle.root(&mut app)?;
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            window.draw(cx);
            otp.update(cx, |otp, cx| otp.set_active_index(1, cx));
            window.focus(&otp.focus_handle(cx), cx);
            assert_eq!(otp.read(cx).selected_range(cx), 1..3);
        });
        window.simulate_input("9");
        window.update(|window, cx| {
            window.draw(cx);
            assert_eq!(otp.read(cx).value(cx).as_ref(), "A97");
            assert_eq!(
                otp.read(cx).cells(cx),
                vec![Some('A'), Some('9'), Some('7'), None]
            );
        });
        window.update(|_, cx| {
            cx.write_clipboard(
                gpui::ClipboardKind::Standard,
                gpui::ClipboardItem::new_string("1 2 3 4 5".into()),
            );
        });
        window.simulate_keystrokes("ctrl-a");
        window.simulate_keystrokes("ctrl-v");
        window.update(|window, cx| {
            window.draw(cx);
            assert_eq!(otp.read(cx).value(cx).as_ref(), "1234");
        });
        // A repeated formatted paste and excess input keep the same complete code.
        window.simulate_keystrokes("ctrl-a ctrl-v");
        window.simulate_input("5");
        assert_eq!(
            *calls.borrow(),
            vec![SharedString::from("A97"), "1234".into()]
        );
        app.quit();
        Ok(())
    }

    #[test]
    fn formatted_middle_paste_preserves_the_utf8_backspace_position()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let handle = app.add_window(|_, cx| OtpInput::new("1A34", cx).length(4, cx));
        let otp = handle.root(&mut app)?;
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            window.draw(cx);
            otp.update(cx, |otp, cx| otp.set_active_index(1, cx));
            window.focus(&otp.focus_handle(cx), cx);
            cx.write_clipboard(
                gpui::ClipboardKind::Standard,
                gpui::ClipboardItem::new_string(" é ".into()),
            );
        });
        window.simulate_keystrokes("ctrl-v");
        window.update(|_, cx| {
            assert_eq!(otp.read(cx).value(cx).as_ref(), "1é34");
            // The editor uses byte offsets even though each cell holds one scalar.
            assert_eq!(otp.read(cx).selected_range(cx), 3..3);
        });
        window.simulate_keystrokes("backspace");
        window.update(|_, cx| {
            assert_eq!(otp.read(cx).value(cx).as_ref(), "134");
            assert_eq!(otp.read(cx).selected_range(cx), 1..1);
        });
        app.quit();
        Ok(())
    }

    #[test]
    fn otp_cells_trim_whitespace_and_cap_length() {
        assert_eq!(
            otp_cells("1 2 3", 4),
            vec![Some('1'), Some('2'), Some('3'), None]
        );
        assert_eq!(otp_cells("1234567890123", 20).len(), 12);
    }

    #[test]
    fn otp_candidate_validation_accepts_paste_up_to_length() {
        assert!(otp_candidate_is_valid("12 34", 4));
        assert!(!otp_candidate_is_valid("12345", 4));
    }

    #[test]
    fn otp_normalization_filters_spaces_and_caps_length() {
        assert_eq!(normalize_otp_value("1 2 3 4 5", 4).as_ref(), "1234");
    }

    #[test]
    fn byte_offsets_map_to_cell_indices() {
        assert_eq!(byte_offset_to_cell_index("1234", 0, 4), 0);
        assert_eq!(byte_offset_to_cell_index("1234", 2, 4), 2);
        assert_eq!(byte_offset_to_cell_index("1234", 4, 4), 3);
    }
}
