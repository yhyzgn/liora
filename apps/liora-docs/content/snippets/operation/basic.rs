use gpui::IntoElement;
use liora_components::{Button, Label, Operation};
use liora_icons_lucide::IconName;

pub fn operation_basic() -> impl IntoElement {
    // A disabled row can name the action without mounting its interactive element.
    Operation::new(
        Label::new("危险操作").icon(IconName::TriangleAlert),
        Button::new("Delete").danger().small(),
    )
    .description("禁用时仅显示动作名称。")
    .danger()
    .disabled(true)
    .disabled_action_label("docs-operation-delete", "Delete")
}
