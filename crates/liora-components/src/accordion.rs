//! Accordion module.
//!
//! This public module implements the Liora accordion component for compact FAQ, settings, and documentation sections. It keeps the reusable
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

use crate::{gpui_compat::element_id, motion::pop_in};
use gpui::{
    AnyElement, Context, IntoElement, Pixels, Render, SharedString, Window, div, prelude::*, px,
};
use liora_core::{Config, unique_id};
use liora_icons::Icon;
use liora_icons_lucide::IconName;
use std::{collections::HashSet, sync::Arc};

/// Data model used by Accordion item rendering.
pub struct AccordionItem {
    /// Stable identifier used by selection state and callbacks.
    /// Repeated identifiers share open state; use distinct IDs for independent selection.
    pub id: SharedString,
    /// User-facing heading rendered in the trigger row.
    pub title: SharedString,
    /// Optional secondary description rendered under the title.
    pub description: Option<SharedString>,
    /// Whether the trigger is inert and styled as disabled.
    pub disabled: bool,
    /// Content rendered inside the expanded panel.
    pub content: Arc<dyn Fn(&mut Window, &mut Context<Accordion>) -> AnyElement + 'static>,
}

/// Controls whether one or many panels can be open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccordionMode {
    /// Only one panel may be open at a time.
    Single,
    /// Multiple panels may remain open together.
    Multiple,
}

/// Size presets for Accordion row spacing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccordionSize {
    /// Compact rows for dense settings pages.
    Small,
    /// Default row spacing.
    Medium,
    /// Larger rows for documentation and onboarding pages.
    Large,
}

/// Fluent native GPUI component for rendering Liora accordion.
pub struct Accordion {
    id: SharedString,
    items: Vec<AccordionItem>,
    open_items: HashSet<SharedString>,
    mode: AccordionMode,
    size: AccordionSize,
    bordered: bool,
}

impl Accordion {
    /// Creates an Accordion in single-open mode.
    pub fn new() -> Self {
        Self {
            id: unique_id("accordion"),
            items: Vec::new(),
            open_items: HashSet::new(),
            mode: AccordionMode::Single,
            size: AccordionSize::Medium,
            bordered: true,
        }
    }

