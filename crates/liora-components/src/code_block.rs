//! Code Block module.
//!
//! This public module implements the Liora syntax-highlighted code block component with copy and selection support. It keeps the reusable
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
use crate::selectable_text::SelectionScope;
use crate::{SelectableText, SelectableTextOptions, SelectableTextWrap};
use gpui::{
    App, Bounds, ClipboardItem, Context, ElementId, Entity, FocusHandle, Focusable, FontWeight,
    GlobalElementId, Hsla, IntoElement, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, PaintQuad, Pixels, Point, Render, RenderOnce, Rgba, ShapedLine, SharedString,
    Style, StyledText, TextRun, TextStyle, ViewElement as Component, WhiteSpace, Window, actions,
    div, fill, point, prelude::*, px, relative, size,
};
#[cfg(feature = "syntax-highlighting")]
use gpui::{FontStyle, UnderlineStyle};
use liora_core::{Config, code_font_family, code_font_weight, stable_unique_id};
use liora_icons::Icon;
use liora_icons_lucide::IconName;
use std::{
    collections::{HashMap, VecDeque},
    hash::{Hash, Hasher},
    ops::Range,
    sync::{Arc, Mutex, MutexGuard, OnceLock},
    time::{Duration, Instant},
};
#[cfg(feature = "syntax-highlighting")]
use syntect::{
    easy::HighlightLines,
    highlighting::{FontStyle as SyntectFontStyle, Style as SyntectStyle, Theme},
    parsing::SyntaxSet,
    util::LinesWithEndings,
};
#[cfg(feature = "syntax-highlighting")]
use two_face::theme::{EmbeddedLazyThemeSet, EmbeddedThemeName};

actions!(
    code_block_actions,
    [
        #[doc = "Keyboard action that selects all code in the active code block."]
        CodeSelectAll,
        #[doc = "Keyboard action that copies the selected code block text."]
        CodeCopy
    ]
);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
/// Options that control code language behavior.
pub enum CodeLanguage {
    /// Treats code content as plain text without language-specific highlighting.
    PlainText,
    /// Treats code content as Rust source for labeling and highlighting.
    Rust,
    /// Treats code content as SQL source.
    Sql,
    /// Treats code content as shell commands.
    Shell,
    /// Treats code content as XML markup.
    Xml,
    /// Treats code content as TOML configuration.
    Toml,
    /// Treats code content as YAML configuration.
    Yaml,
    /// Treats code content as INI/conf style configuration.
    Conf,
    /// Treats code content as JSON data.
    Json,
    /// Treats code content as Markdown prose.
    Markdown,
    /// Treats code content as TypeScript source.
    TypeScript,
    /// Treats code content as JavaScript source.
    JavaScript,
}

impl CodeLanguage {
    /// Returns the stable user-facing label for this value.
    pub fn label(self) -> &'static str {
        match self {
            Self::PlainText => "text",
            Self::Rust => "rust",
            Self::Sql => "sql",
            Self::Shell => "shell",
            Self::Xml => "xml",
            Self::Toml => "toml",
            Self::Yaml => "yaml",
            Self::Conf => "conf",
            Self::Json => "json",
            Self::Markdown => "markdown",
            Self::TypeScript => "typescript",
            Self::JavaScript => "javascript",
        }
    }

    #[cfg(feature = "syntax-highlighting")]
    fn syntect_token(self) -> &'static str {
        match self {
            Self::PlainText => "txt",
            Self::Rust => "rs",
            Self::Sql => "sql",
            Self::Shell => "sh",
            Self::Xml => "xml",
            Self::Toml => "toml",
            Self::Yaml => "yaml",
            Self::Conf => "ini",
            Self::Json => "json",
            Self::Markdown => "md",
            Self::TypeScript => "ts",
            Self::JavaScript => "js",
        }
    }

    /// Creates this value from label.
    pub fn from_label(label: &str) -> Self {
        match label.trim().to_ascii_lowercase().as_str() {
            "rs" | "rust" => Self::Rust,
            "sql" | "postgres" | "postgresql" | "mysql" | "sqlite" => Self::Sql,
            "sh" | "bash" | "shell" | "zsh" => Self::Shell,
            "xml" | "svg" | "plist" => Self::Xml,
            "toml" => Self::Toml,
            "yaml" | "yml" => Self::Yaml,
            "conf" | "config" | "ini" | "properties" | "env" | "dotenv" => Self::Conf,
            "json" => Self::Json,
            "md" | "markdown" => Self::Markdown,
            "ts" | "tsx" | "typescript" => Self::TypeScript,
            "js" | "jsx" | "javascript" => Self::JavaScript,
            _ => Self::PlainText,
        }
    }
}

impl From<&str> for CodeLanguage {
    fn from(value: &str) -> Self {
        Self::from_label(value)
    }
}

