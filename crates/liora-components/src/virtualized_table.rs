//! Virtualized Table module
//!
//! This public module implements the Liora virtualized table component for large row sets; it keeps the reusable
//! component logic inside `liora-components` rather than host applications so
//! downstream GPUI applications can compose the same behavior with their own
//! app state, assets, and release policy
//!
//! ## Usage model
//!
//! Components in this module render native GPUI element trees; stateless builder
//! values can be constructed inline, while controls with focus, selection,
//! popup, drag, or editing state should be stored as `gpui::Entity<T>` fields in
//! the parent view so state survives GPUI render passes
//!
//! ## Design contract
//!
//! The implementation should use Liora theme tokens from `liora-core` and
//! `liora-theme`, keep accessibility-oriented keyboard/pointer behavior close to
//! the component, and avoid app-specific host-application resources in this SDK
//! crate

use crate::gpui_compat::element_id;
use crate::table::{
    TableAlign, TableColumn, TableColumnFixed, TableId, TableSortOrder, TableSortState,
};
use crate::{Spinner, VirtualScrollbar};
use gpui::{
    AnyElement, App, ElementId, IntoElement, ListAlignment, ListState, Pixels, RenderOnce,
    SharedString, ViewElement as Component, Window, div, list, prelude::*, px,
};
use liora_core::{Config, stable_unique_id};
use liora_icons::Icon;
use liora_icons_lucide::IconName;
use std::cell::OnceCell;
use std::sync::Arc;

type RenderCell = dyn Fn(usize, &SharedString, &mut Window, &mut App) -> AnyElement + 'static;
type SortCallback = dyn Fn(TableSortState, &mut Window, &mut App) + 'static;
type RowSelectCallback = dyn Fn(usize, &mut Window, &mut App) + 'static;

enum VirtualizedTableFooter {
    Custom(AnyElement),
    LoadMore(crate::Button),
}

/// Virtualized table for large structured datasets
///
/// `VirtualizedTable` keeps the table header native and fixed while GPUI's
/// `ListState` renders only visible rows; cells are produced from a row index
/// and column key each frame, so callers must not cache frame-local GPUI
/// elements between renders
pub struct VirtualizedTable {
    id: TableId,
    columns: Vec<TableColumn>,
    row_count: usize,
    list_state: OnceCell<ListState>,
    render_cell: Arc<RenderCell>,
    height: Pixels,
    overdraw: Pixels,
    row_height: Pixels,
    border: bool,
    stripe: bool,
    loading: bool,
    empty_text: SharedString,
    sort_key: Option<SharedString>,
    sort_order: Option<TableSortOrder>,
    on_sort_change: Option<Arc<SortCallback>>,
    selected_rows: Vec<usize>,
    active_row: Option<usize>,
    on_row_select: Option<Arc<RowSelectCallback>>,
    footer: Option<VirtualizedTableFooter>,
}

impl VirtualizedTable {
    /// Defaults to sibling order at the construction site, use explicit IDs for reorderable tables
    #[track_caller]
    pub fn new(
        columns: Vec<TableColumn>,
        row_count: usize,
        render_cell: impl Fn(usize, &SharedString, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        let overdraw = px(640.0);
        Self {
            id: TableId::automatic(),
            columns,
            row_count,
            list_state: OnceCell::new(),
            render_cell: Arc::new(render_cell),
            height: px(360.0),
            overdraw,
            row_height: px(48.0),
            border: false,
            stripe: false,
            loading: false,
            empty_text: "暂无数据".into(),
            sort_key: None,
            sort_order: None,
            on_sort_change: None,
            selected_rows: Vec::new(),
            active_row: None,
            on_row_select: None,
            footer: None,
        }
    }

    /// Assigns a stable element id used by GPUI state, hit testing, and automated interaction tests
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = TableId::Explicit(id.into());
        self
    }

    /// Sets the component height token used during GPUI layout
    pub fn height(mut self, height: impl Into<Pixels>) -> Self {
        self.height = height.into();
        self
    }

    /// Applies the predefined height md sizing preset
    pub fn height_md(self) -> Self {
        self.height(px(360.0))
    }

    /// Sets the fixed row height used by virtualized layout
    pub fn row_height(mut self, height: impl Into<Pixels>) -> Self {
        self.row_height = height.into();
        if let Some(list_state) = self.list_state.get_mut() {
            list_state.reset(self.row_count);
        }
        self
    }

    /// Sets how many extra virtual rows are rendered outside the viewport
    pub fn overdraw(mut self, overdraw: impl Into<Pixels>) -> Self {
        let overdraw = overdraw.into();
        self.overdraw = overdraw;
        self.list_state = OnceCell::new();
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

    /// Toggles the loading state and associated spinner treatment
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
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
        callback: impl Fn(TableSortState, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_sort_change = Some(Arc::new(callback));
        self
    }

    /// Sets selected row indices for data-table style selection highlighting
    pub fn selected_rows(mut self, rows: impl IntoIterator<Item = usize>) -> Self {
        self.selected_rows = rows
            .into_iter()
            .filter(|row| *row < self.row_count)
            .collect();
        self
    }

    /// Sets the active row index for keyboard or master-detail data-table layouts
    pub fn active_row(mut self, row: Option<usize>) -> Self {
        self.active_row = row.filter(|row| *row < self.row_count);
        self
    }

    /// Registers a callback that runs when a row is clicked
    pub fn on_row_select(
        mut self,
        callback: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_row_select = Some(Arc::new(callback));
        self
    }

    /// Adds a footer or load-more slot below the virtualized body
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(VirtualizedTableFooter::Custom(footer.into_any_element()));
        self
    }

