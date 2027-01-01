//! Match the combining accent, the emoji joiner and both Chinese characters.
//! The original scalar indices remain valid even after a multi-scalar match.

use liora_components::HighlightedText;

pub fn highlighted_text_basic() -> HighlightedText {
    HighlightedText::new("Cafe\u{301} · 👩🏽‍💻 · 搜索 Liora")
        .indices([16, 4, 10, 15, 4, 99])
        .accent()
}
