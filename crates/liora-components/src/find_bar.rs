//! Native GPUI find bar inspired by desktop find-in-page controls.
//!
//! The component owns query input and navigation events only. Match calculation,
//! text indexing, and scrolling remain with the host surface.
//!
//! Focus with [`FindBar::focus`] or [`Focusable`]. Enter requests the next match,
//! Shift-Enter the previous match, and Escape closes. Native marked composition
//! and modified shortcuts remain with the input. Cursor-only notifications do
//! not invalidate host-provided match status or emit a query change.
//! Programmatic `set_query` invalidates status synchronously, so a subsequent
//! `set_match_status` in the same update is retained. For native edits, provide
//! status in response to `QueryChanged`, after the input notification is observed.

use crate::{Button, Input};
use gpui::{
    App, Context, Entity, EntityInputHandler, EventEmitter, FocusHandle, Focusable, IntoElement,
    KeyDownEvent, Render, SharedString, Window, div, prelude::*,
};
use liora_core::Config;
use liora_icons_lucide::IconName;

gpui::actions!(
    find_bar,
    [
        /// Keyboard action that closes the find bar.
        CloseFind
    ]
);

/// Events emitted by [`FindBar`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FindBarEvent {
    /// The host should recompute matches for this query.
    QueryChanged {
        /// Updated query text.
        query: SharedString,
    },
    /// The host should reveal the previous match.
    Previous,
    /// The host should reveal the next match.
    Next,
    /// The host should close or hide the find surface.
    Closed,
}

/// Compact native query bar for document, editor, and PDF surfaces.
pub struct FindBar {
    id: SharedString,
    input: Entity<Input>,
    match_status: SharedString,
    last_emitted_query: SharedString,
    _input_subscription: gpui::Subscription,
}

impl EventEmitter<FindBarEvent> for FindBar {}

impl FindBar {
    /// Registers the scoped Escape binding; called by `init_liora`.
    pub fn register_key_bindings(cx: &mut App) {
        cx.bind_keys([gpui::KeyBinding::new("escape", CloseFind, Some("FindBar"))]);
    }

    /// Creates an empty find bar with a native GPUI input.
    pub fn new(cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| {
            Input::new("", cx)
                .id("liora-find-query")
                .placeholder("Find in page")
                .clearable(true)
                .icon_suffix(IconName::Search)
                .min_rows(1)
        });
        let input_subscription = cx.observe(&input, |bar, _, cx| bar.sync_query(cx));
        Self {
            id: liora_core::unique_id("find-bar"),
            input,
            match_status: "".into(),
            last_emitted_query: "".into(),
            _input_subscription: input_subscription,
        }
    }

    /// Returns the native query input entity for host-side customization.
    pub fn input(&self) -> Entity<Input> {
        self.input.clone()
    }
    /// Returns the current query.
    pub fn query(&self, cx: &App) -> SharedString {
        self.input.read(cx).value()
    }

    /// Replaces the query and emits `QueryChanged` before returning if it changed.
    pub fn set_query(&mut self, query: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.input
            .update(cx, |input, cx| input.set_value(query.into(), cx));
        self.sync_query(cx);
    }

    /// Focuses the native query field on the next window turn.
    pub fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        let handle = self.input.read(cx).focus_handle(cx);
        window.defer(cx, move |window, cx| window.focus(&handle, cx));
    }

    /// Shows host-provided match information, such as `2 of 9` or `No results`.
    pub fn set_match_status(&mut self, status: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.match_status = status.into();
        cx.notify();
    }

    /// Requests the previous host-side match.
    pub fn previous(&self, cx: &mut Context<Self>) {
        cx.emit(FindBarEvent::Previous);
    }
    /// Requests the next host-side match.
    pub fn next(&self, cx: &mut Context<Self>) {
        cx.emit(FindBarEvent::Next);
    }
    /// Requests that the host hide the find surface.
    pub fn close(&self, cx: &mut Context<Self>) {
        cx.emit(FindBarEvent::Closed);
    }
    fn sync_query(&mut self, cx: &mut Context<Self>) {
        let query = self.query(cx);
        if update_query(&mut self.last_emitted_query, &query) {
            self.match_status = "".into();
            cx.emit(FindBarEvent::QueryChanged { query });
            cx.notify();
        }
    }
    fn handle_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.handle_command(
            event.keystroke.key.as_str(),
            event.keystroke.modifiers,
            window,
            cx,
        );
    }
    fn handle_command(
        &mut self,
        key: &str,
        modifiers: gpui::Modifiers,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(command) = find_command(
            key,
            modifiers.shift,
            modifiers.control || modifiers.alt || modifiers.platform || modifiers.function,
        ) else {
            return;
        };
        // Enter belongs to the focused child button. Escape closes from anywhere in this scoped bar.
        if key != "escape" && !self.focus_handle(cx).is_focused(window) {
            return;
        }
        let composing = self.input.update(cx, |input, cx| {
            input.marked_text_range(window, cx).is_some()
        });
        if composing {
            if key == "enter" {
                cx.stop_propagation();
            }
            return;
        }
        cx.emit(command);
        cx.stop_propagation();
    }
}

