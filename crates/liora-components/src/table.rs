//! A native table with sortable columns, striped rows and a loading overlay

use crate::{Spinner, gpui_compat::element_id};
use gpui::{
    AnyElement, App, IntoElement, Pixels, RenderOnce, SharedString, ViewElement as Component,
    Window, div, prelude::*, px,
};
use liora_core::Config;
use liora_icons::Icon;
use liora_icons_lucide::IconName;
use std::{cell::OnceCell, collections::HashMap, sync::Arc};

mod identity;
pub(crate) use identity::TableId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
/// Options that control table align behavior
pub enum TableAlign {
    #[default]
    /// Places the overlay to the left of the anchor
    Left,
    /// Aligns content using the center position
    Center,
    /// Places the overlay to the right of the anchor
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Options that control table fixed-column edge behavior
pub enum TableColumnFixed {
    /// Pins the column to the leading side in data-table layouts
    Left,
    /// Pins the column to the trailing side in data-table layouts
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Options that control table sort order behavior
pub enum TableSortOrder {
    /// Sorts table rows in ascending order
    Ascending,
    /// Sorts table rows in descending order
    Descending,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Fluent native GPUI component for rendering Liora table sort state
pub struct TableSortState {
    /// Stable key used to identify this entry in collections and callbacks
    pub key: SharedString,
    /// Current sort order for this column, if sorting is enabled
    pub order: Option<TableSortOrder>,
}

/// Data model used by table column rendering
pub struct TableColumn {
    /// Stable key used to identify this entry in collections and callbacks
    pub key: SharedString,
    /// User-facing label rendered for this item
    pub label: SharedString,
    /// Custom header element rendered instead of a text label
    pub header: Option<AnyElement>,
    /// Width used by layout or hit-testing calculations
    pub width: Option<Pixels>,
    /// Minimum column width requested by table layout
    pub min_width: Pixels,
    /// Horizontal alignment for cell content
    pub align: TableAlign,
    /// Whether the column can be toggled through sort states
    pub sortable: bool,
    /// Optional fixed edge used by data-table and virtualized-table layouts
    pub fixed: Option<TableColumnFixed>,
}

/// Data model used by table cell rendering
pub struct TableCell {
    /// Stable key used to identify this entry in collections and callbacks
    pub key: SharedString,
    /// Machine-readable value represented by this item
    pub value: AnyElement,
}

/// Data model used by table row rendering
pub struct TableRow {
    cells: Vec<TableCell>,
}

/// Fluent native GPUI component for rendering Liora table
pub struct Table {
    id: TableId,
    columns: Vec<TableColumn>,
    rows: Vec<TableRow>,
    border: bool,
    stripe: bool,
    loading: bool,
    fixed_header: bool,
    height: Option<Pixels>,
    empty_text: SharedString,
    sort_key: Option<SharedString>,
    sort_order: Option<TableSortOrder>,
    on_sort_change: Option<Arc<dyn Fn(TableSortState, &mut Window, &mut App) + 'static>>,
}

impl TableColumn {
    /// Creates `TableColumn` initialized from the supplied key, and label
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            header: None,
            width: None,
            min_width: px(120.0),
            align: TableAlign::Left,
            sortable: false,
            fixed: None,
        }
    }

    /// Sets the header value used by the component
    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    /// Sets the component width token used during GPUI layout
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// Applies the predefined width sm sizing preset
    pub fn width_sm(self) -> Self {
        self.width(px(120.0))
    }

    /// Sets the minimum width limit
    pub fn min_width(mut self, width: impl Into<Pixels>) -> Self {
        self.min_width = width.into();
        self
    }

    /// Applies the predefined min width lg sizing preset
    pub fn min_width_lg(self) -> Self {
        self.min_width(px(260.0))
    }

    /// Sets cross-axis alignment for child content
    pub fn align(mut self, align: TableAlign) -> Self {
        self.align = align;
        self
    }

    /// Toggles sortable behavior
    pub fn sortable(mut self) -> Self {
        self.sortable = true;
        self
    }

    /// Marks the column as fixed to the leading side for data-table layouts
    pub fn fixed_left(mut self) -> Self {
        self.fixed = Some(TableColumnFixed::Left);
        self
    }

