//! Upload module.
//!
//! This public module implements the Liora upload list and validation component. It keeps the reusable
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

use crate::gpui_compat::element_id;
use gpui::{
    Context, ExternalPaths, IntoElement, PathPromptOptions, Pixels, Render, SharedString, Window,
    div, prelude::*, px,
};
use liora_core::Config;
use liora_icons::Icon;
use liora_icons_lucide::IconName;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Options that control upload status behavior.
pub enum UploadStatus {
    /// Marks an upload file as ready but not yet uploading.
    Ready,
    /// Marks an upload file as currently uploading.
    Uploading,
    /// Uses success semantic color tokens.
    Success,
    /// Reports a error failure.
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
/// Options that control upload list type behavior.
pub enum UploadListType {
    #[default]
    /// Accepts plain text input.
    Text,
    /// Renders upload items as picture-card tiles.
    PictureCard,
}

#[derive(Debug, Clone, PartialEq)]
/// Fluent native GPUI component for rendering Liora upload file.
pub struct UploadFile {
    /// Stable identifier used for GPUI state, callbacks, and automation.
    pub id: SharedString,
    /// Display name shown to users for this item.
    pub name: SharedString,
    /// File size in bytes reported by GitHub release metadata.
    pub size: Option<u64>,
    /// Current lifecycle status shown by this item.
    pub status: UploadStatus,
    /// Upload progress as a normalized percentage.
    pub progress: u8,
    /// Supporting descriptive text shown near the primary label.
    pub description: Option<SharedString>,
    /// Filesystem path associated with this item.
    pub path: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Options that control upload reject reason behavior.
pub enum UploadRejectReason {
    /// Uses the `TypeMismatch` option for `UploadRejectReason`.
    TypeMismatch,
    /// Uses the `TooLarge` option for `UploadRejectReason`.
    TooLarge,
    /// Uses the `MetadataUnavailable` option for `UploadRejectReason`.
    MetadataUnavailable,
}

// Both row actions give the host a snapshot with the stable file ID.
type FileAction = Arc<dyn Fn(&mut Upload, UploadFile, &mut Window, &mut Context<Upload>) + 'static>;

/// A native file picker, drop target, and attachment list.
/// The host owns transfer tasks and reports status and progress.
pub struct Upload {
    id: SharedString,
    files: Vec<UploadFile>,
    list_type: UploadListType,
    drag: bool,
    disabled: bool,
    multiple: bool,
    limit: Option<usize>,
    accept: Option<SharedString>,
    max_size: Option<u64>,
    selecting: bool,
    last_error: Option<SharedString>,
    button_text: SharedString,
    tip: Option<SharedString>,
    width: Option<Pixels>,
    on_select: Option<Arc<dyn Fn(&mut Upload, &mut Context<Upload>) + 'static>>,
    on_remove: Option<FileAction>,
    on_retry: Option<FileAction>,
}

impl UploadFile {
    /// Creates `UploadFile` initialized from the supplied id, and name.
    pub fn new(id: impl Into<SharedString>, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            size: None,
            status: UploadStatus::Ready,
            progress: 0,
            description: None,
            path: None,
        }
    }

    /// Sets an explicit icon size while preserving the default color behavior.
    pub fn size(mut self, size: u64) -> Self {
        self.size = Some(size);
        self
    }

    /// Sets the status value used by the component.
    pub fn status(mut self, status: UploadStatus) -> Self {
        self.status = status;
        self
    }

    /// Sets the progress value used by the component.
    pub fn progress(mut self, progress: u8) -> Self {
        self.progress = progress.min(100);
        self
    }

    /// Sets secondary descriptive text shown below the primary label.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Uses a local path as the component source.
    pub fn path(mut self, path: impl Into<PathBuf>) -> Self {
        self.path = Some(path.into());
        self
    }
}

impl Upload {
    /// Creates `Upload` with default theme-driven styling and no optional callbacks attached.
    pub fn new() -> Self {
        Self {
            id: liora_core::unique_id("upload"),
            files: Vec::new(),
            list_type: UploadListType::Text,
            drag: false,
            disabled: false,
            multiple: false,
            limit: None,
            accept: None,
            max_size: None,
            selecting: false,
            last_error: None,
            button_text: "点击上传".into(),
            tip: None,
            width: None,
            on_select: None,
            on_remove: None,
            on_retry: None,
        }
    }

    /// Assigns a stable element id used by GPUI state, hit testing, and automated interaction tests.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the files value used by the component.
    pub fn files(mut self, files: impl IntoIterator<Item = UploadFile>) -> Self {
        self.files = files.into_iter().collect();
        self
    }

    /// Adds file to the component state.
    pub fn add_file(mut self, file: UploadFile) -> Self {
        self.files.push(file);
        self
    }

    /// Sets the list type value used by the component.
    pub fn list_type(mut self, list_type: UploadListType) -> Self {
        self.list_type = list_type;
        self
    }

    /// Sets the picture card value used by the component.
    pub fn picture_card(self) -> Self {
        self.list_type(UploadListType::PictureCard)
    }

    /// Enables native file drops on the selection target.
    /// Dropped paths pass through the same validation as the system file chooser.
    pub fn drag(mut self, drag: bool) -> Self {
        self.drag = drag;
        self
    }

