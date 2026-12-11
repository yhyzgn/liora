//! Opt-in WRY child webview hosted inside a GPUI window

use gpui::{App, Context, Entity, IntoElement, Render, Window, canvas, prelude::*};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use wry::{
    Rect,
    dpi::{LogicalPosition, LogicalSize},
};

mod creation;

const MAX_MESSAGE_BYTES: usize = 64 * 1024;
const MAX_PENDING_EVENTS: usize = 128;

/// Errors returned while creating or operating the opt-in child webview
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The GPUI window handle is not supported by the current platform backend
    #[error("unsupported GPUI window handle for a child webview")]
    UnsupportedWindow,
    /// The native window handle could not be obtained
    #[error("native window handle: {0}")]
    Window(#[from] wry::raw_window_handle::HandleError),
    /// GTK initialization failed on Linux
    #[error("GTK initialization: {0}")]
    #[cfg(target_os = "linux")]
    Gtk(String),
    /// The requested navigation URL is not a valid HTTP(S) URL
    #[error("only http and https URLs are allowed")]
    InvalidUrl,
    /// WRY failed to create or operate the native webview
    #[error("webview: {0}")]
    Wry(#[from] wry::Error),
    /// The child webview has already been closed
    #[error("the child webview has been closed")]
    Closed,
    /// A host-provided page message could not be encoded as JSON
    #[error("page message encoding: {0}")]
    Json(#[from] serde_json::Error),
}

/// Untrusted page events delivered to subscribers on the GPUI thread
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// The page started loading this URL
    LoadStarted(String),
    /// The page finished loading this URL
    LoadFinished(String),
    /// The page sent this IPC message body
    Message(String),
    /// The page message exceeded the 64 KiB limit
    MessageTooLarge,
    /// The pending event queue filled and newer events were dropped
    EventsDropped,
    /// A native error occurred while updating the child webview; this is its text
    NativeError(String),
}

impl gpui::EventEmitter<Event> for WebView {}

/// A GPUI view that owns a WRY child; keep its entity alive while it is rendered
pub struct WebView {
    native: Rc<RefCell<Option<wry::WebView>>>,
    events: Rc<RefCell<Vec<Event>>>,
    last_bounds: Rc<Cell<Option<Rect>>>,
    visible: Rc<Cell<bool>>,
    _on_window_closed: gpui::Subscription,
}

impl WebView {
    /// Create a hidden child in an existing GPUI window; show it when first laid out
    /// On Linux, only a GPUI X11/XWayland window is supported
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Result<Self, Error> {
        let child = creation::NativeChild::build(window)?;
        let id = Window::window_handle(window).window_id();
        Ok(child.attach(id, cx))
    }

    /// Create a hidden child and its entity, returning native creation errors
    /// On Linux, only a GPUI X11/XWayland window is supported
    pub fn try_new(window: &mut Window, cx: &mut App) -> Result<Entity<Self>, Error> {
        let child = creation::NativeChild::build(window)?;
        let id = Window::window_handle(window).window_id();
        Ok(cx.new(move |cx| child.attach(id, cx)))
    }

    /// Load HTML supplied by the host
    pub fn load_html(&self, html: &str) -> Result<(), Error> {
        self.with_native(|view| view.load_html(html))
    }

    /// Navigate to an HTTP(S) URL Page redirects and links follow the same policy
    pub fn navigate(&self, url: &str) -> Result<(), Error> {
        if !allowed_url(url) {
            return Err(Error::InvalidUrl);
        }
        self.with_native(|view| view.load_url(url))
    }

    /// Reload the current page
    pub fn reload(&self) -> Result<(), Error> {
        self.with_native(wry::WebView::reload)
    }

    /// Navigate one entry back in the engine history
    pub fn go_back(&self) -> Result<(), Error> {
        self.with_native(wry::WebView::go_back)
    }

    /// Navigate one entry forward in the engine history
    pub fn go_forward(&self) -> Result<(), Error> {
        self.with_native(wry::WebView::go_forward)
    }

    /// Report whether engine history contains a previous entry
    pub fn can_go_back(&self) -> Result<bool, Error> {
        self.with_native(wry::WebView::can_go_back)
    }

    /// Report whether engine history contains a next entry
    pub fn can_go_forward(&self) -> Result<bool, Error> {
        self.with_native(wry::WebView::can_go_forward)
    }

    /// Return the currently committed URL as reported by the system engine
    pub fn url(&self) -> Result<String, Error> {
        self.with_native(wry::WebView::url)
    }

    /// Deliver a string to `window` as a `liora-message` MessageEvent
    pub fn post_message(&self, message: &str) -> Result<(), Error> {
        let message = serde_json::to_string(message)?;
        let script = format!(
            "window.dispatchEvent(new MessageEvent('liora-message', {{ data: {message} }}))"
        );
        self.with_native(|view| view.evaluate_script(&script))
    }

    fn with_native<T>(
        &self,
        call: impl FnOnce(&wry::WebView) -> wry::Result<T>,
    ) -> Result<T, Error> {
        let native = self.native.borrow();
        Ok(call(native.as_ref().ok_or(Error::Closed)?)?)
    }

    /// Show or hide the native child when retaining its entity outside the GPUI tree
    pub fn set_visible(&self, visible: bool) -> Result<(), Error> {
        if self.native.borrow().is_none() {
            return Err(Error::Closed);
        }
        if self.visible.get() != visible {
            if self.last_bounds.get().is_some() {
                self.with_native(|view| view.set_visible(visible))?;
            }
            self.visible.set(visible);
        }
        Ok(())
    }

    /// Destroy the native child before its GPUI parent is destroyed
    pub fn close(&mut self) {
        self.native.borrow_mut().take();
    }

    /// Whether the native child has been destroyed, including by parent-window closure
    pub fn is_closed(&self) -> bool {
        self.native.borrow().is_none()
    }
}

impl Render for WebView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let native = self.native.clone();
        let last_bounds = self.last_bounds.clone();
        let visible = self.visible.clone();
        let events = self.events.clone();
        canvas(
            |_, _, _| (),
            move |bounds, _, _window, _cx| {
                if let Some(view) = native.borrow().as_ref() {
                    let rect = Rect {
                        position: LogicalPosition::new(
                            f64::from(bounds.origin.x),
                            f64::from(bounds.origin.y),
                        )
                        .into(),
                        size: LogicalSize::new(
                            f64::from(bounds.size.width),
                            f64::from(bounds.size.height),
                        )
                        .into(),
                    };
                    let old = last_bounds.get();
                    let empty =
                        bounds.size.width <= gpui::px(0.0) || bounds.size.height <= gpui::px(0.0);
                    let updated = if empty {
                        if old.is_some() {
                            view.set_visible(false)
                        } else {
                            Ok(())
                        }
                    } else if old != Some(rect) {
                        view.set_bounds(rect).and_then(|_| {
                            if old.is_none() && visible.get() {
                                view.set_visible(true)?;
                            }
                            #[cfg(target_os = "linux")]
                            {
                                use gtk::prelude::WidgetExt;
                                use wry::WebViewExtUnix;
                                let widget = view.webview();
                                let size = rect
                                    .size
                                    .to_logical::<i32>(f64::from(widget.scale_factor()));
                                widget.size_allocate(&gtk::Allocation::new(
                                    0,
                                    0,
                                    size.width,
                                    size.height,
                                ));
                            }
                            last_bounds.set(Some(rect));
                            Ok(())
                        })
                    } else {
                        Ok(())
                    };
                    if empty && updated.is_ok() {
                        last_bounds.set(None);
                    }
                    if let Err(error) = updated {
                        push_event(&events, Event::NativeError(error.to_string()));
                    }
                }
            },
        )
        .size_full()
    }
}

