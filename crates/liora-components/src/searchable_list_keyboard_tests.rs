use super::*;
use gpui::Focusable;
use std::{cell::RefCell, rc::Rc};

#[test]
fn canonical_list_keyboard_skips_disabled_filters_and_retains_panel_selection() {
    struct Page {
        panel: Entity<SearchableListPanel>,
        after: gpui::FocusHandle,
    }
    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            crate::AppWindowFrame::new(
                "list",
                div()
                    .size_full()
                    .child(self.panel.clone())
                    .child(div().id("after").track_focus(&self.after).h(px(20.0))),
            )
        }
    }
    let mut app = gpui::TestAppContext::single();
    app.update(crate::init_liora);
    let events = Rc::new(RefCell::new(Vec::new()));
    let observed = events.clone();
    let panel = app.new(|cx| {
        SearchableListPanel::new(
            vec![
                SearchableListItem::new("first"),
                SearchableListItem::new("blocked").disabled(true),
                SearchableListItem::new("two words"),
            ],
            cx,
        )
        .on_select(move |item, _, _| observed.borrow_mut().push(item.value))
    });
    let after = app.update(|cx| cx.focus_handle().tab_stop(true));
    let root = panel.clone();
    let next = after.clone();
    let handle = app.add_window(move |_, _| Page {
        panel: root,
        after: next,
    });
    let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, cx| {
        window.draw(cx);
        window.focus(&panel.read(cx).query_input.read(cx).focus_handle(cx), cx);
    });
    for key in ["down", "down", "enter"] {
        window.simulate_keystrokes(key);
        window.update(|window, cx| window.draw(cx));
    }
    assert_eq!(*events.borrow(), vec![SharedString::from("two words")]);
    assert_eq!(
        panel.read_with(&app, |p, _| p.selected_values.clone()),
        vec![SharedString::from("two words")]
    );
    window.simulate_keystrokes("ctrl-a");
    window.simulate_input("missing");
    for key in ["down", "enter"] {
        window.simulate_keystrokes(key);
        window.update(|window, cx| window.draw(cx));
    }
    assert_eq!(events.borrow().len(), 1);
    window.simulate_keystrokes("tab");
    window.update(|window, _| assert!(after.is_focused(window)));
    app.quit();
}

#[test]
fn canonical_standalone_list_is_a_tab_stop_and_dispatches_once() {
    struct Page(Rc<RefCell<Vec<SharedString>>>, gpui::FocusHandle);
    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let events = self.0.clone();
            crate::AppWindowFrame::new(
                "list",
                div()
                    .size_full()
                    .child(div().id("before").track_focus(&self.1).h(px(20.0)))
                    .child(
                        SearchableList::new(vec![
                            SearchableListItem::new("blocked").disabled(true),
                            SearchableListItem::new("enabled"),
                        ])
                        .on_select(move |item, _, _| events.borrow_mut().push(item.value)),
                    ),
            )
        }
    }
    let mut app = gpui::TestAppContext::single();
    app.update(crate::init_liora);
    let events = Rc::new(RefCell::new(Vec::new()));
    let observed = events.clone();
    let before = app.update(|cx| cx.focus_handle().tab_stop(true));
    let first = before.clone();
    let handle = app.add_window(move |_, _| Page(observed, first));
    let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, cx| {
        window.draw(cx);
        window.focus(&before, cx);
    });
    for key in ["tab", "home", "enter"] {
        window.simulate_keystrokes(key);
        window.update(|window, cx| window.draw(cx));
    }
    assert_eq!(*events.borrow(), vec![SharedString::from("enabled")]);
    app.quit();
}

#[test]
fn standalone_list_end_skips_disabled_rows_and_selects_last_enabled_item() {
    struct Page(Rc<RefCell<Vec<SharedString>>>, gpui::FocusHandle);
    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            crate::AppWindowFrame::new(
                "list",
                div()
                    .size_full()
                    .child(div().id("before").track_focus(&self.1).h(px(20.0)))
                    .child(
                        SearchableList::new(vec![
                            SearchableListItem::new("first"),
                            SearchableListItem::new("blocked").disabled(true),
                            SearchableListItem::new("last"),
                        ])
                        .on_select({
                            let events = self.0.clone();
                            move |item, _, _| events.borrow_mut().push(item.value)
                        }),
                    ),
            )
        }
    }

    let mut app = gpui::TestAppContext::single();
    app.update(crate::init_liora);
    let events = Rc::new(RefCell::new(Vec::new()));
    let before = app.update(|cx| cx.focus_handle().tab_stop(true));
    let first = before.clone();
    let observed = events.clone();
    let handle = app.add_window(move |_, _| Page(observed, first));
    let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, cx| {
        window.draw(cx);
        window.focus(&before, cx);
    });
    for key in ["tab", "end", "enter"] {
        window.simulate_keystrokes(key);
        window.update(|window, cx| window.draw(cx));
    }
    assert_eq!(*events.borrow(), vec![SharedString::from("last")]);
    app.quit();
}

