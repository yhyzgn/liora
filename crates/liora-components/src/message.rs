//! Message module.
//!
//! This public module implements the Liora toast/message manager and convenience macros. It keeps the reusable
//! component logic inside `liora-components` rather than host applications so
//! downstream GPUI applications can compose the same behavior with their own
//! app state, assets, and release policy.
//!
//! ## Usage model
//!
//! Components in this module render native GPUI element trees. Stateless builder
//! values can be constructed inline, while controls with focus, selection,
//! popup, drag, or editing state should be stored as `gpui::Entity<T>` fields in
//! the parent view so state survives GPUI render passes.
//!
//! ## Design contract
//!
//! The implementation should use Liora theme tokens from `liora-core` and
//! `liora-theme`, keep accessibility-oriented keyboard/pointer behavior close to
//! the component, and avoid app-specific host-application resources in this SDK
//! crate.

use crate::motion::pop_in;
use gpui::{
    App, AsyncApp, Context, Entity, ForegroundExecutor, Global, IntoElement, Render, SharedString,
    Task, Window, div, prelude::*, px,
};
use liora_core::{Config, PassivePortal, push_passive_portal};
use liora_icons::Icon;
use liora_icons_lucide::IconName;
use liora_theme::Theme;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Options that control message type behavior.
pub enum MessageType {
    /// Uses informational semantic color tokens.
    Info,
    /// Uses success semantic color tokens.
    Success,
    /// Uses warning semantic color tokens.
    Warning,
    /// Reports a error failure.
    Error,
}

#[derive(Clone)]
/// Data model used by message item rendering.
pub struct MessageItem {
    /// Stable identifier used for GPUI state, callbacks, and automation.
    pub id: usize,
    /// Content rendered inside the component body.
    pub content: SharedString,
    /// Semantic message type used to choose icon and color tokens.
    pub msg_type: MessageType,
}

struct ActiveMessage {
    item: MessageItem,
    _expiration: Task<()>,
}

/// Fluent native GPUI component for rendering Liora message manager.
pub struct MessageManager {
    messages: Vec<ActiveMessage>,
    next_id: usize,
}

/// Stores the application's shared message manager.
pub struct MessageManagerGlobal(pub Entity<MessageManager>);
impl Global for MessageManagerGlobal {}

#[derive(Clone)]
struct ToastDispatcherGlobal {
    app: AsyncApp,
    foreground_executor: ForegroundExecutor,
    // Macro dispatch crosses a foreground task boundary before a message has a timer.
    generation: Rc<Cell<u64>>,
}
impl Global for ToastDispatcherGlobal {}

thread_local! {
    static TOAST_DISPATCHER: RefCell<Option<ToastDispatcherGlobal>> = const { RefCell::new(None) };
}

impl ToastDispatcherGlobal {
    fn new(cx: &mut App) -> Self {
        Self {
            app: cx.to_async(),
            foreground_executor: cx.foreground_executor().clone(),
            generation: Rc::default(),
        }
    }

    fn show(&self, content: SharedString, msg_type: MessageType) {
        let app = self.app.clone();
        let generation = self.generation.clone();
        let queued = generation.get();
        self.foreground_executor
            .spawn(async move {
                if generation.get() != queued {
                    return;
                }
                let _ = app.update(|cx| {
                    show_message(content, msg_type, cx);
                    cx.refresh_windows();
                });
            })
            .detach();
    }
}

impl MessageManager {
    /// Creates `MessageManager` with default theme-driven styling and no optional callbacks attached.
    pub fn new() -> Self {
        Self {
            messages: vec![],
            next_id: 0,
        }
    }

