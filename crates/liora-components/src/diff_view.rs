//! Native, read-only UTF-8 diff and review controls.
//!
//! Diffing uses Myers' shortest-edit-script algorithm with an explicit work
//! budget. Inputs outside that budget return [`DiffError`] rather than a
//! partial or guessed diff.

use std::collections::BTreeSet;
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

use crate::code_block::CodeTheme;
use gpui::{
    App, Context, EventEmitter, Hsla, IntoElement, Render, SharedString, Window, div, prelude::*,
    px,
};
use liora_core::Config;
use liora_icons::Icon;
use liora_icons_lucide::IconName;

const MAX_LINES: usize = 100_000;
const MAX_FRONTIER_WORK: usize = 2_000_000;
const HUNK_CONTEXT_LINES: usize = 3;
static NEXT_HUNK_ID: AtomicU64 = AtomicU64::new(1);

/// Before/after text and optional display paths. Inputs are UTF-8 strings, so
/// binary data cannot be passed to this API accidentally.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffDocument {
    /// Original UTF-8 source.
    pub before: SharedString,
    /// Updated UTF-8 source.
    pub after: SharedString,
    /// Optional path shown for the original side.
    pub before_path: Option<SharedString>,
    /// Optional path shown for the updated side.
    pub after_path: Option<SharedString>,
}

impl DiffDocument {
    /// Creates a diff document from UTF-8 text.
    pub fn new(before: impl Into<SharedString>, after: impl Into<SharedString>) -> Self {
        Self {
            before: before.into(),
            after: after.into(),
            before_path: None,
            after_path: None,
        }
    }

    /// Adds optional path metadata for the two displayed sides.
    pub fn paths(mut self, before: Option<SharedString>, after: Option<SharedString>) -> Self {
        self.before_path = before;
        self.after_path = after;
        self
    }
}

/// Why a document could not be diffed. No partial or fallback diff is returned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DiffError {
    /// One side exceeded the configured line limit.
    TooManyLines {
        /// Input side that exceeded the limit: `"before"` or `"after"`.
        side: &'static str,
        /// Number of lines in that input.
        count: usize,
        /// Maximum accepted line count per input side.
        limit: usize,
    },
    /// Myers' frontier exceeded the deterministic work budget.
    WorkLimitExceeded {
        /// Maximum allowed cumulative Myers frontier work.
        limit: usize,
    },
    /// The process-wide monotonic hunk identifier space was exhausted.
    HunkIdExhausted,
}

impl std::fmt::Display for DiffError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TooManyLines { side, count, limit } => {
                write!(f, "{side} input has {count} lines; limit is {limit}")
            }
            Self::WorkLimitExceeded { limit } => {
                write!(f, "diff exceeded the frontier work limit of {limit}")
            }
            Self::HunkIdExhausted => f.write_str("diff hunk identifier space exhausted"),
        }
    }
}

impl std::error::Error for DiffError {}

/// Display layout for a [`DiffView`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DiffLayout {
    /// Render each changed line in a unified stream.
    #[default]
    Inline,
    /// Render old and new line columns next to each other.
    SideBySide,
}

/// Classification of a rendered diff line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiffLineKind {
    /// Unchanged context included around edits.
    Context,
    /// Line exists only in the updated text.
    Added,
    /// Line exists only in the original text.
    Removed,
}

/// One rendered row with one-based source line mappings. `None` represents an
/// empty side (for example, an inserted line has no original line number).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffLine {
    /// Row classification.
    pub kind: DiffLineKind,
    /// Original text for this row, if present.
    pub before: Option<SharedString>,
    /// Updated text for this row, if present.
    pub after: Option<SharedString>,
    /// One-based original line number.
    pub before_line: Option<usize>,
    /// One-based updated line number.
    pub after_line: Option<usize>,
    /// Whether the original line has a trailing LF terminator.
    pub before_terminated: Option<bool>,
    /// Whether the updated line has a trailing LF terminator.
    pub after_terminated: Option<bool>,
    /// Whether the original line uses CRLF rather than LF.
    pub before_crlf: Option<bool>,
    /// Whether the updated line uses CRLF rather than LF.
    pub after_crlf: Option<bool>,
}

/// Old/new line coordinates for a location callback. Line numbers are one-based.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DiffLineNumbers {
    /// Original-side source line, when the row has one.
    pub before_line: Option<usize>,
    /// Updated-side source line, when the row has one.
    pub after_line: Option<usize>,
}

/// A contiguous changed region with surrounding context and independent review state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffHunk {
    /// Unique identifier; IDs are not reused when the document is replaced.
    pub id: u64,
    /// Zero-based original line index, or insertion boundary when count is zero.
    pub before_start: usize,
    /// Number of original lines represented by this hunk.
    pub before_count: usize,
    /// Zero-based updated line index, or insertion boundary when count is zero.
    pub after_start: usize,
    /// Number of updated lines represented by this hunk.
    pub after_count: usize,
    /// Context and changed rows belonging to this hunk.
    pub lines: Vec<DiffLine>,
    /// `None` while awaiting review; otherwise the recorded decision.
    pub decision: Option<DiffDecision>,
}

/// Review decision for one hunk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiffDecision {
    /// The reviewer accepts this hunk.
    Accepted,
    /// The reviewer rejects this hunk.
    Rejected,
}

/// Event emitted after a review action succeeds or is rejected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DiffEvent {
    /// A hunk was accepted.
    HunkAccepted {
        /// Identity of the hunk whose decision became accepted.
        hunk_id: u64,
    },
    /// A hunk was rejected.
    HunkRejected {
        /// Identity of the hunk whose decision became rejected.
        hunk_id: u64,
    },
    /// A delayed or repeated review action did not match a pending hunk.
    ActionRejected {
        /// Hunk identity supplied by the rejected review action.
        hunk_id: u64,
        /// Reason the review action could not be applied.
        error: DiffActionError,
    },
}

/// Invalid review action; stale, unknown, and already-decided IDs are rejected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DiffActionError {
    /// The ID does not belong to this current document.
    UnknownHunk {
        /// Unknown or expired identity supplied by the caller.
        hunk_id: u64,
    },
    /// Review decisions are terminal and cannot be silently overwritten.
    AlreadyDecided {
        /// Identity of the hunk that already has a terminal decision.
        hunk_id: u64,
        /// Previously recorded decision, which the rejected action leaves unchanged.
        decision: DiffDecision,
    },
}

impl std::fmt::Display for DiffActionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownHunk { hunk_id } => write!(f, "unknown or expired diff hunk {hunk_id}"),
            Self::AlreadyDecided { hunk_id, decision } => {
                write!(f, "diff hunk {hunk_id} is already {decision:?}")
            }
        }
    }
}

impl std::error::Error for DiffActionError {}

/// Availability of the diff review surface.
///
/// `Binary` and `NotApplicable` are host-provided states: this component never
/// decodes bytes, reads paths, or invents text differences for them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DiffStatus {
    /// UTF-8 text is available for review.
    #[default]
    Ready,
    /// Both supplied text sides are empty.
    Empty,
    /// The host identified the resource as binary.
    Binary,
    /// The host identified the resource as outside diff review scope.
    NotApplicable,
}

/// Read-only native GPUI diff viewer with per-hunk review actions.
pub struct DiffView {
    document: DiffDocument,
    hunks: Vec<DiffHunk>,
    status: DiffStatus,
    layout: DiffLayout,
    code_theme: CodeTheme,
    active_hunk: Option<usize>,
    collapsed_hunks: BTreeSet<u64>,
    on_locate: Option<Arc<dyn Fn(DiffLineNumbers, &mut Window, &mut App) + 'static>>,
}

impl EventEmitter<DiffEvent> for DiffView {}

impl DiffView {
    /// Computes the line diff and creates a view. Limits are reported explicitly.
    pub fn new(document: DiffDocument, _cx: &mut Context<Self>) -> Result<Self, DiffError> {
        let hunks = build_hunks(&document)?;
        let status = if document.before.is_empty() && document.after.is_empty() {
            DiffStatus::Empty
        } else {
            DiffStatus::Ready
        };
        Ok(Self {
            document,
            hunks,
            status,
            layout: DiffLayout::Inline,
            code_theme: CodeTheme::Auto,
            active_hunk: None,
            collapsed_hunks: BTreeSet::new(),
            on_locate: None,
        })
    }
    /// Creates a view with host-declared availability; Ready/Empty follow the document.
    /// Binary and not-applicable states contain no hunks or text interpretation.
    pub fn with_status(
        document: DiffDocument,
        status: DiffStatus,
        cx: &mut Context<Self>,
    ) -> Result<Self, DiffError> {
        if matches!(status, DiffStatus::Ready | DiffStatus::Empty) {
            Self::new(document, cx)
        } else {
            Ok(Self {
                document,
                hunks: Vec::new(),
                status,
                layout: DiffLayout::Inline,
                code_theme: CodeTheme::Auto,
                active_hunk: None,
                collapsed_hunks: BTreeSet::new(),
                on_locate: None,
            })
        }
    }
    /// Replaces both inputs and invalidates all prior hunk IDs.
    pub fn set_document(
        &mut self,
        document: DiffDocument,
        cx: &mut Context<Self>,
    ) -> Result<(), DiffError> {
        let hunks = build_hunks(&document)?;
        let status = if document.before.is_empty() && document.after.is_empty() {
            DiffStatus::Empty
        } else {
            DiffStatus::Ready
        };
        self.document = document;
        self.hunks = hunks;
        self.status = status;
        self.active_hunk = None;
        self.collapsed_hunks.clear();
        cx.notify();
        Ok(())
    }

