use super::*;
use crate::{Paragraph, Text, Title};
use gpui::{RenderOnce, Stateful, accesskit::Node};

fn exported(element: &impl Element) -> (ElementId, Node) {
    let role = element.a11y_role().expect("text must have a native role");
    let mut node = Node::new(role);
    element.write_a11y_info(&mut node);
    (
        element.id().expect("text must have stable native identity"),
        node,
    )
}

fn heading(level: u8, content: impl Into<liora_core::LocalizedText>) -> Title {
    let title = Title::new(content);
    match level {
        1 => title.h1(),
        2 => title.h2(),
        3 => title.h3(),
        4 => title.h4(),
        5 => title.h5(),
        6 => title.h6(),
        _ => unreachable!(),
    }
}

type Receipt = Rc<RefCell<Option<(ElementId, Node, gpui::EntityId)>>>;

struct NativeText {
    paragraph: bool,
    level: Option<u8>,
    content: SharedString,
    receipt: Receipt,
}

impl Render for NativeText {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let scope = self
            .level
            .map(|_| SelectableText::selection_scope("native-document", window, cx));
        let rendered = if let Some(level) = self.level {
            heading(level, self.content.clone())
                .id("native-content")
                .in_selection_scope(scope.clone(), 0, "\n\n".into())
                .render(window, cx)
                .into_any_element()
        } else if self.paragraph {
            Paragraph::with_text(self.content.clone())
                .id("native-content")
                .render(window, cx)
                .into_any_element()
        } else {
            Text::new(self.content.clone())
                .id("native-content")
                .render(window, cx)
                .into_any_element()
        };
        let state: Entity<SelectableTextState> =
            window.use_keyed_state("native-content", cx, |_, _| {
                panic!("the actual component must already have created its retained editor")
            });
        let (id, node) = state.update(cx, |state, cx| {
            assert_eq!(state.scope.as_ref().map(|(scope, _)| scope), scope.as_ref());
            exported(&state.render(window, cx).into_element())
        });
        let painter = SelectableTextElement {
            id: "native-glyphs".into(),
            input: state.clone(),
            layout_caches: state.read(cx).layout_caches.clone(),
        };
        assert_eq!(
            painter.a11y_role(),
            None,
            "glyphs must not export duplicate text"
        );
        self.receipt.replace(Some((id, node, state.entity_id())));
        rendered
    }
}

#[gpui::test]
fn native_text_exports_current_content_once_with_stable_identity(cx: &mut gpui::TestAppContext) {
    cx.update(crate::init_liora);
    for paragraph in [false, true] {
        let receipt = Rc::new(RefCell::new(None));
        let (root, window) = cx.add_window_view(|_, _| NativeText {
            paragraph,
            level: None,
            content: "Initial".into(),
            receipt: receipt.clone(),
        });
        let mut identity = None;
        let mut owner = None;
        for content in ["Latin 中 😀 e\u{301}", "Current value 日本語", ""] {
            root.update(window, |surface, cx| {
                surface.content = content.into();
                cx.notify();
            });
            window.update(|window, cx| {
                window.draw(cx).clear(cx);
                // TestWindow cannot activate AT; these are exact native Element hooks,
                // not an active-tree node-count or platform speech assertion.
                assert!(!window.is_a11y_active());
                assert!(window.debug_a11y_tree_json().is_none());
            });
            let receipt = receipt.borrow();
            let (id, node, state) = receipt.as_ref().unwrap();
            assert_eq!(identity.get_or_insert(id.clone()), id);
            assert_eq!(owner.get_or_insert(*state), state);
            assert_eq!(node.role(), gpui::Role::Label);
            assert_eq!(node.value(), Some(content));
            assert_eq!(node.label(), None, "Label names come from their value");
            assert_eq!(node.level(), None);
        }
    }
}

