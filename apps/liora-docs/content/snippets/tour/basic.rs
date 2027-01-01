//! Retain one Anchor per host view and share it with the tour and its targets.
//! The modal consumes window coordinates from the last painted target.

use gpui::{ClipboardItem, Entity, IntoElement, div, prelude::*};
use liora_components::{Anchor, AnchorTarget, Button, Space, Text, Tour, TourPlacement, TourStep};

// Create the anchor once with cx.new(|_| Anchor::new(gpui::ScrollHandle::new())).
pub fn file_tour(anchor: Entity<Anchor>) -> impl IntoElement {
    const PATH: &str = "Documents/Liora/theme.json";
    Space::new()
        .vertical()
        .gap_lg()
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_3()
                .child(AnchorTarget::new("path", anchor.clone(), Text::new(PATH)))
                .child(AnchorTarget::new(
                    "copy",
                    anchor.clone(),
                    Button::new("复制路径").secondary().on_click(|_, _, cx| {
                        cx.write_clipboard(
                            gpui::ClipboardKind::Standard,
                            ClipboardItem::new_string(PATH.to_string()),
                        );
                    }),
                )),
        )
        .child(
            Button::new("启动基础 Tour")
                .primary()
                .on_click(move |_, _, cx| {
                    Tour::new(vec![
                        TourStep::new("配置文件", "这里显示当前配置文件的路径。").target("path"),
                        TourStep::new("复制路径", "结束引导后，点击这里复制完整路径。")
                            .target("copy")
                            .placement(TourPlacement::Left),
                    ])
                    .anchor(anchor.clone())
                    .previous_text("上一步")
                    .next_text("下一步")
                    .finish_text("完成")
                    .show(cx);
                }),
        )
}