    /// Toggles collapsed visibility for the given hunk identifier.
    ///
    /// Collapsed hunks remain in the review list and keep their decision state.
    pub fn toggle_hunk_collapsed(&mut self, hunk_id: u64, cx: &mut Context<Self>) {
        if !self.collapsed_hunks.remove(&hunk_id) {
            self.collapsed_hunks.insert(hunk_id);
        }
        cx.notify();
    }

    /// Returns whether the hunk with `hunk_id` is currently collapsed.
    ///
    /// Always `false` for unknown or expanded hunk identifiers.
    pub fn is_hunk_collapsed(&self, hunk_id: u64) -> bool {
        self.collapsed_hunks.contains(&hunk_id)
    }
    /// Declares a host-owned availability state without changing either text side.
    pub fn set_status(
        &mut self,
        status: DiffStatus,
        cx: &mut Context<Self>,
    ) -> Result<(), DiffError> {
        let status = if matches!(status, DiffStatus::Ready | DiffStatus::Empty) {
            if self.document.before.is_empty() && self.document.after.is_empty() {
                DiffStatus::Empty
            } else {
                DiffStatus::Ready
            }
        } else {
            status
        };
        if self.status == status {
            return Ok(());
        }
        if status == DiffStatus::Ready {
            self.hunks = build_hunks(&self.document)?;
        } else {
            self.hunks.clear();
        }
        self.status = status;
        self.active_hunk = None;
        cx.notify();
        Ok(())
    }

    /// Changes unified/side-by-side presentation.
    pub fn set_layout(&mut self, layout: DiffLayout, cx: &mut Context<Self>) {
        if self.layout != layout {
            self.layout = layout;
            cx.notify();
        }
    }
    /// Selects the syntax palette used by the review surface.
    pub fn code_theme(mut self, theme: CodeTheme) -> Self {
        self.code_theme = theme;
        self
    }

    /// Changes the syntax palette and refreshes the review surface.
    pub fn set_code_theme(&mut self, theme: CodeTheme, cx: &mut Context<Self>) {
        if self.code_theme != theme {
            self.code_theme = theme;
            cx.notify();
        }
    }

    /// Returns the currently selected hunk index, if any.
    pub fn active_hunk(&self) -> Option<usize> {
        self.active_hunk
    }

    /// Selects the next hunk and returns its stable ID.
    pub fn next_hunk(&mut self, cx: &mut Context<Self>) -> Option<u64> {
        self.select_hunk(true, cx)
    }

    /// Selects the previous hunk and returns its stable ID.
    pub fn previous_hunk(&mut self, cx: &mut Context<Self>) -> Option<u64> {
        self.select_hunk(false, cx)
    }

    fn select_hunk(&mut self, forward: bool, cx: &mut Context<Self>) -> Option<u64> {
        if self.hunks.is_empty() {
            self.active_hunk = None;
            return None;
        }
        let next = match self.active_hunk {
            Some(index) if forward => (index + 1) % self.hunks.len(),
            Some(index) => index.checked_sub(1).unwrap_or(self.hunks.len() - 1),
            None if forward => 0,
            None => self.hunks.len() - 1,
        };
        self.active_hunk = Some(next);
        cx.notify();
        Some(self.hunks[next].id)
    }

    /// Copies one hunk's original unified text to the host clipboard.
    pub fn copy_hunk(&self, hunk_id: u64, cx: &mut App) -> bool {
        let Some(hunk) = self.hunks.iter().find(|hunk| hunk.id == hunk_id) else {
            return false;
        };
        cx.write_clipboard(
            gpui::ClipboardKind::Standard,
            gpui::ClipboardItem::new_string(hunk_text(hunk)),
        );
        true
    }

    /// Copies the complete before/after document pair as a review payload.
    pub fn copy_all(&self, cx: &mut App) {
        let text = format!(
            "--- before\n{}\n+++ after\n{}",
            self.document.before, self.document.after
        );
        cx.write_clipboard(
            gpui::ClipboardKind::Standard,
            gpui::ClipboardItem::new_string(text),
        );
    }

    /// Selected syntax palette.
    pub fn code_theme_value(&self) -> CodeTheme {
        self.code_theme
    }

    /// Sets a keyboard-accessible per-hunk location action.
    pub fn on_locate(
        mut self,
        callback: impl Fn(DiffLineNumbers, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_locate = Some(Arc::new(callback));
        self
    }

    /// Current immutable document snapshot.
    pub fn document(&self) -> &DiffDocument {
        &self.document
    }

    /// Current host/document availability state.
    pub fn status(&self) -> DiffStatus {
        self.status
    }

    /// Current review hunks, in source order.
    pub fn hunks(&self) -> &[DiffHunk] {
        &self.hunks
    }

    /// Current display layout.
    pub fn layout(&self) -> DiffLayout {
        self.layout
    }

    /// Records a single terminal decision and emits its matching event.
    pub fn decide_hunk(
        &mut self,
        hunk_id: u64,
        decision: DiffDecision,
        cx: &mut Context<Self>,
    ) -> Result<DiffEvent, DiffActionError> {
        let Some(hunk) = self.hunks.iter_mut().find(|hunk| hunk.id == hunk_id) else {
            return Err(DiffActionError::UnknownHunk { hunk_id });
        };
        if let Some(previous) = hunk.decision {
            return Err(DiffActionError::AlreadyDecided {
                hunk_id,
                decision: previous,
            });
        }
        hunk.decision = Some(decision);
        let event = match decision {
            DiffDecision::Accepted => DiffEvent::HunkAccepted { hunk_id },
            DiffDecision::Rejected => DiffEvent::HunkRejected { hunk_id },
        };
        cx.emit(event.clone());
        cx.notify();
        Ok(event)
    }

    fn decide_from_button(&mut self, hunk_id: u64, decision: DiffDecision, cx: &mut Context<Self>) {
        if let Err(error) = self.decide_hunk(hunk_id, decision, cx) {
            cx.emit(DiffEvent::ActionRejected { hunk_id, error });
        }
    }
}

impl Render for DiffView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let ui_family = liora_core::ui_font_family(cx);
        let ui_weight = liora_core::ui_font_weight(cx);
        let code_family = liora_core::code_font_family(cx);
        let code_weight = liora_core::code_font_weight(cx);
        let layout = self.layout;
        let before_label = self
            .document
            .before_path
            .clone()
            .unwrap_or_else(|| "Before".into());
        let after_label = self
            .document
            .after_path
            .clone()
            .unwrap_or_else(|| "After".into());
        let total_added: usize = self
            .hunks
            .iter()
            .flat_map(|h| h.lines.iter())
            .filter(|l| l.kind == DiffLineKind::Added)
            .count();
        let total_removed: usize = self
            .hunks
            .iter()
            .flat_map(|h| h.lines.iter())
            .filter(|l| l.kind == DiffLineKind::Removed)
            .count();
        let file_title = if before_label == after_label {
            before_label.to_string()
        } else {
            format!("{before_label}  →  {after_label}")
        };
        let hunk_counter = if self.hunks.is_empty() {
            "0 / 0".to_string()
        } else {
            format!(
                "{} / {}",
                self.active_hunk.map_or(1, |idx| idx + 1),
                self.hunks.len()
            )
        };

