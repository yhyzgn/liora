use super::tests::TestResult;
use super::*;
use gpui::{
    Context, Hsla, Modifiers, MouseButton, Point, Render, TestAppContext, VisualTestContext,
    WindowHandle, size,
};
use std::{cell::RefCell, collections::BTreeSet, rc::Rc};

#[derive(Clone, Default)]
struct Events {
    sorts: Rc<RefCell<Vec<TableSortState>>>,
    rows: Rc<RefCell<Vec<usize>>>,
    rendered: Rc<RefCell<BTreeSet<usize>>>,
    list: Rc<RefCell<Option<ListState>>>,
}

struct Surface {
    loading: bool,
    explicit_id: bool,
    row_count: usize,
    selected_rows: Vec<usize>,
    active_row: Option<usize>,
    events: Events,
}

impl Render for Surface {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let cells = self.events.rendered.clone();
        let sorts = self.events.sorts.clone();
        let rows = self.events.rows.clone();
        let table = VirtualizedTable::new(
            vec![
                TableColumn::new("key", "Key")
                    .header(div().size(px(18.0)).debug_selector(|| "sort-first".into()))
                    .sortable(),
                TableColumn::new("次列'🙂", "Other")
                    .header(div().size(px(18.0)).debug_selector(|| "sort-second".into()))
                    .sortable(),
            ],
            self.row_count,
            move |row, key, _, _| {
                cells.borrow_mut().insert(row);
                let cell = div().size(px(18.0));
                if key.as_ref() == "key" {
                    cell.debug_selector(move || format!("cell-{row}"))
                        .into_any_element()
                } else {
                    cell.into_any_element()
                }
            },
        )
        .height(px(120.0))
        .overdraw(px(0.0))
        .stripe(true)
        .loading(self.loading)
        .selected_rows(self.selected_rows.iter().copied())
        .active_row(self.active_row)
        .on_sort_change(move |state, _, _| sorts.borrow_mut().push(state))
        .on_row_select(move |row, _, _| rows.borrow_mut().push(row));
        let table = if self.explicit_id {
            table.id("orders")
        } else {
            table
        };
        if self.events.list.borrow().is_none() {
            *self.events.list.borrow_mut() = Some(table.list_state());
        }
        let sort = self.events.sorts.borrow().last().cloned();
        match sort {
            Some(state) => table.sort(state.key, state.order),
            None => table,
        }
    }
}

fn mount(
    app: &mut TestAppContext,
    loading: bool,
    explicit_id: bool,
    row_count: usize,
) -> (WindowHandle<Surface>, VisualTestContext, Events) {
    app.update(crate::init_liora);
    app.update(|cx| cx.set_reduce_motion(false));
    let events = Events::default();
    let log = events.clone();
    let handle = app.open_window(size(px(400.0), px(300.0)), move |_, _| Surface {
        loading,
        explicit_id,
        row_count,
        selected_rows: Vec::new(),
        active_row: None,
        events: log,
    });
    let mut window = VisualTestContext::from_window(handle.into(), app);
    draw(&mut window);
    (handle, window, events)
}

fn draw(window: &mut VisualTestContext) {
    window.update(|window, cx| {
        window.refresh();
        window.draw(cx);
    });
}

fn center(
    window: &mut VisualTestContext,
    selector: &'static str,
) -> Result<Point<Pixels>, Box<dyn std::error::Error>> {
    Ok(window
        .debug_bounds(selector)
        .ok_or("missing table target")?
        .center())
}

