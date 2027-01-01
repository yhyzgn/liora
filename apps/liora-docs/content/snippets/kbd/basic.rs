//! Resolve platform shortcuts once for this window.
//! Rebuild the stored keycaps if the host changes its keymap.

use gpui::{App, Keystroke, Window};
use liora_components::{Kbd, Space};

pub fn kbd_basic(window: &mut Window, cx: &mut App) -> Space {
    let keys = window.use_keyed_state("kbd-bindings", cx, |_, cx| {
        let os = cx.platform_info().os;
        [
            "secondary-k",
            "secondary-shift-p",
            "ctrl-alt-shift-backspace",
        ]
        .map(|source| {
            let key = Keystroke::parse_with_os(source, os).expect("valid example binding");
            Kbd::from_keystroke(&key, os).id(source)
        })
    });
    Space::new()
        .wrap()
        .gap_md()
        .children(keys.read(cx).iter().cloned())
}