impl From<String> for CodeLanguage {
    fn from(value: String) -> Self {
        Self::from_label(&value)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Options that control code format behavior.
pub enum CodeFormat {
    /// Uses the `Block` option for `CodeFormat`.
    Block,
    /// Uses the `Inline` option for `CodeFormat`.
    Inline,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
/// Options that control code highlighter behavior.
pub enum CodeHighlighter {
    /// Uses the `Syntect` option for `CodeHighlighter`.
    Syntect,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
/// Options that control code theme behavior.
pub enum CodeTheme {
    /// Resolves the code theme from the active Liora theme mode.
    Auto,
    /// Uses a neutral light syntax theme.
    Light,
    /// Uses a neutral dark syntax theme.
    Dark,
    /// Uses Liora’s branded light syntax palette.
    BrandLight,
    /// Uses Liora’s branded dark syntax palette.
    BrandDark,
    /// Uses a GitHub-inspired light syntax palette.
    GitHubLight,
    /// Uses a GitHub-inspired dark syntax palette.
    GitHubDark,
    /// Uses an Atom One Dark inspired syntax palette.
    OneDark,
    /// Uses a Nord-inspired syntax palette.
    Nord,
    /// Uses a Dracula-inspired syntax palette.
    Dracula,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CodeThemeMode {
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ResolvedCodeTheme {
    theme: CodeTheme,
    mode: CodeThemeMode,
}

impl CodeTheme {
    /// Returns the stable user-facing label for this value.
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Light | Self::BrandLight => "liora-light",
            Self::Dark | Self::BrandDark => "liora-dark",
            Self::GitHubLight => "github-light",
            Self::GitHubDark => "github-dark",
            Self::OneDark => "one-dark",
            Self::Nord => "nord",
            Self::Dracula => "dracula",
        }
    }

    fn mode(self) -> CodeThemeMode {
        match self {
            Self::Auto | Self::Light | Self::BrandLight | Self::GitHubLight => CodeThemeMode::Light,
            Self::Dark
            | Self::BrandDark
            | Self::GitHubDark
            | Self::OneDark
            | Self::Nord
            | Self::Dracula => CodeThemeMode::Dark,
        }
    }

    #[cfg(feature = "syntax-highlighting")]
    fn embedded_theme(self) -> EmbeddedThemeName {
        match self {
            Self::Auto | Self::Light | Self::BrandLight => EmbeddedThemeName::CatppuccinLatte,
            Self::Dark | Self::BrandDark => EmbeddedThemeName::CatppuccinMocha,
            Self::GitHubLight => EmbeddedThemeName::Github,
            Self::GitHubDark => EmbeddedThemeName::OneHalfDark,
            Self::OneDark => EmbeddedThemeName::TwoDark,
            Self::Nord => EmbeddedThemeName::Nord,
            Self::Dracula => EmbeddedThemeName::Dracula,
        }
    }
}

/// Fluent native GPUI component for rendering Liora code block.
pub struct CodeBlock {
    code: SharedString,
    language: CodeLanguage,
    format: CodeFormat,
    highlighter: CodeHighlighter,
    theme: CodeTheme,
    copyable: bool,
    selectable: bool,
    id: Option<ElementId>,
    on_copy: Option<Arc<CodeCopyCallback>>,
    selection_scope: Option<(SelectionScope, usize, SharedString)>,
}

type CodeCopyCallback = dyn Fn(&str, &mut Window, &mut App) + 'static;

impl CodeBlock {
    /// Creates `CodeBlock` initialized from the supplied code.
    pub fn new(code: impl Into<SharedString>) -> Self {
        Self {
            code: code.into(),
            language: CodeLanguage::PlainText,
            format: CodeFormat::Block,
            highlighter: CodeHighlighter::Syntect,
            theme: CodeTheme::Auto,
            copyable: true,
            selectable: true,
            id: None,
            on_copy: None,
            selection_scope: None,
        }
    }

    /// Sets the language identifier used for code display.
    pub fn language(mut self, language: impl Into<CodeLanguage>) -> Self {
        self.language = language.into();
        self
    }

    /// Sets the rust value used by the component.
    pub fn rust(self) -> Self {
        self.language(CodeLanguage::Rust)
    }

    /// Sets the toml value used by the component.
    pub fn toml(self) -> Self {
        self.language(CodeLanguage::Toml)
    }

    /// Sets the json value used by the component.
    pub fn json(self) -> Self {
        self.language(CodeLanguage::Json)
    }

    /// Sets the markdown value used by the component.
    pub fn markdown(self) -> Self {
        self.language(CodeLanguage::Markdown)
    }

    /// Sets the shell value used by the component.
    pub fn shell(self) -> Self {
        self.language(CodeLanguage::Shell)
    }

    /// Sets the typescript value used by the component.
    pub fn typescript(self) -> Self {
        self.language(CodeLanguage::TypeScript)
    }

    /// Sets the javascript value used by the component.
    pub fn javascript(self) -> Self {
        self.language(CodeLanguage::JavaScript)
    }

    /// Sets the format displayed or consumed by the component.
    pub fn format(mut self, format: CodeFormat) -> Self {
        self.format = format;
        self
    }

    /// Renders the code block with inline metrics instead of a block frame.
    pub fn inline(mut self) -> Self {
        self.format = CodeFormat::Inline;
        self.copyable = false;
        self
    }

    /// Sets the highlighter value used by the component.
    pub fn highlighter(mut self, highlighter: CodeHighlighter) -> Self {
        self.highlighter = highlighter;
        self
    }

    /// Sets the syntect value used by the component.
    pub fn syntect(self) -> Self {
        self.highlighter(CodeHighlighter::Syntect)
    }

    /// Applies an explicit theme or theme mode.
    pub fn theme(mut self, theme: CodeTheme) -> Self {
        self.theme = theme;
        self
    }

    /// Sets the auto theme value used by the component.
    pub fn auto_theme(self) -> Self {
        self.theme(CodeTheme::Auto)
    }

    /// Sets the light theme value used by the component.
    pub fn light_theme(self) -> Self {
        self.theme(CodeTheme::Light)
    }

    /// Sets the dark theme value used by the component.
    pub fn dark_theme(self) -> Self {
        self.theme(CodeTheme::Dark)
    }

    /// Sets the liora light theme value used by the component.
    pub fn liora_light_theme(self) -> Self {
        self.theme(CodeTheme::BrandLight)
    }

    /// Sets the liora dark theme value used by the component.
    pub fn liora_dark_theme(self) -> Self {
        self.theme(CodeTheme::BrandDark)
    }

    /// Sets the github light theme value used by the component.
    pub fn github_light_theme(self) -> Self {
        self.theme(CodeTheme::GitHubLight)
    }

    /// Sets the github dark theme value used by the component.
    pub fn github_dark_theme(self) -> Self {
        self.theme(CodeTheme::GitHubDark)
    }

    /// Sets the one dark theme value used by the component.
    pub fn one_dark_theme(self) -> Self {
        self.theme(CodeTheme::OneDark)
    }

    /// Sets the nord theme value used by the component.
    pub fn nord_theme(self) -> Self {
        self.theme(CodeTheme::Nord)
    }

    /// Sets the dracula theme value used by the component.
    pub fn dracula_theme(self) -> Self {
        self.theme(CodeTheme::Dracula)
    }

    /// Toggles whether a copy-to-clipboard affordance is rendered.
    pub fn copyable(mut self, copyable: bool) -> Self {
        self.copyable = copyable;
        self
    }

    /// Registers a callback that runs when copy occurs.
    pub fn on_copy(mut self, callback: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_copy = Some(Arc::new(callback));
        self
    }

    /// Toggles whether the rendered text can be selected.
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    pub(crate) fn in_selection_scope(
        mut self,
        scope: Option<SelectionScope>,
        order: usize,
        separator: SharedString,
    ) -> Self {
        self.selection_scope = scope.map(|scope| (scope, order, separator));
        self
    }

    /// Registers GPUI key bindings required for keyboard interaction.
    pub fn register_key_bindings(cx: &mut App) {
        cx.bind_keys([
            gpui::KeyBinding::new("cmd-a", CodeSelectAll, Some("CodeBlock")),
            gpui::KeyBinding::new("ctrl-a", CodeSelectAll, Some("CodeBlock")),
            gpui::KeyBinding::new("cmd-c", CodeCopy, Some("CodeBlock")),
            gpui::KeyBinding::new("ctrl-c", CodeCopy, Some("CodeBlock")),
        ]);
        #[cfg(feature = "syntax-highlighting")]
        Self::prewarm_highlighter();
    }

    /// Preloads the bundled syntax and theme definitions.
    /// Key binding registration already does this when highlighting is enabled.
    #[cfg(feature = "syntax-highlighting")]
    pub fn prewarm_highlighter() {
        let _ = syntax_set();
        let themes = theme_set();
        for theme in [
            CodeTheme::BrandLight,
            CodeTheme::BrandDark,
            CodeTheme::GitHubLight,
            CodeTheme::GitHubDark,
            CodeTheme::OneDark,
            CodeTheme::Nord,
            CodeTheme::Dracula,
        ] {
            let _ = themes.get(theme.embedded_theme());
        }
    }

    /// Assigns a stable element id used by GPUI state, hit testing, and automated interaction tests.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }
}

impl RenderOnce for CodeBlock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let code_family = code_font_family(cx);
        let code_weight = code_font_weight(cx);
        let id = self.id.clone().unwrap_or_else(|| {
            stable_unique_id(
                format!(
                    "liora-code-block:{}:{:016x}:{}:{:?}:{:?}:{:?}:copyable={}:selectable={}",
                    self.language.label(),
                    hash_code_text(self.code.as_ref()),
                    self.code.len(),
                    self.format,
                    self.highlighter,
                    self.theme,
                    self.copyable,
                    self.selectable
                ),
                "liora-code-block",
                window,
                cx,
            )
            .into()
        });

        match self.format {
            CodeFormat::Inline => render_inline_code(
                self.code,
                self.language,
                self.highlighter,
                self.theme,
                &theme,
                &code_family,
                code_weight,
            ),
            CodeFormat::Block => render_block_code(
                id,
                self.code,
                self.language,
                self.copyable,
                self.selectable,
                self.highlighter,
                self.theme,
                &theme,
                &code_family,
                code_weight,
                self.on_copy,
                self.selection_scope,
                window,
                cx,
            ),
        }
    }
}

impl IntoElement for CodeBlock {
    type Element = Component<Self>;

    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

fn render_inline_code(
    code: SharedString,
    language: CodeLanguage,
    highlighter: CodeHighlighter,
    code_theme: CodeTheme,
    theme: &liora_theme::Theme,
    code_family: &SharedString,
    code_weight: Option<FontWeight>,
) -> gpui::AnyElement {
    let resolved_theme = resolve_code_theme(code_theme, theme);
    div()
        .rounded(px(theme.radius.sm))
        .bg(code_surface(resolved_theme).opacity(0.72))
        .border_1()
        .border_color(code_border(resolved_theme))
        .px_1()
        .py_0p5()
        .child(render_highlighted_text(
            code,
            language,
            highlighter,
            resolved_theme,
            theme,
            code_family,
            code_weight,
            false,
        ))
        .into_any_element()
}

fn render_block_code(
    id: ElementId,
    code: SharedString,
    language: CodeLanguage,
    copyable: bool,
    selectable: bool,
    highlighter: CodeHighlighter,
    code_theme: CodeTheme,
    theme: &liora_theme::Theme,
    code_family: &SharedString,
    code_weight: Option<FontWeight>,
    on_copy: Option<Arc<CodeCopyCallback>>,
    selection_scope: Option<(SelectionScope, usize, SharedString)>,
    window: &mut Window,
    cx: &mut App,
) -> gpui::AnyElement {
    let resolved_theme = resolve_code_theme(code_theme, theme);
    let copied_code = code.to_string();
    let scroll_id = format!("{id}-scroll");
    let should_render_code = should_render_code_now(
        id.clone(),
        code.as_ref(),
        language,
        highlighter,
        resolved_theme,
        theme,
        code_family,
        code_weight,
        window,
        cx,
    );

    let placeholder = if should_render_code {
        None
    } else {
        match render_code_placeholder(
            code.clone(),
            resolved_theme,
            theme,
            code_family,
            code_weight,
            selectable && selection_scope.is_some(),
            window,
        ) {
            Ok(placeholder) => Some(placeholder),
            Err(error) => {
                eprintln!("CodeBlock deferred layout measurement failed: {error}");
                None
            }
        }
    };

    let mut header = div()
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .px_4()
        .py_2()
        .border_b_1()
        .border_color(code_border(resolved_theme))
        .bg(code_header_surface(resolved_theme))
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .text_color(code_muted_text(resolved_theme))
                .text_xs()
                .font_weight(FontWeight::BOLD)
                .child(
                    Icon::new(IconName::FileCode)
                        .size(px(14.0))
                        .color(code_muted_text(resolved_theme)),
                )
                .child(language.label()),
        );

    if copyable {
        let copy_button = div()
            .id(element_id(format!("{id}-copy")))
            .tab_index(0)
            .role(gpui::Role::Button)
            .aria_label("Copy code")
            .flex()
            .items_center()
            .gap_1()
            .px_2()
            .py_1()
            .rounded(px(theme.radius.sm))
            .text_xs()
            .text_color(code_muted_text(resolved_theme))
            .cursor_pointer()
            .focus_visible(|style| {
                style.shadow(vec![
                    gpui::BoxShadow::new(px(0.0), px(0.0), code_accent(theme, resolved_theme))
                        .spread_radius(px(2.0)),
                ])
            })
            .hover(|style| {
                style
                    .bg(code_hover_surface(resolved_theme))
                    .text_color(code_accent(theme, resolved_theme))
            })
            .on_key_down(|event, window, cx| {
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
                } else if !modifiers.modified()
                    && matches!(event.keystroke.key.as_str(), "enter" | "space")
                {
                    // GPUI emits one click on key-up; contain parent shortcuts.
                    cx.stop_propagation();
                }
            })
            .on_click(move |_, window, cx| {
                cx.write_clipboard(
                    gpui::ClipboardKind::Standard,
                    ClipboardItem::new_string(copied_code.clone()),
                );
                if let Some(on_copy) = on_copy.as_ref() {
                    on_copy(copied_code.as_str(), window, cx);
                }
            })
            .child(
                Icon::new(IconName::Copy)
                    .size(px(12.0))
                    .color(code_muted_text(resolved_theme)),
            )
            .child("Copy");
        #[cfg(test)]
        let copy_button = copy_button.debug_selector(|| "code-block-copy".to_owned());
        header = header.child(copy_button);
    }

    div()
        .id(id.clone())
        .w_full()
        .rounded(px(theme.radius.lg))
        .border_1()
        .border_color(code_border(resolved_theme))
        .bg(code_surface(resolved_theme))
        .overflow_hidden()
        .child(header)
        .child({
            let viewport = div()
                .id(element_id(scroll_id))
                .overflow_x_scroll()
                .p_4()
                .bg(code_surface(resolved_theme))
                .cursor_text();
            #[cfg(test)]
            let viewport = viewport.debug_selector(|| "code-block-viewport".to_owned());
            viewport.child(if let Some(placeholder) = placeholder {
                placeholder
            } else {
                render_code_content(
                    id,
                    code,
                    language,
                    highlighter,
                    resolved_theme,
                    selectable,
                    theme,
                    code_family,
                    code_weight,
                    selection_scope,
                    window,
                    cx,
                )
            })
        })
        .into_any_element()
}

fn should_render_code_now(
    id: ElementId,
    code: &str,
    language: CodeLanguage,
    highlighter: CodeHighlighter,
    code_theme: ResolvedCodeTheme,
    theme: &liora_theme::Theme,
    code_family: &SharedString,
    code_weight: Option<FontWeight>,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    let cache_key = HighlightCacheKey::new(
        code,
        language,
        highlighter,
        code_theme,
        true,
        theme,
        code_family,
        code_weight,
    );
    if lock_highlight_cache().runs.contains_key(&cache_key) {
        return true;
    }

    let state_key = ElementId::NamedChild(
        std::sync::Arc::new(id),
        SharedString::from("deferred-code-ready"),
    );
    let ready = window.use_keyed_state(state_key, cx, |_, _| false);

    if !*ready.read(cx) {
        ready.update(cx, |ready, cx| {
            *ready = true;
            cx.notify();
        });
        return false;
    }

    if take_deferred_highlight_slot() {
        true
    } else {
        ready.update(cx, |_, cx| {
            cx.notify();
        });
        false
    }
}

#[derive(Debug)]
struct DeferredHighlightBudget {
    window_start: Instant,
    remaining: usize,
}

fn take_deferred_highlight_slot() -> bool {
    static BUDGET: OnceLock<Mutex<DeferredHighlightBudget>> = OnceLock::new();
    const FRAME_BUDGET: usize = 1;
    const FRAME_WINDOW: Duration = Duration::from_millis(12);

    let mut budget = BUDGET
        .get_or_init(|| {
            Mutex::new(DeferredHighlightBudget {
                window_start: Instant::now(),
                remaining: FRAME_BUDGET,
            })
        })
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());

