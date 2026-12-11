#![cfg(target_os = "linux")]

use gpui::{AppContext, Empty, TestAppContext, WindowOptions};
use liora_webview::{Error, WebView};
use wry::raw_window_handle::HandleError;

#[gpui::test]
fn unsupported_native_handle_returns_creation_error(cx: &mut TestAppContext) {
    let result = cx.update(|cx| -> gpui::Result<()> {
        let handle = cx.open_window(WindowOptions::default(), |_, cx| cx.new(|_| Empty))?;
        let creation =
            cx.update_window(handle.into(), |_, window, cx| WebView::try_new(window, cx))?;
        assert!(matches!(
            creation,
            Err(Error::Window(HandleError::NotSupported))
        ));
        Ok(())
    });
    assert!(result.is_ok(), "test window setup failed: {result:?}");
}
