//! Badge module.
//!
//! This public module implements the Liora small count and status marker component. It keeps the reusable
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
    AnyElement, App, Element, ElementId, IntoElement, RenderOnce, SharedString,
    ViewElement as Component, Window, div, prelude::*, px,
};
use liora_core::Config;

fn dot_marker(
    label: Option<SharedString>,
    color: gpui::Hsla,
    theme: &liora_theme::Theme,
) -> impl Element {
    let marker = div()
        .id("badge-marker")
        .size(px(8.0))
        .bg(color)
        .rounded_full()
        .border_1()
        .border_color(theme.neutral.body);
    let marker = if let Some(label) = label {
        marker.role(gpui::Role::Label).aria_label(label)
    } else {
        marker
    };
    marker
}

fn number_marker(
    value: SharedString,
    color: gpui::Hsla,
    theme: &liora_theme::Theme,
) -> impl Element {
    let marker = div()
        .id("badge-marker")
        .role(gpui::Role::Label)
        .aria_value(value.clone())
        .flex()
        .items_center()
        .justify_center()
        .h(px(18.0))
        .min_w(px(18.0))
        .px(px(6.0))
        .bg(color)
        .rounded_full()
        .border_1()
        .border_color(theme.neutral.body)
        .text_color(liora_theme::filled_foreground(color))
        .text_size(px(10.0))
        .font_weight(gpui::FontWeight::BOLD)
        // Keep multi-digit and capped counts ("99+") on a single line inside narrow hosts.
        .whitespace_nowrap()
        .child(value);
    marker
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
/// Options that control badge type behavior.
pub enum BadgeType {
    #[default]
    /// Uses danger semantic color tokens.
    Danger,
    /// Uses the primary brand-accent treatment.
    Primary,
    /// Uses success semantic color tokens.
    Success,
    /// Uses warning semantic color tokens.
    Warning,
    /// Uses informational semantic color tokens.
    Info,
}

/// Fluent native GPUI component for rendering Liora badge.
pub struct Badge {
    id: ElementId,
    child: AnyElement,
    value: Option<SharedString>,
    max: Option<i32>,
    is_dot: bool,
    hidden: bool,
    badge_type: BadgeType,
    aria_label: Option<SharedString>,
}

impl Badge {
    /// Creates `Badge` initialized from the supplied child.
    #[track_caller]
    pub fn new(child: impl IntoElement) -> Self {
        Self {
            id: std::panic::Location::caller().into(),
            child: child.into_any_element(),
            value: None,
            max: None,
            is_dot: false,
            hidden: false,
            badge_type: BadgeType::Danger,
            aria_label: None,
        }
    }

    /// Sets a stable identity for badges built by the same factory or loop.
    ///
    /// Callers must provide distinct IDs for siblings created from one callsite.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the displayed text or integer count.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Sets the upper numeric boundary.
    pub fn max(mut self, max: i32) -> Self {
        self.max = Some(max);
        self
    }

    /// Displays a dot instead of the value when enabled.
    pub fn is_dot(mut self, is_dot: bool) -> Self {
        self.is_dot = is_dot;
        self
    }

    /// Sets caller-owned accessible wording for a labeled dot marker.
    ///
    /// Dot markers without a label remain decorative and have no default announcement.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Toggles hidden behavior.
    pub fn hidden(mut self, hidden: bool) -> Self {
        self.hidden = hidden;
        self
    }

    /// Sets the badge type value used by the component.
    pub fn badge_type(mut self, t: BadgeType) -> Self {
        self.badge_type = t;
        self
    }
}

fn display_value(value: Option<SharedString>, max: Option<i32>) -> SharedString {
    let value = value.unwrap_or_default();
    let Some(max) = max else {
        return value;
    };
    let exceeds_max = match value.parse::<i32>() {
        Ok(number) => number > max,
        Err(error) => {
            matches!(error.kind(), std::num::IntErrorKind::PosOverflow)
                && value
                    .strip_prefix('+')
                    .unwrap_or(&value)
                    .bytes()
                    .all(|digit| digit.is_ascii_digit())
        }
    };
    if exceeds_max {
        format!("{max}+").into()
    } else {
        value
    }
}

impl RenderOnce for Badge {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        #[cfg(test)]
        let marker_selector = format!("badge-marker:{:?}", self.id);
        let base = div().id(self.id).relative().child(self.child);
        if self.hidden {
            return base;
        }
        let theme = &cx.global::<Config>().theme;

        let color = match self.badge_type {
            BadgeType::Danger => theme.danger.base,
            BadgeType::Primary => theme.primary.base,
            BadgeType::Success => theme.success.base,
            BadgeType::Warning => theme.warning.base,
            BadgeType::Info => theme.info.base,
        };

        let badge_content: AnyElement = if self.is_dot {
            dot_marker(self.aria_label, color, theme).into_any_element()
        } else {
            number_marker(display_value(self.value, self.max), color, theme).into_any_element()
        };

        let overlay = div().absolute().top(px(-6.0)).right(px(-6.0));
        #[cfg(test)]
        let overlay = overlay.debug_selector(move || marker_selector);
        base.child(overlay.child(badge_content))
    }
}

