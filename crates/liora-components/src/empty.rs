//! Empty module
//!
//! This public module implements the Liora empty-state component for no-data and no-result surfaces. It keeps the reusable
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

use gpui::{AnyElement, App, IntoElement, RenderOnce, Window, div, prelude::*, px};
use liora_core::{Config, LocalizedText, locales};
use liora_icons::Icon;
use liora_icons_lucide::IconName;

/// Fluent native GPUI component for rendering Liora empty
pub struct Empty {
    image: Option<AnyElement>,
    description: Option<LocalizedText>,
    extra: Option<Box<dyn Fn(&mut Window, &mut App) -> AnyElement + 'static>>,
}

impl Empty {
    /// Creates `Empty` with default theme-driven styling and no optional callbacks attached
    pub fn new() -> Self {
        Self {
            image: None,
            description: None,
            extra: None,
        }
    }

    /// Sets the image value used by the component
    pub fn image(mut self, image: impl IntoElement) -> Self {
        self.image = Some(image.into_any_element());
        self
    }

    /// Sets secondary descriptive text shown below the primary label
    pub fn description(mut self, d: impl Into<LocalizedText>) -> Self {
        self.description = Some(d.into());
        self
    }

    /// Sets the extra value used by the component
    pub fn extra<F>(mut self, f: F) -> Self
    where
        F: Fn(&mut Window, &mut App) -> AnyElement + 'static,
    {
        self.extra = Some(Box::new(f));
        self
    }
}

impl RenderOnce for Empty {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let neutral = &cx.global::<Config>().theme.neutral;
        let text_color = neutral.text_2;
        // Keep the established canvas for custom artwork. The built-in mark is
        // decorative and needs no reserved margins inside that large square.
        let (side, image) = match self.image {
            Some(image) => (160., image),
            None => (
                56.,
                Icon::new(IconName::PackageOpen)
                    .size(px(56.))
                    .color(neutral.text_3)
                    .into_any_element(),
            ),
        };
        let description = self
            .description
            .unwrap_or_else(|| locales::empty::description.into())
            .resolve(cx);

        div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .w_full()
            .min_w(px(0.))
            .px_3()
            .py_4()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(side))
                    .max_w_full()
                    .h(px(side))
                    .child(image),
            )
            .child(
                div()
                    .w_full()
                    .text_center()
                    .text_sm()
                    .text_color(text_color)
                    .child(description),
            )
            .when_some(self.extra, |s, extra| {
                s.child(div().max_w_full().child((extra)(window, cx)))
            })
    }
}

impl IntoElement for Empty {
    type Element = gpui::ViewElement<Self>;
    fn into_element(self) -> Self::Element {
        gpui::ViewElement::new(self)
    }
}

#[cfg(test)]
mod interaction_tests;