#[test]
fn list_panel_releases_with_retained_query_input() {
    struct PanelPage(Entity<SearchableListPanel>);
    impl Render for PanelPage {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().child(self.0.clone())
        }
    }
    let mut app = gpui::TestAppContext::single();
    app.update(crate::init_liora);
    let panel = app.new(|cx| SearchableListPanel::new(vec![SearchableListItem::new("item")], cx));
    let weak = panel.downgrade();
    let input = panel.read_with(&app, |panel, _| panel.query_input.clone());
    let handle = app.add_window(move |_, _| PanelPage(panel));
    let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, cx| window.draw(cx));
    window.update(|window, _| window.remove_window());
    drop(window);
    app.run_until_parked();
    assert!(weak.upgrade().is_none());
    drop(input);
    app.quit();
}

#[test]
fn panel_resets_scroll_and_uses_the_latest_capped_matches() {
    let mut app = gpui::TestAppContext::single();
    app.update(crate::init_liora);
    let selections = Rc::new(RefCell::new(Vec::new()));
    let recorded = selections.clone();
    let handle = app.add_window(|_, cx| {
        SearchableListPanel::new(
            (0..16)
                .map(|index| {
                    SearchableListItem::new(format!("row-{index:02}"))
                        .group(if index < 5 { "First" } else { "Later" })
                        .disabled(index == 1 || index == 7)
                })
                .collect(),
            cx,
        )
        .max_items(8)
        .max_height(px(110.0))
        .on_select(move |item, _, _| recorded.borrow_mut().push(item.value))
    });
    let panel = handle.root(&mut app).unwrap();
    let mut test = gpui::VisualTestContext::from_window(handle.into(), &app);
    let (input, keyboard) = test.update(|window, cx| {
        window.draw(cx);
        window.focus(&panel.read(cx).focus_handle(cx), cx);
        let panel = panel.read(cx);
        (panel.query_input.clone(), panel.keyboard.clone())
    });
    let draw = |test: &mut gpui::VisualTestContext| test.update(|window, cx| window.draw(cx));
    let initial_matches =
        panel.read_with(&app, |panel, _| panel.matches.as_ref().unwrap().1.clone());
    for key in ["down", "end"] {
        test.simulate_keystrokes(key);
        draw(&mut test);
    }
    test.update(|_, cx| {
        let keyboard = keyboard.read(cx);
        assert_eq!(keyboard.active.as_deref(), Some("row-06"));
        assert!(keyboard.scroll.offset().y < px(0.0));
        // Two group headings precede row 06 in the GPUI scroll container.
        assert!(keyboard.scroll.bottom_item() >= 8);
    });

    // Redrawing and keyboard movement reuse the exact capped rows.
    let latest_matches =
        panel.read_with(&app, |panel, _| panel.matches.as_ref().unwrap().1.clone());
    assert!(Arc::ptr_eq(&initial_matches, &latest_matches));
    assert_eq!(latest_matches.len(), 8);
    for (index, item) in latest_matches.iter().enumerate() {
        assert_eq!(item.value.as_ref(), format!("row-{index:02}"));
    }

    // Both searches reach the cap. An unchanged content height must still reset the view.
    test.simulate_input("row");
    draw(&mut test);
    test.update(|_, cx| {
        let keyboard = keyboard.read(cx);
        assert_eq!(keyboard.active, None);
        assert_eq!(keyboard.scroll.offset().y, px(0.0));
    });
    let replace = |test: &mut gpui::VisualTestContext, value| {
        test.update(|_, cx| input.update(cx, |input, cx| input.set_value(value, cx)));
    };
    replace(&mut test, "missing");
    draw(&mut test);
    test.simulate_keystrokes("down enter");
    assert!(selections.borrow().is_empty());
    test.update(|_, cx| assert_eq!(keyboard.read(cx).scroll.children_count(), 1));

    replace(&mut test, "row-1");
    replace(&mut test, "row-0");
    test.simulate_keystrokes("down enter");
    draw(&mut test);
    assert_eq!(
        selections.borrow().as_slice(),
        &[SharedString::from("row-00")]
    );
    test.update(|window, cx| {
        assert!(input.read(cx).focus_handle(cx).is_focused(window));
        assert_eq!(keyboard.read(cx).active.as_deref(), Some("row-00"));
    });
    app.quit();
}
