//! A native copy control with brief, local confirmation feedback.

use std::time::Duration;

use gpui::{Context, FocusHandle, Focusable, IntoElement, Render, SharedString, Task, Window};
use liora_icons_lucide::IconName;

use crate::{button::Button, clipboard::write_text_to_clipboard};

const COPIED_DURATION: Duration = Duration::from_secs(2);

#[derive(Default)]
struct CopyFeedback {
    copied: bool,
    generation: u64,
}

impl CopyFeedback {
    fn mark_copied(&mut self) -> u64 {
        self.generation = self.generation.wrapping_add(1);
        self.copied = true;
        self.generation
    }

    fn expire(&mut self, generation: u64) -> bool {
        if self.generation != generation {
            return false;
        }
        self.copied = false;
        true
    }
}

/// A keyboard-accessible copy control. Keep it in an entity so confirmation survives renders.
pub struct CopyButton {
    id: SharedString,
    text: SharedString,
    disabled: bool,
    feedback: CopyFeedback,
    focus_handle: FocusHandle,
    expiration: Option<Task<()>>,
}

impl CopyButton {
    /// Creates a copy control with a stable element ID and the text to copy.
    pub fn new(
        id: impl Into<SharedString>,
        text: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            disabled: false,
            feedback: CopyFeedback::default(),
            focus_handle: cx.focus_handle().tab_stop(true),
            expiration: None,
        }
    }

    /// Disables or enables copying by pointer and keyboard.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self.focus_handle = self.focus_handle.tab_stop(!disabled);
        self
    }

    /// Replaces the text copied by future activations.
    pub fn set_text(&mut self, text: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.text = text.into();
        cx.notify();
    }

    fn copy(&mut self, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        write_text_to_clipboard(cx, self.text.to_string());
        let generation = self.feedback.mark_copied();
        // Replacing the GPUI task cancels an earlier expiration on repeated activation.
        let executor = cx.background_executor().clone();
        self.expiration = Some(cx.spawn(async move |this, cx| {
            executor.timer(COPIED_DURATION).await;
            let _ = this.update(cx, |button, cx| {
                if !button.feedback.expire(generation) {
                    return;
                }
                cx.notify();
            });
        }));
        cx.notify();
    }
}