        // Top file summary header with GitHub-style diffstat bar and review toolbar.
        let mut header = div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap_3()
            .px_3()
            .py_2()
            .bg(if theme.is_dark() {
                gpui::white().opacity(0.03)
            } else {
                theme.neutral.hover
            })
            .border_b_1()
            .border_color(theme.neutral.border)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .min_w_0()
                    .child(
                        Icon::new(IconName::FileDiff)
                            .size(px(15.0))
                            .color(theme.neutral.text_2),
                    )
                    .child(
                        div()
                            .text_size(px(theme.font_size.sm))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(theme.neutral.text_1)
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .child(file_title),
                    )
                    .child(
                        div()
                            .px_1p5()
                            .py(px(1.0))
                            .rounded(px(theme.radius.sm))
                            .bg(theme.success.base.opacity(0.14))
                            .text_size(px(theme.font_size.xs))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(theme.success.base)
                            .child(format!("+{total_added}")),
                    )
                    .child(
                        div()
                            .px_1p5()
                            .py(px(1.0))
                            .rounded(px(theme.radius.sm))
                            .bg(theme.danger.base.opacity(0.14))
                            .text_size(px(theme.font_size.xs))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(theme.danger.base)
                            .child(format!("−{total_removed}")),
                    )
                    .child(render_diffstat_blocks(total_added, total_removed, &theme)),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_1p5()
                    .child(review_control(
                        crate::Button::new("Unified")
                            .variant(if layout == DiffLayout::Inline {
                                liora_theme::ButtonVariant::Primary
                            } else {
                                liora_theme::ButtonVariant::Tertiary
                            })
                            .small(),
                        ReviewAction::Layout(DiffLayout::Inline),
                        false,
                        cx,
                    ))
                    .child(review_control(
                        crate::Button::new("Split")
                            .variant(if layout == DiffLayout::SideBySide {
                                liora_theme::ButtonVariant::Primary
                            } else {
                                liora_theme::ButtonVariant::Tertiary
                            })
                            .small(),
                        ReviewAction::Layout(DiffLayout::SideBySide),
                        false,
                        cx,
                    ))
                    .child(
                        div()
                            .w(px(1.0))
                            .h(px(16.0))
                            .mx_1()
                            .bg(theme.neutral.divider),
                    )
                    .child(review_control(
                        crate::Button::new("Prev").tertiary().small(),
                        ReviewAction::Previous,
                        self.hunks.is_empty(),
                        cx,
                    ))
                    .child(
                        div()
                            .px_1()
                            .text_size(px(theme.font_size.xs))
                            .text_color(theme.neutral.text_3)
                            .child(hunk_counter),
                    )
                    .child(review_control(
                        crate::Button::new("Next").tertiary().small(),
                        ReviewAction::Next,
                        self.hunks.is_empty(),
                        cx,
                    ))
                    .child(review_control(
                        crate::Button::new("Copy all").tertiary().small(),
                        ReviewAction::CopyAll,
                        false,
                        cx,
                    )),
            );
        header = header
            .when_some(ui_family, |element, family| element.font_family(family))
            .when_some(ui_weight, |element, weight| element.font_weight(weight));

        let hunks = self.hunks.iter().enumerate().map(|(index, hunk)| {
            let hunk_id = hunk.id;
            let collapsed = self.collapsed_hunks.contains(&hunk_id);
            let pending = hunk.decision.is_none();
            let (decision_text, decision_fg, decision_bg) = match hunk.decision {
                None => ("Pending", theme.neutral.text_3, theme.neutral.hover),
                Some(DiffDecision::Accepted) => (
                    "Accepted",
                    theme.success.base,
                    theme.success.base.opacity(0.14),
                ),
                Some(DiffDecision::Rejected) => (
                    "Rejected",
                    theme.danger.base,
                    theme.danger.base.opacity(0.14),
                ),
            };
            let removed = hunk
                .lines
                .iter()
                .filter(|line| line.kind == DiffLineKind::Removed)
                .count();
            let added = hunk
                .lines
                .iter()
                .filter(|line| line.kind == DiffLineKind::Added)
                .count();
            let range_header = format!(
                "@@ -{},{} +{},{} @@",
                hunk.before_start + 1,
                hunk.before_count,
                hunk.after_start + 1,
                hunk.after_count
            );

            let mut actions =
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_1p5()
                    .child(review_control(
                        crate::Button::new("Copy").tertiary().small(),
                        ReviewAction::CopyHunk(hunk_id),
                        false,
                        cx,
                    ));
            if self.on_locate.is_some() {
                let location = hunk
                    .lines
                    .iter()
                    .find(|line| line.kind != DiffLineKind::Context)
                    .map(|line| DiffLineNumbers {
                        before_line: line.before_line,
                        after_line: line.after_line,
                    })
                    .unwrap_or_default();
                actions = actions.child(review_control(
                    crate::Button::new("Locate").tertiary().small(),
                    ReviewAction::Locate(hunk_id, location),
                    false,
                    cx,
                ));
            }
            actions = actions
                .child(review_control(
                    crate::Button::new("Accept").success().small(),
                    ReviewAction::Decide(hunk_id, DiffDecision::Accepted),
                    !pending,
                    cx,
                ))
                .child(review_control(
                    crate::Button::new("Reject").danger().small(),
                    ReviewAction::Decide(hunk_id, DiffDecision::Rejected),
                    !pending,
                    cx,
                ));

            let heading = div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_2()
                .px_3()
                .py_1p5()
                .bg(if self.active_hunk == Some(index) {
                    theme.primary.base.opacity(0.10)
                } else {
                    theme
                        .info
                        .base
                        .opacity(if theme.is_dark() { 0.08 } else { 0.06 })
                })
                .border_b_1()
                .border_color(theme.neutral.divider)
                .child(
                    div()
                        .id(SharedString::from(format!(
                            "diff-hunk-toggle-{:?}-{hunk_id}",
                            cx.entity_id()
                        )))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.toggle_hunk_collapsed(hunk_id, cx);
                        }))
                        .child(
                            Icon::new(if collapsed {
                                IconName::ChevronRight
                            } else {
                                IconName::ChevronDown
                            })
                            .size(px(14.0))
                            .color(theme.neutral.text_3),
                        )
                        .child(
                            div()
                                .font_family(code_family.clone())
                                .text_size(px(theme.font_size.xs))
                                .text_color(theme.info.base)
                                .child(range_header),
                        )
                        .child(
                            div()
                                .text_size(px(theme.font_size.xs))
                                .text_color(theme.neutral.text_3)
                                .child(format!("−{removed} +{added}")),
                        )
                        .child(
                            div()
                                .px_1p5()
                                .py(px(1.0))
                                .rounded(px(theme.radius.sm))
                                .bg(decision_bg)
                                .text_size(px(11.0))
                                .text_color(decision_fg)
                                .child(decision_text),
                        ),
                )
                .child(actions);

            let mut hunk_el = div()
                .flex()
                .flex_col()
                .when(index > 0, |s| {
                    s.border_t_1().border_color(theme.neutral.border)
                })
                .child(heading);

            if !collapsed {
                let paired = pair_side_by_side_rows(&hunk.lines);
                match layout {
                    DiffLayout::Inline => {
                        let inline_highlights = build_inline_highlights(&hunk.lines);
                        hunk_el = hunk_el.children(hunk.lines.iter().enumerate().map(
                            |(row_idx, line)| {
                                render_inline_line(
                                    line,
                                    inline_highlights[row_idx],
                                    &theme,
                                    code_family.clone(),
                                    code_weight,
                                )
                            },
                        ));
                    }
                    DiffLayout::SideBySide => {
                        hunk_el = hunk_el.children(paired.into_iter().map(|pair| {
                            render_paired_side_row(pair, &theme, code_family.clone(), code_weight)
                        }));
                    }
                }
            }
            hunk_el
        });

        let mut root = div()
            .flex()
            .flex_col()
            .w_full()
            .rounded(px(theme.radius.lg))
            .border_1()
            .border_color(theme.neutral.border)
            .bg(theme.neutral.card)
            .overflow_hidden()
            .child(header);

        if layout == DiffLayout::SideBySide && !self.hunks.is_empty() {
            root = root.child(
                div()
                    .flex()
                    .flex_row()
                    .border_b_1()
                    .border_color(theme.neutral.divider)
                    .bg(if theme.is_dark() {
                        gpui::white().opacity(0.02)
                    } else {
                        theme.neutral.hover.opacity(0.6)
                    })
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .px_3()
                            .py_1()
                            .border_r_1()
                            .border_color(theme.neutral.divider)
                            .text_size(px(theme.font_size.xs))
                            .text_color(theme.neutral.text_3)
                            .child(before_label),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .px_3()
                            .py_1()
                            .text_size(px(theme.font_size.xs))
                            .text_color(theme.neutral.text_3)
                            .child(after_label),
                    ),
            );
        }

        if self.hunks.is_empty() {
            let message = match self.status {
                DiffStatus::Ready => "No differences",
                DiffStatus::Empty => "Empty file — no differences",
                DiffStatus::Binary => "Binary file — diff not applicable",
                DiffStatus::NotApplicable => "Diff not applicable",
            };
            root = root.child(
                div()
                    .px_4()
                    .py_5()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(theme.font_size.sm))
                    .text_color(theme.neutral.text_3)
                    .child(message),
            );
        } else {
            root = root.children(hunks);
        }
        root
    }
}

#[derive(Clone, Copy, Debug)]
enum ReviewAction {
    Layout(DiffLayout),
    Locate(u64, DiffLineNumbers),
    Decide(u64, DiffDecision),
    Previous,
    Next,
    CopyHunk(u64),
    CopyAll,
}

