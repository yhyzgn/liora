use gpui::{AnyView, App, Context, Render, Window, prelude::*};
use liora_components::{
    Button, Card, Space, Timeline, TimelineItem, TimelineMode, TimelinePlacement,
};
use liora_icons_lucide::IconName;

use liora_components::layout_helpers::{page, section};

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|_| TimelineDemo { extra_events: 0 }).into()
}

struct TimelineDemo {
    extra_events: usize,
}

impl Render for TimelineDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut basic_timeline = Timeline::new()
            .item(
                TimelineItem::new()
                    .timestamp("2026-05-01")
                    .content("创建成功"),
            )
            .item(
                TimelineItem::new()
                    .timestamp("2026-05-02")
                    .content("通过审核"),
            )
            .item(
                TimelineItem::new()
                    .timestamp("2026-05-03")
                    .content("项目发布"),
            );
        for index in 1..=self.extra_events {
            basic_timeline = basic_timeline.item(
                TimelineItem::new()
                    .timestamp(format!("2026-05-{:02}", 3 + index))
                    .content(format!("动态追加事件 #{index}"))
                    .primary(),
            );
        }

        page(
            "Timeline 时间线",
            "垂直展示一系列信息。",
            Space::new()
                .vertical()
                .gap_lg()
                .child(section(
                    "基础用法",
                    "按时间顺序展示事件，支持动态追加并延伸末项连接线。",
                    Card::new(
                        Space::new()
                            .vertical()
                            .gap_md()
                            .child(
                                Space::new()
                                    .gap_sm()
                                    .child(Button::new("追加事件").primary().on_click(cx.listener(
                                        |this, _, _, cx| {
                                            this.extra_events += 1;
                                            cx.notify();
                                        },
                                    )))
                                    .child(
                                        Button::new("重置")
                                            .disabled(self.extra_events == 0)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.extra_events = 0;
                                                cx.notify();
                                            })),
                                    ),
                            )
                            .child(basic_timeline),
                    ),
                ))
                .child(section(
                    "自定义节点样式",
                    "使用语义状态、空心节点和图标节点。",
                    Card::new(
                        Timeline::new()
                            .item(
                                TimelineItem::new()
                                    .timestamp("2026-05-01")
                                    .content("成功状态")
                                    .success(),
                            )
                            .item(
                                TimelineItem::new()
                                    .timestamp("2026-05-02")
                                    .content("警告状态")
                                    .warning()
                                    .hollow(true),
                            )
                            .item(
                                TimelineItem::new()
                                    .timestamp("2026-05-03")
                                    .content("错误状态")
                                    .danger()
                                    .icon(IconName::CircleX),
                            )
                            .item(
                                TimelineItem::new()
                                    .timestamp("2026-05-04")
                                    .content("自定义图标")
                                    .primary()
                                    .icon(IconName::Star),
                            ),
                    ),
                ))
                .child(section(
                    "时间戳位置",
                    "时间戳可以展示在内容顶部或底部。",
                    Card::new(
                        Timeline::new()
                            .item(
                                TimelineItem::new()
                                    .timestamp("2026-05-01")
                                    .content("时间戳在顶部")
                                    .placement(TimelinePlacement::Top),
                            )
                            .item(
                                TimelineItem::new()
                                    .timestamp("2026-05-02")
                                    .content("时间戳在底部")
                                    .placement(TimelinePlacement::Bottom),
                            ),
                    ),
                ))
                .child(section(
                    "倒序排列",
                    "reverse 模式会反向展示事件。",
                    Card::new(
                        Timeline::new()
                            .mode(TimelineMode::Alternate)
                            .reverse(true)
                            .item(
                                TimelineItem::new()
                                    .timestamp("2026-05-01")
                                    .content("事件 1"),
                            )
                            .item(
                                TimelineItem::new()
                                    .timestamp("2026-05-02")
                                    .content("事件 2"),
                            )
                            .item(
                                TimelineItem::new()
                                    .timestamp("2026-05-03")
                                    .content("事件 3"),
                            ),
                    ),
                )),
        )
    }
}
