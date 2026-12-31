//! Native plain-text clipboard helpers shared by copyable components.
//!
//! Call [`write_text_to_clipboard`] from an event handler to replace the system
//! clipboard, or use [`clipboard_text`] when composing a GPUI clipboard item.
//! Read back text with `cx.read_clipboard(gpui::ClipboardKind::Standard).and_then(|item| item.text())`.

use gpui::{App, ClipboardItem};

/// Writes plain text to the native clipboard.
pub fn write_text_to_clipboard(cx: &mut App, text: impl Into<String>) {
    cx.write_clipboard(gpui::ClipboardKind::Standard, clipboard_text(text));
}
/// Creates a reusable GPUI clipboard item for plain text.
pub fn clipboard_text(text: impl Into<String>) -> ClipboardItem {
    ClipboardItem::new_string(text.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::Platform as _;
    use gpui::{Context, IntoElement, Render, TestAppContext, VisualTestContext, Window};
    use std::error::Error;

    struct ClipboardWriter;

    impl Render for ClipboardWriter {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            crate::Button::new("Write clipboard")
                .id("clipboard-helper-write")
                .on_click(cx.listener(|_, _, _, cx| {
                    write_text_to_clipboard(cx, "helper 中文\n🦀");
                }))
        }
    }

    #[gpui::test]
    fn public_clipboard_helper_replaces_text_from_pointer_callback(app: &mut TestAppContext) {
        let result = check_public_clipboard_helper(app);
        assert!(result.is_ok(), "{result:?}");
    }

    fn check_public_clipboard_helper(app: &mut TestAppContext) -> Result<(), Box<dyn Error>> {
        app.update(crate::init_liora);
        let handle = app.add_window(|_, _| ClipboardWriter);
        let mut window = VisualTestContext::from_window(handle.into(), app);
        window.update(|window, cx| window.draw(cx));
        let bounds = window
            .debug_bounds("clipboard-helper-write")
            .ok_or("clipboard writer button bounds")?;
        app.platform().write_clipboard(
            gpui::ClipboardKind::Standard,
            ClipboardItem::new_string("sentinel".into()),
        );
        window.simulate_click(bounds.center(), gpui::Modifiers::none());
        assert_eq!(
            app.platform()
                .read_clipboard(gpui::ClipboardKind::Standard)
                .and_then(|item| item.text())
                .as_deref(),
            Some("helper 中文\n🦀")
        );
        app.quit();
        Ok(())
    }
}
