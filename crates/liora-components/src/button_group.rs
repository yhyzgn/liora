//! Button Group module.
//!
//! This public module implements the Liora button grouping helpers for adjacent actions. It keeps the reusable
//! component logic inside `liora-components` rather than host applications so
//! downstream GPUI applications can compose the same behavior with their own
//! app state, assets, and release policy.
//!
//! ## Usage model
//!
//! Components in this module render native GPUI element trees. Stateless builder
//! values can be constructed inline, while controls with focus, selection,
//! popup, drag, or editing state should be stored as `gpui::Entity<T>` fields in
//! the parent view so state survives GPUI render passes.
//!
//! ## Design contract
//!
//! The implementation should use Liora theme tokens from `liora-core` and
//! `liora-theme`, keep accessibility-oriented keyboard/pointer behavior close to
//! the component, and avoid app-specific host-application resources in this SDK
//! crate.

use crate::Button;
use gpui::{App, IntoElement, RenderOnce, ViewElement as Component, Window, div, prelude::*};

/// Fluent native GPUI component for rendering Liora button group.
pub struct ButtonGroup {
    buttons: Vec<Button>,
}

impl ButtonGroup {
    /// Creates `ButtonGroup` with default theme-driven styling and no optional callbacks attached.
    pub fn new() -> Self {
        Self {
            buttons: Vec::new(),
        }
    }

    /// Adds the supplied button to the component.
    pub fn button(mut self, button: Button) -> Self {
        self.buttons.push(button);
        self
    }
}

impl RenderOnce for ButtonGroup {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let count = self.buttons.len();

        // Join adjacent buttons into a unified control strip with outer-only
        // concentric corners and single-pixel shared internal seams.
        div()
            .flex()
            .flex_row()
            .items_center()
            .children(self.buttons.into_iter().enumerate().map(|(i, btn)| {
                if count <= 1 {
                    btn
                } else {
                    btn.group_edges(i == 0, i + 1 == count, i > 0)
                }
            }))
    }
}

impl IntoElement for ButtonGroup {
    type Element = Component<Self>;
    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, Render, TestAppContext, VisualTestContext, px, size};

    #[gpui::test]
    fn button_group_joins_adjacent_buttons_with_shared_one_pixel_seams(cx: &mut TestAppContext) {
        struct Host;
        impl Render for Host {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().p_4().child(
                    ButtonGroup::new()
                        .button(Button::new("Left").id("bg-left").secondary())
                        .button(Button::new("Middle").id("bg-middle").secondary())
                        .button(Button::new("Right").id("bg-right").secondary()),
                )
            }
        }

        cx.update(crate::init_liora);
        let handle = cx.open_window(size(px(360.0), px(120.0)), |_, _| Host);
        let mut window = VisualTestContext::from_window(handle.into(), cx);
        let (scale, quads) = window.update(|window, cx| {
            window.refresh();
            window.draw(cx);
            (window.scale_factor(), window.painted_quads())
        });
        let mut button_for = |id: &'static str| {
            let bounds = window
                .debug_bounds(id)
                .expect("grouped button bounds missing")
                .scale(scale);
            // GPUI splits rounded backgrounds into a flat interior quad plus shaped
            // edge strips sharing the same outer bounds; merge corner radii across strips.
            let mut found = false;
            let mut corners = gpui::Corners::all(gpui::ScaledPixels(0.0));
            for q in quads
                .iter()
                .filter(|q| q.bounds == bounds && !q.background.is_transparent())
            {
                found = true;
                corners.top_left = corners.top_left.max(q.corner_radii.top_left);
                corners.top_right = corners.top_right.max(q.corner_radii.top_right);
                corners.bottom_left = corners.bottom_left.max(q.corner_radii.bottom_left);
                corners.bottom_right = corners.bottom_right.max(q.corner_radii.bottom_right);
            }
            assert!(found, "grouped button quad missing for {id}");
            (bounds, corners)
        };
        let (left_bounds, left_corners) = button_for("bg-left");
        let (middle_bounds, middle_corners) = button_for("bg-middle");
        let (right_bounds, right_corners) = button_for("bg-right");
        // Adjacent buttons sit flush with no gap and share a single 1 px divider.
        assert_eq!(middle_bounds.left(), left_bounds.right());
        assert_eq!(right_bounds.left(), middle_bounds.right());
        // Outer corners are rounded, while joined inner corners stay square.
        assert!(left_corners.top_left > gpui::ScaledPixels(0.0));
        assert!(left_corners.bottom_left > gpui::ScaledPixels(0.0));
        assert_eq!(left_corners.top_right, gpui::ScaledPixels(0.0));
        assert_eq!(left_corners.bottom_right, gpui::ScaledPixels(0.0));
        assert_eq!(middle_corners.top_left, gpui::ScaledPixels(0.0));
        assert_eq!(middle_corners.top_right, gpui::ScaledPixels(0.0));
        assert_eq!(right_corners.top_left, gpui::ScaledPixels(0.0));
        assert_eq!(right_corners.bottom_left, gpui::ScaledPixels(0.0));
        assert!(right_corners.top_right > gpui::ScaledPixels(0.0));
        assert!(right_corners.bottom_right > gpui::ScaledPixels(0.0));
    }
}
