use gpui::{App, Window, div, prelude::*, px};
use liora_components::{Input, Label, Space};
use liora_icons_lucide::IconName;

// Keep the fields alive across renders. Labels borrow their focus handles
// and leave keyboard traversal and accessible naming to the actual inputs.
pub fn label_basic(window: &mut Window, cx: &mut App) -> Space {
    let title = window.use_keyed_state("label-title", cx, |_, cx| {
        Input::new("", cx)
            .placeholder("输入项目名称")
            .aria_label("项目名称（必填）")
    });
    let owner = window.use_keyed_state("label-owner", cx, |_, cx| {
        Input::new("Liora", cx).aria_label("所有者").disabled(true)
    });
    Space::new()
        .vertical()
        .align_start()
        .gap_sm()
        .child(
            Label::new("项目名称")
                .icon(IconName::Folder)
                .required(true)
                .for_control(&title, cx),
        )
        .child(div().w_full().max_w(px(320.)).child(title))
        .child(Label::new("所有者").disabled(true).for_control(&owner, cx))
        .child(div().w_full().max_w(px(320.)).child(owner))
}
