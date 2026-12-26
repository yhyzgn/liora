//! Page Header module.
//!
//! This public module implements the Liora page header component with title, back action, and footer slots. It keeps the reusable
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
    AnyElement, App, ElementId, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, px,
};
use liora_core::Config;
use liora_icons::Icon;
use liora_icons_lucide::IconName;

/// Fluent native GPUI component for rendering Liora page header.
pub struct PageHeader {
    id: ElementId,
    title: SharedString,
    sub_title: Option<SharedString>,
    back_icon: Option<IconName>,
    on_back: Option<Box<dyn Fn(&mut Window, &mut App) + 'static>>,
    extra: Option<Box<dyn Fn(&mut Window, &mut App) -> AnyElement + 'static>>,
    content: Option<Box<dyn Fn(&mut Window, &mut App) -> AnyElement + 'static>>,
    footer: Option<Box<dyn Fn(&mut Window, &mut App) -> AnyElement + 'static>>,
}

impl PageHeader {
    /// Creates `PageHeader` initialized from the supplied title.
    #[track_caller]
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            id: std::panic::Location::caller().into(),
            title: title.into(),
            sub_title: None,
            back_icon: Some(IconName::ArrowLeft),
            on_back: None,
            extra: None,
            content: None,
            footer: None,
        }
    }

    /// Sets a stable identity for page headers built by the same factory or loop.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the sub title displayed or consumed by the component.
    pub fn sub_title(mut self, sub_title: impl Into<SharedString>) -> Self {
        self.sub_title = Some(sub_title.into());
        self
    }

    /// Sets the back icon rendered by the component.
    pub fn back_icon(mut self, icon: IconName) -> Self {
        self.back_icon = Some(icon);
        self
    }

    /// Registers a callback that runs when back occurs.
    pub fn on_back(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_back = Some(Box::new(f));
        self
    }

    /// Sets the extra value used by the component.
    pub fn extra<F>(mut self, f: F) -> Self
    where
        F: Fn(&mut Window, &mut App) -> AnyElement + 'static,
    {
        self.extra = Some(Box::new(f));
        self
    }

    /// Sets the rendered content element or text for this component.
    pub fn content<F>(mut self, f: F) -> Self
    where
        F: Fn(&mut Window, &mut App) -> AnyElement + 'static,
    {
        self.content = Some(Box::new(f));
        self
    }

    /// Sets the footer value used by the component.
    pub fn footer<F>(mut self, f: F) -> Self
    where
        F: Fn(&mut Window, &mut App) -> AnyElement + 'static,
    {
        self.footer = Some(Box::new(f));
        self
    }
}

impl RenderOnce for PageHeader {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (card, hover, text_1, text_3, border, primary) = {
            let theme = &cx.global::<Config>().theme;
            (
                theme.neutral.card,
                theme.neutral.hover,
                theme.neutral.text_1,
                theme.neutral.text_3,
                theme.neutral.border,
                theme.primary.base,
            )
        };

        div()
            .id(self.id)
            .flex()
            .flex_col()
            .w_full()
            .p_4()
            .gap_4()
            .bg(card)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_3()
                            // Back Button
                            .when_some(self.back_icon, |s, icon| {
                                s.child(
                                    div()
                                        .id("back-btn")
                                        .debug_selector(|| "page-header-back".to_string())
                                        .when(self.on_back.is_some(), |back| {
                                            back.tab_index(0)
                                                .role(gpui::Role::Button)
                                                .aria_label("Back")
                                                .focus_visible(|style| {
                                                    style.shadow(vec![
                                                        gpui::BoxShadow::new(
                                                            px(0.0),
                                                            px(0.0),
                                                            primary,
                                                        )
                                                        .spread_radius(px(2.0)),
                                                    ])
                                                })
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
                                                        window.prevent_default();
                                                        cx.stop_propagation();
                                                    } else if !modifiers.modified()
                                                        && matches!(
                                                            event.keystroke.key.as_str(),
                                                            "enter" | "space"
                                                        )
                                                    {
                                                        // GPUI invokes the existing click callback on key release.
                                                        cx.stop_propagation();
                                                    }
                                                })
                                        })
                                        .cursor_pointer()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .w_8()
                                        .h_8()
                                        .rounded_full()
                                        .hover(|s| s.bg(hover))
                                        .on_click(move |_, window, cx| {
                                            if let Some(ref f) = self.on_back {
                                                (f)(window, cx);
                                            }
                                        })
                                        .child(Icon::new(icon).size(px(20.0)).color(text_1)),
                                )
                            })
                            // Title
                            .child(
                                div()
                                    .text_lg()
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(text_1)
                                    .child(self.title),
                            )
                            // Divider
                            .when(self.sub_title.is_some(), |s| {
                                s.child(div().w(px(1.0)).h(px(16.0)).bg(border))
                            })
                            // Subtitle
                            .when_some(self.sub_title, |s, sub| {
                                s.child(div().text_sm().text_color(text_3).child(sub))
                            }),
                    )
                    // Extra
                    .when_some(self.extra, |s, extra| {
                        s.child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .child((extra)(window, cx)),
                        )
                    }),
            )
            // Content
            .when_some(self.content, |s, content| {
                s.child(div().child((content)(window, cx)))
            })
            // Footer
            .when_some(self.footer, |s, footer| {
                s.child(
                    div()
                        .border_t_1()
                        .border_color(border)
                        .pt_4()
                        .child((footer)(window, cx)),
                )
            })
    }
}