    let now = Instant::now();
    if now.duration_since(budget.window_start) >= FRAME_WINDOW {
        budget.window_start = now;
        budget.remaining = FRAME_BUDGET;
    }

    if budget.remaining > 0 {
        budget.remaining -= 1;
        true
    } else {
        false
    }
}

fn render_code_placeholder(
    code: SharedString,
    code_theme: ResolvedCodeTheme,
    theme: &liora_theme::Theme,
    code_family: &SharedString,
    code_weight: Option<FontWeight>,
    scoped: bool,
    window: &mut Window,
) -> Result<gpui::AnyElement, String> {
    let line_height = px(theme.font_size.md * 1.7);
    // Reserve the ready branch's vertical layout without running syntax highlighting
    let height = if scoped {
        let runs = if code.is_empty() {
            Vec::new()
        } else {
            vec![base_style(theme, code_theme, code_family, code_weight, true).to_run(code.len())]
        };
        let height = window
            .text_system()
            .shape_text(code.clone(), px(theme.font_size.sm), &runs, None, None)
            .map_err(|error| error.to_string())?
            .iter()
            .fold(px(0.0), |height, line| {
                height + line.size(line_height).height
            });
        // Scoped text uses measured layout, unlike the fixed-size ordinary code path
        let scale_factor = window.scale_factor();
        (height * scale_factor).ceil() / scale_factor
    } else {
        line_height * code_lines(code.as_ref()).count() as f32
    };
    let line_count = code.as_ref().lines().count().clamp(1, 6);
    Ok(div()
        .h(height)
        .overflow_hidden()
        .flex()
        .flex_col()
        .gap_2()
        .children((0..line_count).map(|index| {
            let width = match index % 4 {
                0 => px(520.0),
                1 => px(380.0),
                2 => px(460.0),
                _ => px(300.0),
            };
            div()
                .h(px(theme.font_size.sm * 1.15))
                .w(width)
                .rounded(px(theme.radius.sm))
                .bg(code_muted_text(code_theme).opacity(0.16))
        }))
        .into_any_element())
}

fn render_highlighted_text(
    code: SharedString,
    language: CodeLanguage,
    highlighter: CodeHighlighter,
    code_theme: ResolvedCodeTheme,
    theme: &liora_theme::Theme,
    code_family: &SharedString,
    code_weight: Option<FontWeight>,
    block: bool,
) -> StyledText {
    let runs = cached_highlight_runs(
        code.as_ref(),
        language,
        highlighter,
        code_theme,
        theme,
        code_family,
        code_weight,
        block,
    );
    StyledText::new(code).with_runs(runs.to_vec())
}

fn render_code_content(
    id: ElementId,
    code: SharedString,
    language: CodeLanguage,
    highlighter: CodeHighlighter,
    code_theme: ResolvedCodeTheme,
    selectable: bool,
    theme: &liora_theme::Theme,
    code_family: &SharedString,
    code_weight: Option<FontWeight>,
    selection_scope: Option<(SelectionScope, usize, SharedString)>,
    window: &mut Window,
    cx: &mut App,
) -> gpui::AnyElement {
    let (highlight_key, runs) = cached_highlight_runs_with_key(
        code.as_ref(),
        language,
        highlighter,
        code_theme,
        theme,
        code_family,
        code_weight,
        true,
    );

    if let Some((scope, order, separator)) = selection_scope.filter(|_| selectable) {
        return SelectableText::view_in_scope(
            SelectableTextOptions {
                id,
                text: code,
                runs: runs.to_vec(),
                font_size: px(theme.font_size.sm),
                line_height: px(theme.font_size.md * 1.7),
                text_color: code_text(code_theme),
                wrap: SelectableTextWrap::NoWrap,
                key_context: "SelectableText",
                fill_width: false,
                font_family: Some(code_family.clone()),
                text_align: gpui::TextAlign::Left,
            },
            scope,
            order,
            separator,
            window,
            cx,
        );
    }

    if selectable {
        let state_key = ElementId::NamedChild(
            std::sync::Arc::new(id.clone()),
            SharedString::from("selectable-code-text"),
        );
        let initial_id = id.clone();
        let initial_code = code.clone();
        let initial_runs = runs.clone();
        let initial_theme = theme.clone();
        let initial_highlight_key = highlight_key.clone();
        let input = window.use_keyed_state(state_key, cx, move |_, cx| {
            SelectableCodeText::new(
                cx,
                initial_id,
                initial_code,
                initial_runs,
                initial_highlight_key,
                &initial_theme,
            )
        });
        input.update(cx, |text, cx| {
            text.update_content(id, code, runs, highlight_key, theme, cx);
        });
        SelectableCodeTextView { input }.into_any_element()
    } else {
        let state_key = ElementId::NamedChild(
            std::sync::Arc::new(id.clone()),
            SharedString::from("read-only-code-text"),
        );
        let initial_code = code.clone();
        let initial_runs = runs.clone();
        let initial_theme = theme.clone();
        let initial_highlight_key = highlight_key.clone();
        let input = window.use_keyed_state(state_key, cx, move |_, _| {
            ReadOnlyCodeText::new(
                initial_code,
                initial_runs,
                initial_highlight_key,
                &initial_theme,
            )
        });
        input.update(cx, |text, cx| {
            text.update_content(code, runs, highlight_key, theme, cx);
        });
        ReadOnlyCodeTextView { input }.into_any_element()
    }
}

struct SelectableCodeTextView {
    input: Entity<SelectableCodeText>,
}

impl IntoElement for SelectableCodeTextView {
    type Element = Component<Self>;

    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

impl RenderOnce for SelectableCodeTextView {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        self.input.into_any_element()
    }
}

struct ReadOnlyCodeTextView {
    input: Entity<ReadOnlyCodeText>,
}

impl IntoElement for ReadOnlyCodeTextView {
    type Element = Component<Self>;

    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

impl RenderOnce for ReadOnlyCodeTextView {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        self.input.into_any_element()
    }
}

fn cached_highlight_runs(
    text: &str,
    language: CodeLanguage,
    highlighter: CodeHighlighter,
    code_theme: ResolvedCodeTheme,
    theme: &liora_theme::Theme,
    code_family: &SharedString,
    code_weight: Option<FontWeight>,
    block: bool,
) -> Vec<TextRun> {
    cached_highlight_runs_with_key(
        text,
        language,
        highlighter,
        code_theme,
        theme,
        code_family,
        code_weight,
        block,
    )
    .1
    .to_vec()
}

fn cached_highlight_runs_with_key(
    text: &str,
    language: CodeLanguage,
    highlighter: CodeHighlighter,
    code_theme: ResolvedCodeTheme,
    theme: &liora_theme::Theme,
    code_family: &SharedString,
    code_weight: Option<FontWeight>,
    block: bool,
) -> (HighlightCacheKey, HighlightRuns) {
    let key = HighlightCacheKey::new(
        text,
        language,
        highlighter,
        code_theme,
        block,
        theme,
        code_family,
        code_weight,
    );
    if let Some(runs) = lock_highlight_cache().runs.get(&key).cloned() {
        return (key, runs);
    }

    let runs = HighlightRuns::from(highlight_runs(
        text,
        language,
        highlighter,
        code_theme,
        theme,
        code_family,
        code_weight,
        block,
    ));
    let mut cache = lock_highlight_cache();
    cache.insert(key.clone(), runs.clone());
    (key, runs)
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct HighlightCacheKey {
    text_hash: u64,
    text_len: usize,
    language: CodeLanguage,
    highlighter: CodeHighlighter,
    theme: CodeTheme,
    block: bool,
    font_size_bits: u32,
    code_family: SharedString,
    code_weight_bits: Option<u32>,
}

impl HighlightCacheKey {
    fn new(
        text: &str,
        language: CodeLanguage,
        highlighter: CodeHighlighter,
        code_theme: ResolvedCodeTheme,
        block: bool,
        theme: &liora_theme::Theme,
        code_family: &SharedString,
        code_weight: Option<FontWeight>,
    ) -> Self {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        text.hash(&mut hasher);
        Self {
            text_hash: hasher.finish(),
            text_len: text.len(),
            language,
            highlighter,
            theme: code_theme.theme,
            block,
            font_size_bits: if block {
                theme.font_size.sm
            } else {
                theme.font_size.md
            }
            .to_bits(),
            code_family: code_family.clone(),
            code_weight_bits: code_weight.map(|weight| weight.0.to_bits()),
        }
    }
}

const HIGHLIGHT_CACHE_CAPACITY: usize = 256;
type HighlightRuns = Arc<[TextRun]>;

#[derive(Default)]
struct HighlightCache {
    runs: HashMap<HighlightCacheKey, HighlightRuns>,
    order: VecDeque<HighlightCacheKey>,
}

impl HighlightCache {
    fn insert(&mut self, key: HighlightCacheKey, runs: HighlightRuns) {
        if self.runs.contains_key(&key) {
            self.runs.insert(key, runs);
            return;
        }

        self.runs.insert(key.clone(), runs);
        self.order.push_back(key);
        self.evict_over_capacity();
    }

    fn evict_over_capacity(&mut self) {
        while self.runs.len() > HIGHLIGHT_CACHE_CAPACITY {
            let Some(oldest) = self.order.pop_front() else {
                break;
            };
            self.runs.remove(&oldest);
        }
    }
}

fn highlight_cache() -> &'static Mutex<HighlightCache> {
    static CACHE: OnceLock<Mutex<HighlightCache>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HighlightCache::default()))
}