    /// Toggles the disabled state and suppresses user interaction when enabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Enables multi-selection behavior.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// Sets the limit value used by the component.
    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Sets the accept value used by the component.
    pub fn accept(mut self, accept: impl Into<SharedString>) -> Self {
        self.accept = Some(accept.into());
        self
    }

    /// Sets the maximum size limit.
    pub fn max_size(mut self, bytes: u64) -> Self {
        self.max_size = Some(bytes);
        self
    }

    /// Sets the button text value used by the component.
    pub fn button_text(mut self, text: impl Into<SharedString>) -> Self {
        self.button_text = text.into();
        self
    }

    /// Sets the tip value used by the component.
    pub fn tip(mut self, tip: impl Into<SharedString>) -> Self {
        self.tip = Some(tip.into());
        self
    }

    /// Sets the component width token used during GPUI layout.
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// Applies the predefined width lg sizing preset.
    pub fn width_lg(self) -> Self {
        self.width(px(420.0))
    }

    /// Registers a callback for a batch that adds at least one file.
    /// Cancellation and batches with no accepted files leave the host untouched.
    pub fn on_select(mut self, f: impl Fn(&mut Upload, &mut Context<Upload>) + 'static) -> Self {
        self.on_select = Some(Arc::new(f));
        self
    }

    /// Registers a callback that runs when remove occurs.
    pub fn on_remove(
        mut self,
        f: impl Fn(&mut Upload, UploadFile, &mut Window, &mut Context<Upload>) + 'static,
    ) -> Self {
        self.on_remove = Some(Arc::new(f));
        self
    }

    /// Adds a retry action to failed rows so the host can restart its transfer.
    /// The host can leave the failure visible or use set_file_state to update the row.
    pub fn on_retry(
        mut self,
        f: impl Fn(&mut Upload, UploadFile, &mut Window, &mut Context<Upload>) + 'static,
    ) -> Self {
        self.on_retry = Some(Arc::new(f));
        self
    }

    /// Updates the status of a single file while preserving its ID and other metadata.
    /// Unknown IDs and unchanged values do not invalidate the component.
    pub fn set_file_state(
        &mut self,
        id: &str,
        status: UploadStatus,
        progress: u8,
        description: Option<SharedString>,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(file) = self.files.iter_mut().find(|file| file.id.as_ref() == id) else {
            return false;
        };
        let progress = progress.min(100);
        if (file.status, file.progress, &file.description) == (status, progress, &description) {
            return false;
        }
        file.status = status;
        file.progress = progress;
        file.description = description;
        cx.notify();
        true
    }

    /// Replaces the complete file list and preserves the Upload entity.
    /// This accepts snapshots from the host, including files without local paths.
    pub fn set_files(&mut self, files: Vec<UploadFile>, cx: &mut Context<Self>) {
        self.files = files;
        cx.notify();
    }

    /// Performs the push file operation used by this component.
    pub fn push_file(&mut self, file: UploadFile, cx: &mut Context<Self>) {
        if !Self::can_accept_more_len(self.files.len(), self.limit, self.disabled) {
            return;
        }
        self.files.push(file);
        cx.notify();
    }

    /// Performs the file count operation used by this component.
    pub fn file_count(&self) -> usize {
        self.files.len()
    }

    /// Performs the files ref operation used by this component.
    pub fn files_ref(&self) -> &[UploadFile] {
        &self.files
    }

    /// Returns filesystem paths for the selected resources.
    pub fn selected_paths(&self) -> Vec<PathBuf> {
        self.files
            .iter()
            .filter_map(|file| file.path.clone())
            .collect()
    }

    /// Returns whether the requested accept more len operation is currently allowed.
    pub fn can_accept_more_len(current_len: usize, limit: Option<usize>, disabled: bool) -> bool {
        !disabled && !limit.is_some_and(|limit| current_len >= limit)
    }

    /// Returns whether matches accept name is currently enabled or available.
    pub fn matches_accept_name(name: &str, accept: Option<&str>) -> bool {
        let Some(accept) = accept else {
            return true;
        };
        let accept = accept.trim();
        if accept.is_empty() {
            return true;
        }

        let lower_name = name.to_lowercase();
        let ext = Path::new(name)
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| ext.to_lowercase());

        accept
            .split(',')
            .map(str::trim)
            .filter(|token| !token.is_empty())
            .any(|token| {
                let token = token.to_lowercase();
                if token == "*" || token == "*/*" {
                    return true;
                }
                if let Some(expected_ext) = token.strip_prefix('.') {
                    return ext.as_deref() == Some(expected_ext);
                }
                if let Some(group) = token.strip_suffix("/*") {
                    return matches_mime_group(ext.as_deref(), group);
                }
                lower_name.ends_with(&token)
            })
    }

    /// Performs the validate file name size operation used by this component.
    pub fn validate_file_name_size(
        name: &str,
        size: Option<u64>,
        accept: Option<&str>,
        max_size: Option<u64>,
    ) -> Result<(), UploadRejectReason> {
        if !Self::matches_accept_name(name, accept) {
            return Err(UploadRejectReason::TypeMismatch);
        }
        if let Some(max_size) = max_size {
            let Some(size) = size else {
                return Err(UploadRejectReason::MetadataUnavailable);
            };
            if size > max_size {
                return Err(UploadRejectReason::TooLarge);
            }
        }
        Ok(())
    }

