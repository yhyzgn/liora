use gpui::{AnyView, App, Context, Render, Window, div, prelude::*, px};
use liora_components::layout_helpers::{page, row_md, section};
use liora_components::{Button, Kbd, Space};

// Use the same bindings, size presets and key sequence as the live Docs examples.
#[path = "../../../liora-docs/content/snippets/kbd/basic.rs"]
mod basic;
#[path = "../../../liora-docs/content/snippets/kbd/composition.rs"]
mod composition;
#[path = "../../../liora-docs/content/snippets/kbd/sizes.rs"]
mod sizes;

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|_| KbdDemo { narrow: false }).into()
}

struct KbdDemo {
    narrow: bool,
}

impl Render for KbdDemo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let shortcuts = basic::kbd_basic(window, cx);
        let theme = &cx.global::<liora_core::Config>().theme;
        page(
            "Kbd 快捷键",
            "键帽只显示提示，快捷键由应用注册。",
            Space::new()
                .vertical()
                .gap_xl()
                .child(section(
                    "当前平台",
                    "切换宽度，检查长组合键的换行与恢复。",
                    Space::new()
                        .vertical()
                        .align_start()
                        .gap_md()
                        .child(
                            Button::new(if self.narrow {
                                "恢复宽度"
                            } else {
                                "缩到 115 px"
                            })
                            .id("kbd-width")
                            .on_click(cx.listener(
                                |this, _, _, cx| {
                                    this.narrow = !this.narrow;
                                    cx.notify();
                                },
                            )),
                        )
                        .child(
                            div()
                                .w_full()
                                .when(self.narrow, |panel| panel.w(px(115.)))
                                .child(shortcuts),
                        ),
                ))
                .child(section("尺寸", "同一按键的三种尺寸。", sizes::kbd_sizes()))
                .child(section(
                    "语义颜色",
                    "用文字和配色区分取消与确认。",
                    row_md(vec![
                        Kbd::new("Esc").color(theme.danger.base).into_any_element(),
                        Kbd::new("Enter")
                            .bg(theme.neutral.hover)
                            .color(theme.success.base)
                            .into_any_element(),
                    ]),
                ))
                .child(section(
                    "按键顺序",
                    "用独立键帽表示先后按下的键。",
                    composition::kbd_composition(),
                )),
        )
    }
}
