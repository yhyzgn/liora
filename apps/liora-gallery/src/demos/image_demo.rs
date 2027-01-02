use super::image_demo_assets::{INVALID_IMAGE, PHOTO, REMOTE_PHOTOS};
use gpui::{AnyView, App, Context, Render, Window, prelude::*};
use liora_components::{
    Button, Card, Image, ImageFit, ImageLoadingStyle, ImageRadius, ImageRoundOptions, Space, Text,
};

use liora_components::layout_helpers::{page, row, section};

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|_| ImageDemo {
        show_loading: true,
        loading_style: ImageLoadingStyle::Spinner,
    })
    .into()
}

struct ImageDemo {
    show_loading: bool,
    loading_style: ImageLoadingStyle,
}

impl Render for ImageDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let local = PHOTO;
        let show_loading = self.show_loading;
        let loading_style = self.loading_style;

        let loading_controls = row(vec![
            Button::new(if show_loading {
                "Loading：已开启"
            } else {
                "Loading：已关闭"
            })
            .id("image-loading-toggle")
            .small()
            .on_click(cx.listener(|this, _, _, cx| {
                this.show_loading = !this.show_loading;
                cx.notify();
            }))
            .into_any_element(),
            Button::new("Spinner")
                .id("image-loading-spinner")
                .small()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.loading_style = ImageLoadingStyle::Spinner;
                    cx.notify();
                }))
                .into_any_element(),
            Button::new("Minimal")
                .id("image-loading-minimal")
                .small()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.loading_style = ImageLoadingStyle::Minimal;
                    cx.notify();
                }))
                .into_any_element(),
            Button::new("Skeleton")
                .id("image-loading-skeleton")
                .small()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.loading_style = ImageLoadingStyle::Skeleton;
                    cx.notify();
                }))
                .into_any_element(),
            Button::new("Pulse")
                .id("image-loading-pulse")
                .small()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.loading_style = ImageLoadingStyle::Pulse;
                    cx.notify();
                }))
                .into_any_element(),
            Text::new(format!(
                "当前：loading={show_loading} · style={loading_style:?}"
            ))
            .sm()
            .into_any_element(),
        ]);

        page(
            "Image 图片",
            "图片容器，支持在线网络图片（连接池复用 + L1 内存 / L2 磁盘持久化缓存）、Loading 开关与多样式配置、多种填充方式、圆角、边框与失败状态。",
            Space::new()
                .vertical()
                .gap_xl()
                .child(section(
                    "在线网络图片与 Loading 配置",
                    "以下 4 张均为真实在线 HTTPS 图片，可开关内置 loading 效果并切换 Spinner / Minimal / Skeleton / Pulse 样式，点击任意图片可直接预览。",
                    Space::new()
                        .vertical()
                        .gap_md()
                        .child(loading_controls)
                        .child(row(REMOTE_PHOTOS
                            .iter()
                            .map(|(label, url)| {
                                labeled_image(
                                    Image::new(*url)
                                        .thumbnail()
                                        .cover()
                                        .loading(show_loading)
                                        .loading_style(loading_style)
                                        .preview(true),
                                    label,
                                )
                            })
                            .collect::<Vec<_>>())),
                ))
                .child(section(
                    "本地内嵌与填充对比",
                    "比较本地内嵌图片的 Cover / Contain 填充方式，点击支持预览。",
                    row(vec![
                        labeled_image(
                            Image::embedded(local).thumbnail().cover().preview(true),
                            "Cover + Preview",
                        ),
                        labeled_image(Image::embedded(local).thumbnail().contain(), "Contain"),
                    ]),
                ))
                .child(section(
                    "填充方式",
                    "对比不同 object-fit 效果。",
                    row([
                        ("Fill", ImageFit::Fill),
                        ("Contain", ImageFit::Contain),
                        ("Cover", ImageFit::Cover),
                        ("ScaleDown", ImageFit::ScaleDown),
                    ]
                    .into_iter()
                    .map(|(label, fit)| {
                        Card::new(
                            Space::new()
                                .vertical()
                                .gap_sm()
                                .child(Image::embedded(local).thumbnail_sm().fit(fit))
                                .child(Text::new(label).nowrap()),
                        )
                        .id(label)
                        .no_shadow()
                    })
                    .collect::<Vec<_>>()),
                ))
                .child(section(
                    "形状与状态",
                    // All crop variants should reuse the same decoded photo.
                    "同一图片的圆形裁剪、圆角边界、描边、阴影，以及空白和失败状态。",
                    row(vec![
                        labeled_image(Image::embedded(local).square_lg().cover().round(), "Circle"),
                        labeled_image(
                            Image::embedded(local)
                                .thumbnail_sm()
                                .cover()
                                .round_options(ImageRoundOptions::without_square_crop()),
                            "Round bounds",
                        ),
                        labeled_image(
                            Image::embedded(local).square_lg().cover().round_sleeve(),
                            "Ring sleeve",
                        ),
                        labeled_image(
                            Image::embedded(local)
                                .thumbnail()
                                .cover()
                                .radius(ImageRadius::Large)
                                .shadow(true),
                            "Large shadow",
                        ),
                        labeled_image(
                            Image::embedded(INVALID_IMAGE)
                                .thumbnail()
                                .alt("加载失败")
                                .fallback(|| Text::new("Image unavailable")),
                            "Fallback",
                        ),
                        labeled_image(Image::empty().thumbnail(), "Empty"),
                    ]),
                )),
        )
    }
}

fn labeled_image(image: Image, label: &'static str) -> impl IntoElement {
    Space::new()
        .vertical()
        .align_center()
        .gap_sm()
        .child(image)
        .child(Text::new(label).nowrap())
}
