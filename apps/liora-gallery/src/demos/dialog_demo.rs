use gpui::{AnyView, App, Context, Render, Window, prelude::*};
use liora_components::{Button, Dialog, Row, RowJustify, Space, Text};

use liora_components::layout_helpers::{page, section};

#[path = "../../../liora-docs/content/snippets/dialog/nested.rs"]
mod nested;

pub fn render(cx: &mut App) -> AnyView {
    let nested = nested::render(cx);
    cx.new(|_| DialogDemo {
        nested: nested.into(),
    })
    .into()
}

pub(super) fn render_nested(cx: &mut App) -> AnyView {
    nested::render(cx).into()
}

struct DialogDemo {
    nested: AnyView,
}

impl Render for DialogDemo {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        page(
            "Dialog 对话框",
            "模态对话框用于展示重要信息或承载需要确认的操作。",
            Space::new()
                .vertical()
                .gap_lg()
                .child(section(
                    "Basic 基础用法",
                    "保留当前页面状态时展示重要信息。",
                    Space::new()
                        .gap_lg()
                        .wrap()
                        .child(Button::new("Open Dialog").primary().on_click(|_, _, cx| {
                            Dialog::new()
                                .title("Tips")
                                .content(|_, _| {
                                    nested::dialog_body("This is a message from the dialog.")
                                })
                                .show(cx);
                        }))
                        .child(Button::new("Manual Close Only").warning().on_click(|_, _, cx| {
                            Dialog::new()
                                .title("Manual close dialog")
                                .close_on_click_outside(false)
                                .close_on_escape(false)
                                .content(|_, _| {
                                    Space::new()
                                        .vertical()
                                        .gap_lg()
                                        .child(Text::new("遮罩和 ESC 不会关闭；标题关闭按钮或业务按钮仍可关闭。"))
                                        .child(
                                            Row::new().justify(RowJustify::End).child(
                                                Button::new("I understand")
                                                    .primary()
                                                    .on_click(|_, _, cx| Dialog::close(cx)),
                                            ),
                                        )
                                })
                                .show(cx);
                        })),
                ))
                .child(section(
                    "Content 内容",
                    "内容区域可放置任意组件。",
                    Space::new().gap_lg().wrap().child(Button::new("Form-like Content").on_click(
                        |_, _, cx| {
                            Dialog::new()
                                .title("Edit profile")
                                .content(|_, _| {
                                    Space::new()
                                        .vertical()
                                        .gap_md()
                                        .child(Text::new("Name: Liora User"))
                                        .child(Text::new("Role: Designer"))
                                        .child(
                                            Row::new()
                                                .justify(RowJustify::End)
                                                .child(Button::new("Cancel").on_click(|_, _, cx| {
                                                    Dialog::close(cx)
                                                }))
                                                .child(Button::new("Save").primary().on_click(
                                                    |_, _, cx| Dialog::close(cx),
                                                )),
                                        )
                                })
                                .show(cx);
                        },
                    )),
                ))
                .child(self.nested.clone().into_any_element()),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Modifiers, TestAppContext, VisualTestContext, px, size};

    struct DemoSurface(AnyView);

    impl Render for DemoSurface {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            liora_core::render_active_modal_in_window(window, cx);
            gpui::div()
                .relative()
                .size_full()
                .child(self.0.clone())
                .child(liora_components::PortalLayer)
        }
    }

    fn draw(window: &mut VisualTestContext) {
        window.update(|window, cx| window.draw(cx).clear(cx));
    }

    fn click(window: &mut VisualTestContext, selector: &'static str) {
        let bounds = window
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("missing {selector}"));
        window.simulate_click(bounds.center(), Modifiers::none());
        draw(window);
    }

    #[test]
    fn dialog_nested_dispatch_retains_counter_after_escape_close() {
        let mut app = TestAppContext::single();
        app.update(liora_components::init_liora);
        let demo = app.update(|cx| {
            crate::demos::render_doc_demo("DialogNested", cx).expect("DialogNested renderer")
        });
        let handle = app.open_window(size(px(640.0), px(480.0)), move |_, _| DemoSurface(demo));
        let mut window = VisualTestContext::from_window(handle.into(), &app);

        draw(&mut window);
        click(&mut window, "dialog-nested-open-parent");
        click(&mut window, "dialog-nested-open-child");
        window.simulate_keystrokes("escape");
        draw(&mut window);
        assert!(window.debug_bounds("dialog-nested-counter-1").is_some());

        draw(&mut window);
        assert!(window.debug_bounds("dialog-nested-counter-1").is_some());
        window.simulate_keystrokes("escape");
        draw(&mut window);
        app.quit();
    }
}
