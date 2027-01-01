//! Window Frame module.
//!
//! This public module implements native app-window frame helpers for Liora GPUI
//! applications. Liora apps can keep the platform system frame or opt into a
//! lightweight custom native GPUI titlebar without introducing a WebView or web
//! runtime layer.
//!
//! ## Usage model
//!
//! Apply [`apply_window_frame_mode`] while constructing `gpui::WindowOptions`,
//! then wrap the root content in [`AppWindowFrame`] when a custom frame is
//! selected. Store the selected [`WindowFrameMode`] in application state so the
//! frame choice survives normal GPUI render passes and window recreation.
//!
//! ## Design contract
//!
//! The implementation should only adapt GPUI window/frame primitives, use Liora
//! theme tokens for custom chrome, preserve platform/server decorations when
//! [`WindowFrameMode::System`] is selected, and avoid app-specific host-application
//! resources in this SDK crate.

use crate::{Space, Text, TitleBar};
use gpui::{
    AnyElement, App, InteractiveElement, IntoElement, ParentElement, RenderOnce, SharedString,
    Styled, ViewElement as Component, Window, WindowDecorations, WindowOptions, div, point, px,
};
use liora_core::Config;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
/// Options that control window frame mode behavior.
pub enum WindowFrameMode {
    #[default]
    /// Uses the platform/system window-frame behavior.
    System,
    /// Uses Liora's custom native titlebar and client-side window controls.
    Custom,
}

impl WindowFrameMode {
    /// Returns whether custom is currently true for this value.
    pub fn is_custom(self) -> bool {
        matches!(self, Self::Custom)
    }

    /// Creates this value from custom.
    pub fn from_custom(custom: bool) -> Self {
        if custom { Self::Custom } else { Self::System }
    }

    /// Returns the stable user-facing label for this value.
    pub fn label(self) -> &'static str {
        match self {
            Self::System => "System frame",
            Self::Custom => "Custom frame",
        }
    }
}

/// Applies the GPUI window options required by the selected frame mode.
///
/// `System` keeps platform/server decorations. `Custom` follows Zed's official
/// GPUI pattern: create the window with a transparent titlebar on macOS/Windows,
/// let the app handle dragging, and request client-side decorations on Linux.
pub fn apply_window_frame_mode(mut options: WindowOptions, mode: WindowFrameMode) -> WindowOptions {
    match mode {
        WindowFrameMode::System => {
            if let Some(titlebar) = options.titlebar.as_mut() {
                titlebar.appears_transparent = false;
                titlebar.traffic_light_position = None;
            }
            options.is_movable = true;
            options.app_owns_titlebar_drag = false;
            options.window_decorations = Some(WindowDecorations::Server);
        }
        WindowFrameMode::Custom => {
            if let Some(titlebar) = options.titlebar.as_mut() {
                titlebar.appears_transparent = true;
                titlebar.traffic_light_position = Some(point(px(12.0), px(12.0)));
            }
            // Keep native movement enabled for custom titlebar drag controls;
            // macOS separately uses app-owned titlebar dragging.
            options.is_movable = true;
            options.app_owns_titlebar_drag = true;
            options.window_decorations = Some(WindowDecorations::Client);
        }
    }
    options
}

/// Result returned by [`request_window_frame_mode`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowFrameChange {
    /// The current platform accepted a live decoration request.
    AppliedLive,
    /// The current platform only reads titlebar/frame options while creating a window.
    RequiresWindowReopen,
}

/// Returns whether GPUI can switch the native frame mode on an open window.
///
/// GPUI exposes live decoration requests for Linux client/server decorations.
/// This matches Zed's own compatibility boundary: Windows/macOS titlebar
/// visibility comes from `TitlebarOptions::appears_transparent` at window
/// creation time, while Linux/FreeBSD can request client/server decorations.
pub fn window_frame_mode_can_switch_live() -> bool {
    cfg!(any(target_os = "linux", target_os = "freebsd"))
}

