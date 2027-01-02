use super::*;
use gpui::{FontWeight, MouseButton};
use liora_core::Config;
use liora_icons::Icon;
use liora_icons_lucide::IconName;
use liora_theme::GlassSurfaceKind;

#[derive(Clone, Copy)]
enum Control {
    Previous,
    Next,
    Replace,
    ReplaceAll,
    CloseFind,
    Slash(usize),
}

#[derive(Clone, Copy)]
struct SlashCommandSpec {
    label: &'static str,
    command: &'static str,
    keywords: &'static str,
    hint: &'static str,
    icon: IconName,
}

const BLOCKS: &[SlashCommandSpec] = &[
    SlashCommandSpec {
        label: "Paragraph 正文",
        command: "paragraph",
        keywords: "text body 段落 正文",
        hint: "P",
        icon: IconName::Type,
    },
    SlashCommandSpec {
        label: "Heading 1 一级标题",
        command: "heading1",
        keywords: "h1 title 标题 一级",
        hint: "#",
        icon: IconName::Heading1,
    },
    SlashCommandSpec {
        label: "Heading 2 二级标题",
        command: "heading2",
        keywords: "h2 subtitle 标题 二级",
        hint: "##",
        icon: IconName::Heading2,
    },
    SlashCommandSpec {
        label: "Heading 3 三级标题",
        command: "heading3",
        keywords: "h3 section 标题 三级",
        hint: "###",
        icon: IconName::Heading3,
    },
    SlashCommandSpec {
        label: "Quote 引用",
        command: "quote",
        keywords: "blockquote callout 引用",
        hint: ">",
        icon: IconName::Quote,
    },
    SlashCommandSpec {
        label: "Bullet list 无序列表",
        command: "bullet",
        keywords: "ul list item 列表 无序",
        hint: "-",
        icon: IconName::List,
    },
    SlashCommandSpec {
        label: "Numbered list 有序列表",
        command: "ordered",
        keywords: "ol number list 编号 有序",
        hint: "1.",
        icon: IconName::ListOrdered,
    },
    SlashCommandSpec {
        label: "Task list 待办事项",
        command: "task",
        keywords: "todo check checkbox 待办 任务",
        hint: "- [ ]",
        icon: IconName::SquareCheck,
    },
    SlashCommandSpec {
        label: "Code block 代码块",
        command: "code",
        keywords: "fence snippet 代码",
        hint: "```",
        icon: IconName::Code,
    },
    SlashCommandSpec {
        label: "Divider 分割线",
        command: "rule",
        keywords: "hr line separator 分割线",
        hint: "---",
        icon: IconName::Minus,
    },
];
impl MarkdownEditor {
    fn button(
        &self,
        label: impl Into<SharedString>,
        action: Control,
        cx: &Context<Self>,
    ) -> AnyElement {
        let label = label.into();
        let weak = cx.weak_entity();
        let keyboard = weak.clone();
        let disabled = self.is_composing(cx);
        div()
            .id(SharedString::from(format!("{}-{}", self.id, label)))
            .focusable()
            .tab_index(0)
            .tab_stop(!disabled)
            .aria_label(label.clone())
            .on_key_down(move |event, window, cx| {
                if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                    let _ = keyboard.update(cx, |editor, cx| editor.control(action, window, cx));
                    cx.stop_propagation();
                }
            })
            .child(
                crate::Button::new(label)
                    .small()
                    .text()
                    .disabled(disabled)
                    .on_click(move |_, window, cx| {
                        let _ = weak.update(cx, |editor, cx| editor.control(action, window, cx));
                    }),
            )
            .into_any_element()
    }
    fn control(&mut self, control: Control, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_composing(cx) {
            return;
        }
        let mut focus_editor = true;
        match control {
            Control::Previous => {
                self.find_next(true, cx);
                focus_editor = false;
            }
            Control::Next => {
                self.find_next(false, cx);
                focus_editor = false;
            }
            Control::Replace => {
                let needle = self.find_input.read(cx).value();
                if !needle.is_empty() && self.engine.selected_text() == needle.as_ref() {
                    let replacement = self.replacement_input.read(cx).value();
                    self.replace(&replacement, cx);
                }
                self.find_next(false, cx);
                focus_editor = false;
            }
            Control::ReplaceAll => {
                let needle = self.find_input.read(cx).value();
                let replacement = self.replacement_input.read(cx).value();
                if !needle.is_empty() {
                    match self.engine.replace_all(&needle, &replacement) {
                        Ok(true) => self.publish(cx),
                        Ok(false) => {
                            self.error = Some("No matches".into());
                            cx.notify();
                        }
                        Err(error) => {
                            self.error = Some(error.into());
                            cx.notify();
                        }
                    }
                }
                focus_editor = false;
            }
            Control::CloseFind => {
                self.find_open = false;
                cx.notify();
            }
            Control::Slash(index) => self.apply_slash(index, cx),
        }
        if focus_editor {
            window.focus(&self.focus_handle(cx), cx);
        }
    }
    fn active_top_block(&self) -> Option<u64> {
        let head = self.engine.selection().head;
        self.engine
            .document()
            .blocks
            .iter()
            .find(|block| block.source_range.start <= head && head <= block.source_range.end)
            .map(|block| block.id)
    }
    pub(super) fn move_block(&mut self, direction: isize, cx: &mut Context<Self>) {
        if let Some(id) = self.active_top_block() {
            self.execute(Command::MoveBlock { id, direction }, cx);
        }
    }
    pub(super) fn find_next(&mut self, backwards: bool, cx: &mut Context<Self>) {
        if self.is_composing(cx) {
            return;
        }
        let needle = self.find_input.read(cx).value();
        if needle.is_empty() {
            return;
        }
        if self.engine.find(&needle, backwards) {
            self.error = None;
            self.reveal();
        } else {
            self.error = Some("No matches".into());
        }
        cx.notify();
    }
    pub(super) fn find_controls(&self, cx: &Context<Self>) -> AnyElement {
        let weak = cx.weak_entity();
        div()
            .id(SharedString::from(format!("{}-find", self.id)))
            .key_context("FindBar")
            .on_action(
                cx.listener(|editor, _: &crate::find_bar::CloseFind, window, cx| {
                    editor.control(Control::CloseFind, window, cx);
                }),
            )
            .capture_action(cx.listener(|editor, _: &crate::input::Enter, window, cx| {
                let modifiers = window.modifiers();
                if (editor.find_input.focus_handle(cx).is_focused(window)
                    || editor.replacement_input.focus_handle(cx).is_focused(window))
                    && !modifiers.control
                    && !modifiers.alt
                    && !modifiers.platform
                {
                    editor.find_next(modifiers.shift, cx);
                    cx.stop_propagation();
                }
            }))
            .capture_key_down(move |event: &gpui::KeyDownEvent, window, cx| {
                let _ = weak.update(cx, |editor, cx| {
                    if editor.is_composing(cx) {
                        return;
                    }
                    let keys = &event.keystroke;
                    if keys.key == "escape" {
                        editor.control(Control::CloseFind, window, cx);
                        cx.stop_propagation();
                    } else if keys.key == "enter"
                        && !keys.modifiers.control
                        && !keys.modifiers.alt
                        && !keys.modifiers.platform
                        && (editor.find_input.focus_handle(cx).is_focused(window)
                            || editor.replacement_input.focus_handle(cx).is_focused(window))
                    {
                        editor.find_next(keys.modifiers.shift, cx);
                        cx.stop_propagation();
                    }
                });
            })
            .flex()
            .flex_row()
            .flex_wrap()
            .gap_1()
            .child(self.find_input.clone())
            .child(self.replacement_input.clone())
            .children(
                [
                    ("Previous", Control::Previous),
                    ("Next", Control::Next),
                    ("Replace", Control::Replace),
                    ("Replace all", Control::ReplaceAll),
                    ("Close find", Control::CloseFind),
                ]
                .into_iter()
                .map(|(label, action)| self.button(label, action, cx)),
            )
            .into_any_element()
    }
    pub(super) fn slash_range(&self) -> Option<Range<usize>> {
        if self.slash_dismissed || self.composition || !self.engine.selection().is_empty() {
            return None;
        }
        let end = self.engine.selection().head;
        let source = self.engine.source();
        let start = source[..end].rfind('\n').map_or(0, |index| index + 1);
        let query = source.get(start..end)?;
        (query.starts_with('/') && !query.contains(char::is_whitespace)).then_some(start..end)
    }
    pub(super) fn slash_choices(&self) -> Vec<(&'static str, &'static str)> {
        self.slash_specs()
            .into_iter()
            .map(|spec| (spec.label, spec.command))
            .collect()
    }
    fn slash_specs(&self) -> Vec<SlashCommandSpec> {
        let Some(range) = self.slash_range() else {
            return Vec::new();
        };
        let query = self.engine.source()[range.start + 1..range.end].to_ascii_lowercase();
        BLOCKS
            .iter()
            .copied()
            .filter(|spec| {
                spec.label.to_ascii_lowercase().contains(&query)
                    || spec.command.starts_with(&query)
                    || spec.keywords.to_ascii_lowercase().contains(&query)
            })
            .collect()
    }
    pub(super) fn apply_slash(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.is_composing(cx) {
            return;
        }
        let Some(range) = self.slash_range() else {
            return;
        };
        let Some((_, command)) = self.slash_choices().get(index).copied() else {
            return;
        };
        self.engine.begin_undo_group();
        self.engine.set_selection(Selection {
            anchor: range.start,
            head: range.end,
        });
        match self.engine.replace("") {
            Ok(_) => {
                self.execute(Command::Block(command), cx);
            }
            Err(error) => {
                self.error = Some(error.into());
                cx.notify();
            }
        }
        self.engine.end_undo_group();
        self.slash_dismissed = true;
    }
    pub(super) fn slash_controls(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let specs = self.slash_specs();
        if specs.is_empty() {
            return None;
        }
        let theme = cx.global::<Config>().theme.clone();
        let glass = theme.glass_surface(GlassSurfaceKind::Popover);
        let active_index = self.slash_index.min(specs.len().saturating_sub(1));

        let mut list = div()
            .id(SharedString::from(format!("{}-slash", self.id)))
            .w(px(284.0))
            .max_h(px(260.0))
            .overflow_y_scroll()
            .p(px(6.0))
            .rounded(px(glass.radius))
            .bg(glass.background)
            .border_1()
            .border_color(glass.border)
            .shadow(glass.shadows)
            .flex()
            .flex_col()
            .gap(px(2.0))
            .aria_label("Slash block commands; use arrows and Enter")
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());

        for (index, spec) in specs.into_iter().enumerate() {
            let active = index == active_index;
            let weak = cx.weak_entity();
            list = list.child(
                div()
                    .id(SharedString::from(format!(
                        "{}-slash-{}",
                        self.id, spec.command
                    )))
                    .w_full()
                    .h(px(32.0))
                    .px_2()
                    .rounded(px(theme.radius.sm))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .cursor_pointer()
                    .when(active, |s| {
                        s.bg(theme.primary.base.opacity(0.16))
                            .border_1()
                            .border_color(theme.primary.base.opacity(0.38))
                    })
                    .when(!active, |s| s.hover(|h| h.bg(theme.neutral.hover)))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(move |event, window, cx| {
                        if matches!(event, gpui::ClickEvent::Mouse(click) if click.up.button == MouseButton::Left)
                        {
                            let _ = weak.update(cx, |editor, cx| {
                                editor.control(Control::Slash(index), window, cx);
                            });
                        }
                    })
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(Icon::new(spec.icon).size(px(14.0)).color(if active {
                                theme.primary.base
                            } else {
                                theme.neutral.text_2
                            }))
                            .child(
                                div()
                                    .text_size(px(theme.font_size.xs))
                                    .font_weight(if active {
                                        FontWeight::MEDIUM
                                    } else {
                                        FontWeight::NORMAL
                                    })
                                    .text_color(if active {
                                        theme.primary.base
                                    } else {
                                        theme.neutral.text_1
                                    })
                                    .child(spec.label),
                            ),
                    )
                    .child(
                        div()
                            .px(px(5.0))
                            .py(px(1.0))
                            .rounded(px(4.0))
                            .bg(theme.neutral.hover)
                            .text_size(px(10.0))
                            .text_color(theme.neutral.text_3)
                            .child(spec.hint),
                    ),
            );
        }

        Some(list.into_any_element())
    }
}
