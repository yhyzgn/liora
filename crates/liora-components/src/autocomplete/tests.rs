use super::*;
use gpui::MouseButton;
use std::{cell::Cell, error::Error, io, rc::Rc};

type TestResult = Result<(), Box<dyn Error>>;

gpui::actions!(autocomplete_test, [ParentEscape]);

struct LifetimeTestSurface(Entity<Autocomplete>);

impl Render for LifetimeTestSurface {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        gpui::div().size_full().child(self.0.clone())
    }
}

#[test]
fn autocomplete_releases_after_window_removal() -> TestResult {
    let mut app = gpui::TestAppContext::single();
    app.update(crate::init_liora);
    let autocomplete = app.new(|cx| Autocomplete::from_values(vec!["rust"], cx));
    let weak = autocomplete.downgrade();
    let handle = app.add_window(move |_, _| LifetimeTestSurface(autocomplete));
    let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, cx| window.draw(cx));
    assert!(weak.read_with(&app, |this, _| this.last_bounds.is_some())?);

    window.update(|window, _| window.remove_window());
    drop(window);
    app.run_until_parked();

    assert!(
        weak.upgrade().is_none(),
        "Autocomplete retained after window removal"
    );
    app.quit();
    Ok(())
}

struct PopupPolicySurface {
    autocomplete: Entity<Autocomplete>,
    neighbor_clicks: std::rc::Rc<std::cell::Cell<usize>>,
}

impl Render for PopupPolicySurface {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let clicks = self.neighbor_clicks.clone();
        gpui::div()
            .relative()
            .size_full()
            .child(self.autocomplete.clone())
            // Mirror the focusable action covered by the first Gallery suggestion.
            .child(
                gpui::div()
                    .absolute()
                    .left_0()
                    .top(px(40.0))
                    .debug_selector(|| "covered-action".into())
                    .child(crate::Button::new("Focus autocomplete")),
            )
            .child(
                gpui::div()
                    .absolute()
                    .left(px(320.0))
                    .top_0()
                    .w(px(120.0))
                    .h(px(32.0))
                    .on_mouse_down(MouseButton::Left, move |_, _, _| {
                        clicks.set(clicks.get() + 1);
                    }),
            )
            .child(crate::PortalLayer)
    }
}

struct AutocompleteKeyboardSurface {
    controls: Vec<Entity<Autocomplete>>,
    after: Option<FocusHandle>,
    parent_escapes: Rc<Cell<usize>>,
}

impl Render for AutocompleteKeyboardSurface {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let parent_escapes = self.parent_escapes.clone();
        let mut surface = gpui::div()
            .relative()
            .size_full()
            .on_action(move |_: &ParentEscape, _, _| parent_escapes.set(parent_escapes.get() + 1));
        for (index, autocomplete) in self.controls.iter().enumerate() {
            surface = surface.child(
                gpui::div()
                    .absolute()
                    .left(px(index as f32 * 320.0))
                    .top_0()
                    .child(autocomplete.clone()),
            );
        }
        if let Some(after) = &self.after {
            surface = surface.child(
                gpui::div()
                    .absolute()
                    .left(px(self.controls.len() as f32 * 320.0))
                    .top_0()
                    .w(px(80.0))
                    .h(px(34.0))
                    .track_focus(after),
            );
        }
        surface.child(crate::PortalLayer)
    }
}

