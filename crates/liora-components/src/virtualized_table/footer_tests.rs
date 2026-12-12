use super::scrolling_tests::test_table;
use super::tests::TestResult;
use super::*;

struct LoadMoreSurface {
    rows: usize,
    loading: bool,
    state: std::rc::Rc<std::cell::RefCell<Option<ListState>>>,
    calls: std::rc::Rc<std::cell::RefCell<Vec<usize>>>,
    after_calls: std::rc::Rc<std::cell::Cell<usize>>,
}
impl gpui::Render for LoadMoreSurface {
    fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let rows = self.rows;
        let view = cx.entity();
        let table = test_table(rows).loading(self.loading).load_more(
            format!("Load more ({rows} rows)"),
            move |_, cx| {
                view.update(cx, |this, cx| {
                    this.calls.borrow_mut().push(rows);
                    this.rows += 500;
                    cx.notify();
                });
            },
        );
        if self.state.borrow().is_none() {
            let state = table.list_state();
            state.scroll_to(gpui::ListOffset {
                item_ix: 200,
                offset_in_item: px(7.0),
            });
            *self.state.borrow_mut() = Some(state);
        }
        div()
            .w(px(400.0))
            .child(crate::Button::new("Before").id("footer-before"))
            .child(table)
            .child(crate::Button::new("After").id("footer-after").on_click({
                let calls = self.after_calls.clone();
                move |_, _, _| calls.set(calls.get() + 1)
            }))
    }
}

fn footer_key_down(window: &mut gpui::VisualTestContext, key: &str) {
    window.simulate_keystrokes(key);
}

fn footer_key_up(window: &mut gpui::VisualTestContext, key: &str) -> TestResult {
    window.update(|window, cx| {
        let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os)?;
        window.dispatch_event(
            gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
            cx,
        );
        Ok(())
    })
}

fn footer_key(window: &mut gpui::VisualTestContext, key: &str) -> TestResult {
    footer_key_down(window, key);
    footer_key_up(window, key)
}

fn assert_footer_scroll(state: &ListState, rows: usize) -> TestResult {
    assert_eq!(state.item_count(), rows);
    assert_eq!(state.logical_scroll_top().item_ix, 200);
    assert_eq!(state.logical_scroll_top().offset_in_item, px(7.0));
    let viewport = state.viewport_bounds();
    let row = state
        .bounds_for_item(200)
        .ok_or("mounted row remains measured")?;
    assert!(row.bottom() > viewport.top() && row.top() < viewport.bottom());
    Ok(())
}