fn activate_review(
    this: &mut DiffView,
    action: ReviewAction,
    window: &mut Window,
    cx: &mut Context<DiffView>,
) {
    match action {
        ReviewAction::Layout(layout) => this.set_layout(layout, cx),
        ReviewAction::Previous => {
            this.previous_hunk(cx);
        }
        ReviewAction::Next => {
            this.next_hunk(cx);
        }
        ReviewAction::CopyHunk(id) => {
            this.copy_hunk(id, cx);
        }
        ReviewAction::CopyAll => this.copy_all(cx),
        ReviewAction::Locate(id, location) => {
            if this.hunks.iter().any(|hunk| hunk.id == id) {
                if let Some(callback) = &this.on_locate {
                    callback(location, window, cx);
                }
            }
        }
        ReviewAction::Decide(id, decision) => this.decide_from_button(id, decision, cx),
    }
}

fn review_control(
    button: crate::Button,
    action: ReviewAction,
    disabled: bool,
    cx: &Context<DiffView>,
) -> impl IntoElement {
    let control = div().id(SharedString::from(format!(
        "diff-{:?}-{action:?}",
        cx.entity_id()
    )));
    #[cfg(test)]
    let control = match action {
        ReviewAction::Decide(_, DiffDecision::Accepted) => {
            control.debug_selector(|| "diff-review-accept".into())
        }
        ReviewAction::Decide(_, DiffDecision::Rejected) => {
            control.debug_selector(|| "diff-review-reject".into())
        }
        _ => control,
    };
    control.child(
        button
            .disabled(disabled)
            .on_click(cx.listener(move |this, _, window, cx| {
                if !disabled {
                    activate_review(this, action, window, cx);
                }
            })),
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct InlineHighlight {
    /// Byte start index of the changed interior span.
    start: usize,
    /// Byte end index of the changed interior span.
    end: usize,
}

#[derive(Clone, Copy, Debug)]
struct PairedSideRow<'a> {
    left: Option<&'a DiffLine>,
    right: Option<&'a DiffLine>,
    left_highlight: Option<InlineHighlight>,
    right_highlight: Option<InlineHighlight>,
}

/// Computes the changed interior byte ranges `(before_span, after_span)` for
/// two paired lines by trimming their shared UTF-8 prefix and suffix.
fn inline_diff_spans(
    before: &str,
    after: &str,
) -> (Option<InlineHighlight>, Option<InlineHighlight>) {
    if before == after {
        return (None, None);
    }
    let prefix = before
        .char_indices()
        .zip(after.char_indices())
        .take_while(|((_, bc), (_, ac))| bc == ac)
        .last()
        .map(|((idx, ch), _)| idx + ch.len_utf8())
        .unwrap_or(0);

    let b_rem = &before[prefix..];
    let a_rem = &after[prefix..];
    let suffix = b_rem
        .chars()
        .rev()
        .zip(a_rem.chars().rev())
        .take_while(|(bc, ac)| bc == ac)
        .map(|(ch, _)| ch.len_utf8())
        .sum::<usize>();

    let b_end = before.len().saturating_sub(suffix);
    let a_end = after.len().saturating_sub(suffix);
    let left = (b_end > prefix).then_some(InlineHighlight {
        start: prefix,
        end: b_end,
    });
    let right = (a_end > prefix).then_some(InlineHighlight {
        start: prefix,
        end: a_end,
    });
    (left, right)
}

/// Pairs contiguous Removed + Added runs onto aligned side-by-side rows and
/// attaches character-level inline highlights to matched pairs.
fn pair_side_by_side_rows(lines: &[DiffLine]) -> Vec<PairedSideRow<'_>> {
    let mut rows = Vec::with_capacity(lines.len());
    let mut i = 0;
    while i < lines.len() {
        if lines[i].kind == DiffLineKind::Context {
            rows.push(PairedSideRow {
                left: Some(&lines[i]),
                right: Some(&lines[i]),
                left_highlight: None,
                right_highlight: None,
            });
            i += 1;
            continue;
        }
        let rem_start = i;
        while i < lines.len() && lines[i].kind == DiffLineKind::Removed {
            i += 1;
        }
        let rem_slice = &lines[rem_start..i];
        let add_start = i;
        while i < lines.len() && lines[i].kind == DiffLineKind::Added {
            i += 1;
        }
        let add_slice = &lines[add_start..i];
        let count = rem_slice.len().max(add_slice.len());
        for idx in 0..count {
            let left = rem_slice.get(idx);
            let right = add_slice.get(idx);
            let (lh, rh) = match (
                left.and_then(|l| l.before.as_deref()),
                right.and_then(|r| r.after.as_deref()),
            ) {
                (Some(b), Some(a)) => inline_diff_spans(b, a),
                _ => (None, None),
            };
            rows.push(PairedSideRow {
                left,
                right,
                left_highlight: lh,
                right_highlight: rh,
            });
        }
    }
    rows
}

fn build_inline_highlights(lines: &[DiffLine]) -> Vec<Option<InlineHighlight>> {
    let mut out = vec![None; lines.len()];
    let mut i = 0;
    while i < lines.len() {
        if lines[i].kind != DiffLineKind::Removed {
            i += 1;
            continue;
        }
        let rem_start = i;
        while i < lines.len() && lines[i].kind == DiffLineKind::Removed {
            i += 1;
        }
        let add_start = i;
        while i < lines.len() && lines[i].kind == DiffLineKind::Added {
            i += 1;
        }
        let paired = (add_start - rem_start).min(i - add_start);
        for offset in 0..paired {
            if let (Some(b), Some(a)) = (
                lines[rem_start + offset].before.as_deref(),
                lines[add_start + offset].after.as_deref(),
            ) {
                let (lh, rh) = inline_diff_spans(b, a);
                out[rem_start + offset] = lh;
                out[add_start + offset] = rh;
            }
        }
    }
    out
}

fn render_diffstat_blocks(added: usize, removed: usize, theme: &liora_theme::Theme) -> gpui::Div {
    let total = added + removed;
    let (green_n, red_n) = if total == 0 {
        (0, 0)
    } else {
        let g = ((added * 5) + total / 2) / total;
        let r = ((removed * 5) + total / 2) / total;
        let g = if added > 0 && g == 0 { 1 } else { g.min(5) };
        let r = if removed > 0 && r == 0 {
            1
        } else {
            r.min(5 - g)
        };
        (g, r)
    };
    let mut bar = div().flex().flex_row().items_center().gap(px(2.0)).ml_1();
    for slot in 0..5 {
        let color = if slot < green_n {
            theme.success.base
        } else if slot < green_n + red_n {
            theme.danger.base
        } else {
            theme.neutral.border
        };
        bar = bar.child(div().w(px(7.0)).h(px(7.0)).rounded(px(2.0)).bg(color));
    }
    bar
}

fn render_highlighted_code_line(
    content: &str,
    ending: &'static str,
    highlight: Option<InlineHighlight>,
    highlight_bg: Hsla,
    text_color: Hsla,
    muted_color: Hsla,
) -> gpui::Div {
    let mut row = div()
        .flex()
        .flex_row()
        .items_center()
        .flex_1()
        .min_w_0()
        .overflow_hidden()
        .text_size(px(12.5))
        .line_height(px(20.0))
        .text_color(text_color);

    if let Some(span) = highlight {
        if span.start <= span.end && span.end <= content.len() {
            let prefix = &content[..span.start];
            let changed = &content[span.start..span.end];
            let suffix = &content[span.end..];
            if !prefix.is_empty() {
                row = row.child(div().whitespace_nowrap().child(prefix.to_owned()));
            }
            if !changed.is_empty() {
                row = row.child(
                    div()
                        .rounded(px(3.0))
                        .bg(highlight_bg)
                        .whitespace_nowrap()
                        .child(changed.to_owned()),
                );
            }
            if !suffix.is_empty() {
                row = row.child(div().whitespace_nowrap().child(suffix.to_owned()));
            }
        } else {
            row = row.child(div().whitespace_nowrap().child(content.to_owned()));
        }
    } else {
        row = row.child(div().whitespace_nowrap().child(content.to_owned()));
    }

    if !ending.is_empty() {
        row = row.child(
            div()
                .ml_2()
                .text_size(px(11.0))
                .text_color(muted_color)
                .whitespace_nowrap()
                .child(ending),
        );
    }
    row
}

