use liora_components::Paragraph;

pub fn multilingual_sample() -> Paragraph {
    // Current visible text is exported once as a native Label value, even with selectable(false).
    Paragraph::with_text(
        "Latin: Liora 0123 · 中文：字体回退 · 日本語：表示 · 한국어: 글꼴 · Emoji: 😀 🚀 · Combining: e\u{301}",
    )
}

#[cfg(test)]
mod tests {
    use gpui::{Element, IntoElement, RenderOnce, accesskit::Node};

    #[gpui::test]
    fn multilingual_sample_keeps_native_text_when_selection_is_disabled(
        cx: &mut gpui::TestAppContext,
    ) {
        cx.update(liora_components::init_liora);
        cx.add_empty_window().update(|window, cx| {
            let mut rendered = super::multilingual_sample()
                .selectable(false)
                .render(window, cx)
                .into_any_element();
            let element = rendered.downcast_mut::<gpui::Stateful<gpui::Div>>().unwrap();
            assert_eq!(element.a11y_role(), Some(gpui::Role::Label));
            let mut node = Node::new(gpui::Role::Label);
            element.write_a11y_info(&mut node);
            assert_eq!(node.value(), Some("Latin: Liora 0123 · 中文：字体回退 · 日本語：表示 · 한국어: 글꼴 · Emoji: 😀 🚀 · Combining: e\u{301}"));
            assert_eq!(node.label(), None);
        });
    }
}
