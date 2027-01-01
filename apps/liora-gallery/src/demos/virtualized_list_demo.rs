use gpui::{App, Context, Entity, IntoElement, Render, Window, prelude::*, px};
use liora_components::layout_helpers::{page, section};
use liora_components::{
    Divider, Flex, Space, Statistic, Tag, Text, VirtualizedList, toast_success,
};
use liora_core::Config;

pub fn render(cx: &mut App) -> Entity<VirtualizedListDemo> {
    cx.new(|cx| VirtualizedListDemo {
        list: cx.new(|cx| {
            let mut list =
                VirtualizedList::new(1_000, cx, |index, _window, cx| virtualized_row(index, cx));
            list.set_height(Some(320.0.into()));
            list.set_item_spacing(12.0);
            // Hint the initial scrollbar extent without building a thousand elements.
            list.set_overdraw(px(96.));
            list.list_state()
                .with_uniform_item_height(px(88.))
                .set_scroll_handler(|_, _, cx| cx.stop_propagation());
            list
        }),
        draggable: cx.new(|cx| {
            let mut list =
                VirtualizedList::new(48, cx, |index, _window, cx| virtualized_row(index, cx));
            list.set_height(Some(320.0.into()));
            list.set_item_spacing(12.0);
            // This short example trades a full initial measure for exact drag feedback.
            list.measure_all_items_for_scrollbar();
            list.list_state()
                .set_scroll_handler(|_, _, cx| cx.stop_propagation());
            list.set_draggable(true);
            list.set_on_reorder(|from, to, _, _| {
                toast_success!("VirtualizedList reordered: {} -> {}", from + 1, to + 1);
            });
            list
        }),
    })
}

pub struct VirtualizedListDemo {
    list: Entity<VirtualizedList>,
    draggable: Entity<VirtualizedList>,
}

impl Render for VirtualizedListDemo {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        page(
            "VirtualizedList 虚拟列表",
            "仅渲染可见区域的原生列表，适合长文档、大量行项目和复杂组件流。",
            Space::new()
                .vertical()
                .gap_lg()
                .child(virtualized_list_metrics())
                .child(section(
                    "千行列表",
                    "GPUI 先估算未进入视口的行高，滚动时再用实测高度更新滚动条。",
                    self.list.clone(),
                ))
                .child(section(
                    "垂直拖动排序",
                    "开启 set_draggable(true) 后，每行前端会显示 Grip 拖拽把手；按住把手拖到目标行并松开即可触发 on_reorder。",
                    self.draggable.clone(),
                )),
        )
    }
}

fn virtualized_list_metrics() -> impl IntoElement {
    Space::new()
        .vertical()
        .gap_md()
        .child(Text::new("千行列表示例配置").bold())
        .child(
            Space::new()
                .gap_lg()
                .wrap()
                .child(
                    Statistic::new("Total rows", "1,000").icon(liora_icons_lucide::IconName::List),
                )
                .child(Statistic::new("Viewport", "320 px").icon(liora_icons_lucide::IconName::Eye))
                .child(
                    Statistic::new("Overdraw", "96 px").icon(liora_icons_lucide::IconName::Gauge),
                ),
        )
        .child(
            Text::new(
                "千行列表按需创建可见行和预渲染行。下方 48 行拖动示例在首次布局时测量全部行。",
            )
            .wrap(),
        )
        .child(Divider::new())
}

fn virtualized_row(index: usize, cx: &App) -> gpui::AnyElement {
    let theme = &cx.global::<Config>().theme;
    Flex::new()
        .row()
        .align_center()
        .justify_between()
        .w_full()
        .min_w_0()
        .gap_sm()
        .padding_md()
        .rounded_md()
        .border()
        .border_color(theme.neutral.border)
        .bg(theme.neutral.card)
        .child(
            Flex::new()
                .column()
                .flex_1()
                .min_w_0()
                .gap_px(4.)
                .child(Text::new(format!("Row #{:04}", index + 1)).bold())
                .child(Text::new("Native virtual list item.").wrap()),
        )
        .child(Tag::new(if index % 2 == 0 { "even" } else { "odd" }).info())
        .into_any_element()
}
