//! Input module.
//!
//! This public module implements the Liora text input component with native editing, selection, password, and addon support. It keeps the reusable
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

mod wrapped;

use gpui::{
    AnyElement, App, Bounds, Context, Element, ElementId, ElementInputHandler, Entity,
    EntityInputHandler, FocusHandle, Focusable, GlobalElementId, InspectorElementId, IntoElement,
    KeyBinding, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, Point, Render,
    ShapedLine, SharedString, Style, TextRun, UTF16Selection, Window, actions, fill, point,
    prelude::*, px, size,
};
use liora_core::{Config, LocalizedText, ui_font_family, ui_font_weight};
use liora_icons::Icon;
use liora_icons_lucide::IconName;
use std::ops::Range;
use std::rc::Rc;

// Both APIs share one Enter handler. Only the legacy adapter borrows the field.
type SubmitHandler = Rc<dyn Fn(&Entity<Input>, &str, &mut Window, &mut App)>;

fn clamp_to_char_boundary(text: &str, mut offset: usize) -> usize {
    offset = offset.min(text.len());
    while offset > 0 && !text.is_char_boundary(offset) {
        offset -= 1;
    }
    offset
}

fn utf8_offset_from_utf16(text: &str, target: usize) -> usize {
    let mut utf8 = 0;
    let mut utf16 = 0;
    for c in text.chars() {
        if utf16 >= target {
            break;
        }
        utf16 += c.len_utf16();
        utf8 += c.len_utf8();
    }
    utf8
}

fn normalize_replace_range(text: &str, range: Range<usize>) -> Range<usize> {
    let start = clamp_to_char_boundary(text, range.start);
    let end = clamp_to_char_boundary(text, range.end);
    start.min(end)..start.max(end)
}

actions!(
    input,
    [
        #[doc = "Keyboard action that deletes the character before the caret."]
        Backspace,
        #[doc = "Keyboard action that deletes the character after the caret."]
        Delete,
        #[doc = "Keyboard action that moves the caret one position left."]
        Left,
        #[doc = "Keyboard action that moves the caret one position right."]
        Right,
        #[doc = "Keyboard action that moves the caret to the start of its logical line"]
        Home,
        #[doc = "Keyboard action that moves the caret to the end of its logical line"]
        End,
        #[doc = "Keyboard action that selects the full input value."]
        SelectAll,
        #[doc = "Keyboard action that commits the current input value."]
        Enter,
        #[doc = "Keyboard action that moves input-associated popup focus upward."]
        InputUp,
        #[doc = "Keyboard action that moves input-associated popup focus downward."]
        InputDown,
        #[doc = "Keyboard action that copies the selected input text."]
        Copy,
        #[doc = "Keyboard action that pastes clipboard text into the input."]
        Paste,
        #[doc = "Keyboard action that cuts the selected input text."]
        Cut,
        #[doc = "Keyboard action that extends selection one position left."]
        SelectLeft,
        #[doc = "Keyboard action that extends selection one position right."]
        SelectRight,
        #[doc = "Keyboard action that extends selection to the previous logical line."]
        SelectUp,
        #[doc = "Keyboard action that extends selection to the next logical line."]
        SelectDown,
        #[doc = "Keyboard action that extends selection to the start of its logical line"]
        SelectHome,
        #[doc = "Keyboard action that extends selection to the end of its logical line"]
        SelectEnd,
        #[doc = "Keyboard action that toggles password visibility for password inputs."]
        TogglePassword,
    ]
);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Options that control input type behavior.
pub enum InputType {
    /// Accepts plain text input.
    Text,
    /// Masks input text until password visibility is toggled.
    Password,
}

/// Fluent native GPUI component for rendering Liora input.
pub struct Input {
    id: Option<SharedString>,
    value: SharedString,
    placeholder: LocalizedText,
    aria_label: Option<LocalizedText>,
    disabled: bool,
    clearable: bool,
    icon_prefix: Option<IconName>,
    icon_suffix: Option<IconName>,
    focus_handle: FocusHandle,
    selected_range: Range<usize>,
    selection_reversed: bool,
    marked_range: Option<Range<usize>>,
    last_line_layouts: Vec<InputLine>,
    last_bounds: Option<Bounds<Pixels>>,
    last_layout_is_masked: bool,
    cursor_visible: bool,
    blink_task: Option<gpui::Task<()>>,
    filter: Option<Box<dyn Fn(&str) -> bool + 'static>>,
    max_length: Option<usize>,
    input_type: InputType,
    password_visible: bool,
    mask_char: char,
    prepend: Option<Box<dyn Fn(&mut Window, &mut App) -> AnyElement + 'static>>,
    append: Option<Box<dyn Fn(&mut Window, &mut App) -> AnyElement + 'static>>,
    width: Option<Pixels>,
    height: Option<Pixels>,
    text_align: gpui::TextAlign,
    soft_wrap: bool,
    wrapped_layout_failed: bool,
    wrapped_layout: Option<std::rc::Rc<wrapped::WrappedInputLayout>>,
    /// Minimum number of text rows reserved by a multiline input.
    pub min_rows: usize,
    on_enter: Option<SubmitHandler>,
    on_change: Option<Box<dyn Fn(&str, &mut Context<Self>) + 'static>>,
    on_clear: Option<Box<dyn Fn(&mut Context<Self>) + 'static>>,
}

impl Input {
    /// Creates `Input` initialized from the supplied value.
    pub fn new(value: impl Into<SharedString>, cx: &mut Context<Self>) -> Self {
        Self {
            id: None,
            value: value.into(),
            placeholder: LocalizedText::literal(""),
            aria_label: None,
            disabled: false,
            clearable: false,
            icon_prefix: None,
            icon_suffix: None,
            focus_handle: cx.focus_handle().tab_stop(true),
            selected_range: 0..0,
            selection_reversed: false,
            marked_range: None,
            last_line_layouts: Vec::new(),
            last_bounds: None,
            last_layout_is_masked: false,
            cursor_visible: true,
            blink_task: None,
            filter: None,
            max_length: None,
            input_type: InputType::Text,
            password_visible: false,
            mask_char: '•',
            prepend: None,
            append: None,
            width: None,
            height: None,
            min_rows: 1,
            text_align: gpui::TextAlign::Left,
            soft_wrap: false,
            wrapped_layout_failed: false,
            wrapped_layout: None,
            on_enter: None,
            on_change: None,
            on_clear: None,
        }
    }

    // A lazily constructed composite must retain its already-published focus owner.
    pub(crate) fn with_focus_handle(mut self, focus_handle: FocusHandle) -> Self {
        self.focus_handle = focus_handle;
        self
    }
    /// Assigns a stable root element ID for automation and interaction isolation.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }
    /// Soft-wraps native text at the available width, growing to show every visual row.
    /// Password fields retain the existing masked single-line layout.
    pub fn soft_wrap(mut self, enabled: bool) -> Self {
        self.soft_wrap = enabled;
        self
    }

    /// Uses the supplied placeholder text when the value is empty.
    pub fn placeholder(mut self, p: impl Into<LocalizedText>) -> Self {
        self.placeholder = p.into();
        self
    }
    /// Names the input for assistive technology without changing its placeholder.
    /// Defaults to the localized placeholder when no explicit name is supplied.
    pub fn aria_label(mut self, label: impl Into<LocalizedText>) -> Self {
        self.aria_label = Some(label.into());
        self
    }
    /// Toggles the disabled state and suppresses user interaction when enabled.
    pub fn disabled(mut self, d: bool) -> Self {
        self.disabled = d;
        self.focus_handle = self.focus_handle.tab_stop(!d);
        self
    }
    /// Toggles whether the component renders a clear affordance.
    pub fn clearable(mut self, c: bool) -> Self {
        self.clearable = c;
        self
    }
    /// Sets the icon rendered before the main input content.
    pub fn icon_prefix(mut self, icon: IconName) -> Self {
        self.icon_prefix = Some(icon);
        self
    }
    /// Sets the icon rendered after the main input content.
    pub fn icon_suffix(mut self, icon: IconName) -> Self {
        self.icon_suffix = Some(icon);
        self
    }
    /// Updates the stored icon suffix value and keeps the existing component identity.
    pub fn set_icon_suffix(&mut self, icon: Option<IconName>, cx: &mut Context<Self>) {
        if self.icon_suffix == icon {
            return;
        }
        self.icon_suffix = icon;
        cx.notify();
    }
    /// Updates the stored clearable value and keeps the existing component identity.
    pub fn set_clearable(&mut self, clearable: bool, cx: &mut Context<Self>) {
        if self.clearable == clearable {
            return;
        }
        self.clearable = clearable;
        cx.notify();
    }
    /// Returns whether filter is currently enabled or available.
    pub fn filter(mut self, f: impl Fn(&str) -> bool + 'static) -> Self {
        self.filter = Some(Box::new(f));
        self
    }
    /// Limits user edits by Unicode scalar count, not bytes or grapheme clusters.
    /// Does not limit the initial value or replacements made by [`Self::set_value`].
    pub fn max_length(mut self, max: usize) -> Self {
        self.max_length = Some(max);
        self
    }
    pub(crate) fn set_max_length(&mut self, max: Option<usize>) {
        self.max_length = max;
    }
    /// Sets the password value used by the component.
    pub fn password(mut self) -> Self {
        self.input_type = InputType::Password;
        self
    }
    pub(crate) fn set_password_mode(&mut self, password: bool, cx: &mut Context<Self>) {
        let input_type = if password {
            InputType::Password
        } else {
            InputType::Text
        };
        if self.input_type == input_type {
            if password && self.password_visible {
                self.password_visible = false;
                self.wrapped_layout = None;
                cx.notify();
            }
            return;
        }
        self.input_type = input_type;
        self.password_visible = false;
        self.wrapped_layout = None;
        cx.notify();
    }
    /// Sets the mask char value used by the component.
    pub fn mask_char(mut self, c: char) -> Self {
        self.mask_char = c;
        self
    }
    /// Sets the minimum rows limit.
    pub fn min_rows(mut self, rows: usize) -> Self {
        self.min_rows = rows;
        self
    }
    /// Sets the component height token used during GPUI layout.
    pub fn height(mut self, h: impl Into<Pixels>) -> Self {
        self.height = Some(h.into());
        self
    }
    /// Sets the component width token used during GPUI layout.
    pub fn width(mut self, w: impl Into<Pixels>) -> Self {
        self.width = Some(w.into());
        self
    }
    /// Applies the predefined width sm sizing preset.
    pub fn width_sm(self) -> Self {
        self.width(px(96.0))
    }
    /// Updates the stored width value and keeps the existing component identity.
    pub fn set_width(&mut self, w: impl Into<Pixels>, cx: &mut Context<Self>) {
        self.width = Some(w.into());
        cx.notify();
    }
    /// Updates the stored width sm value and keeps the existing component identity.
    pub fn set_width_sm(&mut self, cx: &mut Context<Self>) {
        self.set_width(px(96.0), cx);
    }
    /// Sets the text align value used by the component.
    pub fn text_align(mut self, align: gpui::TextAlign) -> Self {
        self.text_align = align;
        self
    }
    /// Handles Enter with a direct mutable borrow of this input.
    /// Use the supplied input directly, or use [Self::on_submit] to access its entity.
    pub fn on_enter(
        mut self,
        f: impl Fn(&mut Self, &str, &mut Window, &mut Context<Self>) + 'static,
    ) -> Self {
        self.on_enter = Some(Self::borrowed_handler(f));
        self
    }

