use super::image_demo_assets::{PHOTO, REMOTE_PHOTOS};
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
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();

        page(
            "Preview 预览",
            "为任意触发内容添加图片预览弹层，支持在线高清图 0 ms 缓存秒开、围绕指针滚轮缩放与底部 Liquid Glass 悬浮 HUD 控制栏。",
            Space::new()
                .vertical()
                .gap_xl()
                .child(section(
                    "在线高清图片预览",
                    // Show how to examine a detail without moving the page behind it.
                    "点击任意在线缩略图打开大图预览，在图片上滚动可围绕指针缩放，底部 HUD 支持缩放、1:1 复位与分辨率查看。",
                    row(REMOTE_PHOTOS
                        .iter()
                        .map(|(label, url)| {
                            Space::new()
                                .vertical()
                                .align_center()
                                .gap_sm()
                                .child(
                                    Preview::new(*url).child(
                                        Image::new(*url).thumbnail().cover().preview(false),
                                    ),
                                )
                                .child(Text::new(*label).nowrap())
                        })
                        .collect::<Vec<_>>()),
                ))
                .child(section(
                    "自定义触发器",
                    "Preview 可以包裹卡片、按钮或其他元素，同时支持在线 URL 与本地内嵌资源。",
                    row(vec![
                        Preview::new(REMOTE_PHOTOS[0].1).child(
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
                                                Text::new("点击查看在线高清大图")
                                                    .bold()
                                                    .selectable(false),
                                            )
                                            .child(
                                                Text::new("Preview 可以包裹卡片、按钮或其他元素。")
                                                    .selectable(false),
                                            ),
                                    ),
                            )
                            .no_shadow(),
                        ),
                        Preview::embedded(PHOTO)
                            .child(Image::embedded(PHOTO).thumbnail().cover().preview(false)),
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