    /// Marks the column as fixed to the trailing side for data-table layouts
    pub fn fixed_right(mut self) -> Self {
        self.fixed = Some(TableColumnFixed::Right);
        self
    }

    /// Assigns an explicit fixed-column edge
    pub fn fixed(mut self, fixed: Option<TableColumnFixed>) -> Self {
        self.fixed = fixed;
        self
    }
}

// The first unordered wide row pays for this index once per render.
fn unique_column_index(columns: &[TableColumn]) -> Option<HashMap<&str, usize>> {
    let mut index = HashMap::with_capacity(columns.len());
    for (slot, column) in columns.iter().enumerate() {
        if index.insert(column.key.as_str(), slot).is_some() {
            // Repeated headers must consume successive cells with the same key.
            return None;
        }
    }
    Some(index)
}

impl TableRow {
    /// Creates `TableRow` with default theme-driven styling and no optional callbacks attached
    pub fn new() -> Self {
        Self { cells: vec![] }
    }

    /// Adds the supplied cell to the component
    pub fn cell(mut self, key: impl Into<SharedString>, value: impl IntoElement) -> Self {
        self.cells.push(TableCell {
            key: key.into(),
            value: value.into_any_element(),
        });
        self
    }

    fn column_values<'a>(
        mut self,
        columns: &'a [TableColumn],
        index: &OnceCell<Option<HashMap<&'a str, usize>>>,
    ) -> impl FnMut(&SharedString) -> Option<AnyElement> {
        // An aligned prefix needs no shifts or per-row allocation, even for repeated keys.
        let ordered = self
            .cells
            .iter()
            .zip(columns)
            .all(|(cell, column)| cell.key == column.key);
        let mut aligned = ordered.then(|| std::mem::take(&mut self.cells).into_iter());

        // Narrow rows are cheaper to scan than to allocate and populate indexed slots.
        let mut indexed = None;
        if !ordered
            && columns.len() >= 16
            && let Some(index) = index.get_or_init(|| unique_column_index(columns))
        {
            let mut slots = Vec::with_capacity(columns.len());
            slots.resize_with(columns.len(), || None);
            for cell in self.cells.drain(..) {
                if let Some(&slot) = index.get(cell.key.as_str()) {
                    // Ignore surplus cells after the first match for a unique header.
                    slots[slot].get_or_insert(cell.value);
                }
            }
            indexed = Some(slots.into_iter());
        }
        move |key| {
            if let Some(cells) = &mut aligned {
                cells.next().map(|cell| cell.value)
            } else if let Some(cells) = &mut indexed {
                cells.next().flatten()
            } else {
                self.take_cell(key)
            }
        }
    }

    fn take_cell(&mut self, key: &SharedString) -> Option<AnyElement> {
        self.cells
            .iter()
            .position(|cell| &cell.key == key)
            .map(|index| self.cells.remove(index).value)
    }
}

impl Table {
    /// Defaults to sibling order at the construction site, use explicit IDs for reorderable tables
    #[track_caller]
    pub fn new(columns: Vec<TableColumn>) -> Self {
        Self {
            id: TableId::automatic(),
            columns,
            rows: vec![],
            border: false,
            stripe: false,
            loading: false,
            fixed_header: false,
            height: None,
            empty_text: "暂无数据".into(),
            sort_key: None,
            sort_order: None,
            on_sort_change: None,
        }
    }

    /// Assigns a stable element id used by GPUI state, hit testing, and automated interaction tests
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = TableId::Explicit(id.into());
        self
    }

    /// Sets the row value used by the component
    pub fn row(mut self, row: TableRow) -> Self {
        self.rows.push(row);
        self
    }

    /// Appends rows in display order
    pub fn rows(mut self, rows: impl IntoIterator<Item = TableRow>) -> Self {
        self.rows.extend(rows);
        self
    }

    /// Toggles or applies the component border treatment
    pub fn border(mut self, border: bool) -> Self {
        self.border = border;
        self
    }

    /// Sets the stripe value used by the component
    pub fn stripe(mut self, stripe: bool) -> Self {
        self.stripe = stripe;
        self
    }

    /// Shows a spinner and blocks pointer input to the table while loading
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Sets the fixed header value used by the component
    pub fn fixed_header(mut self, fixed_header: bool) -> Self {
        self.fixed_header = fixed_header;
        self
    }

    /// Sets the component height token used during GPUI layout
    pub fn height(mut self, height: impl Into<Pixels>) -> Self {
        self.height = Some(height.into());
        self
    }

    /// Applies the predefined height md sizing preset
    pub fn height_md(self) -> Self {
        self.height(px(260.0))
    }

    /// Sets the message displayed when no rows are available
    pub fn empty_text(mut self, text: impl Into<SharedString>) -> Self {
        self.empty_text = text.into();
        self
    }

    /// Sets the sort value used by the component
    pub fn sort(mut self, key: impl Into<SharedString>, order: Option<TableSortOrder>) -> Self {
        self.sort_key = Some(key.into());
        self.sort_order = order;
        self
    }

    /// Registers a callback that runs when sort change occurs
    pub fn on_sort_change(
        mut self,
        f: impl Fn(TableSortState, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_sort_change = Some(Arc::new(f));
        self
    }
}