    /// Replaces the Enter handler with a callback borrowing the input directly.
    /// Use [Self::set_on_submit] when the callback needs to read or update the entity.
    pub fn set_on_enter(
        &mut self,
        f: impl Fn(&mut Self, &str, &mut Window, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        self.on_enter = Some(Self::borrowed_handler(f));
        cx.notify();
    }

    fn borrowed_handler(
        f: impl Fn(&mut Self, &str, &mut Window, &mut Context<Self>) + 'static,
    ) -> SubmitHandler {
        Rc::new(move |entity, value, window, cx| {
            entity.update(cx, |input, cx| f(input, value, window, cx));
        })
    }

    /// Handles Enter with the retained entity and a snapshot of the submitted text.
    /// A marked text composition must finish before Enter can submit.
    /// The callback may read or update the entity immediately. It replaces [Self::on_enter].
    pub fn on_submit(
        mut self,
        f: impl Fn(&Entity<Self>, &str, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_enter = Some(Rc::new(f));
        self
    }

    /// Replaces the current Enter handler without recreating the input.
    /// A replacement made during submission takes effect on the next Enter press.
    pub fn set_on_submit(
        &mut self,
        f: impl Fn(&Entity<Self>, &str, &mut Window, &mut App) + 'static,
        cx: &mut Context<Self>,
    ) {
        self.on_enter = Some(Rc::new(f));
        cx.notify();
    }

    /// Registers a callback that runs when change occurs.
    pub fn on_change(mut self, f: impl Fn(&str, &mut Context<Self>) + 'static) -> Self {
        self.on_change = Some(Box::new(f));
        self
    }

    /// Updates the stored on change value and keeps the existing component identity.
    pub fn set_on_change(&mut self, f: impl Fn(&str, &mut Context<Self>) + 'static) {
        self.on_change = Some(Box::new(f));
    }

    /// Clears the current on change state.
    pub fn clear_on_change(&mut self) {
        self.on_change = None;
    }

    /// Registers a callback that runs after the clear affordance clears the value.
    pub fn on_clear(mut self, f: impl Fn(&mut Context<Self>) + 'static) -> Self {
        self.on_clear = Some(Box::new(f));
        self
    }

    /// Updates the stored on clear value and keeps the existing component identity.
    pub fn set_on_clear(&mut self, f: impl Fn(&mut Context<Self>) + 'static) {
        self.on_clear = Some(Box::new(f));
    }

    fn emit_change(&mut self, cx: &mut Context<Self>) {
        if let Some(on_change) = self.on_change.take() {
            let value = self.value.to_string();
            on_change(&value, cx);
            self.on_change = Some(on_change);
        }
    }

    /// Updates the stored placeholder value and keeps the existing component identity.
    pub fn set_placeholder(&mut self, p: impl Into<LocalizedText>, cx: &mut Context<Self>) {
        let p = p.into();
        if self.placeholder == p {
            return;
        }
        self.placeholder = p;
        cx.notify();
    }

    /// Updates the stored disabled value and keeps the existing component identity.
    pub fn set_disabled(&mut self, d: bool, cx: &mut Context<Self>) {
        if self.disabled == d {
            return;
        }
        self.disabled = d;
        self.focus_handle = self.focus_handle.clone().tab_stop(!d);
        cx.notify();
    }

    /// Replaces the value, cancels composition and moves the caret to the end.
    /// The user-edit limit set by [`Self::max_length`] does not apply.
    /// An identical value is a no-op unless marked composition is active.
    pub fn set_value(&mut self, value: impl Into<SharedString>, cx: &mut Context<Self>) {
        let value = value.into();
        if self.value == value && self.marked_range.is_none() {
            return;
        }
        self.wrapped_layout = None;
        self.value = value;
        self.selected_range = self.value.len()..self.value.len();
        self.marked_range = None;
        self.selection_reversed = false;
        cx.notify();
    }

    /// Updates the stored min rows value and keeps the existing component identity.
    pub fn set_min_rows(&mut self, rows: usize, cx: &mut Context<Self>) {
        self.min_rows = rows;
        cx.notify();
    }

    /// Returns the serialized value used by forms, configuration, or persistence.
    pub fn value(&self) -> SharedString {
        self.value.clone()
    }

    /// Performs the selected range operation used by this component.
    pub fn selected_range(&self) -> Range<usize> {
        self.selected_range.clone()
    }
    pub(crate) fn directed_selection(&self) -> Range<usize> {
        if self.selection_reversed {
            self.selected_range.end..self.selected_range.start
        } else {
            self.selected_range.clone()
        }
    }

    // Only the Markdown editor restores the direction of a model-owned selection.
    #[cfg(feature = "markdown")]
    pub(crate) fn set_directed_selection(&mut self, range: Range<usize>, cx: &mut Context<Self>) {
        let reversed = range.start > range.end;
        self.set_selection(range, cx);
        self.selection_reversed = reversed;
    }
    /// Whether an IME marked-text transaction is still in progress.
    pub fn is_composing(&self) -> bool {
        self.marked_range.is_some()
    }

    /// Updates the current caret/selection range and keeps it inside valid UTF-8 boundaries.
    pub fn set_selection(&mut self, range: Range<usize>, cx: &mut Context<Self>) {
        let start = clamp_to_char_boundary(self.value.as_ref(), range.start);
        let end = clamp_to_char_boundary(self.value.as_ref(), range.end);
        self.selected_range = start.min(end)..start.max(end);
        self.selection_reversed = false;
        self.reset_blink(cx);
    }

    /// Performs the insert text operation used by this component.
    pub fn insert_text(&mut self, text: &str, cx: &mut Context<Self>) {
        self.internal_replace(text, cx);
    }

    /// Performs the indent selection operation used by this component.
    pub fn indent_selection(&mut self, indent: &str, cx: &mut Context<Self>) {
        if indent.is_empty() {
            return;
        }
        if self.selected_range.is_empty() {
            self.internal_replace(indent, cx);
            return;
        }
        self.reindent_selected_lines(indent, true, cx);
    }

    /// Performs the outdent selection operation used by this component.
    pub fn outdent_selection(&mut self, indent: &str, cx: &mut Context<Self>) {
        if indent.is_empty() {
            return;
        }
        self.reindent_selected_lines(indent, false, cx);
    }

    /// Registers GPUI key bindings required for keyboard interaction.
    pub fn register_key_bindings(cx: &mut App) {
        cx.bind_keys([
            KeyBinding::new("backspace", Backspace, None),
            KeyBinding::new("delete", Delete, None),
            KeyBinding::new("left", Left, None),
            KeyBinding::new("shift-left", SelectLeft, None),
            KeyBinding::new("right", Right, None),
            KeyBinding::new("shift-right", SelectRight, None),
            KeyBinding::new("home", Home, None),
            KeyBinding::new("shift-home", SelectHome, None),
            KeyBinding::new("end", End, None),
            KeyBinding::new("shift-end", SelectEnd, None),
            KeyBinding::new("cmd-a", SelectAll, None),
            KeyBinding::new("ctrl-a", SelectAll, None),
            KeyBinding::new("cmd-c", Copy, None),
            KeyBinding::new("ctrl-c", Copy, None),
            KeyBinding::new("cmd-v", Paste, None),
            KeyBinding::new("ctrl-v", Paste, None),
            KeyBinding::new("cmd-x", Cut, None),
            KeyBinding::new("ctrl-x", Cut, None),
            KeyBinding::new("enter", Enter, None),
            KeyBinding::new("up", InputUp, None),
            KeyBinding::new("shift-up", SelectUp, None),
            KeyBinding::new("down", InputDown, None),
            KeyBinding::new("shift-down", SelectDown, None),
        ]);
    }

    /// Clears the currently stored state or selection.
    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.value = SharedString::default();
        self.wrapped_layout = None;
        self.selected_range = 0..0;
        self.selection_reversed = false;
        self.marked_range = None;
        self.emit_change(cx);
        if let Some(on_clear) = self.on_clear.take() {
            on_clear(cx);
            self.on_clear = Some(on_clear);
        }
        cx.notify();
    }

    fn cursor_offset(&self) -> usize {
        if self.selection_reversed {
            self.selected_range.start
        } else {
            self.selected_range.end
        }
    }

    fn prev_char(&self, offset: usize) -> usize {
        if offset == 0 {
            return 0;
        }
        let mut p = offset - 1;
        while p > 0 && !self.value.is_char_boundary(p) {
            p -= 1;
        }
        p
    }
    fn next_char(&self, offset: usize) -> usize {
        if offset >= self.value.len() {
            return self.value.len();
        }
        let mut n = offset + 1;
        while n < self.value.len() && !self.value.is_char_boundary(n) {
            n += 1;
        }
        n
    }
    fn move_to(&mut self, offset: usize, cx: &mut Context<Self>) {
        self.selected_range = offset..offset;
        self.reset_blink(cx);
    }
    fn select_to(&mut self, offset: usize, cx: &mut Context<Self>) {
        if self.selection_reversed {
            self.selected_range.start = offset
        } else {
            self.selected_range.end = offset
        }
        if self.selected_range.end < self.selected_range.start {
            self.selection_reversed = !self.selection_reversed;
            self.selected_range = self.selected_range.end..self.selected_range.start;
        }
        self.reset_blink(cx);
    }

    fn backspace(&mut self, _: &Backspace, _: &mut Window, cx: &mut Context<Self>) {
        let range = if self.selected_range.is_empty() {
            let cursor = self.cursor_offset();
            let previous = self.prev_char(cursor);
            if previous == cursor {
                return;
            }
            previous..cursor
        } else {
            self.selected_range.clone()
        };
        self.replace_range(range, "", cx);
    }
    fn delete(&mut self, _: &Delete, _: &mut Window, cx: &mut Context<Self>) {
        let range = if self.selected_range.is_empty() {
            let cursor = self.cursor_offset();
            let next = self.next_char(cursor);
            if next == cursor {
                return;
            }
            cursor..next
        } else {
            self.selected_range.clone()
        };
        self.replace_range(range, "", cx);
    }
    fn left(&mut self, _: &Left, _: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.prev_char(self.cursor_offset()), cx);
    }
    fn select_left(&mut self, _: &SelectLeft, _: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.prev_char(self.cursor_offset()), cx);
    }
    fn right(&mut self, _: &Right, _: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.next_char(self.cursor_offset()), cx);
    }
    fn select_right(&mut self, _: &SelectRight, _: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.next_char(self.cursor_offset()), cx);
    }
    fn home(&mut self, _: &Home, _: &mut Window, cx: &mut Context<Self>) {
        self.move_to(line_start_at(&self.value, self.cursor_offset()), cx);
    }
    fn select_home(&mut self, _: &SelectHome, _: &mut Window, cx: &mut Context<Self>) {
        self.select_to(line_start_at(&self.value, self.cursor_offset()), cx);
    }
    fn end(&mut self, _: &End, _: &mut Window, cx: &mut Context<Self>) {
        self.move_to(line_end_at(&self.value, self.cursor_offset()), cx);
    }
    fn select_end(&mut self, _: &SelectEnd, _: &mut Window, cx: &mut Context<Self>) {
        self.select_to(line_end_at(&self.value, self.cursor_offset()), cx);
    }
    fn select_all(&mut self, _: &SelectAll, _: &mut Window, cx: &mut Context<Self>) {
        self.selected_range = 0..self.value.len();
        self.selection_reversed = false;
        self.reset_blink(cx);
    }

    fn copy(&mut self, _: &Copy, _: &mut Window, cx: &mut Context<Self>) {
        if !self.disabled
            && !self.selected_range.is_empty()
            && (self.input_type != InputType::Password || self.password_visible)
        {
            let selected_text = self.value[self.selected_range.clone()].to_string();
            cx.write_clipboard(
                gpui::ClipboardKind::Standard,
                gpui::ClipboardItem::new_string(selected_text),
            );
        }
    }

    fn paste(&mut self, _: &Paste, _: &mut Window, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        if let Some(clipboard) = cx.read_clipboard(gpui::ClipboardKind::Standard) {
            if let Some(text) = clipboard.text() {
                self.internal_replace(&text, cx);
            }
        }
    }

    fn cut(&mut self, _: &Cut, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        if !self.selected_range.is_empty() {
            self.copy(&Copy, window, cx);
            self.internal_replace("", cx);
        }
    }

    fn enter(owner: &gpui::WeakEntity<Self>, window: &mut Window, cx: &mut App) {
        let Some(input) = owner.upgrade() else { return };
        // End the read before calling the host so a replacement survives this dispatch.
        let state = input.read(cx);
        // Leave Return to the native IME while it owns a marked-text transaction.
        if state.disabled || state.is_composing() {
            return;
        }
        if let Some(submit) = state.on_enter.clone() {
            let value = state.value.clone();
            submit(&input, &value, window, cx);
        } else {
            input.update(cx, |input, cx| input.internal_replace("\n", cx));
        }
    }

    fn up(&mut self, _: &InputUp, _: &mut Window, cx: &mut Context<Self>) {
        self.move_vertical(-1, false, cx);
    }
    fn select_up(&mut self, _: &SelectUp, _: &mut Window, cx: &mut Context<Self>) {
        self.move_vertical(-1, true, cx);
    }
    fn down(&mut self, _: &InputDown, _: &mut Window, cx: &mut Context<Self>) {
        self.move_vertical(1, false, cx);
    }
    fn select_down(&mut self, _: &SelectDown, _: &mut Window, cx: &mut Context<Self>) {
        self.move_vertical(1, true, cx);
    }

    fn toggle_password(&mut self, _: &TogglePassword, _: &mut Window, cx: &mut Context<Self>) {
        self.password_visible = !self.password_visible;
        cx.notify();
    }

    fn move_vertical(&mut self, delta: isize, select: bool, cx: &mut Context<Self>) {
        if self.soft_wrap {
            if let Some(layout) = &self.wrapped_layout {
                let position = layout.position(self.cursor_offset());
                let target = clamp_to_char_boundary(
                    &self.value,
                    layout.index(point(
                        position.x,
                        position.y + layout.line_height * delta as f32,
                    )),
                );
                if select {
                    self.select_to(target, cx);
                } else {
                    self.move_to(target, cx);
                }
                return;
            }
        }
        let offset = self.cursor_offset();
        let start = line_start_at(&self.value, offset);
        let target_start = if delta < 0 {
            line_start_at(&self.value, start.saturating_sub(1))
        } else {
            let Some(newline) = self.value[offset..].find('\n') else {
                return;
            };
            offset + newline + 1
        };
        let target_end = line_end_at(&self.value, target_start);
        let column = (offset - start).min(target_end - target_start);
        let new_offset = clamp_to_char_boundary(&self.value, target_start + column);
        if select {
            self.select_to(new_offset, cx);
        } else {
            self.move_to(new_offset, cx);
        }
    }

    fn index_for_point(&self, pt: Point<Pixels>) -> usize {
        if let Some(layout) = self.wrapped_layout.as_ref().filter(|_| self.soft_wrap) {
            return clamp_to_char_boundary(&self.value, layout.index(pt));
        }
        // Pointer and platform queries must use the same translated origin as paint.
        let lines = &self.last_line_layouts;
        let index = lines
            .partition_point(|line| line.origin.y <= pt.y)
            .saturating_sub(1);
        let Some(line) = lines.get(index) else {
            return self.value.len();
        };
        let display = line.shaped.closest_index_for_x(pt.x - line.origin.x);
        let Some(source) = self.value.get(line.source.clone()) else {
            return self.value.len();
        };
        let offset = if self.last_layout_is_masked {
            source
                .char_indices()
                .nth(display / self.mask_char.len_utf8())
                .map_or(source.len(), |(byte, _)| byte)
        } else {
            clamp_to_char_boundary(source, display)
        };
        line.source.start + offset
    }

    fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.focus(&self.focus_handle, cx);
        if self.soft_wrap && self.wrapped_layout_failed {
            return;
        }
        if self.value.is_empty() {
            self.move_to(0, cx);
            return;
        }
        let idx = self.index_for_point(event.position);
        match event.click_count {
            1 => {
                if event.modifiers.shift {
                    self.select_to(idx, cx);
                } else {
                    self.move_to(idx, cx);
                }
            }
            2 => {
                let range = self.word_range_at(idx);
                self.selected_range = range;
                self.selection_reversed = false;
                self.reset_blink(cx);
            }
            3 => {
                self.selected_range = 0..self.value.len();
                self.selection_reversed = false;
                self.reset_blink(cx);
            }
            _ => {}
        }
    }

    fn word_range_at(&self, idx: usize) -> Range<usize> {
        let text = self.value.as_ref();
        if text.is_empty() {
            return 0..0;
        }
        let idx = idx.min(text.len());
        let mut start = idx;
        while start > 0 {
            let prev = self.prev_char(start);
            let Some(c) = text[prev..start].chars().next() else {
                break;
            };
            if !c.is_alphanumeric() && c != '_' {
                break;
            }
            start = prev;
        }
        let mut end = idx;
        while end < text.len() {
            let next = self.next_char(end);
            let Some(c) = text[end..next].chars().next() else {
                break;
            };
            if !c.is_alphanumeric() && c != '_' {
                break;
            }
            end = next;
        }
        start..end
    }

    fn on_mouse_move(&mut self, event: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        if self.soft_wrap && self.wrapped_layout_failed {
            return;
        }
        if event.pressed_button == Some(MouseButton::Left) {
            let idx = self.index_for_point(event.position);
            self.select_to(idx, cx);
        }
    }

    fn start_blink(&mut self, cx: &mut Context<Self>) {
        self.cursor_visible = true;
        let executor = cx.background_executor().clone();
        self.blink_task = Some(cx.spawn(async move |this, cx| {
            loop {
                executor.timer(std::time::Duration::from_millis(500)).await;
                let res = this.update(cx, |this, cx| {
                    this.cursor_visible = !this.cursor_visible;
                    cx.notify();
                });
                if res.is_err() {
                    break;
                }
            }
        }));
    }

    fn reset_blink(&mut self, cx: &mut Context<Self>) {
        self.cursor_visible = true;
        if self.blink_task.is_none() {
            self.start_blink(cx);
        }
        cx.notify();
    }

    fn internal_replace(&mut self, new_text: &str, cx: &mut Context<Self>) {
        self.replace_range(self.selected_range.clone(), new_text, cx);
    }

    fn replace_range(&mut self, range: Range<usize>, new_text: &str, cx: &mut Context<Self>) {
        if range.is_empty() && new_text.is_empty() {
            return;
        }
        let mut value = self.value.to_string();
        let position = range.start + new_text.len();
        value.replace_range(range, new_text);
        self.apply_value_with_selection(value, position..position, cx);
    }

    fn apply_value_with_selection(
        &mut self,
        next_value: String,
        next_selection: Range<usize>,
        cx: &mut Context<Self>,
    ) {
        if let Some(ref filter) = self.filter {
            if !filter(&next_value) {
                return;
            }
        }
        if let Some(max) = self.max_length {
            if next_value.chars().count() > max {
                return;
            }
        }
        self.wrapped_layout = None;
        self.marked_range = None;
        self.value = SharedString::from(next_value);
        self.selected_range =
            next_selection.start.min(self.value.len())..next_selection.end.min(self.value.len());
        self.selection_reversed = false;
        cx.notify();
        self.emit_change(cx);
        self.reset_blink(cx);
    }

    fn reindent_selected_lines(&mut self, indent: &str, indenting: bool, cx: &mut Context<Self>) {
        let value = self.value.to_string();
        let selection = self.selected_range.clone();
        let line_start = line_start_at(&value, selection.start);
        let line_end = selected_line_end(&value, selection.clone());
        let mut changed = false;
        let mut next = String::with_capacity(value.len() + indent.len() * 4);
        next.push_str(&value[..line_start]);

        let mut selection_start_delta = 0isize;
        let mut selection_end_delta = 0isize;
        let mut cursor = line_start;

        for line in value[line_start..line_end].split_inclusive('\n') {
            let line_abs_start = cursor;
            let (line_body, line_ending) = line
                .strip_suffix('\n')
                .map_or((line, ""), |body| (body, "\n"));
            if indenting {
                next.push_str(indent);
                next.push_str(line_body);
                next.push_str(line_ending);
                changed = true;
                if line_abs_start <= selection.start {
                    selection_start_delta += indent.len() as isize;
                }
                if line_abs_start < selection.end || selection.is_empty() {
                    selection_end_delta += indent.len() as isize;
                }
            } else if let Some(remove_len) = removable_indent_len(line_body, indent) {
                next.push_str(&line_body[remove_len..]);
                next.push_str(line_ending);
                changed = true;
                let removed_before =
                    |offset: usize| remove_len.min(offset.saturating_sub(line_abs_start)) as isize;
                selection_start_delta -= removed_before(selection.start);
                selection_end_delta -= removed_before(selection.end);
            } else {
                next.push_str(line_body);
                next.push_str(line_ending);
            }
            cursor += line.len();
        }

        if !changed {
            return;
        }

        next.push_str(&value[line_end..]);
        let start = apply_signed_delta(selection.start, selection_start_delta);
        let end = apply_signed_delta(selection.end, selection_end_delta).max(start);
        self.apply_value_with_selection(next, start..end, cx);
    }

    fn is_password(&self) -> bool {
        self.input_type == InputType::Password && !self.password_visible
    }

    fn write_disabled_state(node: &mut gpui::accesskit::Node, disabled: bool) {
        if disabled {
            node.set_disabled();
        }
    }

    fn accessible_text_runs(&self) -> Vec<gpui::accesskit::Node> {
        if self.input_type == InputType::Password {
            return Vec::new();
        }
        let make_run = |text: &str, lengths: Vec<u8>, words: Vec<u8>| {
            let mut run = gpui::accesskit::Node::new(gpui::Role::TextRun);
            run.set_value(text.to_owned());
            run.set_character_lengths(lengths);
            run.set_word_starts(words);
            run
        };
        let mut runs = Vec::new();
        let mut lengths = Vec::new();
        let mut words = Vec::new();
        let mut previous_word = false;
        let mut start = 0;
        for (offset, ch) in self.value.char_indices() {
            let word = ch.is_alphanumeric() || ch == '_';
            if word && !previous_word {
                words.push(lengths.len() as u8);
            }
            // Every public UTF-8 caret boundary, including CR|LF, needs its own position.
            let length = ch.len_utf8() as u8;
            lengths.push(length);
            previous_word = word;
            let end = offset + usize::from(length);
            // AccessKit word offsets are u8, so keep chunks within that range.
            if lengths.len() == 255 || self.value.as_bytes()[end - 1] == b'\n' {
                runs.push(make_run(
                    &self.value[start..end],
                    std::mem::take(&mut lengths),
                    std::mem::take(&mut words),
                ));
                start = end;
            }
        }
        if start < self.value.len() || self.value.is_empty() || self.value.ends_with('\n') {
            runs.push(make_run(&self.value[start..], lengths, words));
        }
        runs
    }

    fn accessible_text_selection(
        runs: &[gpui::accesskit::Node],
        selection: Range<usize>,
        node_id: impl Fn(usize) -> gpui::accesskit::NodeId,
    ) -> gpui::accesskit::TextSelection {
        let position = |mut offset: usize| {
            let mut run_index = 0;
            let mut character_index = 0;
            for (index, run) in runs.iter().enumerate() {
                let lengths = run.character_lengths();
                let run_bytes = lengths
                    .iter()
                    .map(|&length| usize::from(length))
                    .sum::<usize>();
                if offset >= run_bytes && index + 1 < runs.len() {
                    offset -= run_bytes;
                    run_index = index + 1;
                    continue;
                }
                let mut boundary = 0;
                for &length in lengths {
                    if boundary == offset {
                        break;
                    }
                    boundary += usize::from(length);
                    character_index += 1;
                }
                break;
            }
            gpui::accesskit::TextPosition {
                node: node_id(run_index),
                character_index,
            }
        };
        gpui::accesskit::TextSelection {
            anchor: position(selection.start),
            focus: position(selection.end),
        }
    }

    /// Performs the prepend operation used by this component.
    pub fn prepend(
        mut self,
        render: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.prepend = Some(Box::new(render));
        self
    }

    /// Sets the prepend text value used by the component.
    pub fn prepend_text(self, text: impl Into<SharedString>) -> Self {
        let text = text.into();
        self.prepend(move |_, _| {
            gpui::div()
                .flex()
                .items_center()
                .px_3()
                .child(text.clone())
                .into_any_element()
        })
    }

    /// Sets the prepend icon rendered by the component.
    pub fn prepend_icon(self, icon: IconName) -> Self {
        self.prepend(move |_, _| {
            gpui::div()
                .flex()
                .items_center()
                .justify_center()
                .px_3()
                .child(Icon::new(icon).size(px(14.0)))
                .into_any_element()
        })
    }

    /// Performs the append operation used by this component.
    pub fn append(
        mut self,
        render: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.append = Some(Box::new(render));
        self
    }

    /// Sets the append text value used by the component.
    pub fn append_text(self, text: impl Into<SharedString>) -> Self {
        let text = text.into();
        self.append(move |_, _| {
            gpui::div()
                .flex()
                .items_center()
                .px_3()
                .child(text.clone())
                .into_any_element()
        })
    }
}

