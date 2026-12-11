//! Divider module
//!
//! This public module implements the Liora visual divider component for separating content groups. It keeps the reusable
//! component logic inside `liora-components` rather than host applications so
//! downstream GPUI applications can compose the same behavior with their own
//! app state, assets, and release policy
//!
//! ## Usage model
//!
//! Components in this module render native GPUI element trees. Stateless builder
//! values can be constructed inline, while controls with focus, selection,
//! popup, drag, or editing state should be stored as `gpui::Entity<T>` fields in
//! the parent view so state survives GPUI render passes
//!
//! ## Design contract
//!
//! The implementation should use Liora theme tokens from `liora-core` and
//! `liora-theme`, keep accessibility-oriented keyboard/pointer behavior close to
//! the component, and avoid app-specific host-application resources in this SDK
//! crate

use gpui::{
    App, IntoElement, RenderOnce, SharedString, ViewElement as Component, Window, prelude::*, px,
};

fn label_element(
    text: SharedString,
    id: SharedString,
    theme: &liora_theme::Theme,
) -> impl gpui::Element + use<> {
    gpui::div()
        .id(id)
        .role(gpui::Role::Label)
        .aria_value(text.clone())
        .text_size(px(theme.font_size.sm))
        .text_color(theme.neutral.text_3)
        .child(text)
}

/// Fluent native GPUI component for rendering Liora divider
pub struct Divider {
    id: SharedString,
    vertical: bool,
    label: Option<String>,
}

impl Divider {
    /// Creates `Divider` with default theme-driven styling and no optional callbacks attached
    #[track_caller]
    pub fn new() -> Self {
        let location = std::panic::Location::caller();
        Self {
            id: format!(
                "liora-divider:{}:{}:{}",
                location.file(),
                location.line(),
                location.column()
            )
            .into(),
            vertical: false,
            label: None,
        }
    }

    /// Sets a stable identity for siblings constructed in a loop or shared helper
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = id.into();
        self
    }

    /// Uses a vertical line whose height depends on the parent container
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    /// Adds centered text to a horizontal divider; vertical dividers ignore it
    pub fn label(mut self, text: impl Into<String>) -> Self {
        self.label = Some(text.into());
        self
    }
}

impl RenderOnce for Divider {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = &cx.global::<liora_core::Config>().theme;

        if self.vertical {
            gpui::div().w(px(1.0)).h_full().bg(theme.neutral.border)
        } else if let Some(text) = self.label {
            gpui::div()
                .flex()
                .flex_row()
                .items_center()
                .gap_2()
                .w_full()
                .child(gpui::div().flex_1().h(px(1.0)).bg(theme.neutral.border))
                .child(label_element(text.into(), self.id, theme))
                .child(gpui::div().flex_1().h(px(1.0)).bg(theme.neutral.border))
        } else {
            gpui::div().w_full().h(px(1.0)).bg(theme.neutral.border)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::Element;

    #[test]
    fn horizontal_label_exports_native_element_metadata() {
        let element = label_element(
            "Center Text".into(),
            "divider-test-label".into(),
            &liora_theme::Theme::light(),
        );
        let mut node = gpui::accesskit::Node::new(gpui::Role::Label);
        element.write_a11y_info(&mut node);
        assert_eq!(element.a11y_role(), Some(gpui::Role::Label));
        assert!(element.id().is_some());
        assert_eq!(node.value(), Some("Center Text"));
    }
}

impl IntoElement for Divider {
    type Element = Component<Self>;
    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}
