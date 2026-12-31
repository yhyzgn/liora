//! A keyboard-navigable customer ledger backed by the native virtual table.
//! Selection belongs to this example and stays independent of the scroll position.

use super::{TableAlign, TableColumn, VirtualizedTable, row_name, virtual_cell};
use gpui::{Context, FocusHandle, KeyDownEvent, ListState, Render, Window, div, prelude::*, px};
use liora_components::Button;
use liora_core::Config;

const ROWS: usize = 100_000;

pub(super) struct Browse {
    focus: FocusHandle,
    current: usize,
    rows: usize,
    list: Option<ListState>,
    #[cfg(test)]
    builds: std::rc::Rc<std::cell::Cell<usize>>,
}

impl Browse {
    pub(super) fn new(cx: &mut Context<Self>) -> Self {
        Self {
            focus: cx.focus_handle().tab_stop(true),
            current: 0,
            rows: ROWS,
            list: None,
            #[cfg(test)]
            builds: Default::default(),
        }
    }

    fn reveal(&self, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus, cx);
        if let Some(list) = &self.list {
            list.scroll_to_reveal_item(self.current);
        }
        cx.notify();
    }

    fn navigate(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if event.keystroke.modifiers.modified() {
            return;
        }
        self.current = match event.keystroke.key.as_str() {
            "up" => self.current.saturating_sub(1),
            "down" => (self.current + 1).min(self.rows - 1),
            "home" => 0,
            "end" => self.rows - 1,
            _ => return,
        };
        self.reveal(window, cx);
        cx.stop_propagation();
    }

    fn table(&mut self, cx: &Context<Self>) -> VirtualizedTable {
        let columns = vec![
            TableColumn::new("date", "日期").width(136.0).fixed_left(),
            TableColumn::new("name", "客户").min_width(150.0),
            TableColumn::new("region", "区域").min_width(76.0),
            TableColumn::new("amount", "金额")
                .min_width(116.0)
                .align(TableAlign::Right),
            TableColumn::new("status", "状态")
                .min_width(100.0)
                .width(108.0)
                .align(TableAlign::Center)
                .fixed_right(),
        ];
        #[cfg(test)]
        let builds = self.builds.clone();
        let owner = cx.weak_entity();
        let table = VirtualizedTable::new(columns, self.rows, move |row, key, _, _| {
            // The first column is requested once per row build, including repeated measurements.
            #[cfg(test)]
            if key == "date" {
                builds.set(builds.get() + 1);
            }
            virtual_cell(row, key)
        })
        .id("gallery-customer-ledger")
        .height(360.0)
        .row_height(40.0)
        .overdraw(px(80.0))
        .selected_rows([self.current])
        .on_row_select(move |row, window, cx| {
            // Pointer selection leaves a partially visible row under the pointer.
            let _ = owner.update(cx, |this, cx| {
                this.current = row;
                window.focus(&this.focus, cx);
                cx.notify();
            });
        });
        // A subsequent inline builder has a fresh handle, while GPUI retains the mounted list.
        self.list.get_or_insert_with(|| {
            let list = table.list_state();
            // Let GPUI handle the wheel once, without also moving the surrounding Gallery page.
            list.set_scroll_handler(|_, _, cx| cx.stop_propagation());
            list
        });
        table
    }
}

impl Render for Browse {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let table = self.table(cx);
        let theme = &cx.global::<Config>().theme;
        let status = format!(
            "{}　·　第 {} / {} 行",
            row_name(self.current),
            self.current + 1,
            table.row_count()
        );
        div()
            .flex()
            .flex_col()
            .gap_2()
            .w_full()
            .child(
                div()
                    .id("customer-ledger")
                    .role(gpui::Role::Grid)
                    .aria_label(format!("客户明细，{status}"))
                    .track_focus(&self.focus)
                    .tab_index(0)
                    .on_key_down(cx.listener(Self::navigate))
                    .border_2()
                    .rounded(px(theme.radius.md + 2.0))
                    .border_color(gpui::transparent_black())
                    .focus_visible(|s| s.border_color(theme.primary.base))
                    .child(table),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_sm()
                    .text_color(theme.neutral.text_2)
                    .child(status)
                    .child(
                        Button::new("定位当前行")
                            .small()
                            .id("reveal-customer")
                            .on_click(cx.listener(|this, _, window, cx| this.reveal(window, cx))),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Entity, ListOffset, Modifiers, TestAppContext, VisualTestContext, size};
    use liora_components::AppWindowFrame;
    use liora_core::{ThemeMode, apply_theme_mode};

    struct Surface(Entity<Browse>);

    impl Render for Surface {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            AppWindowFrame::new("Customers", self.0.clone())
        }
    }

