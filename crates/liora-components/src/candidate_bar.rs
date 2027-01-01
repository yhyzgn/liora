//! Native GPUI candidate bar inspired by keyboard-first input method panels
//!
//! Candidate data is supplied by the host. This component does not contain an
//! input method engine, dictionary, language model, or platform IME integration
//!
//! Tab to this surface or focus it explicitly for keyboard selection. Arrows move
//! within the current page, PageUp/PageDown change pages, 1–9 commit visible slots,
//! Space commits the selected candidate, Enter commits the literal, and Escape
//! cancels. Descendant Buttons retain their own Tab stops; modified keys and keys
//! focused in descendants are left untouched

use crate::Button;
use gpui::{
    App, Context, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent, Render,
    SharedString, Window, div, prelude::*,
};
use liora_core::Config;

gpui::actions!(
    candidate_bar,
    [
        /// Keyboard action that closes the candidate panel without selecting a candidate
        CancelCandidates
    ]
);

/// One host-provided candidate shown in [`CandidateBar`]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CandidateItem {
    /// Text committed when this candidate is selected
    pub value: SharedString,
    /// Optional annotation, such as pronunciation or source
    pub annotation: Option<SharedString>,
}

impl CandidateItem {
    /// Creates a candidate without an annotation
    pub fn new(value: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            annotation: None,
        }
    }

    /// Adds an annotation displayed beside the candidate
    pub fn annotated(mut self, annotation: impl Into<SharedString>) -> Self {
        self.annotation = Some(annotation.into());
        self
    }
}

/// Events emitted by [`CandidateBar`]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CandidateBarEvent {
    /// The host should commit the selected candidate
    Selected {
        /// Zero-based index in the host-provided candidate list
        index: usize,
        /// Candidate text to commit
        value: SharedString,
    },
    /// The host should commit the current literal composition
    CommittedLiteral {
        /// Literal composition to commit
        composition: SharedString,
    },
    /// The host should clear the current composition
    Cancelled,
    /// The host should load or expose another candidate page
    PageChanged {
        /// Zero-based page index
        page: usize,
    },
}

/// Keyboard-first candidate panel for IME, command completion, and mention flows
pub struct CandidateBar {
    id: SharedString,
    focus_handle: FocusHandle,
    composition: SharedString,
    items: Vec<CandidateItem>,
    page: usize,
    page_size: usize,
    selected: usize,
}

impl EventEmitter<CandidateBarEvent> for CandidateBar {}

impl CandidateBar {
    /// Registers the scoped Escape binding; called by `init_liora`
    pub fn register_key_bindings(cx: &mut App) {
        cx.bind_keys([gpui::KeyBinding::new(
            "escape",
            CancelCandidates,
            Some("CandidateBar"),
        )]);
    }