impl RenderOnce for Table {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (id, root) = self.id.resolve("table", window, cx);
        let theme = cx.global::<Config>().theme.clone();
        let mut columns = self.columns;
        let has_rows = !self.rows.is_empty();
        let border = self.border;
        let stripe = self.stripe;
        let fixed_header = self.fixed_header || self.height.is_some();
        let height = self.height;
        let body_id = format!("{id}-body");
        let row_id_prefix = id.clone();
        let sort_key = self.sort_key;
        let sort_order = self.sort_order;
        let on_sort_change = self.on_sort_change.filter(|_| !self.loading);

        let header = div()
            .flex()
            .flex_row()
            .w_full()
            .bg(theme.neutral.hover)
            .border_b_1()
            .border_color(theme.neutral.border)
            .children(columns.iter_mut().enumerate().map(|(index, column)| {
                let active_order = if sort_key.as_ref() == Some(&column.key) {
                    sort_order
                } else {
                    None
                };
                table_header_cell(
                    table_cell_shell(column, border, index),
                    column,
                    index,
                    &theme,
                    active_order,
                    on_sort_change.clone(),
                    &id,
                )
            }));

        let body = if has_rows {
            let index = OnceCell::new();
            div()
                .flex()
                .flex_col()
                .w_full()
                .children(
                    self.rows
                        .into_iter()
                        .enumerate()
                        .map(|(row_index, table_row)| {
                            let mut take_value = table_row.column_values(&columns, &index);
                            let striped = stripe && row_index % 2 == 1;
                            let row_shell = div()
                                .id(element_id(format!("{}-row-{}", row_id_prefix, row_index)));
                            #[cfg(test)]
                            let row_shell = row_shell
                                .debug_selector(|| format!("{row_id_prefix}-row-{row_index}"));
                            row_shell
                                .flex()
                                .flex_row()
                                .w_full()
                                .bg(if striped {
                                    theme.neutral.hover.opacity(0.45)
                                } else {
                                    theme.neutral.card
                                })
                                .hover(|s| s.bg(theme.primary.light_9))
                                .when(row_index > 0, |s| {
                                    s.border_t_1().border_color(theme.neutral.divider)
                                })
                                .children(columns.iter().enumerate().map(move |(index, column)| {
                                    let value = take_value(&column.key)
                                        .unwrap_or_else(|| div().into_any_element());
                                    table_cell_shell(column, border, index)
                                        .id(("table-cell", index))
                                        .min_h(px(48.0))
                                        .py_3()
                                        .child(
                                            div()
                                                .text_size(px(theme.font_size.sm))
                                                .text_color(theme.neutral.text_1)
                                                .child(value),
                                        )
                                }))
                        }),
                )
                .into_any_element()
        } else {
            div()
                .w_full()
                .min_h(px(180.0))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_2()
                        .child(
                            Icon::new(IconName::PackageOpen)
                                .size(px(40.0))
                                .color(theme.neutral.text_3),
                        )
                        .child(
                            div()
                                .text_sm()
                                .text_color(theme.neutral.text_3)
                                .child(self.empty_text),
                        ),
                )
                .into_any_element()
        };

        let body = div()
            .w_full()
            .id(element_id(body_id))
            .when(fixed_header, |s| s.overflow_y_scroll())
            .when_some(height, |s, h| s.max_h(h))
            .child(body);

        root.id(id)
            .relative()
            .w_full()
            .overflow_hidden()
            .rounded(px(theme.radius.md))
            .border_1()
            .border_color(theme.neutral.border)
            .bg(theme.neutral.card)
            .child(header)
            .child(body)
            .when(self.loading, |s| {
                s.child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .occlude()
                        .bg(theme.neutral.card.opacity(0.72))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .items_center()
                                .gap_2()
                                .child(Spinner::new().size(px(32.0)).color(theme.primary.base))
                                .child(
                                    div()
                                        .text_sm()
                                        .text_color(theme.primary.base)
                                        .child("加载中"),
                                ),
                        ),
                )
            })
    }
}

