//! Switch module.
//!
//! This public module implements the Liora binary switch/toggle component. It keeps the reusable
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

use crate::motion::MotionSpring;
use gpui::{
    AnimationExt, App, Context, ElementId, FocusHandle, Focusable, KeyBinding, MouseButton, Render,
    Window, prelude::*, px,
};
use liora_core::LocalizedText;
use std::rc::Rc;

gpui::actions!(
    switch,
    [
        #[doc = "Keyboard action that toggles the focused switch."]
        SwitchToggle
    ]
);

/// Fluent native GPUI component for rendering Liora switch.
pub struct Switch {
    id: Option<gpui::SharedString>,
    checked: bool,
    disabled: bool,
    aria_label: Option<LocalizedText>,
    pointer_armed: bool,
    focus_handle: FocusHandle,
    on_change: Option<Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>>,
}

impl Switch {
    /// Creates `Switch` initialized from the supplied checked.
    pub fn new(checked: bool, cx: &mut Context<Self>) -> Self {
        Self {
            id: None,
            checked,
            disabled: false,
            aria_label: None,
            pointer_armed: false,
            focus_handle: cx.focus_handle().tab_stop(true),
            on_change: None,
        }
    }
    /// Assigns a stable root element ID for automation and interaction isolation.
    pub fn id(mut self, id: impl Into<gpui::SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the accessible name without changing the switch ID or appearance.
    pub fn aria_label(mut self, label: impl Into<LocalizedText>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Toggles the disabled state and suppresses user interaction when enabled.
    pub fn disabled(mut self, d: bool) -> Self {
        self.disabled = d;
        self.pointer_armed = false;
        self.focus_handle = self.focus_handle.tab_stop(!d);
        self
    }
    /// Updates disabled state while preserving the component and focus identities.
    pub fn set_disabled(&mut self, disabled: bool, cx: &mut Context<Self>) {
        self.disabled = disabled;
        self.pointer_armed = false;
        self.focus_handle = self.focus_handle.clone().tab_stop(!disabled);
        cx.notify();
    }
    /// Registers a callback that runs when change occurs.
    pub fn on_change(mut self, cb: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(cb));
        self
    }

    /// Updates the stored on change value and keeps the existing component identity.
    pub fn set_on_change(&mut self, cb: impl Fn(bool, &mut Window, &mut App) + 'static) {
        self.on_change = Some(Rc::new(cb));
    }

    /// Returns whether checked is currently enabled or available.
    pub fn checked(&self) -> bool {
        self.checked
    }

    /// Synchronizes checked state without invoking the change callback.
    pub fn set_checked(&mut self, checked: bool, cx: &mut Context<Self>) {
        self.checked = checked;
        cx.notify();
    }

    /// Registers GPUI key bindings required for keyboard interaction.
    pub fn register_key_bindings(cx: &mut App) {
        cx.bind_keys([
            KeyBinding::new("space", SwitchToggle, None),
            KeyBinding::new("enter", SwitchToggle, None),
        ]);
    }

    fn toggle(
        switch: &gpui::WeakEntity<Self>,
        click: Option<&gpui::ClickEvent>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(switch) = switch.upgrade() else {
            return;
        };
        let change = switch.update(cx, |this, cx| {
            if let Some(event) = click {
                // Key-down already activates the switch. Only an armed pointer may click.
                let armed = std::mem::take(&mut this.pointer_armed);
                if !armed || !matches!(event, gpui::ClickEvent::Mouse(_)) {
                    return None;
                }
            }
            if this.disabled {
                return None;
            }
            this.checked = !this.checked;
            cx.notify();
            Some((this.checked, this.on_change.clone()?))
        });
        // Controlled callers can read the committed state during the callback.
        if let Some((checked, on_change)) = change {
            on_change(checked, window, cx);
        }
    }
}

impl Focusable for Switch {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for Switch {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = &cx.global::<liora_core::Config>().theme;
        let w = 40.0;
        let h = 22.0;
        let thumb_sz = 16.0;
        let thumb_start = 3.0;
        let thumb_end = w - thumb_sz - 3.0;
        let checked = self.checked;
        let to_left = if checked { thumb_end } else { thumb_start };
        let thumb_motion_id = ("liora-switch-thumb-motion", cx.entity().entity_id());

        let thumb_color = if self.disabled {
            theme.neutral.text_disabled
        } else if self.checked {
            crate::filled_foreground_or(theme.primary.base, theme.neutral.inverted)
        } else {
            theme.neutral.inverted
        };
        let track_color = if self.disabled {
            theme.neutral.hover
        } else if self.checked {
            theme.primary.base
        } else {
            theme.neutral.border
        };