impl IntoElement for Badge {
    type Element = Component<Self>;
    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Button, Space};
    use gpui::{Context, Render, TestAppContext, accesskit::Node};
    use std::{cell::Cell, rc::Rc};

    fn exported(element: impl Element) -> (ElementId, Node) {
        let role = element
            .a11y_role()
            .expect("badge marker must have a native role");
        let mut node = Node::new(role);
        element.write_a11y_info(&mut node);
        (
            element
                .id()
                .expect("badge marker must have stable native identity"),
            node,
        )
    }

    struct FilledBadge;

    impl gpui::Render for FilledBadge {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            div().p_4().underline().child(
                Badge::new(div().size(px(32.0)))
                    .value("8")
                    .badge_type(BadgeType::Primary),
            )
        }
    }

    #[test]
    fn badge_text_preserves_captured_opaque_translucent_and_transparent_ink() {
        for (background, expected) in [
            (gpui::white(), gpui::black()),
            (gpui::white().opacity(0.5), gpui::black()),
            (gpui::white().opacity(0.0), gpui::black()),
            (gpui::black(), gpui::white()),
            (gpui::black().opacity(0.5), gpui::white()),
            (gpui::black().opacity(0.0), gpui::white()),
        ] {
            let mut app = gpui::TestAppContext::single();
            let mut theme = liora_theme::Theme::dark();
            theme.primary.base = background;
            app.update(|cx| liora_core::init_liora(cx, theme));
            let handle = app.open_window(gpui::size(px(120.0), px(80.0)), |_, _| FilledBadge);
            let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
            window.update(|window, cx| {
                window.draw(cx);
                // An inherited underline exposes the actual rendered text color.
                let underlines = window.painted_underlines();
                assert!(!underlines.is_empty(), "the badge value must be painted");
                assert!(underlines.iter().all(|line| line.color == expected));
            });
            app.quit();
        }
    }

    #[test]
    fn numeric_cap_preserves_text_and_handles_large_counts() {
        for (value, max, expected) in [
            ("200", Some(99), "99+"),
            ("99", Some(99), "99"),
            ("+000100", Some(99), "99+"),
            ("00099", Some(99), "00099"),
            ("0", Some(99), "0"),
            ("-50", Some(99), "-50"),
            ("100", None, "100"),
            ("New", Some(99), "New"),
            ("999999999999x", Some(99), "999999999999x"),
            ("-2147483649", Some(-1), "-2147483649"),
            ("2147483648", Some(99), "99+"),
            ("+4294967295", Some(99), "99+"),
            ("340282366920938463463374607431768211455", Some(99), "99+"),
        ] {
            assert_eq!(display_value(Some(value.into()), max), expected, "{value}");
        }
    }

    #[test]
    fn marker_metadata_uses_displayed_value_and_stable_identity() {
        let theme = liora_theme::Theme::light();
        let (first_id, first_node) =
            exported(number_marker("7".into(), theme.primary.base, &theme));
        let (updated_id, updated_node) =
            exported(number_marker("8".into(), theme.primary.base, &theme));

        assert_eq!(updated_id, first_id);
        assert_eq!(first_node.role(), gpui::Role::Label);
        assert_eq!(first_node.value(), Some("7"));
        assert_eq!(updated_node.value(), Some("8"));
    }

    #[test]
    fn dot_marker_is_decorative_without_a_label_and_uses_caller_wording_when_labeled() {
        let theme = liora_theme::Theme::light();
        let decorative = dot_marker(None, theme.info.base, &theme);
        assert!(decorative.a11y_role().is_none());
        let mut decorative_node = Node::new(gpui::Role::Label);
        decorative.write_a11y_info(&mut decorative_node);
        assert_eq!(decorative_node.label(), None);
        assert_eq!(decorative_node.value(), None);

        let (_, node) = exported(dot_marker(
            Some("Query has updates".into()),
            theme.info.base,
            &theme,
        ));
        assert_eq!(node.role(), gpui::Role::Label);
        assert_eq!(node.label(), Some("Query has updates"));
    }

    struct BadgeSurface {
        first_value: &'static str,
        first_hidden: bool,
        first_activations: Rc<Cell<usize>>,
        second_activations: Rc<Cell<usize>>,
    }

    fn sibling_badge(
        id: &'static str,
        value: &'static str,
        hidden: bool,
        activations: Rc<Cell<usize>>,
    ) -> Badge {
        Badge::new(
            div()
                .child(
                    Button::new("Count")
                        .id("same-child")
                        .on_click(move |_, _, _| activations.set(activations.get() + 1)),
                )
                .debug_selector(move || format!("badge-child:{id}")),
        )
        .id(id)
        .value(value)
        .hidden(hidden)
    }

    impl Render for BadgeSurface {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            Space::new()
                .child(sibling_badge(
                    "first-badge",
                    self.first_value,
                    self.first_hidden,
                    self.first_activations.clone(),
                ))
                .child(sibling_badge(
                    "second-badge",
                    "4",
                    false,
                    self.second_activations.clone(),
                ))
        }
    }

    fn press(
        window: &mut gpui::VisualTestContext,
        key: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        window.simulate_keystrokes(key);
        window.update(|window, cx| -> Result<(), Box<dyn std::error::Error>> {
            let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os)?;
            window.dispatch_event(
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                cx,
            );
            window.draw(cx);
            Ok(())
        })
    }

    struct LimitedBadgeSurface {
        value: &'static str,
    }

    impl Render for LimitedBadgeSurface {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            Space::new()
                .child(
                    Badge::new(div().size(px(32.0)))
                        .id("limited-count")
                        .value(self.value)
                        .max(99),
                )
                .child(
                    Badge::new(div().size(px(32.0)))
                        .id("capped-reference")
                        .value("99+"),
                )
        }
    }

    #[gpui::test]
    fn public_count_update_renders_the_capped_value_width(cx: &mut TestAppContext) {
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            cx.update(crate::init_liora);
            let (root, mut window) = cx.add_window_view(|_, _| LimitedBadgeSurface { value: "7" });
            window.update(|window, cx| window.draw(cx));

            let marker = window
                .debug_bounds("badge-marker:Name(\"limited-count\")")
                .ok_or("public Badge should render a count marker")?;
            let capped_reference = window
                .debug_bounds("badge-marker:Name(\"capped-reference\")")
                .ok_or("public uncapped Badge should render the reference count")?;
            assert!(marker.size.width < capped_reference.size.width);
            root.update(&mut window, |surface, cx| {
                surface.value = "1000";
                cx.notify();
            });
            window.update(|window, cx| window.draw(cx));
            let capped_marker = window
                .debug_bounds("badge-marker:Name(\"limited-count\")")
                .ok_or("public Badge should keep the count marker after update")?;

            assert_eq!(capped_marker.size.width, capped_reference.size.width);
            cx.quit();
            Ok(())
        })();
        assert!(result.is_ok(), "{result:?}");
    }

    #[gpui::test]
    fn marker_overlap_click_activates_only_its_child_and_stays_usable_when_hidden(
        cx: &mut TestAppContext,
    ) {
        marker_overlap_click_activates_only_its_child_and_stays_usable_when_hidden_inner(cx)
            .expect("badge marker overlap test failed");
    }

    fn marker_overlap_click_activates_only_its_child_and_stays_usable_when_hidden_inner(
        cx: &mut TestAppContext,
    ) -> Result<(), Box<dyn std::error::Error>> {
        cx.update(crate::init_liora);
        let first_activations = Rc::new(Cell::new(0));
        let second_activations = Rc::new(Cell::new(0));
        let (root, mut window) = cx.add_window_view(|_, _| BadgeSurface {
            first_value: "7",
            first_hidden: false,
            first_activations: first_activations.clone(),
            second_activations: second_activations.clone(),
        });
        window.update(|window, cx| window.draw(cx));

        let first_button = window
            .debug_bounds("badge-child:first-badge")
            .ok_or("first child Button bounds missing")?;
        let marker = window
            .debug_bounds("badge-marker:Name(\"first-badge\")")
            .ok_or("first badge marker bounds missing")?;
        let second_button = window
            .debug_bounds("badge-child:second-badge")
            .ok_or("sibling Button bounds missing")?;
        assert!(second_button.origin.x > first_button.origin.x);
        let overlap = first_button.intersect(&marker);
        assert!(
            !overlap.is_empty(),
            "marker must overlap its wrapped Button"
        );

        window.simulate_click(overlap.center(), gpui::Modifiers::none());
        window.update(|window, cx| window.draw(cx));
        assert_eq!(first_activations.get(), 1);
        assert_eq!(second_activations.get(), 0);

        root.update(&mut window, |surface, cx| {
            surface.first_hidden = true;
            cx.notify();
        });
        window.update(|window, cx| window.draw(cx));
        assert_eq!(
            window.debug_bounds("badge-marker:Name(\"first-badge\")"),
            None
        );
        let first_button = window
            .debug_bounds("badge-child:first-badge")
            .ok_or("hidden badge retains its child Button bounds")?;
        assert!(first_button.contains(&overlap.center()));
        window.simulate_click(overlap.center(), gpui::Modifiers::none());
        window.update(|window, cx| window.draw(cx));
        assert_eq!(first_activations.get(), 2);
        assert_eq!(second_activations.get(), 0);
        cx.quit();
        Ok(())
    }

    #[gpui::test]
    fn sibling_children_keep_focus_and_actions_across_count_updates_and_hiding(
        cx: &mut TestAppContext,
    ) {
        sibling_children_keep_focus_and_actions_across_count_updates_and_hiding_inner(cx)
            .expect("badge sibling focus test failed");
    }

    fn sibling_children_keep_focus_and_actions_across_count_updates_and_hiding_inner(
        cx: &mut TestAppContext,
    ) -> Result<(), Box<dyn std::error::Error>> {
        cx.update(crate::init_liora);
        let first_activations = Rc::new(Cell::new(0));
        let second_activations = Rc::new(Cell::new(0));
        let (root, mut window) = cx.add_window_view(|_, _| BadgeSurface {
            first_value: "7",
            first_hidden: false,
            first_activations: first_activations.clone(),
            second_activations: second_activations.clone(),
        });
        window.update(|window, cx| {
            window.draw(cx);
            window.focus_next(cx);
        });
        window.update(|window, cx| window.draw(cx));
        assert!(
            window
                .debug_bounds("badge-marker:Name(\"first-badge\")")
                .is_some()
        );
        assert!(
            window
                .debug_bounds("badge-marker:Name(\"second-badge\")")
                .is_some()
        );
        let first_focus = window
            .update(|window, cx| window.focused(cx))
            .expect("first Button should receive focus");

        // The marker can grow to the left, but its anchor and both hit targets must stay put.
        let first = window
            .debug_bounds("badge-child:first-badge")
            .ok_or("first child missing")?;
        let second = window
            .debug_bounds("badge-child:second-badge")
            .ok_or("second child missing")?;
        let initial = window
            .debug_bounds("badge-marker:Name(\"first-badge\")")
            .ok_or("marker missing")?;
        for value in ["9", "10", "99", "100", "1000", "7"] {
            root.update(&mut window, |surface, cx| {
                surface.first_value = value;
                cx.notify();
            });
            window.update(|window, cx| window.draw(cx));
            let marker = window
                .debug_bounds("badge-marker:Name(\"first-badge\")")
                .ok_or("updated marker missing")?;
            assert_eq!(marker.top(), initial.top());
            assert_eq!(marker.right(), initial.right());
            if value.len() > 1 {
                assert!(marker.left() < initial.left());
            } else if value == "7" {
                assert_eq!(marker, initial);
            }
            assert_eq!(window.debug_bounds("badge-child:first-badge"), Some(first));
            assert_eq!(
                window.debug_bounds("badge-child:second-badge"),
                Some(second)
            );
            assert!(window.update(|window, _| first_focus.is_focused(window)));
        }

        window.simulate_keystrokes("tab");
        window.update(|window, cx| window.draw(cx));
        let second_focus = window
            .update(|window, cx| window.focused(cx))
            .expect("Tab should focus the sibling Button");
        assert_ne!(second_focus, first_focus);

        root.update(&mut window, |surface, cx| {
            surface.first_hidden = true;
            cx.notify();
        });
        window.update(|window, cx| window.draw(cx));
        assert_eq!(
            window.update(|window, cx| window.focused(cx)),
            Some(second_focus)
        );
        assert!(
            window
                .debug_bounds("badge-marker:Name(\"first-badge\")")
                .is_none()
        );
        assert!(
            window
                .debug_bounds("badge-marker:Name(\"second-badge\")")
                .is_some()
        );
        press(&mut window, "enter")?;
        assert_eq!(first_activations.get(), 0);
        assert_eq!(second_activations.get(), 1);

        window.simulate_keystrokes("shift-tab");
        window.update(|window, cx| window.draw(cx));
        assert_eq!(
            window.update(|window, cx| window.focused(cx)),
            Some(first_focus.clone())
        );
        press(&mut window, "enter")?;
        assert_eq!(first_activations.get(), 1);
        assert_eq!(second_activations.get(), 1);
        cx.quit();
        Ok(())
    }
}