fn lock_highlight_cache() -> MutexGuard<'static, HighlightCache> {
    highlight_cache()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

pub(crate) fn highlight_markdown_code(
    text: &str,
    language: &str,
    theme: &liora_theme::Theme,
    code_family: &SharedString,
) -> Vec<TextRun> {
    let lang = CodeLanguage::from_label(language);
    let code_theme = resolve_code_theme(CodeTheme::Auto, theme);
    highlight_runs(
        text,
        lang,
        CodeHighlighter::Syntect,
        code_theme,
        theme,
        code_family,
        None,
        true,
    )
}

fn highlight_runs(
    text: &str,
    language: CodeLanguage,
    highlighter: CodeHighlighter,
    code_theme: ResolvedCodeTheme,
    theme: &liora_theme::Theme,
    code_family: &SharedString,
    code_weight: Option<FontWeight>,
    block: bool,
) -> Vec<TextRun> {
    match highlighter {
        CodeHighlighter::Syntect => language_runs(
            text,
            language,
            code_theme,
            theme,
            code_family,
            code_weight,
            block,
        ),
    }
}

// Text documents and diffs still support selection and copying without the syntax bundle.
#[cfg(not(feature = "syntax-highlighting"))]
fn language_runs(
    text: &str,
    _language: CodeLanguage,
    code_theme: ResolvedCodeTheme,
    theme: &liora_theme::Theme,
    code_family: &SharedString,
    code_weight: Option<FontWeight>,
    block: bool,
) -> Vec<TextRun> {
    vec![base_style(theme, code_theme, code_family, code_weight, block).to_run(text.len())]
}

#[cfg(feature = "syntax-highlighting")]
fn language_runs(
    text: &str,
    language: CodeLanguage,
    code_theme: ResolvedCodeTheme,
    theme: &liora_theme::Theme,
    code_family: &SharedString,
    code_weight: Option<FontWeight>,
    block: bool,
) -> Vec<TextRun> {
    if text.is_empty() {
        return vec![base_style(theme, code_theme, code_family, code_weight, block).to_run(0)];
    }

    let syntax_set = syntax_set();
    let syntax = syntax_set
        .find_syntax_by_token(language.syntect_token())
        .or_else(|| syntax_set.find_syntax_by_extension(language.syntect_token()))
        .unwrap_or_else(|| syntax_set.find_syntax_plain_text());
    let syntect_theme = syntect_theme(code_theme);
    let mut highlighter = HighlightLines::new(syntax, syntect_theme);
    let mut runs = Vec::new();

    for line in LinesWithEndings::from(text) {
        match highlighter.highlight_line(line, syntax_set) {
            Ok(regions) => {
                for (style, slice) in regions {
                    if !slice.is_empty() {
                        push_run(
                            &mut runs,
                            syntect_style_run(
                                slice.len(),
                                style,
                                theme,
                                code_theme,
                                code_family,
                                code_weight,
                                block,
                            ),
                        );
                    }
                }
            }
            Err(_) => push_run(
                &mut runs,
                base_style(theme, code_theme, code_family, code_weight, block).to_run(line.len()),
            ),
        }
    }

    if runs.is_empty() {
        runs.push(
            base_style(theme, code_theme, code_family, code_weight, block).to_run(text.len()),
        );
    }

    runs
}

#[cfg(feature = "syntax-highlighting")]
fn push_run(runs: &mut Vec<TextRun>, run: TextRun) {
    if run.len == 0 {
        return;
    }

    if let Some(last) = runs.last_mut() {
        if last.font == run.font
            && last.color == run.color
            && last.background_color == run.background_color
            && last.underline == run.underline
            && last.strikethrough == run.strikethrough
        {
            last.len += run.len;
            return;
        }
    }

    runs.push(run);
}

#[cfg(feature = "syntax-highlighting")]
fn syntect_style_run(
    len: usize,
    syntect_style: SyntectStyle,
    theme: &liora_theme::Theme,
    code_theme: ResolvedCodeTheme,
    code_family: &SharedString,
    code_weight: Option<FontWeight>,
    block: bool,
) -> TextRun {
    let mut style = base_style(theme, code_theme, code_family, code_weight, block);
    style.color = syntect_color(syntect_style.foreground);

    if syntect_style.font_style.contains(SyntectFontStyle::BOLD) {
        style.font_weight = FontWeight::BOLD;
    }

    if syntect_style.font_style.contains(SyntectFontStyle::ITALIC) {
        style.font_style = FontStyle::Italic;
    }

    if syntect_style
        .font_style
        .contains(SyntectFontStyle::UNDERLINE)
    {
        style.underline = Some(UnderlineStyle {
            thickness: px(1.0),
            color: Some(style.color),
            ..Default::default()
        });
    }

    style.to_run(len)
}

fn base_style(
    theme: &liora_theme::Theme,
    code_theme: ResolvedCodeTheme,
    code_family: &SharedString,
    code_weight: Option<FontWeight>,
    block: bool,
) -> TextStyle {
    let mut style = TextStyle::default();
    style.font_family = code_family.clone();
    if let Some(weight) = code_weight {
        style.font_weight = weight;
    }
    style.font_size = px(if block {
        theme.font_size.sm
    } else {
        theme.font_size.md
    })
    .into();
    style.line_height = px(theme.font_size.md * 1.7).into();
    style.white_space = WhiteSpace::Nowrap;
    style.color = code_text(code_theme);
    style
}

#[cfg(feature = "syntax-highlighting")]
fn syntax_set() -> &'static SyntaxSet {
    static SYNTAX_SET: OnceLock<SyntaxSet> = OnceLock::new();
    SYNTAX_SET.get_or_init(two_face::syntax::extra_newlines)
}

fn resolve_code_theme(code_theme: CodeTheme, theme: &liora_theme::Theme) -> ResolvedCodeTheme {
    let resolved = match code_theme {
        CodeTheme::Auto if theme.name.eq_ignore_ascii_case("dark") => CodeTheme::BrandDark,
        CodeTheme::Auto => CodeTheme::BrandLight,
        CodeTheme::Light => CodeTheme::BrandLight,
        CodeTheme::Dark => CodeTheme::BrandDark,
        theme => theme,
    };

    ResolvedCodeTheme {
        theme: resolved,
        mode: resolved.mode(),
    }
}

#[cfg(feature = "syntax-highlighting")]
fn theme_set() -> &'static EmbeddedLazyThemeSet {
    static THEME_SET: OnceLock<EmbeddedLazyThemeSet> = OnceLock::new();
    THEME_SET.get_or_init(two_face::theme::extra)
}

#[cfg(feature = "syntax-highlighting")]
fn syntect_theme(code_theme: ResolvedCodeTheme) -> &'static Theme {
    theme_set().get(code_theme.theme.embedded_theme())
}

#[cfg(feature = "syntax-highlighting")]
fn syntect_color(color: syntect::highlighting::Color) -> Hsla {
    Rgba {
        r: color.r as f32 / 255.0,
        g: color.g as f32 / 255.0,
        b: color.b as f32 / 255.0,
        a: color.a as f32 / 255.0,
    }
    .into()
}

fn code_surface(code_theme: ResolvedCodeTheme) -> Hsla {
    match code_theme.mode {
        CodeThemeMode::Light => rgb(0xf7f8fa),
        CodeThemeMode::Dark => rgb(0x1b2b34),
    }
}

fn code_header_surface(code_theme: ResolvedCodeTheme) -> Hsla {
    match code_theme.mode {
        CodeThemeMode::Light => rgb(0xf0f2f5),
        CodeThemeMode::Dark => rgb(0x16242c),
    }
}

fn code_hover_surface(code_theme: ResolvedCodeTheme) -> Hsla {
    match code_theme.mode {
        CodeThemeMode::Light => rgb(0xe8edf3),
        CodeThemeMode::Dark => rgb(0x253c49),
    }
}

fn code_border(code_theme: ResolvedCodeTheme) -> Hsla {
    match code_theme.mode {
        CodeThemeMode::Light => rgb(0xd8dee8),
        CodeThemeMode::Dark => rgb(0x334d5c),
    }
}

fn code_text(code_theme: ResolvedCodeTheme) -> Hsla {
    match code_theme.mode {
        CodeThemeMode::Light => rgb(0x2b303b),
        CodeThemeMode::Dark => rgb(0xc0c5ce),
    }
}

fn code_muted_text(code_theme: ResolvedCodeTheme) -> Hsla {
    match code_theme.mode {
        CodeThemeMode::Light => rgb(0x65737e),
        CodeThemeMode::Dark => rgb(0xa7adba),
    }
}

fn code_accent(theme: &liora_theme::Theme, code_theme: ResolvedCodeTheme) -> Hsla {
    match code_theme.mode {
        CodeThemeMode::Light => theme.info.base,
        CodeThemeMode::Dark => rgb(0x96b5b4),
    }
}

struct ReadOnlyCodeText {
    code: SharedString,
    runs: HighlightRuns,
    highlight_key: HighlightCacheKey,
    theme: liora_theme::Theme,
    layout: Option<Arc<SelectableCodeLayout>>,
}

impl ReadOnlyCodeText {
    fn new(
        code: SharedString,
        runs: HighlightRuns,
        highlight_key: HighlightCacheKey,
        theme: &liora_theme::Theme,
    ) -> Self {
        Self {
            code,
            runs,
            highlight_key,
            theme: theme.clone(),
            layout: None,
        }
    }

    fn update_content(
        &mut self,
        code: SharedString,
        runs: HighlightRuns,
        highlight_key: HighlightCacheKey,
        theme: &liora_theme::Theme,
        cx: &mut Context<Self>,
    ) {
        let changed = self.highlight_key != highlight_key
            || self.theme.name != theme.name
            || self.theme.font_size.sm != theme.font_size.sm
            || self.theme.font_size.md != theme.font_size.md
            || self.theme.primary.base != theme.primary.base;
        if !changed {
            return;
        }

        self.code = code;
        self.runs = runs;
        self.highlight_key = highlight_key;
        self.theme = theme.clone();
        self.layout = None;
        cx.notify();
    }

    fn font_size(&self) -> Pixels {
        px(self.theme.font_size.md)
    }

    fn line_height(&self) -> Pixels {
        px(self.theme.font_size.md * 1.7)
    }

