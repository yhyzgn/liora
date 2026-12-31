#![cfg(target_os = "linux")]

use gpui::{AppContext, Empty, TestAppContext};
use liora_webview::{Error, WebView};
use wry::raw_window_handle::HandleError;

#[gpui::test]
fn unsupported_native_handle_returns_creation_error(cx: &mut TestAppContext) {
    // Use a simulated platform window so creation reaches the unsupported handle path.
    let handle = cx.add_window(|_, _| Empty);
    let creation = cx
        .update_window(handle.into(), |_, window, cx| WebView::try_new(window, cx))
        .expect("test window setup");
    assert!(matches!(
        creation,
        Err(Error::Window(HandleError::NotSupported))
    ));
}
