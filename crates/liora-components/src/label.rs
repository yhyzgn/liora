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

/// Renders an optional icon and a localized caption.
/// A linked label delegates focus without adding its own tab stop.
pub struct Label {
    text: LocalizedText,
    icon: Option<IconName>,
    custom_icon: Option<AnyElement>,
    gap: Pixels,
    color: Option<Hsla>,
    size: Pixels,
    target: Option<(gpui::EntityId, gpui::WeakFocusHandle)>,
    required: bool,
    disabled: bool,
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
            target: None,
            required: false,
            disabled: false,
        }
    }

    /// Associates one label with a focusable control in the same window.
    /// The host owns the control and supplies its accessible name and disabled state.
    pub fn for_control<T: gpui::Focusable>(mut self, control: &gpui::Entity<T>, cx: &App) -> Self {
        self.target = Some((
            control.entity_id(),
            gpui::Focusable::focus_handle(control, cx).downgrade(),
        ));
        self
    }

    /// Marks the caption with a visible asterisk.
    /// Validation and accessible field requirements remain with the form.
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Mutes the label and prevents it from forwarding focus.
    /// Pass the same disabled flag to the associated field.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Places a Lucide icon before the caption.
    /// A custom icon takes precedence if both are supplied.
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
        let theme = &cx.global::<Config>().theme;
        let color = if self.disabled {
            theme.neutral.text_disabled
        } else {
            self.color.unwrap_or(theme.neutral.text_2)
        };
        let caption = self.text.resolve(cx);
        let has_custom_icon = self.custom_icon.is_some();
        let label = div()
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
            .child(caption.clone())
            .when(self.required, |label| {
                let ink = if self.disabled {
                    color
                } else {
                    theme.danger.base
                };
                label.child(div().flex_none().text_color(ink).child("*"))
            });

        // Keep ordinary captions stateless. A linked label uses the target's
        // identity so a replacement field cannot inherit a pending press.
        let Some((id, target)) = self.target else {
            return label.into_any_element();
        };
        label
            .id(("liora-label", id))
            .role(gpui::Role::Label)
            .aria_value(caption)
            .aria_disabled(self.disabled)
            .when(!self.disabled, |label| {
                label
                    .cursor_pointer()
                    .active(|style| style.opacity(0.75))
                    .on_click(move |event, window, cx| {
                        // Ignore non-left or mismatched mouse releases so right-clicking a label
                        // does not steal focus to the linked field.
                        if let gpui::ClickEvent::Mouse(click) = event
                            && (click.down.button != gpui::MouseButton::Left
                                || click.up.button != gpui::MouseButton::Left)
                        {
                            return;
                        }
                        // A disabled or unmounted field has no live dispatch node.
                        if let Some(handle) =
                            target.upgrade().filter(|handle| handle.is_rendered(window))
                        {
                            cx.stop_propagation();
                            handle.focus(window, cx);
                        }
                    })
            })
            .into_any_element()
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
    fn linked_label_forwards_one_release_and_skips_disabled_or_missing_controls() {
        use crate::Input;
        use gpui::{
            AppContext, Focusable, Modifiers, MouseButton, Render, TestAppContext,
            VisualTestContext,
        };
        struct Form {
            field: gpui::Entity<Input>,
            other: gpui::Entity<Input>,
            disabled: bool,
            mounted: bool,
            gains: usize,
            bubbled: usize,
        }
        impl Render for Form {
            fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .id("form")
                    .flex()
                    .flex_col()
                    .on_click(cx.listener(|form, _, _, _| form.bubbled += 1))
                    .child(
                        div().debug_selector(|| "caption".into()).child(
                            Label::new("Title")
                                .required(true)
                                .disabled(self.disabled)
                                .for_control(&self.field, cx),
                        ),
                    )
                    .when(self.mounted, |form| form.child(self.field.clone()))
                    .child(self.other.clone())
            }
        }

        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let root = app.open_window(gpui::size(px(360.), px(220.)), |window, cx| {
            let field = cx.new(|cx| Input::new("", cx).aria_label("Title"));
            cx.on_focus(&field.focus_handle(cx), window, |form: &mut Form, _, _| {
                form.gains += 1
            })
            .detach();
            Form {
                field,
                other: cx.new(|cx| Input::new("", cx)),
                disabled: false,
                mounted: true,
                gains: 0,
                bubbled: 0,
            }
        });
        let mut visual = VisualTestContext::from_window(root.into(), &app);
        // GPUI reports focus transitions only for an active native window.
        visual.update(|window, _| window.activate_window());
        visual.run_until_parked();
        let draw = |visual: &mut VisualTestContext| {
            visual.update(|window, cx| {
                window.refresh();
                window.draw(cx);
            })
        };
        draw(&mut visual);
        let caption = visual.debug_bounds("caption").unwrap().origin + gpui::point(px(8.), px(8.));
        let outside = gpui::point(px(20.), px(180.));
        visual.simulate_mouse_down(caption, MouseButton::Left, Modifiers::none());
        visual.simulate_mouse_up(outside, MouseButton::Left, Modifiers::none());
        draw(&mut visual);
        root.update(&mut visual, |form, _, _| {
            assert_eq!(form.gains, 0);
            form.bubbled = 0;
        })
        .unwrap();
        visual.simulate_click(caption, Modifiers::none());
        draw(&mut visual);
        root.update(&mut visual, |form, window, cx| {
            assert!(form.field.focus_handle(cx).is_focused(window));
            assert_eq!((form.gains, form.bubbled), (1, 0));
            window.focus_next(cx);
            assert!(form.other.focus_handle(cx).is_focused(window));
            window.focus_next(cx);
            assert!(form.field.focus_handle(cx).is_focused(window));
        })
        .unwrap();
        // Check an explicitly disabled label, a disabled field and a detached field.
        for (disabled, blocked, mounted) in [
            (true, false, true),
            (false, true, true),
            (false, false, false),
        ] {
            root.update(&mut visual, |form, window, cx| {
                form.other.focus_handle(cx).focus(window, cx);
                form.disabled = disabled;
                form.mounted = mounted;
                form.field
                    .update(cx, |input, cx| input.set_disabled(blocked, cx));
                form.gains = 0;
                cx.notify();
            })
            .unwrap();
            draw(&mut visual);
            visual.simulate_click(caption, Modifiers::none());
            draw(&mut visual);
            root.update(&mut visual, |form, window, cx| {
                assert!(!form.field.focus_handle(cx).is_focused(window));
                assert_eq!(form.gains, 0);
            })
            .unwrap();
        }
        app.quit();
    }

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
            window.draw(cx);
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
            window.draw(cx);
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
