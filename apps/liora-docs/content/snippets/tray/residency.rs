//! Page-level residency configuration for tray-enabled GPUI apps.
//!
//! The application owns process lifetime through `App::set_quit_mode`.
//! Hiding the tray icon alone does not change the last-window close policy.

use gpui::App;
use liora_tray::{Result, Tray, TrayCommand, TrayControlCenter};

pub struct TrayResidencyConfig {
    pub resident_enabled: bool,
    pub tray_visible: bool,
}

impl TrayResidencyConfig {
    pub fn apply(&self, tray: &Tray, cx: &mut App) -> Result<()> {
        tray.set_visible(self.resident_enabled && self.tray_visible)?;
        Ok(())
    }
}

pub fn toggle_residency_from_page(cx: &mut App) {
    if cx.has_global::<TrayControlCenter>() {
        cx.global::<TrayControlCenter>()
            .dispatch(TrayCommand::Custom("resident-enabled".into()));
    }
}
