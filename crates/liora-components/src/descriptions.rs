//! Descriptions module.
//!
//! This public module implements the Liora description-list component for structured key/value details. It keeps the reusable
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

use gpui::{AnyElement, App, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, px};
use liora_core::Config;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
/// Options that control descriptions direction behavior.
pub enum DescriptionsDirection {
    #[default]
    /// Lays out content in the horizontal direction.
    Horizontal,
    /// Lays out content in the vertical direction.
    Vertical,
}

/// Data model used by description item rendering.
pub struct DescriptionItem {
    /// User-facing label rendered for this item.
    pub label: SharedString,
    /// Machine-readable value represented by this item.
    pub value: AnyElement,
    /// Number of columns occupied by this descriptions item.
    pub span: u32,
}

/// Fluent native GPUI component for rendering Liora descriptions.
pub struct Descriptions {
    title: Option<SharedString>,
    extra: Option<AnyElement>,
    column: u32,
    direction: DescriptionsDirection,
    border: bool,
    items: Vec<DescriptionItem>,
}

impl Descriptions {
    /// Creates `Descriptions` with default theme-driven styling and no optional callbacks attached.
    pub fn new() -> Self {
        Self {
            title: None,
            extra: None,
            column: 3,
            direction: DescriptionsDirection::Horizontal,
            border: false,
            items: vec![],
        }
    }

    /// Sets the primary title text displayed by the component.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the extra value used by the component.
    pub fn extra(mut self, extra: impl IntoElement) -> Self {
        self.extra = Some(extra.into_any_element());
        self
    }

    /// Sets the column value used by the component.
    pub fn column(mut self, c: u32) -> Self {
        self.column = c.max(1);
        self
    }

    /// Selects the layout or animation direction.
    pub fn direction(mut self, d: DescriptionsDirection) -> Self {
        self.direction = d;
        self
    }

    /// Toggles or applies the component border treatment.
    pub fn border(mut self, b: bool) -> Self {
        self.border = b;
        self
    }

    /// Performs the item operation used by this component.
    pub fn item(
        mut self,
        label: impl Into<SharedString>,
        value: impl IntoElement,
        span: u32,
    ) -> Self {
        self.items.push(DescriptionItem {
            label: label.into(),
            value: value.into_any_element(),
            span: span.max(1),
        });
        self
    }
}

impl RenderOnce for Descriptions {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (text_1, text_2, text_3, border_color, hover, radius) = {
            let theme = &cx.global::<Config>().theme;
            (
                theme.neutral.text_1,
                theme.neutral.text_2,
                theme.neutral.text_3,
                theme.neutral.border,
                theme.neutral.hover,
                theme.radius.sm,
            )
        };
        let column = self.column;
        let border = self.border;
        let direction = self.direction;

        // Group items into rows
        let mut rows: Vec<Vec<DescriptionItem>> = vec![];
        let mut current_row: Vec<DescriptionItem> = vec![];
        let mut current_span = 0;

        for mut item in self.items {
            let item_span = item.span.min(column);
            item.span = item_span;
            if item_span > column - current_span {
                if let Some(last) = current_row.last_mut() {
                    last.span += column - current_span;
                }
                rows.push(current_row);
                current_row = vec![];
                current_span = 0;
            }
            current_span += item_span;
            current_row.push(item);
        }
        if !current_row.is_empty() {
            if let Some(last) = current_row.last_mut() {
                last.span += column - current_span;
            }
            rows.push(current_row);
        }

