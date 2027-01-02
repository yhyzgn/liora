//! Alert module.
//!
//! This public module implements the Liora status messaging component for inline feedback and contextual notices. It keeps the reusable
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
    App, ElementId, IntoElement, RenderOnce, SharedString, ViewElement as Component, Window, div,
    prelude::*, px,
};
use liora_core::Config;
use liora_icons::Icon;
use liora_icons_lucide::IconName;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
/// Options that control alert type behavior.
pub enum AlertType {
    #[default]
    /// Uses informational semantic color tokens.
    Info,
    /// Uses success semantic color tokens.
    Success,
    /// Uses warning semantic color tokens.
    Warning,
    /// Reports a error failure.
    Error,
}

/// Fluent native GPUI component for rendering Liora alert.
pub struct Alert {
    id: Option<ElementId>,
    title: SharedString,
    description: Option<SharedString>,
    alert_type: AlertType,
    closable: bool,
    show_icon: bool,
    on_close: Option<Box<dyn Fn(&mut Window, &mut App) + 'static>>,
}

impl Alert {
    /// Creates `Alert` initialized from the supplied title.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            id: None,
            title: title.into(),
            description: None,
            alert_type: AlertType::Info,
            closable: false,
            show_icon: true,
            on_close: None,
        }
    }

    /// Sets a stable element ID. Give sibling closable alerts distinct IDs when
    /// they share the same ancestor ID scope.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets secondary descriptive text shown below the primary label.
    pub fn description(mut self, desc: impl Into<SharedString>) -> Self {
        self.description = Some(desc.into());
        self
    }

    /// Selects the alert semantic tone used for color and icon styling.
    pub fn alert_type(mut self, t: AlertType) -> Self {
        self.alert_type = t;
        self
    }

    /// Shows the close affordance.
    pub fn closable(mut self, c: bool) -> Self {
        self.closable = c;
        self
    }

    /// Configures whether icon is visible in the rendered component.
    pub fn show_icon(mut self, s: bool) -> Self {
        self.show_icon = s;
        self
    }

    /// Registers a callback that runs when close occurs.
    pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Box::new(f));
        self
    }
}

impl RenderOnce for Alert {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();

        // Tint and foreground are separate tokens. The base warning orange on its
        // own tint has too little contrast for either the title or the close icon.
        use crate::TagType;
        let (palette, icon_name) = match self.alert_type {
            AlertType::Info => (TagType::Info, IconName::Info),
            AlertType::Success => (TagType::Success, IconName::Check),
            AlertType::Warning => (TagType::Warning, IconName::TriangleAlert),
            AlertType::Error => (TagType::Danger, IconName::CircleX),
        };

        let (tint, ink) = palette.subtle_colors(&theme);

        let mut root = div()
            .flex()
            .flex_row()
            .items_center()
            .gap_3()
            .p_3()
            .bg(tint.opacity(0.1))
            .text_color(ink)
            .border_1()
            .border_color(tint.opacity(0.32))
            .rounded(px(theme.radius.md))
            .when(self.show_icon, |s| {
                s.child(Icon::new(icon_name).size(px(20.0)).color(ink))
            })
            .child(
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
                            .min_h(px(20.0))
                            .font_weight(gpui::FontWeight::BOLD)
                            .whitespace_normal()
                            .child(self.title),
                    )
                    .when_some(self.description, |s, d| {
                        s.child(
                            div()
                                .text_sm()
                                .whitespace_normal()
                                .text_color(theme.neutral.text_2)
                                .child(d),
                        )
                    }),
            )
            .when(self.closable, |s| {
                let on_close = self.on_close;
                s.child(
                    div()
                        .id("close-btn")
                        .debug_selector(|| "alert-close".to_string())
                        .tab_index(0)
                        .cursor_pointer()
                        .role(gpui::Role::Button)
                        // Preserve the full pointer target when a long description wraps.
                        .flex_none()
                        .size(px(24.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(theme.radius.md))
                        .hover(move |style| style.bg(tint.opacity(0.12)))
                        .active(move |style| style.bg(tint.opacity(0.22)))
                        .border_2()
                        .border_color(theme.primary.base.opacity(0.0))
                        .focus_visible(move |style| style.border_color(theme.primary.base))
                        .aria_label(liora_core::locales::tr(
                            cx,
                            liora_core::locales::common::close,
                        ))
                        .child(Icon::new(IconName::X).size(px(14.0)).color(ink))
                        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_key_down(|event, window, cx| {
                            let modifiers = event.keystroke.modifiers;
                            if event.keystroke.key == "tab"
                                && !modifiers.control
                                && !modifiers.alt
                                && !modifiers.platform
                                && !modifiers.function
                            {
                                if modifiers.shift {
                                    window.focus_prev(cx);
                                } else {
                                    window.focus_next(cx);
                                }
                                cx.stop_propagation();
                            } else if !modifiers.modified()
                                && matches!(event.keystroke.key.as_str(), "enter" | "space")
                            {
                                cx.stop_propagation();
                            }
                        })
                        .on_click(move |event, window, cx| {
                            // Ignore non-left or mismatched mouse releases so right-clicks
                            // never dismiss alerts unexpectedly.
                            if let gpui::ClickEvent::Mouse(click) = event
                                && (click.down.button != gpui::MouseButton::Left
                                    || click.up.button != gpui::MouseButton::Left)
                            {
                                return;
                            }
                            if let Some(on_close) = &on_close {
                                on_close(window, cx);
                            }
                            cx.stop_propagation();
                        }),
                )
            });
        root.interactivity().element_id = self.id;
        root
    }
}

