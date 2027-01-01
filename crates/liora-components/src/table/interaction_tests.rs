use super::{Table, TableColumn, TableRow, TableSortOrder, TableSortState};
use gpui::{
    Context, Hsla, IntoElement, Modifiers, MouseButton, Pixels, Point, Render, TestAppContext,
    VisualTestContext, Window, div, prelude::*, px, size,
};
use liora_core::Config;
use std::{cell::RefCell, error::Error, rc::Rc};

type TestResult = Result<(), Box<dyn Error>>;
type Events = Rc<RefCell<Vec<TableSortState>>>;

struct ScrollPair {
    virtualized: bool,
    loading: bool,
}

impl Render for ScrollPair {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .children(["top", "bottom"].map(|name| {
                let column = TableColumn::new("key", "Key").header(
                    div()
                        .size(px(18.0))
                        .debug_selector(move || format!("{name}-header")),
                );
                let cell = move |row: usize| {
                    div()
                        .size(px(18.0))
                        .debug_selector(move || format!("{name}-{row}"))
                };
                if self.virtualized {
                    crate::VirtualizedTable::new(vec![column], 32, move |row, _, _, _| {
                        cell(row).into_any_element()
                    })
                    .height(px(100.0))
                    .loading(self.loading)
                    .into_any_element()
                } else {
                    Table::new(vec![column])
                        .height(px(100.0))
                        .rows((0..32).map(|row| TableRow::new().cell("key", cell(row))))
                        .loading(self.loading)
                        .into_any_element()
                }
            }))
    }
}

#[test]
fn sibling_tables_scroll_independently_and_return_to_the_first_row() -> TestResult {
    for virtualized in [false, true] {
        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let handle = app.open_window(size(px(400.0), px(400.0)), move |_, _| ScrollPair {
            virtualized,
            loading: false,
        });
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        draw(&mut window);
        let top = center(&mut window, "top-0")?;
        let bottom = center(&mut window, "bottom-0")?;
        let header = center(&mut window, "top-header")?;
        assert!(header.y < top.y && top.y < bottom.y);
        for (position, delta, first, second) in [
            (top, -12.0, -12.0, 0.0),
            (bottom, -16.0, -12.0, -16.0),
            (top, 12.0, 0.0, -16.0),
            (bottom, 16.0, 0.0, 0.0),
        ] {
            wheel(&mut window, position, delta);
            assert_eq!(
                center(&mut window, "top-0")?.y,
                top.y + px(first),
                "virtualized={virtualized}"
            );
            assert_eq!(center(&mut window, "bottom-0")?.y, bottom.y + px(second));
            assert_eq!(center(&mut window, "top-header")?, header);
        }
        handle.update(&mut window, |view, _, cx| {
            view.loading = true;
            cx.notify();
        })?;
        draw(&mut window);
        wheel(&mut window, top, -12.0);
        assert_eq!(center(&mut window, "top-0")?, top);
        assert_eq!(center(&mut window, "bottom-0")?, bottom);
        app.quit();
    }
    Ok(())
}

fn wheel(window: &mut VisualTestContext, position: Point<Pixels>, delta: f32) {
    window.simulate_mouse_move(position, None, Modifiers::none());
    window.simulate_event(gpui::ScrollEvent {
        position,
        delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.0), px(delta))),
        ..Default::default()
    });
    draw(window);
    draw(window);
}

#[derive(Clone, Copy)]
enum Target {
    Header,
    Cell,
    VirtualHeader,
    VirtualRow,
}

struct Siblings(Rc<RefCell<Vec<&'static str>>>, Target);

impl Render for Siblings {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .children(["top", "bottom"].map(|name| {
                let events = self.0.clone();
                let marker = move || div().size(px(18.0)).debug_selector(move || name.into());
                let column = TableColumn::new("key", "Key");
                match self.1 {
                    Target::Header => Table::new(vec![column.header(marker()).sortable()])
                        .row(TableRow::new().cell("key", name))
                        .on_sort_change(move |_, _, _| events.borrow_mut().push(name))
                        .into_any_element(),
                    Target::Cell => Table::new(vec![column])
                        .row(
                            TableRow::new().cell(
                                "key",
                                div().flex().debug_selector(move || name.into()).child(
                                    crate::Button::new("Open")
                                        .small()
                                        .id("open")
                                        .on_click(move |_, _, _| events.borrow_mut().push(name)),
                                ),
                            ),
                        )
                        .into_any_element(),
                    Target::VirtualHeader => crate::VirtualizedTable::new(
                        vec![column.header(marker()).sortable()],
                        1,
                        move |_, _, _, _| div().child(name).into_any_element(),
                    )
                    .height(px(60.0))
                    .on_sort_change(move |_, _, _| events.borrow_mut().push(name))
                    .into_any_element(),
                    Target::VirtualRow => {
                        crate::VirtualizedTable::new(vec![column], 1, move |_, _, _, _| {
                            marker().into_any_element()
                        })
                        .height(px(60.0))
                        .on_row_select(move |_, _, _| events.borrow_mut().push(name))
                        .into_any_element()
                    }
                }
            }))
    }
}

