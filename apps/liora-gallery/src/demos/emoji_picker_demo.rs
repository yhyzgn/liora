use gpui::{App, AppContext, Context, Entity, IntoElement, Render, SharedString, Window};
use liora_components::{EmojiPicker, Space, Text, Title};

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
        Space::new()
            .vertical()
            .gap_lg()
            .child(Title::new("EmojiPicker 表情选择器").h3())
            .child(Text::new(self.chosen.clone()).sm())
            .child(self.picker.clone())
    }
}