    /// Creates an empty candidate bar with eight visible candidates per page
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            id: liora_core::unique_id("candidate-bar"),
            focus_handle: cx.focus_handle().tab_stop(true),
            composition: SharedString::default(),
            items: Vec::new(),
            page: 0,
            page_size: 8,
            selected: 0,
        }
    }

    /// Sets the current composition shown above the candidates
    pub fn set_composition(
        &mut self,
        composition: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) {
        self.composition = composition.into();
        cx.notify();
    }

    /// Replaces the host-provided candidates and resets selection to the first page
    pub fn set_items(&mut self, items: Vec<CandidateItem>, cx: &mut Context<Self>) {
        self.items = items;
        self.page = 0;
        self.selected = 0;
        cx.notify();
    }

    /// Sets the visible page size, clamped to the nine numbered keyboard slots
    pub fn page_size(&mut self, page_size: usize, cx: &mut Context<Self>) {
        self.page_size = bounded_page_size(page_size);
        self.page = self.page.min(self.page_count().saturating_sub(1));
        self.selected = self.selected.min(self.visible_count().saturating_sub(1));
        cx.notify();
    }

    /// Focuses the native candidate keyboard surface on the next window turn
    pub fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        let handle = self.focus_handle.clone();
        window.defer(cx, move |window, cx| window.focus(&handle, cx));
    }

    /// Returns the selected visible slot, or `None` for an empty page
    pub fn selected(&self) -> Option<usize> {
        (self.selected < self.visible_count()).then_some(self.selected)
    }

    /// Returns the current candidate page
    pub fn page(&self) -> usize {
        self.page
    }

    /// Returns the total number of candidate pages
    pub fn page_count(&self) -> usize {
        self.items.len().div_ceil(self.page_size)
    }

    /// Selects a visible candidate by its zero-based position
    pub fn select(&mut self, position: usize, cx: &mut Context<Self>) {
        if position < self.visible_count() {
            self.selected = position;
            cx.notify();
        }
    }

    /// Moves to the next candidate page and emits a page event
    pub fn next_page(&mut self, cx: &mut Context<Self>) {
        let last = self.page_count().saturating_sub(1);
        if self.page < last {
            self.page += 1;
            self.selected = 0;
            cx.emit(CandidateBarEvent::PageChanged { page: self.page });
            cx.notify();
        }
    }

    /// Moves to the previous candidate page and emits a page event
    pub fn previous_page(&mut self, cx: &mut Context<Self>) {
        if self.page > 0 {
            self.page -= 1;
            self.selected = 0;
            cx.emit(CandidateBarEvent::PageChanged { page: self.page });
            cx.notify();
        }
    }

    /// Commits a candidate by its visible position
    pub fn commit(&mut self, position: usize, cx: &mut Context<Self>) {
        if let Some(index) = visible_index(self.items.len(), self.page, self.page_size, position) {
            if let Some(item) = self.items.get(index) {
                cx.emit(CandidateBarEvent::Selected {
                    index,
                    value: item.value.clone(),
                });
            }
        }
    }

    /// Commits the literal composition
    pub fn commit_literal(&self, cx: &mut Context<Self>) {
        cx.emit(CandidateBarEvent::CommittedLiteral {
            composition: self.composition.clone(),
        });
    }

    /// Cancels the current composition
    pub fn cancel(&self, cx: &mut Context<Self>) {
        cx.emit(CandidateBarEvent::Cancelled);
    }

    fn visible_count(&self) -> usize {
        let Some(start) = self.page.checked_mul(self.page_size) else {
            return 0;
        };
        self.items.len().saturating_sub(start).min(self.page_size)
    }

    fn handle_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        // Handle only our own focus, never a descendant input's IME or shortcuts
        if !self.focus_handle.is_focused(window) {
            return;
        }
        let Some(command) = candidate_command(
            event.keystroke.key.as_str(),
            event.keystroke.modifiers.modified(),
        ) else {
            return;
        };
        match command {
            CandidateCommand::Previous => self.select(self.selected.saturating_sub(1), cx),
            CandidateCommand::Next => self.select(self.selected.saturating_add(1), cx),
            CandidateCommand::PreviousPage => self.previous_page(cx),
            CandidateCommand::NextPage => self.next_page(cx),
            CandidateCommand::Commit => self.commit(self.selected, cx),
            CandidateCommand::Slot(position) => self.commit(position, cx),
            CandidateCommand::Literal => self.commit_literal(cx),
            CandidateCommand::Cancel => self.cancel(cx),
        }
        cx.stop_propagation();
    }
}

impl Focusable for CandidateBar {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for CandidateBar {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let entity = cx.entity().clone();
        let start = self
            .page
            .checked_mul(self.page_size)
            .unwrap_or(self.items.len())
            .min(self.items.len());
        let end = start.saturating_add(self.page_size).min(self.items.len());
        let previous_page = Button::new("Previous page").small().text().on_click({
            let entity = entity.clone();
            move |_, _, cx| {
                entity.update(cx, |bar, cx| bar.previous_page(cx));
            }
        });
        #[cfg(test)]
        let previous_page = previous_page.id("candidate-bar-previous-page");
        let next_page = Button::new("Next page").small().text().on_click({
            let entity = entity.clone();
            move |_, _, cx| {
                entity.update(cx, |bar, cx| bar.next_page(cx));
            }
        });
        #[cfg(test)]
        let next_page = next_page.id("candidate-bar-next-page");
        let commit_selected = Button::new("Commit selected").small().text().on_click({
            let entity = entity.clone();
            move |_, _, cx| {
                entity.update(cx, |bar, cx| bar.commit(bar.selected, cx));
            }
        });
        #[cfg(test)]
        let commit_selected = commit_selected.id("candidate-bar-commit-selected");
        let commit_literal = Button::new("Commit literal").small().text().on_click({
            let entity = entity.clone();
            move |_, _, cx| {
                entity.update(cx, |bar, cx| bar.commit_literal(cx));
            }
        });
        #[cfg(test)]
        let commit_literal = commit_literal.id("candidate-bar-commit-literal");
        let cancel = Button::new("Cancel").small().text().on_click({
            let entity = entity.clone();
            move |_, _, cx| {
                entity.update(cx, |bar, cx| bar.cancel(cx));
            }
        });
        #[cfg(test)]
        let cancel = cancel.id("candidate-bar-cancel");
        let mut candidates = Vec::with_capacity(end.saturating_sub(start));
        for (position, item) in self.items[start..end].iter().enumerate() {
            let selected = position == self.selected;
            let entity = entity.clone();
            let label = match &item.annotation {
                Some(annotation) => format!("{}  {}", item.value, annotation),
                None => item.value.to_string(),
            };
            let button = Button::new(format!("{}  {}", position + 1, label));
            #[cfg(test)]
            let button = button.id(format!("candidate-bar-candidate-{position}"));
            candidates.push(
                button
                    .small()
                    .when(selected, |button| button.primary())
                    .on_click(move |_, _, cx| {
                        let _ = entity.update(cx, |bar, cx| bar.commit(position, cx));
                    })
                    .into_any_element(),
            );
        }