    /// Assigns a stable element id used by GPUI state, hit testing, and automated interaction tests.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = id.into();
        self
    }

    /// Allows multiple panels to be open at the same time.
    pub fn multiple(mut self) -> Self {
        self.mode = AccordionMode::Multiple;
        self
    }

    /// Restores single-open behavior explicitly.
    pub fn single(mut self) -> Self {
        self.mode = AccordionMode::Single;
        if self.open_items.len() > 1 {
            let first = self.open_items.iter().next().cloned();
            self.open_items.clear();
            if let Some(first) = first {
                self.open_items.insert(first);
            }
        }
        self
    }

    /// Toggles the outer border and item separators.
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Applies the small sizing preset.
    pub fn small(mut self) -> Self {
        self.size = AccordionSize::Small;
        self
    }

    /// Applies the large sizing preset.
    pub fn large(mut self) -> Self {
        self.size = AccordionSize::Large;
        self
    }

    /// Marks an item as initially open.
    pub fn default_open(mut self, id: impl Into<SharedString>) -> Self {
        let id = id.into();
        if self.mode == AccordionMode::Single {
            self.open_items.clear();
        }
        self.open_items.insert(id);
        self
    }

    /// Adds an enabled item.
    pub fn item<F, E>(
        self,
        id: impl Into<SharedString>,
        title: impl Into<SharedString>,
        f: F,
    ) -> Self
    where
        F: Fn(&mut Window, &mut Context<Self>) -> E + 'static,
        E: IntoElement,
    {
        self.item_with_options(id, title, None::<SharedString>, false, f)
    }

    /// Adds a disabled item.
    pub fn disabled_item<F, E>(
        self,
        id: impl Into<SharedString>,
        title: impl Into<SharedString>,
        f: F,
    ) -> Self
    where
        F: Fn(&mut Window, &mut Context<Self>) -> E + 'static,
        E: IntoElement,
    {
        self.item_with_options(id, title, None::<SharedString>, true, f)
    }

    /// Adds an item with secondary description text.
    pub fn item_with_description<F, E>(
        self,
        id: impl Into<SharedString>,
        title: impl Into<SharedString>,
        description: impl Into<SharedString>,
        f: F,
    ) -> Self
    where
        F: Fn(&mut Window, &mut Context<Self>) -> E + 'static,
        E: IntoElement,
    {
        self.item_with_options(id, title, Some(description.into()), false, f)
    }

    fn item_with_options<F, E>(
        mut self,
        id: impl Into<SharedString>,
        title: impl Into<SharedString>,
        description: Option<SharedString>,
        disabled: bool,
        f: F,
    ) -> Self
    where
        F: Fn(&mut Window, &mut Context<Self>) -> E + 'static,
        E: IntoElement,
    {
        self.items.push(AccordionItem {
            id: id.into(),
            title: title.into(),
            description,
            disabled,
            content: Arc::new(move |window, cx| f(window, cx).into_any_element()),
        });
        self
    }

    fn metrics(&self) -> (Pixels, Pixels, Pixels, Pixels) {
        match self.size {
            AccordionSize::Small => (px(10.0), px(12.0), px(12.0), px(14.0)),
            AccordionSize::Medium => (px(13.0), px(16.0), px(14.0), px(16.0)),
            AccordionSize::Large => (px(16.0), px(20.0), px(16.0), px(18.0)),
        }
    }

    fn toggle(&mut self, id: SharedString, disabled: bool, cx: &mut Context<Self>) {
        if disabled {
            return;
        }
        if self.open_items.contains(&id) {
            self.open_items.remove(&id);
        } else {
            if self.mode == AccordionMode::Single {
                self.open_items.clear();
            }
            self.open_items.insert(id);
        }
        cx.notify();
    }
}

impl Render for Accordion {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let (py_header, px_header, text_size, content_padding) = self.metrics();

        let mut root = div().flex().flex_col().w_full().bg(theme.neutral.card);
        if self.bordered {
            root = root
                .border_1()
                .border_color(theme.neutral.border)
                .rounded(px(theme.radius.md))
                .overflow_hidden();
        } else {
            root = root.gap_2();
        }

