use gpui::{
    AnyElement, App, Context, Entity, IntoElement, Render, TestAppContext, VisualTestContext,
    Window, div, prelude::*, px, size,
};
use liora_components::{
    Composer, ComposerCandidate, ComposerEvent, FindBar, FindBarEvent, Operation, TodoItemData,
    TodoList, init_liora,
};
use std::{cell::RefCell, error::Error, rc::Rc};

type TestResult = Result<(), Box<dyn Error>>;
type Content = Box<dyn Fn(&mut Window, &mut App) -> AnyElement>;

struct Surface(Content);

impl Render for Surface {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        (self.0)(window, cx)
    }
}

fn mount(
    content: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
) -> (TestAppContext, VisualTestContext) {
    let mut app = TestAppContext::single();
    app.update(init_liora);
    let handle = app.open_window(size(px(640.0), px(480.0)), |_, _| {
        Surface(Box::new(content))
    });
    let window = VisualTestContext::from_window(handle.into(), &app);
    (app, window)
}

fn draw(window: &mut VisualTestContext) {
    window.update(|window, cx| {
        window.refresh();
        window.draw(cx);
    });
}

fn focus_entity<T: gpui::Focusable>(window: &mut VisualTestContext, entity: &Entity<T>) {
    window.update(|window, cx| {
        let handle = entity.read(cx).focus_handle(cx);
        window.focus(&handle, cx);
    });
}

#[test]
fn composer_dispatches_candidate_acceptance_send_and_busy_stop() -> TestResult {
    let composer_events = Rc::new(RefCell::new(Vec::<ComposerEvent>::new()));
    let composer_slot = Rc::new(RefCell::new(None::<Entity<Composer>>));
    let slot_for_surface = composer_slot.clone();
    let (app, mut window) = mount(move |_, _| {
        slot_for_surface
            .borrow()
            .clone()
            .map_or_else(|| div().into_any_element(), IntoElement::into_any_element)
    });
    let subscription_slot = Rc::new(RefCell::new(None::<gpui::Subscription>));
    let composer = app.update(|cx| {
        let composer = Composer::entity(cx);
        let events = composer_events.clone();
        *subscription_slot.borrow_mut() = Some(cx.subscribe(&composer, move |_, event, _| {
            events.borrow_mut().push(event.clone());
        }));
        *composer_slot.borrow_mut() = Some(composer.clone());
        composer.update(cx, |composer, cx| {
            composer.set_candidates(
                vec![ComposerCandidate::Command {
                    id: "summarize".into(),
                    label: "summarize".into(),
                    text: "/summarize ".into(),
                }],
                cx,
            );
            composer.set_draft(
                liora_components::ComposerDraft {
                    text: "/su tail".into(),
                    ..Default::default()
                },
                cx,
            );
        });
        composer
    });
    draw(&mut window);
    app.update(|cx| {
        composer
            .read(cx)
            .input()
            .update(cx, |input, cx| input.set_selection(3..3, cx));
    });
    focus_entity(&mut window, &composer);
    window.simulate_keystrokes("enter");
    let draft = app.update(|cx| composer.read(cx).draft(cx));
    assert_eq!(draft.text.as_ref(), "/summarize  tail");
    window.simulate_keystrokes("enter");
    let draft = app.update(|cx| composer.read(cx).draft(cx));
    assert!(draft.text.is_empty());
    app.update(|cx| {
        composer.update(cx, |composer, cx| {
            composer.set_draft(
                liora_components::ComposerDraft {
                    text: "next draft".into(),
                    ..Default::default()
                },
                cx,
            );
            composer.set_busy(true, cx);
            composer.stop(cx);
        });
    });
    let draft = app.update(|cx| composer.read(cx).draft(cx));
    assert_eq!(draft.text.as_ref(), "next draft");
    let events = composer_events.borrow();
    assert!(events.iter().any(|event| matches!(
        event,
        ComposerEvent::Send(draft) if draft.text.as_ref() == "/summarize  tail"
    )));
    assert!(
        events
            .iter()
            .any(|event| matches!(event, ComposerEvent::Stop))
    );
    drop(events);
    drop(subscription_slot);
    app.quit();
    Ok(())
}