        div()
            .flex()
            .flex_col()
            .w_full()
            .gap_4()
            .when(self.title.is_some() || self.extra.is_some(), |s| {
                s.child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .when_some(self.title, |s, t| {
                            s.child(
                                div()
                                    .text_lg()
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(text_1)
                                    .child(t),
                            )
                        })
                        .when_some(self.extra, |s, e| s.child(e)),
                )
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .when(border, |s| {
                        s.border_1()
                            .border_color(border_color)
                            .rounded(px(radius))
                            .overflow_hidden()
                    })
                    .children(rows.into_iter().enumerate().map(|(row_idx, row)| {
                        div()
                            .flex()
                            .flex_row()
                            .w_full()
                            .when(border && row_idx > 0, |s| {
                                s.border_t_1().border_color(border_color)
                            })
                            .children(row.into_iter().enumerate().map(|(col_idx, item)| {
                                let width = gpui::relative(item.span as f32 / column as f32);
                                let cell = div()
                                    .w(width)
                                    .min_w_0()
                                    .flex()
                                    .when(border && col_idx > 0, |s| {
                                        s.border_l_1().border_color(border_color)
                                    });

                                match direction {
                                    DescriptionsDirection::Horizontal => {
                                        // Keep long labels from consuming the value's share of the cell.
                                        let label = div().min_w_0().max_w(gpui::relative(0.5));
                                        let value = div().flex_1().min_w_0();
                                        if border {
                                            // Stretch label and value to the same row height so
                                            // the shaded label column and divider span wrapped text.
                                            cell.flex_row()
                                                .items_stretch()
                                                .child(
                                                    label
                                                        .p_3()
                                                        .bg(hover)
                                                        .border_r_1()
                                                        .border_color(border_color)
                                                        .child(
                                                            div()
                                                                .text_sm()
                                                                .font_weight(gpui::FontWeight::BOLD)
                                                                .text_color(text_2)
                                                                .child(item.label),
                                                        ),
                                                )
                                                .child(
                                                    value.p_3().child(
                                                        div()
                                                            .text_sm()
                                                            .text_color(text_1)
                                                            .child(item.value),
                                                    ),
                                                )
                                        } else {
                                            cell.flex_row()
                                                .items_center()
                                                .gap_2()
                                                .p_1()
                                                .child(
                                                    label
                                                        .text_sm()
                                                        .text_color(text_3)
                                                        .child(format!("{}:", item.label)),
                                                )
                                                .child(
                                                    value
                                                        .text_sm()
                                                        .text_color(text_1)
                                                        .child(item.value),
                                                )
                                        }
                                    }
                                    DescriptionsDirection::Vertical => {
                                        if border {
                                            cell.flex_col()
                                                .child(
                                                    div()
                                                        .p_3()
                                                        .bg(hover)
                                                        .border_b_1()
                                                        .border_color(border_color)
                                                        .child(
                                                            div()
                                                                .text_sm()
                                                                .font_weight(gpui::FontWeight::BOLD)
                                                                .text_color(text_2)
                                                                .child(item.label),
                                                        ),
                                                )
                                                .child(
                                                    div().p_3().child(
                                                        div()
                                                            .text_sm()
                                                            .text_color(text_1)
                                                            .child(item.value),
                                                    ),
                                                )
                                        } else {
                                            cell.flex_col()
                                                .gap_1()
                                                .p_1()
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .text_color(text_3)
                                                        .child(item.label),
                                                )
                                                .child(
                                                    div()
                                                        .text_sm()
                                                        .text_color(text_1)
                                                        .child(item.value),
                                                )
                                        }
                                    }
                                }
                            }))
                    })),
            )
    }
}

impl IntoElement for Descriptions {
    type Element = gpui::ViewElement<Self>;
    fn into_element(self) -> Self::Element {
        gpui::ViewElement::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn column_changes_preserve_every_value_in_reading_order(cx: &mut gpui::TestAppContext) {
        use std::{cell::RefCell, rc::Rc};
        cx.update(crate::init_liora);
        let mut window = cx.add_empty_window();
        for border in [false, true] {
            for direction in [
                DescriptionsDirection::Horizontal,
                DescriptionsDirection::Vertical,
            ] {
                for (columns, width) in [(3, 720.), (2, 480.), (1, 212.), (3, 720.)] {
                    let observed = Rc::new(RefCell::new(Vec::new()));
                    window.draw(
                        gpui::point(px(0.), px(0.)),
                        gpui::size(px(width), px(1200.)),
                        |_, _| {
                            let mut description = Descriptions::new()
                                .column(columns)
                                .border(border)
                                .direction(direction);
                            // Spans cross row boundaries differently at each column count.
                            for (index, span) in [1, 2, 1, 1, 2, 1].into_iter().enumerate() {
                                let values = observed.clone();
                                let value = div().child("A long value with several words").child(
                                    gpui::canvas(
                                        move |bounds, _, _| {
                                            values.borrow_mut().push((index, bounds))
                                        },
                                        |_, _, _, _| {},
                                    )
                                    .w_full()
                                    .h(px(1.)),
                                );
                                description =
                                    description.item("地区与街道名称 Long label", value, span);
                            }
                            div().w(px(width)).child(description)
                        },
                    );
                    let values = observed.borrow();
                    assert_eq!(values.len(), 6);
                    // Include the unused span filled by the last cell of each row.
                    let ends = match columns {
                        3 => [1, 3, 1, 3, 2, 3],
                        2 => [2, 2, 1, 2, 2, 2],
                        _ => [1; 6],
                    };
                    for (expected, (index, bounds)) in values.iter().enumerate() {
                        assert_eq!(*index, expected);
                        assert!(
                            bounds.size.width > px(0.)
                                && bounds.left() >= px(0.)
                                && bounds.right()
                                    <= px(width * ends[expected] as f32 / columns as f32),
                            "{direction:?} border={border} width={width} {values:?}"
                        );
                    }
                }
            }
        }
    }

    #[gpui::test]
    fn descriptions_zero_column_and_span_match_one_column_layout(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| liora_core::init_liora(cx, liora_theme::Theme::light()));
        let widths = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let observed = widths.clone();
        cx.add_empty_window().draw(
            gpui::point(px(0.0), px(0.0)),
            gpui::size(px(300.0), px(300.0)),
            move |_, _| {
                let first = observed.clone();
                let second = observed.clone();
                let reference = observed.clone();
                div()
                    .w(px(300.0))
                    .flex()
                    .flex_col()
                    .child(
                        Descriptions::new()
                            .column(0)
                            .direction(DescriptionsDirection::Vertical)
                            .item(
                                "zero span",
                                gpui::canvas(
                                    move |bounds, _, _| first.borrow_mut().push(bounds.size.width),
                                    |_, _, _, _| {},
                                )
                                .w_full()
                                .h(px(20.0)),
                                0,
                            )
                            .item(
                                "one span",
                                gpui::canvas(
                                    move |bounds, _, _| second.borrow_mut().push(bounds.size.width),
                                    |_, _, _, _| {},
                                )
                                .w_full()
                                .h(px(20.0)),
                                1,
                            ),
                    )
                    .child(
                        Descriptions::new()
                            .column(1)
                            .direction(DescriptionsDirection::Vertical)
                            .item(
                                "reference",
                                gpui::canvas(
                                    move |bounds, _, _| {
                                        reference.borrow_mut().push(bounds.size.width)
                                    },
                                    |_, _, _, _| {},
                                )
                                .w_full()
                                .h(px(20.0)),
                                1,
                            ),
                    )
            },
        );
        let widths = widths.borrow();
        assert_eq!(widths.len(), 3);
        assert!(widths[0] > px(0.0));
        assert_eq!(widths[0], widths[1]);
        assert_eq!(widths[0], widths[2]);
    }

