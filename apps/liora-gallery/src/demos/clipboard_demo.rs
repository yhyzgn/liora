use gpui::{AnyView, App, Context, Entity, Render, Window, prelude::*};
use liora_components::layout_helpers::{page, section};
use liora_components::{Button, Card, CopyButton, Input, Space, Text, write_text_to_clipboard};

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|cx| ClipboardDemo {
        source: cx.new(|cx| Input::new("Liora 原生剪贴板 🦀", cx).clearable(true)),
        quick_copy: cx.new(|cx| CopyButton::new("clipboard-quick-copy", "Liora 原生剪贴板 🦀", cx)),
        feedback: "编辑文本后复制，再读取系统剪贴板验证。".into(),
        read_back: None,
    })
    .into()
}

struct ClipboardDemo {
    source: Entity<Input>,
    quick_copy: Entity<CopyButton>,
    feedback: String,
    read_back: Option<String>,
}

impl Render for ClipboardDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        page(
            "Clipboard 剪贴板辅助",
            "原生文本剪贴板 helper，供复制按钮、代码块和菜单动作复用。",
            section(
                "复制与读取",
                "复制会替换系统剪贴板内容；也可以先在其他应用复制文字，再点击读取。",
                Card::new(
                    Space::new()
                        .vertical()
                        .gap_md()
                        .child(Text::new("待复制文本").bold())
                        .child(self.source.clone())
                        .child(Text::new("固定文本快捷复制（Liora 原生剪贴板 🦀）"))
                        .child(self.quick_copy.clone())
                        .child(
                            Space::new()
                                .wrap()
                                .gap_sm()
                                .child(Button::new("复制到系统剪贴板").primary().on_click(
                                    cx.listener(|this, _, _, cx| {
                                        let text = this.source.read(cx).value().to_string();
                                        write_text_to_clipboard(cx, text);
                                        this.feedback =
                                            "已发送复制请求，点击读取验证实际内容。".into();
                                        this.read_back = None;
                                        cx.notify();
                                    }),
                                ))
                                .child(Button::new("读取 / 粘贴剪贴板").on_click(cx.listener(
                                    |this, _, _, cx| {
                                        this.read_back = cx
                                            .read_clipboard(gpui::ClipboardKind::Standard)
                                            .and_then(|item| item.text());
                                        this.feedback = match &this.read_back {
                                            Some(_) => "已读取系统剪贴板中的文本。",
                                            None => "剪贴板为空或不包含可读取的文本。",
                                        }
                                        .into();
                                        cx.notify();
                                    },
                                ))),
                        )
                        .child(Text::new(self.feedback.clone()).wrap())
                        .child(Text::new("最近一次读取结果（不会自动刷新）").bold())
                        .child(
                            Text::new(
                                self.read_back
                                    .clone()
                                    .unwrap_or_else(|| "尚无文本读取结果".into()),
                            )
                            .wrap(),
                        ),
                ),
            ),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::Focusable;
    use gpui::Platform as _;

    struct ClipboardHost(Entity<ClipboardDemo>);
    impl Render for ClipboardHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            liora_components::AppWindowFrame::new("Clipboard test", self.0.clone())
        }
    }

    #[gpui::test]
    fn shared_clipboard_factory_preserves_fixed_copy_and_helper_readback(
        app: &mut gpui::TestAppContext,
    ) {
        app.update(liora_components::init_liora);
        let demo = app.update(|cx| render(cx).downcast::<ClipboardDemo>().ok().unwrap());
        let copy = demo.read_with(app, |demo, _| demo.quick_copy.clone());
        let retained = copy.entity_id();
        let handle = app.add_window(|_, _| ClipboardHost(demo.clone()));
        let mut window = gpui::VisualTestContext::from_window(handle.into(), app);
        window.update(|window, cx| {
            let source = demo.read(cx).source.clone();
            source.update(cx, |input, cx| input.set_value("edited helper text", cx));
            window.focus(&copy.focus_handle(cx), cx);
            window.draw(cx);
        });
        for (next, expected) in [
            (false, "Liora 原生剪贴板 🦀"),
            (true, "edited helper text"),
            (true, "sentinel"),
        ] {
            if next {
                window.simulate_keystrokes("tab");
            }
            window.update(|window, cx| window.draw(cx));
            app.platform().write_clipboard(
                gpui::ClipboardKind::Standard,
                gpui::ClipboardItem::new_string("sentinel".into()),
            );
            window.simulate_event(gpui::KeyDownEvent {
                keystroke: gpui::Keystroke::parse("space").unwrap(),
                is_held: false,
                prefer_character_input: false,
            });
            assert_eq!(
                app.platform()
                    .read_clipboard(gpui::ClipboardKind::Standard)
                    .and_then(|item| item.text())
                    .as_deref(),
                Some("sentinel")
            );
            window.update(|window, cx| {
                window.dispatch_event(
                    gpui::PlatformInput::KeyUp(gpui::KeyUpEvent {
                        keystroke: gpui::Keystroke::parse("space").unwrap(),
                    }),
                    cx,
                );
                window.draw(cx);
            });
            assert_eq!(
                app.platform()
                    .read_clipboard(gpui::ClipboardKind::Standard)
                    .and_then(|item| item.text())
                    .as_deref(),
                Some(expected)
            );
        }
        assert_eq!(
            demo.read_with(app, |demo, _| demo.read_back.clone())
                .as_deref(),
            Some("sentinel")
        );
        demo.update(app, |_, cx| cx.notify());
        window.update(|window, cx| window.draw(cx));
        assert_eq!(
            demo.read_with(app, |demo, _| demo.quick_copy.entity_id()),
            retained
        );
        app.quit();
    }
}
