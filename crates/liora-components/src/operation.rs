//! Operation module.
//!
//! This public module implements the Liora operation/action list component for compact command groups. It keeps the reusable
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

use crate::{Label, TagType};
use gpui::{
    AnyElement, App, ElementId, Hsla, IntoElement, Pixels, RenderOnce, SharedString,
    ViewElement as Component, Window, div, prelude::*, px,
};
use liora_core::{Config, LocalizedText};

/// Fluent native GPUI component for rendering Liora operation.
pub struct Operation {
    label: AnyElement,
    action: AnyElement,
    description: Option<SharedString>,
    status: Option<SharedString>,
    status_color: StatusColor,
    gap: Pixels,
    padded: bool,
    disabled: bool,
    disabled_action_label: Option<(ElementId, LocalizedText)>,
}

enum StatusColor {
    Preset(TagType),
    Custom(Hsla),
}

impl StatusColor {
    // Resolve presets during render so a theme switch also updates an existing row.
    fn colors(&self, theme: &liora_theme::Theme) -> (Hsla, Hsla) {
        match self {
            Self::Preset(kind) => kind.subtle_colors(theme),
            Self::Custom(color) => (*color, *color),
        }
    }
}

impl Operation {
    /// Creates `Operation` initialized from the supplied label, and action.
    pub fn new(label: impl IntoElement, action: impl IntoElement) -> Self {
        Self {
            label: label.into_any_element(),
            action: action.into_any_element(),
            description: None,
            status: None,
            status_color: StatusColor::Preset(TagType::Info),
            gap: px(16.0),
            padded: true,
            disabled: false,
            disabled_action_label: None,
        }
    }

    /// Applies the text preset.
    pub fn with_text(text: impl Into<LocalizedText>, action: impl IntoElement) -> Self {
        Self::new(Label::new(text), action)
    }
    /// Sets the spacing between child elements.
    pub fn gap(mut self, gap: impl Into<Pixels>) -> Self {
        self.gap = gap.into().max(px(0.0));
        self
    }
    /// Sets secondary descriptive text shown below the primary label.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
    /// Sets the status value used by the component.
    pub fn status(mut self, status: impl Into<SharedString>) -> Self {
        self.status = Some(status.into());
        self
    }
    /// Uses the supplied color for both the text and the translucent fill.
    /// Call this after a semantic preset to override its theme colors.
    pub fn status_color(mut self, color: Hsla) -> Self {
        self.status_color = StatusColor::Custom(color);
        self
    }
    /// Applies the success text and its theme-aware colors.
    /// A later call to `status` changes only the label.
    pub fn success(mut self) -> Self {
        self.status_color = StatusColor::Preset(TagType::Success);
        self.status("正常")
    }
    /// Applies the warning text and its theme-aware colors.
    /// A later call to `status` changes only the label.
    pub fn warning(mut self) -> Self {
        self.status_color = StatusColor::Preset(TagType::Warning);
        self.status("注意")
    }
    /// Applies the danger text and its theme-aware colors.
    /// A later call to `status` changes only the label.
    pub fn danger(mut self) -> Self {
        self.status_color = StatusColor::Preset(TagType::Danger);
        self.status("异常")
    }
    /// Dims the row and removes the supplied action from the element tree.
    ///
    /// Keep stateful actions in the caller so re-enabling can reuse the same entity.
    /// Use [`Self::disabled_action_label`] to display a static replacement.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Displays a plain text representation of the action when the row is disabled.
    ///
    /// Give sibling labels distinct stable IDs so they can share the same translated text.
    /// The label has disabled accessibility semantics and cannot receive focus or activation.
    pub fn disabled_action_label(
        mut self,
        id: impl Into<ElementId>,
        label: impl Into<LocalizedText>,
    ) -> Self {
        self.disabled_action_label = Some((id.into(), label.into()));
        self
    }

    /// Removes the outer inset, border, and background.
    /// Keep padding on the containing layout if the row still needs an inset.
    pub fn no_padding(mut self) -> Self {
        self.padded = false;
        self
    }
}

