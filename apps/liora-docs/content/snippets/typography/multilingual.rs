use liora_components::Paragraph;

pub fn multilingual_sample() -> Paragraph {
    Paragraph::with_text(
        "Latin: Liora 0123 · 中文：字体回退 · 日本語：表示 · 한국어: 글꼴 · Emoji: 😀 🚀 · Combining: e\u{301}",
    )
}