    fn ensure_layout(&mut self, window: &mut Window) -> Arc<SelectableCodeLayout> {
        if let Some(layout) = self.layout.as_ref() {
            return layout.clone();
        }

        let layout = Arc::new(build_code_layout(
            self.code.as_ref(),
            &self.runs,
            self.font_size(),
            self.line_height(),
            window,
        ));
        self.layout = Some(layout.clone());
        layout
    }
}

impl Render for ReadOnlyCodeText {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("read-only-code-text")
            .child(ReadOnlyCodeElement { input: cx.entity() })
    }
}

struct ReadOnlyCodeElement {
    input: Entity<ReadOnlyCodeText>,
}

struct ReadOnlyCodePrepaint {
    layout: Arc<SelectableCodeLayout>,
}

impl Element for ReadOnlyCodeElement {
    type RequestLayoutState = Arc<SelectableCodeLayout>;
    type PrepaintState = ReadOnlyCodePrepaint;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Arc<SelectableCodeLayout>) {
        let layout = self
            .input
            .update(cx, |input, _| input.ensure_layout(window));
        let mut style = Style::default();
        style.size.width = layout.width.into();
        style.min_size.width = relative(1.).into();
        style.size.height = layout.height.into();
        (window.request_layout(style, [], cx), layout)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        _bounds: Bounds<Pixels>,
        layout: &mut Arc<SelectableCodeLayout>,
        _window: &mut Window,
        _cx: &mut App,
    ) -> ReadOnlyCodePrepaint {
        ReadOnlyCodePrepaint {
            layout: layout.clone(),
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Arc<SelectableCodeLayout>,
        prepaint: &mut ReadOnlyCodePrepaint,
        window: &mut Window,
        cx: &mut App,
    ) {
        let line_height = self.input.read(cx).line_height();
        for line in &prepaint.layout.lines {
            let _ = line.shaped.paint(
                point(bounds.left(), bounds.top() + line.y),
                line_height,
                gpui::TextAlign::Left,
                None,
                window,
                cx,
            );
        }
    }
}

#[derive(Clone)]
struct SelectableCodeState {
    selected_range: Range<usize>,
    selection_reversed: bool,
    selecting: bool,
    lines: Vec<(ShapedLine, Pixels, usize)>,
    bounds: Option<Bounds<Pixels>>,
}

impl Default for SelectableCodeState {
    fn default() -> Self {
        Self {
            selected_range: 0..0,
            selection_reversed: false,
            selecting: false,
            lines: Vec::new(),
            bounds: None,
        }
    }
}

#[derive(Clone)]
struct SelectableCodeLayout {
    lines: Vec<SelectableCodeLine>,
    width: Pixels,
    height: Pixels,
}

#[derive(Clone)]
struct SelectableCodeLine {
    shaped: ShapedLine,
    start: usize,
    y: Pixels,
}

fn selectable_state_map() -> &'static Mutex<HashMap<String, SelectableCodeState>> {
    static STATES: OnceLock<Mutex<HashMap<String, SelectableCodeState>>> = OnceLock::new();
    STATES.get_or_init(|| Mutex::new(HashMap::new()))
}

fn lock_selectable_state_map() -> MutexGuard<'static, HashMap<String, SelectableCodeState>> {
    selectable_state_map()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn set_selectable_layout_state(
    id: &ElementId,
    lines: Vec<(ShapedLine, Pixels, usize)>,
    bounds: Bounds<Pixels>,
) {
    with_selectable_state(id, |state| {
        state.lines = lines;
        state.bounds = Some(bounds);
    });
}

fn selectable_key(id: &ElementId) -> String {
    id.to_string()
}

fn with_selectable_state<R>(id: &ElementId, f: impl FnOnce(&mut SelectableCodeState) -> R) -> R {
    let mut states = lock_selectable_state_map();
    f(states.entry(selectable_key(id)).or_default())
}

fn selectable_state_snapshot(id: &ElementId) -> SelectableCodeState {
    lock_selectable_state_map()
        .get(&selectable_key(id))
        .cloned()
        .unwrap_or_default()
}

fn clear_other_selectable_code_states(active_id: &ElementId) -> bool {
    let active_key = selectable_key(active_id);
    clear_selectable_code_states(|key| key != active_key)
}

fn clear_selectable_code_state_for(id: &ElementId) -> bool {
    let target_key = selectable_key(id);
    clear_selectable_code_states(|key| key == target_key)
}

fn clear_selectable_code_states(mut should_clear: impl FnMut(&str) -> bool) -> bool {
    let mut changed = false;
    let mut states = lock_selectable_state_map();
    for (key, state) in states.iter_mut() {
        if should_clear(key.as_str()) && (!state.selected_range.is_empty() || state.selecting) {
            state.selected_range = 0..0;
            state.selection_reversed = false;
            state.selecting = false;
            changed = true;
        }
    }
    changed
}

struct SelectableCodeText {
    id: ElementId,
    focus_handle: FocusHandle,
    code: SharedString,
    runs: HighlightRuns,
    highlight_key: HighlightCacheKey,
    theme: liora_theme::Theme,
    layout: Option<Arc<SelectableCodeLayout>>,
}

impl SelectableCodeText {
    fn new(
        cx: &mut Context<Self>,
        id: ElementId,
        code: SharedString,
        runs: HighlightRuns,
        highlight_key: HighlightCacheKey,
        theme: &liora_theme::Theme,
    ) -> Self {
        Self {
            id,
            focus_handle: cx.focus_handle(),
            code,
            runs,
            highlight_key,
            theme: theme.clone(),
            layout: None,
        }
    }

    fn update_content(
        &mut self,
        id: ElementId,
        code: SharedString,
        runs: HighlightRuns,
        highlight_key: HighlightCacheKey,
        theme: &liora_theme::Theme,
        cx: &mut Context<Self>,
    ) {
        let changed = self.id != id
            || self.highlight_key != highlight_key
            || self.theme.name != theme.name
            || self.theme.font_size.sm != theme.font_size.sm
            || self.theme.font_size.md != theme.font_size.md
            || self.theme.primary.base != theme.primary.base;
        if !changed {
            return;
        }

        let old_id = self.id.clone();
        self.id = id;
        self.code = code;
        self.runs = runs;
        self.highlight_key = highlight_key;
        self.theme = theme.clone();
        self.layout = None;

        if old_id != self.id {
            let old_state = selectable_state_snapshot(&old_id);
            with_selectable_state(&self.id, |state| *state = old_state);
        }

        with_selectable_state(&self.id, |state| {
            state.selected_range.start = self.clamp_boundary(state.selected_range.start);
            state.selected_range.end = self.clamp_boundary(state.selected_range.end);
            if state.selected_range.end < state.selected_range.start {
                state.selected_range = state.selected_range.end..state.selected_range.start;
                state.selection_reversed = !state.selection_reversed;
            }
        });
        cx.notify();
    }

    fn move_to(&self, state: &mut SelectableCodeState, offset: usize) -> bool {
        let offset = self.clamp_boundary(offset);
        if state.selected_range == (offset..offset) && !state.selection_reversed {
            return false;
        }
        state.selected_range = offset..offset;
        state.selection_reversed = false;
        true
    }

    fn select_to(&self, state: &mut SelectableCodeState, offset: usize) -> bool {
        let offset = self.clamp_boundary(offset);
        let previous_range = state.selected_range.clone();
        let previous_reversed = state.selection_reversed;
        if state.selection_reversed {
            state.selected_range.start = offset;
        } else {
            state.selected_range.end = offset;
        }
        if state.selected_range.end < state.selected_range.start {
            state.selection_reversed = !state.selection_reversed;
            state.selected_range = state.selected_range.end..state.selected_range.start;
        }
        if state.selected_range == previous_range && state.selection_reversed == previous_reversed {
            return false;
        }
        true
    }

    fn clamp_boundary(&self, mut offset: usize) -> usize {
        offset = offset.min(self.code.len());
        while offset > 0 && !self.code.is_char_boundary(offset) {
            offset -= 1;
        }
        offset
    }

    fn index_for_point(&self, pt: Point<Pixels>) -> usize {
        let state = selectable_state_snapshot(&self.id);
        let Some(bounds) = state.bounds.as_ref() else {
            return self.code.len();
        };
        if state.lines.is_empty() {
            return 0;
        }

        let mut chosen = 0;
        for (ix, (_line, y, _start)) in state.lines.iter().enumerate() {
            let line_height = self.line_height();
            if pt.y >= *y && pt.y < *y + line_height {
                chosen = ix;
                break;
            }
            if pt.y >= *y {
                chosen = ix;
            }
        }

        let (line, _y, start) = &state.lines[chosen];
        let x = pt.x - bounds.left();
        let line_index = line.index_for_x(x).unwrap_or(line.len());
        self.clamp_boundary(*start + line_index)
    }

    fn select_all(&mut self, _: &CodeSelectAll, _: &mut Window, cx: &mut Context<Self>) {
        let changed = with_selectable_state(&self.id, |state| {
            let changed = state.selected_range != (0..self.code.len()) || state.selection_reversed;
            state.selected_range = 0..self.code.len();
            state.selection_reversed = false;
            changed
        });
        if changed {
            cx.notify();
        }
    }

    fn copy(&mut self, _: &CodeCopy, _: &mut Window, cx: &mut Context<Self>) {
        let selected_range = selectable_state_snapshot(&self.id).selected_range;
        if !selected_range.is_empty() {
            cx.write_clipboard(
                gpui::ClipboardKind::Standard,
                ClipboardItem::new_string(self.code[selected_range].to_string()),
            );
        }
    }

    fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.focus(&self.focus_handle, cx);
        let preserve_other_selections = event.modifiers.control || event.modifiers.platform;
        let cleared_other_selection = if preserve_other_selections {
            false
        } else {
            clear_other_selectable_code_states(&self.id)
        };
        let idx = self.index_for_point(event.position);
        let changed = with_selectable_state(&self.id, |state| {
            let was_selecting = state.selecting;
            state.selecting = true;
            if event.modifiers.shift {
                self.select_to(state, idx) || !was_selecting
            } else if event.click_count >= 3 {
                let changed = state.selected_range != (0..self.code.len())
                    || state.selection_reversed
                    || !was_selecting;
                state.selected_range = 0..self.code.len();
                state.selection_reversed = false;
                changed
            } else if event.click_count == 2 {
                let range = self.word_range_at(idx);
                let changed =
                    state.selected_range != range || state.selection_reversed || !was_selecting;
                state.selected_range = range;
                state.selection_reversed = false;
                changed
            } else {
                self.move_to(state, idx) || !was_selecting
            }
        });
        if cleared_other_selection {
            window.refresh();
        }
        if changed || cleared_other_selection {
            cx.notify();
        }
    }

    fn on_mouse_move(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        let dragging = event.pressed_button == Some(MouseButton::Left);
        let idx = dragging.then(|| self.index_for_point(event.position));
        let changed = with_selectable_state(&self.id, |state| {
            if !dragging {
                let changed = state.selecting;
                state.selecting = false;
                changed
            } else if state.selecting {
                self.select_to(state, idx.unwrap_or(self.code.len()))
            } else {
                false
            }
        });
        if changed {
            cx.notify();
        }
    }

    fn on_mouse_up(&mut self, _: &MouseUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        let changed = with_selectable_state(&self.id, |state| {
            let changed = state.selecting;
            state.selecting = false;
            changed
        });
        if changed {
            cx.notify();
        }
    }

    fn clear_selection(&mut self, cx: &mut Context<Self>) {
        if clear_selectable_code_state_for(&self.id) {
            cx.notify();
        }
    }

    fn word_range_at(&self, idx: usize) -> Range<usize> {
        let text = self.code.as_ref();
        if text.is_empty() {
            return 0..0;
        }
        let idx = self.clamp_boundary(idx);
        let mut start = idx;
        while start > 0 {
            let prev = self.prev_char(start);
            let ch = text[prev..start].chars().next().unwrap_or(' ');
            if !ch.is_alphanumeric() && ch != '_' {
                break;
            }
            start = prev;
        }
        let mut end = idx;
        while end < text.len() {
            let next = self.next_char(end);
            let ch = text[end..next].chars().next().unwrap_or(' ');
            if !ch.is_alphanumeric() && ch != '_' {
                break;
            }
            end = next;
        }
        start..end
    }

    fn prev_char(&self, offset: usize) -> usize {
        if offset == 0 {
            return 0;
        }
        let mut prev = offset - 1;
        while prev > 0 && !self.code.is_char_boundary(prev) {
            prev -= 1;
        }
        prev
    }

    fn next_char(&self, offset: usize) -> usize {
        if offset >= self.code.len() {
            return self.code.len();
        }
        let mut next = offset + 1;
        while next < self.code.len() && !self.code.is_char_boundary(next) {
            next += 1;
        }
        next
    }

    fn font_size(&self) -> Pixels {
        px(self.theme.font_size.md)
    }

    fn line_height(&self) -> Pixels {
        px(self.theme.font_size.md * 1.7)
    }

    fn ensure_layout(&mut self, window: &mut Window) -> Arc<SelectableCodeLayout> {
        if let Some(layout) = self.layout.as_ref() {
            return layout.clone();
        }

        let layout = Arc::new(build_code_layout(
            self.code.as_ref(),
            &self.runs,
            self.font_size(),
            self.line_height(),
            window,
        ));
        self.layout = Some(layout.clone());
        layout
    }
}

impl Focusable for SelectableCodeText {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

struct SelectableCodeElement {
    id: ElementId,
    input: Entity<SelectableCodeText>,
}

struct SelectableCodePrepaint {
    layout: Arc<SelectableCodeLayout>,
    selection: Vec<PaintQuad>,
    hitbox: gpui::Hitbox,
}

impl Element for SelectableCodeElement {
    type RequestLayoutState = Arc<SelectableCodeLayout>;
    type PrepaintState = SelectableCodePrepaint;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Arc<SelectableCodeLayout>) {
        let layout = self
            .input
            .update(cx, |input, _| input.ensure_layout(window));
        let mut style = Style::default();
        style.size.width = layout.width.into();
        style.min_size.width = relative(1.).into();
        style.size.height = layout.height.into();
        (window.request_layout(style, [], cx), layout)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut Arc<SelectableCodeLayout>,
        window: &mut Window,
        cx: &mut App,
    ) -> SelectableCodePrepaint {
        let input = self.input.read(cx);
        let line_height = input.line_height();
        let mut state_lines = Vec::new();
        let mut selection_quads = Vec::new();
        let selected_range = selectable_state_snapshot(&input.id).selected_range;

        for line in &layout.lines {
            let y = bounds.top() + line.y;
            if !selected_range.is_empty() {
                let line_end = line.start + line.shaped.len();
                let start = selected_range.start.max(line.start);
                let end = selected_range.end.min(line_end);
                if start < end {
                    let x_start = line.shaped.x_for_index(start - line.start);
                    let x_end = line.shaped.x_for_index(end - line.start);
                    selection_quads.push(fill(
                        Bounds::new(
                            point(bounds.left() + x_start, y),
                            size(x_end - x_start, line_height),
                        ),
                        input.theme.primary.base.opacity(0.28),
                    ));
                }
            }

            state_lines.push((line.shaped.clone(), y, line.start));
        }

        let hitbox = window.insert_hitbox(bounds, gpui::HitboxBehavior::Normal);
        set_selectable_layout_state(&input.id, state_lines, bounds);

        SelectableCodePrepaint {
            layout: layout.clone(),
            selection: selection_quads,
            hitbox,
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Arc<SelectableCodeLayout>,
        prepaint: &mut SelectableCodePrepaint,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus_handle = self.input.read(cx).focus_handle.clone();
        window.set_cursor_style(gpui::CursorStyle::IBeam, &prepaint.hitbox);

        let input = self.input.clone();
        let focus_handle_for_down = focus_handle.clone();
        let hitbox = prepaint.hitbox.clone();
        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
            if phase.capture()
                && event.button == MouseButton::Left
                && !bounds.contains(&event.position)
            {
                let input_id = input.read(cx).id.clone();
                if clear_selectable_code_state_for(&input_id) {
                    window.refresh();
                }
            }
            if phase.bubble() && event.button == MouseButton::Left && hitbox.is_hovered(window) {
                window.focus(&focus_handle_for_down, cx);
                window.capture_pointer(hitbox.id);
                input.update(cx, |input, cx| input.on_mouse_down(event, window, cx));
                cx.stop_propagation();
            }
        });

        let input = self.input.clone();
        let hitbox = prepaint.hitbox.clone();
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
            if phase.capture() && hitbox.is_hovered(window) {
                input.update(cx, |input, cx| input.on_mouse_move(event, cx));
            }
        });

        let input = self.input.clone();
        let hitbox = prepaint.hitbox.clone();
        window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
            if phase.capture() && event.button == MouseButton::Left && hitbox.is_hovered(window) {
                input.update(cx, |input, cx| input.on_mouse_up(event, window, cx));
            }
        });

        for selection in prepaint.selection.drain(..) {
            window.paint_quad(selection);
        }

        for line in &prepaint.layout.lines {
            let _ = line.shaped.paint(
                point(bounds.left(), bounds.top() + line.y),
                self.input.read(cx).line_height(),
                gpui::TextAlign::Left,
                None,
                window,
                cx,
            );
        }
    }
}

impl Render for SelectableCodeText {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        cx.on_blur(&self.focus_handle, window, |this, _, cx| {
            this.clear_selection(cx);
        })
        .detach();

        let root = div()
            .id(element_id(format!("{}-selectable", self.id)))
            .key_context("CodeBlock")
            .track_focus(&self.focus_handle(cx))
            .cursor_text()
            .on_action(cx.listener(Self::select_all))
            .on_action(cx.listener(Self::copy));
        #[cfg(test)]
        let root = root.debug_selector({
            let selector = format!("{}-content", self.id);
            move || selector
        });
        root.child(SelectableCodeElement {
            id: element_id(format!("{}-text", self.id)),
            input: cx.entity(),
        })
    }
}

fn build_code_layout(
    code: &str,
    runs: &[TextRun],
    font_size: Pixels,
    line_height: Pixels,
    window: &mut Window,
) -> SelectableCodeLayout {
    let mut max_width = px(1.0);
    let mut offset = 0;
    let mut y = px(0.0);
    let mut lines = Vec::new();
    for line in code_lines(code) {
        let line_len = line.len();
        let line_runs = slice_runs(runs, offset, offset + line_len);
        let shaped = window.text_system().shape_line(
            SharedString::from(line.to_string()),
            font_size,
            &line_runs,
            None,
        );
        max_width = max_width.max(shaped.width);
        lines.push(SelectableCodeLine {
            shaped,
            start: offset,
            y,
        });
        offset += line_len + 1;
        y += line_height;
    }

    SelectableCodeLayout {
        height: line_height * lines.len() as f32,
        lines,
        width: max_width,
    }
}

fn hash_code_text(text: &str) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    text.hash(&mut hasher);
    hasher.finish()
}

fn code_lines(text: &str) -> impl Iterator<Item = &str> {
    text.strip_suffix('\n').unwrap_or(text).split('\n')
}

fn slice_runs(runs: &[TextRun], start: usize, end: usize) -> Vec<TextRun> {
    let mut sliced = Vec::new();
    let mut offset = 0;
    for run in runs {
        let run_start = offset;
        let run_end = offset + run.len;
        let overlap_start = start.max(run_start);
        let overlap_end = end.min(run_end);
        if overlap_start < overlap_end {
            sliced.push(TextRun {
                len: overlap_end - overlap_start,
                ..run.clone()
            });
        }
        offset = run_end;
        if offset >= end {
            break;
        }
    }
    if sliced.is_empty() && start == end {
        return sliced;
    }
    sliced
}

fn rgb(hex: u32) -> Hsla {
    Rgba {
        r: ((hex >> 16) & 0xff) as f32 / 255.0,
        g: ((hex >> 8) & 0xff) as f32 / 255.0,
        b: (hex & 0xff) as f32 / 255.0,
        a: 1.0,
    }
    .into()
}

#[cfg(test)]
mod layout_tests;

#[cfg(test)]
mod tests {
    use super::*;

    struct CopyPage {
        before: FocusHandle,
        after: FocusHandle,
        code: SharedString,
        copyable: bool,
        selectable: bool,
        inline: bool,
        copies: std::rc::Rc<std::cell::RefCell<Vec<String>>>,
        parent_activations: std::rc::Rc<std::cell::Cell<usize>>,
    }