        root.children(self.items.iter().enumerate().map(|(index, item)| {
            let item_id = item.id.clone();
            let is_open = self.open_items.contains(&item_id);
            let is_last = index + 1 == self.items.len();
            let disabled = item.disabled;
            let title_color = if disabled {
                theme.neutral.text_3
            } else if is_open {
                theme.primary.base
            } else {
                theme.neutral.text_1
            };
            let row_bg = if is_open {
                theme.primary.base.opacity(0.06)
            } else {
                theme.neutral.card
            };
            let item_selector = format!("{}-item-{index}", self.id);
            let header_id = element_id(item_selector.clone());

            let mut item_root = div()
                .flex()
                .flex_col()
                .w_full()
                .when(self.bordered && !is_last, |s| {
                    s.border_b_1().border_color(theme.neutral.border)
                });
            if !self.bordered {
                item_root = item_root
                    .border_1()
                    .border_color(theme.neutral.border)
                    .rounded(px(theme.radius.md))
                    .overflow_hidden();
            }

            let header = {
                let header = div()
                    .id(header_id.clone())
                    .role(gpui::Role::Button)
                    .aria_label(item.title.clone())
                    .aria_expanded(is_open)
                    .when(disabled, |s| {
                        s.a11y_synthetic_children(|builder| {
                            builder.parent_node().set_disabled();
                        })
                    })
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .w_full()
                    .px(px_header - px(2.0))
                    .py(py_header - px(2.0))
                    .border_2()
                    .border_color(theme.primary.base.opacity(0.0))
                    .cursor_pointer()
                    .when(disabled, |s| s.cursor_not_allowed())
                    .bg(row_bg)
                    .text_color(title_color)
                    .hover(move |s| {
                        if disabled {
                            s.bg(row_bg)
                        } else {
                            s.bg(theme.neutral.hover)
                        }
                    })
                    .when(!disabled, |s| {
                        s.tab_index(0)
                            .focus_visible(move |style| style.border_color(theme.primary.base))
                            .capture_key_down(|event, window, _| {
                                if event.is_held
                                    && matches!(event.keystroke.key.as_str(), "enter" | "space")
                                {
                                    // Held keys must not rearm GPUI's focus-generation click marker.
                                    window.prevent_default();
                                }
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
                                    cx.stop_propagation();
                                } else if !modifiers.modified()
                                    && matches!(event.keystroke.key.as_str(), "enter" | "space")
                                {
                                    cx.stop_propagation();
                                }
                            })
                            .on_click(cx.listener({
                                let item_id = item_id.clone();
                                move |this, event, _, cx| {
                                    // GPUI consumes a pending press on any button-up, not just its mate.
                                    if let gpui::ClickEvent::Mouse(event) = event
                                        && event.down.button != event.up.button
                                    {
                                        return;
                                    }
                                    this.toggle(item_id.clone(), disabled, cx);
                                    if matches!(event, gpui::ClickEvent::Keyboard(_)) {
                                        cx.stop_propagation();
                                    }
                                }
                            }))
                    })
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_size(text_size)
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .child(item.title.clone()),
                            )
                            .when_some(item.description.clone(), |s, description| {
                                s.child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.neutral.text_3)
                                        .child(description),
                                )
                            }),
                    )
                    .child(
                        Icon::new(if is_open {
                            IconName::ChevronDown
                        } else {
                            IconName::ChevronRight
                        })
                        .size(px(16.0))
                        .color(if disabled {
                            theme.neutral.text_3
                        } else {
                            theme.neutral.icon
                        }),
                    );
                #[cfg(test)]
                let header = {
                    let selector = item_selector.clone();
                    header.debug_selector(move || selector)
                };
                header
            };
            item_root.child(header).when(is_open, |s| {
                s.child(pop_in(
                    element_id(format!("{}-panel-{index}", self.id)),
                    div()
                        .px(content_padding)
                        .py(content_padding)
                        .bg(theme.neutral.card)
                        .child((item.content)(window, cx)),
                ))
            })
        }))
    }
}

impl Default for Accordion {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{MouseButton, VisualTestContext, point};
    use std::error::Error;

    fn draw(window: &mut VisualTestContext) {
        window.update(|window, cx| window.draw(cx));
    }

