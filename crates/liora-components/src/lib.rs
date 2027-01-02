//! Liora's public GPUI component prelude.
//!
//! `liora-components` exports the visual and interactive controls used by
//! native host applications: form controls, overlays, navigation,
//! data display, charts, code blocks/editors, virtualized data views, and small
//! utility widgets.
//!
//! ## Application setup
//!
//! A GPUI app should initialize Liora once during application startup:
//!
//! ```no_run
//! use gpui::App;
//! use liora_components::init_liora;
//!
//! fn setup(cx: &mut App) {
//!     init_liora(cx);
//! }
//! ```
//!
//! The high-level `liora_components::init_liora(cx)` entry point initializes
//! Liora core/theme state, global component services, and the app-level key
//! bindings needed by inputs, text/code selection, overlays, Preview, Tour, and
//! picker popups. Use `liora_components::init_liora_with_mode(...)` for an
//! explicit Light or Dark startup mode.
//!
//! ## Stateful controls
//!
//! Controls with focus, selection, open state, or text value should normally be
//! stored as `gpui::Entity<T>` fields in a parent view. This preserves state
//! across GPUI renders. Host applications should keep these entities in their own view state.
//!
//! ## Architecture boundary
//!
//! Liora components render native GPUI element trees. This crate does not require
//! Tauri, WebView, HTML/CSS, DOM, or a browser runtime.

// Keep module access and prelude exports behind the same feature.
pub mod accessible;
pub mod accordion;
pub mod affix;
pub mod alert;
pub mod anchor;
#[cfg(feature = "charts")]
pub mod area_chart;
pub mod autocomplete;
pub mod avatar;
pub mod backtop;
pub mod badge;
#[cfg(feature = "charts")]
pub mod bar_chart;
pub mod breadcrumb;
pub mod button;
pub mod button_group;
pub mod calendar;
pub mod candidate_bar;
#[cfg(feature = "charts")]
pub mod candlestick_chart;
pub mod card;
pub mod carousel;
pub mod cascader;
#[cfg(feature = "charts")]
pub mod chart;
#[cfg(feature = "charts")]
mod chart_frame;
#[cfg(feature = "charts")]
pub mod chart_scale;
#[cfg(feature = "charts")]
pub mod chart_shape;
pub mod checkbox;
pub mod checkbox_group;
pub mod clipboard;
pub mod code_block;
#[cfg(feature = "code-editor")]
pub mod code_editor;
pub mod col;
pub mod collapse;
pub mod color_picker;
pub mod command_palette;
pub mod composer;
pub mod container;
pub mod copy_button;
pub mod date_picker;
pub mod date_time_picker;
pub mod descriptions;
pub mod dialog;
pub mod diff_view;
pub mod divider;
pub mod dock_layout;
pub mod draggable;
pub mod drawer;
pub mod dropdown;
pub mod dropdown_button;
pub mod emoji_picker;
pub mod empty;
pub mod find_bar;
pub mod flex;
pub mod focus_trap;
pub mod form;
pub(crate) mod gpui_compat;
pub mod grid;
pub mod group_box;
pub mod heat_bar;
pub mod highlighted_text;
pub mod horizontal_list;
pub mod hotkey_input;
pub mod hover_card;
pub mod image;
pub mod input;
pub mod input_number;
pub mod input_tag;
pub mod kbd;
pub mod label;
pub mod layout_helpers;
#[cfg(feature = "charts")]
pub mod line_chart;
#[cfg(feature = "charts")]
mod line_chart_stream;
pub mod link;
pub mod list;
pub mod loading;
#[cfg(feature = "markdown")]
pub mod markdown;
pub mod mention;
pub mod menu;
pub mod message;
pub mod message_box;
pub mod motion;
pub mod navigation_menu;
pub mod notification;
pub mod operation;
pub mod otp_input;
pub mod page_header;
pub mod pagination;
pub mod paragraph;
#[cfg(test)]
mod path_test_support;
#[cfg(feature = "pdf")]
pub mod pdf_reader;
#[cfg(feature = "charts")]
pub mod pie_chart;
pub mod popconfirm;
pub mod popover;
pub mod portal_layer;
pub mod preview;
pub mod progress;
#[cfg(feature = "qrcode")]
pub mod qr_code;
pub mod radio;
pub mod radio_group;
#[cfg(feature = "charts")]
pub mod range_navigator;
pub mod rate;
pub mod result;
pub mod row;
pub mod scrollable_mask;
pub mod scrollbar;
pub mod searchable_list;
pub mod segment_ratio_bar;
pub mod segmented;
pub mod select;
pub mod selectable_text;
pub mod selectable_text_group;
pub mod settings;
pub mod shell;
pub mod sidebar;
pub mod signal_meter;
pub mod skeleton;
pub mod slider;
pub mod space;
#[cfg(feature = "charts")]
pub mod sparkline;
pub mod spinner;
pub mod splitter;
pub mod statistic;
pub mod status_bar;
pub mod steps;
pub mod switch;
pub mod table;
pub mod tabs;
pub mod tag;
#[cfg(feature = "terminal")]
pub mod terminal;
pub mod text;
pub mod textarea;
pub mod time_picker;
pub mod timeline;
pub mod timer;
pub mod title;
pub mod titlebar;
pub mod todo;
pub mod toolbar;
pub mod tooltip;
pub mod tour;
pub mod transcript;
pub mod transfer;
pub mod tree;
pub mod tree_select;
#[cfg(feature = "charts")]
pub mod treemap;
pub mod upload;
pub mod virtualized_list;
pub mod virtualized_table;
pub mod virtualized_tree;
pub mod watermark;
pub mod window_frame;

