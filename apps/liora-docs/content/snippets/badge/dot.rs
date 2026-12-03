//! Dot badges.

use liora_components::{Avatar, Badge, Space, Text};

pub fn badge_dot() -> Space {
    Space::new()
        .wrap()
        .gap_lg()
        .child(
            Badge::new(Text::new("Query"))
                .id("badge-query-dot")
                .is_dot(true)
                .aria_label("Query has updates"),
        )
        .child(
            Badge::new(Avatar::new())
                .id("badge-profile-dot")
                .is_dot(true)
                .aria_label("Profile has notifications"),
        )
}