impl Focusable for Input {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl EntityInputHandler for Input {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        _: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let start = self.offset_from_utf16(range_utf16.start);
        let end = self.offset_from_utf16(range_utf16.end);
        if start <= self.value.len() && end <= self.value.len() {
            Some(self.value[start..end].to_string())
        } else {
            None
        }
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.offset_to_utf16(self.selected_range.start)
                ..self.offset_to_utf16(self.selected_range.end),
            reversed: self.selection_reversed,
        })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.marked_range
            .as_ref()
            .map(|r| self.offset_to_utf16(r.start)..self.offset_to_utf16(r.end))
    }

    fn unmark_text(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        if self.marked_range.take().is_some() {
            cx.notify();
            self.emit_change(cx);
        }
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.disabled {
            return;
        }
        let range = normalize_replace_range(
            self.value.as_ref(),
            range_utf16
                .map(|r| self.offset_from_utf16(r.start)..self.offset_from_utf16(r.end))
                .or_else(|| self.marked_range.clone())
                .unwrap_or(self.selected_range.clone()),
        );
        let potential_v = {
            let mut temp = self.value.to_string();
            temp.replace_range(range.clone(), new_text);
            temp
        };
        if let Some(ref filter) = self.filter {
            if !filter(&potential_v) {
                return;
            }
        }
        if let Some(max) = self.max_length {
            if potential_v.chars().count() > max {
                return;
            }
        }
        let mut v = self.value.to_string();
        v.replace_range(range.clone(), new_text);
        self.wrapped_layout = None;
        self.value = SharedString::from(v);
        self.selected_range = range.start + new_text.len()..range.start + new_text.len();
        self.selection_reversed = false;
        self.marked_range = None;
        cx.notify();
        self.emit_change(cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.disabled {
            return;
        }
        let range = normalize_replace_range(
            self.value.as_ref(),
            range_utf16
                .map(|r| self.offset_from_utf16(r.start)..self.offset_from_utf16(r.end))
                .or(self.marked_range.clone())
                .unwrap_or(self.selected_range.clone()),
        );
        let potential_v = {
            let mut temp = self.value.to_string();
            temp.replace_range(range.clone(), new_text);
            temp
        };
        if let Some(ref filter) = self.filter {
            if !filter(&potential_v) {
                return;
            }
        }
        if let Some(max) = self.max_length {
            if potential_v.chars().count() > max {
                return;
            }
        }
        let mut v = self.value.to_string();
        v.replace_range(range.clone(), new_text);
        self.wrapped_layout = None;
        self.value = SharedString::from(v);
        if !new_text.is_empty() {
            self.marked_range = Some(range.start..range.start + new_text.len());
        } else {
            self.marked_range = None;
        }
        self.selection_reversed = false;
        if let Some(sel) = new_selected {
            let start = range.start + utf8_offset_from_utf16(new_text, sel.start);
            let end = range.start + utf8_offset_from_utf16(new_text, sel.end);
            self.selected_range = normalize_replace_range(self.value.as_ref(), start..end);
        } else {
            self.selected_range = range.start + new_text.len()..range.start + new_text.len();
        }
        cx.notify();
        self.emit_change(cx);
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        _: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        if self.soft_wrap && self.wrapped_layout_failed {
            return None;
        }
        if let Some(layout) = self.wrapped_layout.as_ref().filter(|_| self.soft_wrap) {
            return Some(layout.range_bounds(
                self.offset_from_utf16(range_utf16.start)..self.offset_from_utf16(range_utf16.end),
            ));
        }
        let start = self.offset_from_utf16(range_utf16.start);
        let end = self.offset_from_utf16(range_utf16.end).max(start);
        let line = self
            .last_line_layouts
            .iter()
            .find(|line| line.source.start <= start && start <= line.source.end)?;
        let source = self.value.get(line.source.clone())?;
        let x = |byte: usize| {
            let display =
                self.display_offset(byte - line.source.start, source, self.last_layout_is_masked);
            line.origin.x + line.shaped.x_for_index(display)
        };
        Some(Bounds::from_corners(
            point(x(start), line.origin.y),
            point(x(end.min(line.source.end)), line.origin.y + line.height),
        ))
    }

    fn character_index_for_point(
        &mut self,
        pt: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        if self.soft_wrap && self.wrapped_layout_failed {
            return None;
        }
        Some(self.offset_to_utf16(self.index_for_point(pt)))
    }
}