#[test]
fn public_focus_preserves_text_replacement_escape_and_pointer_selection() -> TestResult {
    let mut app = gpui::TestAppContext::single();
    app.update(crate::init_liora);
    let selections = Rc::new(std::cell::RefCell::new(Vec::new()));
    let selected = selections.clone();
    let autocomplete = app.new(|cx| {
        let owner = cx.weak_entity();
        Autocomplete::from_values(vec!["rust", "gpui"], cx).on_select(move |item, _, cx| {
            let state = owner.upgrade().map(|control| {
                let control = control.read(cx);
                (control.value(cx), control.is_open)
            });
            assert_eq!(state.as_ref().map(|(value, _)| value), Some(&item.value));
            assert!(matches!(state, Some((_, false))));
            selected.borrow_mut().push(item.value);
        })
    });
    let root = autocomplete.clone();
    let neighbor_clicks = Rc::new(Cell::new(0));
    let clicks = neighbor_clicks.clone();
    let handle = app.add_window(move |_, _| PopupPolicySurface {
        autocomplete: root,
        neighbor_clicks: clicks,
    });
    let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, _| window.activate_window());
    window.run_until_parked();
    window.update(|window, cx| {
        window.draw(cx);
        autocomplete.focus_handle(cx).focus(window, cx);
        assert!(
            autocomplete
                .read(cx)
                .input
                .focus_handle(cx)
                .is_focused(window)
        );
    });
    window.update(|window, cx| window.draw(cx));
    window.simulate_keystrokes("r u s x shift-left t");
    assert_eq!(
        autocomplete.read_with(&app, |this, cx| this.value(cx)),
        "rust"
    );
    window.update(|window, cx| window.draw(cx));
    assert!(autocomplete.read_with(&app, |this, _| this.is_open));
    window.simulate_keystrokes("escape");
    assert!(!autocomplete.read_with(&app, |this, _| this.is_open));
    assert!(selections.borrow().is_empty());
    window.simulate_keystrokes("backspace");
    window.update(|window, cx| window.draw(cx));
    window.simulate_keystrokes("down");
    window.update(|window, cx| window.draw(cx));
    window.simulate_keystrokes("enter");
    assert_eq!(*selections.borrow(), ["rust"]);
    assert!(!autocomplete.read_with(&app, |this, _| this.is_open));
    window.simulate_keystrokes("ctrl-a g");
    window.update(|window, cx| window.draw(cx));
    let suggestion = window
        .debug_bounds("autocomplete-option-0")
        .ok_or_else(|| io::Error::other("missing reopened suggestion"))?;
    window.simulate_click(suggestion.center(), gpui::Modifiers::none());
    assert_eq!(
        autocomplete.read_with(&app, |this, cx| this.value(cx)),
        "gpui"
    );
    assert_eq!(*selections.borrow(), ["rust", "gpui"]);
    window.update(|window, cx| assert!(autocomplete.focus_handle(cx).is_focused(window)));
    assert!(!autocomplete.read_with(&app, |this, _| this.is_open));
    window.simulate_click(gpui::point(px(340.0), px(16.0)), gpui::Modifiers::none());
    assert_eq!(neighbor_clicks.get(), 1);
    app.quit();
    Ok(())
}

#[test]
fn pointer_release_requires_the_original_suggestion_and_query() -> TestResult {
    let mut app = gpui::TestAppContext::single();
    app.update(crate::init_liora);
    let selections = Rc::new(Cell::new(0));
    let selected = selections.clone();
    let autocomplete = app.new(|cx| {
        Autocomplete::from_values(vec!["rust", "ruby"], cx)
            .on_select(move |_, _, _| selected.set(selected.get() + 1))
    });
    let root = autocomplete.clone();
    let handle = app.add_window(move |_, _| PopupPolicySurface {
        autocomplete: root,
        neighbor_clicks: Rc::new(Cell::new(0)),
    });
    let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, _| window.activate_window());
    window.run_until_parked();
    window.update(|window, cx| window.draw(cx));
    let mods = gpui::Modifiers::none();
    window.simulate_click(gpui::point(px(12.0), px(12.0)), mods);
    window.simulate_input("r");
    window.update(|window, cx| window.draw(cx));
    let row = window
        .debug_bounds("autocomplete-option-0")
        .ok_or_else(|| io::Error::other("missing candidate"))?
        .center();
    let action = window
        .debug_bounds("covered-action")
        .ok_or_else(|| io::Error::other("missing covered action"))?;
    let row = gpui::point(px(24.0), row.y);
    assert!(action.contains(&row));
    let outside = gpui::point(px(340.0), px(16.0));
    window.simulate_mouse_down(row, MouseButton::Left, mods);
    window.update(|window, cx| assert!(autocomplete.focus_handle(cx).is_focused(window)));
    assert_eq!(selections.get(), 0);
    window.simulate_mouse_move(outside, MouseButton::Left, mods);
    window.simulate_mouse_up(outside, MouseButton::Left, mods);
    assert_eq!(autocomplete.read_with(&app, |this, cx| this.value(cx)), "r");
    assert_eq!(selections.get(), 0);

    // A row may be reused at exactly the same position under the pointer.
    window.simulate_mouse_down(row, MouseButton::Left, mods);
    autocomplete.update(&mut app, |this, cx| {
        this.set_items(vec![AutocompleteItem::new("ruby")], cx)
    });
    window.update(|window, cx| window.draw(cx));
    window.simulate_mouse_up(row, MouseButton::Left, mods);
    assert_eq!(selections.get(), 0);
    window.simulate_mouse_down(row, MouseButton::Left, mods);
    window.simulate_input("u");
    window.update(|window, cx| window.draw(cx));
    window.simulate_mouse_up(row, MouseButton::Left, mods);
    assert_eq!(selections.get(), 0);
    assert_eq!(
        autocomplete.read_with(&app, |this, cx| this.value(cx)),
        "ru"
    );
    window.simulate_click(row, mods);
    assert_eq!(selections.get(), 1);
    assert_eq!(
        autocomplete.read_with(&app, |this, cx| this.value(cx)),
        "ruby"
    );
    window.update(|window, cx| window.draw(cx));
    window.simulate_keystrokes("ctrl-a g p");
    assert_eq!(
        autocomplete.read_with(&app, |this, cx| this.value(cx)),
        "gp"
    );
    app.quit();
    Ok(())
}

