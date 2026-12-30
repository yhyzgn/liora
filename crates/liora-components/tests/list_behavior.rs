use gpui::{
    Bounds, Context, Modifiers, MouseButton, Render, ScrollDelta, ScrollEvent, TestAppContext,
    TouchPhase, VisualTestContext, Window, div, point, prelude::*, px, rgb, size,
};
use liora_components::draggable::{DragAxis, DragState, reorder_indices};
use liora_components::{List, ListItem, ListMarker, VirtualizedList, init_liora};
use std::{cell::RefCell, rc::Rc};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn public_drag_state_preserves_the_grab_point_after_relayout_and_cancels_cleanly() {
    let mut drag = DragState::default();
    drag.start_at(
        2,
        point(px(25.0), px(95.0)),
        Some(Bounds::new(
            point(px(10.0), px(80.0)),
            size(px(100.0), px(40.0)),
        )),
    );
    drag.update_position(point(px(35.0), px(35.0)));
    drag.move_active_to(0);
    let slot = Some(Bounds::new(
        point(px(10.0), px(0.0)),
        size(px(100.0), px(40.0)),
    ));
    assert_eq!(
        drag.offset_from_bounds(DragAxis::Vertical, slot),
        (px(0.0), px(20.0))
    );
    assert_eq!(
        drag.offset_from_bounds(DragAxis::Free, slot),
        (px(10.0), px(20.0))
    );
    assert_eq!(drag.finish(), Some((2, 0)));
    assert_eq!(drag.finish(), None, "one gesture can finish only once");
    let mut rows = vec!["alpha", "beta", "gamma"];
    assert!(reorder_indices(&mut rows, 2, 0));
    assert_eq!(rows, ["gamma", "alpha", "beta"]);
    assert!(!reorder_indices(&mut rows, 0, 3));
    assert_eq!(rows, ["gamma", "alpha", "beta"]);

    drag.start(0, point(px(0.0), px(0.0)));
    drag.set_over(2);
    drag.cancel();
    drag.update_position(point(px(200.0), px(200.0)));
    assert_eq!(
        drag.finish(),
        None,
        "cancelled gestures cannot commit stale targets"
    );
    assert_eq!(drag.offset(DragAxis::Free), (px(0.0), px(0.0)));
    drag.start(1, point(px(0.0), px(0.0)));
    drag.set_over(2);
    assert_eq!(
        drag.finish(),
        Some((1, 2)),
        "a fresh gesture is independent"
    );
}

struct NestedList(Rc<RefCell<Vec<usize>>>);

impl Render for NestedList {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let row = |index| {
            let clicks = self.0.clone();
            ListItem::element(
                div()
                    .id(("list-content", index))
                    .debug_selector(move || format!("list-content-{index}"))
                    .h(px(24.0))
                    .w(px(160.0))
                    .bg(rgb(0xdddddd))
                    .on_click(move |_, _, _| clicks.borrow_mut().push(index)),
            )
        };
        div().size_full().child(
            List::unordered()
                .indent(px(36.0))
                .marker_gap(px(12.0))
                .unordered_markers([ListMarker::Disc, ListMarker::Square])
                .marker_colors([rgb(0xcc0000).into(), rgb(0x00aa00).into()])
                .item(row(0).child(row(1).child(row(2))))
                .item(row(3).marker_color(rgb(0x0000cc).into())),
        )
    }
}