        let panel = div().id(self.id.clone());
        // Measure the panel that owns the native focus handle.
        #[cfg(test)]
        let panel = panel.debug_selector(|| "candidate-bar-panel".into());
        panel
            .key_context("CandidateBar")
            .on_action(cx.listener(|bar, _: &CancelCandidates, window, cx| {
                if bar.focus_handle.is_focused(window) && !window.modifiers().modified() {
                    bar.cancel(cx);
                    cx.stop_propagation();
                }
            }))
            .track_focus(&self.focus_handle)
            .on_mouse_down(
                gpui::MouseButton::Left,
                cx.listener(|bar, _, window, cx| window.focus(&bar.focus_handle, cx)),
            )
            .capture_key_down(cx.listener(Self::handle_key))
            .flex()
            .flex_col()
            .gap_2()
            .w_full()
            .p_2()
            .border_1()
            .border_color(theme.neutral.border)
            // Reuse the existing edge so direct keyboard focus never shifts the child buttons.
            .focus_visible(|style| style.border_color(theme.primary.base))
            .bg(theme.neutral.card)
            .child(
                div()
                    .text_sm()
                    .text_color(theme.neutral.text_2)
                    .child(self.composition.clone()),
            )
            .child(div().flex().flex_wrap().gap_1().children(candidates))
            .child(
                div()
                    .flex()
                    .gap_1()
                    .child(previous_page)
                    .child(next_page)
                    .child(commit_selected)
                    .child(commit_literal)
                    .child(cancel),
            )
            .child(
                div()
                    .flex()
                    .justify_between()
                    .text_xs()
                    .text_color(theme.neutral.text_3)
                    .child(format!(
                        "Page {} / {}",
                        self.page + 1,
                        self.page_count().max(1)
                    ))
                    .child("1-9 select · Space candidate · Enter literal · Esc cancel"),
            )
    }
}

fn bounded_page_size(size: usize) -> usize {
    size.clamp(1, 9)
}

fn visible_index(len: usize, page: usize, page_size: usize, position: usize) -> Option<usize> {
    if !(1..=9).contains(&page_size) || position >= page_size {
        return None;
    }
    page.checked_mul(page_size)?
        .checked_add(position)
        .filter(|index| *index < len)
}

#[derive(Debug, PartialEq, Eq)]
enum CandidateCommand {
    Previous,
    Next,
    PreviousPage,
    NextPage,
    Commit,
    Literal,
    Cancel,
    Slot(usize),
}

