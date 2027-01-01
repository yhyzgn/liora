use gpui::{AnyView, App, Context, Render, Window, prelude::*};
use liora_components::Space;

use liora_components::layout_helpers::section;

// Share both dismissal policies with the examples users can copy from Docs.
#[path = "../../../liora-docs/content/snippets/message_box/basic.rs"]
pub mod basic;
#[path = "../../../liora-docs/content/snippets/message_box/manual_close.rs"]
pub mod manual_close;

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|_| MessageBoxDemo).into()
}

struct MessageBoxDemo;

impl Render for MessageBoxDemo {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        Space::new()
            .vertical()
            .gap_lg()
            .child(section(
                "Basic 基础用法",
                "模拟放弃草稿。取消可返回编辑，确认后只显示一次结果。",
                basic::message_box_basic(),
            ))
            .child(section(
                "Manual 手动关闭",
                "禁止点击遮罩和 Esc 关闭，仍可使用按钮或标题栏关闭。",
                manual_close::message_box_manual_close(),
            ))
    }
}
