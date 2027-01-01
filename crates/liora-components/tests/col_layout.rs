use gpui::{
    Bounds, Context, IntoElement, Pixels, Render, TestAppContext, VisualTestContext, Window,
    canvas, div, point, prelude::*, px, size,
};
use liora_components::{Col, Row};
use std::{cell::RefCell, error::Error, rc::Rc};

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

fn required_bounds(
    window: &mut VisualTestContext,
    selector: &'static str,
) -> Result<Bounds<Pixels>, Box<dyn Error>> {
    window
        .debug_bounds(selector)
        .ok_or_else(|| format!("missing Col test bounds for selector {selector}").into())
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

#[test]
fn col_span_changes_relayout_children_and_preserve_pointer_callbacks() -> Result<(), Box<dyn Error>>
{
    struct Surface {
        compact: bool,
        activations: Rc<RefCell<Vec<&'static str>>>,
    }

    impl Render for Surface {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            Row::new()
                .column(
                    Col::new(if self.compact { 6 } else { 12 }).child(
                        div()
                            .id("col-first")
                            .debug_selector(|| "col-first".into())
                            .w_full()
                            .h(px(40.0))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.activations.borrow_mut().push("first");
                                this.compact = true;
                                cx.notify();
                            })),
                    ),
                )
                .column(
                    Col::new(if self.compact { 18 } else { 12 }).child(
                        div()
                            .id("col-second")
                            .debug_selector(|| "col-second".into())
                            .w_full()
                            .h(px(40.0))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.activations.borrow_mut().push("second");
                                this.compact = false;
                                cx.notify();
                            })),
                    ),
                )
        }
    }

    let mut app = TestAppContext::single();
    let activations = Rc::new(RefCell::new(Vec::new()));
    let handle = app.open_window(size(px(240.0), px(100.0)), |_, _| Surface {
        compact: false,
        activations: activations.clone(),
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, cx| window.draw(cx));
    assert_bounds(
        required_bounds(&mut window, "col-first")?,
        0.0,
        0.0,
        120.0,
        40.0,
        "initial first child",
    );
    assert_bounds(
        required_bounds(&mut window, "col-second")?,
        120.0,
        0.0,
        120.0,
        40.0,
        "initial second child",
    );

    let position = point(px(90.0), px(20.0));
    window.simulate_click(position, Default::default());
    window.update(|window, cx| window.draw(cx));
    assert_eq!(*activations.borrow(), ["first"]);
    assert_bounds(
        required_bounds(&mut window, "col-first")?,
        0.0,
        0.0,
        60.0,
        40.0,
        "compact first child",
    );
    assert_bounds(
        required_bounds(&mut window, "col-second")?,
        60.0,
        0.0,
        180.0,
        40.0,
        "expanded second child",
    );

    window.simulate_click(position, Default::default());
    window.update(|window, cx| window.draw(cx));
    assert_eq!(*activations.borrow(), ["first", "second"]);
    assert_bounds(
        required_bounds(&mut window, "col-first")?,
        0.0,
        0.0,
        120.0,
        40.0,
        "restored first child",
    );
    assert_bounds(
        required_bounds(&mut window, "col-second")?,
        120.0,
        0.0,
        120.0,
        40.0,
        "restored second child",
    );
    app.quit();
    Ok(())
}

#[test]
fn nested_columns_share_parent_edges_after_a_leading_span() {
    let mut app = TestAppContext::single();
    let mut window = app.add_empty_window();
    for width in [73., 241., 499., 73.] {
        let measured = Rc::new(RefCell::new(Vec::new()));
        // A leading column places the nested grid at a fractional nonzero origin.
        window.draw(point(px(0.), px(0.)), size(px(width), px(80.)), |_, _| {
            div().w(px(width)).child(
                Row::new()
                    .column(Col::new(5).child(measured_canvas(&measured, 12.)))
                    .column(
                        Col::new(13).row(
                            Row::new()
                                .column(Col::new(7).child(measured_canvas(&measured, 12.)))
                                .column(Col::new(17).child(measured_canvas(&measured, 12.))),
                        ),
                    )
                    .column(Col::new(6).child(measured_canvas(&measured, 12.))),
            )
        });
        let cells = measured.borrow();
        assert_eq!(cells.len(), 4);
        assert_eq!(cells[0].left(), px(0.));
        assert_eq!(cells[3].right(), px(width));
        for pair in cells.windows(2) {
            assert_eq!(pair[0].right(), pair[1].left());
            assert_eq!(pair[0].top(), pair[1].top());
        }
        let split = width * (5. + 13. * 7. / 24.) / 24.;
        assert!((f32::from(cells[1].right()) - split).abs() <= 1.);
    }
    app.quit();
}
