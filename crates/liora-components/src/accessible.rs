//! Accessibility helpers for Liora components.
//!
//! This module provides lightweight wrappers that attach stable accessibility
//! metadata to existing Liora elements without coupling application code to GPUI
//! internals.

use gpui::{App, IntoElement, ParentElement, RenderOnce, SharedString, Window, div, prelude::*};
use liora_core::stable_unique_id;

/// Wraps any element with a stable accessibility identifier.
///
/// This is useful when a consumer wants to apply GPUI's `accessibility_id`
/// support to a Liora component without changing the component's own API.
pub struct Accessible<E> {
    child: E,
    accessibility_id: SharedString,
    role: Option<gpui::Role>,
    label: Option<SharedString>,
    description: Option<SharedString>,
}

impl<E> Accessible<E> {
    /// Creates a wrapper around `child` with the provided accessibility id.
    pub fn new(accessibility_id: impl Into<SharedString>, child: E) -> Self {
        Self {
            child,
            accessibility_id: accessibility_id.into(),
            role: None,
            label: None,
            description: None,
        }
    }

    /// Overrides the accessibility role.
    pub fn role(mut self, role: gpui::Role) -> Self {
        self.role = Some(role);
        self
    }

    /// Sets the accessible label.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets the accessible description.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
}

impl<E: IntoElement + 'static> RenderOnce for Accessible<E> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let element_id = stable_unique_id(
            format!("liora-accessible:{}", self.accessibility_id),
            "liora-accessible",
            window,
            cx,
        );

        let mut wrapper = div()
            .id(element_id)
            .debug_selector(|| format!("accessible:{}", self.accessibility_id))
            .accessibility_id(self.accessibility_id)
            .when_some(self.role, |this, role| this.role(role));

        if let Some(label) = self.label {
            wrapper = wrapper.aria_label(label);
        }
        if let Some(description) = self.description {
            wrapper = wrapper.aria_description(description);
        }

        wrapper.child(self.child)
    }
}

impl<E: IntoElement + 'static> IntoElement for Accessible<E> {
    type Element = gpui::ViewElement<Self>;

    fn into_element(self) -> Self::Element {
        gpui::ViewElement::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Button, init_liora};
    use gpui::{Context, Element, Render, Role, TestAppContext, VisualTestContext};
    use std::{cell::RefCell, error::Error, rc::Rc};

    struct Settings(Rc<RefCell<Vec<&'static str>>>);

    impl Render for Settings {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let button = |id: &'static str| {
                let clicks = self.0.clone();
                Button::new(id)
                    .id(id)
                    .primary()
                    .disabled(id == "Delete")
                    .on_click(move |_, _, _| clicks.borrow_mut().push(id))
            };
            let save = Accessible::new("settings.save", button("Save"))
                .role(Role::Group)
                .label("Changes")
                .description("Persists settings")
                .render(window, cx)
                .into_element();
            // TestWindow has no active AT adapter. Project the same element we mount.
            assert!(save.id().is_some());
            assert_eq!(save.a11y_role(), Some(Role::Group));
            let mut node = gpui::accesskit::Node::new(Role::Group);
            save.write_a11y_info(&mut node);
            assert_eq!(node.author_id(), Some("settings.save"));
            assert_eq!(node.label(), Some("Changes"));
            assert_eq!(node.description(), Some("Persists settings"));

            div()
                .flex()
                .items_start()
                .child(save)
                .child(Accessible::new("settings.delete", button("Delete")))
                .child(button("Cancel"))
        }
    }

    #[gpui::test]
    fn wrapped_buttons_preserve_activation_and_focus_across_redraw(app: &mut TestAppContext) {
        let result = check_wrapped_buttons(app);
        assert!(result.is_ok(), "{result:?}");
    }

    fn check_wrapped_buttons(app: &mut TestAppContext) -> Result<(), Box<dyn Error>> {
        app.update(init_liora);
        let clicks = Rc::new(RefCell::new(Vec::new()));
        let handle = app.add_window(|_, _| Settings(clicks.clone()));
        let mut view = VisualTestContext::from_window(handle.into(), app);
        view.update(|window, cx| window.draw(cx));
        let delete = view.debug_bounds("Delete").ok_or("disabled button")?;
        view.simulate_click(delete.center(), Default::default());
        assert!(clicks.borrow().is_empty());
        let save = view.debug_bounds("Save").ok_or("save button")?;
        view.update(|window, _| {
            assert!(window.painted_quads().iter().any(|quad| {
                quad.bounds == save.scale(window.scale_factor())
                    && !quad.background.is_transparent()
            }));
        });
        view.simulate_click(save.center(), Default::default());
        assert_eq!(*clicks.borrow(), ["Save"]);
        let owner = view
            .update(|window, cx| window.focused(cx))
            .ok_or("mouse focus")?;
        for (navigation, key, expected) in [
            (None, "enter", "Save"),
            (Some("tab"), "space", "Cancel"),
            (Some("shift-tab"), "space", "Save"),
        ] {
            view.update(|window, cx| {
                window.refresh();
                window.draw(cx);
            });
            let count = clicks.borrow().len();
            if let Some(nav) = navigation {
                view.simulate_keystrokes(nav);
            }
            view.simulate_event(crate::gpui_compat::key_down(key));
            assert_eq!(clicks.borrow().len(), count);
            let keystroke = view
                .update(|_, cx| gpui::Keystroke::parse_with_os(key, cx.platform_info().os))
                .map_err(|error| format!("invalid {key} keystroke: {error}"))?;
            view.update(|window, cx| {
                assert_eq!(owner.is_focused(window), expected == "Save");
                window.dispatch_event(
                    gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                    cx,
                );
            });
            assert_eq!(clicks.borrow()[count..], [expected]);
        }
        Ok(())
    }
}