pub use accessible::*;
pub use accordion::*;
pub use affix::*;
pub use alert::*;
pub use anchor::*;
#[cfg(feature = "charts")]
pub use area_chart::*;
pub use autocomplete::*;
pub use avatar::*;
pub use backtop::*;
pub use badge::*;
#[cfg(feature = "charts")]
pub use bar_chart::*;
pub use breadcrumb::*;
pub use button::*;
pub use button_group::*;
pub use calendar::*;
pub use candidate_bar::*;
#[cfg(feature = "charts")]
pub use candlestick_chart::*;
pub use card::*;
pub use carousel::*;
pub use cascader::*;
#[cfg(feature = "charts")]
pub use chart::*;
#[cfg(feature = "charts")]
pub use chart_scale::*;
#[cfg(feature = "charts")]
pub use chart_shape::*;
pub use checkbox::*;
pub use checkbox_group::*;
pub use clipboard::*;
pub use code_block::*;
#[cfg(feature = "code-editor")]
pub use code_editor::*;
pub use col::*;
pub use collapse::*;
pub use color_picker::*;
pub use command_palette::*;
pub use composer::{
    Composer, ComposerAttachment, ComposerCandidate, ComposerDraft, ComposerEvent,
    ComposerReference,
};
pub use container::*;
pub use copy_button::*;
pub use date_picker::*;
pub use date_time_picker::*;
pub use descriptions::*;
pub use dialog::*;
pub use diff_view::*;
pub use divider::*;
pub use dock_layout::*;
pub use draggable::*;
pub use drawer::*;
pub use dropdown::*;
pub use dropdown_button::*;
pub use emoji_picker::*;
pub use empty::*;
pub use find_bar::*;
pub use flex::*;
pub use focus_trap::*;
pub use form::*;
pub use grid::*;
pub use group_box::*;
pub use heat_bar::*;
pub use highlighted_text::*;
pub use horizontal_list::*;
pub use hotkey_input::*;
pub use hover_card::*;
pub use image::*;
pub use input::*;
pub use input_number::*;
pub use input_tag::*;
pub use kbd::*;
pub use label::*;
#[cfg(feature = "charts")]
pub use line_chart::*;
pub use link::*;
pub use liora_core::{
    EmbeddedFont, FontConfig, FontDiscoveryReport, FontLoadFailure, FontLoadMode, FontLoadOptions,
    FontLoadReport, FontWeight, LinuxDesktopIdentity, LinuxDesktopPngIcon, LocaleId, Locales,
    LocalesConfig, LocalesLoadError, LocalesMap, LocalizedText, Options, TextDirection, ThemeMode,
    Translator, apply_locale, apply_theme_mode, attach_system_theme_observer, clear_translator,
    current_locale, discover_font_files, ensure_linux_desktop_identity, fallback_locale,
    is_font_family_available, is_supported_font_path, linux_desktop_entry,
    linux_desktop_png_icon_path, load_app_fonts, load_custom_fonts, load_embedded_fonts,
    load_font_assets, load_font_files, load_fonts_from_dir, load_locale_file, load_locales_dir,
    locales, locales_version, set_font_config, set_locales_config, set_shared_translator,
    set_translator, startup_maximized_window_bounds, switch_locale_from_dir, sync_system_theme, tr,
};
pub use liora_theme::{ButtonSize, ButtonVariant};
pub use list::*;
pub use loading::*;
#[cfg(feature = "markdown")]
pub use markdown::{
    Markdown, MarkdownChanged, MarkdownDocument, MarkdownEditMode, MarkdownEditor,
    MarkdownEditorChanged, MarkdownFootnote, MarkdownFootnoteReference, MarkdownHeading,
    MarkdownImage, MarkdownMetadata, MarkdownMetadataDiagnostic, MarkdownMetadataField,
    MarkdownNavigationRequested, MarkdownTable, MarkdownTableAlignment, MarkdownTableCell,
    MarkdownTableEdit, MarkdownTableEditError, MarkdownTableRow, MarkdownTaskToggled, MarkdownView,
    MetadataBlockKind, is_safe_markdown_link,
};
pub use mention::*;
pub use menu::*;
pub use message::*;
pub use message_box::*;
pub use motion::*;
pub use navigation_menu::*;
pub use notification::*;
pub use operation::*;
pub use otp_input::*;
pub use page_header::*;
pub use pagination::*;
pub use paragraph::*;
#[cfg(feature = "pdf")]
pub use pdf_reader::*;
#[cfg(feature = "charts")]
pub use pie_chart::*;
pub use popconfirm::*;
pub use popover::*;
pub use portal_layer::*;
pub use preview::*;
pub use progress::*;
#[cfg(feature = "qrcode")]
pub use qr_code::*;
pub use radio::*;
pub use radio_group::*;
#[cfg(feature = "charts")]
pub use range_navigator::*;
pub use rate::*;
pub use result::*;
pub use row::*;
pub use scrollable_mask::*;
pub use scrollbar::*;
pub use searchable_list::*;
pub use segment_ratio_bar::*;
pub use segmented::*;
pub use select::*;
pub use selectable_text::*;
pub use selectable_text_group::*;
pub use settings::*;
pub use shell::*;
pub use sidebar::*;
pub use signal_meter::*;
pub use skeleton::*;
pub use slider::*;
pub use space::*;
#[cfg(feature = "charts")]
pub use sparkline::*;
pub use spinner::*;
pub use splitter::*;
pub use statistic::*;
pub use status_bar::*;
pub use steps::*;
pub use switch::*;
pub use table::*;
pub use tabs::*;
pub use tag::*;
#[cfg(feature = "terminal")]
pub use terminal::{Terminal, TerminalEvent, TerminalSize};
pub use text::*;
pub use textarea::*;
pub use time_picker::*;
pub use timeline::*;
pub use timer::*;
pub use title::*;
pub use titlebar::*;
pub use todo::*;
pub use toolbar::*;
pub use tooltip::*;
pub use tour::*;
pub use transcript::{Transcript, TranscriptError, TranscriptPosition};
pub use transfer::*;
pub use tree::*;
pub use tree_select::*;
#[cfg(feature = "charts")]
pub use treemap::*;
pub use upload::*;
pub use virtualized_list::*;
pub use virtualized_table::*;
pub use virtualized_tree::*;
pub use watermark::*;
pub use window_frame::*;

