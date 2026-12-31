# liora-webview

Standalone, opt-in WRY child webview hosted by a GPUI `Entity<WebView>`

Add `liora-webview` explicitly; neither `liora` nor `liora-components`, Gallery, or Docs depends on it

Other Liora controls remain native GPUI; this is not a Tauri or browser app shell

Use a sibling checkout on the same GPUI 0.3 revision as the native host. The published 0.7.0 crate belongs to the GPUI 0.2.2 release line.

```toml
[dependencies]
liora-webview = { path = "../liora/crates/liora-webview" }
```

For local development in this repository, an app under `apps/<app>` can use `liora-webview = { path = "../../crates/liora-webview" }`

Use `WebView::try_new(window, cx)` with the **live GPUI window** to return native construction errors before creating the entity

Keep the child entity in the host view and render it as a child

Hold the returned GPUI `Subscription` while handling `Event`; page events are untrusted input

The runnable integration, including two child views, is [`examples/native_smoke.rs`](examples/native_smoke.rs)

```rust
use gpui::{App, Entity, Subscription, Window};
use liora_webview::{Error, WebView};

fn create_child(window: &mut Window, cx: &mut App) -> Result<(Entity<WebView>, Subscription), Error> {
    let child = WebView::try_new(window, cx)?;
    let events = cx.subscribe(&child, |_, _event, _| {
        // Validate Event::Message(body) against your application's own protocol
    });
    child.update(cx, |child, _| child.navigate("https://example.com"))?;
    Ok((child, events))
}
// Retain child and events as fields of your host view and render child.clone()
```

`navigate` permits only HTTP(S) URLs with a host; this restricts **top-level navigation**, not subresource requests, JavaScript, or page-origin trust

Page redirects and links follow the same navigation policy

`load_html` accepts host-supplied HTML; do not pass untrusted markup

`reload`, `go_back`, `go_forward`, `can_go_back`, `can_go_forward`, and `url` delegate to the installed engine

`Event::LoadStarted` and `Event::LoadFinished` report engine lifecycle, not HTTP success

The host-to-page `post_message` dispatches a `liora-message` DOM MessageEvent with JSON-escaped string `data`; pages send strings with `window.ipc.postMessage(...)`

Do not treat a message as an authenticated origin or execute it as a command without application-level validation

Messages over 64 KiB yield `MessageTooLarge`; a full 128-event queue yields `EventsDropped`

The child follows GPUI canvas bounds; `set_visible(false)` hides it when its entity is retained outside the render tree

Call `close()` when removing a view or replacing its window; the parent window's close callback also destroys the native child, and subsequent operations return `Error::Closed`

GPUI overlays may not cover the native child uniformly across platforms; native child stacking and clipping are not a GPUI z-index contract

Permissions, downloads, and new windows are denied by default; JavaScript clipboard access and autoplay are disabled; WRY uses an incognito context

This is not a sandbox for untrusted websites: pages may execute JavaScript and request network resources

The host owns URL selection, message authorization, any additional network restrictions, and engine updates

Linux requires GTK3 and WebKitGTK 4.1 development/runtime packages plus a GPUI X11/XWayland window and GTK configured for X11 with `GDK_BACKEND=x11` where necessary

WRY has no GPUI-native Wayland child path here; unsupported GPUI or GTK display kinds return `UnsupportedWindow`, while unavailable native handles return `Error::Window`

GTK is advanced on the GPUI thread without a second event loop

Run `cargo run -p liora-webview --example native_smoke` inside an owned, isolated X11/XWayland session

The smoke checks page IPC, message escaping, local HTTP navigation, page viewport sizes during window resizing, explicit close, and parent-window teardown

`LIORA_WEBVIEW_SCREENSHOT` optionally sets the initial screenshot path; ffmpeg also captures `shrink.png`, `grow.png`, `shrink-again.png`, `same-size.png`, and `odd-width.png` beside it

macOS and Windows have child-view code paths, but neither cross-target compilation nor native window, rendering, or permission behavior has been verified here

Web compatibility depends on the installed WebKitGTK, WKWebView, or WebView2 engine; no cross-browser parity is promised

## License

Liora code is licensed under the [Apache License 2.0](https://github.com/yhyzgn/liora/blob/main/LICENSE.md). Third-party code and assets retain their own licenses.
