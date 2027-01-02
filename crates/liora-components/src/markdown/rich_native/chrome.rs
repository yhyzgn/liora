//! Quiet writing chrome for [`super::MarkdownEditor`]: top reading progress
//! hairline, collapsible live outline rail, and flush bottom status bar with
//! tabular word counts and instant Rich / Split / Source mode switching.

use super::*;
use gpui::{FontWeight, MouseButton};
use liora_core::Config;
use liora_icons::Icon;
use liora_icons_lucide::IconName;

/// Counts Latin words and CJK ideographs so mixed Chinese/English documents
/// display accurate word totals and reading-time estimates.
pub(super) fn count_words_and_chars(source: &str) -> (usize, usize) {
    let mut words = 0usize;
    let mut in_latin_word = false;
    let mut chars = 0usize;
    for ch in source.chars() {
        if !ch.is_whitespace() {
            chars += 1;
        }
        if is_cjk(ch) {
            words += 1;
            in_latin_word = false;
        } else if ch.is_alphanumeric() || ch == '_' {
            if !in_latin_word {
                words += 1;
                in_latin_word = true;
            }
        } else {
            in_latin_word = false;
        }
    }
    (words, chars)
}

fn is_cjk(ch: char) -> bool {
    matches!(
        ch as u32,
        0x4E00..=0x9FFF
            | 0x3400..=0x4DBF
            | 0x3040..=0x30FF
            | 0xAC00..=0xD7AF
    )
}

impl MarkdownEditor {
    /// Renders a subtle `1.5px` top reading progress line inspired by editorial
    /// desktop Markdown readers.
    pub(super) fn reading_progress_bar(&self, cx: &Context<Self>) -> AnyElement {
        let theme = cx.global::<Config>().theme.clone();
        let total = self.visible_rows.len().max(1);
        let top = self.list.logical_scroll_top().item_ix;
        let ratio = if total <= 1 {
            0.0
        } else {
            (top as f32 / (total - 1) as f32).clamp(0.0, 1.0)
        };
        div()
            .w_full()
            .h(px(1.5))
            .bg(theme.neutral.divider.opacity(0.45))
            .child(
                div()
                    .h_full()
                    .w(gpui::relative(ratio))
                    .bg(theme.primary.base.opacity(0.75)),
            )
            .into_any_element()
    }

    /// Renders the collapsible live document outline derived from the current
    /// parsed headings.
    pub(super) fn outline_rail(&self, cx: &Context<Self>) -> Option<AnyElement> {
        if !self.show_outline {
            return None;
        }
        let theme = cx.global::<Config>().theme.clone();
        let headings = self.engine.document().headings();
        let head = self.engine.selection().head;
        let active_heading_id = self
            .engine
            .document()
            .blocks
            .iter()
            .filter(|block| matches!(block.kind, Kind::Heading(_)))
            .filter(|block| block.source_range.start <= head)
            .last()
            .and_then(|block| block.heading_id.clone());

        let mut list = div()
            .id(SharedString::from(format!("{}-outline-scroll", self.id)))
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(2.0));

        if headings.is_empty() {
            list = list.child(
                div()
                    .px_2()
                    .py_2()
                    .text_size(px(theme.font_size.xs))
                    .text_color(theme.neutral.text_3)
                    .child("暂无标题大纲"),
            );
        } else {
            for heading in headings {
                let is_active = active_heading_id.as_ref() == Some(&heading.id);
                let indent = px((heading.level.saturating_sub(1) as f32) * 10.0 + 8.0);
                let fragment = heading.id.clone();
                let weak = cx.weak_entity();
                list = list.child(
                    div()
                        .id(SharedString::from(format!(
                            "{}-outline-{}",
                            self.id, heading.id
                        )))
                        .w_full()
                        .pl(indent)
                        .pr_2()
                        .py(px(4.0))
                        .rounded(px(theme.radius.sm))
                        .cursor_pointer()
                        .text_size(px(theme.font_size.xs))
                        .truncate()
                        .when(is_active, |s| {
                            s.bg(theme.primary.base.opacity(0.14))
                                .text_color(theme.primary.base)
                                .font_weight(FontWeight::MEDIUM)
                        })
                        .when(!is_active, |s| {
                            s.text_color(theme.neutral.text_2)
                                .hover(|h| h.bg(theme.neutral.hover).text_color(theme.neutral.text_1))
                        })
                        .on_click(move |event, window, cx| {
                            if matches!(event, gpui::ClickEvent::Mouse(click) if click.up.button == MouseButton::Left)
                            {
                                let _ = weak.update(cx, |editor, cx| {
                                    if let Some(offset) =
                                        find_fragment(&editor.engine.document().blocks, fragment.as_ref())
                                    {
                                        editor.focus_source_offset(offset, window, cx);
                                    }
                                });
                            }
                        })
                        .child(heading.title),
                );
            }
        }

