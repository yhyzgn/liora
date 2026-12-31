//! Minimal Liora application bootstrap.
//! Initialize component services before scheduling native windows.

use gpui::App;
use liora_components::{ThemeMode, init_liora, init_liora_with_mode};

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        // Default: follow the operating system theme and initialize component runtime.
        init_liora(cx);

        // Optional: choose an explicit startup mode instead.
        // init_liora_with_mode(cx, ThemeMode::Dark);

        // Await or detach the cx.open_window(...) task to keep creation alive.
    });
}
