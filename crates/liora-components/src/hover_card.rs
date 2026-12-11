//! Hover Card module
//!
//! This public module implements the Liora hover-card preview wrapper for lightweight hover-triggered context. It keeps the reusable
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

use crate::{Popover, PopoverView};
use gpui::{
    AnyElement, App, Context, IntoElement, ParentElement, Pixels, RenderOnce, SharedString,
    ViewElement as Component, Window, div, px,
};
use liora_core::Placement;
use std::sync::Arc;

type HoverCardContent = dyn Fn(&mut Window, &mut Context<PopoverView>) -> AnyElement + 'static;

/// Hover-card facade over Popover for profile/link previews
pub struct HoverCard {
    trigger: AnyElement,
    content: Arc<HoverCardContent>,
    placement: Placement,
    offset: Pixels,
    trigger_id: Option<SharedString>,
}

impl HoverCard {
    /// Creates a hover-card with default placeholder content
    pub fn new(trigger: impl IntoElement) -> Self {
        Self {
            trigger: trigger.into_any_element(),
            content: Arc::new(|_, _| div().child("Hover card").into_any_element()),
            placement: Placement::Top,
            offset: px(8.0),
            trigger_id: None,
        }
    }

    /// Sets the preview content callback
    pub fn content<F, E>(mut self, content: F) -> Self
    where
        F: Fn(&mut Window, &mut Context<PopoverView>) -> E + 'static,
        E: IntoElement,
    {
        self.content = Arc::new(move |window, cx| content(window, cx).into_any_element());
        self
    }

    /// Selects the popup placement
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Sets the offset from the trigger
    pub fn offset(mut self, offset: impl Into<Pixels>) -> Self {
        self.offset = offset.into();
        self
    }

    /// Assigns a stable trigger id forwarded to the underlying popover
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.trigger_id = Some(id.into());
        self
    }
}

impl IntoElement for HoverCard {
    type Element = Component<Self>;
    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

impl RenderOnce for HoverCard {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let content = self.content.clone();
        let popover = Popover::new(self.trigger)
            .content(move |window, cx| content(window, cx))
            .placement(self.placement)
            .offset(self.offset)
            .open_on_hover(true)
            .close_on_click_outside(true);

        if let Some(trigger_id) = self.trigger_id {
            popover.id(trigger_id)
        } else {
            popover
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hover_card_tracks_placement() {
        let card = HoverCard::new(div()).placement(Placement::Bottom);
        assert_eq!(card.placement, Placement::Bottom);
    }

    #[test]
    fn hover_escape_preserves_unrelated_editor_focus() -> Result<(), Box<dyn std::error::Error>> {
        use gpui::prelude::*;
        use gpui::{AppContext, Entity, Focusable, Render, TestAppContext, VisualTestContext};

        struct Surface {
            editor: Entity<crate::Input>,
        }
        impl Render for Surface {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .child(self.editor.clone())
                    .child(
                        HoverCard::new(
                            div()
                                .id("hover-target")
                                .debug_selector(|| "hover-target".into())
                                .w(px(180.0))
                                .h(px(32.0))
                                .child("Preview"),
                        )
                        .id("hover-escape")
                        .content(|_, _| div().child("Read-only preview")),
                    )
                    .child(crate::PortalLayer)
            }
        }

        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let handle = app.open_window(gpui::size(px(600.0), px(400.0)), |_, cx| Surface {
            editor: cx.new(|cx| crate::Input::new("Keep editing", cx)),
        });
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        let editor_focus = handle.read_with(&app, |view, cx| view.editor.focus_handle(cx))?;
        window.update(|window, cx| {
            editor_focus.focus(window, cx);
            window.refresh();
            window.draw(cx).clear(cx);
        });
        let bounds = window
            .debug_bounds("hover-target")
            .ok_or_else(|| std::io::Error::other("native hover target has no painted bounds"))?;
        window.simulate_mouse_move(bounds.center(), None, gpui::Modifiers::none());
        window.update(|window, cx| {
            window.draw(cx).clear(cx);
            assert!(liora_core::is_popover_active(&"hover-escape".into(), cx));
            assert!(editor_focus.is_focused(window), "hover stole editor focus");
        });
        window.simulate_keystrokes("ctrl-escape");
        window.update(|_, cx| {
            assert!(
                liora_core::is_popover_active(&"hover-escape".into(), cx),
                "modified Escape dismissed the preview"
            );
        });
        let other = app.open_window(gpui::size(px(200.0), px(100.0)), |_, _| gpui::Empty);
        let mut other_window = VisualTestContext::from_window(other.into(), &app);
        other_window.update(|window, cx| {
            window.draw(cx).clear(cx);
        });
        other_window.simulate_keystrokes("escape");
        window.update(|_, cx| {
            assert!(
                liora_core::is_popover_active(&"hover-escape".into(), cx),
                "another window dismissed the preview"
            );
        });
        window.simulate_keystrokes("escape");
        window.update(|window, cx| {
            assert!(
                !liora_core::is_popover_active(&"hover-escape".into(), cx),
                "Escape did not dismiss a read-only hover preview"
            );
            assert!(
                editor_focus.is_focused(window),
                "dismissal stole editor focus"
            );
        });
        app.quit();
        Ok(())
    }

