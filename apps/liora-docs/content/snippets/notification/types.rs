//! Display independent notifications with shared hover and dismissal behavior.
//! Use the longer error example to exercise wrapping on narrow windows.

use gpui::IntoElement;
use liora_components::{Button, NotificationType, Space, show_notification};

pub fn notification_types() -> impl IntoElement {
    Space::new()
        .wrap()
        .gap_md()
        .child(
            Button::new("Success Notification")
                .primary()
                .on_click(|_, _, cx| {
                    show_notification(
                        "Success",
                        Some("This is a success description".into()),
                        NotificationType::Success,
                        cx,
                    );
                }),
        )
        .child(Button::new("Info Notification").on_click(|_, _, cx| {
            show_notification(
                "Notification Title",
                Some("This is the content".into()),
                NotificationType::Info,
                cx,
            );
        }))
        .child(
            Button::new("Warning Notification")
                .warning()
                .on_click(|_, _, cx| {
                    show_notification("Warning", None, NotificationType::Warning, cx);
                }),
        )
        .child(
            Button::new("Error Notification")
                .danger()
                .on_click(|_, _, cx| {
                    show_notification(
                        "文件同步失败",
                        Some(
                            "本地修改已保存。请检查网络连接，然后从文件菜单中选择重新同步。".into(),
                        ),
                        NotificationType::Error,
                        cx,
                    );
                }),
        )
        .child(Button::new("Stack notifications").on_click(|_, _, cx| {
            show_notification("Queue alpha", None, NotificationType::Info, cx);
            show_notification("Queue beta", None, NotificationType::Success, cx);
            show_notification("Queue gamma", None, NotificationType::Warning, cx);
        }))
}
