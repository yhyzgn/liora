//! Checkbox module.
//!
//! This public module implements the Liora single checkbox control with keyboard and pointer interaction. It keeps the reusable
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

use crate::motion::pop_in;
use gpui::{
    App, Context, EventEmitter, FocusHandle, Focusable, Hsla, KeyBinding, MouseButton, Render,
    Rgba, Window, prelude::*, px,
};
use liora_core::LocalizedText;
use liora_icons::Icon;
use liora_icons_lucide::IconName;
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
    checkbox,
    [
        #[doc = "Keyboard action that toggles the focused checkbox."]
        CheckboxToggle
    ]
);

/// Fluent native GPUI component for rendering Liora checkbox.
pub struct Checkbox {
    checked: bool,
    indeterminate: bool,
    disabled: bool,
    label: Option<LocalizedText>,
    aria_label: Option<LocalizedText>,
    pointer_armed: bool,
    focus_handle: FocusHandle,
    on_change: Option<Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>>,
}

#[derive(Clone, Copy)]
/// Fluent native GPUI component for rendering Liora checkbox changed.
pub struct CheckboxChanged(pub bool);

impl EventEmitter<CheckboxChanged> for Checkbox {}

impl Checkbox {
    /// Creates `Checkbox` initialized from the supplied checked.
    pub fn new(checked: bool, cx: &mut Context<Self>) -> Self {
        Self {
            checked,
            indeterminate: false,
            disabled: false,
            label: None,
            aria_label: None,
            pointer_armed: false,
            focus_handle: cx.focus_handle().tab_stop(true),
            on_change: None,
        }
    }

    /// Configures the tri-state indeterminate appearance (commonly used by
    /// "Select All" headers when only a subset of items is checked).
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    /// Returns whether this checkbox is currently checked.
    pub fn is_checked(&self) -> bool {
        self.checked
    }

    /// Returns whether this checkbox is currently in the indeterminate state.
    pub fn is_indeterminate(&self) -> bool {
        self.indeterminate
    }

    /// Updates the checked state at runtime and clears any indeterminate state.
    pub fn set_checked(&mut self, checked: bool, cx: &mut Context<Self>) {
        if self.checked == checked && !self.indeterminate {
            return;
        }
        self.checked = checked;
        self.indeterminate = false;
        cx.notify();
    }

    /// Updates the tri-state indeterminate appearance at runtime.
    pub fn set_indeterminate(&mut self, indeterminate: bool, cx: &mut Context<Self>) {
        if self.indeterminate == indeterminate {
            return;
        }
        self.indeterminate = indeterminate;
        cx.notify();
    }

    /// Toggles the disabled state and suppresses user interaction when enabled.
    pub fn disabled(mut self, d: bool) -> Self {
        self.disabled = d;
        self.pointer_armed = false;
        self.focus_handle = self.focus_handle.tab_stop(!d);
        self
    }
    /// Returns the stable user-facing label for this value.
    pub fn label(mut self, text: impl Into<LocalizedText>) -> Self {
        self.label = Some(text.into());
        self
    }
    /// Sets the accessible name without changing the visible label.
    /// Without an override, the visible label supplies the accessible name.
    pub fn aria_label(mut self, label: impl Into<LocalizedText>) -> Self {
        self.aria_label = Some(label.into());
        self
    }
    /// Registers a callback that runs when change occurs.
    pub fn on_change(mut self, cb: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(cb));
        self
    }

    // Markdown rebinds retained task checkboxes when a document changes.
    #[cfg(feature = "markdown")]
    pub(crate) fn sync(
        &mut self,
        checked: bool,
        on_change: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) {
        self.checked = checked;
        self.on_change = Some(Rc::new(on_change));
    }

    /// Updates the stored disabled value and keeps the existing component identity.
    pub fn set_disabled(&mut self, d: bool, cx: &mut Context<Self>) {
        self.disabled = d;
        self.pointer_armed = false;
        self.focus_handle = self.focus_handle.clone().tab_stop(!d);
        cx.notify();
    }

    /// Registers GPUI key bindings required for keyboard interaction.
    pub fn register_key_bindings(cx: &mut App) {
        cx.bind_keys([
            KeyBinding::new("space", CheckboxToggle, None),
            KeyBinding::new("enter", CheckboxToggle, None),
        ]);
    }

    fn toggle(
        checkbox: &gpui::WeakEntity<Self>,
        click: Option<&gpui::ClickEvent>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(checkbox) = checkbox.upgrade() else {
            return;
        };
        let change = checkbox.update(cx, |this, cx| {
            if let Some(event) = click {
                // Key-down already activates the checkbox. Only an armed pointer may click.
                let armed = std::mem::take(&mut this.pointer_armed);
                if !armed || !matches!(event, gpui::ClickEvent::Mouse(_)) {
                    return None;
                }
            }
            if this.disabled {
                return None;
            }
            // Clicking an indeterminate checkbox always resolves to checked.
            if this.indeterminate {
                this.indeterminate = false;
                this.checked = true;
            } else {
                this.checked = !this.checked;
            }
            cx.emit(CheckboxChanged(this.checked));
            cx.notify();
            Some((this.checked, this.on_change.clone()?))
        });
        // A controlled caller may disable this checkbox during the callback.
        if let Some((checked, on_change)) = change {
            on_change(checked, window, cx);
        }
    }
}