    /// Validates a local file and attaches its path and size to the row.
    /// The picker and drop target both reject missing paths and non-file entries.
    pub fn validate_path(
        path: &Path,
        accept: Option<&str>,
        max_size: Option<u64>,
    ) -> Result<UploadFile, UploadRejectReason> {
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| "file".into());
        let size = std::fs::metadata(path)
            .ok()
            .filter(|metadata| metadata.is_file())
            .map(|metadata| metadata.len())
            .ok_or(UploadRejectReason::MetadataUnavailable)?;
        Self::validate_file_name_size(&name, Some(size), accept, max_size)?;
        Ok(UploadFile::new(path.to_string_lossy().into_owned(), name)
            .size(size)
            .path(path.to_path_buf()))
    }

    /// Removes the matching file by id from the component state.
    pub fn remove_file_by_id(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(index) = self.files.iter().position(|file| file.id.as_ref() == id) {
            let file = self.files.remove(index);
            if let Some(on_remove) = self.on_remove.clone() {
                on_remove(self, file, window, cx);
            }
            // Redraw even when the host only records the removal.
            cx.notify();
        }
    }

    fn retry_file_by_id(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        if !self.disabled
            && let Some(on_retry) = self.on_retry.clone()
            && let Some(file) = self
                .files
                .iter()
                .find(|file| file.id.as_ref() == id && file.status == UploadStatus::Error)
        {
            on_retry(self, file.clone(), window, cx);
        }
    }

    fn trigger_select(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !Self::can_accept_more_len(self.files.len(), self.limit, self.disabled) || self.selecting
        {
            return;
        }

        self.selecting = true;
        self.last_error = None;
        let receiver = cx.prompt_for_paths(PathPromptOptions {
            starting_directory: None,
            files: true,
            directories: false,
            multiple: self.multiple,
            prompt: Some(self.button_text.clone()),
        });
        cx.notify();

        cx.spawn(async move |this, cx| {
            let result = receiver.await;
            this.update(cx, |upload, cx| {
                upload.selecting = false;
                match result {
                    Ok(Ok(Some(paths))) => {
                        upload.accept_selected_paths(paths, cx);
                    }
                    Ok(Ok(None)) => {
                        upload.last_error = None;
                        cx.notify();
                    }
                    Ok(Err(err)) => {
                        upload.last_error = Some(format!("文件选择器打开失败：{err}").into());
                        cx.notify();
                    }
                    Err(_) => {
                        upload.last_error = Some("文件选择器已取消".into());
                        cx.notify();
                    }
                }
            })
            .ok();
        })
        .detach();

        let _ = window;
    }

    fn accept_selected_paths(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        // The drop handler and picker both enforce the current state at submission time.
        if self.disabled || self.selecting {
            return;
        }
        let accept = self.accept.as_ref().map(SharedString::as_str);
        let mut rejected = 0usize;
        let mut accepted = 0usize;
        for path in paths {
            if !Self::can_accept_more_len(self.files.len(), self.limit, self.disabled)
                || (!self.multiple && accepted != 0)
                || self
                    .files
                    .iter()
                    .any(|file| file.path.as_ref() == Some(&path))
            {
                rejected += 1;
                continue;
            }
            match Self::validate_path(&path, accept, self.max_size) {
                Ok(file) => {
                    self.files.push(file);
                    accepted += 1;
                }
                Err(_) => rejected += 1,
            }
        }
        self.last_error = (rejected > 0).then(|| {
            format!("未添加 {rejected} 个文件，请检查文件是否可用、符合限制或已添加").into()
        });
        if accepted > 0
            && let Some(on_select) = self.on_select.clone()
        {
            on_select(self, cx);
        }
        cx.notify();
    }
}

impl Render for Upload {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let can_add = Self::can_accept_more_len(self.files.len(), self.limit, self.disabled)
            && !self.selecting;
        let entity = cx.entity().clone();
        let trigger_id = format!("{}-trigger", self.id);
        let trigger_text = if self.selecting {
            "选择中...".into()
        } else {
            self.button_text.clone()
        };
        let can_retry = self.on_retry.is_some() && !self.disabled;

        div()
            .flex()
            .flex_col()
            .gap_3()
            .when_some(self.width, |s, width| s.w(width))
            .child(if self.drag {
                render_drag_trigger(
                    trigger_id,
                    trigger_text,
                    self.accept.clone(),
                    self.multiple,
                    self.max_size,
                    can_add,
                    &theme,
                    entity.clone(),
                )
                .into_any_element()
            } else {
                render_button_trigger(trigger_id, trigger_text, can_add, &theme, entity.clone())
                    .into_any_element()
            })
            .when_some(self.tip.clone(), |s, tip| {
                s.child(div().text_xs().text_color(theme.neutral.text_3).child(tip))
            })
            .when_some(self.last_error.clone(), |s, error| {
                s.child(div().text_xs().text_color(theme.danger.base).child(error))
            })
            .child(match self.list_type {
                UploadListType::Text => render_text_file_list(
                    self.id.clone(),
                    &self.files,
                    self.disabled,
                    can_retry,
                    &theme,
                    entity,
                )
                .into_any_element(),
                UploadListType::PictureCard => render_picture_file_list(
                    self.id.clone(),
                    &self.files,
                    self.disabled,
                    can_retry,
                    &theme,
                    entity,
                )
                .into_any_element(),
            })
    }
}

