use gpui::{App, AppContext, Context, Entity, IntoElement, Render, SharedString, Window};
use liora_components::layout_helpers::{page, section};
use liora_components::{EmojiPicker, Space, Text};

pub fn render(cx: &mut App) -> Entity<EmojiPickerDemo> {
    cx.new(EmojiPickerDemo::new)
}

pub struct EmojiPickerDemo {
    picker: Entity<EmojiPicker>,
    chosen: SharedString,
}

impl EmojiPickerDemo {
    fn new(cx: &mut Context<Self>) -> Self {
        let demo = cx.weak_entity();
        let picker = cx.new(|cx| {
            EmojiPicker::new(cx)
                .id("gallery-emoji-picker")
                .on_select(move |item, _window, cx| {
                    let text = format!("已选择：{} (:{}:)", item.glyph, item.name);
                    if let Some(demo) = demo.upgrade() {
                        demo.update(cx, |this, cx| {
                            this.chosen = text.into();
                            cx.notify();
                        });
                    }
                })
        });
        Self {
            picker,
            chosen: "点击任意表情或在顶部输入框搜索中英文关键词".into(),
        }
    }
}

impl Render for EmojiPickerDemo {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        page(
            "EmojiPicker 表情选择器",
            "提供分类标签、中英文关键词即时搜索、悬停预览底栏与 Liquid Glass 浮层质感。",
            Space::new().vertical().gap_lg().child(section(
                "基础用法",
                "支持按表情/手势/物品/符号/自然分类浏览，或在顶部输入框实时检索中英文关键词。",
                Space::new()
                    .vertical()
                    .gap_sm()
                    .child(Text::new(self.chosen.clone()).sm())
                    .child(self.picker.clone()),
            )),
        )
    }
}