#[test]
fn composing_hides_the_popup_until_the_input_method_commits() {
    let mut app = gpui::TestAppContext::single();
    app.update(crate::init_liora);
    let autocomplete = app.new(|cx| Autocomplete::from_values(vec!["rust"], cx));
    let root = autocomplete.clone();
    let handle = app.add_window(move |_, _| PopupPolicySurface {
        autocomplete: root,
        neighbor_clicks: Rc::new(Cell::new(0)),
    });
    let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, _| window.activate_window());
    window.run_until_parked();
    window.update(|window, cx| window.draw(cx));
    window.simulate_click(gpui::point(px(12.0), px(12.0)), gpui::Modifiers::none());
    window.update(|window, cx| window.draw(cx));
    assert!(window.debug_bounds("autocomplete-suggestions").is_some());
    let input = autocomplete.read_with(&app, |this, _| this.input.clone());
    // Marked text belongs to the input method, even when it matches a row.
    window.update(|window, cx| {
        input.update(cx, |input, cx| {
            gpui::EntityInputHandler::replace_and_mark_text_in_range(
                input,
                None,
                "r",
                Some(1..1),
                window,
                cx,
            );
        })
    });
    window.update(|window, cx| window.draw(cx));
    assert!(window.debug_bounds("autocomplete-suggestions").is_none());
    window.update(|window, cx| {
        input.update(cx, |input, cx| {
            gpui::EntityInputHandler::unmark_text(input, window, cx);
        })
    });
    window.update(|window, cx| window.draw(cx));
    assert!(window.debug_bounds("autocomplete-option-0").is_some());
    window.simulate_keystrokes("down enter");
    assert_eq!(
        autocomplete.read_with(&app, |this, cx| this.value(cx)),
        "rust"
    );
    app.quit();
}

