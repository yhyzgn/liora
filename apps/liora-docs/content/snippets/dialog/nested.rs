use gpui::{App, Context, Entity, Render, Window, prelude::*};
use liora_components::layout_helpers::section;
use liora_components::{Button, Dialog, Row, RowJustify, Space, Text};

pub(super) fn render(cx: &mut App) -> Entity<NestedDialogDemo> {
    cx.new(|_| NestedDialogDemo { child_closes: 0 })
}

pub(super) struct NestedDialogDemo {
    pub(super) child_closes: usize,
}

impl Render for NestedDialogDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let owner = cx.weak_entity();
        let child_closes = self.child_closes;
        let counter = Text::new(format!("Child built-in closes: {child_closes}"));
        #[cfg(test)]
        let counter = gpui::div()
            .debug_selector(move || format!("dialog-nested-counter-{child_closes}"))
            .child(counter);

        // Window-scoped opening lets Escape return to the exact parent trigger.
        let open_parent = Button::new("Open Parent Dialog").on_click(move |_, window, cx| {
            let owner = owner.clone();
            Dialog::new()
                .title("Parent dialog")
                .content(move |_, cx| {
                    let child_owner = owner.clone();
                    Space::new()
                        .vertical()
                        .gap_lg()
                        .when_some(owner.upgrade(), |s, owner| {
                            s.child(Text::new(format!(
                                "Child built-in closes: {}",
                                owner.read(cx).child_closes
                            )))
                        })
                        .child({
                            let open_child = Button::new("Open Child Dialog").on_click(
                                move |_, window, cx| {
                                    Dialog::new()
                                        .title("Child dialog")
                                        .close_on_click_outside(false)
                                        .on_close({
                                            let owner = child_owner.clone();
                                            move |_, cx| {
                                                let _ = owner.update(cx, |this, cx| {
                                                    this.child_closes += 1;
                                                    cx.notify();
                                                });
                                            }
                                        })
                                        .content(|_, _| {
                                            dialog_body("Outside clicks preserve both dialogs; business Close preserves the callback count.")
                                        })
                                        .show_in_window(window, cx);
                                },
                            );
                            #[cfg(test)]
                            let open_child = gpui::div()
                                .debug_selector(|| "dialog-nested-open-child".into())
                                .child(open_child);
                            open_child
                        })
                })
                .show_in_window(window, cx);
        });
        #[cfg(test)]
        let open_parent = gpui::div()
            .debug_selector(|| "dialog-nested-open-parent".into())
            .child(open_parent);

        section(
            "Nested 嵌套对话框",
            "用 Tab 或 Shift+Tab 在顶层循环，Esc 逐层返回。子对话框禁用遮罩关闭，业务 Close 不增加次数。",
            Space::new()
                .vertical()
                .gap_lg()
                .child(counter)
                .child(open_parent),
        )
    }
}

pub(super) fn dialog_body(message: &'static str) -> impl IntoElement {
    Space::new()
        .vertical()
        .gap_lg()
        .child(Text::new(message))
        .child(
            Row::new().justify(RowJustify::End).child(
                Button::new("Close")
                    .primary()
                    .on_click(|_, _, cx| Dialog::close(cx)),
            ),
        )
}
