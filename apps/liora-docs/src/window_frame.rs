use gpui::{App, Window};
use liora_components::{WindowFrameChange, WindowFrameMode, request_window_frame_mode};
use liora_core::{attach_system_theme_observer, tr};

use super::{
    DocsTrayState, docs_window_options, handle_docs_window_should_close, locales,
    markdown::DocsShell,
};

pub(super) fn set_docs_frame_mode(mode: WindowFrameMode, window: &mut Window, cx: &mut App) {
    window.defer(cx, move |window, cx| {
        let Some(Some(root)) = window.root::<DocsShell>() else {
            return;
        };
        let previous = root.read(cx).frame_mode();
        if previous == mode {
            return;
        }
        if matches!(
            request_window_frame_mode(window, mode),
            WindowFrameChange::RequiresWindowReopen
        ) {
            if !reopen_docs_window(mode, window, cx) {
                return;
            }
            liora_components::toast_info!(
                "{}",
                tr(cx, locales::window_frame::docs_reopen)
                    .replace("{mode}", mode_label(cx, mode).as_ref())
            );
        } else {
            root.update(cx, |root, cx| {
                root.set_frame_mode(mode, cx);
            });
            update_docs_frame_state(mode, cx);
            liora_components::toast_info!(
                "{}",
                tr(cx, locales::window_frame::docs_switched)
                    .replace("{mode}", mode_label(cx, mode).as_ref())
            );
        }
    });
}

pub(super) fn reopen_docs_window(mode: WindowFrameMode, window: &mut Window, cx: &mut App) -> bool {
    let Some(Some(root)) = window.root::<DocsShell>() else {
        return false;
    };
    let previous = root.read(cx).frame_mode();
    if previous == mode {
        return true;
    }
    let rem_size = window.rem_size();
    let focused = window.focused(cx);
    match cx.open_window(
        docs_window_options(cx, mode, Some(window)),
        |replacement, cx| {
            root.update(cx, |root, cx| {
                root.set_frame_mode(mode, cx);
            });
            attach_system_theme_observer(replacement, cx);
            replacement.set_rem_size(rem_size);
            if let Some(focused) = &focused {
                replacement.focus(focused, cx);
            }
            replacement.on_window_should_close(cx, handle_docs_window_should_close);
            root.clone()
        },
    ) {
        Ok(handle) => {
            let handle: gpui::AnyWindowHandle = handle.into();
            if cx.has_global::<DocsTrayState>() {
                cx.global_mut::<DocsTrayState>().window = Some(handle);
            }
            update_docs_frame_state(mode, cx);
            window.remove_window();
            let _ = handle.update(cx, |_, window, _| window.activate_window());
            true
        }
        Err(error) => {
            root.update(cx, |root, cx| {
                root.set_frame_mode(previous, cx);
            });
            eprintln!("failed to reopen Liora Docs window: {error:?}");
            liora_components::toast_error!("Failed to change window frame: {error}");
            false
        }
    }
}

fn update_docs_frame_state(mode: WindowFrameMode, cx: &mut App) {
    if cx.has_global::<DocsTrayState>() {
        let state = cx.global_mut::<DocsTrayState>();
        state.frame_mode = mode;
        state.window_visible = true;
    }
}

fn mode_label(cx: &App, mode: WindowFrameMode) -> gpui::SharedString {
    tr(
        cx,
        if mode.is_custom() {
            locales::window_frame::custom
        } else {
            locales::window_frame::system
        },
    )
}

#[cfg(test)]
mod tests {
    #[gpui::test]
    fn docs_frame_mode_labels_follow_current_locale(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            crate::init_liora_with_options(cx, crate::docs_liora_options());
            for (locale, labels) in [
                ("en-US", ["custom", "system"]),
                ("zh-CN", ["自定义", "系统"]),
                ("en-US", ["custom", "system"]),
            ] {
                liora_core::set_locale(cx, locale).unwrap();
                for (mode, expected) in [
                    super::WindowFrameMode::Custom,
                    super::WindowFrameMode::System,
                ]
                .into_iter()
                .zip(labels)
                {
                    assert_eq!(super::mode_label(cx, mode).as_ref(), expected, "{locale}");
                }
            }
        });
    }

    #[test]
    fn docs_frame_feedback_uses_existing_locale_keys() {
        let source = include_str!("window_frame.rs");
        let callback = source
            .split("pub(super) fn reopen_docs_window")
            .next()
            .unwrap();
        assert!(callback.contains("locales::window_frame::docs_reopen"));
        assert!(callback.contains("locales::window_frame::docs_switched"));
        assert_eq!(callback.matches("mode_label(cx, mode)").count(), 2);
        assert!(!callback.contains("mode.label()"));
    }
}