    #[gpui::test]
    fn wheel_moves_the_ledger_without_moving_its_header(cx: &mut TestAppContext) {
        cx.update(liora_components::init_liora);
        let outer = gpui::ScrollHandle::new();
        let demo = cx.new(Browse::new);
        let root = cx.add_window(|_, _| {
            struct Page(Entity<Browse>, gpui::ScrollHandle);
            impl Render for Page {
                fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                    div()
                        .id("page")
                        .size_full()
                        .overflow_y_scroll()
                        .track_scroll(&self.1)
                        .child(self.0.clone())
                        .child(div().h(px(800.)))
                }
            }
            Page(demo.clone(), outer.clone())
        });
        let mut window = VisualTestContext::from_window(root.into(), cx);
        window.simulate_resize(size(px(960.), px(600.)));
        let list = window.update(|window, cx| {
            window.draw(cx);
            demo.read(cx).list.clone().unwrap()
        });
        let viewport = list.viewport_bounds();
        assert!(outer.max_offset().y > px(0.));
        window.simulate_event(gpui::ScrollEvent {
            position: viewport.center(),
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-96.))),
            ..Default::default()
        });
        window.update(|window, cx| window.draw(cx));
        assert!(list.logical_scroll_top().item_ix > 0);
        assert_eq!(outer.offset().y, px(0.));
        assert_eq!(list.viewport_bounds(), viewport);
    }

    #[gpui::test]
    fn row_builds_stay_bounded_at_each_scale(cx: &mut TestAppContext) {
        cx.update(liora_components::init_liora);
        for rows in [1_000, 10_000, ROWS] {
            let root = cx.add_window(|_, cx| Browse {
                rows,
                ..Browse::new(cx)
            });
            let mut window = VisualTestContext::from_window(root.into(), cx);
            window.simulate_resize(size(px(1000.), px(600.)));
            window.update(|window, cx| window.draw(cx));
            let (list, builds) = root
                .update(&mut window, |demo, _, _| {
                    (demo.list.clone().unwrap(), demo.builds.clone())
                })
                .unwrap();
            assert_eq!(list.item_count(), rows);
            for row in [0, rows / 2, rows - 1] {
                list.scroll_to(ListOffset {
                    item_ix: row,
                    offset_in_item: px(0.),
                });
                window.update(|window, cx| {
                    window.refresh();
                    builds.set(0);
                    window.draw(cx);
                });
                let viewport = list.viewport_bounds();
                let bounds = list
                    .bounds_for_item(row)
                    .expect("requested customer measured");
                assert!(viewport.intersects(&bounds));
                // Include partial rows and the two 80 px overdraw bands in the budget.
                let visible = (list.logical_scroll_top().item_ix..rows)
                    .take_while(|&ix| {
                        list.bounds_for_item(ix)
                            .is_some_and(|b| viewport.intersects(&b))
                    })
                    .count();
                eprintln!(
                    "rows={rows} target={row} visible={visible} built={}",
                    builds.get()
                );
                assert!(visible > 0 && (visible..=visible + 6).contains(&builds.get()));
            }
        }
        assert_eq!(row_name(9_999), "Bob #10000");
        assert_eq!(row_name(ROWS - 1), "Bob #100000");
    }

    #[gpui::test]
    fn customer_survives_scrolling_resize_tab_and_theme_changes(cx: &mut TestAppContext) {
        cx.update(liora_components::init_liora);
        let demo = cx.new(Browse::new);
        let root = cx.add_window(|_, _| Surface(demo.clone()));
        let mut window = VisualTestContext::from_window(root.into(), cx);
        window.simulate_resize(size(px(1060.), px(600.)));
        let (focus, list) = window.update(|window, cx| {
            window.draw(cx);
            let demo = demo.read(cx);
            (demo.focus.clone(), demo.list.clone().unwrap())
        });
        for (width, mode) in [(720., ThemeMode::Light), (1060., ThemeMode::Dark)] {
            list.scroll_to(ListOffset {
                item_ix: 50_000,
                offset_in_item: px(7.),
            });
            window.update(|window, cx| {
                window.refresh();
                window.draw(cx);
            });
            window.simulate_click(
                list.bounds_for_item(50_002).unwrap().center(),
                Modifiers::none(),
            );
            window.update(|window, cx| {
                assert!(focus.is_focused(window));
                assert_eq!(demo.read(cx).current, 50_002);
            });
            window.simulate_keystrokes("down down up tab");
            window.simulate_resize(size(px(width), px(600.)));
            window.update(|window, cx| {
                apply_theme_mode(window, cx, mode);
                window.draw(cx);
                assert!(!focus.is_focused(window));
                assert_eq!(demo.read(cx).current, 50_003);
                assert_eq!(list.logical_scroll_top().item_ix, 50_000);
                assert_eq!(list.logical_scroll_top().offset_in_item, px(7.));
            });
            window.simulate_keystrokes("shift-tab");
            assert!(window.update(|window, _| focus.is_focused(window)));
            for (keys, row) in [("end down", ROWS - 1), ("home up", 0)] {
                window.simulate_keystrokes(keys);
                window.update(|window, cx| {
                    window.draw(cx);
                    assert_eq!(demo.read(cx).current, row);
                    assert!(
                        list.viewport_bounds()
                            .intersects(&list.bounds_for_item(row).unwrap())
                    );
                });
            }
        }
    }
}