fn render_inline_line(
    line: &DiffLine,
    highlight: Option<InlineHighlight>,
    theme: &liora_theme::Theme,
    code_family: SharedString,
    code_weight: Option<gpui::FontWeight>,
) -> gpui::Div {
    let (marker, marker_color, content, row_bg, stripe, hi_bg) = match line.kind {
        DiffLineKind::Context => (
            " ",
            theme.neutral.text_3,
            line.after
                .as_deref()
                .or(line.before.as_deref())
                .unwrap_or(""),
            theme.neutral.card,
            gpui::transparent_black(),
            gpui::transparent_black(),
        ),
        DiffLineKind::Added => (
            "+",
            theme.success.base,
            line.after.as_deref().unwrap_or(""),
            theme
                .success
                .base
                .opacity(if theme.is_dark() { 0.12 } else { 0.10 }),
            theme.success.base,
            theme
                .success
                .base
                .opacity(if theme.is_dark() { 0.30 } else { 0.24 }),
        ),
        DiffLineKind::Removed => (
            "−",
            theme.danger.base,
            line.before.as_deref().unwrap_or(""),
            theme
                .danger
                .base
                .opacity(if theme.is_dark() { 0.12 } else { 0.10 }),
            theme.danger.base,
            theme
                .danger
                .base
                .opacity(if theme.is_dark() { 0.30 } else { 0.24 }),
        ),
    };
    let ending = match line.kind {
        DiffLineKind::Removed => ending_marker(line.before_terminated, line.before_crlf),
        DiffLineKind::Added => ending_marker(line.after_terminated, line.after_crlf),
        DiffLineKind::Context => "",
    };
    div()
        .flex()
        .flex_row()
        .items_center()
        .min_h(px(22.0))
        .bg(row_bg)
        .border_l_2()
        .border_color(stripe)
        .font_family(code_family)
        .when_some(code_weight, |element, weight| element.font_weight(weight))
        .child(
            div()
                .w(px(40.0))
                .pr_2()
                .text_right()
                .text_size(px(11.5))
                .text_color(theme.neutral.text_3)
                .child(
                    line.before_line
                        .map_or_else(|| "".to_owned(), |number| number.to_string()),
                ),
        )
        .child(
            div()
                .w(px(40.0))
                .pr_2()
                .border_r_1()
                .border_color(theme.neutral.divider)
                .text_right()
                .text_size(px(11.5))
                .text_color(theme.neutral.text_3)
                .child(
                    line.after_line
                        .map_or_else(|| "".to_owned(), |number| number.to_string()),
                ),
        )
        .child(
            div()
                .w(px(20.0))
                .text_center()
                .text_size(px(12.5))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(marker_color)
                .child(marker),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .pr_3()
                .child(render_highlighted_code_line(
                    content,
                    ending,
                    highlight,
                    hi_bg,
                    theme.neutral.text_1,
                    theme.neutral.text_3,
                )),
        )
}

fn render_paired_side_row(
    pair: PairedSideRow<'_>,
    theme: &liora_theme::Theme,
    code_family: SharedString,
    code_weight: Option<gpui::FontWeight>,
) -> gpui::Div {
    let empty_bg = if theme.is_dark() {
        gpui::white().opacity(0.025)
    } else {
        theme.neutral.hover.opacity(0.55)
    };
    let render_half =
        |side: Option<&DiffLine>, is_right: bool, highlight: Option<InlineHighlight>| {
            let Some(line) = side else {
                return div()
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .min_h(px(22.0))
                    .bg(empty_bg)
                    .border_l_2()
                    .border_color(gpui::transparent_black());
            };
            let (number, text, ending, marker, marker_color, bg, stripe, hi_bg) = if !is_right {
                let is_rem = line.kind == DiffLineKind::Removed;
                (
                    line.before_line,
                    line.before.as_deref().unwrap_or(""),
                    ending_marker(line.before_terminated, line.before_crlf),
                    if is_rem { "−" } else { " " },
                    if is_rem {
                        theme.danger.base
                    } else {
                        theme.neutral.text_3
                    },
                    if is_rem {
                        theme
                            .danger
                            .base
                            .opacity(if theme.is_dark() { 0.12 } else { 0.10 })
                    } else {
                        theme.neutral.card
                    },
                    if is_rem {
                        theme.danger.base
                    } else {
                        gpui::transparent_black()
                    },
                    theme
                        .danger
                        .base
                        .opacity(if theme.is_dark() { 0.30 } else { 0.24 }),
                )
            } else {
                let is_add = line.kind == DiffLineKind::Added;
                (
                    line.after_line,
                    line.after.as_deref().unwrap_or(""),
                    ending_marker(line.after_terminated, line.after_crlf),
                    if is_add { "+" } else { " " },
                    if is_add {
                        theme.success.base
                    } else {
                        theme.neutral.text_3
                    },
                    if is_add {
                        theme
                            .success
                            .base
                            .opacity(if theme.is_dark() { 0.12 } else { 0.10 })
                    } else {
                        theme.neutral.card
                    },
                    if is_add {
                        theme.success.base
                    } else {
                        gpui::transparent_black()
                    },
                    theme
                        .success
                        .base
                        .opacity(if theme.is_dark() { 0.30 } else { 0.24 }),
                )
            };

            div()
                .flex()
                .flex_row()
                .flex_1()
                .min_w_0()
                .min_h(px(22.0))
                .items_center()
                .bg(bg)
                .border_l_2()
                .border_color(stripe)
                .font_family(code_family.clone())
                .when_some(code_weight, |element, weight| element.font_weight(weight))
                .child(
                    div()
                        .w(px(40.0))
                        .pr_2()
                        .border_r_1()
                        .border_color(theme.neutral.divider)
                        .text_right()
                        .text_size(px(11.5))
                        .text_color(theme.neutral.text_3)
                        .child(number.map_or_else(|| "".to_owned(), |n| n.to_string())),
                )
                .child(
                    div()
                        .w(px(18.0))
                        .text_center()
                        .text_size(px(12.5))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(marker_color)
                        .child(marker),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .pr_2()
                        .child(render_highlighted_code_line(
                            text,
                            ending,
                            highlight,
                            hi_bg,
                            theme.neutral.text_1,
                            theme.neutral.text_3,
                        )),
                )
        };

    div()
        .flex()
        .flex_row()
        .w_full()
        .child(
            render_half(pair.left, false, pair.left_highlight)
                .border_r_1()
                .border_color(theme.neutral.divider),
        )
        .child(render_half(pair.right, true, pair.right_highlight))
}

fn hunk_text(hunk: &DiffHunk) -> String {
    let mut text = String::new();
    for line in &hunk.lines {
        let (marker, value, terminated, crlf) = match line.kind {
            DiffLineKind::Context => (
                " ",
                line.after
                    .as_deref()
                    .or(line.before.as_deref())
                    .unwrap_or(""),
                line.after_terminated,
                line.after_crlf,
            ),
            DiffLineKind::Added => (
                "+",
                line.after.as_deref().unwrap_or(""),
                line.after_terminated,
                line.after_crlf,
            ),
            DiffLineKind::Removed => (
                "-",
                line.before.as_deref().unwrap_or(""),
                line.before_terminated,
                line.before_crlf,
            ),
        };
        text.push_str(marker);
        text.push_str(value);
        if terminated.unwrap_or(false) {
            if crlf.unwrap_or(false) {
                text.push('\r');
            }
            text.push('\n');
        }
    }
    text
}