fn candidate_command(key: &str, modified: bool) -> Option<CandidateCommand> {
    if modified {
        return None;
    }
    Some(match key {
        "left" | "up" => CandidateCommand::Previous,
        "right" | "down" => CandidateCommand::Next,
        "pageup" => CandidateCommand::PreviousPage,
        "pagedown" => CandidateCommand::NextPage,
        "space" | " " => CandidateCommand::Commit,
        "enter" => CandidateCommand::Literal,
        "escape" => CandidateCommand::Cancel,
        key if key.len() == 1 && (b'1'..=b'9').contains(&key.as_bytes()[0]) => {
            CandidateCommand::Slot(usize::from(key.as_bytes()[0] - b'1'))
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{CandidateCommand, bounded_page_size, candidate_command, visible_index};
    #[test]
    fn page_size_cannot_exceed_numbered_slots_or_be_empty() {
        assert_eq!(bounded_page_size(0), 1);
        assert_eq!(bounded_page_size(8), 8);
        assert_eq!(bounded_page_size(usize::MAX), 9);
    }
    #[test]
    fn commits_only_visible_slots_and_handles_overflow() {
        assert_eq!(visible_index(20, 1, 8, 0), Some(8));
        assert_eq!(visible_index(20, 0, 8, 8), None);
        assert_eq!(visible_index(10, 1, 8, 2), None);
        assert_eq!(visible_index(0, 0, 8, 0), None);
        assert_eq!(visible_index(20, usize::MAX, 9, usize::MAX), None);
        assert_eq!(visible_index(20, usize::MAX, 9, 0), None);
        assert_eq!(visible_index(20, 0, 0, 0), None);
    }
    #[test]
    fn keyboard_contract_preserves_editing_and_shortcuts() {
        assert_eq!(
            candidate_command("left", false),
            Some(CandidateCommand::Previous)
        );
        assert_eq!(
            candidate_command("pagedown", false),
            Some(CandidateCommand::NextPage)
        );
        assert_eq!(
            candidate_command("9", false),
            Some(CandidateCommand::Slot(8))
        );
        assert_eq!(
            candidate_command("space", false),
            Some(CandidateCommand::Commit)
        );
        assert_eq!(
            candidate_command("enter", false),
            Some(CandidateCommand::Literal)
        );
        assert_eq!(
            candidate_command("escape", false),
            Some(CandidateCommand::Cancel)
        );
        for key in ["backspace", "0", "a", "tab"] {
            assert_eq!(candidate_command(key, false), None);
        }
        for key in ["1", "left", "enter", "escape", "space"] {
            assert_eq!(candidate_command(key, true), None);
        }
    }

    #[gpui::test]
    fn candidate_bar_retained_tab_stop_preserves_children_and_callbacks(
        cx: &mut gpui::TestAppContext,
    ) {
        use super::*;
        use gpui::{AppContext, Entity, FocusHandle, VisualTestContext};
        use std::{
            cell::{Cell, RefCell},
            rc::Rc,
        };

        struct Page {
            before: FocusHandle,
            bar: Entity<CandidateBar>,
            after: FocusHandle,
            modified: Rc<Cell<usize>>,
        }
        impl Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let modified = self.modified.clone();
                crate::AppWindowFrame::new(
                    "Candidates",
                    div()
                        .flex()
                        .flex_col()
                        .on_key_down(move |event, _, _| {
                            if event.keystroke.modifiers.modified() {
                                modified.set(modified.get() + 1);
                            }
                        })
                        .child(div().id("before").track_focus(&self.before).child("Before"))
                        .child(self.bar.clone())
                        .child(div().id("after").track_focus(&self.after).child("After")),
                )
            }
        }
        fn key(window: &mut VisualTestContext, key: &str) -> Result<(), String> {
            let keystroke = window
                .update(|_, cx| gpui::Keystroke::parse_with_os(key, cx.platform_info().os))
                .map_err(|error| error.to_string())?;
            window.update(|window, cx| {
                window.dispatch_event(
                    gpui::PlatformInput::ModifiersChanged(gpui::ModifiersChangedEvent {
                        modifiers: keystroke.modifiers,
                        ..Default::default()
                    }),
                    cx,
                );
                window.dispatch_keystroke(keystroke.clone(), cx);
            });
            window.run_until_parked();
            window.update(|window, cx| {
                window.dispatch_event(
                    gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                    cx,
                );
                window.draw(cx);
            });
            Ok(())
        }

        cx.update(crate::init_liora);
        let before = cx.update(|cx| cx.focus_handle().tab_stop(true));
        let after = cx.update(|cx| cx.focus_handle().tab_stop(true));
        let bar = cx.new(CandidateBar::new);
        bar.update(cx, |bar, cx| {
            bar.set_composition("literal", cx);
            bar.set_items(vec![CandidateItem::new("candidate")], cx);
        });
        let events = Rc::new(RefCell::new(Vec::new()));
        let subscription = cx.update(|cx| {
            cx.subscribe(&bar, {
                let events = events.clone();
                move |_, event, _| events.borrow_mut().push(event.clone())
            })
        });
        let modified = Rc::new(Cell::new(0));
        let handle = cx.add_window(|_, _| Page {
            before: before.clone(),
            bar: bar.clone(),
            after: after.clone(),
            modified: modified.clone(),
        });
        let mut window = VisualTestContext::from_window(handle.into(), cx);
        let root = cx.update(|cx| bar.read(cx).focus_handle(cx));
        window.update(|window, cx| {
            window.draw(cx);
            window.focus(&before, cx);
        });
        let panel = window.debug_bounds("candidate-bar-panel").unwrap();
        let candidate = window.debug_bounds("candidate-bar-candidate-0").unwrap();
        let assert_panel_border = |window: &mut VisualTestContext, focused: bool| {
            window.update(|window, cx| {
                window.draw(cx);
                let theme = &cx.global::<Config>().theme;
                let color = if focused {
                    theme.primary.base
                } else {
                    theme.neutral.border
                };
                let scale = window.scale_factor();
                let panel = panel.scale(scale);
                // Match the full-width panel edge, independently of child focus styling.
                assert!(
                    window.painted_quads().iter().any(|quad| {
                        quad.background == color.into()
                            && (quad.bounds.left() - panel.left()).0.abs() <= 1.0
                            && (quad.bounds.right() - panel.right()).0.abs() <= 1.0
                            && (quad.content_mask.bounds.top() - panel.top()).0.abs() <= 1.0
                            && quad.content_mask.bounds.size.height.0 <= 2.0 * scale
                    }),
                    "wrong panel border for keyboard focus {focused}"
                );
            });
            assert_eq!(window.debug_bounds("candidate-bar-panel"), Some(panel));
            assert_eq!(
                window.debug_bounds("candidate-bar-candidate-0"),
                Some(candidate)
            );
        };
        assert_panel_border(&mut window, false);
        assert_eq!(key(&mut window, "tab"), Ok(()));
        assert_eq!(
            window.update(|window, cx| window.focused(cx)),
            Some(root.clone())
        );
        assert_panel_border(&mut window, true);

        // A click within the panel keeps keyboard shortcuts available but hides the cue.
        window.simulate_click(
            gpui::point(panel.center().x, panel.top() + gpui::px(12.0)),
            gpui::Modifiers::none(),
        );
        window.update(|window, _| assert!(root.is_focused(window)));
        assert_panel_border(&mut window, false);
        assert_eq!(key(&mut window, "1"), Ok(()));
        assert_eq!(
            &*events.borrow(),
            &[CandidateBarEvent::Selected {
                index: 0,
                value: "candidate".into()
            }]
        );
        events.borrow_mut().clear();
        assert_panel_border(&mut window, true);
        let mut children = Vec::new();
        for _ in 0..6 {
            assert_eq!(key(&mut window, "tab"), Ok(()));
            assert_panel_border(&mut window, false);
            let focused = window.update(|window, cx| window.focused(cx));
            assert!(focused.is_some());
            assert_ne!(focused, Some(root.clone()));
            assert_ne!(focused, Some(before.clone()));
            assert_ne!(focused, Some(after.clone()));
            assert!(!children.contains(&focused));
            children.push(focused);
        }
        assert_eq!(key(&mut window, "tab"), Ok(()));
        assert_eq!(window.update(|window, cx| window.focused(cx)), Some(after));
        for expected in children.iter().rev() {
            assert_eq!(key(&mut window, "shift-tab"), Ok(()));
            assert_eq!(
                window.update(|window, cx| window.focused(cx)).as_ref(),
                expected.as_ref()
            );
        }
        assert_eq!(key(&mut window, "shift-tab"), Ok(()));
        assert_eq!(
            window.update(|window, cx| window.focused(cx)),
            Some(root.clone())
        );
        assert_panel_border(&mut window, true);
        assert_eq!(key(&mut window, "shift-tab"), Ok(()));
        assert_eq!(window.update(|window, cx| window.focused(cx)), Some(before));
        assert_eq!(key(&mut window, "tab"), Ok(()));
        let before_modified = modified.get();
        assert_eq!(key(&mut window, "ctrl-tab"), Ok(()));
        assert_eq!(modified.get(), before_modified + 1);
        assert!(events.borrow().is_empty());
        assert_eq!(key(&mut window, "enter"), Ok(()));
        assert_eq!(
            &*events.borrow(),
            &[CandidateBarEvent::CommittedLiteral {
                composition: "literal".into()
            }]
        );
        assert_eq!(key(&mut window, "tab"), Ok(()));
        assert_eq!(key(&mut window, "enter"), Ok(()));
        assert_eq!(
            &*events.borrow(),
            &[
                CandidateBarEvent::CommittedLiteral {
                    composition: "literal".into()
                },
                CandidateBarEvent::Selected {
                    index: 0,
                    value: "candidate".into()
                },
            ]
        );
        events.borrow_mut().clear();
        bar.update(cx, |bar, cx| {
            bar.page_size(3, cx);
            bar.set_items(
                ["zero", "one", "候选 🦀", "three", "设计 ' notes"]
                    .into_iter()
                    .map(CandidateItem::new)
                    .collect(),
                cx,
            );
        });
        window.update(|window, cx| {
            window.draw(cx);
            window.focus(&root, cx);
        });
        for (stroke, selected) in [
            ("left", 0),
            ("up", 0),
            ("right", 1),
            ("down", 2),
            ("right", 2),
            ("down", 2),
            ("left", 1),
            ("up", 0),
            ("down", 1),
        ] {
            assert_eq!(key(&mut window, stroke), Ok(()));
            assert_eq!(
                cx.update(|cx| bar.read(cx).selected()),
                Some(selected),
                "{stroke}"
            );
            assert!(events.borrow().is_empty(), "{stroke}");
        }
        assert_eq!(key(&mut window, "pagedown"), Ok(()));
        assert_eq!(
            cx.update(|cx| (bar.read(cx).page(), bar.read(cx).selected())),
            (1, Some(0))
        );
        assert_eq!(
            &*events.borrow(),
            &[CandidateBarEvent::PageChanged { page: 1 }]
        );
        events.borrow_mut().clear();
        for stroke in ["right", "down", "right"] {
            assert_eq!(key(&mut window, stroke), Ok(()));
            assert_eq!(cx.update(|cx| bar.read(cx).selected()), Some(1));
        }
        for stroke in ["3", "9", "pagedown"] {
            assert_eq!(key(&mut window, stroke), Ok(()));
            assert!(events.borrow().is_empty(), "{stroke}");
            assert_eq!(
                cx.update(|cx| (bar.read(cx).page(), bar.read(cx).selected())),
                (1, Some(1))
            );
        }
        assert_eq!(key(&mut window, "space"), Ok(()));
        assert_eq!(
            &*events.borrow(),
            &[CandidateBarEvent::Selected {
                index: 4,
                value: "设计 ' notes".into()
            }]
        );
        events.borrow_mut().clear();
        assert_eq!(key(&mut window, "pageup"), Ok(()));
        assert_eq!(
            cx.update(|cx| (bar.read(cx).page(), bar.read(cx).selected())),
            (0, Some(0))
        );
        assert_eq!(
            &*events.borrow(),
            &[CandidateBarEvent::PageChanged { page: 0 }]
        );
        events.borrow_mut().clear();
        assert_eq!(key(&mut window, "pageup"), Ok(()));
        assert!(events.borrow().is_empty());

        for modifier in ["ctrl", "alt", "shift", "cmd", "fn"] {
            for stroke in [
                "left", "right", "up", "down", "pageup", "pagedown", "1", "space", "enter",
                "escape",
            ] {
                let stroke = format!("{modifier}-{stroke}");
                let before = modified.get();
                assert_eq!(key(&mut window, &stroke), Ok(()));
                assert_eq!(modified.get(), before + 1, "{stroke}");
                assert!(events.borrow().is_empty(), "{stroke}");
                assert_eq!(
                    cx.update(|cx| (bar.read(cx).page(), bar.read(cx).selected())),
                    (0, Some(0)),
                    "{stroke}"
                );
                assert_eq!(
                    window.update(|window, cx| window.focused(cx)),
                    Some(root.clone()),
                    "{stroke}"
                );
            }
        }
        bar.update(cx, |bar, cx| bar.select(1, cx));
        window.update(|window, cx| window.draw(cx));
        assert_eq!(key(&mut window, "tab"), Ok(()));
        let child = window.update(|window, cx| window.focused(cx));
        assert!(child.is_some());
        assert_ne!(child, Some(root.clone()));
        for stroke in [
            "left", "right", "up", "down", "pageup", "pagedown", "1", "9", "escape",
        ] {
            assert_eq!(key(&mut window, stroke), Ok(()));
            assert!(events.borrow().is_empty(), "{stroke}");
            assert_eq!(
                cx.update(|cx| (bar.read(cx).page(), bar.read(cx).selected())),
                (0, Some(1)),
                "{stroke}"
            );
            assert_eq!(
                window.update(|window, cx| window.focused(cx)),
                child,
                "{stroke}"
            );
        }
        assert_eq!(key(&mut window, "space"), Ok(()));
        assert_eq!(
            &*events.borrow(),
            &[CandidateBarEvent::Selected {
                index: 0,
                value: "zero".into()
            }]
        );
        events.borrow_mut().clear();

        bar.update(cx, |bar, cx| {
            bar.set_composition("", cx);
            bar.set_items(Vec::new(), cx);
        });
        window.update(|window, cx| {
            window.draw(cx);
            window.focus(&root, cx);
        });
        for stroke in [
            "left", "right", "up", "down", "pageup", "pagedown", "1", "9", "space",
        ] {
            assert_eq!(key(&mut window, stroke), Ok(()));
            assert!(events.borrow().is_empty(), "{stroke}");
            assert_eq!(
                cx.update(|cx| (bar.read(cx).page(), bar.read(cx).selected())),
                (0, None),
                "{stroke}"
            );
        }
        assert_eq!(key(&mut window, "enter"), Ok(()));
        assert_eq!(
            &*events.borrow(),
            &[CandidateBarEvent::CommittedLiteral {
                composition: "".into()
            }]
        );
        events.borrow_mut().clear();
        assert_eq!(key(&mut window, "escape"), Ok(()));
        assert_eq!(&*events.borrow(), &[CandidateBarEvent::Cancelled]);
        drop(subscription);
    }

    #[gpui::test]
    fn clicking_visible_candidate_emits_host_selection(cx: &mut gpui::TestAppContext) {
        use super::{CandidateBar, CandidateBarEvent, CandidateItem};
        use gpui::{AppContext, Entity, IntoElement, Render, VisualTestContext, Window};
        use std::{cell::RefCell, rc::Rc};

        struct Surface(Entity<CandidateBar>);

        impl Render for Surface {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                self.0.clone()
            }
        }

        cx.update(crate::init_liora);
        let bar = cx.new(CandidateBar::new);
        bar.update(cx, |bar, cx| {
            bar.set_items(
                vec![
                    CandidateItem::new("first"),
                    CandidateItem::new("chosen 候选"),
                ],
                cx,
            );
        });
        let events = Rc::new(RefCell::new(Vec::new()));
        let subscription = cx.update(|cx| {
            cx.subscribe(&bar, {
                let events = events.clone();
                move |_, event, _| events.borrow_mut().push(event.clone())
            })
        });
        let handle = cx.add_window(|_, _| Surface(bar.clone()));
        let mut window = VisualTestContext::from_window(handle.into(), cx);
        window.update(|window, cx| window.draw(cx));
        let bounds = window.debug_bounds("candidate-bar-candidate-1");
        assert!(
            bounds.is_some(),
            "second visible candidate must be hittable"
        );
        if let Some(bounds) = bounds {
            window.simulate_click(bounds.center(), gpui::Modifiers::none());
        }
        assert_eq!(
            &*events.borrow(),
            &[CandidateBarEvent::Selected {
                index: 1,
                value: "chosen 候选".into(),
            }]
        );
        drop(subscription);
        cx.quit();
    }

    #[gpui::test]
    fn focused_host_replacement_resets_page_and_commits_only_current_candidates(
        cx: &mut gpui::TestAppContext,
    ) {
        focused_host_replacement_resets_page_and_commits_only_current_candidates_inner(cx)
            .expect("candidate bar host replacement test failed");
    }

    fn focused_host_replacement_resets_page_and_commits_only_current_candidates_inner(
        cx: &mut gpui::TestAppContext,
    ) -> Result<(), Box<dyn std::error::Error>> {
        use super::{CandidateBar, CandidateBarEvent, CandidateItem};
        use gpui::{AppContext, Entity, Focusable, IntoElement, Render, VisualTestContext, Window};
        use std::{cell::RefCell, rc::Rc};

        struct Surface(Entity<CandidateBar>);
        impl Render for Surface {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                self.0.clone()
            }
        }

        fn key(
            window: &mut VisualTestContext,
            key: &str,
        ) -> Result<(), Box<dyn std::error::Error>> {
            let keystroke = window
                .update(|_, cx| gpui::Keystroke::parse_with_os(key, cx.platform_info().os))?;
            window.update(|window, cx| window.dispatch_keystroke(keystroke.clone(), cx));
            window.run_until_parked();
            window.update(|window, cx| {
                window.dispatch_event(
                    gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                    cx,
                );
                window.draw(cx);
            });
            Ok(())
        }

        cx.update(crate::init_liora);
        let bar = cx.new(CandidateBar::new);
        bar.update(cx, |bar, cx| {
            bar.page_size(2, cx);
            bar.set_items(
                ["old-alpha", "old-beta", "old-gamma", "old-delta"]
                    .into_iter()
                    .map(CandidateItem::new)
                    .collect(),
                cx,
            );
        });
        let root = cx.update(|cx| bar.read(cx).focus_handle(cx));
        let events = Rc::new(RefCell::new(Vec::new()));
        let subscription = cx.update(|cx| {
            cx.subscribe(&bar, {
                let events = events.clone();
                move |_, event, _| events.borrow_mut().push(event.clone())
            })
        });
        let handle = cx.add_window(|_, _| Surface(bar.clone()));
        let mut window = VisualTestContext::from_window(handle.into(), cx);
        window.update(|window, cx| {
            window.draw(cx);
            window.focus(&root, cx);
        });
        key(&mut window, "pagedown")?;
        key(&mut window, "right")?;
        assert_eq!(
            cx.update(|cx| (bar.read(cx).page(), bar.read(cx).selected())),
            (1, Some(1))
        );
        assert_eq!(
            &*events.borrow(),
            &[CandidateBarEvent::PageChanged { page: 1 }]
        );

        bar.update(cx, |bar, cx| {
            bar.set_items(
                vec![
                    CandidateItem::new("fresh-first"),
                    CandidateItem::new("fresh-second"),
                ],
                cx,
            );
        });
        window.update(|window, cx| window.draw(cx));
        assert_eq!(
            cx.update(|cx| (bar.read(cx).page(), bar.read(cx).selected())),
            (0, Some(0))
        );
        assert_eq!(
            window.update(|window, cx| window.focused(cx)),
            Some(root.clone())
        );
        key(&mut window, "2")?;
        let expected = [
            CandidateBarEvent::PageChanged { page: 1 },
            CandidateBarEvent::Selected {
                index: 1,
                value: "fresh-second".into(),
            },
        ];
        assert_eq!(&*events.borrow(), &expected);

        bar.update(cx, |bar, cx| {
            bar.set_items(Vec::new(), cx);
            bar.set_composition("latest literal", cx);
        });
        window.update(|window, cx| window.draw(cx));
        assert_eq!(
            cx.update(|cx| (bar.read(cx).page(), bar.read(cx).selected())),
            (0, None)
        );
        key(&mut window, "1")?;
        key(&mut window, "space")?;
        assert_eq!(&*events.borrow(), &expected);
        key(&mut window, "enter")?;
        assert_eq!(
            &*events.borrow(),
            &[
                expected[0].clone(),
                expected[1].clone(),
                CandidateBarEvent::CommittedLiteral {
                    composition: "latest literal".into(),
                },
            ]
        );
        assert_eq!(window.update(|window, cx| window.focused(cx)), Some(root));
        drop(subscription);
        cx.quit();
        Ok(())
    }

    #[gpui::test]
    fn action_buttons_emit_host_owned_events_and_keep_candidate_state(
        cx: &mut gpui::TestAppContext,
    ) {
        use super::{CandidateBar, CandidateBarEvent, CandidateItem};
        use gpui::{AppContext, Entity, Focusable, IntoElement, Render, VisualTestContext, Window};
        use std::{cell::RefCell, rc::Rc};

        struct Surface(Entity<CandidateBar>);

        impl Render for Surface {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                self.0.clone()
            }
        }

        fn click(window: &mut VisualTestContext, selector: &'static str) -> Result<(), String> {
            let bounds = window
                .debug_bounds(selector)
                .ok_or_else(|| format!("missing measured element: {selector}"))?;
            window.simulate_click(bounds.center(), gpui::Modifiers::none());
            window.update(|window, cx| window.draw(cx));
            Ok(())
        }

        cx.update(crate::init_liora);
        let bar = cx.new(CandidateBar::new);
        bar.update(cx, |bar, cx| {
            bar.set_composition("compose", cx);
            bar.page_size(2, cx);
            bar.set_items(
                vec![
                    CandidateItem::new("alpha").annotated("alpha-note"),
                    CandidateItem::new("beta"),
                    CandidateItem::new("gamma"),
                    CandidateItem::new("delta"),
                    CandidateItem::new("epsilon"),
                ],
                cx,
            );
        });
        let root = cx.update(|cx| bar.read(cx).focus_handle(cx));
        let events = Rc::new(RefCell::new(Vec::new()));
        let subscription = cx.update(|cx| {
            cx.subscribe(&bar, {
                let events = events.clone();
                move |_, event, _| events.borrow_mut().push(event.clone())
            })
        });
        let handle = cx.add_window(|_, _| Surface(bar.clone()));
        let mut window = VisualTestContext::from_window(handle.into(), cx);
        window.update(|window, cx| window.draw(cx));
        assert_eq!(
            cx.update(|cx| (
                bar.read(cx).page(),
                bar.read(cx).selected(),
                bar.read(cx).page_count()
            )),
            (0, Some(0), 3)
        );

        assert_eq!(click(&mut window, "candidate-bar-candidate-0"), Ok(()));
        assert_eq!(
            window.update(|window, cx| window.focused(cx)),
            Some(root.clone()),
            "pointer activation must leave focus on the CandidateBar root"
        );
        assert_eq!(
            &*events.borrow(),
            &[CandidateBarEvent::Selected {
                index: 0,
                value: "alpha".into(),
            }],
            "annotated candidate must commit its value, not its annotation"
        );

        assert_eq!(click(&mut window, "candidate-bar-next-page"), Ok(()));
        assert_eq!(
            cx.update(|cx| (bar.read(cx).page(), bar.read(cx).selected())),
            (1, Some(0))
        );
        assert_eq!(click(&mut window, "candidate-bar-next-page"), Ok(()));
        assert_eq!(
            cx.update(|cx| (bar.read(cx).page(), bar.read(cx).selected())),
            (2, Some(0))
        );
        assert_eq!(click(&mut window, "candidate-bar-next-page"), Ok(()));
        assert_eq!(
            cx.update(|cx| (bar.read(cx).page(), bar.read(cx).selected())),
            (2, Some(0)),
            "next-page button must be a no-op on the final page"
        );
        assert_eq!(click(&mut window, "candidate-bar-previous-page"), Ok(()));
        bar.update(cx, |bar, cx| bar.select(1, cx));
        window.update(|window, cx| window.draw(cx));
        assert_eq!(click(&mut window, "candidate-bar-commit-selected"), Ok(()));
        assert_eq!(click(&mut window, "candidate-bar-commit-literal"), Ok(()));
        assert_eq!(click(&mut window, "candidate-bar-cancel"), Ok(()));
        assert_eq!(click(&mut window, "candidate-bar-previous-page"), Ok(()));
        assert_eq!(click(&mut window, "candidate-bar-previous-page"), Ok(()));
        assert_eq!(click(&mut window, "candidate-bar-candidate-0"), Ok(()));
        assert_eq!(click(&mut window, "candidate-bar-commit-literal"), Ok(()));
        assert_eq!(
            cx.update(|cx| (
                bar.read(cx).page(),
                bar.read(cx).selected(),
                bar.read(cx).page_count()
            )),
            (0, Some(0), 3)
        );
        assert_eq!(
            &*events.borrow(),
            &[
                CandidateBarEvent::Selected {
                    index: 0,
                    value: "alpha".into(),
                },
                CandidateBarEvent::PageChanged { page: 1 },
                CandidateBarEvent::PageChanged { page: 2 },
                CandidateBarEvent::PageChanged { page: 1 },
                CandidateBarEvent::Selected {
                    index: 3,
                    value: "delta".into(),
                },
                CandidateBarEvent::CommittedLiteral {
                    composition: "compose".into(),
                },
                CandidateBarEvent::Cancelled,
                CandidateBarEvent::PageChanged { page: 0 },
                CandidateBarEvent::Selected {
                    index: 0,
                    value: "alpha".into(),
                },
                CandidateBarEvent::CommittedLiteral {
                    composition: "compose".into(),
                },
            ],
            "controls must emit only their owner's events and preserve host state"
        );
        drop(subscription);
        cx.quit();
    }
}
