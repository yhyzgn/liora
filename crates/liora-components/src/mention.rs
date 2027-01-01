//! Mention module.
//!
//! This public module implements the Liora mention input helpers for trigger-based suggestions. It keeps the reusable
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
use crate::gpui_compat::element_id;
use gpui::{
    App, Context, Entity, KeyBinding, Render, SharedString, Window, actions, div, prelude::*, px,
};
use liora_core::{Config, stable_unique_id};
use liora_icons::Icon;
use std::ops::Range;

const MENTION_TRIGGER_ICON_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="4"/><path d="M16 8v5a3 3 0 0 0 6 0v-1a10 10 0 1 0-4 8"/></svg>"#;

actions!(
    mention,
    [
        #[doc = "Keyboard action that moves mention selection upward."]
        MentionUp,
        #[doc = "Keyboard action that moves mention selection downward."]
        MentionDown,
        #[doc = "Keyboard action that selects the active mention option."]
        MentionEnter,
        #[doc = "Restores the editor state before a mention completion.\nThis only applies to the most recent completion."]
        MentionUndo
    ]
);

#[derive(Clone, Debug, PartialEq, Eq)]
/// Data model used by mention item rendering.
pub struct MentionItem {
    /// Machine-readable value represented by this item.
    pub value: SharedString,
    /// User-facing label rendered for this item.
    pub label: SharedString,
    /// Supporting descriptive text shown near the primary label.
    pub description: Option<SharedString>,
}

impl MentionItem {
    /// Creates `MentionItem` initialized from the supplied value, and label.
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            description: None,
        }
    }
    /// Sets secondary descriptive text shown below the primary label.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
}

// The snapshot belongs to a single completion and never rolls back another edit.
struct Completion {
    before: SharedString,
    selection: Range<usize>,
    after: SharedString,
}

/// Fluent native GPUI component for rendering Liora mention.
/// Replaces only the query at the current caret or selection.
pub struct Mention {
    input: Entity<Input>,
    trigger: char,
    suggestions: Vec<MentionItem>,
    max_suggestions: usize,
    placeholder: SharedString,
    disabled: bool,
    selected_index: usize,
    suggestion_revision: u64,
    completion: Option<Completion>,
    on_select: Option<std::sync::Arc<dyn Fn(MentionItem, &mut Window, &mut App) + 'static>>,
    _input_subscription: gpui::Subscription,
}

impl Mention {
    /// Registers GPUI key bindings required for keyboard interaction.
    /// Selection and undo bindings are scoped to their editor context.
    pub fn register_key_bindings(cx: &mut App) {
        cx.bind_keys([
            KeyBinding::new("ctrl-z", MentionUndo, Some("MentionUndo")),
            KeyBinding::new("cmd-z", MentionUndo, Some("MentionUndo")),
            KeyBinding::new("up", MentionUp, Some("MentionSuggestions")),
            KeyBinding::new("down", MentionDown, Some("MentionSuggestions")),
            KeyBinding::new("enter", MentionEnter, Some("MentionSuggestions")),
        ]);
    }

