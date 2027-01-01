//! Guard a destructive action with an explicit choice.
//! The example reports the choice without deleting application data.

use gpui::IntoElement;
use liora_components::{Button, Popconfirm, Space, toast_success, toast_warning};

pub fn basic_popconfirm() -> impl IntoElement {
    Space::new()
        .wrap()
        .gap_md()
        .child(
            Popconfirm::new(Button::new("Delete").danger())
                .id("docs-popconfirm-delete")
                // Keep the safe exit explicit beside the destructive action.
                .title("Delete this task permanently?")
                .confirm_text("Delete")
                .cancel_text("Keep task")
                .on_confirm(|_, _| toast_success!("Deleted"))
                .on_cancel(|_, _| toast_warning!("Cancelled")),
        )
        .child(
            Popconfirm::new(Button::new("Archive"))
                .id("docs-popconfirm-archive")
                .title("Archive this item?")
                .confirm_text("Yes")
                .cancel_text("No"),
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{
        Context, ParentElement, Render, Styled, TestAppContext, VisualTestContext, Window, div, px,
        size,
    };

    struct Host;

    impl Render for Host {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            liora_core::render_active_popover_in_window(window, cx);
            div()
                .size_full()
                .child(basic_popconfirm())
                .child(liora_components::PortalLayer)
        }
    }

    fn press(window: &mut VisualTestContext, key: &str) {
        window.simulate_keystrokes(key);
        window.update(|window, cx| {
            let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os)
                .expect("test keystroke must parse");
            window.dispatch_event(
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                cx,
            );
            // GPUI completes frame cleanup inside draw before the next interaction.
            window.draw(cx);
        });
    }

    #[test]
    fn docs_basic_popconfirm_opens_and_escape_closes_the_real_snippet_action()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut app = TestAppContext::single();
        app.update(liora_components::init_liora);
        let handle = app.open_window(size(px(800.0), px(400.0)), |_, _| Host);
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            window.draw(cx);
            window.focus_next(cx);
            window.draw(cx);
        });

        press(&mut window, "enter");
        assert!(window.update(|_, cx| {
            liora_core::is_popover_active(&"docs-popconfirm-delete".into(), cx)
        }));
        press(&mut window, "escape");
        assert!(!window.update(|_, cx| {
            liora_core::is_popover_active(&"docs-popconfirm-delete".into(), cx)
        }));
        app.quit();
        Ok(())
    }
}