#[test]
fn find_bar_routes_native_navigation_and_preserves_query_input() -> TestResult {
    let find = Rc::new(RefCell::new(None::<Entity<FindBar>>));
    let find_for_surface = find.clone();
    let find_for_state = find.clone();
    let events = Rc::new(RefCell::new(Vec::<FindBarEvent>::new()));
    let subscription_slot = Rc::new(RefCell::new(None::<gpui::Subscription>));
    let (app, mut window) = mount(move |_, _| {
        let Some(find) = find_for_surface.borrow().clone() else {
            return div().into_any_element();
        };
        find.into_any_element()
    });
    let find_entity = app.update(|cx| {
        let find = cx.new(FindBar::new);
        let events = events.clone();
        let subscription = cx.subscribe(&find, move |_, event, _| {
            events.borrow_mut().push(event.clone());
        });
        *subscription_slot.borrow_mut() = Some(subscription);
        *find_for_state.borrow_mut() = Some(find.clone());
        find
    });
    app.update(|cx| {
        find_entity.update(cx, |find, cx| {
            find.set_query("needle", cx);
            find.set_match_status("1 of 2", cx);
        });
    });
    draw(&mut window);
    focus_entity(&mut window, &find_entity);
    window.simulate_keystrokes("enter shift-enter escape ctrl-enter");
    let query = app.update(|cx| find_entity.read(cx).query(cx));
    assert_eq!(query.as_ref(), "needle");
    assert_eq!(
        &*events.borrow(),
        &[
            FindBarEvent::QueryChanged {
                query: "needle".into()
            },
            FindBarEvent::Next,
            FindBarEvent::Previous,
            FindBarEvent::Closed,
        ]
    );
    app.quit();
    Ok(())
}