    /// Creates `Mention` with default theme-driven styling and no optional callbacks attached.
    pub fn new(suggestions: Vec<MentionItem>, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| Input::new("", cx));
        let mut last_value = SharedString::default();
        let mut last_selection = 0..0;
        let mut last_composing = false;
        let input_subscription = cx.observe(&input, move |mention, input, cx| {
            let input = input.read(cx);
            let value = input.value();
            let selection = input.directed_selection();
            let composing = input.is_composing();
            // A composition can end without changing either the text or the caret.
            if value != last_value || selection != last_selection || composing != last_composing {
                if !mention.can_undo(cx) {
                    mention.completion = None;
                }
                last_value = value;
                last_selection = selection;
                last_composing = composing;
                mention.selected_index = 0;
                mention.suggestion_revision = mention.suggestion_revision.wrapping_add(1);
                cx.notify();
            }
        });
        Self {
            input,
            trigger: '@',
            suggestions,
            max_suggestions: 6,
            placeholder: "Type @ to mention".into(),
            disabled: false,
            selected_index: 0,
            suggestion_revision: 0,
            completion: None,
            on_select: None,
            _input_subscription: input_subscription,
        }
    }
    /// Creates a GPUI entity that owns this component state across render passes.
    pub fn entity(suggestions: Vec<MentionItem>, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| Self::new(suggestions, cx))
    }
    /// Sets the trigger value used by the component.
    pub fn trigger(mut self, trigger: char) -> Self {
        self.trigger = trigger;
        self
    }
    /// Uses the supplied placeholder text when the value is empty.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }
    /// Limits how many suggestions are displayed in the popup.
    pub fn max_suggestions(mut self, max: usize) -> Self {
        self.max_suggestions = max.max(1);
        self
    }
    /// Toggles the disabled state and suppresses user interaction when enabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Registers a callback that runs after the selected value is written to the input.
    /// The callback may read or update both the Mention and Input entities.
    pub fn on_select(mut self, cb: impl Fn(MentionItem, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(std::sync::Arc::new(cb));
        self
    }
    /// Performs the input operation used by this component.
    pub fn input(&self) -> Entity<Input> {
        self.input.clone()
    }
    /// Returns the trigger query with the caret assumed to be at the end of `text`.
    pub fn query_for_text(text: &str, trigger: char) -> Option<&str> {
        mention_query(text, trigger)
    }
    /// Performs the filtered suggestions operation used by this component.
    pub fn filtered_suggestions(&self, query: &str) -> Vec<MentionItem> {
        filter_suggestions(&self.suggestions, query, self.max_suggestions)
    }

    fn current_suggestions(&self, cx: &App) -> Vec<MentionItem> {
        let input = self.input.read(cx);
        // Leave marked text and candidate selection to the IME.
        if self.disabled || input.is_composing() {
            return Vec::new();
        }
        let text = input.value();
        let Some((_, query)) = active_mention(&text, self.trigger, input.selected_range()) else {
            return Vec::new();
        };
        self.filtered_suggestions(query)
    }

    fn move_selection(&mut self, delta: isize, cx: &mut Context<Self>) {
        let suggestions = self.current_suggestions(cx);
        if suggestions.is_empty() {
            self.selected_index = 0;
            return;
        }
        let len = suggestions.len();
        let current = self.selected_index.min(len - 1);
        self.selected_index = if delta < 0 {
            current.checked_sub(1).unwrap_or(len - 1)
        } else {
            (current + 1) % len
        };
        cx.notify();
    }

    fn select_active(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let suggestions = self.current_suggestions(cx);
        let Some(item) = suggestions
            .get(self.selected_index.min(suggestions.len().saturating_sub(1)))
            .cloned()
        else {
            return;
        };
        self.select_item(item, window, cx);
    }

    fn hover_option(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.selected_index != index {
            self.selected_index = index;
            cx.notify();
        }
    }

    fn select_item(&mut self, item: MentionItem, window: &mut Window, cx: &mut Context<Self>) {
        let input = self.input.read(cx);
        let before = input.value();
        let selection = input.directed_selection();
        let Some((after, caret)) =
            apply_mention_selection(&before, self.trigger, input.selected_range(), &item.value)
        else {
            return;
        };
        let after: SharedString = after.into();
        self.completion = Some(Completion {
            before,
            selection,
            after: after.clone(),
        });
        self.input.update(cx, |input, cx| {
            input.set_value(after, cx);
            input.set_selection(caret..caret, cx);
        });
        self.selected_index = 0;
        if let Some(cb) = self.on_select.clone() {
            // Release the Mention lease before letting the host read or replace it.
            window.defer(cx, move |window, cx| cb(item, window, cx));
        }
        cx.notify();
    }

    fn can_undo(&self, cx: &App) -> bool {
        let input = self.input.read(cx);
        !self.disabled
            && !input.is_composing()
            && self
                .completion
                .as_ref()
                .is_some_and(|edit| input.value() == edit.after)
    }

    fn undo_action(&mut self, _: &MentionUndo, _: &mut Window, cx: &mut Context<Self>) {
        // A host write can invalidate the snapshot before the next frame draws.
        if !self.can_undo(cx) {
            cx.propagate();
            return;
        }
        if let Some(edit) = self.completion.take() {
            self.input.update(cx, |input, cx| {
                input.set_value(edit.before, cx);
                input.set_directed_selection(edit.selection, cx);
            });
            cx.notify();
        }
    }

    fn move_up_action(&mut self, _: &MentionUp, _: &mut Window, cx: &mut Context<Self>) {
        self.move_selection(-1, cx);
    }

    fn move_down_action(&mut self, _: &MentionDown, _: &mut Window, cx: &mut Context<Self>) {
        self.move_selection(1, cx);
    }

    fn enter_action(&mut self, _: &MentionEnter, window: &mut Window, cx: &mut Context<Self>) {
        self.select_active(window, cx);
    }
}

