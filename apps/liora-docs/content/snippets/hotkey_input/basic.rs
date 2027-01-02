//! HotkeyInput keyboard shortcut recorder example.

use gpui::{AppContext, Context, Entity, IntoElement, Render, Window};
use liora_components::{HotkeyBinding, HotkeyInput};

struct HotkeyInputBasic {
    input: Entity<HotkeyInput>,
}

impl HotkeyInputBasic {
    fn new(cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| {
            HotkeyInput::new(cx)
                .id("docs-hotkey-input-basic")
                .value(HotkeyBinding::new("k").control().shift())
        });
        Self { input }
    }
}

impl Render for HotkeyInputBasic {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        self.input.clone()
    }
}
