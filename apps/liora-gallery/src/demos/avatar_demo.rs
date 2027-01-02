use super::image_demo_assets::{INVALID_IMAGE, LOGO, remote_sample};
use gpui::{AnyView, App, Context, Render, Window, prelude::*};
use liora_components::{Avatar, Space};
use liora_icons_lucide::IconName;

use liora_components::layout_helpers::{page, row, section};

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|_| AvatarDemo).into()
}

struct AvatarDemo;

impl Render for AvatarDemo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (remote, toggle) = remote_sample(window, cx, "avatar-source");
        let sample = if remote {
            Avatar::new().src("https://github.com/zed-industries.png")
        } else {
            Avatar::new().embedded(LOGO)
        }
        .alt("UI");
        page(
            "Avatar 头像",
            "用图标、图片或字符展示用户或事物。",
            Space::new()
                .vertical()
                .gap_lg()
                .child(section(
                    "形状",
                    "头像支持圆形和方形两种形状。",
                    row(vec![
                        Avatar::new().into_any_element(),
                        Avatar::new().square().into_any_element(),
                    ]),
                ))
                .child(section(
                    "尺寸",
                    "提供小号、默认和大号三种尺寸。",
                    row(vec![
                        Avatar::new().small().into_any_element(),
                        Avatar::new().into_any_element(),
                        Avatar::new().large().into_any_element(),
                    ]),
                ))
                .child(section(
                    "展示类型",
                    "展示图标、内嵌图片和加载失败时的备用文字。可手动试用远程图片。",
                    row(vec![
                        Avatar::new().icon(IconName::User).into_any_element(),
                        Avatar::new().icon(IconName::Star).into_any_element(),
                        sample.into_any_element(),
                        Avatar::new()
                            .embedded(INVALID_IMAGE)
                            .alt("AB")
                            .into_any_element(),
                        // Long names fall back to a single complete initial.
                        Avatar::new().alt("张三丰").small().into_any_element(),
                        toggle.into_any_element(),
                    ]),
                )),
        )
    }
}
