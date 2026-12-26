use gpui::{
    Context, Entity, Focusable, Render, TestAppContext, VisualTestContext, Window, div, prelude::*,
    px,
};
use liora_components::{AppWindowFrame, PortalLayer};
use std::{cell::RefCell, rc::Rc};

#[path = "../content/snippets/date_picker/formatted.rs"]
mod date_formatted;
#[path = "../content/snippets/date_time_picker/disabled.rs"]
mod date_time_disabled;
#[path = "../content/snippets/date_time_picker/stepped.rs"]
mod date_time_stepped;
#[path = "../content/snippets/pagination/background.rs"]
mod pagination_background;
#[path = "../content/snippets/select/searchable.rs"]
mod select_searchable;
#[path = "../content/snippets/settings/page.rs"]
mod settings_page;
#[path = "../content/snippets/input_tag/duplicates.rs"]
mod tag_duplicates;
#[path = "../content/snippets/input_tag/limited.rs"]
mod tag_limited;
#[path = "../content/snippets/time_picker/stepped.rs"]
mod time_stepped;
#[path = "../content/snippets/tree_select/multiple.rs"]
mod tree_multiple;

struct Surface<T: Render>(Entity<T>);
impl<T: Render> Render for Surface<T> {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        AppWindowFrame::new(
            "Docs form behavior",
            div().size_full().child(self.0.clone()).child(PortalLayer),
        )
    }
}

fn draw(window: &mut VisualTestContext) {
    window.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        window.draw(cx).clear(cx);
    });
}

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn press(window: &mut VisualTestContext, key: &str) -> TestResult {
    let keystroke =
        window.update(|_, cx| gpui::Keystroke::parse_with_os(key, cx.platform_info().os))?;
    window.simulate_keystrokes(key);
    window.update(|window, cx| {
        window.dispatch_event(
            gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
            cx,
        );
    });
    draw(window);
    Ok(())
}

fn click(window: &mut VisualTestContext, selector: &'static str) -> TestResult {
    let bounds = window
        .debug_bounds(selector)
        .ok_or_else(|| format!("missing {selector}"))?;
    window.simulate_click(bounds.center(), gpui::Modifiers::none());
    draw(window);
    Ok(())
}