#[test]
fn sibling_tables_keep_default_click_ownership_across_redraw() -> TestResult {
    check_sibling_clicks(Target::Header)
}

#[test]
fn sibling_tables_isolate_nested_buttons() -> TestResult {
    check_sibling_clicks(Target::Cell)
}

#[test]
fn sibling_tables_isolate_virtual_headers() -> TestResult {
    check_sibling_clicks(Target::VirtualHeader)
}

#[test]
fn sibling_tables_select_virtual_rows_on_press() -> TestResult {
    check_sibling_clicks(Target::VirtualRow)
}

fn check_sibling_clicks(target: Target) -> TestResult {
    let mut app = TestAppContext::single();
    app.update(crate::init_liora);
    let log = Rc::new(RefCell::new(Vec::new()));
    let events = log.clone();
    let handle = app.open_window(size(px(400.0), px(300.0)), move |_, _| {
        Siblings(events, target)
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    draw(&mut window);
    assert!(center(&mut window, "top")?.y < center(&mut window, "bottom")?.y);
    let mut presses = Vec::new();
    for (from, to, expected) in [
        ("top", "bottom", &[][..]),
        ("bottom", "top", &[][..]),
        ("top", "top", &["top"][..]),
        ("bottom", "bottom", &["top", "bottom"][..]),
    ] {
        let start = center(&mut window, from)?;
        window.simulate_mouse_down(start, MouseButton::Left, Modifiers::none());
        if matches!(target, Target::VirtualRow) {
            presses.push(from);
            assert_eq!(log.borrow().as_slice(), presses.as_slice());
        }
        draw(&mut window);
        let end = center(&mut window, to)?;
        window.simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
        let expected = if matches!(target, Target::VirtualRow) {
            presses.as_slice()
        } else {
            expected
        };
        assert_eq!(log.borrow().as_slice(), expected, "{from} to {to}");
    }
    app.quit();
    Ok(())
}

struct Surface {
    loading: bool,
    events: Events,
    explicit_id: bool,
}

impl Render for Surface {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let events = self.events.clone();
        let order = self.events.borrow().last().and_then(|state| state.order);
        let table = Table::new(vec![
            TableColumn::new("key", "Key")
                .header(div().size(px(18.0)).debug_selector(|| "sort-target".into()))
                .sortable(),
        ]);
        let table = if self.explicit_id {
            table.id("orders")
        } else {
            table
        };
        table
            .sort("key", order)
            .stripe(true)
            .loading(self.loading)
            .row(TableRow::new().cell("key", "first"))
            .row(TableRow::new().cell("key", "second"))
            .on_sort_change(move |state, _, _| events.borrow_mut().push(state))
    }
}

fn mount(
    app: &mut TestAppContext,
    loading: bool,
    explicit_id: bool,
) -> (VisualTestContext, Events) {
    app.update(crate::init_liora);
    app.update(|cx| cx.set_reduce_motion(false));
    let events = Events::default();
    let log = events.clone();
    let handle = app.open_window(size(px(400.0), px(300.0)), move |_, _| Surface {
        loading,
        events: log,
        explicit_id,
    });
    let mut window = VisualTestContext::from_window(handle.into(), app);
    draw(&mut window);
    (window, events)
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
) -> Result<Point<Pixels>, Box<dyn Error>> {
    Ok(window
        .debug_bounds(selector)
        .ok_or("missing table target")?
        .center())
}

#[test]
fn sort_requires_a_click_on_the_same_header_and_cycles_order() -> TestResult {
    let mut app = TestAppContext::single();
    let (mut window, events) = mount(&mut app, false, true);
    let header = center(&mut window, "sort-target")?;
    let body = center(&mut window, "orders-row-0")?;
    window.simulate_mouse_down(body, MouseButton::Left, Modifiers::none());
    window.simulate_mouse_move(header, MouseButton::Left, Modifiers::none());
    window.simulate_mouse_up(header, MouseButton::Left, Modifiers::none());
    assert!(events.borrow().is_empty());
    window.simulate_mouse_down(header, MouseButton::Left, Modifiers::none());
    window.simulate_mouse_up(body, MouseButton::Left, Modifiers::none());
    window.simulate_mouse_down(header, MouseButton::Right, Modifiers::none());
    window.simulate_mouse_up(header, MouseButton::Right, Modifiers::none());
    assert!(events.borrow().is_empty());
    for (index, order) in [
        Some(TableSortOrder::Ascending),
        Some(TableSortOrder::Descending),
        None,
    ]
    .into_iter()
    .enumerate()
    {
        window.simulate_click(header, Modifiers::none());
        draw(&mut window);
        assert_eq!(events.borrow().len(), index + 1);
        assert_eq!(
            events.borrow().last(),
            Some(&TableSortState {
                key: "key".into(),
                order,
            })
        );
    }
    app.quit();
    Ok(())
}

fn row_fill(
    window: &mut VisualTestContext,
    selector: &'static str,
) -> Result<Hsla, Box<dyn Error>> {
    let row = window.debug_bounds(selector).ok_or("missing row")?;
    window.update(|window, _| {
        let bounds = row.scale(window.scale_factor());
        window
            .painted_quads()
            .iter()
            .filter(|quad| quad.bounds == bounds)
            .find_map(|quad| quad.background.as_solid().filter(|fill| fill.a > 0.0))
            .ok_or_else(|| "missing row background".into())
    })
}

#[test]
fn moving_pointer_restores_each_rows_painted_background() -> TestResult {
    let mut app = TestAppContext::single();
    let (mut window, _) = mount(&mut app, false, true);
    let theme = app.update(|cx| cx.global::<Config>().theme.clone());
    let normal = theme.neutral.card;
    let stripe = theme.neutral.hover.opacity(0.45);
    let hover = theme.primary.light_9;
    for (target, fills) in [
        ("orders-row-0", [hover, stripe]),
        ("orders-row-1", [normal, hover]),
        ("sort-target", [normal, stripe]),
    ] {
        let position = center(&mut window, target)?;
        window.simulate_mouse_move(position, None, Modifiers::none());
        draw(&mut window);
        assert_eq!(
            [
                row_fill(&mut window, "orders-row-0")?,
                row_fill(&mut window, "orders-row-1")?
            ],
            fills
        );
    }
    app.quit();
    Ok(())
}

#[test]
fn loading_overlay_blocks_sorting() -> TestResult {
    let mut app = TestAppContext::single();
    let (mut window, events) = mount(&mut app, true, true);
    let header = center(&mut window, "sort-target")?;
    window.simulate_click(header, Modifiers::none());
    // The pointer overlay does not itself block keyboard activation.
    window.update(|window, cx| window.focus_next(cx));
    window.simulate_keystrokes("enter space");
    assert!(events.borrow().is_empty());
    app.quit();
    Ok(())
}

#[test]
fn only_loading_table_schedules_motion_until_reduced() {
    use crate::spinner::tests::{inspect_sprites, table_sprites};
    let mut idle_icons = 0;
    for loading in [false, true] {
        let (mut app, result) = inspect_sprites();
        let (mut window, _) = mount(&mut app, loading, true);
        let (icons, moving) = table_sprites(&mut window, &result);
        if !loading {
            idle_icons = icons;
        }
        assert_eq!(moving, usize::from(loading));
        assert_eq!(icons, idle_icons + usize::from(loading));
        app.update(|cx| cx.set_reduce_motion(true));
        assert_eq!(table_sprites(&mut window, &result), (icons, 0));
        app.quit();
    }
}

#[test]
fn sorting_survives_redraw_without_explicit_id() -> TestResult {
    let mut app = TestAppContext::single();
    let (mut window, events) = mount(&mut app, false, false);
    let header = center(&mut window, "sort-target")?;
    window.simulate_mouse_down(header, MouseButton::Left, Modifiers::none());
    draw(&mut window);
    let header = center(&mut window, "sort-target")?;
    window.simulate_mouse_up(header, MouseButton::Left, Modifiers::none());
    assert_eq!(
        *events.borrow(),
        [TableSortState {
            key: "key".into(),
            order: Some(TableSortOrder::Ascending)
        }]
    );
    app.quit();
    Ok(())
}

// Match visible cell positions to header slots, including repeated keys. The first
// matching cell is consumed once, and an absent value must leave a blank slot.
#[test]
fn sparse_and_repeated_cells_keep_their_header_positions() -> TestResult {
    struct Rows(usize, bool);
    impl Render for Rows {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let marker = |name: String| div().size(px(6.0)).debug_selector(move || name.clone());
            let key = |i| if self.1 && i == 3 { 1 } else { i };
            let columns = (0..self.0)
                .map(|i| {
                    TableColumn::new(format!("col-{}", key(i)), "")
                        .header(marker(format!("header-{i}")))
                        .width(px(40.0))
                        .min_width(px(40.0))
                })
                .collect();
            let ordered = (0..self.0).fold(TableRow::new(), |row, i| {
                row.cell(format!("col-{}", key(i)), marker(format!("ordered-{i}")))
            });
            let sparse = TableRow::new()
                .cell("extra", marker("unmatched".into()))
                .cell(format!("col-{}", self.0 - 1), marker("last".into()))
                .cell("col-1", marker("first-match".into()))
                .cell("col-1", marker("second-match".into()))
                .cell("col-1", marker("overflow".into()))
                .cell("col-0", marker("first".into()));
            Table::new(columns)
                .row(sparse)
                .row(ordered)
                .row(TableRow::new())
        }
    }

    for count in [5, 32] {
        for repeated in [false, true] {
            let mut app = TestAppContext::single();
            app.update(crate::init_liora);
            let handle = app.open_window(size(px(1400.0), px(240.0)), move |_, _| {
                Rows(count, repeated)
            });
            let mut window = VisualTestContext::from_window(handle.into(), &app);
            draw(&mut window);
            let x = |w: &mut VisualTestContext, name: &str| {
                w.update(|window, _| window.debug_bounds(name).map(|bounds| bounds.left()))
            };
            for i in 0..count {
                let expected = x(&mut window, &format!("header-{i}")).ok_or("missing header")?;
                assert_eq!(x(&mut window, &format!("ordered-{i}")), Some(expected));
                let marker = match i {
                    0 => "first",
                    1 => "first-match",
                    3 if repeated => "second-match",
                    i if i == count - 1 => "last",
                    _ => continue,
                };
                assert_eq!(x(&mut window, marker), Some(expected));
            }
            assert_eq!(x(&mut window, "second-match").is_some(), repeated);
            assert_eq!(x(&mut window, "unmatched"), None);
            assert_eq!(x(&mut window, "overflow"), None);
            app.quit();
        }
    }
    Ok(())
}