#[test]
fn trigger_on_focus_opens_only_enabled_opted_in_inputs() {
    for (trigger, disabled) in [(None, false), (Some(false), false), (Some(true), true)] {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let autocomplete = app.new(|cx| {
            let autocomplete =
                Autocomplete::from_values(vec!["rust", "gpui"], cx).disabled(disabled);
            match trigger {
                Some(trigger) => autocomplete.trigger_on_focus(trigger),
                None => autocomplete,
            }
        });
        let root = autocomplete.clone();
        let handle = app.add_window(move |_, _| PopupPolicySurface {
            autocomplete: root,
            neighbor_clicks: std::rc::Rc::new(std::cell::Cell::new(0)),
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, _| window.activate_window());
        window.run_until_parked();
        window.update(|window, cx| window.draw(cx));
        window.simulate_click(gpui::point(px(12.0), px(12.0)), gpui::Modifiers::none());
        assert_eq!(
            autocomplete.read_with(&app, |this, _| this.is_open),
            trigger.unwrap_or(true) && !disabled,
            "focus policy mismatch: trigger={trigger:?}, disabled={disabled}"
        );
        window.simulate_keystrokes("escape");
        window.update(|window, cx| window.draw(cx));
        assert!(!autocomplete.read_with(&app, |this, _| this.is_open));
        window.update(|window, cx| window.blur(cx));
        window.update(|window, cx| window.draw(cx));
        window.simulate_click(gpui::point(px(12.0), px(12.0)), gpui::Modifiers::none());
        assert_eq!(
            autocomplete.read_with(&app, |this, _| this.is_open),
            trigger.unwrap_or(true) && !disabled,
            "refocusing must preserve the policy"
        );
        window.simulate_keystrokes("r");
        assert_eq!(
            autocomplete.read_with(&app, |this, _| this.is_open),
            !disabled,
            "opting out of focus opening must not disable query opening"
        );
        assert_eq!(
            autocomplete.read_with(&app, |this, cx| this.value(cx)),
            if disabled { "" } else { "r" }
        );
        app.quit();
    }
}

#[test]
fn selection_callback_can_read_and_update_its_autocomplete() -> TestResult {
    let mut app = gpui::TestAppContext::single();
    app.update(crate::init_liora);
    let selections = std::rc::Rc::new(std::cell::Cell::new(0));
    let selected = selections.clone();
    let callback_result = Rc::new(std::cell::RefCell::new(None));
    let callback_result_for_owner = callback_result.clone();
    let autocomplete = app.new(|cx| {
        let owner = cx.weak_entity();
        Autocomplete::from_values(vec!["rust", "gpui"], cx).on_select(move |item, _, cx| {
            *callback_result_for_owner.borrow_mut() = Some(owner.update(cx, |this, cx| {
                assert_eq!(this.value(cx), item.value);
                assert!(!this.is_open);
                this.set_items(vec![AutocompleteItem::new("replacement")], cx);
            }));
            selected.set(selected.get() + 1);
        })
    });
    let root = autocomplete.clone();
    let handle = app.add_window(move |_, _| PopupPolicySurface {
        autocomplete: root,
        neighbor_clicks: std::rc::Rc::new(std::cell::Cell::new(0)),
    });
    let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, _| window.activate_window());
    window.run_until_parked();
    window.update(|window, cx| window.draw(cx));
    window.simulate_click(gpui::point(px(12.0), px(12.0)), gpui::Modifiers::none());
    window.simulate_keystrokes("r");
    window.update(|window, cx| window.draw(cx));
    let bounds = autocomplete
        .read_with(&app, |this, _| this.last_bounds)
        .ok_or_else(|| io::Error::other("Autocomplete trigger was not laid out"))?;
    window.simulate_click(
        gpui::point(bounds.left() + px(20.0), bounds.bottom() + px(20.0)),
        gpui::Modifiers::none(),
    );
    assert_eq!(selections.get(), 1);
    callback_result
        .borrow_mut()
        .take()
        .ok_or_else(|| io::Error::other("Selection callback did not run"))??;
    assert_eq!(
        autocomplete.read_with(&app, |this, _| this.items.clone()),
        vec![AutocompleteItem::new("replacement")]
    );
    app.quit();
    Ok(())
}

#[test]
fn dispatched_keys_select_and_scroll_the_active_suggestion_into_view() -> TestResult {
    let mut app = gpui::TestAppContext::single();
    app.update(crate::init_liora);
    let selections = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let selected = selections.clone();
    let autocomplete = app.new(|cx| {
        Autocomplete::new(
            (0..12)
                .map(|index| AutocompleteItem::new(format!("item-{index}")))
                .collect(),
            cx,
        )
        .max_suggestions(12)
        .on_select(move |item, _, _| selected.borrow_mut().push(item.value.to_string()))
    });
    let root = autocomplete.clone();
    let focus = app.update(|cx| autocomplete.focus_handle(cx));
    let handle = app.add_window(move |window, cx| {
        window.focus(&focus, cx);
        PopupPolicySurface {
            autocomplete: root,
            neighbor_clicks: std::rc::Rc::new(std::cell::Cell::new(0)),
        }
    });
    let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, _| window.activate_window());
    window.run_until_parked();
    window.update(|window, cx| window.draw(cx));
    window.simulate_input("item");
    window.update(|window, cx| window.draw(cx));
    assert_eq!(
        autocomplete.read_with(&app, |this, cx| this.value(cx)),
        "item"
    );

    for _ in 0..9 {
        window.simulate_keystrokes("down");
        window.update(|window, cx| window.draw(cx));
    }

    assert_eq!(
        autocomplete.read_with(&app, |this, _| this.active_index),
        Some(8)
    );
    for key in ["ctrl-down", "shift-down"] {
        window.simulate_keystrokes(key);
        window.update(|window, cx| window.draw(cx));
    }
    assert_eq!(
        autocomplete.read_with(&app, |this, _| this.active_index),
        Some(8),
        "modified arrows must not change the active suggestion"
    );
    let input_focus = autocomplete.read_with(&app, |this, cx| this.input.read(cx).focus_handle(cx));
    assert_eq!(
        window.update(|window, cx| window.focused(cx)),
        Some(input_focus)
    );

    let viewport = window
        .debug_bounds("autocomplete-suggestions")
        .ok_or_else(|| io::Error::other("Suggestions were not rendered"))?;
    let active_row = window
        .debug_bounds("autocomplete-option-8")
        .ok_or_else(|| io::Error::other("Active suggestion was not rendered"))?;
    assert!(
        active_row.top() >= viewport.top() && active_row.bottom() <= viewport.bottom(),
        "active suggestion must remain visible in the bounded popup: {active_row:?} outside {viewport:?}"
    );

    window.simulate_keystrokes("enter");
    window.update(|window, cx| window.draw(cx));
    assert_eq!(
        autocomplete.read_with(&app, |this, cx| this.value(cx)),
        "item-8"
    );
    assert_eq!(*selections.borrow(), ["item-8"]);
    assert!(!autocomplete.read_with(&app, |this, _| this.is_open));
    app.quit();
    Ok(())
}