impl Input {
    fn offset_to_utf16(&self, offset: usize) -> usize {
        if self.value.is_empty() {
            return 0;
        }
        self.value[..offset.min(self.value.len())]
            .chars()
            .map(|c| c.len_utf16())
            .sum()
    }
    fn offset_from_utf16(&self, target: usize) -> usize {
        utf8_offset_from_utf16(self.value.as_ref(), target)
    }
    fn text_for_display(&self, cx: &impl liora_core::LocalesContext) -> SharedString {
        if self.value.is_empty() {
            self.placeholder.resolve(cx)
        } else if self.is_password() {
            let masked = self
                .value
                .chars()
                .map(|c| if c == '\n' { '\n' } else { self.mask_char })
                .collect::<String>();
            SharedString::from(masked)
        } else {
            self.value.clone()
        }
    }
    // A mask glyph represents one source scalar even when their byte lengths differ.
    fn display_offset(&self, byte: usize, source: &str, masked: bool) -> usize {
        if masked {
            source[..byte].chars().count() * self.mask_char.len_utf8()
        } else {
            byte
        }
    }
}

fn line_start_at(value: &str, offset: usize) -> usize {
    value[..offset.min(value.len())]
        .rfind('\n')
        .map_or(0, |index| index + 1)
}

fn line_end_at(value: &str, offset: usize) -> usize {
    let end = value[offset..]
        .find('\n')
        .map_or(value.len(), |relative| offset + relative);
    if end < value.len() && value[..end].ends_with('\r') {
        end - 1
    } else {
        end
    }
}