#[test]
fn public_list_paints_nested_marker_colors_and_keeps_custom_content_interactive() -> TestResult {
    let mut app = TestAppContext::single();
    app.update(init_liora);
    let clicks = Rc::new(RefCell::new(Vec::new()));
    let handle = app.open_window(size(px(400.0), px(300.0)), |_, _| {
        NestedList(clicks.clone())
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    let (scale, quads) = window.update(|window, cx| {
        window.draw(cx).clear(cx);
        (window.scale_factor(), window.painted_quads())
    });
    let rows = [
        "list-content-0",
        "list-content-1",
        "list-content-2",
        "list-content-3",
    ]
    .into_iter()
    .map(|selector| {
        window
            .debug_bounds(selector)
            .ok_or_else(|| format!("missing list content {selector}"))
    })
    .collect::<Result<Vec<_>, _>>()?;
    assert_eq!(rows[1].left() - rows[0].left(), px(36.0));
    assert_eq!(rows[2].left() - rows[0].left(), px(72.0));
    assert_eq!(rows[3].left(), rows[0].left());
    for (index, color) in [0xcc0000, 0x00aa00, 0xcc0000, 0x0000cc]
        .into_iter()
        .enumerate()
    {
        let row = rows[index].scale(scale);
        let marker = quads
            .iter()
            .find(|quad| {
                quad.background.as_solid() == Some(rgb(color).into())
                    && (quad.bounds.center().y.0 - (row.top().0 + 11.0 * scale)).abs() < 0.01
            })
            .ok_or_else(|| format!("missing painted marker for row {index}"))?;
        assert_eq!(marker.bounds.size.width, px(6.0).scale(scale));
        assert_eq!(marker.bounds.size.height, px(6.0).scale(scale));
        assert_eq!(marker.bounds.right(), row.left() - px(12.0).scale(scale));
    }
    window.simulate_click(rows[2].center(), Modifiers::none());
    assert_eq!(clicks.borrow().as_slice(), &[2]);
    window.update(|window, cx| window.draw(cx).clear(cx));
    window.simulate_click(rows[3].center(), Modifiers::none());
    assert_eq!(clicks.borrow().as_slice(), &[2, 3]);
    app.quit();
    Ok(())
}

#[test]
fn public_virtualized_list_non_left_move_cancels_without_reorder() -> TestResult {
    let mut app = TestAppContext::single();
    app.update(init_liora);
    let reordered = Rc::new(RefCell::new(Vec::new()));
    let handle = app.open_window(size(px(300.0), px(180.0)), |_, cx| {
        let mut list = VirtualizedList::new(3, cx, |index, _, _| {
            div()
                .id(("virtual-cancel-content", index))
                .debug_selector(move || format!("virtual-cancel-content-{index}"))
                .h(px(48.0))
                .w(px(220.0))
                .into_any_element()
        });
        list.set_overdraw(px(0.0));
        list.set_height(Some(px(180.0)));
        list.set_draggable(true);
        let reordered = reordered.clone();
        list.set_on_reorder(move |from, to, _, _| reordered.borrow_mut().push((from, to)));
        list
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, cx| window.draw(cx).clear(cx));
    let state = handle.update(&mut app, |list, _, _| list.list_state())?;
    let first = state
        .bounds_for_item(0)
        .ok_or("first virtual row did not lay out")?;
    let third = state
        .bounds_for_item(2)
        .ok_or("third virtual row did not lay out")?;
    let grip = point(first.left() + px(16.0), first.center().y);
    let target = point(grip.x, third.center().y);
    let modifiers = Modifiers::none();

    window.simulate_mouse_down(grip, MouseButton::Left, modifiers);
    window.simulate_mouse_move(target, MouseButton::Left, modifiers);
    window.update(|window, cx| window.draw(cx).clear(cx));
    window.simulate_mouse_move(target, None, modifiers);
    window.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        reordered.borrow().is_empty(),
        "losing the left-button drag state must not commit a reorder"
    );
    handle.update(&mut app, |list, _, _| {
        assert_eq!(list.order(), &[0, 1, 2]);
    })?;

    window.simulate_mouse_down(grip, MouseButton::Left, modifiers);
    window.simulate_mouse_move(target, MouseButton::Left, modifiers);
    window.update(|window, cx| window.draw(cx).clear(cx));
    window.simulate_mouse_up(target, MouseButton::Left, modifiers);
    window.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(reordered.borrow().as_slice(), &[(0, 2)]);
    handle.update(&mut app, |list, _, _| {
        assert_eq!(list.order(), &[1, 2, 0]);
    })?;
    app.quit();
    Ok(())
}

#[test]
fn public_virtualized_list_drag_commits_once_and_wheel_targets_the_visible_source_row() -> TestResult
{
    let mut app = TestAppContext::single();
    app.update(init_liora);
    let reordered = Rc::new(RefCell::new(Vec::new()));
    let clicked = Rc::new(RefCell::new(Vec::new()));
    let handle = app.open_window(size(px(300.0), px(180.0)), |_, cx| {
        let clicked = clicked.clone();
        let mut list = VirtualizedList::new(60, cx, move |index, _, _| {
            let clicked = clicked.clone();
            div()
                .id(("virtual-content", index))
                .debug_selector(move || format!("virtual-content-{index}"))
                .h(px(32.0))
                .w(px(220.0))
                .bg(rgb(0xaabb00 + index as u32))
                .on_click(move |_, _, _| clicked.borrow_mut().push(index))
                .into_any_element()
        });
        list.set_overdraw(px(0.0));
        list.set_height(Some(px(180.0)));
        list.measure_all_items_for_scrollbar();
        list.set_draggable(true);
        let reordered = reordered.clone();
        list.set_on_reorder(move |from, to, _, _| reordered.borrow_mut().push((from, to)));
        list
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, cx| window.draw(cx).clear(cx));
    let state = handle.update(&mut app, |list, _, _| list.list_state())?;
    let first = state
        .bounds_for_item(0)
        .ok_or("first virtual row did not lay out")?;
    let third = state
        .bounds_for_item(2)
        .ok_or("third virtual row did not lay out")?;
    let grip = point(first.left() + px(16.0), first.center().y);
    let target = point(grip.x, third.center().y);
    window.simulate_mouse_down(grip, MouseButton::Left, Modifiers::none());
    window.simulate_mouse_move(target, MouseButton::Left, Modifiers::none());
    window.update(|window, cx| window.draw(cx).clear(cx));
    window.simulate_mouse_up(target, MouseButton::Left, Modifiers::none());
    window.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(reordered.borrow().as_slice(), &[(0, 2)]);
    handle.update(&mut app, |list, _, _| {
        assert_eq!(&list.order()[..3], &[1, 2, 0])
    })?;
    let moved = window
        .debug_bounds("virtual-content-0")
        .ok_or("moved source row not painted")?;
    let leading = window
        .debug_bounds("virtual-content-1")
        .ok_or("leading source row not painted")?;
    assert!(
        moved.top() > leading.bottom(),
        "reorder must change the rendered source order"
    );
    window.simulate_mouse_up(target, MouseButton::Left, Modifiers::none());
    assert_eq!(
        reordered.borrow().as_slice(),
        &[(0, 2)],
        "idle release cannot commit twice"
    );

    window.simulate_event(ScrollEvent {
        position: point(px(150.0), px(90.0)),
        delta: ScrollDelta::Pixels(point(px(0.0), px(-340.0))),
        modifiers: Modifiers::none(),
        touch_phase: TouchPhase::Moved,
        source: gpui::ScrollSource::Pointer,
    });
    window.update(|window, cx| window.draw(cx).clear(cx));
    let top = state.logical_scroll_top();
    assert!(
        top.item_ix > 2,
        "wheel must move beyond the reordered first rows"
    );
    let visible_index = top.item_ix + 1;
    let visible = state
        .bounds_for_item(visible_index)
        .ok_or("scrolled row not laid out")?;
    let expected = handle.update(&mut app, |list, _, _| list.order()[visible_index])?;
    let (scale, quads) = window.update(|window, _| (window.scale_factor(), window.painted_quads()));
    let painted = quads
        .iter()
        .find(|quad| quad.background.as_solid() == Some(rgb(0xaabb00 + expected as u32).into()))
        .ok_or("scrolled source content not painted")?;
    assert!(painted.bounds.top().0 >= 0.0 && painted.bounds.bottom().0 <= 180.0 * scale);
    window.simulate_click(point(px(150.0), visible.center().y), Modifiers::none());
    assert_eq!(clicked.borrow().as_slice(), &[expected]);
    handle.update(&mut app, |list, _, cx| {
        list.set_item_count(80);
        cx.notify();
    })?;
    window.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        state.logical_scroll_top(),
        top,
        "appending rows must retain the scroll anchor"
    );
    app.quit();
    Ok(())
}
