//! Equal-label Kbd size examples

use gpui::IntoElement;
use liora_components::{Kbd, Space, Text};

pub fn kbd_sizes() -> impl IntoElement {
    Space::new()
        .wrap()
        .gap_md()
        .child(
            Space::new()
                .vertical()
                .align_start()
                .gap_xs()
                .child(Text::new("Small"))
                .child(Kbd::new("Ctrl").small()),
        )
        .child(
            Space::new()
                .vertical()
                .align_start()
                .gap_xs()
                .child(Text::new("Medium"))
                .child(Kbd::new("Ctrl")),
        )
        .child(
            Space::new()
                .vertical()
                .align_start()
                .gap_xs()
                .child(Text::new("Large"))
                .child(Kbd::new("Ctrl").large()),
        )
}