    /// Performs the init operation used by this component.
    pub fn init(cx: &mut App) {
        if !cx.has_global::<MessageManagerGlobal>() {
            let manager = cx.new(|_| Self::new());
            cx.set_global(MessageManagerGlobal(manager));
        }
        if !cx.has_global::<ToastDispatcherGlobal>() {
            let dispatcher = ToastDispatcherGlobal::new(cx);
            cx.set_global(dispatcher);
        }
        TOAST_DISPATCHER.with(|dispatcher| {
            *dispatcher.borrow_mut() = Some(cx.global::<ToastDispatcherGlobal>().clone());
        });
    }

    /// Removes all current application messages and cancels macros queued before this call.
    /// Messages submitted afterwards receive new identities and their own full lifetimes.
    pub fn clear(cx: &mut App) {
        if let Some(dispatcher) = cx.try_global::<ToastDispatcherGlobal>() {
            dispatcher
                .generation
                .set(dispatcher.generation.get().wrapping_add(1));
        }
        let Some(manager) = cx
            .try_global::<MessageManagerGlobal>()
            .map(|global| global.0.clone())
        else {
            return;
        };
        manager.update(cx, |state, cx| {
            if !state.messages.is_empty() {
                // Drop each task with its item and release the burst allocation. Keep next_id
                // monotonic so a new status never inherits a previous bubble's animation.
                state.messages = Vec::new();
                cx.notify();
            }
        });
    }

    /// Performs the show operation used by this component.
    pub fn show(content: impl Into<SharedString>, msg_type: MessageType, cx: &mut App) {
        Self::init(cx);
        let manager = cx.global::<MessageManagerGlobal>().0.clone();
        let content = content.into();

        manager.update(cx, |this, cx| {
            let id = this.next_id;
            let timer = cx.background_executor().timer(Duration::from_secs(3));
            let expiration = cx.spawn(async move |owner, cx| {
                timer.await;
                let _ = owner.update(cx, |this, cx| {
                    this.messages.retain(|entry| entry.item.id != id);
                    cx.notify();
                });
            });
            this.messages.push(ActiveMessage {
                item: MessageItem {
                    id,
                    content,
                    msg_type,
                },
                _expiration: expiration,
            });
            this.next_id += 1;

            cx.notify();
        });
    }
}

// Keep the existing bubble's identity, layout and painting; only add native live metadata.
struct MessageStatus<E>(E);

impl<E: gpui::Styled> gpui::Styled for MessageStatus<E> {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        self.0.style()
    }
}

impl<E: gpui::Element> gpui::Element for MessageStatus<E> {
    type RequestLayoutState = E::RequestLayoutState;
    type PrepaintState = E::PrepaintState;

    fn id(&self) -> Option<gpui::ElementId> {
        self.0.id()
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        self.0.source_location()
    }

    fn a11y_role(&self) -> Option<gpui::Role> {
        self.0.a11y_role()
    }

    fn write_a11y_info(&self, node: &mut gpui::accesskit::Node) {
        self.0.write_a11y_info(node);
        node.set_live(gpui::accesskit::Live::Polite);
    }

    fn request_layout(
        &mut self,
        id: Option<&gpui::GlobalElementId>,
        inspector_id: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (gpui::LayoutId, Self::RequestLayoutState) {
        self.0.request_layout(id, inspector_id, window, cx)
    }

    fn prepaint(
        &mut self,
        id: Option<&gpui::GlobalElementId>,
        inspector_id: Option<&gpui::InspectorElementId>,
        bounds: gpui::Bounds<gpui::Pixels>,
        state: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        self.0.prepaint(id, inspector_id, bounds, state, window, cx)
    }

    fn paint(
        &mut self,
        id: Option<&gpui::GlobalElementId>,
        inspector_id: Option<&gpui::InspectorElementId>,
        bounds: gpui::Bounds<gpui::Pixels>,
        state: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.0
            .paint(id, inspector_id, bounds, state, prepaint, window, cx);
    }
}

impl Render for MessageManager {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.messages.is_empty() {
            return div();
        }

        let theme = &cx.global::<Config>().theme;

