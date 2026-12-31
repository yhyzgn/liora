//! Radio module.
//!
//! This public module implements the Liora single radio option component. It keeps the reusable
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

use crate::gpui_compat::element_id;
use crate::motion::pop_in;
use gpui::{
    App, Context, FocusHandle, Focusable, Hsla, KeyBinding, MouseButton, Render, Rgba,
    SharedString, Window, prelude::*, px,
};
use std::rc::Rc;

fn rgba(r: u8, g: u8, b: u8, a: f32) -> Hsla {
    Rgba {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a,
    }
    .into()
}

gpui::actions!(
    radio,
    [
        #[doc = "Keyboard action that selects the focused radio option."]
        RadioSelect
    ]
);

/// Fluent native GPUI component for rendering Liora radio.
pub struct Radio {
    checked: bool,
    disabled: bool,
    label: Option<SharedString>,
    focus_handle: FocusHandle,
    on_change: Option<Rc<dyn Fn(&mut Window, &mut App) + 'static>>,
}

impl Radio {
    /// Creates `Radio` initialized from the supplied checked.
    pub fn new(checked: bool, cx: &mut Context<Self>) -> Self {
        Self {
            checked,
            disabled: false,
            label: None,
            focus_handle: cx.focus_handle().tab_stop(true),
            on_change: None,
        }
    }

    /// Toggles the disabled state and suppresses user interaction when enabled.
    pub fn disabled(mut self, d: bool) -> Self {
        self.disabled = d;
        self.focus_handle = self.focus_handle.tab_stop(!d);
        self
    }
    /// Returns the stable user-facing label for this value.
    pub fn label(mut self, text: impl Into<SharedString>) -> Self {
        self.label = Some(text.into());
        self
    }
    /// Registers a callback that runs when change occurs.
    pub fn on_change(mut self, cb: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(cb));
        self
    }

    /// Registers GPUI key bindings required for keyboard interaction.
    pub fn register_key_bindings(cx: &mut App) {
        cx.bind_keys([
            KeyBinding::new("space", RadioSelect, None),
            KeyBinding::new("enter", RadioSelect, None),
        ]);
    }

    fn select(radio: &gpui::WeakEntity<Self>, window: &mut Window, cx: &mut App) {
        let Some(radio) = radio.upgrade() else {
            return;
        };
        let on_change = radio.update(cx, |this, cx| {
            if this.disabled || this.checked {
                return None;
            }
            this.checked = true;
            cx.notify();
            this.on_change.clone()
        });
        // The caller can now read this Radio synchronously.
        if let Some(on_change) = on_change {
            on_change(window, cx);
        }
    }
}

impl Focusable for Radio {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for Radio {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = &cx.global::<liora_core::Config>().theme;
        // The indicator belongs to the focusable row and cannot track a second focus handle.
        let focus_visible = crate::keyboard_focus_visible(&self.focus_handle, window);
        let sz = 16.0;
        let inner_sz = 8.0;

        let (border_color, dot_color) = if self.disabled {
            (theme.neutral.border, theme.neutral.text_disabled)
        } else if self.checked {
            (theme.primary.base, theme.primary.base)
        } else {
            (
                if focus_visible {
                    theme.primary.base
                } else {
                    theme.neutral.border
                },
                rgba(0, 0, 0, 0.0),
            )
        };

        let disabled = self.disabled;
        let radio = cx.weak_entity();
        let keyboard_radio = radio.clone();
        let mut row = gpui::div()
            .id(("liora-radio", cx.entity().entity_id()))
            .role(gpui::Role::RadioButton)
            .aria_toggled(self.checked.into())
            .when_some(self.label.clone(), |row, label| row.aria_label(label))
            .when(disabled, |row| {
                row.a11y_synthetic_children(|builder| builder.parent_node().set_disabled())
            })
            .track_focus(&self.focus_handle)
            .flex()
            .flex_row()
            .items_center()
            .gap_2()
            .on_action(move |_: &RadioSelect, window, cx| {
                Self::select(&keyboard_radio, window, cx);
            });

