//! Preview can wrap any native trigger element.

use gpui::{App, IntoElement};
use liora_components::{Card, Preview, Space, Text};
use liora_core::Config;
use liora_icons::Icon;
use liora_icons_lucide::IconName;

pub fn preview_custom_trigger(cx: &mut App, bytes: &'static [u8]) -> impl IntoElement {
    let theme = cx.global::<Config>().theme.clone();

    Preview::embedded(bytes).child(
        Card::new(
            Space::new()
                .gap_md()
                .child(
                    Icon::new(IconName::Image)
                        .size_lg()
                        .color(theme.primary.base),
                )
                .child(
                    Space::new()
                        .vertical()
                        .gap_xs()
                        .child(Text::new("点击查看大图").bold().selectable(false))
                        .child(
                            Text::new("Preview 可以包裹卡片、按钮或其他元素。").selectable(false),
                        ),
                ),
        )
        .no_shadow(),
    )
}