#[test]
fn load_more_footer_dispatch_preserves_focus_and_scroll() -> TestResult {
    let mut app = gpui::TestAppContext::single();
    let cx = &mut app;
    cx.update(crate::init_liora);
    let state = std::rc::Rc::new(std::cell::RefCell::new(None));
    let calls = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let after_calls = std::rc::Rc::new(std::cell::Cell::new(0));
    let root = cx.add_window({
        let state = state.clone();
        let calls = calls.clone();
        let after_calls = after_calls.clone();
        move |_, _| LoadMoreSurface {
            rows: 500,
            loading: false,
            state,
            calls,
            after_calls,
        }
    });
    let mut window = gpui::VisualTestContext::from_window(root.into(), cx);
    window.update(|window, cx| {
        window.draw(cx).clear(cx);
        window.focus_next(cx);
    });
    footer_key(&mut window, "tab")?;
    let focus = window
        .update(|window, cx| window.focused(cx))
        .ok_or("Tab reaches a focus stop")?;

    footer_key(&mut window, "enter")?;
    assert_eq!(
        *calls.borrow(),
        [500],
        "Enter activates the Tab-reached footer once"
    );
    window.update(|window, cx| {
        window.draw(cx).clear(cx);
        assert!(
            focus.is_focused(window),
            "label update must retain footer focus"
        );
    });
    assert_footer_scroll(
        state
            .borrow()
            .as_ref()
            .ok_or("missing retained list state")?,
        1_000,
    )?;

    footer_key_down(&mut window, "space");
    assert_eq!(
        *calls.borrow(),
        [500],
        "Space key-down must not activate before key-up"
    );
    footer_key_up(&mut window, "space")?;
    assert_eq!(
        *calls.borrow(),
        [500, 1_000],
        "Space activates the footer once on key-up"
    );
    window.update(|window, cx| {
        window.draw(cx).clear(cx);
        assert!(
            focus.is_focused(window),
            "label update must retain footer focus"
        );
    });
    assert_footer_scroll(
        state
            .borrow()
            .as_ref()
            .ok_or("missing retained list state")?,
        1_500,
    )?;

    footer_key(&mut window, "enter")?;
    assert_eq!(
        *calls.borrow(),
        [500, 1_000, 1_500],
        "Enter activates only once after label refresh"
    );
    window.update(|window, cx| {
        window.draw(cx).clear(cx);
        assert!(
            focus.is_focused(window),
            "label update must retain footer focus"
        );
    });
    assert_footer_scroll(
        state
            .borrow()
            .as_ref()
            .ok_or("missing retained list state")?,
        2_000,
    )?;

    footer_key(&mut window, "tab")?;
    window.update(|window, cx| {
        window.draw(cx).clear(cx);
        assert!(!focus.is_focused(window), "Tab must leave the footer");
    });
    footer_key(&mut window, "enter")?;
    assert_eq!(
        after_calls.get(),
        1,
        "Enter after Tab must activate the real next focus stop"
    );
    assert_eq!(
        *calls.borrow(),
        [500, 1_000, 1_500],
        "Tab moved focus off the footer"
    );
    footer_key(&mut window, "shift-tab")?;
    window.update(|window, cx| {
        window.draw(cx).clear(cx);
        assert!(
            focus.is_focused(window),
            "reverse Tab must return to the footer"
        );
    });
    let bounds = window
        .debug_bounds("virtualized-table-footer-test")
        .ok_or("missing load more footer")?;
    let off_center = gpui::point(bounds.left() + px(8.0), bounds.center().y);
    window.simulate_mouse_down(off_center, gpui::MouseButton::Left, gpui::Modifiers::none());
    assert_eq!(
        *calls.borrow(),
        [500, 1_000, 1_500],
        "mouse-down must not load rows"
    );
    root.update(&mut window, |_, _, cx| cx.notify())?;
    window.update(|window, cx| window.draw(cx).clear(cx));
    window.simulate_mouse_up(off_center, gpui::MouseButton::Left, gpui::Modifiers::none());
    window.update(|window, cx| {
        window.draw(cx).clear(cx);
        assert!(
            focus.is_focused(window),
            "pointer-triggered label update retains focus"
        );
    });
    assert_eq!(
        *calls.borrow(),
        [500, 1_000, 1_500, 2_000],
        "off-center release activates exactly once"
    );
    assert_footer_scroll(
        state
            .borrow()
            .as_ref()
            .ok_or("missing retained list state")?,
        2_500,
    )?;
    root.update(&mut window, |surface, _, cx| {
        surface.loading = true;
        cx.notify();
    })?;
    window.update(|window, cx| window.draw(cx).clear(cx));
    footer_key(&mut window, "enter")?;
    assert_eq!(
        *calls.borrow(),
        [500, 1_000, 1_500, 2_000],
        "loading blocks Enter activation"
    );
    footer_key_down(&mut window, "space");
    assert_eq!(
        *calls.borrow(),
        [500, 1_000, 1_500, 2_000],
        "loading blocks Space key-down activation"
    );
    footer_key_up(&mut window, "space")?;
    assert_eq!(
        *calls.borrow(),
        [500, 1_000, 1_500, 2_000],
        "loading blocks Space key-up activation"
    );
    window.simulate_mouse_down(off_center, gpui::MouseButton::Left, gpui::Modifiers::none());
    root.update(&mut window, |_, _, cx| cx.notify())?;
    window.update(|window, cx| window.draw(cx).clear(cx));
    window.simulate_mouse_up(off_center, gpui::MouseButton::Left, gpui::Modifiers::none());
    window.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        *calls.borrow(),
        [500, 1_000, 1_500, 2_000],
        "loading blocks pointer activation"
    );
    assert_footer_scroll(
        state
            .borrow()
            .as_ref()
            .ok_or("missing retained list state")?,
        2_500,
    )?;
    app.quit();
    Ok(())
}
