//! Show the consequences of discarding a draft before asking for confirmation.
//! The follow-up is illustrative and never changes application data.

use gpui::IntoElement;
use liora_components::{Button, Space, alert, confirm};

pub fn message_box_basic() -> impl IntoElement {
    Space::new()
        .wrap()
        .gap_md()
        .child(Button::new("Open Alert").on_click(|_, _, cx| {
            alert("Alert Title", "This is an alert message.", cx);
        }))
        .child(Button::new("Open Confirm").primary().on_click(|_, _, cx| {
            confirm(
                "Discard draft?",
                "Unsaved edits will be lost. Cancel to keep editing.",
                |_, cx| {
                    alert(
                        "Draft discarded",
                        "This example did not change any files.",
                        cx,
                    );
                },
                cx,
            );
        }))
}