#[test]
fn sort_rejects_releases_without_a_press_on_the_same_header() -> TestResult {
    let mut app = TestAppContext::single();
    let (_, mut window, events) = mount(&mut app, false, true, 2);
    let first = center(&mut window, "sort-first")?;
    let second = center(&mut window, "sort-second")?;
    let body = center(&mut window, "cell-0")?;
    window.simulate_mouse_down(body, MouseButton::Left, Modifiers::none());
    window.simulate_mouse_move(first, MouseButton::Left, Modifiers::none());
    window.simulate_mouse_up(first, MouseButton::Left, Modifiers::none());
    assert!(
        events.sorts.borrow().is_empty(),
        "body press must not sort a header"
    );
    window.simulate_mouse_down(first, MouseButton::Left, Modifiers::none());
    window.simulate_mouse_move(second, MouseButton::Left, Modifiers::none());
    window.simulate_mouse_up(second, MouseButton::Left, Modifiers::none());
    assert!(
        events.sorts.borrow().is_empty(),
        "another header must not own this press"
    );
    window.simulate_mouse_down(first, MouseButton::Left, Modifiers::none());
    window.simulate_mouse_up(body, MouseButton::Left, Modifiers::none());
    window.simulate_mouse_down(first, MouseButton::Right, Modifiers::none());
    window.simulate_mouse_up(first, MouseButton::Right, Modifiers::none());
    assert!(events.sorts.borrow().is_empty());
    app.quit();
    Ok(())
}

#[test]
fn owned_sort_clicks_cycle_and_switch_columns() -> TestResult {
    let mut app = TestAppContext::single();
    let (_, mut window, events) = mount(&mut app, false, true, 2);
    for (index, order) in [
        Some(TableSortOrder::Ascending),
        Some(TableSortOrder::Descending),
        None,
    ]
    .into_iter()
    .enumerate()
    {
        let header = center(&mut window, "sort-first")?;
        window.simulate_click(header, Modifiers::none());
        draw(&mut window);
        assert_eq!(events.sorts.borrow().len(), index + 1);
        assert_eq!(
            events.sorts.borrow().last(),
            Some(&TableSortState {
                key: "key".into(),
                order
            })
        );
    }
    let second = center(&mut window, "sort-second")?;
    window.simulate_click(second, Modifiers::none());
    draw(&mut window);
    assert_eq!(events.sorts.borrow().len(), 4);
    assert_eq!(
        events.sorts.borrow().last(),
        Some(&TableSortState {
            key: "次列'🙂".into(),
            order: Some(TableSortOrder::Ascending),
        })
    );
    let first = center(&mut window, "sort-first")?;
    window.simulate_click(first, Modifiers::none());
    assert_eq!(events.sorts.borrow().len(), 5);
    assert_eq!(
        events.sorts.borrow().last(),
        Some(&TableSortState {
            key: "key".into(),
            order: Some(TableSortOrder::Ascending),
        })
    );
    assert!(
        events.rows.borrow().is_empty(),
        "header clicks must not select rows"
    );
    app.quit();
    Ok(())
}

#[test]
fn sort_press_survives_redraw_with_and_without_explicit_id() -> TestResult {
    for explicit_id in [false, true] {
        let mut app = TestAppContext::single();
        let (_, mut window, events) = mount(&mut app, false, explicit_id, 2);
        let header = center(&mut window, "sort-first")?;
        window.simulate_mouse_down(header, MouseButton::Left, Modifiers::none());
        assert!(events.sorts.borrow().is_empty());
        draw(&mut window);
        let header = center(&mut window, "sort-first")?;
        window.simulate_mouse_up(header, MouseButton::Left, Modifiers::none());
        assert_eq!(
            *events.sorts.borrow(),
            [TableSortState {
                key: "key".into(),
                order: Some(TableSortOrder::Ascending),
            }]
        );
        app.quit();
    }
    Ok(())
}

#[test]
fn loading_overlay_blocks_header_clicks_in_populated_and_empty_tables() -> TestResult {
    for row_count in [0, 2] {
        let mut app = TestAppContext::single();
        let (root, mut window, events) = mount(&mut app, false, true, row_count);
        let header = center(&mut window, "sort-first")?;
        window.simulate_click(header, Modifiers::none());
        assert_eq!(events.sorts.borrow().len(), 1);
        root.update(&mut window, |surface, _, cx| {
            surface.loading = true;
            cx.notify();
        })?;
        draw(&mut window);
        let header = center(&mut window, "sort-first")?;
        window.simulate_click(header, Modifiers::none());
        assert_eq!(events.sorts.borrow().len(), 1, "loading must block sorting");
        app.quit();
    }
    Ok(())
}