impl Focusable for FindBar {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.input.read(cx).focus_handle(cx)
    }
}

impl Render for FindBar {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let entity = cx.entity().clone();
        let previous = Button::new("Prev").small().text().on_click({
            let entity = entity.clone();
            move |_, _, cx| {
                let _ = entity.update(cx, |bar, cx| bar.previous(cx));
            }
        });
        let next = Button::new("Next").small().text().on_click({
            let entity = entity.clone();
            move |_, _, cx| {
                let _ = entity.update(cx, |bar, cx| bar.next(cx));
            }
        });
        let close = Button::new("Close")
            .small()
            .text()
            .on_click(move |_, _, cx| {
                let _ = entity.update(cx, |bar, cx| bar.close(cx));
            });
        #[cfg(test)]
        let previous = previous.id("findbar-previous");
        #[cfg(test)]
        let next = next.id("findbar-next");
        #[cfg(test)]
        let close = close.id("findbar-close");
        // Give the editor the remaining space after the status and navigation controls.
        let query = div().flex_1().min_w_0().child(self.input.clone());
        #[cfg(test)]
        let query = query.debug_selector(|| "liora-find-query".to_string());
        div()
            .id(self.id.clone())
            .key_context("FindBar")
            .on_action(cx.listener(|bar, _: &CloseFind, window, cx| {
                bar.handle_command("escape", window.modifiers(), window, cx);
            }))
            .capture_key_down(cx.listener(Self::handle_key))
            // Bound actions run before raw key capture in GPUI.
            .capture_action(cx.listener(|bar, _: &crate::input::Enter, window, cx| {
                bar.handle_command("enter", window.modifiers(), window, cx);
            }))
            .flex()
            .items_center()
            .gap_2()
            .w_full()
            .p_2()
            .border_1()
            .border_color(theme.neutral.border)
            .bg(theme.neutral.card)
            .child(query)
            .child(
                div()
                    .flex_none()
                    .text_sm()
                    .text_color(theme.neutral.text_2)
                    .child(self.match_status.clone()),
            )
            .child(previous)
            .child(next)
            .child(close)
    }
}

fn update_query(previous: &mut SharedString, query: &SharedString) -> bool {
    if previous == query {
        return false;
    }
    *previous = query.clone();
    true
}

