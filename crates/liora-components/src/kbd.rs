//! Kbd module
//!
//! This public module implements the Liora keyboard shortcut keycap component. It keeps the reusable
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

use gpui::{
    App, Hsla, IntoElement, Pixels, RenderOnce, SharedString, ViewElement as Component, Window,
    div, prelude::*, px,
};
use liora_core::Config;

fn label_element(label: SharedString, id: SharedString) -> impl gpui::Element {
    div()
        .id(id)
        .role(gpui::Role::Label)
        .aria_value(label.clone())
        .min_w_0()
        .max_w_full()
        .whitespace_normal()
        .text_center()
        .child(label)
}

/// Displays one key or chord without registering a shortcut.
/// Clones share the formatted label and can be reused across render passes.
#[derive(Clone)]
pub struct Kbd {
    id: SharedString,
    label: SharedString,
    size: KbdSize,
    color: Option<Hsla>,
    bg: Option<Hsla>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Size presets for [`Kbd`]
pub enum KbdSize {
    /// Compact keycap for dense toolbars
    Small,
    /// Default keycap size
    Medium,
    /// Larger keycap for documentation and empty states
    Large,
}

impl Kbd {
    /// Creates a keycap from a display label such as `⌘K`, `Ctrl`, or `Enter`
    #[track_caller]
    pub fn new(label: impl Into<SharedString>) -> Self {
        let location = std::panic::Location::caller();
        Self {
            id: format!(
                "liora-kbd:{}:{}:{}",
                location.file(),
                location.line(),
                location.column()
            )
            .into(),
            label: label.into(),
            size: KbdSize::Medium,
            color: None,
            bg: None,
        }
    }

    /// Formats an already resolved GPUI keystroke for the requested platform.
    /// Retain and clone this keycap until the binding or platform changes.
    #[track_caller]
    pub fn from_keystroke(key: &gpui::Keystroke, os: gpui::OperatingSystem) -> Self {
        // GPUI's display formatter omits Fn in the pinned revision. Keep the
        // modifier visible until the upstream formatter includes it.
        let display = key.display(os);
        let label = if key.modifiers.function {
            format!("fn-{display}")
        } else {
            display.to_string()
        };
        Self::new(label)
    }

    /// Sets a stable identity for siblings constructed in a loop or shared helper
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = id.into();
        self
    }

    /// Applies the small sizing preset
    pub fn small(mut self) -> Self {
        self.size = KbdSize::Small;
        self
    }

    /// Applies the large sizing preset
    pub fn large(mut self) -> Self {
        self.size = KbdSize::Large;
        self
    }

    /// Applies an explicit text color
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    /// Applies an explicit keycap background color
    pub fn bg(mut self, bg: Hsla) -> Self {
        self.bg = Some(bg);
        self
    }

    fn metrics(&self) -> (Pixels, Pixels, Pixels) {
        match self.size {
            KbdSize::Small => (px(11.0), px(3.0), px(6.0)),
            KbdSize::Medium => (px(12.0), px(4.0), px(8.0)),
            KbdSize::Large => (px(14.0), px(5.0), px(10.0)),
        }
    }
}

impl RenderOnce for Kbd {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = &cx.global::<Config>().theme;
        let (font_size, py, pxv) = self.metrics();
        div()
            // Prefer moving a whole keycap to the next row. Only a chord
            // wider than its host needs to wrap inside the keycap.
            .flex_none()
            .min_w_0()
            .max_w_full()
            .flex()
            .items_center()
            .justify_center()
            .rounded_md()
            .border_1()
            .border_color(theme.neutral.border)
            .bg(self.bg.unwrap_or(theme.neutral.hover))
            .px(pxv)
            .py(py)
            .text_size(font_size)
            .text_color(self.color.unwrap_or(theme.neutral.text_2))
            .font_family("monospace")
            .child(label_element(self.label, self.id))
    }
}

impl IntoElement for Kbd {
    type Element = Component<Self>;
    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcuts_follow_gpui_and_keep_their_formatted_storage() {
        use gpui::OperatingSystem::{Linux, Mac, Windows};
        for (os, expected) in [(Mac, "⌘K"), (Linux, "ctrl-K"), (Windows, "ctrl-K")] {
            let key = gpui::Keystroke::parse_with_os("secondary-k", os).unwrap();
            let keycap = Kbd::from_keystroke(&key, os);
            assert_eq!(keycap.label.as_ref(), expected);
        }
        // GPUI stores short labels inline. Use a heap-backed chord to check
        // that repeated clones share the original formatted bytes.
        let key = gpui::Keystroke::parse("ctrl-alt-shift-backspace").unwrap();
        let keycap = Kbd::from_keystroke(&key, Linux);
        for _ in 0..1000 {
            assert_eq!(keycap.clone().label.as_ptr(), keycap.label.as_ptr());
        }
        let function = gpui::Keystroke::parse("fn-shift-left").unwrap();
        assert_eq!(Kbd::from_keystroke(&function, Mac).label.as_ref(), "fn-⇧←");
        assert_eq!(Kbd::new("secondary-k").label.as_ref(), "secondary-k");
    }