fn selected_line_end(value: &str, selection: Range<usize>) -> usize {
    if value.is_empty() {
        return 0;
    }
    let mut end = selection.end.min(value.len());
    if end > selection.start && end > 0 && value.as_bytes().get(end - 1) == Some(&b'\n') {
        end -= 1;
    }
    value[end..]
        .find('\n')
        .map_or(value.len(), |relative| end + relative + 1)
}

fn removable_indent_len(line: &str, indent: &str) -> Option<usize> {
    if line.starts_with(indent) {
        return Some(indent.len());
    }
    if indent.chars().all(|ch| ch == ' ') {
        let max_spaces = indent.len();
        let spaces = line
            .as_bytes()
            .iter()
            .take_while(|byte| **byte == b' ')
            .take(max_spaces)
            .count();
        if spaces > 0 {
            return Some(spaces);
        }
    }
    if indent == "\t" && line.starts_with('\t') {
        return Some(1);
    }
    None
}

fn apply_signed_delta(value: usize, delta: isize) -> usize {
    if delta.is_negative() {
        value.saturating_sub(delta.unsigned_abs())
    } else {
        value.saturating_add(delta as usize)
    }
}

struct InputElement {
    input: Entity<Input>,
    disabled: bool,
}

// Preserve the exact row geometry for the next pointer, selection and IME query.
struct InputLine {
    shaped: ShapedLine,
    source: Range<usize>,
    origin: Point<Pixels>,
    height: Pixels,
    scroll: Pixels,
}

struct InputPrepaint {
    lines: Vec<InputLine>,
    cursor: Option<gpui::PaintQuad>,
    selection: Vec<gpui::PaintQuad>,
    is_masked: bool,
}

impl Element for InputElement {
    type RequestLayoutState = ();
    type PrepaintState = InputPrepaint;
    fn id(&self) -> Option<ElementId> {
        None
    }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }
    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let input = self.input.read(cx);
        let line_count = input
            .text_for_display(cx)
            .split('\n')
            .count()
            .max(input.min_rows) as f32;
        let mut style = Style::default();
        style.size.width = gpui::relative(1.).into();
        style.size.height = (window.line_height() * line_count).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> InputPrepaint {
        let input = self.input.read(cx);
        let mut style = window.text_style();
        let ui_weight = ui_font_weight(cx);
        if let Some(family) = ui_font_family(cx) {
            style.font_family = family;
        }
        if let Some(weight) = ui_weight {
            style.font_weight = weight;
        }
        let theme = &cx.global::<Config>().theme;
        let text_c = if self.disabled {
            theme.neutral.text_disabled
        } else {
            theme.neutral.text_1
        };
        let font_size = style.font_size.to_pixels(window.rem_size());
        let line_height = window.line_height();
        let cursor_offset = input.cursor_offset();
        let text = input.text_for_display(cx);
        let is_masked = input.is_password();
        let mut lines = Vec::new();
        let mut cursor_quad = None;
        let mut selection_quads = Vec::new();
        let mut original_byte_offset = 0;
        let mut originals = input.value.split('\n');
        let caret_width = px(2.);
        let available = (bounds.size.width - caret_width).max(px(0.));
        for (i, line_text) in text.split('\n').enumerate() {
            let original = originals.next().unwrap_or("");
            let source = original_byte_offset..original_byte_offset + original.len();
            let color = if input.value.is_empty() {
                theme.neutral.placeholder
            } else {
                text_c
            };
            let display = if line_text.len() == text.len() {
                text.clone()
            } else {
                SharedString::from(line_text.to_owned())
            };
            let run = TextRun {
                len: display.len(),
                font: style.font(),
                color,
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            let shaped = window
                .text_system()
                .shape_line(display, font_size, &[run], None);

            let x_for = |offset: usize| {
                shaped.x_for_index(input.display_offset(offset - source.start, original, is_masked))
            };
            let caret = (source.start <= cursor_offset && cursor_offset <= source.end)
                .then(|| x_for(cursor_offset));
            // Only overflowing rows scroll. Clamp the previous offset on resize or deletion,
            // and reveal the active selection edge even while the blinking caret is hidden.
            let spare = (available - shaped.width).max(px(0.));
            let aligned = match input.text_align {
                gpui::TextAlign::Left => px(0.),
                gpui::TextAlign::Center => spare / 2.,
                gpui::TextAlign::Right => spare,
            };
            let overflow = (shaped.width - available).max(px(0.));
            let mut scroll = input
                .last_line_layouts
                .get(i)
                .map_or(px(0.), |line| line.scroll)
                .min(overflow);
            if let Some(x) = caret {
                scroll = scroll.min(x).max(x - available);
            }
            let origin = point(
                bounds.left() + (aligned - scroll),
                bounds.top() + line_height * i as f32,
            );
            let start = input.selected_range.start.max(source.start);
            let end = input.selected_range.end.min(source.end);
            if start < end {
                let left = x_for(start);
                let right = x_for(end);
                selection_quads.push(fill(
                    Bounds::new(
                        point(origin.x + left.min(right), origin.y),
                        size((right - left).abs(), line_height),
                    ),
                    theme.primary.base.opacity(0.3),
                ));
            }
            if let Some(x) = caret
                && input.selected_range.is_empty()
                && input.cursor_visible
            {
                let height = (font_size + px(6.)).min(line_height);
                let top = origin.y + (line_height - height) / 2.;
                cursor_quad = Some(fill(
                    Bounds::new(point(origin.x + x, top), size(caret_width, height)),
                    theme.primary.base,
                ));
            }
            original_byte_offset = source.end + 1;
            lines.push(InputLine {
                shaped,
                source,
                origin,
                height: line_height,
                scroll,
            });
        }
        InputPrepaint {
            lines,
            cursor: cursor_quad,
            selection: selection_quads,
            is_masked,
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        prepaint: &mut InputPrepaint,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus_handle = self.input.read(cx).focus_handle.clone();
        window.handle_input(
            &focus_handle,
            ElementInputHandler::new(bounds, self.input.clone()),
            cx,
        );
        // Clip to the editable viewport, excluding affixes and the clear button.
        window.with_content_mask(Some(gpui::ContentMask { bounds }), |window| {
            for selection in prepaint.selection.drain(..) {
                window.paint_quad(selection);
            }
            for line in &prepaint.lines {
                let _ = line.shaped.paint(
                    line.origin,
                    line.height,
                    gpui::TextAlign::Left,
                    None,
                    window,
                    cx,
                );
            }
            if focus_handle.is_focused(window)
                && let Some(cursor) = prepaint.cursor.take()
            {
                window.paint_quad(cursor);
            }
        });
        // Move the shaped rows instead of cloning them and rebuilding the display string.
        self.input.update(cx, |input, _| {
            input.last_line_layouts = std::mem::take(&mut prepaint.lines);
            input.last_bounds = Some(bounds);
            input.last_layout_is_masked = prepaint.is_masked;
        });
    }
}

impl Render for Input {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focused = self.focus_handle(cx).is_focused(window);
        if focused && self.blink_task.is_none() {
            self.start_blink(cx);
        } else if !focused && self.blink_task.is_some() {
            self.blink_task = None;
        }

        let theme = cx.global::<Config>().theme.clone();
        let icon_sz = 16.0;
        let (bg, border_c) = if self.disabled {
            (theme.neutral.hover, theme.neutral.border)
        } else if focused {
            (theme.neutral.card, theme.primary.base)
        } else {
            (theme.neutral.card, theme.neutral.border)
        };
        let fh = self.focus_handle(cx);
        let line_height = window.line_height();
        let id = self
            .id
            .clone()
            .map(ElementId::from)
            .unwrap_or_else(|| ("liora-input", cx.entity().entity_id()).into());
        let placeholder = self.placeholder.resolve(cx);
        let name = self
            .aria_label
            .as_ref()
            .map(|label| label.resolve(cx))
            .unwrap_or_else(|| placeholder.clone());
        let role = if self.input_type == InputType::Password {
            gpui::Role::PasswordInput
        } else if self.min_rows > 1 || self.soft_wrap {
            gpui::Role::MultilineTextInput
        } else {
            gpui::Role::TextInput
        };
        let disabled = self.disabled;
        let text_runs = if window.is_a11y_active() {
            self.accessible_text_runs()
        } else {
            Vec::new()
        };
        let run_count = text_runs.len();
        let selection = self.directed_selection();

        let mut row = gpui::div()
            .id(id)
            .role(role)
            .aria_label(name)
            .aria_placeholder(placeholder)
            .when(self.input_type != InputType::Password, |row| {
                row.aria_value(self.value.clone())
            })
            .when(disabled || !text_runs.is_empty(), |row| {
                row.a11y_synthetic_children(move |builder| {
                    Self::write_disabled_state(builder.parent_node(), disabled);
                    if !text_runs.is_empty() {
                        let selection =
                            Self::accessible_text_selection(&text_runs, selection, |index| {
                                builder.synthetic_node_id(index as u64)
                            });
                        builder.parent_node().set_text_selection(selection);
                    }
                    let mut previous = None;
                    for (index, mut run) in text_runs.into_iter().enumerate() {
                        let id = builder.synthetic_node_id(index as u64);
                        if let Some(previous) = previous {
                            run.set_previous_on_line(previous);
                        }
                        previous = if run.value().is_some_and(|value| value.ends_with('\n')) {
                            None
                        } else {
                            let next = builder.synthetic_node_id(index as u64 + 1);
                            if index + 1 < run_count {
                                run.set_next_on_line(next);
                            }
                            Some(id)
                        };
                        builder.push_child(id, run);
                    }
                })
            })
            .flex()
            .flex_row()
            .when(self.soft_wrap, |row| row.w_full().min_w_0())
            .when_some(self.width, |s, w| s.w(w))
            .when_some(self.height, |s, h| s.h(h))
            .when(self.height.is_none(), |s| {
                if self.min_rows > 1 {
                    s.h_auto()
                        .min_h(line_height * self.min_rows as f32 + px(16.0))
                } else {
                    s.min_h(px(34.0))
                }
            })
            .rounded(px(theme.radius.md))
            .bg(bg)
            .border_1()
            .border_color(border_c)
            .text_size(px(theme.font_size.md))
            .text_color(if self.disabled {
                theme.neutral.text_disabled
            } else {
                theme.neutral.text_1
            })
            .overflow_hidden();

        if self.min_rows > 1 {
            row = row.items_start();
        } else {
            row = row.items_center();
        }

        if !self.disabled {
            row = row.track_focus(&fh).cursor_text();
        } else {
            row = row.cursor_not_allowed();
        }

        if !self.disabled {
            row = row
                .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
                .on_mouse_move(cx.listener(Self::on_mouse_move))
                .on_action(cx.listener(Self::backspace))
                .on_action(cx.listener(Self::delete))
                .on_action(cx.listener(Self::left))
                .on_action(cx.listener(Self::select_left))
                .on_action(cx.listener(Self::right))
                .on_action(cx.listener(Self::select_right))
                .on_action(cx.listener(Self::home))
                .on_action(cx.listener(Self::select_home))
                .on_action(cx.listener(Self::end))
                .on_action(cx.listener(Self::select_end))
                .on_action(cx.listener(Self::select_all))
                .on_action(cx.listener(Self::copy))
                .on_action(cx.listener(Self::paste))
                .on_action(cx.listener(Self::cut))
                .on_action({
                    let owner = cx.weak_entity();
                    move |_: &Enter, window, cx| Self::enter(&owner, window, cx)
                })
                .on_action(cx.listener(Self::up))
                .on_action(cx.listener(Self::select_up))
                .on_action(cx.listener(Self::down))
                .on_action(cx.listener(Self::select_down));
        }

        if let Some(ref p_render) = self.prepend {
            row = row.child(
                gpui::div()
                    .flex_none()
                    .h_full()
                    .bg(theme.neutral.hover)
                    .border_r_1()
                    .border_color(theme.neutral.border)
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(theme.neutral.text_3)
                    .child(p_render(window, cx)),
            );
        }

        let mut inner = gpui::div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_row()
            .gap_2()
            .px(px(12.0));
        if self.min_rows > 1 {
            inner = inner.items_start().py_2();
        } else {
            inner = inner.items_center();
        }

        if let Some(icon) = self.icon_prefix {
            inner = inner.child(Icon::new(icon).size(px(icon_sz)).color(theme.neutral.icon));
        }

        inner = inner.child(if self.soft_wrap && !self.is_password() {
            wrapped::WrappedInputElement::new(cx.entity()).into_any_element()
        } else {
            InputElement {
                input: cx.entity().clone(),
                disabled: self.disabled,
            }
            .into_any_element()
        });

        if self.clearable && !self.value.is_empty() && !self.disabled {
            inner = inner.child(
                gpui::div()
                    .flex_none()
                    .cursor_pointer()
                    .hover(|s| s.cursor_pointer())
                    .child(
                        Icon::new(IconName::X)
                            .size(px(14.0))
                            .color(theme.neutral.icon),
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(
                            move |this: &mut Self,
                                  _: &MouseDownEvent,
                                  _: &mut Window,
                                  cx: &mut Context<Self>| {
                                this.clear(cx);
                                cx.stop_propagation();
                            },
                        ),
                    ),
            );
        }

        if self.input_type == InputType::Password && !self.disabled {
            let visible = self.password_visible;
            inner = inner.child(
                gpui::div()
                    .cursor_pointer()
                    .flex_none()
                    .child(
                        Icon::new(if visible {
                            IconName::EyeOff
                        } else {
                            IconName::Eye
                        })
                        .size(px(14.0))
                        .color(theme.neutral.icon),
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(
                            move |this: &mut Self,
                                  _: &MouseDownEvent,
                                  window: &mut Window,
                                  cx: &mut Context<Self>| {
                                this.toggle_password(&TogglePassword, window, cx);
                            },
                        ),
                    ),
            );
        }

        if let Some(icon) = self.icon_suffix {
            inner = inner.child(Icon::new(icon).size(px(icon_sz)).color(theme.neutral.icon));
        }

        row = row.child(inner);

        if let Some(ref a_render) = self.append {
            row = row.child(
                gpui::div()
                    .flex_none()
                    .h_full()
                    .bg(theme.neutral.hover)
                    .border_l_1()
                    .border_color(theme.neutral.border)
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(theme.neutral.text_3)
                    .child(a_render(window, cx)),
            );
        }

        row
    }
}

