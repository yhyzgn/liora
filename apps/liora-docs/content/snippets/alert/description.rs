//! Show severity in the title as well as through the icon.
//! The description explains what is safe and what the user should do next.

use liora_components::{Alert, AlertType};

fn alert_description() -> Alert {
    // Add a secondary line when the message needs extra context.
    Alert::new("警告 · 文件尚未同步")
        .alert_type(AlertType::Warning)
        .description("本地修改已保存。连接网络后再试一次，避免覆盖其他设备上的版本。")
}

fn main() {
    let _ = alert_description();
}
