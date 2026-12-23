//! Label module.
//!
//! This public module implements the Liora label component for text plus optional icon decoration. It keeps the reusable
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

use gpui::{
    AnyElement, App, Hsla, IntoElement, Pixels, RenderOnce, ViewElement as Component, Window, div,
    prelude::*, px,
};
use liora_core::{Config, LocalizedText};
use liora_icons::Icon;
use liora_icons_lucide::IconName;

/// Fluent native GPUI component for rendering Liora label.
pub struct Label {
    text: LocalizedText,
    icon: Option<IconName>,
    custom_icon: Option<AnyElement>,
    gap: Pixels,
    color: Option<Hsla>,
    size: Pixels,
}

impl Label {
    /// Creates `Label` initialized from the supplied text.
    pub fn new(text: impl Into<LocalizedText>) -> Self {
        Self {
            text: text.into(),
            icon: None,
            custom_icon: None,
            gap: px(6.0),
            color: None,
            size: px(13.0),
        }
    }

    /// Sets the tray icon configuration value.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
    /// Sets the custom icon rendered by the component.
    pub fn custom_icon(mut self, icon: impl IntoElement) -> Self {
        self.custom_icon = Some(icon.into_any_element());
        self
    }
    /// Sets the spacing between child elements.
    pub fn gap(mut self, gap: impl Into<Pixels>) -> Self {
        self.gap = gap.into().max(px(0.0));
        self
    }
    /// Applies an explicit color instead of the theme-derived default.
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
    /// Sets an explicit icon size while preserving the default color behavior.
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = size.into().max(px(8.0));
        self
    }
}

impl RenderOnce for Label {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let color = self.color.unwrap_or(theme.neutral.text_2);
        let has_custom_icon = self.custom_icon.is_some();
        div()
            .flex()
            .items_center()
            .gap(self.gap)
            .text_size(self.size)
            .text_color(color)
            .when_some(self.custom_icon, |s, icon| s.child(icon))
            .when(!has_custom_icon, |s| {
                if let Some(icon) = self.icon {
                    s.child(Icon::new(icon).size(self.size).color(color))
                } else {
                    s
                }
            })
            .child(self.text.resolve(cx))
    }
}

impl IntoElement for Label {
    type Element = Component<Self>;
    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn label_custom_icon_and_text_honor_configured_gap() -> Result<(), Box<dyn std::error::Error>> {
        struct Surface;
        impl gpui::Render for Surface {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().underline().child(
                    Label::new("CPU")
                        .custom_icon(div().size(px(18.0)).bg(gpui::red()))
                        .gap(px(8.0))
                        .size(px(14.0)),
                )
            }
        }

        let mut app = gpui::TestAppContext::single();
        app.update(|cx| liora_core::init_liora(cx, liora_theme::Theme::light()));
        let handle = app.open_window(gpui::size(px(400.0), px(100.0)), |_, _| Surface);
        let mut visual = gpui::VisualTestContext::from_window(handle.into(), &app);
        visual.update(|window, cx| -> Result<(), Box<dyn std::error::Error>> {
            window.draw(cx).clear(cx);
            let lines = window.painted_underlines();
            assert_eq!(lines.len(), 1);
            assert!(lines[0].bounds.size.width.0 > 0.0);
            let icon = window
                .painted_quads()
                .into_iter()
                .find(|quad| quad.background == gpui::red().into())
                .ok_or("rendered custom icon")?;
            let scale = window.scale_factor();
            assert!((icon.bounds.size.width.0 / scale - 18.0).abs() < 1.0);
            let gap = (lines[0].bounds.left().0 - icon.bounds.right().0) / scale;
            assert!((gap - 8.0).abs() < 1.0, "rendered icon/text gap: {gap}");
            Ok(())
        })?;
        app.quit();
        Ok(())
    }

    #[test]
    fn label_color_reaches_rendered_text() {
        struct Surface;
        impl gpui::Render for Surface {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().underline().child(
                    Label::new("Sync failed")
                        .icon(IconName::CircleX)
                        .color(gpui::rgb(0xef4444).into()),
                )
            }
        }

        let mut app = gpui::TestAppContext::single();
        app.update(|cx| liora_core::init_liora(cx, liora_theme::Theme::light()));
        let handle = app.open_window(gpui::size(px(240.0), px(80.0)), |_, _| Surface);
        let mut visual = gpui::VisualTestContext::from_window(handle.into(), &app);
        visual.update(|window, cx| {
            window.draw(cx).clear(cx);
            let underlines = window.painted_underlines();
            assert_eq!(underlines.len(), 1);
            assert_eq!(underlines[0].color, gpui::rgb(0xef4444).into());
        });
        app.quit();
    }
    #[test]
    fn label_builders_track_state() {
        let label = Label::new("CPU")
            .icon(IconName::Activity)
            .gap(px(10.0))
            .size(px(15.0));
        assert_eq!(label.gap, px(10.0));
        assert_eq!(label.size, px(15.0));
        assert_eq!(label.icon, Some(IconName::Activity));
    }
}