// Preserve keyboard traversal and let GPUI synthesize a click from the paired key release.
fn upload_action_key_down(event: &gpui::KeyDownEvent, window: &mut Window, cx: &mut gpui::App) {
    let modifiers = event.keystroke.modifiers;
    if event.keystroke.key == "tab"
        && !modifiers.control
        && !modifiers.alt
        && !modifiers.platform
        && !modifiers.function
    {
        if modifiers.shift {
            window.focus_prev(cx);
        } else {
            window.focus_next(cx);
        }
        window.prevent_default();
        cx.stop_propagation();
    } else if !modifiers.modified() && matches!(event.keystroke.key.as_str(), "enter" | "space") {
        // GPUI emits the existing native click on key-up.
        cx.stop_propagation();
    }
}

fn render_button_trigger(
    id: String,
    text: SharedString,
    enabled: bool,
    theme: &liora_theme::Theme,
    upload: gpui::Entity<Upload>,
) -> impl IntoElement {
    let trigger_color = if enabled {
        theme.primary.base
    } else {
        theme.neutral.text_3
    };

    div()
        .id(element_id(id))
        .flex()
        .items_center()
        .gap_2()
        .px_4()
        .py_2()
        .rounded(px(theme.radius.md))
        .border_1()
        .border_color(if enabled {
            theme.primary.base
        } else {
            theme.neutral.border
        })
        .bg(if enabled {
            theme.neutral.card
        } else {
            theme.neutral.hover
        })
        .text_color(trigger_color)
        .cursor_pointer()
        .hover(|s| {
            if enabled {
                s.cursor_pointer().bg(theme.primary.light_9)
            } else {
                s
            }
        })
        .when(enabled, |s| {
            s.role(gpui::Role::Button)
                .aria_label(text.clone())
                .tab_index(0)
                .focus_visible(|s| {
                    s.shadow(vec![
                        gpui::BoxShadow::new(px(0.0), px(0.0), theme.primary.base)
                            .spread_radius(px(2.0)),
                    ])
                })
                .on_key_down(upload_action_key_down)
                .on_click(move |_, window, cx| {
                    upload.update(cx, |upload, cx| upload.trigger_select(window, cx));
                })
        })
        .child(
            Icon::new(IconName::Upload)
                .size(px(16.0))
                .color(trigger_color),
        )
        .child(div().text_sm().child(text))
}

fn render_drag_trigger(
    id: String,
    text: SharedString,
    accept: Option<SharedString>,
    multiple: bool,
    max_size: Option<u64>,
    enabled: bool,
    theme: &liora_theme::Theme,
    upload: gpui::Entity<Upload>,
) -> impl IntoElement {
    let hint = match (multiple, accept) {
        (true, Some(accept)) => format!("支持多选，类型：{}", accept),
        (true, None) => "支持多选".to_string(),
        (false, Some(accept)) => format!("文件类型：{}", accept),
        (false, None) => "将文件拖到此处，或点击选择".to_string(),
    };
    let hint = match max_size {
        Some(max_size) => format!("{}，单文件 ≤ {}", hint, format_size(max_size)),
        None => hint,
    };
    let text_color = if enabled {
        theme.neutral.text_1
    } else {
        theme.neutral.text_3
    };

    let active_border = theme.primary.base;
    let active_fill = theme.primary.light_8;

    div()
        .id(element_id(id))
        .h(px(150.0))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_3()
        .rounded(px(theme.radius.lg))
        .border_1()
        .border_color(if enabled {
            theme.primary.light_9
        } else {
            theme.neutral.border
        })
        .bg(if enabled {
            theme.primary.light_9
        } else {
            theme.neutral.hover
        })
        .cursor_pointer()
        .hover(|s| {
            if enabled {
                s.cursor_pointer().border_color(theme.primary.base)
            } else {
                s
            }
        })
        .when(enabled, |s| {
            // GPUI owns the external drag session and removes the highlight on cancel.
            let drop_upload = upload.clone();
            s.drag_over::<ExternalPaths>(move |style, _, _, _| {
                style.border_color(active_border).bg(active_fill)
            })
            .on_drop(move |paths: &ExternalPaths, _, cx| {
                drop_upload.update(cx, |upload, cx| {
                    upload.accept_selected_paths(paths.paths().to_vec(), cx);
                });
            })
            .role(gpui::Role::Button)
            .aria_label(text.clone())
            .tab_index(0)
            .focus_visible(|s| {
                s.shadow(vec![
                    gpui::BoxShadow::new(px(0.0), px(0.0), theme.primary.base)
                        .spread_radius(px(2.0)),
                ])
            })
            .on_key_down(upload_action_key_down)
            .on_click(move |_, window, cx| {
                upload.update(cx, |upload, cx| upload.trigger_select(window, cx));
            })
        })
        .child(Icon::new(IconName::Upload).size(px(32.0)).color(text_color))
        .child(div().text_sm().text_color(text_color).child(text))
        .child(div().text_xs().text_color(theme.neutral.text_3).child(hint))
}