    #[gpui::test]
    fn descriptions_oversized_span_matches_full_row_width(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| liora_core::init_liora(cx, liora_theme::Theme::light()));
        let widths = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let observed = widths.clone();
        cx.add_empty_window().draw(
            gpui::point(px(0.0), px(0.0)),
            gpui::size(px(300.0), px(300.0)),
            move |_, _| {
                let mut descriptions = Descriptions::new()
                    .column(1)
                    .direction(DescriptionsDirection::Vertical);
                for span in [1, 2, u32::MAX] {
                    let observed = observed.clone();
                    descriptions = descriptions.item(
                        "",
                        gpui::canvas(
                            move |bounds, _, _| observed.borrow_mut().push(bounds.size.width),
                            |_, _, _, _| {},
                        )
                        .w_full()
                        .h(px(1.0)),
                        span,
                    );
                }
                div().w(px(300.0)).child(descriptions)
            },
        );
        let widths = widths.borrow();
        assert_eq!(widths.len(), 3);
        assert!(widths[0] > px(0.0));
        assert_eq!(widths[1], widths[0]);
        assert_eq!(widths[2], widths[0]);
    }

    #[gpui::test]
    fn descriptions_in_range_spans_keep_widths_and_last_cell_expansion(
        cx: &mut gpui::TestAppContext,
    ) {
        cx.update(|cx| liora_core::init_liora(cx, liora_theme::Theme::light()));
        let widths = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let observed = widths.clone();
        cx.add_empty_window().draw(
            gpui::point(px(0.0), px(0.0)),
            gpui::size(px(300.0), px(300.0)),
            move |_, _| {
                let mut descriptions = Descriptions::new()
                    .column(3)
                    .direction(DescriptionsDirection::Vertical);
                for span in [1, 2, 1, 1, 1, 2] {
                    let observed = observed.clone();
                    descriptions = descriptions.item(
                        "",
                        gpui::canvas(
                            move |bounds, _, _| observed.borrow_mut().push(bounds.size.width),
                            |_, _, _, _| {},
                        )
                        .w_full()
                        .h(px(1.0)),
                        span,
                    );
                }
                div().w(px(300.0)).child(descriptions)
            },
        );
        let widths = widths.borrow();
        assert_eq!(widths.len(), 6);
        assert_eq!(widths[1] - widths[0], px(100.0));
        assert_eq!(widths[2..5], [widths[0]; 3]);
        assert_eq!(widths[5] - widths[0], px(200.0));
    }

    #[gpui::test]
    fn descriptions_maximum_column_wraps_full_row_without_overflow(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| liora_core::init_liora(cx, liora_theme::Theme::light()));
        let bounds = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let observed = bounds.clone();
        cx.add_empty_window().draw(
            gpui::point(px(0.0), px(0.0)),
            gpui::size(px(300.0), px(300.0)),
            move |_, _| {
                let mut descriptions = Descriptions::new()
                    .column(u32::MAX)
                    .direction(DescriptionsDirection::Vertical);
                for span in [u32::MAX, 1] {
                    let observed = observed.clone();
                    descriptions = descriptions.item(
                        "",
                        gpui::canvas(
                            move |bounds, _, _| observed.borrow_mut().push(bounds),
                            |_, _, _, _| {},
                        )
                        .w_full()
                        .h(px(1.0)),
                        span,
                    );
                }
                div().w(px(300.0)).child(descriptions)
            },
        );
        let bounds = bounds.borrow();
        assert_eq!(bounds.len(), 2);
        assert!(bounds[0].size.width > px(0.0));
        assert!(bounds[1].size.width > px(0.0));
        assert_eq!(bounds[1].size.width, bounds[0].size.width);
        assert!(bounds[0].size.height > px(0.0));
        assert!(bounds[1].origin.y >= bounds[0].origin.y + bounds[0].size.height);
    }
}
