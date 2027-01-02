//! Avatar content sources and fallback initials.
//! Short labels stay intact, while longer names show their first grapheme.

use liora_components::{Avatar, Space};
use liora_icons_lucide::IconName;

// Pass the same encoded bytes to every avatar that shares this image.
fn avatar_content(bytes: &'static [u8]) -> Space {
    Space::new()
        .wrap()
        .gap_md()
        .child(Avatar::new().icon(IconName::User))
        .child(Avatar::new().icon(IconName::Star))
        .child(Avatar::new().embedded(bytes))
        .child(Avatar::new().alt("张三丰").small())
        .child(Avatar::new().embedded(b"Invalid image data").alt("AB"))
}

fn main() {
    let _ = avatar_content(b"");
}