impl Render for Mention {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let input = self.input.clone();
        let placeholder = self.placeholder.clone();
        let disabled = self.disabled;
        cx.update_entity(&input, |input, cx| {
            input.set_placeholder(placeholder, cx);
            input.set_disabled(disabled, cx);
        });
        let suggestions = self.current_suggestions(cx);
        let open = !suggestions.is_empty();
        let revision = self.suggestion_revision;
        let entity = cx.entity().clone();
        let root_id = stable_unique_id(
            format!(
                "liora-mention:{}:{}:{}",
                self.trigger,
                self.placeholder,
                self.suggestions.len()
            ),
            "mention",
            window,
            cx,
        );

        div()
            .id(root_id.clone())
            .relative()
            .flex()
            .flex_col()
            .gap_2()
            .when(open, |root| root.key_context("MentionSuggestions"))
            .child(
                div()
                    .when(self.can_undo(cx), |editor| {
                        editor.key_context("MentionUndo")
                    })
                    .child(input),
            )
            .when(open, |s| {
                s.child(
                    div()
                        .rounded_md()
                        .border_1()
                        .border_color(theme.neutral.border)
                        .bg(theme.neutral.card)
                        .shadow_lg()
                        .overflow_hidden()
                        .children(suggestions.into_iter().enumerate().map(|(idx, item)| {
                            let active = idx
                                == self
                                    .selected_index
                                    .min(self.max_suggestions.saturating_sub(1));
                            let selected_item = item.clone();
                            // Preserve a press only while the query and selection remain unchanged.
                            let option_id =
                                element_id(format!("{root_id}-option-{revision}-{idx}"));
                            let mut row = div()
                                .id(option_id)
                                .flex()
                                .items_center()
                                .gap_2()
                                .px_3()
                                .py_2()
                                .cursor_pointer()
                                .bg(if active {
                                    theme.primary.base.opacity(0.08)
                                } else {
                                    gpui::transparent_black()
                                })
                                .hover(|s| s.bg(theme.neutral.hover))
                                .on_mouse_move({
                                    let entity = entity.clone();
                                    move |_, _, cx| {
                                        entity.update(cx, |this, cx| this.hover_option(idx, cx));
                                    }
                                })
                                .child(
                                    Icon::new(
                                        liora_icons::inline_svg_asset_path(
                                            MENTION_TRIGGER_ICON_SVG,
                                        )
                                        .into_owned(),
                                    )
                                    .size(px(15.0))
                                    .color(theme.primary.base),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .child(
                                            div()
                                                .text_sm()
                                                .text_color(theme.neutral.text_1)
                                                .child(item.label),
                                        )
                                        .when_some(item.description, |s, description| {
                                            s.child(
                                                div()
                                                    .text_xs()
                                                    .text_color(theme.neutral.text_3)
                                                    .child(description),
                                            )
                                        }),
                                );
                            row = row.debug_selector(move || format!("mention-option-{idx}"));
                            row = row.on_click({
                                let entity = entity.clone();
                                move |_, window, cx| {
                                    let selected_item = selected_item.clone();
                                    entity.update(cx, |this, cx| {
                                        // Guard against changes before the next paint.
                                        if this.suggestion_revision == revision
                                            && this.current_suggestions(cx).get(idx)
                                                == Some(&selected_item)
                                        {
                                            this.select_item(selected_item, window, cx);
                                        }
                                    });
                                    cx.stop_propagation();
                                }
                            });
                            row.into_any_element()
                        })),
                )
            })
            .on_action(cx.listener(Self::move_up_action))
            .on_action(cx.listener(Self::move_down_action))
            .on_action(cx.listener(Self::enter_action))
            .on_action(cx.listener(Self::undo_action))
    }
}

fn mention_query(text: &str, trigger: char) -> Option<&str> {
    let last = text.rfind(trigger)?;
    let query = &text[last + trigger.len_utf8()..];
    if query.chars().any(char::is_whitespace) {
        None
    } else {
        Some(query)
    }
}