impl Focusable for Checkbox {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for Checkbox {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = &cx.global::<liora_core::Config>().theme;
        // The indicator belongs to the focusable row and cannot track a second focus handle.
        let focus_visible = crate::keyboard_focus_visible(&self.focus_handle, window);
        let sz = 16.0;

        let active = self.checked || self.indeterminate;
        let (bg, border, check_color) = if self.disabled {
            (
                theme.neutral.hover,
                theme.neutral.border,
                theme.neutral.text_disabled,
            )
        } else if active {
            (
                theme.primary.base,
                theme.primary.base,
                crate::filled_foreground_or(theme.primary.base, theme.neutral.inverted),
            )
        } else {
            (
                rgba(0, 0, 0, 0.0),
                if focus_visible {
                    theme.primary.base
                } else {
                    theme.neutral.border
                },
                rgba(0, 0, 0, 0.0),
            )
        };

        let label = self.label.as_ref().map(|label| label.resolve(cx));
        let name = self
            .aria_label
            .as_ref()
            .map(|label| label.resolve(cx))
            .or_else(|| label.clone());
        let disabled = self.disabled;
        let checkbox = cx.weak_entity();
        let keyboard_checkbox = checkbox.clone();
        let toggled = if self.indeterminate {
            gpui::Toggled::Mixed
        } else {
            self.checked.into()
        };
        let mut row = gpui::div()
            .id(("liora-checkbox", cx.entity().entity_id()))
            .role(gpui::Role::CheckBox)
            .aria_toggled(toggled)
            .when_some(name, |row, name| row.aria_label(name))
            .when(disabled, |row| {
                row.a11y_synthetic_children(|builder| builder.parent_node().set_disabled())
            })
            .track_focus(&self.focus_handle)
            .flex()
            .flex_row()
            .items_center()
            .gap_2()
            .on_action(move |_: &CheckboxToggle, window, cx| {
                Self::toggle(&keyboard_checkbox, None, window, cx);
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.pointer_armed = !this.disabled),
            )
            .on_click(move |event, window, cx| Self::toggle(&checkbox, Some(event), window, cx))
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
            });

        if !self.disabled {
            row = row.cursor_pointer();
        } else {
            row = row
                .cursor_not_allowed()
                .capture_any_mouse_down(|_, window, _| window.prevent_default());
        }

        let mut box_el = gpui::div()
            .flex_none()
            .relative()
            .w(px(sz))
            .h(px(sz))
            .rounded(px(2.0))
            .bg(bg)
            .border_1()
            .border_color(border)
            .flex()
            .items_center()
            .justify_center();

        if focus_visible && !self.disabled {
            box_el = box_el.child(
                gpui::div()
                    .absolute()
                    .top(px(-4.0))
                    .left(px(-4.0))
                    .size(px(sz + 6.0))
                    .rounded(px(4.0))
                    .border_2()
                    .border_color(theme.primary.base),
            );
        }

        if self.indeterminate {
            box_el = box_el.child(pop_in(
                (
                    "liora-checkbox-indeterminate-motion",
                    cx.entity().entity_id(),
                ),
                gpui::div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(Icon::new(IconName::Minus).size(px(12.0)).color(check_color)),
            ));
        } else if self.checked {
            box_el = box_el.child(pop_in(
                ("liora-checkbox-check-motion", cx.entity().entity_id()),
                gpui::div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(Icon::new(IconName::Check).size(px(12.0)).color(check_color)),
            ));
        }

        row = row.child(box_el);

        if let Some(label) = label {
            row = row.child(
                gpui::div()
                    .text_size(px(theme.font_size.md))
                    .text_color(theme.neutral.text_1)
                    .child(label),
            );
        }

        row
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Button, Switch};
    use gpui::{AppContext, Entity, Modifiers, VisualTestContext, point};
    use std::cell::RefCell;

    #[test]
    fn checkbox_resolves_shared_foreground_and_preserves_native_checked_fill_states() {
        use gpui::{
            Element,
            accesskit::{Node, Toggled},
        };

        for alpha in [1.0, 0.5, 0.0] {
            let mut app = gpui::TestAppContext::single();
            let mut theme = liora_theme::Theme::dark();
            theme.primary.base = gpui::white().opacity(alpha);
            theme.neutral.inverted = gpui::rgb(0xe3aaff).into();
            let legacy = theme.neutral.inverted;
            app.update(|cx| liora_core::init_liora(cx, theme));
            for checked in [true, false] {
                for disabled in [false, true] {
                    let handle = app.open_window(gpui::size(px(220.0), px(60.0)), |_, cx| {
                        Checkbox::new(checked, cx)
                            .label("Contrast choice")
                            .disabled(disabled)
                    });
                    handle
                        .update(&mut app, |checkbox, window, cx| {
                            let theme = &cx.global::<liora_core::Config>().theme;
                            if checked && !disabled {
                                // Test-support exposes quads, not the checkmark's SVG paint color.
                                assert_eq!(
                                    crate::filled_foreground_or(
                                        theme.primary.base,
                                        theme.neutral.inverted,
                                    ),
                                    if alpha == 1.0 { gpui::black() } else { legacy },
                                );
                            }
                            let element = checkbox.render(window, cx).into_element();
                            assert_eq!(element.a11y_role(), Some(gpui::Role::CheckBox));
                            let mut node = Node::new(element.a11y_role().unwrap());
                            element.write_a11y_info(&mut node);
                            assert_eq!(node.label(), Some("Contrast choice"));
                            assert_eq!(
                                node.toggled(),
                                Some(if checked {
                                    Toggled::True
                                } else {
                                    Toggled::False
                                })
                            );
                        })
                        .unwrap();
                    let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
                    window.update(|window, cx| {
                        window.draw(cx);
                        if disabled || (checked && alpha > 0.0) {
                            let theme = &cx.global::<liora_core::Config>().theme;
                            let expected = if disabled {
                                theme.neutral.hover
                            } else {
                                theme.primary.base
                            };
                            let size = 16.0 * window.scale_factor();
                            assert!(window.painted_quads().iter().any(|quad| {
                                quad.bounds.size.width.0 == size
                                    && quad.bounds.size.height.0 == size
                                    && quad.background == gpui::Background::from(expected)
                            }));
                        }
                    });
                }
            }
            app.quit();
        }
    }

    struct ToggleSurface {
        checkbox: Entity<Checkbox>,
        switch: Entity<Switch>,
        changes: Rc<RefCell<Vec<(&'static str, bool)>>>,
    }

    impl Render for ToggleSurface {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            gpui::div()
                .flex()
                .gap_4()
                .child(Button::new("Before").id("toggle-before"))
                .child(
                    gpui::div()
                        .debug_selector(|| "checkbox".into())
                        .child(self.checkbox.clone()),
                )
                .child(
                    gpui::div()
                        .debug_selector(|| "switch".into())
                        .child(self.switch.clone()),
                )
                .child(Button::new("After").id("toggle-after").on_click({
                    let changes = self.changes.clone();
                    move |_, _, _| changes.borrow_mut().push(("after", true))
                }))
        }
    }

    fn surface(
        app: &mut gpui::TestAppContext,
    ) -> Result<(VisualTestContext, Entity<ToggleSurface>), Box<dyn std::error::Error>> {
        app.update(crate::init_liora);
        let changes = Rc::new(RefCell::new(Vec::new()));
        let handle = app.add_window(move |_, cx| ToggleSurface {
            checkbox: cx.new(|cx| {
                Checkbox::new(false, cx)
                    .label("Remember choice")
                    .on_change({
                        let changes = changes.clone();
                        move |checked, _, _| changes.borrow_mut().push(("checkbox", checked))
                    })
            }),
            switch: cx.new(|cx| {
                Switch::new(false, cx)
                    .aria_label("Background sync")
                    .on_change({
                        let changes = changes.clone();
                        move |checked, _, _| changes.borrow_mut().push(("switch", checked))
                    })
            }),
            changes,
        });
        let entity = handle.root(app)?;
        let mut window = VisualTestContext::from_window(handle.into(), app);
        draw(&mut window);
        Ok((window, entity))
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

    fn check_self_disable(key: Option<&str>) -> Result<(), Box<dyn std::error::Error>> {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let changes = Rc::new(RefCell::new(Vec::new()));
        let checkbox = app.new(|cx| {
            let owner = cx.weak_entity();
            let changes = changes.clone();
            Checkbox::new(false, cx)
                .label("Remember choice")
                .on_change(move |checked, _, cx| {
                    changes.borrow_mut().push(("callback", checked));
                    if !checked {
                        assert!(
                            owner
                                .update(cx, |item, cx| item.set_disabled(true, cx))
                                .is_ok()
                        );
                    }
                })
        });
        let subscription = app.update(|cx| {
            let changes = changes.clone();
            cx.subscribe(&checkbox, move |_, event: &CheckboxChanged, _| {
                changes.borrow_mut().push(("event", event.0));
            })
        });
        let handle = app.add_window(|_, cx| ToggleSurface {
            checkbox: checkbox.clone(),
            switch: cx.new(|cx| Switch::new(false, cx)),
            changes: changes.clone(),
        });
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        draw(&mut window);
        let inside = window
            .debug_bounds("checkbox")
            .ok_or("missing checkbox")?
            .origin
            + point(px(8.0), px(8.0));
        let focus = checkbox.read_with(&app, |item, cx| item.focus_handle(cx));
        window.update(|window, cx| window.focus(&focus, cx));
        draw(&mut window);
        let activate = |window: &mut VisualTestContext| match key {
            Some(key) => press(window, key),
            None => {
                window.simulate_mouse_down(inside, MouseButton::Left, Modifiers::none());
                draw(window);
                window.simulate_mouse_up(inside, MouseButton::Left, Modifiers::none());
                draw(window);
            }
        };

        // Establish normal delivery order before the next toggle disables itself.
        let enabled = [("callback", true), ("event", true)];
        activate(&mut window);
        assert_eq!(*changes.borrow(), enabled);
        changes.borrow_mut().clear();
        activate(&mut window);
        let disabled = [("callback", false), ("event", false)];
        assert_eq!(*changes.borrow(), disabled);
        draw(&mut window);
        window.update(|window, _| assert!(focus.is_focused(window)));
        press(&mut window, "enter");
        press(&mut window, "space");
        window.simulate_click(inside, Modifiers::none());
        draw(&mut window);
        assert_eq!(*changes.borrow(), disabled);

        changes.borrow_mut().clear();
        checkbox.update(&mut app, |item, cx| item.set_disabled(false, cx));
        draw(&mut window);
        window.simulate_click(inside, Modifiers::none());
        assert_eq!(*changes.borrow(), enabled);
        drop(subscription);
        app.quit();
        Ok(())
    }

    #[test]
    fn checkbox_self_disable_from_pointer() -> Result<(), Box<dyn std::error::Error>> {
        check_self_disable(None)
    }

    #[test]
    fn checkbox_self_disable_from_enter() -> Result<(), Box<dyn std::error::Error>> {
        check_self_disable(Some("enter"))
    }

    #[test]
    fn checkbox_self_disable_from_space() -> Result<(), Box<dyn std::error::Error>> {
        check_self_disable(Some("space"))
    }

    #[test]
    fn toggle_controls_require_an_inside_press_and_release_across_redraws()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut app = gpui::TestAppContext::single();
        let (mut window, root) = surface(&mut app)?;
        let outside = point(px(700.0), px(200.0));
        for selector in ["checkbox", "switch"] {
            let inside = window
                .debug_bounds(selector)
                .ok_or("toggle bounds are missing before outside-press and outside-release checks")?
                .origin
                + point(px(8.0), px(8.0));
            window.simulate_mouse_down(outside, MouseButton::Left, Modifiers::none());
            window.simulate_mouse_move(inside, Some(MouseButton::Left), Modifiers::none());
            draw(&mut window);
            window.simulate_mouse_up(inside, MouseButton::Left, Modifiers::none());
            draw(&mut window);
            assert!(root.read_with(&app, |surface, _| surface.changes.borrow().is_empty()));
            window.simulate_mouse_down(inside, MouseButton::Left, Modifiers::none());
            draw(&mut window);
            window.simulate_mouse_up(outside, MouseButton::Left, Modifiers::none());
            draw(&mut window);
            assert!(root.read_with(&app, |surface, _| surface.changes.borrow().is_empty()));
        }
        for selector in ["checkbox", "switch"] {
            let inside = window
                .debug_bounds(selector)
                .ok_or("toggle bounds are missing before matching inside press and release")?
                .origin
                + point(px(8.0), px(8.0));
            window.simulate_mouse_down(inside, MouseButton::Left, Modifiers::none());
            draw(&mut window);
            window.simulate_mouse_up(inside, MouseButton::Left, Modifiers::none());
            draw(&mut window);
        }
        root.read_with(&app, |surface, _| {
            assert_eq!(
                *surface.changes.borrow(),
                [("checkbox", true), ("switch", true)]
            )
        });
        app.quit();
        Ok(())
    }

    #[test]
    fn toggle_focus_ring_follows_input_without_blurring() -> Result<(), Box<dyn std::error::Error>>
    {
        use liora_core::{ThemeMode, apply_theme_mode};

        let mut app = gpui::TestAppContext::single();
        let (mut window, root) = surface(&mut app)?;
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            window.update(|window, cx| apply_theme_mode(window, cx, mode));
            draw(&mut window);
            for (selector, focus) in root.read_with(&app, |view, cx| {
                [
                    ("switch", view.switch.focus_handle(cx)),
                    ("checkbox", view.checkbox.focus_handle(cx)),
                ]
            }) {
                let bounds = window.debug_bounds(selector).unwrap();
                // Check the painted outline separately from the checked fill and focus identity.
                for keyboard in [false, true, false, false, true, false] {
                    if keyboard {
                        press(&mut window, "space");
                    } else {
                        window.simulate_click(
                            bounds.origin + point(px(8.), px(8.)),
                            Modifiers::none(),
                        );
                        draw(&mut window);
                    }
                    assert_eq!(window.debug_bounds(selector), Some(bounds));
                    window.update(|window, cx| {
                        assert!(focus.is_focused(window));
                        let color = cx.global::<liora_core::Config>().theme.primary.base;
                        let ring = window.painted_quads().iter().any(|quad| {
                            quad.border_widths.top.0 == 2. * window.scale_factor()
                                && quad.border_color == color
                        });
                        assert_eq!(ring, keyboard, "{selector} in {mode:?}");
                    });
                }
            }
        }
        app.quit();
        Ok(())
    }

    #[test]
    fn toggle_controls_traverse_and_activate_once_with_full_application_init()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut app = gpui::TestAppContext::single();
        let (mut window, root) = surface(&mut app)?;
        window.update(|window, cx| window.focus_next(cx));
        draw(&mut window);
        let checkbox_bounds = window
            .debug_bounds("checkbox")
            .ok_or("checkbox bounds are missing before keyboard traversal")?;
        let switch_bounds = window
            .debug_bounds("switch")
            .ok_or("switch bounds are missing before keyboard traversal")?;
        press(&mut window, "tab");
        let checkbox_focus = root.read_with(&app, |surface, cx| surface.checkbox.focus_handle(cx));
        window.update(|window, _| assert!(checkbox_focus.is_focused(window)));
        press(&mut window, "space");
        assert_eq!(window.debug_bounds("checkbox"), Some(checkbox_bounds));
        press(&mut window, "enter");
        press(&mut window, "ctrl-enter");
        press(&mut window, "tab");
        let switch_focus = root.read_with(&app, |surface, cx| surface.switch.focus_handle(cx));
        window.update(|window, _| assert!(switch_focus.is_focused(window)));
        press(&mut window, "enter");
        assert_eq!(window.debug_bounds("switch"), Some(switch_bounds));
        press(&mut window, "space");
        press(&mut window, "tab");
        press(&mut window, "enter");
        press(&mut window, "shift-tab");
        press(&mut window, "shift-tab");
        press(&mut window, "space");
        root.read_with(&app, |surface, _| {
            assert_eq!(
                *surface.changes.borrow(),
                [
                    ("checkbox", true),
                    ("checkbox", false),
                    ("switch", true),
                    ("switch", false),
                    ("after", true),
                    ("checkbox", true)
                ]
            )
        });
        app.quit();
        Ok(())
    }

    #[test]
    fn focused_disabled_toggle_controls_stay_inert_and_reenable_with_same_identity()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut app = gpui::TestAppContext::single();
        let (mut window, root) = surface(&mut app)?;
        let (checkbox, switch) = root.read_with(&app, |surface, _| {
            (surface.checkbox.clone(), surface.switch.clone())
        });
        let checkbox_focus = checkbox.read_with(&app, |checkbox, cx| checkbox.focus_handle(cx));
        let switch_focus = switch.read_with(&app, |switch, cx| switch.focus_handle(cx));
        for selector in ["checkbox", "switch"] {
            let inside = window
                .debug_bounds(selector)
                .ok_or("toggle bounds are missing before press-and-disable checks")?
                .origin
                + point(px(8.0), px(8.0));
            window.simulate_mouse_down(inside, MouseButton::Left, Modifiers::none());
            window.update(|window, cx| {
                checkbox.update(cx, |checkbox, cx| checkbox.set_disabled(true, cx));
                switch.update(cx, |switch, cx| switch.set_disabled(true, cx));
                window.draw(cx);
            });
            window.simulate_mouse_up(inside, MouseButton::Left, Modifiers::none());
            press(&mut window, "enter");
            press(&mut window, "space");
            window.simulate_click(inside, Modifiers::none());
            draw(&mut window);
            assert!(root.read_with(&app, |surface, _| {
                surface
                    .changes
                    .borrow()
                    .iter()
                    .all(|(name, _)| *name == "after")
            }));
            press(&mut window, "tab");
            press(&mut window, "enter");
            window.update(|window, cx| {
                checkbox.update(cx, |checkbox, cx| checkbox.set_disabled(false, cx));
                switch.update(cx, |switch, cx| switch.set_disabled(false, cx));
                assert_eq!(checkbox.focus_handle(cx), checkbox_focus);
                assert_eq!(switch.focus_handle(cx), switch_focus);
                window.draw(cx);
            });
        }
        press(&mut window, "shift-tab");
        press(&mut window, "space");
        press(&mut window, "shift-tab");
        press(&mut window, "enter");
        root.read_with(&app, |surface, _| {
            assert_eq!(
                *surface.changes.borrow(),
                [
                    ("after", true),
                    ("after", true),
                    ("switch", true),
                    ("checkbox", true)
                ]
            )
        });
        app.quit();
        Ok(())
    }

    #[test]
    fn toggle_controls_cancel_a_press_when_disabled_then_reenabled_before_release()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut app = gpui::TestAppContext::single();
        let (mut window, root) = surface(&mut app)?;
        let (checkbox, switch) = root.read_with(&app, |surface, _| {
            (surface.checkbox.clone(), surface.switch.clone())
        });
        for selector in ["checkbox", "switch"] {
            let inside = window
                .debug_bounds(selector)
                .ok_or("toggle bounds are missing before disable-reenable press cancellation")?
                .origin
                + point(px(8.0), px(8.0));
            window.simulate_mouse_down(inside, MouseButton::Left, Modifiers::none());
            for disabled in [true, false] {
                window.update(|window, cx| {
                    checkbox.update(cx, |checkbox, cx| checkbox.set_disabled(disabled, cx));
                    switch.update(cx, |switch, cx| switch.set_disabled(disabled, cx));
                    window.draw(cx);
                });
            }
            window.simulate_mouse_up(inside, MouseButton::Left, Modifiers::none());
            draw(&mut window);
            assert!(root.read_with(&app, |surface, _| surface.changes.borrow().is_empty()));
            window.simulate_click(inside, Modifiers::none());
            draw(&mut window);
            root.read_with(&app, |surface, _| {
                assert_eq!(surface.changes.borrow().last(), Some(&(selector, true)))
            });
            root.read_with(&app, |surface, _| surface.changes.borrow_mut().clear());
        }
        app.quit();
        Ok(())
    }

    #[test]
    fn toggle_controls_write_role_checked_and_name_on_the_stable_native_root()
    -> Result<(), Box<dyn std::error::Error>> {
        use gpui::{
            Element,
            accesskit::{Node, Toggled},
        };
        let mut app = gpui::TestAppContext::single();
        let (mut window, root) = surface(&mut app)?;
        let (checkbox, switch) = root.read_with(&app, |surface, _| {
            (surface.checkbox.clone(), surface.switch.clone())
        });
        let initial = window.update(|window, cx| {
            let checkbox_id = checkbox.update(cx, |checkbox, cx| {
                let element = checkbox.render(window, cx).into_element();
                assert_eq!(element.a11y_role(), Some(gpui::Role::CheckBox));
                let mut node = Node::new(element.a11y_role().unwrap());
                element.write_a11y_info(&mut node);
                assert_eq!(node.label(), Some("Remember choice"));
                assert_eq!(node.toggled(), Some(Toggled::False));
                element.id()
            });
            let switch_id = switch.update(cx, |switch, cx| {
                let element = switch.render(window, cx).into_element();
                assert_eq!(element.a11y_role(), Some(gpui::Role::Switch));
                let mut node = Node::new(element.a11y_role().unwrap());
                element.write_a11y_info(&mut node);
                assert_eq!(node.label(), Some("Background sync"));
                assert_eq!(node.toggled(), Some(Toggled::False));
                element.id()
            });
            (checkbox_id, switch_id)
        });
        for selector in ["checkbox", "switch"] {
            let inside = window
                .debug_bounds(selector)
                .ok_or("toggle bounds are missing before role and checked-state clicks")?
                .origin
                + point(px(8.0), px(8.0));
            window.simulate_click(inside, Modifiers::none());
            draw(&mut window);
        }
        window.update(|window, cx| {
            checkbox.update(cx, |checkbox, cx| {
                checkbox.aria_label = Some("Remember this account".into());
                let element = checkbox.render(window, cx).into_element();
                let mut node = Node::new(gpui::Role::CheckBox);
                element.write_a11y_info(&mut node);
                assert_eq!(node.label(), Some("Remember this account"));
                assert_eq!(node.toggled(), Some(Toggled::True));
                assert_eq!(element.id(), initial.0);
                assert_eq!(
                    checkbox.label.as_ref().unwrap().resolve(cx).as_ref(),
                    "Remember choice"
                );
            });
            switch.update(cx, |switch, cx| {
                let element = switch.render(window, cx).into_element();
                let mut node = Node::new(gpui::Role::Switch);
                element.write_a11y_info(&mut node);
                assert_eq!(node.label(), Some("Background sync"));
                assert_eq!(node.toggled(), Some(Toggled::True));
                assert_eq!(element.id(), initial.1);
            });
        });
        app.quit();
        Ok(())
    }

    #[gpui::test]
    fn checkbox_indeterminate_reports_mixed_a11y_and_resolves_to_checked_on_toggle(
        cx: &mut gpui::TestAppContext,
    ) {
        cx.update(crate::init_liora);
        let events = Rc::new(RefCell::new(Vec::<bool>::new()));
        let observed = events.clone();
        let handle = cx.add_window(move |_, cx| {
            Checkbox::new(false, cx)
                .indeterminate(true)
                .label("Select all")
                .on_change(move |checked, _, _| observed.borrow_mut().push(checked))
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), cx);
        window.update(|window, cx| {
            window.draw(cx);
        });
        handle
            .update(&mut window, |checkbox, window, cx| {
                assert!(checkbox.is_indeterminate());
                assert!(!checkbox.is_checked());
                let element = checkbox.render(window, cx).into_element();
                let mut node = gpui::accesskit::Node::new(gpui::Role::CheckBox);
                element.write_a11y_info(&mut node);
                assert_eq!(node.toggled(), Some(gpui::Toggled::Mixed));
            })
            .unwrap();

        // Activating an indeterminate checkbox resolves to checked = true.
        let focus = handle
            .update(&mut window, |checkbox, _, cx| checkbox.focus_handle(cx))
            .unwrap();
        window.update(|window, cx| {
            window.focus(&focus, cx);
            window.draw(cx);
        });
        window.simulate_keystrokes("space");
        window.update(|window, cx| window.draw(cx));
        handle
            .update(&mut window, |checkbox, _, _| {
                assert!(!checkbox.is_indeterminate());
                assert!(checkbox.is_checked());
            })
            .unwrap();
        assert_eq!(*events.borrow(), [true]);
    }
}
