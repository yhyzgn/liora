use gpui::{App, Context, Entity, IntoElement, Render, Window, prelude::*};
use liora_components::layout_helpers::{page, section, showcase_card_wide, showcase_stack};
use liora_components::{Button, Divider, Paragraph, SelectableTextGroup, Space, Text, Title};

pub fn render(cx: &mut App) -> Entity<ParagraphDemo> {
    cx.new(|_| ParagraphDemo)
}

pub struct ParagraphDemo;

impl Render for ParagraphDemo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<liora_core::Config>().theme.clone();

        // Only the enclosing panel changes typeface. None of the three children
        // specify a family, so a stale paragraph layout is visible immediately.
        let preview = window.use_keyed_state("paragraph-preview-font", cx, |_, _| false);
        let mono = *preview.read(cx);
        let family = liora_core::code_font_family(cx);
        let font_sample = gpui::div()
            .flex()
            .flex_col()
            .gap_2()
            .when(mono, |panel| panel.font_family(family))
            .child(Title::new("报告 Report 2027").h3())
            .child(Text::new("记录 ID 00142"))
            .child(Paragraph::with_text(
                "正文 Liora 0123456789 · iii WWW 中文混排。",
            ));

        page(
            "Paragraph 段落",
            "Paragraph 把多个 Text 片段合成为一个连续文本流，适合正文、说明、混排和可复制内容。默认支持鼠标拖拽选择整段文字。",
            Space::new()
                .vertical()
                .gap_lg()
                .child(section(
                    "字体继承",
                    "切换父容器的字体，比较标题、标签和正文中的数字与字母。",
                    Space::new().vertical().align_start().gap_md()
                        .child(Button::new(if mono { "恢复界面字体" } else { "使用代码字体" })
                            .id("paragraph-font-toggle")
                            .on_click(move |_, _, cx| {
                                preview.update(cx, |mono, cx| {
                                    *mono = !*mono;
                                    cx.notify();
                                });
                            }))
                        .child(font_sample),
                ))
                .child(section(
                    "连续选择",
                    "双击 Café 选词，三击选中换行符之间的整行。拖动可跨行选择，Ctrl / ⌘ + A 全选。",
                    showcase_card_wide(
                        "自动换行长段落",
                        "Paragraph 内部使用同一个 SelectableText 状态和统一 TextRun 列表，跨视觉行选择应保持连续。",
                        // Keep the accent decomposed so copying a partial cluster is visible.
                        Paragraph::with_text(
                            "Cafe\u{301} 记录 01\nLiora Paragraph is designed for prose. This deliberately long paragraph wraps across multiple visual lines inside the showcase card, so dragging from the first visual line into the second or third visual line should keep one continuous selection range without losing the highlighted region.",
                        ),
                    ),
                ))

                .child(Divider::new())
                .child(section(
                    "跨块选择",
                    "当正文由 Text、Title 和 Paragraph 组成时，使用 SelectableTextGroup 保留各块排版并连续选择。",
                    showcase_card_wide(
                        "Title + Paragraph 连续选择",
                        "从标题开始拖拽到后续 Paragraph，选区应跨越多个块并复制为连续文本。",
                        SelectableTextGroup::new()
                            .id("gallery-paragraph-cross-block-selection")
                            .title(Title::new("Release notes").h2())
                            .paragraph(
                                Paragraph::new()
                                    .child(Text::new("SelectableTextGroup keeps several "))
                                    .child(Text::new("Text").code_style(&theme))
                                    .child(Text::new(" and "))
                                    .child(Text::new("Paragraph").code_style(&theme))
                                    .child(Text::new(" blocks in one native selection surface.")),
                            )
                            .paragraph(Paragraph::with_text(
                                "Use it for documentation, changelogs, release notes, and help pages where users expect drag selection to continue across block boundaries.",
                            )),
                    ),
                ))
                .child(Divider::new())
                .child(section(
                    "混合样式",
                    "多个 Text 片段会合并为一个段落，颜色、字重、斜体、下划线和 inline code 背景都不应破坏连续选择。",
                    showcase_stack(vec![
                        showcase_card_wide(
                            "多 Text 片段混排",
                            "尝试从普通文字拖过高亮、链接式下划线和 inline code 区域。",
                            Paragraph::new()
                                .child(Text::new("Build native desktop apps with "))
                                .child(Text::new("Liora").bold().text_color(theme.primary.base))
                                .child(Text::new(" and official "))
                                .child(Text::new("GPUI").code_style(&theme))
                                .child(Text::new(". Styled Text fragments are rendered as one selectable paragraph, so copy and mouse selection preserve the full prose flow across wrapping lines. "))
                                .child(Text::new("Selectable typography").underline())
                                .child(Text::new(" stays theme-aware in both light and dark modes.")),
                        )
                        .into_any_element(),
                        showcase_card_wide(
                            "关闭选择",
                            "装饰性提示或不可复制说明可显式关闭 selection。",
                            Paragraph::with_text("This decorative paragraph has selection disabled.")
                                .selectable(false),
                        )
                        .into_any_element(),
                    ]),
                )),
        )
    }
}
