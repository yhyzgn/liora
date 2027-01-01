use gpui::{AnyView, App, Context, Entity, Render, Window, prelude::*};
use liora_components::layout_helpers::{page, section, showcase_card, showcase_grid};
use liora_components::{OtpInput, Space, Text};

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|cx: &mut Context<OtpInputDemo>| OtpInputDemo {
        completions: 0,
        login_code: {
            // Count complete edits without retaining or displaying submitted codes.
            let demo = cx.entity().downgrade();
            cx.new(move |cx| {
                OtpInput::new("", cx).on_change(move |code, cx| {
                    if code.chars().count() == 6 {
                        let _ = demo.update(cx, |demo, cx| {
                            demo.completions += 1;
                            cx.notify();
                        });
                    }
                })
            })
        },
        device_code: cx.new(|cx| OtpInput::new("42", cx).length(4, cx).masked(true)),
        success_code: cx.new(|cx| OtpInput::new("934201", cx).success()),
        error_code: cx.new(|cx| OtpInput::new("128", cx).length(4, cx).error()),
        compact_code: cx.new(|cx| {
            OtpInput::new("AB7", cx)
                .length(5, cx)
                .cell_size(gpui::px(32.0))
        }),
    })
    .into()
}

struct OtpInputDemo {
    completions: usize,
    login_code: Entity<OtpInput>,
    device_code: Entity<OtpInput>,
    success_code: Entity<OtpInput>,
    error_code: Entity<OtpInput>,
    compact_code: Entity<OtpInput>,
}

impl Render for OtpInputDemo {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        page(
            "OtpInput 验证码输入",
            "真正可交互的一次性验证码 / PIN 控件：点击格子定位光标，键盘输入、退格和粘贴走 Liora Input 编辑管线。",
            Space::new().vertical().gap_xl().child(section(
                "OtpInput showcase",
                "验证码输入示例统一放入卡片网格，避免不同长度的格子控件散落。",
                showcase_grid(vec![
                    showcase_card(
                        "可输入验证码",
                        "点击任意格子后输入，支持键盘移动、退格和粘贴。",
                        Space::new()
                            .vertical()
                            .gap_sm()
                            .child(self.login_code.clone())
                            .child(
                                Text::new(format!(
                                    "已完成 {} 次，重复粘贴相同验证码不计次。",
                                    self.completions
                                ))
                                .xs(),
                            ),
                    )
                    .into_any_element(),
                    showcase_card(
                        "PIN / Masked",
                        "masked(true) 用于 PIN、设备配对码等需要隐藏具体字符的场景。",
                        self.device_code.clone(),
                    )
                    .into_any_element(),
                    showcase_card(
                        "状态",
                        "success / error / warning 用于校验结果、重试和业务反馈。",
                        Space::new()
                            .vertical()
                            .gap_md()
                            .child(self.success_code.clone())
                            .child(self.error_code.clone()),
                    )
                    .into_any_element(),
                    showcase_card(
                        "长度和尺寸",
                        "长度可在 1-12 间配置，cell_size/gap 用于紧凑布局。",
                        self.compact_code.clone(),
                    )
                    .into_any_element(),
                ]),
            )),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{ClipboardItem, Focusable, TestAppContext, VisualTestContext};

    struct Surface(Entity<OtpInputDemo>);

    impl Render for Surface {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            self.0.clone()
        }
    }

    #[test]
    fn actual_otp_factory_blocks_masked_copy_and_allows_unmasked_copy() {
        let mut app = TestAppContext::single();
        app.update(liora_components::init_liora);
        let demo = app.update(|cx| render(cx).downcast::<OtpInputDemo>().unwrap());
        let handle = app.add_window(|_, _| Surface(demo.clone()));
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        for masked in [false, true] {
            let input = window.update(|_, cx| {
                let demo = demo.read(cx);
                if masked {
                    demo.device_code.clone()
                } else {
                    demo.error_code.clone()
                }
            });
            window.update(|window, cx| {
                window.focus(&input.focus_handle(cx), cx);
                window.draw(cx);
                cx.write_clipboard(
                    gpui::ClipboardKind::Standard,
                    ClipboardItem::new_string("sentinel".into()),
                );
            });
            window.simulate_keystrokes("ctrl-a");
            window.simulate_keystrokes("ctrl-c");
            window.update(|_, cx| {
                let value = if masked { "42" } else { "128" };
                assert_eq!(input.read(cx).value(cx).as_ref(), value);
                assert_eq!(input.read(cx).selected_range(cx), 0..value.len());
                assert_eq!(
                    cx.read_clipboard(gpui::ClipboardKind::Standard)
                        .and_then(|item| item.text())
                        .as_deref(),
                    Some(if masked { "sentinel" } else { value })
                );
            });
        }
        app.quit();
    }
}