impl RenderOnce for Operation {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = &cx.global::<Config>().theme;
        // GPUI registers input on each descendant. Unmount the arbitrary
        // action while disabled so it cannot retain a key or accessibility handler.
        let action = if self.disabled {
            self.disabled_action_label.map(|(id, label)| {
                let text = label.resolve(cx);
                div()
                    .id(id)
                    .role(gpui::Role::Label)
                    .aria_disabled(true)
                    .aria_label(text.clone())
                    .text_sm()
                    .text_color(theme.neutral.text_2)
                    .child(text)
                    .into_any_element()
            })
        } else {
            Some(self.action)
        };
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(self.gap)
            .w_full()
            .when(self.disabled, |s| s.opacity(0.52))
            .when(self.padded, |s| {
                s.p_3()
                    .rounded_md()
                    .border_1()
                    .border_color(theme.neutral.border)
                    .bg(theme.neutral.card)
            })
            .child(
                // Let long headings and statuses wrap before squeezing the action.
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .flex_wrap()
                            .gap_2()
                            .child(
                                div()
                                    .min_w_0()
                                    .max_w_full()
                                    .overflow_hidden()
                                    .child(self.label),
                            )
                            .when_some(self.status, |s, status| {
                                let (tint, ink) = self.status_color.colors(theme);
                                s.child(
                                    div()
                                        .rounded_full()
                                        .px_2()
                                        .py(px(1.0))
                                        .text_xs()
                                        .bg(tint.opacity(0.1))
                                        .text_color(ink)
                                        .child(status),
                                )
                            }),
                    )
                    .when_some(self.description, |s, description| {
                        s.child(
                            div()
                                .text_sm()
                                .text_color(theme.neutral.text_3)
                                .child(description),
                        )
                    }),
            )
            .when_some(action, |row, action| {
                row.child(div().flex_none().child(action))
            })
    }
}

