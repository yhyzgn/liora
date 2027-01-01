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
}

impl Textarea {
    /// Creates `Textarea` initialized from the supplied value.
    pub fn new(value: impl Into<SharedString>, cx: &mut Context<Self>) -> Self {
        let value = value.into();
        let rows = 1;
        let input = cx.new(|cx| Input::new(value, cx).min_rows(rows).soft_wrap(true));

        Self {
            input,
            rows,
            max_length: None,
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

    /// Returns the current edited text for saving or submission.
    pub fn value(&self, cx: &App) -> SharedString {
        self.input.read(cx).value()
    }

    /// Limits user edits by Unicode scalar count, preserving the initial value.
    /// Edits exceeding the limit are rejected, including paste and marked text.
    pub fn max_length(mut self, max: usize) -> Self {
        self.max_length = Some(max);
        self
    }
}

impl Focusable for Textarea {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.input.read(cx).focus_handle(cx)
    }
}

impl Render for Textarea {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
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
                let value = self.input.read(cx).value();
                let len = value.chars().count();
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
    use std::{cell::RefCell, rc::Rc};

    use super::Textarea;
    use gpui::{
        AppContext, ClipboardItem, Context, Entity, EntityInputHandler, FocusHandle, Focusable,
        IntoElement, ParentElement, Render, SharedString, Styled, TestAppContext,
        VisualTestContext,
    };

    struct Surface {
        textarea: Entity<Textarea>,
        saved: Rc<RefCell<Vec<SharedString>>>,
    }

    impl Render for Surface {
        fn render(&mut self, _: &mut gpui::Window, _: &mut Context<Self>) -> impl IntoElement {
            let textarea = self.textarea.clone();
            let saved = self.saved.clone();
            crate::AppWindowFrame::new(
                "Textarea",
                gpui::div()
                    .flex()
                    .flex_col()
                    .child(self.textarea.clone())
                    .child(crate::Button::new("Save").id("textarea-save").on_click(
                        move |_, _, cx| saved.borrow_mut().push(textarea.read(cx).value(cx)),
                    )),
            )
        }
    }

