//! Toolbar desktop action bar example.

use gpui::IntoElement;
use liora_components::{Toolbar, ToolbarButton};
use liora_icons_lucide::IconName;

pub fn toolbar_basic() -> impl IntoElement {
    Toolbar::new()
        .id("docs-toolbar-basic")
        .glass(true)
        .button(
            ToolbarButton::new("docs-tb-bold")
                .icon(IconName::Bold)
                .active(true),
        )
        .button(ToolbarButton::new("docs-tb-italic").icon(IconName::Italic))
        .separator()
        .button(
            ToolbarButton::new("docs-tb-save")
                .icon(IconName::Save)
                .label("Save"),
        )
        .spacer()
        .button(ToolbarButton::new("docs-tb-settings").icon(IconName::Settings))
}