impl IntoElement for Table {
    type Element = Component<Self>;

    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

fn table_cell_shell(column: &TableColumn, border: bool, index: usize) -> gpui::Div {
    let mut cell = div()
        .flex()
        .items_center()
        .px_4()
        .min_w(column.min_width)
        .when(border && index > 0, |s| s.border_l_1());

    cell = match column.width {
        Some(width) => cell.w(width).flex_shrink_0(),
        None => cell.flex_1(),
    };

    match column.align {
        TableAlign::Left => cell.justify_start(),
        TableAlign::Center => cell.justify_center(),
        TableAlign::Right => cell.justify_end(),
    }
}

// Both table variants own their column geometry. Share the header content and
// GPUI activation path so a sort never doubles as a row selection.
pub(crate) fn table_header_cell(
    shell: gpui::Div,
    column: &mut TableColumn,
    index: usize,
    theme: &liora_theme::Theme,
    active_order: Option<TableSortOrder>,
    on_sort_change: Option<Arc<dyn Fn(TableSortState, &mut Window, &mut App) + 'static>>,
    table_id: &SharedString,
) -> AnyElement {
    let header_content = column.header.take().unwrap_or_else(|| {
        div()
            .text_size(px(theme.font_size.sm))
            .font_weight(gpui::FontWeight::BOLD)
            .text_color(theme.neutral.text_2)
            .child(column.label.clone())
            .into_any_element()
    });

    let icon = match active_order {
        Some(TableSortOrder::Ascending) => IconName::ArrowUp,
        Some(TableSortOrder::Descending) => IconName::ArrowDown,
        None => IconName::ArrowUpDown,
    };
    let icon_color = if active_order.is_some() {
        theme.primary.base
    } else {
        theme.neutral.text_3
    };

    let content = div()
        .flex()
        .items_center()
        .gap_1()
        .child(header_content)
        .when(column.sortable, |s| {
            s.child(Icon::new(icon).size(px(14.0)).color(icon_color))
        });

    let cell = shell.py_3().child(content);

    if !column.sortable {
        return cell.into_any_element();
    }

    // Loading and display-only headers keep their icon without a dead tab stop.
    let Some(callback) = on_sort_change else {
        return cell.into_any_element();
    };
    let column_key = column.key.clone();
    let next_order = match active_order {
        None => Some(TableSortOrder::Ascending),
        Some(TableSortOrder::Ascending) => Some(TableSortOrder::Descending),
        Some(TableSortOrder::Descending) => None,
    };

    // Include the slot because duplicate data keys may appear in different columns.
    cell.id(element_id(format!(
        "{table_id}-sort-{index}-{}",
        column.key
    )))
    .role(gpui::Role::Button)
    .aria_label(column.label.clone())
    .tab_index(0)
    .cursor_pointer()
    .hover(|s| s.bg(theme.neutral.pressed))
    .focus_visible(|s| {
        // Inset paint leaves header height and the first row's hit target unchanged.
        s.shadow(vec![gpui::BoxShadow {
            color: theme.primary.base,
            offset: gpui::point(px(0.), px(0.)),
            blur_radius: px(0.),
            spread_radius: px(2.),
            inset: true,
        }])
    })
    .on_key_down(|event, window, cx| {
        crate::window_frame::handle_unhandled_tab(&event.keystroke, window, cx);
    })
    .on_click(move |event, window, cx| {
        // GPUI owns held-key and focus-generation checks. Reject non-left or mismatched
        // mouse releases before notifying the host so right-clicks never sort columns.
        if let gpui::ClickEvent::Mouse(click) = event
            && (click.down.button != gpui::MouseButton::Left
                || click.up.button != gpui::MouseButton::Left)
        {
            return;
        }
        callback(
            TableSortState {
                key: column_key.clone(),
                order: next_order,
            },
            window,
            cx,
        );
        if matches!(event, gpui::ClickEvent::Keyboard(_)) {
            cx.stop_propagation();
        }
    })
    .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Button;
    use gpui::{
        Context, InteractiveElement, Modifiers, ParentElement, Render, Styled, TestAppContext,
        VisualTestContext, size,
    };
    use std::{cell::RefCell, rc::Rc};

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn table_cell_buttons_keep_independent_click_state() -> TestResult {
        struct ActionTable {
            records: [&'static str; 2],
            clicks: Rc<RefCell<Vec<(&'static str, &'static str)>>>,
        }

        impl Render for ActionTable {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let column = |key| {
                    TableColumn::new(key, key)
                        .width_sm()
                        .align(TableAlign::Center)
                        .header(div().h(px(16.0)))
                };
                let rows = self.records.into_iter().enumerate().map(|(index, record)| {
                    let button = |key| {
                        let clicks = self.clicks.clone();
                        Button::new("Open")
                            .id(format!("table-action-{index}-{key}"))
                            .small()
                            .on_click(move |_, _, _| {
                                clicks.borrow_mut().push((record, key));
                            })
                    };
                    TableRow::new()
                        .cell("left", button("left"))
                        .cell("right", button("right"))
                });
                Table::new(vec![column("left"), column("right")])
                    .id("actions-table")
                    .rows(rows)
            }
        }

        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let clicks = Rc::new(RefCell::new(Vec::new()));
        let handle = app.open_window(size(px(400.0), px(300.0)), |_, _| ActionTable {
            records: ["alpha", "beta"],
            clicks: clicks.clone(),
        });
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        let mut first_row_bounds = None;
        for (records, expected) in [
            (["alpha", "beta"], [("alpha", "left"), ("alpha", "right")]),
            (["beta", "alpha"], [("beta", "left"), ("beta", "right")]),
            (["gamma", "beta"], [("gamma", "left"), ("gamma", "right")]),
        ] {
            clicks.borrow_mut().clear();
            handle.update(&mut window, |view, _, cx| {
                view.records = records;
                cx.notify();
            })?;
            window.update(|window, cx| window.draw(cx));
            let left = window
                .debug_bounds("table-action-0-left")
                .ok_or("first-row left Button bounds are missing")?;
            let right = window
                .debug_bounds("table-action-0-right")
                .ok_or("first-row right Button bounds are missing")?;
            assert!(left.size.width > px(0.0) && left.size.height > px(0.0));
            assert!(right.size.width > px(0.0) && right.size.height > px(0.0));
            assert!(left.right() < right.left());
            if let Some(bounds) = first_row_bounds {
                assert_eq!(
                    (left, right),
                    bounds,
                    "row replacement must reuse the same slot"
                );
            } else {
                first_row_bounds = Some((left, right));
            }
            window.simulate_mouse_move(left.center(), None, Modifiers::none());
            window.simulate_click(left.center(), Modifiers::none());
            window.simulate_mouse_move(right.center(), None, Modifiers::none());
            window.simulate_click(right.center(), Modifiers::none());
            assert_eq!(*clicks.borrow(), expected);
        }
        app.quit();
        Ok(())
    }

    #[test]
    fn empty_table_reserves_body_space_in_a_real_window() {
        struct Surface;
        impl Render for Surface {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().size_full().flex().items_start().child(
                    div()
                        .flex_none()
                        .w(px(300.0))
                        .debug_selector(|| "empty-table-wrapper".to_string())
                        .child(
                            Table::new(vec![TableColumn::new("name", "Name")])
                                .id("empty-table")
                                .empty_text("No records"),
                        ),
                )
            }
        }

        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let handle = app.add_window(|_, _| Surface);
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.draw(cx));
        let bounds = window
            .debug_bounds("empty-table-wrapper")
            .expect("empty Table wrapper should be laid out");
        assert_eq!(bounds.size.width, px(300.0));
        assert!(bounds.size.height >= px(180.0));
        app.quit();
    }
}

#[cfg(test)]
mod interaction_tests;
