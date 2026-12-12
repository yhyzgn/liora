use super::tests::TestResult;
use super::*;

pub(super) fn test_table(row_count: usize) -> VirtualizedTable {
    VirtualizedTable::new(
        vec![TableColumn::new("name", "Name")],
        row_count,
        |row, _, _, _| div().child(format!("Row {row}")).into_any_element(),
    )
    .id("public-scroll-table")
    .height(px(176.0))
    .overdraw(px(0.0))
}

struct TableSurface {
    first_table: Option<VirtualizedTable>,
    row_count: usize,
}

impl gpui::Render for TableSurface {
    fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        div().w(px(400.0)).child(
            self.first_table
                .take()
                .unwrap_or_else(|| test_table(self.row_count)),
        )
    }
}

#[test]
fn public_list_state_scrolls_mounted_table_and_survives_inline_row_updates() -> TestResult {
    let mut app = gpui::TestAppContext::single();
    let cx = &mut app;
    cx.update(crate::init_liora);
    let table = test_table(1_000);
    let state = table.list_state();
    state.scroll_to(gpui::ListOffset {
        item_ix: 200,
        offset_in_item: px(7.0),
    });
    let root = cx.add_window(move |_, _| TableSurface {
        first_table: Some(table),
        row_count: 1_000,
    });
    let mut window = gpui::VisualTestContext::from_window(root.into(), cx);
    window.update(|window, cx| window.draw(cx).clear(cx));

    let assert_visible = |row| -> TestResult {
        let viewport = state.viewport_bounds();
        assert_eq!(viewport.size.height, px(176.0));
        let bounds = state.bounds_for_item(row).ok_or("target row is measured")?;
        assert!(bounds.bottom() > viewport.top() && bounds.top() < viewport.bottom());
        Ok(())
    };
    assert_visible(200)?;
    assert_eq!(state.logical_scroll_top().item_ix, 200);
    assert_eq!(state.logical_scroll_top().offset_in_item, px(7.0));

    state.scroll_to(gpui::ListOffset {
        item_ix: 400,
        offset_in_item: px(11.0),
    });
    window.update(|window, cx| window.draw(cx).clear(cx));
    assert_visible(400)?;

    for row_count in [1_200, 600] {
        root.update(&mut window, |surface, _, cx| {
            surface.row_count = row_count;
            cx.notify();
        })?;
        window.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(state.item_count(), row_count);
        assert_eq!(state.logical_scroll_top().item_ix, 400);
        assert_eq!(state.logical_scroll_top().offset_in_item, px(11.0));
        assert_visible(400)?;
    }

    root.update(&mut window, |surface, _, cx| {
        surface.row_count = 40;
        cx.notify();
    })?;
    window.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(state.item_count(), 40);
    assert!(state.logical_scroll_top().item_ix < 40);
    assert_visible(39)?;
    app.quit();
    Ok(())
}
