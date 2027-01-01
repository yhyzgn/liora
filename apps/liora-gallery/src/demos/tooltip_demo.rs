use gpui::{AnyView, App, Context, Render, Window, prelude::*};
use liora_components::{Button, Space, Tooltip};
use liora_core::Placement;

use liora_components::layout_helpers::{page, row, section};

// Exercise the published timing examples in the real Gallery tab sequence.
#[path = "../../../liora-docs/content/snippets/tooltip/basic.rs"]
mod basic;

#[cfg(test)]
#[path = "tooltip_demo/interaction_tests.rs"]
mod interaction_tests;

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|cx| TooltipDemo {
        lifecycle: super::overlay_lifecycle_demo::render(
            super::overlay_lifecycle_demo::Kind::Tooltip,
            cx,
        ),
    })
    .into()
}

struct TooltipDemo {
    lifecycle: AnyView,
}

impl Render for TooltipDemo {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        page(
            "Tooltip 基础用法",
            "悬停或 Tab 聚焦原按钮显示；Escape 关闭且保留焦点，离开后重新进入才再次显示。",
            Space::new()
                .vertical()
                .gap_lg()
                .child(section(
                    "基础方位",
                    "悬停 500 毫秒显示，Right 立即显示。Tab 聚焦无需等待，Esc 收起提示。",
                    basic::basic_tooltips(),
                ))
                .child(section(
                    "更多方位",
                    "支持 start/end 对齐方式。",
                    row(vec![
                        tip("Top Start", "Top Start", Placement::TopStart),
                        tip("Top End", "Top End", Placement::TopEnd),
                        tip("Bottom Start", "Bottom Start", Placement::BottomStart),
                        tip("Bottom End", "Bottom End", Placement::BottomEnd),
                    ]),
                ))
                .child(section(
                    "Anchor lifecycle 锚点生命周期",
                    "延时移动后提示跟随焦点锚点；移开静止指针或卸载后提示应关闭，Reset 不应复活旧提示。",
                    self.lifecycle.clone(),
                )),
        )
    }
}

fn tip(label: &'static str, content: &'static str, placement: Placement) -> Tooltip {
    Tooltip::new(Button::new(label))
        .content(content)
        .placement(placement)
}
