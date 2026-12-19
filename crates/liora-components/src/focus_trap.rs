//! Focus-trap policy data, not a mounted GPUI focus scope.
//!
//! Constructing or changing [`FocusTrap`] does not install keyboard handlers,
//! constrain focus, capture an opener, or register lifecycle cleanup. A host that
//! uses this data must implement those behaviors itself.
//!
//! Liora's built-in [`crate::Dialog`] and [`crate::Drawer`] own their overlay
//! behavior independently; neither currently accepts this policy object. Their
//! keyboard, focus restoration and teardown contracts must be verified on the
//! actual mounted overlay, not inferred from these flags or the manual preview.

/// Policy object that overlay components can share when trapping focus.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FocusTrap {
    /// Whether focus trapping is active for the overlay.
    pub enabled: bool,
    /// Whether focus should return to the previously focused control when the overlay closes.
    pub restore_focus: bool,
    /// Whether pressing Escape should request closing the overlay.
    pub close_on_escape: bool,
}
impl Default for FocusTrap {
    fn default() -> Self {
        Self {
            enabled: true,
            restore_focus: true,
            close_on_escape: true,
        }
    }
}
impl FocusTrap {
    /// Creates the default focus-trap policy for modal overlays.
    pub fn new() -> Self {
        Self::default()
    }
    /// Disables focus trapping while preserving the other policy flags.
    pub fn disabled(mut self) -> Self {
        self.enabled = false;
        self
    }
    /// Sets whether focus should be restored after the overlay closes.
    pub fn restore_focus(mut self, restore: bool) -> Self {
        self.restore_focus = restore;
        self
    }
    /// Sets whether Escape should request closing the overlay.
    pub fn close_on_escape(mut self, close: bool) -> Self {
        self.close_on_escape = close;
        self
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn focus_trap_defaults_are_overlay_friendly() {
        let trap = FocusTrap::new();
        assert!(trap.enabled);
        assert!(trap.restore_focus);
        assert!(trap.close_on_escape);
        assert!(!trap.disabled().enabled);
    }
}