impl IntoElement for PageHeader {
    type Element = gpui::ViewElement<Self>;
    fn into_element(self) -> Self::Element {
        gpui::ViewElement::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Button;
    use std::{cell::Cell, rc::Rc};

    struct Surface {
        back: Rc<Cell<usize>>,
        before: Rc<Cell<usize>>,
        after: Rc<Cell<usize>>,
        with_back: bool,
    }

    impl gpui::Render for Surface {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            let back = self.back.clone();
            let before = self.before.clone();
            let after = self.after.clone();
            let header = PageHeader::new("Details").sub_title("Subtitle");
            let header = if self.with_back {
                header.on_back(move |_, _| back.set(back.get() + 1))
            } else {
                header
            };
            div()
                .w(px(600.0))
                .child(Button::new("Before").id("before").on_click(move |_, _, _| {
                    before.set(before.get() + 1);
                }))
                .child(header)
                .child(Button::new("After").id("after").on_click(move |_, _, _| {
                    after.set(after.get() + 1);
                }))
        }
    }

    fn key(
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
            window.draw(cx).clear(cx);
            Ok(())
        })
    }

    struct LoopSurface {
        activations: [Rc<Cell<usize>>; 2],
        reversed: bool,
    }

    impl gpui::Render for LoopSurface {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            let order = if self.reversed { [1, 0] } else { [0, 1] };
            div().w(px(500.0)).children(order.into_iter().map(|index| {
                let activations = self.activations[index].clone();
                PageHeader::new("Same title")
                    .id(("loop-page-header", index))
                    .on_back(move |_, _| activations.set(activations.get() + 1))
            }))
        }
    }

    #[test]
    fn page_header_explicit_ids_preserve_reordered_loop_back_owner()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let first = Rc::new(Cell::new(0));
        let second = Rc::new(Cell::new(0));
        let handle = app.add_window({
            let first = first.clone();
            let second = second.clone();
            move |_, _| LoopSurface {
                activations: [first, second],
                reversed: false,
            }
        });
        let surface = handle.root(&mut app).unwrap();
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            window.draw(cx).clear(cx);
            window.focus_next(cx);
        });
        key(&mut window, "enter")?;
        assert_eq!((first.get(), second.get()), (1, 0));
        key(&mut window, "tab")?;
        key(&mut window, "space")?;
        assert_eq!((first.get(), second.get()), (1, 1));
        let focused = window
            .update(|window, cx| window.focused(cx))
            .ok_or("focused loop Back")?;

        window.update(|window, cx| {
            surface.update(cx, |surface, cx| {
                surface.reversed = true;
                cx.notify();
            });
            window.draw(cx).clear(cx);
        });
        assert_eq!(
            window.update(|window, cx| window.focused(cx)),
            Some(focused)
        );
        key(&mut window, "enter")?;
        assert_eq!((first.get(), second.get()), (1, 2));
        key(&mut window, "tab")?;
        key(&mut window, "enter")?;
        assert_eq!((first.get(), second.get()), (2, 2));
        app.quit();
        Ok(())
    }

    #[test]
    fn page_header_back_dispatched_tab_shift_tab_enter_space_and_pointer()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let back = Rc::new(Cell::new(0));
        let before = Rc::new(Cell::new(0));
        let after = Rc::new(Cell::new(0));
        let handle = app.add_window({
            let back = back.clone();
            let before = before.clone();
            let after = after.clone();
            move |_, _| Surface {
                back,
                before,
                after,
                with_back: true,
            }
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            window.draw(cx).clear(cx);
            window.focus_next(cx);
        });
        let bounds = window
            .debug_bounds("page-header-back")
            .ok_or("back bounds")?;
        assert_eq!(bounds.size, gpui::size(px(32.0), px(32.0)));
        key(&mut window, "tab")?;
        assert_eq!(
            window.debug_bounds("page-header-back"),
            Some(bounds),
            "focus preserves layout"
        );
        for (activation_key, expected) in [("enter", 1), ("space", 2)] {
            window.update(|window, cx| -> Result<(), Box<dyn std::error::Error>> {
                let keystroke =
                    gpui::Keystroke::parse_with_os(activation_key, cx.platform_info().os)?;
                window.dispatch_event(
                    gpui::PlatformInput::KeyDown(gpui::KeyDownEvent {
                        keystroke,
                        is_held: false,
                        prefer_character_input: false,
                    }),
                    cx,
                );
                window.draw(cx).clear(cx);
                Ok(())
            })?;
            assert_eq!(
                back.get(),
                expected - 1,
                "{activation_key} waits for release"
            );
            window.update(|window, cx| -> Result<(), Box<dyn std::error::Error>> {
                let keystroke =
                    gpui::Keystroke::parse_with_os(activation_key, cx.platform_info().os)?;
                window.dispatch_event(
                    gpui::PlatformInput::KeyUp(gpui::KeyUpEvent {
                        keystroke: keystroke.clone(),
                    }),
                    cx,
                );
                window.draw(cx).clear(cx);
                window.dispatch_event(
                    gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                    cx,
                );
                window.draw(cx).clear(cx);
                Ok(())
            })?;
            assert_eq!(
                back.get(),
                expected,
                "{activation_key} activates once, ignoring an extra release"
            );
        }
        key(&mut window, "shift-tab")?;
        key(&mut window, "enter")?;
        assert_eq!(before.get(), 1, "Shift+Tab exits before Back");
        key(&mut window, "tab")?;
        key(&mut window, "tab")?;
        key(&mut window, "enter")?;
        assert_eq!(after.get(), 1, "Tab exits after Back");
        key(&mut window, "shift-tab")?;
        key(&mut window, "enter")?;
        assert_eq!(back.get(), 3, "Shift+Tab reenters Back");
        window.simulate_click(bounds.center(), gpui::Modifiers::none());
        window.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(
            back.get(),
            4,
            "pointer invokes the unchanged callback exactly once"
        );
        app.quit();
        Ok(())
    }

    #[test]
    fn page_header_without_back_callback_is_not_a_tab_stop()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let after = Rc::new(Cell::new(0));
        let handle = app.add_window({
            let after = after.clone();
            move |_, _| Surface {
                back: Rc::new(Cell::new(0)),
                before: Rc::new(Cell::new(0)),
                after,
                with_back: false,
            }
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            window.draw(cx).clear(cx);
            window.focus_next(cx);
        });
        key(&mut window, "tab")?;
        key(&mut window, "enter")?;
        assert_eq!(after.get(), 1, "no callback leaves no inert Back tab stop");
        app.quit();
        Ok(())
    }
}