#[cfg(test)]
mod accessibility_tests;

#[cfg(test)]
mod width_tests {

    #[test]
    fn removable_indent_supports_partial_soft_tabs() {
        assert_eq!(
            super::removable_indent_len("    let x = 1;", "    "),
            Some(4)
        );
        assert_eq!(super::removable_indent_len("  let x = 1;", "    "), Some(2));
        assert_eq!(super::removable_indent_len("\tlet x = 1;", "\t"), Some(1));
        assert_eq!(super::removable_indent_len("let x = 1;", "    "), None);
    }
}

#[cfg(test)]
mod tests {
    use super::{Input, SelectHome};
    use gpui::{
        AppContext, Element, EntityInputHandler, IntoElement, Render, TestAppContext,
        accesskit::Node,
    };

    // Use dispatched pointer and keyboard events so the assertions cover the rendered field.
    #[test]
    fn unwrapped_password_maps_mask_glyphs_to_source_offsets_after_scrolling() {
        use gpui::{Focusable, TextAlign, VisualTestContext, px};

        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let handle = app.add_window(|_, cx| {
            Input::new("猫😀abc", cx)
                .width(px(160.))
                .password()
                .clearable(true)
                .text_align(TextAlign::Right)
        });
        let input = app.update(|cx| handle.entity(cx).unwrap());
        let mut view = VisualTestContext::from_window(handle.into(), &app);
        view.update(|window, cx| {
            window.focus(&input.focus_handle(cx), cx);
            for text in ["猫😀abc".repeat(40), "猫😀abc".to_owned()] {
                input.update(cx, |state, cx| state.set_value(text.clone(), cx));
                window.draw(cx);
                input.update(cx, |state, cx| {
                    let bounds = state.last_bounds.unwrap();
                    let row = &state.last_line_layouts[0];
                    assert_eq!(row.shaped.text.as_ref(), "•".repeat(text.chars().count()));
                    assert_eq!(row.scroll > px(0.), text.len() > 20);
                    // The last five visible scalars include a surrogate pair and a three-byte CJK glyph.
                    let base = text.encode_utf16().count() - 6;
                    for offset in [0, 1, 3, 4, 5, 6] {
                        let index = base + offset;
                        let anchor = state
                            .bounds_for_range(index..index, bounds, window, cx)
                            .unwrap();
                        assert!(anchor.left() >= bounds.left() && anchor.right() <= bounds.right());
                        assert_eq!(
                            state.character_index_for_point(anchor.origin, window, cx),
                            Some(index)
                        );
                    }
                });
            }
        });
        app.quit();
    }

    #[test]
    fn unwrapped_input_aligns_hits_and_keeps_long_caret_inside_the_viewport() {
        use gpui::{Focusable, Modifiers, TextAlign, VisualTestContext, point, px};

        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        for align in [TextAlign::Left, TextAlign::Center, TextAlign::Right] {
            let handle =
                app.add_window(|_, cx| Input::new("猫abc", cx).width(px(150.)).text_align(align));
            let input = app.update(|cx| handle.entity(cx).unwrap());
            let mut view = VisualTestContext::from_window(handle.into(), &app);
            let point_in_text = view.update(|window, cx| {
                window.focus(&input.focus_handle(cx), cx);
                window.draw(cx);
                let state = input.read(cx);
                let bounds = state.last_bounds.unwrap();
                let row = &state.last_line_layouts[0];
                let line = &row.shaped;
                let spare = bounds.size.width - px(2.) - line.width();
                let offset = match align {
                    TextAlign::Left => px(0.),
                    TextAlign::Center => spare / 2.,
                    TextAlign::Right => spare,
                };
                point(
                    bounds.left() + offset + line.x_for_index("猫".len()),
                    row.origin.y + px(5.),
                )
            });
            view.simulate_click(point_in_text, Modifiers::none());
            view.update(|window, cx| {
                assert_eq!(input.read(cx).cursor_offset(), "猫".len(), "{align:?}");
                input.update(cx, |input, cx| input.set_value("猫😀abcdef".repeat(80), cx));
                window.draw(cx);
            });
            for key in ["home", "end", "shift-home"] {
                view.simulate_keystrokes(key);
                view.update(|window, cx| {
                    window.draw(cx);
                    input.update(cx, |input, cx| {
                        let bounds = input.last_bounds.unwrap();
                        let caret = input.offset_to_utf16(input.cursor_offset());
                        let anchor = input
                            .bounds_for_range(caret..caret, bounds, window, cx)
                            .unwrap();
                        assert!(anchor.left() >= bounds.left(), "{key}");
                        assert!(anchor.right() <= bounds.right() - px(2.), "{key}");
                        assert_eq!(
                            input.character_index_for_point(anchor.origin, window, cx),
                            Some(caret),
                            "{key}"
                        );
                    });
                });
            }
        }
        app.quit();
    }

    #[test]
    fn replacement_ranges_handle_empty_oversized_reversed_and_mid_scalar_offsets() {
        for (text, range, expected, replacement) in [
            ("", 0..26, 0..0, "X"),
            ("abc", 1..99, 1..3, "aX"),
            ("éx", 1..99, 0..3, "X"),
            ("abc", super::Range { start: 3, end: 1 }, 1..3, "aX"),
        ] {
            let normalized = super::normalize_replace_range(text, range);
            assert_eq!(normalized, expected);
            let mut edited = text.to_owned();
            edited.replace_range(normalized, "X");
            assert_eq!(edited, replacement);
        }
    }

    #[test]
    fn retained_password_mode_preserves_selection_and_reuses_password_policy() {
        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let input = app.new(|cx| Input::new("1234", cx));
        app.add_empty_window().update(|window, cx| {
            input.update(cx, |input, cx| {
                input.set_selection(1..3, cx);
                for password in [true, true, false, false, true] {
                    if password {
                        input.set_password_mode(true, cx);
                        input.toggle_password(&super::TogglePassword, window, cx);
                        assert!(input.password_visible);
                    }
                    input.set_password_mode(password, cx);
                    assert!(!input.password_visible);
                    cx.write_clipboard(
                        gpui::ClipboardKind::Standard,
                        gpui::ClipboardItem::new_string("sentinel".into()),
                    );
                    input.copy(&super::Copy, window, cx);
                    assert_eq!(
                        cx.read_clipboard(gpui::ClipboardKind::Standard)
                            .and_then(|item| item.text())
                            .as_deref(),
                        Some(if password { "sentinel" } else { "23" })
                    );
                    assert_eq!(input.value().as_ref(), "1234");
                    assert_eq!(input.selected_range(), 1..3);
                    assert_eq!(input.accessible_text_runs().is_empty(), password);
                    let element = input.render(window, cx).into_element();
                    assert_eq!(
                        element.a11y_role(),
                        Some(if password {
                            gpui::Role::PasswordInput
                        } else {
                            gpui::Role::TextInput
                        })
                    );
                    let Some(role) = element.a11y_role() else {
                        assert!(element.a11y_role().is_some(), "input role is missing");
                        return;
                    };
                    let mut node = Node::new(role);
                    element.write_a11y_info(&mut node);
                    assert_eq!(node.value(), if password { None } else { Some("1234") });
                }
            });
        });
        app.quit();
    }