impl IntoElement for Alert {
    type Element = Component<Self>;
    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::Cell, rc::Rc};

    #[test]
    fn alert_uses_semantic_ink_over_its_tinted_background() {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        app.add_empty_window().update(|window, cx| {
            // These inks already have contrast coverage on both normal and selected surfaces.
            for theme in [liora_theme::Theme::light(), liora_theme::Theme::dark()] {
                cx.global_mut::<Config>().theme = theme.clone();
                for (kind, palette) in [
                    (AlertType::Info, crate::TagType::Info),
                    (AlertType::Success, crate::TagType::Success),
                    (AlertType::Warning, crate::TagType::Warning),
                    (AlertType::Error, crate::TagType::Danger),
                ] {
                    let mut element = Alert::new("Status")
                        .alert_type(kind)
                        .render(window, cx)
                        .into_any_element();
                    let root = element.downcast_mut::<gpui::Div>().unwrap();
                    assert_eq!(
                        root.text_style().color,
                        Some(palette.subtle_colors(&theme).1)
                    );
                }
            }
        });
        app.quit();
    }

    #[test]
    fn host_dismissal_moves_the_following_content_once() {
        struct Host {
            visible: bool,
            positions: Rc<std::cell::RefCell<Vec<gpui::Pixels>>>,
        }
        impl gpui::Render for Host {
            fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
                let positions = self.positions.clone();
                let host = cx.entity();
                div()
                    .w(px(240.))
                    .flex()
                    .flex_col()
                    .gap_3()
                    .when(self.visible, |container| {
                        container.child(
                            Alert::new("Check the file before sharing")
                                .id("first")
                                .closable(true)
                                .description("Keep a copy for the next review.")
                                .on_close(move |_, cx| {
                                    host.update(cx, |host, cx| {
                                        host.visible = false;
                                        cx.notify();
                                    })
                                }),
                        )
                    })
                    .child(Alert::new("Next").show_icon(false))
                    .on_children_prepainted(move |bounds, _, _| {
                        // Count distinct positions, not the number of paints the host requests.
                        let top = bounds.last().unwrap().top();
                        let mut history = positions.borrow_mut();
                        if history.last() != Some(&top) {
                            history.push(top);
                        }
                    })
            }
        }
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let positions = Rc::new(std::cell::RefCell::new(Vec::new()));
        let handle = app.add_window(|_, _| Host {
            visible: true,
            positions: positions.clone(),
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.draw(cx));
        let close = window.debug_bounds("alert-close").unwrap();
        assert!(close.size.width >= px(24.) && close.right() <= px(240.));
        window.simulate_click(close.center(), gpui::Modifiers::none());
        for _ in 0..3 {
            window.update(|window, cx| window.draw(cx));
        }
        assert_eq!(positions.borrow().len(), 2);
        assert!(positions.borrow()[1] < positions.borrow()[0]);
        app.quit();
    }

    struct AlertSurface {
        closable: bool,
        calls: Rc<Cell<usize>>,
        parent_actions: Rc<Cell<usize>>,
    }

    impl gpui::Render for AlertSurface {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            let calls = self.calls.clone();
            let parent_clicks = self.parent_actions.clone();
            let parent_keys = self.parent_actions.clone();
            div()
                .id("alert-parent")
                .w(px(400.0))
                .on_click(move |_, _, _| parent_clicks.set(parent_clicks.get() + 1))
                .on_key_down(move |_, _, _| parent_keys.set(parent_keys.get() + 1))
                .child(
                    Alert::new("Dismissible warning")
                        .id("dismissible-alert")
                        .closable(self.closable)
                        .on_close(move |_, _| calls.set(calls.get() + 1)),
                )
        }
    }

    struct SiblingAlertSurface {
        first_calls: Rc<Cell<usize>>,
        second_calls: Rc<Cell<usize>>,
        parent_actions: Rc<Cell<usize>>,
    }

    impl gpui::Render for SiblingAlertSurface {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            let first_calls = self.first_calls.clone();
            let second_calls = self.second_calls.clone();
            let parent_actions = self.parent_actions.clone();
            div()
                .id("alert-parent")
                .w(px(400.0))
                .on_click({
                    let parent_actions = parent_actions.clone();
                    move |_, _, _| parent_actions.set(parent_actions.get() + 1)
                })
                .on_key_down({
                    let parent_actions = parent_actions.clone();
                    move |_, _, _| parent_actions.set(parent_actions.get() + 1)
                })
                .child(
                    Alert::new("Dismissible alert")
                        .id("first-alert")
                        .closable(true)
                        .on_close(move |_, _| first_calls.set(first_calls.get() + 1)),
                )
                .child(
                    Alert::new("Dismissible alert")
                        .id("second-alert")
                        .closable(true)
                        .on_close(move |_, _| second_calls.set(second_calls.get() + 1)),
                )
        }
    }

    #[test]
    fn sibling_closers_follow_dispatched_tab_and_shift_tab_without_bubbling() -> TestResult {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let first_calls = Rc::new(Cell::new(0));
        let second_calls = Rc::new(Cell::new(0));
        let parent_actions = Rc::new(Cell::new(0));
        let handle = app.add_window({
            let first_calls = first_calls.clone();
            let second_calls = second_calls.clone();
            let parent_actions = parent_actions.clone();
            move |_, _| SiblingAlertSurface {
                first_calls,
                second_calls,
                parent_actions,
            }
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            window.draw(cx);
        });
        let unfocused_bounds = window
            .debug_bounds("alert-close")
            .ok_or("second close bounds are missing")?;
        window.update(|window, cx| {
            window.focus_next(cx);
        });
        window.update(|window, cx| window.draw(cx));

        window.simulate_keystrokes("tab");
        window.update(|window, cx| window.draw(cx));
        assert_eq!(
            window
                .debug_bounds("alert-close")
                .ok_or("focused second close bounds")?,
            unfocused_bounds,
            "keyboard focus must not change close-control bounds"
        );
        window.simulate_event(crate::gpui_compat::key_down("enter"));
        window.update(|window, cx| {
            let keystroke = gpui::Keystroke::parse_with_os("enter", cx.platform_info().os).unwrap();
            window.dispatch_event(
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                cx,
            );
            window.draw(cx);
        });
        assert_eq!(
            first_calls.get(),
            0,
            "Tab must move to the second close control"
        );
        assert_eq!(
            second_calls.get(),
            1,
            "Enter must close the focused second alert once"
        );

        window.simulate_keystrokes("shift-tab");
        window.update(|window, cx| window.draw(cx));
        window.simulate_event(crate::gpui_compat::key_down("space"));
        window.update(|window, cx| {
            let keystroke = gpui::Keystroke::parse_with_os("space", cx.platform_info().os).unwrap();
            window.dispatch_event(
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                cx,
            );
            window.draw(cx);
        });
        assert_eq!(
            first_calls.get(),
            1,
            "Shift-Tab must return to the first close control"
        );
        assert_eq!(second_calls.get(), 1);
        assert_eq!(
            parent_actions.get(),
            0,
            "close keys and Tab must not bubble"
        );
        app.quit();
        Ok(())
    }

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn release(window: &mut gpui::VisualTestContext, key: &str) -> TestResult {
        window.update(|window, cx| -> TestResult {
            let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os)?;
            window.dispatch_event(
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                cx,
            );
            window.draw(cx);
            Ok(())
        })
    }

    #[test]
    fn stale_space_activation_does_not_close_after_closer_is_removed_and_restored() -> TestResult {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let calls = Rc::new(Cell::new(0));
        let handle = app.add_window({
            let calls = calls.clone();
            move |_, _| AlertSurface {
                closable: true,
                calls,
                parent_actions: Rc::new(Cell::new(0)),
            }
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            window.draw(cx);
            window.focus_next(cx);
            window.draw(cx);
        });
        let old_bounds = window
            .debug_bounds("alert-close")
            .ok_or_else(|| std::io::Error::other("initial close control is missing"))?;

        window.simulate_event(crate::gpui_compat::key_down("space"));
        handle.update(&mut app, |view, _, cx| {
            view.closable = false;
            cx.notify();
        })?;
        window.update(|window, cx| window.draw(cx));
        assert!(window.debug_bounds("alert-close").is_none());
        release(&mut window, "space")?;
        window.simulate_click(old_bounds.center(), gpui::Modifiers::none());
        window.update(|window, cx| window.draw(cx));
        assert_eq!(
            calls.get(),
            0,
            "removed close target must ignore stale activation"
        );

        handle.update(&mut app, |view, _, cx| {
            view.closable = true;
            cx.notify();
        })?;
        window.update(|window, cx| {
            window.draw(cx);
            window.focus_next(cx);
            window.draw(cx);
        });
        let close_bounds = window
            .debug_bounds("alert-close")
            .ok_or_else(|| std::io::Error::other("restored close control is missing"))?;
        window.simulate_event(crate::gpui_compat::key_down("space"));
        assert_eq!(calls.get(), 0, "keyboard close waits for key-up");
        release(&mut window, "space")?;
        assert_eq!(calls.get(), 1, "fresh keyboard activation fires once");
        window.simulate_click(close_bounds.center(), gpui::Modifiers::none());
        window.update(|window, cx| window.draw(cx));
        assert_eq!(calls.get(), 2, "fresh pointer activation fires once");
        app.quit();
        Ok(())
    }

    #[test]
    fn stale_pointer_release_does_not_close_restored_alert() -> TestResult {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let calls = Rc::new(Cell::new(0));
        let handle = app.add_window({
            let calls = calls.clone();
            move |_, _| AlertSurface {
                closable: true,
                calls,
                parent_actions: Rc::new(Cell::new(0)),
            }
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.draw(cx));
        let old_bounds = window
            .debug_bounds("alert-close")
            .ok_or("close control was not painted")?;

        window.simulate_mouse_down(
            old_bounds.center(),
            gpui::MouseButton::Left,
            gpui::Modifiers::none(),
        );
        handle.update(&mut app, |view, _, cx| {
            view.closable = false;
            cx.notify();
        })?;
        window.update(|window, cx| window.draw(cx));
        assert!(window.debug_bounds("alert-close").is_none());
        handle.update(&mut app, |view, _, cx| {
            view.closable = true;
            cx.notify();
        })?;
        window.update(|window, cx| window.draw(cx));
        let restored_bounds = window
            .debug_bounds("alert-close")
            .ok_or("restored close control was not painted")?;
        assert_eq!(restored_bounds, old_bounds);

        window.simulate_mouse_up(
            old_bounds.center(),
            gpui::MouseButton::Left,
            gpui::Modifiers::none(),
        );
        window.update(|window, cx| window.draw(cx));
        assert_eq!(
            calls.get(),
            0,
            "a stale press must not activate the restored close control"
        );

        window.simulate_click(restored_bounds.center(), gpui::Modifiers::none());
        window.update(|window, cx| window.draw(cx));
        assert_eq!(
            calls.get(),
            1,
            "a new press/release pair must activate the restored close control"
        );
        app.quit();
        Ok(())
    }

    #[test]
    fn pointer_close_dispatches_once_without_hiding_or_bubbling() -> TestResult {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let calls = Rc::new(Cell::new(0));
        let parent_actions = Rc::new(Cell::new(0));
        let handle = app.add_window({
            let calls = calls.clone();
            let parent_actions = parent_actions.clone();
            move |_, _| AlertSurface {
                closable: true,
                calls,
                parent_actions,
            }
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.draw(cx));
        let close_bounds = window
            .debug_bounds("alert-close")
            .ok_or("visible close control was not painted")?;
        window.simulate_click(close_bounds.center(), gpui::Modifiers::none());
        window.update(|window, cx| window.draw(cx));
        assert_eq!(
            calls.get(),
            1,
            "pointer close must invoke callback exactly once"
        );
        assert!(
            window.debug_bounds("alert-close").is_some(),
            "callback does not hide Alert itself"
        );
        assert_eq!(parent_actions.get(), 0, "close must not trigger its parent");
        app.quit();
        Ok(())
    }

    #[test]
    fn keyboard_close_dispatches_once_without_hiding_or_bubbling() -> TestResult {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let calls = Rc::new(Cell::new(0));
        let parent_actions = Rc::new(Cell::new(0));
        let handle = app.add_window({
            let calls = calls.clone();
            let parent_actions = parent_actions.clone();
            move |_, _| AlertSurface {
                closable: true,
                calls,
                parent_actions,
            }
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            window.draw(cx);
            window.focus_next(cx);
        });
        window.update(|window, cx| window.draw(cx));
        for (index, key) in ["enter", "space"].into_iter().enumerate() {
            window.simulate_event(crate::gpui_compat::key_down(key));
            assert_eq!(calls.get(), index, "activation waits for native key-up");
            release(&mut window, key)?;
            assert_eq!(calls.get(), index + 1, "{key} invokes close exactly once");
            assert!(
                window.debug_bounds("alert-close").is_some(),
                "parent retains visibility"
            );
            assert_eq!(
                parent_actions.get(),
                0,
                "{key} must not activate its parent"
            );
        }
        app.quit();
        Ok(())
    }
}