impl IntoElement for Operation {
    type Element = Component<Self>;
    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Button, Switch};
    use gpui::{Context, Entity, Focusable, Render, TestAppContext, VisualTestContext, size};
    use std::{cell::RefCell, rc::Rc};

    struct OperationSurface {
        clicks: Rc<RefCell<Vec<&'static str>>>,
    }

    impl Render for OperationSurface {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let action = |id: &'static str| {
                let clicks = self.clicks.clone();
                Button::new("Run")
                    .id(id)
                    .small()
                    .on_click(move |_, _, _| clicks.borrow_mut().push(id))
            };
            div()
                .size_full()
                .p_4()
                .flex()
                .flex_col()
                .gap_4()
                .child(
                    Operation::with_text("Run task", action("operation-padded-action"))
                        .description("Caller-owned action")
                        .status("Ready"),
                )
                .child(
                    Operation::with_text("Run task", action("operation-compact-action"))
                        .description("Caller-owned action")
                        .status("Ready")
                        .no_padding(),
                )
        }
    }

    #[test]
    fn no_padding_removes_action_inset_without_swallowing_clicks()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let clicks = Rc::new(RefCell::new(Vec::new()));
        let handle = app.open_window(size(px(640.0), px(320.0)), |_, _| OperationSurface {
            clicks: clicks.clone(),
        });
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.draw(cx));
        let padded = window
            .debug_bounds("operation-padded-action")
            .ok_or("padded Operation action missing")?;
        let compact = window
            .debug_bounds("operation-compact-action")
            .ok_or("compact Operation action missing")?;
        assert!(padded.size.width > px(0.0) && padded.size.height > px(0.0));
        assert!(compact.size.width > px(0.0) && compact.size.height > px(0.0));
        assert!(padded.bottom() < compact.top());
        assert!(compact.right() > padded.right());
        assert_eq!(compact.size, padded.size);

        window.simulate_click(padded.center(), gpui::Modifiers::none());
        assert_eq!(clicks.borrow().as_slice(), ["operation-padded-action"]);
        window.simulate_click(compact.center(), gpui::Modifiers::none());
        assert_eq!(
            clicks.borrow().as_slice(),
            ["operation-padded-action", "operation-compact-action"]
        );
        app.quit();
        Ok(())
    }

    struct ToggleSurface {
        actions: [Entity<Switch>; 3],
        disabled: bool,
    }

    impl Render for ToggleSurface {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            // The host keeps the same entities while rebuilding the rows.
            div()
                .size_full()
                .flex()
                .flex_col()
                .children(self.actions.iter().enumerate().map(|(index, action)| {
                    let selector = ["before", "changing", "after"][index];
                    let action = div()
                        .debug_selector(move || selector.into())
                        .child(action.clone());
                    Operation::with_text("Weekly maintenance settings", action)
                        .description("Preserve the action within the available width.")
                        .status("Automatic")
                        .disabled(index == 1 && self.disabled)
                }))
        }
    }

    #[test]
    fn disabled_operation_unmounts_action_and_preserves_the_callers_entity()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let events = Rc::new(RefCell::new(Vec::new()));
        let actions = app.update(|cx| {
            ["before", "changing", "after"].map(|id| {
                let events = events.clone();
                cx.new(|cx| {
                    Switch::new(false, cx)
                        .id(id)
                        .on_change(move |checked, _, _| events.borrow_mut().push((id, checked)))
                })
            })
        });
        let handle = app.open_window(size(px(188.0), px(420.0)), |_, _| ToggleSurface {
            actions: actions.clone(),
            disabled: false,
        });
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        let redraw = |window: &mut VisualTestContext| {
            window.update(|window, cx| {
                window.refresh();
                window.draw(cx);
            });
        };
        redraw(&mut window);
        let changing = window.debug_bounds("changing").ok_or("missing action")?;
        assert!(changing.right() <= px(188.0));
        let changing_focus = app.update(|cx| actions[1].focus_handle(cx));
        window.simulate_click(changing.center(), gpui::Modifiers::none());
        assert_eq!(events.borrow().as_slice(), [("changing", true)]);
        assert!(window.update(|window, _| changing_focus.is_focused(window)));

        // Disable while the action owns focus and try both delivery paths.
        app.update(|cx| {
            handle.update(cx, |surface, _, cx| {
                surface.disabled = true;
                cx.notify();
            })
        })?;
        redraw(&mut window);
        window.simulate_keystrokes("space");
        assert_eq!(events.borrow().as_slice(), [("changing", true)]);
        assert!(window.debug_bounds("changing").is_none());
        window.simulate_click(changing.center(), gpui::Modifiers::none());
        assert_eq!(events.borrow().as_slice(), [("changing", true)]);

        window.update(|window, cx| actions[0].focus_handle(cx).focus(window, cx));
        redraw(&mut window);
        window.simulate_keystrokes("tab");
        redraw(&mut window);
        window.simulate_keystrokes("space");
        window.simulate_keystrokes("shift-tab");
        redraw(&mut window);
        window.simulate_keystrokes("enter");
        assert_eq!(
            events.borrow().as_slice(),
            [("changing", true), ("after", true), ("before", true)]
        );

        // Re-enabling restores the same tab stop, value, and focus handle.
        app.update(|cx| {
            handle.update(cx, |surface, _, cx| {
                surface.disabled = false;
                cx.notify();
            })
        })?;
        redraw(&mut window);
        assert!(app.update(|cx| actions[1].read(cx).checked()));
        window.simulate_keystrokes("tab");
        assert!(window.update(|window, _| changing_focus.is_focused(window)));
        redraw(&mut window);
        window.simulate_keystrokes("space");
        assert_eq!(events.borrow().last(), Some(&("changing", false)));
        app.quit();
        Ok(())
    }

    #[test]
    fn status_presets_follow_the_theme_and_respect_explicit_colors() {
        let row = || Operation::with_text("Sync", div());
        let custom = gpui::yellow().opacity(0.8);
        for mut theme in [liora_theme::Theme::light(), liora_theme::Theme::dark()] {
            // The shared tag palette has contrast tests for both themes.
            for (op, kind) in [
                (row().status("Manual"), TagType::Info),
                (row().success(), TagType::Success),
                (
                    row().status_color(custom).warning().status("Check"),
                    TagType::Warning,
                ),
                (row().danger(), TagType::Danger),
            ] {
                assert_eq!(op.status_color.colors(&theme), kind.subtle_colors(&theme));
            }
            let op = row().warning().status_color(custom);
            assert_eq!(op.status_color.colors(&theme), (custom, custom));
            theme.warning.base = custom;
            assert_eq!(
                row().warning().status_color.colors(&theme),
                (custom, custom)
            );
        }
    }

    #[test]
    fn operation_tracks_layout_options() {
        let op = Operation::with_text("Auto save", div())
            .gap(px(20.0))
            .description("Save changes automatically")
            .status("Enabled")
            .disabled(true)
            .no_padding();
        assert_eq!(op.gap, px(20.0));
        assert!(!op.padded);
        assert_eq!(
            op.description.as_ref().map(|text| text.as_ref()),
            Some("Save changes automatically")
        );
        assert_eq!(
            op.status.as_ref().map(|text| text.as_ref()),
            Some("Enabled")
        );
        assert!(op.disabled);
    }
}