fn render_text_file_list(
    id: SharedString,
    files: &[UploadFile],
    disabled: bool,
    can_retry: bool,
    theme: &liora_theme::Theme,
    upload: gpui::Entity<Upload>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .children(files.iter().cloned().map(move |file| {
            render_text_file_item(
                format!("{}-file-{}", id, file.id),
                file,
                disabled,
                can_retry,
                theme.clone(),
                upload.clone(),
            )
        }))
}

fn render_text_file_item(
    id: String,
    file: UploadFile,
    disabled: bool,
    can_retry: bool,
    theme: liora_theme::Theme,
    upload: gpui::Entity<Upload>,
) -> impl IntoElement {
    div()
        .id(element_id(id))
        .flex()
        .flex_col()
        .gap_1()
        .rounded(px(theme.radius.md))
        .px_3()
        .py_2()
        .bg(theme.neutral.card)
        .border_1()
        .border_color(theme.neutral.border)
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(status_icon(file.status, &theme))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .child(
                            div()
                                .text_sm()
                                .text_color(theme.neutral.text_1)
                                .child(file.name.clone()),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.neutral.text_3)
                                .child(file_meta(&file)),
                        ),
                )
                .when(can_retry && file.status == UploadStatus::Error, |s| {
                    s.child(render_retry(&file, &theme, upload.clone()))
                })
                .child(render_remove(&file, disabled, false, &theme, upload)),
        )
        .when(file.status == UploadStatus::Uploading, |s| {
            s.child(progress_bar(file.progress, &theme))
        })
}

fn render_picture_file_list(
    id: SharedString,
    files: &[UploadFile],
    disabled: bool,
    can_retry: bool,
    theme: &liora_theme::Theme,
    upload: gpui::Entity<Upload>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_wrap()
        .gap_3()
        .children(files.iter().cloned().map(move |file| {
            div()
                .id(element_id(format!("{}-picture-{}", id, file.id)))
                .relative()
                .w(px(112.0))
                .h(px(112.0))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_2()
                .rounded(px(theme.radius.lg))
                .border_1()
                .border_color(theme.neutral.border)
                .bg(theme.neutral.hover)
                .child(status_icon(file.status, &theme).size(px(24.0)))
                .child(
                    div()
                        .px_2()
                        .text_xs()
                        .text_color(theme.neutral.text_1)
                        .child(file.name.clone()),
                )
                .when(file.status == UploadStatus::Uploading, |s| {
                    s.child(
                        div()
                            .absolute()
                            .bottom(px(8.0))
                            .left(px(8.0))
                            .right(px(8.0))
                            .child(progress_bar(file.progress, &theme)),
                    )
                })
                .when(can_retry && file.status == UploadStatus::Error, |s| {
                    s.child(render_retry(&file, theme, upload.clone()))
                })
                .child(render_remove(&file, disabled, true, theme, upload.clone()))
        }))
}

// Both layouts use GPUI's paired click and keyboard focus behavior for file actions.
fn file_action(
    id: String,
    label: String,
    enabled: bool,
    theme: &liora_theme::Theme,
    action: impl Fn(&mut Window, &mut gpui::App) + 'static,
) -> gpui::Stateful<gpui::Div> {
    let focus = theme.primary.base;
    div()
        .id(element_id(id))
        .p_1()
        .rounded(px(theme.radius.sm))
        .when(enabled, |s| {
            s.role(gpui::Role::Button)
                .aria_label(label)
                .tab_index(0)
                .cursor_pointer()
                .hover(|s| s.bg(theme.neutral.hover))
                .focus_visible(move |s| {
                    s.shadow(vec![
                        gpui::BoxShadow::new(px(0.0), px(0.0), focus).spread_radius(px(2.0)),
                    ])
                })
                .on_key_down(upload_action_key_down)
                .on_click(move |_, window, cx| action(window, cx))
        })
}

fn render_remove(
    file: &UploadFile,
    disabled: bool,
    picture: bool,
    theme: &liora_theme::Theme,
    upload: gpui::Entity<Upload>,
) -> impl IntoElement {
    let id = file.id.clone();
    let suffix = if picture { "picture-remove" } else { "remove" };
    file_action(
        format!("{id}-{suffix}"),
        format!("移除 {}", file.name),
        !disabled,
        theme,
        move |window, cx| {
            upload.update(cx, |upload, cx| {
                // The control may have become disabled after the pointer went down.
                if !upload.disabled {
                    upload.remove_file_by_id(id.as_ref(), window, cx);
                }
            });
        },
    )
    .when(cfg!(test), |s| s.debug_selector(|| "upload-remove".into()))
    .when(picture, |s| {
        s.absolute()
            .top(px(6.0))
            .right(px(6.0))
            .bg(theme.neutral.card)
    })
    .child(
        Icon::new(if picture {
            IconName::X
        } else {
            IconName::Trash2
        })
        .size(px(14.0))
        .color(theme.neutral.icon),
    )
}