#[test]
fn loading_overlay_blocks_row_selection_and_unloading_restores_it() -> TestResult {
    let mut app = TestAppContext::single();
    let (root, mut window, events) = mount(&mut app, false, true, 2);
    let row = center(&mut window, "cell-0")?;
    window.simulate_click(row, Modifiers::none());
    assert_eq!(*events.rows.borrow(), [0]);
    root.update(&mut window, |surface, _, cx| {
        surface.loading = true;
        cx.notify();
    })?;
    draw(&mut window);
    let row = center(&mut window, "cell-1")?;
    window.simulate_click(row, Modifiers::none());
    assert_eq!(
        *events.rows.borrow(),
        [0],
        "loading must block row selection"
    );
    root.update(&mut window, |surface, _, cx| {
        surface.loading = false;
        cx.notify();
    })?;
    draw(&mut window);
    let row = center(&mut window, "cell-1")?;
    window.simulate_click(row, Modifiers::none());
    assert_eq!(*events.rows.borrow(), [0, 1]);
    assert!(events.sorts.borrow().is_empty());
    app.quit();
    Ok(())
}

#[test]
fn loading_between_sort_press_and_release_cancels_the_gesture() -> TestResult {
    let mut app = TestAppContext::single();
    let (root, mut window, events) = mount(&mut app, false, true, 2);
    let header = center(&mut window, "sort-first")?;
    window.simulate_mouse_down(header, MouseButton::Left, Modifiers::none());
    root.update(&mut window, |surface, _, cx| {
        surface.loading = true;
        cx.notify();
    })?;
    draw(&mut window);
    window.simulate_mouse_up(header, MouseButton::Left, Modifiers::none());
    assert!(events.sorts.borrow().is_empty());
    root.update(&mut window, |surface, _, cx| {
        surface.loading = false;
        cx.notify();
    })?;
    draw(&mut window);
    let header = center(&mut window, "sort-first")?;
    window.simulate_mouse_up(header, MouseButton::Left, Modifiers::none());
    assert!(
        events.sorts.borrow().is_empty(),
        "blocked release must not leak a pending press"
    );
    window.simulate_click(header, Modifiers::none());
    assert_eq!(events.sorts.borrow().len(), 1);
    app.quit();
    Ok(())
}

#[test]
fn only_loading_tables_schedule_animation_and_reduced_motion_stops_it() -> TestResult {
    use crate::spinner::tests::{inspect_sprites, table_sprites};
    for row_count in [0, 2] {
        let (mut app, result) = inspect_sprites();
        let (root, mut window, _) = mount(&mut app, false, true, row_count);
        let (idle, moving) = table_sprites(&mut window, &result);
        assert_eq!(moving, 0);
        root.update(&mut window, |surface, _, cx| {
            surface.loading = true;
            cx.notify();
        })?;
        assert_eq!(table_sprites(&mut window, &result), (idle + 1, 1));
        app.update(|cx| cx.set_reduce_motion(true));
        assert_eq!(table_sprites(&mut window, &result), (idle + 1, 0));
        app.update(|cx| cx.set_reduce_motion(false));
        assert_eq!(table_sprites(&mut window, &result), (idle + 1, 1));
        root.update(&mut window, |surface, _, cx| {
            surface.loading = false;
            cx.notify();
        })?;
        assert_eq!(table_sprites(&mut window, &result), (idle, 0));
        app.quit();
    }
    Ok(())
}

fn row_fill(
    window: &mut VisualTestContext,
    events: &Events,
    row: usize,
) -> Result<Hsla, Box<dyn std::error::Error>> {
    let bounds = events
        .list
        .borrow()
        .as_ref()
        .ok_or("missing mounted list")?
        .bounds_for_item(row)
        .ok_or("missing measured row")?;
    window.update(|window, _| {
        let bounds = bounds.scale(window.scale_factor());
        window
            .painted_quads()
            .iter()
            .filter(|quad| quad.bounds == bounds)
            .find_map(|quad| quad.background.as_solid().filter(|fill| fill.a > 0.0))
            .ok_or_else(|| "missing painted row background".into())
    })
}