    fn key(window: &mut VisualTestContext, key: &str, down: bool, is_held: bool) {
        draw(window);
        window.update(|window, cx| {
            let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap();
            let event = if down {
                gpui::PlatformInput::KeyDown(gpui::KeyDownEvent {
                    keystroke,
                    is_held,
                    prefer_character_input: false,
                })
            } else {
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke })
            };
            window.dispatch_event(event, cx);
        });
        draw(window);
    }

    fn press(window: &mut VisualTestContext, key_name: &str) {
        key(window, key_name, true, false);
        key(window, key_name, false, false);
    }

    fn surface(
        app: &mut gpui::TestAppContext,
        mode: AccordionMode,
    ) -> (VisualTestContext, gpui::Entity<Accordion>) {
        app.update(crate::init_liora);
        let handle = app.add_window(move |_, _| {
            let accordion = match mode {
                AccordionMode::Single => Accordion::new(),
                AccordionMode::Multiple => Accordion::new().multiple(),
            };
            accordion
                .id("accordion-test")
                .item("first", "First", |_, _| div())
                .item("second", "Second", |_, _| div())
                .disabled_item("disabled", "Disabled", |_, _| div())
        });
        let entity = handle.root(app).unwrap();
        let mut window = VisualTestContext::from_window(handle.into(), app);
        draw(&mut window);
        (window, entity)
    }

    #[test]
    fn accordion_pointer_activation_waits_for_inside_release_and_keeps_single_selection()
    -> Result<(), &'static str> {
        let mut app = gpui::TestAppContext::single();
        let (mut window, accordion) = surface(&mut app, AccordionMode::Single);
        let first = window
            .debug_bounds("accordion-test-item-0")
            .ok_or("accordion-test-item-0 bounds are missing")?;
        let outside = point(px(700.0), px(700.0));

        window.simulate_mouse_down(first.center(), MouseButton::Left, gpui::Modifiers::none());
        assert!(accordion.read_with(&app, |this, _| this.open_items.is_empty()));
        window.simulate_mouse_move(outside, Some(MouseButton::Left), gpui::Modifiers::none());
        window.simulate_mouse_up(outside, MouseButton::Left, gpui::Modifiers::none());
        draw(&mut window);
        assert!(accordion.read_with(&app, |this, _| this.open_items.is_empty()));

        window.simulate_click(first.center(), gpui::Modifiers::none());
        draw(&mut window);
        assert!(accordion.read_with(&app, |this, _| this.open_items.contains("first")));

        let second = window
            .debug_bounds("accordion-test-item-1")
            .ok_or("accordion-test-item-1 bounds are missing")?;
        window.simulate_click(second.center(), gpui::Modifiers::none());
        draw(&mut window);
        accordion.read_with(&app, |this, _| {
            assert!(!this.open_items.contains("first"));
            assert!(this.open_items.contains("second"));
        });
        app.quit();
        Ok(())
    }

    #[test]
    fn accordion_public_caller_content_paints_only_while_expanded() -> Result<(), &'static str> {
        use std::{cell::Cell, rc::Rc};

        let mut app = gpui::TestAppContext::single();
        app.update(|cx| {
            crate::init_liora(cx);
            cx.set_reduce_motion(true);
        });
        let clicks = Rc::new(Cell::new(0));
        let actions = clicks.clone();
        let color: gpui::Hsla = gpui::rgb(0xff00ff).into();
        let handle = app.add_window(move |_, _| {
            Accordion::new()
                .id("caller-accordion")
                .item("details", "Details", move |_, _| {
                    let actions = actions.clone();
                    div()
                        .id("caller-action")
                        .debug_selector(|| "caller-marker".to_owned())
                        .w(px(20.0))
                        .h(px(12.0))
                        .bg(color)
                        .on_click(move |_, _, _| actions.set(actions.get() + 1))
                })
        });
        let mut window = VisualTestContext::from_window(handle.into(), &mut app);
        let marker = |window: &mut VisualTestContext| {
            draw(window);
            let bounds = window.debug_bounds("caller-marker");
            window.update(|window, _| {
                let quads = window.painted_quads();
                let mut painted = quads
                    .iter()
                    .filter(|q| q.background.as_solid() == Some(color));
                let visible = painted
                    .next()
                    .map(|q| q.bounds.intersect(&q.content_mask.bounds));
                eprintln!("Accordion marker bounds={bounds:?} visible={visible:?}");
                assert_eq!(visible, bounds.map(|b| b.scale(window.scale_factor())));
                assert!(painted.next().is_none());
            });
            bounds
        };
        let toggle = |window: &mut VisualTestContext| -> Result<(), &'static str> {
            let header = window
                .debug_bounds("caller-accordion-item-0")
                .ok_or("missing header")?;
            assert!(!header.is_empty());
            window.simulate_click(header.center(), gpui::Modifiers::none());
            Ok(())
        };

        assert!(marker(&mut window).is_none());
        toggle(&mut window)?;
        let action = marker(&mut window).ok_or("missing expanded action")?;
        assert_eq!(action.size, gpui::size(px(20.0), px(12.0)));
        assert_eq!(clicks.get(), 0);
        window.simulate_click(action.center(), gpui::Modifiers::none());
        assert_eq!(clicks.get(), 1);
        assert_eq!(marker(&mut window), Some(action));
        toggle(&mut window)?;
        assert!(marker(&mut window).is_none());
        window.simulate_click(action.center(), gpui::Modifiers::none());
        assert_eq!(clicks.get(), 1);
        assert!(marker(&mut window).is_none());
        app.quit();
        Ok(())
    }

    #[test]
    fn accordion_cross_button_release_cancels_the_native_pointer_press() -> Result<(), &'static str>
    {
        let mut app = gpui::TestAppContext::single();
        let (mut window, accordion) = surface(&mut app, AccordionMode::Single);
        let first = window
            .debug_bounds("accordion-test-item-0")
            .ok_or("accordion-test-item-0 bounds are missing")?;

        for initially_open in [false, true] {
            window.simulate_mouse_down(first.center(), MouseButton::Left, gpui::Modifiers::none());
            window.simulate_mouse_down(first.center(), MouseButton::Right, gpui::Modifiers::none());
            window.simulate_mouse_up(first.center(), MouseButton::Right, gpui::Modifiers::none());
            draw(&mut window);
            assert_eq!(
                accordion.read_with(&app, |this, _| this.open_items.contains("first")),
                initially_open
            );
            window.simulate_mouse_up(first.center(), MouseButton::Left, gpui::Modifiers::none());
            draw(&mut window);
            assert_eq!(
                accordion.read_with(&app, |this, _| this.open_items.contains("first")),
                initially_open
            );

            window.simulate_click(first.center(), gpui::Modifiers::none());
            draw(&mut window);
            assert_eq!(
                accordion.read_with(&app, |this, _| this.open_items.contains("first")),
                !initially_open
            );
        }
        app.quit();
        Ok(())
    }

    #[test]
    fn accordion_keyboard_activation_supports_single_and_multiple_modes() {
        for mode in [AccordionMode::Single, AccordionMode::Multiple] {
            let mut app = gpui::TestAppContext::single();
            let (mut window, accordion) = surface(&mut app, mode);
            window.update(|window, cx| window.focus_next(cx));
            press(&mut window, "enter");
            assert!(accordion.read_with(&app, |this, _| this.open_items.contains("first")));

            press(&mut window, "tab");
            press(&mut window, "space");
            accordion.read_with(&app, |this, _| {
                assert!(this.open_items.contains("second"));
                assert_eq!(
                    this.open_items.contains("first"),
                    mode == AccordionMode::Multiple
                );
            });
            app.quit();
        }
    }

    #[test]
    fn rapid_single_mode_switches_paint_only_the_panel_with_header_focus()
    -> Result<(), &'static str> {
        use std::time::Duration;

        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let handle = app.add_window(|_, _| {
            Accordion::new()
                .single()
                .item("a", "First", |_, _| {
                    div()
                        .debug_selector(|| "panel-a".into())
                        .size(px(16.))
                        .bg(gpui::rgb(0xff00ff))
                })
                .item("b", "Second", |_, _| {
                    div()
                        .debug_selector(|| "panel-b".into())
                        .size(px(16.))
                        .bg(gpui::rgb(0x00ffff))
                })
        });
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        draw(&mut window);
        let mut next = || {
            window.update(|window, cx| {
                window.focus_next(cx);
                window.focused(cx).ok_or("missing accordion header")
            })
        };
        let headers = [next()?, next()?];
        assert_ne!(headers[0], headers[1]);
        let check = |window: &mut VisualTestContext, index: usize| {
            assert_eq!(window.debug_bounds("panel-a").is_some(), index == 0);
            assert_eq!(window.debug_bounds("panel-b").is_some(), index == 1);
            window.update(|window, _| {
                assert!(headers[index].is_focused(window));
                // Ignore opacity during the transition, but reject stale painted panels.
                let markers: Vec<_> = window
                    .painted_quads()
                    .into_iter()
                    .filter_map(|quad| {
                        let mut color = quad.background.as_solid()?;
                        if color.a <= 0. {
                            return None;
                        }
                        color.a = 1.;
                        [0xff00ff, 0x00ffff]
                            .iter()
                            .position(|rgb| color == gpui::rgb(*rgb).into())
                    })
                    .collect();
                assert_eq!(markers, [index]);
            });
        };
        // Reverse before pop-in settles and allow all pending callbacks to finish afterwards.
        for step in 0..100 {
            let index = step % 2;
            press(&mut window, if index == 0 { "shift-tab" } else { "tab" });
            press(&mut window, if index == 0 { "enter" } else { "space" });
            check(&mut window, index);
            app.advance_clock(Duration::from_millis(8));
        }
        app.advance_clock(Duration::from_millis(320));
        draw(&mut window);
        check(&mut window, 1);
        app.quit();
        Ok(())
    }

    #[test]
    fn accordion_held_activation_does_not_follow_focus_to_another_header()
    -> Result<(), Box<dyn Error>> {
        for activation in ["enter", "space"] {
            let mut app = gpui::TestAppContext::single();
            let (mut window, accordion) = surface(&mut app, AccordionMode::Single);
            window.update(|window, cx| window.focus_next(cx));
            key(&mut window, activation, true, false);
            let first_focus = window
                .update(|window, cx| window.focused(cx))
                .ok_or("first accordion header focus")?;

            press(&mut window, "tab");
            assert_ne!(
                window
                    .update(|window, cx| window.focused(cx))
                    .ok_or("next accordion header focus")?,
                first_focus
            );
            key(&mut window, activation, true, true);
            key(&mut window, activation, false, false);
            assert!(accordion.read_with(&app, |this, _| this.open_items.is_empty()));

            press(&mut window, activation);
            assert!(accordion.read_with(&app, |this, _| this.open_items.contains("second")));
            press(&mut window, "shift-tab");
            assert_eq!(
                window
                    .update(|window, cx| window.focused(cx))
                    .ok_or("restored accordion header focus")?,
                first_focus
            );
            key(&mut window, activation, true, false);
            key(&mut window, activation, true, true);
            key(&mut window, activation, true, true);
            key(&mut window, activation, false, false);
            accordion.read_with(&app, |this, _| {
                assert!(this.open_items.contains("first"));
                assert!(!this.open_items.contains("second"));
            });
            app.quit();
        }
        Ok(())
    }

    #[test]
    fn accordion_keyboard_focus_paints_an_inside_border_even_while_hovered()
    -> Result<(), &'static str> {
        for bordered in [true, false] {
            let mut app = gpui::TestAppContext::single();
            let (mut window, accordion) = surface(&mut app, AccordionMode::Single);
            accordion.update(&mut app, |this, cx| {
                this.bordered = bordered;
                cx.notify();
            });
            draw(&mut window);
            let first = window
                .debug_bounds("accordion-test-item-0")
                .ok_or("initial accordion-test-item-0 bounds are missing")?;
            window.simulate_mouse_move(first.center(), None, gpui::Modifiers::none());
            window.update(|window, cx| window.focus_next(cx));
            key(&mut window, "enter", true, false);

            for selector in ["accordion-test-item-0", "accordion-test-item-1"] {
                let focused_bounds = window
                    .debug_bounds(selector)
                    .ok_or("focus-border header bounds are missing")?;
                window.update(|window, cx| {
                    let primary = cx.global::<Config>().theme.primary.base;
                    let quads = window.painted_quads();
                    for bounds in [first, focused_bounds] {
                        let has_focus_border = quads.iter().any(|quad| {
                            quad.bounds == bounds.scale(window.scale_factor())
                                && quad.background == primary.into()
                                && quad.content_mask.bounds.left() == quad.bounds.left()
                                && quad.content_mask.bounds.size.width.0
                                    <= 2.0 * window.scale_factor()
                                && !quad.bounds.intersect(&quad.content_mask.bounds).is_empty()
                        });
                        assert_eq!(has_focus_border, bounds == focused_bounds);
                    }
                });
                press(&mut window, "tab");
            }
            assert_eq!(
                window
                    .debug_bounds("accordion-test-item-0")
                    .ok_or("accordion-test-item-0 bounds are missing after focus traversal")?,
                first
            );
            app.quit();
        }
        Ok(())
    }

    #[test]
    fn accordion_duplicate_selection_ids_keep_distinct_retained_native_headers()
    -> Result<(), &'static str> {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let handle = app.add_window(|_, _| {
            Accordion::new()
                .id("duplicates")
                .default_open("same")
                .item("same", "First duplicate", |_, _| div())
                .item("same", "Second duplicate", |_, _| div())
        });
        let accordion = handle.root(&mut app).unwrap();
        let mut window = VisualTestContext::from_window(handle.into(), &mut app);
        draw(&mut window);
        let first = window
            .debug_bounds("duplicates-item-0")
            .ok_or("duplicates-item-0 bounds are missing")?;
        let second = window
            .debug_bounds("duplicates-item-1")
            .ok_or("duplicates-item-1 bounds are missing")?;
        assert_ne!(first, second);

        window.simulate_click(first.center(), gpui::Modifiers::none());
        draw(&mut window);
        assert!(accordion.read_with(&app, |this, _| this.open_items.is_empty()));
        let first_focus = window
            .update(|window, cx| window.focused(cx))
            .ok_or("first duplicate header focus is missing after click")?;
        press(&mut window, "tab");
        let second_focus = window
            .update(|window, cx| window.focused(cx))
            .ok_or("second duplicate header focus is missing after Tab")?;
        assert_ne!(first_focus, second_focus);
        press(&mut window, "enter");
        assert!(accordion.read_with(&app, |this, _| this.open_items.contains("same")));
        assert_eq!(
            window
                .update(|window, cx| window.focused(cx))
                .ok_or("second duplicate header focus is missing after Enter")?,
            second_focus
        );
        press(&mut window, "shift-tab");
        assert_eq!(
            window
                .update(|window, cx| window.focused(cx))
                .ok_or("first duplicate header focus is missing after Shift+Tab")?,
            first_focus
        );
        app.quit();
        Ok(())
    }

    #[test]
    fn accordion_expanded_content_participates_in_focus_traversal() -> Result<(), &'static str> {
        use std::{cell::Cell, rc::Rc};

        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let actions = Rc::new(Cell::new(0));
        let content_actions = actions.clone();
        let handle = app.add_window(move |_, _| {
            Accordion::new()
                .id("focus-order")
                .item("first", "First", move |_, _| {
                    let content_actions = content_actions.clone();
                    crate::Button::new("Action")
                        .id("accordion-content-action")
                        .on_click(move |_, _, _| content_actions.set(content_actions.get() + 1))
                })
                .item("second", "Second", |_, _| div())
        });
        let accordion = handle.root(&mut app).unwrap();
        let mut window = VisualTestContext::from_window(handle.into(), &mut app);
        draw(&mut window);

        window.update(|window, cx| window.focus_next(cx));
        let first_focus = window
            .update(|window, cx| window.focused(cx))
            .ok_or("first accordion header focus is missing")?;
        press(&mut window, "enter");
        assert!(accordion.read_with(&app, |this, _| this.open_items.contains("first")));

        window.update(|window, cx| window.focus_next(cx));
        let content_focus = window
            .update(|window, cx| window.focused(cx))
            .ok_or("expanded accordion content focus is missing")?;
        assert_ne!(first_focus, content_focus);
        assert!(window.debug_bounds("accordion-content-action").is_some());
        press(&mut window, "enter");
        assert_eq!(actions.get(), 1);

        press(&mut window, "tab");
        let second_focus = window
            .update(|window, cx| window.focused(cx))
            .ok_or("second accordion header focus is missing")?;
        assert_ne!(content_focus, second_focus);
        assert!(window.debug_bounds("focus-order-item-1").is_some());

        press(&mut window, "shift-tab");
        assert_eq!(
            window
                .update(|window, cx| window.focused(cx))
                .ok_or("content focus is missing after Shift+Tab")?,
            content_focus
        );
        app.quit();
        Ok(())
    }

    #[test]
    fn accordion_collapsing_from_expanded_content_removes_stale_focus_target()
    -> Result<(), &'static str> {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let handle = app.add_window(|_, _| {
            Accordion::new()
                .id("collapse-focus")
                .item("first", "First", |_, _| {
                    crate::Button::new("Action").id("collapse-focus-action")
                })
                .item("second", "Second", |_, _| div())
        });
        let accordion = handle.root(&mut app).unwrap();
        let mut window = VisualTestContext::from_window(handle.into(), &mut app);
        draw(&mut window);

        window.update(|window, cx| window.focus_next(cx));
        let first_header = window
            .update(|window, cx| window.focused(cx))
            .ok_or("first accordion header focus is missing before expansion")?;
        press(&mut window, "enter");
        assert!(accordion.read_with(&app, |this, _| this.open_items.contains("first")));

        window.update(|window, cx| window.focus_next(cx));
        let content_action = window
            .update(|window, cx| window.focused(cx))
            .ok_or("expanded accordion action focus is missing")?;
        assert_ne!(first_header, content_action);
        assert!(window.debug_bounds("collapse-focus-action").is_some());

        press(&mut window, "shift-tab");
        assert_eq!(
            window
                .update(|window, cx| window.focused(cx))
                .ok_or("first header focus is missing after Shift+Tab")?,
            first_header
        );
        press(&mut window, "enter");
        assert!(accordion.read_with(&app, |this, _| !this.open_items.contains("first")));
        assert!(window.debug_bounds("collapse-focus-action").is_none());
        assert_eq!(
            window
                .update(|window, cx| window.focused(cx))
                .ok_or("first header focus is missing after collapsing content")?,
            first_header
        );

        press(&mut window, "tab");
        let second_header = window
            .update(|window, cx| window.focused(cx))
            .ok_or("second header focus is missing after collapsing content and Tab")?;
        assert_ne!(second_header, content_action);
        assert!(window.debug_bounds("collapse-focus-item-1").is_some());
        app.quit();
        Ok(())
    }

    #[test]
    fn accordion_disabled_headers_ignore_pointer_and_keyboard_activation()
    -> Result<(), &'static str> {
        let mut app = gpui::TestAppContext::single();
        let (mut window, accordion) = surface(&mut app, AccordionMode::Multiple);
        let disabled = window
            .debug_bounds("accordion-test-item-2")
            .ok_or("disabled accordion-test-item-2 bounds are missing")?;
        window.simulate_click(disabled.center(), gpui::Modifiers::none());
        draw(&mut window);
        assert!(!accordion.read_with(&app, |this, _| this.open_items.contains("disabled")));

        window.update(|window, cx| window.focus_next(cx));
        press(&mut window, "tab");
        press(&mut window, "tab");
        press(&mut window, "enter");
        assert!(!accordion.read_with(&app, |this, _| this.open_items.contains("disabled")));
        app.quit();
        Ok(())
    }

    #[test]
    fn accordion_builders_track_mode_size_and_open_state() {
        let accordion = Accordion::new()
            .id("settings")
            .multiple()
            .small()
            .bordered(false)
            .default_open("profile")
            .default_open("security")
            .item("profile", "Profile", |_, _| div())
            .disabled_item("billing", "Billing", |_, _| div());

        assert_eq!(accordion.id.as_ref(), "settings");
        assert_eq!(accordion.mode, AccordionMode::Multiple);
        assert_eq!(accordion.size, AccordionSize::Small);
        assert!(!accordion.bordered);
        assert!(accordion.open_items.contains("profile"));
        assert!(accordion.open_items.contains("security"));
        assert_eq!(accordion.items.len(), 2);
        assert!(accordion.items[1].disabled);
    }

    #[test]
    fn accordion_single_mode_keeps_only_one_default_open_item() {
        let accordion = Accordion::new()
            .default_open("first")
            .default_open("second")
            .large();

        assert_eq!(accordion.mode, AccordionMode::Single);
        assert_eq!(accordion.size, AccordionSize::Large);
        assert_eq!(accordion.open_items.len(), 1);
        assert!(accordion.open_items.contains("second"));
    }
}
