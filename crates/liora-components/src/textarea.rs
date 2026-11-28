//! Textarea module.
//!
//! This public module implements the Liora multi-line text input component. It keeps the reusable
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
    App, Context, Entity, FocusHandle, Focusable, Render, SharedString, Window, prelude::*, px,
};
use liora_core::{Config, LocalizedText};

/// Fluent native GPUI component for rendering Liora textarea.
pub struct Textarea {
    input: Entity<Input>,
    rows: usize,
    max_length: Option<usize>,
    focus_handle: FocusHandle,
}

impl Textarea {
    /// Creates `Textarea` initialized from the supplied value.
    pub fn new(value: impl Into<SharedString>, cx: &mut Context<Self>) -> Self {
        let value = value.into();
        let rows = 1;
        let input = cx.new(|cx| Input::new(value, cx).min_rows(rows));

        Self {
            input,
            rows,
            max_length: None,
            focus_handle: cx.focus_handle(),
        }
    }

    /// Sets the visible row count for editor-like controls.
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows;
        self
    }

    /// Uses the supplied placeholder text when the value is empty.
    pub fn placeholder(self, p: impl Into<LocalizedText>, cx: &mut Context<Self>) -> Self {
        self.input.update(cx, |input, cx| {
            input.set_placeholder(p, cx);
        });
        self
    }

    /// Toggles the disabled state and suppresses user interaction when enabled.
    pub fn disabled(self, d: bool, cx: &mut Context<Self>) -> Self {
        self.input.update(cx, |input, cx| {
            input.set_disabled(d, cx);
        });
        self
    }

    /// Limits user edits by Unicode scalar count, preserving the initial value.
    /// Edits exceeding the limit are rejected, including paste and marked text.
    pub fn max_length(mut self, max: usize) -> Self {
        self.max_length = Some(max);
        self
    }
}

impl Focusable for Textarea {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for Textarea {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let value = self.input.read(cx).value();
        let len = value.chars().count();
        let rows = self.rows;
        let max_length = self.max_length;

        // Sync editor configuration without replacing its retained state.
        self.input.update(cx, |input, cx| {
            input.set_max_length(max_length);
            if input.min_rows != rows {
                input.set_min_rows(rows, cx);
            }
        });

        gpui::div()
            .flex()
            .flex_col()
            .gap_1()
            .child(self.input.clone())
            .when_some(self.max_length, |this, max| {
                this.child(
                    gpui::div()
                        .flex()
                        .justify_end()
                        .px(px(4.0))
                        .text_size(px(theme.font_size.sm))
                        .text_color(if len > max {
                            theme.danger.base
                        } else {
                            theme.neutral.text_3
                        })
                        .child(format!("{}/{}", len, max)),
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use super::Textarea;
    use crate::Input;
    use gpui::{
        AppContext, ClipboardItem, Context, Entity, EntityInputHandler, Focusable, IntoElement,
        Render, TestAppContext, VisualTestContext,
    };

    struct Surface(Entity<Textarea>);

    impl Render for Surface {
        fn render(&mut self, _: &mut gpui::Window, _: &mut Context<Self>) -> impl IntoElement {
            crate::AppWindowFrame::new("Textarea limit", self.0.clone())
        }
    }

    fn mount(
        value: &str,
        max: Option<usize>,
    ) -> (TestAppContext, Entity<Input>, VisualTestContext) {
        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let textarea = app.new(|cx| {
            let textarea = Textarea::new(value, cx).rows(3);
            match max {
                Some(max) => textarea.max_length(max + 1).max_length(max),
                None => textarea,
            }
        });
        let input = textarea.read_with(&app, |textarea, _| textarea.input.clone());
        let handle = app.add_window(|_, _| Surface(textarea));
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            window.focus(&input.focus_handle(cx), cx);
            window.draw(cx).clear(cx);
        });
        (app, input, window)
    }

    #[test]
    fn max_length_bounds_dispatched_typing_and_paste_by_unicode_scalar() {
        let (app, input, mut window) = mount("", Some(3));
        window.simulate_input("猫🙂e");
        window.simulate_input("\u{301}x");
        window.update(|_, cx| {
            assert_eq!(input.read(cx).value().as_ref(), "猫🙂e");
            assert_eq!(
                input.read(cx).selected_range(),
                "猫🙂e".len().."猫🙂e".len()
            );
        });

        window.simulate_keystrokes("ctrl-a");
        window.update(|_, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string("e\u{301}🙂".into()));
        });
        window.simulate_keystrokes("ctrl-v");
        window.update(|_, cx| {
            assert_eq!(input.read(cx).value().as_ref(), "e\u{301}🙂");
        });

        window.simulate_keystrokes("ctrl-a");
        window.update(|_, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string("猫🙂e\u{301}".into()));
        });
        window.simulate_keystrokes("ctrl-v");
        window.update(|_, cx| {
            assert_eq!(input.read(cx).value().as_ref(), "e\u{301}🙂");
            assert_eq!(input.read(cx).selected_range(), 0.."e\u{301}🙂".len());
        });
        window.simulate_input("猫");
        window.simulate_keystrokes("enter");
        window.simulate_input("🙂x");
        window.update(|_, cx| {
            assert_eq!(input.read(cx).value().as_ref(), "猫\n🙂");
        });
        app.quit();
    }

    #[test]
    fn max_length_preserves_marked_utf16_selection_on_rejection_and_commit() {
        let (app, input, mut window) = mount("A猫Z", Some(4));
        window.update(|window, cx| {
            input.update(cx, |input, cx| {
                input.replace_and_mark_text_in_range(Some(1..2), "🙂e", Some(0..2), window, cx);
                assert_eq!(input.value().as_ref(), "A🙂eZ");
                assert_eq!(input.selected_range(), 1..5);
                assert_eq!(input.marked_text_range(window, cx), Some(1..4));

                input.replace_and_mark_text_in_range(None, "🙂e\u{301}", None, window, cx);
                assert_eq!(input.value().as_ref(), "A🙂eZ");
                assert_eq!(input.selected_range(), 1..5);
                assert_eq!(input.marked_text_range(window, cx), Some(1..4));

                input.replace_text_in_range(None, "漢", window, cx);
                assert_eq!(input.value().as_ref(), "A漢Z");
                assert_eq!(input.selected_range(), 4..4);
                assert_eq!(input.marked_text_range(window, cx), None);
            });
        });
        app.quit();
    }

    #[test]
    fn max_length_keeps_initial_value_and_zero_and_unlimited_semantics() {
        for (value, max, expected) in [
            ("", Some(0), ""),
            ("猫🙂", Some(1), "猫🙂"),
            ("", None, "猫🙂e\u{301}"),
        ] {
            let (app, input, mut window) = mount(value, max);
            window.simulate_input("猫🙂e\u{301}");
            window.update(|_, cx| assert_eq!(input.read(cx).value().as_ref(), expected));
            app.quit();
        }
    }
}