        let track = gpui::div()
            .relative()
            .flex_none()
            .w(px(w))
            .h(px(h))
            .rounded(px(h / 2.0))
            .bg(track_color)
            // Paint a distinct edge without insetting the thumb or changing the track's size.
            .when(!self.checked && !self.disabled, |track| {
                track.child(
                    gpui::div()
                        .absolute()
                        .inset_0()
                        .rounded(px(h / 2.0))
                        .border_1()
                        .border_color(theme.neutral.text_3),
                )
            })
            .child(
                gpui::div()
                    .absolute()
                    .top(px((h - thumb_sz) / 2.0))
                    .w(px(thumb_sz))
                    .h(px(thumb_sz))
                    .rounded(px(thumb_sz / 2.0))
                    .bg(thumb_color)
                    .with_spring(
                        thumb_motion_id,
                        MotionSpring::Snappy.animation_to(px(to_left)),
                        |thumb, left| thumb.left(left),
                    ),
            );

        let id = self
            .id
            .clone()
            .map(ElementId::from)
            .unwrap_or_else(|| ("liora-switch", cx.entity().entity_id()).into());
        let name = self.aria_label.as_ref().map(|label| label.resolve(cx));
        let mut el = gpui::div()
            .id(id)
            .role(gpui::Role::Switch)
            .aria_toggled(self.checked.into())
            .when_some(name, |el, name| el.aria_label(name))
            .when(self.disabled, |el| {
                el.a11y_synthetic_children(|builder| builder.parent_node().set_disabled())
            })
            .track_focus(&self.focus_handle)
            // Reserve the same space for both input modes so the thumb never shifts.
            .p(px(2.0))
            .rounded(px((h + 4.0) / 2.0))
            .border_2()
            .border_color(gpui::transparent_black())
            .child(track);

        if !self.disabled {
            el = el
                .cursor_pointer()
                .focus_visible(|style| style.border_color(theme.primary.base));
        } else {
            el = el
                .cursor_not_allowed()
                .capture_any_mouse_down(|_, window, _| window.prevent_default());
        }

        let switch = cx.weak_entity();
        let keyboard_switch = switch.clone();
        let on_toggle = move |_: &SwitchToggle, window: &mut Window, cx: &mut App| {
            Self::toggle(&keyboard_switch, None, window, cx);
        };
        el.on_action(on_toggle)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.pointer_armed = !this.disabled),
            )
            .on_click(move |event, window, cx| Self::toggle(&switch, Some(event), window, cx))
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
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unchecked_track_outline_is_visible_without_changing_fill_or_size() {
        fn luminance(color: gpui::Hsla) -> f64 {
            let color: gpui::Rgba = color.into();
            [color.r, color.g, color.b]
                .into_iter()
                .zip([0.2126, 0.7152, 0.0722])
                .map(|(channel, weight)| {
                    let channel = f64::from(channel);
                    weight
                        * if channel <= 0.04045 {
                            channel / 12.92
                        } else {
                            ((channel + 0.055) / 1.055).powf(2.4)
                        }
                })
                .sum()
        }

        let mut custom = liora_theme::Theme::light();
        custom.neutral.border = gpui::rgb(0xeee6de).into();
        custom.neutral.text_3 = gpui::rgb(0x775544).into();
        for theme in [
            liora_theme::Theme::light(),
            liora_theme::Theme::dark(),
            custom,
        ] {
            let mut app = gpui::TestAppContext::single();
            let border = theme.neutral.text_3;
            let fill = theme.neutral.border;
            let surfaces = [theme.neutral.body, theme.neutral.card];
            let checked_fill = theme.primary.base;
            let disabled_fill = theme.neutral.hover;
            // A host can still replace the fill and the existing theme color used for the edge.
            app.update(|cx| liora_core::init_liora(cx, theme));
            for (checked, disabled, expected) in [
                (false, false, fill),
                (true, false, checked_fill),
                (false, true, disabled_fill),
                (true, true, disabled_fill),
            ] {
                let handle = app.open_window(gpui::size(px(100.0), px(60.0)), |_, cx| {
                    Switch::new(checked, cx).disabled(disabled)
                });
                let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
                window.update(|window, cx| {
                    window.draw(cx);
                    let scale = window.scale_factor();
                    let size = gpui::size(px(40.0).scale(scale), px(22.0).scale(scale));
                    let quads = window.painted_quads();
                    assert!(quads.iter().any(|quad| {
                        quad.bounds.size == size && quad.background == expected.into()
                    }));
                    let outline = quads.iter().find(|quad| {
                        quad.bounds.size == size
                            && quad.border_widths.top.0 == scale
                            && quad.border_color == border
                    });
                    assert_eq!(outline.is_some(), !checked && !disabled);
                    if let Some(outline) = outline {
                        // Composite the translucent dark edge over its track and surface.
                        for surface in surfaces {
                            let edge = luminance(surface.blend(fill).blend(outline.border_color));
                            let background = luminance(surface);
                            let ratio =
                                (edge.max(background) + 0.05) / (edge.min(background) + 0.05);
                            assert!(ratio >= 3.0, "track edge ratio {ratio:.3}");
                        }
                    }
                });
            }
            app.quit();
        }
    }