#[test]
fn up_to_last_then_refinement_keeps_measured_pointer_selection_working() -> TestResult {
    let mut app = gpui::TestAppContext::single();
    app.update(crate::init_liora);
    let selections = Rc::new(std::cell::RefCell::new(Vec::new()));
    let selected = selections.clone();
    let autocomplete = app.new(|cx| {
        Autocomplete::new(
            (0..12)
                .map(|index| AutocompleteItem::new(format!("item-{index}")))
                .collect(),
            cx,
        )
        .max_suggestions(12)
        .on_select(move |item, _, _| selected.borrow_mut().push(item.value.to_string()))
    });
    let root = autocomplete.clone();
    let focus = app.update(|cx| autocomplete.focus_handle(cx));
    let handle = app.add_window(move |window, cx| {
        window.focus(&focus, cx);
        PopupPolicySurface {
            autocomplete: root,
            neighbor_clicks: Rc::new(Cell::new(0)),
        }
    });
    let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, _| window.activate_window());
    window.run_until_parked();
    window.update(|window, cx| window.draw(cx));
    window.simulate_input("item");
    window.update(|window, cx| window.draw(cx));

    window.simulate_keystrokes("up");
    window.update(|window, cx| window.draw(cx));
    assert_eq!(
        autocomplete.read_with(&app, |this, _| this.active_index),
        Some(11)
    );
    let viewport = window
        .debug_bounds("autocomplete-suggestions")
        .ok_or_else(|| io::Error::other("Suggestions were not rendered"))?;
    let last_row = window
        .debug_bounds("autocomplete-option-11")
        .ok_or_else(|| io::Error::other("Last suggestion was not rendered"))?;
    assert!(
        last_row.top() >= viewport.top() && last_row.bottom() <= viewport.bottom(),
        "Up from no selection must scroll the last suggestion into view: {last_row:?} outside {viewport:?}"
    );

    window.simulate_keystrokes("backspace");
    window.update(|window, cx| window.draw(cx));
    let viewport = window
        .debug_bounds("autocomplete-suggestions")
        .ok_or_else(|| io::Error::other("Suggestions disappeared after query refinement"))?;
    let first_row = window
        .debug_bounds("autocomplete-option-0")
        .ok_or_else(|| io::Error::other("First refined suggestion was not rendered"))?;
    assert!(
        first_row.top() >= viewport.top() && first_row.bottom() <= viewport.bottom(),
        "Reset query candidates must begin at the top of their scroll viewport: {first_row:?} outside {viewport:?}"
    );

    window.simulate_input("m-1");
    window.update(|window, cx| window.draw(cx));
    assert_eq!(
        autocomplete.read_with(&app, |this, _| this.active_index),
        None
    );
    let refined_viewport = window
        .debug_bounds("autocomplete-suggestions")
        .ok_or_else(|| io::Error::other("Refined suggestions were not rendered"))?;
    let refined_row = window
        .debug_bounds("autocomplete-option-2")
        .ok_or_else(|| io::Error::other("Refined last suggestion was not rendered"))?;
    assert!(
        refined_row.top() >= refined_viewport.top()
            && refined_row.bottom() <= refined_viewport.bottom(),
        "Refined candidate must be visible before clicking its measured center"
    );
    assert!(selections.borrow().is_empty());
    window.simulate_click(refined_row.center(), gpui::Modifiers::none());
    window.update(|window, cx| window.draw(cx));

    assert_eq!(
        autocomplete.read_with(&app, |this, cx| this.value(cx)),
        "item-11"
    );
    assert_eq!(*selections.borrow(), ["item-11"]);
    assert!(!autocomplete.read_with(&app, |this, _| this.is_open));
    let input_focus = autocomplete.read_with(&app, |this, cx| this.input.read(cx).focus_handle(cx));
    assert_eq!(
        window.update(|window, cx| window.focused(cx)),
        Some(input_focus)
    );
    app.quit();
    Ok(())
}