/// Requests the runtime GPUI decoration mode for an already-open window.
///
/// Apps should always call [`apply_window_frame_mode`] when opening a window so
/// the initial platform window is created with matching frame options. The
/// return value tells callers whether a live switch happened or whether they
/// need to close/reopen the window with new `WindowOptions`.
pub fn request_window_frame_mode(window: &mut Window, mode: WindowFrameMode) -> WindowFrameChange {
    if !window_frame_mode_can_switch_live() {
        return WindowFrameChange::RequiresWindowReopen;
    }

    let decorations = match mode {
        WindowFrameMode::System => WindowDecorations::Server,
        WindowFrameMode::Custom => WindowDecorations::Client,
    };
    window.request_decorations(decorations);
    WindowFrameChange::AppliedLive
}

/// Convenience control for switching between system and custom frames.
pub fn frame_mode_switch_row(switch: impl IntoElement, mode: WindowFrameMode) -> impl IntoElement {
    Space::new()
        .gap_sm()
        .child(Text::new("Frame"))
        .child(switch)
        .child(Text::new(mode.label()).size(px(12.0)))
}

/// Fluent native GPUI component for rendering Liora app window frame.
pub struct AppWindowFrame {
    titlebar: TitleBar,
    mode: WindowFrameMode,
    content: AnyElement,
}

impl AppWindowFrame {
    /// Creates `AppWindowFrame` initialized from the supplied title and content.
    pub fn new(title: impl Into<SharedString>, content: impl IntoElement) -> Self {
        Self {
            titlebar: TitleBar::new().title(title),
            mode: WindowFrameMode::System,
            content: content.into_any_element(),
        }
    }

    /// Replaces the full titlebar configuration used in custom frame mode.
    pub fn titlebar(mut self, titlebar: TitleBar) -> Self {
        self.titlebar = titlebar;
        self
    }

    /// Sets the subtitle value used by the component.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.titlebar = self.titlebar.subtitle(subtitle);
        self
    }

    /// Selects the rendering mode used by this component.
    pub fn mode(mut self, mode: WindowFrameMode) -> Self {
        self.mode = mode;
        self
    }

    /// Adds a titlebar action item.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.titlebar = self.titlebar.action(action);
        self
    }

    /// Adds titlebar action items.
    pub fn actions(mut self, actions: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.titlebar = self.titlebar.actions(actions);
        self
    }

    /// Registers a callback that runs when the custom close control is clicked.
    pub fn on_close(mut self, close: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.titlebar = self.titlebar.on_close(close);
        self
    }
}

struct KeyboardNavigation {
    _subscription: gpui::Subscription,
}

impl gpui::Global for KeyboardNavigation {}

pub(crate) fn init_keyboard_navigation(cx: &mut App) {
    if cx.has_global::<KeyboardNavigation>() {
        return;
    }
    // Focused consumers own Tab, including propagation to their parent or native IME
    let subscription = cx.observe_keystrokes(|event, window, cx| {
        if event.action.is_none() && window.focused(cx).is_none() {
            handle_unhandled_tab(&event.keystroke, window, cx);
        }
    });
    cx.set_global(KeyboardNavigation {
        _subscription: subscription,
    });
}

// Modal boundaries must follow exactly the same shortcut rules as the window.
pub(crate) fn is_navigation_tab(keystroke: &gpui::Keystroke) -> bool {
    let modifiers = keystroke.modifiers;
    keystroke.key == "tab"
        && !modifiers.control
        && !modifiers.alt
        && !modifiers.platform
        && !modifiers.function
}

pub(crate) fn handle_unhandled_tab(keystroke: &gpui::Keystroke, window: &mut Window, cx: &mut App) {
    if is_navigation_tab(keystroke) {
        if keystroke.modifiers.shift {
            window.focus_prev(cx);
        } else {
            window.focus_next(cx);
        }
        cx.stop_propagation();
    }
}