    fn mount(
        value: &str,
        max: Option<usize>,
    ) -> (
        TestAppContext,
        Entity<Textarea>,
        VisualTestContext,
        Rc<RefCell<Vec<SharedString>>>,
    ) {
        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let textarea = app.new(|cx| {
            let textarea = Textarea::new(value, cx).rows(3);
            match max {
                Some(max) => textarea.max_length(max + 1).max_length(max),
                None => textarea,
            }
        });
        let saved = Rc::new(RefCell::new(Vec::new()));
        let handle = app.add_window(|_, _| Surface {
            textarea: textarea.clone(),
            saved: saved.clone(),
        });
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            window.focus(&textarea.focus_handle(cx), cx);
            window.draw(cx);
        });
        (app, textarea, window, saved)
    }

    #[test]
    fn home_end_selection_preserves_neighboring_lines_through_public_dispatch() {
        for (initial, keys, expected) in [
            ("ab\ncd", "right right right right shift-home", "ab\nXd"),
            ("ab\ncd", "right shift-end", "aX\ncd"),
            (
                "猫🙂\ne\u{301}Z",
                "right right right right right shift-home",
                "猫🙂\nXZ",
            ),
            ("猫🙂\ne\u{301}Z", "right shift-end", "猫X\ne\u{301}Z"),
            ("ab\n\ncd", "right right right shift-home", "ab\nX\ncd"),
            (
                "ab\ncd\n",
                "right right right right right right shift-home",
                "ab\ncd\nX",
            ),
            ("ab\ncd", "right right right right home", "ab\nXcd"),
            ("ab\ncd", "right end", "abX\ncd"),
            ("ab\r\ncd", "right end", "abX\r\ncd"),
            ("ab\r\ncd", "right shift-end", "aX\r\ncd"),
            (
                "ab\r\ncd",
                "right right right right right shift-home",
                "ab\r\nXd",
            ),
            ("ab\r\ncd", "right shift-end shift-home", "Xb\r\ncd"),
            (
                "ab\ncd",
                "right right right right shift-home shift-end",
                "ab\ncX",
            ),
            ("猫🙂Z", "right right shift-home", "XZ"),
            ("猫🙂Z", "right shift-end", "猫X"),
            ("", "home end shift-home shift-end", "X"),
        ] {
            let (app, textarea, mut window, _) = mount(initial, None);
            window.simulate_keystrokes(keys);
            window.simulate_input("X");
            let actual = textarea.read_with(&app, |textarea, cx| textarea.value(cx));
            app.quit();
            assert_eq!(actual.as_ref(), expected, "{initial:?} with {keys}");
        }
    }

    #[test]
    fn long_line_end_candidate_bounds_stay_inside_a_narrow_window()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let textarea = app.new(|cx| Textarea::new("", cx).rows(3));
        let handle = app.open_window(gpui::size(gpui::px(240.), gpui::px(900.)), |_, _| Surface {
            textarea: textarea.clone(),
            saved: Rc::new(RefCell::new(Vec::new())),
        });
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.focus(&textarea.focus_handle(cx), cx));
        let text = format!("{}TAIL", "word ".repeat(48));
        window.simulate_input(&text);
        let candidate = window.update(|window, cx| {
            window.draw(cx);
            let input = textarea.read(cx).input.clone();
            let viewport = gpui::Bounds::new(gpui::Point::default(), window.viewport_size());
            input.update(cx, |input, cx| {
                let end = text.encode_utf16().count();
                let candidate = input.bounds_for_range(end..end, viewport, window, cx);
                (candidate, viewport)
            })
        });
        let actual = textarea.read_with(&app, |textarea, cx| textarea.value(cx));
        app.quit();
        assert_eq!(actual.as_ref(), text);
        let (candidate, viewport) = candidate;
        let candidate = candidate.ok_or("long-line end candidate bounds missing")?;
        assert!(candidate.left() >= viewport.left());
        assert!(
            candidate.right() <= viewport.right(),
            "{candidate:?} outside {viewport:?}"
        );
        assert!(candidate.top() >= viewport.top());
        assert!(candidate.bottom() <= viewport.bottom());
        Ok(())
    }

    #[test]
    fn wrapped_vertical_dispatch_preserves_visual_column_and_value() {
        let (app, textarea, mut window, _) = mount("", None);
        let input = textarea.read_with(&app, |textarea, _| textarea.input.clone());
        let text = "0123456789 ".repeat(48);
        window.simulate_input(&text);

        let caret_bounds = |window: &mut VisualTestContext| {
            window.update(|window, cx| {
                window.draw(cx);
                let viewport = gpui::Bounds::new(gpui::Point::default(), window.viewport_size());
                input.update(cx, |input, cx| {
                    let offset = input.selected_range().start;
                    (
                        offset,
                        input.bounds_for_range(offset..offset, viewport, window, cx),
                    )
                })
            })
        };

        window.simulate_keystrokes("home");
        let (start_offset, start_bounds) = caret_bounds(&mut window);
        window.simulate_keystrokes("down");
        let (next_offset, next_bounds) = caret_bounds(&mut window);
        assert_eq!(start_offset, 0);
        assert!(
            next_offset > start_offset,
            "Down did not enter the next wrapped row"
        );
        let start_bounds = start_bounds.expect("wrapped start caret bounds missing");
        let next_bounds = next_bounds.expect("wrapped next-row caret bounds missing");
        assert!(
            next_bounds.top() > start_bounds.top(),
            "Down kept the caret on the same visual row: {start_bounds:?} -> {next_bounds:?}"
        );

        window.simulate_keystrokes("up");
        let (returned_offset, returned_bounds) = caret_bounds(&mut window);
        assert_eq!(returned_offset, start_offset);
        assert_eq!(returned_bounds, Some(start_bounds));
        assert_eq!(
            textarea
                .read_with(&app, |textarea, cx| textarea.value(cx))
                .as_ref(),
            text
        );
        app.quit();
    }

    #[test]
    fn rejected_deletion_preserves_anchor_for_following_dispatched_replacement() {
        for (initial, deletion, selection, expected) in [
            ("abcd", "end backspace", "shift-home", "X"),
            ("abcd", "home delete", "right shift-end", "aX"),
            ("猫🙂ab", "end backspace", "shift-home", "X"),
            ("猫🙂ab", "home delete", "right shift-end", "猫X"),
        ] {
            let (app, textarea, mut window, _) = mount(initial, Some(2));
            window.simulate_keystrokes(deletion);
            let rejected = textarea.read_with(&app, |textarea, cx| textarea.value(cx));
            window.simulate_keystrokes(selection);
            window.simulate_input("X");
            let actual = textarea.read_with(&app, |textarea, cx| textarea.value(cx));
            app.quit();
            assert_eq!(rejected.as_ref(), initial);
            assert_eq!(actual.as_ref(), expected, "{initial:?} after {deletion}");
        }
    }

    #[test]
    fn max_length_bounds_dispatched_typing_and_paste_by_unicode_scalar() {
        let (app, textarea, mut window, _) = mount("", Some(3));
        let input = textarea.read_with(&app, |textarea, _| textarea.input.clone());
        window.simulate_input("猫🙂e");
        window.simulate_input("\u{301}x");
        window.update(|_, cx| {
            assert_eq!(textarea.read(cx).value(cx).as_ref(), "猫🙂e");
            assert_eq!(
                input.read(cx).selected_range(),
                "猫🙂e".len().."猫🙂e".len()
            );
        });

        window.simulate_keystrokes("ctrl-a");
        window.update(|_, cx| {
            cx.write_clipboard(
                gpui::ClipboardKind::Standard,
                ClipboardItem::new_string("e\u{301}🙂".into()),
            );
        });
        window.simulate_keystrokes("ctrl-v");
        window.update(|_, cx| {
            assert_eq!(textarea.read(cx).value(cx).as_ref(), "e\u{301}🙂");
        });

        window.simulate_keystrokes("ctrl-a");
        window.update(|_, cx| {
            cx.write_clipboard(
                gpui::ClipboardKind::Standard,
                ClipboardItem::new_string("猫🙂e\u{301}".into()),
            );
        });
        window.simulate_keystrokes("ctrl-v");
        window.update(|_, cx| {
            assert_eq!(textarea.read(cx).value(cx).as_ref(), "e\u{301}🙂");
            assert_eq!(input.read(cx).selected_range(), 0.."e\u{301}🙂".len());
        });
        window.simulate_input("猫");
        window.simulate_keystrokes("enter");
        window.simulate_input("🙂x");
        window.update(|_, cx| {
            assert_eq!(textarea.read(cx).value(cx).as_ref(), "猫\n🙂");
        });
        app.quit();
    }

    fn assert_empty_edit_preserves_mark(
        edit: impl FnOnce(&Entity<crate::Input>, &mut VisualTestContext),
    ) {
        let (app, textarea, mut window, _) = mount("A猫Z", None);
        let input = textarea.read_with(&app, |textarea, _| textarea.input.clone());
        let changes = Rc::new(std::cell::Cell::new(0));
        window.update(|window, cx| {
            input.update(cx, |input, cx| {
                input.replace_and_mark_text_in_range(Some(1..2), "🙂", None, window, cx);
                let changes = changes.clone();
                input.set_on_change(move |_, _| changes.set(changes.get() + 1));
            });
        });
        edit(&input, &mut window);
        window.update(|window, cx| {
            input.update(cx, |input, cx| {
                assert_eq!(input.value().as_ref(), "A🙂Z");
                assert_eq!(input.marked_text_range(window, cx), Some(1..3));
                assert_eq!(input.selected_range(), 5..5);
            });
        });
        assert_eq!(changes.get(), 0);
        window.simulate_input("X");
        assert_eq!(
            textarea.read_with(&app, |t, cx| t.value(cx)).as_ref(),
            "AXZ"
        );
        assert_eq!(changes.get(), 1);
        app.quit();
    }

    #[test]
    fn empty_insert_preserves_mark() {
        assert_empty_edit_preserves_mark(|input, window| {
            window.update(|_, cx| input.update(cx, |input, cx| input.insert_text("", cx)));
        });
    }

    #[test]
    fn empty_clipboard_preserves_mark() {
        assert_empty_edit_preserves_mark(|_, window| {
            window.update(|_, cx| {
                cx.write_clipboard(
                    gpui::ClipboardKind::Standard,
                    ClipboardItem::new_string(String::new()),
                )
            });
            window.simulate_keystrokes("ctrl-v");
        });
    }

    #[test]
    fn empty_outdent_preserves_mark() {
        assert_empty_edit_preserves_mark(|input, window| {
            window.update(|_, cx| input.update(cx, |input, cx| input.outdent_selection("", cx)));
        });
    }

    #[test]
    fn empty_insert_deletes_selected_preedit() {
        let (app, textarea, mut window, _) = mount("A猫Z", None);
        let input = textarea.read_with(&app, |textarea, _| textarea.input.clone());
        window.update(|window, cx| {
            input.update(cx, |input, cx| {
                input.replace_and_mark_text_in_range(Some(1..2), "🙂", Some(0..2), window, cx);
                input.insert_text("", cx);
                assert_eq!(input.value().as_ref(), "AZ");
                assert_eq!(input.marked_text_range(window, cx), None);
                assert_eq!(input.selected_range(), 1..1);
            });
        });
        app.quit();
    }

    #[test]
    fn outdent_clamps_both_selection_ends_to_their_line_starts() {
        let (app, textarea, mut window, _) = mount("猫\n    🙂\n    Z", None);
        let input = textarea.read_with(&app, |textarea, _| textarea.input.clone());
        let changes = Rc::new(std::cell::Cell::new(0));
        window.update(|window, cx| {
            input.update(cx, |input, cx| {
                let changes = changes.clone();
                input.set_on_change(move |_, _| changes.set(changes.get() + 1));
                input.set_selection(5..14, cx);
                input.outdent_selection("    ", cx);
                assert_eq!(input.value().as_ref(), "猫\n🙂\nZ");
                assert_eq!(input.selected_range(), 4..9);
                assert_eq!(
                    input.selected_text_range(false, window, cx).unwrap().range,
                    2..5
                );
            });
        });
        assert_eq!(changes.get(), 1);
        window.simulate_input("X");
        assert_eq!(
            textarea.read_with(&app, |t, cx| t.value(cx)).as_ref(),
            "猫\nXZ"
        );
        assert_eq!(changes.get(), 2);
        app.quit();
    }

    #[test]
    fn dispatched_deletion_ends_marked_text_before_the_next_input() {
        for (key, caret) in [("backspace", 1), ("delete", 0)] {
            let (app, textarea, mut window, _) = mount("a猫猫", None);
            let input = textarea.read_with(&app, |textarea, _| textarea.input.clone());
            let changes = Rc::new(std::cell::Cell::new(0));
            window.update(|window, cx| {
                input.update(cx, |input, cx| {
                    input.replace_and_mark_text_in_range(
                        Some(1..2),
                        "é",
                        Some(caret..caret),
                        window,
                        cx,
                    );
                    assert_eq!(input.value().as_ref(), "aé猫");
                    assert_eq!(input.marked_text_range(window, cx), Some(1..2));
                    let changes = changes.clone();
                    input.set_on_change(move |_, _| changes.set(changes.get() + 1));
                });
            });
            window.simulate_keystrokes(key);
            window.update(|window, cx| {
                input.update(cx, |input, cx| {
                    assert_eq!(input.value().as_ref(), "a猫");
                    assert_eq!(input.marked_text_range(window, cx), None);
                    assert!(!input.is_composing());
                    assert_eq!(
                        input.selected_text_range(false, window, cx).unwrap().range,
                        1..1
                    );
                });
            });
            assert_eq!(changes.get(), 1);
            window.simulate_input("X");
            assert_eq!(
                textarea.read_with(&app, |t, cx| t.value(cx)).as_ref(),
                "aX猫"
            );
            assert_eq!(changes.get(), 2);
            app.quit();
        }
    }

    #[test]
    fn dispatched_boundary_deletion_preserves_marked_text_and_caret() {
        for (key, caret) in [("backspace", 0), ("delete", 2)] {
            let (app, textarea, mut window, _) = mount("", None);
            let input = textarea.read_with(&app, |textarea, _| textarea.input.clone());
            window.update(|window, cx| {
                input.update(cx, |input, cx| {
                    input.replace_and_mark_text_in_range(
                        None,
                        "🙂",
                        Some(caret..caret),
                        window,
                        cx,
                    );
                });
            });
            window.simulate_keystrokes(key);
            window.update(|window, cx| {
                input.update(cx, |input, cx| {
                    assert_eq!(input.value().as_ref(), "🙂");
                    assert_eq!(input.marked_text_range(window, cx), Some(0..2));
                    assert_eq!(
                        input.selected_text_range(false, window, cx).unwrap().range,
                        caret..caret
                    );
                });
            });
            window.simulate_input("X");
            assert_eq!(textarea.read_with(&app, |t, cx| t.value(cx)).as_ref(), "X");
            app.quit();
        }
    }

    #[test]
    fn enter_replaces_selection_and_backspace_rejoins_lines_at_the_caret() {
        let (app, textarea, mut window, _) = mount("猫🙂Z\ntail", None);
        let input = textarea.read_with(&app, |textarea, _| textarea.input.clone());
        for (keys, value, caret) in [
            ("right shift-right enter", "猫\nZ\ntail", 4),
            ("backspace", "猫Z\ntail", 3),
            ("backspace", "Z\ntail", 0),
        ] {
            window.simulate_keystrokes(keys);
            window.update(|window, cx| {
                assert!(textarea.focus_handle(cx).is_focused(window));
                assert_eq!(textarea.read(cx).value(cx).as_ref(), value, "{keys}");
                assert_eq!(input.read(cx).selected_range(), caret..caret, "{keys}");
            });
        }
        window.simulate_input("X");
        assert_eq!(
            textarea.read_with(&app, |t, cx| t.value(cx)).as_ref(),
            "XZ\ntail"
        );
        app.quit();
    }

    #[test]
    fn dispatched_enter_waits_for_ime_then_respects_the_length_limit() {
        for (max, expected, caret) in [(3, "A🙂Z", 3), (5, "A🙂\nZ", 4)] {
            let (app, textarea, mut window, _) = mount("A猫Z", Some(max));
            let input = textarea.read_with(&app, |textarea, _| textarea.input.clone());
            window.update(|window, cx| {
                input.update(cx, |input, cx| {
                    input.replace_and_mark_text_in_range(Some(1..2), "🙂", None, window, cx);
                    assert_eq!(input.marked_text_range(window, cx), Some(1..3));
                });
            });
            window.simulate_keystrokes("enter enter");
            window.update(|window, cx| {
                input.update(cx, |input, cx| {
                    // GPUI can deliver Return while an IME owns marked text.
                    // It must leave both the composition and its insertion point intact.
                    assert_eq!(input.value().as_ref(), "A🙂Z");
                    assert_eq!(input.marked_text_range(window, cx), Some(1..3));
                    assert_eq!(
                        input.selected_text_range(false, window, cx).unwrap().range,
                        3..3
                    );
                    input.replace_text_in_range(None, "🙂", window, cx);
                });
            });
            window.simulate_keystrokes("enter");
            window.update(|window, cx| {
                input.update(cx, |input, cx| {
                    assert_eq!(input.value().as_ref(), expected);
                    assert_eq!(input.marked_text_range(window, cx), None);
                    assert_eq!(
                        input.selected_text_range(false, window, cx).unwrap().range,
                        caret..caret
                    );
                });
            });
            app.quit();
        }
    }

    #[test]
    fn preedit_selection_overrides_the_previous_backward_anchor() {
        let (app, textarea, mut window, _) = mount("A猫Z", None);
        let input = textarea.read_with(&app, |textarea, _| textarea.input.clone());
        window.simulate_keystrokes("right right shift-left");
        window.update(|window, cx| {
            input.update(cx, |input, cx| {
                assert!(
                    input
                        .selected_text_range(false, window, cx)
                        .unwrap()
                        .reversed
                );
                input.replace_and_mark_text_in_range(None, "🙂b", Some(0..2), window, cx);
                assert_eq!(input.marked_text_range(window, cx), Some(1..4));
                input.unmark_text(window, cx);
            });
        });
        window.simulate_keystrokes("shift-right");
        window.simulate_input("X");
        assert_eq!(
            textarea.read_with(&app, |t, cx| t.value(cx)).as_ref(),
            "AXZ"
        );
        app.quit();
    }

    #[test]
    fn max_length_preserves_marked_utf16_selection_on_rejection_and_commit() {
        let (app, textarea, mut window, _) = mount("A猫Z", Some(4));
        let input = textarea.read_with(&app, |textarea, _| textarea.input.clone());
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
            let (app, textarea, mut window, _) = mount(value, max);
            window.simulate_input("猫🙂e\u{301}");
            window.update(|_, cx| assert_eq!(textarea.read(cx).value(cx).as_ref(), expected));
            app.quit();
        }
    }

    #[test]
    fn public_focus_retains_edits_across_rebuild_and_save_reads_current_value()
    -> Result<(), Box<dyn std::error::Error>> {
        let (app, textarea, mut window, saved) = mount("", Some(5));
        window.simulate_input("猫");
        window.simulate_keystrokes("enter");
        window.simulate_input("🙂");
        let snapshot = textarea.read_with(&app, |textarea, cx| textarea.value(cx));
        assert_eq!(snapshot.as_ref(), "猫\n🙂");

        window.update(|window, cx| {
            textarea.update(cx, |_, cx| cx.notify());
            window.draw(cx);
            assert!(textarea.focus_handle(cx).is_focused(window));
            assert_eq!(textarea.read(cx).value(cx).as_ref(), "猫\n🙂");
        });
        window.simulate_input("e\u{301}");
        window.simulate_input("x");
        window.update(|_, cx| {
            assert_eq!(textarea.read(cx).value(cx).as_ref(), "猫\n🙂e\u{301}");
        });
        assert_eq!(snapshot.as_ref(), "猫\n🙂");

        window.simulate_keystrokes("tab");
        window.simulate_keystrokes("enter");
        window.update(|window, cx| -> Result<(), Box<dyn std::error::Error>> {
            let keystroke = gpui::Keystroke::parse_with_os("enter", cx.platform_info().os)?;
            window.dispatch_event(
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                cx,
            );
            Ok(())
        })?;
        assert_eq!(saved.borrow().len(), 1);
        assert_eq!(saved.borrow()[0].as_ref(), "猫\n🙂e\u{301}");
        assert_eq!(snapshot.as_ref(), "猫\n🙂");
        app.quit();
        Ok(())
    }

    #[test]
    fn returning_focus_after_redraw_restores_the_middle_caret() {
        let (app, textarea, mut window, _) = mount("A\n🙂Z", None);
        let input = textarea.read_with(&app, |textarea, _| textarea.input.clone());
        let caret = |window: &mut VisualTestContext| {
            window.update(|window, cx| {
                window.draw(cx);
                assert!(textarea.focus_handle(cx).is_focused(window));
                input.update(cx, |input, cx| {
                    let range = input.selected_text_range(false, window, cx).unwrap().range;
                    assert_eq!(range, 4..4);
                    input
                        .bounds_for_range(range, gpui::Bounds::default(), window, cx)
                        .unwrap()
                })
            })
        };
        window.simulate_keystrokes("right right right");
        let before = caret(&mut window);
        window.simulate_keystrokes("tab");
        window.update(|window, cx| {
            assert!(!textarea.focus_handle(cx).is_focused(window));
            textarea.update(cx, |_, cx| cx.notify());
            window.draw(cx);
        });
        window.simulate_keystrokes("shift-tab");
        assert_eq!(caret(&mut window), before);
        window.simulate_input("X");
        assert_eq!(
            textarea.read_with(&app, |t, cx| t.value(cx)).as_ref(),
            "A\n🙂XZ"
        );
        app.quit();
    }

    #[test]
    fn tab_and_shift_tab_reach_editor_and_skip_disabled_textarea() {
        struct TabSurface {
            before: FocusHandle,
            textarea: Entity<Textarea>,
            disabled: Entity<Textarea>,
            after: FocusHandle,
        }

        impl Render for TabSurface {
            fn render(&mut self, _: &mut gpui::Window, _: &mut Context<Self>) -> impl IntoElement {
                crate::AppWindowFrame::new(
                    "Textarea tab order",
                    gpui::div()
                        .flex()
                        .flex_col()
                        .child(crate::Button::new("Before").track_focus(&self.before))
                        .child(self.textarea.clone())
                        .child(self.disabled.clone())
                        .child(crate::Button::new("After").track_focus(&self.after)),
                )
            }
        }

        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let textarea = app.new(|cx| Textarea::new("", cx));
        let disabled = app.new(|cx| Textarea::new("unchanged", cx).disabled(true, cx));
        let before = app.update(|cx| cx.focus_handle().tab_stop(true));
        let after = app.update(|cx| cx.focus_handle().tab_stop(true));
        let handle = app.add_window(|_, _| TabSurface {
            before: before.clone(),
            textarea: textarea.clone(),
            disabled: disabled.clone(),
            after: after.clone(),
        });
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            window.focus(&before, cx);
            window.draw(cx);
        });
        window.simulate_keystrokes("tab");
        window.update(|window, cx| assert!(textarea.focus_handle(cx).is_focused(window)));
        window.simulate_input("猫");
        window.simulate_keystrokes("tab");
        window.update(|window, cx| {
            assert!(after.is_focused(window));
            assert_eq!(textarea.read(cx).value(cx).as_ref(), "猫");
            assert_eq!(disabled.read(cx).value(cx).as_ref(), "unchanged");
        });
        window.simulate_keystrokes("shift-tab");
        window.update(|window, cx| assert!(textarea.focus_handle(cx).is_focused(window)));
        window.simulate_keystrokes("shift-tab");
        window.update(|window, _| assert!(before.is_focused(window)));
        app.quit();
    }
}