fn allowed_url(url: &str) -> bool {
    url::Url::parse(url).is_ok_and(|parsed| {
        matches!(parsed.scheme(), "http" | "https") && parsed.host_str().is_some()
    })
}

fn push_message(events: &RefCell<Vec<Event>>, body: String) {
    let event = if body.len() > MAX_MESSAGE_BYTES {
        Event::MessageTooLarge
    } else {
        Event::Message(body)
    };
    push_event(events, event);
}

fn push_event(events: &RefCell<Vec<Event>>, event: Event) {
    let mut events = events.borrow_mut();
    if events.len() < MAX_PENDING_EVENTS - 1 {
        events.push(event);
    } else if events.len() == MAX_PENDING_EVENTS - 1 {
        events.push(Event::EventsDropped);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn navigation_only_accepts_http_urls_with_hosts() {
        assert!(allowed_url("https://example.com/path"));
        assert!(allowed_url("http://127.0.0.1:3000/"));
        for url in [
            "file:///tmp/secret",
            "javascript:alert(1)",
            "data:text/html,hi",
            "https://",
            "about:blank",
        ] {
            assert!(!allowed_url(url), "{url}");
        }
    }

    #[test]
    fn page_messages_are_bounded_and_overflow_is_reported() {
        let events = RefCell::new(Vec::new());
        push_message(&events, "x".repeat(MAX_MESSAGE_BYTES));
        push_message(&events, "x".repeat(MAX_MESSAGE_BYTES + 1));
        assert!(matches!(events.borrow()[0], Event::Message(_)));
        assert_eq!(events.borrow()[1], Event::MessageTooLarge);
        for _ in 0..MAX_PENDING_EVENTS {
            push_event(&events, Event::Message("x".into()));
        }
        let events = events.into_inner();
        assert_eq!(events.len(), MAX_PENDING_EVENTS);
        assert_eq!(events.last(), Some(&Event::EventsDropped));
    }
}
