//! Popconfirm module
//!
//! This public module implements the Liora popover confirmation component for guarded actions. It keeps the reusable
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

use crate::{Button, Popover};
use gpui::{
    AnyElement, App, IntoElement, RenderOnce, SharedString, ViewElement as Component, Window, div,
    prelude::*,
};
use liora_core::{Config, Placement, clear_popover};
use liora_icons::Icon;
use liora_icons_lucide::IconName;
use std::sync::Arc;

/// Fluent native GPUI component for rendering Liora popconfirm
pub struct Popconfirm {
    trigger: AnyElement,
    title: SharedString,
    confirm_text: SharedString,
    cancel_text: SharedString,
    on_confirm: Option<Arc<dyn Fn(&mut Window, &mut App) + 'static>>,
    on_cancel: Option<Arc<dyn Fn(&mut Window, &mut App) + 'static>>,
    placement: Placement,
    close_on_click_outside: bool,
    close_on_escape: bool,
    trigger_id: Option<SharedString>,
}

impl Popconfirm {
    /// Creates `Popconfirm` initialized from the supplied trigger
    pub fn new(trigger: impl IntoElement) -> Self {
        Self {
            trigger: trigger.into_any_element(),
            title: SharedString::default(),
            confirm_text: "Confirm".into(),
            cancel_text: "Cancel".into(),
            on_confirm: None,
            on_cancel: None,
            placement: Placement::Top,
            close_on_click_outside: true,
            close_on_escape: true,
            trigger_id: None,
        }
    }

    /// Sets the primary title text displayed by the component
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    /// Sets the confirm text value used by the component
    pub fn confirm_text(mut self, text: impl Into<SharedString>) -> Self {
        self.confirm_text = text.into();
        self
    }

    /// Sets the cancel text value used by the component
    pub fn cancel_text(mut self, text: impl Into<SharedString>) -> Self {
        self.cancel_text = text.into();
        self
    }

    /// Registers a callback that runs when confirm occurs
    pub fn on_confirm(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_confirm = Some(Arc::new(f));
        self
    }

    /// Registers a callback that runs when cancel occurs
    pub fn on_cancel(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_cancel = Some(Arc::new(f));
        self
    }

    /// Selects the popup, label, or overlay placement
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Assigns a stable element id used by GPUI state, hit testing, and automated interaction tests
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.trigger_id = Some(id.into());
        self
    }

    /// Toggles whether the popup closes when escape occurs
    pub fn close_on_escape(mut self, close: bool) -> Self {
        self.close_on_escape = close;
        self
    }

    /// Toggles whether the popup closes when click outside occurs
    pub fn close_on_click_outside(mut self, close: bool) -> Self {
        self.close_on_click_outside = close;
        self
    }
}

impl RenderOnce for Popconfirm {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let title = self.title.clone();
        let confirm_text = self.confirm_text.clone();
        let cancel_text = self.cancel_text.clone();
        let on_confirm = self.on_confirm.clone();
        let on_cancel = self.on_cancel.clone();
        let close_on_click_outside = self.close_on_click_outside;
        let close_on_escape = self.close_on_escape;
        let trigger_id = self
            .trigger_id
            .clone()
            .unwrap_or_else(|| format!("popconfirm-trigger-{}", title).into());
        let popover_id = trigger_id.clone();

        Popover::new(self.trigger)
            .id(trigger_id)
            .placement(self.placement)
            .flush_content()
            .tab_into_content()
            .close_on_click_outside(close_on_click_outside)
            .close_on_escape(close_on_escape)
            .content_with_return_focus(move |opener, _window, cx| {
                // Retained popovers outlive their trigger's render pass. Resolve the
                // same high-contrast ink used for warning text on each popup frame.
                let (_, warning) =
                    crate::tag::TagType::Warning.subtle_colors(&cx.global::<Config>().theme);
                let on_confirm = on_confirm.clone();
                let on_cancel = on_cancel.clone();
                let confirm_text = confirm_text.clone();
                let cancel_text = cancel_text.clone();
                let cancel_popover_id = popover_id.clone();
                let confirm_popover_id = popover_id.clone();

                div()
                    .p_4()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .flex_none()
                                    .debug_selector(move || {
                                        format!("popconfirm-warning-{warning:?}")
                                    })
                                    .child(
                                        Icon::new(IconName::TriangleAlert)
                                            .size(gpui::px(16.0))
                                            .color(warning),
                                    ),
                            )
                            .child(
                                div()
                                    .min_w(gpui::px(0.0))
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .child(title.clone()),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .justify_end()
                            .gap_2()
                            .child({
                                let button = Button::new(cancel_text.clone()).small().on_click(
                                    move |_event, _window, _cx| {
                                        if let Some(ref f) = on_cancel {
                                            f(_window, _cx);
                                        }
                                        clear_popover(&cancel_popover_id, _cx);
                                    },
                                );
                                #[cfg(test)]
                                let button = button.id("popconfirm-cancel");
                                // Reverse the jump into the portal without visiting
                                // unrelated controls between it and its opener.
                                div()
                                    .capture_key_down(move |event, window, cx| {
                                        if event.keystroke.modifiers.shift
                                            && crate::window_frame::is_navigation_tab(
                                                &event.keystroke,
                                            )
                                            && let Some(target) =
                                                opener.as_ref().and_then(|f| f.upgrade())
                                        {
                                            target.focus(window, cx);
                                            cx.stop_propagation();
                                        }
                                    })
                                    .child(button)
                            })
                            .child({
                                let button = Button::new(confirm_text.clone())
                                    .primary()
                                    .small()
                                    .on_click(move |_event, _window, _cx| {
                                        if let Some(ref f) = on_confirm {
                                            f(_window, _cx);
                                        }
                                        clear_popover(&confirm_popover_id, _cx);
                                    });
                                #[cfg(test)]
                                let button = button.id("popconfirm-confirm");
                                button
                            }),
                    )
            })
    }
}

