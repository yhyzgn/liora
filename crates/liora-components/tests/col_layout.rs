use gpui::{Bounds, IntoElement, Pixels, TestAppContext, canvas, div, point, prelude::*, px, size};
use liora_components::{Col, Row};
use std::{cell::RefCell, rc::Rc};

fn measured_canvas(bounds: &Rc<RefCell<Vec<Bounds<Pixels>>>>, height: f32) -> impl IntoElement {
    let bounds = bounds.clone();
    canvas(
        move |rect, _, _| bounds.borrow_mut().push(rect),
        |_, _, _, _| {},
    )
    .w_full()
    .h(px(height))
}

fn assert_bounds(
    rect: Bounds<Pixels>,
    left: f32,
    top: f32,
    width: f32,
    height: f32,
    context: &str,
) {
    assert!(
        (f32::from(rect.left()) - left).abs() <= 1.0,
        "{context}: left {rect:?}, expected {left}"
    );
    assert!(
        (f32::from(rect.top()) - top).abs() <= 1.0,
        "{context}: top {rect:?}, expected {top}"
    );
    assert!(
        (f32::from(rect.size.width) - width).abs() <= 1.0,
        "{context}: width {rect:?}, expected {width}"
    );
    assert!(
        (f32::from(rect.size.height) - height).abs() <= 1.0,
        "{context}: height {rect:?}, expected {height}"
    );
}

#[test]
fn col_clamps_spans_and_stacks_nested_rows_through_test_window() {
    let mut cx = TestAppContext::single();

    for span in [25, u8::MAX] {
        let bounds = Rc::new(RefCell::new(Vec::new()));
        let first = bounds.clone();
        let second = bounds.clone();
        cx.add_empty_window().draw(
            point(px(0.0), px(0.0)),
            size(px(240.0), px(100.0)),
            |_, _| {
                div().w(px(240.0)).child(
                    Row::new()
                        .column(Col::new(span).child(measured_canvas(&first, 20.0)))
                        .column(Col::new(1).child(measured_canvas(&second, 20.0))),
                )
            },
        );
        let bounds = bounds.borrow();
        assert_eq!(bounds.len(), 2, "span {span}");
        assert_bounds(
            bounds[0],
            0.0,
            0.0,
            240.0,
            20.0,
            &format!("clamped span {span}"),
        );
        assert_bounds(
            bounds[1],
            0.0,
            20.0,
            10.0,
            20.0,
            &format!("wrapped span after {span}"),
        );
    }

    let bounds = Rc::new(RefCell::new(Vec::new()));
    let first = bounds.clone();
    let second = bounds.clone();
    let third = bounds.clone();
    cx.add_empty_window().draw(
        point(px(0.0), px(0.0)),
        size(px(240.0), px(100.0)),
        |_, _| {
            div().w(px(240.0)).child(
                Row::new().column(
                    Col::new(12)
                        .row(
                            Row::new()
                                .column(Col::new(12).child(measured_canvas(&first, 12.0)))
                                .column(Col::new(12).child(measured_canvas(&second, 12.0))),
                        )
                        .rows(vec![
                            Row::new().column(Col::new(24).child(measured_canvas(&third, 12.0))),
                        ]),
                ),
            )
        },
    );
    let bounds = bounds.borrow();
    assert_eq!(bounds.len(), 3);
    assert_bounds(bounds[0], 0.0, 0.0, 60.0, 12.0, "nested row first column");
    assert_bounds(bounds[1], 60.0, 0.0, 60.0, 12.0, "nested row second column");
    assert_bounds(bounds[2], 0.0, 12.0, 120.0, 12.0, "nested rows second line");
}