    #[test]
    fn native_text_run_exposes_empty_unicode_and_edited_text_without_placeholder() {
        let mut app = TestAppContext::single();
        let input = app.new(|cx| Input::new("", cx).placeholder("Search docs"));
        input.update(&mut app, |input, cx| {
            for value in ["", "猫😀e\u{301}", "first\nsecond", "edited", ""] {
                input.set_value(value, cx);
                let runs = input.accessible_text_runs();
                let Some(run) = runs.first() else {
                    assert!(
                        !runs.is_empty(),
                        "plain input needs a text run even when empty"
                    );
                    return;
                };
                assert_eq!(run.role(), gpui::Role::TextRun);
                assert_eq!(
                    runs.iter()
                        .map(|run| {
                            let value = run.value();
                            assert!(value.is_some(), "text run value is missing");
                            value.unwrap_or_default()
                        })
                        .collect::<String>(),
                    value
                );
                assert_eq!(
                    runs.iter()
                        .flat_map(|run| run.character_lengths().iter().copied())
                        .collect::<Vec<_>>(),
                    value
                        .chars()
                        .map(|ch| ch.len_utf8() as u8)
                        .collect::<Vec<_>>()
                );
                assert_eq!(
                    runs.iter()
                        .flat_map(|run| run.character_lengths().iter())
                        .map(|length| usize::from(*length))
                        .sum::<usize>(),
                    value.len()
                );
            }
            input.set_disabled(true, cx);
            assert_eq!(input.accessible_text_runs()[0].value(), Some(""));
        });
        app.quit();
    }

    #[test]
    fn native_text_runs_preserve_hard_lines_words_and_crlf_characters() {
        let mut app = TestAppContext::single();
        let input = app.new(|cx| Input::new("first second\r\n猫😀\n", cx));
        input.update(&mut app, |input, _| {
            let runs = input.accessible_text_runs();
            assert_eq!(
                runs.iter()
                    .map(|run| {
                        let value = run.value();
                        assert!(value.is_some(), "text run value is missing");
                        value.unwrap_or_default()
                    })
                    .collect::<Vec<_>>(),
                ["first second\r\n", "猫😀\n", ""]
            );
            assert_eq!(
                runs[0].character_lengths(),
                [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1]
            );
            assert_eq!(runs[0].word_starts(), [0, 6]);
            assert_eq!(runs[1].character_lengths(), [3, 4, 1]);
            assert_eq!(runs[1].word_starts(), [0]);
        });
        app.quit();
    }

    #[test]
    fn native_text_runs_keep_long_word_boundaries_within_u8_offsets() {
        let mut app = TestAppContext::single();
        let value = format!("{} second", "a".repeat(255));
        let input = app.new(|cx| Input::new(value.clone(), cx));
        input.update(&mut app, |input, _| {
            let runs = input.accessible_text_runs();
            assert_eq!(runs.len(), 2);
            assert_eq!(runs[0].character_lengths().len(), 255);
            assert_eq!(runs[0].word_starts(), [0]);
            assert_eq!(runs[1].word_starts(), [1]);
            assert_eq!(
                runs.iter()
                    .map(|run| {
                        let value = run.value();
                        assert!(value.is_some(), "text run value is missing");
                        value.unwrap_or_default()
                    })
                    .collect::<String>(),
                value
            );
        });
        app.quit();
    }

    #[test]
    fn native_password_has_no_accessible_text_run_even_when_revealed() {
        let mut app = TestAppContext::single();
        let input = app.new(|cx| Input::new("secret猫", cx).password());
        input.update(&mut app, |input, _| {
            for revealed in [false, true] {
                input.password_visible = revealed;
                assert!(input.accessible_text_runs().is_empty());
            }
        });
        app.quit();
    }

    #[test]
    fn native_root_has_stable_distinct_and_explicit_identity() {
        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let first = app.new(|cx| Input::new("", cx));
        let second = app.new(|cx| Input::new("", cx));
        let explicit = app.new(|cx| Input::new("", cx).id("search-input"));
        app.add_empty_window().update(|window, cx| {
            let first_id =
                first.update(cx, |input, cx| input.render(window, cx).into_element().id());
            let second_id =
                second.update(cx, |input, cx| input.render(window, cx).into_element().id());
            assert!(first_id.is_some());
            assert_ne!(first_id, second_id);
            first.update(cx, |input, cx| {
                input.set_value("changed", cx);
                assert_eq!(input.render(window, cx).into_element().id(), first_id);
            });
            explicit.update(cx, |input, cx| {
                assert_eq!(
                    input.render(window, cx).into_element().id(),
                    Some("search-input".into())
                );
            });
        });
        app.quit();
    }

    #[test]
    fn native_root_exposes_text_role_name_value_and_placeholder() {
        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let input = app.new(|cx| Input::new("", cx).placeholder("Search docs"));
        app.add_empty_window().update(|window, cx| {
            input.update(cx, |input, cx| {
                for value in ["", "猫😀é", ""] {
                    input.set_value(value, cx);
                    let element = input.render(window, cx).into_element();
                    assert_eq!(element.a11y_role(), Some(gpui::Role::TextInput));
                    let Some(role) = element.a11y_role() else {
                        assert!(element.a11y_role().is_some(), "input role is missing");
                        return;
                    };
                    let mut node = Node::new(role);
                    element.write_a11y_info(&mut node);
                    assert_eq!(node.label(), Some("Search docs"));
                    assert_eq!(node.placeholder(), Some("Search docs"));
                    assert_eq!(node.value(), Some(value));
                    assert!(node.supports_action(gpui::AccessibleAction::Focus));
                }
                input.min_rows = 2;
                assert_eq!(
                    input.render(window, cx).into_element().a11y_role(),
                    Some(gpui::Role::MultilineTextInput)
                );
                input.min_rows = 1;
                input.soft_wrap = true;
                assert_eq!(
                    input.render(window, cx).into_element().a11y_role(),
                    Some(gpui::Role::MultilineTextInput)
                );
            });
        });
        app.quit();
    }

    #[test]
    fn native_password_root_never_exposes_cleartext_even_when_revealed() {
        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let input = app.new(|cx| {
            Input::new("secret猫", cx)
                .password()
                .placeholder("Password")
        });
        app.add_empty_window().update(|window, cx| {
            input.update(cx, |input, cx| {
                for visible in [false, true] {
                    input.password_visible = visible;
                    let element = input.render(window, cx).into_element();
                    assert_eq!(element.a11y_role(), Some(gpui::Role::PasswordInput));
                    let Some(role) = element.a11y_role() else {
                        assert!(element.a11y_role().is_some(), "input role is missing");
                        return;
                    };
                    let mut node = Node::new(role);
                    element.write_a11y_info(&mut node);
                    assert_eq!(node.value(), None);
                    assert_eq!(node.label(), Some("Password"));
                    assert_eq!(node.placeholder(), Some("Password"));
                }
            });
        });
        app.quit();
    }

    #[test]
    fn native_root_keeps_explicit_name_separate_from_placeholder() {
        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let input = app.new(|cx| {
            Input::new("query", cx)
                .placeholder("Type here")
                .aria_label("Search docs")
        });
        app.add_empty_window().update(|window, cx| {
            input.update(cx, |input, cx| {
                let element = input.render(window, cx).into_element();
                let Some(role) = element.a11y_role() else {
                    assert!(element.a11y_role().is_some(), "input role is missing");
                    return;
                };
                let mut node = Node::new(role);
                element.write_a11y_info(&mut node);
                assert_eq!(node.label(), Some("Search docs"));
                assert_eq!(node.placeholder(), Some("Type here"));
                assert_eq!(node.value(), Some("query"));
            });
        });
        app.quit();
    }

    #[test]
    fn native_disabled_root_has_no_focus_action_and_preserves_value() {
        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let input = app.new(|cx| Input::new("retained", cx).disabled(true));
        app.add_empty_window().update(|window, cx| {
            input.update(cx, |input, cx| {
                let initial = input.render(window, cx).into_element().id();
                for disabled in [true, false, true] {
                    input.set_disabled(disabled, cx);
                    let element = input.render(window, cx).into_element();
                    let Some(role) = element.a11y_role() else {
                        assert!(element.a11y_role().is_some(), "input role is missing");
                        return;
                    };
                    let mut node = Node::new(role);
                    element.write_a11y_info(&mut node);
                    // The synthetic-child hook writes this flag after prepaint.
                    Input::write_disabled_state(&mut node, disabled);
                    assert_eq!(node.is_disabled(), disabled);
                    assert_eq!(
                        node.supports_action(gpui::AccessibleAction::Focus),
                        !disabled
                    );
                    assert_eq!(node.value(), Some("retained"));
                    assert_eq!(element.id(), initial);
                }
            });
        });
        app.quit();
    }

    #[test]
    fn native_root_preserves_input_focus_typing_and_disabled_tab_order() {
        use gpui::{Context, Entity, Focusable, ParentElement, Styled, VisualTestContext};
        struct Surface([Entity<Input>; 3]);
        impl Render for Surface {
            fn render(&mut self, _: &mut gpui::Window, _: &mut Context<Self>) -> impl IntoElement {
                crate::AppWindowFrame::new(
                    "Input focus",
                    gpui::div()
                        .flex()
                        .flex_col()
                        .children(self.0.iter().cloned()),
                )
            }
        }
        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let first = app.new(|cx| Input::new("", cx));
        let disabled = app.new(|cx| Input::new("unchanged", cx).disabled(true));
        let last = app.new(|cx| Input::new("", cx));
        let handle =
            app.add_window(|_, _| Surface([first.clone(), disabled.clone(), last.clone()]));
        let mut window = VisualTestContext::from_window(handle.into(), &mut app);
        window.update(|window, cx| {
            window.focus(&first.focus_handle(cx), cx);
            window.draw(cx);
        });
        window.simulate_input("猫");
        window.simulate_keystrokes("tab");
        window.update(|window, cx| {
            assert!(last.focus_handle(cx).is_focused(window));
            assert_eq!(first.read(cx).value().as_ref(), "猫");
            assert_eq!(disabled.read(cx).value().as_ref(), "unchanged");
        });
        window.simulate_keystrokes("shift-tab");
        window.update(|window, cx| {
            assert!(first.focus_handle(cx).is_focused(window));
        });
        app.quit();
    }

    struct Surface(gpui::Entity<Input>);
    impl Render for Surface {
        fn render(
            &mut self,
            _: &mut gpui::Window,
            _: &mut gpui::Context<Self>,
        ) -> impl IntoElement {
            use gpui::ParentElement;
            crate::AppWindowFrame::new("Input", gpui::div().child(self.0.clone()))
        }
    }