// Match GPUI's focus_visible when a child paints the cue for a parent focus handle.
// Keep actual focus intact for keyboard dispatch and accessibility after a click.
fn keyboard_focus_visible(focus: &gpui::FocusHandle, window: &gpui::Window) -> bool {
    window.last_input_was_keyboard() && focus.is_focused(window)
}

// Non-opaque fills keep the caller's policy because their backdrop is unknown.
pub(crate) fn filled_foreground_or(background: gpui::Hsla, fallback: gpui::Hsla) -> gpui::Hsla {
    if background.a == 1.0 {
        liora_theme::filled_foreground(background)
    } else {
        fallback
    }
}

/// Initialize Liora's recommended application runtime in one call.
///
/// This is the high-level setup entry point application authors should use for
/// normal Liora + GPUI apps. It initializes the core theme/portal state with
/// [`liora_core::ThemeMode::System`], installs global component services such as
/// [`MessageManager`], and registers key bindings for interactive components.
///
/// Use [`init_liora_with_mode`] when a product needs an explicit Light or Dark
/// startup mode, or [`init_liora_with_options`] when it needs custom font
/// families and default weights after registering app-provided font bytes. The lower-level
/// `liora_core::init_liora(...)` functions remain
/// available for advanced crate-local setup, but they intentionally initialize
/// only core/theme state and not component services.
pub fn init_liora(cx: &mut gpui::App) {
    init_liora_with_mode(cx, ThemeMode::System);
}