#[test]
fn keyboard_sort_cycles_once_per_release_without_moving_the_body() -> TestResult {
    let mut app = TestAppContext::single();
    let (mut window, events) = mount(&mut app, false, true);
    let body = center(&mut window, "orders-row-0")?;
    let header = center(&mut window, "sort-target")?;
    window.simulate_mouse_down(header, MouseButton::Left, Modifiers::none());
    window.simulate_mouse_up(header, MouseButton::Right, Modifiers::none());
    assert!(events.borrow().is_empty());
    window.update(|window, cx| window.focus_next(cx));
    for (index, (key, order)) in [
        ("enter", Some(TableSortOrder::Ascending)),
        ("space", Some(TableSortOrder::Descending)),
        ("enter", None),
    ]
    .into_iter()
    .enumerate()
    {
        // A held key must neither submit early nor multiply the release.
        let mut down = crate::gpui_compat::key_down(key);
        window.simulate_event(down.clone());
        down.is_held = true;
        window.simulate_event(down.clone());
        assert_eq!(events.borrow().len(), index);
        window.simulate_event(gpui::KeyUpEvent {
            keystroke: down.keystroke,
        });
        draw(&mut window);
        assert_eq!(events.borrow().len(), index + 1);
        assert_eq!(events.borrow()[index].order, order);
        assert_eq!(center(&mut window, "orders-row-0")?, body);
        assert_eq!(center(&mut window, "sort-target")?, header);
    }
    app.quit();
    Ok(())
}