#[test]
fn operation_uses_a_static_label_for_disabled_actions() -> TestResult {
    let clicks = Rc::new(RefCell::new(Vec::<&'static str>::new()));
    let enabled_clicks = clicks.clone();
    let (app, mut window) = mount(move |_, _| {
        div()
            .flex()
            .flex_col()
            .child(
                Operation::with_text(
                    "Enabled",
                    div()
                        .id("enabled-operation-action")
                        .debug_selector(|| "enabled-operation-action".into())
                        .on_click({
                            let enabled_clicks = enabled_clicks.clone();
                            move |_, _, _| enabled_clicks.borrow_mut().push("enabled")
                        })
                        .child("Run"),
                )
                .description("Runs the selected operation")
                .success(),
            )
            .child(
                // The disabled row paints an indicator and omits the live action.
                div()
                    .debug_selector(|| "disabled-operation-row".into())
                    .child(
                        Operation::with_text(
                            "Disabled",
                            div()
                                .debug_selector(|| "disabled-operation-action".into())
                                .child("Run"),
                        )
                        .warning()
                        .disabled(true)
                        .disabled_action_label("disabled-operation-replacement", "Unavailable"),
                    ),
            )
            .into_any_element()
    });
    draw(&mut window);
    let enabled = window
        .debug_bounds("enabled-operation-action")
        .ok_or("missing enabled operation action")?;
    assert!(window.debug_bounds("disabled-operation-action").is_none());
    let disabled = window
        .debug_bounds("disabled-operation-row")
        .ok_or("missing disabled operation row")?;
    assert!(enabled.size.width > px(0.0));
    assert!(disabled.size.width > px(0.0));
    window.simulate_click(enabled.center(), gpui::Modifiers::none());
    assert_eq!(&*clicks.borrow(), &["enabled"]);
    let (quads, scale, card) = window.update(|window, cx| {
        (
            window.painted_quads(),
            window.scale_factor(),
            cx.global::<liora_core::Config>().theme.neutral.card,
        )
    });
    for (action, opacity) in [(enabled, 1.), (disabled, 0.52)] {
        assert!(
            quads.iter().any(|q| {
                q.bounds.contains(&action.center().scale(scale))
                    && q.background.as_solid().is_some_and(|color| {
                        (color.a - card.a * opacity).abs() < 0.001 && color.h == card.h
                    })
            }),
            "operation background at {action:?} must have opacity {opacity}"
        );
    }
    app.quit();
    Ok(())
}

#[test]
fn duplicate_operation_action_labels_use_distinct_accessibility_nodes() -> TestResult {
    let (app, mut window) = mount(|_, _| {
        // Two disabled operations may share the same copy in any locale.
        div()
            .children(["delete-draft", "delete-archive"].map(|id| {
                Operation::with_text(id, div())
                    .disabled(true)
                    .disabled_action_label(id, "Delete")
            }))
            .into_any_element()
    });
    window.simulate_accessibility_activation();
    draw(&mut window);
    window.update(|window, _| {
        let tree = window.last_a11y_tree_update().ok_or("missing a11y tree")?;
        let nodes: Vec<_> = tree
            .nodes
            .iter()
            .filter(|(_, node)| node.role() == gpui::Role::Label && node.label() == Some("Delete"))
            .collect();
        assert_eq!(nodes.len(), 2);
        assert_ne!(nodes[0].0, nodes[1].0);
        for (_, node) in nodes {
            assert!(node.is_disabled());
            assert!(!node.supports_action(gpui::accesskit::Action::Click));
            assert!(!node.supports_action(gpui::accesskit::Action::Focus));
        }
        Ok::<(), Box<dyn Error>>(())
    })?;
    app.quit();
    Ok(())
}

#[cfg(feature = "terminal")]
#[test]
fn terminal_routes_cursor_mode_and_bracketed_paste_to_the_host() -> TestResult {
    // Keep the other workbench tests available in lightweight builds.
    use liora_components::{Terminal, TerminalEvent, TerminalSize};
    let mut app = TestAppContext::single();
    app.update(init_liora);
    let initial = TerminalSize::new(4, 32).ok_or("invalid terminal size")?;
    let resized = TerminalSize::new(6, 40).ok_or("invalid resize")?;
    let handle = app.add_window(|_, cx| Terminal::new(initial, 10, cx));
    let terminal = handle.root(&mut app)?;
    let events = Rc::new(RefCell::new(Vec::new()));
    let recorded = events.clone();
    let _subscription = app.update(|cx| {
        cx.subscribe(&terminal, move |_, event: &TerminalEvent, _| {
            recorded.borrow_mut().push(event.clone())
        })
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    draw(&mut window);
    focus_entity(&mut window, &terminal);
    window.simulate_keystrokes("up");
    terminal.update(&mut app, |term, cx| {
        term.process_output(b"ready\x1b[?1h\x1b[?2004h", cx);
        assert!(term.visible_text().contains("ready"));
        cx.write_clipboard(
            gpui::ClipboardKind::Standard,
            gpui::ClipboardItem::new_string("A好".into()),
        );
    });
    window.simulate_keystrokes("up ctrl-shift-v");
    terminal.update(&mut app, |term, cx| {
        term.resize(resized, cx);
        term.resize(resized, cx);
    });
    assert_eq!(
        events.borrow().as_slice(),
        &[
            TerminalEvent::InputBytes(b"\x1b[A".to_vec()),
            TerminalEvent::InputBytes(b"\x1bOA".to_vec()),
            TerminalEvent::InputBytes("\x1b[200~A好\x1b[201~".as_bytes().to_vec()),
            TerminalEvent::Resized(resized),
        ]
    );
    app.quit();
    Ok(())
}

#[cfg(feature = "code-editor")]
#[test]
fn code_editor_replaces_selection_once_and_rejects_edits_while_read_only() -> TestResult {
    // Keep the other workbench tests available in lightweight builds.
    use liora_components::CodeEditor;
    let mut app = TestAppContext::single();
    app.update(init_liora);
    let changes = Rc::new(RefCell::new(Vec::new()));
    let recorded = changes.clone();
    let handle = app.open_window(size(px(640.), px(360.)), move |_, cx| {
        CodeEditor::new("a好z", cx)
            .on_change(move |value, _| recorded.borrow_mut().push(value.to_owned()))
    });
    let editor = handle.root(&mut app)?;
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    draw(&mut window);
    focus_entity(&mut window, &editor);
    editor.update(&mut app, |editor, cx| editor.set_selection(1..4, cx));
    draw(&mut window);
    window.simulate_input("é");
    editor.update(&mut app, |editor, cx| {
        assert_eq!(editor.value(cx).as_ref(), "aéz");
        editor.set_read_only(true, cx);
    });
    draw(&mut window);
    window.simulate_input("x");
    window.simulate_keystrokes("backspace");
    assert_eq!(
        editor
            .read_with(&app, |editor, cx| editor.value(cx))
            .as_ref(),
        "aéz"
    );
    assert_eq!(changes.borrow().as_slice(), &["aéz"]);
    app.quit();
    Ok(())
}

#[test]
fn todo_list_toggles_enabled_rows_and_suppresses_disabled_callbacks() -> TestResult {
    let changes = Rc::new(RefCell::new(Vec::<(String, bool)>::new()));
    let changes_for_list = changes.clone();
    let mut app = TestAppContext::single();
    app.update(init_liora);
    let todos = app.update(|cx| {
        cx.new(|cx| {
            TodoList::from_data(
                vec![
                    TodoItemData::new("enabled", "Enabled task"),
                    TodoItemData::new("disabled", "Disabled task").disabled(true),
                ],
                cx,
            )
            .on_change(move |change, _| {
                changes_for_list
                    .borrow_mut()
                    .push((change.id.to_string(), change.checked));
            })
        })
    });
    let todos_for_surface = todos.clone();
    let handle = app.open_window(size(px(640.0), px(240.0)), move |_, _| {
        Surface(Box::new(move |_, _| {
            todos_for_surface.clone().into_any_element()
        }))
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    draw(&mut window);
    let enabled = window
        .debug_bounds("todo-item-enabled")
        .ok_or("missing enabled task")?
        .center();
    let disabled = window
        .debug_bounds("todo-item-disabled")
        .ok_or("missing disabled task")?
        .center();
    window.simulate_click(enabled, gpui::Modifiers::none());
    let enabled_checked = app.update(|cx| {
        todos
            .read(cx)
            .item("enabled", cx)
            .is_some_and(|item| item.read(cx).is_checked())
    });
    assert!(enabled_checked);
    assert_eq!(&*changes.borrow(), &[("enabled".to_string(), true)]);
    window.simulate_click(disabled, gpui::Modifiers::none());
    let disabled_checked = app.update(|cx| {
        todos
            .read(cx)
            .item("disabled", cx)
            .is_some_and(|item| item.read(cx).is_checked())
    });
    assert!(!disabled_checked);
    assert_eq!(&*changes.borrow(), &[("enabled".to_string(), true)]);
    app.quit();
    Ok(())
}

#[test]
fn todo_item_commits_on_release_inside_and_can_be_updated_by_its_callback() -> TestResult {
    use gpui::{Modifiers, MouseButton, point};
    use liora_components::TodoItem;

    let mut app = TestAppContext::single();
    app.update(init_liora);
    let changes = Rc::new(RefCell::new(Vec::new()));
    let observed = changes.clone();
    let item = app.new(|cx| {
        let owner = cx.weak_entity();
        TodoItem::new("release", "Release target", cx).on_change(move |checked, _, cx| {
            // Host callbacks may synchronously read and edit the retained task.
            if let Some(item) = owner.upgrade() {
                assert_eq!(item.read(cx).is_checked(), checked);
                item.update(cx, |item, cx| item.set_title("Host updated", cx));
                observed.borrow_mut().push(checked);
            }
        })
    });
    let retained = item.clone();
    let handle = app.open_window(size(px(640.), px(320.)), move |_, _| {
        Surface(Box::new(move |_, _| {
            div().child(retained.clone()).into_any_element()
        }))
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    draw(&mut window);
    let inside = window
        .debug_bounds("todo-item-release")
        .ok_or("missing todo item")?
        .center();
    let outside = point(inside.x, px(280.));
    let modifiers = Modifiers::none();
    window.simulate_mouse_down(inside, MouseButton::Left, modifiers);
    assert!(changes.borrow().is_empty(), "press must not commit");
    draw(&mut window);
    window.simulate_mouse_move(outside, Some(MouseButton::Left), modifiers);
    window.simulate_mouse_up(outside, MouseButton::Left, modifiers);
    assert!(changes.borrow().is_empty(), "outside release must cancel");
    window.simulate_click(inside, modifiers);
    assert_eq!(*changes.borrow(), [true]);
    assert_eq!(
        item.read_with(&app, |item, _| item.title()).as_ref(),
        "Host updated"
    );
    draw(&mut window);
    window.simulate_keystrokes("space enter");
    assert_eq!(*changes.borrow(), [true, false, true]);

    // Legacy registrations must still fire once without a second GPUI keyboard click.
    app.update(TodoItem::register_key_bindings);
    draw(&mut window);
    window.simulate_keystrokes("space enter");
    assert_eq!(*changes.borrow(), [true, false, true, false, true]);
    app.quit();
    Ok(())
}

#[test]
fn todo_item_keyboard_focus_skips_unavailable_rows_and_keeps_trailing_actions_separate()
-> TestResult {
    use gpui::{Focusable, Modifiers};
    use liora_components::TodoItem;

    let mut app = TestAppContext::single();
    app.update(init_liora);
    let trailing_clicks = Rc::new(RefCell::new(0));
    let observed_clicks = trailing_clicks.clone();
    let first = app.new(|cx| {
        TodoItem::new("first", "First task", cx).trailing_renderer(move |_| {
            let trailing_clicks = observed_clicks.clone();
            div()
                .id("todo-trailing")
                .debug_selector(|| "todo-trailing".into())
                .px_2()
                .child("Details")
                .on_click(move |_, _, _| *trailing_clicks.borrow_mut() += 1)
                .into_any_element()
        })
    });
    let disabled =
        app.new(|cx| TodoItem::new("disabled-focus", "Disabled task", cx).disabled(true));
    let editing = app.new(|cx| TodoItem::new("editing-focus", "Editing task", cx));
    editing.update(&mut app, |item, cx| item.set_editing(true, cx));
    let last = app.new(|cx| TodoItem::new("last", "Last task", cx));
    let rows = [
        first.clone(),
        disabled.clone(),
        editing.clone(),
        last.clone(),
    ];
    let handle = app.open_window(size(px(640.), px(320.)), move |_, _| {
        Surface(Box::new(move |_, _| {
            // Exercise GPUI traversal while keeping the test independent of window chrome.
            div()
                .id("todo-focus-test")
                .flex()
                .flex_col()
                .on_key_down(|event, window, cx| {
                    if event.keystroke.key == "tab" {
                        if event.keystroke.modifiers.shift {
                            window.focus_prev(cx);
                        } else {
                            window.focus_next(cx);
                        }
                    }
                })
                .children(rows.clone())
                .into_any_element()
        }))
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    draw(&mut window);
    let inside = window
        .debug_bounds("todo-item-first")
        .ok_or("missing first row")?
        .center();
    let trailing = window
        .debug_bounds("todo-trailing")
        .ok_or("missing trailing action")?
        .center();
    let assert_focus =
        |window: &mut VisualTestContext, target: &Entity<TodoItem>, keyboard: bool| {
            draw(window);
            window.update(|window, cx| {
                assert!(target.read(cx).focus_handle(cx).is_focused(window));
                let color = cx.global::<liora_core::Config>().theme.primary.base;
                assert_eq!(
                    window.painted_quads().iter().any(|quad| {
                        quad.border_widths.top.0 == 2. * window.scale_factor()
                            && quad.border_color == color
                    }),
                    keyboard
                );
            });
        };
    window.simulate_click(inside, Modifiers::none());
    assert_focus(&mut window, &first, false);
    window.simulate_keystrokes("tab");
    assert_focus(&mut window, &last, true);
    window.simulate_keystrokes("space shift-tab");
    assert_focus(&mut window, &first, true);
    assert!(last.read_with(&app, |item, _| item.is_checked()));
    window.simulate_click(trailing, Modifiers::none());
    assert_eq!(*trailing_clicks.borrow(), 1);
    assert!(first.read_with(&app, |item, _| item.is_checked()));
    for (selector, item) in [
        ("todo-item-disabled-focus", disabled),
        ("todo-item-editing-focus", editing),
    ] {
        let point = window
            .debug_bounds(selector)
            .ok_or("missing unavailable row")?
            .center();
        window.simulate_click(point, Modifiers::none());
        assert!(!item.read_with(&app, |item, _| item.is_checked()));
    }
    app.quit();
    Ok(())
}