#[cfg(test)]
mod sibling_tests {
    use super::*;
    use std::{cell::Cell, rc::Rc};

    struct Pair(Rc<Cell<usize>>, Rc<Cell<usize>>);
    impl gpui::Render for Pair {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            let first = self.0.clone();
            let second = self.1.clone();
            div()
                .w(px(500.0))
                .child(
                    PageHeader::new("Same title").on_back(move |_, _| first.set(first.get() + 1)),
                )
                .child(
                    PageHeader::new("Same title").on_back(move |_, _| second.set(second.get() + 1)),
                )
        }
    }

    #[test]
    fn page_header_siblings_have_independent_keyboard_targets()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let first = Rc::new(Cell::new(0));
        let second = Rc::new(Cell::new(0));
        let handle = app.add_window({
            let first = first.clone();
            let second = second.clone();
            move |_, _| Pair(first, second)
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            window.draw(cx).clear(cx);
            window.focus_next(cx);
        });
        for (key, expected) in [
            ("enter", (1, 0)),
            ("tab", (1, 0)),
            ("space", (1, 1)),
            ("shift-tab", (1, 1)),
            ("enter", (2, 1)),
        ] {
            window.simulate_keystrokes(key);
            window.update(|window, cx| -> Result<(), Box<dyn std::error::Error>> {
                let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os)?;
                window.dispatch_event(
                    gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                    cx,
                );
                window.draw(cx).clear(cx);
                Ok(())
            })?;
            assert_eq!(
                (first.get(), second.get()),
                expected,
                "{key} routes to only the focused sibling"
            );
        }
        app.quit();
        Ok(())
    }
}