#[test]
fn escape_and_tab_clear_highlight_without_committing() -> TestResult {
    let mut app = gpui::TestAppContext::single();
    app.update(|cx| {
        cx.bind_keys([KeyBinding::new("escape", ParentEscape, None)]);
        crate::init_liora(cx);
    });
    let parent_escapes = Rc::new(Cell::new(0));
    let selections = std::rc::Rc::new(std::cell::Cell::new(0));
    let selected = selections.clone();
    let autocomplete = app.new(|cx| {
        Autocomplete::from_values(vec!["rust", "go"], cx)
            .on_select(move |_, _, _| selected.set(selected.get() + 1))
    });
    let after = app.update(|cx| cx.focus_handle().tab_stop(true));
    let after_for_window = after.clone();
    let root = autocomplete.clone();
    let parent = parent_escapes.clone();
    let handle = app.add_window(move |_, _| AutocompleteKeyboardSurface {
        controls: vec![root],
        after: Some(after_for_window.clone()),
        parent_escapes: parent,
    });
    let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, _| window.activate_window());
    window.run_until_parked();
    window.update(|window, cx| window.draw(cx));
    window.simulate_click(gpui::point(px(12.0), px(12.0)), gpui::Modifiers::none());
    window.update(|window, cx| window.draw(cx));
    let input_focus = autocomplete.read_with(&app, |this, cx| this.input.read(cx).focus_handle(cx));
    assert!(autocomplete.read_with(&app, |this, _| this.is_open));
    assert!(window.debug_bounds("autocomplete-suggestions").is_some());
    assert_eq!(autocomplete.read_with(&app, |this, cx| this.value(cx)), "");
    assert_eq!(parent_escapes.get(), 0);

    window.simulate_keystrokes("down");
    window.update(|window, cx| window.draw(cx));
    assert_eq!(
        autocomplete.read_with(&app, |this, _| this.active_index),
        Some(0)
    );
    window.simulate_keystrokes("escape");
    window.update(|window, cx| window.draw(cx));
    assert!(!autocomplete.read_with(&app, |this, _| this.is_open));
    assert_eq!(
        autocomplete.read_with(&app, |this, _| this.active_index),
        None
    );
    assert_eq!(
        window.update(|window, cx| window.focused(cx)),
        Some(input_focus.clone())
    );
    assert_eq!(selections.get(), 0);
    assert!(window.debug_bounds("autocomplete-suggestions").is_none());
    assert_eq!(autocomplete.read_with(&app, |this, cx| this.value(cx)), "");
    assert_eq!(parent_escapes.get(), 0);

    window.simulate_keystrokes("escape");
    window.update(|window, cx| window.draw(cx));
    assert!(!autocomplete.read_with(&app, |this, _| this.is_open));
    assert!(window.debug_bounds("autocomplete-suggestions").is_none());
    assert_eq!(autocomplete.read_with(&app, |this, cx| this.value(cx)), "");
    assert_eq!(
        window.update(|window, cx| window.focused(cx)),
        Some(input_focus)
    );
    assert_eq!(selections.get(), 0);
    assert_eq!(parent_escapes.get(), 1);

    window.simulate_keystrokes("g");
    window.update(|window, cx| window.draw(cx));
    assert!(autocomplete.read_with(&app, |this, _| this.is_open));
    assert_eq!(
        autocomplete.read_with(&app, |this, _| this.active_index),
        None
    );
    window.simulate_keystrokes("down");
    window.update(|window, cx| window.draw(cx));
    assert_eq!(
        autocomplete.read_with(&app, |this, _| this.active_index),
        Some(0)
    );

    app.update(|cx| {
        autocomplete.update(cx, |this, cx| {
            this.set_items(vec![AutocompleteItem::new("gamma")], cx);
        });
    });
    window.update(|window, cx| window.draw(cx));
    assert_eq!(
        autocomplete.read_with(&app, |this, _| this.active_index),
        None
    );
    window.simulate_keystrokes("down");
    window.update(|window, cx| window.draw(cx));
    assert_eq!(
        autocomplete.read_with(&app, |this, _| this.active_index),
        Some(0)
    );
    window.simulate_keystrokes("tab");
    window.update(|window, cx| window.draw(cx));
    assert!(!autocomplete.read_with(&app, |this, _| this.is_open));
    assert_eq!(
        autocomplete.read_with(&app, |this, _| this.active_index),
        None
    );
    assert_eq!(autocomplete.read_with(&app, |this, cx| this.value(cx)), "g");
    assert_eq!(selections.get(), 0);
    assert_eq!(window.update(|window, cx| window.focused(cx)), Some(after));
    app.quit();
    Ok(())
}