    #[test]
    fn hover_card_pointer_traversal_closes_outside_and_reopens()
    -> Result<(), Box<dyn std::error::Error>> {
        use gpui::prelude::*;
        use gpui::{Context, Render, TestAppContext, VisualTestContext};
        use liora_core::{is_popover_active, render_active_popover_in_window};

        struct Surface;

        impl Render for Surface {
            fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                render_active_popover_in_window(window, cx);
                div()
                    .relative()
                    .size_full()
                    .child(
                        div().absolute().left(px(80.0)).top(px(40.0)).child(
                            HoverCard::new(
                                div()
                                    .debug_selector(|| "hover-traversal-trigger".into())
                                    .w(px(180.0))
                                    .h(px(32.0))
                                    .child("Hover me"),
                            )
                            .id("hover-traversal")
                            .placement(Placement::Bottom)
                            .content(|_, _| div().w(px(120.0)).h(px(64.0)).child("Preview")),
                        ),
                    )
                    .child(crate::PortalLayer)
            }
        }

        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let handle = app.open_window(gpui::size(px(600.0), px(400.0)), |_, _| Surface);
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.draw(cx).clear(cx));
        let popover_id = "hover-traversal".into();
        assert!(!window.update(|_, cx| is_popover_active(&popover_id, cx)));

        let trigger = window
            .debug_bounds("hover-traversal-trigger")
            .ok_or_else(|| std::io::Error::other("hover trigger has no painted bounds"))?;
        window.simulate_mouse_move(trigger.center(), None, gpui::Modifiers::none());
        window.update(|window, cx| window.draw(cx).clear(cx));
        assert!(window.update(|_, cx| is_popover_active(&popover_id, cx)));

        let popup = window
            .debug_bounds("liora-popover-content")
            .ok_or_else(|| std::io::Error::other("hover popup has no painted bounds"))?;
        let popup_top = popup.top();
        let popup_left = popup.left();
        let popup_right = popup.right();
        let popup_bottom = popup.bottom();
        assert_eq!(popup_top - trigger.bottom(), px(8.0));
        assert!(trigger.left() >= px(0.0) && trigger.right() <= px(600.0));
        assert!(trigger.top() >= px(0.0) && trigger.bottom() <= px(400.0));
        assert!(popup_left >= px(0.0) && popup_right <= px(600.0));
        assert!(popup_top >= px(0.0) && popup_bottom <= px(400.0));

        let gap = gpui::point(trigger.center().x, trigger.bottom() + px(4.0));
        assert!(gap.y > trigger.bottom() && gap.y < popup_top);
        window.simulate_mouse_move(gap, None, gpui::Modifiers::none());
        window.update(|window, cx| window.draw(cx).clear(cx));
        assert!(window.update(|_, cx| is_popover_active(&popover_id, cx)));

        window.simulate_mouse_move(popup.center(), None, gpui::Modifiers::none());
        window.update(|window, cx| window.draw(cx).clear(cx));
        assert!(window.update(|_, cx| is_popover_active(&popover_id, cx)));

        let leave = gpui::point(px(550.0), px(350.0));
        assert!(leave.x < px(600.0) && leave.y < px(400.0));
        assert!(leave.x > popup_right + px(12.0) || leave.y > popup_bottom + px(12.0));
        window.simulate_mouse_move(leave, None, gpui::Modifiers::none());
        window.update(|window, cx| window.draw(cx).clear(cx));
        assert!(!window.update(|_, cx| is_popover_active(&popover_id, cx)));

        window.simulate_mouse_move(trigger.center(), None, gpui::Modifiers::none());
        window.update(|window, cx| window.draw(cx).clear(cx));
        assert!(window.update(|_, cx| is_popover_active(&popover_id, cx)));
        let popup = window
            .debug_bounds("liora-popover-content")
            .ok_or_else(|| std::io::Error::other("reopened popup has no painted bounds"))?;
        let popup_top = popup.top();
        let popup_left = popup.left();
        let popup_right = popup.right();
        let outside_click = gpui::point(trigger.left() - px(4.0), trigger.bottom() + px(4.0));
        assert!(outside_click.x >= px(0.0) && outside_click.y >= px(0.0));
        assert!(outside_click.x < trigger.left() || outside_click.x > trigger.right());
        assert!(outside_click.x < popup_left || outside_click.x > popup_right);
        assert!(outside_click.y > trigger.bottom() && outside_click.y < popup_top);
        assert!(outside_click.x >= trigger.left() - px(12.0));
        window.simulate_mouse_move(outside_click, None, gpui::Modifiers::none());
        window.update(|window, cx| window.draw(cx).clear(cx));
        assert!(window.update(|_, cx| is_popover_active(&popover_id, cx)));
        window.simulate_mouse_down(
            outside_click,
            gpui::MouseButton::Left,
            gpui::Modifiers::none(),
        );
        window.update(|window, cx| window.draw(cx).clear(cx));
        assert!(!window.update(|_, cx| is_popover_active(&popover_id, cx)));
        app.quit();
        Ok(())
    }

    #[test]
    fn hover_card_tracks_stable_id_for_tests_and_downstream() {
        let card = HoverCard::new(div()).id("profile-hover");
        assert_eq!(card.trigger_id.as_deref(), Some("profile-hover"));
    }
}