        // Centering needs equal clearance on both sides. If the notification column
        // leaves less than one short line, move passive feedback away from its controls.
        let width = window.viewport_size().width;
        let available = (width - px(16.)).max(px(0.));
        let centered = crate::notification::reserved_width(window, cx)
            .map(|reserved| available - reserved * 2.);
        let below = centered.is_some_and(|room| room < px(280.));
        let limit = centered.filter(|_| !below).unwrap_or(available);
        div()
            .absolute()
            .when_else(below, |stack| stack.bottom_8(), |stack| stack.top_8())
            .left_0()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .gap_2()
            .children(self.messages.iter().map(|entry| {
                let msg = &entry.item;
                let style = message_style(theme, msg.msg_type);

                pop_in(
                    ("liora-message", msg.id),
                    MessageStatus(
                        div()
                            .id(("liora-message-status", msg.id))
                            .debug_selector({
                                let id = msg.id;
                                move || format!("message-{id}")
                            })
                            .role(gpui::Role::Status)
                            .aria_label(msg.content.clone())
                            .max_w(limit)
                            .bg(style.bg)
                            .border_1()
                            .border_color(style.border)
                            .px_4()
                            .py_2()
                            .rounded(px(theme.radius.md))
                            .shadow_lg()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(Icon::new(style.icon).size(px(16.0)).color(style.fg))
                            .child(
                                div()
                                    .min_w_0()
                                    .whitespace_normal()
                                    .text_color(style.fg)
                                    .text_size(px(theme.font_size.sm))
                                    .child(msg.content.clone()),
                            ),
                    ),
                )
            }))
    }
}

/// Adds a message to the application's shared manager.
pub fn show_message(content: impl Into<SharedString>, msg_type: MessageType, cx: &mut App) {
    MessageManager::show(content, msg_type, cx);
}

/// Performs the toast operation used by this component.
pub fn toast(content: impl Into<SharedString>, msg_type: MessageType, cx: &mut App) {
    show_message(content, msg_type, cx);
}

/// Performs the toast info operation used by this component.
pub fn toast_info(content: impl Into<SharedString>, cx: &mut App) {
    toast(content, MessageType::Info, cx);
}

/// Performs the toast success operation used by this component.
pub fn toast_success(content: impl Into<SharedString>, cx: &mut App) {
    toast(content, MessageType::Success, cx);
}

/// Performs the toast warning operation used by this component.
pub fn toast_warning(content: impl Into<SharedString>, cx: &mut App) {
    toast(content, MessageType::Warning, cx);
}

/// Performs the toast error operation used by this component.
pub fn toast_error(content: impl Into<SharedString>, cx: &mut App) {
    toast(content, MessageType::Error, cx);
}

/// Performs the dispatch toast operation used by this component.
pub fn dispatch_toast(content: impl Into<SharedString>, msg_type: MessageType) {
    let content = content.into();
    TOAST_DISPATCHER.with(|dispatcher| {
        let Some(dispatcher) = dispatcher.borrow().clone() else {
            panic!("toast macros require MessageManager::init(cx) before use");
        };
        dispatcher.show(content, msg_type);
    });
}

/// Performs the dispatch toast info operation used by this component.
pub fn dispatch_toast_info(content: impl Into<SharedString>) {
    dispatch_toast(content, MessageType::Info);
}

/// Performs the dispatch toast success operation used by this component.
pub fn dispatch_toast_success(content: impl Into<SharedString>) {
    dispatch_toast(content, MessageType::Success);
}

/// Performs the dispatch toast warning operation used by this component.
pub fn dispatch_toast_warning(content: impl Into<SharedString>) {
    dispatch_toast(content, MessageType::Warning);
}

/// Performs the dispatch toast error operation used by this component.
pub fn dispatch_toast_error(content: impl Into<SharedString>) {
    dispatch_toast(content, MessageType::Error);
}