#[test]
fn composing_input_and_sibling_autocompletes_keep_navigation_isolated() {
    let mut app = gpui::TestAppContext::single();
    app.update(crate::init_liora);
    let first = app
        .new(|cx| Autocomplete::from_values(vec!["rust", "go"], cx).close_on_click_outside(false));
    let second = app
        .new(|cx| Autocomplete::from_values(vec!["rust", "go"], cx).close_on_click_outside(false));
    let root_first = first.clone();
    let root_second = second.clone();
    let handle = app.add_window(move |_, _| AutocompleteKeyboardSurface {
        controls: vec![root_first, root_second],
        after: None,
        parent_escapes: Rc::new(Cell::new(0)),
    });
    let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, _| window.activate_window());
    window.run_until_parked();
    window.update(|window, cx| window.draw(cx));
    window.simulate_click(gpui::point(px(12.0), px(12.0)), gpui::Modifiers::none());
    window.update(|window, cx| window.draw(cx));
    for _ in 0..2 {
        window.simulate_keystrokes("down");
        window.update(|window, cx| window.draw(cx));
    }
    assert_eq!(first.read_with(&app, |this, _| this.active_index), Some(1));

    window.simulate_click(gpui::point(px(332.0), px(12.0)), gpui::Modifiers::none());
    window.update(|window, cx| window.draw(cx));
    window.simulate_keystrokes("down");
    window.update(|window, cx| window.draw(cx));
    assert_eq!(first.read_with(&app, |this, _| this.active_index), Some(1));
    assert_eq!(second.read_with(&app, |this, _| this.active_index), Some(0));

    let input = second.read_with(&app, |this, _| this.input.clone());
    window.update(|window, cx| {
        input.update(cx, |input, cx| {
            gpui::EntityInputHandler::replace_and_mark_text_in_range(
                input,
                None,
                "r",
                Some(1..1),
                window,
                cx,
            );
        });
    });
    window.update(|window, cx| window.draw(cx));
    assert!(input.read_with(&app, |input, _| input.is_composing()));
    assert_eq!(second.read_with(&app, |this, _| this.active_index), None);
    window.simulate_keystrokes("down");
    window.update(|window, cx| window.draw(cx));
    assert_eq!(second.read_with(&app, |this, _| this.active_index), None);
    assert_eq!(first.read_with(&app, |this, _| this.active_index), Some(1));
    app.quit();
}
#[test]
fn popup_policy_keeps_neighbors_clickable_and_suggestions_selectable() -> TestResult {
    for close_outside in [false, true] {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let selections = std::rc::Rc::new(std::cell::Cell::new(0));
        let selected = selections.clone();
        let autocomplete = app.new(|cx| {
            Autocomplete::from_values(vec!["rust", "gpui"], cx)
                .trigger_on_focus(false)
                .close_on_click_outside(close_outside)
                .close_on_escape(false)
                .on_select(move |item, _, _| {
                    assert_eq!(item.value, "rust");
                    selected.set(selected.get() + 1);
                })
        });
        let neighbor_clicks = std::rc::Rc::new(std::cell::Cell::new(0));
        let root = autocomplete.clone();
        let clicks = neighbor_clicks.clone();
        let handle = app.add_window(move |_, _| PopupPolicySurface {
            autocomplete: root,
            neighbor_clicks: clicks,
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, _| window.activate_window());
        window.run_until_parked();
        window.update(|window, cx| window.draw(cx));
        window.simulate_click(gpui::point(px(12.0), px(12.0)), gpui::Modifiers::none());
        window.simulate_keystrokes("r");
        window.update(|window, cx| window.draw(cx));
        assert!(autocomplete.read_with(&app, |this, _| this.is_open));
        window.simulate_keystrokes("escape");
        assert!(autocomplete.read_with(&app, |this, _| this.is_open));

        window.simulate_click(gpui::point(px(340.0), px(16.0)), gpui::Modifiers::none());
        assert_eq!(
            neighbor_clicks.get(),
            1,
            "open popup blocked a neighboring control"
        );
        assert_eq!(
            autocomplete.read_with(&app, |this, _| this.is_open),
            !close_outside
        );
        window.update(|window, cx| window.draw(cx));

        if close_outside {
            window.simulate_keystrokes("u");
            window.update(|window, cx| window.draw(cx));
        }
        let bounds = autocomplete
            .read_with(&app, |this, _| this.last_bounds)
            .ok_or_else(|| io::Error::other("Autocomplete trigger was not laid out"))?;
        window.simulate_click(
            gpui::point(bounds.left() + px(20.0), bounds.bottom() + px(20.0)),
            gpui::Modifiers::none(),
        );
        assert_eq!(
            autocomplete.read_with(&app, |this, cx| this.value(cx)),
            "rust"
        );
        assert_eq!(
            selections.get(),
            1,
            "suggestion must receive the native click"
        );
        assert!(!autocomplete.read_with(&app, |this, _| this.is_open));
        app.quit();
    }
    Ok(())
}

#[test]
fn escape_opt_out_keeps_rendered_autocomplete_open_and_yields_to_parent() {
    let mut app = gpui::TestAppContext::single();

    app.update(|cx| {
        cx.bind_keys([KeyBinding::new("escape", ParentEscape, None)]);
        crate::init_liora(cx);
    });
    let parent_escapes = Rc::new(Cell::new(0));
    let selections = Rc::new(Cell::new(0));
    let selected = selections.clone();
    let autocomplete = app.new(|cx| {
        Autocomplete::from_values(vec!["rust", "gpui"], cx)
            .close_on_escape(false)
            .on_select(move |_, _, _| selected.set(selected.get() + 1))
    });
    let root = autocomplete.clone();
    let parent = parent_escapes.clone();
    let handle = app.add_window(move |_, _| AutocompleteKeyboardSurface {
        controls: vec![root],
        after: None,
        parent_escapes: parent,
    });
    let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, _| window.activate_window());
    window.run_until_parked();
    window.update(|window, cx| window.draw(cx));
    window.simulate_click(gpui::point(px(12.0), px(12.0)), gpui::Modifiers::none());
    window.update(|window, cx| window.draw(cx));
    let input_focus = autocomplete.read_with(&app, |this, cx| this.focus_handle(cx));
    assert_eq!(
        window.update(|window, cx| window.focused(cx)),
        Some(input_focus.clone())
    );
    assert!(autocomplete.read_with(&app, |this, _| this.is_open));
    assert!(window.debug_bounds("autocomplete-suggestions").is_some());
    assert_eq!(autocomplete.read_with(&app, |this, cx| this.value(cx)), "");
    assert_eq!(parent_escapes.get(), 0);

    window.simulate_keystrokes("escape");
    window.update(|window, cx| window.draw(cx));
    assert!(autocomplete.read_with(&app, |this, _| this.is_open));
    assert!(window.debug_bounds("autocomplete-suggestions").is_some());
    assert_eq!(
        window.update(|window, cx| window.focused(cx)),
        Some(input_focus)
    );
    assert_eq!(autocomplete.read_with(&app, |this, cx| this.value(cx)), "");
    assert_eq!(selections.get(), 0);
    assert_eq!(parent_escapes.get(), 1);
    app.quit();
}