#[test]
fn public_selection_and_active_row_own_painted_rows() -> TestResult {
    let mut app = TestAppContext::single();
    let (root, mut window, events) = mount(&mut app, false, true, 3);
    root.update(&mut window, |surface, _, cx| {
        surface.selected_rows = vec![1, 99];
        surface.active_row = Some(2);
        cx.notify();
    })?;
    draw(&mut window);
    let theme = app.update(|cx| cx.global::<Config>().theme.clone());
    assert_eq!(row_fill(&mut window, &events, 0)?, theme.neutral.card);
    assert_eq!(row_fill(&mut window, &events, 1)?, theme.primary.light_9);
    assert_eq!(row_fill(&mut window, &events, 2)?, theme.primary.light_9);
    // Row markers must not consume any of the column track or inherit the divider color.
    let header_x = center(&mut window, "sort-first")?.x;
    for (selector, color) in [("cell-1", theme.primary.base), ("cell-2", theme.info.base)] {
        assert_eq!(center(&mut window, selector)?.x, header_x);
        assert!(
            window.update(|window, _| window.painted_quads().iter().any(|quad| {
                quad.bounds.size.width == px(4.0).scale(window.scale_factor())
                    && quad.background.as_solid() == Some(color)
            }))
        );
    }
    app.quit();
    Ok(())
}

#[test]
fn row_hover_restores_normal_and_striped_painted_backgrounds() -> TestResult {
    let mut app = TestAppContext::single();
    let (_, mut window, events) = mount(&mut app, false, true, 2);
    let theme = app.update(|cx| cx.global::<Config>().theme.clone());
    for (target, expected) in [
        (
            "cell-0",
            [theme.primary.light_9, theme.neutral.hover.opacity(0.45)],
        ),
        ("cell-1", [theme.neutral.card, theme.primary.light_9]),
        (
            "sort-first",
            [theme.neutral.card, theme.neutral.hover.opacity(0.45)],
        ),
    ] {
        let point = center(&mut window, target)?;
        window.simulate_mouse_move(point, None, Modifiers::none());
        draw(&mut window);
        assert_eq!(
            [
                row_fill(&mut window, &events, 0)?,
                row_fill(&mut window, &events, 1)?
            ],
            expected
        );
    }
    app.quit();
    Ok(())
}

#[test]
fn ten_thousand_rows_render_only_a_visible_subset() -> TestResult {
    let mut app = TestAppContext::single();
    let (_, mut window, events) = mount(&mut app, false, true, 10_000);
    assert!(events.rendered.borrow().contains(&0));
    assert!(events.rendered.borrow().len() < 100);
    let list = events
        .list
        .borrow()
        .as_ref()
        .ok_or("missing mounted list")?
        .clone();
    assert_eq!(list.item_count(), 10_000);
    list.scroll_to(gpui::ListOffset {
        item_ix: 9_999,
        offset_in_item: px(0.0),
    });
    draw(&mut window);
    assert!(events.rendered.borrow().contains(&9_999));
    let viewport = list.viewport_bounds();
    let last = list
        .bounds_for_item(9_999)
        .ok_or("missing last measured row")?;
    assert!(last.bottom() > viewport.top() && last.top() < viewport.bottom());
    assert!(events.rendered.borrow().len() < 100);
    app.quit();
    Ok(())
}

#[test]
fn keyboard_sort_moves_between_headers_without_selecting_rows() {
    for loading in [false, true] {
        let mut app = TestAppContext::single();
        let (_, mut window, events) = mount(&mut app, loading, false, 10);
        window.update(|window, cx| window.focus_next(cx));
        // Move the focus before releasing Space. The new header does not own that press.
        let down = crate::gpui_compat::key_down("space");
        window.simulate_event(down.clone());
        window.simulate_keystrokes("tab");
        window.simulate_event(gpui::KeyUpEvent {
            keystroke: down.keystroke,
        });
        assert!(events.sorts.borrow().is_empty());
        window.simulate_keystrokes("enter");
        draw(&mut window);
        window.simulate_keystrokes("shift-tab space");
        let sorts = events.sorts.borrow();
        if loading {
            assert!(sorts.is_empty());
        } else {
            assert_eq!(sorts.len(), 2);
            assert_eq!(sorts[0].key.as_ref(), "次列'🙂");
            assert_eq!(sorts[1].key.as_ref(), "key");
        }
        assert!(events.rows.borrow().is_empty());
        app.quit();
    }
}