    impl Render for CopyPage {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let copies = self.copies.clone();
            let parent_activations = self.parent_activations.clone();
            div()
                .flex()
                .flex_col()
                .w(px(360.0))
                .on_key_down(move |event, window, cx| {
                    if event.keystroke.key == "tab" {
                        if event.keystroke.modifiers.shift {
                            window.focus_prev(cx);
                        } else {
                            window.focus_next(cx);
                        }
                    } else if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                        parent_activations.set(parent_activations.get() + 1);
                    }
                })
                .child(div().id("before-copy").track_focus(&self.before))
                .child(
                    CodeBlock::new(self.code.clone())
                        .id("keyboard-code")
                        .copyable(self.copyable)
                        .selectable(self.selectable)
                        .format(if self.inline {
                            CodeFormat::Inline
                        } else {
                            CodeFormat::Block
                        })
                        .on_copy(move |code, _, _| copies.borrow_mut().push(code.to_owned())),
                )
                .child(div().id("after-copy").track_focus(&self.after))
        }
    }

    #[test]
    fn copy_button_tab_activation_preserves_payload_callback_and_identity()
    -> Result<(), Box<dyn std::error::Error>> {
        for selectable in [false, true] {
            let mut app = gpui::TestAppContext::single();
            app.update(crate::init_liora);
            let before = app.update(|cx| cx.focus_handle().tab_stop(true));
            let after = app.update(|cx| cx.focus_handle().tab_stop(true));
            let copies = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
            let parent_activations = std::rc::Rc::new(std::cell::Cell::new(0));
            let handle = app.add_window(|_, _| CopyPage {
                before: before.clone(),
                after: after.clone(),
                code: "first 🦀\nsecond line\n".into(),
                copyable: true,
                selectable,
                inline: false,
                copies: copies.clone(),
                parent_activations: parent_activations.clone(),
            });
            let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
            window.update(|window, cx| {
                window.draw(cx);
                before.focus(window, cx);
                window.draw(cx);
            });
            window.simulate_keystrokes("tab");
            let owner = window
                .update(|window, cx| window.focused(cx))
                .ok_or("copy focus missing")?;
            assert_ne!(owner, before, "Tab must reach Copy");
            assert_ne!(owner, after, "Tab must not skip Copy");

            let mut expected_copies = Vec::new();
            for (index, key) in ["enter", "space"].into_iter().enumerate() {
                let payload = format!("updated {index} 🦀\nsecond line\n");
                handle.update(&mut window, |page, _, cx| {
                    page.code = payload.clone().into();
                    cx.notify();
                })?;
                window.update(|window, cx| {
                    window.draw(cx);
                    assert_eq!(window.focused(cx), Some(owner.clone()));
                    cx.write_clipboard(
                        gpui::ClipboardKind::Standard,
                        ClipboardItem::new_string("sentinel".to_owned()),
                    );
                });
                window.simulate_event(crate::gpui_compat::key_down(key));
                assert_eq!(copies.borrow().len(), index, "keydown must not copy");
                window.update(|window, cx| {
                    window.refresh();
                    window.draw(cx);
                    let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os)?;
                    window.dispatch_event(
                        gpui::PlatformInput::KeyUp(gpui::KeyUpEvent {
                            keystroke: keystroke.clone(),
                        }),
                        cx,
                    );
                    assert_eq!(
                        cx.read_clipboard(gpui::ClipboardKind::Standard)
                            .and_then(|item| item.text()),
                        Some(payload.clone())
                    );
                    window.dispatch_event(
                        gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                        cx,
                    );
                    Ok::<_, Box<dyn std::error::Error>>(())
                })?;
                expected_copies.push(payload);
                assert_eq!(*copies.borrow(), expected_copies);
                assert_eq!(
                    parent_activations.get(),
                    0,
                    "activation must not reach parent shortcuts"
                );
            }

            for key in ["ctrl-enter", "shift-space", "alt-enter"] {
                window.simulate_event(crate::gpui_compat::key_down(key));
                window.update(|window, cx| {
                    let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os)?;
                    window.dispatch_event(
                        gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                        cx,
                    );
                    Ok::<_, Box<dyn std::error::Error>>(())
                })?;
            }
            assert_eq!(
                *copies.borrow(),
                expected_copies,
                "modified activation must not copy"
            );
            assert_eq!(
                parent_activations.get(),
                3,
                "modified shortcuts must reach the parent"
            );

            window.update(|window, cx| {
                window.draw(cx);
                cx.write_clipboard(
                    gpui::ClipboardKind::Standard,
                    ClipboardItem::new_string("pointer sentinel".to_owned()),
                );
            });
            let copy_bounds = window
                .debug_bounds("code-block-copy")
                .ok_or("copy bounds missing")?;
            window.simulate_click(copy_bounds.center(), gpui::Modifiers::none());
            expected_copies.push("updated 1 🦀\nsecond line\n".to_owned());
            assert_eq!(
                *copies.borrow(),
                expected_copies,
                "pointer must copy exactly once"
            );
            window.update(|_, cx| {
                assert_eq!(
                    cx.read_clipboard(gpui::ClipboardKind::Standard)
                        .and_then(|item| item.text()),
                    expected_copies.last().cloned()
                );
            });

            window.simulate_keystrokes("tab");
            window.update(|window, cx| {
                assert!(after.is_focused(window));
                window.draw(cx);
            });
            window.simulate_keystrokes("shift-tab");
            window.update(|window, cx| {
                assert_eq!(window.focused(cx), Some(owner.clone()));
                window.draw(cx);
            });
            window.simulate_keystrokes("shift-tab");
            window.update(|window, _| assert!(before.is_focused(window)));
            app.quit();
        }
        Ok(())
    }

    #[test]
    fn hidden_copy_buttons_do_not_receive_tab_or_finish_pending_activation()
    -> Result<(), Box<dyn std::error::Error>> {
        for inline in [false, true] {
            let mut app = gpui::TestAppContext::single();
            app.update(crate::init_liora);
            let before = app.update(|cx| cx.focus_handle().tab_stop(true));
            let after = app.update(|cx| cx.focus_handle().tab_stop(true));
            let copies = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
            let handle = app.add_window(|_, _| CopyPage {
                before: before.clone(),
                after: after.clone(),
                code: "hidden copy".into(),
                copyable: true,
                selectable: false,
                inline: false,
                copies: copies.clone(),
                parent_activations: Default::default(),
            });
            let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
            window.update(|window, cx| {
                window.draw(cx);
                before.focus(window, cx);
                window.draw(cx);
            });
            window.simulate_keystrokes("tab");
            window.update(|window, cx| {
                assert!(!after.is_focused(window), "visible Copy must be reachable");
                window.draw(cx);
            });
            window.simulate_event(crate::gpui_compat::key_down("space"));
            handle.update(&mut window, |page, _, cx| {
                page.inline = inline;
                page.copyable = inline;
                cx.notify();
            })?;
            window.update(|window, cx| {
                window.draw(cx);
                cx.write_clipboard(
                    gpui::ClipboardKind::Standard,
                    ClipboardItem::new_string("unchanged".to_owned()),
                );
                let keystroke = gpui::Keystroke::parse_with_os("space", cx.platform_info().os)?;
                window.dispatch_event(
                    gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                    cx,
                );
                assert_eq!(
                    cx.read_clipboard(gpui::ClipboardKind::Standard)
                        .and_then(|item| item.text()),
                    Some("unchanged".to_owned())
                );
                before.focus(window, cx);
                window.draw(cx);
                Ok::<_, Box<dyn std::error::Error>>(())
            })?;
            window.simulate_keystrokes("tab");
            window.update(|window, _| {
                assert!(
                    after.is_focused(window),
                    "hidden Copy must not be a tab stop"
                )
            });
            assert!(copies.borrow().is_empty());
            app.quit();
        }
        Ok(())
    }

    #[test]
    fn language_labels_parse_common_aliases() {
        assert_eq!(CodeLanguage::from_label("rs"), CodeLanguage::Rust);
        assert_eq!(CodeLanguage::from_label("bash"), CodeLanguage::Shell);
        assert_eq!(CodeLanguage::from_label("tsx"), CodeLanguage::TypeScript);
        assert_eq!(CodeLanguage::from_label("unknown"), CodeLanguage::PlainText);
    }

    #[cfg(not(feature = "syntax-highlighting"))]
    #[test]
    fn plain_code_keeps_utf8_byte_ranges_for_selection() {
        // A single run must cover every byte, including line breaks and multibyte glyphs.
        let theme = liora_theme::Theme::light();
        let code = "let name = \"猫\";\n";
        let runs = language_runs(
            code,
            CodeLanguage::Rust,
            resolve_code_theme(CodeTheme::Auto, &theme),
            &theme,
            &"Monospace".into(),
            None,
            true,
        );
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].len, code.len());
    }

    #[cfg(feature = "syntax-highlighting")]
    #[test]
    fn syntect_highlighter_generates_multiple_styled_runs_for_rust() {
        let theme = liora_theme::Theme::light();
        let code_theme = resolve_code_theme(CodeTheme::Auto, &theme);
        let code_family = SharedString::from("Monospace");
        let runs = language_runs(
            "fn main() { let n = 42; // ok\n println!(\"hi\"); }",
            CodeLanguage::Rust,
            code_theme,
            &theme,
            &code_family,
            None,
            true,
        );

        assert!(runs.len() > 3);
        assert_eq!(runs.iter().map(|run| run.len).sum::<usize>(), 48);
        assert!(runs.iter().any(|run| run.color != code_text(code_theme)));
    }

    #[cfg(feature = "syntax-highlighting")]
    #[test]
    fn themes_resolve_to_distinct_syntect_and_surface_palettes() {
        let light = liora_theme::Theme::light();
        let dark = liora_theme::Theme::dark();

        assert_eq!(
            resolve_code_theme(CodeTheme::Auto, &light),
            ResolvedCodeTheme {
                theme: CodeTheme::BrandLight,
                mode: CodeThemeMode::Light
            }
        );
        assert_eq!(
            resolve_code_theme(CodeTheme::Auto, &dark),
            ResolvedCodeTheme {
                theme: CodeTheme::BrandDark,
                mode: CodeThemeMode::Dark
            }
        );
        assert_ne!(
            syntect_theme(ResolvedCodeTheme {
                theme: CodeTheme::BrandLight,
                mode: CodeThemeMode::Light,
            })
            .settings
            .background,
            syntect_theme(ResolvedCodeTheme {
                theme: CodeTheme::BrandDark,
                mode: CodeThemeMode::Dark,
            })
            .settings
            .background
        );
        assert_ne!(
            code_surface(ResolvedCodeTheme {
                theme: CodeTheme::BrandLight,
                mode: CodeThemeMode::Light,
            }),
            code_surface(ResolvedCodeTheme {
                theme: CodeTheme::BrandDark,
                mode: CodeThemeMode::Dark,
            })
        );
    }

    #[test]
    fn cached_highlight_runs_reuses_render_runs_for_same_code_and_theme() {
        let theme = liora_theme::Theme::light();
        let code_theme = resolve_code_theme(CodeTheme::Auto, &theme);
        let code_family = SharedString::from("Monospace");
        let first = cached_highlight_runs(
            "let cached = true;",
            CodeLanguage::Rust,
            CodeHighlighter::Syntect,
            code_theme,
            &theme,
            &code_family,
            None,
            true,
        );
        let second = cached_highlight_runs(
            "let cached = true;",
            CodeLanguage::Rust,
            CodeHighlighter::Syntect,
            code_theme,
            &theme,
            &code_family,
            None,
            true,
        );

        assert_eq!(first, second);
    }

    #[test]
    fn cached_highlight_runs_share_arc_storage_for_block_layouts() {
        let theme = liora_theme::Theme::light();
        let code_theme = resolve_code_theme(CodeTheme::Auto, &theme);
        let code_family = SharedString::from("Monospace");
        let (_, first) = cached_highlight_runs_with_key(
            "fn shared_runs() { println!(\"cache\"); }",
            CodeLanguage::Rust,
            CodeHighlighter::Syntect,
            code_theme,
            &theme,
            &code_family,
            None,
            true,
        );
        let (_, second) = cached_highlight_runs_with_key(
            "fn shared_runs() { println!(\"cache\"); }",
            CodeLanguage::Rust,
            CodeHighlighter::Syntect,
            code_theme,
            &theme,
            &code_family,
            None,
            true,
        );

        assert!(Arc::ptr_eq(&first, &second));
    }

    #[test]
    fn highlight_cache_evicts_incrementally_without_clearing_all_runs() {
        let mut cache = HighlightCache::default();
        let theme = liora_theme::Theme::light();
        let code_theme = resolve_code_theme(CodeTheme::Auto, &theme);
        let code_family = SharedString::from("Monospace");
        let first_key = HighlightCacheKey::new(
            "let item_0 = 0;",
            CodeLanguage::Rust,
            CodeHighlighter::Syntect,
            code_theme,
            true,
            &theme,
            &code_family,
            None,
        );
        let last_key = HighlightCacheKey::new(
            "let item_256 = 256;",
            CodeLanguage::Rust,
            CodeHighlighter::Syntect,
            code_theme,
            true,
            &theme,
            &code_family,
            None,
        );

        for index in 0..=HIGHLIGHT_CACHE_CAPACITY {
            let text = format!("let item_{index} = {index};");
            let key = HighlightCacheKey::new(
                &text,
                CodeLanguage::Rust,
                CodeHighlighter::Syntect,
                code_theme,
                true,
                &theme,
                &code_family,
                None,
            );
            cache.insert(
                key,
                HighlightRuns::from(vec![
                    base_style(&theme, code_theme, &code_family, None, true).to_run(text.len()),
                ]),
            );
        }

        assert_eq!(cache.runs.len(), HIGHLIGHT_CACHE_CAPACITY);
        assert!(!cache.runs.contains_key(&first_key));
        assert!(cache.runs.contains_key(&last_key));
    }

    fn draw_frame(window: &mut gpui::VisualTestContext) {
        window.update(|window, cx| {
            window.refresh();
            window.draw(cx);
        });
    }

    fn draw_until_selector(
        window: &mut gpui::VisualTestContext,
        selector: &'static str,
    ) -> Result<Bounds<Pixels>, Box<dyn std::error::Error>> {
        for _ in 0..40 {
            draw_frame(window);
            window.run_until_parked();
            draw_frame(window);
            if let Some(bounds) = window.debug_bounds(selector) {
                return Ok(bounds);
            }
        }
        Err(format!("code block selector {selector} did not render").into())
    }

    fn painted_selection_quads(window: &mut gpui::VisualTestContext) -> usize {
        window.update(|window, cx| {
            let selection = cx.global::<Config>().theme.primary.base.opacity(0.28);
            window
                .painted_quads()
                .iter()
                .filter(|quad| quad.background.as_solid() == Some(selection))
                .count()
        })
    }

    struct SelectionPage {
        code: SharedString,
        selectable: bool,
    }

    impl Render for SelectionPage {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().flex().flex_col().w(px(520.0)).gap_2().child(
                CodeBlock::new(self.code.clone())
                    .id("selection-block")
                    .copyable(false)
                    .selectable(self.selectable),
            )
        }
    }

    #[test]
    fn selectable_code_drag_double_click_select_all_and_copy()
    -> Result<(), Box<dyn std::error::Error>> {
        let code = "alpha beta 🦀\ngamma_delta 42\n";
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let handle = app.add_window(|_, _| SelectionPage {
            code: code.into(),
            selectable: true,
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        let content = draw_until_selector(&mut window, "selection-block-content")?;
        let (line_height, drag_start_x, line_width, second_line_x) = window.update(|window, cx| {
            let theme = cx.global::<Config>().theme.clone();
            let code_theme = resolve_code_theme(CodeTheme::Auto, &theme);
            let code_family = code_font_family(cx);
            let code_weight = code_font_weight(cx);
            let runs = language_runs(
                code,
                CodeLanguage::PlainText,
                code_theme,
                &theme,
                &code_family,
                code_weight,
                true,
            );
            let layout = build_code_layout(
                code,
                &runs,
                px(theme.font_size.md),
                px(theme.font_size.md * 1.7),
                window,
            );
            let first = &layout.lines[0];
            let second = &layout.lines[1];
            (
                px(theme.font_size.md * 1.7),
                first.shaped.x_for_index(6),
                first.shaped.width,
                second.shaped.x_for_index(2),
            )
        });

        let drag_y = content.top() + line_height * 0.5;
        let drag_start = point(content.left() + drag_start_x + px(1.0), drag_y);
        let drag_end = point(content.left() + line_width + px(2.0), drag_y);
        window.simulate_mouse_move(drag_start, None, gpui::Modifiers::none());
        window.simulate_mouse_down(drag_start, MouseButton::Left, gpui::Modifiers::none());
        window.simulate_mouse_move(drag_end, Some(MouseButton::Left), gpui::Modifiers::none());
        window.simulate_mouse_up(drag_end, MouseButton::Left, gpui::Modifiers::none());
        draw_frame(&mut window);
        window.simulate_keystrokes("ctrl-c");
        assert_eq!(
            window.update(|_, cx| cx
                .read_clipboard(gpui::ClipboardKind::Standard)
                .and_then(|item| item.text())),
            Some("beta 🦀".to_owned()),
            "pointer drag must copy the exact selected bytes"
        );

        let word_position = point(
            content.left() + second_line_x + px(1.0),
            content.top() + line_height * 1.5,
        );
        window.simulate_event(MouseDownEvent {
            position: word_position,
            button: MouseButton::Left,
            click_count: 2,
            ..Default::default()
        });
        window.simulate_event(MouseUpEvent {
            position: word_position,
            button: MouseButton::Left,
            click_count: 2,
            ..Default::default()
        });
        draw_frame(&mut window);
        window.simulate_keystrokes("ctrl-c");
        assert_eq!(
            window.update(|_, cx| cx
                .read_clipboard(gpui::ClipboardKind::Standard)
                .and_then(|item| item.text())),
            Some("gamma_delta".to_owned()),
            "double click must copy the word under the pointer"
        );

        window.simulate_keystrokes("ctrl-a ctrl-c");
        assert_eq!(
            window.update(|_, cx| cx
                .read_clipboard(gpui::ClipboardKind::Standard)
                .and_then(|item| item.text())),
            Some(code.to_owned()),
            "ctrl-a/ctrl-c must copy the original source including trailing newline"
        );
        draw_frame(&mut window);
        assert_eq!(
            painted_selection_quads(&mut window),
            2,
            "select-all must paint one selection quad per code line"
        );
        app.quit();
        Ok(())
    }

    #[test]
    fn nonselectable_code_ignores_pointer_selection_and_copy()
    -> Result<(), Box<dyn std::error::Error>> {
        let code = "alpha beta";
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let handle = app.add_window(|_, _| SelectionPage {
            code: code.into(),
            selectable: false,
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        let content = draw_until_selector(&mut window, "code-block-viewport")?;
        let (line_height, start_x, line_width) = window.update(|window, cx| {
            let theme = cx.global::<Config>().theme.clone();
            let code_theme = resolve_code_theme(CodeTheme::Auto, &theme);
            let code_family = code_font_family(cx);
            let code_weight = code_font_weight(cx);
            let runs = language_runs(
                code,
                CodeLanguage::PlainText,
                code_theme,
                &theme,
                &code_family,
                code_weight,
                true,
            );
            let layout = build_code_layout(
                code,
                &runs,
                px(theme.font_size.md),
                px(theme.font_size.md * 1.7),
                window,
            );
            let line = &layout.lines[0];
            (
                px(theme.font_size.md * 1.7),
                line.shaped.x_for_index(6),
                line.shaped.width,
            )
        });
        let y = content.top() + line_height * 0.5;
        let start = point(content.left() + start_x + px(1.0), y);
        let end = point(content.left() + line_width + px(2.0), y);
        window.update(|_, cx| {
            cx.write_clipboard(
                gpui::ClipboardKind::Standard,
                ClipboardItem::new_string("sentinel".to_owned()),
            )
        });
        window.simulate_mouse_move(start, None, gpui::Modifiers::none());
        window.simulate_mouse_down(start, MouseButton::Left, gpui::Modifiers::none());
        window.simulate_mouse_move(end, Some(MouseButton::Left), gpui::Modifiers::none());
        window.simulate_mouse_up(end, MouseButton::Left, gpui::Modifiers::none());
        draw_frame(&mut window);
        window.simulate_keystrokes("ctrl-c");
        assert_eq!(
            window.update(|_, cx| cx
                .read_clipboard(gpui::ClipboardKind::Standard)
                .and_then(|item| item.text())),
            Some("sentinel".to_owned()),
            "nonselectable CodeBlock must preserve the existing clipboard"
        );
        assert_eq!(painted_selection_quads(&mut window), 0);
        app.quit();
        Ok(())
    }
}