fn find_command(key: &str, shift: bool, modified: bool) -> Option<FindBarEvent> {
    if modified {
        return None;
    }
    match key {
        "enter" if shift => Some(FindBarEvent::Previous),
        "enter" => Some(FindBarEvent::Next),
        "escape" => Some(FindBarEvent::Closed),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{FindBar, FindBarEvent, find_command, update_query};
    #[gpui::test]
    fn escape_closes_after_keyboard_navigation_to_a_button(cx: &mut gpui::TestAppContext) {
        use gpui::{Focusable, VisualTestContext};
        use std::{cell::RefCell, rc::Rc};

        cx.update(crate::init_liora);
        let handle = cx.add_window(|_, cx| FindBar::new(cx));
        let bar = handle.root(cx).unwrap();
        let events = Rc::new(RefCell::new(Vec::new()));
        let _subscription = cx.update(|cx| {
            let events = events.clone();
            cx.subscribe(&bar, move |_, event, _| {
                events.borrow_mut().push(event.clone())
            })
        });
        let mut window = VisualTestContext::from_window(handle.into(), cx);
        window.update(|window, cx| {
            window.draw(cx);
            window.focus(&bar.read(cx).focus_handle(cx), cx);
            window.draw(cx);
            window.focus_next(cx);
            window.draw(cx);
            assert!(!bar.read(cx).focus_handle(cx).is_focused(window));
        });
        // A child button handles its own Enter, but Escape belongs to the bar.
        window.simulate_keystrokes("enter escape");
        assert_eq!(
            *events.borrow(),
            [FindBarEvent::Previous, FindBarEvent::Closed]
        );
    }

    #[test]
    fn function_enter_preserves_host_shortcut_without_navigating() {
        use gpui::{
            AppContext, Context, Entity, Focusable, IntoElement, ModifiersChangedEvent,
            PlatformInput, Render, TestAppContext, VisualTestContext, Window, div, prelude::*, px,
            size,
        };
        use std::{cell::Cell, cell::RefCell, rc::Rc};

        struct Surface(Entity<FindBar>, Rc<Cell<usize>>);
        impl Render for Surface {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let shortcuts = self.1.clone();
                div()
                    .on_key_down(move |event, _, _| {
                        if event.keystroke.key == "enter" && event.keystroke.modifiers.function {
                            shortcuts.set(shortcuts.get() + 1);
                        }
                    })
                    .child(self.0.clone())
            }
        }

        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let bar = app.new(FindBar::new);
        let events = Rc::new(RefCell::new(Vec::new()));
        let _subscription = app.update(|cx| {
            let events = events.clone();
            cx.subscribe(&bar, move |_, event, _| {
                events.borrow_mut().push(event.clone())
            })
        });
        let shortcuts = Rc::new(Cell::new(0));
        let handle = app.open_window(size(px(640.), px(200.)), |_, _| {
            Surface(bar.clone(), shortcuts.clone())
        });
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            window.draw(cx);
            window.focus(&bar.read(cx).focus_handle(cx), cx);
            window.draw(cx);
        });
        for key in ["enter", "shift-enter", "fn-enter"] {
            window.update(|window, cx| {
                let stroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap();
                window.dispatch_event(
                    PlatformInput::ModifiersChanged(ModifiersChangedEvent {
                        modifiers: stroke.modifiers,
                        ..Default::default()
                    }),
                    cx,
                );
                window.dispatch_keystroke(stroke, cx);
            });
        }
        assert_eq!(
            *events.borrow(),
            [FindBarEvent::Next, FindBarEvent::Previous]
        );
        assert_eq!(shortcuts.get(), 1, "Fn-Enter must reach the host shortcut");
        app.update(|cx| assert_eq!(bar.read(cx).query(cx).as_ref(), ""));
        app.quit();
    }

    #[test]
    fn rendered_pointer_controls_emit_navigation_without_changing_query_or_host_status()
    -> Result<(), Box<dyn std::error::Error>> {
        use gpui::{TestAppContext, VisualTestContext};
        use std::{cell::RefCell, rc::Rc};

        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let handle = app.add_window(|_, cx| FindBar::new(cx));
        let bar = handle.root(&mut app).map_err(|error| error.to_string())?;
        let host_status = Rc::new(RefCell::new(gpui::SharedString::from("1 of 2")));
        app.update(|cx| {
            bar.update(cx, |bar, cx| {
                bar.set_query("needle", cx);
                bar.set_match_status(host_status.borrow().clone(), cx);
            });
        });
        let events = Rc::new(RefCell::new(Vec::new()));
        let observed = events.clone();
        let status_projection = host_status.clone();
        let subscription = app.update(|cx| {
            cx.subscribe(&bar, move |_, event: &FindBarEvent, _| {
                if matches!(event, FindBarEvent::QueryChanged { .. }) {
                    *status_projection.borrow_mut() = "Index pending".into();
                }
                observed.borrow_mut().push(event.clone());
            })
        });
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            window.activate_window();
            window.draw(cx);
        });
        let field = window
            .debug_bounds("liora-find-query")
            .ok_or("missing query input")?;
        assert!(
            field.size.width > gpui::px(150.),
            "the placeholder must fit"
        );
        for (index, selector) in ["findbar-previous", "findbar-next", "findbar-close"]
            .into_iter()
            .enumerate()
        {
            let button = window
                .debug_bounds(selector)
                .ok_or("missing rendered FindBar button")?;
            assert!(button.size.width > gpui::px(0.0) && button.size.height > gpui::px(0.0));
            window.simulate_click(button.center(), gpui::Modifiers::none());
            window.update(|window, cx| window.draw(cx));
            assert_eq!(
                *events.borrow(),
                [
                    FindBarEvent::Previous,
                    FindBarEvent::Next,
                    FindBarEvent::Closed
                ][..=index]
            );
            assert_eq!(
                bar.read_with(&app, |bar, cx| bar.query(cx)).as_ref(),
                "needle"
            );
            assert_eq!(host_status.borrow().as_ref(), "1 of 2");
        }
        drop(subscription);
        app.quit();
        Ok(())
    }

    #[test]
    fn query_notifications_ignore_cursor_and_unchanged_values() {
        let mut query = "".into();
        assert!(!update_query(&mut query, &"".into()));
        assert!(update_query(&mut query, &"needle".into()));
        assert!(!update_query(&mut query, &"needle".into()));
        assert!(update_query(&mut query, &"".into()));
    }
    #[test]
    fn find_navigation_keeps_modified_shortcuts_native() {
        assert_eq!(
            find_command("enter", false, false),
            Some(FindBarEvent::Next)
        );
        assert_eq!(
            find_command("enter", true, false),
            Some(FindBarEvent::Previous)
        );
        assert_eq!(
            find_command("escape", false, false),
            Some(FindBarEvent::Closed)
        );
        assert_eq!(find_command("enter", false, true), None);
        assert_eq!(find_command("a", false, false), None);
    }
}
