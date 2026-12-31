use super::*;
use std::{cell::RefCell, rc::Rc};

struct Page {
    select: Entity<Select>,
    before: FocusHandle,
    after: FocusHandle,
}
impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        crate::AppWindowFrame::new(
            "keyboard",
            div()
                .size_full()
                .flex()
                .flex_col()
                .child(
                    div()
                        .id("before")
                        .debug_selector(|| "select-test-outside".into())
                        .track_focus(&self.before)
                        .h(px(20.0)),
                )
                .child(self.select.clone())
                .child(div().id("after").track_focus(&self.after).h(px(20.0)))
                .child(crate::PortalLayer),
        )
    }
}
fn draw(window: &mut gpui::VisualTestContext) {
    window.update(|window, cx| window.draw(cx));
}
fn press(window: &mut gpui::VisualTestContext, key: &str) {
    window.simulate_keystrokes(key);
    draw(window);
}

#[test]
fn canonical_select_keyboard_modes_builders_and_callbacks() {
    for route in 0..6 {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let calls = Rc::new(RefCell::new(Vec::new()));
        let observed = calls.clone();
        let plain = route == 0 || route == 5;
        let multiple = route == 2 || route == 4;
        let select = app.new(|cx| {
            let items = vec![
                SearchableListItem::new("first"),
                SearchableListItem::new("blocked").disabled(true),
                SearchableListItem::new("two words"),
            ];
            let select = match route {
                0 => Select::new(vec!["first", "blocked", "two words"], Some(0), cx),
                1 => Select::searchable(items, cx),
                2 => Select::searchable(items, cx).multiple(),
                3 => Select::new(vec!["first", "blocked", "two words"], Some(0), cx)
                    .mode(SelectMode::Searchable),
                4 => Select::new(vec!["first", "blocked", "two words"], Some(0), cx).multiple(),
                _ => Select::searchable(items, cx)
                    .selected("first")
                    .mode(SelectMode::Plain),
            };
            if plain {
                select.on_change(move |index, _, _| {
                    observed.borrow_mut().push(vec![index.to_string().into()])
                })
            } else {
                select.on_values_change(move |values, _, _| observed.borrow_mut().push(values))
            }
        });
        let before = app.update(|cx| cx.focus_handle().tab_stop(true));
        let after = app.update(|cx| cx.focus_handle().tab_stop(true));
        let root = select.clone();
        let previous = before.clone();
        let next = after.clone();
        let focus = select.read_with(&app, |select, cx| select.focus_handle(cx));
        let handle = app.add_window(move |window, cx| {
            window.focus(&focus, cx);
            Page {
                select: root,
                before: previous,
                after: next,
            }
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        draw(&mut window);
        window.update(|window, cx| {
            assert!(
                select.read(cx).focus_handle(cx).is_focused(window),
                "route {route}: public pre-render focus must remain on the rendered control"
            );
        });
        if !plain {
            press(&mut window, "ctrl-a");
            window.simulate_input("two words");
            draw(&mut window);
            press(&mut window, "home");
            window.simulate_input("x");
            draw(&mut window);
            assert_eq!(
                select.read_with(&app, |s, cx| s.query(cx)).as_ref(),
                "xtwo words",
                "route {route}: Home edits query"
            );
            press(&mut window, "ctrl-a");
            window.simulate_input("two words");
            draw(&mut window);
            press(&mut window, "down");
        } else {
            if route == 5 {
                press(&mut window, "space");
            }
            press(&mut window, "end");
        }
        press(&mut window, if route == 5 { "space" } else { "enter" });
        assert_eq!(calls.borrow().len(), 1, "route {route}");
        if plain {
            assert_eq!(select.read_with(&app, |s, _| s.selected_index()), Some(2));
        } else {
            assert!(select.read_with(&app, |s, _| {
                s.selected_values.iter().any(|value| value == "two words")
            }));
        }
        assert_eq!(select.read_with(&app, |s, _| s.is_open), multiple);
        let event = gpui::KeyDownEvent {
            keystroke: gpui::Keystroke::parse("enter").unwrap(),
            is_held: true,
            prefer_character_input: false,
        };
        window.simulate_event(event);
        draw(&mut window);
        assert_eq!(calls.borrow().len(), 1, "held Enter must not select again");
        press(&mut window, "tab");
        window.update(|window, _| {
            assert!(after.is_focused(window), "route {route}: forward traversal")
        });
        press(&mut window, "shift-tab");
        press(&mut window, "down");
        press(&mut window, "escape");
        assert!(!select.read_with(&app, |s, _| s.is_open));
        press(&mut window, "shift-tab");
        window.update(|window, _| assert!(before.is_focused(window), "reverse traversal"));
        app.quit();
    }
}

#[test]
fn plain_mode_rejects_disabled_initial_value_then_selects_enabled_with_keyboard() {
    let mut app = gpui::TestAppContext::single();
    app.update(crate::init_liora);
    let calls = Rc::new(RefCell::new(Vec::new()));
    let observed = calls.clone();
    let select = app.new(|cx| {
        Select::searchable(
            vec![
                SearchableListItem::new("blocked").disabled(true),
                SearchableListItem::new("enabled"),
            ],
            cx,
        )
        .selected("blocked")
        .mode(SelectMode::Plain)
        .on_change(move |index, _, _| observed.borrow_mut().push(index))
    });
    let focus = select.read_with(&app, |select, cx| select.focus_handle(cx));
    let root = select.clone();
    let handle = app.add_window(move |window, cx| {
        window.focus(&focus, cx);
        Page {
            select: root,
            before: cx.focus_handle().tab_stop(true),
            after: cx.focus_handle().tab_stop(true),
        }
    });
    let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
    draw(&mut window);
    assert_eq!(
        select.read_with(&app, |select, _| select.selected_index()),
        None
    );

    press(&mut window, "space");
    press(&mut window, "home");
    press(&mut window, "enter");
    assert_eq!(*calls.borrow(), vec![1]);
    assert_eq!(
        select.read_with(&app, |select, _| select.selected_index()),
        Some(1)
    );
    assert!(!select.read_with(&app, |select, _| select.is_open));
    app.quit();
}

#[test]
fn searchable_disabled_empty_and_modified_keys_preserve_selection() {
    for disabled in [false, true] {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let calls = Rc::new(RefCell::new(Vec::new()));
        let observed = calls.clone();
        let select = app.new(|cx| {
            Select::searchable(vec![SearchableListItem::new("blocked").disabled(true)], cx)
                .disabled(disabled)
                .on_values_change(move |v, _, _| observed.borrow_mut().push(v))
        });
        let root = select.clone();
        let handle = app.add_window(move |_, cx| Page {
            select: root,
            before: cx.focus_handle().tab_stop(true),
            after: cx.focus_handle().tab_stop(true),
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        draw(&mut window);
        window.update(|window, cx| {
            window.focus(
                &select
                    .read(cx)
                    .input
                    .as_ref()
                    .unwrap()
                    .read(cx)
                    .focus_handle(cx),
                cx,
            )
        });
        for key in ["down", "end", "enter", "ctrl-down", "shift-enter"] {
            press(&mut window, key);
        }
        assert!(calls.borrow().is_empty());
        assert!(select.read_with(&app, |s, _| s.selected_values.is_empty()));
        app.quit();
    }
}

#[test]
fn select_keyboard_preserves_ime_marked_transaction() {
    use gpui::EntityInputHandler;
    let mut app = gpui::TestAppContext::single();
    app.update(crate::init_liora);
    let callbacks = Rc::new(RefCell::new(0));
    let observed = callbacks.clone();
    let select = app.new(|cx| {
        Select::searchable_values(vec!["候補"], cx)
            .on_values_change(move |_, _, _| *observed.borrow_mut() += 1)
    });
    let root = select.clone();
    let handle = app.add_window(move |_, cx| Page {
        select: root,
        before: cx.focus_handle().tab_stop(true),
        after: cx.focus_handle().tab_stop(true),
    });
    let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
    draw(&mut window);
    let input = select.read_with(&app, |s, _| s.input.clone().unwrap());
    window.update(|window, cx| {
        window.focus(&input.read(cx).focus_handle(cx), cx);
        input.update(cx, |input, cx| {
            input.replace_and_mark_text_in_range(None, "候補", Some(1..1), window, cx)
        });
    });
    draw(&mut window);
    let selection = input.read_with(&app, |input, _| input.selected_range());
    for key in ["down", "up", "home", "end", "enter", "escape"] {
        press(&mut window, key);
        assert!(
            input.read_with(&app, |input, _| input.is_composing()),
            "{key} must preserve IME composition"
        );
        assert_eq!(
            input.read_with(&app, |input, _| input.value()).as_ref(),
            "候補",
            "{key} must preserve marked value"
        );
        assert_eq!(
            input.read_with(&app, |input, _| input.selected_range()),
            selection,
            "{key} must preserve selection"
        );
        assert_eq!(*callbacks.borrow(), 0, "{key} must not select");
    }
    assert!(select.read_with(&app, |s, _| s.selected_values.is_empty()));
    app.quit();
}

#[test]
fn plain_select_requires_release_inside_enabled_row_to_commit()
-> Result<(), Box<dyn std::error::Error>> {
    use gpui::{
        Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PlatformInput,
    };

    let mut app = gpui::TestAppContext::single();
    app.update(crate::init_liora);
    let calls = Rc::new(RefCell::new(Vec::new()));
    let observed = calls.clone();
    let select = app.new(|cx| {
        Select::new(vec!["first", "second"], None, cx)
            .on_change(move |index, _, _| observed.borrow_mut().push(index))
    });
    let root = select.clone();
    let handle = app.add_window(move |_, cx| Page {
        select: root,
        before: cx.focus_handle().tab_stop(true),
        after: cx.focus_handle().tab_stop(true),
    });
    let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
    draw(&mut window);
    let trigger = window
        .debug_bounds("select-plain-trigger")
        .ok_or("trigger")?;
    window.simulate_click(trigger.center(), Modifiers::none());
    draw(&mut window);
    let row = window
        .debug_bounds("select-option-1")
        .ok_or("enabled row")?;
    let outside = gpui::point(row.right() + gpui::px(20.0), row.center().y);

    window.update(|window, cx| {
        window.dispatch_event(
            PlatformInput::MouseDown(MouseDownEvent {
                position: row.center(),
                button: MouseButton::Left,
                modifiers: Modifiers::none(),
                click_count: 1,
                first_mouse: false,
            }),
            cx,
        );
        window.draw(cx);
        window.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position: outside,
                pressed_button: Some(MouseButton::Left),
                modifiers: Modifiers::none(),
            }),
            cx,
        );
        window.dispatch_event(
            PlatformInput::MouseUp(MouseUpEvent {
                position: outside,
                button: MouseButton::Left,
                modifiers: Modifiers::none(),
                click_count: 1,
            }),
            cx,
        );
    });
    draw(&mut window);
    assert!(select.read_with(&app, |select, _| select.is_open));
    assert!(select.read_with(&app, |select, _| select.selected_idx.is_none()));
    assert!(calls.borrow().is_empty());

    // Compare the trigger away from hover, both while open and after pointer commit.
    let assert_border = |window: &mut gpui::VisualTestContext, highlighted: bool| {
        window.update(|window, cx| {
            let theme = &cx.global::<Config>().theme;
            let color = if highlighted {
                theme.primary.base
            } else {
                theme.neutral.border
            };
            let center = trigger
                .center()
                .map(|position| position.scale(window.scale_factor()));
            assert!(select.focus_handle(cx).is_focused(window));
            assert!(window.painted_quads().iter().any(|quad| {
                quad.bounds.contains(&center)
                    && quad.border_color == color
                    && quad.border_widths.top.0 > 0.
            }));
        });
    };
    assert_border(&mut window, true);
    let row = window
        .debug_bounds("select-option-1")
        .ok_or("repainted enabled row")?;
    window.simulate_click(row.center(), Modifiers::none());
    draw(&mut window);
    assert!(!select.read_with(&app, |select, _| select.is_open));
    assert_border(&mut window, false);
    press(&mut window, "enter escape");
    assert_border(&mut window, true);
    assert_eq!(
        select.read_with(&app, |select, _| select.selected_idx),
        Some(1)
    );
    assert_eq!(*calls.borrow(), [1]);
    app.quit();
    Ok(())
}

#[test]
fn plain_select_disabled_popup_row_is_inert_and_next_row_selects()
-> Result<(), Box<dyn std::error::Error>> {
    use gpui::Modifiers;
    for close_on_click_outside in [true, false] {
        for borderless in [false, true] {
            let mut app = gpui::TestAppContext::single();
            app.update(crate::init_liora);
            let callbacks = Rc::new(RefCell::new(Vec::new()));
            let observed = callbacks.clone();
            let select = app.new(|cx| {
                let select = Select::searchable(
                    vec![
                        SearchableListItem::new("blocked").disabled(true),
                        SearchableListItem::new("enabled"),
                    ],
                    cx,
                );
                let select = select.mode(SelectMode::Plain);
                let select = if borderless {
                    select.borderless()
                } else {
                    select
                };
                select
                    .close_on_click_outside(close_on_click_outside)
                    .on_change(move |index, _, _| observed.borrow_mut().push(index))
            });
            let root = select.clone();
            let handle = app.add_window(move |_, cx| Page {
                select: root,
                before: cx.focus_handle().tab_stop(true),
                after: cx.focus_handle().tab_stop(true),
            });
            let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
            draw(&mut window);
            let trigger = window
                .debug_bounds("select-plain-trigger")
                .ok_or("painted closed trigger")?;
            window.simulate_click(trigger.center(), Modifiers::none());
            draw(&mut window);

            let row = window
                .debug_bounds("select-option-0")
                .ok_or("painted disabled row")?;
            window.simulate_click(row.center(), Modifiers::none());
            draw(&mut window);
            assert!(select.read_with(&app, |select, _| select.is_open));
            assert!(select.read_with(&app, |select, _| select.selected_idx.is_none()));
            assert!(select.read_with(&app, |select, _| select.selected_values.is_empty()));
            assert!(callbacks.borrow().is_empty());

            let row = window
                .debug_bounds("select-option-1")
                .ok_or("painted enabled row")?;
            window.simulate_click(row.center(), Modifiers::none());
            draw(&mut window);
            assert!(!select.read_with(&app, |select, _| select.is_open));
            assert_eq!(
                select.read_with(&app, |select, _| select.selected_idx),
                Some(1)
            );
            assert_eq!(*callbacks.borrow(), vec![1]);
            let trigger = window
                .debug_bounds("select-plain-trigger")
                .ok_or("painted trigger")?;
            window.simulate_click(trigger.center(), Modifiers::none());
            draw(&mut window);
            assert!(select.read_with(&app, |select, _| select.is_open));
            let trigger = window
                .debug_bounds("select-plain-trigger")
                .ok_or("painted open trigger")?;
            let captured = select.read_with(&app, |select, _| select.last_bounds);
            assert_eq!(
                captured,
                Some(trigger),
                "latest BoundsCapturer must match painted trigger"
            );
            window.simulate_click(trigger.center(), Modifiers::none());
            draw(&mut window);
            assert!(!select.read_with(&app, |select, _| select.is_open));
            let trigger = window
                .debug_bounds("select-plain-trigger")
                .ok_or("painted closed trigger")?;
            window.simulate_click(trigger.center(), Modifiers::none());
            draw(&mut window);
            let trigger = window
                .debug_bounds("select-plain-trigger")
                .ok_or("painted open trigger")?;
            window.simulate_click(
                gpui::point(trigger.left() + px(0.5), trigger.center().y),
                Modifiers::none(),
            );
            draw(&mut window);
            assert!(
                !select.read_with(&app, |select, _| select.is_open),
                "trigger edge must toggle closed"
            );
            let trigger = window
                .debug_bounds("select-plain-trigger")
                .ok_or("painted closed trigger")?;
            window.simulate_click(trigger.center(), Modifiers::none());
            draw(&mut window);
            let outside = window
                .debug_bounds("select-test-outside")
                .ok_or("painted outside target")?;
            window.simulate_click(outside.center(), Modifiers::none());
            draw(&mut window);
            assert_eq!(
                select.read_with(&app, |select, _| select.is_open),
                !close_on_click_outside
            );
            assert_eq!(*callbacks.borrow(), vec![1]);
            app.quit();
        }
    }
    Ok(())
}

#[test]
fn searchable_select_reclicking_open_input_preserves_query()
-> Result<(), Box<dyn std::error::Error>> {
    use gpui::Modifiers;
    for close_on_click_outside in [true, false] {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let callbacks = Rc::new(RefCell::new(Vec::new()));
        let observed = callbacks.clone();
        let select = app.new(|cx| {
            Select::searchable_values(vec!["candidate"], cx)
                .selected("candidate")
                .close_on_click_outside(close_on_click_outside)
                .on_values_change(move |values, _, _| observed.borrow_mut().push(values))
        });
        let root = select.clone();
        let handle = app.add_window(move |_, cx| Page {
            select: root,
            before: cx.focus_handle().tab_stop(true),
            after: cx.focus_handle().tab_stop(true),
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        draw(&mut window);
        let trigger = window
            .debug_bounds("select-searchable-trigger")
            .ok_or("painted closed Input")?;
        window.simulate_click(trigger.center(), Modifiers::none());
        draw(&mut window);
        let input = select.read_with(&app, |select, _| select.input.clone().unwrap());
        assert!(input.read_with(&app, |input, _| input.value().is_empty()));
        window.simulate_input("can");
        draw(&mut window);
        assert_eq!(
            input.read_with(&app, |input, _| input.value()).as_ref(),
            "can"
        );
        let trigger = window
            .debug_bounds("select-searchable-trigger")
            .ok_or("painted open Input")?;
        window.simulate_click(trigger.center(), Modifiers::none());
        draw(&mut window);
        assert_eq!(
            input.read_with(&app, |input, _| input.value()).as_ref(),
            "can"
        );
        assert!(select.read_with(&app, |select, _| select.is_open));
        assert!(callbacks.borrow().is_empty());
        let outside = window
            .debug_bounds("select-test-outside")
            .ok_or("painted outside target")?;
        window.simulate_click(outside.center(), Modifiers::none());
        draw(&mut window);
        assert_eq!(
            select.read_with(&app, |select, _| select.is_open),
            !close_on_click_outside
        );
        assert_eq!(
            select.read_with(&app, |select, _| select.selected_values.clone()),
            vec![SharedString::from("candidate")]
        );
        assert!(callbacks.borrow().is_empty());
        app.quit();
    }
    Ok(())
}

// The keyboard cursor may move without committing a second selected row.
#[test]
fn plain_select_highlight_is_distinct_and_escape_restores_selection()
-> Result<(), Box<dyn std::error::Error>> {
    let mut app = gpui::TestAppContext::single();
    app.update(crate::init_liora);
    // Compare the settled border color without the panel's entrance opacity.
    app.update(|cx| cx.set_reduce_motion(true));
    let select = app.new(|cx| Select::new(vec!["All", "Draft", "Done"], Some(0), cx));
    let handle = app.add_window(|window, cx| {
        window.focus(&select.focus_handle(cx), cx);
        Page {
            select: select.clone(),
            before: cx.focus_handle(),
            after: cx.focus_handle(),
        }
    });
    let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
    draw(&mut window);
    press(&mut window, "down down");
    let row = window
        .debug_bounds("select-option-2")
        .ok_or("missing keyboard target")?;
    window.update(|window, cx| {
        let state = select.read(cx);
        assert_eq!((state.selected_idx, state.active_idx), (Some(0), Some(2)));
        let color = cx.global::<Config>().theme.primary.base;
        let y = row.center().y * window.scale_factor();
        assert!(
            window.painted_quads().iter().any(|quad| {
                quad.background == color.into()
                    && quad.content_mask.bounds.top() == quad.bounds.top()
                    && quad.content_mask.bounds.size.height.0 <= 2.0 * window.scale_factor()
                    && (quad.bounds.center().y.0 - f32::from(y)).abs() < 1.0
            }),
            "keyboard candidate needs its own outline"
        );
        assert_eq!(
            window
                .painted_quads()
                .iter()
                .filter(|quad| {
                    quad.background.as_solid() == Some(color.opacity(0.1))
                        && quad.content_mask.bounds.contains(&quad.bounds.center())
                })
                .count(),
            1,
            "only the committed row should be tinted"
        );
    });
    press(&mut window, "escape");
    window.update(|window, cx| {
        let state = select.read(cx);
        assert!(!state.is_open);
        assert_eq!(state.selected_index(), Some(0));
        assert_eq!(state.active_idx, state.selected_index());
        assert!(state.focus_handle(cx).is_focused(window));
    });
    press(&mut window, "enter");
    assert_eq!(select.read_with(&app, |state, _| state.active_idx), Some(0));
    press(&mut window, "down enter");
    assert_eq!(
        select.read_with(&app, |state, _| state.selected_index()),
        Some(1)
    );
    app.quit();
    Ok(())
}

// Count row creation independently of paint clipping. Eager menus can paint only a
// handful of rows while still cloning and building thousands of hidden options.
#[test]
fn plain_menu_builds_only_viewport_rows_and_reopens_at_selection() {
    let mut app = gpui::TestAppContext::single();
    app.update(crate::init_liora);
    app.update(|cx| cx.set_reduce_motion(true));
    let mut counts = Vec::new();
    for count in [10, 1_000, 10_000] {
        let select = app.new(|cx| Select::new(vec!["same"; count], Some(1), cx).width(px(180.0)));
        let handle = app.add_window(|window, cx| {
            window.focus(&select.focus_handle(cx), cx);
            Page {
                select: select.clone(),
                before: cx.focus_handle(),
                after: cx.focus_handle(),
            }
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        draw(&mut window);
        press(&mut window, "space");
        select.read_with(&app, |state, _| state.plain_rows_built.set(0));
        draw(&mut window);
        counts.push(select.read_with(&app, |state, _| state.plain_rows_built.get()));
        press(&mut window, "end");
        assert_plain_row_visible(&mut window, count - 1);
        press(&mut window, "escape");
        press(&mut window, "space");
        assert_eq!(
            select.read_with(&app, |state, _| state.selected_index()),
            Some(1)
        );
        assert_plain_row_visible(&mut window, 1);
        press(&mut window, "escape");
    }
    eprintln!("Plain Select rows built per settled draw: {counts:?}");
    assert!(counts.iter().all(|&n| n > 0 && n <= 16), "{counts:?}");
    app.quit();
}

// A row may be constructed for measurement outside the viewport. Require the
// row's center to be inside the panel so it can be reached with the pointer.
fn assert_plain_row_visible(window: &mut gpui::VisualTestContext, index: usize) -> Bounds<Pixels> {
    window.update(|window, _| {
        let panel = window
            .debug_bounds("select-plain-panel")
            .expect("open panel");
        let row = window
            .debug_bounds(&format!("select-option-{index}"))
            .expect("target row should be drawn");
        assert!(
            panel.contains(&row.center()),
            "row {index} outside viewport: {row:?} / {panel:?}"
        );
        row
    })
}

// Drive the virtual list with navigation and wheel input, then click a wrapped
// label. Replacing options while the menu is open must discard stale row sizes.
#[test]
fn long_plain_menu_preserves_wrapping_disabled_rows_and_reentrant_selection() {
    let mut app = gpui::TestAppContext::single();
    app.update(crate::init_liora);
    app.update(|cx| cx.set_reduce_motion(true));
    let calls = Rc::new(RefCell::new(Vec::new()));
    let observed = calls.clone();
    let select = app.new(|cx| {
        let owner = cx.weak_entity();
        let items = (0..100)
            .map(|ix| {
                SearchableListItem::labeled(
                    ix.to_string(),
                    if ix == 98 {
                        "长标签 中文内容 换行测试 长标签 中文内容 换行测试"
                    } else {
                        "same"
                    },
                )
                .disabled(ix == 0 || ix == 99)
            })
            .collect();
        Select::searchable(items, cx)
            .mode(SelectMode::Plain)
            .width(px(180.0))
            .on_change(move |ix, _, cx| {
                let owner = owner.upgrade().expect("live select");
                assert_eq!(owner.read(cx).selected_index(), Some(ix));
                owner.update(cx, |select, cx| select.set_selected_idx(Some(1), cx));
                observed.borrow_mut().push(ix);
            })
    });
    let handle = app.add_window(|window, cx| {
        window.focus(&select.focus_handle(cx), cx);
        Page {
            select: select.clone(),
            before: cx.focus_handle(),
            after: cx.focus_handle(),
        }
    });
    let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
    draw(&mut window);
    press(&mut window, "home");
    let single = assert_plain_row_visible(&mut window, 1);
    assert_eq!(select.read_with(&app, |state, _| state.active_idx), Some(1));
    window.simulate_scroll(single.center(), gpui::point(px(0.0), px(-150.0)));
    draw(&mut window);
    window.update(|window, _| {
        let panel = window.debug_bounds("select-plain-panel").unwrap();
        assert!(
            window
                .debug_bounds("select-option-1")
                .is_none_or(|row| !panel.contains(&row.center()))
        );
    });
    press(&mut window, "end");
    let wrapped = assert_plain_row_visible(&mut window, 98);
    assert!(wrapped.size.height > single.size.height);
    assert_eq!(
        select.read_with(&app, |state, _| state.active_idx),
        Some(98)
    );
    window.simulate_click(wrapped.center(), gpui::Modifiers::none());
    draw(&mut window);
    assert_eq!(*calls.borrow(), [98]);
    assert_eq!(
        select.read_with(&app, |state, _| state.selected_index()),
        Some(1)
    );
    press(&mut window, "end");
    select.update(&mut app, |state, cx| {
        state.set_options(vec!["first".into(), "second".into()], cx);
    });
    draw(&mut window);
    assert_plain_row_visible(&mut window, 1);
    press(&mut window, "end enter");
    assert_eq!(*calls.borrow(), [98, 1]);
    app.quit();
}
