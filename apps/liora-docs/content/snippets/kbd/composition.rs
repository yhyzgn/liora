//! Keep literal key names intact when describing a sequence.
//! The host registers the binding and controls the order of its steps.

use liora_components::{Kbd, Space, Text};

pub fn kbd_composition() -> Space {
    Space::new()
        .wrap()
        .align_center()
        .gap_sm()
        .child(Kbd::new("Esc"))
        .child(Text::new("然后"))
        .child(Kbd::new("Enter"))
}