/// Initialize Liora's recommended application runtime with an explicit theme mode.
pub fn init_liora_with_mode(cx: &mut gpui::App, mode: ThemeMode) {
    init_liora_with_options(cx, Options::default().with_theme_mode(mode));
}

/// Initialize Liora's recommended application runtime with full startup options.
pub fn init_liora_with_options(cx: &mut gpui::App, options: Options) {
    liora_core::init_liora_with_options(cx, options);
    MessageManager::init(cx);
    register_liora_key_bindings(cx);
    window_frame::init_keyboard_navigation(cx);
}

fn register_liora_key_bindings(cx: &mut gpui::App) {
    CommandPalette::register_key_bindings(cx);
    Input::register_key_bindings(cx);
    CodeBlock::register_key_bindings(cx);
    Checkbox::register_key_bindings(cx);
    CheckboxGroup::register_key_bindings(cx);
    Radio::register_key_bindings(cx);
    RadioGroup::register_key_bindings(cx);
    Switch::register_key_bindings(cx);
    Dialog::register_key_bindings(cx);
    Drawer::register_key_bindings(cx);
    Preview::register_key_bindings(cx);
    Autocomplete::register_key_bindings(cx);
    Cascader::register_key_bindings(cx);
    ColorPicker::register_key_bindings(cx);
    DatePicker::register_key_bindings(cx);
    DateTimePicker::register_key_bindings(cx);
    Mention::register_key_bindings(cx);
    Popover::register_key_bindings(cx);
    Select::register_key_bindings(cx);
    TimePicker::register_key_bindings(cx);
    Text::register_key_bindings(cx);
    Paragraph::register_key_bindings(cx);
    Title::register_key_bindings(cx);
    Tour::register_key_bindings(cx);
    #[cfg(feature = "code-editor")]
    CodeEditor::register_key_bindings(cx);
    // GPUI gives global bindings deepest-context precedence; add scoped Escape last.
    FindBar::register_key_bindings(cx);
    CandidateBar::register_key_bindings(cx);
}

#[cfg(test)]
mod visual_theme_consistency_tests {
    #[test]
    fn opaque_fill_policy_preserves_the_exact_translucent_fallback() {
        for fallback in [gpui::rgb(0xe3aaff).into(), gpui::white().opacity(0.4)] {
            assert_eq!(
                super::filled_foreground_or(gpui::white(), fallback),
                gpui::black()
            );
            assert_eq!(
                super::filled_foreground_or(gpui::black(), fallback),
                gpui::white()
            );
            for background in [gpui::white(), gpui::black()] {
                for alpha in [0.0, 0.5, 1.0 - f32::EPSILON] {
                    assert_eq!(
                        super::filled_foreground_or(background.opacity(alpha), fallback),
                        fallback,
                    );
                }
            }
        }
    }
}