#[test]
fn no_matching_suggestions_keep_popup_visible_without_selection_callback() -> TestResult {
    let mut app = gpui::TestAppContext::single();
    app.update(crate::init_liora);
    let selections = Rc::new(Cell::new(0));
    let selected = selections.clone();
    let autocomplete = app.new(|cx| {
        Autocomplete::from_values(vec!["rust"], cx).on_select(move |_, _, _| {
            selected.set(selected.get() + 1);
        })
    });
    let root = autocomplete.clone();
    let handle = app.add_window(move |_, _| PopupPolicySurface {
        autocomplete: root,
        neighbor_clicks: Rc::new(Cell::new(0)),
    });
    let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, _| window.activate_window());
    window.run_until_parked();
    window.update(|window, cx| window.draw(cx));
    window.simulate_click(gpui::point(px(12.0), px(12.0)), gpui::Modifiers::none());
    window.simulate_input("zzz");
    assert_eq!(
        autocomplete.read_with(&app, |this, cx| this.value(cx)),
        "zzz"
    );
    assert!(autocomplete.read_with(&app, |this, _| this.is_open));
    let popup = window
        .debug_bounds("autocomplete-suggestions")
        .ok_or_else(|| io::Error::other("no-match popup was not rendered"))?;
    assert!(
        window.debug_bounds("autocomplete-option-0").is_none(),
        "no-match popup must not expose a selectable option"
    );
    window.simulate_click(popup.center(), gpui::Modifiers::none());
    assert_eq!(selections.get(), 0);
    app.quit();
    Ok(())
}
