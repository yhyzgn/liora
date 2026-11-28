//! Example checkable tray menu items; persistence is host-owned.

use liora_tray::{TrayCommand, TrayMenuItemSpec};

pub fn preference_menu() -> Vec<TrayMenuItemSpec> {
    vec![
        TrayMenuItemSpec::check(
            "托盘图标点击时自动显示主窗口",
            TrayCommand::Custom("auto-show".into()),
            true,
        ),
        TrayMenuItemSpec::check(
            "静音通知",
            TrayCommand::Custom("mute-notifications".into()),
            false,
        ),
    ]
}