    #[test]
    fn checked_switch_contrast_preserves_translucent_unchecked_and_disabled_thumbs() {
        for alpha in [1.0, 0.5, 0.0] {
            let mut app = gpui::TestAppContext::single();
            let mut theme = liora_theme::Theme::dark();
            theme.primary.base = gpui::white().opacity(alpha);
            let legacy = theme.neutral.inverted;
            let disabled_color = theme.neutral.text_disabled;
            app.update(|cx| liora_core::init_liora(cx, theme));
            for checked in [false, true] {
                for disabled in [false, true] {
                    let handle = app.open_window(gpui::size(px(100.0), px(60.0)), |_, cx| {
                        Switch::new(checked, cx).disabled(disabled)
                    });
                    let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
                    window.update(|window, cx| {
                        window.draw(cx);
                        let expected = if disabled {
                            disabled_color
                        } else if checked && alpha == 1.0 {
                            gpui::black()
                        } else {
                            legacy
                        };
                        let thumb_size = 16.0 * window.scale_factor();
                        let thumbs: Vec<_> = window
                            .painted_quads()
                            .into_iter()
                            .filter(|quad| {
                                quad.bounds.size.width.0 == thumb_size
                                    && quad.bounds.size.height.0 == thumb_size
                            })
                            .map(|quad| quad.background)
                            .collect();
                        assert_eq!(thumbs, [gpui::Background::from(expected)]);
                    });
                }
            }
            app.quit();
        }
    }

    #[test]
    fn switch_applies_explicit_root_id() {
        use super::Switch;
        use gpui::{Element, ElementId, IntoElement, Render, TestAppContext, px, size};

        let mut app = TestAppContext::single();
        app.update(|cx| liora_core::init_liora(cx, liora_theme::Theme::light()));
        let window = app.open_window(size(px(160.0), px(80.0)), |_, cx| {
            Switch::new(false, cx).id("settings-switch")
        });

        let update_result = window.update(&mut app, |switch, window, cx| {
            let root = switch.render(window, cx).into_element();
            assert_eq!(root.id(), Some(ElementId::from("settings-switch")));
        });
        assert!(
            update_result.is_ok(),
            "rendering switch test window should succeed: {update_result:?}"
        );
        app.quit();
    }

    #[test]
    fn switch_callback_writeback_survives_redraw_and_disabled_input_until_reenabled()
    -> Result<(), Box<dyn std::error::Error>> {
        use gpui::{AppContext, Entity, Modifiers, TestAppContext, VisualTestContext};
        use std::{cell::RefCell, rc::Rc};

        struct Surface(Entity<Switch>);
        impl Render for Surface {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                gpui::div().size_full().p_4().child(
                    gpui::div()
                        .debug_selector(|| "writeback-switch".into())
                        .child(self.0.clone()),
                )
            }
        }

        fn assert_painted_state(
            window: &mut VisualTestContext,
            switch: &Entity<Switch>,
            disabled: bool,
        ) {
            window.update(|window, cx| {
                window.draw(cx);
                assert!(
                    !switch.read(cx).checked(),
                    "host checked writeback survives redraw"
                );
                let theme = &cx.global::<liora_core::Config>().theme;
                let color = if disabled {
                    theme.neutral.hover
                } else {
                    theme.neutral.border
                };
                let scale = window.scale_factor();
                let track_size = gpui::size(px(40.0).scale(scale), px(22.0).scale(scale));
                let tracks: Vec<_> = window
                    .painted_quads()
                    .into_iter()
                    .filter(|quad| {
                        quad.bounds.size == track_size
                            && quad.content_mask.bounds.contains(&quad.bounds.center())
                    })
                    .map(|quad| quad.background)
                    .collect();
                assert_eq!(
                    tracks,
                    [gpui::Background::from(color)],
                    "rendered host disabled state"
                );
            });
        }

        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let changes = Rc::new(RefCell::new(Vec::new()));
        let observed = changes.clone();
        let handle = app.add_window(move |_, cx| {
            Surface(cx.new(|cx| {
                let owner = cx.weak_entity();
                Switch::new(false, cx).on_change(move |checked, _, cx| {
                    observed.borrow_mut().push(checked);
                    assert!(
                        owner
                            .update(cx, |switch, cx| {
                                switch.set_checked(!checked, cx);
                                switch.set_disabled(true, cx);
                            })
                            .is_ok(),
                        "callback can synchronously write its own public entity"
                    );
                })
            }))
        });
        let root = handle.root(&mut app)?;
        let switch = root.read_with(&app, |surface, _| surface.0.clone());
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        assert_painted_state(&mut window, &switch, false);
        let inside = window
            .debug_bounds("writeback-switch")
            .ok_or("writeback switch has no painted bounds")?
            .center();
        window.simulate_mouse_move(inside, None, Modifiers::none());
        window.simulate_click(inside, Modifiers::none());
        assert_eq!(*changes.borrow(), [true]);
        assert_painted_state(&mut window, &switch, true);