fn ending_marker(terminated: Option<bool>, crlf: Option<bool>) -> &'static str {
    match (terminated, crlf) {
        (Some(false), _) => "  [no final newline]",
        (Some(true), Some(true)) => "  [CRLF]",
        _ => "",
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct SourceLine {
    text: String,
    terminated: bool,
    crlf: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Edit {
    Equal(usize, usize),
    Delete(usize),
    Insert(usize),
}

fn split_lines(text: &str, side: &'static str) -> Result<Vec<SourceLine>, DiffError> {
    if text.is_empty() {
        return Ok(Vec::new());
    }
    let count = text.split_inclusive('\n').count();
    if count > MAX_LINES {
        return Err(DiffError::TooManyLines {
            side,
            count,
            limit: MAX_LINES,
        });
    }
    let lines = text
        .split_inclusive('\n')
        .map(|raw| {
            let terminated = raw.ends_with('\n');
            let body = if terminated {
                &raw[..raw.len() - 1]
            } else {
                raw
            };
            let crlf = terminated && body.ends_with('\r');
            let body = if crlf { &body[..body.len() - 1] } else { body };
            SourceLine {
                text: body.to_owned(),
                terminated,
                crlf,
            }
        })
        .collect::<Vec<_>>();
    Ok(lines)
}

fn build_hunks(document: &DiffDocument) -> Result<Vec<DiffHunk>, DiffError> {
    let before = split_lines(&document.before, "before")?;
    let after = split_lines(&document.after, "after")?;
    let edits = myers(&before, &after)?;
    let rows = edits
        .into_iter()
        .map(|edit| match edit {
            Edit::Equal(old, new) => DiffLine {
                kind: DiffLineKind::Context,
                before: Some(before[old].text.as_str().into()),
                after: Some(after[new].text.as_str().into()),
                before_line: Some(old + 1),
                after_line: Some(new + 1),
                before_terminated: Some(before[old].terminated),
                after_terminated: Some(after[new].terminated),
                before_crlf: Some(before[old].crlf),
                after_crlf: Some(after[new].crlf),
            },
            Edit::Delete(old) => DiffLine {
                kind: DiffLineKind::Removed,
                before: Some(before[old].text.as_str().into()),
                after: None,
                before_line: Some(old + 1),
                after_line: None,
                before_terminated: Some(before[old].terminated),
                after_terminated: None,
                before_crlf: Some(before[old].crlf),
                after_crlf: None,
            },
            Edit::Insert(new) => DiffLine {
                kind: DiffLineKind::Added,
                before: None,
                after: Some(after[new].text.as_str().into()),
                before_line: None,
                after_line: Some(new + 1),
                before_terminated: None,
                after_terminated: Some(after[new].terminated),
                before_crlf: None,
                after_crlf: Some(after[new].crlf),
            },
        })
        .collect::<Vec<_>>();

    let changed = rows
        .iter()
        .enumerate()
        .filter_map(|(index, row)| (row.kind != DiffLineKind::Context).then_some(index));
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    for index in changed {
        let start = index.saturating_sub(HUNK_CONTEXT_LINES);
        let end = (index + HUNK_CONTEXT_LINES + 1).min(rows.len());
        if let Some(last) = ranges.last_mut().filter(|(_, last_end)| start <= *last_end) {
            last.1 = end.max(last.1);
        } else {
            ranges.push((start, end));
        }
    }

    let mut before_prefix = Vec::with_capacity(rows.len() + 1);
    let mut after_prefix = Vec::with_capacity(rows.len() + 1);
    before_prefix.push(0);
    after_prefix.push(0);
    for row in &rows {
        before_prefix.push(
            before_prefix.last().copied().unwrap_or(0) + usize::from(row.before_line.is_some()),
        );
        after_prefix.push(
            after_prefix.last().copied().unwrap_or(0) + usize::from(row.after_line.is_some()),
        );
    }

    ranges
        .into_iter()
        .map(|(start, end)| {
            let lines = rows[start..end].to_vec();
            let before_count = lines
                .iter()
                .filter(|line| line.before_line.is_some())
                .count();
            let after_count = lines
                .iter()
                .filter(|line| line.after_line.is_some())
                .count();
            let before_start = lines
                .iter()
                .find_map(|line| line.before_line.map(|number| number - 1))
                .unwrap_or(before_prefix[start]);
            let after_start = lines
                .iter()
                .find_map(|line| line.after_line.map(|number| number - 1))
                .unwrap_or(after_prefix[start]);
            Ok(DiffHunk {
                id: next_hunk_id()?,
                before_start,
                before_count,
                after_start,
                after_count,
                lines,
                decision: None,
            })
        })
        .collect()
}

fn next_hunk_id() -> Result<u64, DiffError> {
    let mut current = NEXT_HUNK_ID.load(Ordering::Relaxed);
    loop {
        let next = current.checked_add(1).ok_or(DiffError::HunkIdExhausted)?;
        match NEXT_HUNK_ID.compare_exchange_weak(
            current,
            next,
            Ordering::Relaxed,
            Ordering::Relaxed,
        ) {
            Ok(_) => return Ok(current),
            Err(observed) => current = observed,
        }
    }
}

fn myers(before: &[SourceLine], after: &[SourceLine]) -> Result<Vec<Edit>, DiffError> {
    let n = before.len();
    let m = after.len();
    let max = n + m;
    if max == 0 {
        return Ok(Vec::new());
    }
    let offset = max as isize + 1;
    let mut frontier = vec![0_isize; 2 * max + 3];
    frontier[(offset + 1) as usize] = 0;
    let mut trace: Vec<Vec<isize>> = Vec::new();
    let mut work = 0_usize;
    let mut found_distance = None;

    'search: for distance in 0..=max {
        let width = distance + 1;
        work = work.saturating_add(width);
        if work > MAX_FRONTIER_WORK {
            return Err(DiffError::WorkLimitExceeded {
                limit: MAX_FRONTIER_WORK,
            });
        }
        let d = distance as isize;
        for k in (-d..=d).step_by(2) {
            let index = (offset + k) as usize;
            let mut x = if k == -d || (k != d && frontier[index - 1] < frontier[index + 1]) {
                frontier[index + 1]
            } else {
                frontier[index - 1] + 1
            };
            let mut y = x - k;
            while x < n as isize && y < m as isize && before[x as usize] == after[y as usize] {
                x += 1;
                y += 1;
            }
            frontier[index] = x;
            if x >= n as isize && y >= m as isize {
                found_distance = Some(distance);
                break 'search;
            }
        }
        trace.push(
            (-d..=d)
                .step_by(2)
                .map(|k| frontier[(offset + k) as usize])
                .collect(),
        );
    }

    let distance = found_distance.ok_or(DiffError::WorkLimitExceeded {
        limit: MAX_FRONTIER_WORK,
    })?;
    let mut x = n as isize;
    let mut y = m as isize;
    let mut reversed = Vec::with_capacity(n + m);
    for d_usize in (1..=distance).rev() {
        let d = d_usize as isize;
        let previous = &trace[d_usize - 1];
        let previous_distance = d - 1;
        let k = x - y;
        let at = |key: isize| previous[((key + previous_distance) / 2) as usize];
        let previous_k = if k == -d || (k != d && at(k - 1) < at(k + 1)) {
            k + 1
        } else {
            k - 1
        };
        let previous_x = at(previous_k);
        let previous_y = previous_x - previous_k;
        while x > previous_x && y > previous_y {
            reversed.push(Edit::Equal((x - 1) as usize, (y - 1) as usize));
            x -= 1;
            y -= 1;
        }
        if x == previous_x {
            reversed.push(Edit::Insert((y - 1) as usize));
            y -= 1;
        } else {
            reversed.push(Edit::Delete((x - 1) as usize));
            x -= 1;
        }
    }
    while x > 0 && y > 0 {
        reversed.push(Edit::Equal((x - 1) as usize, (y - 1) as usize));
        x -= 1;
        y -= 1;
    }
    while x > 0 {
        reversed.push(Edit::Delete((x - 1) as usize));
        x -= 1;
    }
    while y > 0 {
        reversed.push(Edit::Insert((y - 1) as usize));
        y -= 1;
    }
    reversed.reverse();
    Ok(reversed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::VisualTestContext;
    use std::{cell::RefCell, rc::Rc};

    fn draw(window: &mut VisualTestContext) {
        window.update(|window, cx| window.draw(cx));
    }

    fn document(before: &str, after: &str) -> DiffDocument {
        DiffDocument::new(before, after)
    }

    struct DiffKeyboardFixture {
        before: gpui::FocusHandle,
        diff: gpui::Entity<DiffView>,
        after: gpui::FocusHandle,
    }

    impl Render for DiffKeyboardFixture {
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
                        cx.stop_propagation();
                    }
                })
                .child(
                    div()
                        .id("diff-test-before")
                        .track_focus(&self.before)
                        .child("Before"),
                )
                .child(self.diff.clone())
                .child(
                    div()
                        .id("diff-test-after")
                        .track_focus(&self.after)
                        .child("After"),
                )
        }
    }

    #[test]
    fn tab_locates_inserted_line_and_skips_decided_review_controls()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let before = app.update(|cx| cx.focus_handle().tab_stop(true));
        let after = app.update(|cx| cx.focus_handle().tab_stop(true));
        let locations = Rc::new(RefCell::new(Vec::<DiffLineNumbers>::new()));
        let view = app.update({
            let locations = locations.clone();
            move |cx| {
                cx.new(|cx| {
                    DiffView::new(document("one\nthree\n", "one\ntwo\nthree\n"), cx)
                        .expect("small insertion fits the diff limits")
                        .on_locate(move |location, _, _| {
                            locations.borrow_mut().push(location);
                        })
                })
            }
        });
        let events = Rc::new(RefCell::new(Vec::<DiffEvent>::new()));
        let observed = events.clone();
        let subscription = app.update(|cx| {
            cx.subscribe(&view, move |_, event: &DiffEvent, _| {
                observed.borrow_mut().push(event.clone())
            })
        });
        let hunk_id = view.read_with(&app, |view, _| {
            assert_eq!(view.hunks().len(), 1);
            view.hunks()[0].id
        });
        let handle = app.add_window({
            let before = before.clone();
            let diff = view.clone();
            let after = after.clone();
            move |_, _| DiffKeyboardFixture {
                before,
                diff,
                after,
            }
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            window.activate_window();
            window.draw(cx);
            before.focus(window, cx);
            window.draw(cx);
        });

        let tab = |window: &mut gpui::VisualTestContext| {
            window.simulate_keystrokes("tab");
            draw(window);
        };
        // Each rendered review action must contribute one public Tab stop, not a wrapper plus Button:
        // 5 toolbar controls, then Copy hunk, then Locate change.
        for _ in 0..7 {
            tab(&mut window);
        }
        let locate_focus = window
            .update(|window, cx| window.focused(cx))
            .ok_or("Locate change did not receive focus")?;
        window.simulate_keystrokes("space");
        window.update(|window, cx| -> Result<(), Box<dyn std::error::Error>> {
            let keystroke = gpui::Keystroke::parse_with_os("space", cx.platform_info().os)?;
            window.dispatch_event(
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                cx,
            );
            window.draw(cx);
            Ok(())
        })?;
        assert_eq!(
            *locations.borrow(),
            [DiffLineNumbers {
                before_line: None,
                after_line: Some(2),
            }]
        );
        assert_eq!(
            view.read_with(&app, |view, _| view.hunks()[0].decision),
            None
        );
        assert!(events.borrow().is_empty());

        // Pending Accept/Reject remain in the public Tab order before the decision.
        window.update(|window, cx| {
            before.focus(window, cx);
            window.draw(cx);
        });
        for _ in 0..10 {
            tab(&mut window);
        }
        assert!(window.update(|window, _| after.is_focused(window)));

        let event = view.update(&mut app, |view, cx| {
            view.decide_hunk(hunk_id, DiffDecision::Accepted, cx)
        })?;
        assert_eq!(event, DiffEvent::HunkAccepted { hunk_id });
        assert_eq!(*events.borrow(), [DiffEvent::HunkAccepted { hunk_id }]);
        draw(&mut window);

        // After the public decision, both review buttons are disabled and have no Tab stops.
        window.update(|window, cx| {
            before.focus(window, cx);
            window.draw(cx);
        });
        for _ in 0..8 {
            tab(&mut window);
        }
        assert!(window.update(|window, _| after.is_focused(window)));
        window.simulate_keystrokes("shift-tab");
        draw(&mut window);
        assert_eq!(
            window.update(|window, cx| window.focused(cx)),
            Some(locate_focus),
            "Shift+Tab from After must skip decided Accept/Reject and return to Locate change"
        );
        assert_eq!(
            locations.borrow().as_slice(),
            &[DiffLineNumbers {
                before_line: None,
                after_line: Some(2),
            }]
        );
        drop(subscription);
        app.quit();
        Ok(())
    }

    #[test]
    fn accepting_hunk_emits_once_and_disables_both_review_controls()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let handle = app.add_window(|_, cx| {
            DiffView::new(document("before\n", "after\n"), cx).expect("small diff")
        });
        let view = handle.root(&mut app).map_err(|error| error.to_string())?;
        let hunk_id = view.read_with(&app, |view, _| view.hunks()[0].id);
        let events = Rc::new(RefCell::new(Vec::new()));
        let observed = events.clone();
        let subscription = app.update(|cx| {
            cx.subscribe(&view, move |_, event: &DiffEvent, _| {
                observed.borrow_mut().push(event.clone())
            })
        });
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        draw(&mut window);

        let accept = window
            .debug_bounds("diff-review-accept")
            .ok_or("missing Accept control")?
            .center();
        window.simulate_click(accept, gpui::Modifiers::none());
        draw(&mut window);
        assert_eq!(
            view.read_with(&app, |view, _| view.hunks()[0].decision),
            Some(DiffDecision::Accepted)
        );
        assert_eq!(*events.borrow(), [DiffEvent::HunkAccepted { hunk_id }]);

        for selector in ["diff-review-accept", "diff-review-reject"] {
            let control = window
                .debug_bounds(selector)
                .ok_or("missing decided review control")?
                .center();
            window.simulate_click(control, gpui::Modifiers::none());
            draw(&mut window);
        }
        assert_eq!(
            view.read_with(&app, |view, _| view.hunks()[0].decision),
            Some(DiffDecision::Accepted)
        );
        assert_eq!(*events.borrow(), [DiffEvent::HunkAccepted { hunk_id }]);

        drop(subscription);
        app.quit();
        Ok(())
    }

    #[test]
    fn keyboard_reject_emits_once_and_repeated_activation_keeps_decision()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let handle = app.add_window(|_, cx| {
            DiffView::new(document("before\n", "after\n"), cx).expect("small diff")
        });
        let view = handle.root(&mut app).map_err(|error| error.to_string())?;
        let hunk_id = view.read_with(&app, |view, _| view.hunks()[0].id);
        let events = Rc::new(RefCell::new(Vec::new()));
        let observed = events.clone();
        let subscription = app.update(|cx| {
            cx.subscribe(&view, move |_, event: &DiffEvent, _| {
                observed.borrow_mut().push(event.clone())
            })
        });
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            window.activate_window();
            window.draw(cx);
        });
        let reject = window
            .debug_bounds("diff-review-reject")
            .ok_or("missing Reject control")?;
        assert!(reject.size.width > px(0.0) && reject.size.height > px(0.0));
        window.update(|window, cx| {
            window.dispatch_event(
                gpui::PlatformInput::MouseDown(gpui::MouseDownEvent {
                    button: gpui::MouseButton::Left,
                    position: reject.center(),
                    click_count: 1,
                    ..Default::default()
                }),
                cx,
            );
            window.dispatch_event(
                gpui::PlatformInput::MouseUp(gpui::MouseUpEvent {
                    button: gpui::MouseButton::Left,
                    position: gpui::point(px(-1.0), px(-1.0)),
                    click_count: 1,
                    ..Default::default()
                }),
                cx,
            );
            assert!(
                window.focused(cx).is_some(),
                "canceled press must establish native focus"
            );
        });
        assert_eq!(
            view.read_with(&app, |view, _| view.hunks()[0].decision),
            None
        );
        assert!(
            events.borrow().is_empty(),
            "release outside must cancel the pointer click"
        );
        for _ in 0..2 {
            window.simulate_keystrokes("enter");
            window.update(|window, cx| -> Result<(), Box<dyn std::error::Error>> {
                let keystroke = gpui::Keystroke::parse_with_os("enter", cx.platform_info().os)?;
                window.dispatch_event(
                    gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                    cx,
                );
                window.draw(cx);
                Ok(())
            })?;
            assert_eq!(
                view.read_with(&app, |view, _| view.hunks()[0].decision),
                Some(DiffDecision::Rejected)
            );
            assert_eq!(*events.borrow(), [DiffEvent::HunkRejected { hunk_id }]);
        }
        drop(subscription);
        app.quit();
        Ok(())
    }

    #[test]
    fn availability_changes_clear_hunk_selection() {
        let app = gpui::TestAppContext::single();
        app.update(|cx| {
            use gpui::AppContext as _;
            let diff = cx.new(|cx| {
                DiffView::new(
                    document("a\nb\nc\nd\ne\nf\ng\nh\ni\n", "A\nb\nc\nd\ne\nf\ng\nh\nI\n"),
                    cx,
                )
                .unwrap()
            });
            diff.update(cx, |diff, cx| {
                for unavailable in [DiffStatus::Binary, DiffStatus::NotApplicable] {
                    assert_eq!(diff.hunks().len(), 2);
                    assert_eq!(diff.next_hunk(cx), Some(diff.hunks()[0].id));
                    assert_eq!(diff.next_hunk(cx), Some(diff.hunks()[1].id));
                    assert_eq!(diff.active_hunk(), Some(1));
                    diff.set_status(DiffStatus::Empty, cx).unwrap();
                    assert_eq!(diff.active_hunk(), Some(1));
                    diff.set_status(unavailable, cx).unwrap();
                    assert!(diff.hunks().is_empty());
                    assert_eq!(diff.active_hunk(), None);

                    diff.set_status(DiffStatus::Ready, cx).unwrap();
                    assert_eq!(diff.hunks().len(), 2);
                    assert_eq!(diff.active_hunk(), None);
                    assert_eq!(diff.next_hunk(cx), Some(diff.hunks()[0].id));
                    assert_eq!(diff.active_hunk(), Some(0));
                    assert_eq!(diff.next_hunk(cx), Some(diff.hunks()[1].id));
                }
            });
        });
    }

    #[test]
    fn empty_unchanged_and_line_terminator_boundaries_are_real_diffs() {
        assert!(build_hunks(&document("", "")).unwrap().is_empty());
        let inserted = build_hunks(&document("", "added")).unwrap();
        assert_eq!(inserted.len(), 1);
        assert_eq!(inserted[0].before_count, 0);
        assert_eq!(inserted[0].after_count, 1);
        assert_eq!(
            inserted[0].before_start, 0,
            "insertion into empty source is boundary zero"
        );
        assert_eq!(build_hunks(&document("same\n", "same\n")).unwrap().len(), 0);
        let eof_change = build_hunks(&document("same\n", "same")).unwrap();
        assert_eq!(eof_change.len(), 1);
        assert_eq!(
            eof_change[0]
                .lines
                .iter()
                .filter(|line| line.kind == DiffLineKind::Removed)
                .count(),
            1
        );
        assert_eq!(
            eof_change[0]
                .lines
                .iter()
                .filter(|line| line.kind == DiffLineKind::Added)
                .count(),
            1
        );
    }

    #[test]
    fn unicode_and_crlf_rows_keep_one_based_old_new_line_mapping() {
        let hunks = build_hunks(&document(
            "α\r\nkeep\r\n古い\r\n",
            "α\r\nkeep\r\n新しい\r\n",
        ))
        .unwrap();
        assert_eq!(hunks.len(), 1);
        let removed = hunks[0]
            .lines
            .iter()
            .find(|line| line.kind == DiffLineKind::Removed)
            .unwrap();
        let added = hunks[0]
            .lines
            .iter()
            .find(|line| line.kind == DiffLineKind::Added)
            .unwrap();
        assert_eq!(removed.before.as_deref(), Some("古い"));
        assert_eq!(removed.before_line, Some(3));
        assert_eq!(added.after.as_deref(), Some("新しい"));
        assert_eq!(added.after_line, Some(3));
    }

    #[test]
    fn full_insert_delete_and_independent_hunks_preserve_order() {
        let inserted = build_hunks(&document("", "一\n二\n")).unwrap();
        assert_eq!(
            inserted[0]
                .lines
                .iter()
                .map(|line| line.after.as_deref().unwrap_or(""))
                .collect::<Vec<_>>(),
            vec!["一", "二"]
        );
        let deleted = build_hunks(&document("一\n二\n", "")).unwrap();
        assert_eq!(deleted[0].before_count, 2);
        let separate = build_hunks(&document(
            "a\nb\nc\nd\ne\nf\ng\nh\ni\n",
            "A\nb\nc\nd\ne\nf\ng\nh\nI\n",
        ))
        .unwrap();
        assert_eq!(separate.len(), 2);
        assert_eq!(separate[0].lines.first().unwrap().before_line, Some(1));
        assert_eq!(separate[1].lines.last().unwrap().after_line, Some(9));
    }

    #[test]
    fn complexity_limit_returns_error_instead_of_fabricating_a_diff() {
        let before = (0..2_100)
            .map(|line| format!("old-{line}\n"))
            .collect::<String>();
        let after = (0..2_100)
            .map(|line| format!("new-{line}\n"))
            .collect::<String>();
        assert_eq!(
            build_hunks(&document(&before, &after)),
            Err(DiffError::WorkLimitExceeded {
                limit: MAX_FRONTIER_WORK
            })
        );
    }

    #[test]
    fn line_limit_rejects_input_explicitly() {
        let too_many = "x\n".repeat(MAX_LINES + 1);
        assert!(matches!(
            build_hunks(&document(&too_many, "")),
            Err(DiffError::TooManyLines { side: "before", .. })
        ));
    }

    #[test]
    fn myers_produces_a_valid_minimal_script_on_repeated_lines() {
        let before = split_lines("a\nb\na\nc\n", "before").unwrap();
        let after = split_lines("a\na\nb\nc\n", "after").unwrap();
        let edits = myers(&before, &after).unwrap();
        let mut old = 0;
        let mut new = 0;
        for edit in edits {
            match edit {
                Edit::Equal(i, j) => {
                    assert_eq!(i, old);
                    assert_eq!(j, new);
                    assert_eq!(before[i], after[j]);
                    old += 1;
                    new += 1;
                }
                Edit::Delete(i) => {
                    assert_eq!(i, old);
                    old += 1;
                }
                Edit::Insert(j) => {
                    assert_eq!(j, new);
                    new += 1;
                }
            }
        }
        assert_eq!((old, new), (before.len(), after.len()));
    }

    #[test]
    fn carriage_returns_and_newline_style_are_not_discarded() {
        assert!(!build_hunks(&document("x\r", "x")).unwrap().is_empty());
        let hunks = build_hunks(&document("x\r\n", "x\n")).unwrap();
        assert_eq!(hunks[0].lines[0].before_crlf, Some(true));
        assert!(
            hunks[0]
                .lines
                .iter()
                .any(|line| line.after_crlf == Some(false))
        );
        assert_eq!(split_lines("", "before").unwrap().len(), 0);
    }

    #[test]
    fn myers_small_repeated_inputs_reconstruct_both_sides_with_minimal_edits() {
        let sequences = (0..=4)
            .flat_map(|len| {
                (0..1usize << len).map(move |bits| {
                    (0..len)
                        .map(|index| {
                            if bits & (1 << index) == 0 {
                                "a\n"
                            } else {
                                "b\n"
                            }
                        })
                        .collect::<String>()
                })
            })
            .collect::<Vec<_>>();
        for old_text in &sequences {
            for new_text in &sequences {
                let old = split_lines(old_text, "before").unwrap();
                let new = split_lines(new_text, "after").unwrap();
                let script = myers(&old, &new).unwrap();
                let mut costs = (0..=new.len()).collect::<Vec<_>>();
                for (i, old_line) in old.iter().enumerate() {
                    let mut diagonal = costs[0];
                    costs[0] = i + 1;
                    for (j, new_line) in new.iter().enumerate() {
                        let above = costs[j + 1];
                        costs[j + 1] = if old_line == new_line {
                            diagonal
                        } else {
                            1 + above.min(costs[j])
                        };
                        diagonal = above;
                    }
                }
                assert_eq!(
                    script
                        .iter()
                        .filter(|edit| !matches!(edit, Edit::Equal(_, _)))
                        .count(),
                    costs[new.len()]
                );
                let (mut i, mut j) = (0, 0);
                for edit in script {
                    match edit {
                        Edit::Equal(a, b) => {
                            assert_eq!((a, b), (i, j));
                            assert_eq!(old[a], new[b]);
                            i += 1;
                            j += 1;
                        }
                        Edit::Delete(a) => {
                            assert_eq!(a, i);
                            i += 1;
                        }
                        Edit::Insert(b) => {
                            assert_eq!(b, j);
                            j += 1;
                        }
                    }
                }
                assert_eq!((i, j), (old.len(), new.len()));
            }
        }
    }
}

