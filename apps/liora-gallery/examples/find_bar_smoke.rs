//! Native FindBar routing and CandidateBar tab traversal regression (Linux/FreeBSD headless).
//! cargo run -p liora-gallery --example find_bar_smoke --locked
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn main() {
    use gpui::{
        App, AppContext, Context, Entity, EntityInputHandler, FocusHandle, Focusable, IntoElement,
        Keystroke, ModifiersChangedEvent, PlatformInput, Render, Window, WindowOptions, div,
        prelude::*,
    };
    use liora_components::{
        CandidateBar, CandidateBarEvent, CandidateItem, FindBar, FindBarEvent, Input, init_liora,
    };
    use std::{
        cell::{Cell, RefCell},
        rc::Rc,
        time::Duration,
    };

    struct Surface {
        find: Entity<FindBar>,
        ordinary: Entity<Input>,
        candidates: Entity<CandidateBar>,
    }
    impl Render for Surface {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .child(self.find.clone())
                .child(self.ordinary.clone())
                .child(self.candidates.clone())
        }
    }
    struct TabSurface {
        before: FocusHandle,
        candidates: Entity<CandidateBar>,
        after: FocusHandle,
        modified_tabs: Rc<Cell<usize>>,
    }
    impl Render for TabSurface {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let modified_tabs = self.modified_tabs.clone();
            liora_components::AppWindowFrame::new(
                "Candidate Tab traversal",
                div()
                    .on_key_down(move |event, _, _| {
                        if event.keystroke.key == "tab" && event.keystroke.modifiers.control {
                            modified_tabs.set(modified_tabs.get() + 1);
                        }
                    })
                    .child(
                        div()
                            .id("before-tab-stop")
                            .track_focus(&self.before)
                            .child("Before"),
                    )
                    .child(self.candidates.clone())
                    .child(
                        div()
                            .id("after-tab-stop")
                            .track_focus(&self.after)
                            .child("After"),
                    ),
            )
        }
    }
    fn key(text: &'static str, window: &mut Window, cx: &mut App) {
        let stroke = Keystroke::parse(text).unwrap();
        window.dispatch_event(
            PlatformInput::ModifiersChanged(ModifiersChangedEvent {
                modifiers: stroke.modifiers,
                ..Default::default()
            }),
            cx,
        );
        window.dispatch_keystroke(stroke, cx);
    }

    gpui_platform::headless().run(|cx| {
        init_liora(cx);
        let find = cx.new(FindBar::new);
        let ordinary = cx.new(|cx| Input::new("ordinary", cx));
        let candidates = cx.new(CandidateBar::new);
        candidates.update(cx, |bar, cx| {
            bar.set_composition("literal", cx);
            bar.set_items((0..10).map(|index| CandidateItem::new(index.to_string())).collect(), cx);
        });
        let candidate_events = Rc::new(RefCell::new(Vec::<CandidateBarEvent>::new()));
        let candidate_subscription = cx.subscribe(&candidates, {
            let events = candidate_events.clone();
            move |_, event, _| events.borrow_mut().push(event.clone())
        });
        let events = Rc::new(RefCell::new(Vec::<FindBarEvent>::new()));
        let subscription = cx.subscribe(&find, {
            let events = events.clone();
            move |_, event, _| events.borrow_mut().push(event.clone())
        });
        let tab_candidates = cx.new(CandidateBar::new);
        tab_candidates.update(cx, |bar, cx| {
            bar.set_composition("literal", cx);
            bar.set_items(vec![CandidateItem::new("candidate")], cx);
        });
        let tab_events = Rc::new(RefCell::new(Vec::<CandidateBarEvent>::new()));
        let tab_subscription = cx.subscribe(&tab_candidates, {
            let events = tab_events.clone();
            move |_, event, _| events.borrow_mut().push(event.clone())
        });
        let before = cx.focus_handle().tab_stop(true);
        let after = cx.focus_handle().tab_stop(true);
        let modified_tabs = Rc::new(Cell::new(0));
        let tab_surface = cx.new(|_| TabSurface {
            before: before.clone(),
            candidates: tab_candidates.clone(),
            after: after.clone(),
            modified_tabs: modified_tabs.clone(),
        });
        let surface = cx.new(|_| Surface { find: find.clone(), ordinary: ordinary.clone(), candidates: candidates.clone() });
        let opening = cx.open_window(WindowOptions { show: false, ..Default::default() },
            move |_, _| tab_surface);
        let handle = cx.open_window(WindowOptions { show: false, ..Default::default() },
            move |_, _| surface);
        let executor = cx.background_executor().clone();
        // Both hosts must be ready before comparing focus behavior.
        cx.spawn(async move |cx| {
            let tab_handle = opening.await.unwrap();
            let handle = handle.await.unwrap();
            executor.timer(Duration::from_millis(10)).await;
            cx.update(|cx| {
                cx.update_window(tab_handle.into(), |_, window, cx| {
                    window.draw(cx);
                    let candidate_focus = tab_candidates.read(cx).focus_handle(cx);
                    let assert_child_button_focused = |window: &Window, cx: &App| {
                        assert!(window.focused(cx).is_some(), "Tab must leave focus on a child Button");
                        assert!(!before.is_focused(window));
                        assert!(!candidate_focus.is_focused(window));
                        assert!(!after.is_focused(window));
                    };

                    window.focus(&before, cx);
                    window.draw(cx);
                    key("tab", window, cx);
                    window.draw(cx);
                    assert!(candidate_focus.is_focused(window), "Tab from the preceding stop reaches CandidateBar");
                    key("tab", window, cx);
                    window.draw(cx);
                    assert_child_button_focused(window, cx);
                    key("shift-tab", window, cx);
                    window.draw(cx);
                    assert!(candidate_focus.is_focused(window), "Shift-Tab from the child returns to CandidateBar");
                    key("shift-tab", window, cx);
                    window.draw(cx);
                    assert!(before.is_focused(window), "Shift-Tab from CandidateBar reaches the preceding stop");

                    window.focus(&before, cx);
                    window.draw(cx);
                    key("tab", window, cx);
                    window.draw(cx);
                    assert!(candidate_focus.is_focused(window));
                    // One candidate and five action Buttons each occupy their own Tab stop.
                    let mut child_stops = Vec::new();
                    for _ in 0..6 {
                        key("tab", window, cx);
                        window.draw(cx);
                        assert_child_button_focused(window, cx);
                        let stop = window.focused(cx).unwrap();
                        assert!(!child_stops.contains(&stop), "each Button has a distinct Tab stop");
                        child_stops.push(stop);
                    }
                    key("tab", window, cx);
                    window.draw(cx);
                    assert!(after.is_focused(window), "Tab reaches the following explicit stop after every child Button");

                    window.focus(&candidate_focus, cx);
                    window.draw(cx);
                    key("ctrl-tab", window, cx);
                    window.draw(cx);
                    assert_eq!(modified_tabs.get(), 1, "modified Tab propagates to the parent");
                }).unwrap();
            });
            assert!(tab_events.borrow().is_empty(), "Tab and modified Tab must not commit or cancel candidates");
            drop(tab_subscription);
            cx.update(|cx| {
                find.update(cx, |find, cx| {
                    find.set_query("needle", cx);
                    find.set_match_status("1 of 2", cx);
                });
            });
            cx.update(|cx| {
                cx.update_window(handle.into(), |_, window, cx| {
                    window.focus(&find.read(cx).focus_handle(cx), cx);
                    window.draw(cx);
                    key("enter", window, cx);
                    assert_eq!(find.read(cx).query(cx).as_ref(), "needle", "Enter must not insert a newline");
                    key("shift-enter", window, cx);
                    assert_eq!(find.read(cx).query(cx).as_ref(), "needle", "Shift-Enter must not insert a newline");
                    key("ctrl-enter", window, cx);
                    key("alt-enter", window, cx);
                    key("escape", window, cx);
                }).unwrap();
            });
            cx.update(|cx| {
                assert_eq!(&*events.borrow(), &[
                    FindBarEvent::QueryChanged { query: "needle".into() },
                    FindBarEvent::Next,
                    FindBarEvent::Previous,
                    FindBarEvent::Closed,
                ], "actual key dispatch must navigate exactly once and ignore modified shortcuts");
                events.borrow_mut().clear();
                cx.update_window(handle.into(), |_, window, cx| {
                    let input = find.read(cx).input();
                    input.update(cx, |input, cx| {
                        input.replace_and_mark_text_in_range(Some(0..6), "候选", Some(2..2), window, cx);
                    });
                    let marked = input.update(cx, |input, cx| input.marked_text_range(window, cx));
                    key("enter", window, cx);
                    key("shift-enter", window, cx);
                    key("escape", window, cx);
                    assert_eq!(find.read(cx).query(cx).as_ref(), "候选", "composition Enter must not mutate the query");
                    assert_eq!(input.update(cx, |input, cx| input.marked_text_range(window, cx)), marked, "composition range remains owned by the native IME");
                    window.focus(&ordinary.read(cx).focus_handle(cx), cx);
                    window.draw(cx);
                    key("enter", window, cx);
                    assert_eq!(ordinary.read(cx).value().as_ref(), "\nordinary", "ordinary Input retains its global Enter action");
                    window.focus(&candidates.read(cx).focus_handle(cx), cx);
                    window.refresh();
                    window.draw(cx);
                    for key_name in ["pagedown", "2", "enter", "escape"] {
                        key(key_name, window, cx);
                    }
                }).unwrap();
            });
            cx.update(|cx| {
                assert!(events.borrow().iter().all(|event| matches!(event, FindBarEvent::QueryChanged { .. })),
                    "composition and another field's focus must not navigate or close FindBar");
                drop(subscription);
                assert_eq!(&*candidate_events.borrow(), &[
                    CandidateBarEvent::PageChanged { page: 1 },
                    CandidateBarEvent::Selected { index: 9, value: "9".into() },
                    CandidateBarEvent::CommittedLiteral { composition: "literal".into() },
                    CandidateBarEvent::Cancelled,
                ]);
                drop(candidate_subscription);
                println!("PASS: FindBar dispatch, CandidateBar Tab/Shift-Tab through every child Button, modified-Tab propagation without commit");
                cx.quit();
            });
        }).detach();
    });
}
#[cfg(not(any(target_os = "linux", target_os = "freebsd")))]
fn main() {
    eprintln!("This smoke requires the official Linux/FreeBSD headless backend.");
    std::process::exit(1);
}