// Remember only a queue ID. Consuming or clearing the queue immediately permits
// another mount, without retaining an old manager or depending on frame counters.
struct QueuedMessages(u64);
impl Global for QueuedMessages {}

/// Queues the shared message stack once for custom passive portal hosts.
/// PortalLayer calls this automatically. Existing host calls remain valid.
pub fn render_messages(cx: &mut App) {
    let Some(manager) = cx.try_global::<MessageManagerGlobal>() else {
        return;
    };
    if manager.0.read(cx).messages.is_empty() {
        return;
    }
    if let (Some(queued), Some(portal)) = (
        cx.try_global::<QueuedMessages>(),
        cx.try_global::<PassivePortal>(),
    ) && portal.entries.iter().any(|entry| entry.id == queued.0)
    {
        return;
    }
    // Resolve the current manager at drain time in case the host replaced it.
    let id = push_passive_portal(
        |_, cx| match cx.try_global::<MessageManagerGlobal>() {
            Some(manager) => manager.0.clone().into_any_element(),
            None => div().into_any_element(),
        },
        cx,
    );
    cx.set_global(QueuedMessages(id));
}

struct MessageStyle {
    bg: gpui::Hsla,
    fg: gpui::Hsla,
    border: gpui::Hsla,
    icon: IconName,
}

fn message_style(theme: &Theme, msg_type: MessageType) -> MessageStyle {
    let (family, icon) = match msg_type {
        MessageType::Info => (&theme.info, IconName::Info),
        MessageType::Success => (&theme.success, IconName::Check),
        MessageType::Warning => (&theme.warning, IconName::TriangleAlert),
        MessageType::Error => (&theme.danger, IconName::CircleX),
    };

    MessageStyle {
        bg: family.base,
        // The icon and text sit on the semantic fill, independent of the card surface.
        fg: liora_theme::filled_foreground(family.base),
        border: family.base,
        icon,
    }
}

#[doc(hidden)]
#[macro_export]
macro_rules! __liora_toast_dispatch {
    ($dispatch:path, $fmt:literal $(, $($arg:tt)+)?) => {{
        $dispatch(format!($fmt $(, $($arg)+)?));
    }};
    ($dispatch:path, $message:expr $(,)?) => {{
        $dispatch($message);
    }};
}

#[macro_export]
/// Generates the item helper used by Liora applications and examples.
macro_rules! toast_info {
    ($($arg:tt)*) => {{
        $crate::__liora_toast_dispatch!($crate::dispatch_toast_info, $($arg)*);
    }};
}

#[macro_export]
/// Generates the item helper used by Liora applications and examples.
macro_rules! toast_success {
    ($($arg:tt)*) => {{
        $crate::__liora_toast_dispatch!($crate::dispatch_toast_success, $($arg)*);
    }};
}

#[macro_export]
/// Generates the item helper used by Liora applications and examples.
macro_rules! toast_warning {
    ($($arg:tt)*) => {{
        $crate::__liora_toast_dispatch!($crate::dispatch_toast_warning, $($arg)*);
    }};
}

#[macro_export]
/// Generates the item helper used by Liora applications and examples.
macro_rules! toast_error {
    ($($arg:tt)*) => {{
        $crate::__liora_toast_dispatch!($crate::dispatch_toast_error, $($arg)*);
    }};
}

#[cfg(test)]
mod interaction_tests;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn message_styles_choose_foreground_from_the_actual_fill() {
        for theme in [Theme::light(), Theme::dark()] {
            for (kind, fill) in [
                (MessageType::Info, theme.info.base),
                (MessageType::Success, theme.success.base),
                (MessageType::Warning, theme.warning.base),
                (MessageType::Error, theme.danger.base),
            ] {
                let style = message_style(&theme, kind);
                assert_eq!(style.bg, fill);
                assert_eq!(style.border, fill);
                assert_eq!(style.fg, liora_theme::filled_foreground(fill));
            }
        }
    }
}
