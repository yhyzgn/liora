use super::{Error, Event, WebView, allowed_url, push_event, push_message};
use gpui::{Context, Window, WindowId};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use wry::WebViewBuilder;

pub(super) struct NativeChild {
    webview: wry::WebView,
    events: Rc<RefCell<Vec<Event>>>,
}

impl NativeChild {
    pub(super) fn build(window: &mut Window) -> Result<Self, Error> {
        let handle = wry::raw_window_handle::HasWindowHandle::window_handle(window)?.as_raw();
        #[cfg(target_os = "linux")]
        let parent = match handle {
            wry::raw_window_handle::RawWindowHandle::Xcb(xcb) => {
                gtk::init().map_err(|error| Error::Gtk(error.to_string()))?;
                use gtk::glib::prelude::Cast;
                if gtk::gdk::Display::default()
                    .is_none_or(|display| display.downcast_ref::<gdkx11::X11Display>().is_none())
                {
                    return Err(Error::UnsupportedWindow);
                }
                XlibParent(xcb.window.get() as _)
            }
            _ => return Err(Error::UnsupportedWindow),
        };
        #[cfg(not(target_os = "linux"))]
        if !matches!(
            handle,
            wry::raw_window_handle::RawWindowHandle::AppKit(_)
                | wry::raw_window_handle::RawWindowHandle::Win32(_)
        ) {
            return Err(Error::UnsupportedWindow);
        }

        let events = Rc::new(RefCell::new(Vec::new()));
        let ipc_events = events.clone();
        let load_events = events.clone();
        let builder = WebViewBuilder::new()
            .with_visible(false)
            .with_incognito(true)
            .with_autoplay(false)
            .with_navigation_handler(|url| allowed_url(&url) || url == "about:blank")
            .with_clipboard(false)
            .with_ipc_handler(move |request| push_message(&ipc_events, request.into_body()))
            .with_on_page_load_handler(move |event, url| {
                push_event(
                    &load_events,
                    match event {
                        wry::PageLoadEvent::Started => Event::LoadStarted(url),
                        wry::PageLoadEvent::Finished => Event::LoadFinished(url),
                    },
                );
            })
            .with_permission_handler(|_| wry::PermissionResponse::Deny)
            .with_download_started_handler(|_, _| false)
            .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny);
        #[cfg(target_os = "linux")]
        let webview = builder.build_as_child(&parent)?;
        #[cfg(not(target_os = "linux"))]
        let webview = builder.build_as_child(window)?;
        Ok(Self { webview, events })
    }

    pub(super) fn attach(self, id: WindowId, cx: &mut Context<WebView>) -> WebView {
        let Self { webview, events } = self;
        let native = Rc::new(RefCell::new(Some(webview)));
        let weak = Rc::downgrade(&native);
        let closed = cx.on_window_closed(move |_, closed_id| {
            if closed_id == id
                && let Some(native) = weak.upgrade()
            {
                native.borrow_mut().take();
            }
        });
        let weak = Rc::downgrade(&native);
        let executor = cx.background_executor().clone();
        cx.spawn(async move |this, cx| {
            loop {
                executor.timer(std::time::Duration::from_millis(16)).await;
                let Some(native) = weak.upgrade() else { break };
                if native.borrow().is_none() {
                    break;
                }
                if cx
                    .update(|cx| {
                        this.update(cx, |this, cx| {
                            #[cfg(target_os = "linux")]
                            for _ in 0..64 {
                                if !gtk::events_pending() {
                                    break;
                                }
                                gtk::main_iteration_do(false);
                            }
                            for event in this.events.borrow_mut().drain(..) {
                                cx.emit(event);
                            }
                        })
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        WebView {
            native,
            events,
            last_bounds: Rc::new(Cell::new(None)),
            visible: Rc::new(Cell::new(true)),
            _on_window_closed: closed,
        }
    }
}

#[cfg(target_os = "linux")]
struct XlibParent(std::os::raw::c_ulong);

#[cfg(target_os = "linux")]
impl wry::raw_window_handle::HasWindowHandle for XlibParent {
    fn window_handle(
        &self,
    ) -> Result<wry::raw_window_handle::WindowHandle<'_>, wry::raw_window_handle::HandleError> {
        use wry::raw_window_handle::{RawWindowHandle, WindowHandle, XlibWindowHandle};
        // SAFETY: this X11 ID belongs to the live GPUI XCB window passed into NativeChild::build
        Ok(unsafe {
            WindowHandle::borrow_raw(RawWindowHandle::Xlib(XlibWindowHandle::new(self.0)))
        })
    }
}
