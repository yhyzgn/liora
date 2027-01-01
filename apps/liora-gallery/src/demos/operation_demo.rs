use gpui::{AnyView, App, Context, Entity, Render, Window, prelude::*};
use liora_components::layout_helpers::{page, section};
use liora_components::{Button, Label, Operation, Space, Switch};
use liora_icons_lucide::IconName;

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|cx| OperationDemo {
        activations: 0,
        tray_switch: cx.new(|cx| Switch::new(false, cx).aria_label("开启状态栏驻留")),
        sync_switch: cx.new(|cx| Switch::new(true, cx).aria_label("后台同步")),
    })
    .into()
}

struct OperationDemo {
    activations: usize,
    tray_switch: Entity<Switch>,
    sync_switch: Entity<Switch>,
}

impl Render for OperationDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Use the same handler for all three actions so unintended activation is visible.
        let action = |label| {
            Button::new(label)
                .small()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.activations += 1;
                    cx.notify();
                }))
        };
        // A host-provided override should follow the selected theme as well.
        let accent = cx.global::<liora_core::Config>().theme.primary.active;
        page(
            "Operation 操作行",
            "左侧说明 + 右侧操作区域的两端对齐布局，适合设置项、控制面板和工具栏行。",
            Space::new()
                .vertical()
                .gap_xl()
                .child(section(
                    "设置项布局",
                    "右侧 action 完全由调用方提供，可以是 Switch、Button 或任意 GPUI 元素。",
                    Space::new()
                        .vertical()
                        .gap_md()
                        .child(
                            Operation::new(
                                Label::new("开启状态栏驻留").icon(IconName::Bell),
                                self.tray_switch.clone(),
                            )
                            .description("关闭主窗口后仍保留托盘入口。")
                            .success(),
                        )
                        .child(
                            Operation::new(
                                Label::new("后台同步").icon(IconName::RefreshCcw),
                                self.sync_switch.clone(),
                            )
                            .description("自动同步本地配置与远端状态。")
                            .status("自动")
                            .status_color(accent),
                        ),
                ))
                .child(section(
                    "操作状态",
                    "支持说明文本、状态标签、状态颜色、危险/禁用等展示。",
                    Space::new()
                        .vertical()
                        .gap_md()
                        .child(
                            Operation::with_text("执行操作", action("Run"))
                                .description("用于控制面板里的右侧操作布局。")
                                .status(format!("Actions: {}", self.activations)),
                        )
                        .child(
                            Operation::new(
                                Label::new("危险操作").icon(IconName::TriangleAlert),
                                action("Delete").danger(),
                            )
                            .description("禁用时仅保留静态动作名称，无法点击或聚焦。")
                            .danger()
                            .disabled(true)
                            .disabled_action_label("gallery-operation-delete", "Delete"),
                        )
                        .child(
                            Operation::new(
                                Label::new("紧凑操作").icon(IconName::SlidersHorizontal),
                                action("Config").primary(),
                            )
                            .description("no_padding 可用于嵌入表格、卡片或自定义容器。")
                            .warning()
                            .no_padding(),
                        ),
                )),
        )
    }
}