fn active_mention(
    text: &str,
    trigger: char,
    selection: Range<usize>,
) -> Option<(Range<usize>, &str)> {
    let query = mention_query(text.get(..selection.start)?, trigger)?;
    if text
        .get(selection.clone())?
        .chars()
        .any(|ch| ch.is_whitespace() || ch == trigger)
    {
        return None;
    }
    let suffix = text.get(selection.end..)?;
    let end = selection.end
        + suffix
            .find(|ch: char| ch.is_whitespace() || ch == trigger)
            .unwrap_or(suffix.len());
    let start = selection.start - query.len() - trigger.len_utf8();
    Some((start..end, query))
}

fn apply_mention_selection(
    text: &str,
    trigger: char,
    selection: Range<usize>,
    value: &str,
) -> Option<(String, usize)> {
    let (range, _) = active_mention(text, trigger, selection)?;
    let mut next =
        String::with_capacity(text.len() - range.len() + trigger.len_utf8() + value.len() + 1);
    next.push_str(&text[..range.start]);
    next.push(trigger);
    next.push_str(value);
    next.push(' ');
    let caret = next.len();
    next.push_str(&text[range.end..]);
    Some((next, caret))
}

fn filter_suggestions(items: &[MentionItem], query: &str, limit: usize) -> Vec<MentionItem> {
    let query = query.to_lowercase();
    items
        .iter()
        .filter(|item| {
            query.is_empty()
                || item.value.to_lowercase().contains(&query)
                || item.label.to_lowercase().contains(&query)
        })
        .take(limit.max(1))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Focusable, MouseButton, TestAppContext, VisualTestContext};

    struct Surface(Entity<Mention>);
    // Exercise real key routing and pointer capture through the same retained input.
    #[test]
    fn release_requires_the_original_query_and_allows_host_writeback() {
        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let mention = app.new(|cx: &mut Context<Mention>| {
            let owner = cx.weak_entity();
            Mention::new(vec![MentionItem::new("alice", "Alice")], cx).on_select(move |_, _, cx| {
                owner
                    .update(cx, |mention, cx| {
                        assert_eq!(mention.input.read(cx).value().as_ref(), "@alice ");
                        mention
                            .input
                            .update(cx, |input, cx| input.set_value("saved", cx));
                    })
                    .unwrap();
            })
        });
        let input = mention.read_with(&app, |mention, _| mention.input());
        let handle = app.add_window(move |_, _| Surface(mention));
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            window.focus(&input.focus_handle(cx), cx);
            window.draw(cx);
        });
        window.simulate_input("@al");
        window.update(|window, cx| window.draw(cx));
        let row = window.debug_bounds("mention-option-0").unwrap().center();
        let outside = gpui::point(px(2.), px(2.));
        let mods = gpui::Modifiers::none();
        window.simulate_mouse_down(row, MouseButton::Left, mods);
        assert_eq!(input.read_with(&app, |input, _| input.value()), "@al");
        window.simulate_mouse_move(outside, MouseButton::Left, mods);
        window.simulate_mouse_up(outside, MouseButton::Left, mods);
        assert_eq!(input.read_with(&app, |input, _| input.value()), "@al");

        // Reusing a row at the same coordinates must invalidate a previous press.
        for (value, caret) in [("@al", 2), ("@al", 3), ("@ali", 4)] {
            window.simulate_mouse_down(row, MouseButton::Left, mods);
            input.update(&mut app, |editor, cx| {
                if editor.value() != value {
                    editor.set_value(value, cx);
                }
                editor.set_selection(caret..caret, cx);
            });
            window.update(|window, cx| window.draw(cx));
            window.simulate_mouse_up(row, MouseButton::Left, mods);
            assert_eq!(input.read_with(&app, |input, _| input.value()), value);
        }
        window.simulate_click(row, mods);
        window.simulate_keystrokes("ctrl-z");
        assert_eq!(input.read_with(&app, |input, _| input.value()), "saved");
        app.quit();
    }

    #[test]
    fn marked_text_owns_enter_until_unmarked_and_completion_can_be_undone() {
        use gpui::EntityInputHandler;
        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let mention =
            app.new(|cx| Mention::new(vec![MentionItem::new("爱丽丝", "Alice")], cx).trigger('§'));
        let input = mention.read_with(&app, |mention, _| mention.input());
        let handle = app.add_window(move |_, _| Surface(mention));
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            window.focus(&input.focus_handle(cx), cx);
            window.draw(cx);
        });
        window.simulate_input("猫 §");
        window.update(|window, cx| {
            input.update(cx, |input, cx| {
                input.replace_and_mark_text_in_range(None, "爱", Some(1..1), window, cx);
            })
        });
        window.update(|window, cx| window.draw(cx));
        assert!(window.debug_bounds("mention-option-0").is_none());
        window.simulate_keystrokes("enter");
        window.update(|window, cx| {
            input.update(cx, |input, cx| {
                assert!(input.is_composing());
                assert_eq!(input.value().as_ref(), "猫 §爱");
                input.unmark_text(window, cx);
            })
        });
        window.update(|window, cx| window.draw(cx));
        assert!(window.debug_bounds("mention-option-0").is_some());
        window.simulate_input("ZZ text");
        window.simulate_keystrokes("left left left left left shift-left shift-left enter");
        assert_eq!(
            input.read_with(&app, |input, _| input.value()),
            "猫 §爱丽丝  text"
        );
        window.simulate_keystrokes("ctrl-z");
        window.update(|_, cx| {
            assert_eq!(input.read(cx).value().as_ref(), "猫 §爱ZZ text");
            assert_eq!(
                input.read(cx).directed_selection(),
                "猫 §爱ZZ".len().."猫 §爱".len()
            );
        });
        window.simulate_keystrokes("enter");
        window.simulate_input("!");
        window.simulate_keystrokes("ctrl-z");
        assert_eq!(
            input.read_with(&app, |input, _| input.value()),
            "猫 §爱丽丝 ! text"
        );
        app.quit();
    }

    impl Render for Surface {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            crate::AppWindowFrame::new("Mention caret", self.0.clone())
        }
    }

    #[test]
    fn dispatched_caret_targets_earlier_query_and_preserves_later_text() {
        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let mention = app.new(|cx| {
            Mention::new(
                vec![
                    MentionItem::new("alice", "Alice"),
                    MentionItem::new("bob", "Bob"),
                ],
                cx,
            )
        });
        let input = mention.read_with(&app, |mention, _| mention.input());
        let root = mention.clone();
        let handle = app.add_window(move |_, _| Surface(root));
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            window.focus(&input.focus_handle(cx), cx);
            window.draw(cx);
        });
        window.simulate_input("猫 @aZZ and @bo suffix");
        window.simulate_keystrokes("home right right right right");
        window.simulate_input("l");
        window.update(|window, cx| {
            window.draw(cx);
            assert_eq!(
                input.read(cx).selected_range(),
                "猫 @al".len().."猫 @al".len()
            );
            assert_eq!(
                mention.read(cx).current_suggestions(cx),
                vec![MentionItem::new("alice", "Alice")]
            );
        });
        window.simulate_keystrokes("enter");
        window.update(|_, cx| {
            assert_eq!(input.read(cx).value().as_ref(), "猫 @alice  and @bo suffix");
            assert_eq!(
                input.read(cx).selected_range(),
                "猫 @alice ".len().."猫 @alice ".len()
            );
        });
        // Further editor input must stay at the replaced token, not jump to EOF.
        window.simulate_input("here");
        window.update(|_, cx| {
            assert_eq!(
                input.read(cx).value().as_ref(),
                "猫 @alice here and @bo suffix"
            );
        });
        window.simulate_keystrokes("ctrl-a");
        window.simulate_input("ping @al and @bo");
        window.simulate_keystrokes("enter");
        window.update(|_, cx| {
            assert_eq!(input.read(cx).value().as_ref(), "ping @al and @bob ");
            assert_eq!(input.read(cx).selected_range(), 18..18);
        });
        app.quit();
    }
    #[test]
    fn dispatched_selection_and_pointer_completion_stay_in_the_active_token()
    -> Result<(), Box<dyn std::error::Error>> {
        for (reversed, suffix) in [(false, " and @bo"), (true, " and @bo"), (false, "@bo")] {
            let mut app = TestAppContext::single();
            app.update(crate::init_liora);
            let mention = app.new(|cx| {
                Mention::new(
                    vec![
                        MentionItem::new("alice", "Alice"),
                        MentionItem::new("bob", "Bob"),
                    ],
                    cx,
                )
            });
            let input = mention.read_with(&app, |mention, _| mention.input());
            let root = mention.clone();
            let handle = app.add_window(move |_, _| Surface(root));
            let mut window = VisualTestContext::from_window(handle.into(), &app);
            window.update(|window, cx| {
                window.focus(&input.focus_handle(cx), cx);
                window.draw(cx);
            });
            window.simulate_input(&format!("ping @alZZ{suffix}"));
            window.simulate_keystrokes("home right right right right right right right right");
            if reversed {
                window.simulate_keystrokes("right right shift-left shift-left");
            } else {
                window.simulate_keystrokes("shift-right shift-right");
            }
            window.update(|window, cx| {
                window.draw(cx);
                assert_eq!(input.read(cx).selected_range(), 8..10);
                assert_eq!(
                    mention.read(cx).current_suggestions(cx),
                    vec![MentionItem::new("alice", "Alice")]
                );
            });
            let option = window
                .debug_bounds("mention-option-0")
                .ok_or("caret movement must render the earlier suggestion")?;
            assert!(window.debug_bounds("mention-option-1").is_none());
            window.simulate_click(option.center(), gpui::Modifiers::none());
            window.update(|_, cx| {
                assert_eq!(
                    input.read(cx).value().as_ref(),
                    format!("ping @alice {suffix}")
                );
                assert_eq!(input.read(cx).selected_range(), 12..12);
            });
            app.quit();
        }
        Ok(())
    }

    #[test]
    fn mention_query_reads_last_trigger_until_space() {
        assert_eq!(Mention::query_for_text("hello @al", '@'), Some("al"));
        assert_eq!(Mention::query_for_text("hello @al ice", '@'), None);
    }

    #[test]
    fn mention_selection_replaces_active_query_with_triggered_value() {
        for (text, trigger, value, expected) in [
            ("hello @al", '@', "alice", "hello @alice "),
            ("fix #1", '#', "128", "fix #128 "),
            ("ping @al and @bo", '@', "bob", "ping @al and @bob "),
            ("猫 §爱", '§', "爱丽丝", "猫 §爱丽丝 "),
        ] {
            assert_eq!(
                apply_mention_selection(text, trigger, text.len()..text.len(), value),
                Some((expected.to_owned(), expected.len()))
            );
        }
        assert_eq!(apply_mention_selection("hello", '@', 5..5, "alice"), None);
        assert!(active_mention("@al and @bo", '@', 2..8).is_none());
        assert!(active_mention("@al@bo", '@', 2..5).is_none());
    }

    #[test]
    fn mention_filter_matches_value_or_label_and_caps() {
        let items = vec![
            MentionItem::new("alice", "Alice"),
            MentionItem::new("bob", "Bob"),
            MentionItem::new("ops", "Operations"),
        ];
        let out = filter_suggestions(&items, "o", 1);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].value.as_ref(), "bob");
    }

    #[test]
    fn dispatched_arrows_wrap_and_enter_reports_the_selected_item()
    -> Result<(), Box<dyn std::error::Error>> {
        use std::{cell::RefCell, rc::Rc};

        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let selected = Rc::new(RefCell::new(Vec::new()));
        let on_select = selected.clone();
        let alice = MentionItem::new("alice", "Alice").description("Design systems");
        let carol = MentionItem::new("carol", "Carol").description("Docs and examples");
        let expected = vec![carol.clone(), alice.clone()];
        let mention = app.new(|cx| {
            Mention::new(vec![alice, MentionItem::new("bob", "Bob"), carol], cx)
                .max_suggestions(3)
                .on_select(move |item, _, _| on_select.borrow_mut().push(item))
        });
        let input = mention.read_with(&app, |mention, _| mention.input());
        let handle = app.add_window(move |_, _| Surface(mention));
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            window.focus(&input.focus_handle(cx), cx);
            window.draw(cx);
        });

        for (keys, expected_text) in [("up enter", "@carol "), ("up down enter", "@alice ")] {
            window.simulate_keystrokes("ctrl-a");
            window.simulate_input("@");
            window.update(|window, cx| window.draw(cx));
            let first = window
                .debug_bounds("mention-option-0")
                .ok_or("the active query must render its first option")?;
            assert!(first.size.width > px(0.0) && first.size.height > px(0.0));
            window.simulate_mouse_move(first.center(), None, gpui::Modifiers::none());
            window.simulate_keystrokes(keys);
            window.update(|_, cx| {
                assert_eq!(input.read(cx).value().as_ref(), expected_text);
            });
        }
        assert_eq!(selected.borrow().as_slice(), expected.as_slice());
        app.quit();
        Ok(())
    }
}