    #[test]
    fn long_shortcuts_fit_a_narrow_host_without_losing_glyphs() {
        struct Surface(f32);
        impl gpui::Render for Surface {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .w(px(self.0))
                    .flex()
                    .items_start()
                    .underline()
                    .whitespace_nowrap()
                    .child(Kbd::new("ctrl-alt-shift-backspace").large().bg(gpui::red()))
            }
        }
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let handle = app.open_window(gpui::size(px(520.), px(220.)), |_, _| Surface(500.));
        let mut visual = gpui::VisualTestContext::from_window(handle.into(), &app);
        let mut measure = |width| {
            handle
                .update(&mut visual, |surface, _, cx| {
                    surface.0 = width;
                    cx.notify();
                })
                .unwrap();
            visual.update(|window, cx| {
                window.refresh();
                window.draw(cx);
                let cap = window
                    .painted_quads()
                    .into_iter()
                    .find(|q| q.background == gpui::red().into())
                    .unwrap()
                    .bounds;
                let lines = window.painted_underlines();
                let scale = window.scale_factor();
                assert!(cap.size.width.0 <= width * scale + 1.);
                for line in &lines {
                    assert!(line.bounds.left().0 >= cap.left().0 + 9. * scale);
                    assert!(line.bounds.right().0 <= cap.right().0 - 9. * scale);
                    assert!(line.bounds.bottom() <= cap.bottom());
                }
                (
                    lines.len(),
                    lines
                        .iter()
                        .map(|line| line.bounds.size.width.0)
                        .sum::<f32>(),
                )
            })
        };
        let wide = measure(500.);
        let narrow = measure(115.);
        assert_eq!(wide.0, 1);
        assert!(narrow.0 > 1);
        assert!((wide.1 - narrow.1).abs() <= narrow.0 as f32);
        assert_eq!(wide, measure(500.));
        app.quit();
    }

    #[test]
    fn kbd_label_exports_native_element_metadata() {
        use gpui::Element;
        let element = label_element("⌘K".into(), "kbd-test-label".into());
        let mut node = gpui::accesskit::Node::new(gpui::Role::Label);
        element.write_a11y_info(&mut node);
        assert_eq!(element.a11y_role(), Some(gpui::Role::Label));
        assert!(element.id().is_some());
        assert_eq!(node.value(), Some("⌘K"));
    }

    #[test]
    fn kbd_sizes_preserve_text_padding_and_background() -> gpui::Result<()> {
        struct Surface;
        impl gpui::Render for Surface {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .flex()
                    .items_start()
                    .gap_4()
                    .underline()
                    .child(Kbd::new("Ctrl").small().bg(gpui::red()))
                    .child(Kbd::new("Ctrl").bg(gpui::red()))
                    .child(Kbd::new("Ctrl").large().bg(gpui::red()))
            }
        }
        let mut app = gpui::TestAppContext::single();
        app.update(|cx| liora_core::init_liora(cx, liora_theme::Theme::light()));
        let handle = app.open_window(gpui::size(px(400.0), px(100.0)), |_, _| Surface);
        let mut visual = gpui::VisualTestContext::from_window(handle.into(), &app);
        visual.update(|window, cx| {
            window.draw(cx);
            let mut lines = window.painted_underlines();
            lines.sort_by(|a, b| a.bounds.left().cmp(&b.bounds.left()));
            let mut quads: Vec<_> = window
                .painted_quads()
                .into_iter()
                .filter(|q| {
                    q.background == gpui::red().into()
                        && q.content_mask.bounds.contains(&q.bounds.center())
                })
                .collect();
            quads.sort_by(|a, b| a.bounds.left().cmp(&b.bounds.left()));
            assert_eq!(lines.len(), 3);
            assert_eq!(quads.len(), 3);
            let scale = window.scale_factor();
            for ((line, quad), padding) in lines.iter().zip(&quads).zip([6.0, 8.0, 10.0]) {
                assert!(
                    ((line.bounds.left().0 - quad.bounds.left().0) / scale - padding - 1.0).abs()
                        < 1.0
                );
                assert!(
                    ((quad.bounds.size.width.0 - line.bounds.size.width.0) / scale
                        - 2.0 * padding
                        - 2.0)
                        .abs()
                        < 1.0
                );
                assert!(quad.bounds.contains(&line.bounds.origin));
            }
            assert!(
                quads
                    .windows(2)
                    .all(|pair| pair[0].bounds.size.height < pair[1].bounds.size.height)
            );
        });
        app.quit();
        Ok(())
    }

    #[test]
    fn kbd_font_size_is_independent_of_ancestor_text_size() -> gpui::Result<()> {
        struct Surface(Pixels);
        impl gpui::Render for Surface {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .flex()
                    .items_start()
                    .underline()
                    .text_size(self.0)
                    .child(Kbd::new("Ctrl").large().bg(gpui::red()))
            }
        }

        let mut app = gpui::TestAppContext::single();
        app.update(|cx| liora_core::init_liora(cx, liora_theme::Theme::light()));
        let handle = app.open_window(gpui::size(px(400.0), px(120.0)), |_, _| Surface(px(10.0)));
        let mut visual = gpui::VisualTestContext::from_window(handle.into(), &app);
        let measure = |window: &mut Window, cx: &mut App| -> gpui::Result<_> {
            window.draw(cx);
            let lines = window.painted_underlines();
            assert_eq!(lines.len(), 1);
            let quad = window
                .painted_quads()
                .into_iter()
                .find(|quad| quad.background == gpui::red().into())
                .ok_or_else(|| std::io::Error::other("rendered keycap background"))?;
            Ok((lines[0].bounds.size, quad.bounds.size))
        };
        let (text_size, keycap_size) = visual.update(measure)?;
        assert!(text_size.width.0 > 0.0);
        handle.update(&mut app, |surface, _, cx| {
            surface.0 = px(48.0);
            cx.notify();
        })?;
        assert_eq!(visual.update(measure)?, (text_size, keycap_size));
        app.quit();
        Ok(())
    }

    #[test]
    fn kbd_size_presets_track_state() {
        assert_eq!(Kbd::new("Esc").small().size, KbdSize::Small);
        assert_eq!(Kbd::new("Enter").large().size, KbdSize::Large);
    }
}
