//! EmojiPicker interactive category and search example.

use gpui::{AppContext, Context, Entity, IntoElement, Render, Window};
use liora_components::EmojiPicker;

struct EmojiPickerBasic {
    picker: Entity<EmojiPicker>,
}

impl EmojiPickerBasic {
    fn new(cx: &mut Context<Self>) -> Self {
        let picker = cx.new(|cx| EmojiPicker::new(cx).id("docs-emoji-picker-basic"));
        Self { picker }
    }
}

impl Render for EmojiPickerBasic {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        self.picker.clone()
    }
}
