//! Disable automatic dismissal for notices that require a deliberate response.
//! Keep both the cancel button and the title-bar close action available.

use gpui::IntoElement;
use liora_components::{Button, MessageBox, Space};

pub fn message_box_manual_close() -> impl IntoElement {
    Space::new()
        .wrap()
        .gap_md()
        .child(Button::new("Manual Alert").warning().on_click(|_, _, cx| {
            MessageBox::new("Manual Alert", "Use OK or the title-bar close button.")
                .close_on_click_outside(false)
                .close_on_escape(false)
                .alert(cx);
        }))
        .child(Button::new("Manual Confirm").danger().on_click(|_, _, cx| {
            MessageBox::new(
                "Manual Confirm",
                "Use Cancel, Confirm, or the title-bar close button.",
            )
            .close_on_click_outside(false)
            .close_on_escape(false)
            .confirm(
                |_, cx| MessageBox::new("Confirmed", "Your choice was accepted.").alert(cx),
                cx,
            );
        }))
}