fn fixture<T: Render>(
    factory: impl FnOnce(&mut gpui::App) -> Entity<T>,
) -> (TestAppContext, VisualTestContext, Entity<T>) {
    let mut app = TestAppContext::single();
    app.update(liora_components::init_liora);
    app.update(|cx| cx.set_reduce_motion(true));
    let control = app.update(factory);
    let handle = app.open_window(gpui::size(px(1000.0), px(800.0)), |_, _| {
        Surface(control.clone())
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    draw(&mut window);
    (app, window, control)
}

#[test]
fn docs_tag_factories_enforce_cap_and_allow_duplicate_keyboard_submissions() -> TestResult {
    for duplicates in [false, true] {
        let (app, mut window, tags) = fixture(if duplicates {
            tag_duplicates::duplicate_input_tag
        } else {
            tag_limited::limited_input_tag
        });
        window.update(|window, cx| window.focus_next(cx));
        let initial_tags = tags.read_with(&app, |tags, _| tags.tags().len());
        for _ in 0..initial_tags {
            press(&mut window, "tab")?;
        }
        window.simulate_input("blue");
        press(&mut window, "enter")?;
        tags.read_with(&app, |tags, _| {
            let actual: Vec<_> = tags.tags().iter().map(|tag| tag.as_ref()).collect();
            assert_eq!(
                actual,
                if duplicates {
                    vec!["blue", "blue", "blue"]
                } else {
                    vec!["Design", "Docs", "blue"]
                },
                "the first submission must reach Input after traversing existing Tag closers"
            );
        });
        for value in ["blue", "blocked"] {
            window.simulate_input(value);
            press(&mut window, "enter")?;
        }
        tags.read_with(&app, |tags, _| {
            let actual: Vec<_> = tags.tags().iter().map(|tag| tag.as_ref()).collect();
            assert_eq!(
                actual,
                if duplicates {
                    vec!["blue", "blue", "blue", "blue", "blocked"]
                } else {
                    vec!["Design", "Docs", "blue", "blocked"]
                }
            );
        });
        if !duplicates {
            window.simulate_input("overflow");
            press(&mut window, "enter")?;
            tags.read_with(&app, |tags, _| {
                assert_eq!(tags.tags().last().map(|tag| tag.as_ref()), Some("blocked"));
            });
        }
        app.quit();
    }
    Ok(())
}

#[test]
fn docs_pagination_factory_dispatches_pointer_then_keyboard_changes() -> TestResult {
    let calls = Rc::new(RefCell::new(Vec::new()));
    let recorded = calls.clone();
    let (app, mut window, _) = fixture(|cx| {
        cx.new(|_| {
            pagination_background::background_pagination()
                .on_change(move |page, _, _| recorded.borrow_mut().push(page))
        })
    });
    click(&mut window, "docs-pagination-background-next-btn")?;
    press(&mut window, "space")?;
    assert_eq!(*calls.borrow(), vec![2, 3]);
    app.quit();
    Ok(())
}

#[test]
fn docs_searchable_select_factory_filters_and_commits_callback_value() -> TestResult {
    let calls = Rc::new(RefCell::new(Vec::new()));
    let recorded = calls.clone();
    let (app, mut window, select) = fixture(|cx| {
        cx.new(|cx| {
            select_searchable::searchable_select(cx)
                .on_values_change(move |values, _, _| recorded.borrow_mut().push(values))
        })
    });
    window.update(|window, cx| window.focus(&select.focus_handle(cx), cx));
    window.simulate_input("liora");
    press(&mut window, "down")?;
    assert!(calls.borrow().is_empty(), "highlight must not commit");
    press(&mut window, "enter")?;
    select.read_with(&app, |select, _| {
        assert_eq!(
            select.selected_values_ref(),
            &[gpui::SharedString::from("liora")]
        )
    });
    assert_eq!(
        *calls.borrow(),
        vec![vec![gpui::SharedString::from("liora")]]
    );
    app.quit();
    Ok(())
}

#[test]
fn docs_formatted_date_factory_commits_navigation_from_fixed_seed() -> TestResult {
    let calls = Rc::new(RefCell::new(Vec::new()));
    let recorded = calls.clone();
    let (app, mut window, picker) = fixture(|cx| {
        cx.new(|_| {
            date_formatted::formatted_date_picker()
                .on_change(move |value, _, _| recorded.borrow_mut().push(value))
        })
    });
    click(&mut window, "docs-date-picker-formatted-trigger")?;
    press(&mut window, "right")?;
    assert!(calls.borrow().is_empty());
    press(&mut window, "enter")?;
    let expected = liora_components::DateValue::new(2026, 5, 9);
    picker.read_with(&app, |picker, _| assert_eq!(picker.value_ref(), expected));
    assert_eq!(*calls.borrow(), vec![expected]);
    app.quit();
    Ok(())
}

#[test]
fn docs_stepped_time_factory_preserves_value_on_cancel_and_commits_step() -> TestResult {
    let calls = Rc::new(RefCell::new(Vec::new()));
    let recorded = calls.clone();
    let (app, mut window, picker) = fixture(|cx| {
        cx.new(|_| {
            time_stepped::stepped_time_picker()
                .on_change(move |value, _, _| recorded.borrow_mut().push(value))
        })
    });
    click(&mut window, "docs-time-picker-stepped-trigger")?;
    for key in ["right", "down", "escape"] {
        press(&mut window, key)?;
    }
    assert!(calls.borrow().is_empty());
    picker.read_with(&app, |picker, _| {
        assert_eq!(
            picker.value_ref(),
            liora_components::TimeValue::new(14, 30, 0)
        )
    });
    for key in ["enter", "right", "down", "space"] {
        press(&mut window, key)?;
    }
    let expected = liora_components::TimeValue::new(14, 45, 0);
    picker.read_with(&app, |picker, _| assert_eq!(picker.value_ref(), expected));
    assert_eq!(*calls.borrow(), vec![expected]);
    app.quit();
    Ok(())
}

#[test]
fn docs_date_time_discards_cancelled_edits_and_only_notifies_on_confirm() -> TestResult {
    use liora_components::DateTimeValue;
    let calls = Rc::new(RefCell::new(Vec::new()));
    let recorded = calls.clone();
    let (app, mut window, picker) = fixture(|cx| {
        cx.new(|_| {
            date_time_stepped::stepped_date_time_picker()
                .on_change(move |value, _, _| recorded.borrow_mut().push(value))
        })
    });
    let original = DateTimeValue::new(2026, 5, 8, 14, 30, 0).ok_or("invalid initial date")?;
    let edited = DateTimeValue::new(2026, 5, 9, 14, 45, 0).ok_or("invalid edited date")?;
    for action in [
        "docs-date-time-picker-stepped-cancel",
        "docs-date-time-picker-stepped-confirm",
    ] {
        click(&mut window, "docs-date-time-picker-stepped-trigger")?;
        if action.ends_with("cancel") {
            click(&mut window, "docs-date-time-picker-stepped-second-30")?;
        }
        click(&mut window, "docs-date-time-picker-stepped-day-1-5")?;
        click(&mut window, "docs-date-time-picker-stepped-minute-45")?;
        assert!(
            window
                .debug_bounds("docs-date-time-picker-stepped-minute-46")
                .is_none()
        );
        assert_eq!(picker.read_with(&app, |p, _| p.value_ref()), Some(original));
        assert!(calls.borrow().is_empty());
        click(&mut window, action)?;
        assert!(
            window
                .debug_bounds("docs-date-time-picker-stepped-confirm")
                .is_none()
        );
    }
    assert_eq!(picker.read_with(&app, |p, _| p.value_ref()), Some(edited));
    assert_eq!(calls.borrow().as_slice(), &[Some(edited)]);
    app.quit();
    Ok(())
}

#[test]
fn docs_disabled_date_time_never_opens_or_commits() -> TestResult {
    let (app, mut window, picker) =
        fixture(|cx| cx.new(|_| date_time_disabled::disabled_date_time_picker()));
    click(&mut window, "docs-date-time-picker-disabled-trigger")?;
    assert!(
        window
            .debug_bounds("docs-date-time-picker-disabled-confirm")
            .is_none()
    );
    assert_eq!(picker.read_with(&app, |p, _| p.value_ref()), None);
    app.quit();
    Ok(())
}

#[test]
fn docs_settings_keeps_independent_controls_live_on_redraw() -> TestResult {
    struct Settings(gpui::Entity<settings_page::SettingsState>);
    impl Render for Settings {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            settings_page::settings_page(self.0.read(cx))
        }
    }
    let (app, mut window, page) = fixture(|cx| {
        let state = cx.new(settings_page::settings_state);
        cx.new(|_| Settings(state))
    });
    let (save, font) = page.read_with(&app, |page, cx| {
        let state = page.0.read(cx);
        (state.auto_save.clone(), state.font_size.clone())
    });
    window.update(|window, cx| window.focus(&save.focus_handle(cx), cx));
    press(&mut window, "space")?;
    assert!(!save.read_with(&app, |save, _| save.checked()));
    window.update(|window, cx| window.focus(&font.focus_handle(cx), cx));
    window.simulate_keystrokes("ctrl-a");
    window.simulate_input("18");
    draw(&mut window);
    font.read_with(&app, |input, _| assert_eq!(input.value().as_ref(), "18"));
    assert!(!save.read_with(&app, |save, _| save.checked()));
    app.quit();
    Ok(())
}

#[test]
fn docs_multiple_tree_factory_skips_disabled_node_and_toggles_selection() -> TestResult {
    let (app, mut window, tree) = fixture(tree_multiple::multiple_tree_select);
    window.update(|window, cx| window.focus(&tree.focus_handle(cx), cx));
    for key in ["enter", "home", "down", "down", "space"] {
        press(&mut window, key)?;
    }
    tree.read_with(&app, |tree, _| {
        assert_eq!(
            tree.selected_keys(),
            vec![
                gpui::SharedString::from("button"),
                "charts".into(),
                "line_chart".into()
            ]
        )
    });
    assert!(
        window.debug_bounds("tree-select-panel").is_some(),
        "multiple selection keeps panel open"
    );
    press(&mut window, "space")?;
    tree.read_with(&app, |tree, _| {
        assert_eq!(
            tree.selected_keys(),
            vec![gpui::SharedString::from("button"), "line_chart".into()]
        )
    });
    press(&mut window, "escape")?;
    assert!(window.debug_bounds("tree-select-panel").is_none());
    app.quit();
    Ok(())
}