    /// Adds a simple load-more button-like footer slot
    pub fn load_more(
        mut self,
        label: impl Into<SharedString>,
        callback: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.footer = Some(VirtualizedTableFooter::LoadMore(
            crate::Button::new(label.into())
                .id("load-more")
                .large()
                .text()
                .background(false)
                .border(false)
                .on_click(move |_, window, cx| callback(window, cx)),
        ));
        self
    }

    /// Returns the list handle for scrolling and observing this table
    ///
    /// Request it after finishing configuration and retain it before the first
    /// mount; the host must request a redraw after scrolling; row count and row
    /// shape are supplied by `VirtualizedTable`, not changed through this handle
    /// Setting `row_height` resets an existing handle; changing `overdraw` replaces
    /// it and resets same-ID mounted state; same-ID rebuilds without that change
    /// preserve mounted state rather than rebinding a new builder's handle
    pub fn list_state(&self) -> ListState {
        self.list_state
            .get_or_init(|| ListState::new(self.row_count, ListAlignment::Top, self.overdraw))
            .clone()
    }

    /// Performs the row count operation used by this component
    pub fn row_count(&self) -> usize {
        self.row_count
    }
}

struct VirtualizedTableState {
    list_state: ListState,
    row_count: usize,
    overdraw: Pixels,
    row_height: Pixels,
}

impl VirtualizedTableState {
    fn new(list_state: ListState, overdraw: Pixels, row_height: Pixels) -> Self {
        let row_count = list_state.item_count();
        Self {
            list_state,
            row_count,
            overdraw,
            row_height,
        }
    }

    fn sync(&mut self, row_count: usize, overdraw: Pixels, row_height: Pixels) {
        if self.overdraw != overdraw {
            *self = Self::new(
                ListState::new(row_count, ListAlignment::Top, overdraw),
                overdraw,
                row_height,
            );
            return;
        }
        if self.row_count != row_count {
            if row_count > self.row_count {
                self.list_state
                    .splice(self.row_count..self.row_count, row_count - self.row_count);
            } else {
                self.list_state.splice(row_count..self.row_count, 0);
            }
            self.row_count = row_count;
        }
        if self.row_height != row_height {
            self.row_height = row_height;
            self.list_state.remeasure();
        }
    }
}