#[gpui::test]
fn native_title_exports_levels_and_current_names_without_replacing_selection_owner(
    cx: &mut gpui::TestAppContext,
) {
    cx.update(crate::init_liora);
    let receipt = Rc::new(RefCell::new(None));
    let (root, window) = cx.add_window_view(|_, _| NativeText {
        paragraph: false,
        level: Some(1),
        content: "Initial".into(),
        receipt: receipt.clone(),
    });
    let mut identity = None;
    let mut owner = None;
    for level in 1..=6 {
        let content = format!("Heading {level} 中");
        root.update(window, |surface, cx| {
            surface.content = content.clone().into();
            surface.level = Some(level);
            cx.notify();
        });
        window.update(|window, cx| {
            window.draw(cx).clear(cx);
        });
        let receipt = receipt.borrow();
        let (id, node, state) = receipt.as_ref().unwrap();
        assert_eq!(identity.get_or_insert(id.clone()), id);
        assert_eq!(owner.get_or_insert(*state), state);
        assert_eq!(node.role(), gpui::Role::Heading);
        assert_eq!(node.label(), Some(content.as_str()));
        assert_eq!(node.level(), Some(level as usize));
        assert_eq!(node.value(), None);
    }
    root.update(window, |surface, cx| {
        surface.content = "Now ordinary".into();
        surface.level = None;
        cx.notify();
    });
    window.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    let receipt = receipt.borrow();
    let (id, node, state) = receipt.as_ref().unwrap();
    assert_eq!(Some(id), identity.as_ref());
    assert_eq!(Some(state), owner.as_ref());
    assert_eq!(node.role(), gpui::Role::Label);
    assert_eq!(node.value(), Some("Now ordinary"));
    assert_eq!(node.level(), None);
    assert_eq!(node.label(), None);
}

#[gpui::test]
fn nonselectable_native_text_preserves_content_and_heading_semantics(
    cx: &mut gpui::TestAppContext,
) {
    cx.update(crate::init_liora);
    cx.add_empty_window().update(|window, cx| {
        for content in ["Original 中 😀", "Updated e\u{301}", ""] {
            let glyphs: SharedString = content.into();
            assert_eq!(glyphs.id(), None);
            assert_eq!(glyphs.a11y_role(), None);
            let styled = gpui::StyledText::new(glyphs.clone());
            assert_eq!(styled.id(), None);
            assert_eq!(styled.a11y_role(), None);
            for (id, mut rendered) in [
                (
                    "plain-text",
                    Text::new(content)
                        .id("plain-text")
                        .selectable(false)
                        .render(window, cx)
                        .into_any_element(),
                ),
                (
                    "plain-paragraph",
                    Paragraph::with_text(content)
                        .id("plain-paragraph")
                        .selectable(false)
                        .render(window, cx)
                        .into_any_element(),
                ),
            ] {
                let (native_id, node) =
                    exported(rendered.downcast_mut::<Stateful<gpui::Div>>().unwrap());
                assert_eq!(native_id, ElementId::from(SharedString::from(id)));
                assert_eq!(node.role(), gpui::Role::Label);
                assert_eq!(node.value(), Some(content));
                assert_eq!(node.label(), None);
            }
            for level in 1..=6 {
                let mut rendered = heading(level, content)
                    .id("plain-title")
                    .selectable(false)
                    .render(window, cx)
                    .into_any_element();
                let (id, node) = exported(rendered.downcast_mut::<Stateful<gpui::Div>>().unwrap());
                assert_eq!(id, ElementId::from("plain-title"));
                assert_eq!(node.role(), gpui::Role::Heading);
                assert_eq!(node.label(), Some(content));
                assert_eq!(node.level(), Some(level as usize));
                assert_eq!(node.value(), None);
            }
        }
    });
}

#[gpui::test]
fn static_labels_keep_native_identity_across_content_changes(cx: &mut gpui::TestAppContext) {
    cx.update(crate::init_liora);
    cx.add_empty_window().update(|window, cx| {
        let mut identities = None;
        for content in ["60 fps", "120 fps"] {
            // A static label renders a plain div, without creating a selectable view.
            let mut body = Text::label(content).render(window, cx).into_any_element();
            let mut title = Title::label(content)
                .h3()
                .render(window, cx)
                .into_any_element();
            let (body_id, label) = exported(body.downcast_mut::<Stateful<gpui::Div>>().unwrap());
            let (title_id, heading) =
                exported(title.downcast_mut::<Stateful<gpui::Div>>().unwrap());
            assert!(matches!(body_id, ElementId::CodeLocation(_)));
            assert!(matches!(title_id, ElementId::CodeLocation(_)));
            assert_ne!(body_id, title_id);
            let ids = (body_id, title_id);
            assert_eq!(identities.get_or_insert(ids.clone()), &ids);
            assert_eq!(label.role(), gpui::Role::Label);
            assert_eq!(label.value(), Some(content));
            assert_eq!(heading.role(), gpui::Role::Heading);
            assert_eq!(heading.label(), Some(content));
            assert_eq!(heading.level(), Some(3));
        }
    });
}