impl Focusable for CopyButton {
    fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for CopyButton {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Button::new(if self.feedback.copied {
            "Copied"
        } else {
            "Copy"
        })
        .id(self.id.clone())
        .track_focus(&self.focus_handle)
        .small()
        .icon_start(if self.feedback.copied {
            IconName::Check
        } else {
            IconName::Copy
        })
        .disabled(self.disabled)
        .on_click(cx.listener(|button, _, _, cx| button.copy(cx)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::Platform as _;
    use gpui::{
        AppContext, Entity, KeyDownEvent, Keystroke, Modifiers, PlatformInput, TestAppContext,
        VisualTestContext, div, prelude::*,
    };
    use std::error::Error;

    struct CopySurface {
        copy: Entity<CopyButton>,
        disabled: Entity<CopyButton>,
    }

    impl Render for CopySurface {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .gap_4()
                .child(Button::new("Before").id("copy-before"))
                .child(self.copy.clone())
                .child(self.disabled.clone())
                .child(Button::new("After").id("copy-after"))
        }
    }

    fn release(window: &mut VisualTestContext, key: &str) {
        window.update(|window, cx| {
            window.dispatch_event(
                PlatformInput::KeyUp(gpui::KeyUpEvent {
                    keystroke: Keystroke::parse_with_os(key, cx.platform_info().os).unwrap(),
                }),
                cx,
            );
            window.draw(cx);
        });
    }

    fn clipboard(app: &TestAppContext) -> Option<String> {
        app.platform()
            .read_clipboard(gpui::ClipboardKind::Standard)
            .and_then(|item| item.text())
    }

    fn sentinel(app: &TestAppContext) {
        app.platform().write_clipboard(
            gpui::ClipboardKind::Standard,
            gpui::ClipboardItem::new_string("sentinel".into()),
        );
    }

    fn fixture(
        app: &mut TestAppContext,
    ) -> (Entity<CopyButton>, Entity<CopyButton>, VisualTestContext) {
        app.update(crate::init_liora);
        let copy = app.new(|cx| CopyButton::new("copy-enabled", "payload 中文\n🦀", cx));
        let disabled = app.new(|cx| CopyButton::new("copy-disabled", "never", cx).disabled(true));
        let handle = app.add_window(|_, _| CopySurface {
            copy: copy.clone(),
            disabled: disabled.clone(),
        });
        let mut window = VisualTestContext::from_window(handle.into(), app);
        window.update(|window, cx| window.draw(cx));
        (copy, disabled, window)
    }

    #[gpui::test]
    fn public_tab_pointer_and_rerender_share_one_native_owner(app: &mut TestAppContext) {
        let result = check_public_tab_pointer_and_rerender(app);
        assert!(result.is_ok(), "{result:?}");
    }

    fn check_public_tab_pointer_and_rerender(
        app: &mut TestAppContext,
    ) -> Result<(), Box<dyn Error>> {
        let (copy, _, mut window) = fixture(app);
        window.update(|window, cx| {
            window.focus_next(cx);
            window.draw(cx);
        });
        window.simulate_keystrokes("tab");
        window.update(|window, cx| {
            window.draw(cx);
            assert!(
                copy.focus_handle(cx).is_focused(window),
                "Tab must reach the public owner"
            );
        });
        for key in ["enter", "space"] {
            sentinel(app);
            window.simulate_event(crate::gpui_compat::key_down(key));
            let keystroke = Keystroke::parse(key)
                .map_err(|error| format!("invalid {key} keystroke: {error}"))?;
            window.update(|window, cx| {
                window.dispatch_event(
                    PlatformInput::KeyDown(KeyDownEvent {
                        keystroke,
                        is_held: true,
                        prefer_character_input: false,
                    }),
                    cx,
                );
                window.refresh();
                window.draw(cx);
                assert!(copy.focus_handle(cx).is_focused(window));
            });
            assert_eq!(
                clipboard(app).as_deref(),
                Some("sentinel"),
                "down/repeat/rerender must not copy"
            );
            release(&mut window, key);
            assert_eq!(clipboard(app).as_deref(), Some("payload 中文\n🦀"));
            sentinel(app);
            release(&mut window, key);
            assert_eq!(
                clipboard(app).as_deref(),
                Some("sentinel"),
                "duplicate release must not copy"
            );
        }
        window.simulate_keystrokes("tab");
        window.update(|window, cx| window.draw(cx));
        assert!(!window.update(|window, cx| copy.focus_handle(cx).is_focused(window)));
        window.simulate_keystrokes("shift-tab");
        window.update(|window, cx| {
            window.draw(cx);
            assert!(
                copy.focus_handle(cx).is_focused(window),
                "disabled owner is skipped in both directions"
            );
        });
        let center = window
            .debug_bounds("copy-enabled")
            .ok_or("enabled copy button bounds")?
            .center();
        window.simulate_click(center, Modifiers::none());
        assert_eq!(clipboard(app).as_deref(), Some("payload 中文\n🦀"));
        assert!(window.update(|window, cx| copy.focus_handle(cx).is_focused(window)));
        sentinel(app);
        window.simulate_mouse_up(center, gpui::MouseButton::Left, Modifiers::none());
        assert_eq!(
            clipboard(app).as_deref(),
            Some("sentinel"),
            "unmatched pointer release must not copy"
        );
        app.quit();
        Ok(())
    }

    #[gpui::test]
    fn public_focus_blur_modified_and_disabled_activation_are_inert(app: &mut TestAppContext) {
        let result = check_public_focus_blur_modified_and_disabled_activation_are_inert(app);
        assert!(result.is_ok(), "{result:?}");
    }

    fn check_public_focus_blur_modified_and_disabled_activation_are_inert(
        app: &mut TestAppContext,
    ) -> Result<(), &'static str> {
        let (copy, disabled, mut window) = fixture(app);
        for key in ["enter", "space"] {
            window.update(|window, cx| {
                window.focus(&copy.focus_handle(cx), cx);
                window.draw(cx);
            });
            sentinel(app);
            window.simulate_event(crate::gpui_compat::key_down(key));
            assert_eq!(clipboard(app).as_deref(), Some("sentinel"));
            window.update(|window, cx| {
                window.blur(cx);
                window.focus(&copy.focus_handle(cx), cx);
                window.draw(cx);
            });
            release(&mut window, key);
            assert_eq!(
                clipboard(app).as_deref(),
                Some("sentinel"),
                "focus ABA cancels the press"
            );
        }
        for key in ["shift-enter", "ctrl-space", "alt-enter"] {
            window.simulate_event(crate::gpui_compat::key_down(key));
            release(&mut window, key);
            assert_eq!(clipboard(app).as_deref(), Some("sentinel"));
        }
        window.update(|window, cx| {
            window.focus(&disabled.focus_handle(cx), cx);
            window.draw(cx);
        });
        for key in ["enter", "space"] {
            window.simulate_event(crate::gpui_compat::key_down(key));
            release(&mut window, key);
        }
        let center = window
            .debug_bounds("copy-disabled")
            .ok_or("disabled CopyButton bounds are missing after draw")?
            .center();
        window.simulate_click(center, Modifiers::none());
        assert_eq!(clipboard(app).as_deref(), Some("sentinel"));
        app.quit();
        Ok(())
    }

    #[gpui::test]
    fn explicit_reenable_restores_tab_stop_and_keyboard_copy(app: &mut TestAppContext) {
        app.update(crate::init_liora);
        let copy = app.new(|cx| {
            CopyButton::new("copy-reenabled", "re-enabled payload", cx)
                .disabled(true)
                .disabled(false)
        });
        let disabled = app.new(|cx| CopyButton::new("copy-disabled", "never", cx).disabled(true));
        let window_copy = copy.clone();
        let handle = app.add_window(move |_, _| CopySurface {
            copy: window_copy,
            disabled,
        });
        let mut window = VisualTestContext::from_window(handle.into(), app);
        window.update(|window, cx| window.draw(cx));
        window.update(|window, cx| {
            window.focus_next(cx);
            window.draw(cx);
        });
        window.simulate_keystrokes("tab");
        window.update(|window, cx| {
            window.draw(cx);
            assert!(copy.focus_handle(cx).is_focused(window));
        });

        sentinel(app);
        window.simulate_event(crate::gpui_compat::key_down("enter"));
        release(&mut window, "enter");
        assert_eq!(clipboard(app).as_deref(), Some("re-enabled payload"));
        app.quit();
    }

    #[gpui::test]
    fn text_replacement_and_feedback_renewal_settle_after_latest_copy(app: &mut TestAppContext) {
        let result = check_text_replacement_and_feedback_renewal_settle_after_latest_copy(app);
        assert!(result.is_ok(), "{result:?}");
    }

    fn check_text_replacement_and_feedback_renewal_settle_after_latest_copy(
        app: &mut TestAppContext,
    ) -> Result<(), &'static str> {
        let (copy, _, mut window) = fixture(app);
        window.update(|window, cx| {
            window.focus(&copy.focus_handle(cx), cx);
            window.draw(cx);
        });
        let idle_width = window
            .debug_bounds("copy-enabled")
            .ok_or("idle CopyButton bounds are missing after draw")?
            .size
            .width;
        window.simulate_event(crate::gpui_compat::key_down("enter"));
        release(&mut window, "enter");
        app.run_until_parked();
        let copied_width = window
            .debug_bounds("copy-enabled")
            .ok_or("copied CopyButton bounds are missing after Enter")?
            .size
            .width;
        assert!(copied_width > idle_width, "Copied feedback is rendered");
        app.advance_clock(Duration::from_millis(1200));
        app.run_until_parked();
        copy.update(app, |button, cx| button.set_text("replacement", cx));
        assert_eq!(
            clipboard(app).as_deref(),
            Some("payload 中文\n🦀"),
            "set_text does not write"
        );
        window.update(|window, cx| window.draw(cx));
        window.simulate_event(crate::gpui_compat::key_down("space"));
        release(&mut window, "space");
        assert_eq!(clipboard(app).as_deref(), Some("replacement"));
        app.run_until_parked();
        app.advance_clock(Duration::from_millis(1100));
        app.run_until_parked();
        window.update(|window, cx| window.draw(cx));
        assert_eq!(
            window
                .debug_bounds("copy-enabled")
                .ok_or("renewed CopyButton bounds are missing after Space")?
                .size
                .width,
            copied_width,
            "earlier timer cannot clear renewed feedback"
        );
        app.advance_clock(Duration::from_millis(900));
        app.run_until_parked();
        window.update(|window, cx| window.draw(cx));
        assert_eq!(
            window
                .debug_bounds("copy-enabled")
                .ok_or("idle CopyButton bounds are missing after feedback expiry")?
                .size
                .width,
            idle_width
        );
        copy.update(app, |button, cx| button.set_text("", cx));
        window.update(|window, cx| window.draw(cx));
        window.simulate_event(crate::gpui_compat::key_down("enter"));
        release(&mut window, "enter");
        assert!(
            clipboard(app).is_none(),
            "empty text replaces the previous clipboard"
        );
        app.quit();
        Ok(())
    }

    #[test]
    fn repeated_copies_replace_feedback_expiration() {
        let mut state = CopyFeedback::default();
        assert!(!state.copied);
        let first = state.mark_copied();
        let second = state.mark_copied();
        assert!(!state.expire(first));
        assert!(state.copied);
        assert!(state.expire(second));
        assert!(!state.copied);
    }
}
