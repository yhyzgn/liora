use super::image_demo_assets::{LOGO, PHOTO, REMOTE_PHOTO, remote_sample};
use gpui::{AnyView, App, Context, Render, Window, prelude::*};
use liora_components::{Card, Image, Preview, Space, Text};
use liora_core::Config;
use liora_icons::Icon;
use liora_icons_lucide::IconName;

use liora_components::layout_helpers::{page, row, section};

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|_| PreviewDemo).into()
}

struct PreviewDemo;

impl Render for PreviewDemo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let (remote, toggle) = remote_sample(window, cx, "preview-source");
        let (preview, thumbnail) = if remote {
            (Preview::new(REMOTE_PHOTO), Image::new(REMOTE_PHOTO))
        } else {
            (Preview::embedded(LOGO), Image::embedded(LOGO))
        };

        page(
            "Preview 预览",
            "为任意触发内容添加图片预览弹层，Image 的 preview 能力也基于它复用。",
            Space::new()
                .vertical()
                .gap_xl()
                .child(section(
                    "图片触发",
                    // Show how to examine a detail without moving the page behind it.
                    "点击缩略图打开预览，在图片上滚动可围绕指针缩放。",
                    Space::new()
                        .vertical()
                        .gap_md()
                        .child(toggle)
                        .child(row(vec![
                            preview.child(thumbnail.thumbnail().cover().preview(false)),
                            Preview::embedded(PHOTO)
                                .child(Image::embedded(PHOTO).thumbnail().cover().preview(false)),
                        ])),
                ))
                .child(section(
                    "自定义触发器",
                    "Preview 可以包裹卡片、按钮或其他元素。",
                    row(vec![
                        Preview::embedded(PHOTO).child(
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
                                            .child(
                                                Text::new("点击查看大图").bold().selectable(false),
                                            )
                                            .child(
                                                Text::new("Preview 可以包裹卡片、按钮或其他元素。")
                                                    .selectable(false),
                                            ),
                                    ),
                            )
                            .no_shadow(),
                        ),
                    ]),
                ))
                .child(section(
                    "关闭策略",
                    "禁用 Esc 和外部点击关闭。使用右上角关闭按钮，或按 Enter、Space 退出。",
                    row(vec![
                        Preview::embedded(PHOTO)
                            .close_on_escape(false)
                            .close_on_click_outside(false)
                            .hover_effect(false)
                            // Let the preview receive presses over the full label.
                            .child(Text::new("打开预览（ESC / 外部点击不关闭）").selectable(false)),
                    ]),
                )),
        )
    }
}