impl RenderOnce for AppWindowFrame {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let root = div().size_full().on_key_down(|event, window, cx| {
            handle_unhandled_tab(&event.keystroke, window, cx);
        });
        if !self.mode.is_custom() {
            return root.child(self.content).into_any_element();
        }

        let theme = cx.global::<Config>().theme.clone();
        let titlebar = self.titlebar.render(window, cx);

        root.flex()
            .flex_col()
            .bg(theme.neutral.body)
            .child(titlebar)
            .child(div().flex_1().min_h_0().child(self.content))
            .into_any_element()
    }
}

impl IntoElement for AppWindowFrame {
    type Element = Component<Self>;

    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{AppContext, Entity, FocusHandle, Focusable, InteractiveElement, Render};
    use std::{cell::Cell, rc::Rc};

    struct FrameCloseSurface(Rc<Cell<usize>>);

    impl Render for FrameCloseSurface {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            let closes = self.0.clone();
            AppWindowFrame::new(
                "Window frame behavior",
                div()
                    .debug_selector(|| "frame-content".into())
                    .child("Content"),
            )
            .mode(WindowFrameMode::Custom)
            .on_close(move |_, _| closes.set(closes.get() + 1))
        }
    }

    #[test]
    fn custom_frame_shows_close_control_and_dispatches_close_callback()
    -> Result<(), Box<dyn std::error::Error>> {
        use gpui::{Modifiers, MouseButton, point};

        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let closes = Rc::new(Cell::new(0));
        let host_closes = closes.clone();
        let handle = app.open_window(gpui::size(gpui::px(640.0), gpui::px(480.0)), move |_, _| {
            FrameCloseSurface(host_closes)
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            window.refresh();
            window.draw(cx);
        });

        assert!(window.debug_bounds("frame-content").is_some());
        let close = window
            .debug_bounds("liora-window-frame-close")
            .ok_or("custom frame should paint its close control")?;
        let hit = close.origin + point(close.size.width / 2.0, close.size.height / 2.0);
        window.simulate_mouse_down(hit, MouseButton::Left, Modifiers::none());
        window.simulate_mouse_up(hit, MouseButton::Left, Modifiers::none());
        window.update(|window, cx| {
            window.draw(cx);
        });

        assert_eq!(closes.get(), 1, "close action should dispatch once");
        app.quit();
        Ok(())
    }

    struct FrameKeyboardSurface {
        mode: WindowFrameMode,
        first: Entity<crate::Input>,
        disabled: Entity<crate::Input>,
        next: Entity<crate::Input>,
        consuming: FocusHandle,
        modified_tabs: Rc<Cell<usize>>,
    }

    impl Render for FrameKeyboardSurface {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            let modified_tabs = self.modified_tabs.clone();
            div()
                .on_key_down(move |event, _, cx| {
                    let modifiers = event.keystroke.modifiers;
                    if event.keystroke.key == "tab"
                        && (modifiers.control
                            || modifiers.alt
                            || modifiers.platform
                            || modifiers.function)
                    {
                        modified_tabs.set(modified_tabs.get() + 1);
                        cx.stop_propagation();
                    }
                })
                .child(
                    AppWindowFrame::new(
                        "Keyboard traversal",
                        div()
                            .flex()
                            .flex_col()
                            .child(self.first.clone())
                            .child(self.disabled.clone())
                            .child(self.next.clone())
                            .child(
                                div()
                                    .id("tab-consuming-child")
                                    .track_focus(&self.consuming)
                                    .on_key_down(|event, _, cx| {
                                        if event.keystroke.key == "tab" {
                                            cx.stop_propagation();
                                        }
                                    })
                                    .child("Child-owned Tab"),
                            ),
                    )
                    .mode(self.mode),
                )
        }
    }

    #[test]
    fn frame_tab_traversal_from_input_respects_disabled_children_and_modifiers() {
        for mode in [WindowFrameMode::System, WindowFrameMode::Custom] {
            let mut app = gpui::TestAppContext::single();
            app.update(crate::init_liora);
            let (first, disabled, next, first_focus, next_focus, consuming) = app.update(|cx| {
                let first = cx.new(|cx| crate::Input::new("Search", cx));
                let disabled = cx.new(|cx| crate::Input::new("Disabled", cx).disabled(true));
                let next = cx.new(|cx| crate::Input::new("Next", cx));
                let first_focus = first.read(cx).focus_handle(cx);
                let next_focus = next.read(cx).focus_handle(cx);
                let consuming = cx.focus_handle().tab_stop(true);
                (first, disabled, next, first_focus, next_focus, consuming)
            });
            let child_focus = consuming.clone();
            let modified_tabs = Rc::new(Cell::new(0));
            let observed_modified = modified_tabs.clone();
            let handle = app.add_window(move |_, _| FrameKeyboardSurface {
                mode,
                first,
                disabled,
                next,
                consuming,
                modified_tabs,
            });
            let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
            window.update(|window, cx| {
                window.draw(cx);
                window.focus(&first_focus, cx);
            });
            for modified in ["ctrl-tab", "alt-tab", "cmd-tab", "fn-tab"] {
                window.simulate_keystrokes(modified);
                window.update(|window, cx| {
                    window.draw(cx);
                    assert!(
                        first_focus.is_focused(window),
                        "{mode:?}: {modified} moved focus"
                    );
                });
            }
            assert_eq!(
                observed_modified.get(),
                4,
                "modified Tab must reach the parent"
            );
            window.simulate_keystrokes("tab");
            window.update(|window, cx| {
                window.draw(cx);
                assert!(
                    next_focus.is_focused(window),
                    "{mode:?}: Tab must leave search and skip disabled Input"
                );
            });
            window.simulate_keystrokes("shift-tab");
            window.update(|window, cx| {
                window.draw(cx);
                assert!(
                    first_focus.is_focused(window),
                    "{mode:?}: Shift+Tab must return to search"
                );
                window.focus(&child_focus, cx);
            });
            window.simulate_keystrokes("tab");
            window.update(|window, cx| {
                window.draw(cx);
                assert!(
                    child_focus.is_focused(window),
                    "{mode:?}: child-consumed Tab reached root fallback"
                );
            });
            app.quit();
        }
    }

    struct FrameCompletionSurface {
        mode: WindowFrameMode,
        completed: bool,
        completions: usize,
        resets: usize,
    }

    impl Render for FrameCompletionSurface {
        fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
            AppWindowFrame::new(
                "Completion traversal",
                div()
                    .flex()
                    .flex_col()
                    .child(
                        crate::Button::new("Complete")
                            .id("frame-complete")
                            .disabled(self.completed)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.completed = true;
                                this.completions += 1;
                                cx.notify();
                            })),
                    )
                    .child(
                        crate::Button::new("Reset")
                            .id("frame-reset")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.completed = false;
                                this.resets += 1;
                                cx.notify();
                            })),
                    ),
            )
            .mode(self.mode)
            .titlebar(TitleBar::new().window_controls(false))
        }
    }

    fn press(
        window: &mut gpui::VisualTestContext,
        key: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        window.simulate_keystrokes(key);
        window.update(|window, cx| {
            let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os)?;
            window.dispatch_event(
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                cx,
            );
            Ok(())
        })
    }

    #[test]
    fn unhandled_real_tab_enters_from_blur_and_recovers_after_button_completion()
    -> Result<(), Box<dyn std::error::Error>> {
        for mode in [WindowFrameMode::System, WindowFrameMode::Custom] {
            let mut app = gpui::TestAppContext::single();
            app.update(crate::init_liora);
            app.update(init_keyboard_navigation);
            let handle = app.add_window(move |_, _| FrameCompletionSurface {
                mode,
                completed: false,
                completions: 0,
                resets: 0,
            });
            let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
            window.update(|window, cx| {
                window.draw(cx);
                assert!(window.focused(cx).is_none());
            });
            window.simulate_keystrokes("shift-tab");
            let reset_focus = window.update(|window, cx| {
                window.draw(cx);
                window
                    .focused(cx)
                    .ok_or("real Shift+Tab must enter at the last stop")
            })?;
            press(&mut window, "enter")?;
            handle.read_with(&app, |surface, _| assert_eq!(surface.resets, 1))?;
            window.update(|window, cx| window.blur(cx));
            window.simulate_keystrokes("tab");
            window.update(|window, cx| {
                window.draw(cx);
                assert!(
                    !reset_focus.is_focused(window),
                    "real Tab must enter at the first stop"
                );
                assert!(window.focused(cx).is_some());
            });
            press(&mut window, "enter")?;
            window.update(|window, cx| {
                window.draw(cx);
            });
            handle.read_with(&app, |surface, _| {
                assert!(surface.completed);
                assert_eq!(surface.completions, 1);
                assert_eq!(surface.resets, 1);
            })?;
            window.simulate_keystrokes("tab");
            window.update(|window, cx| {
                window.draw(cx);
                assert!(
                    reset_focus.is_focused(window),
                    "Tab after completion must reach the same Reset"
                );
            });
            press(&mut window, "enter")?;
            handle.read_with(&app, |surface, _| {
                assert!(!surface.completed);
                assert_eq!(surface.resets, 2);
            })?;
            window.simulate_keystrokes("tab");
            window.update(|window, cx| {
                window.draw(cx);
                assert!(
                    !reset_focus.is_focused(window),
                    "Button-owned Tab must not move twice"
                );
            });
            press(&mut window, "enter")?;
            handle.read_with(&app, |surface, _| {
                assert!(surface.completed);
                assert_eq!(surface.completions, 2);
                assert_eq!(surface.resets, 2);
            })?;
            app.quit();
        }
        Ok(())
    }

    #[test]
    fn frame_modes_preserve_caller_frame_pacing_and_window_constraints() {
        for mode in [WindowFrameMode::System, WindowFrameMode::Custom] {
            let options = apply_window_frame_mode(
                WindowOptions {
                    inactive_frame_interval: None,
                    is_resizable: false,
                    is_minimizable: false,
                    ..WindowOptions::default()
                },
                mode,
            );
            assert_eq!(options.inactive_frame_interval, None);
            assert!(!options.is_resizable);
            assert!(!options.is_minimizable);
        }
    }

    #[test]
    fn frame_mode_tracks_custom_state_and_labels() {
        assert!(!WindowFrameMode::System.is_custom());
        assert!(WindowFrameMode::Custom.is_custom());
        assert_eq!(WindowFrameMode::from_custom(false), WindowFrameMode::System);
        assert_eq!(WindowFrameMode::from_custom(true), WindowFrameMode::Custom);
        assert_eq!(WindowFrameMode::Custom.label(), "Custom frame");
    }

    #[test]
    fn window_frame_options_switch_between_server_and_client_decorations() {
        let custom = apply_window_frame_mode(WindowOptions::default(), WindowFrameMode::Custom);
        assert!(
            custom
                .titlebar
                .as_ref()
                .is_some_and(|titlebar| titlebar.appears_transparent)
        );
        assert!(custom.is_movable);
        assert!(custom.app_owns_titlebar_drag);
        assert_eq!(custom.window_decorations, Some(WindowDecorations::Client));

        let system = apply_window_frame_mode(custom, WindowFrameMode::System);
        assert!(
            system
                .titlebar
                .as_ref()
                .is_some_and(|titlebar| !titlebar.appears_transparent)
        );
        assert!(system.is_movable);
        assert!(!system.app_owns_titlebar_drag);
        assert_eq!(system.window_decorations, Some(WindowDecorations::Server));
    }
}
