//! Row module.
//!
//! This public module implements the Liora grid row helper for row/column layouts. It keeps the reusable
//! component logic inside `liora-components` rather than host applications so
//! downstream GPUI applications can compose the same behavior with their own
//! app state, assets, and release policy.
//!
//! ## Usage model
//!
//! Components in this module render native GPUI element trees. Stateless builder
//! values can be constructed inline, while controls with focus, selection,
//! popup, drag, or editing state should be stored as `gpui::Entity<T>` fields in
//! the parent view so state survives GPUI render passes.
//!
//! ## Design contract
//!
//! The implementation should use Liora theme tokens from `liora-core` and
//! `liora-theme`, keep accessibility-oriented keyboard/pointer behavior close to
//! the component, and avoid app-specific host-application resources in this SDK
//! crate.

use crate::Col;
use gpui::{App, IntoElement, RenderOnce, ViewElement as Component, Window, prelude::*};

/// Data model used by row rendering.
pub struct Row {
    justify: Option<RowJustify>,
    align: Option<RowAlign>,
    children: Vec<gpui::AnyElement>,
}

#[derive(Clone, Copy)]
/// Options that control row justify behavior.
pub enum RowJustify {
    /// Packs row children at the start edge.
    Start,
    /// Centers row children on the main axis.
    Center,
    /// Packs row children at the end edge.
    End,
    /// Distributes row children with space between items.
    SpaceBetween,
    /// Distributes row children with space around items.
    SpaceAround,
}
#[derive(Clone, Copy)]
/// Options that control row align behavior.
pub enum RowAlign {
    /// Places the overlay above the anchor.
    Top,
    /// Aligns row children to the vertical center.
    Middle,
    /// Places the overlay below the anchor.
    Bottom,
}

impl Row {
    /// Creates `Row` with default theme-driven styling and no optional callbacks attached.
    pub fn new() -> Self {
        Self {
            justify: None,
            align: None,
            children: vec![],
        }
    }
    /// Sets main-axis distribution for child content.
    pub fn justify(mut self, j: RowJustify) -> Self {
        self.justify = Some(j);
        self
    }
    /// Sets cross-axis alignment for child content.
    pub fn align(mut self, a: RowAlign) -> Self {
        self.align = Some(a);
        self
    }
    /// Adds a child element to the component body.
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
    /// Shorthand for adding a column.
    pub fn column(mut self, col: Col) -> Self {
        self.children.push(col.into_any_element());
        self
    }
}

impl RenderOnce for Row {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        // Fill available horizontal width so percentage-based Col spans resolve cleanly
        // even when Row is placed inside an items_start flex column.
        let mut row = gpui::div().flex().flex_row().flex_wrap().w_full();
        match self.justify {
            Some(RowJustify::Start) => {
                row = row.justify_start();
            }
            Some(RowJustify::Center) => {
                row = row.justify_center();
            }
            Some(RowJustify::End) => {
                row = row.justify_end();
            }
            Some(RowJustify::SpaceBetween) => {
                row = row.justify_between();
            }
            Some(RowJustify::SpaceAround) => {
                row = row.justify_around();
            }
            None => {}
        }
        match self.align {
            Some(RowAlign::Top) => {
                row = row.items_start();
            }
            Some(RowAlign::Middle) => {
                row = row.items_center();
            }
            Some(RowAlign::Bottom) => {
                row = row.items_end();
            }
            None => {}
        }
        row.children(self.children)
    }
}

impl IntoElement for Row {
    type Element = Component<Self>;
    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Bounds, Pixels, TestAppContext, canvas, div, point, px, size};
    use std::{cell::RefCell, rc::Rc};

    #[gpui::test]
    fn twenty_four_column_rows_keep_spans_on_the_same_line(cx: &mut TestAppContext) {
        // Narrow widths force adjacent columns to divide fractional pixels.
        for width in [25.0, 47.0, 73.0, 240.0, 241.0, 800.0] {
            for spans in [
                &[24][..],
                &[12, 12][..],
                &[8, 8, 8][..],
                &[6, 6, 6, 6][..],
                &[1; 24][..],
                &[4, 20][..],
                &[2, 22][..],
                &[4, 4][..],
                &[5, 7][..],
                &[0, 24][..],
                &[5, 7, 12][..],
                &[12, 12, 6][..],
            ] {
                let bounds = Rc::new(RefCell::new(Vec::<Bounds<Pixels>>::new()));
                cx.add_empty_window().draw(
                    point(px(0.0), px(0.0)),
                    size(px(width), px(100.0)),
                    |_, _| {
                        let mut row = Row::new();
                        for &span in spans {
                            let bounds = bounds.clone();
                            row = row.column(
                                Col::new(span).child(
                                    canvas(
                                        move |rect, _, _| bounds.borrow_mut().push(rect),
                                        |_, _, _, _| {},
                                    )
                                    .w_full()
                                    .h(px(20.0)),
                                ),
                            );
                        }
                        div().w(px(width)).child(row)
                    },
                );

                let bounds = bounds.borrow();
                assert_eq!(bounds.len(), spans.len());
                let mut used = 0;
                let mut line = 0;
                for (&span, rect) in spans.iter().zip(bounds.iter()) {
                    if used + span > 24 {
                        used = 0;
                        line += 1;
                    }
                    let expected_left = width * used as f32 / 24.0;
                    let expected_width = width * span as f32 / 24.0;
                    assert!(
                        (f32::from(rect.left()) - expected_left).abs() <= 1.0,
                        "{spans:?} at {width}px: {rect:?}"
                    );
                    assert_eq!(rect.top(), px(line as f32 * 20.0), "{spans:?} at {width}px");
                    assert!((f32::from(rect.size.width) - expected_width).abs() <= 1.0);
                    used += span;
                    if used == 24 {
                        assert_eq!(rect.right(), px(width), "{spans:?} at {width}px");
                    }
                }
            }
        }
    }

    #[test]
    fn row_center_justify_and_bottom_align_position_children_in_a_real_window()
    -> Result<(), Box<dyn std::error::Error>> {
        use gpui::{Context, Render, VisualTestContext, Window};

        struct Surface;
        impl Render for Surface {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                Row::new()
                    .justify(RowJustify::Center)
                    .align(RowAlign::Bottom)
                    .child(
                        div()
                            .debug_selector(|| "row-first".into())
                            .w(px(20.0))
                            .h(px(20.0)),
                    )
                    .child(
                        div()
                            .debug_selector(|| "row-second".into())
                            .w(px(30.0))
                            .h(px(40.0)),
                    )
            }
        }

        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let handle = app.open_window(size(px(200.0), px(100.0)), |_, _| Surface);
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.draw(cx));

        let first = window
            .debug_bounds("row-first")
            .ok_or("missing first row child bounds")?;
        let second = window
            .debug_bounds("row-second")
            .ok_or("missing second row child bounds")?;
        assert_eq!(first.origin, point(px(75.0), px(80.0)));
        assert_eq!(second.origin, point(px(95.0), px(60.0)));
        app.quit();
        Ok(())
    }
}
