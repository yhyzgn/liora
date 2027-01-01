use gpui::{AnyView, App, Context, Render, Window, div, prelude::*, px, rgb};
use liora_components::layout_helpers::{page, row_md, section};
use liora_components::{Label, Space};
use liora_icons::Icon;
use liora_icons_lucide::IconName;

// Share the interactive form with Docs so both surfaces exercise focus transfer.
#[path = "../../../liora-docs/content/snippets/label/basic.rs"]
mod basic;

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|_| LabelDemo).into()
}

struct LabelDemo;

impl Render for LabelDemo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let fields = basic::label_basic(window, cx);
        let theme = &cx.global::<liora_core::Config>().theme;
        page(
            "Label 标签组合",
            "Icon + Text 的轻量组合控件，适合指标名、状态说明、列表前缀和操作行标题。",
            Space::new()
                .vertical()
                .gap_xl()
                .child(section(
                    "关联输入框",
                    "点击项目名称后直接输入。星号表示必填，所有者已禁用。",
                    fields,
                ))
                .child(section(
                    "基础图标标签",
                    "使用内置 Lucide 图标快速组合图标与文本。",
                    row_md(vec![
                        Label::new("CPU")
                            .icon(IconName::Cpu)
                            .size(px(14.0))
                            .into_any_element(),
                        Label::new("Network")
                            .icon(IconName::Wifi)
                            .gap(px(10.0))
                            .into_any_element(),
                        Label::new("Storage")
                            .icon(IconName::HardDrive)
                            .size(px(15.0))
                            .into_any_element(),
                    ]),
                ))
                .child(section(
                    "状态颜色",
                    "可单独指定图标与文字颜色，用于展示状态或语义。",
                    row_md(vec![
                        Label::new("Build passed")
                            .icon(IconName::CircleCheck)
                            .color(theme.success.base)
                            .into_any_element(),
                        Label::new("Deploy warning")
                            .custom_icon(
                                Icon::new(IconName::TriangleAlert)
                                    .size(px(14.))
                                    .color(theme.warning.base),
                            )
                            .into_any_element(),
                        Label::new("Sync failed")
                            .icon(IconName::CircleX)
                            .color(theme.danger.base)
                            .into_any_element(),
                    ]),
                ))
                .child(section(
                    "自定义图标元素",
                    "custom_icon 可以传入任意 GPUI 元素，方便接入品牌图标或复杂视觉。",
                    row_md(vec![
                        Label::new("Liora")
                            .custom_icon(
                                div()
                                    .size(px(18.0))
                                    .rounded_full()
                                    .bg(rgb(0x6366f1))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(
                                        Icon::new(IconName::Sparkles)
                                            .size(px(12.0))
                                            .color(gpui::white()),
                                    ),
                            )
                            .gap(px(8.0))
                            .color(theme.primary.base)
                            .into_any_element(),
                    ]),
                )),
        )
    }
}
