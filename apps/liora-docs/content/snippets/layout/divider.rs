//! Divider examples: plain horizontal, labeled, and vertical.

use gpui::IntoElement;
use liora_components::{Divider, Flex, Space, Text};

pub fn divider_examples() -> impl IntoElement {
    Space::new()
        .vertical()
        .gap_sm()
        .child(Text::new("Horizontal (default)"))
        .child(Divider::new())
        .child(Text::new("With label"))
        .child(Divider::new().label("Center Text"))
        .child(Text::new("Vertical parent 60 px"))
        .child(
            Flex::new()
                .row()
                .height_units(60.0)
                .border()
                .border_color(gpui::rgb(0x64748b).into())
                .gap_lg()
                .align_center()
                .child(Text::new("Left 60"))
                .child(Divider::new().vertical())
                .child(Text::new("Right 60")),
        )
        .child(Text::new("Vertical parent 40 px (label ignored)"))
        .child(
            Flex::new()
                .row()
                .height_units(40.0)
                .border()
                .border_color(gpui::rgb(0x64748b).into())
                .gap_lg()
                .align_center()
                .child(Text::new("Left 40"))
                .child(Divider::new().vertical().label("Ignored vertical label"))
                .child(Text::new("Right 40")),
        )
}