impl RenderOnce for VirtualizedTable {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let (key, root) = self.id.resolve("virtualized-table", _window, cx);
        let id = stable_unique_id(key, "virtualized-table", _window, cx);
        let state_id = id.clone();
        let header_id = id.clone();
        let root_id = id.clone();
        let row_id_prefix = id.clone();
        let mut columns = self.columns;
        let border = self.border;
        let stripe = self.stripe;
        let row_count = self.row_count;
        let loading = self.loading;
        let overdraw = self.overdraw;
        let row_height = self.row_height;
        let builder_list_state = self.list_state;
        let render_cell = self.render_cell.clone();
        let state = _window.use_keyed_state(
            ElementId::from(format!("{}-state", state_id)),
            cx,
            move |_, _| {
                VirtualizedTableState::new(
                    builder_list_state
                        .into_inner()
                        .unwrap_or_else(|| ListState::new(row_count, ListAlignment::Top, overdraw)),
                    overdraw,
                    row_height,
                )
            },
        );
        state.update(cx, |state, _| {
            state.sync(row_count, overdraw, row_height);
        });
        let list_state = state.read(cx).list_state.clone();
        let has_rows = row_count > 0;
        let sort_key = self.sort_key;
        let sort_order = self.sort_order;
        let on_sort_change = self.on_sort_change;
        let selected_rows = self.selected_rows;
        let active_row = self.active_row;
        let on_row_select = self.on_row_select;
        let footer = self.footer;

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
                virtual_table_header_cell(
                    column,
                    border,
                    index,
                    &theme,
                    active_order,
                    on_sort_change.clone(),
                    &header_id,
                )
            }));

        let body = if has_rows {
            // GPUI List owns wheel scrolling through ListState; do not add an
            // outer overflow-y scroll container or it will double-scroll the
            // list paint area and can leave blank space when scrolling back up
            div()
                .relative()
                .w_full()
                .h(self.height)
                .id(element_id(format!("{}-body", root_id)))
                .child(
                    list(list_state.clone(), move |row_index, window, cx| {
                        let striped = stripe && row_index % 2 == 1;
                        let selected = selected_rows.contains(&row_index);
                        let active = active_row == Some(row_index);
                        let callback = on_row_select.clone();
                        div()
                            .id(element_id(format!("{}-row-{}", row_id_prefix, row_index)))
                            .flex()
                            .flex_row()
                            .w_full()
                            .min_h(row_height)
                            .bg(if selected || active {
                                theme.primary.light_9
                            } else if striped {
                                theme.neutral.hover.opacity(0.45)
                            } else {
                                theme.neutral.card
                            })
                            // Keep the marker out of the column tracks and independent
                            // of the horizontal divider's border color.
                            .when(selected || active, |s| {
                                let color = if selected {
                                    theme.primary.base
                                } else {
                                    theme.info.base
                                };
                                s.relative().child(
                                    div()
                                        .absolute()
                                        .left_0()
                                        .top_0()
                                        .bottom_0()
                                        .w(px(4.0))
                                        .bg(color),
                                )
                            })
                            .when(callback.is_some(), |s| {
                                s.cursor_pointer().on_mouse_down(
                                    gpui::MouseButton::Left,
                                    move |_, window, cx| {
                                        if let Some(callback) = &callback {
                                            callback(row_index, window, cx);
                                        }
                                    },
                                )
                            })
                            .hover(|s| s.bg(theme.primary.light_9))
                            .when(row_index > 0, |s| {
                                s.border_t_1().border_color(theme.neutral.divider)
                            })
                            .children(columns.iter().enumerate().map(|(index, column)| {
                                let value = render_cell(row_index, &column.key, window, cx);
                                virtual_table_cell_shell(
                                    column,
                                    border,
                                    index,
                                    theme.neutral.divider,
                                )
                                .min_h(row_height)
                                .py_3()
                                .child(
                                    div()
                                        .text_size(px(theme.font_size.sm))
                                        .text_color(theme.neutral.text_1)
                                        .child(value),
                                )
                            }))
                            .into_any_element()
                    })
                    .size_full(),
                )
                .child(VirtualScrollbar::new(list_state))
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

        root.id(root_id)
            .relative()
            .w_full()
            .overflow_hidden()
            .rounded(px(theme.radius.md))
            .border_1()
            .border_color(theme.neutral.border)
            .bg(theme.neutral.card)
            .child(header)
            .child(body)
            .when_some(footer, |s, footer| {
                let footer = match footer {
                    VirtualizedTableFooter::Custom(footer) => footer,
                    VirtualizedTableFooter::LoadMore(button) => div()
                        .w_full()
                        .flex()
                        .flex_col()
                        .items_stretch()
                        .child(button.disabled(loading))
                        .into_any_element(),
                };
                let footer = div()
                    .border_t_1()
                    .border_color(theme.neutral.border)
                    .bg(theme.neutral.card)
                    .child(footer);
                #[cfg(test)]
                let footer = footer.debug_selector(|| "virtualized-table-footer-test".to_string());
                s.child(footer)
            })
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

impl IntoElement for VirtualizedTable {
    type Element = Component<Self>;

    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

fn virtual_table_cell_shell(
    column: &TableColumn,
    border: bool,
    index: usize,
    divider: gpui::Hsla,
) -> gpui::Div {
    let mut cell = div()
        .flex()
        .items_center()
        .px_4()
        .min_w(column.min_width)
        .border_color(divider)
        .when(border && index > 0, |s| s.border_l_1())
        .when(column.fixed.is_some(), |s| s.bg(gpui::transparent_black()));

    cell = match column.width {
        Some(width) => cell.w(width).flex_shrink_0(),
        None => cell.flex_1(),
    };

    cell = match column.fixed {
        Some(TableColumnFixed::Left) => cell.border_r_1(),
        Some(TableColumnFixed::Right) => cell.border_l_1(),
        None => cell,
    };

    match column.align {
        TableAlign::Left => cell.justify_start(),
        TableAlign::Center => cell.justify_center(),
        TableAlign::Right => cell.justify_end(),
    }
}

fn virtual_table_header_cell(
    column: &mut TableColumn,
    border: bool,
    index: usize,
    theme: &liora_theme::Theme,
    active_order: Option<TableSortOrder>,
    on_sort_change: Option<Arc<SortCallback>>,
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

    let cell = virtual_table_cell_shell(column, border, index, theme.neutral.divider)
        .py_3()
        .child(content);

    if !column.sortable {
        return cell.into_any_element();
    }

    let column_key = column.key.clone();
    let next_order = match active_order {
        None => Some(TableSortOrder::Ascending),
        Some(TableSortOrder::Ascending) => Some(TableSortOrder::Descending),
        Some(TableSortOrder::Descending) => None,
    };
    let callback = on_sort_change.clone();

    cell.id(element_id(format!("{}-sort-{}", table_id, column.key)))
        .cursor_pointer()
        .hover(|s| s.bg(theme.neutral.pressed))
        .on_click(move |_, window, cx| {
            if let Some(callback) = &callback {
                callback(
                    TableSortState {
                        key: column_key.clone(),
                        order: next_order,
                    },
                    window,
                    cx,
                );
            }
        })
        .into_any_element()
}

#[cfg(test)]
mod footer_tests;
#[cfg(test)]
mod interaction_tests;
#[cfg(test)]
mod scrolling_tests;
#[cfg(test)]
mod tests;
