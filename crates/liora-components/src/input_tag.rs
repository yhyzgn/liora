//! Input Tag module
//!
//! This public module implements the Liora tag entry component for tokenized text values. It keeps the reusable
//! component logic inside `liora-components` rather than host applications so
//! downstream GPUI applications can compose the same behavior with their own
//! app state, assets, and release policy
//!
//! ## Usage model
//!
//! Components in this module render native GPUI element trees. Stateless builder
//! values can be constructed inline, while controls with focus, selection,
//! popup, drag, or editing state should be stored as `gpui::Entity<T>` fields in
//! the parent view so state survives GPUI render passes
//!
//! ## Design contract
//!
//! The implementation should use Liora theme tokens from `liora-core` and
//! `liora-theme`, keep accessibility-oriented keyboard/pointer behavior close to
//! the component, and avoid app-specific host-application resources in this SDK
//! crate

use crate::{Input, Tag, TagFlow};
use gpui::{App, Context, Entity, Render, SharedString, Window, div, prelude::*, px};
use liora_core::Config;
use std::collections::HashSet;

/// Fluent native GPUI component for rendering Liora input tag
pub struct InputTag {
    tags: Vec<SharedString>,
    tag_ids: Vec<SharedString>,
    input: Entity<Input>,
    placeholder: SharedString,
    max_tags: Option<usize>,
    allow_duplicates: bool,
    disabled: bool,
    on_change: Option<Box<dyn Fn(Vec<SharedString>, &mut Window, &mut App) + 'static>>,
}

impl InputTag {
    /// Creates `InputTag` with default theme-driven styling and no optional callbacks attached
    pub fn new(tags: Vec<impl Into<SharedString>>, cx: &mut Context<Self>) -> Self {
        let tags = tags.into_iter().map(Into::into).collect::<Vec<_>>();
        let tag_ids = (0..tags.len())
            .map(|_| liora_core::unique_id("input-tag-item"))
            .collect();
        let owner = cx.weak_entity();
        let input = cx.new(|cx| {
            Input::new("", cx)
                .width(px(116.0))
                .on_submit(move |input, value, window, cx| {
                    let submitted = value.trim();
                    if submitted.is_empty() {
                        return;
                    }
                    let Some(owner) = owner.upgrade() else {
                        return;
                    };
                    // Clear before emitting so the host sees the settled input without a lease.
                    input.update(cx, |input, cx| input.set_value("", cx));
                    owner.update(cx, |view, cx| {
                        if view.add_tag(submitted.to_owned(), cx) {
                            view.emit_change(window, cx);
                        }
                    });
                })
        });
        Self {
            tags,
            tag_ids,
            input,
            placeholder: "Add tag".into(),
            max_tags: None,
            allow_duplicates: false,
            disabled: false,
            on_change: None,
        }
    }

    /// Creates a GPUI entity that owns this component state across render passes
    pub fn entity(tags: Vec<impl Into<SharedString>>, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| Self::new(tags, cx))
    }
    /// Uses the supplied placeholder text when the value is empty
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }
    /// Sets the maximum tags limit
    pub fn max_tags(mut self, max: usize) -> Self {
        self.max_tags = Some(max);
        self
    }
    /// Sets the allow duplicates value used by the component
    pub fn allow_duplicates(mut self, allow: bool) -> Self {
        self.allow_duplicates = allow;
        self
    }
    /// Toggles the disabled state and suppresses user interaction when enabled
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Registers a callback that runs when change occurs
    pub fn on_change(
        mut self,
        cb: impl Fn(Vec<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Box::new(cb));
        self
    }
    /// Performs the tags operation used by this component
    pub fn tags(&self) -> &[SharedString] {
        &self.tags
    }

    /// Adds tag to the component state
    pub fn add_tag(&mut self, tag: impl Into<SharedString>, cx: &mut Context<Self>) -> bool {
        let tag = tag.into();
        let trimmed = tag.trim();
        if trimmed.is_empty() || self.disabled {
            return false;
        }
        if let Some(max) = self.max_tags
            && self.tags.len() >= max
        {
            return false;
        }
        if !self.allow_duplicates
            && self
                .tags
                .iter()
                .any(|existing| existing.as_ref() == trimmed)
        {
            return false;
        }
        self.tags.push(SharedString::from(trimmed.to_string()));
        self.tag_ids.push(liora_core::unique_id("input-tag-item"));
        cx.notify();
        true
    }

    /// Removes the matching tag from the component state
    pub fn remove_tag(&mut self, index: usize, cx: &mut Context<Self>) -> Option<SharedString> {
        if self.disabled || index >= self.tags.len() {
            return None;
        }
        let removed = self.tags.remove(index);
        self.tag_ids.remove(index);
        cx.notify();
        Some(removed)
    }

    fn emit_change(&self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(ref cb) = self.on_change {
            cb(self.tags.clone(), window, cx);
        }
    }
}