#[cfg(test)]
mod copy_tests {
    use super::{DiffHunk, DiffLine, DiffLineKind, hunk_text};

    #[test]
    fn copied_hunk_preserves_unified_markers_and_line_endings() {
        let hunk = DiffHunk {
            id: 1,
            before_start: 0,
            before_count: 1,
            after_start: 0,
            after_count: 1,
            lines: vec![
                DiffLine {
                    kind: DiffLineKind::Removed,
                    before: Some("old".into()),
                    after: None,
                    before_line: Some(1),
                    after_line: None,
                    before_terminated: Some(true),
                    after_terminated: None,
                    before_crlf: Some(false),
                    after_crlf: None,
                },
                DiffLine {
                    kind: DiffLineKind::Added,
                    before: None,
                    after: Some("new".into()),
                    before_line: None,
                    after_line: Some(1),
                    before_terminated: None,
                    after_terminated: Some(true),
                    before_crlf: None,
                    after_crlf: Some(true),
                },
            ],
            decision: None,
        };
        assert_eq!(hunk_text(&hunk), "-old\n+new\r\n");
    }

    #[test]
    fn inline_diff_spans_handles_utf8_boundaries_and_cjk_changes() {
        let before = "    println!(\"Hello, 世界\");";
        let after = "    println!(\"你好, 世界\");";
        let (lh, rh) = super::inline_diff_spans(before, after);
        let lh = lh.expect("removed span should exist");
        let rh = rh.expect("added span should exist");
        assert_eq!(&before[lh.start..lh.end], "Hello");
        assert_eq!(&after[rh.start..rh.end], "你好");
    }

