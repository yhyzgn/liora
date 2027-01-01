use gpui::{AnyView, App, Context, Render, Window, prelude::*};
use liora_components::layout_helpers::{page, section};
use liora_components::{HighlightedText, Space};

// Keep the exact decomposed text and scalar offsets in sync with the Docs example.
#[path = "../../../liora-docs/content/snippets/highlighted_text/basic.rs"]
mod basic;

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|_| HighlightedTextDemo).into()
}

struct HighlightedTextDemo;

impl Render for HighlightedTextDemo {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        page(
            "HighlightedText 搜索高亮",
            "拖选或复制整行，匹配样式不会改变原文。",
            Space::new()
                .vertical()
                .gap_xl()
                .child(section(
                    "组合字符",
                    "只匹配重音和表情内的连接符时，整个字符都会高亮。两行可以独立选中。",
                    Space::new()
                        .vertical()
                        .gap_md()
                        .child(basic::highlighted_text_basic().id("accent-row"))
                        .child(
                            HighlightedText::new("Cafe\u{301} · 👩🏽‍💻 · 搜索 Liora")
                                .id("weight-row")
                                .indices([0, 1, 2, 3, 8, 15, 16]),
                        ),
                ))
                .child(section(
                    "多处匹配",
                    "相邻匹配合并为一段，重复或越界的位置会被忽略。",
                    HighlightedText::new("在 Liora 搜索中文🙂结果")
                        .indices([2, 3, 4, 5, 6, 6, 10, 11, 99])
                        .accent(),
                )),
        )
    }
}