    #[test]
    fn vertical_selection_keeps_crlf_intact_on_shorter_lines() {
        use gpui::{Focusable, VisualTestContext};
        let replace = |initial: &str, keys: &str| {
            let mut app = TestAppContext::single();
            app.update(crate::init_liora);
            let input = app.new(|cx| Input::new(initial, cx).min_rows(3));
            let handle = app.add_window(|_, _| Surface(input.clone()));
            let mut window = VisualTestContext::from_window(handle.into(), &app);
            window.update(|window, cx| {
                window.focus(&input.focus_handle(cx), cx);
                window.draw(cx);
            });
            window.simulate_keystrokes(keys);
            window.simulate_input("X");
            let value = input.read_with(&app, |input, _| input.value());
            app.quit();
            value
        };
        let down = replace("long\r\na\r\nz", "end shift-down");
        let up = replace("a\r\nlong", "down end shift-up");
        assert_eq!((down.as_ref(), up.as_ref()), ("longX\r\nz", "aX"));
    }

    #[test]
    fn dispatched_filtered_deletion_preserves_selection_and_emits_only_accepted_changes() {
        use gpui::{Focusable, VisualTestContext};
        use std::{cell::Cell, rc::Rc};
        for (initial, deletion, selection, expected) in [
            ("abcd", "end backspace", "shift-home", "X"),
            ("abcd", "home delete", "right shift-end", "aX"),
            ("猫🙂ab", "end backspace", "shift-home", "X"),
            ("猫🙂ab", "home delete", "right shift-end", "猫X"),
            ("abcd", "end shift-left backspace", "shift-home", "X"),
            ("abcd", "home shift-right delete", "shift-end", "X"),
            ("", "backspace", "home", "X"),
            ("ab", "end delete", "shift-home", "X"),
        ] {
            let mut app = TestAppContext::single();
            app.update(crate::init_liora);
            let changes = Rc::new(Cell::new(0));
            let input = app.new(|cx| {
                let changes = changes.clone();
                Input::new(initial, cx)
                    .filter(|value| value.chars().count() != 3)
                    .on_change(move |_, _| changes.set(changes.get() + 1))
            });
            let handle = app.add_window(|_, _| Surface(input.clone()));
            let mut window = VisualTestContext::from_window(handle.into(), &app);
            window.update(|window, cx| {
                window.focus(&input.focus_handle(cx), cx);
                window.draw(cx);
            });
            window.simulate_keystrokes(deletion);
            assert_eq!(
                input.read_with(&app, |input, _| input.value()).as_ref(),
                initial
            );
            assert_eq!(changes.get(), 0);
            window.simulate_keystrokes(selection);
            window.simulate_input("X");
            let actual = input.read_with(&app, |input, _| input.value());
            app.quit();
            assert_eq!(actual.as_ref(), expected, "{initial:?} after {deletion}");
            assert_eq!(changes.get(), 1);
        }
    }

    #[test]
    fn disabled_rejects_user_edits_but_allows_programmatic_updates() {
        let mut app = TestAppContext::single();
        let input = app.new(|cx| Input::new("1234", cx).disabled(true));
        app.add_empty_window().update(|window, cx| {
            input.update(cx, |input, cx| {
                input.set_selection(1..3, cx);
                cx.write_clipboard(
                    gpui::ClipboardKind::Standard,
                    gpui::ClipboardItem::new_string("sentinel".into()),
                );
                input.copy(&super::Copy, window, cx);
                input.cut(&super::Cut, window, cx);
                input.paste(&super::Paste, window, cx);
                input.replace_text_in_range(Some(0..4), "9", window, cx);
                input.replace_and_mark_text_in_range(Some(0..4), "候補", Some(0..1), window, cx);
                assert_eq!(input.value().as_ref(), "1234");
                assert_eq!(input.selected_range(), 1..3);
                assert!(!input.is_composing());
                assert_eq!(
                    cx.read_clipboard(gpui::ClipboardKind::Standard)
                        .and_then(|item| item.text())
                        .as_deref(),
                    Some("sentinel")
                );
                input.set_value("host update", cx);
                assert_eq!(input.value().as_ref(), "host update");
                input.set_selection(0..4, cx);
                input.insert_text("programmatic", cx);
                assert_eq!(input.value().as_ref(), "programmatic update");
                assert_eq!(input.selected_range(), 12..12);
            });
        });
        app.quit();
    }

    #[test]
    fn clear_cancels_composition_and_resets_selection() {
        let mut app = TestAppContext::single();
        let input = app.new(|cx| Input::new("", cx));
        app.add_empty_window().update(|window, cx| {
            input.update(cx, |input, cx| {
                input.replace_and_mark_text_in_range(None, "候補", None, window, cx);
                input.select_home(&SelectHome, window, cx);
                assert_eq!(input.marked_text_range(window, cx), Some(0..2));
                assert_eq!(
                    input
                        .selected_text_range(false, window, cx)
                        .map(|selection| selection.reversed),
                    Some(true)
                );

                input.clear(cx);

                assert!(input.value().is_empty());
                assert_eq!(input.selected_range(), 0..0);
                assert_eq!(input.marked_text_range(window, cx), None);
                assert!(!input.is_composing());
                assert_eq!(
                    input
                        .selected_text_range(false, window, cx)
                        .map(|selection| selection.reversed),
                    Some(false)
                );
            });
        });
        app.quit();
    }

    #[test]
    fn marked_selection_offsets_use_utf16_relative_to_nonzero_preedit_base() {
        let mut app = TestAppContext::single();
        let input = app.new(|cx| Input::new("A猫Z", cx));
        app.add_empty_window().update(|window, cx| {
            input.update(cx, |input, cx| {
                let preedit = "é🙂e\u{301}";
                input.replace_and_mark_text_in_range(Some(1..2), preedit, Some(1..5), window, cx);

                assert_eq!(input.value().as_ref(), "Aé🙂e\u{301}Z");
                assert_eq!(input.selected_range(), 3..10);
                assert_eq!(input.marked_text_range(window, cx), Some(1..6));
                assert_eq!(
                    input
                        .selected_text_range(false, window, cx)
                        .map(|selection| selection.range),
                    Some(2..6)
                );
                input.replace_and_mark_text_in_range(None, "漢", None, window, cx);
                assert_eq!(input.value().as_ref(), "A漢Z");
                assert_eq!(input.selected_range(), 4..4);
                assert_eq!(input.marked_text_range(window, cx), Some(1..2));

                input.replace_and_mark_text_in_range(None, "", None, window, cx);
                assert_eq!(input.value().as_ref(), "AZ");
                assert_eq!(input.marked_text_range(window, cx), None);
                assert_eq!(input.selected_range(), 1..1);
            });
        });
        app.quit();
    }

    #[test]
    fn same_value_host_update_cancels_preedit_before_dispatched_typing() {
        use gpui::{Focusable, VisualTestContext};
        use std::{cell::Cell, rc::Rc};

        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let changes = Rc::new(Cell::new(0));
        let input = app.new(|cx| {
            let changes = changes.clone();
            Input::new("A猫Z", cx).on_change(move |_, _| changes.set(changes.get() + 1))
        });
        let handle = app.add_window(|_, _| Surface(input.clone()));
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            window.focus(&input.focus_handle(cx), cx);
            window.draw(cx);
            input.update(cx, |input, cx| {
                input.replace_and_mark_text_in_range(Some(1..2), "🙂", None, window, cx);
                assert_eq!(input.value().as_ref(), "A🙂Z");
                assert!(input.is_composing());
                assert_eq!(input.marked_text_range(window, cx), Some(1..3));
            });
        });
        assert_eq!(changes.get(), 1);
        window.simulate_keystrokes("shift-home");
        window.update(|window, cx| {
            assert!(input.focus_handle(cx).is_focused(window));
            input.update(cx, |input, cx| {
                let selection = input.selected_text_range(false, window, cx).unwrap();
                assert_eq!(selection.range, 0..3);
                assert!(selection.reversed);
                assert_eq!(input.marked_text_range(window, cx), Some(1..3));
                changes.set(0);

                input.set_value("A🙂Z", cx);

                assert_eq!(input.value().as_ref(), "A🙂Z");
                assert!(!input.is_composing());
                assert_eq!(input.marked_text_range(window, cx), None);
                assert_eq!(input.selected_range(), 6..6);
                let selection = input.selected_text_range(false, window, cx).unwrap();
                assert_eq!(selection.range, 4..4);
                assert!(!selection.reversed);
                assert_eq!(changes.get(), 0);
            });
            assert!(input.focus_handle(cx).is_focused(window));
        });
        window.simulate_input("X");
        window.update(|window, cx| {
            assert!(input.focus_handle(cx).is_focused(window));
            assert_eq!(input.read(cx).value().as_ref(), "A🙂ZX");
            assert_eq!(changes.get(), 1);
        });
        app.quit();
    }

    #[test]
    fn set_value_replaces_host_text_regardless_of_edit_limit() {
        let mut app = TestAppContext::single();
        for max in [None, Some(2)] {
            let input = app.new(|cx| {
                let input = Input::new("old", cx);
                match max {
                    Some(max) => input.max_length(max),
                    None => input,
                }
            });
            input.update(&mut app, |input, cx| {
                assert_eq!(input.value().as_ref(), "old");
                input.set_selection(0..3, cx);
                let replacement = "猫😀é";
                input.set_value(replacement, cx);
                assert_eq!(input.value().as_ref(), replacement);
                assert_eq!(input.selected_range(), replacement.len()..replacement.len());
                assert_eq!(input.cursor_offset(), replacement.len());

                input.set_selection(0.."猫".len(), cx);
                input.set_value(replacement, cx);
                assert_eq!(input.selected_range(), 0.."猫".len());

                input.set_value("", cx);
                assert_eq!(input.value().as_ref(), "");
                assert_eq!(input.selected_range(), 0..0);
            });
        }
        app.quit();
    }

    #[test]
    fn bounded_user_edits_count_unicode_scalars_and_keep_state_on_rejection() {
        let mut app = TestAppContext::single();
        let input = app.new(|cx| Input::new("", cx).max_length(2));
        input.update(&mut app, |input, cx| {
            input.insert_text("猫😀", cx);
            assert_eq!(input.value().as_ref(), "猫😀");
            assert_eq!(input.cursor_offset(), "猫😀".len());

            input.set_selection(0.."猫".len(), cx);
            input.insert_text("e\u{301}", cx);
            assert_eq!(input.value().as_ref(), "猫😀");
            assert_eq!(input.selected_range(), 0.."猫".len());
        });
        app.quit();
    }
}
