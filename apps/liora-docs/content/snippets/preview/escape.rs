//! Preview can opt out of ESC and outside-click closing for controlled flows.

use liora_components::{Button, Preview};

pub fn preview_without_escape(bytes: &'static [u8]) -> Preview {
    Preview::embedded(bytes)
        .close_on_escape(false)
        .close_on_click_outside(false)
        .hover_effect(false)
        .child(Button::new("打开预览（ESC / 外部点击不关闭）").primary())
}

fn main() {
    let _ = preview_without_escape(b"");
}