    #[test]
    fn pair_side_by_side_rows_aligns_removed_and_added_runs() {
        let doc = super::DiffDocument::new("a\nold_1\nold_2\nb\n", "a\nnew_1\nb\n");
        let hunks = super::build_hunks(&doc).unwrap();
        let paired = super::pair_side_by_side_rows(&hunks[0].lines);
        // Context "a", paired (old_1 | new_1), unmatched (old_2 | None), Context "b".
        assert_eq!(paired.len(), 4);
        assert_eq!(paired[1].left.unwrap().before.as_deref(), Some("old_1"));
        assert_eq!(paired[1].right.unwrap().after.as_deref(), Some("new_1"));
        assert!(paired[1].left_highlight.is_some());
        assert!(paired[1].right_highlight.is_some());
        assert_eq!(paired[2].left.unwrap().before.as_deref(), Some("old_2"));
        assert!(paired[2].right.is_none());
    }

    #[test]
    fn hunk_collapse_toggles_and_clears_on_document_replace() {
        use gpui::AppContext;
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let view =
            app.new(|cx| super::DiffView::new(super::DiffDocument::new("a\n", "b\n"), cx).unwrap());
        let id = view.read_with(&app, |v, _| v.hunks()[0].id);
        assert!(!view.read_with(&app, |v, _| v.is_hunk_collapsed(id)));
        view.update(&mut app, |v, cx| v.toggle_hunk_collapsed(id, cx));
        assert!(view.read_with(&app, |v, _| v.is_hunk_collapsed(id)));
        view.update(&mut app, |v, cx| {
            v.set_document(super::DiffDocument::new("x\n", "y\n"), cx)
                .unwrap();
        });
        assert!(!view.read_with(&app, |v, _| v.is_hunk_collapsed(id)));
    }
}