impl Render for InputTag {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let input = self.input.clone();
        let placeholder = self.placeholder.clone();
        let max_reached = self.max_tags.is_some_and(|max| self.tags.len() >= max);
        // Rendering updates presentation only. The submit handler stays with the input entity.
        cx.update_entity(&input, |input, cx| {
            input.set_placeholder(placeholder, cx);
            input.set_disabled(max_reached || self.disabled, cx);
        });

        let tags = self
            .tags
            .iter()
            .zip(self.tag_ids.iter())
            .enumerate()
            .map(|(idx, (label, tag_id))| {
                let view = cx.entity().clone();
                Tag::new(label.clone())
                    .id(tag_id.clone())
                    .round(true)
                    .closable(!self.disabled)
                    .on_close(move |window, cx| {
                        view.update(cx, |view, cx| {
                            if view.remove_tag(idx, cx).is_some() {
                                view.emit_change(window, cx);
                            }
                        });
                    })
            })
            .collect::<Vec<_>>();

        div()
            .id(("liora-input-tag", cx.entity().entity_id()))
            .rounded_md()
            .border_1()
            .border_color(if self.disabled {
                theme.neutral.border.opacity(0.5)
            } else {
                theme.neutral.border
            })
            .bg(if self.disabled {
                theme.neutral.hover
            } else {
                theme.neutral.card
            })
            .p_2()
            .flex()
            .flex_col()
            .gap_2()
            .child(TagFlow::new(tags).gap(px(8.0)))
            .child(input)
            .when_some(self.max_tags, |s, max| {
                s.child(
                    div()
                        .text_xs()
                        .text_color(theme.neutral.text_3)
                        .child(format!("{}/{} tags", self.tags.len(), max)),
                )
            })
    }
}

