//! Keep validation results in the host alongside both retained editors.
//! The last submission stays visible while the user edits the next draft.

use gpui::{Context, Entity, Focusable, Render, Window, div, prelude::*};
use liora_components::{Button, Form, FormItem, Input, Textarea};

pub struct ValidationFormDemo {
    pub title: Entity<Input>,
    pub description: Entity<Textarea>,
    pub attempts: usize,
    pub missing_title: bool,
    pub missing_description: bool,
}

impl ValidationFormDemo {
    pub fn new(cx: &mut Context<Self>) -> Self {
        // The input must not keep its parent alive after the page closes.
        let form = cx.weak_entity();
        Self {
            title: cx.new(|cx| {
                Input::new("", cx)
                    .aria_label("Title")
                    .placeholder("请输入标题")
                    .on_submit(move |_, _, window, cx| {
                        let _ = form.update(cx, |form, cx| form.submit(window, cx));
                    })
            }),
            description: cx.new(|cx| {
                Textarea::new("", cx)
                    .placeholder("请输入说明", cx)
                    .rows(3)
                    .max_length(120)
            }),
            attempts: 0,
            missing_title: false,
            missing_description: false,
        }
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Only a submission reads both fields. Focus follows the visual order.
        self.attempts += 1;
        self.missing_title = self.title.read(cx).value().trim().is_empty();
        self.missing_description = self.description.read(cx).value(cx).trim().is_empty();
        if self.missing_title {
            self.title.focus_handle(cx).focus(window, cx);
        } else if self.missing_description {
            self.description.focus_handle(cx).focus(window, cx);
        }
        cx.notify();
    }
}

impl Render for ValidationFormDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut title = FormItem::new().label("Title").required(true);
        let mut description = FormItem::new().label("Description").required(true);
        if self.missing_title {
            title = title.error("上次提交缺少标题");
        }
        if self.missing_description {
            description = description.error("上次提交缺少说明");
        }
        let result = if self.attempts == 0 {
            "填写两项后提交"
        } else if self.missing_title || self.missing_description {
            "上次校验未通过"
        } else {
            "上次校验通过"
        };
        Form::new()
            .item(title.child(self.title.clone()))
            .item(description.child(self.description.clone()))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_3()
                    .child(
                        Button::new("Submit")
                            .id("validation-submit")
                            .primary()
                            .on_click(cx.listener(|form, _, window, cx| form.submit(window, cx))),
                    )
                    .child(format!("{result} · Checks: {}", self.attempts)),
            )
    }
}