        window.simulate_click(inside, Modifiers::none());
        window.update(|window, cx| window.focus(&switch.focus_handle(cx), cx));
        window.simulate_keystrokes("enter space");
        assert_painted_state(&mut window, &switch, true);
        assert_eq!(
            *changes.borrow(),
            [true],
            "disabled pointer and keys are inert"
        );

        switch.update(&mut app, |switch, cx| switch.set_disabled(false, cx));
        assert_painted_state(&mut window, &switch, false);
        assert_eq!(
            *changes.borrow(),
            [true],
            "reenabling does not invoke on_change"
        );
        window.simulate_keystrokes("enter");
        assert_painted_state(&mut window, &switch, true);
        assert_eq!(
            *changes.borrow(),
            [true, true],
            "one new activation, no setter recursion"
        );
        app.quit();
        Ok(())
    }

    #[test]
    fn switch_callback_reads_committed_state_once_per_pointer_or_keyboard_toggle()
    -> Result<(), Box<dyn std::error::Error>> {
        use gpui::{
            AppContext, Entity, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, PlatformInput,
            TestAppContext, VisualTestContext,
        };
        use std::{cell::RefCell, rc::Rc};

        struct Surface(Entity<Switch>);
        impl Render for Surface {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                gpui::div().w_full().h_full().p_4().child(
                    gpui::div()
                        .debug_selector(|| "programmatic-switch".into())
                        .child(self.0.clone()),
                )
            }
        }

        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let changes = Rc::new(RefCell::new(Vec::new()));
        let observed = changes.clone();
        let handle = app.add_window(move |_, cx| {
            Surface(cx.new(|cx| {
                let owner = cx.weak_entity();
                Switch::new(false, cx).on_change(move |checked, _, cx| {
                    let switch = owner.upgrade();
                    assert_eq!(switch.as_ref().map(|s| s.read(cx).checked()), Some(checked));
                    observed.borrow_mut().push(checked);
                })
            }))
        });
        let root = handle.root(&mut app)?;
        let switch = root.read_with(&app, |surface, _| surface.0.clone());
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.draw(cx));

        switch.update(&mut app, |switch, cx| switch.set_checked(true, cx));
        window.update(|window, cx| window.draw(cx));
        assert!(
            changes.borrow().is_empty(),
            "programmatic updates are silent"
        );
        let checked = switch.read_with(&app, |switch, _| switch.checked());
        assert!(checked);

        let bounds = window
            .debug_bounds("programmatic-switch")
            .ok_or("switch should have painted bounds")?;
        window.simulate_mouse_down(bounds.center(), gpui::MouseButton::Left, Modifiers::none());
        window.update(|window, cx| window.draw(cx));
        assert!(changes.borrow().is_empty());
        window.simulate_mouse_up(bounds.center(), gpui::MouseButton::Left, Modifiers::none());
        window.update(|window, cx| window.draw(cx));

        let checked = switch.read_with(&app, |switch, _| switch.checked());
        assert!(!checked);
        assert_eq!(*changes.borrow(), [false]);

        let expected = [false, true, false];
        for (key, count) in [("enter", 2), ("space", 3)] {
            window.update(|window, cx| -> Result<(), Box<dyn std::error::Error>> {
                assert!(switch.focus_handle(cx).is_focused(window));
                let keystroke = Keystroke::parse_with_os(key, cx.platform_info().os)?;
                window.dispatch_event(
                    PlatformInput::KeyDown(KeyDownEvent {
                        keystroke: keystroke.clone(),
                        is_held: false,
                        prefer_character_input: false,
                    }),
                    cx,
                );
                assert_eq!(*changes.borrow(), expected[..count], "{key} down");
                window.dispatch_event(PlatformInput::KeyUp(KeyUpEvent { keystroke }), cx);
                Ok(())
            })?;
            window.update(|window, cx| window.draw(cx));
            assert_eq!(*changes.borrow(), expected[..count], "{key} up");
        }
        app.quit();
        Ok(())
    }
}