        Some(
            div()
                .w(px(204.0))
                .h_full()
                .min_h_0()
                .flex()
                .flex_col()
                .gap_1p5()
                .p_2()
                .border_r_1()
                .border_color(theme.neutral.divider)
                .bg(theme.neutral.body.opacity(0.5))
                .child(
                    div()
                        .px_2()
                        .py_1()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_1p5()
                        .text_size(px(theme.font_size.xs))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.neutral.text_3)
                        .child(
                            Icon::new(IconName::ListTree)
                                .size(px(13.0))
                                .color(theme.neutral.text_3),
                        )
                        .child("文档大纲"),
                )
                .child(list)
                .into_any_element(),
        )
    }

    /// Renders the whisper-quiet flush bottom status bar with live word counts,
    /// reading time, Rich/Split/Source mode switch, Focus mode, Outline, and Find.
    pub(super) fn status_bar(&self, cx: &Context<Self>) -> Option<AnyElement> {
        if !self.show_status_bar {
            return None;
        }
        let theme = cx.global::<Config>().theme.clone();
        let (words, chars) = count_words_and_chars(self.engine.source());
        let minutes = ((words as f32) / 260.0).ceil().max(1.0) as usize;
        let current_mode = self.mode;
        let focus_mode = self.focus_mode;
        let show_outline = self.show_outline;
        let find_open = self.find_open;

        let mode_pill = |label: &'static str, mode: MarkdownEditMode| {
            let active = current_mode == mode;
            let weak = cx.weak_entity();
            div()
                .id(SharedString::from(format!("{}-mode-{label}", self.id)))
                .px(px(7.0))
                .h(px(20.0))
                .rounded(px(theme.radius.sm))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .text_size(px(11.0))
                .when(active, |s| {
                    s.bg(theme.primary.base.opacity(0.16))
                        .text_color(theme.primary.base)
                        .font_weight(FontWeight::MEDIUM)
                })
                .when(!active, |s| {
                    s.text_color(theme.neutral.text_3)
                        .hover(|h| h.bg(theme.neutral.hover).text_color(theme.neutral.text_1))
                })
                .on_click(move |event, _window, cx| {
                    if matches!(event, gpui::ClickEvent::Mouse(click) if click.up.button == MouseButton::Left)
                    {
                        let _ = weak.update(cx, |editor, cx| editor.set_mode(mode, cx));
                    }
                })
                .child(label)
        };

        let weak_outline = cx.weak_entity();
        let weak_focus = cx.weak_entity();
        let weak_find = cx.weak_entity();

        Some(
            div()
                .id(SharedString::from(format!("{}-status-bar", self.id)))
                .w_full()
                .h(px(28.0))
                .px_2p5()
                .border_t_1()
                .border_color(theme.neutral.divider)
                .bg(theme.neutral.body.opacity(0.65))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_1()
                        .child(mode_pill("所见即所得", MarkdownEditMode::Rich))
                        .child(mode_pill("分栏预览", MarkdownEditMode::Split))
                        .child(mode_pill("源码", MarkdownEditMode::Source)),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .id(SharedString::from(format!("{}-toggle-outline", self.id)))
                                .px(px(6.0))
                                .h(px(20.0))
                                .rounded(px(theme.radius.sm))
                                .flex()
                                .items_center()
                                .gap_1()
                                .cursor_pointer()
                                .text_size(px(11.0))
                                .when(show_outline, |s| {
                                    s.bg(theme.primary.base.opacity(0.14))
                                        .text_color(theme.primary.base)
                                })
                                .when(!show_outline, |s| {
                                    s.text_color(theme.neutral.text_3)
                                        .hover(|h| h.bg(theme.neutral.hover).text_color(theme.neutral.text_1))
                                })
                                .on_click(move |event, _window, cx| {
                                    if matches!(event, gpui::ClickEvent::Mouse(click) if click.up.button == MouseButton::Left)
                                    {
                                        let _ = weak_outline.update(cx, |editor, cx| {
                                            editor.set_show_outline(!editor.show_outline, cx);
                                        });
                                    }
                                })
                                .child("大纲"),
                        )
                        .child(
                            div()
                                .id(SharedString::from(format!("{}-toggle-focus", self.id)))
                                .px(px(6.0))
                                .h(px(20.0))
                                .rounded(px(theme.radius.sm))
                                .flex()
                                .items_center()
                                .gap_1()
                                .cursor_pointer()
                                .text_size(px(11.0))
                                .when(focus_mode, |s| {
                                    s.bg(theme.primary.base.opacity(0.14))
                                        .text_color(theme.primary.base)
                                })
                                .when(!focus_mode, |s| {
                                    s.text_color(theme.neutral.text_3)
                                        .hover(|h| h.bg(theme.neutral.hover).text_color(theme.neutral.text_1))
                                })
                                .on_click(move |event, _window, cx| {
                                    if matches!(event, gpui::ClickEvent::Mouse(click) if click.up.button == MouseButton::Left)
                                    {
                                        let _ = weak_focus.update(cx, |editor, cx| {
                                            editor.set_focus_mode(!editor.focus_mode, cx);
                                        });
                                    }
                                })
                                .child("聚焦"),
                        )
                        .child(
                            div()
                                .id(SharedString::from(format!("{}-toggle-find", self.id)))
                                .px(px(6.0))
                                .h(px(20.0))
                                .rounded(px(theme.radius.sm))
                                .flex()
                                .items_center()
                                .gap_1()
                                .cursor_pointer()
                                .text_size(px(11.0))
                                .when(find_open, |s| {
                                    s.bg(theme.primary.base.opacity(0.14))
                                        .text_color(theme.primary.base)
                                })
                                .when(!find_open, |s| {
                                    s.text_color(theme.neutral.text_3)
                                        .hover(|h| h.bg(theme.neutral.hover).text_color(theme.neutral.text_1))
                                })
                                .on_click(move |event, _window, cx| {
                                    if matches!(event, gpui::ClickEvent::Mouse(click) if click.up.button == MouseButton::Left)
                                    {
                                        let _ = weak_find.update(cx, |editor, cx| {
                                            editor.find_open = !editor.find_open;
                                            cx.notify();
                                        });
                                    }
                                })
                                .child("查找"),
                        )
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(theme.neutral.text_3)
                                .whitespace_nowrap()
                                .child(format!("{words} 词 · {chars} 字 · 约 {minutes} 分钟")),
                        ),
                )
                .into_any_element(),
        )
    }
}
