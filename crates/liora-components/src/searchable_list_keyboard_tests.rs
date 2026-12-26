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
        window.draw(cx).clear(cx);
        window.focus(&panel.read(cx).query_input.read(cx).focus_handle(cx), cx);
    });
    for key in ["down", "down", "enter"] {
        window.simulate_keystrokes(key);
        window.update(|window, cx| window.draw(cx).clear(cx));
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
        window.update(|window, cx| window.draw(cx).clear(cx));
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
        window.draw(cx).clear(cx);
        window.focus(&before, cx);
    });
    for key in ["tab", "home", "enter"] {
        window.simulate_keystrokes(key);
        window.update(|window, cx| window.draw(cx).clear(cx));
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
        window.draw(cx).clear(cx);
        window.focus(&before, cx);
    });
    for key in ["tab", "end", "enter"] {
        window.simulate_keystrokes(key);
        window.update(|window, cx| window.draw(cx).clear(cx));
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
    window.update(|window, cx| window.draw(cx).clear(cx));
    window.update(|window, _| window.remove_window());
    drop(window);
    app.run_until_parked();
    assert!(weak.upgrade().is_none());
    drop(input);
    app.quit();
}