impl IntoElement for Popconfirm {
    type Element = Component<Self>;
    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, Render, TestAppContext, VisualTestContext, px, size};
    use std::{cell::Cell as StdCell, rc::Rc};

    struct Surface {
        confirmed: Rc<StdCell<usize>>,
        cancelled: Rc<StdCell<usize>>,
    }

    impl Render for Surface {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            liora_core::render_active_popover_in_window(window, cx);
            let confirmed = self.confirmed.clone();
            let cancelled = self.cancelled.clone();
            div()
                .size_full()
                .child(
                    Popconfirm::new(Button::new("Open").id("popconfirm-open"))
                        .id("popconfirm-actions")
                        .title("Delete this item?")
                        .on_confirm(move |_, _| confirmed.set(confirmed.get() + 1))
                        .on_cancel(move |_, _| cancelled.set(cancelled.get() + 1)),
                )
                .child(crate::PortalLayer)
        }
    }

    #[test]
    fn pointer_confirm_and_cancel_each_run_once_and_close() -> Result<(), Box<dyn std::error::Error>>
    {
        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let confirmed = Rc::new(StdCell::new(0));
        let cancelled = Rc::new(StdCell::new(0));
        let handle = app.open_window(size(px(500.0), px(300.0)), {
            let confirmed = confirmed.clone();
            let cancelled = cancelled.clone();
            move |_, _| Surface {
                confirmed,
                cancelled,
            }
        });
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.draw(cx));
        let trigger = window
            .debug_bounds("popconfirm-open")
            .ok_or_else(|| std::io::Error::other("Popconfirm trigger was not rendered"))?;

        window.simulate_click(trigger.center(), gpui::Modifiers::none());
        window.update(|window, cx| window.draw(cx));
        assert!(
            window.update(|_, cx| liora_core::is_popover_active(&"popconfirm-actions".into(), cx))
        );
        let confirm = window
            .debug_bounds("popconfirm-confirm")
            .ok_or_else(|| std::io::Error::other("Confirm action was not rendered"))?;
        window.simulate_click(confirm.center(), gpui::Modifiers::none());
        window.update(|window, cx| window.draw(cx));
        assert_eq!(confirmed.get(), 1);
        assert_eq!(cancelled.get(), 0);
        assert!(
            !window.update(|_, cx| liora_core::is_popover_active(&"popconfirm-actions".into(), cx))
        );

        window.simulate_click(trigger.center(), gpui::Modifiers::none());
        window.update(|window, cx| window.draw(cx));
        assert!(
            window.update(|_, cx| liora_core::is_popover_active(&"popconfirm-actions".into(), cx))
        );
        let cancel = window
            .debug_bounds("popconfirm-cancel")
            .ok_or_else(|| std::io::Error::other("Cancel action was not rendered"))?;
        window.simulate_click(cancel.center(), gpui::Modifiers::none());
        window.update(|window, cx| window.draw(cx));
        assert_eq!(confirmed.get(), 1);
        assert_eq!(cancelled.get(), 1);
        assert!(
            !window.update(|_, cx| liora_core::is_popover_active(&"popconfirm-actions".into(), cx))
        );
        app.quit();
        Ok(())
    }

    #[test]
    fn keyboard_cancel_closes_and_restores_trigger_focus() -> Result<(), Box<dyn std::error::Error>>
    {
        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let confirmed = Rc::new(StdCell::new(0));
        let cancelled = Rc::new(StdCell::new(0));
        let handle = app.open_window(size(px(500.0), px(300.0)), {
            let confirmed = confirmed.clone();
            let cancelled = cancelled.clone();
            move |_, _| Surface {
                confirmed,
                cancelled,
            }
        });
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.draw(cx));
        let trigger = window
            .debug_bounds("popconfirm-open")
            .ok_or_else(|| std::io::Error::other("Popconfirm trigger was not rendered"))?;
        let trigger_focus = window.update(|window, cx| {
            window.focus_next(cx);
            window
                .focused(cx)
                .ok_or_else(|| std::io::Error::other("Popconfirm trigger was not focusable"))
        })?;

        let press = |window: &mut VisualTestContext, key: &str| {
            window.simulate_keystrokes(key);
            window.update(|window, cx| {
                let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os)
                    .expect("test keystroke must parse");
                window.dispatch_event(
                    gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                    cx,
                );
            });
            window.update(|window, cx| window.draw(cx));
        };

        press(&mut window, "enter");
        assert!(
            window.update(|_, cx| {
                liora_core::is_popover_active(&"popconfirm-actions".into(), cx)
            })
        );
        assert!(window.debug_bounds("popconfirm-cancel").is_some());
        press(&mut window, "tab");
        press(&mut window, "enter");

        assert_eq!(confirmed.get(), 0);
        assert_eq!(cancelled.get(), 1);
        assert!(
            !window.update(|_, cx| {
                liora_core::is_popover_active(&"popconfirm-actions".into(), cx)
            })
        );
        window.update(|window, _| {
            assert!(
                trigger_focus.is_focused(window),
                "keyboard cancel must restore focus to the trigger"
            );
        });
        assert!(trigger.size.width > px(0.0) && trigger.size.height > px(0.0));
        app.quit();
        Ok(())
    }
}
