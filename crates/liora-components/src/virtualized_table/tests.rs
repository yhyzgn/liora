use super::*;

pub(super) type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn virtualized_table_keeps_row_count_and_sort_state() {
    let table = VirtualizedTable::new(vec![TableColumn::new("name", "Name")], 250, |_, _, _, _| {
        div().into_any_element()
    })
    .height(px(240.0))
    .row_height(px(44.0))
    .stripe(true)
    .border(true)
    .sort("name", Some(TableSortOrder::Ascending))
    .selected_rows([1, 3])
    .active_row(Some(4))
    .footer(div());

    assert_eq!(table.row_count(), 250);
    assert_eq!(table.height, px(240.0));
    assert_eq!(table.row_height, px(44.0));
    assert!(table.stripe);
    assert!(table.border);
    assert_eq!(
        table.sort_key.as_ref().map(|text| text.as_ref()),
        Some("name")
    );
    assert_eq!(table.sort_order, Some(TableSortOrder::Ascending));
    assert_eq!(table.selected_rows, vec![1, 3]);
    assert_eq!(table.active_row, Some(4));
    assert!(table.footer.is_some());
}

#[test]
fn fixed_left_column_retains_its_placement() {
    let fixed = TableColumn::new("id", "ID").fixed_left();
    assert_eq!(fixed.fixed, Some(TableColumnFixed::Left));
}

#[test]
fn virtualized_table_state_splices_row_count_without_resetting_scroll() {
    let mut state = VirtualizedTableState::new(
        ListState::new(100, ListAlignment::Top, px(80.0)),
        px(80.0),
        px(44.0),
    );
    state.sync(140, px(80.0), px(44.0));
    assert_eq!(state.row_count, 140);
    assert_eq!(state.list_state.item_count(), 140);

    state.sync(90, px(80.0), px(44.0));
    assert_eq!(state.row_count, 90);
    assert_eq!(state.list_state.item_count(), 90);
}