/// Performs the normalize tags operation used by this component
pub fn normalize_tags(
    tags: impl IntoIterator<Item = impl Into<SharedString>>,
    allow_duplicates: bool,
    max_tags: Option<usize>,
) -> Vec<SharedString> {
    if max_tags == Some(0) {
        return Vec::new();
    }
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for tag in tags {
        let tag = tag.into();
        let trimmed = tag.trim();
        if trimmed.is_empty() {
            continue;
        }
        if !allow_duplicates && !seen.insert(trimmed.to_string()) {
            continue;
        }
        out.push(SharedString::from(trimmed.to_string()));
        if max_tags.is_some_and(|max| out.len() >= max) {
            break;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rendered_input_does_not_retain_owner_and_orphan_enter_preserves_text()
    -> Result<(), Box<dyn std::error::Error>> {
        use gpui::Focusable;
        use std::{cell::Cell, rc::Rc};

        struct RetainedInput(Entity<Input>);
        impl Render for RetainedInput {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                self.0.clone()
            }
        }

        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let changes = Rc::new(Cell::new(0));
        let changes_for_callback = changes.clone();
        let handle = app.add_window(move |_, cx| {
            let owner = InputTag::new(vec!["Rust"], cx);
            let editor = owner.input.downgrade();
            owner.on_change(move |tags, _, cx| {
                // An immediate read from the host must observe the cleared, unleased editor.
                let input = editor.upgrade().expect("the owner still holds its editor");
                assert_eq!(input.read(cx).value(), "");
                assert_eq!(tags, vec![SharedString::from("Rust"), "GPUI".into()]);
                changes_for_callback.set(changes_for_callback.get() + 1);
            })
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.draw(cx));
        let (owner, input) = handle.update(&mut app, |owner, _, cx| {
            (cx.weak_entity(), owner.input.clone())
        })?;
        window.update(|window, cx| {
            input.update(cx, |input, cx| {
                input.set_value("GPUI", cx);
                window.focus(&input.focus_handle(cx), cx);
            });
        });
        window.simulate_keystrokes("enter");
        window.update(|window, cx| window.draw(cx));
        assert_eq!(changes.get(), 1);
        assert_eq!(input.read_with(&app, |input, _| input.value()), "");
        assert_eq!(
            owner.read_with(&app, |owner, _| owner.tags().to_vec())?,
            vec![SharedString::from("Rust"), "GPUI".into()]
        );
        owner.update(&mut app, |owner, cx| {
            assert!(!owner.add_tag("GPUI", cx));
            assert!(owner.add_tag(" extra ", cx));
            assert_eq!(owner.remove_tag(2, cx), Some("extra".into()));
            assert_eq!(owner.remove_tag(99, cx), None);
        })?;
        assert_eq!(changes.get(), 1, "public mutations do not emit callbacks");
        window.update(|window, cx| window.draw(cx));

        window.update(|window, _| window.remove_window());
        drop(window);
        app.run_until_parked();
        assert!(
            owner.upgrade().is_none(),
            "retained Input must not retain InputTag"
        );

        let retained = input.clone();
        let handle = app.add_window(move |_, _| RetainedInput(retained));
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.draw(cx));
        window.update(|window, cx| {
            input.update(cx, |input, cx| {
                input.set_value("orphan draft", cx);
                window.focus(&input.focus_handle(cx), cx);
            });
        });
        window.simulate_keystrokes("enter");
        assert_eq!(
            input.read_with(&app, |input, _| input.value()),
            "orphan draft"
        );
        assert_eq!(changes.get(), 1);
        window.update(|window, _| window.remove_window());
        drop(window);
        drop(input);
        app.run_until_parked();
        app.quit();
        Ok(())
    }

    #[test]
    fn duplicate_enter_is_silent_and_reaching_max_disables_user_input()
    -> Result<(), Box<dyn std::error::Error>> {
        use gpui::Focusable;
        use std::{cell::RefCell, rc::Rc};

        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let changes = Rc::new(RefCell::new(Vec::new()));
        let recorded = changes.clone();
        let handle = app.add_window(move |_, cx| {
            InputTag::new(vec!["Rust"], cx)
                .max_tags(2)
                .on_change(move |tags, _, _| recorded.borrow_mut().push(tags))
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.draw(cx));
        let input = handle.update(&mut app, |owner, _, _| owner.input.clone())?;
        window.update(|window, cx| window.focus_next(cx));
        window.update(|window, cx| {
            window.draw(cx);
            window.focus_next(cx);
        });
        window.simulate_input("Rust");
        window.update(|_, cx| assert_eq!(input.read(cx).value().as_ref(), "Rust"));
        window.simulate_keystrokes("enter");
        window.update(|window, cx| window.draw(cx));
        handle.update(&mut app, |owner, _, _| {
            assert_eq!(owner.tags(), &[SharedString::from("Rust")]);
        })?;
        assert!(
            changes.borrow().is_empty(),
            "rejected duplicate emitted a change"
        );

        window.update(|window, cx| {
            input.update(cx, |input, cx| input.set_value("", cx));
            window.focus(&input.focus_handle(cx), cx);
        });
        window.simulate_input("GPUI");
        window.simulate_keystrokes("enter");
        window.update(|window, cx| window.draw(cx));
        let expected = vec![SharedString::from("Rust"), SharedString::from("GPUI")];
        handle.update(&mut app, |owner, _, _| assert_eq!(owner.tags(), expected))?;
        assert_eq!(changes.borrow().as_slice(), &[expected.clone()]);

        let capped_text = window.update(|window, cx| {
            window.focus(&input.focus_handle(cx), cx);
            input.read(cx).value().to_string()
        });
        window.simulate_input("blocked");
        window.simulate_keystrokes("enter");
        window.update(|window, cx| {
            window.draw(cx);
            assert_eq!(input.read(cx).value().as_ref(), capped_text);
        });
        handle.update(&mut app, |owner, _, _| assert_eq!(owner.tags(), expected))?;
        assert_eq!(changes.borrow().as_slice(), &[expected]);
        app.quit();
        Ok(())
    }

    #[test]
    fn normalize_tags_trims_deduplicates_and_caps() {
        let tags = normalize_tags([" rust ", "", "gpui", "rust", "liora"], false, Some(2));
        assert_eq!(
            tags.iter().map(|s| s.as_ref()).collect::<Vec<_>>(),
            vec!["rust", "gpui"]
        );
    }
    #[test]
    fn normalize_tags_with_zero_cap_returns_no_tags() {
        let tags = normalize_tags(["rust", "gpui"], false, Some(0));

        assert!(tags.is_empty());
    }
}
