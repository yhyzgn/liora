use super::image_demo_assets::{INVALID_IMAGE, LOGO, PHOTO, REMOTE_PHOTO, remote_sample};
use gpui::{AnyView, App, Context, Render, Window, prelude::*};
use liora_components::{Card, Image, ImageFit, ImageRadius, ImageRoundOptions, Space, Text};

use liora_components::layout_helpers::{page, row, section};

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|_| ImageDemo).into()
}

struct ImageDemo;

impl Render for ImageDemo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (remote, toggle) = remote_sample(window, cx, "image-source");
        let sample = if remote {
            Image::new(REMOTE_PHOTO)
        } else {
            Image::embedded(LOGO)
        };
        let local = PHOTO;

        page(
            "Image 图片",
            "图片容器，支持不同填充方式、圆角、边框、占位与加载失败状态。",
            Space::new()
                .vertical()
                .gap_xl()
                .child(section(
                    "基础用法",
                    "比较内嵌图片的填充方式，可手动试用远程来源。",
                    Space::new()
                        .vertical()
                        .gap_md()
                        .child(toggle)
                        .child(row(vec![
                            sample.thumbnail().cover().preview(true),
                            Image::embedded(local).thumbnail().cover().preview(true),
                            Image::embedded(local).thumbnail().contain(),
                        ])),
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
                    "同一图片的圆形裁剪、圆角与描边，以及空白和失败状态。",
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
