use gpui::AppContext;
use liora_components::{EmojiPicker, EmojiPickerMode};

pub fn example(cx: &mut gpui::App) {
    let _picker = cx.new(|cx| {
        EmojiPicker::new(cx)
            .id("docs-emoji-picker")
            .mode(EmojiPickerMode::Emoji)
            .on_select(|item, _window, _cx| {
                let _glyph = item.glyph;
                let _png = item.icon_bytes;
            })
            .on_select_sticker(|sticker, _window, _cx| {
                let _id = &sticker.id;
            })
    });
}