fn render_retry(
    file: &UploadFile,
    theme: &liora_theme::Theme,
    upload: gpui::Entity<Upload>,
) -> impl IntoElement {
    let id = file.id.clone();
    file_action(
        format!("{id}-retry"),
        format!("重试 {}", file.name),
        true,
        theme,
        move |window, cx| {
            upload.update(cx, |upload, cx| {
                upload.retry_file_by_id(id.as_ref(), window, cx)
            });
        },
    )
    .when(cfg!(test), |s| s.debug_selector(|| "upload-retry".into()))
    .text_xs()
    .text_color(theme.primary.base)
    .child("重试")
}

fn matches_mime_group(ext: Option<&str>, group: &str) -> bool {
    match group {
        "image" => matches!(
            ext,
            Some("png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "svg")
        ),
        "text" => matches!(
            ext,
            Some("txt" | "md" | "csv" | "json" | "toml" | "yaml" | "yml" | "rs")
        ),
        "audio" => matches!(ext, Some("mp3" | "wav" | "ogg" | "flac" | "m4a")),
        "video" => matches!(ext, Some("mp4" | "mov" | "webm" | "mkv" | "avi")),
        _ => false,
    }
}

fn status_icon(status: UploadStatus, theme: &liora_theme::Theme) -> Icon {
    match status {
        UploadStatus::Ready => Icon::new(IconName::File)
            .size(px(16.0))
            .color(theme.neutral.icon),
        UploadStatus::Uploading => Icon::new(IconName::Upload)
            .size(px(16.0))
            .color(theme.primary.base),
        UploadStatus::Success => Icon::new(IconName::CircleCheck)
            .size(px(16.0))
            .color(theme.success.base),
        UploadStatus::Error => Icon::new(IconName::CircleX)
            .size(px(16.0))
            .color(theme.danger.base),
    }
}

fn progress_bar(progress: u8, theme: &liora_theme::Theme) -> impl IntoElement {
    div()
        .h(px(4.0))
        .rounded(px(999.0))
        .bg(theme.neutral.hover)
        .child(
            div()
                .h_full()
                .w(gpui::relative(progress as f32 / 100.0))
                .rounded(px(999.0))
                .bg(theme.primary.base),
        )
}

fn file_meta(file: &UploadFile) -> String {
    let status = match file.status {
        UploadStatus::Ready => "等待上传",
        UploadStatus::Uploading => "上传中",
        UploadStatus::Success => "上传成功",
        UploadStatus::Error => "上传失败",
    };
    let size = file
        .size
        .map(format_size)
        .unwrap_or_else(|| "未知大小".to_string());
    match &file.description {
        Some(description) => format!("{} · {} · {}", status, size, description),
        None => format!("{} · {}", status, size),
    }
}

fn format_size(size: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    let size = size as f64;
    if size >= MB {
        format!("{:.1} MB", size / MB)
    } else if size >= KB {
        format!("{:.1} KB", size / KB)
    } else {
        format!("{} B", size as u64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct KeyboardPage {
        before: gpui::FocusHandle,
        after: gpui::FocusHandle,
        upload: gpui::Entity<Upload>,
    }

    impl Render for KeyboardPage {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .on_key_down(|event, window, cx| {
                    if event.keystroke.key == "tab" {
                        if event.keystroke.modifiers.shift {
                            window.focus_prev(cx);
                        } else {
                            window.focus_next(cx);
                        }
                    }
                })
                .child(div().id("before").size(px(20.0)).track_focus(&self.before))
                .child(
                    div()
                        .debug_selector(|| "upload-host".into())
                        .child(self.upload.clone()),
                )
                .child(div().id("after").size(px(20.0)).track_focus(&self.after))
        }
    }

    #[test]
    fn retry_and_remove_commit_on_release_and_ignore_late_progress() {
        for list_type in [UploadListType::Text, UploadListType::PictureCard] {
            let mut app = gpui::TestAppContext::single();
            app.update(crate::init_liora);
            let upload = app.new(|_| {
                Upload::new()
                    .width_lg()
                    .list_type(list_type)
                    .limit(1)
                    .add_file(UploadFile::new("failed", "receipt.png").status(UploadStatus::Error))
                    .on_retry(|upload, file, _, cx| {
                        assert_eq!(file.status, UploadStatus::Error);
                        assert!(upload.set_file_state(
                            &file.id,
                            UploadStatus::Uploading,
                            45,
                            None,
                            cx
                        ));
                    })
            });
            let before = app.update(|cx| cx.focus_handle().tab_stop(true));
            let handle = app.add_window(|_, cx| KeyboardPage {
                before: before.clone(),
                after: cx.focus_handle().tab_stop(true),
                upload: upload.clone(),
            });
            let mut view = gpui::VisualTestContext::from_window(handle.into(), &app);
            view.update(|window, cx| window.draw(cx));
            for selector in ["upload-retry", "upload-remove"] {
                let start = view.debug_bounds(selector).unwrap().center();
                let outside = gpui::point(px(2.), px(2.));
                let modifiers = gpui::Modifiers::none();
                view.simulate_mouse_down(start, gpui::MouseButton::Left, modifiers);
                view.simulate_mouse_move(outside, Some(gpui::MouseButton::Left), modifiers);
                view.simulate_mouse_up(outside, gpui::MouseButton::Left, modifiers);
                view.update(|window, cx| {
                    window.draw(cx);
                    before.focus(window, cx);
                    window.draw(cx);
                });
                assert!(view.debug_bounds(selector).is_some());
                // The full chooser is skipped, so Tab goes directly to the first row action.
                view.simulate_keystrokes("tab enter");
                view.update(|window, cx| window.draw(cx));
                assert!(view.debug_bounds(selector).is_none());
                if selector == "upload-retry" {
                    upload.read_with(&app, |upload, _| {
                        assert_eq!(upload.files[0].progress, 45);
                        assert_eq!(upload.files[0].status, UploadStatus::Uploading);
                    });
                }
            }
            upload.update(&mut app, |upload, cx| {
                assert!(!upload.set_file_state("failed", UploadStatus::Success, 100, None, cx));
                assert!(upload.files.is_empty());
            });
            app.quit();
        }
    }

    #[test]
    fn batch_progress_preserves_other_rows_and_ignores_unchanged_updates() {
        let mut app = gpui::TestAppContext::single();
        let rows = (0..512).map(|i| UploadFile::new(i.to_string(), "item"));
        let upload = app.new(|_| Upload::new().files(rows));
        upload.update(&mut app, |upload, cx| {
            let allocation = upload.files.as_ptr();
            for progress in 1..=101 {
                let changed =
                    upload.set_file_state("255", UploadStatus::Uploading, progress, None, cx);
                assert_eq!(changed, progress <= 100);
            }
            assert_eq!(upload.files.as_ptr(), allocation);
            assert_eq!(upload.files[255].progress, 100);
            assert_eq!(
                upload
                    .files
                    .iter()
                    .filter(|row| row.status == UploadStatus::Ready)
                    .count(),
                511
            );
        });
        app.quit();
    }

    #[test]
    fn drop_and_picker_only_notify_for_new_files() {
        use gpui::{FileDropEvent, PlatformInput};
        use std::{cell::Cell, rc::Rc};

        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let calls = Rc::new(Cell::new(0));
        let upload = app.new(|_| {
            let calls = calls.clone();
            Upload::new()
                .width_lg()
                .drag(true)
                .multiple(true)
                .accept(".toml")
                .on_select(move |_, _| calls.set(calls.get() + 1))
        });
        let handle = app.add_window(|_, cx| KeyboardPage {
            before: cx.focus_handle(),
            after: cx.focus_handle(),
            upload: upload.clone(),
        });
        let mut view = gpui::VisualTestContext::from_window(handle.into(), &app);
        view.update(|window, cx| window.draw(cx));
        let position =
            view.debug_bounds("upload-host").unwrap().origin + gpui::point(px(80.), px(60.));
        let valid = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
        let invalid = valid.with_file_name("src");
        // A rejected chooser result must not submit the previous selection.
        view.simulate_click(position, gpui::Modifiers::none());
        app.platform()
            .simulate_path_prompt_response(|_| Some(vec![invalid.clone()]));
        app.run_until_parked();
        assert_eq!(calls.get(), 0);
        for cancel in [true, false, false] {
            view.update(|window, cx| {
                window.draw(cx);
                let paths =
                    gpui::ExternalPaths([invalid.clone(), valid.clone()].into_iter().collect());
                window.dispatch_event(
                    PlatformInput::FileDrop(FileDropEvent::Entered { position, paths }),
                    cx,
                );
                window.draw(cx);
                let event = if cancel {
                    FileDropEvent::Exited
                } else {
                    FileDropEvent::Submit { position }
                };
                window.dispatch_event(PlatformInput::FileDrop(event), cx);
                window.draw(cx);
            });
            assert_eq!(calls.get(), usize::from(!cancel));
            assert!(!app.platform().did_prompt_for_paths());
        }
        upload.read_with(&app, |upload, _| {
            assert_eq!(upload.selected_paths(), vec![valid]);
            assert!(upload.last_error.is_some());
        });
        app.quit();
    }

    #[test]
    fn upload_keyboard_triggers_open_chooser_once_and_skip_inactive_controls()
    -> Result<(), Box<dyn std::error::Error>> {
        for drag in [false, true] {
            // Enabled, disabled, limit reached, and an outstanding chooser.
            for inactive in 0..4 {
                for key in ["enter", "space"] {
                    let mut app = gpui::TestAppContext::single();
                    app.update(crate::init_liora);
                    let before = app.update(|cx| cx.focus_handle().tab_stop(true));
                    let after = app.update(|cx| cx.focus_handle().tab_stop(true));
                    let upload = app.new(|_| {
                        let mut upload = Upload::new().id("keyboard-upload").drag(drag);
                        upload.disabled = inactive == 1;
                        upload.limit = (inactive == 2).then_some(0);
                        upload.selecting = inactive == 3;
                        upload
                    });
                    let handle = app.add_window(|_, _| KeyboardPage {
                        before: before.clone(),
                        after: after.clone(),
                        upload: upload.clone(),
                    });
                    let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
                    window.update(|window, cx| {
                        window.draw(cx);
                        before.focus(window, cx);
                        window.draw(cx);
                    });
                    window.simulate_keystrokes("tab");
                    let focus = window.update(|window, cx| {
                        window.draw(cx);
                        window.focused(cx).unwrap()
                    });
                    if inactive == 0 {
                        assert_ne!(focus, before);
                        assert_ne!(focus, after, "enabled trigger must be a Tab stop");
                    } else {
                        assert_eq!(focus, after, "inactive trigger must not be a Tab stop");
                    }
                    window.simulate_event(crate::gpui_compat::key_down(key));
                    assert!(
                        !app.platform().did_prompt_for_paths(),
                        "key-down must not activate"
                    );
                    let release = |window: &mut gpui::VisualTestContext| -> Result<(), String> {
                        let keystroke = window
                            .update(|_, cx| {
                                gpui::Keystroke::parse_with_os(key, cx.platform_info().os)
                            })
                            .map_err(|error| format!("invalid {key} keystroke: {error}"))?;
                        window.update(|window, cx| {
                            window.dispatch_event(
                                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                                cx,
                            );
                            window.draw(cx);
                        });
                        Ok(())
                    };
                    release(&mut window)?;
                    assert_eq!(app.platform().did_prompt_for_paths(), inactive == 0);
                    if inactive == 0 {
                        assert!(upload.read_with(&app, |upload, _| upload.selecting));
                        app.platform().simulate_path_prompt_response(|options| {
                            assert!(options.files);
                            assert!(!options.directories);
                            None
                        });
                        app.run_until_parked();
                        assert!(!upload.read_with(&app, |upload, _| upload.selecting));
                        release(&mut window)?;
                        assert!(
                            !app.platform().did_prompt_for_paths(),
                            "unpaired key-up must not repeat"
                        );
                        window.simulate_keystrokes("shift-tab");
                        window.update(|window, cx| {
                            assert_eq!(window.focused(cx), Some(before.clone()));
                        });
                    }
                    let bounds = window.debug_bounds("upload-host").unwrap();
                    window.simulate_click(bounds.center(), gpui::Modifiers::none());
                    assert_eq!(
                        app.platform().did_prompt_for_paths(),
                        inactive == 0,
                        "pointer activation must respect the same enabled policy"
                    );
                    if inactive == 0 {
                        app.platform().simulate_path_prompt_response(|_| None);
                        app.run_until_parked();
                    }
                    app.quit();
                }
            }
        }
        Ok(())
    }

    #[test]
    fn disabled_upload_preserves_files_and_remove_callback_for_both_lists() {
        use std::{cell::RefCell, rc::Rc};

        for list_type in [UploadListType::Text, UploadListType::PictureCard] {
            for disabled in [true, false] {
                let mut app = gpui::TestAppContext::single();
                app.update(crate::init_liora);
                let removed = Rc::new(RefCell::new(Vec::new()));
                let file = UploadFile::new("attachment", "receipt.png")
                    .size(2048)
                    .status(UploadStatus::Error)
                    .progress(42)
                    .description("Connection interrupted")
                    .path("/consumer/receipt.png");
                let upload = app.new(|_| {
                    Upload::new()
                        .width_lg()
                        .list_type(list_type)
                        .disabled(disabled)
                        .limit(1)
                        .add_file(file.clone())
                        .on_remove({
                            let removed = removed.clone();
                            move |upload, file, _, _| {
                                removed.borrow_mut().push((file, upload.file_count()));
                            }
                        })
                });
                let before = app.update(|cx| cx.focus_handle().tab_stop(true));
                let after = app.update(|cx| cx.focus_handle().tab_stop(true));
                let handle = app.add_window(|_, _| KeyboardPage {
                    before,
                    after,
                    upload: upload.clone(),
                });
                let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
                window.update(|window, cx| window.draw(cx));
                let remove_bounds = window.debug_bounds("upload-remove").unwrap();
                assert!(remove_bounds.size.width > px(0.0));
                assert!(remove_bounds.size.height > px(0.0));
                window.simulate_click(remove_bounds.center(), gpui::Modifiers::none());
                app.run_until_parked();
                window.update(|window, cx| window.draw(cx));

                if disabled {
                    assert_eq!(
                        upload.read_with(&app, |upload, _| upload.files_ref().to_vec()),
                        vec![file]
                    );
                    assert!(
                        removed.borrow().is_empty(),
                        "disabled remove must not notify the host"
                    );
                    assert!(window.debug_bounds("upload-remove").is_some());
                } else {
                    assert_eq!(upload.read_with(&app, |upload, _| upload.file_count()), 0);
                    assert_eq!(*removed.borrow(), vec![(file, 0)]);
                    assert!(window.debug_bounds("upload-remove").is_none());
                }
                app.quit();
            }
        }
    }

    #[test]
    fn upload_rejects_repeated_mime_wildcards() {
        assert!(Upload::matches_accept_name("cover.webp", Some("image/*")));
        assert_eq!(
            Upload::validate_file_name_size("cover.webp", None, Some("image/*/*"), None),
            Err(UploadRejectReason::TypeMismatch)
        );
    }

    #[test]
    fn upload_width_lg_sets_demo_width() {
        assert_eq!(Upload::new().width_lg().width, Some(px(420.0)));
    }
}