        if !self.disabled {
            row = row.cursor_pointer();
            row = row.on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, _cx| {
                    window.focus(&this.focus_handle, _cx);
                }),
            );
            row = row.on_click(move |event, window, cx| {
                if matches!(event, gpui::ClickEvent::Mouse(click) if click.up.button == MouseButton::Left) {
                    Self::select(&radio, window, cx);
                }
            });
        } else {
            row = row.cursor_not_allowed();
        }

        let dot = || {
            gpui::div()
                .w(px(inner_sz))
                .h(px(inner_sz))
                .rounded(px(inner_sz / 2.0))
                .bg(dot_color)
        };

        let circle = gpui::div()
            .relative()
            .flex_none()
            .w(px(sz))
            .h(px(sz))
            .rounded(px(sz / 2.0))
            .border_1()
            .border_color(border_color)
            .flex()
            .items_center()
            .justify_center()
            // A spread shadow fills transparent content and hides the selected dot.
            .when(focus_visible && !disabled, |circle| {
                circle.child(
                    gpui::div()
                        .absolute()
                        .inset(px(-4.))
                        .rounded_full()
                        .border_2()
                        .border_color(theme.primary.base),
                )
            })
            .when(self.checked, |s| {
                s.child(pop_in(
                    element_id(format!(
                        "liora-radio-dot-motion-{}",
                        cx.entity().entity_id()
                    )),
                    dot(),
                ))
            })
            .when(!self.checked, |s| s.child(dot()));

        row = row.child(circle);

        if let Some(label) = &self.label {
            row = row.child(
                gpui::div()
                    .text_size(px(theme.font_size.md))
                    .text_color(theme.neutral.text_1)
                    .child(label.clone()),
            );
        }

        row
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{AppContext, Entity, Modifiers, VisualTestContext, point};
    use std::cell::RefCell;

    struct TabStop {
        id: &'static str,
        focus_handle: FocusHandle,
    }

    impl TabStop {
        fn new(id: &'static str, cx: &mut Context<Self>) -> Self {
            Self {
                id,
                focus_handle: cx.focus_handle().tab_stop(true),
            }
        }
    }

    impl Focusable for TabStop {
        fn focus_handle(&self, _cx: &App) -> FocusHandle {
            self.focus_handle.clone()
        }
    }

    impl Render for TabStop {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            gpui::div()
                .id(self.id)
                .track_focus(&self.focus_handle)
                .w(px(40.0))
                .h(px(24.0))
        }
    }

    struct Surface {
        before: Entity<TabStop>,
        radio: Entity<Radio>,
        after: Entity<TabStop>,
    }

    impl Render for Surface {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            gpui::div()
                .id("radio-test-parent")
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
                    }
                })
                .flex()
                .items_center()
                .gap_4()
                .child(self.before.clone())
                .child(
                    gpui::div()
                        .debug_selector(|| "radio".into())
                        .child(self.radio.clone()),
                )
                .child(self.after.clone())
        }
    }

    fn surface(
        app: &mut gpui::TestAppContext,
        disabled: bool,
    ) -> (VisualTestContext, Entity<Surface>, Rc<RefCell<Vec<bool>>>) {
        app.update(crate::init_liora);
        let changes = Rc::new(RefCell::new(Vec::new()));
        let observed = changes.clone();
        let handle = app.add_window(move |_, cx| Surface {
            before: cx.new(|cx| TabStop::new("radio-before", cx)),
            radio: cx.new(|cx| {
                let owner = cx.weak_entity();
                Radio::new(false, cx)
                    .label("Choice")
                    .disabled(disabled)
                    .on_change(move |window, cx| {
                        let radio = owner.upgrade().expect("the mounted Radio must be alive");
                        let focus = radio.read(cx).focus_handle(cx);
                        observed.borrow_mut().push(focus.is_focused(window));
                    })
            }),
            after: cx.new(|cx| TabStop::new("radio-after", cx)),
        });
        let root = handle.root(app).unwrap();
        let mut window = VisualTestContext::from_window(handle.into(), app);
        draw(&mut window);
        (window, root, changes)
    }

    fn controls(
        root: &Entity<Surface>,
        app: &gpui::TestAppContext,
    ) -> (Entity<TabStop>, Entity<Radio>, Entity<TabStop>) {
        root.read_with(app, |surface, _| {
            (
                surface.before.clone(),
                surface.radio.clone(),
                surface.after.clone(),
            )
        })
    }

    fn draw(window: &mut VisualTestContext) {
        window.update(|window, cx| window.draw(cx));
    }

    fn press(window: &mut VisualTestContext, key: &str) {
        window.simulate_keystrokes(key);
        window.update(|window, cx| {
            let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap();
            window.dispatch_event(
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                cx,
            );
        });
        draw(window);
    }

    #[test]
    fn radio_pointer_selection_requires_a_matching_primary_press() -> Result<(), &'static str> {
        let mut app = gpui::TestAppContext::single();
        let (mut window, root, changes) = surface(&mut app, false);
        let (_, radio, _) = controls(&root, &app);
        let inside = window
            .debug_bounds("radio")
            .ok_or("radio bounds are missing before pointer press and release checks")?
            .center();
        let outside = point(px(700.0), px(200.0));

        window.simulate_mouse_down(outside, MouseButton::Left, Modifiers::none());
        window.simulate_mouse_move(inside, Some(MouseButton::Left), Modifiers::none());
        draw(&mut window);
        window.simulate_mouse_up(inside, MouseButton::Left, Modifiers::none());
        draw(&mut window);
        radio.read_with(&app, |radio, _| assert!(!radio.checked));
        assert!(changes.borrow().is_empty(), "outside press must not select");

        window.simulate_mouse_down(inside, MouseButton::Left, Modifiers::none());
        window.simulate_mouse_move(outside, Some(MouseButton::Left), Modifiers::none());
        draw(&mut window);
        window.simulate_mouse_up(outside, MouseButton::Left, Modifiers::none());
        draw(&mut window);
        // A cancelled press leaves an unchecked, focused radio with its neutral stroke.
        window.update(|window, cx| {
            assert!(radio.focus_handle(cx).is_focused(window));
            let diameter = 16. * window.scale_factor();
            assert!(window.painted_quads().iter().any(|quad| {
                quad.bounds.size.width.0 == diameter
                    && quad.bounds.size.height.0 == diameter
                    && quad.border_color == cx.global::<liora_core::Config>().theme.neutral.border
            }));
        });
        radio.read_with(&app, |radio, _| assert!(!radio.checked));
        assert!(
            changes.borrow().is_empty(),
            "outside release must not select"
        );

        window.simulate_mouse_down(inside, MouseButton::Left, Modifiers::none());
        draw(&mut window);
        window.simulate_mouse_up(inside, MouseButton::Right, Modifiers::none());
        draw(&mut window);
        assert!(
            changes.borrow().is_empty(),
            "non-primary release must not select"
        );

        window.simulate_mouse_down(inside, MouseButton::Left, Modifiers::none());
        draw(&mut window);
        window.simulate_mouse_up(inside, MouseButton::Left, Modifiers::none());
        assert_eq!(*changes.borrow(), [true], "callback sees pointer focus");
        draw(&mut window);
        window.simulate_click(inside, Modifiers::none());
        draw(&mut window);
        radio.read_with(&app, |radio, _| assert!(radio.checked));
        assert_eq!(*changes.borrow(), [true], "selection callback runs once");
        app.quit();
        Ok(())
    }

    #[test]
    fn radio_enter_callback_reads_its_own_focus_once() {
        let mut app = gpui::TestAppContext::single();
        let (mut window, root, changes) = surface(&mut app, false);
        let (_, radio, _) = controls(&root, &app);
        let focus = radio.read_with(&app, |radio, cx| radio.focus_handle(cx));
        window.update(|window, cx| window.focus(&focus, cx));
        draw(&mut window);

        press(&mut window, "enter");
        assert_eq!(*changes.borrow(), [true], "callback sees keyboard focus");
        press(&mut window, "enter");
        press(&mut window, "space");
        assert_eq!(*changes.borrow(), [true], "selection callback runs once");
        app.quit();
    }

    #[test]
    fn radio_tab_activation_is_available_once_and_disabled_radio_is_skipped()
    -> Result<(), &'static str> {
        let mut app = gpui::TestAppContext::single();
        let (mut window, root, changes) = surface(&mut app, false);
        let (before, radio, after) = controls(&root, &app);
        let before_focus = before.read_with(&app, |button, cx| button.focus_handle(cx));
        let radio_focus = radio.read_with(&app, |radio, cx| radio.focus_handle(cx));
        let after_focus = after.read_with(&app, |button, cx| button.focus_handle(cx));
        window.update(|window, cx| window.focus(&before_focus, cx));
        draw(&mut window);
        press(&mut window, "tab");
        window.update(|window, cx| {
            assert!(radio_focus.is_focused(window));
            // A hollow ring must leave the indicator and the adjacent label unobscured.
            assert!(window.painted_quads().iter().any(|quad| {
                quad.border_widths.top.0 == 2. * window.scale_factor()
                    && quad.border_color == cx.global::<liora_core::Config>().theme.primary.base
                    && quad.background.is_transparent()
                    && quad.bounds.size.width == quad.bounds.size.height
            }));
        });
        press(&mut window, "space");
        radio.read_with(&app, |radio, _| assert!(radio.checked));
        assert_eq!(*changes.borrow(), [true]);
        press(&mut window, "space");
        press(&mut window, "enter");
        assert_eq!(*changes.borrow(), [true]);
        press(&mut window, "tab");
        window.update(|window, _| assert!(after_focus.is_focused(window)));
        press(&mut window, "shift-tab");
        window.update(|window, _| assert!(radio_focus.is_focused(window)));
        press(&mut window, "shift-tab");
        window.update(|window, _| assert!(before_focus.is_focused(window)));
        app.quit();

        let mut app = gpui::TestAppContext::single();
        let (mut window, root, changes) = surface(&mut app, true);
        let (before, radio, after) = controls(&root, &app);
        let before_focus = before.read_with(&app, |stop, cx| stop.focus_handle(cx));
        let radio_focus = radio.read_with(&app, |radio, cx| radio.focus_handle(cx));
        let after_focus = after.read_with(&app, |stop, cx| stop.focus_handle(cx));
        window.update(|window, cx| window.focus(&before_focus, cx));
        draw(&mut window);
        press(&mut window, "tab");
        window.update(|window, _| {
            assert!(!radio_focus.is_focused(window));
            assert!(after_focus.is_focused(window));
        });
        let disabled_position = window
            .debug_bounds("radio")
            .ok_or("disabled radio bounds are missing before pointer activation")?
            .center();
        window.simulate_click(disabled_position, Modifiers::none());
        draw(&mut window);
        window.update(|window, cx| window.focus(&radio_focus, cx));
        draw(&mut window);
        press(&mut window, "space");
        press(&mut window, "enter");
        radio.read_with(&app, |radio, _| assert!(!radio.checked));
        assert!(changes.borrow().is_empty());
        app.quit();
        Ok(())
    }

    #[test]
    fn radio_selection_updates_native_role_name_and_toggled_metadata() -> Result<(), &'static str> {
        use gpui::{
            Element,
            accesskit::{Node, Toggled},
        };

        let mut app = gpui::TestAppContext::single();
        let (mut window, root, changes) = surface(&mut app, false);
        let (_, radio, _) = controls(&root, &app);

        let initial_id = window.update(|window, cx| {
            radio.update(cx, |radio, cx| {
                let element = radio.render(window, cx).into_element();
                assert_eq!(element.a11y_role(), Some(gpui::Role::RadioButton));
                let mut node = Node::new(gpui::Role::RadioButton);
                element.write_a11y_info(&mut node);
                assert_eq!(node.label(), Some("Choice"));
                assert_eq!(node.toggled(), Some(Toggled::False));
                element.id()
            })
        });

        let inside = window
            .debug_bounds("radio")
            .ok_or("radio bounds are missing before selection metadata click")?
            .center();
        window.simulate_click(inside, Modifiers::none());
        draw(&mut window);
        assert_eq!(*changes.borrow(), [true]);
        window.update(|window, cx| {
            radio.update(cx, |radio, cx| {
                let element = radio.render(window, cx).into_element();
                let mut node = Node::new(gpui::Role::RadioButton);
                element.write_a11y_info(&mut node);
                assert_eq!(node.label(), Some("Choice"));
                assert_eq!(node.toggled(), Some(Toggled::True));
                assert_eq!(element.id(), initial_id);
            });
        });
        app.quit();
        Ok(())
    }
}
