use gpui::{
    App, AppContext, Context, Entity, IntoElement, Render, SharedString, Window, div, prelude::*,
    px,
};
use liora_components::layout_helpers::{page, section};
use liora_components::{EmojiPicker, Image, ImageFit, Space, StickerSource, Text};

pub fn render(cx: &mut App) -> Entity<EmojiPickerDemo> {
    cx.new(EmojiPickerDemo::new)
}

#[derive(Clone)]
enum SelectedAsset {
    Emoji(&'static [u8]),
    Sticker(StickerSource),
}

pub struct EmojiPickerDemo {
    picker: Entity<EmojiPicker>,
    chosen_label: SharedString,
    chosen_asset: Option<SelectedAsset>,
}

impl EmojiPickerDemo {
    fn new(cx: &mut Context<Self>) -> Self {
        let demo_emoji = cx.weak_entity();
        let demo_sticker = cx.weak_entity();
        let picker = cx.new(|cx| {
            EmojiPicker::new(cx)
                .id("gallery-emoji-picker")
                .on_select(move |item, _window, cx| {
                    let text = format!("已选择表情：{} (:{}:)", item.glyph, item.name);
                    let bytes = item.icon_bytes;
                    if let Some(demo) = demo_emoji.upgrade() {
                        demo.update(cx, |this, cx| {
                            this.chosen_label = text.into();
                            this.chosen_asset = Some(SelectedAsset::Emoji(bytes));
                            cx.notify();
                        });
                    }
                })
                .on_select_sticker(move |sticker, _window, cx| {
                    let text = format!("已选择贴纸：{} (#{})", sticker.name, sticker.id);
                    let source = sticker.source.clone();
                    if let Some(demo) = demo_sticker.upgrade() {
                        demo.update(cx, |this, cx| {
                            this.chosen_label = text.into();
                            this.chosen_asset = Some(SelectedAsset::Sticker(source));
                            cx.notify();
                        });
                    }
                })
        });
        Self {
            picker,
            chosen_label: "点击任意全彩表情或切换到「贴纸 Stickers」标签发送立体贴纸".into(),
            chosen_asset: None,
        }
    }
}

impl Render for EmojiPickerDemo {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let preview_row = div()
            .flex()
            .flex_row()
            .items_center()
            .gap_2()
            .when_some(self.chosen_asset.clone(), |s, asset| match asset {
                SelectedAsset::Emoji(bytes) => s.child(
                    Image::embedded(bytes)
                        .width(px(28.0))
                        .height(px(28.0))
                        .fit(ImageFit::Contain)
                        .bordered(false),
                ),
                SelectedAsset::Sticker(StickerSource::Embedded(bytes)) => s.child(
                    Image::embedded(bytes)
                        .width(px(44.0))
                        .height(px(44.0))
                        .fit(ImageFit::Contain)
                        .bordered(false),
                ),
                SelectedAsset::Sticker(StickerSource::Url(url)) => s.child(
                    Image::new(url)
                        .width(px(44.0))
                        .height(px(44.0))
                        .fit(ImageFit::Contain)
                        .bordered(false),
                ),
            })
            .child(Text::new(self.chosen_label.clone()).sm());

        page(
            "EmojiPicker 表情与贴纸选择器",
            "内置 48 枚全彩 RGBA 立体表情与 16 枚飞书风格职场高频 die-cut 贴纸包（不依赖系统 Emoji 字体），支持中英文即时检索与自定义贴纸扩展。",
            Space::new().vertical().gap_lg().child(section(
                "基础用法",
                "顶部可在「表情 Emoji」与「贴纸 Stickers」之间切换，支持分类浏览、实时搜索与悬停预览。",
                Space::new()
                    .vertical()
                    .gap_sm()
                    .child(preview_row)
                    .child(self.picker.clone()),
            )),
        )
    }
}
