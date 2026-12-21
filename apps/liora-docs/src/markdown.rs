use crate::locales;
use gpui::{
    AnyElement, AnyView, App, Context, Entity, Focusable, FontWeight, Hsla, IntoElement, Render,
    RenderImage, RenderOnce, ScrollHandle, SharedString, WeakEntity, Window, div, img, prelude::*,
    px, rgb,
};
use liora_components::{
    Affix, Alert, AlertType, Anchor, AnchorTarget, AppWindowFrame, Autocomplete, AutocompleteItem,
    Avatar, Backtop, Button, ButtonColors, Card, Carousel, CarouselItem, Checkbox, CheckboxGroup,
    CheckboxOptionStyle, CodeBlock as DocCodeBlock, CodeDiagnostic, CodeEditor, CodeEditorConfig,
    CodeHighlighter, CodeLanguage, CodeTheme, Container, Dropdown, DropdownButton,
    DropdownButtonItem, Flex, Form, FormItem, Grid, GridItem, HorizontalList, Image, Input,
    InputNumber, InputNumberControlsPosition, Link, NavigationMenu, NavigationMenuMode, Paragraph,
    Popconfirm, Popover, PortalLayer, Preview, Progress, ProgressStatus, QrCode, QrEcLevel,
    QrFinderStyle, QrGradientDirection, QrModuleStyle, Radio, RadioGroup, RadioOptionStyle, Rate,
    Result as DocResult, ResultStatus, Segmented, SegmentedOption, Select, SelectableTextGroup,
    Shell, Sidebar, Skeleton, SkeletonItem, SkeletonVariant, Slider, Space, Statistic, Switch,
    Tag as DocTag, Text, Textarea, Timer, TimerFormat, TimerUnit, Title, TitleBar,
    TitleBarContentAlign, Tooltip, Tour, TourPlacement, TourStep, Transfer, TransferItem, Tree,
    TreeNode, TreeSelect, TreeSelectNode, Upload, UploadFile, UploadStatus, VirtualizedList,
    VirtualizedTable, VirtualizedTree, Watermark, WindowControlsPosition, WindowFrameMode,
    frame_mode_switch_row, toast_info, toast_success, toast_warning,
};
use liora_core::{
    Config, Placement, ThemeMode, apply_theme_mode, clear_popover, current_locale, tr,
};
use liora_gallery::category;
use liora_icons::Icon;
use liora_icons_antd::IconName as AntdIconName;
use liora_icons_carbon::IconName as CarbonIconName;
use liora_icons_ionic::IconName as IonicIconName;
use liora_icons_lucide::IconName;
use liora_icons_material::IconName as MaterialIconName;
use liora_icons_tabler::IconName as TablerIconName;
use liora_theme::Theme;
use liora_tray::{TrayCloseAction, TrayCommand, TrayMenuItemSpec};
use liora_updater::{
    AssetKind, AssetSelector, InstallAction, InstallPlan, Platform, UpdateRequest, Updater,
};
use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use std::{
    process::Command,
    sync::{Arc, OnceLock},
};

#[path = "../content/snippets/tooltip/basic.rs"]
mod tooltip_basic_example;

#[path = "../content/snippets/textarea/basic.rs"]
mod textarea_basic_example;

#[path = "../content/snippets/carousel/autoplay.rs"]
mod carousel_autoplay_example;

#[path = "../content/snippets/notification/types.rs"]
mod notification_types_example;

#[path = "../content/snippets/message/formatting.rs"]
mod message_formatting_example;
#[path = "../content/snippets/message/types.rs"]
mod message_types_example;

#[path = "../content/snippets/hover_card/basic.rs"]
mod hover_card_basic_example;

#[path = "../content/snippets/loading/basic.rs"]
mod loading_basic_example;

#[path = "../content/snippets/icon/lucide.rs"]
mod icon_lucide_example;

#[path = "../content/snippets/link/keyboard.rs"]
mod link_keyboard_example;

#[path = "../content/snippets/time_picker/basic.rs"]
mod time_picker_basic_example;
#[path = "../content/snippets/time_picker/disabled.rs"]
mod time_picker_disabled_example;
#[path = "../content/snippets/time_picker/formatted.rs"]
mod time_picker_formatted_example;
#[path = "../content/snippets/time_picker/no_seconds.rs"]
mod time_picker_no_seconds_example;
#[path = "../content/snippets/time_picker/stepped.rs"]
mod time_picker_stepped_example;

#[path = "../content/snippets/affix/bottom.rs"]
mod affix_bottom_example;
#[path = "../content/snippets/affix/container.rs"]
mod affix_container_example;
#[path = "../content/snippets/affix/top.rs"]
mod affix_top_example;

#[path = "../content/snippets/badge/basic.rs"]
mod badge_basic_example;
#[path = "../content/snippets/badge/dot.rs"]
mod badge_dot_example;
#[path = "../content/snippets/badge/max.rs"]
mod badge_max_example;
#[path = "../content/snippets/badge/visibility.rs"]
mod badge_visibility_example;

#[path = "../content/snippets/area_chart/extreme.rs"]
mod area_chart_extreme_example;
#[path = "../content/snippets/area_chart/stacked.rs"]
mod area_chart_stacked_example;
#[path = "../content/snippets/candlestick_chart/extreme.rs"]
mod candlestick_chart_extreme_example;
#[path = "../content/snippets/sparkline/tiny.rs"]
mod sparkline_tiny_example;

#[path = "../content/snippets/bar_chart/negative.rs"]
mod bar_chart_negative_example;

#[path = "../content/snippets/pie_chart/custom.rs"]
mod pie_chart_custom_example;
#[path = "../content/snippets/ring_chart/custom.rs"]
mod ring_chart_custom_example;
#[path = "../content/snippets/ring_chart/external.rs"]
mod ring_chart_external_example;

#[path = "../content/snippets/anchor/basic.rs"]
mod anchor_basic_example;
#[path = "../content/snippets/anchor/nested.rs"]
mod anchor_nested_example;

#[path = "../content/snippets/backtop/basic.rs"]
mod backtop_basic_example;
#[path = "../content/snippets/backtop/container.rs"]
mod backtop_container_example;
#[path = "../content/snippets/backtop/custom.rs"]
mod backtop_custom_example;

#[path = "../content/snippets/breadcrumb/basic.rs"]
mod breadcrumb_basic_example;
#[path = "../content/snippets/breadcrumb/clickable.rs"]
mod breadcrumb_clickable_example;
#[path = "../content/snippets/breadcrumb/icon.rs"]
mod breadcrumb_icon_example;
#[path = "../content/snippets/breadcrumb/separator.rs"]
mod breadcrumb_separator_example;
#[path = "../content/snippets/breadcrumb/separator_icon.rs"]
mod breadcrumb_separator_icon_example;

#[path = "../content/snippets/calendar/events.rs"]
mod calendar_events_example;
#[path = "../content/snippets/calendar/range.rs"]
mod calendar_range_example;

#[path = "../content/snippets/card/basic.rs"]
mod card_basic_example;
#[path = "../content/snippets/card/footer.rs"]
mod card_footer_example;
#[path = "../content/snippets/card/layout.rs"]
mod card_layout_example;

#[path = "../content/snippets/cascader/basic.rs"]
mod cascader_basic_example;
#[path = "../content/snippets/cascader/disabled.rs"]
mod cascader_disabled_example;
#[path = "../content/snippets/cascader/filterable.rs"]
mod cascader_filterable_example;
#[path = "../content/snippets/cascader/lazy.rs"]
mod cascader_lazy_example;
#[path = "../content/snippets/cascader/selected.rs"]
mod cascader_selected_example;

#[cfg(test)]
#[path = "../content/snippets/composer/candidates_find.rs"]
mod composer_candidates_find_example;

#[cfg(test)]
#[path = "../content/snippets/group_box/basic.rs"]
mod group_box_basic_example;

#[cfg(test)]
#[path = "../content/snippets/result/statuses.rs"]
mod result_statuses_example;

const INTRO_DOC: &str = include_str!("../content/pages/overview.md");
const QUICK_START_DOC: &str = include_str!("../content/pages/quick_start.md");
const ARCHITECTURE_DOC: &str = include_str!("../content/pages/architecture.md");
const PACKAGING_WORKFLOW_DOC: &str = include_str!("../content/pages/packaging_workflow.md");
const RELEASE_CANDIDATE_DOC: &str = include_str!("../../../docs/release-candidate-checklist.md");
const ADOPTION_DOC: &str = include_str!("../content/pages/adoption.md");
const DASHBOARD_APP_DOC: &str = include_str!("../content/pages/dashboard_app.md");
const DASHBOARD_PATTERNS_DOC: &str = include_str!("../content/pages/dashboard_patterns.md");
const DASHBOARD_STATE_DOC: &str = include_str!("../content/pages/dashboard_state.md");
const THEME_SYSTEM_DOC: &str = include_str!("../content/pages/theme_system.md");
const LOCALES_DOC: &str = include_str!("../content/pages/locales.md");
const ICON_OPTIMIZER_DOC: &str = include_str!("../content/pages/icon_optimizer.md");
const TITLEBAR_DOC: &str = include_str!("../content/pages/titlebar.md");
const ABOUT_DOC: &str = include_str!("../content/pages/about.md");

const ACCORDION_DOC: &str = include_str!("../content/pages/accordion.md");
const AFFIX_DOC: &str = include_str!("../content/pages/affix.md");
const ALERT_DOC: &str = include_str!("../content/pages/alert.md");
const AREA_CHART_DOC: &str = include_str!("../content/pages/area_chart.md");
const ANCHOR_DOC: &str = include_str!("../content/pages/anchor.md");
const AUTOCOMPLETE_DOC: &str = include_str!("../content/pages/autocomplete.md");
const AVATAR_DOC: &str = include_str!("../content/pages/avatar.md");
const BACKTOP_DOC: &str = include_str!("../content/pages/backtop.md");
const BADGE_DOC: &str = include_str!("../content/pages/badge.md");
const BAR_CHART_DOC: &str = include_str!("../content/pages/bar_chart.md");
const CANDLESTICK_CHART_DOC: &str = include_str!("../content/pages/candlestick_chart.md");
const BREADCRUMB_DOC: &str = include_str!("../content/pages/breadcrumb.md");
const CALENDAR_DOC: &str = include_str!("../content/pages/calendar.md");
const BUTTON_DOC: &str = include_str!("../content/pages/button.md");
const CAROUSEL_DOC: &str = include_str!("../content/pages/carousel.md");
const CARD_DOC: &str = include_str!("../content/pages/card.md");
const CASCADER_DOC: &str = include_str!("../content/pages/cascader.md");
const CHECKBOX_DOC: &str = include_str!("../content/pages/checkbox.md");
const TODO_DOC: &str = include_str!("../content/pages/todo.md");
const CODE_BLOCK_DOC: &str = include_str!("../content/pages/code_block.md");
const CODE_EDITOR_DOC: &str = include_str!("../content/pages/code_editor.md");
const COLLAPSE_DOC: &str = include_str!("../content/pages/collapse.md");
const COLOR_PICKER_DOC: &str = include_str!("../content/pages/color_picker.md");
const CONTAINER_DOC: &str = include_str!("../content/pages/container.md");
const DATE_PICKER_DOC: &str = include_str!("../content/pages/date_picker.md");
const DATE_TIME_PICKER_DOC: &str = include_str!("../content/pages/date_time_picker.md");
const DESCRIPTIONS_DOC: &str = include_str!("../content/pages/descriptions.md");
const DIALOG_DOC: &str = include_str!("../content/pages/dialog.md");
const DRAWER_DOC: &str = include_str!("../content/pages/drawer.md");
const DOCK_LAYOUT_DOC: &str = include_str!("../content/pages/dock_layout.md");
const GROUP_BOX_DOC: &str = include_str!("../content/pages/group_box.md");
const HOVER_CARD_DOC: &str = include_str!("../content/pages/hover_card.md");
const SCROLLABLE_MASK_DOC: &str = include_str!("../content/pages/scrollable_mask.md");
const CLIPBOARD_DOC: &str = include_str!("../content/pages/clipboard.md");
const FOCUS_TRAP_DOC: &str = include_str!("../content/pages/focus_trap.md");
const NAVIGATION_MENU_DOC: &str = include_str!("../content/pages/navigation_menu.md");
const DROPDOWN_DOC: &str = include_str!("../content/pages/dropdown.md");
const DROPDOWN_BUTTON_DOC: &str = include_str!("../content/pages/dropdown_button.md");
const EMPTY_DOC: &str = include_str!("../content/pages/empty.md");
const FORM_DOC: &str = include_str!("../content/pages/form.md");
const GRID_DOC: &str = include_str!("../content/pages/grid.md");
const HEAT_BAR_DOC: &str = include_str!("../content/pages/heat_bar.md");
const HIGHLIGHTED_TEXT_DOC: &str = include_str!("../content/pages/highlighted_text.md");
const LABEL_DOC: &str = include_str!("../content/pages/label.md");
const SPINNER_DOC: &str = include_str!("../content/pages/spinner.md");
const STATUS_BAR_DOC: &str = include_str!("../content/pages/status_bar.md");
const OTP_INPUT_DOC: &str = include_str!("../content/pages/otp_input.md");
const KBD_DOC: &str = include_str!("../content/pages/kbd.md");
const OPERATION_DOC: &str = include_str!("../content/pages/operation.md");
const SEGMENT_RATIO_BAR_DOC: &str = include_str!("../content/pages/segment_ratio_bar.md");
const SIGNAL_METER_DOC: &str = include_str!("../content/pages/signal_meter.md");
const ICON_DOC: &str = include_str!("../content/pages/icon.md");
const ICON_LIBRARIES_DOC: &str = include_str!("../content/pages/icon_libraries.md");
const ICON_LUCIDE_DOC: &str = include_str!("../content/pages/icon_lucide.md");
const ICON_ANTD_DOC: &str = include_str!("../content/pages/icon_antd.md");
const ICON_IONIC_DOC: &str = include_str!("../content/pages/icon_ionic.md");
const ICON_TABLER_DOC: &str = include_str!("../content/pages/icon_tabler.md");
const ICON_CARBON_DOC: &str = include_str!("../content/pages/icon_carbon.md");
const ICON_MATERIAL_DOC: &str = include_str!("../content/pages/icon_material.md");
const IMAGE_DOC: &str = include_str!("../content/pages/image.md");
const HORIZONTAL_LIST_DOC: &str = include_str!("../content/pages/horizontal_list.md");
const INPUT_DOC: &str = include_str!("../content/pages/input.md");
const INPUT_TAG_DOC: &str = include_str!("../content/pages/input_tag.md");
const INPUT_NUMBER_DOC: &str = include_str!("../content/pages/input_number.md");
const LAYOUT_DOC: &str = include_str!("../content/pages/layout.md");
const LINK_DOC: &str = include_str!("../content/pages/link.md");
const LINE_CHART_DOC: &str = include_str!("../content/pages/line_chart.md");
const LIST_DOC: &str = include_str!("../content/pages/list.md");
const LOADING_DOC: &str = include_str!("../content/pages/loading.md");
const MENTION_DOC: &str = include_str!("../content/pages/mention.md");
const MENU_DOC: &str = include_str!("../content/pages/menu.md");
const MESSAGE_DOC: &str = include_str!("../content/pages/message.md");
const MESSAGE_BOX_DOC: &str = include_str!("../content/pages/message_box.md");
const NOTIFICATION_DOC: &str = include_str!("../content/pages/notification.md");
const PAGE_HEADER_DOC: &str = include_str!("../content/pages/page_header.md");
const PARAGRAPH_DOC: &str = include_str!("../content/pages/paragraph.md");
const PAGINATION_DOC: &str = include_str!("../content/pages/pagination.md");
const POPCONFIRM_DOC: &str = include_str!("../content/pages/popconfirm.md");
const POPOVER_DOC: &str = include_str!("../content/pages/popover.md");
const PREVIEW_DOC: &str = include_str!("../content/pages/preview.md");
const PROGRESS_DOC: &str = include_str!("../content/pages/progress.md");
const QR_CODE_DOC: &str = include_str!("../content/pages/qr_code.md");
const PIE_CHART_DOC: &str = include_str!("../content/pages/pie_chart.md");
const RING_CHART_DOC: &str = include_str!("../content/pages/ring_chart.md");
const RADIO_DOC: &str = include_str!("../content/pages/radio.md");
const RATE_DOC: &str = include_str!("../content/pages/rate.md");
const RESULT_DOC: &str = include_str!("../content/pages/result.md");
const SCROLLBAR_DOC: &str = include_str!("../content/pages/scrollbar.md");
const SEARCHABLE_LIST_DOC: &str = include_str!("../content/pages/searchable_list.md");
const SIDEBAR_DOC: &str = include_str!("../content/pages/sidebar.md");
const SHELL_DOC: &str = include_str!("../content/pages/shell.md");
const SETTINGS_DOC: &str = include_str!("../content/pages/settings.md");
const SEGMENTED_DOC: &str = include_str!("../content/pages/segmented.md");
const SELECT_DOC: &str = include_str!("../content/pages/select.md");
const SKELETON_DOC: &str = include_str!("../content/pages/skeleton.md");
const SPARKLINE_DOC: &str = include_str!("../content/pages/sparkline.md");
const SLIDER_DOC: &str = include_str!("../content/pages/slider.md");
const SPLITTER_DOC: &str = include_str!("../content/pages/splitter.md");
const STATISTIC_DOC: &str = include_str!("../content/pages/statistic.md");
const STEPS_DOC: &str = include_str!("../content/pages/steps.md");
const SWITCH_DOC: &str = include_str!("../content/pages/switch.md");
const TABLE_DOC: &str = include_str!("../content/pages/table.md");
const TABS_DOC: &str = include_str!("../content/pages/tabs.md");
const TAG_DOC: &str = include_str!("../content/pages/tag.md");
const TEXT_DOC: &str = include_str!("../content/pages/text.md");
const TEXTAREA_DOC: &str = include_str!("../content/pages/textarea.md");
const TIME_PICKER_DOC: &str = include_str!("../content/pages/time_picker.md");
const TIMER_DOC: &str = include_str!("../content/pages/timer.md");
const TIMELINE_DOC: &str = include_str!("../content/pages/timeline.md");
const TOUR_DOC: &str = include_str!("../content/pages/tour.md");
const TOOLTIP_DOC: &str = include_str!("../content/pages/tooltip.md");
const TRAY_DOC: &str = include_str!("../content/pages/tray.md");
const TRANSFER_DOC: &str = include_str!("../content/pages/transfer.md");
const TREE_SELECT_DOC: &str = include_str!("../content/pages/tree_select.md");
const TREE_DOC: &str = include_str!("../content/pages/tree.md");
const TYPOGRAPHY_DOC: &str = include_str!("../content/pages/typography.md");
const UPLOAD_DOC: &str = include_str!("../content/pages/upload.md");
const WATERMARK_DOC: &str = include_str!("../content/pages/watermark.md");
const VIRTUALIZED_LIST_DOC: &str = include_str!("../content/pages/virtualized_list.md");
const VIRTUALIZED_TABLE_DOC: &str = include_str!("../content/pages/virtualized_table.md");
const VIRTUALIZED_TREE_DOC: &str = include_str!("../content/pages/virtualized_tree.md");
const TRANSCRIPT_DOC: &str = include_str!("../content/pages/transcript.md");
const COMPOSER_DOC: &str = include_str!("../content/pages/composer.md");
const TERMINAL_DOC: &str = include_str!("../content/pages/terminal.md");
const DIFF_DOC: &str = include_str!("../content/pages/diff.md");
const PDF_READER_DOC: &str = include_str!("../content/pages/pdf_reader.md");
const COMMAND_PALETTE_DOC: &str = include_str!("../content/pages/command_palette.md");
const MARKDOWN_VIEW_DOC: &str = include_str!("../content/pages/markdown_view.md");

const MARKDOWN_DOC: &str = include_str!("../content/pages/markdown.md");
const LIVE_DEMO_DOC: &str = include_str!("../content/pages/live_demo.md");
const COMPONENT_DOC: &str = include_str!("../content/pages/authoring.md");

const DOC_PAGES: &[DocPage] = &[
    DocPage {
        title: "Overview",
        markdown: INTRO_DOC,
    },
    DocPage {
        title: "Quick Start",
        markdown: QUICK_START_DOC,
    },
    DocPage {
        title: "Architecture",
        markdown: ARCHITECTURE_DOC,
    },
    DocPage {
        title: "Packaging Workflow",
        markdown: PACKAGING_WORKFLOW_DOC,
    },
    DocPage {
        title: "Release Candidate",
        markdown: RELEASE_CANDIDATE_DOC,
    },
    DocPage {
        title: "Adoption Guide",
        markdown: ADOPTION_DOC,
    },
    DocPage {
        title: "Gallery Dogfooding",
        markdown: DASHBOARD_APP_DOC,
    },
    DocPage {
        title: "Dashboard Patterns",
        markdown: DASHBOARD_PATTERNS_DOC,
    },
    DocPage {
        title: "Dashboard State",
        markdown: DASHBOARD_STATE_DOC,
    },
    DocPage {
        title: "About",
        markdown: ABOUT_DOC,
    },
    DocPage {
        title: "Accordion",
        markdown: ACCORDION_DOC,
    },
    DocPage {
        title: "Affix",
        markdown: AFFIX_DOC,
    },
    DocPage {
        title: "Alert",
        markdown: ALERT_DOC,
    },
    DocPage {
        title: "Anchor",
        markdown: ANCHOR_DOC,
    },
    DocPage {
        title: "Autocomplete",
        markdown: AUTOCOMPLETE_DOC,
    },
    DocPage {
        title: "Avatar",
        markdown: AVATAR_DOC,
    },
    DocPage {
        title: "Backtop",
        markdown: BACKTOP_DOC,
    },
    DocPage {
        title: "Badge",
        markdown: BADGE_DOC,
    },
    DocPage {
        title: "Breadcrumb",
        markdown: BREADCRUMB_DOC,
    },
    DocPage {
        title: "Button",
        markdown: BUTTON_DOC,
    },
    DocPage {
        title: "Calendar",
        markdown: CALENDAR_DOC,
    },
    DocPage {
        title: "Card",
        markdown: CARD_DOC,
    },
    DocPage {
        title: "Carousel",
        markdown: CAROUSEL_DOC,
    },
    DocPage {
        title: "Cascader",
        markdown: CASCADER_DOC,
    },
    DocPage {
        title: "Checkbox",
        markdown: CHECKBOX_DOC,
    },
    DocPage {
        title: "TodoList",
        markdown: TODO_DOC,
    },
    DocPage {
        title: "CodeBlock",
        markdown: CODE_BLOCK_DOC,
    },
    DocPage {
        title: "CodeEditor",
        markdown: CODE_EDITOR_DOC,
    },
    DocPage {
        title: "Collapse",
        markdown: COLLAPSE_DOC,
    },
    DocPage {
        title: "ColorPicker",
        markdown: COLOR_PICKER_DOC,
    },
    DocPage {
        title: "Container",
        markdown: CONTAINER_DOC,
    },
    DocPage {
        title: "DatePicker",
        markdown: DATE_PICKER_DOC,
    },
    DocPage {
        title: "DateTimePicker",
        markdown: DATE_TIME_PICKER_DOC,
    },
    DocPage {
        title: "Descriptions",
        markdown: DESCRIPTIONS_DOC,
    },
    DocPage {
        title: "Dialog",
        markdown: DIALOG_DOC,
    },
    DocPage {
        title: "GroupBox",
        markdown: GROUP_BOX_DOC,
    },
    DocPage {
        title: "HoverCard",
        markdown: HOVER_CARD_DOC,
    },
    DocPage {
        title: "ScrollableMask",
        markdown: SCROLLABLE_MASK_DOC,
    },
    DocPage {
        title: "Clipboard",
        markdown: CLIPBOARD_DOC,
    },
    DocPage {
        title: "FocusTrap",
        markdown: FOCUS_TRAP_DOC,
    },
    DocPage {
        title: "Menu",
        markdown: MENU_DOC,
    },
    DocPage {
        title: "DockLayout",
        markdown: DOCK_LAYOUT_DOC,
    },
    DocPage {
        title: "Drawer",
        markdown: DRAWER_DOC,
    },
    DocPage {
        title: "Dropdown",
        markdown: DROPDOWN_DOC,
    },
    DocPage {
        title: "DropdownButton",
        markdown: DROPDOWN_BUTTON_DOC,
    },
    DocPage {
        title: "Empty",
        markdown: EMPTY_DOC,
    },
    DocPage {
        title: "Form",
        markdown: FORM_DOC,
    },
    DocPage {
        title: "Grid",
        markdown: GRID_DOC,
    },
    DocPage {
        title: "HeatBar",
        markdown: HEAT_BAR_DOC,
    },
    DocPage {
        title: "HorizontalList",
        markdown: HORIZONTAL_LIST_DOC,
    },
    DocPage {
        title: "Icon",
        markdown: ICON_DOC,
    },
    DocPage {
        title: "Icon Libraries",
        markdown: ICON_LIBRARIES_DOC,
    },
    DocPage {
        title: "Icon Optimizer",
        markdown: ICON_OPTIMIZER_DOC,
    },
    DocPage {
        title: "Lucide Icons",
        markdown: ICON_LUCIDE_DOC,
    },
    DocPage {
        title: "Ant Design Icons",
        markdown: ICON_ANTD_DOC,
    },
    DocPage {
        title: "Ionicons",
        markdown: ICON_IONIC_DOC,
    },
    DocPage {
        title: "Tabler Icons",
        markdown: ICON_TABLER_DOC,
    },
    DocPage {
        title: "Carbon Icons",
        markdown: ICON_CARBON_DOC,
    },
    DocPage {
        title: "Material Icons",
        markdown: ICON_MATERIAL_DOC,
    },
    DocPage {
        title: "HighlightedText",
        markdown: HIGHLIGHTED_TEXT_DOC,
    },
    DocPage {
        title: "Image",
        markdown: IMAGE_DOC,
    },
    DocPage {
        title: "Input",
        markdown: INPUT_DOC,
    },
    DocPage {
        title: "InputNumber",
        markdown: INPUT_NUMBER_DOC,
    },
    DocPage {
        title: "InputTag",
        markdown: INPUT_TAG_DOC,
    },
    DocPage {
        title: "Kbd",
        markdown: KBD_DOC,
    },
    DocPage {
        title: "Label",
        markdown: LABEL_DOC,
    },
    DocPage {
        title: "Layout",
        markdown: LAYOUT_DOC,
    },
    DocPage {
        title: "Link",
        markdown: LINK_DOC,
    },
    DocPage {
        title: "List",
        markdown: LIST_DOC,
    },
    DocPage {
        title: "Loading",
        markdown: LOADING_DOC,
    },
    DocPage {
        title: "Mention",
        markdown: MENTION_DOC,
    },
    DocPage {
        title: "NavigationMenu",
        markdown: NAVIGATION_MENU_DOC,
    },
    DocPage {
        title: "Message",
        markdown: MESSAGE_DOC,
    },
    DocPage {
        title: "MessageBox",
        markdown: MESSAGE_BOX_DOC,
    },
    DocPage {
        title: "Notification",
        markdown: NOTIFICATION_DOC,
    },
    DocPage {
        title: "Operation",
        markdown: OPERATION_DOC,
    },
    DocPage {
        title: "OtpInput",
        markdown: OTP_INPUT_DOC,
    },
    DocPage {
        title: "PageHeader",
        markdown: PAGE_HEADER_DOC,
    },
    DocPage {
        title: "Paragraph",
        markdown: PARAGRAPH_DOC,
    },
    DocPage {
        title: "Pagination",
        markdown: PAGINATION_DOC,
    },
    DocPage {
        title: "Popconfirm",
        markdown: POPCONFIRM_DOC,
    },
    DocPage {
        title: "Popover",
        markdown: POPOVER_DOC,
    },
    DocPage {
        title: "Preview",
        markdown: PREVIEW_DOC,
    },
    DocPage {
        title: "Progress",
        markdown: PROGRESS_DOC,
    },
    DocPage {
        title: "QrCode",
        markdown: QR_CODE_DOC,
    },
    DocPage {
        title: "Radio",
        markdown: RADIO_DOC,
    },
    DocPage {
        title: "Rate",
        markdown: RATE_DOC,
    },
    DocPage {
        title: "Result",
        markdown: RESULT_DOC,
    },
    DocPage {
        title: "Scrollbar",
        markdown: SCROLLBAR_DOC,
    },
    DocPage {
        title: "SearchableList",
        markdown: SEARCHABLE_LIST_DOC,
    },
    DocPage {
        title: "SegmentRatioBar",
        markdown: SEGMENT_RATIO_BAR_DOC,
    },
    DocPage {
        title: "Segmented",
        markdown: SEGMENTED_DOC,
    },
    DocPage {
        title: "Settings",
        markdown: SETTINGS_DOC,
    },
    DocPage {
        title: "Select",
        markdown: SELECT_DOC,
    },
    DocPage {
        title: "Shell",
        markdown: SHELL_DOC,
    },
    DocPage {
        title: "Sidebar",
        markdown: SIDEBAR_DOC,
    },
    DocPage {
        title: "SignalMeter",
        markdown: SIGNAL_METER_DOC,
    },
    DocPage {
        title: "Skeleton",
        markdown: SKELETON_DOC,
    },
    DocPage {
        title: "Slider",
        markdown: SLIDER_DOC,
    },
    DocPage {
        title: "Sparkline",
        markdown: SPARKLINE_DOC,
    },
    DocPage {
        title: "Spinner",
        markdown: SPINNER_DOC,
    },
    DocPage {
        title: "StatusBar",
        markdown: STATUS_BAR_DOC,
    },
    DocPage {
        title: "Splitter",
        markdown: SPLITTER_DOC,
    },
    DocPage {
        title: "Statistic",
        markdown: STATISTIC_DOC,
    },
    DocPage {
        title: "Steps",
        markdown: STEPS_DOC,
    },
    DocPage {
        title: "Switch",
        markdown: SWITCH_DOC,
    },
    DocPage {
        title: "Table",
        markdown: TABLE_DOC,
    },
    DocPage {
        title: "Tabs",
        markdown: TABS_DOC,
    },
    DocPage {
        title: "Tag",
        markdown: TAG_DOC,
    },
    DocPage {
        title: "Text",
        markdown: TEXT_DOC,
    },
    DocPage {
        title: "Textarea",
        markdown: TEXTAREA_DOC,
    },
    DocPage {
        title: "Theme",
        markdown: THEME_SYSTEM_DOC,
    },
    DocPage {
        title: "Locales",
        markdown: LOCALES_DOC,
    },
    DocPage {
        title: "TimePicker",
        markdown: TIME_PICKER_DOC,
    },
    DocPage {
        title: "Timeline",
        markdown: TIMELINE_DOC,
    },
    DocPage {
        title: "Timer",
        markdown: TIMER_DOC,
    },
    DocPage {
        title: "TitleBar",
        markdown: TITLEBAR_DOC,
    },
    DocPage {
        title: "Tooltip",
        markdown: TOOLTIP_DOC,
    },
    DocPage {
        title: "Tour",
        markdown: TOUR_DOC,
    },
    DocPage {
        title: "Transfer",
        markdown: TRANSFER_DOC,
    },
    DocPage {
        title: "Tray",
        markdown: TRAY_DOC,
    },
    DocPage {
        title: "Tree",
        markdown: TREE_DOC,
    },
    DocPage {
        title: "TreeSelect",
        markdown: TREE_SELECT_DOC,
    },
    DocPage {
        title: "Typography",
        markdown: TYPOGRAPHY_DOC,
    },
    DocPage {
        title: "Upload",
        markdown: UPLOAD_DOC,
    },
    DocPage {
        title: "Transcript",
        markdown: TRANSCRIPT_DOC,
    },
    DocPage {
        title: "Composer",
        markdown: COMPOSER_DOC,
    },
    DocPage {
        title: "Terminal",
        markdown: TERMINAL_DOC,
    },
    DocPage {
        title: "DiffView",
        markdown: DIFF_DOC,
    },
    DocPage {
        title: "PdfReader",
        markdown: PDF_READER_DOC,
    },
    DocPage {
        title: "CommandPalette",
        markdown: COMMAND_PALETTE_DOC,
    },
    DocPage {
        title: "MarkdownView",
        markdown: MARKDOWN_VIEW_DOC,
    },
    DocPage {
        title: "VirtualizedList",
        markdown: VIRTUALIZED_LIST_DOC,
    },
    DocPage {
        title: "VirtualizedTable",
        markdown: VIRTUALIZED_TABLE_DOC,
    },
    DocPage {
        title: "VirtualizedTree",
        markdown: VIRTUALIZED_TREE_DOC,
    },
    DocPage {
        title: "Watermark",
        markdown: WATERMARK_DOC,
    },
    DocPage {
        title: "AreaChart",
        markdown: AREA_CHART_DOC,
    },
    DocPage {
        title: "BarChart",
        markdown: BAR_CHART_DOC,
    },
    DocPage {
        title: "CandlestickChart",
        markdown: CANDLESTICK_CHART_DOC,
    },
    DocPage {
        title: "LineChart",
        markdown: LINE_CHART_DOC,
    },
    DocPage {
        title: "PieChart",
        markdown: PIE_CHART_DOC,
    },
    DocPage {
        title: "RingChart",
        markdown: RING_CHART_DOC,
    },
    DocPage {
        title: "Markdown",
        markdown: MARKDOWN_DOC,
    },
    DocPage {
        title: "Live Demo",
        markdown: LIVE_DEMO_DOC,
    },
    DocPage {
        title: "Authoring",
        markdown: COMPONENT_DOC,
    },
];

pub struct DocPage {
    pub title: &'static str,
    pub markdown: &'static str,
}

#[cfg(test)]
pub fn render_markdown(md_text: &str) -> AnyElement {
    gpui::ViewElement::new(MarkdownDocument::parse(md_text)).into_any_element()
}

struct MarkdownDocument {
    blocks: Vec<Block>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Block {
    Paragraph(Vec<InlineSegment>),
    Heading {
        level: HeadingLevel,
        content: Vec<InlineSegment>,
    },
    BlockQuote(Vec<Block>),
    List {
        ordered: bool,
        start: u64,
        items: Vec<Vec<Block>>,
    },
    Table {
        headers: Vec<Vec<InlineSegment>>,
        rows: Vec<Vec<Vec<InlineSegment>>>,
    },
    CodeBlock {
        language: Option<SharedString>,
        source: Option<SharedString>,
        code: SharedString,
    },
    LiveDemo {
        component: SharedString,
    },
    Rule,
}

#[derive(Debug)]
enum Frame {
    Root(Vec<Block>),
    Paragraph(Vec<InlineSegment>),
    Heading {
        level: HeadingLevel,
        content: Vec<InlineSegment>,
    },
    BlockQuote(Vec<Block>),
    List {
        ordered: bool,
        start: u64,
        items: Vec<Vec<Block>>,
    },
    Item(Vec<Block>),
    Table {
        headers: Vec<Vec<InlineSegment>>,
        rows: Vec<Vec<Vec<InlineSegment>>>,
        in_head: bool,
    },
    TableRow(Vec<Vec<InlineSegment>>),
    TableCell(Vec<InlineSegment>),
    CodeBlock {
        language: Option<SharedString>,
        source: Option<SharedString>,
        code: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct InlineSegment {
    text: SharedString,
    style: InlineStyle,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct InlineStyle {
    strong: bool,
    emphasis: bool,
    strikethrough: bool,
    code: bool,
}

impl MarkdownDocument {
    fn parse(md_text: &str) -> Self {
        let mut options = Options::empty();
        options.insert(Options::ENABLE_STRIKETHROUGH);
        options.insert(Options::ENABLE_TASKLISTS);
        options.insert(Options::ENABLE_TABLES);

        let parser = Parser::new_ext(md_text, options);
        let mut state = ParserState {
            stack: vec![Frame::Root(Vec::new())],
            inline_style: InlineStyle::default(),
        };

        for event in parser {
            state.handle_event(event);
        }

        while state.stack.len() > 1 {
            state.close_top_frame();
        }

        let blocks = match state.stack.pop() {
            Some(Frame::Root(blocks)) => blocks,
            _ => Vec::new(),
        };

        Self { blocks }
    }

    #[cfg(test)]
    fn blocks(&self) -> &[Block] {
        &self.blocks
    }
}

struct ParserState {
    stack: Vec<Frame>,
    inline_style: InlineStyle,
}

impl ParserState {
    fn handle_event(&mut self, event: Event<'_>) {
        match event {
            Event::Start(tag) => self.start_tag(tag),
            Event::End(tag_end) => self.end_tag(tag_end),
            Event::Text(text) => {
                if matches!(self.stack.last(), Some(Frame::CodeBlock { .. })) {
                    self.push_text(text.as_ref(), self.inline_style);
                } else {
                    self.push_text_with_live_demos(text.as_ref(), self.inline_style);
                }
            }
            Event::Code(text) | Event::InlineMath(text) => {
                let mut style = self.inline_style;
                style.code = true;
                self.push_text(text.as_ref(), style);
            }
            Event::SoftBreak | Event::HardBreak => self.push_text("\n", self.inline_style),
            Event::Rule => self.push_block(Block::Rule),
            Event::TaskListMarker(checked) => {
                self.push_text(if checked { "☑ " } else { "☐ " }, self.inline_style);
            }
            Event::Html(_)
            | Event::InlineHtml(_)
            | Event::DisplayMath(_)
            | Event::FootnoteReference(_) => {}
        }
    }

    fn start_tag(&mut self, tag: Tag<'_>) {
        match tag {
            Tag::Paragraph => self.stack.push(Frame::Paragraph(Vec::new())),
            Tag::Heading { level, .. } => self.stack.push(Frame::Heading {
                level,
                content: Vec::new(),
            }),
            Tag::BlockQuote(_) => self.stack.push(Frame::BlockQuote(Vec::new())),
            Tag::Table(_) => self.stack.push(Frame::Table {
                headers: Vec::new(),
                rows: Vec::new(),
                in_head: false,
            }),
            Tag::TableHead => {
                if let Some(Frame::Table { in_head, .. }) = self.stack.last_mut() {
                    *in_head = true;
                }
            }
            Tag::TableRow => self.stack.push(Frame::TableRow(Vec::new())),
            Tag::TableCell => self.stack.push(Frame::TableCell(Vec::new())),
            Tag::List(start) => self.stack.push(Frame::List {
                ordered: start.is_some(),
                start: start.unwrap_or(1),
                items: Vec::new(),
            }),
            Tag::Item => self.stack.push(Frame::Item(Vec::new())),
            Tag::CodeBlock(kind) => {
                let (language, source) = match kind {
                    CodeBlockKind::Indented => (None, None),
                    CodeBlockKind::Fenced(info) => parse_code_block_info(info.as_ref()),
                };
                self.stack.push(Frame::CodeBlock {
                    language,
                    source,
                    code: String::new(),
                });
            }
            Tag::Emphasis => self.inline_style.emphasis = true,
            Tag::Strong => self.inline_style.strong = true,
            Tag::Strikethrough => self.inline_style.strikethrough = true,
            Tag::Link { .. } | Tag::Image { .. } => {}
            Tag::HtmlBlock
            | Tag::FootnoteDefinition(_)
            | Tag::DefinitionList
            | Tag::DefinitionListTitle
            | Tag::DefinitionListDefinition
            | Tag::Superscript
            | Tag::Subscript
            | Tag::MetadataBlock(_) => {}
        }
    }

    fn end_tag(&mut self, tag_end: TagEnd) {
        match tag_end {
            TagEnd::Paragraph
            | TagEnd::Heading(_)
            | TagEnd::BlockQuote(_)
            | TagEnd::List(_)
            | TagEnd::Item
            | TagEnd::CodeBlock
            | TagEnd::Table
            | TagEnd::TableRow
            | TagEnd::TableCell => {
                self.close_top_frame();
            }
            TagEnd::TableHead => {
                if let Some(Frame::Table { in_head, .. }) = self.stack.last_mut() {
                    *in_head = false;
                }
            }
            TagEnd::Emphasis => self.inline_style.emphasis = false,
            TagEnd::Strong => self.inline_style.strong = false,
            TagEnd::Strikethrough => self.inline_style.strikethrough = false,
            TagEnd::Link | TagEnd::Image => {}
            TagEnd::HtmlBlock
            | TagEnd::FootnoteDefinition
            | TagEnd::DefinitionList
            | TagEnd::DefinitionListTitle
            | TagEnd::DefinitionListDefinition
            | TagEnd::Superscript
            | TagEnd::Subscript
            | TagEnd::MetadataBlock(_) => {}
        }
    }

    fn close_top_frame(&mut self) {
        let Some(frame) = self.stack.pop() else {
            return;
        };

        match frame {
            Frame::Root(blocks) => self.stack.push(Frame::Root(blocks)),
            Frame::Paragraph(segments) => {
                if !segments.is_empty() {
                    self.push_block(Block::Paragraph(segments));
                }
            }
            Frame::Heading { level, content } => {
                if !content.is_empty() {
                    self.push_block(Block::Heading { level, content });
                }
            }
            Frame::BlockQuote(blocks) => {
                if !blocks.is_empty() {
                    self.push_block(Block::BlockQuote(blocks));
                }
            }
            Frame::List {
                ordered,
                start,
                items,
            } => {
                if !items.is_empty() {
                    self.push_block(Block::List {
                        ordered,
                        start,
                        items,
                    });
                }
            }
            Frame::Table { headers, rows, .. } => {
                if !headers.is_empty() || !rows.is_empty() {
                    self.push_block(Block::Table { headers, rows });
                }
            }
            Frame::TableRow(cells) => {
                if let Some(Frame::Table {
                    headers,
                    rows,
                    in_head,
                }) = self.stack.last_mut()
                {
                    if *in_head {
                        *headers = cells;
                    } else {
                        rows.push(cells);
                    }
                }
            }
            Frame::TableCell(segments) => {
                if let Some(Frame::TableRow(cells)) = self.stack.last_mut() {
                    cells.push(segments);
                } else if let Some(Frame::Table {
                    headers,
                    rows,
                    in_head,
                }) = self.stack.last_mut()
                {
                    if *in_head {
                        headers.push(segments);
                    } else {
                        rows.push(vec![segments]);
                    }
                }
            }
            Frame::Item(blocks) => {
                if let Some(Frame::List { items, .. }) = self.stack.last_mut() {
                    items.push(blocks);
                } else {
                    self.push_block(Block::List {
                        ordered: false,
                        start: 1,
                        items: vec![blocks],
                    });
                }
            }
            Frame::CodeBlock {
                language,
                source,
                code,
            } => {
                self.push_block(Block::CodeBlock {
                    language,
                    source,
                    code: code.into(),
                });
            }
        }
    }

    fn push_text(&mut self, text: &str, style: InlineStyle) {
        if text.is_empty() {
            return;
        }

        let segment = InlineSegment {
            text: SharedString::from(text.to_string()),
            style,
        };

        match self.stack.last_mut() {
            Some(Frame::Paragraph(segments)) => segments.push(segment),
            Some(Frame::Heading { content, .. }) => content.push(segment),
            Some(Frame::TableCell(segments)) => segments.push(segment),
            Some(Frame::CodeBlock { code, .. }) => code.push_str(text),
            Some(Frame::Item(blocks)) => push_inline_segment_into_blocks(blocks, segment),
            _ => self.push_block(Block::Paragraph(vec![segment])),
        }
    }

    fn push_text_with_live_demos(&mut self, text: &str, style: InlineStyle) {
        for part in split_live_demo_parts(text) {
            match part {
                TextPart::Text(text) => self.push_text(text, style),
                TextPart::LiveDemo(component) => self.push_live_demo(component),
            }
        }
    }

    fn push_live_demo(&mut self, component: SharedString) {
        let block = Block::LiveDemo { component };

        if let Some(Frame::Paragraph(segments)) = self.stack.last_mut() {
            if !segments.is_empty() {
                let before_demo = std::mem::take(segments);
                self.push_block_to_parent(Block::Paragraph(before_demo));
            }
            self.push_block_to_parent(block);
        } else {
            self.push_block(block);
        }
    }

    fn push_block_to_parent(&mut self, block: Block) {
        if self.stack.len() >= 2 {
            let parent_index = self.stack.len() - 2;
            push_block_into_frame(&mut self.stack[parent_index], block);
        } else {
            self.push_block(block);
        }
    }

    fn push_block(&mut self, block: Block) {
        match self.stack.last_mut() {
            Some(frame) => push_block_into_frame(frame, block),
            None => {}
        }
    }
}

fn push_block_into_frame(frame: &mut Frame, block: Block) {
    match frame {
        Frame::Root(blocks) | Frame::BlockQuote(blocks) | Frame::Item(blocks) => {
            blocks.push(block);
        }
        Frame::List { items, .. } => items.push(vec![block]),
        Frame::Paragraph(_)
        | Frame::Heading { .. }
        | Frame::CodeBlock { .. }
        | Frame::Table { .. }
        | Frame::TableRow(_)
        | Frame::TableCell(_) => {}
    }
}

fn push_inline_segment_into_blocks(blocks: &mut Vec<Block>, segment: InlineSegment) {
    if let Some(Block::Paragraph(segments)) = blocks.last_mut() {
        segments.push(segment);
    } else {
        blocks.push(Block::Paragraph(vec![segment]));
    }
}

enum TextPart<'a> {
    Text(&'a str),
    LiveDemo(SharedString),
}

fn split_live_demo_parts(text: &str) -> Vec<TextPart<'_>> {
    const START: &str = "::Demo{";
    const END: &str = "}::";

    let mut parts = Vec::new();
    let mut cursor = 0;

    while let Some(relative_start) = text[cursor..].find(START) {
        let marker_start = cursor + relative_start;
        if marker_start > cursor {
            parts.push(TextPart::Text(&text[cursor..marker_start]));
        }

        let attr_start = marker_start + START.len();
        let Some(relative_end) = text[attr_start..].find(END) else {
            parts.push(TextPart::Text(&text[marker_start..]));
            cursor = text.len();
            break;
        };
        let marker_end = attr_start + relative_end + END.len();
        let attrs = &text[attr_start..attr_start + relative_end];

        if let Some(component) = parse_demo_component(attrs) {
            parts.push(TextPart::LiveDemo(component));
        } else {
            parts.push(TextPart::Text(&text[marker_start..marker_end]));
        }

        cursor = marker_end;
    }

    if cursor < text.len() {
        parts.push(TextPart::Text(&text[cursor..]));
    }

    parts
}

fn parse_demo_component(attrs: &str) -> Option<SharedString> {
    let component_key = "component=\"";
    let start = attrs.find(component_key)? + component_key.len();
    let rest = &attrs[start..];
    let end = rest.find('"')?;
    let component = &rest[..end];

    (!component.is_empty()).then(|| component.to_string().into())
}

fn parse_code_block_info(info: &str) -> (Option<SharedString>, Option<SharedString>) {
    let info = info.trim();
    if info.is_empty() {
        return (None, None);
    }

    let mut language = None;
    let mut attrs = "";

    if let Some(space_index) = info.find(char::is_whitespace) {
        let first = info[..space_index].trim();
        attrs = info[space_index..].trim();
        if !first.is_empty() && !first.contains('=') {
            language = Some(first.to_string().into());
        }
    } else if !info.contains('=') {
        language = Some(info.to_string().into());
    }

    let source = parse_block_attr(attrs, "src");
    (language, source)
}

fn parse_block_attr(attrs: &str, key: &str) -> Option<SharedString> {
    let key = format!("{key}=");
    let start = attrs.find(&key)? + key.len();
    let rest = &attrs[start..];
    let value = if let Some(stripped) = rest.strip_prefix('"') {
        let end = stripped.find('"')?;
        &stripped[..end]
    } else {
        let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
        &rest[..end]
    };

    (!value.is_empty()).then(|| value.to_string().into())
}

fn load_code_snippet(path: &str) -> Option<&'static str> {
    match path {
        "accordion/basic.rs" => Some(include_str!("../content/snippets/accordion/basic.rs")),
        "accordion/multiple.rs" => Some(include_str!("../content/snippets/accordion/multiple.rs")),
        "accordion/states.rs" => Some(include_str!("../content/snippets/accordion/states.rs")),
        "quick_start/run.sh" => Some(include_str!("../content/snippets/quick_start/run.sh")),
        "quick_start/deps_fedora.sh" => Some(include_str!(
            "../content/snippets/quick_start/deps_fedora.sh"
        )),
        "quick_start/deps_ubuntu.sh" => Some(include_str!(
            "../content/snippets/quick_start/deps_ubuntu.sh"
        )),
        "quick_start/deps_macos.sh" => Some(include_str!(
            "../content/snippets/quick_start/deps_macos.sh"
        )),
        "quick_start/deps_windows.ps1" => Some(include_str!(
            "../content/snippets/quick_start/deps_windows.ps1"
        )),
        "quick_start/create_project.sh" => Some(include_str!(
            "../content/snippets/quick_start/create_project.sh"
        )),
        "quick_start/app_cargo.toml" => Some(include_str!(
            "../content/snippets/quick_start/app_cargo.toml"
        )),
        "quick_start/main_window.rs" => Some(include_str!(
            "../content/snippets/quick_start/main_window.rs"
        )),
        "quick_start/platform_menu.rs" => Some(include_str!(
            "../content/snippets/quick_start/platform_menu.rs"
        )),
        "quick_start/component_view.rs" => Some(include_str!(
            "../content/snippets/quick_start/component_view.rs"
        )),
        "quick_start/verify.sh" => Some(include_str!("../content/snippets/quick_start/verify.sh")),
        "quick_start/init.rs" => Some(include_str!("../content/snippets/quick_start/init.rs")),
        "quick_start/fonts.rs" => Some(include_str!("../content/snippets/quick_start/fonts.rs")),
        "quick_start/components.rs" => Some(include_str!(
            "../content/snippets/quick_start/components.rs"
        )),
        "architecture/render_pipeline.rs" => Some(include_str!(
            "../content/snippets/architecture/render_pipeline.rs"
        )),
        "typography/text.rs" => Some(include_str!("../content/snippets/typography/text.rs")),
        "typography/paragraph.rs" => {
            Some(include_str!("../content/snippets/typography/paragraph.rs"))
        }
        "typography/selectable_text_group.rs" => Some(include_str!(
            "../content/snippets/typography/selectable_text_group.rs"
        )),
        "typography/document_blocks.rs" => Some(include_str!(
            "../content/snippets/typography/document_blocks.rs"
        )),
        "typography/markdown.rs" => {
            Some(include_str!("../content/snippets/typography/markdown.rs"))
        }
        "typography/document_inline.rs" => Some(include_str!(
            "../content/snippets/typography/document_inline.rs"
        )),
        "list/unordered.rs" => Some(include_str!("../content/snippets/list/unordered.rs")),
        "list/custom_unordered.rs" => {
            Some(include_str!("../content/snippets/list/custom_unordered.rs"))
        }
        "list/ordered.rs" => Some(include_str!("../content/snippets/list/ordered.rs")),
        "list/custom_ordered.rs" => {
            Some(include_str!("../content/snippets/list/custom_ordered.rs"))
        }
        "transcript/basic.rs" => Some(include_str!("../content/snippets/transcript/basic.rs")),
        "composer/basic.rs" => Some(include_str!("../content/snippets/composer/basic.rs")),
        "composer/candidates_find.rs" => Some(include_str!(
            "../content/snippets/composer/candidates_find.rs"
        )),
        "markdown/streaming.rs" => Some(include_str!("../content/snippets/markdown/streaming.rs")),
        "markdown/editing.rs" => Some(include_str!("../content/snippets/markdown/editing.rs")),
        "terminal/screen.rs" => Some(include_str!("../content/snippets/terminal/screen.rs")),
        "diff/basic.rs" => Some(include_str!("../content/snippets/diff/basic.rs")),
        "pdf_reader/basic.rs" => Some(include_str!("../content/snippets/pdf_reader/basic.rs")),
        "command_palette/basic.rs" => {
            Some(include_str!("../content/snippets/command_palette/basic.rs"))
        }
        "command_palette/portal_host.rs" => Some(include_str!(
            "../content/snippets/command_palette/portal_host.rs"
        )),
        "virtualized_list/basic.rs" => Some(include_str!(
            "../content/snippets/virtualized_list/basic.rs"
        )),
        "virtualized_list/draggable.rs" => Some(include_str!(
            "../content/snippets/virtualized_list/draggable.rs"
        )),
        "horizontal_list/drag_helpers.rs" => Some(include_str!(
            "../content/snippets/horizontal_list/drag_helpers.rs"
        )),
        "horizontal_list/draggable.rs" => Some(include_str!(
            "../content/snippets/horizontal_list/draggable.rs"
        )),
        "horizontal_list/divider.rs" => Some(include_str!(
            "../content/snippets/horizontal_list/divider.rs"
        )),
        "horizontal_list/basic.rs" => {
            Some(include_str!("../content/snippets/horizontal_list/basic.rs"))
        }
        "affix/top.rs" => Some(include_str!("../content/snippets/affix/top.rs")),
        "affix/bottom.rs" => Some(include_str!("../content/snippets/affix/bottom.rs")),
        "affix/container.rs" => Some(include_str!("../content/snippets/affix/container.rs")),
        "anchor/basic.rs" => Some(include_str!("../content/snippets/anchor/basic.rs")),
        "anchor/nested.rs" => Some(include_str!("../content/snippets/anchor/nested.rs")),
        "anchor/targets.rs" => Some(include_str!("../content/snippets/anchor/targets.rs")),
        "backtop/basic.rs" => Some(include_str!("../content/snippets/backtop/basic.rs")),
        "backtop/custom.rs" => Some(include_str!("../content/snippets/backtop/custom.rs")),
        "backtop/container.rs" => Some(include_str!("../content/snippets/backtop/container.rs")),
        "form/basic.rs" => Some(include_str!("../content/snippets/form/basic.rs")),
        "form/validation.rs" => Some(include_str!("../content/snippets/form/validation.rs")),
        "form/inline.rs" => Some(include_str!("../content/snippets/form/inline.rs")),
        "preview/image_trigger.rs" => {
            Some(include_str!("../content/snippets/preview/image_trigger.rs"))
        }
        "preview/custom_trigger.rs" => Some(include_str!(
            "../content/snippets/preview/custom_trigger.rs"
        )),
        "preview/escape.rs" => Some(include_str!("../content/snippets/preview/escape.rs")),
        "tour/basic.rs" => Some(include_str!("../content/snippets/tour/basic.rs")),
        "tour/middle.rs" => Some(include_str!("../content/snippets/tour/middle.rs")),
        "tour/no_mask.rs" => Some(include_str!("../content/snippets/tour/no_mask.rs")),
        "tour/close_policy.rs" => Some(include_str!("../content/snippets/tour/close_policy.rs")),
        "theme/system_mode.rs" => Some(include_str!("../content/snippets/theme/system_mode.rs")),
        "calendar/events.rs" => Some(include_str!("../content/snippets/calendar/events.rs")),
        "calendar/range.rs" => Some(include_str!("../content/snippets/calendar/range.rs")),
        "carousel/autoplay.rs" => Some(include_str!("../content/snippets/carousel/autoplay.rs")),
        "carousel/basic.rs" => Some(include_str!("../content/snippets/carousel/basic.rs")),
        "carousel/custom.rs" => Some(include_str!("../content/snippets/carousel/custom.rs")),
        "input_tag/basic.rs" => Some(include_str!("../content/snippets/input_tag/basic.rs")),
        "input_tag/duplicates.rs" => {
            Some(include_str!("../content/snippets/input_tag/duplicates.rs"))
        }
        "input_tag/limited.rs" => Some(include_str!("../content/snippets/input_tag/limited.rs")),
        "mention/disabled.rs" => Some(include_str!("../content/snippets/mention/disabled.rs")),
        "mention/issues.rs" => Some(include_str!("../content/snippets/mention/issues.rs")),
        "mention/people.rs" => Some(include_str!("../content/snippets/mention/people.rs")),
        "progress/gradient_complete.rs" => Some(include_str!(
            "../content/snippets/progress/gradient_complete.rs"
        )),
        "tree_select/filterable.rs" => Some(include_str!(
            "../content/snippets/tree_select/filterable.rs"
        )),
        "tree_select/multiple.rs" => {
            Some(include_str!("../content/snippets/tree_select/multiple.rs"))
        }
        "tree_select/single.rs" => Some(include_str!("../content/snippets/tree_select/single.rs")),
        "virtualized_table/basic.rs" => Some(include_str!(
            "../content/snippets/virtualized_table/basic.rs"
        )),
        "virtualized_table/sortable.rs" => Some(include_str!(
            "../content/snippets/virtualized_table/sortable.rs"
        )),
        "virtualized_table/data_table.rs" => Some(include_str!(
            "../content/snippets/virtualized_table/data_table.rs"
        )),
        "virtualized_tree/basic.rs" => Some(include_str!(
            "../content/snippets/virtualized_tree/basic.rs"
        )),
        "virtualized_tree/checkable.rs" => Some(include_str!(
            "../content/snippets/virtualized_tree/checkable.rs"
        )),
        "watermark/cover.rs" => Some(include_str!("../content/snippets/watermark/cover.rs")),
        "watermark/custom.rs" => Some(include_str!("../content/snippets/watermark/custom.rs")),
        "watermark/header.rs" => Some(include_str!("../content/snippets/watermark/header.rs")),
        "button/types.rs" => Some(include_str!("../content/snippets/button/types.rs")),
        "button/secondary.rs" => Some(include_str!("../content/snippets/button/secondary.rs")),
        "button/text.rs" => Some(include_str!("../content/snippets/button/text.rs")),
        "button/sizes.rs" => Some(include_str!("../content/snippets/button/sizes.rs")),
        "button/states.rs" => Some(include_str!("../content/snippets/button/states.rs")),
        "button/rounded.rs" => Some(include_str!("../content/snippets/button/rounded.rs")),
        "button/custom_colors.rs" => {
            Some(include_str!("../content/snippets/button/custom_colors.rs"))
        }
        "button/gradient.rs" => Some(include_str!("../content/snippets/button/gradient.rs")),
        "button/group.rs" => Some(include_str!("../content/snippets/button/group.rs")),
        "alert/types.rs" => Some(include_str!("../content/snippets/alert/types.rs")),
        "alert/description.rs" => Some(include_str!("../content/snippets/alert/description.rs")),
        "alert/closable.rs" => Some(include_str!("../content/snippets/alert/closable.rs")),
        "tag/types.rs" => Some(include_str!("../content/snippets/tag/types.rs")),
        "tag/closable.rs" => Some(include_str!("../content/snippets/tag/closable.rs")),
        "tag/themes.rs" => Some(include_str!("../content/snippets/tag/themes.rs")),
        "tag/sizes.rs" => Some(include_str!("../content/snippets/tag/sizes.rs")),
        "tag/round.rs" => Some(include_str!("../content/snippets/tag/round.rs")),
        "searchable_list/basic.rs" => {
            Some(include_str!("../content/snippets/searchable_list/basic.rs"))
        }
        "searchable_list/filtered.rs" => Some(include_str!(
            "../content/snippets/searchable_list/filtered.rs"
        )),
        "searchable_list/empty.rs" => {
            Some(include_str!("../content/snippets/searchable_list/empty.rs"))
        }
        "autocomplete/basic.rs" => Some(include_str!("../content/snippets/autocomplete/basic.rs")),
        "autocomplete/custom.rs" => {
            Some(include_str!("../content/snippets/autocomplete/custom.rs"))
        }
        "autocomplete/no_suffix.rs" => Some(include_str!(
            "../content/snippets/autocomplete/no_suffix.rs"
        )),
        "autocomplete/disabled.rs" => {
            Some(include_str!("../content/snippets/autocomplete/disabled.rs"))
        }
        "avatar/shapes.rs" => Some(include_str!("../content/snippets/avatar/shapes.rs")),
        "avatar/sizes.rs" => Some(include_str!("../content/snippets/avatar/sizes.rs")),
        "avatar/content.rs" => Some(include_str!("../content/snippets/avatar/content.rs")),
        "area_chart/basic.rs" => Some(include_str!("../content/snippets/area_chart/basic.rs")),
        "area_chart/downsample.rs" => {
            Some(include_str!("../content/snippets/area_chart/downsample.rs"))
        }
        "area_chart/overlay.rs" => Some(include_str!("../content/snippets/area_chart/overlay.rs")),
        "area_chart/stacked.rs" => Some(include_str!("../content/snippets/area_chart/stacked.rs")),
        "area_chart/extreme.rs" => Some(include_str!("../content/snippets/area_chart/extreme.rs")),
        "area_chart/custom.rs" => Some(include_str!("../content/snippets/area_chart/custom.rs")),
        "badge/basic.rs" => Some(include_str!("../content/snippets/badge/basic.rs")),
        "badge/max.rs" => Some(include_str!("../content/snippets/badge/max.rs")),
        "badge/dot.rs" => Some(include_str!("../content/snippets/badge/dot.rs")),
        "badge/visibility.rs" => Some(include_str!("../content/snippets/badge/visibility.rs")),
        "input_number/basic.rs" => Some(include_str!("../content/snippets/input_number/basic.rs")),
        "bar_chart/basic.rs" => Some(include_str!("../content/snippets/bar_chart/basic.rs")),
        "candlestick_chart/basic.rs" => Some(include_str!(
            "../content/snippets/candlestick_chart/basic.rs"
        )),
        "candlestick_chart/custom.rs" => Some(include_str!(
            "../content/snippets/candlestick_chart/custom.rs"
        )),
        "candlestick_chart/dense.rs" => Some(include_str!(
            "../content/snippets/candlestick_chart/dense.rs"
        )),
        "candlestick_chart/extreme.rs" => Some(include_str!(
            "../content/snippets/candlestick_chart/extreme.rs"
        )),
        "bar_chart/grouped.rs" => Some(include_str!("../content/snippets/bar_chart/grouped.rs")),
        "bar_chart/negative.rs" => Some(include_str!("../content/snippets/bar_chart/negative.rs")),
        "bar_chart/gradient.rs" => Some(include_str!("../content/snippets/bar_chart/gradient.rs")),
        "bar_chart/per_bar_gradient.rs" => Some(include_str!(
            "../content/snippets/bar_chart/per_bar_gradient.rs"
        )),
        "bar_chart/stacked.rs" => Some(include_str!("../content/snippets/bar_chart/stacked.rs")),
        "bar_chart/custom.rs" => Some(include_str!("../content/snippets/bar_chart/custom.rs")),
        "highlighted_text/basic.rs" => Some(include_str!(
            "../content/snippets/highlighted_text/basic.rs"
        )),
        "label/basic.rs" => Some(include_str!("../content/snippets/label/basic.rs")),
        "kbd/basic.rs" => Some(include_str!("../content/snippets/kbd/basic.rs")),
        "kbd/composition.rs" => Some(include_str!("../content/snippets/kbd/composition.rs")),
        "kbd/sizes.rs" => Some(include_str!("../content/snippets/kbd/sizes.rs")),
        "otp_input/basic.rs" => Some(include_str!("../content/snippets/otp_input/basic.rs")),
        "otp_input/states.rs" => Some(include_str!("../content/snippets/otp_input/states.rs")),
        "otp_input/masked.rs" => Some(include_str!("../content/snippets/otp_input/masked.rs")),
        "otp_input/interactive.rs" => {
            Some(include_str!("../content/snippets/otp_input/interactive.rs"))
        }
        "spinner/basic.rs" => Some(include_str!("../content/snippets/spinner/basic.rs")),
        "spinner/composition.rs" => {
            Some(include_str!("../content/snippets/spinner/composition.rs"))
        }
        "spinner/colors.rs" => Some(include_str!("../content/snippets/spinner/colors.rs")),
        "spinner/sizes.rs" => Some(include_str!("../content/snippets/spinner/sizes.rs")),
        "spinner/spring.rs" => Some(include_str!("../content/snippets/spinner/spring.rs")),
        "status_bar/shell.rs" => Some(include_str!("../content/snippets/status_bar/shell.rs")),
        "status_bar/tones.rs" => Some(include_str!("../content/snippets/status_bar/tones.rs")),
        "status_bar/custom.rs" => Some(include_str!("../content/snippets/status_bar/custom.rs")),
        "status_bar/advanced.rs" => {
            Some(include_str!("../content/snippets/status_bar/advanced.rs"))
        }
        "operation/basic.rs" => Some(include_str!("../content/snippets/operation/basic.rs")),
        "segment_ratio_bar/top.rs" => {
            Some(include_str!("../content/snippets/segment_ratio_bar/top.rs"))
        }
        "segment_ratio_bar/bottom.rs" => Some(include_str!(
            "../content/snippets/segment_ratio_bar/bottom.rs"
        )),
        "segment_ratio_bar/both.rs" => Some(include_str!(
            "../content/snippets/segment_ratio_bar/both.rs"
        )),
        "segment_ratio_bar/hidden.rs" => Some(include_str!(
            "../content/snippets/segment_ratio_bar/hidden.rs"
        )),
        "segment_ratio_bar/pattern.rs" => Some(include_str!(
            "../content/snippets/segment_ratio_bar/pattern.rs"
        )),
        "segment_ratio_bar/compact.rs" => Some(include_str!(
            "../content/snippets/segment_ratio_bar/compact.rs"
        )),
        "heat_bar/events.rs" => Some(include_str!("../content/snippets/heat_bar/events.rs")),
        "signal_meter/wifi.rs" => Some(include_str!("../content/snippets/signal_meter/wifi.rs")),
        "signal_meter/levels.rs" => {
            Some(include_str!("../content/snippets/signal_meter/levels.rs"))
        }
        "signal_meter/threshold_colors.rs" => Some(include_str!(
            "../content/snippets/signal_meter/threshold_colors.rs"
        )),
        "signal_meter/mobile.rs" => {
            Some(include_str!("../content/snippets/signal_meter/mobile.rs"))
        }
        "tag/flow.rs" => Some(include_str!("../content/snippets/tag/flow.rs")),
        "bar_chart/standalone.rs" => {
            Some(include_str!("../content/snippets/bar_chart/standalone.rs"))
        }
        "bar_chart/standalone_styles.rs" => Some(include_str!(
            "../content/snippets/bar_chart/standalone_styles.rs"
        )),
        "input_number/vertical.rs" => {
            Some(include_str!("../content/snippets/input_number/vertical.rs"))
        }
        "input_number/precision.rs" => Some(include_str!(
            "../content/snippets/input_number/precision.rs"
        )),
        "textarea/basic.rs" => Some(include_str!("../content/snippets/textarea/basic.rs")),
        "textarea/limit.rs" => Some(include_str!("../content/snippets/textarea/limit.rs")),
        "checkbox/basic.rs" => Some(include_str!("../content/snippets/checkbox/basic.rs")),
        "checkbox/group.rs" => Some(include_str!("../content/snippets/checkbox/group.rs")),
        "checkbox/buttons.rs" => Some(include_str!("../content/snippets/checkbox/buttons.rs")),
        "checkbox/custom.rs" => Some(include_str!("../content/snippets/checkbox/custom.rs")),
        "todo/basic.rs" => Some(include_str!("../content/snippets/todo/basic.rs")),
        "todo/custom.rs" => Some(include_str!("../content/snippets/todo/custom.rs")),
        "todo/changes.rs" => Some(include_str!("../content/snippets/todo/changes.rs")),
        "radio/basic.rs" => Some(include_str!("../content/snippets/radio/basic.rs")),
        "radio/group.rs" => Some(include_str!("../content/snippets/radio/group.rs")),
        "radio/buttons.rs" => Some(include_str!("../content/snippets/radio/buttons.rs")),
        "radio/custom.rs" => Some(include_str!("../content/snippets/radio/custom.rs")),
        "select/basic.rs" => Some(include_str!("../content/snippets/select/basic.rs")),
        "select/searchable.rs" => Some(include_str!("../content/snippets/select/searchable.rs")),
        "select/grouped.rs" => Some(include_str!("../content/snippets/select/grouped.rs")),
        "select/multiple.rs" => Some(include_str!("../content/snippets/select/multiple.rs")),
        "select/clear.rs" => Some(include_str!("../content/snippets/select/clear.rs")),
        "select/footer.rs" => Some(include_str!("../content/snippets/select/footer.rs")),
        "slider/basic.rs" => Some(include_str!("../content/snippets/slider/basic.rs")),
        "slider/step.rs" => Some(include_str!("../content/snippets/slider/step.rs")),
        "rate/basic.rs" => Some(include_str!("../content/snippets/rate/basic.rs")),
        "rate/custom.rs" => Some(include_str!("../content/snippets/rate/custom.rs")),
        "code_block/basic.rs" => Some(include_str!("../content/snippets/code_block/basic.rs")),
        "code_block/language.rs" => {
            Some(include_str!("../content/snippets/code_block/language.rs"))
        }
        "code_block/theme.rs" => Some(include_str!("../content/snippets/code_block/theme.rs")),
        "code_block/inline.rs" => Some(include_str!("../content/snippets/code_block/inline.rs")),
        "code_editor/basic.rs" => Some(include_str!("../content/snippets/code_editor/basic.rs")),
        "code_editor/advanced.rs" => {
            Some(include_str!("../content/snippets/code_editor/advanced.rs"))
        }
        "code_editor/languages.rs" => {
            Some(include_str!("../content/snippets/code_editor/languages.rs"))
        }
        "code_editor/configuration.rs" => Some(include_str!(
            "../content/snippets/code_editor/configuration.rs"
        )),
        "code_editor/line_height.rs" => Some(include_str!(
            "../content/snippets/code_editor/line_height.rs"
        )),
        "code_editor/indent_guides.rs" => Some(include_str!(
            "../content/snippets/code_editor/indent_guides.rs"
        )),
        "code_editor/folding.rs" => {
            Some(include_str!("../content/snippets/code_editor/folding.rs"))
        }
        "code_editor/theme.rs" => Some(include_str!("../content/snippets/code_editor/theme.rs")),
        "code_editor/config_file.rs" => Some(include_str!(
            "../content/snippets/code_editor/config_file.rs"
        )),
        "code_editor/diagnostics.rs" => Some(include_str!(
            "../content/snippets/code_editor/diagnostics.rs"
        )),
        "input/basic.rs" => Some(include_str!("../content/snippets/input/basic.rs")),
        "input/password.rs" => Some(include_str!("../content/snippets/input/password.rs")),
        "input/affix.rs" => Some(include_str!("../content/snippets/input/affix.rs")),
        "input/states.rs" => Some(include_str!("../content/snippets/input/states.rs")),
        "switch/basic.rs" => Some(include_str!("../content/snippets/switch/basic.rs")),
        "switch/disabled.rs" => Some(include_str!("../content/snippets/switch/disabled.rs")),
        "switch/callback.rs" => Some(include_str!("../content/snippets/switch/callback.rs")),
        "message/types.rs" => Some(include_str!("../content/snippets/message/types.rs")),
        "message/formatting.rs" => Some(include_str!("../content/snippets/message/formatting.rs")),
        "qr_code/basic.rs" => Some(include_str!("../content/snippets/qr_code/basic.rs")),
        "qr_code/style.rs" => Some(include_str!("../content/snippets/qr_code/style.rs")),
        "qr_code/decode.rs" => Some(include_str!("../content/snippets/qr_code/decode.rs")),
        "progress/basic.rs" => Some(include_str!("../content/snippets/progress/basic.rs")),
        "progress/inside.rs" => Some(include_str!("../content/snippets/progress/inside.rs")),
        "progress/status.rs" => Some(include_str!("../content/snippets/progress/status.rs")),
        "progress/color.rs" => Some(include_str!("../content/snippets/progress/color.rs")),
        "progress/circle.rs" => Some(include_str!("../content/snippets/progress/circle.rs")),
        "progress/custom.rs" => Some(include_str!("../content/snippets/progress/custom.rs")),
        "progress/circle_gradient.rs" => Some(include_str!(
            "../content/snippets/progress/circle_gradient.rs"
        )),
        "loading/basic.rs" => Some(include_str!("../content/snippets/loading/basic.rs")),
        "loading/fullscreen.rs" => Some(include_str!("../content/snippets/loading/fullscreen.rs")),
        "link/variants.rs" => Some(include_str!("../content/snippets/link/variants.rs")),
        "link/underline.rs" => Some(include_str!("../content/snippets/link/underline.rs")),
        "link/states.rs" => Some(include_str!("../content/snippets/link/states.rs")),
        "link/icons.rs" => Some(include_str!("../content/snippets/link/icons.rs")),
        "link/keyboard.rs" => Some(include_str!("../content/snippets/link/keyboard.rs")),
        "line_chart/empty.rs" => Some(include_str!("../content/snippets/line_chart/empty.rs")),
        "line_chart/multi.rs" => Some(include_str!("../content/snippets/line_chart/multi.rs")),
        "line_chart/basic.rs" => Some(include_str!("../content/snippets/line_chart/basic.rs")),
        "line_chart/downsample.rs" => {
            Some(include_str!("../content/snippets/line_chart/downsample.rs"))
        }
        "line_chart/custom.rs" => Some(include_str!("../content/snippets/line_chart/custom.rs")),
        "line_chart/line_styles.rs" => Some(include_str!(
            "../content/snippets/line_chart/line_styles.rs"
        )),
        "pie_chart/basic.rs" => Some(include_str!("../content/snippets/pie_chart/basic.rs")),
        "pie_chart/custom.rs" => Some(include_str!("../content/snippets/pie_chart/custom.rs")),
        "ring_chart/basic.rs" => Some(include_str!("../content/snippets/ring_chart/basic.rs")),
        "ring_chart/custom.rs" => Some(include_str!("../content/snippets/ring_chart/custom.rs")),
        "ring_chart/external.rs" => {
            Some(include_str!("../content/snippets/ring_chart/external.rs"))
        }
        "sparkline/basic.rs" => Some(include_str!("../content/snippets/sparkline/basic.rs")),
        "sparkline/tiny.rs" => Some(include_str!("../content/snippets/sparkline/tiny.rs")),
        "sparkline/cards.rs" => Some(include_str!("../content/snippets/sparkline/cards.rs")),
        "sparkline/downsample.rs" => {
            Some(include_str!("../content/snippets/sparkline/downsample.rs"))
        }
        "sparkline/area.rs" => Some(include_str!("../content/snippets/sparkline/area.rs")),
        "sparkline/styles.rs" => Some(include_str!("../content/snippets/sparkline/styles.rs")),
        "skeleton/basic.rs" => Some(include_str!("../content/snippets/skeleton/basic.rs")),
        "skeleton/variants.rs" => Some(include_str!("../content/snippets/skeleton/variants.rs")),
        "skeleton/template.rs" => Some(include_str!("../content/snippets/skeleton/template.rs")),
        "result/success.rs" => Some(include_str!("../content/snippets/result/success.rs")),
        "result/statuses.rs" => Some(include_str!("../content/snippets/result/statuses.rs")),
        "statistic/basic.rs" => Some(include_str!("../content/snippets/statistic/basic.rs")),
        "statistic/affix.rs" => Some(include_str!("../content/snippets/statistic/affix.rs")),
        "statistic/icons.rs" => Some(include_str!("../content/snippets/statistic/icons.rs")),
        "statistic/layout.rs" => Some(include_str!("../content/snippets/statistic/layout.rs")),
        "card/basic.rs" => Some(include_str!("../content/snippets/card/basic.rs")),
        "card/footer.rs" => Some(include_str!("../content/snippets/card/footer.rs")),
        "card/layout.rs" => Some(include_str!("../content/snippets/card/layout.rs")),
        "empty/basic.rs" => Some(include_str!("../content/snippets/empty/basic.rs")),
        "empty/description.rs" => Some(include_str!("../content/snippets/empty/description.rs")),
        "empty/image.rs" => Some(include_str!("../content/snippets/empty/image.rs")),
        "empty/extra.rs" => Some(include_str!("../content/snippets/empty/extra.rs")),
        "steps/basic.rs" => Some(include_str!("../content/snippets/steps/basic.rs")),
        "steps/description.rs" => Some(include_str!("../content/snippets/steps/description.rs")),
        "steps/status.rs" => Some(include_str!("../content/snippets/steps/status.rs")),
        "steps/vertical.rs" => Some(include_str!("../content/snippets/steps/vertical.rs")),
        "timeline/basic.rs" => Some(include_str!("../content/snippets/timeline/basic.rs")),
        "timeline/custom.rs" => Some(include_str!("../content/snippets/timeline/custom.rs")),
        "timer/result.rs" => Some(include_str!("../content/snippets/timer/result.rs")),
        "timer/units.rs" => Some(include_str!("../content/snippets/timer/units.rs")),
        "timer/count_down.rs" => Some(include_str!("../content/snippets/timer/count_down.rs")),
        "timer/clock.rs" => Some(include_str!("../content/snippets/timer/clock.rs")),
        "timer/count_up.rs" => Some(include_str!("../content/snippets/timer/count_up.rs")),
        "timer/controls.rs" => Some(include_str!("../content/snippets/timer/controls.rs")),
        "timeline/placement.rs" => Some(include_str!("../content/snippets/timeline/placement.rs")),
        "timeline/reverse.rs" => Some(include_str!("../content/snippets/timeline/reverse.rs")),
        "breadcrumb/basic.rs" => Some(include_str!("../content/snippets/breadcrumb/basic.rs")),
        "breadcrumb/icon.rs" => Some(include_str!("../content/snippets/breadcrumb/icon.rs")),
        "breadcrumb/separator.rs" => {
            Some(include_str!("../content/snippets/breadcrumb/separator.rs"))
        }
        "breadcrumb/separator_icon.rs" => Some(include_str!(
            "../content/snippets/breadcrumb/separator_icon.rs"
        )),
        "breadcrumb/clickable.rs" => {
            Some(include_str!("../content/snippets/breadcrumb/clickable.rs"))
        }
        "page_header/basic.rs" => Some(include_str!("../content/snippets/page_header/basic.rs")),
        "page_header/extra.rs" => Some(include_str!("../content/snippets/page_header/extra.rs")),
        "page_header/full.rs" => Some(include_str!("../content/snippets/page_header/full.rs")),
        "segmented/basic.rs" => Some(include_str!("../content/snippets/segmented/basic.rs")),
        "settings/page.rs" => Some(include_str!("../content/snippets/settings/page.rs")),
        "settings/sensitive.rs" => Some(include_str!("../content/snippets/settings/sensitive.rs")),
        "segmented/disabled.rs" => Some(include_str!("../content/snippets/segmented/disabled.rs")),
        "segmented/block.rs" => Some(include_str!("../content/snippets/segmented/block.rs")),
        "tooltip/basic.rs" => Some(include_str!("../content/snippets/tooltip/basic.rs")),
        "tooltip/more.rs" => Some(include_str!("../content/snippets/tooltip/more.rs")),
        "overlay/lifecycle.rs" => Some(include_str!("../content/snippets/overlay/lifecycle.rs")),
        "popover/basic.rs" => Some(include_str!("../content/snippets/popover/basic.rs")),
        "popover/placements.rs" => Some(include_str!("../content/snippets/popover/placements.rs")),
        "popover/close_strategy.rs" => Some(include_str!(
            "../content/snippets/popover/close_strategy.rs"
        )),
        "popconfirm/basic.rs" => Some(include_str!("../content/snippets/popconfirm/basic.rs")),
        "popconfirm/placements.rs" => {
            Some(include_str!("../content/snippets/popconfirm/placements.rs"))
        }
        "popconfirm/custom_text.rs" => Some(include_str!(
            "../content/snippets/popconfirm/custom_text.rs"
        )),
        "dropdown/basic.rs" => Some(include_str!("../content/snippets/dropdown/basic.rs")),
        "dropdown/scrollable.rs" => {
            Some(include_str!("../content/snippets/dropdown/scrollable.rs"))
        }
        "dropdown/close_strategy.rs" => Some(include_str!(
            "../content/snippets/dropdown/close_strategy.rs"
        )),
        "dropdown/placements.rs" => {
            Some(include_str!("../content/snippets/dropdown/placements.rs"))
        }
        "dropdown_button/basic.rs" => {
            Some(include_str!("../content/snippets/dropdown_button/basic.rs"))
        }
        "dropdown_button/scrollable.rs" => Some(include_str!(
            "../content/snippets/dropdown_button/scrollable.rs"
        )),
        "dropdown_button/split.rs" => {
            Some(include_str!("../content/snippets/dropdown_button/split.rs"))
        }
        "dropdown_button/item_states.rs" => Some(include_str!(
            "../content/snippets/dropdown_button/item_states.rs"
        )),
        "dropdown_button/sizes.rs" => {
            Some(include_str!("../content/snippets/dropdown_button/sizes.rs"))
        }
        "message_box/basic.rs" => Some(include_str!("../content/snippets/message_box/basic.rs")),
        "message_box/manual_close.rs" => Some(include_str!(
            "../content/snippets/message_box/manual_close.rs"
        )),
        "notification/types.rs" => Some(include_str!("../content/snippets/notification/types.rs")),
        "upload/basic.rs" => Some(include_str!("../content/snippets/upload/basic.rs")),
        "upload/drag.rs" => Some(include_str!("../content/snippets/upload/drag.rs")),
        "upload/picture_card.rs" => {
            Some(include_str!("../content/snippets/upload/picture_card.rs"))
        }
        "upload/limits.rs" => Some(include_str!("../content/snippets/upload/limits.rs")),
        "transfer/basic.rs" => Some(include_str!("../content/snippets/transfer/basic.rs")),
        "transfer/filterable.rs" => {
            Some(include_str!("../content/snippets/transfer/filterable.rs"))
        }
        "transfer/disabled.rs" => Some(include_str!("../content/snippets/transfer/disabled.rs")),
        "tree/basic.rs" => Some(include_str!("../content/snippets/tree/basic.rs")),
        "tree/checkable.rs" => Some(include_str!("../content/snippets/tree/checkable.rs")),
        "navigation_menu/horizontal.rs" => Some(include_str!(
            "../content/snippets/navigation_menu/horizontal.rs"
        )),
        "navigation_menu/vertical.rs" => Some(include_str!(
            "../content/snippets/navigation_menu/vertical.rs"
        )),
        "navigation_menu/collapsed.rs" => Some(include_str!(
            "../content/snippets/navigation_menu/collapsed.rs"
        )),
        "pagination/basic.rs" => Some(include_str!("../content/snippets/pagination/basic.rs")),
        "pagination/background.rs" => {
            Some(include_str!("../content/snippets/pagination/background.rs"))
        }
        "pagination/advanced.rs" => {
            Some(include_str!("../content/snippets/pagination/advanced.rs"))
        }
        "tabs/basic.rs" => Some(include_str!("../content/snippets/tabs/basic.rs")),
        "tabs/stretch.rs" => Some(include_str!("../content/snippets/tabs/stretch.rs")),
        "tabs/card.rs" => Some(include_str!("../content/snippets/tabs/card.rs")),
        "tabs/border_card.rs" => Some(include_str!("../content/snippets/tabs/border_card.rs")),
        "tabs/position.rs" => Some(include_str!("../content/snippets/tabs/position.rs")),
        "tabs/editable.rs" => Some(include_str!("../content/snippets/tabs/editable.rs")),
        "layout/divider.rs" => Some(include_str!("../content/snippets/layout/divider.rs")),
        "layout/space.rs" => Some(include_str!("../content/snippets/layout/space.rs")),
        "layout/grid.rs" => Some(include_str!("../content/snippets/layout/grid.rs")),
        "layout/accessible.rs" => Some(include_str!("../content/snippets/layout/accessible.rs")),
        "container/space.rs" => Some(include_str!("../content/snippets/container/space.rs")),
        "container/divider.rs" => Some(include_str!("../content/snippets/container/divider.rs")),
        "container/layout.rs" => Some(include_str!("../content/snippets/container/layout.rs")),
        "splitter/basic.rs" => Some(include_str!("../content/snippets/splitter/basic.rs")),
        "scrollbar/basic.rs" => Some(include_str!("../content/snippets/scrollbar/basic.rs")),
        "scrollbar/cards.rs" => Some(include_str!("../content/snippets/scrollbar/cards.rs")),
        "scrollbar/article.rs" => Some(include_str!("../content/snippets/scrollbar/article.rs")),
        "scrollbar/compact.rs" => Some(include_str!("../content/snippets/scrollbar/compact.rs")),
        "shell/basic.rs" => Some(include_str!("../content/snippets/shell/basic.rs")),
        "shell/full_product.rs" => Some(include_str!("../content/snippets/shell/full_product.rs")),
        "shell/content_first.rs" => {
            Some(include_str!("../content/snippets/shell/content_first.rs"))
        }
        "shell/minimal.rs" => Some(include_str!("../content/snippets/shell/minimal.rs")),
        "sidebar/basic.rs" => Some(include_str!("../content/snippets/sidebar/basic.rs")),
        "sidebar/brand.rs" => Some(include_str!("../content/snippets/sidebar/brand.rs")),
        "sidebar/scrollable.rs" => Some(include_str!("../content/snippets/sidebar/scrollable.rs")),
        "sidebar/inspector.rs" => Some(include_str!("../content/snippets/sidebar/inspector.rs")),
        "sidebar/icon_rail.rs" => Some(include_str!("../content/snippets/sidebar/icon_rail.rs")),
        "sidebar/custom_slots.rs" => {
            Some(include_str!("../content/snippets/sidebar/custom_slots.rs"))
        }
        "titlebar/basic.rs" => Some(include_str!("../content/snippets/titlebar/basic.rs")),
        "titlebar/window_controls.rs" => Some(include_str!(
            "../content/snippets/titlebar/window_controls.rs"
        )),
        "titlebar/window_controls_right.rs" => Some(include_str!(
            "../content/snippets/titlebar/window_controls_right.rs"
        )),
        "titlebar/window_controls_left.rs" => Some(include_str!(
            "../content/snippets/titlebar/window_controls_left.rs"
        )),
        "titlebar/command_center.rs" => Some(include_str!(
            "../content/snippets/titlebar/command_center.rs"
        )),
        "titlebar/borderless.rs" => {
            Some(include_str!("../content/snippets/titlebar/borderless.rs"))
        }
        "descriptions/basic.rs" => Some(include_str!("../content/snippets/descriptions/basic.rs")),
        "descriptions/border.rs" => {
            Some(include_str!("../content/snippets/descriptions/border.rs"))
        }
        "descriptions/vertical.rs" => {
            Some(include_str!("../content/snippets/descriptions/vertical.rs"))
        }
        "table/sortable.rs" => Some(include_str!("../content/snippets/table/sortable.rs")),
        "table/basic.rs" => Some(include_str!("../content/snippets/table/basic.rs")),
        "table/stripe_border.rs" => {
            Some(include_str!("../content/snippets/table/stripe_border.rs"))
        }
        "table/fixed_header.rs" => Some(include_str!("../content/snippets/table/fixed_header.rs")),
        "table/loading.rs" => Some(include_str!("../content/snippets/table/loading.rs")),
        "table/empty.rs" => Some(include_str!("../content/snippets/table/empty.rs")),
        "color_picker/basic.rs" => Some(include_str!("../content/snippets/color_picker/basic.rs")),
        "color_picker/presets.rs" => {
            Some(include_str!("../content/snippets/color_picker/presets.rs"))
        }
        "color_picker/compact.rs" => {
            Some(include_str!("../content/snippets/color_picker/compact.rs"))
        }
        "color_picker/disabled.rs" => {
            Some(include_str!("../content/snippets/color_picker/disabled.rs"))
        }
        "time_picker/basic.rs" => Some(include_str!("../content/snippets/time_picker/basic.rs")),
        "time_picker/formatted.rs" => {
            Some(include_str!("../content/snippets/time_picker/formatted.rs"))
        }
        "time_picker/stepped.rs" => {
            Some(include_str!("../content/snippets/time_picker/stepped.rs"))
        }
        "time_picker/no_seconds.rs" => Some(include_str!(
            "../content/snippets/time_picker/no_seconds.rs"
        )),
        "time_picker/disabled.rs" => {
            Some(include_str!("../content/snippets/time_picker/disabled.rs"))
        }
        "tray/basic.rs" => Some(include_str!("../content/snippets/tray/basic.rs")),
        "tray/dynamic_icon.rs" => Some(include_str!("../content/snippets/tray/dynamic_icon.rs")),
        "tray/checkbox.rs" => Some(include_str!("../content/snippets/tray/checkbox.rs")),
        "tray/nested_menu.rs" => Some(include_str!("../content/snippets/tray/nested_menu.rs")),
        "tray/residency.rs" => Some(include_str!("../content/snippets/tray/residency.rs")),
        "tray/close_confirm.rs" => Some(include_str!("../content/snippets/tray/close_confirm.rs")),
        "icon/lucide.rs" => Some(include_str!("../content/snippets/icon/lucide.rs")),
        "icon/libraries.rs" => Some(include_str!("../content/snippets/icon/libraries.rs")),
        "icon/colors.rs" => Some(include_str!("../content/snippets/icon/colors.rs")),
        "icon/sizes.rs" => Some(include_str!("../content/snippets/icon/sizes.rs")),
        "image/basic.rs" => Some(include_str!("../content/snippets/image/basic.rs")),
        "image/fit.rs" => Some(include_str!("../content/snippets/image/fit.rs")),
        "image/states.rs" => Some(include_str!("../content/snippets/image/states.rs")),
        "image/preview.rs" => Some(include_str!("../content/snippets/image/preview.rs")),
        "cascader/basic.rs" => Some(include_str!("../content/snippets/cascader/basic.rs")),
        "cascader/selected.rs" => Some(include_str!("../content/snippets/cascader/selected.rs")),
        "cascader/disabled.rs" => Some(include_str!("../content/snippets/cascader/disabled.rs")),
        "cascader/filterable.rs" => {
            Some(include_str!("../content/snippets/cascader/filterable.rs"))
        }
        "cascader/lazy.rs" => Some(include_str!("../content/snippets/cascader/lazy.rs")),
        "collapse/basic.rs" => Some(include_str!("../content/snippets/collapse/basic.rs")),
        "collapse/accordion.rs" => Some(include_str!("../content/snippets/collapse/accordion.rs")),
        "date_picker/basic.rs" => Some(include_str!("../content/snippets/date_picker/basic.rs")),
        "date_picker/formatted.rs" => {
            Some(include_str!("../content/snippets/date_picker/formatted.rs"))
        }
        "date_picker/range.rs" => Some(include_str!("../content/snippets/date_picker/range.rs")),
        "date_picker/month.rs" => Some(include_str!("../content/snippets/date_picker/month.rs")),
        "date_picker/month_range.rs" => Some(include_str!(
            "../content/snippets/date_picker/month_range.rs"
        )),
        "date_picker/year.rs" => Some(include_str!("../content/snippets/date_picker/year.rs")),
        "date_picker/year_range.rs" => Some(include_str!(
            "../content/snippets/date_picker/year_range.rs"
        )),
        "date_picker/disabled.rs" => {
            Some(include_str!("../content/snippets/date_picker/disabled.rs"))
        }
        "date_time_picker/basic.rs" => Some(include_str!(
            "../content/snippets/date_time_picker/basic.rs"
        )),
        "date_time_picker/formatted.rs" => Some(include_str!(
            "../content/snippets/date_time_picker/formatted.rs"
        )),
        "date_time_picker/stepped.rs" => Some(include_str!(
            "../content/snippets/date_time_picker/stepped.rs"
        )),
        "date_time_picker/no_seconds.rs" => Some(include_str!(
            "../content/snippets/date_time_picker/no_seconds.rs"
        )),
        "date_time_picker/range.rs" => Some(include_str!(
            "../content/snippets/date_time_picker/range.rs"
        )),
        "date_time_picker/disabled.rs" => Some(include_str!(
            "../content/snippets/date_time_picker/disabled.rs"
        )),
        "dialog/basic.rs" => Some(include_str!("../content/snippets/dialog/basic.rs")),
        "dialog/nested.rs" => Some(include_str!("../content/snippets/dialog/nested.rs")),
        "dialog/manual_close.rs" => {
            Some(include_str!("../content/snippets/dialog/manual_close.rs"))
        }
        "dialog/custom_content.rs" => {
            Some(include_str!("../content/snippets/dialog/custom_content.rs"))
        }
        "group_box/basic.rs" => Some(include_str!("../content/snippets/group_box/basic.rs")),
        "hover_card/basic.rs" => Some(include_str!("../content/snippets/hover_card/basic.rs")),
        "scrollable_mask/basic.rs" => {
            Some(include_str!("../content/snippets/scrollable_mask/basic.rs"))
        }
        "clipboard/helper.rs" => Some(include_str!("../content/snippets/clipboard/helper.rs")),
        "focus_trap/policy.rs" => Some(include_str!("../content/snippets/focus_trap/policy.rs")),
        "menu/descriptor.rs" => Some(include_str!("../content/snippets/menu/descriptor.rs")),
        "menu/bar.rs" => Some(include_str!("../content/snippets/menu/bar.rs")),
        "menu/gpui_register.rs" => Some(include_str!("../content/snippets/menu/gpui_register.rs")),
        "menu/window_usage.rs" => Some(include_str!("../content/snippets/menu/window_usage.rs")),
        "menu/actions.rs" => Some(include_str!("../content/snippets/menu/actions.rs")),
        "drawer/placements.rs" => Some(include_str!("../content/snippets/drawer/placements.rs")),
        "drawer/sizes.rs" => Some(include_str!("../content/snippets/drawer/sizes.rs")),
        "drawer/sheet_placements.rs" => Some(include_str!(
            "../content/snippets/drawer/sheet_placements.rs"
        )),
        "drawer/sheet_controlled.rs" => Some(include_str!(
            "../content/snippets/drawer/sheet_controlled.rs"
        )),
        "dock_layout/workbench.rs" => {
            Some(include_str!("../content/snippets/dock_layout/workbench.rs"))
        }
        "dock_layout/inspector.rs" => {
            Some(include_str!("../content/snippets/dock_layout/inspector.rs"))
        }
        "drawer/manual_close.rs" => {
            Some(include_str!("../content/snippets/drawer/manual_close.rs"))
        }
        "markdown/state_machine.rs" => Some(include_str!(
            "../content/snippets/markdown/state_machine.rs"
        )),
        "live_demo/button.rs" => Some(include_str!("../content/snippets/live_demo/button.rs")),
        "authoring/code_block.rs" => {
            Some(include_str!("../content/snippets/authoring/code_block.rs"))
        }
        "about/doc_rule.rs" => Some(include_str!("../content/snippets/about/doc_rule.rs")),
        "gallery/affix_demo.rs" => {
            Some(include_str!("../../liora-gallery/src/demos/affix_demo.rs"))
        }
        "gallery/alert_demo.rs" => {
            Some(include_str!("../../liora-gallery/src/demos/alert_demo.rs"))
        }
        "gallery/anchor_demo.rs" => {
            Some(include_str!("../../liora-gallery/src/demos/anchor_demo.rs"))
        }
        "gallery/area_chart_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/area_chart_demo.rs"
        )),
        "gallery/autocomplete_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/autocomplete_demo.rs"
        )),
        "gallery/avatar_demo.rs" => {
            Some(include_str!("../../liora-gallery/src/demos/avatar_demo.rs"))
        }
        "gallery/backtop_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/backtop_demo.rs"
        )),
        "gallery/badge_demo.rs" => {
            Some(include_str!("../../liora-gallery/src/demos/badge_demo.rs"))
        }
        "gallery/bar_chart_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/bar_chart_demo.rs"
        )),
        "gallery/breadcrumb_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/breadcrumb_demo.rs"
        )),
        "gallery/button_demo.rs" => {
            Some(include_str!("../../liora-gallery/src/demos/button_demo.rs"))
        }
        "gallery/card_demo.rs" => Some(include_str!("../../liora-gallery/src/demos/card_demo.rs")),
        "gallery/cascader_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/cascader_demo.rs"
        )),
        "gallery/code_block_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/code_block_demo.rs"
        )),
        "gallery/collapse_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/collapse_demo.rs"
        )),
        "gallery/color_picker_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/color_picker_demo.rs"
        )),
        "gallery/container_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/container_demo.rs"
        )),
        "gallery/date_picker_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/date_picker_demo.rs"
        )),
        "gallery/date_time_picker_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/date_time_picker_demo.rs"
        )),
        "gallery/descriptions_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/descriptions_demo.rs"
        )),
        "gallery/dialog_demo.rs" => {
            Some(include_str!("../../liora-gallery/src/demos/dialog_demo.rs"))
        }
        "gallery/drawer_demo.rs" => {
            Some(include_str!("../../liora-gallery/src/demos/drawer_demo.rs"))
        }
        "gallery/dropdown_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/dropdown_demo.rs"
        )),
        "gallery/dropdown_button_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/dropdown_button_demo.rs"
        )),
        "gallery/empty_demo.rs" => {
            Some(include_str!("../../liora-gallery/src/demos/empty_demo.rs"))
        }
        "gallery/form_controls_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/form_controls_demo.rs"
        )),
        "gallery/form_demo.rs" => Some(include_str!("../../liora-gallery/src/demos/form_demo.rs")),
        "gallery/grid_demo.rs" => Some(include_str!("../../liora-gallery/src/demos/grid_demo.rs")),
        "gallery/icon_demo.rs" => Some(include_str!("../../liora-gallery/src/demos/icon_demo.rs")),
        "gallery/icon_libraries_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/icon_libraries_demo.rs"
        )),
        "gallery/image_demo.rs" => {
            Some(include_str!("../../liora-gallery/src/demos/image_demo.rs"))
        }
        "gallery/layout_demo.rs" => {
            Some(include_str!("../../liora-gallery/src/demos/layout_demo.rs"))
        }
        "gallery/link_demo.rs" => Some(include_str!("../../liora-gallery/src/demos/link_demo.rs")),
        "gallery/line_chart_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/line_chart_demo.rs"
        )),
        "gallery/pie_chart_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/pie_chart_demo.rs"
        )),
        "gallery/ring_chart_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/ring_chart_demo.rs"
        )),
        "gallery/loading_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/loading_demo.rs"
        )),
        "gallery/menu_demo.rs" => Some(include_str!("../../liora-gallery/src/demos/menu_demo.rs")),
        "gallery/message_box_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/message_box_demo.rs"
        )),
        "gallery/message_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/message_demo.rs"
        )),
        "gallery/notification_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/notification_demo.rs"
        )),
        "gallery/page_header_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/page_header_demo.rs"
        )),
        "gallery/paragraph_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/paragraph_demo.rs"
        )),
        "gallery/pagination_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/pagination_demo.rs"
        )),
        "gallery/popconfirm_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/popconfirm_demo.rs"
        )),
        "gallery/popover_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/popover_demo.rs"
        )),
        "gallery/preview_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/preview_demo.rs"
        )),
        "gallery/progress_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/progress_demo.rs"
        )),
        "gallery/result_demo.rs" => {
            Some(include_str!("../../liora-gallery/src/demos/result_demo.rs"))
        }
        "gallery/scrollbar_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/scrollbar_demo.rs"
        )),
        "gallery/segmented_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/segmented_demo.rs"
        )),
        "gallery/skeleton_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/skeleton_demo.rs"
        )),
        "gallery/splitter_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/splitter_demo.rs"
        )),
        "gallery/statistic_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/statistic_demo.rs"
        )),
        "gallery/steps_demo.rs" => {
            Some(include_str!("../../liora-gallery/src/demos/steps_demo.rs"))
        }
        "gallery/table_demo.rs" => {
            Some(include_str!("../../liora-gallery/src/demos/table_demo.rs"))
        }
        "gallery/tabs_demo.rs" => Some(include_str!("../../liora-gallery/src/demos/tabs_demo.rs")),
        "gallery/tag_demo.rs" => Some(include_str!("../../liora-gallery/src/demos/tag_demo.rs")),
        "gallery/text_demo.rs" => Some(include_str!("../../liora-gallery/src/demos/text_demo.rs")),
        "gallery/time_picker_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/time_picker_demo.rs"
        )),
        "gallery/timeline_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/timeline_demo.rs"
        )),
        "gallery/tooltip_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/tooltip_demo.rs"
        )),
        "gallery/transfer_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/transfer_demo.rs"
        )),
        "gallery/tree_demo.rs" => Some(include_str!("../../liora-gallery/src/demos/tree_demo.rs")),
        "gallery/typography_demo.rs" => Some(include_str!(
            "../../liora-gallery/src/demos/typography_demo.rs"
        )),
        "typography/multilingual.rs" => Some(include_str!(
            "../content/snippets/typography/multilingual.rs"
        )),
        "typography/titles.rs" => Some(include_str!("../content/snippets/typography/titles.rs")),
        "gallery/upload_demo.rs" => {
            Some(include_str!("../../liora-gallery/src/demos/upload_demo.rs"))
        }
        _ => None,
    }
}

impl RenderOnce for MarkdownDocument {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();

        let children = self
            .blocks
            .into_iter()
            .map(|block| block.render(&theme, cx))
            .collect::<Vec<_>>();

        Space::new().vertical().gap_lg().children(children)
    }
}

impl Block {
    fn render(self, theme: &liora_theme::Theme, cx: &mut App) -> AnyElement {
        match self {
            Self::Paragraph(segments) => render_paragraph(segments, theme),
            Self::Heading { level, content } => {
                let heading = Title::new(inline_plain_text(&content));
                match level {
                    HeadingLevel::H1 => heading.h1(),
                    HeadingLevel::H2 => heading.h2(),
                    HeadingLevel::H3 => heading.h3(),
                    HeadingLevel::H4 => heading.h4(),
                    HeadingLevel::H5 => heading.h5(),
                    HeadingLevel::H6 => heading.h6(),
                }
                .into_any_element()
            }
            Self::BlockQuote(blocks) => div()
                .border_l_1()
                .border_color(theme.primary.base)
                .pl_4()
                .text_color(theme.neutral.text_2)
                .child(
                    Space::new().vertical().gap_md().children(
                        blocks
                            .into_iter()
                            .map(|block| block.render(theme, cx))
                            .collect::<Vec<_>>(),
                    ),
                )
                .into_any_element(),
            Self::List {
                ordered,
                start,
                items,
            } => render_list(ordered, start, items, theme, cx),
            Self::Table { headers, rows } => render_table(headers, rows, theme),
            Self::CodeBlock {
                language,
                source,
                code,
            } => render_code_block(language, source, code, theme),
            Self::LiveDemo { component } => Paragraph::with_text(format!(
                "Live demo `{}` requires DocsPageView for persistent state.",
                component.as_ref()
            ))
            .into_any_element(),
            Self::Rule => div()
                .h(px(1.0))
                .w_full()
                .bg(theme.neutral.divider)
                .into_any_element(),
        }
    }
}

struct LiveDemoHost {
    component: SharedString,
    demo: Entity<LiveDemoContent>,
}

impl LiveDemoHost {
    fn new(component: SharedString, cx: &mut Context<Self>) -> Self {
        let demo_component = component.clone();
        let demo = cx.new(|cx| LiveDemoContent::new(demo_component, cx));
        Self { component, demo }
    }
}

impl Render for LiveDemoHost {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();

        Flex::new()
            .column()
            .w_full()
            .gap_md()
            .child(Text::new(self.component.clone()).size(px(theme.font_size.sm)))
            .child(self.demo.clone())
    }
}

#[path = "../content/snippets/timer/clock.rs"]
mod timer_clock;
#[path = "../content/snippets/timer/count_down.rs"]
mod timer_count_down;
#[path = "../content/snippets/timer/count_up.rs"]
mod timer_count_up;

struct LiveDemoContent {
    component: SharedString,
    gallery_demo: Option<AnyView>,
    carousel_autoplay: Option<Entity<carousel_autoplay_example::AutoplayCarousel>>,
    autocompletes: Vec<Entity<Autocomplete>>,
    select_advanceds: Vec<Entity<Select>>,
    searchable_list_selected: Option<SharedString>,
    input_numbers: Vec<Entity<InputNumber>>,
    textareas: Vec<Entity<Textarea>>,
    checkboxes: Vec<Entity<Checkbox>>,
    checkbox_groups: Vec<Entity<CheckboxGroup>>,
    code_editors: Vec<Entity<CodeEditor>>,
    horizontal_lists: Vec<Entity<HorizontalList>>,
    virtualized_lists: Vec<Entity<VirtualizedList>>,
    virtualized_trees: Vec<Entity<VirtualizedTree>>,
    inputs: Vec<Entity<Input>>,
    input_tags: Vec<Entity<liora_components::InputTag>>,
    mentions: Vec<Entity<liora_components::Mention>>,
    tree_selects: Vec<Entity<TreeSelect>>,
    radios: Vec<Entity<Radio>>,
    radio_groups: Vec<Entity<RadioGroup>>,
    rates: Vec<Entity<Rate>>,
    selects: Vec<Entity<Select>>,
    sliders: Vec<Entity<Slider>>,
    switches: Vec<Entity<Switch>>,
    settings_auto_save: Option<Entity<Switch>>,
    settings_telemetry: Option<Entity<Switch>>,
    settings_theme: Option<Entity<Select>>,
    settings_font_size: Option<Entity<Input>>,
    segmenteds: Vec<Entity<liora_components::Segmented>>,
    paginations: Vec<Entity<liora_components::Pagination>>,
    tabs: Vec<Entity<liora_components::Tabs>>,
    scrollbars: Vec<Entity<liora_components::Scrollbar>>,
    accordions: Vec<Entity<liora_components::Accordion>>,
    table_sort_key: Option<SharedString>,
    table_sort_order: Option<liora_components::TableSortOrder>,
    virtualized_table_loaded_rows: usize,
    #[cfg(test)]
    virtualized_table_state: Option<gpui::ListState>,
    color_pickers: Vec<Entity<liora_components::ColorPicker>>,
    time_pickers: Vec<Entity<liora_components::TimePicker>>,
    time_picker_basic: Option<Entity<time_picker_basic_example::BasicTimePickerDemo>>,
    cascaders: Vec<Entity<liora_components::Cascader>>,
    collapses: Vec<Entity<liora_components::Collapse>>,
    date_pickers: Vec<Entity<liora_components::DatePicker>>,
    date_time_pickers: Vec<Entity<liora_components::DateTimePicker>>,
    uploads: Vec<Entity<Upload>>,
    transfers: Vec<Entity<Transfer>>,
    trees: Vec<Entity<Tree>>,
    menus: Vec<Entity<NavigationMenu>>,
    affixes: Vec<Entity<Affix>>,
    anchors: Vec<Entity<Anchor>>,
    backtops: Vec<Entity<Backtop>>,
    form_inputs: Vec<Entity<Input>>,
    form_selects: Vec<Entity<Select>>,
    form_switches: Vec<Entity<Switch>>,
    form_textareas: Vec<Entity<Textarea>>,
    otp_inputs: Vec<Entity<liora_components::OtpInput>>,
    scroll_handle: ScrollHandle,
    timer: Option<AnyView>,
    clocks: Option<(AnyView, Timer)>,
    badge_hidden: bool,
    menu_activation_count: usize,
    menu_last_command: Option<String>,
}

impl LiveDemoContent {
    fn new(component: SharedString, cx: &mut Context<Self>) -> Self {
        let mut gallery_demo = liora_gallery::demos::render_doc_demo(component.as_ref(), cx);
        let carousel_autoplay = (component.as_ref() == "CarouselAutoplay")
            .then(|| carousel_autoplay_example::autoplay_carousel(cx));
        let time_picker_basic = (component.as_ref() == "TimePickerBasic")
            .then(|| time_picker_basic_example::basic_time_picker_demo(cx));
        let mut autocompletes = Vec::new();
        let mut select_advanceds = Vec::new();
        let mut input_numbers = Vec::new();
        let mut textareas = Vec::new();
        let mut checkboxes = Vec::new();
        let mut checkbox_groups = Vec::new();
        let mut code_editors = Vec::new();
        let mut horizontal_lists = Vec::new();
        let mut virtualized_lists = Vec::new();
        let mut virtualized_trees = Vec::new();
        let mut inputs = Vec::new();
        let mut input_tags = Vec::new();
        let mut mentions = Vec::new();
        let mut tree_selects = Vec::new();
        let mut radios = Vec::new();
        let mut radio_groups = Vec::new();
        let mut rates = Vec::new();
        let mut selects = Vec::new();
        let mut sliders = Vec::new();
        let mut switches = Vec::new();
        let mut settings_auto_save = None;
        let mut settings_telemetry = None;
        let mut settings_theme = None;
        let mut settings_font_size = None;
        let mut segmenteds = Vec::new();
        let mut paginations = Vec::new();
        let mut tabs = Vec::new();
        let mut scrollbars = Vec::new();
        let mut accordions = Vec::new();
        let mut color_pickers = Vec::new();
        let mut time_pickers = Vec::new();
        let mut cascaders = Vec::new();
        let mut collapses = Vec::new();
        let mut date_pickers = Vec::new();
        let mut date_time_pickers = Vec::new();
        let mut uploads = Vec::new();
        let mut transfers = Vec::new();
        let mut trees = Vec::new();
        let mut menus = Vec::new();
        let mut affixes = Vec::new();
        let mut anchors = Vec::new();
        let mut backtops = Vec::new();
        let mut form_inputs = Vec::new();
        let mut form_selects = Vec::new();
        let mut form_switches = Vec::new();
        let mut form_textareas = Vec::new();
        let mut otp_inputs = Vec::new();
        let scroll_handle = ScrollHandle::new();

        match component.as_ref() {
            "ShellBasic" | "ShellFullProduct" => {
                menus.push(cx.new(|_| docs_product_menu("docs-shell-main-menu-live")));
                menus.push(cx.new(|_| docs_inspector_menu("docs-shell-inspector-menu-live")));
            }
            "ShellContentFirst" => {
                menus.push(cx.new(|_| docs_compact_menu("docs-shell-compact-menu-live")));
            }
            "SidebarBasic" | "SidebarBrand" => {
                menus.push(cx.new(|_| docs_workspace_menu("docs-sidebar-brand-menu-live")));
            }
            "SidebarScrollable" => {
                menus.push(cx.new(|_| docs_long_workspace_menu("docs-sidebar-long-menu-live")));
            }
            "SidebarInspector" => {
                menus.push(cx.new(|_| docs_inspector_menu("docs-sidebar-inspector-menu-live")));
            }
            "SidebarIconRail" => {
                menus.push(cx.new(|_| docs_icon_rail_menu("docs-sidebar-icon-menu-live")));
            }
            "Accordion" | "AccordionBasic" => {
                accordions.push(cx.new(|_| docs_accordion_basic_demo()));
            }
            "AccordionMultiple" => {
                accordions.push(cx.new(|_| docs_accordion_multiple_demo()));
            }
            "AccordionStates" => {
                accordions.push(cx.new(|_| docs_accordion_states_demo()));
            }
            "QrCodeDecode" => {
                uploads.push(cx.new(|_| docs_qr_code_decode_upload()));
            }
            "InputTagBasic" => {
                input_tags.push(cx.new(|cx| docs_input_tag_basic(cx)));
            }
            "InputTagLimited" => {
                input_tags.push(cx.new(|cx| docs_input_tag_limited(cx)));
            }
            "InputTagDuplicates" => {
                input_tags.push(cx.new(|cx| docs_input_tag_duplicates(cx)));
            }
            "MentionPeople" => {
                mentions.push(cx.new(|cx| docs_mention_people(cx)));
            }
            "MentionIssues" => {
                mentions.push(cx.new(|cx| docs_mention_issues(cx)));
            }
            "MentionDisabled" => {
                mentions.push(cx.new(|cx| docs_mention_disabled(cx)));
            }
            "TreeSelectSingle" => {
                tree_selects.push(cx.new(|cx| docs_tree_select_single(cx)));
            }
            "TreeSelectMultiple" => {
                tree_selects.push(cx.new(|cx| docs_tree_select_multiple(cx)));
            }
            "TreeSelectFilterable" => {
                tree_selects.push(cx.new(|cx| docs_tree_select_filterable(cx)));
            }
            "AutocompleteBasic" => {
                let suggestions = basic_autocomplete_items();
                autocompletes.push(cx.new(move |cx| {
                    Autocomplete::new(suggestions, cx).placeholder("Search component")
                }));
            }
            "AutocompleteCustom" => {
                let routes = vec![
                    AutocompleteItem::labeled("/dashboard", "Dashboard"),
                    AutocompleteItem::labeled("/settings", "Settings"),
                    AutocompleteItem::labeled("/profile", "Profile"),
                    AutocompleteItem::labeled("/billing", "Billing"),
                ];
                autocompletes.push(cx.new(move |cx| {
                    Autocomplete::new(routes, cx)
                        .placeholder("Jump to route")
                        .width_lg()
                        .max_suggestions(4)
                        .suffix_icon(IconName::Command)
                        .close_on_click_outside(false)
                        .close_on_escape(false)
                }));
            }
            "AutocompleteNoSuffix" => {
                let suggestions = basic_autocomplete_items();
                autocompletes.push(cx.new(move |cx| {
                    Autocomplete::new(suggestions, cx)
                        .placeholder("No suffix icon")
                        .no_suffix_icon()
                }));
            }
            "AutocompleteDisabled" => {
                let suggestions = basic_autocomplete_items();
                autocompletes.push(cx.new(move |cx| {
                    Autocomplete::new(suggestions, cx)
                        .placeholder("Disabled")
                        .disabled(true)
                }));
            }

            "SelectSearchable" => {
                let owner = cx.weak_entity();
                select_advanceds.push(cx.new(|cx| {
                    Select::searchable(docs_combobox_framework_items(), cx)
                        .placeholder("Choose framework")
                        .on_values_change(move |_, _, cx| {
                            let _ = owner.update(cx, |_, cx| cx.notify());
                        })
                }));
            }
            "SelectGrouped" => {
                let owner = cx.weak_entity();
                select_advanceds.push(cx.new(|cx| {
                    Select::searchable(docs_combobox_component_items(), cx)
                        .placeholder("Search components")
                        .width(px(340.0))
                        .on_values_change(move |_, _, cx| {
                            let _ = owner.update(cx, |_, cx| cx.notify());
                        })
                }));
            }
            "SelectMultiple" => {
                let owner = cx.weak_entity();
                select_advanceds.push(cx.new(|cx| {
                    Select::searchable(docs_combobox_component_items(), cx)
                        .multiple()
                        .selected_values(vec!["button", "select-search"])
                        .placeholder("Pick multiple components")
                        .width(px(340.0))
                        .on_values_change(move |_, _, cx| {
                            let _ = owner.update(cx, |_, cx| cx.notify());
                        })
                }));
            }
            "SelectFooter" => {
                let owner = cx.weak_entity();
                select_advanceds.push(cx.new(|cx| {
                    Select::searchable(docs_combobox_component_items(), cx)
                        .placeholder("Create or select")
                        .width(px(340.0))
                        .on_values_change(move |_, _, cx| {
                            let _ = owner.update(cx, |_, cx| cx.notify());
                        })
                        .footer(|_, _| {
                            Button::new("Create component")
                                .small()
                                .icon_start(IconName::Plus)
                                .into_any_element()
                        })
                }));
            }
            "SettingsPageBasic" => {
                settings_auto_save =
                    Some(cx.new(|cx| Switch::new(true, cx).aria_label("Auto save")));
                settings_theme =
                    Some(cx.new(|cx| Select::new(vec!["System", "Light", "Dark"], Some(0), cx)));
                settings_font_size =
                    Some(cx.new(|cx| Input::new("14", cx).aria_label("Font size").width(px(88.0))));
            }
            "SettingsSensitive" => {
                settings_telemetry =
                    Some(cx.new(|cx| Switch::new(false, cx).aria_label("Telemetry")));
            }
            "InputBasic" => {
                inputs.push(cx.new(|cx| Input::new("", cx)));
                inputs.push(cx.new(|cx| Input::new("", cx).placeholder("Type something...")));
            }

            "CodeEditorBasic" => {
                code_editors.push(cx.new(|cx| {
                    CodeEditor::new(DOCS_CODE_EDITOR_RUST_SAMPLE, cx)
                        .language(CodeLanguage::Rust)
                        .theme(CodeTheme::OneDark)
                        .line_numbers(true)
                        .tab_size(4)
                        .soft_tabs(true)
                }));
            }
            "CodeEditorLanguages" => {
                for sample in DOCS_CODE_EDITOR_LANGUAGE_SAMPLES {
                    code_editors.push(cx.new(move |cx| {
                        CodeEditor::new(sample.source, cx)
                            .language(sample.language)
                            .theme(CodeTheme::OneDark)
                            .rows(7)
                            .line_numbers(true)
                    }));
                }
            }
            "CodeEditorAdvanced" => {
                code_editors.push(cx.new(|cx| {
                    CodeEditor::new(DOCS_CODE_EDITOR_RUST_SAMPLE, cx)
                        .language(CodeLanguage::Rust)
                        .theme(CodeTheme::OneDark)
                        .search_query("Space")
                        .completions([
                            liora_components::CodeCompletionItem::new("Space::new")
                                .kind("struct")
                                .detail("layout container"),
                            liora_components::CodeCompletionItem::new("Button::new")
                                .kind("function")
                                .detail("action control"),
                            liora_components::CodeCompletionItem::new("toast_info!")
                                .kind("macro")
                                .detail("show message"),
                        ])
                        .hover(liora_components::CodeHover::new(
                            "Space::new",
                            "Creates a flexible native layout container.",
                        ))
                }));
            }
            "CodeEditorConfiguration" => {
                code_editors.push(cx.new(|cx| {
                    CodeEditor::new(DOCS_CODE_EDITOR_CONFIG_SAMPLE, cx)
                        .language(CodeLanguage::Rust)
                        .theme(CodeTheme::OneDark)
                        .options(liora_components::CodeEditorOptions {
                            read_only: true,
                            header: false,
                            status_bar: true,
                            line_numbers: false,
                            diagnostics_panel: false,
                            completions_panel: true,
                            hover_panel: false,
                            current_line_highlight: false,
                            completion_limit: 3,
                            ..liora_components::CodeEditorOptions::default()
                        })
                        .completions([
                            liora_components::CodeCompletionItem::new("CodeEditorOptions::default")
                                .kind("config")
                                .detail("start from full chrome"),
                            liora_components::CodeCompletionItem::new("read_only(true)")
                                .kind("builder")
                                .detail("disable mutation commands"),
                            liora_components::CodeCompletionItem::new(
                                "current_line_highlight(true)",
                            )
                            .kind("builder")
                            .detail("highlight the active row"),
                        ])
                }));
            }
            "CodeEditorTheme" => {
                code_editors.push(cx.new(|cx| {
                    CodeEditor::new(DOCS_CODE_EDITOR_THEME_SAMPLE, cx)
                        .language(CodeLanguage::Rust)
                        .highlight_theme(
                            liora_components::CodeEditorHighlightTheme::new(CodeTheme::Nord)
                                .surface(gpui::rgb(0x0f172a).into())
                                .chrome_surface(gpui::rgb(0x111827).into())
                                .gutter_surface(gpui::rgb(0x0b1220).into())
                                .border(gpui::rgb(0x334155).into())
                                .text(gpui::rgb(0xe5e7eb).into())
                                .muted_text(gpui::rgb(0x94a3b8).into())
                                .interaction(
                                    gpui::rgb(0x38bdf8).into(),
                                    gpui::rgb(0x2563eb).opacity(0.32).into(),
                                    gpui::rgb(0x1e293b).into(),
                                )
                                .ruler(gpui::rgb(0x475569).opacity(0.72).into())
                                .whitespace(gpui::rgb(0x64748b).opacity(0.58).into())
                                .diagnostics(
                                    gpui::rgb(0x22d3ee).into(),
                                    gpui::rgb(0xfacc15).into(),
                                    gpui::rgb(0xfb7185).into(),
                                ),
                        )
                        .options(liora_components::CodeEditorOptions {
                            current_line_highlight: true,
                            rulers: true,
                            ruler_column: 88,
                            whitespace: liora_components::CodeEditorWhitespaceMode::Boundary,
                            inline_diagnostics:
                                liora_components::CodeEditorInlineDiagnostics::WarningsAndErrors,
                            diagnostics_limit: 4,
                            completion_limit: 4,
                            ..liora_components::CodeEditorOptions::default()
                        })
                        .diagnostics([liora_components::CodeDiagnostic::warning(
                            4,
                            5,
                            "Theme overrides also recolor diagnostics.",
                        )])
                }));
            }
            "CodeEditorConfigFile" => {
                code_editors.push(cx.new(|cx| {
                    CodeEditor::new(DOCS_CODE_EDITOR_CONFIG_FILE_TOML, cx)
                        .language(CodeLanguage::Toml)
                        .theme(CodeTheme::OneDark)
                        .rows(14)
                        .line_numbers(true)
                        .status_bar(true)
                        .current_line_highlight(true)
                }));
                code_editors.push(cx.new(|cx| {
                    let config = CodeEditorConfig::load_toml(DOCS_CODE_EDITOR_CONFIG_FILE_TOML)
                        .unwrap_or_default();
                    CodeEditor::new(DOCS_CODE_EDITOR_CONFIG_FILE_PREVIEW, cx)
                        .language(CodeLanguage::Rust)
                        .theme(CodeTheme::OneDark)
                        .config(config)
                        .diagnostics([liora_components::CodeDiagnostic::info(
                            2,
                            5,
                            "This preview is rendered from the TOML config above.",
                        )])
                        .completions([
                            liora_components::CodeCompletionItem::new(
                                "CodeEditorConfig::load_from_path",
                            ),
                            liora_components::CodeCompletionItem::new("set_config"),
                            liora_components::CodeCompletionItem::new("load_from_path"),
                        ])
                }));
            }
            "CodeEditorLineHeight" => {
                code_editors.push(cx.new(|cx| {
                    CodeEditor::new(DOCS_CODE_EDITOR_ADVANCED_LAYOUT_SAMPLE, cx)
                        .language(CodeLanguage::Rust)
                        .theme(CodeTheme::OneDark)
                        .rows(8)
                        .line_height_units(32.0)
                        .current_line_highlight(true)
                        .rulers(true)
                        .ruler_column(96)
                }));
            }
            "CodeEditorIndentGuides" => {
                code_editors.push(cx.new(|cx| {
                    CodeEditor::new(DOCS_CODE_EDITOR_ADVANCED_LAYOUT_SAMPLE, cx)
                        .language(CodeLanguage::Rust)
                        .theme(CodeTheme::OneDark)
                        .rows(8)
                        .indent_guides(true)
                        .whitespace(liora_components::CodeEditorWhitespaceMode::Boundary)
                        .current_line_highlight(true)
                }));
            }
            "CodeEditorFolding" => {
                code_editors.push(cx.new(|cx| {
                    CodeEditor::new(DOCS_CODE_EDITOR_FOLDING_SAMPLE, cx)
                        .language(CodeLanguage::Rust)
                        .theme(CodeTheme::OneDark)
                        .rows(8)
                        .indent_guides(true)
                        .fold_range(3, 9, "impl block")
                        .fold_range(13, 17, "test module")
                        .code_folding(true)
                }));
            }
            "CodeEditorDiagnostics" => {
                code_editors.push(cx.new(|cx| {
                    CodeEditor::new(DOCS_CODE_EDITOR_TS_SAMPLE, cx)
                        .language(CodeLanguage::TypeScript)
                        .tab_size(2)
                        .diagnostics_provider(|source| {
                            source
                                .lines()
                                .enumerate()
                                .filter(|(_, line)| {
                                    line.trim_start().starts_with("return")
                                        && !line.trim_end().ends_with(';')
                                })
                                .map(|(index, _)| {
                                    CodeDiagnostic::warning(
                                        index + 1,
                                        1,
                                        "Return line should end with a semicolon.",
                                    )
                                })
                                .collect()
                        })
                        .diagnostics([
                            CodeDiagnostic::warning(2, 3, "Prefer an explicit return type."),
                            CodeDiagnostic::error(
                                2,
                                25,
                                "Missing semicolon according to project style.",
                            ),
                        ])
                }));
            }
            "HorizontalListBasic" => {
                horizontal_lists.push(cx.new(|_| {
                    HorizontalList::new(DOCS_HORIZONTAL_STEPS.len(), docs_horizontal_step_card)
                        .height(px(92.0))
                }));
            }
            "HorizontalListDivider" => {
                horizontal_lists.push(cx.new(|_| {
                    HorizontalList::new(DOCS_HORIZONTAL_FLOW.len(), docs_horizontal_flow_card)
                        .height(px(92.0))
                        .divider(|_| {
                            Icon::new(IconName::ChevronRight)
                                .size(px(18.0))
                                .color(rgb(0x94a3b8).into())
                                .into_any_element()
                        })
                }));
            }
            "HorizontalListDraggable" => {
                horizontal_lists.push(cx.new(|_| {
                    HorizontalList::new(DOCS_HORIZONTAL_LANES.len(), docs_horizontal_lane_card)
                        .height(px(112.0))
                        .draggable(true)
                        .on_reorder(|from, to, _, _| {
                            toast_success!("HorizontalList reordered: {} -> {}", from + 1, to + 1);
                        })
                }));
            }
            "IconCatalogLucide" => {
                virtualized_lists
                    .push(cx.new(|cx| docs_icon_library_catalog(cx, IconCatalogLibrary::Lucide)));
            }
            "IconCatalogAntd" => {
                virtualized_lists
                    .push(cx.new(|cx| docs_icon_library_catalog(cx, IconCatalogLibrary::Antd)));
            }
            "IconCatalogIonic" => {
                virtualized_lists
                    .push(cx.new(|cx| docs_icon_library_catalog(cx, IconCatalogLibrary::Ionic)));
            }
            "IconCatalogTabler" => {
                virtualized_lists
                    .push(cx.new(|cx| docs_icon_library_catalog(cx, IconCatalogLibrary::Tabler)));
            }
            "IconCatalogCarbon" => {
                virtualized_lists
                    .push(cx.new(|cx| docs_icon_library_catalog(cx, IconCatalogLibrary::Carbon)));
            }
            "IconCatalogMaterial" => {
                virtualized_lists
                    .push(cx.new(|cx| docs_icon_library_catalog(cx, IconCatalogLibrary::Material)));
            }
            "VirtualizedListBasic" => {
                virtualized_lists.push(cx.new(|cx| docs_virtualized_list(cx, false)));
            }
            "VirtualizedListDraggable" => {
                virtualized_lists.push(cx.new(|cx| docs_virtualized_list(cx, true)));
            }
            "VirtualizedTreeBasic" => {
                virtualized_trees.push(cx.new(|cx| docs_virtualized_tree(cx, false)));
            }
            "VirtualizedTreeCheckable" => {
                virtualized_trees.push(cx.new(|cx| docs_virtualized_tree(cx, true)));
            }

            "OtpInputInteractive" => {
                otp_inputs.push(cx.new(|cx| liora_components::OtpInput::new("", cx)));
            }
            "OtpInputMasked" => {
                otp_inputs.push(cx.new(|cx| {
                    liora_components::OtpInput::new("42", cx)
                        .length(4, cx)
                        .masked(true)
                }));
            }
            "OtpInputStates" => {
                otp_inputs
                    .push(cx.new(|cx| liora_components::OtpInput::new("934201", cx).success()));
                otp_inputs.push(cx.new(|cx| {
                    liora_components::OtpInput::new("128", cx)
                        .length(4, cx)
                        .error()
                }));
            }
            "InputNumberBasic" => {
                input_numbers.push(cx.new(|cx| InputNumber::new(10.0, cx).min(0.0).max(10.0)));
            }
            "InputNumberVertical" => {
                input_numbers.push(cx.new(|cx| {
                    InputNumber::new(5.0, cx)
                        .min(0.0)
                        .max(10.0)
                        .controls_position(InputNumberControlsPosition::Right)
                }));
            }
            "InputNumberPrecision" => {
                input_numbers.push(cx.new(|cx| InputNumber::new(1.23, cx).precision(2).step(0.01)));
            }
            "InputPassword" => {
                inputs.push(cx.new(|cx| Input::new("", cx).password().placeholder("Password")));
                inputs.push(cx.new(|cx| Input::new("secret", cx).password().mask_char('*')));
            }
            "InputAffix" => {
                inputs.push(cx.new(|cx| Input::new("", cx).prepend_text("http://")));
                inputs.push(cx.new(|cx| Input::new("", cx).append_text(".com")));
                inputs.push(cx.new(|cx| {
                    Input::new("", cx)
                        .prepend_icon(IconName::User)
                        .append_text("Admin")
                }));
            }
            "InputStates" => {
                inputs.push(cx.new(|cx| Input::new("Clear me", cx).clearable(true)));
                inputs.push(cx.new(|cx| Input::new("Disabled", cx).disabled(true)));
            }
            "TextareaBasic" => {
                gallery_demo = Some(
                    cx.new(textarea_basic_example::TextareaBasicDemo::new)
                        .into(),
                );
            }
            "TextareaLimit" => {
                textareas
                    .push(cx.new(|cx| Textarea::new("Limited content", cx).max_length(50).rows(2)));
            }
            "CheckboxBasic" => {
                checkboxes.push(cx.new(|cx| Checkbox::new(true, cx).aria_label("Receive updates")));
                checkboxes
                    .push(cx.new(|cx| Checkbox::new(false, cx).aria_label("Enable reminders")));
                checkboxes.push(cx.new(|cx| Checkbox::new(false, cx).label("Label")));
                checkboxes.push(cx.new(|cx| {
                    Checkbox::new(false, cx)
                        .aria_label("Managed reminders")
                        .disabled(true)
                }));
                checkboxes.push(cx.new(|cx| {
                    Checkbox::new(true, cx)
                        .aria_label("Managed updates")
                        .disabled(true)
                }));
            }
            "CheckboxGroup" => {
                checkbox_groups.push(cx.new(|cx| {
                    CheckboxGroup::new(vec!["Option 1", "Option 2", "Option 3"], vec![0, 2], cx)
                }));
            }
            "CheckboxButtons" => {
                checkbox_groups.push(cx.new(|cx| city_checkbox_group(cx).large()));
                checkbox_groups.push(cx.new(city_checkbox_group));
                checkbox_groups.push(cx.new(|cx| city_checkbox_group(cx).small()));
                checkbox_groups.push(cx.new(|cx| city_checkbox_group(cx).stretch(true)));
            }
            "CheckboxCustom" => {
                checkbox_groups.push(cx.new(|cx| styled_checkbox_cards(cx)));
                checkbox_groups.push(cx.new(|cx| styled_checkbox_chips(cx)));
                checkbox_groups.push(cx.new(|cx| rich_checkbox_options(cx)));
            }
            "RadioBasic" => {
                radios.push(cx.new(|cx| Radio::new(true, cx)));
                radios.push(cx.new(|cx| Radio::new(false, cx)));
                radios.push(cx.new(|cx| Radio::new(false, cx).label("Label")));
                radios.push(cx.new(|cx| Radio::new(false, cx).disabled(true)));
                radios.push(cx.new(|cx| Radio::new(true, cx).disabled(true)));
            }
            "RadioGroup" => {
                radio_groups.push(
                    cx.new(|cx| RadioGroup::new(vec!["Option A", "Option B", "Option C"], 1, cx)),
                );
                radio_groups.push(cx.new(|cx| {
                    RadioGroup::new(vec!["Disabled A", "Disabled B"], 0, cx).disabled(true)
                }));
            }
            "RadioButtons" => {
                radio_groups.push(cx.new(|cx| city_radio_group(cx).large()));
                radio_groups.push(cx.new(city_radio_group));
                radio_groups.push(cx.new(|cx| city_radio_group(cx).small()));
                radio_groups.push(cx.new(|cx| city_radio_group(cx).stretch(true)));
            }
            "RadioCustom" => {
                radio_groups.push(cx.new(|cx| styled_radio_cards(cx)));
                radio_groups.push(cx.new(|cx| styled_radio_chips(cx)));
                radio_groups.push(cx.new(|cx| rich_radio_options(cx)));
            }
            "SelectBasic" => {
                selects.push(cx.new(|cx| {
                    Select::new(
                        vec!["Apple", "Banana", "Orange", "Grape", "Watermelon"],
                        Some(1),
                        cx,
                    )
                }));
            }
            "SliderBasic" => {
                sliders.push(cx.new(|cx| Slider::new(50.0, cx).aria_label("Basic slider")));
            }
            "SliderStep" => {
                sliders.push(cx.new(|cx| {
                    Slider::new(20.0, cx)
                        .step(10.0)
                        .aria_label("Stepped slider")
                }));
            }
            "SliderDisabled" => {
                sliders.push(cx.new(|cx| {
                    Slider::new(50.0, cx)
                        .disabled(true)
                        .aria_label("Disabled slider")
                }));
            }
            "RateBasic" => {
                rates.push(cx.new(|cx| Rate::new(3.0, cx)));
            }
            "RateCustom" => {
                rates.push(cx.new(|cx| Rate::new(4.0, cx).max(10)));
            }
            "SwitchBasic" => {
                switches.push(cx.new(|cx| Switch::new(true, cx).aria_label("Notifications")));
                switches.push(cx.new(|cx| Switch::new(false, cx).aria_label("Auto sync")));
            }
            "SwitchDisabled" => {
                switches.push(cx.new(|cx| {
                    Switch::new(false, cx)
                        .aria_label("Managed auto sync")
                        .disabled(true)
                }));
                switches.push(cx.new(|cx| {
                    Switch::new(true, cx)
                        .aria_label("Managed notifications")
                        .disabled(true)
                }));
            }
            "SwitchCallback" => {
                switches.push(cx.new(|cx| {
                    Switch::new(false, cx)
                        .aria_label("Show notifications")
                        .on_change(|checked, _window, _cx| {
                            if checked {
                                toast_success!("Switch is on");
                            } else {
                                toast_info!("Switch is off");
                            }
                        })
                }));
            }
            "SegmentedBasic" => {
                segmenteds.push(cx.new(|_| {
                    liora_components::Segmented::new(vec![
                        liora_components::SegmentedOption::new("Daily", "daily"),
                        liora_components::SegmentedOption::new("Weekly", "weekly"),
                        liora_components::SegmentedOption::new("Monthly", "monthly"),
                        liora_components::SegmentedOption::new("Quarterly", "quarterly"),
                        liora_components::SegmentedOption::new("Yearly", "yearly"),
                    ])
                    .id("docs-segmented-basic")
                    .on_change(|value, _, _| toast_info!("Selected: {}", value))
                }));
            }
            "SegmentedDisabled" => {
                segmenteds.push(cx.new(|_| {
                    liora_components::Segmented::new(vec![
                        liora_components::SegmentedOption::new("Map", "Map"),
                        liora_components::SegmentedOption::new("Transit", "Transit"),
                        liora_components::SegmentedOption::new("Satellite", "Satellite")
                            .disabled(true),
                    ])
                    .id("docs-segmented-disabled")
                    .value("Map")
                    .on_change(|value, _, _| toast_info!("Selected: {}", value))
                }));
            }
            "SegmentedBlock" => {
                segmenteds.push(cx.new(|_| {
                    liora_components::Segmented::new(vec![
                        liora_components::SegmentedOption::new("123", "123"),
                        liora_components::SegmentedOption::new("456", "456"),
                        liora_components::SegmentedOption::new("long-text-option", "long"),
                    ])
                    .id("docs-segmented-block")
                    .block(true)
                    .on_change(|value, _, _| toast_info!("Selected: {}", value))
                }));
            }
            "PaginationBasic" => {
                paginations.push(cx.new(|_| {
                    liora_components::Pagination::new(50)
                        .id("docs-pagination-basic")
                        .on_change(|page, _, _| toast_info!("Page changed to: {}", page))
                }));
            }
            "PaginationBackground" => {
                paginations.push(cx.new(|_| {
                    liora_components::Pagination::new(100)
                        .id("docs-pagination-background")
                        .background(true)
                        .on_change(|page, _, _| toast_info!("Page changed to: {}", page))
                }));
            }
            "PaginationAdvanced" => {
                paginations.push(cx.new(|_| {
                    liora_components::Pagination::new(400)
                        .id("docs-pagination-advanced")
                        .page_size(20)
                        .page_sizes(vec![10, 20, 50, 100])
                        .background(true)
                        .layout("total, sizes, prev, pager, next, jumper")
                        .on_change(|page, _, _| toast_info!("Page changed to: {}", page))
                        .on_page_size_change(|size, _, _| {
                            toast_info!("Page size changed to: {}", size)
                        })
                }));
            }
            "TabsBasic" => {
                tabs.push(cx.new(|_| basic_tabs("docs-tabs-basic")));
            }
            "TabsStretch" => {
                tabs.push(cx.new(|_| basic_tabs("docs-tabs-stretch").stretch(true)));
            }
            "TabsCard" => {
                tabs.push(
                    cx.new(|_| basic_tabs("docs-tabs-card").type_(liora_components::TabType::Card)),
                );
            }
            "TabsBorderCard" => {
                tabs.push(cx.new(|_| {
                    basic_tabs("docs-tabs-border-card").type_(liora_components::TabType::BorderCard)
                }));
            }
            "TabsPosition" => {
                tabs.push(cx.new(|_| {
                    short_tabs("docs-tabs-left").position(liora_components::TabPosition::Left)
                }));
                tabs.push(cx.new(|_| {
                    short_tabs("docs-tabs-right").position(liora_components::TabPosition::Right)
                }));
            }
            "TabsEditable" => {
                tabs.push(cx.new(|_| {
                    liora_components::Tabs::new("1")
                        .id("docs-tabs-editable")
                        .editable(true)
                        .pane("1", "Tab 1", |_, _| Text::new("Content of Tab 1"))
                        .pane("2", "Tab 2", |_, _| Text::new("Content of Tab 2"))
                        .on_tab_add(|_, _| toast_info!("Add Tab Clicked"))
                        .on_tab_remove(|name, _, _| toast_info!("Remove Tab: {}", name))
                }));
            }
            "ScrollbarBasic" => {
                scrollbars.push(cx.new(docs_scrollbar_basic_demo));
            }
            "ScrollbarCards" => {
                scrollbars.push(cx.new(docs_scrollbar_cards_demo));
            }
            "ScrollbarArticle" => {
                scrollbars.push(cx.new(docs_scrollbar_article_demo));
            }
            "ScrollbarCompact" => {
                scrollbars.push(cx.new(docs_scrollbar_compact_demo));
            }
            "ColorPickerBasic" => {
                color_pickers.push(cx.new(|_| {
                    liora_components::ColorPicker::new("#409eff")
                        .id("docs-color-picker-basic")
                        .width_md()
                }));
            }
            "ColorPickerPresets" => {
                color_pickers.push(cx.new(|_| {
                    liora_components::ColorPicker::new("#13c2c2")
                        .id("docs-color-picker-presets")
                        .width_md()
                        .presets([
                            "#13C2C2", "#52C41A", "#FAAD14", "#F5222D", "#722ED1", "#EB2F96",
                        ])
                }));
            }
            "ColorPickerCompact" => {
                color_pickers.push(cx.new(|_| {
                    liora_components::ColorPicker::new("#F56C6C")
                        .id("docs-color-picker-compact")
                        .show_label(false)
                        .close_on_click_outside(false)
                        .close_on_escape(false)
                }));
            }
            "ColorPickerDisabled" => {
                color_pickers.push(cx.new(|_| {
                    liora_components::ColorPicker::new("#909399")
                        .id("docs-color-picker-disabled")
                        .disabled(true)
                        .width_md()
                }));
            }
            "TimePickerFormatted" => {
                time_pickers
                    .push(cx.new(|_| time_picker_formatted_example::formatted_time_picker()));
            }
            "TimePickerStepped" => {
                time_pickers.push(cx.new(|_| time_picker_stepped_example::stepped_time_picker()));
            }
            "TimePickerNoSeconds" => {
                time_pickers
                    .push(cx.new(|_| time_picker_no_seconds_example::no_seconds_time_picker()));
            }
            "TimePickerDisabled" => {
                time_pickers.push(cx.new(|_| time_picker_disabled_example::disabled_time_picker()));
            }
            "CascaderBasic" => {
                cascaders.push(cx.new(cascader_basic_example::basic_cascader));
            }
            "CascaderSelected" => {
                cascaders.push(cx.new(cascader_selected_example::selected_cascader));
            }
            "CascaderDisabled" => {
                cascaders.push(cx.new(cascader_disabled_example::disabled_cascader));
            }
            "CascaderFilterable" => {
                cascaders.push(cx.new(cascader_filterable_example::filterable_cascader));
            }
            "CascaderLazy" => {
                cascaders.push(cx.new(cascader_lazy_example::lazy_cascader));
            }
            "CollapseBasic" => {
                collapses.push(cx.new(|_| docs_collapse("docs-collapse-basic", false)));
            }
            "CollapseAccordion" => {
                collapses.push(cx.new(|_| docs_collapse("docs-collapse-accordion", true)));
            }
            "DatePickerBasic" => {
                date_pickers.push(cx.new(|_| {
                    liora_components::DatePicker::new()
                        .id("docs-date-picker-basic")
                        .width_md()
                }));
            }
            "DatePickerFormatted" => {
                date_pickers.push(cx.new(|_| {
                    liora_components::DatePicker::new()
                        .id("docs-date-picker-formatted")
                        .value(liora_components::DateValue::new(2026, 5, 8).expect("valid date"))
                        .format("YYYY年M月D日")
                        .close_on_click_outside(false)
                        .close_on_escape(false)
                        .width_md()
                }));
            }
            "DatePickerRange" => {
                date_pickers.push(cx.new(|_| {
                    liora_components::DatePicker::new()
                        .id("docs-date-picker-range")
                        .date_range()
                        .range(
                            liora_components::DateValue::new(2026, 5, 8).expect("valid date"),
                            liora_components::DateValue::new(2026, 5, 18).expect("valid date"),
                        )
                        .width_lg()
                }));
            }
            "DatePickerMonth" => {
                date_pickers.push(cx.new(|_| {
                    liora_components::DatePicker::new()
                        .id("docs-date-picker-month")
                        .month()
                        .value(liora_components::DateValue::new(2026, 5, 1).expect("valid date"))
                        .width_md()
                }));
            }
            "DatePickerMonthRange" => {
                date_pickers.push(cx.new(|_| {
                    liora_components::DatePicker::new()
                        .id("docs-date-picker-month-range")
                        .month_range()
                        .range(
                            liora_components::DateValue::new(2026, 3, 1).expect("valid date"),
                            liora_components::DateValue::new(2026, 9, 1).expect("valid date"),
                        )
                        .width_lg()
                }));
            }
            "DatePickerYear" => {
                date_pickers.push(cx.new(|_| {
                    liora_components::DatePicker::new()
                        .id("docs-date-picker-year")
                        .year()
                        .value(liora_components::DateValue::new(2026, 1, 1).expect("valid date"))
                        .width_md()
                }));
            }
            "DatePickerYearRange" => {
                date_pickers.push(cx.new(|_| {
                    liora_components::DatePicker::new()
                        .id("docs-date-picker-year-range")
                        .year_range()
                        .range(
                            liora_components::DateValue::new(2024, 1, 1).expect("valid date"),
                            liora_components::DateValue::new(2028, 1, 1).expect("valid date"),
                        )
                        .format("YYYY年")
                        .width_lg()
                }));
            }
            "DatePickerDisabled" => {
                date_pickers.push(cx.new(|_| {
                    liora_components::DatePicker::new()
                        .id("docs-date-picker-disabled")
                        .disabled(true)
                        .width_md()
                }));
            }
            "DateTimePickerBasic" => {
                date_time_pickers.push(cx.new(|_| {
                    liora_components::DateTimePicker::new()
                        .id("docs-date-time-picker-basic")
                        .width_md()
                }));
            }
            "DateTimePickerFormatted" => {
                date_time_pickers.push(cx.new(|_| {
                    liora_components::DateTimePicker::new()
                        .id("docs-date-time-picker-formatted")
                        .value(
                            liora_components::DateTimeValue::new(2026, 5, 8, 9, 30, 15)
                                .expect("valid datetime"),
                        )
                        .format("YYYY年M月D日 HH:mm:ss")
                        .width_md()
                }));
            }
            "DateTimePickerStepped" => {
                date_time_pickers.push(cx.new(|_| {
                    liora_components::DateTimePicker::new()
                        .id("docs-date-time-picker-stepped")
                        .value(
                            liora_components::DateTimeValue::new(2026, 5, 8, 14, 30, 0)
                                .expect("valid datetime"),
                        )
                        .minute_step(15)
                        .second_step(30)
                        .width_md()
                }));
            }
            "DateTimePickerNoSeconds" => {
                date_time_pickers.push(cx.new(|_| {
                    liora_components::DateTimePicker::new()
                        .id("docs-date-time-picker-no-seconds")
                        .without_seconds()
                        .value(
                            liora_components::DateTimeValue::new(2026, 5, 8, 18, 45, 0)
                                .expect("valid datetime"),
                        )
                        .width_md()
                }));
            }
            "DateTimePickerRange" => {
                date_time_pickers.push(cx.new(|_| {
                    liora_components::DateTimePicker::new()
                        .id("docs-date-time-picker-range")
                        .date_time_range()
                        .range(
                            liora_components::DateTimeValue::new(2026, 5, 8, 9, 0, 0)
                                .expect("valid datetime"),
                            liora_components::DateTimeValue::new(2026, 5, 18, 18, 30, 0)
                                .expect("valid datetime"),
                        )
                        .width_lg()
                }));
            }
            "DateTimePickerDisabled" => {
                date_time_pickers.push(cx.new(|_| {
                    liora_components::DateTimePicker::new()
                        .id("docs-date-time-picker-disabled")
                        .disabled(true)
                        .width_md()
                }));
            }
            "UploadBasic" => uploads.push(cx.new(|_| docs_upload_basic())),
            "UploadDrag" => uploads.push(cx.new(|_| docs_upload_drag())),
            "UploadPictureCard" => uploads.push(cx.new(|_| docs_upload_picture_card())),
            "UploadLimits" => {
                uploads.push(cx.new(|_| docs_upload_limited()));
                uploads.push(cx.new(|_| docs_upload_disabled()));
            }
            "TransferBasic" => transfers.push(cx.new(|_| docs_transfer_basic())),
            "TransferFilterable" => transfers.push(cx.new(|_| docs_transfer_filterable())),
            "TransferDisabled" => transfers.push(cx.new(|_| docs_transfer_disabled())),
            "TreeBasic" => trees.push(cx.new(|_| docs_tree_basic())),
            "TreeCheckable" => trees.push(cx.new(|_| docs_tree_checkable())),
            "NavigationMenuHorizontal" => menus.push(cx.new(|_| docs_menu_horizontal())),
            "NavigationMenuVertical" => menus.push(cx.new(|_| docs_menu_vertical())),
            "NavigationMenuCollapsed" => menus.push(cx.new(|_| docs_menu_collapsed())),
            "AffixTop" | "AffixContainer" => {
                affixes.push(cx.new(|_| affix_top_example::top_affix()));
            }
            "AffixBottom" => affixes.push(cx.new(|_| affix_bottom_example::bottom_affix())),
            "AnchorBasic" => {
                let handle = scroll_handle.clone();
                anchors.push(cx.new(move |_| anchor_basic_example::basic_anchor(handle)));
            }
            "AnchorNested" | "AnchorTargets" => {
                let handle = scroll_handle.clone();
                anchors.push(cx.new(move |_| anchor_nested_example::nested_anchor(handle)));
            }
            "BacktopBasic" | "BacktopContainer" => {
                let handle = scroll_handle.clone();
                backtops.push(cx.new(move |_| backtop_basic_example::basic_backtop(handle)));
            }
            "BacktopCustom" => {
                let handle = scroll_handle.clone();
                backtops.push(cx.new(move |_| backtop_custom_example::custom_backtop(handle)));
            }
            "FormBasic" => {
                form_inputs.push(cx.new(|cx| Input::new("Liora", cx).placeholder("Name")));
                form_selects.push(cx.new(|cx| {
                    Select::new(vec!["Admin", "Editor", "Viewer"], Some(0), cx).disabled(true)
                }));
                form_switches.push(cx.new(|cx| Switch::new(true, cx).aria_label("Enabled")));
            }
            "FormValidation" => {
                form_inputs.push(cx.new(|cx| Input::new("", cx).placeholder("请输入标题")));
                form_textareas
                    .push(cx.new(|cx| Textarea::new("Draft", cx).rows(3).max_length(120)));
            }
            "FormInline" => {
                form_inputs.push(cx.new(|cx| Input::new("", cx).placeholder("Search keyword")));
                form_selects
                    .push(cx.new(|cx| Select::new(vec!["All", "Open", "Closed"], Some(0), cx)));
            }
            _ => {}
        }

        Self {
            timer: match component.as_ref() {
                "TimerCountUp" => Some(timer_count_up::timer_count_up(cx)),
                "TimerCountDown" => Some(timer_count_down::timer_count_down(cx)),
                _ => None,
            },
            clocks: (component.as_ref() == "TimerClock").then(|| {
                (
                    timer_clock::timer_clock(cx),
                    Timer::count_down(
                        std::time::Duration::from_secs(7200),
                        std::time::Duration::from_secs(139),
                    )
                    .start()
                    .title("Remaining clock")
                    .format(TimerFormat::Clock)
                    .prefix("剩余"),
                )
            }),
            component,
            gallery_demo,
            carousel_autoplay,
            autocompletes,
            select_advanceds,
            searchable_list_selected: None,
            input_numbers,
            textareas,
            checkboxes,
            checkbox_groups,
            code_editors,
            horizontal_lists,
            virtualized_lists,
            virtualized_trees,
            inputs,
            input_tags,
            mentions,
            tree_selects,
            radios,
            radio_groups,
            rates,
            selects,
            sliders,
            switches,
            settings_auto_save,
            settings_telemetry,
            settings_theme,
            settings_font_size,
            segmenteds,
            paginations,
            tabs,
            scrollbars,
            accordions,
            table_sort_key: None,
            table_sort_order: None,
            virtualized_table_loaded_rows: 500,
            #[cfg(test)]
            virtualized_table_state: None,
            color_pickers,
            time_pickers,
            time_picker_basic,
            cascaders,
            collapses,
            date_pickers,
            date_time_pickers,
            uploads,
            transfers,
            trees,
            menus,
            affixes,
            anchors,
            backtops,
            form_inputs,
            form_selects,
            form_switches,
            form_textareas,
            otp_inputs,
            scroll_handle,
            badge_hidden: false,
            menu_activation_count: 0,
            menu_last_command: None,
        }
    }
}

impl Render for LiveDemoContent {
    fn render(&mut self, window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let is_icon_catalog = matches!(
            self.component.as_ref(),
            "IconCatalogLucide"
                | "IconCatalogAntd"
                | "IconCatalogIonic"
                | "IconCatalogTabler"
                | "IconCatalogCarbon"
                | "IconCatalogMaterial"
        );
        if is_icon_catalog {
            if let Some(list) = self.virtualized_lists.first().cloned() {
                // The catalog owns its scrolling viewport. Keep it at the current
                // window height so it fills the docs content area and follows resizes.
                let height = window.viewport_size().height;
                list.update(_cx, |list, _cx| list.set_height(Some(height)));
            }
        }

        match self.component.as_ref() {
            "Button" => Space::new()
                .vertical()
                .gap_sm()
                .child(Text::new("Live Button demo").bold())
                .child(Button::new("Native Button").primary().on_click(|_, _, _| {
                    toast_success!("Live demo clicked: {}", "Button");
                }))
                .into_any_element(),
            "ButtonTypes" => demo_row(vec![
                Button::new("Default").into_any_element(),
                Button::new("Tertiary").tertiary().into_any_element(),
                Button::new("Primary").primary().into_any_element(),
                Button::new("Info").info().into_any_element(),
                Button::new("Success").success().into_any_element(),
                Button::new("Warning").warning().into_any_element(),
                Button::new("Danger").danger().into_any_element(),
            ]),
            "ButtonSecondary" => demo_row(vec![
                Button::new("Default").secondary().into_any_element(),
                Button::new("Primary")
                    .primary()
                    .secondary()
                    .into_any_element(),
                Button::new("Info").info().secondary().into_any_element(),
                Button::new("Success")
                    .success()
                    .secondary()
                    .into_any_element(),
                Button::new("Warning")
                    .warning()
                    .secondary()
                    .into_any_element(),
                Button::new("Danger")
                    .danger()
                    .secondary()
                    .into_any_element(),
            ]),
            "ButtonText" => demo_row(vec![
                Button::new("Default").id("button-text-default").text().into_any_element(),
                Button::new("Primary").id("button-text-primary").primary().text().into_any_element(),
                Button::new("Info").id("button-text-info").info().text().into_any_element(),
                Button::new("Success").id("button-text-success").success().text().into_any_element(),
                Button::new("Warning").id("button-text-warning").warning().text().into_any_element(),
                Button::new("Danger").id("button-text-danger").danger().text().into_any_element(),
            ]),
            "ButtonSizes" => demo_row(vec![
                Button::new("Small").primary().small().into_any_element(),
                Button::new("Default").primary().into_any_element(),
                Button::new("Large").primary().large().into_any_element(),
            ]),
            "ButtonRounded" => demo_row(vec![
                Button::new("4px").primary().rounded_sm().into_any_element(),
                Button::new("12px")
                    .primary()
                    .rounded_md()
                    .into_any_element(),
                Button::new("20px")
                    .primary()
                    .rounded_lg()
                    .into_any_element(),
                Button::new("Pill").primary().pill().into_any_element(),
            ]),
            "ButtonCustomColors" => demo_row(vec![
                Button::new("Violet")
                    .custom_color(rgb(0x7c3aed).into(), gpui::white())
                    .pill()
                    .into_any_element(),
                Button::new("Outline")
                    .colors(ButtonColors::outline(
                        rgb(0x0891b2).into(),
                        rgb(0x0f172a).into(),
                        gpui::transparent_black(),
                    ))
                    .rounded_md()
                    .into_any_element(),
                Button::new("Disabled")
                    .custom_color(rgb(0xdb2777).into(), gpui::white())
                    .disabled(true)
                    .into_any_element(),
            ]),
            "ButtonGradient" => demo_row(vec![
                Button::new("Aurora")
                    .gradient(rgb(0x6366f1).into(), rgb(0x06b6d4).into())
                    .pill()
                    .into_any_element(),
                Button::new("Sunset")
                    .gradient_with_angle(110.0, rgb(0xf97316).into(), rgb(0xec4899).into())
                    .large()
                    .rounded_lg()
                    .into_any_element(),
                Button::new("Loading")
                    .gradient(rgb(0x22c55e).into(), rgb(0x14b8a6).into())
                    .loading(true)
                    .into_any_element(),
                Button::new("Disabled")
                    .gradient(rgb(0x8b5cf6).into(), rgb(0x3b82f6).into())
                    .disabled(true)
                    .into_any_element(),
            ]),
            "QrCodeBasic" => demo_row(vec![
                QrCode::new("https://github.com/yhyzgn/liora")
                    .show_text(true)
                    .into_any_element(),
                QrCode::new("liora://component/qr-code")
                    .size(px(140.0))
                    .quiet_zone(2)
                    .into_any_element(),
            ]),
            "QrCodeStyle" => demo_row(vec![
                QrCode::new("Liora primary QR")
                    .size(px(160.0))
                    .colors(rgb(0x2563eb).into(), rgb(0xeff6ff).into())
                    .into_any_element(),
                QrCode::new("Rounded finder")
                    .size(px(170.0))
                    .ec_level(QrEcLevel::High)
                    .module_style(QrModuleStyle::Square)
                    .finder_style(QrFinderStyle::Rounded)
                    .colors(rgb(0x16a34a).into(), rgb(0xf0fdf4).into())
                    .into_any_element(),
                QrCode::new("Gradient diagonal QR")
                    .size(px(180.0))
                    .dot_modules()
                    .circle_finders()
                    .foreground_gradient(
                        vec![
                            rgb(0x7c3aed).into(),
                            rgb(0x06b6d4).into(),
                            rgb(0x22c55e).into(),
                        ],
                        QrGradientDirection::ToBottomRight,
                    )
                    .background(rgb(0xf8fafc).into())
                    .into_any_element(),
                QrCode::new("Gradient left QR")
                    .size(px(180.0))
                    .rounded_modules()
                    .rounded_finders()
                    .foreground_gradient(
                        vec![rgb(0xf97316).into(), rgb(0xec4899).into()],
                        QrGradientDirection::ToLeft,
                    )
                    .background(rgb(0xfffbeb).into())
                    .into_any_element(),
                QrCode::new("Rounded modules with custom logo")
                    .size(px(180.0))
                    .high_recovery()
                    .rounded_modules()
                    .circle_finders()
                    .logo_text("二维")
                    .logo_size_ratio(0.28)
                    .logo_background(rgb(0x22c55e).into())
                    .logo_color(gpui::white())
                    .colors(rgb(0x0f172a).into(), rgb(0xf8fafc).into())
                    .into_any_element(),
            ]),
            "AlertTypes" => demo_stack(vec![
                Alert::new("Info Alert")
                    .alert_type(AlertType::Info)
                    .into_any_element(),
                Alert::new("Success Alert")
                    .alert_type(AlertType::Success)
                    .into_any_element(),
                Alert::new("Warning Alert")
                    .alert_type(AlertType::Warning)
                    .into_any_element(),
                Alert::new("Error Alert")
                    .alert_type(AlertType::Error)
                    .into_any_element(),
            ]),
            "AlertDescription" => Alert::new("Warning")
                .alert_type(AlertType::Warning)
                .description("More detailed description of the warning.")
                .into_any_element(),
            "TagTypes" => demo_row(vec![
                DocTag::new("Tag 1").into_any_element(),
                DocTag::new("Tag 2").success().into_any_element(),
                DocTag::new("Tag 3").warning().into_any_element(),
                DocTag::new("Tag 4").danger().into_any_element(),
            ]),
            "TagClosable" => demo_row(vec![
                DocTag::new("Tag 1").id("docs-tag-close-1").closable(true).into_any_element(),
                DocTag::new("Tag 2")
                    .id("docs-tag-close-2")
                    .success()
                    .closable(true)
                    .into_any_element(),
                DocTag::new("Tag 3")
                    .id("docs-tag-close-3")
                    .warning()
                    .closable(true)
                    .into_any_element(),
                DocTag::new("Tag 4")
                    .id("docs-tag-close-4")
                    .danger()
                    .closable(true)
                    .into_any_element(),
            ]),
            "TagThemes" => demo_stack(vec![
                demo_row(vec![
                    DocTag::new("Dark").dark().into_any_element(),
                    DocTag::new("Success").success().dark().into_any_element(),
                    DocTag::new("Warning").warning().dark().into_any_element(),
                    DocTag::new("Danger").danger().dark().into_any_element(),
                ]),
                demo_row(vec![
                    DocTag::new("Plain").plain().into_any_element(),
                    DocTag::new("Success").success().plain().into_any_element(),
                    DocTag::new("Warning").warning().plain().into_any_element(),
                    DocTag::new("Danger").danger().plain().into_any_element(),
                ]),
            ]),
            "TagSizes" => demo_row(vec![
                DocTag::new("Default").into_any_element(),
                DocTag::new("Large").large().into_any_element(),
                DocTag::new("Small").small().into_any_element(),
            ]),
            "TagRound" => demo_row(vec![
                DocTag::new("Tag 1").round(true).into_any_element(),
                DocTag::new("Tag 2")
                    .success()
                    .round(true)
                    .into_any_element(),
                DocTag::new("Tag 3")
                    .warning()
                    .round(true)
                    .into_any_element(),
                DocTag::new("Tag 4")
                    .danger()
                    .round(true)
                    .into_any_element(),
            ]),
            "CalendarEvents" => Card::new(calendar_events_example::events_calendar()).no_shadow().into_any_element(),
            "CalendarRange" => Card::new(calendar_range_example::range_calendar()).no_shadow().into_any_element(),
            "CarouselBasic" => Card::new(docs_carousel_basic()).no_shadow().into_any_element(),
            "CarouselAutoplay" => self.carousel_autoplay.as_ref().cloned()
                .map(|carousel| Card::new(carousel).no_shadow().into_any_element())
                .unwrap_or_else(|| Paragraph::with_text("Carousel demo is not initialized.").into_any_element()),
            "CarouselCustom" => Card::new(docs_carousel_custom()).no_shadow().into_any_element(),
            "CodeBlockBasic" => Card::new(docs_code_block_basic()).no_shadow().into_any_element(),
            "CodeBlockLanguage" => Card::new(docs_code_block_language()).no_shadow().into_any_element(),
            "CodeBlockTheme" => Card::new(docs_code_block_theme()).no_shadow().into_any_element(),
            "CodeBlockInline" => Card::new(docs_code_block_inline()).no_shadow().into_any_element(),
            "QrCodeDecode" => self
                .uploads
                .first()
                .cloned()
                .map(|upload| Card::new(docs_qr_code_decode_demo(upload)).no_shadow().into_any_element())
                .unwrap_or_else(|| Paragraph::with_text("QrCode decode demo is not initialized.").into_any_element()),
            "InputTagBasic" | "InputTagLimited" | "InputTagDuplicates" => self
                .input_tags
                .first()
                .cloned()
                .map(|input_tag| Card::new(input_tag).no_shadow().into_any_element())
                .unwrap_or_else(|| Paragraph::with_text("InputTag demo is not initialized.").into_any_element()),
            "MentionPeople" | "MentionIssues" | "MentionDisabled" => self
                .mentions
                .first()
                .cloned()
                .map(|mention| Card::new(mention).no_shadow().into_any_element())
                .unwrap_or_else(|| Paragraph::with_text("Mention demo is not initialized.").into_any_element()),
            "TreeSelectSingle" | "TreeSelectMultiple" | "TreeSelectFilterable" => self
                .tree_selects
                .first()
                .cloned()
                .map(|tree_select| Card::new(tree_select).no_shadow().into_any_element())
                .unwrap_or_else(|| Paragraph::with_text("TreeSelect demo is not initialized.").into_any_element()),
            "WatermarkCover" => Card::new(docs_watermark_cover()).no_shadow().into_any_element(),
            "WatermarkHeader" => Card::new(docs_watermark_header()).no_shadow().into_any_element(),
            "WatermarkCustom" => Card::new(docs_watermark_custom()).no_shadow().into_any_element(),
            "TimerResult" => Card::new(docs_timer_result()).no_shadow().into_any_element(),
            "TourMiddle" => Card::new(docs_tour_launcher(
                "从第二步启动",
                "打开一个 active_index(1) 的 Tour。",
                docs_middle_tour,
            ))
            .no_shadow()
            .into_any_element(),
            "TourNoMask" => Card::new(docs_tour_launcher(
                "启动无遮罩 Tour",
                "show_mask(false) 后页面仍保持可见。",
                docs_no_mask_tour,
            ))
            .no_shadow()
            .into_any_element(),
            "TourClosePolicy" => Card::new(docs_tour_launcher(
                "启动受控 Tour",
                "ESC 和外部点击不会关闭此引导。",
                docs_close_policy_tour,
            ))
            .no_shadow()
            .into_any_element(),
            "TrayResidency" => Card::new(docs_tray_residency()).no_shadow().into_any_element(),
            "TrayInstall" => Card::new(docs_tray_install()).no_shadow().into_any_element(),
            "TrayDynamicIcon" => Card::new(docs_tray_dynamic_icon()).no_shadow().into_any_element(),
            "TrayCheckbox" => Card::new(docs_tray_checkbox()).no_shadow().into_any_element(),
            "TrayCloseConfirm" => Card::new(docs_tray_close_confirm()).no_shadow().into_any_element(),
            "TrayNestedMenu" => Card::new(docs_tray_nested_menu()).no_shadow().into_any_element(),
            "TextBasic" => Card::new(demo_stack(vec![
                Text::new("Drag to select this default Text value.").into_any_element(),
                div().group("text-example-hover").child(
                    Text::new("Hover for primary color; drag to select and copy.")
                        .id("text-example-hover-selection")
                        .group_hover_primary("text-example-hover"),
                ).into_any_element(),
                Text::new("Primary bold text").text_color(_cx.global::<Config>().theme.primary.base).bold().into_any_element(),
                Text::new("Inline code").code_style(&_cx.global::<Config>().theme).into_any_element(),
                Text::new("Decorative label").selectable(false).into_any_element(),
                Text::new("Nonselectable oblique text").selectable(false).font_style(gpui::FontStyle::Oblique).into_any_element(),
            ])).no_shadow().into_any_element(),
            "ParagraphWrapped" => Card::new(docs_paragraph_wrapped()).no_shadow().into_any_element(),
            "TypographyParagraph" => Card::new(docs_typography_paragraph(_cx)).no_shadow().into_any_element(),
            "SelectableTextGroupBasic" => Card::new(docs_selectable_text_group(_cx)).no_shadow().into_any_element(),


            "GroupBoxBasic" => liora_components::GroupBox::new(
                "Editor",
                Space::new()
                    .vertical()
                    .gap_sm()
                    .child(Text::new("Tab size: 4"))
                    .child(Text::new("Soft tabs enabled")),
            )
            .description("Project-level editor preferences.")
            .into_any_element(),
            "HoverCardBasic" => hover_card_basic_example::hover_card_basic().into_any_element(),
            "ScrollableMaskBasic" => liora_components::ScrollableMask::new("docs-scrollable-mask-basic", demo_stack((1..=16).map(|i| Text::new(format!("Scrollable row {i}")).into_any_element()).collect())).height(gpui::px(160.0)).into_any_element(),
            "FocusTrapPolicy" => { let policy = liora_components::FocusTrap::new().restore_focus(true).close_on_escape(false); Text::new(format!("trap={}, restore={}, esc={}", policy.enabled, policy.restore_focus, policy.close_on_escape)).into_any_element() },
            "MenuPlatformRegistration" => demo_stack(vec![
                Text::new("GPUI platform menu registration").bold().into_any_element(),
                Text::new("Menu::register(cx, menus) delegates to GPUI App::set_menus. The OS/platform decides where the real menu appears; this Docs content area intentionally does not render the platform menu as an in-window MenuBar.").wrap().into_any_element(),
                liora_components::Tag::new("system-level").info().round(true).into_any_element(),
            ]).into_any_element(),
            "MenuDescriptor" => {
                let menu = liora_components::Menu::new("File")
                    .perform_builtin_actions(false)
                    .item(liora_components::MenuItem::new_window())
                    .item(liora_components::MenuItem::open())
                    .item(liora_components::MenuItem::open_file())
                    .item(liora_components::MenuItem::open_files())
                    .item(liora_components::MenuItem::open_folder())
                    .item(liora_components::MenuItem::open_folders())
                    .item(
                        liora_components::MenuItem::new("recent", "Open Recent")
                            .child(liora_components::MenuItem::new("recent-gallery", "liora-gallery"))
                            .child(liora_components::MenuItem::new("recent-docs", "liora-docs")),
                    )
                    .item(liora_components::MenuItem::separator())
                    .item(liora_components::MenuItem::save())
                    .item(liora_components::MenuItem::save_as())
                    .item(liora_components::MenuItem::open_url("Open GitHub Repository", "https://github.com/yhyzgn/liora"))
                    .item(liora_components::MenuItem::new("check-updates", "Check for Updates").with_action(liora_components::MenuAction::Custom("check-updates".into())))
                    .item(liora_components::MenuItem::new("publish", "Publish Release").disabled(true))
                    .on_select(menu_activation_callback(_cx.entity().downgrade()))
                    .on_paths_selected(|action, paths, _| {
                        toast_info!("{} paths: {:?}", action.info().name, paths);
                    });
                Space::new()
                    .vertical()
                    .gap_sm()
                    .child(menu.into_any_element())
                    .child(menu_activation_feedback(
                        self.menu_activation_count,
                        self.menu_last_command.as_deref(),
                    ))
                    .into_any_element()
            }
            "MenuBar" => Space::new()
                .vertical()
                .gap_sm()
                .child(menu_bar_demo(_cx.entity().downgrade()))
                .child(menu_activation_feedback(
                    self.menu_activation_count,
                    self.menu_last_command.as_deref(),
                ))
                .into_any_element(),
            "MenuBarWindowUsage" => Card::new(
                Space::new()
                    .vertical()
                    .gap_sm()
                    .child(menu_bar_demo(_cx.entity().downgrade()))
                    .child(Text::new(
                        "Place MenuBar in a custom title bar, shell header, or any in-window fallback area.",
                    ).sm().wrap())
                    .child(menu_activation_feedback(
                        self.menu_activation_count,
                        self.menu_last_command.as_deref(),
                    )),
            )
            .no_shadow()
            .into_any_element(),
            "MenuActions" => menu_action_catalog().into_any_element(),
            "DockLayoutWorkbench" => demo_row(vec![
                liora_components::DockLayout::new()
                    .height_lg()
                    .panel_gap(gpui::px(6.0))
                    .panel(liora_components::DockPanel::new("explorer", "Explorer", liora_components::DockEdge::Left, demo_stack(vec![Text::new("src").into_any_element(), Text::new("crates").into_any_element(), Text::new("apps").into_any_element()])).size(gpui::px(220.0)))
                    .panel(liora_components::DockPanel::new("terminal", "Terminal", liora_components::DockEdge::Bottom, Text::new("cargo check --workspace --all-targets")).size(gpui::px(132.0)))
                    .tab(liora_components::DockTab::new("main", "main.rs", Text::new("fn main() { init_liora(cx); }").wrap()))
                    .tab(liora_components::DockTab::new("readme", "README.md", Text::new("# Liora\nNative GPUI component library.").wrap()))
                    .into_any_element(),
            ]),
            "DockLayoutInspector" => demo_row(vec![
                liora_components::DockLayout::new()
                    .height(gpui::px(460.0))
                    .panel_gap(gpui::px(6.0))
                    .panel(liora_components::DockPanel::new("outline", "Outline", liora_components::DockEdge::Left, demo_stack(vec![Text::new("App").into_any_element(), Text::new("Shell").into_any_element(), Text::new("Content").into_any_element()])).size(gpui::px(180.0)))
                    .panel(liora_components::DockPanel::new("props", "Properties", liora_components::DockEdge::Right, demo_stack(vec![Text::new("theme").into_any_element(), Text::new("state").into_any_element(), Text::new("events").into_any_element()])).size(gpui::px(220.0)))
                    .panel(liora_components::DockPanel::new("logs", "Logs", liora_components::DockEdge::Bottom, Text::new("Ready • 0 errors")).size(gpui::px(96.0)))
                    .tab(liora_components::DockTab::new("preview", "Preview", demo_stack(vec![liora_components::Tag::new("Live").success().into_any_element(), Text::new("Center content remains flexible.").into_any_element()])))
                    .into_any_element(),
            ]),
            "TextDocumentBlocks" => demo_row(vec![
                liora_components::Text::document([
                    liora_components::TextBlock::heading(2, "Application bootstrap"),
                    liora_components::TextBlock::paragraph("Initialize Liora once, then compose native GPUI windows with reusable components."),
                    liora_components::TextBlock::quote("Text document mode is lightweight; use Docs for full documentation chrome."),
                    liora_components::TextBlock::unordered([
                        "Native selectable text",
                        "Theme-aware quote and code surfaces",
                        "Copyable code blocks",
                    ]),
                    liora_components::TextBlock::code("liora_components::init_liora(cx);", "rust"),
                ])
                .framed(true)
                .max_width(gpui::px(760.0))
                .into_any_element(),
            ]),
            "TextMarkdown" => demo_row(vec![
                liora_components::Text::markdown(
                    "# Release notes\n\nLiora renders app documents as native GPUI elements.\n\n> Keep SDK docs close to product behavior.\n\n1. Parse a small Markdown subset\n2. Render reusable component blocks\n\n```rust\nText::markdown(markdown)\n```",
                )
                .framed(true)
                .max_width(gpui::px(760.0))
                .into_any_element(),
            ]),
            "TextDocumentInline" => demo_row(vec![
                liora_components::Text::document([
                    liora_components::TextBlock::heading(3, "Inline help"),
                    liora_components::TextBlock::paragraph("Use max_width for readable line length and selectable(false) for decorative guidance."),
                    liora_components::TextBlock::Divider,
                    liora_components::TextBlock::ordered([
                        "Keep content concise",
                        "Use real components",
                        "Avoid browser runtime",
                    ]),
                ])
                .selectable(false)
                .max_width(gpui::px(680.0))
                .into_any_element(),
            ]),
            "SettingsPageBasic" => docs_settings_page_basic(self),
            "SettingsSensitive" => docs_settings_sensitive(self),
            "DrawerSheetPlacements" => demo_row(vec![
                Button::new("Right").icon_start(IconName::PanelRightOpen).on_click(|_, _, cx| {
                    liora_components::Drawer::sheet().title("Inspector").right().content_view(|_| docs_sheet_body("Right inspector")).show(cx);
                }).into_any_element(),
                Button::new("Left").icon_start(IconName::PanelLeftOpen).on_click(|_, _, cx| {
                    liora_components::Drawer::sheet().title("Navigator").left().content_view(|_| docs_sheet_body("Left navigator")).show(cx);
                }).into_any_element(),
                Button::new("Top").icon_start(IconName::PanelTopOpen).on_click(|_, _, cx| {
                    liora_components::Drawer::sheet().title("Command").top().height_sm().content_view(|_| docs_sheet_body("Top command")).show(cx);
                }).into_any_element(),
                Button::new("Bottom").icon_start(IconName::PanelBottomOpen).on_click(|_, _, cx| {
                    liora_components::Drawer::sheet().title("Actions").bottom().height_sm().content_view(|_| docs_sheet_body("Bottom actions")).show(cx);
                }).into_any_element(),
            ]),
            "DrawerSheetControlled" => Button::new("Open blocking review")
                .primary()
                .icon_start(IconName::ShieldCheck)
                .on_click(|_, _, cx| {
                    const REVIEW_ID: &str = "docs-blocking-review";
                    liora_components::Drawer::sheet()
                        .id(REVIEW_ID)
                        .title("Blocking review")
                        .width_lg()
                        .close_on_click_outside(false)
                        .close_on_escape(false)
                        .content_view(|_| {
                            Space::new()
                                .vertical()
                                .gap_md()
                                .child(Text::new("Explicit close only").bold())
                                .child(Text::new("Cancel or apply to close this panel."))
                                .child(
                                    Space::new()
                                        .gap_sm()
                                        .child(
                                            Button::new("Cancel")
                                                .on_click(|_, _, cx| liora_components::Drawer::close_id(REVIEW_ID, cx)),
                                        )
                                        .child(
                                            Button::new("Apply")
                                                .primary()
                                                .on_click(|_, _, cx| liora_components::Drawer::close_id(REVIEW_ID, cx)),
                                        ),
                                )
                        })
                        .show(cx);
                })
                .into_any_element(),
            "StatusBarShell" => docs_status_bar_shell(),
            "StatusBarTones" => docs_status_bar_tones(),
            "StatusBarCustom" => docs_status_bar_custom(),
            "StatusBarAdvanced" => docs_status_bar_advanced(&_cx.global::<Config>().theme),
            "SearchableListBasic" | "SearchableListFiltered" | "SearchableListEmpty" => {
                let owner = _cx.entity().downgrade();
                docs_searchable_list(self.component.as_ref(), self.searchable_list_selected.clone(), move |item, _, cx| {
                    let _ = owner.update(cx, |this, cx| { this.searchable_list_selected = Some(item.value); cx.notify(); });
                })
            }
            "SelectSearchable" | "SelectGrouped" | "SelectMultiple" | "SelectFooter" => Space::new().vertical()
                .children(self.select_advanceds.iter().cloned())
                .child(Text::new(format!("Selected: [{}]", self.select_advanceds.first().map(|select| select.read(_cx).selected_values_ref().join(", ")).unwrap_or_default())))
                .into_any_element(),
            "AutocompleteBasic" => demo_stack(
                self.autocompletes
                    .iter()
                    .cloned()
                    .map(|autocomplete| {
                        Space::new()
                            .vertical()
                            .gap_md()
                            .child(autocomplete.clone())
                            .child(Button::new("Focus autocomplete").on_click(move |_, window, cx| {
                                autocomplete.focus_handle(cx).focus(window, cx);
                            }))
                            .into_any_element()
                    })
                    .collect(),
            ),
            "AutocompleteCustom" | "AutocompleteNoSuffix" | "AutocompleteDisabled" => demo_stack(
                self.autocompletes
                    .iter()
                    .cloned()
                    .map(Entity::into_any_element)
                    .collect(),
            ),
            "InputNumberBasic" | "InputNumberVertical" | "InputNumberPrecision" => demo_stack(
                self.input_numbers
                    .iter()
                    .cloned()
                    .map(Entity::into_any_element)
                    .collect(),
            ),
            "TextareaLimit" => demo_stack(
                self.textareas
                    .iter()
                    .cloned()
                    .map(Entity::into_any_element)
                    .collect(),
            ),
            "CheckboxBasic" => demo_row(
                self.checkboxes
                    .iter()
                    .cloned()
                    .map(Entity::into_any_element)
                    .collect(),
            ),
            "CheckboxGroup" | "CheckboxButtons" | "CheckboxCustom" => demo_stack(
                self.checkbox_groups
                    .iter()
                    .cloned()
                    .map(Entity::into_any_element)
                    .collect(),
            ),
            "CodeEditorBasic"
            | "CodeEditorLanguages"
            | "CodeEditorDiagnostics"
            | "CodeEditorAdvanced"
            | "CodeEditorConfiguration"
            | "CodeEditorConfigFile"
            | "CodeEditorTheme"
            | "CodeEditorLineHeight"
            | "CodeEditorIndentGuides"
            | "CodeEditorFolding" => demo_stack(
                self.code_editors
                    .iter()
                    .cloned()
                    .map(Entity::into_any_element)
                    .collect(),
            ),
            "HorizontalListBasic" | "HorizontalListDivider" | "HorizontalListDraggable" => {
                demo_stack(
                    self.horizontal_lists
                        .iter()
                        .cloned()
                        .map(Entity::into_any_element)
                        .collect(),
                )
            }
            "VirtualizedListBasic" | "VirtualizedListDraggable" => demo_stack(
                self.virtualized_lists
                    .iter()
                    .cloned()
                    .map(Entity::into_any_element)
                    .collect(),
            ),
            "VirtualizedTableBasic" => virtualized_table_demo(10_000, false, None, None).into_any_element(),
            "VirtualizedTableSortable" => self.virtualized_table_sortable_demo(_cx),
            "VirtualizedTableDataTable" => {
                let view = _cx.entity().clone();
                let loaded_rows = self.virtualized_table_loaded_rows;
                let table = virtualized_table_demo(loaded_rows, false, None, None)
                    .selected_rows([1, 3, 5])
                    .active_row(Some(8))
                    .load_more(
                        format!("加载更多数据（当前 {loaded_rows} 行）"),
                        move |_, cx| {
                            view.update(cx, |this, cx| {
                                if this.virtualized_table_loaded_rows < 10_000 {
                                    this.virtualized_table_loaded_rows =
                                        (this.virtualized_table_loaded_rows + 500).min(10_000);
                                    cx.notify();
                                }
                            });
                        },
                    );
                #[cfg(test)]
                self.virtualized_table_state
                    .get_or_insert_with(|| table.list_state());
                table.into_any_element()
            }
            "VirtualizedTreeBasic" | "VirtualizedTreeCheckable" => demo_stack(
                self.virtualized_trees
                    .iter()
                    .cloned()
                    .map(Entity::into_any_element)
                    .collect(),
            ),
            "RadioBasic" => demo_row(
                self.radios
                    .iter()
                    .cloned()
                    .map(Entity::into_any_element)
                    .collect(),
            ),
            "RadioGroup" | "RadioButtons" | "RadioCustom" => demo_stack(
                self.radio_groups
                    .iter()
                    .cloned()
                    .map(Entity::into_any_element)
                    .collect(),
            ),
            "SelectBasic" => demo_stack(
                self.selects
                    .iter()
                    .cloned()
                    .map(Entity::into_any_element)
                    .collect(),
            ),
            "SliderBasic" | "SliderStep" | "SliderDisabled" => demo_stack(
                self.sliders
                    .iter()
                    .cloned()
                    .map(Entity::into_any_element)
                    .collect(),
            ),
            "RateBasic" | "RateCustom" => demo_stack(
                self.rates
                    .iter()
                    .cloned()
                    .map(Entity::into_any_element)
                    .collect(),
            ),

            "AreaChartBasic" => demo_row(vec![
                liora_components::AreaChart::new([liora_components::ChartSeries::new(
                    "Visitors",
                    [
                        liora_components::ChartPoint::new("Mon", 24.0),
                        liora_components::ChartPoint::new("Tue", 32.0),
                        liora_components::ChartPoint::new("Wed", 45.0),
                        liora_components::ChartPoint::new("Thu", 52.0),
                        liora_components::ChartPoint::new("Fri", 61.0),
                        liora_components::ChartPoint::new("Sat", 72.0),
                        liora_components::ChartPoint::new("Sun", 68.0),
                    ],
                )])
                .id("docs-area-chart-basic")
                .height(px(260.0))
                .into_any_element(),
            ]),
            "AreaChartOverlay" => demo_row(vec![
                liora_components::AreaChart::new([
                    liora_components::ChartSeries::new(
                        "Desktop",
                        [
                            liora_components::ChartPoint::new("Mon", 28.0),
                            liora_components::ChartPoint::new("Tue", 34.0),
                            liora_components::ChartPoint::new("Wed", 38.0),
                            liora_components::ChartPoint::new("Thu", 44.0),
                            liora_components::ChartPoint::new("Fri", 50.0),
                        ],
                    ),
                    liora_components::ChartSeries::new(
                        "Mobile",
                        [
                            liora_components::ChartPoint::new("Mon", 18.0),
                            liora_components::ChartPoint::new("Tue", 25.0),
                            liora_components::ChartPoint::new("Wed", 32.0),
                            liora_components::ChartPoint::new("Thu", 39.0),
                            liora_components::ChartPoint::new("Fri", 48.0),
                        ],
                    ),
                ])
                .id("docs-area-chart-overlay")
                .height(px(300.0))
                .y_domain(0.0, 100.0)
                .tooltip_hit_radius(px(18.0))
                .into_any_element(),
            ]),
            "AreaChartStacked" => demo_row(vec![
                area_chart_stacked_example::area_chart_stacked()
                .id("docs-area-chart-stacked")
                .into_any_element(),
            ]),
            "AreaChartExtreme" => demo_row(vec![area_chart_extreme_example::area_chart_extreme().into_any_element()]),
            "AreaChartCustom" => demo_row(vec![
                liora_components::AreaChart::new([
                    liora_components::ChartSeries::new(
                        "Desktop",
                        [
                            liora_components::ChartPoint::new("Mon", 28.0),
                            liora_components::ChartPoint::new("Tue", 34.0),
                            liora_components::ChartPoint::new("Wed", 38.0),
                            liora_components::ChartPoint::new("Thu", 44.0),
                            liora_components::ChartPoint::new("Fri", 50.0),
                        ],
                    )
                    .stroke_color(gpui::blue())
                    .fill_color(gpui::blue().opacity(0.36))
                    .stroke_width(px(3.0))
                    .smooth(true),
                    liora_components::ChartSeries::new(
                        "Mobile",
                        [
                            liora_components::ChartPoint::new("Mon", 18.0),
                            liora_components::ChartPoint::new("Tue", 25.0),
                            liora_components::ChartPoint::new("Wed", 32.0),
                            liora_components::ChartPoint::new("Thu", 39.0),
                            liora_components::ChartPoint::new("Fri", 48.0),
                        ],
                    )
                    .stroke_color(gpui::green())
                    .fill_color(gpui::green().opacity(0.24))
                    .stroke_width(px(2.2))
                    .smooth(false),
                ])
                .id("docs-area-chart-custom")
                .height(px(340.0))
                .y_domain(0.0, 100.0)
                .smooth(true)
                .value_label_content(liora_components::ChartValueLabelContent::ValueAndPercentage)
                .percentage_decimals(1)
                .into_any_element(),
            ]),
            "AreaChartDownsample" => demo_row(vec![
                liora_components::AreaChart::new([
                    liora_components::ChartSeries::new(
                        "Desktop",
                        (0..1_800).map(|index| {
                            let wave = ((index as f64) / 32.0).sin() * 14.0;
                            liora_components::ChartPoint::new(format!("T{index}"), 42.0 + wave)
                        }),
                    ),
                    liora_components::ChartSeries::new(
                        "Mobile",
                        (0..1_800).map(|index| {
                            let wave = ((index as f64) / 27.0).cos() * 10.0;
                            let spike = if index % 360 == 0 { 24.0 } else { 0.0 };
                            liora_components::ChartPoint::new(format!("T{index}"), 28.0 + wave + spike)
                        }),
                    ),
                ])
                .id("docs-area-chart-downsample")
                .height(px(320.0))
                .stacked()
                .max_render_points(160)
                .into_any_element(),
            ]),
            "AvatarShapes" => demo_row(vec![
                Avatar::new().into_any_element(),
                Avatar::new().square().into_any_element(),
            ]),
            "AvatarSizes" => demo_row(vec![
                Avatar::new().small().into_any_element(),
                Avatar::new().into_any_element(),
                Avatar::new().large().into_any_element(),
            ]),
            "AvatarContent" => demo_row(vec![
                Avatar::new().icon(IconName::User).into_any_element(),
                Avatar::new().icon(IconName::Star).into_any_element(),
                Avatar::new()
                    .src("https://github.com/zed-industries.png")
                    .into_any_element(),
                Avatar::new()
                    .src("http://127.0.0.1:0/missing-avatar.png")
                    .alt("AB")
                    .into_any_element(),
            ]),
            "BadgeBasic" => badge_basic_example::badge_basic().into_any_element(),
            "BadgeMax" => badge_max_example::badge_max().into_any_element(),
            "BadgeDot" => badge_dot_example::badge_dot().into_any_element(),
            "BadgeVisibility" => badge_visibility_example::badge_visibility(
                self.badge_hidden,
                _cx.listener(|view, _, _, cx| {
                    view.badge_hidden = !view.badge_hidden;
                    cx.notify();
                }),
            )
            .into_any_element(),
            "InputBasic" | "InputPassword" | "InputAffix" | "InputStates" => demo_stack(
                self.inputs
                    .iter()
                    .cloned()
                    .map(Entity::into_any_element)
                    .collect(),
            ),
            "SwitchBasic" | "SwitchDisabled" | "SwitchCallback" => demo_row(
                self.switches
                    .iter()
                    .cloned()
                    .map(Entity::into_any_element)
                    .collect(),
            ),
            "MessageTypes" => message_types_example::message_types().into_any_element(),
            "MessageFormatting" => {
                message_formatting_example::message_formatting().into_any_element()
            }
            "ProgressBasic" => demo_stack(vec![
                Progress::new(0.0).into_any_element(),
                Progress::new(30.0).into_any_element(),
                Progress::new(50.0).into_any_element(),
                Progress::new(100.0)
                    .status(ProgressStatus::Success)
                    .into_any_element(),
            ]),
            "ProgressInside" => demo_stack(vec![
                Progress::new(15.0)
                    .thick()
                    .text_inside(true)
                    .into_any_element(),
                Progress::new(70.0)
                    .thick()
                    .text_inside(true)
                    .into_any_element(),
                Progress::new(70.0)
                    .thick()
                    .text_inside_centered()
                    .into_any_element(),
                Progress::new(100.0)
                    .thick()
                    .text_inside(true)
                    .status(ProgressStatus::Success)
                    .into_any_element(),
            ]),
            "ProgressStatus" => demo_stack(vec![
                Progress::new(30.0).into_any_element(),
                Progress::new(50.0)
                    .status(ProgressStatus::Warning)
                    .into_any_element(),
                Progress::new(70.0)
                    .status(ProgressStatus::Exception)
                    .into_any_element(),
                Progress::new(100.0)
                    .status(ProgressStatus::Success)
                    .into_any_element(),
            ]),
            "ProgressColor" => {
                let theme = _cx.global::<Config>().theme.clone();
                demo_stack(vec![
                    Progress::new(50.0).primary().into_any_element(),
                    Progress::new(75.0)
                        .gradient(vec![
                            theme.success.base,
                            theme.warning.base,
                            theme.danger.base,
                            theme.primary.base,
                        ])
                        .into_any_element(),
                    Progress::new(64.0)
                        .color(theme.info.base)
                        .track_color(theme.neutral.hover)
                        .animated(false)
                        .into_any_element(),
                    Progress::new(100.0)
                        .gradient(vec![theme.primary.base, theme.success.base])
                        .complete_color(theme.success.base)
                        .text("Complete")
                        .into_any_element(),
                ])
            }
            "ProgressGradientComplete" => {
                let theme = _cx.global::<Config>().theme.clone();
                demo_stack(vec![
                    Progress::new(88.0)
                        .gradient(vec![theme.info.base, theme.primary.base, theme.success.base])
                        .track_color(theme.neutral.hover)
                        .text("88%")
                        .into_any_element(),
                    Progress::new(100.0)
                        .gradient(vec![theme.info.base, theme.primary.base, theme.success.base])
                        .complete_color(theme.success.base)
                        .track_color(theme.neutral.hover)
                        .text("Completed")
                        .into_any_element(),
                ])
            }
            "ProgressCircle" => demo_row(vec![
                Progress::new(32.0).circle().into_any_element(),
                Progress::new(58.0)
                    .circle()
                    .status(ProgressStatus::Warning)
                    .into_any_element(),
                Progress::new(76.0)
                    .circle()
                    .status(ProgressStatus::Exception)
                    .into_any_element(),
                Progress::new(100.0)
                    .circle()
                    .circle_size(px(132.0))
                    .status(ProgressStatus::Success)
                    .into_any_element(),
            ]),
            "ProgressCustom" => {
                let theme = _cx.global::<Config>().theme.clone();
                demo_row(vec![
                    Progress::new(86.0)
                        .circle()
                        .circle_size(px(148.0))
                        .ring_width(px(12.0))
                        .ring_color(theme.neutral.hover)
                        .progress_color(theme.primary.base)
                        .inner_color(theme.neutral.card)
                        .center_text("Deploy")
                        .text_size(px(22.0))
                        .text_color(theme.primary.base)
                        .into_any_element(),
                    Progress::new(42.0)
                        .circle()
                        .circle_size(px(132.0))
                        .ring_width(px(10.0))
                        .ring_color(theme.success.hover.opacity(0.24))
                        .progress_color(theme.success.base)
                        .inner_color(theme.neutral.body)
                        .center_text("42 / 100")
                        .text_size(px(16.0))
                        .text_weight(FontWeight::NORMAL)
                        .into_any_element(),
                    Progress::new(68.0)
                        .circle()
                        .circle_size(px(132.0))
                        .ring_width(px(14.0))
                        .ring_color(theme.warning.hover.opacity(0.28))
                        .progress_color(theme.warning.base)
                        .inner_color(theme.neutral.card.opacity(0.78))
                        .center_text("CPU")
                        .text_size(px(18.0))
                        .text_color(theme.warning.base)
                        .animated(false)
                        .into_any_element(),
                ])
            }
            "ProgressCircleGradient" => {
                let theme = _cx.global::<Config>().theme.clone();
                demo_row(vec![
                    Progress::new(100.0)
                        .circle()
                        .circle_size(px(148.0))
                        .ring_width(px(12.0))
                        .ring_color(theme.neutral.hover)
                        .gradient(vec![theme.primary.base, theme.success.base])
                        .complete_color(theme.success.base)
                        .inner_color(theme.neutral.card)
                        .center_text("Done")
                        .text_size(px(22.0))
                        .text_color(theme.success.base)
                        .into_any_element(),
                ])
            }
            "LoadingBasic" => loading_basic_example::basic_loading().into_any_element(),
            "SpinnerSizes" | "SpinnerBasic" => {
                let theme = _cx.global::<Config>().theme.clone();
                let card_bg = theme.neutral.hover.opacity(0.56);
                let card_alt_bg = theme.neutral.card;
                let card_border = theme.neutral.border;
                spinner_live_grid(vec![
                    spinner_live_card(
                        "Small / inline",
                        "Button labels and status bars",
                        liora_components::Spinner::new().small(),
                        card_bg,
                        card_border,
                    ),
                    spinner_live_card(
                        "Default / row",
                        "List rows and toolbar jobs",
                        liora_components::Spinner::new(),
                        card_alt_bg,
                        card_border,
                    ),
                    spinner_live_card(
                        "Large / panel",
                        "Card-level refresh state",
                        liora_components::Spinner::new().large(),
                        card_bg,
                        card_border,
                    ),
                    spinner_live_card(
                        "Custom icon",
                        "RefreshCw with spin motion",
                        liora_components::Spinner::new().icon(IconName::RefreshCw).size(px(22.0)),
                        card_alt_bg,
                        card_border,
                    ),
                ])
            }
            "SpinnerColors" => {
                let theme = _cx.global::<Config>().theme.clone();
                let card_bg = theme.neutral.hover.opacity(0.56);
                let card_alt_bg = theme.neutral.card;
                let card_border = theme.neutral.border;
                spinner_live_grid(vec![
                    spinner_live_status_card(
                        "Syncing",
                        "同步远端配置中",
                        0x2563eb,
                        card_alt_bg,
                        card_border,
                    ),
                    spinner_live_status_card(
                        "Verifying",
                        "等待校验服务返回",
                        0x16a34a,
                        card_bg,
                        card_border,
                    ),
                    spinner_live_status_card(
                        "Retrying",
                        "网络不稳定，正在重试",
                        0xf59e0b,
                        card_alt_bg,
                        card_border,
                    ),
                    spinner_live_status_card(
                        "Recovering",
                        "错误恢复任务仍在运行",
                        0xdc2626,
                        card_bg,
                        card_border,
                    ),
                ])
            }
            "SpinnerComposition" => {
                let theme = _cx.global::<Config>().theme.clone();
                let card_bg = theme.neutral.hover.opacity(0.56);
                let card_alt_bg = theme.neutral.card;
                let card_border = theme.neutral.border;
                demo_stack(vec![
                    div()
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(Button::new("Syncing").primary().icon_start(
                            liora_components::Spinner::new().small().into_any_element(),
                        ))
                        .child(Button::new("Exporting").icon_start(
                            liora_components::Spinner::new().small().into_any_element(),
                        ))
                        .into_any_element(),
                    div()
                        .w(px(320.0))
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_4()
                        .rounded_lg()
                        .border_1()
                        .border_color(card_border)
                        .bg(card_bg)
                        .p_4()
                        .child(div().flex_1().min_w(px(0.0)).child(
                            liora_components::Label::new("Fetching metrics")
                                .custom_icon(liora_components::Spinner::new().small()),
                        ))
                        .child(
                            div()
                                .flex_none()
                                .child(Text::new("12 jobs queued").xs().nowrap()),
                        )
                        .into_any_element(),
                    spinner_live_card(
                        "Background export",
                        "Exporting reports.zip · 42%",
                        liora_components::Spinner::new().icon(IconName::LoaderCircle).large(),
                        card_alt_bg,
                        card_border,
                    ),
                ])
            }
            "HighlightedTextBasic" => liora_components::HighlightedText::new("搜索 Liora 🙂 文档")
                .indices([0, 1, 3, 4, 5, 6, 7])
                .accent()
                .into_any_element(),
            "KbdBasic" => demo_row(vec![
                liora_components::Kbd::new("⌘K").into_any_element(),
                liora_components::Kbd::new("Ctrl").into_any_element(),
                liora_components::Kbd::new("Shift").into_any_element(),
                liora_components::Kbd::new("Enter").into_any_element(),
                liora_components::Kbd::new("Esc").into_any_element(),
            ]),
            "KbdSizes" => demo_row(vec![
                Space::new()
                    .vertical()
                    .align_start()
                    .gap_xs()
                    .child(Text::new("Small"))
                    .child(liora_components::Kbd::new("Ctrl").small())
                    .into_any_element(),
                Space::new()
                    .vertical()
                    .align_start()
                    .gap_xs()
                    .child(Text::new("Medium"))
                    .child(liora_components::Kbd::new("Ctrl"))
                    .into_any_element(),
                Space::new()
                    .vertical()
                    .align_start()
                    .gap_xs()
                    .child(Text::new("Large"))
                    .child(liora_components::Kbd::new("Ctrl").large())
                    .into_any_element(),
            ]),
            "KbdComposition" => demo_row(vec![
                liora_components::Kbd::new("Esc").color(gpui::rgb(0xdc2626).into()).into_any_element(),
                liora_components::Kbd::new("⌘S")
                    .bg(gpui::rgb(0xdcfce7).into())
                    .color(gpui::rgb(0x166534).into())
                    .into_any_element(),
                Space::new()
                    .gap_xs()
                    .child(liora_components::Kbd::new("⌘"))
                    .child(liora_components::Kbd::new("K"))
                    .into_any_element(),
            ]),
            "OtpInputInteractive" | "OtpInputBasic" => self.otp_inputs.first().cloned().map_or_else(
                || Text::new("OtpInput demo unavailable").into_any_element(),
                |input| input.into_any_element(),
            ),
            "OtpInputMasked" => self.otp_inputs.first().cloned().map_or_else(
                || Text::new("OtpInput masked demo unavailable").into_any_element(),
                |input| input.into_any_element(),
            ),
            "OtpInputStates" => demo_stack(
                self.otp_inputs
                    .iter()
                    .cloned()
                    .map(IntoElement::into_any_element)
                    .collect(),
            ),
            "LinkVariants" => demo_row(vec![
                Link::new("Default").href("https://github.com").into_any_element(),
                Link::new("Primary").primary().href("https://github.com").into_any_element(),
                Link::new("Success").success().href("https://github.com").into_any_element(),
                Link::new("Warning").warning().href("https://github.com").into_any_element(),
                Link::new("Danger").danger().href("https://github.com").into_any_element(),
                Link::new("Info").info().href("https://github.com").into_any_element(),
            ]),
            "LinkUnderline" => demo_row(vec![
                Link::new("With underline").href("https://github.com").into_any_element(),
                Link::new("No underline")
                    .underline(false)
                    .href("https://github.com")
                    .into_any_element(),
            ]),
            "LinkStates" => demo_row(vec![
                Link::new("Disabled")
                    .disabled(true)
                    .href("https://github.com")
                    .into_any_element(),
            ]),
            "LinkIcons" => demo_row(vec![
                Link::new("GitHub")
                    .icon_start(IconName::ExternalLink)
                    .href("https://github.com")
                    .into_any_element(),
                Link::new("Home")
                    .icon_start(IconName::House)
                    .href("https://example.com")
                    .into_any_element(),
            ]),
            "LinkKeyboard" => link_keyboard_example::keyboard_links().into_any_element(),
            "SkeletonBasic" => Skeleton::new().rows(4).into_any_element(),
            "SkeletonVariants" => demo_row(vec![
                SkeletonItem::new(SkeletonVariant::Circle).into_any_element(),
                SkeletonItem::new(SkeletonVariant::Square).into_any_element(),
                SkeletonItem::new(SkeletonVariant::Image).into_any_element(),
            ]),
            "SkeletonTemplate" => {
                let theme = _cx.global::<Config>().theme.clone();
                Skeleton::new()
                    .template(|_, _| {
                        Space::new()
                            .align_start()
                            .gap_lg()
                            .child(SkeletonItem::new(SkeletonVariant::Circle))
                            .child(
                                Space::new()
                                    .vertical()
                                    .grow()
                                    .gap_sm()
                                    .child(
                                        SkeletonItem::new(SkeletonVariant::Paragraph).width_2_5(),
                                    )
                                    .child(Skeleton::new().rows(2)),
                            )
                            .into_any_element()
                    })
                    .child(
                        Space::new()
                            .align_start()
                            .gap_lg()
                            .child(Avatar::new().background(theme.primary.base))
                            .child(
                                Space::new()
                                    .vertical()
                                    .gap_sm()
                                    .child(Text::new("Zed Industries").bold())
                                    .child(Text::new("GPUI renders native Rust views on the GPU.")),
                            ),
                    )
                    .into_any_element()
            }
            "ResultSuccess" => DocResult::new("成功购买云服务器")
                .status(ResultStatus::Success)
                .sub_title("订单编号：2017182818828182881，请耐心等待审核。")
                .extra(|_, _| {
                    Space::new()
                        .gap_md()
                        .child(Button::new("返回列表"))
                        .child(Button::new("查看详情").primary())
                        .into_any_element()
                })
                .into_any_element(),
            "ResultStatuses" => Space::new().vertical().gap_lg().children(vec![
                DocResult::new("您的账户存在安全风险")
                    .status(ResultStatus::Warning)
                    .sub_title("请及时修改密码并开启双重验证。")
                    .extra(|_, _| Button::new("立即处理").primary().into_any_element())
                    .into_any_element(),
                DocResult::new("提交失败")
                    .status(ResultStatus::Error)
                    .sub_title("请检查网络连接并重试。")
                    .extra(|_, _| Button::new("重新提交").primary().into_any_element())
                    .into_any_element(),
                DocResult::new("您的申请已提交")
                    .status(ResultStatus::Info)
                    .sub_title("我们将在 3 个工作日内完成审核。")
                    .extra(|_, _| Button::new("知道了").into_any_element())
                    .into_any_element(),
            ]).into_any_element(),
            "StatisticBasic" => demo_row(vec![
                Statistic::new("今日活跃用户", "114,514").into_any_element(),
                Statistic::new("总交易额", "¥ 9,999.00").into_any_element(),
            ]),
            "StatisticAffix" => demo_row(vec![
                Statistic::new("增长率", "12.5")
                    .suffix(liora_icons::Icon::new(IconName::TrendingUp))
                    .into_any_element(),
                Statistic::new("月活下降", "5.2")
                    .suffix(liora_icons::Icon::new(IconName::TrendingDown))
                    .into_any_element(),
                Statistic::new("待办事项", "12")
                    .prefix(liora_icons::Icon::new(IconName::ListTodo))
                    .into_any_element(),
                Statistic::new("Affix order left", "42.5")
                    .prefix(Text::new("USD"))
                    .icon(IconName::Bell)
                    .icon_left()
                    .icon_color(gpui::red())
                    .suffix(Text::new("/ day"))
                    .into_any_element(),
                Statistic::new("Affix order right", "42.5")
                    .prefix(Text::new("USD"))
                    .icon(IconName::Bell)
                    .icon_right()
                    .icon_color(gpui::red())
                    .suffix(Text::new("/ day"))
                    .into_any_element(),
            ]),
            "StatisticIcons" => demo_row(vec![
                Statistic::new("转化率", "68%")
                    .value_color(gpui::green())
                    .icon(IconName::TrendingUp)
                    .into_any_element(),
                Statistic::new("告警数", "7")
                    .icon(IconName::Bell)
                    .icon_left()
                    .icon_color(gpui::red())
                    .into_any_element(),
                Statistic::new("完成率", "92%")
                    .icon(IconName::CircleCheck)
                    .icon_right()
                    .icon_color(gpui::blue())
                    .into_any_element(),
            ]),
            "StatisticLayout" => demo_row(vec![
                Card::new(
                    Statistic::new("紧凑水平", "1,280")
                        .icon(IconName::Activity)
                        .horizontal_compact(),
                )
                .width_lg()
                .into_any_element(),
                Card::new(
                    Statistic::new("两端对齐", "¥ 86,420")
                        .icon(IconName::Wallet)
                        .icon_left()
                        .horizontal_between(),
                )
                .width_lg()
                .into_any_element(),
            ]),
            "CandlestickChartBasic" => demo_row(vec![
                liora_components::CandlestickChart::new([
                    liora_components::CandlestickPoint::new("Mon", 102.0, 112.0, 98.0, 109.0).volume(12_400.0),
                    liora_components::CandlestickPoint::new("Tue", 109.0, 115.0, 104.0, 106.0).volume(15_800.0),
                    liora_components::CandlestickPoint::new("Wed", 106.0, 121.0, 105.0, 118.0).volume(18_600.0),
                    liora_components::CandlestickPoint::new("Thu", 118.0, 124.0, 111.0, 114.0).volume(16_100.0),
                    liora_components::CandlestickPoint::new("Fri", 114.0, 128.0, 113.0, 126.0).volume(21_900.0),
                ])
                .height(gpui::px(320.0))
                .show_legend(true)
                .tooltip_hit_radius(gpui::px(12.0))
                .into_any_element(),
            ]),
            "CandlestickChartExtreme" => demo_row(vec![candlestick_chart_extreme_example::candlestick_chart_extreme().into_any_element()]),
            "CandlestickChartCustom" => demo_row(vec![
                liora_components::CandlestickChart::new([
                    liora_components::CandlestickPoint::new("09:30", 88.0, 94.0, 85.0, 92.0),
                    liora_components::CandlestickPoint::new("10:00", 92.0, 96.0, 89.0, 90.0),
                    liora_components::CandlestickPoint::new("10:30", 90.0, 101.0, 88.0, 99.0),
                    liora_components::CandlestickPoint::new("11:00", 99.0, 103.0, 95.0, 97.0),
                    liora_components::CandlestickPoint::new("11:30", 97.0, 108.0, 96.0, 106.0),
                ])
                .height(gpui::px(300.0))
                .up_color(gpui::rgb(0x14b8a6).into())
                .down_color(gpui::rgb(0xf43f5e).into())
                .body_width(gpui::px(12.0))
                .wick_width(gpui::px(2.0))
                .max_axis_labels(5)
                .into_any_element(),
            ]),
            "CandlestickChartDense" => demo_row(vec![
                liora_components::CandlestickChart::new((0..48).map(|index| {
                    let base = 110.0 + (index as f64 * 0.36) + ((index % 7) as f64 - 3.0) * 1.6;
                    let open = base + ((index % 5) as f64 - 2.0) * 0.9;
                    let close = base + (((index + 2) % 5) as f64 - 2.0) * 1.2;
                    let high = open.max(close) + 3.0 + (index % 4) as f64;
                    let low = open.min(close) - 2.6 - (index % 3) as f64;
                    liora_components::CandlestickPoint::new(format!("D{}", index + 1), open, high, low, close)
                }))
                .height(gpui::px(340.0))
                .up_color(gpui::green())
                .down_color(gpui::red())
                .max_render_points(28)
                .max_axis_labels(8)
                .max_value_labels(8)
                .show_value_labels(true)
                .value_label_content(liora_components::ChartValueLabelContent::Value)
                .into_any_element(),
            ]),
            "BarChartBasic" => demo_row(vec![
                liora_components::BarChart::new([liora_components::ChartSeries::new(
                    "Revenue",
                    [
                        liora_components::ChartPoint::new("Q1", 42.0),
                        liora_components::ChartPoint::new("Q2", 58.0),
                        liora_components::ChartPoint::new("Q3", 73.0),
                        liora_components::ChartPoint::new("Q4", 96.0),
                    ],
                )])
                .id("docs-bar-chart-basic")
                .height(px(260.0))
                .tooltip_hit_radius(px(10.0))
                .into_any_element(),
            ]),
            "BarChartGrouped" => demo_row(vec![
                liora_components::BarChart::new([
                    liora_components::ChartSeries::new(
                        "Online",
                        [
                            liora_components::ChartPoint::new("Jan", 42.0),
                            liora_components::ChartPoint::new("Feb", 58.0),
                            liora_components::ChartPoint::new("Mar", 64.0),
                            liora_components::ChartPoint::new("Apr", 72.0),
                        ],
                    ),
                    liora_components::ChartSeries::new(
                        "Retail",
                        [
                            liora_components::ChartPoint::new("Jan", 28.0),
                            liora_components::ChartPoint::new("Feb", 34.0),
                            liora_components::ChartPoint::new("Mar", 39.0),
                            liora_components::ChartPoint::new("Apr", 45.0),
                        ],
                    ),
                ])
                .id("docs-bar-chart-grouped")
                .height(px(300.0))
                .y_domain(0.0, 120.0)
                .tooltip_hit_radius(px(12.0))
                .into_any_element(),
            ]),
            "BarChartNegative" => demo_row(vec![
                bar_chart_negative_example::bar_chart_negative().into_any_element(),
            ]),
            "BarChartGradient" => demo_row(vec![
                liora_components::BarChart::new([liora_components::ChartSeries::new(
                    "Revenue",
                    [
                        liora_components::ChartPoint::new("Q1", 42.0),
                        liora_components::ChartPoint::new("Q2", 58.0),
                        liora_components::ChartPoint::new("Q3", 73.0),
                        liora_components::ChartPoint::new("Q4", 96.0),
                    ],
                )])
                .id("docs-bar-chart-gradient")
                .height(px(300.0))
                .bar_radius(px(6.0))
                .bar_vertical_gradient(gpui::rgb(0x60a5fa).into(), gpui::rgb(0x2563eb).into())
                .value_fill_ranges([
                    liora_components::BarChartValueFillRange::new(
                        0.0,
                        60.0,
                        liora_components::BarChartFill::vertical_gradient(
                            gpui::rgb(0xbfdbfe).into(),
                            gpui::rgb(0x3b82f6).into(),
                        ),
                    ),
                    liora_components::BarChartValueFillRange::new(
                        60.0,
                        100.0,
                        liora_components::BarChartFill::vertical_gradient(
                            gpui::rgb(0xfef08a).into(),
                            gpui::rgb(0xf97316).into(),
                        ),
                    ),
                ])
                .into_any_element(),
            ]),
            "BarChartPerBarGradient" => demo_row(vec![
                liora_components::BarChart::new([liora_components::ChartSeries::new(
                    "Revenue",
                    [
                        liora_components::ChartPoint::new("Q1", 42.0),
                        liora_components::ChartPoint::new("Q2", 58.0),
                        liora_components::ChartPoint::new("Q3", 73.0),
                        liora_components::ChartPoint::new("Q4", 96.0),
                    ],
                )])
                .id("docs-bar-chart-per-bar-gradient")
                .height(px(300.0))
                .bar_radius(px(8.0))
                .bar_fills([
                    liora_components::BarChartFill::vertical_gradient(gpui::rgb(0xdbeafe).into(), gpui::rgb(0x2563eb).into()),
                    liora_components::BarChartFill::vertical_gradient(gpui::rgb(0xdcfce7).into(), gpui::rgb(0x16a34a).into()),
                    liora_components::BarChartFill::vertical_gradient(gpui::rgb(0xffedd5).into(), gpui::rgb(0xea580c).into()),
                    liora_components::BarChartFill::vertical_gradient(gpui::rgb(0xfce7f3).into(), gpui::rgb(0xdb2777).into()),
                ])
                .into_any_element(),
            ]),
            "BarChartStacked" => demo_row(vec![
                liora_components::BarChart::new([
                    liora_components::ChartSeries::new(
                        "Online",
                        [
                            liora_components::ChartPoint::new("Jan", 42.0),
                            liora_components::ChartPoint::new("Feb", 58.0),
                            liora_components::ChartPoint::new("Mar", 64.0),
                            liora_components::ChartPoint::new("Apr", 72.0),
                        ],
                    ),
                    liora_components::ChartSeries::new(
                        "Retail",
                        [
                            liora_components::ChartPoint::new("Jan", 28.0),
                            liora_components::ChartPoint::new("Feb", 34.0),
                            liora_components::ChartPoint::new("Mar", 39.0),
                            liora_components::ChartPoint::new("Apr", 45.0),
                        ],
                    ),
                ])
                .id("docs-bar-chart-stacked")
                .height(px(300.0))
                .tooltip_hit_radius(px(8.0))
                .stacked()
                .into_any_element(),
            ]),
            "BarChartCustom" => demo_row(vec![
                liora_components::BarChart::new([
                    liora_components::ChartSeries::new(
                        "Online",
                        [
                            liora_components::ChartPoint::new("Jan", 42.0),
                            liora_components::ChartPoint::new("Feb", 58.0),
                            liora_components::ChartPoint::new("Mar", 64.0),
                            liora_components::ChartPoint::new("Apr", 72.0),
                        ],
                    )
                    .fill_color(gpui::blue()),
                    liora_components::ChartSeries::new(
                        "Retail",
                        [
                            liora_components::ChartPoint::new("Jan", 28.0),
                            liora_components::ChartPoint::new("Feb", 34.0),
                            liora_components::ChartPoint::new("Mar", 39.0),
                            liora_components::ChartPoint::new("Apr", 45.0),
                        ],
                    )
                    .fill_color(gpui::green()),
                ])
                .id("docs-bar-chart-custom")
                .height(px(340.0))
                .y_domain(0.0, 120.0)
                .bar_gap_ratio(0.32)
                .value_label_content(liora_components::ChartValueLabelContent::ValueAndPercentage)
                .percentage_decimals(1)
                .into_any_element(),
            ]),
            "BarChartStandalone" => demo_row(vec![
                liora_components::BarChart::new([liora_components::ChartSeries::new(
                    "Active",
                    [
                        liora_components::ChartPoint::new("Mon", 18.0),
                        liora_components::ChartPoint::new("Tue", 42.0),
                        liora_components::ChartPoint::new("Wed", 33.0),
                        liora_components::ChartPoint::new("Thu", 76.0),
                        liora_components::ChartPoint::new("Fri", 61.0),
                    ],
                )])
                .id("docs-bar-chart-standalone")
                .standalone()
                .bar_width(px(8.0))
                .bar_gap(px(7.0))
                .bar_radius(px(5.0))
                .value_color_ranges([
                    liora_components::BarChartValueColorRange::new(0.0, 35.0, gpui::rgb(0x86efac).into()),
                    liora_components::BarChartValueColorRange::new(35.0, 70.0, gpui::rgb(0x22c55e).into()),
                    liora_components::BarChartValueColorRange::new(70.0, 100.0, gpui::rgb(0x16a34a).into()),
                ])
                .into_any_element(),
            ]),
            "BarChartStandaloneStyles" => demo_row(vec![
                liora_components::Space::new()
                    .wrap()
                    .gap_lg()
                    .child(
                        liora_components::BarChart::new([liora_components::ChartSeries::new(
                            "Active",
                            [
                                liora_components::ChartPoint::new("Mon", 18.0),
                                liora_components::ChartPoint::new("Tue", 42.0),
                                liora_components::ChartPoint::new("Wed", 33.0),
                                liora_components::ChartPoint::new("Thu", 76.0),
                                liora_components::ChartPoint::new("Fri", 61.0),
                                liora_components::ChartPoint::new("Sat", 88.0),
                                liora_components::ChartPoint::new("Sun", 54.0),
                            ],
                        )])
                        .id("docs-bar-chart-standalone-compact")
                        .standalone()
                        .bar_width(px(8.0))
                        .bar_gap(px(4.0))
                        .bar_radius(px(5.0))
                        .value_color_ranges([
                            liora_components::BarChartValueColorRange::new(0.0, 35.0, gpui::rgb(0x86efac).into()),
                            liora_components::BarChartValueColorRange::new(35.0, 70.0, gpui::rgb(0x22c55e).into()),
                            liora_components::BarChartValueColorRange::new(70.0, 100.0, gpui::rgb(0x16a34a).into()),
                        ]),
                    )
                    .child(
                        liora_components::BarChart::new([liora_components::ChartSeries::new(
                            "Active",
                            [
                                liora_components::ChartPoint::new("Mon", 18.0),
                                liora_components::ChartPoint::new("Tue", 42.0),
                                liora_components::ChartPoint::new("Wed", 33.0),
                                liora_components::ChartPoint::new("Thu", 76.0),
                                liora_components::ChartPoint::new("Fri", 61.0),
                                liora_components::ChartPoint::new("Sat", 88.0),
                                liora_components::ChartPoint::new("Sun", 54.0),
                            ],
                        )])
                        .id("docs-bar-chart-standalone-gradient")
                        .standalone()
                        .bar_width(px(10.0))
                        .bar_gap(px(5.0))
                        .bar_radius(px(8.0))
                        .bar_fills([
                            liora_components::BarChartFill::vertical_gradient(gpui::rgb(0xc4b5fd).into(), gpui::rgb(0x7c3aed).into()),
                            liora_components::BarChartFill::vertical_gradient(gpui::rgb(0xbae6fd).into(), gpui::rgb(0x0284c7).into()),
                            liora_components::BarChartFill::vertical_gradient(gpui::rgb(0xfde68a).into(), gpui::rgb(0xd97706).into()),
                        ]),
                    )
                    .child(
                        liora_components::BarChart::new([liora_components::ChartSeries::new(
                            "Active",
                            [
                                liora_components::ChartPoint::new("Mon", 18.0),
                                liora_components::ChartPoint::new("Tue", 42.0),
                                liora_components::ChartPoint::new("Wed", 33.0),
                                liora_components::ChartPoint::new("Thu", 76.0),
                                liora_components::ChartPoint::new("Fri", 61.0),
                                liora_components::ChartPoint::new("Sat", 88.0),
                                liora_components::ChartPoint::new("Sun", 54.0),
                            ],
                        )])
                        .id("docs-bar-chart-standalone-wide")
                        .standalone()
                        .height(px(96.0))
                        .bar_width(px(14.0))
                        .bar_gap(px(8.0))
                        .bar_radius(px(3.0))
                        .bar_vertical_gradient(gpui::rgb(0xfda4af).into(), gpui::rgb(0xe11d48).into()),
                    )
                    .into_any_element(),
            ]),
            "TagFlow" => demo_row(vec![
                liora_components::TagFlow::new([
                    liora_components::Tag::new("Design").round(true),
                    liora_components::Tag::new("GPUI").success().round(true),
                    liora_components::Tag::new("Animation").warning().round(true),
                    liora_components::Tag::new("Native Rust").danger().round(true),
                    liora_components::Tag::new("Charts").round(true),
                    liora_components::Tag::new("Docs").success().round(true),
                    liora_components::Tag::new("Installer").warning().round(true),
                    liora_components::Tag::new("Tray").round(true),
                ])
                .gap(px(10.0))
                .max_rows(2)
                .estimated_items_per_row(3)
                .overflow_indicator("更多")
                .into_any_element(),
            ]),
            "SignalMeterMobile" => demo_row(vec![
                liora_components::SignalMeter::new(3).height(px(36.0)).into_any_element(),
            ]),
            "SignalMeterWifi" => demo_row(vec![
                liora_components::SignalMeter::new(2)
                    .wifi()
                    .active_color(gpui::rgb(0x3b82f6).into())
                    .inactive_color(gpui::rgb(0xdbeafe).into())
                    .bar_width(px(8.0))
                    .gap(px(5.0))
                    .height(px(44.0))
                    .into_any_element(),
            ]),
            "SignalMeterLevels" => demo_row(vec![
                liora_components::SignalMeter::new(5)
                    .total_signals(6)
                    .level_colors([
                        gpui::rgb(0xef4444).into(),
                        gpui::rgb(0xf97316).into(),
                        gpui::rgb(0xf59e0b).into(),
                        gpui::rgb(0x84cc16).into(),
                        gpui::rgb(0x22c55e).into(),
                        gpui::rgb(0x16a34a).into(),
                    ])
                    .height(px(44.0))
                    .bar_width(px(7.0))
                    .gap(px(5.0))
                    .into_any_element(),
            ]),
            "SignalMeterThresholdColors" => demo_row(vec![
                liora_components::SignalMeter::new(2)
                    .total_signals(5)
                    .threshold_colors([
                        liora_components::SignalLevelColor::new(2, gpui::rgb(0xef4444).into()),
                        liora_components::SignalLevelColor::new(3, gpui::rgb(0xeab308).into()),
                        liora_components::SignalLevelColor::new(4, gpui::rgb(0xf97316).into()),
                        liora_components::SignalLevelColor::new(5, gpui::rgb(0x22c55e).into()),
                    ])
                    .inactive_color(gpui::rgb(0xf1f5f9).into())
                    .height(px(42.0))
                    .bar_width(px(7.0))
                    .gap(px(5.0))
                    .into_any_element(),
                liora_components::SignalMeter::new(4)
                    .total_signals(5)
                    .threshold_colors([
                        liora_components::SignalLevelColor::new(2, gpui::rgb(0xef4444).into()),
                        liora_components::SignalLevelColor::new(3, gpui::rgb(0xeab308).into()),
                        liora_components::SignalLevelColor::new(4, gpui::rgb(0xf97316).into()),
                        liora_components::SignalLevelColor::new(5, gpui::rgb(0x22c55e).into()),
                    ])
                    .inactive_color(gpui::rgb(0xf1f5f9).into())
                    .height(px(42.0))
                    .bar_width(px(7.0))
                    .gap(px(5.0))
                    .into_any_element(),
            ]),
            "HeatBarEvents" => demo_row(vec![
                liora_components::HeatBar::new((0..48).map(|index| {
                    let value = ((index * 7 + 3) % 11) as f64;
                    liora_components::HeatBarItem::new(format!("t{index}"), value, gpui::rgb(0x93c5fd).into())
                }))
                .legends([
                    liora_components::HeatBarLegend::new("错误", 3, gpui::rgb(0xef4444).into()),
                    liora_components::HeatBarLegend::new("警告", 24, gpui::rgb(0xf59e0b).into()),
                ])
                .color_ranges([
                    liora_components::HeatBarColorRange::new(0.0, 3.0, gpui::rgb(0x93c5fd).into()),
                    liora_components::HeatBarColorRange::new(3.0, 7.0, gpui::rgb(0xf59e0b).into()),
                    liora_components::HeatBarColorRange::above(7.0, gpui::rgb(0xef4444).into()),
                ])
                .max_value(10.0)
                .x_labels(["00:00", "06:00", "12:00", "18:00", "24:00"])
                .into_any_element(),
            ]),
            "SegmentRatioBarBottom" => demo_row(vec![
                liora_components::SegmentRatioBar::new([
                    liora_components::SegmentRatioItem::new("Direct", 42.0, gpui::rgb(0x3b82f6).into()),
                    liora_components::SegmentRatioItem::new("Proxy", 51.0, gpui::rgb(0x22c55e).into()),
                    liora_components::SegmentRatioItem::new("Reject", 7.0, gpui::rgb(0xef4444).into()),
                ])
                .height(px(14.0))
                .radius(px(8.0))
                .segment_radius(px(3.0))
                .legend_inset_x(px(8.0))
                .percentage_decimals(0)
                .split_legend(true)
                .into_any_element(),
            ]),
            "SegmentRatioBarTop" => demo_row(vec![
                liora_components::SegmentRatioBar::new([
                    liora_components::SegmentRatioItem::new("Direct", 42.0, gpui::rgb(0x3b82f6).into()),
                    liora_components::SegmentRatioItem::new("Proxy", 51.0, gpui::rgb(0x22c55e).into()),
                    liora_components::SegmentRatioItem::new("Reject", 7.0, gpui::rgb(0xef4444).into()),
                ])
                .legend_position(liora_components::SegmentLegendPosition::Top)
                .height(px(16.0))
                .radius(px(8.0))
                .rounded_segments(px(4.0))
                .legend_inset_x(px(10.0))
                .percentage_decimals(1)
                .into_any_element(),
            ]),
            "SegmentRatioBarBoth" => demo_row(vec![
                liora_components::SegmentRatioBar::new([
                    liora_components::SegmentRatioItem::new("Direct", 42.0, gpui::rgb(0x3b82f6).into()),
                    liora_components::SegmentRatioItem::new("Proxy", 51.0, gpui::rgb(0x22c55e).into()),
                    liora_components::SegmentRatioItem::new("Reject", 7.0, gpui::rgb(0xef4444).into()),
                ])
                .legend_both()
                .height(px(14.0))
                .radius(px(7.0))
                .segment_radius(px(3.0))
                .legend_text_inset(px(8.0))
                .percentage_decimals(1)
                .into_any_element(),
            ]),
            "SegmentRatioBarHidden" => demo_row(vec![
                liora_components::SegmentRatioBar::new([
                    liora_components::SegmentRatioItem::new("Direct", 42.0, gpui::rgb(0x3b82f6).into()),
                    liora_components::SegmentRatioItem::new("Proxy", 51.0, gpui::rgb(0x22c55e).into()),
                    liora_components::SegmentRatioItem::new("Reject", 7.0, gpui::rgb(0xef4444).into()),
                ])
                .hide_legend()
                .height(px(18.0))
                .radius(px(9.0))
                .segment_radius(px(4.0))
                .into_any_element(),
            ]),
            "SegmentRatioBarPattern" => demo_row(vec![
                liora_components::SegmentRatioBar::new([
                    liora_components::SegmentRatioItem::new("Direct", 42.0, gpui::rgb(0x3b82f6).into())
                        .label_pattern("{label}")
                        .value_pattern("{value} req / {percent}"),
                    liora_components::SegmentRatioItem::new("Proxy", 51.0, gpui::rgb(0x22c55e).into())
                        .value_pattern("{percent}"),
                    liora_components::SegmentRatioItem::new("Reject", 7.0, gpui::rgb(0xef4444).into())
                        .value_pattern("{value}"),
                ])
                .legend_both()
                .radius(px(7.0))
                .segment_radius(px(3.0))
                .legend_text_inset(px(10.0))
                .percentage_decimals(1)
                .into_any_element(),
            ]),
            "SegmentRatioBarCompact" => demo_row(vec![
                liora_components::SegmentRatioBar::new([
                    liora_components::SegmentRatioItem::new("API", 18.0, gpui::rgb(0x8b5cf6).into()),
                    liora_components::SegmentRatioItem::new("Web", 33.0, gpui::rgb(0x06b6d4).into()),
                    liora_components::SegmentRatioItem::new("Jobs", 29.0, gpui::rgb(0xf59e0b).into()),
                    liora_components::SegmentRatioItem::new("Other", 20.0, gpui::rgb(0x64748b).into()),
                ])
                .height(px(8.0))
                .radius(px(4.0))
                .rounded_segments(px(2.0))
                .legend_inset_x(px(14.0))
                .percentage_decimals(2)
                .into_any_element(),
            ]),
            "LabelBasic" => demo_row(vec![
                liora_components::Label::new("Build passed").icon(IconName::CircleCheck).gap(px(8.0)).size(px(14.0)).color(gpui::green()).into_any_element(),
            ]),
            "OperationBasic" => demo_row(vec![
                liora_components::Operation::new(
                    liora_components::Label::new("执行操作").icon(IconName::Play),
                    liora_components::Button::new("Run").small(),
                )
                .description("左侧可带说明文本，右侧操作区域保持末端对齐。")
                .status("手动")
                .into_any_element(),
            ]),
            "SparklineBasic" => demo_row(vec![
                liora_components::Sparkline::new([12.0, 15.0, 14.0, 18.0, 21.0, 19.0, 24.0, 28.0])
                    .id("docs-sparkline-basic")
                    .width(px(220.0))
                    .height(px(64.0))
                    .color(gpui::rgb(0x2563eb).into())
                    .stroke_width(px(2.4))
                    .into_any_element(),
            ]),
            "SparklineTiny" => demo_row(vec![sparkline_tiny_example::sparkline_tiny().into_any_element()]),
            "SparklineCards" => demo_row(vec![
                liora_components::Card::new(
                    Space::new()
                        .vertical()
                        .gap_sm()
                        .child(Text::new("Revenue").size(px(12.0)).text_color(gpui::rgb(0x64748b).into()))
                        .child(Text::new("$42.8k").size(px(24.0)).bold())
                        .child(
                            liora_components::Sparkline::new([12.0, 15.0, 14.0, 18.0, 21.0, 19.0, 24.0, 28.0])
                                .id("docs-sparkline-card")
                                .height(px(64.0))
                                .area_fill(true),
                        ),
                )
                .width(px(240.0))
                .into_any_element(),
            ]),
            "SparklineArea" => demo_row(vec![
                liora_components::Sparkline::new([-4.0, -1.0, 3.0, 7.0, 5.0, -2.0, 4.0, 10.0, 8.0])
                    .id("docs-sparkline-area")
                    .width(px(280.0))
                    .height(px(96.0))
                    .area_fill(true)
                    .show_baseline(true)
                    .trend_colors(gpui::rgb(0x14b8a6).into(), gpui::rgb(0xf43f5e).into())
                    .fill_color(gpui::Hsla::from(gpui::rgb(0x14b8a6)).opacity(0.18))
                    .y_domain(-8.0, 12.0)
                    .into_any_element(),
            ]),
            "SparklineStyles" => demo_row(vec![
                liora_components::Sparkline::new([12.0, 15.0, 14.0, 18.0, 21.0, 19.0, 24.0, 28.0])
                    .id("docs-sparkline-style-dashed")
                    .width(px(220.0))
                    .height(px(56.0))
                    .color(gpui::rgb(0x2563eb).into())
                    .line_style(liora_components::ChartLineStyle::Dashed)
                    .smooth(false)
                    .show_last_point(false)
                    .into_any_element(),
                liora_components::Sparkline::new([28.0, 24.0, 25.0, 22.0, 18.0, 17.0, 15.0, 12.0])
                    .id("docs-sparkline-style-dotted")
                    .width(px(220.0))
                    .height(px(56.0))
                    .color(gpui::rgb(0xdc2626).into())
                    .dotted()
                    .show_last_point(false)
                    .into_any_element(),
            ]),
            "SparklineDownsample" => demo_row(vec![
                liora_components::Sparkline::new((0..1_200).map(|index| {
                    let wave = ((index as f64) / 18.0).sin() * 8.0;
                    let spike = if index % 180 == 0 { 16.0 } else { 0.0 };
                    40.0 + wave + spike
                }))
                .id("docs-sparkline-downsample")
                .width(px(280.0))
                .height(px(72.0))
                .color(gpui::rgb(0x7c3aed).into())
                .area_fill(true)
                .max_render_points(96)
                .into_any_element(),
            ]),
            "PieChart" => demo_row(vec![
                liora_components::PieChart::new([
                    liora_components::ChartSeries::new("Desktop", [liora_components::ChartPoint::new("Desktop", 62.0)]),
                    liora_components::ChartSeries::new("Mobile", [liora_components::ChartPoint::new("Mobile", 24.0)]),
                    liora_components::ChartSeries::new("Tablet", [liora_components::ChartPoint::new("Tablet", 9.0)]),
                    liora_components::ChartSeries::new("Other", [liora_components::ChartPoint::new("Other", 5.0)]),
                ])
                .id("docs-pie-chart")
                .height(px(340.0))
                .percentage_decimals(1)
                .outside_label_threshold_degrees(30)
                .value_label_placement(liora_components::ChartValueLabelPlacement::OutsideAligned)
                .tooltip_hit_radius(px(10.0))
                .into_any_element(),
            ]),
            "PieChartCustom" => demo_row(vec![
                pie_chart_custom_example::pie_chart_custom()
                .id("docs-pie-chart-custom")
                .into_any_element(),
            ]),
            "RingChart" => demo_row(vec![
                liora_components::RingChart::new([
                    liora_components::ChartSeries::new("Desktop", [liora_components::ChartPoint::new("Desktop", 62.0)]),
                    liora_components::ChartSeries::new("Mobile", [liora_components::ChartPoint::new("Mobile", 24.0)]),
                    liora_components::ChartSeries::new("Tablet", [liora_components::ChartPoint::new("Tablet", 9.0)]),
                    liora_components::ChartSeries::new("Other", [liora_components::ChartPoint::new("Other", 5.0)]),
                ])
                .id("docs-ring-chart")
                .height(px(340.0))
                .inner_ratio(0.5)
                .percentage_decimals(1)
                .outside_label_threshold_degrees(30)
                .value_label_placement(liora_components::ChartValueLabelPlacement::OutsideAligned)
                .tooltip_hit_radius(px(10.0))
                .into_any_element(),
            ]),
            "RingChartCustom" => demo_row(vec![
                ring_chart_custom_example::ring_chart_custom()
                .id("docs-ring-chart-custom")
                .into_any_element(),
            ]),
            "RingChartExternal" => demo_row(vec![
                ring_chart_external_example::ring_chart_external()
                .id("docs-ring-chart-external-vertical")
                .into_any_element(),
                ring_chart_external_example::ring_chart_external_horizontal()
                .id("docs-ring-chart-external-horizontal")
                .into_any_element(),
            ]),

            "LineChartBasic" => demo_row(vec![
                liora_components::LineChart::new([liora_components::ChartSeries::new(
                    "CPU Usage",
                    [
                        liora_components::ChartPoint::new("10:00", 24.0),
                        liora_components::ChartPoint::new("10:05", 36.0),
                        liora_components::ChartPoint::new("10:10", 32.0),
                        liora_components::ChartPoint::new("10:15", 52.0),
                        liora_components::ChartPoint::new("10:20", 46.0),
                        liora_components::ChartPoint::new("10:25", 64.0),
                    ],
                )])
                .id("docs-line-chart-basic")
                .height(px(260.0))
                .tooltip_hit_radius(px(16.0))
                .into_any_element(),
            ]),
            "LineChartMulti" => demo_row(vec![
                liora_components::LineChart::new([
                    liora_components::ChartSeries::new(
                        "CPU",
                        [
                            liora_components::ChartPoint::new("Mon", 25.0),
                            liora_components::ChartPoint::new("Tue", 38.0),
                            liora_components::ChartPoint::new("Wed", 42.0),
                            liora_components::ChartPoint::new("Thu", 58.0),
                            liora_components::ChartPoint::new("Fri", 49.0),
                            liora_components::ChartPoint::new("Sat", 72.0),
                            liora_components::ChartPoint::new("Sun", 61.0),
                        ],
                    ),
                    liora_components::ChartSeries::new(
                        "Memory",
                        [
                            liora_components::ChartPoint::new("Mon", 48.0),
                            liora_components::ChartPoint::new("Tue", 52.0),
                            liora_components::ChartPoint::new("Wed", 57.0),
                            liora_components::ChartPoint::new("Thu", 63.0),
                            liora_components::ChartPoint::new("Fri", 66.0),
                            liora_components::ChartPoint::new("Sat", 69.0),
                            liora_components::ChartPoint::new("Sun", 74.0),
                        ],
                    ),
                ])
                .id("docs-line-chart-multi")
                .height(px(300.0))
                .y_domain(0.0, 100.0)
                .into_any_element(),
            ]),
            "LineChartCustom" => demo_row(vec![
                liora_components::LineChart::new([
                    liora_components::ChartSeries::new(
                        "CPU",
                        [
                            liora_components::ChartPoint::new("Mon", 25.0),
                            liora_components::ChartPoint::new("Tue", 38.0),
                            liora_components::ChartPoint::new("Wed", 42.0),
                            liora_components::ChartPoint::new("Thu", 58.0),
                            liora_components::ChartPoint::new("Fri", 49.0),
                        ],
                    )
                    .stroke_color(gpui::blue())
                    .fill_color(gpui::blue().opacity(0.22))
                    .stroke_width(px(3.2))
                    .smooth(true),
                    liora_components::ChartSeries::new(
                        "Memory",
                        [
                            liora_components::ChartPoint::new("Mon", 48.0),
                            liora_components::ChartPoint::new("Tue", 52.0),
                            liora_components::ChartPoint::new("Wed", 57.0),
                            liora_components::ChartPoint::new("Thu", 63.0),
                            liora_components::ChartPoint::new("Fri", 66.0),
                        ],
                    )
                    .stroke_color(gpui::green())
                    .fill_color(gpui::green().opacity(0.18))
                    .stroke_width(px(2.4))
                    .smooth(false),
                ])
                .id("docs-line-chart-custom")
                .height(px(380.0))
                .y_domain(0.0, 100.0)
                .area_fill(true)
                .value_label_content(liora_components::ChartValueLabelContent::Percentage)
                .percentage_decimals(1)
                .into_any_element(),
            ]),
            "LineChartLineStyles" => demo_row(vec![
                liora_components::LineChart::new([
                    liora_components::ChartSeries::new(
                        "Solid Smooth",
                        [
                            liora_components::ChartPoint::new("Mon", 32.0),
                            liora_components::ChartPoint::new("Tue", 44.0),
                            liora_components::ChartPoint::new("Wed", 38.0),
                            liora_components::ChartPoint::new("Thu", 70.0),
                        ],
                    )
                    .stroke_color(gpui::blue())
                    .stroke_width(px(3.2))
                    .line_style(liora_components::ChartLineStyle::Solid)
                    .smooth(true),
                    liora_components::ChartSeries::new(
                        "Dashed",
                        [
                            liora_components::ChartPoint::new("Mon", 22.0),
                            liora_components::ChartPoint::new("Tue", 35.0),
                            liora_components::ChartPoint::new("Wed", 52.0),
                            liora_components::ChartPoint::new("Thu", 58.0),
                        ],
                    )
                    .stroke_color(gpui::green())
                    .stroke_width(px(2.6))
                    .dashed()
                    .smooth(false),
                    liora_components::ChartSeries::new(
                        "Dotted",
                        [
                            liora_components::ChartPoint::new("Mon", 60.0),
                            liora_components::ChartPoint::new("Tue", 54.0),
                            liora_components::ChartPoint::new("Wed", 49.0),
                            liora_components::ChartPoint::new("Thu", 45.0),
                        ],
                    )
                    .stroke_color(gpui::red())
                    .stroke_width(px(2.8))
                    .dotted()
                    .smooth(true),
                ])
                .id("docs-line-chart-line-styles")
                .height(px(320.0))
                .y_domain(0.0, 100.0)
                .area_fill(false)
                .point_markers(false)
                .show_tooltip(false)
                .into_any_element(),
            ]),
            "LineChartEmpty" => demo_row(vec![
                liora_components::LineChart::new(Vec::<liora_components::ChartSeries>::new())
                    .id("docs-line-chart-empty")
                    .height(px(220.0))
                    .into_any_element(),
            ]),
            "LineChartDownsample" => demo_row(vec![
                liora_components::LineChart::new([liora_components::ChartSeries::new(
                    "Latency",
                    (0..2_000).map(|index| {
                        let wave = ((index as f64) / 24.0).sin() * 18.0;
                        let spike = if index % 240 == 0 { 32.0 } else { 0.0 };
                        liora_components::ChartPoint::new(format!("T{index}"), 48.0 + wave + spike)
                    }),
                )])
                .id("docs-line-chart-downsample")
                .height(px(320.0))
                .y_domain(0.0, 100.0)
                .point_markers(false)
                .area_fill(true)
                .max_render_points(180)
                .into_any_element(),
            ]),
            "CardBasic" => card_basic_example::basic_cards().into_any_element(),
            "CardFooter" => card_footer_example::card_with_footer().into_any_element(),
            "CardLayout" => card_layout_example::card_layout().into_any_element(),
            "EmptyBasic" => Card::new(liora_components::Empty::new())
                .width_md()
                .into_any_element(),
            "EmptyDescription" => Card::new(
                liora_components::Empty::new().description("自定义描述文字"),
            )
            .width_md()
            .into_any_element(),
            "EmptyImage" => Card::new(
                liora_components::Empty::new()
                    .image(liora_icons::Icon::new(IconName::Search))
                    .description("没有找到相关内容"),
            )
            .width_md()
            .into_any_element(),
            "EmptyExtra" => Card::new(liora_components::Empty::new().extra(|_, _| {
                Button::new("去添加").primary().into_any_element()
            }))
            .width_md()
            .into_any_element(),
            "StepsBasic" => liora_components::Steps::new()
                .active(1)
                .step(liora_components::StepItem::new("步骤 1"))
                .step(liora_components::StepItem::new("步骤 2"))
                .step(liora_components::StepItem::new("步骤 3"))
                .into_any_element(),
            "StepsDescription" => liora_components::Steps::new()
                .active(1)
                .step(
                    liora_components::StepItem::new("步骤 1")
                        .description("这是一段描述性文字")
                        .icon(IconName::User),
                )
                .step(
                    liora_components::StepItem::new("步骤 2")
                        .description("这是一段描述性文字")
                        .icon(IconName::Settings),
                )
                .step(
                    liora_components::StepItem::new("步骤 3")
                        .description("这是一段描述性文字")
                        .icon(IconName::Check),
                )
                .into_any_element(),
            "StepsStatus" => liora_components::Steps::new()
                .active(1)
                .step(
                    liora_components::StepItem::new("已完成")
                        .status(liora_components::StepStatus::Finish),
                )
                .step(
                    liora_components::StepItem::new("发生错误")
                        .status(liora_components::StepStatus::Error),
                )
                .step(liora_components::StepItem::new("等待中"))
                .into_any_element(),
            "StepsVertical" => liora_components::Steps::new()
                .active(1)
                .direction(liora_components::StepsDirection::Vertical)
                .step(
                    liora_components::StepItem::new("步骤 1")
                        .description("这是一段很长很长很长的描述性文字"),
                )
                .step(liora_components::StepItem::new("步骤 2"))
                .step(liora_components::StepItem::new("步骤 3"))
                .into_any_element(),
            "ListUnordered" => docs_list_unordered().into_any_element(),
            "ListCustomUnordered" => docs_list_custom_unordered().into_any_element(),
            "ListOrdered" => docs_list_ordered().into_any_element(),
            "ListCustomOrdered" => docs_list_custom_ordered().into_any_element(),
            "TimelineBasic" => Card::new(
                liora_components::Timeline::new()
                    .item(
                        liora_components::TimelineItem::new()
                            .timestamp("2026-05-01")
                            .content("创建成功"),
                    )
                    .item(
                        liora_components::TimelineItem::new()
                            .timestamp("2026-05-02")
                            .content("通过审核"),
                    )
                    .item(
                        liora_components::TimelineItem::new()
                            .timestamp("2026-05-03")
                            .content("项目发布"),
                    ),
            )
            .into_any_element(),
            "TimelineCustom" => Card::new(
                liora_components::Timeline::new()
                    .item(
                        liora_components::TimelineItem::new()
                            .timestamp("2026-05-01")
                            .content("成功状态")
                            .success(),
                    )
                    .item(
                        liora_components::TimelineItem::new()
                            .timestamp("2026-05-02")
                            .content("警告状态")
                            .warning()
                            .hollow(true),
                    )
                    .item(
                        liora_components::TimelineItem::new()
                            .timestamp("2026-05-03")
                            .content("错误状态")
                            .danger()
                            .icon(IconName::CircleX),
                    )
                    .item(
                        liora_components::TimelineItem::new()
                            .timestamp("2026-05-04")
                            .content("自定义图标")
                            .primary()
                            .icon(IconName::Star),
                    ),
            )
            .into_any_element(),
            "TimelinePlacement" => Card::new(
                liora_components::Timeline::new()
                    .item(
                        liora_components::TimelineItem::new()
                            .timestamp("2026-05-01")
                            .content("时间戳在顶部")
                            .placement(liora_components::TimelinePlacement::Top),
                    )
                    .item(
                        liora_components::TimelineItem::new()
                            .timestamp("2026-05-02")
                            .content("时间戳在底部")
                            .placement(liora_components::TimelinePlacement::Bottom),
                    ),
            )
            .into_any_element(),
            "TimelineReverse" => Card::new(
                liora_components::Timeline::new()
                    .mode(liora_components::TimelineMode::Alternate)
                    .reverse(true)
                    .item(
                        liora_components::TimelineItem::new()
                            .timestamp("2026-05-01")
                            .content("事件 1"),
                    )
                    .item(
                        liora_components::TimelineItem::new()
                            .timestamp("2026-05-02")
                            .content("事件 2"),
                    )
                    .item(
                        liora_components::TimelineItem::new()
                            .timestamp("2026-05-03")
                            .content("事件 3"),
                    ),
            )
            .into_any_element(),
            "BreadcrumbBasic" => breadcrumb_basic_example::basic_breadcrumb().into_any_element(),
            "BreadcrumbIcon" => breadcrumb_icon_example::icon_breadcrumb().into_any_element(),
            "BreadcrumbSeparator" => {
                breadcrumb_separator_example::text_separator_breadcrumb().into_any_element()
            }
            "BreadcrumbSeparatorIcon" => {
                breadcrumb_separator_icon_example::icon_separator_breadcrumb().into_any_element()
            }
            "BreadcrumbClickable" => {
                breadcrumb_clickable_example::clickable_breadcrumb().into_any_element()
            }
            "PageHeaderBasic" => liora_components::PageHeader::new("详情页面")
                .on_back(|_, _| toast_info!("Back Clicked"))
                .into_any_element(),
            "PageHeaderExtra" => liora_components::PageHeader::new("详情页面")
                .sub_title("子标题")
                .on_back(|_, _| toast_info!("Back Clicked"))
                .extra(|_, _| {
                    Space::new()
                        .gap_sm()
                        .child(Button::new("编辑"))
                        .child(Button::new("主要操作").primary())
                        .into_any_element()
                })
                .into_any_element(),
            "PageHeaderFull" => Card::new(
                liora_components::PageHeader::new("详情页面")
                    .sub_title("子标题")
                    .on_back(|_, _| toast_info!("Back Clicked"))
                    .extra(|_, _| {
                        Space::new()
                            .gap_sm()
                            .child(Button::new("刷新"))
                            .child(Button::new("提交").primary())
                            .into_any_element()
                    })
                    .content(|_, _| {
                        liora_components::Row::new()
                            .child(
                                Space::new()
                                    .vertical()
                                    .gap_xs()
                                    .child(Text::new("创建人"))
                                    .child(Text::new("张三").bold()),
                            )
                            .child(
                                Space::new()
                                    .vertical()
                                    .gap_xs()
                                    .child(Text::new("创建时间"))
                                    .child(Text::new("2026-05-06").bold()),
                            )
                            .into_any_element()
                    })
                    .footer(|_, _| Text::new("页脚内容区域").into_any_element()),
            )
            .no_shadow()
            .into_any_element(),
            "SegmentedBasic" => self
                .segmenteds
                .first()
                .cloned()
                .map(Entity::into_any_element)
                .unwrap_or_else(|| Paragraph::with_text("Missing Segmented demo").into_any_element()),
            "SegmentedDisabled" => self
                .segmenteds
                .first()
                .cloned()
                .map(Entity::into_any_element)
                .unwrap_or_else(|| Paragraph::with_text("Missing Segmented demo").into_any_element()),
            "SegmentedBlock" => self
                .segmenteds
                .first()
                .cloned()
                .map(Entity::into_any_element)
                .unwrap_or_else(|| Paragraph::with_text("Missing Segmented demo").into_any_element()),
            "TooltipBasic" => tooltip_basic_example::basic_tooltips().into_any_element(),
            "TooltipMore" => demo_row(vec![
                liora_components::Tooltip::new(Button::new("Top Start"))
                    .content("Top Start")
                    .placement(liora_core::Placement::TopStart)
                    .into_any_element(),
                liora_components::Tooltip::new(Button::new("Top End"))
                    .content("Top End")
                    .placement(liora_core::Placement::TopEnd)
                    .into_any_element(),
                liora_components::Tooltip::new(Button::new("Bottom Start"))
                    .content("Bottom Start")
                    .placement(liora_core::Placement::BottomStart)
                    .into_any_element(),
                liora_components::Tooltip::new(Button::new("Bottom End"))
                    .content("Bottom End")
                    .placement(liora_core::Placement::BottomEnd)
                    .into_any_element(),
            ]),
            "PaginationBasic" | "PaginationBackground" | "PaginationAdvanced" => self
                .paginations
                .first()
                .cloned()
                .map(|pagination| Card::new(pagination).into_any_element())
                .unwrap_or_else(|| Paragraph::with_text("Missing Pagination demo").into_any_element()),
            "TabsBasic" | "TabsStretch" | "TabsCard" | "TabsBorderCard" | "TabsEditable" => self
                .tabs
                .first()
                .cloned()
                .map(Entity::into_any_element)
                .unwrap_or_else(|| Paragraph::with_text("Missing Tabs demo").into_any_element()),
            "TabsPosition" => demo_row(
                self.tabs
                    .iter()
                    .cloned()
                    .map(Entity::into_any_element)
                    .collect(),
            ),
            "LayoutDivider" => layout_divider_demo(),
            "LayoutSpace" => layout_space_demo(),
            "LayoutGrid" => layout_grid_demo(_cx),
            "ContainerSpace" => container_space_demo(),
            "ContainerDivider" => container_divider_demo(),
            "ContainerLayout" => container_layout_demo(),
            "ShellBasic" | "ShellFullProduct" => self.docs_shell_full_product_demo(_cx),
            "ShellContentFirst" => self.docs_shell_content_first_demo(_cx),
            "ShellMinimal" => docs_shell_minimal_demo(&_cx.global::<Config>().theme),
            "SidebarBasic" | "SidebarBrand" => self.docs_sidebar_brand_demo(_cx),
            "SidebarScrollable" => self.docs_sidebar_scrollable_demo(_cx),
            "SidebarInspector" => self.docs_sidebar_inspector_demo(_cx),
            "SidebarIconRail" => self.docs_sidebar_icon_rail_demo(_cx),
            "SidebarCustomSlots" => docs_sidebar_custom_slots_demo(&_cx.global::<Config>().theme),
            "Accordion" | "AccordionBasic" => self
                .accordions
                .first()
                .cloned()
                .map(|accordion| Card::new(accordion).no_shadow().into_any_element())
                .unwrap_or_else(|| Paragraph::with_text("Missing Accordion demo").into_any_element()),
            "AccordionMultiple" => self
                .accordions
                .first()
                .cloned()
                .map(|accordion| Card::new(accordion).no_shadow().into_any_element())
                .unwrap_or_else(|| Paragraph::with_text("Missing Accordion demo").into_any_element()),
            "AccordionStates" => self
                .accordions
                .first()
                .cloned()
                .map(|accordion| Card::new(accordion).no_shadow().into_any_element())
                .unwrap_or_else(|| Paragraph::with_text("Missing Accordion demo").into_any_element()),
            "TitleBarBasic" | "TitleBarControls" | "TitleBarControlsRight" => {
                docs_titlebar_controls_right_demo(&_cx.global::<Config>().theme)
            }
            "TitleBarControlsLeft" => docs_titlebar_controls_left_demo(&_cx.global::<Config>().theme),
            "TitleBarCommandCenter" => docs_titlebar_command_demo(&_cx.global::<Config>().theme),
            "TitleBarBorderless" => docs_titlebar_borderless_demo(&_cx.global::<Config>().theme),
            "SplitterBasic" => liora_components::Splitter::new()
                .height_md()
                .bordered()
                .left(Card::new(Text::new("Left panel")).no_shadow())
                .right(Card::new(Text::new("Right panel")).no_shadow())
                .into_any_element(),
            "ScrollbarBasic" | "ScrollbarCards" | "ScrollbarArticle" | "ScrollbarCompact" => {
                let index = match self.component.as_ref() {
                    "ScrollbarCards" => 1,
                    "ScrollbarArticle" => 2,
                    "ScrollbarCompact" => 3,
                    _ => 0,
                };
                self.scrollbars
                    .get(index)
                    .cloned()
                    .or_else(|| self.scrollbars.first().cloned())
                    .map(Entity::into_any_element)
                    .unwrap_or_else(|| Paragraph::with_text("Missing Scrollbar demo").into_any_element())
            }
            "DescriptionsBasic" => descriptions_basic_demo(),
            "DescriptionsBorder" => descriptions_border_demo(),
            "DescriptionsVertical" => descriptions_vertical_demo(),
            "TableSortable" => self.sortable_table_demo(_cx),
            "TableBasic" => table_basic_demo(),
            "TableStripeBorder" => table_basic_table().stripe(true).border(true).into_any_element(),
            "TableFixedHeader" => table_fixed_header_demo(),
            "TableLoading" => table_basic_table().loading(true).into_any_element(),
            "TableEmpty" => liora_components::Table::new(table_basic_columns())
                .empty_text("暂无订单数据")
                .into_any_element(),
            "IconLucide" => icon_lucide_example::lucide_icon_row().into_any_element(),
            "IconLibraries" => icon_libraries_demo(_cx),
            "IconColors" => icon_colors_demo(_cx),
            "IconSizes" => icon_sizes_demo(),
            "IconCatalogLucide" | "IconCatalogAntd" | "IconCatalogIonic" | "IconCatalogTabler"
            | "IconCatalogCarbon" | "IconCatalogMaterial" => self
                .virtualized_lists
                .first()
                .cloned()
                .map(|list| {
                    Card::new(
                        Space::new()
                            .vertical()
                            .gap_md()
                            .child(Text::new("Click any square icon item to copy the fully-qualified Rust path."))
                            .child(list),
                    )
                    .no_shadow()
                    .into_any_element()
                })
                .unwrap_or_else(|| Paragraph::with_text("Missing icon library catalog").into_any_element()),
            "ImageBasic" => image_basic_demo(),
            "ImageFit" => image_fit_demo(),
            "ImageStates" => image_states_demo(),
            "ImagePreview" => liora_components::Image::embedded(DOCS_IMAGE_BYTES)
                .thumbnail()
                .cover()
                .preview(true)
                .into_any_element(),
            "ColorPickerBasic" => demo_stack(vec![
                self.color_picker_element(),
                Text::new("点击颜色方块打开 popup；在大色板中选择颜色，右侧切换 hue，下方选择 alpha。")
                    .into_any_element(),
            ]),
            "ColorPickerPresets" | "ColorPickerCompact" | "ColorPickerDisabled" => {
                self.color_picker_element()
            }
            "TimePickerBasic" => self.time_picker_element(),
            "TimePickerFormatted"
            | "TimePickerStepped"
            | "TimePickerNoSeconds"
            | "TimePickerDisabled" => self.time_picker_element(),
            "CascaderBasic" => demo_stack(vec![
                self.cascader_element(),
                Text::new("点击分支展开、点击叶子选择；聚焦后 Enter / Space 展开，Escape 关闭。选择后显示实际路径消息，清空显示 Selection cleared。")
                    .into_any_element(),
            ]),
            "CascaderFilterable" => demo_stack(vec![
                self.cascader_element(),
                Text::new("展开后编辑搜索词：预置杭州，可改为宁波；清空恢复逐级选项，无匹配显示 No results。Down / Up 高亮结果且边界不循环，Enter 选择高亮路径；无高亮时不提交，逐级选项仍使用鼠标。")
                    .into_any_element(),
            ]),
            "CascaderLazy" => demo_stack(vec![
                self.cascader_element(),
                Text::new("同步演示数据：on_lazy_load 立即通过 set_children_at_path 写回固定子节点，无网络请求；点击叶子显示实际路径消息。")
                    .into_any_element(),
            ]),
            "CascaderSelected" | "CascaderDisabled" => self.cascader_element(),
            "CollapseBasic" | "CollapseAccordion" => self.collapse_element(),
            "DatePickerBasic" => demo_stack(vec![
                self.date_picker_element(),
                Text::new(format!(
                    "当前选择：{}",
                    self.date_picker_selected_text(_cx)
                ))
                .into_any_element(),
            ]),
            "DatePickerFormatted"
            | "DatePickerRange"
            | "DatePickerMonth"
            | "DatePickerMonthRange"
            | "DatePickerYear"
            | "DatePickerYearRange"
            | "DatePickerDisabled" => self.date_picker_element(),
            "DateTimePickerBasic" => demo_stack(vec![
                self.date_time_picker_element(),
                Text::new(format!(
                    "当前选择：{}",
                    self.date_time_picker_selected_text(_cx)
                ))
                .into_any_element(),
            ]),
            "DateTimePickerFormatted"
            | "DateTimePickerStepped"
            | "DateTimePickerNoSeconds"
            | "DateTimePickerRange"
            | "DateTimePickerDisabled" => self.date_time_picker_element(),
            "DialogBasic" => Button::new("Open Dialog")
                .primary()
                .on_click(|_, _, cx| {
                    liora_components::Dialog::new()
                        .title("Tips")
                        .content(|_, _| dialog_body("This is a message from the dialog."))
                        .show(cx);
                })
                .into_any_element(),
            "DialogManualClose" => Button::new("Manual Close Only")
                .warning()
                .on_click(|_, _, cx| {
                    liora_components::Dialog::new()
                        .title("Manual close dialog")
                        .close_on_click_outside(false)
                        .close_on_escape(false)
                        .content(|_, _| {
                            Space::new()
                                .vertical()
                                .gap_lg()
                                .child(Text::new(
                                    "遮罩和 ESC 不会关闭；标题关闭按钮或业务按钮仍可关闭。",
                                ))
                                .child(
                                    liora_components::Row::new()
                                        .justify(liora_components::RowJustify::End)
                                        .child(Button::new("I understand").primary().on_click(
                                            |_, _, cx| liora_components::Dialog::close(cx),
                                        )),
                                )
                        })
                        .show(cx);
                })
                .into_any_element(),
            "DialogCustomContent" => Button::new("Form-like Content")
                .on_click(|_, _, cx| {
                    liora_components::Dialog::new()
                        .title("Edit profile")
                        .content(|_, _| {
                            Space::new()
                                .vertical()
                                .gap_md()
                                .child(Text::new("Name: Liora User"))
                                .child(Text::new("Role: Designer"))
                                .child(
                                    liora_components::Row::new()
                                        .justify(liora_components::RowJustify::End)
                                        .child(Button::new("Cancel").on_click(|_, _, cx| {
                                            liora_components::Dialog::close(cx)
                                        }))
                                        .child(Button::new("Save").primary().on_click(
                                            |_, _, cx| liora_components::Dialog::close(cx),
                                        )),
                                )
                        })
                        .show(cx);
                })
                .into_any_element(),
            "DrawerPlacements" => demo_row(vec![
                Button::new("Right Drawer")
                    .primary()
                    .on_click(|_, _, cx| docs_drawer("Right Drawer", liora_components::DrawerPlacement::Right).show(cx))
                    .into_any_element(),
                Button::new("Left Drawer")
                    .on_click(|_, _, cx| docs_drawer("Left Drawer", liora_components::DrawerPlacement::Left).show(cx))
                    .into_any_element(),
                Button::new("Top Drawer")
                    .on_click(|_, _, cx| docs_drawer("Top Drawer", liora_components::DrawerPlacement::Top).height_sm().show(cx))
                    .into_any_element(),
                Button::new("Bottom Drawer")
                    .on_click(|_, _, cx| docs_drawer("Bottom Drawer", liora_components::DrawerPlacement::Bottom).height_sm().show(cx))
                    .into_any_element(),
            ]),
            "DrawerSizes" => demo_row(vec![
                Button::new("Wide Drawer")
                    .on_click(|_, _, cx| docs_drawer("Wide Drawer", liora_components::DrawerPlacement::Right).width_lg().show(cx))
                    .into_any_element(),
                Button::new("Tall Top Drawer")
                    .on_click(|_, _, cx| docs_drawer("Tall Top Drawer", liora_components::DrawerPlacement::Top).height_lg().show(cx))
                    .into_any_element(),
            ]),
            "DrawerManualClose" => Button::new("Manual Close Only")
                .warning()
                .on_click(|_, _, cx| {
                    liora_components::Drawer::new()
                        .title("Manual close drawer")
                        .close_on_click_outside(false)
                        .close_on_escape(false)
                        .content(|_, _| {
                            Space::new()
                                .vertical()
                                .gap_lg()
                                .child(Text::new("点击遮罩和按 ESC 都不会关闭。"))
                                .child(Button::new("Open Child Drawer").on_click(|_, _, cx| {
                                    liora_components::Drawer::new()
                                        .title("Child drawer")
                                        .left()
                                        .close_on_click_outside(false)
                                        .close_on_escape(false)
                                        .content(|_, _| {
                                            Button::new("Close Child Drawer")
                                                .on_click(|_, _, cx| liora_components::Drawer::close(cx))
                                        })
                                        .show(cx);
                                }))
                                .child(Button::new("Close Drawer").primary().on_click(
                                    |_, _, cx| liora_components::Drawer::close(cx),
                                ))
                        })
                        .show(cx);
                })
                .into_any_element(),
            "PopoverBasic" => docs_popover_basic().into_any_element(),
            "PopoverPlacements" => docs_popover_placements().into_any_element(),
            "PopoverCloseStrategy" => docs_popover_close_strategy().into_any_element(),
            "PopconfirmBasic" => docs_popconfirm_basic().into_any_element(),
            "PopconfirmPlacements" => docs_popconfirm_placements().into_any_element(),
            "PopconfirmCustomText" => docs_popconfirm_custom_text().into_any_element(),
            "DropdownBasic" => docs_dropdown_basic().into_any_element(),
            "DropdownPlacements" => docs_dropdown_placements().into_any_element(),
            "DropdownCloseStrategy" => docs_dropdown_close_strategy().into_any_element(),
            "DropdownButtonBasic" => docs_dropdown_button_basic().into_any_element(),
            "DropdownButtonSplit" => docs_dropdown_button_split().into_any_element(),
            "DropdownButtonItemStates" => docs_dropdown_button_item_states().into_any_element(),
            "DropdownButtonSizes" => docs_dropdown_button_sizes().into_any_element(),
            "MessageBoxBasic" => docs_message_box_basic().into_any_element(),
            "MessageBoxManualClose" => docs_message_box_manual_close().into_any_element(),
            "NotificationTypes" => docs_notification_types().into_any_element(),
            "UploadBasic" | "UploadDrag" | "UploadPictureCard" => self
                .uploads
                .first()
                .cloned()
                .map(Entity::into_any_element)
                .unwrap_or_else(|| Paragraph::with_text("Upload demo is not initialized.").into_any_element()),
            "UploadLimits" => demo_stack(
                self.uploads
                    .iter()
                    .cloned()
                    .map(Entity::into_any_element)
                    .collect(),
            ),
            "TransferBasic" | "TransferFilterable" | "TransferDisabled" => self
                .transfers
                .first()
                .cloned()
                .map(Entity::into_any_element)
                .unwrap_or_else(|| Paragraph::with_text("Transfer demo is not initialized.").into_any_element()),
            "TreeBasic" | "TreeCheckable" => self
                .trees
                .first()
                .cloned()
                .map(Entity::into_any_element)
                .unwrap_or_else(|| Paragraph::with_text("Tree demo is not initialized.").into_any_element()),
            "NavigationMenuHorizontal" | "NavigationMenuVertical" | "NavigationMenuCollapsed" => self
                .menus
                .first()
                .cloned()
                .map(Entity::into_any_element)
                .unwrap_or_else(|| {
                    Paragraph::with_text("Menu demo is not initialized.").into_any_element()
                }),
            "AffixTop" | "AffixBottom" | "AffixContainer" => self
                .affixes
                .first()
                .cloned()
                .map(|affix| {
                    affix_container_example::affix_scroll_container(_cx, affix).into_any_element()
                })
                .unwrap_or_else(|| {
                    Paragraph::with_text("Affix demo is not initialized.").into_any_element()
                }),
            "AnchorBasic" | "AnchorNested" | "AnchorTargets" => self
                .anchors
                .first()
                .cloned()
                .map(|anchor| docs_anchor_shell(self.scroll_handle.clone(), anchor, _cx))
                .unwrap_or_else(|| {
                    Paragraph::with_text("Anchor demo is not initialized.").into_any_element()
                }),
            "BacktopBasic" | "BacktopCustom" | "BacktopContainer" => self
                .backtops
                .first()
                .cloned()
                .map(|backtop| docs_backtop_shell(self.scroll_handle.clone(), backtop, _cx))
                .unwrap_or_else(|| {
                    Paragraph::with_text("Backtop demo is not initialized.").into_any_element()
                }),
            "FormBasic" => {
                docs_form_basic(&self.form_inputs, &self.form_selects, &self.form_switches)
            }
            "FormValidation" => docs_form_validation(&self.form_inputs, &self.form_textareas),
            "FormInline" => docs_form_inline(&self.form_inputs, &self.form_selects),
            "PreviewImageTrigger" => docs_preview_image_trigger().into_any_element(),
            "PreviewCustomTrigger" => docs_preview_custom_trigger(_cx).into_any_element(),
            "PreviewEscape" => docs_preview_escape().into_any_element(),
            "TimerCountUp" | "TimerCountDown" => self
                .timer
                .as_ref()
                .expect("Timer demo is initialized with its retained host state")
                .clone()
                .into_any_element(),
            "TimerUnits" => demo_row(vec![
                Timer::count_up(std::time::Duration::from_millis(1532))
                    .title("Latency")
                    .display_unit(TimerUnit::Milliseconds)
                    .compact()
                    .into_any_element(),
                Timer::count_up(std::time::Duration::from_secs(64))
                    .display_unit(TimerUnit::Seconds)
                    .show_unit(false)
                    .prefix("T+")
                    .suffix("seconds")
                    .compact()
                    .into_any_element(),
            ]),
            "TimerClock" => {
                let (clock, countdown) = self.clocks.as_ref().expect("Clock demo is initialized");
                demo_row(vec![
                    clock.clone().into_any_element(),
                    countdown.clone().into_any_element(),
                ])
            }
            _ => self.gallery_demo.clone().map_or_else(
                || {
                    Paragraph::with_text(format!(
                        "Unsupported Liora demo component: {}",
                        self.component.as_ref()
                    ))
                    .into_any_element()
                },
                |demo| demo.into_any_element(),
            ),
        }
    }
}

fn docs_settings_page_basic(content: &LiveDemoContent) -> AnyElement {
    let Some(auto_save) = content.settings_auto_save.clone() else {
        return Text::new("Settings demo unavailable").into_any_element();
    };
    let Some(theme_select) = content.settings_theme.clone() else {
        return Text::new("Settings demo unavailable").into_any_element();
    };
    let Some(font_size) = content.settings_font_size.clone() else {
        return Text::new("Settings demo unavailable").into_any_element();
    };
    liora_components::SettingsPage::new("Application Settings")
        .description("Settings rows can host Switch, Select, Input, Button, or custom content.")
        .group(
            liora_components::SettingsGroup::new("Editor")
                .description("Editing and save behavior")
                .item(
                    liora_components::SettingsItem::new("Auto save")
                        .description("Save files when focus leaves the editor.")
                        .icon(IconName::Save)
                        .control(auto_save)
                        .primary(),
                )
                .item(
                    liora_components::SettingsItem::new("Font size")
                        .description("Controls editor UI font size.")
                        .icon(IconName::CaseSensitive)
                        .control(font_size),
                ),
        )
        .group(
            liora_components::SettingsGroup::new("Appearance")
                .item(
                    liora_components::SettingsItem::new("Theme mode")
                        .description("Follow system or force a light/dark theme.")
                        .icon(IconName::Palette)
                        .control(theme_select),
                )
                .item(
                    liora_components::SettingsItem::new("Preview")
                        .description("Open a small preview action.")
                        .control(Button::new("Preview").small()),
                ),
        )
        .into_any_element()
}

fn docs_settings_sensitive(content: &LiveDemoContent) -> AnyElement {
    let Some(telemetry) = content.settings_telemetry.clone() else {
        return Text::new("Settings demo unavailable").into_any_element();
    };
    liora_components::SettingsPage::new("Sensitive settings")
        .group(
            liora_components::SettingsGroup::new("Privacy")
                .item(
                    liora_components::SettingsItem::new("Telemetry")
                        .description("Share anonymous product diagnostics.")
                        .icon(IconName::Activity)
                        .control(telemetry),
                )
                .item(
                    liora_components::SettingsItem::new("Delete local cache")
                        .description("Remove generated indexes and temporary package files.")
                        .icon(IconName::Trash2)
                        .danger()
                        .control(Button::new("Delete").danger().small()),
                )
                .item(
                    liora_components::SettingsItem::new("Enterprise policy")
                        .description("Managed by organization policy.")
                        .icon(IconName::Lock)
                        .disabled(true)
                        .control(Button::new("Locked").small().disabled(true)),
                ),
        )
        .into_any_element()
}

fn menu_activation_callback(
    view: WeakEntity<LiveDemoContent>,
) -> impl Fn(liora_components::MenuAction, &liora_components::MenuItem, &mut Window, &mut App) + 'static
{
    move |_, item, _, cx| {
        let label = item.label.resolve(cx).to_string();
        let _ = view.update(cx, |demo, cx| {
            demo.menu_activation_count += 1;
            demo.menu_last_command = Some(label);
            cx.notify();
        });
    }
}

fn menu_activation_feedback(count: usize, last_command: Option<&str>) -> Text {
    Text::new(match last_command {
        Some(label) => format!("Last command: {label} · Activation count: {count}"),
        None => format!("No command activated · Activation count: {count}"),
    })
    .sm()
    .wrap()
}

fn menu_bar_demo(view: WeakEntity<LiveDemoContent>) -> impl IntoElement {
    liora_components::MenuBar::new([
        liora_components::Menu::new("File")
            .perform_builtin_actions(false)
            .preview_width(gpui::px(240.0))
            .item(liora_components::MenuItem::new_window())
            .item(liora_components::MenuItem::open_file())
            .item(liora_components::MenuItem::open_folder())
            .item(liora_components::MenuItem::separator())
            .item(liora_components::MenuItem::save())
            .item(liora_components::MenuItem::quit()),
        liora_components::Menu::new("Edit")
            .perform_builtin_actions(false)
            .preview_width(gpui::px(220.0))
            .item(liora_components::MenuItem::undo())
            .item(liora_components::MenuItem::redo())
            .item(liora_components::MenuItem::separator())
            .item(liora_components::MenuItem::cut())
            .item(liora_components::MenuItem::copy())
            .item(liora_components::MenuItem::paste().disabled(true))
            .item(liora_components::MenuItem::separator())
            .item(liora_components::MenuItem::new("find", "Find").shortcut("Ctrl+F")),
        liora_components::Menu::new("View")
            .perform_builtin_actions(false)
            .preview_width(gpui::px(240.0))
            .item(liora_components::MenuItem::command_palette())
            .item(liora_components::MenuItem::toggle_sidebar())
            .item(liora_components::MenuItem::toggle_statusbar())
            .item(liora_components::MenuItem::separator())
            .item(liora_components::MenuItem::action(
                liora_components::MenuAction::ZoomIn,
                "Zoom In",
            ))
            .item(liora_components::MenuItem::action(
                liora_components::MenuAction::ZoomOut,
                "Zoom Out",
            )),
        liora_components::Menu::new("Help")
            .perform_builtin_actions(false)
            .preview_width(gpui::px(260.0))
            .item(liora_components::MenuItem::open_url(
                "Open GitHub Repository",
                "https://github.com/yhyzgn/liora",
            ))
            .item(liora_components::MenuItem::copy_text(
                "Copy Project Name",
                "Liora",
            ))
            .item(liora_components::MenuItem::new("about", "About Liora")),
    ])
    .perform_builtin_actions(false)
    .on_select(menu_activation_callback(view))
}
fn menu_action_catalog() -> impl IntoElement {
    Space::new().vertical().gap_md().children(
        liora_components::MenuAction::catalog()
            .into_iter()
            .map(|action| {
                let info = action.info();
                Space::new()
                    .vertical()
                    .gap_xs()
                    .child(
                        Space::new()
                            .gap_sm()
                            .wrap()
                            .child(Text::new(info.name).bold())
                            .child(DocTag::new(info.id).info().round(true))
                            .child(if info.handled_by_liora {
                                DocTag::new("Liora handles").success().round(true)
                            } else {
                                DocTag::new("App dispatch").warning().round(true)
                            }),
                    )
                    .child(Text::new(info.description).sm().wrap())
                    .child(Text::new(info.effect).xs().wrap())
            }),
    )
}

fn docs_sheet_body(title: &'static str) -> impl IntoElement {
    Space::new()
        .vertical()
        .gap_md()
        .child(Text::new(title).bold())
        .child(Text::new("Use Drawer::sheet for a short contextual flow."))
        .child(
            Space::new()
                .gap_sm()
                .child(Button::new("Cancel"))
                .child(Button::new("Apply").primary()),
        )
}

fn docs_status_bar_shell() -> AnyElement {
    docs_status_bar_preview(
        liora_components::StatusBar::new()
            .left_item(
                liora_components::StatusBarItem::new("Ready")
                    .success()
                    .icon(IconName::CircleCheck)
                    .pill(),
            )
            .left_item(
                liora_components::StatusBarItem::new("Syncing")
                    .loading(true)
                    .info(),
            )
            .center_item(
                liora_components::StatusBarItem::new("src/main.rs")
                    .primary()
                    .icon(IconName::FileCode),
            )
            .right_item(liora_components::StatusBarItem::new("UTF-8").compact())
            .right_item(liora_components::StatusBarItem::new("Ln 42, Col 7").compact())
            .right_item(liora_components::StatusBarItem::new("v0.1.20").pill()),
    )
}

fn docs_status_bar_tones() -> AnyElement {
    docs_status_bar_preview(
        liora_components::StatusBar::new()
            .left_item(
                liora_components::StatusBarItem::new("Connected")
                    .success()
                    .icon(IconName::Wifi)
                    .detail("42ms")
                    .pill(),
            )
            .left_item(
                liora_components::StatusBarItem::new("Queue")
                    .warning()
                    .icon(IconName::Clock3)
                    .detail("3 jobs"),
            )
            .center_item(
                liora_components::StatusBarItem::new("Preview mode")
                    .primary()
                    .icon(IconName::Monitor),
            )
            .right_item(
                liora_components::StatusBarItem::new("Offline cache")
                    .danger()
                    .icon(IconName::WifiOff)
                    .pill(),
            ),
    )
}

fn docs_status_bar_custom() -> AnyElement {
    docs_status_bar_preview(
        liora_components::StatusBar::new()
            .height(px(38.0))
            .left_item(
                liora_components::StatusBarItem::new("Workspace: Liora").icon(IconName::FolderOpen),
            )
            .center_item(liora_components::StatusBarItem::custom(
                Space::new()
                    .gap_sm()
                    .child(
                        Button::new("Run")
                            .small()
                            .primary()
                            .icon_start(IconName::Play),
                    )
                    .child(Button::new("Build").small().icon_start(IconName::Hammer)),
            ))
            .right_item(
                liora_components::StatusBarItem::new("Native GPUI")
                    .info()
                    .pill(),
            ),
    )
}

fn docs_status_bar_advanced(theme: &Theme) -> AnyElement {
    docs_status_bar_preview(
        liora_components::StatusBar::new()
            .height(px(40.0))
            .borderless()
            .background(theme.primary.base.opacity(0.10))
            .left_item(
                liora_components::StatusBarItem::new("Deploy")
                    .icon(IconName::Rocket)
                    .dot()
                    .min_width(px(108.0))
                    .background(theme.primary.base.opacity(0.16))
                    .text_color(theme.primary.base)
                    .pill()
                    .on_click(|_, _| {}),
            )
            .left_item(liora_components::StatusBarItem::separator())
            .left_item(liora_components::StatusBarItem::new("main").icon(IconName::GitBranch))
            .center_item(liora_components::StatusBarItem::spacer())
            .right_item(
                liora_components::StatusBarItem::new("Updates ready")
                    .info()
                    .icon(IconName::Download)
                    .on_click(|_, _| {})
                    .pill(),
            ),
    )
}

fn docs_status_bar_preview(status_bar: liora_components::StatusBar) -> AnyElement {
    div()
        .w(px(720.0))
        .rounded_lg()
        .border_1()
        .overflow_hidden()
        .child(
            div()
                .min_h(px(112.0))
                .flex()
                .items_center()
                .justify_center()
                .child(Text::new("Application workspace").sm()),
        )
        .child(status_bar)
        .into_any_element()
}

fn docs_list_unordered() -> Card {
    Card::new(
        liora_components::List::unordered()
            .item(
                liora_components::ListItem::new("Prepare component API")
                    .child(liora_components::ListItem::new(
                        "Define row spacing and marker width",
                    ))
                    .child(
                        liora_components::ListItem::new("Document nested behavior")
                            .child(liora_components::ListItem::new(
                                "Explain default level markers",
                            ))
                            .child(liora_components::ListItem::new("Show item-level overrides")),
                    ),
            )
            .item(liora_components::ListItem::new("Build Gallery examples"))
            .item(liora_components::ListItem::new("Sync Docs snippets")),
    )
}

fn docs_list_custom_unordered() -> Card {
    Card::new(
        liora_components::List::unordered()
            .unordered_markers([
                liora_components::ListMarker::Check,
                liora_components::ListMarker::Star,
                liora_components::ListMarker::Text("◆".into()),
            ])
            .marker_colors([
                rgb(0x16a34a).into(),
                rgb(0xf59e0b).into(),
                rgb(0x7c3aed).into(),
            ])
            .item(
                liora_components::ListItem::new("Design tokens applied")
                    .marker(liora_components::ListMarker::Check)
                    .marker_color(rgb(0x2563eb).into()),
            )
            .item(liora_components::ListItem::new("Theme-aware marker colors"))
            .item(
                liora_components::ListItem::new("Nested custom levels")
                    .child(liora_components::ListItem::new(
                        "Stars for highlighted children",
                    ))
                    .child(liora_components::ListItem::new(
                        "Text markers for deep notes",
                    )),
            ),
    )
}

fn docs_list_ordered() -> Card {
    Card::new(
        liora_components::List::ordered()
            .item(
                liora_components::ListItem::new("Install Liora")
                    .child(liora_components::ListItem::new("Add the liora crate"))
                    .child(liora_components::ListItem::new(
                        "Pin the matching official GPUI rev",
                    )),
            )
            .item(
                liora_components::ListItem::new("Initialize the app")
                    .child(liora_components::ListItem::new("Call init_liora(cx)"))
                    .child(liora_components::ListItem::new(
                        "Render portals near the root",
                    )),
            )
            .item(liora_components::ListItem::new("Compose components")),
    )
}

fn docs_list_custom_ordered() -> Card {
    Card::new(
        liora_components::List::ordered()
            .start(3)
            .marker_width(px(72.0))
            .indent(4)
            .marker_colors([
                rgb(0x2563eb).into(),
                rgb(0x16a34a).into(),
                rgb(0xf97316).into(),
            ])
            .ordered_markers([
                liora_components::OrderedMarker::new(
                    liora_components::OrderedCounterStyle::UpperAlpha,
                    "Phase {n}",
                ),
                liora_components::OrderedMarker::new(
                    liora_components::OrderedCounterStyle::DecimalLeadingZero,
                    "{n}/",
                ),
                liora_components::OrderedMarker::new(
                    liora_components::OrderedCounterStyle::LowerRoman,
                    "({n})",
                ),
            ])
            .item(liora_components::ListItem::element(
                Text::new("Audit current UI").bold(),
            ))
            .item(
                liora_components::ListItem::new("Implement component")
                    .child(liora_components::ListItem::new("Write SDK API"))
                    .child(liora_components::ListItem::new("Add Gallery and Docs")),
            )
            .item(liora_components::ListItem::new("Verify and publish notes")),
    )
}

fn docs_combobox_framework_items() -> Vec<liora_components::SearchableListItem> {
    vec![
        liora_components::SearchableListItem::labeled("gpui", "GPUI")
            .description("Native Rust UI runtime"),
        liora_components::SearchableListItem::labeled("liora", "Liora")
            .description("Component SDK"),
        liora_components::SearchableListItem::labeled("iced", "Iced")
            .description("Cross-platform Rust GUI"),
    ]
}

fn docs_combobox_component_items() -> Vec<liora_components::SearchableListItem> {
    vec![
        liora_components::SearchableListItem::labeled("button", "Button").group("Basic"),
        liora_components::SearchableListItem::labeled("input", "Input").group("Basic"),
        liora_components::SearchableListItem::labeled("select-search", "Searchable Select")
            .group("Input"),
        liora_components::SearchableListItem::labeled("sidebar", "Sidebar").group("Shell"),
        liora_components::SearchableListItem::labeled("status-bar", "StatusBar").group("Shell"),
        liora_components::SearchableListItem::labeled("dock-layout", "DockLayout")
            .group("Shell")
            .disabled(true),
    ]
}

fn docs_searchable_list(
    component: &str,
    selected: Option<SharedString>,
    callback: impl Fn(liora_components::SearchableListItem, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let mut list = liora_components::SearchableList::new(docs_combobox_component_items())
        .id("docs-searchable-list")
        .selected_values(selected.iter().cloned().collect::<Vec<_>>())
        .width(px(340.0))
        .on_select(callback);
    if component == "SearchableListFiltered" {
        list = list.query("shell");
    }
    if component == "SearchableListEmpty" {
        list = list
            .query("not-found")
            .empty_text("No component found")
            .max_items(2);
    }
    Space::new()
        .vertical()
        .child(list)
        .child(Text::new(format!(
            "Selected: [{}]",
            selected.as_deref().unwrap_or("")
        )))
        .into_any_element()
}

fn layout_divider_demo() -> AnyElement {
    Space::new()
        .vertical()
        .gap_sm()
        .child(Text::new("Horizontal (default)"))
        .child(liora_components::Divider::new())
        .child(Text::new("With label"))
        .child(liora_components::Divider::new().label("Center Text"))
        .child(Text::new("Vertical parent 60 px"))
        .child(
            liora_components::Flex::new()
                .row()
                .height_units(60.0)
                .border()
                .border_color(gpui::rgb(0x64748b).into())
                .gap_lg()
                .align_center()
                .child(Text::new("Left 60"))
                .child(liora_components::Divider::new().vertical())
                .child(Text::new("Right 60")),
        )
        .child(Text::new("Vertical parent 40 px (label ignored)"))
        .child(
            liora_components::Flex::new()
                .row()
                .height_units(40.0)
                .border()
                .border_color(gpui::rgb(0x64748b).into())
                .gap_lg()
                .align_center()
                .child(Text::new("Left 40"))
                .child(
                    liora_components::Divider::new()
                        .vertical()
                        .label("Ignored vertical label"),
                )
                .child(Text::new("Right 40")),
        )
        .into_any_element()
}

fn layout_space_demo() -> AnyElement {
    Space::new()
        .vertical()
        .gap_sm()
        .child(Text::new("Horizontal gap (default 8px):"))
        .child(
            Space::new()
                .child(Button::new("Button 1"))
                .child(Button::new("Button 2"))
                .child(Button::new("Button 3")),
        )
        .child(Text::new("Vertical gap:"))
        .child(
            Space::new()
                .vertical()
                .gap_xl()
                .child(Button::new("Vertical 1").primary())
                .child(Button::new("Vertical 2").primary()),
        )
        .into_any_element()
}

fn layout_grid_demo(cx: &mut Context<LiveDemoContent>) -> AnyElement {
    let theme = cx.global::<Config>().theme.clone();
    Space::new()
        .vertical()
        .gap_sm()
        .child(
            liora_components::Row::new().column(liora_components::Col::new(24).child(grid_box(
                &theme,
                "span 24",
                gpui::blue(),
            ))),
        )
        .child(
            liora_components::Row::new()
                .column(liora_components::Col::new(12).child(grid_box(
                    &theme,
                    "span 12",
                    gpui::red(),
                )))
                .column(liora_components::Col::new(12).child(grid_box(
                    &theme,
                    "span 12",
                    gpui::green(),
                ))),
        )
        .child(
            liora_components::Row::new()
                .column(liora_components::Col::new(8).child(grid_box(
                    &theme,
                    "span 8",
                    gpui::blue(),
                )))
                .column(liora_components::Col::new(8).child(grid_box(
                    &theme,
                    "span 8",
                    gpui::red(),
                )))
                .column(liora_components::Col::new(8).child(grid_box(
                    &theme,
                    "span 8",
                    gpui::green(),
                ))),
        )
        .into_any_element()
}

fn container_space_demo() -> AnyElement {
    Space::new()
        .vertical()
        .gap_sm()
        .child(
            Space::new()
                .child(Button::new("Button 1"))
                .child(Button::new("Button 2"))
                .child(Button::new("Button 3")),
        )
        .child(
            Space::new()
                .vertical()
                .child(Button::new("Vertical 1").primary())
                .child(Button::new("Vertical 2").primary()),
        )
        .into_any_element()
}

fn container_divider_demo() -> AnyElement {
    Space::new()
        .vertical()
        .gap_sm()
        .child(
            Space::new()
                .vertical()
                .child(Text::new("Above divider"))
                .child(liora_components::Divider::new())
                .child(Text::new("Below divider")),
        )
        .child(liora_components::Divider::new().label("Center Label"))
        .child(
            liora_components::Flex::new()
                .row()
                .align_center()
                .gap_lg()
                .height_units(48.0)
                .child(Text::new("Section 1"))
                .child(liora_components::Divider::new().vertical())
                .child(Text::new("Section 2"))
                .child(liora_components::Divider::new().vertical())
                .child(Text::new("Section 3")),
        )
        .into_any_element()
}

fn container_layout_demo() -> AnyElement {
    liora_components::Flex::new()
        .height_units(300.0)
        .w_full()
        .border()
        .child(
            liora_components::Container::new()
                .header(
                    Space::new()
                        .wrap()
                        .child(Title::new("Header").h5())
                        .child(Text::new("Wrapping header content"))
                        .child(Text::new("Theme / Language / Frame")),
                )
                .header_height_auto()
                .aside(
                    liora_components::Flex::new()
                        .padding_md()
                        .child(Text::new("Aside Sidebar")),
                )
                .footer(Text::new("Footer"))
                .child(
                    liora_components::Flex::new()
                        .padding_md()
                        .child(Text::new("Main Content Area")),
                ),
        )
        .into_any_element()
}

fn grid_box(theme: &liora_theme::Theme, text: &str, color: gpui::Hsla) -> impl IntoElement {
    liora_components::Flex::new()
        .row()
        .bg(color.opacity(0.5))
        .height_units(36.0)
        .rounded_units(4.0)
        .center()
        .text_color(theme.neutral.text_1)
        .text_xs()
        .child(text.to_string())
}

impl LiveDemoContent {
    fn sortable_table_demo(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.global::<Config>().theme.clone();
        let view = cx.entity().clone();
        let sort_key = self.table_sort_key.clone();
        let sort_order = self.table_sort_order;

        let mut table = liora_components::Table::new(table_sortable_columns(&theme))
            .rows(table_sorted_rows(sort_key.as_ref(), sort_order))
            .stripe(true)
            .border(true)
            .on_sort_change(move |state, _, cx| {
                view.update(cx, |this, cx| {
                    this.table_sort_key = state.order.map(|_| state.key.clone());
                    this.table_sort_order = state.order;
                    cx.notify();
                });
            });

        if let Some(key) = sort_key {
            table = table.sort(key, sort_order);
        }

        table.into_any_element()
    }

    fn docs_shell_full_product_demo(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.global::<Config>().theme.clone();
        Card::new(
            Flex::new().height_units(520.0).overflow_hidden().child(
                Shell::new(
                    Card::new(
                        Space::new()
                            .vertical()
                            .gap_sm()
                            .child(Title::new("Dashboard workspace").h4())
                            .child(Text::new("The main region scrolls independently."))
                            .child(Button::new("Primary action").primary()),
                    )
                    .no_shadow(),
                )
                .id("docs-shell-full-product-live")
                .mode(WindowFrameMode::Custom)
                .titlebar(
                    TitleBar::new()
                        .title("Liora Product")
                        .subtitle("Full shell composition")
                        .icon(Icon::new(IconName::Sparkles).size_units(16.0))
                        .height_units(56.0)
                        .background(theme.neutral.card)
                        .border_color(theme.neutral.border)
                        .title_color(theme.neutral.text_1)
                        .subtitle_color(theme.neutral.text_3)
                        .window_controls(true)
                        .action(Button::new("Sync").small())
                        .action(Button::new("Publish").small().primary()),
                )
                .header(
                    Space::new()
                        .gap_sm()
                        .child(Text::new("Production").bold())
                        .child(Text::new("All systems nominal").sm()),
                )
                .header_height_units(54.0)
                .header_background(theme.neutral.card)
                .header_border_color(theme.primary.light_7)
                .sidebar(
                    Sidebar::new()
                        .id("docs-shell-left-sidebar-live")
                        .expanded_width_units(238.0)
                        .brand("Workspace")
                        .brand_subtitle("Product navigation")
                        .logo(Icon::new(IconName::Blocks).size_units(18.0))
                        .background(theme.neutral.card)
                        .border_color(theme.neutral.border)
                        .header_padding_units(12.0)
                        .content_padding_units(6.0)
                        .footer_padding_units(10.0)
                        .gap_units(8.0)
                        .scrollable()
                        .child(self.menus[0].clone())
                        .footer(Text::new("v0.1 shell").xs()),
                )
                .right_sidebar(
                    Sidebar::new()
                        .id("docs-shell-right-sidebar-live")
                        .right()
                        .expanded_width_units(210.0)
                        .brand("Inspector")
                        .brand_subtitle("Context panel")
                        .logo(Icon::new(IconName::PanelRight).size_units(18.0))
                        .background(theme.neutral.popover)
                        .border_color(theme.neutral.border)
                        .header_padding_units(10.0)
                        .content_padding_units(8.0)
                        .footer_padding_units(10.0)
                        .gap_units(8.0)
                        .scrollable()
                        .child(self.menus[1].clone())
                        .content(Text::new("Selection properties render here.").sm())
                        .footer(Button::new("Open details").small()),
                )
                .main(Text::new("Additional dashboard content can be appended."))
                .footer(Text::new("Workspace ready").xs())
                .footer_height_units(42.0)
                .footer_background(theme.neutral.card)
                .footer_border_color(theme.primary.light_7)
                .main_scroll()
                .main_padding_units(16.0)
                .body_background(theme.neutral.body)
                .main_background(theme.neutral.card)
                .main_rounded_units(18.0)
                .overlay(Text::new("Overlay slot").xs())
                .overlay_position(liora_components::ShellOverlayPosition::BottomRight)
                .overlay_inset_units(18.0),
            ),
        )
        .no_shadow()
        .into_any_element()
    }

    fn docs_shell_content_first_demo(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.global::<Config>().theme.clone();
        Card::new(
            Flex::new().height_units(420.0).overflow_hidden().child(
                Shell::new(
                    Card::new(
                        Space::new()
                            .vertical()
                            .gap_sm()
                            .child(Title::new("Document canvas").h4())
                            .child(Text::new("System frame mode keeps platform decorations."))
                            .child(Button::new("Edit page").primary()),
                    )
                    .no_shadow(),
                )
                .id("docs-shell-content-first-live")
                .mode(WindowFrameMode::System)
                .header(
                    Space::new()
                        .gap_sm()
                        .child(Text::new("Docs workspace").bold())
                        .child(Text::new("System frame + app shell").sm()),
                )
                .header_height_units(58.0)
                .header_background(theme.primary.light_9)
                .header_border_color(theme.primary.light_7)
                .sidebar(
                    Sidebar::new()
                        .id("docs-shell-content-sidebar-live")
                        .expanded_width_units(210.0)
                        .brand("Docs")
                        .brand_subtitle("Compact nav")
                        .logo(Icon::new(IconName::BookOpen).size_units(18.0))
                        .background(theme.primary.light_9)
                        .border_color(theme.primary.light_7)
                        .header_padding_units(12.0)
                        .content_padding_units(6.0)
                        .footer_padding_units(10.0)
                        .gap_units(8.0)
                        .scrollable()
                        .child(self.menus.first().cloned().unwrap_or_else(|| {
                            cx.new(|_| docs_compact_menu("docs-shell-compact-menu-fallback"))
                        })),
                )
                .right_sidebar(
                    Sidebar::new()
                        .id("docs-shell-context-note-live")
                        .right()
                        .expanded_width_units(190.0)
                        .brand("Context")
                        .brand_subtitle("Page metadata")
                        .logo(Icon::new(IconName::Info).size_units(18.0))
                        .content(Text::new("Use this region for metadata or help.")),
                )
                .footer(Text::new("Autosaved just now").xs())
                .footer_height_units(38.0)
                .footer_background(theme.primary.light_9)
                .footer_border_color(theme.primary.light_7)
                .main_padding_units(18.0)
                .main_scroll()
                .body_gap_units(10.0)
                .body_background(theme.neutral.body)
                .main_background(theme.neutral.card)
                .main_rounded_units(18.0),
            ),
        )
        .no_shadow()
        .into_any_element()
    }

    fn docs_sidebar_brand_demo(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.global::<Config>().theme.clone();
        Card::new(
            Flex::new()
                .height_units(392.0)
                .row()
                .overflow_hidden()
                .child(
                    Sidebar::new()
                        .id("docs-sidebar-brand-live")
                        .left()
                        .expanded_width_units(286.0)
                        .min_width_units(220.0)
                        .max_width_units(360.0)
                        .resizable()
                        .header_padding_units(14.0)
                        .content_padding_units(8.0)
                        .footer_padding_units(12.0)
                        .gap_units(8.0)
                        .rounded_units(16.0)
                        .background(theme.neutral.card)
                        .border_color(theme.neutral.border)
                        .brand("Liora Workspace")
                        .brand_subtitle("Native GPUI shell")
                        .logo(
                            Icon::new(IconName::Sparkles)
                                .size_units(20.0)
                                .color(theme.primary.base),
                        )
                        .brand_action(
                            Button::new("+")
                                .small()
                                .primary()
                                .aria_label(liora_core::locales::common::add),
                        )
                        .scrollable()
                        .child(self.menus.first().cloned().unwrap_or_else(|| {
                            cx.new(|_| docs_workspace_menu("docs-sidebar-brand-menu-fallback"))
                        }))
                        .footer(
                            Space::new()
                                .gap_sm()
                                .child(Button::new("New").small())
                                .child(Button::new("Settings").small()),
                        ),
                ),
        )
        .no_shadow()
        .into_any_element()
    }

    fn docs_sidebar_scrollable_demo(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.global::<Config>().theme.clone();
        Card::new(
            Flex::new()
                .height_units(320.0)
                .row()
                .overflow_hidden()
                .child(
                    Sidebar::new()
                        .id("docs-sidebar-long-scroll-live")
                        .expanded_width_units(316.0)
                        .header_padding_units(16.0)
                        .content_padding_units(6.0)
                        .footer_padding_units(10.0)
                        .gap_units(10.0)
                        .rounded_units(18.0)
                        .background(theme.neutral.card)
                        .border_color(theme.neutral.border)
                        .header(
                            Space::new()
                                .gap_sm()
                                .child(
                                    Icon::new(IconName::Sparkles)
                                        .size_units(22.0)
                                        .color(theme.primary.base),
                                )
                                .child(Text::new("Liora Product").bold())
                                .child(Button::new("Pro").small().primary()),
                        )
                        .scrollable()
                        .child(self.menus.first().cloned().unwrap_or_else(|| {
                            cx.new(|_| docs_long_workspace_menu("docs-sidebar-long-menu-fallback"))
                        }))
                        .footer(
                            Space::new()
                                .gap_sm()
                                .child(Text::new("Pinned footer").xs())
                                .child(Button::new("Upgrade").small().primary()),
                        ),
                ),
        )
        .no_shadow()
        .into_any_element()
    }

    fn docs_sidebar_inspector_demo(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.global::<Config>().theme.clone();
        Card::new(
            Flex::new()
                .height_units(340.0)
                .row()
                .justify_end()
                .overflow_hidden()
                .child(
                    Sidebar::new()
                        .id("docs-sidebar-inspector-live")
                        .right()
                        .expanded_width_units(268.0)
                        .brand("Inspector")
                        .brand_subtitle("Selection details")
                        .logo(Icon::new(IconName::PanelRight).size_units(20.0))
                        .brand_action(Button::new("Pin").small())
                        .background(theme.neutral.popover)
                        .border_color(theme.neutral.border)
                        .rounded_units(14.0)
                        .header_padding_units(12.0)
                        .content_padding_units(10.0)
                        .footer_padding_units(12.0)
                        .gap_units(6.0)
                        .scrollable()
                        .child(self.menus.first().cloned().unwrap_or_else(|| {
                            cx.new(|_| docs_inspector_menu("docs-sidebar-inspector-menu-fallback"))
                        }))
                        .content(
                            Space::new()
                                .vertical()
                                .gap_sm()
                                .child(Text::new("Width 268 px"))
                                .child(Text::new("Mode Full"))
                                .child(Text::new("Pinned Yes")),
                        )
                        .footer(Text::new("Updates when selection changes.").xs()),
                ),
        )
        .no_shadow()
        .into_any_element()
    }

    fn docs_sidebar_icon_rail_demo(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.global::<Config>().theme.clone();
        Card::new(
            Flex::new()
                .height_units(316.0)
                .row()
                .overflow_hidden()
                .child(
                    Sidebar::new()
                        .id("docs-sidebar-icon-rail-live")
                        .collapse_mode(liora_components::SidebarCollapseMode::IconsOnly)
                        .collapsed_width_units(72.0)
                        .expanded_width_units(260.0)
                        .header_padding_units(10.0)
                        .content_padding_units(8.0)
                        .footer_padding_units(10.0)
                        .gap_units(8.0)
                        .background(theme.primary.light_9)
                        .border_color(theme.primary.light_7)
                        .rounded_units(18.0)
                        .logo(
                            Icon::new(IconName::Sparkles)
                                .size_units(20.0)
                                .color(theme.primary.base),
                        )
                        .scrollable()
                        .child(self.menus.first().cloned().unwrap_or_else(|| {
                            cx.new(|_| docs_icon_rail_menu("docs-sidebar-icon-menu-fallback"))
                        }))
                        .footer(Icon::new(IconName::Settings).size_units(18.0)),
                ),
        )
        .no_shadow()
        .into_any_element()
    }

    fn virtualized_table_sortable_demo(&self, cx: &mut Context<Self>) -> AnyElement {
        let view = cx.entity().clone();
        let sort_key = self.table_sort_key.clone();
        let sort_order = self.table_sort_order;
        let mut table = virtualized_table_demo(10_000, true, sort_key.clone(), sort_order)
            .on_sort_change(move |state, _, cx| {
                view.update(cx, |this, cx| {
                    this.table_sort_key = state.order.map(|_| state.key.clone());
                    this.table_sort_order = state.order;
                    cx.notify();
                });
            });
        if let Some(key) = sort_key {
            table = table.sort(key, sort_order);
        }
        table.into_any_element()
    }

    fn color_picker_element(&self) -> AnyElement {
        self.color_pickers
            .first()
            .cloned()
            .map(Entity::into_any_element)
            .unwrap_or_else(|| Paragraph::with_text("Missing ColorPicker demo").into_any_element())
    }

    fn time_picker_element(&self) -> AnyElement {
        if let Some(demo) = &self.time_picker_basic {
            return demo.clone().into_any_element();
        }
        self.time_pickers
            .first()
            .cloned()
            .map(Entity::into_any_element)
            .unwrap_or_else(|| Paragraph::with_text("Missing TimePicker demo").into_any_element())
    }

    fn cascader_element(&self) -> AnyElement {
        self.cascaders
            .first()
            .cloned()
            .map(Entity::into_any_element)
            .unwrap_or_else(|| Paragraph::with_text("Missing Cascader demo").into_any_element())
    }

    fn collapse_element(&self) -> AnyElement {
        self.collapses
            .first()
            .cloned()
            .map(Entity::into_any_element)
            .unwrap_or_else(|| Paragraph::with_text("Missing Collapse demo").into_any_element())
    }

    fn date_picker_element(&self) -> AnyElement {
        self.date_pickers
            .first()
            .cloned()
            .map(Entity::into_any_element)
            .unwrap_or_else(|| Paragraph::with_text("Missing DatePicker demo").into_any_element())
    }

    fn date_time_picker_element(&self) -> AnyElement {
        self.date_time_pickers
            .first()
            .cloned()
            .map(Entity::into_any_element)
            .unwrap_or_else(|| {
                Paragraph::with_text("Missing DateTimePicker demo").into_any_element()
            })
    }

    fn date_picker_selected_text(&self, cx: &Context<Self>) -> String {
        self.date_pickers
            .first()
            .and_then(|picker| picker.read(cx).value_ref())
            .map(|value| value.format())
            .unwrap_or_else(|| "尚未选择".to_string())
    }

    fn date_time_picker_selected_text(&self, cx: &Context<Self>) -> String {
        self.date_time_pickers
            .first()
            .and_then(|picker| picker.read(cx).value_ref())
            .map(|value| value.format())
            .unwrap_or_else(|| "尚未选择".to_string())
    }
}

const REMOTE_DEMO_IMAGE: &str =
    "https://cube.elemecdn.com/6/94/4d3ea53c084bad6931a56d5158a48jpeg.jpeg";

const DOCS_IMAGE_BYTES: &[u8] = include_bytes!("../assets/app-icons/liora-docs.png");

#[derive(Clone)]
struct IconCatalogEntry {
    module_path: &'static str,
    name: String,
    icon_path: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum IconCatalogLibrary {
    Lucide,
    Antd,
    Ionic,
    Tabler,
    Carbon,
    Material,
}

const ICON_CATALOG_GRID_COLUMNS: usize = 12;
const ICON_CATALOG_GRID_ROWS_PER_VIRTUAL_ITEM: usize = 4;

fn docs_icon_library_catalog(
    cx: &mut Context<VirtualizedList>,
    library: IconCatalogLibrary,
) -> VirtualizedList {
    let entries = icon_catalog_entries(library);
    let chunk_size = ICON_CATALOG_GRID_COLUMNS * ICON_CATALOG_GRID_ROWS_PER_VIRTUAL_ITEM;
    let count = entries.len().div_ceil(chunk_size);
    let mut list = VirtualizedList::new(count, cx, move |index, _window, _cx| {
        let start = index * chunk_size;
        let end = (start + chunk_size).min(entries.len());
        icon_catalog_grid(&entries[start..end]).into_any_element()
    });
    list.set_item_spacing(px(12.0));
    list.set_overdraw(px(160.0));
    list
}

fn icon_catalog_grid(entries: &[IconCatalogEntry]) -> impl IntoElement {
    Grid::new()
        .fit_columns(ICON_CATALOG_GRID_COLUMNS as u16)
        .gap_md()
        .children(entries.iter().map(icon_catalog_item))
}

fn icon_catalog_item(entry: &IconCatalogEntry) -> impl IntoElement {
    let icon = liora_icons::Icon::new(entry.icon_path.clone()).size_xl();
    let copy_text = format!("{}::{}", entry.module_path, entry.name);
    let display_name = middle_ellipsis(&entry.name, 18);
    let hover_group = SharedString::from(format!("icon-catalog-item-{copy_text}"));
    let icon_hover_group = hover_group.clone();
    let text_hover_group = hover_group.clone();

    Tooltip::new(
        GridItem::new(
            Space::new()
                .vertical()
                .align_center()
                .gap_md()
                .child(icon.group_hover_primary(icon_hover_group))
                .child(
                    Text::new(display_name)
                        .bold()
                        .size(px(12.0))
                        .nowrap()
                        .selectable(false)
                        .group_hover_primary(text_hover_group),
                ),
        )
        .id(hover_group.to_string())
        .aria_label(entry.name.clone())
        .hover_group(hover_group)
        .on_click(move |_, cx| {
            cx.write_to_clipboard(gpui::ClipboardItem::new_string(copy_text.clone()));
            toast_success!("Copied {}", copy_text);
        }),
    )
    .content(entry.name.clone())
    .placement(Placement::Top)
}

fn middle_ellipsis(text: &str, max_chars: usize) -> String {
    let char_count = text.chars().count();
    if char_count <= max_chars {
        return text.to_string();
    }

    if max_chars <= 3 {
        return ".".repeat(max_chars);
    }

    let side_chars = (max_chars - 3) / 2;
    let prefix: String = text.chars().take(side_chars).collect();
    let suffix: String = text
        .chars()
        .rev()
        .take(side_chars)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    format!("{prefix}...{suffix}")
}

fn icon_catalog_entries(library: IconCatalogLibrary) -> &'static [IconCatalogEntry] {
    match library {
        IconCatalogLibrary::Lucide => lucide_icon_catalog_entries_cached(),
        IconCatalogLibrary::Antd => antd_icon_catalog_entries_cached(),
        IconCatalogLibrary::Ionic => ionic_icon_catalog_entries_cached(),
        IconCatalogLibrary::Tabler => tabler_icon_catalog_entries_cached(),
        IconCatalogLibrary::Carbon => carbon_icon_catalog_entries_cached(),
        IconCatalogLibrary::Material => material_icon_catalog_entries_cached(),
    }
}

fn lucide_icon_catalog_entries_cached() -> &'static [IconCatalogEntry] {
    static ENTRIES: OnceLock<Vec<IconCatalogEntry>> = OnceLock::new();
    ENTRIES.get_or_init(lucide_icon_catalog_entries)
}

fn antd_icon_catalog_entries_cached() -> &'static [IconCatalogEntry] {
    static ENTRIES: OnceLock<Vec<IconCatalogEntry>> = OnceLock::new();
    ENTRIES.get_or_init(antd_icon_catalog_entries)
}

fn ionic_icon_catalog_entries_cached() -> &'static [IconCatalogEntry] {
    static ENTRIES: OnceLock<Vec<IconCatalogEntry>> = OnceLock::new();
    ENTRIES.get_or_init(ionic_icon_catalog_entries)
}

fn tabler_icon_catalog_entries_cached() -> &'static [IconCatalogEntry] {
    static ENTRIES: OnceLock<Vec<IconCatalogEntry>> = OnceLock::new();
    ENTRIES.get_or_init(tabler_icon_catalog_entries)
}

fn carbon_icon_catalog_entries_cached() -> &'static [IconCatalogEntry] {
    static ENTRIES: OnceLock<Vec<IconCatalogEntry>> = OnceLock::new();
    ENTRIES.get_or_init(carbon_icon_catalog_entries)
}

fn material_icon_catalog_entries_cached() -> &'static [IconCatalogEntry] {
    static ENTRIES: OnceLock<Vec<IconCatalogEntry>> = OnceLock::new();
    ENTRIES.get_or_init(material_icon_catalog_entries)
}

fn icon_catalog_entry(
    module_path: &'static str,
    name: String,
    icon_path: String,
) -> IconCatalogEntry {
    IconCatalogEntry {
        module_path,
        name,
        icon_path,
    }
}

fn lucide_icon_catalog_entries() -> Vec<IconCatalogEntry> {
    liora_icons_lucide::IconName::all()
        .iter()
        .map(|icon| {
            icon_catalog_entry(
                "liora::icons_lucide::IconName",
                format!("{icon:?}"),
                icon.svg_path(),
            )
        })
        .collect()
}

fn antd_icon_catalog_entries() -> Vec<IconCatalogEntry> {
    liora_icons_antd::IconName::all()
        .iter()
        .map(|icon| {
            icon_catalog_entry(
                "liora::icons_antd::IconName",
                format!("{icon:?}"),
                icon.svg_path(),
            )
        })
        .collect()
}

fn ionic_icon_catalog_entries() -> Vec<IconCatalogEntry> {
    liora_icons_ionic::IconName::all()
        .iter()
        .map(|icon| {
            icon_catalog_entry(
                "liora::icons_ionic::IconName",
                format!("{icon:?}"),
                icon.svg_path(),
            )
        })
        .collect()
}

fn tabler_icon_catalog_entries() -> Vec<IconCatalogEntry> {
    liora_icons_tabler::IconName::all()
        .iter()
        .map(|icon| {
            icon_catalog_entry(
                "liora::icons_tabler::IconName",
                format!("{icon:?}"),
                icon.svg_path(),
            )
        })
        .collect()
}

fn carbon_icon_catalog_entries() -> Vec<IconCatalogEntry> {
    liora_icons_carbon::IconName::all()
        .iter()
        .map(|icon| {
            icon_catalog_entry(
                "liora::icons_carbon::IconName",
                format!("{icon:?}"),
                icon.svg_path(),
            )
        })
        .collect()
}

fn material_icon_catalog_entries() -> Vec<IconCatalogEntry> {
    liora_icons_material::IconName::all()
        .iter()
        .map(|icon| {
            icon_catalog_entry(
                "liora::icons_material::IconName",
                format!("{icon:?}"),
                icon.svg_path(),
            )
        })
        .collect()
}

fn icon_labeled(icon: liora_icons::Icon, label: &'static str) -> impl IntoElement {
    Space::new()
        .vertical()
        .align_center()
        .gap_xs()
        .child(icon)
        .child(Text::new(label).nowrap())
}

fn icon_libraries_demo(_cx: &mut Context<LiveDemoContent>) -> AnyElement {
    demo_row(vec![
        icon_labeled(
            liora_icons::Icon::new(AntdIconName::SaveOutlined).size_lg(),
            "AntD",
        )
        .into_any_element(),
        icon_labeled(
            liora_icons::Icon::new(IonicIconName::AddCircleOutline).size_lg(),
            "Ionic",
        )
        .into_any_element(),
        icon_labeled(
            liora_icons::Icon::new(TablerIconName::HomeFilled).size_lg(),
            "Tabler",
        )
        .into_any_element(),
        icon_labeled(
            liora_icons::Icon::new(CarbonIconName::CheckmarkFilled).size_lg(),
            "Carbon",
        )
        .into_any_element(),
        icon_labeled(
            liora_icons::Icon::new(MaterialIconName::SearchOutlined).size_lg(),
            "Material",
        )
        .into_any_element(),
    ])
}

fn icon_colors_demo(cx: &mut Context<LiveDemoContent>) -> AnyElement {
    let theme = &cx.global::<Config>().theme;
    demo_row(vec![
        icon_labeled(
            liora_icons::Icon::new(IconName::Star)
                .size_lg()
                .color(theme.primary.base),
            "Primary",
        )
        .into_any_element(),
        icon_labeled(
            liora_icons::Icon::new(IconName::Star)
                .size_lg()
                .color(theme.success.base),
            "Success",
        )
        .into_any_element(),
        icon_labeled(
            liora_icons::Icon::new(IconName::Star)
                .size_lg()
                .color(theme.warning.base),
            "Warning",
        )
        .into_any_element(),
        icon_labeled(
            liora_icons::Icon::new(IconName::Star)
                .size_lg()
                .color(theme.danger.base),
            "Danger",
        )
        .into_any_element(),
    ])
}

fn icon_sizes_demo() -> AnyElement {
    demo_row(vec![
        icon_labeled(liora_icons::Icon::new(IconName::House).size_xs(), "12px").into_any_element(),
        icon_labeled(liora_icons::Icon::new(IconName::House).size_md(), "18px").into_any_element(),
        icon_labeled(liora_icons::Icon::new(IconName::House).size_lg(), "24px").into_any_element(),
        icon_labeled(liora_icons::Icon::new(IconName::House).size_xl(), "32px").into_any_element(),
    ])
}

fn image_basic_demo() -> AnyElement {
    demo_row(vec![
        liora_components::Image::new(REMOTE_DEMO_IMAGE)
            .thumbnail()
            .cover()
            .into_any_element(),
        liora_components::Image::embedded(DOCS_IMAGE_BYTES)
            .thumbnail()
            .cover()
            .into_any_element(),
        liora_components::Image::embedded(DOCS_IMAGE_BYTES)
            .thumbnail()
            .contain()
            .into_any_element(),
    ])
}

fn image_fit_demo() -> AnyElement {
    demo_row(
        [
            ("Fill", liora_components::ImageFit::Fill),
            ("Contain", liora_components::ImageFit::Contain),
            ("Cover", liora_components::ImageFit::Cover),
            ("ScaleDown", liora_components::ImageFit::ScaleDown),
        ]
        .into_iter()
        .map(|(label, fit)| {
            Card::new(
                Space::new()
                    .vertical()
                    .gap_sm()
                    .child(
                        liora_components::Image::embedded(DOCS_IMAGE_BYTES)
                            .thumbnail_sm()
                            .fit(fit),
                    )
                    .child(Text::new(label).nowrap()),
            )
            .id(label)
            .no_shadow()
            .into_any_element()
        })
        .collect(),
    )
}

fn image_states_demo() -> AnyElement {
    demo_row(vec![
        labeled_image(
            liora_components::Image::embedded(DOCS_IMAGE_BYTES)
                .square_lg()
                .cover()
                .round(),
            "Circle",
        ),
        labeled_image(
            liora_components::Image::embedded(DOCS_IMAGE_BYTES)
                .thumbnail_sm()
                .cover()
                .round_options(liora_components::ImageRoundOptions::without_square_crop()),
            "Round bounds",
        ),
        labeled_image(
            liora_components::Image::embedded(DOCS_IMAGE_BYTES)
                .square_lg()
                .cover()
                .round_sleeve(),
            "Ring sleeve",
        ),
        labeled_image(
            liora_components::Image::embedded(DOCS_IMAGE_BYTES)
                .thumbnail()
                .cover()
                .radius(liora_components::ImageRadius::Large)
                .shadow(true),
            "Shadow",
        ),
        labeled_image(
            liora_components::Image::new("http://127.0.0.1:0/missing-image.png")
                .thumbnail()
                .alt("加载失败")
                .placeholder(|| Text::new("Loading image…"))
                .fallback(|| Text::new("Image unavailable")),
            "Fallback",
        ),
        labeled_image(liora_components::Image::empty().thumbnail(), "Empty"),
    ])
}

fn labeled_image(image: liora_components::Image, label: &'static str) -> AnyElement {
    Space::new()
        .vertical()
        .align_center()
        .gap_sm()
        .child(image)
        .child(Text::new(label).nowrap())
        .into_any_element()
}

fn descriptions_basic_demo() -> AnyElement {
    liora_components::Descriptions::new()
        .title("用户信息")
        .item("用户名", "kooriookami", 1)
        .item("手机号", "18100000000", 1)
        .item("居住地", "苏州市", 1)
        .item("备注", Text::new("学校").bg(gpui::blue().opacity(0.1)), 1)
        .item("联系地址", "江苏省苏州市吴中区越溪街道月苑路", 2)
        .into_any_element()
}

fn descriptions_border_demo() -> AnyElement {
    liora_components::Descriptions::new()
        .title("用户信息")
        .border(true)
        .extra(Button::new("操作").primary().small())
        .item("用户名", "kooriookami", 1)
        .item("手机号", "18100000000", 1)
        .item("居住地", "苏州市", 1)
        .item("备注", "学校", 1)
        .item("联系地址", "江苏省苏州市吴中区越溪街道月苑路", 2)
        .into_any_element()
}

fn descriptions_vertical_demo() -> AnyElement {
    liora_components::Descriptions::new()
        .title("垂直布局")
        .border(true)
        .direction(liora_components::DescriptionsDirection::Vertical)
        .item("用户名", "kooriookami", 1)
        .item("手机号", "18100000000", 1)
        .item("居住地", "苏州市", 1)
        .item("备注", "学校", 1)
        .item("联系地址", "江苏省苏州市吴中区越溪街道月苑路", 2)
        .into_any_element()
}

#[derive(Clone)]
struct DocsOrderRecord {
    date: &'static str,
    name: &'static str,
    address: &'static str,
    status: &'static str,
}

fn table_records() -> Vec<DocsOrderRecord> {
    vec![
        DocsOrderRecord {
            date: "2016-05-03",
            name: "Tom",
            address: "上海市普陀区金沙江路 1518 弄",
            status: "已完成",
        },
        DocsOrderRecord {
            date: "2016-05-02",
            name: "Jack",
            address: "上海市普陀区金沙江路 1517 弄",
            status: "进行中",
        },
        DocsOrderRecord {
            date: "2016-05-04",
            name: "Alice",
            address: "上海市普陀区金沙江路 1519 弄",
            status: "已完成",
        },
        DocsOrderRecord {
            date: "2016-05-01",
            name: "Bob",
            address: "上海市普陀区金沙江路 1516 弄",
            status: "待处理",
        },
    ]
}

fn table_basic_columns() -> Vec<liora_components::TableColumn> {
    vec![
        liora_components::TableColumn::new("date", "日期").width_sm(),
        liora_components::TableColumn::new("name", "姓名").width_sm(),
        liora_components::TableColumn::new("address", "地址").min_width_lg(),
        liora_components::TableColumn::new("status", "状态")
            .width_sm()
            .align(liora_components::TableAlign::Center),
        liora_components::TableColumn::new("action", "操作")
            .width_sm()
            .align(liora_components::TableAlign::Right),
    ]
}

fn table_sortable_columns(theme: &liora_theme::Theme) -> Vec<liora_components::TableColumn> {
    vec![
        liora_components::TableColumn::new("date", "日期")
            .width_sm()
            .sortable(),
        liora_components::TableColumn::new("name", "姓名")
            .header(
                Text::new("客户")
                    .bold()
                    .text_color(theme.primary.base)
                    .nowrap(),
            )
            .width_sm()
            .sortable(),
        liora_components::TableColumn::new("address", "地址").min_width_lg(),
        liora_components::TableColumn::new("status", "状态")
            .width_sm()
            .align(liora_components::TableAlign::Center)
            .sortable(),
        liora_components::TableColumn::new("action", "操作")
            .width_sm()
            .align(liora_components::TableAlign::Right),
    ]
}

fn table_basic_table() -> liora_components::Table {
    liora_components::Table::new(table_basic_columns()).rows(table_basic_rows())
}

fn table_basic_demo() -> AnyElement {
    table_basic_table().into_any_element()
}

fn table_fixed_header_demo() -> AnyElement {
    liora_components::Table::new(table_basic_columns())
        .rows(table_long_rows())
        .stripe(true)
        .fixed_header(true)
        .height_md()
        .into_any_element()
}

fn table_basic_rows() -> Vec<liora_components::TableRow> {
    table_records().into_iter().map(table_record_row).collect()
}

fn table_sorted_rows(
    sort_key: Option<&SharedString>,
    sort_order: Option<liora_components::TableSortOrder>,
) -> Vec<liora_components::TableRow> {
    let mut records = table_records();
    if let (Some(key), Some(order)) = (sort_key, sort_order) {
        records.sort_by(|a, b| table_field_value(a, key).cmp(table_field_value(b, key)));
        if order == liora_components::TableSortOrder::Descending {
            records.reverse();
        }
    }
    records.into_iter().map(table_record_row).collect()
}

fn table_field_value<'a>(record: &'a DocsOrderRecord, key: &SharedString) -> &'a str {
    match key.as_ref() {
        "date" => record.date,
        "name" => record.name,
        "status" => record.status,
        "address" => record.address,
        _ => "",
    }
}

fn table_long_rows() -> Vec<liora_components::TableRow> {
    (1..=16)
        .map(|i| {
            table_row(
                match i % 4 {
                    0 => "2016-05-04",
                    1 => "2016-05-01",
                    2 => "2016-05-02",
                    _ => "2016-05-03",
                },
                match i % 4 {
                    0 => "Tom",
                    1 => "Jack",
                    2 => "Alice",
                    _ => "Bob",
                },
                "上海市普陀区金沙江路 1518 弄",
                if i % 3 == 0 { "待处理" } else { "已完成" },
            )
        })
        .collect()
}

fn table_record_row(record: DocsOrderRecord) -> liora_components::TableRow {
    table_row(record.date, record.name, record.address, record.status)
}

fn table_row(
    date: &'static str,
    name: &'static str,
    address: &'static str,
    status: &'static str,
) -> liora_components::TableRow {
    liora_components::TableRow::new()
        .cell("date", date)
        .cell("name", name)
        .cell("address", address)
        .cell("status", table_status_tag(status))
        .cell("action", Button::new("查看").primary().small())
}

fn table_status_tag(status: &'static str) -> liora_components::Tag {
    let tag = liora_components::Tag::new(status).round(true).small();
    match status {
        "已完成" => tag.success(),
        "进行中" => tag.info(),
        _ => tag.warning(),
    }
}

fn virtualized_table_demo(
    row_count: usize,
    sortable: bool,
    sort_key: Option<SharedString>,
    sort_order: Option<liora_components::TableSortOrder>,
) -> VirtualizedTable {
    let reverse = sort_order == Some(liora_components::TableSortOrder::Descending);
    let mut table = VirtualizedTable::new(
        virtualized_table_columns(sortable),
        row_count,
        move |row, key, _window, _cx| virtualized_table_cell(row, key, reverse),
    )
    .height(px(360.0))
    .row_height(px(52.0))
    .stripe(true)
    .border(true);

    if let Some(key) = sort_key {
        table = table.sort(key, sort_order);
    }

    table
}

fn virtualized_table_columns(sortable: bool) -> Vec<liora_components::TableColumn> {
    let columns = vec![
        liora_components::TableColumn::new("date", "日期").width_sm(),
        liora_components::TableColumn::new("name", "客户").width_sm(),
        liora_components::TableColumn::new("region", "区域").width_sm(),
        liora_components::TableColumn::new("amount", "金额")
            .width_sm()
            .align(liora_components::TableAlign::Right),
        liora_components::TableColumn::new("status", "状态")
            .width_sm()
            .align(liora_components::TableAlign::Center),
        liora_components::TableColumn::new("action", "操作")
            .width_sm()
            .align(liora_components::TableAlign::Right),
    ];
    if sortable {
        columns
            .into_iter()
            .map(|column| column.sortable())
            .collect()
    } else {
        columns
    }
}

fn virtualized_table_cell(row: usize, key: &SharedString, reverse: bool) -> gpui::AnyElement {
    let index = if reverse { 9_999 - row } else { row };
    match key.as_ref() {
        "date" => Text::new(format!("2026-06-{:02}", index % 28 + 1)).into_any_element(),
        "name" => Text::new(format!("客户 #{:04}", index + 1))
            .bold()
            .into_any_element(),
        "region" => Text::new(["华东", "华南", "华北", "西南"][index % 4]).into_any_element(),
        "amount" => Text::new(format!(
            "¥{:>6.2}",
            (1_000 + index * 17 % 90_000) as f32 / 10.0
        ))
        .into_any_element(),
        "status" => table_status_tag(["已完成", "进行中", "待处理"][index % 3]).into_any_element(),
        "action" => Button::new("查看").primary().small().into_any_element(),
        _ => Text::new("-").into_any_element(),
    }
}

struct DocsCodeEditorLanguageSample {
    language: CodeLanguage,
    source: &'static str,
}

const DOCS_CODE_EDITOR_LANGUAGE_SAMPLES: &[DocsCodeEditorLanguageSample] = &[
    DocsCodeEditorLanguageSample {
        language: CodeLanguage::Sql,
        source: r#"select component, count(*) as usage_count
from ui_events
where created_at >= now() - interval '30 days'
group by component
order by usage_count desc;
"#,
    },
    DocsCodeEditorLanguageSample {
        language: CodeLanguage::Shell,
        source: r#"#!/usr/bin/env bash
set -euo pipefail
cargo test -p liora-components code_editor
"#,
    },
    DocsCodeEditorLanguageSample {
        language: CodeLanguage::Xml,
        source: r#"<?xml version="1.0" encoding="UTF-8"?>
<layout name="docs">
  <sidebar width="280" />
  <content scrollable="true" />
</layout>
"#,
    },
    DocsCodeEditorLanguageSample {
        language: CodeLanguage::Toml,
        source: r#"[editor]
language = "rust"
theme_name = "One Dark"
height_px = 360

[options]
line_numbers = true
"#,
    },
    DocsCodeEditorLanguageSample {
        language: CodeLanguage::Yaml,
        source: r#"name: liora
features:
  - native-gpui
  - tree-sitter
  - zed-theme
"#,
    },
    DocsCodeEditorLanguageSample {
        language: CodeLanguage::Conf,
        source: r#"[liora]
theme=system
locale=zh-CN

[updates]
auto_check=true
"#,
    },
];

const DOCS_CODE_EDITOR_RUST_SAMPLE: &str = r#"fn main() {
    println!("Hello Liora");
}
"#;

const DOCS_CODE_EDITOR_TS_SAMPLE: &str = r#"export function run(value: number) {
  return value.toString()
}
"#;

const DOCS_CODE_EDITOR_CONFIG_SAMPLE: &str = r#"use liora_components::{CodeEditor, CodeEditorOptions};

let options = CodeEditorOptions::default();
// Read-only editors still support selection, copy, scroll and hover.
"#;

const DOCS_CODE_EDITOR_THEME_SAMPLE: &str = r#"use liora_components::{
    CodeEditorHighlightTheme, CodeEditorOptions, CodeEditorWhitespaceMode,
};

let options = CodeEditorOptions {
    current_line_highlight: true,
    rulers: true,
    whitespace: CodeEditorWhitespaceMode::Boundary,
    ..CodeEditorOptions::default()
};
"#;
const DOCS_CODE_EDITOR_CONFIG_FILE_TOML: &str = r##"language = "rust"
theme = "one-dark"
font_size_px = 16
font_weight = 500
line_height_px = 26
height_px = 320
tab_size = 2
soft_tabs = true

[options]
header = true
status_bar = true
line_numbers = true
current_line_highlight = true
indent_guides = true
rulers = true
ruler_column = 72
whitespace = "boundary"
completion_limit = 4
diagnostics_limit = 4

[layout]
gutter_width_px = 72
content_padding_x_px = 18
row_padding_y_px = 2
viewport_padding_y_px = 18
header_padding_x_px = 18
header_padding_y_px = 10
header_gap_px = 16
panel_padding_x_px = 18
panel_padding_y_px = 10
panel_gap_px = 6

[appearance]
surface = "#0f172aff"
chrome_surface = "#111827ff"
gutter_surface = "#0b1220ff"
border = "#334155ff"
text = "#e5e7ebff"
muted_text = "#94a3b8ff"
caret = "#38bdf8ff"
selection = "#2563eb52"
current_line = "#1e293bff"
ruler = "#475569b8"
whitespace = "#64748b94"
warning = "#facc15ff"
error = "#fb7185ff"

[appearance.syntax.keyword]
color = "#ff79c6ff"
font_style = "italic"

[appearance.syntax.string]
color = "#a7f3d0ff"
"##;

const DOCS_CODE_EDITOR_CONFIG_FILE_PREVIEW: &str = r#"// This preview is rendered with the TOML shown above.
// Change font_size_px, height_px, line_height_px, tab_size, row_padding_y_px or content_padding_x_px, then explicitly reload/apply the config.

pub struct EditorConfigPreview {
    label: &'static str,
    font_size_px: u32,
    row_padding_y_px: u32,
}

impl EditorConfigPreview {
    pub fn render(&self) {
        println!("{} uses {}px code text", self.label, self.font_size_px);
    }
}
"#;

const DOCS_CODE_EDITOR_ADVANCED_LAYOUT_SAMPLE: &str = r#"pub fn build_panel() {
    let root = Shell::new()
        .sidebar(|sidebar| {
            sidebar
                .brand("Liora")
                .item("CodeEditor")
                .item("Diagnostics")
        })
        .content(|cx| {
            CodeEditor::new("fn main() {}", cx)
                .line_height_units(32.0)
                .indent_guides(true)
        });
}
"#;

const DOCS_CODE_EDITOR_FOLDING_SAMPLE: &str = r#"pub struct Workspace {
    name: String,
}

impl Workspace {
    pub fn open(path: &str) -> Self {
        Self {
            name: path.to_string(),
        }
    }

    pub fn render(&self) {
        println!("{}", self.name);
    }
}

mod tests {
    #[test]
    fn opens_workspace() {
        let workspace = Workspace::open("liora");
        assert_eq!(workspace.name, "liora");
    }
}
"#;
const DOCS_HORIZONTAL_STEPS: &[(&str, &str)] =
    &[("01", "Discover"), ("02", "Design"), ("03", "Build")];
const DOCS_HORIZONTAL_FLOW: &[&str] = &["Input", "Validate", "Transform", "Export"];
const DOCS_HORIZONTAL_LANES: &[(&str, &str)] = &[
    ("Inbox", "8 tasks"),
    ("Ready", "5 tasks"),
    ("Doing", "3 tasks"),
    ("Done", "12 tasks"),
];

fn docs_horizontal_step_card(index: usize) -> AnyElement {
    let (number, label) = DOCS_HORIZONTAL_STEPS[index];
    div()
        .w(px(132.0))
        .h(px(72.0))
        .rounded_lg()
        .border_1()
        .border_color(rgb(0xdbeafe))
        .bg(rgb(0xeff6ff))
        .p_3()
        .flex()
        .flex_col()
        .justify_between()
        .child(
            Text::new(number)
                .size(px(12.0))
                .text_color(rgb(0x2563eb).into()),
        )
        .child(Text::new(label).bold().text_color(rgb(0x1e3a8a).into()))
        .into_any_element()
}

fn docs_horizontal_flow_card(index: usize) -> AnyElement {
    div()
        .w(px(144.0))
        .h(px(68.0))
        .rounded_lg()
        .border_1()
        .border_color(rgb(0xe2e8f0))
        .bg(rgb(0xffffff))
        .p_3()
        .child(Text::new(DOCS_HORIZONTAL_FLOW[index]).bold())
        .into_any_element()
}

fn docs_horizontal_lane_card(index: usize) -> AnyElement {
    let (label, desc) = DOCS_HORIZONTAL_LANES[index];
    div()
        .w(px(156.0))
        .h(px(92.0))
        .rounded_lg()
        .border_1()
        .border_color(rgb(0xe2e8f0))
        .bg(rgb(0xffffff))
        .p_3()
        .flex()
        .flex_col()
        .gap_2()
        .child(Text::new(label).bold())
        .child(
            Text::new(desc)
                .size(px(12.0))
                .text_color(rgb(0x64748b).into()),
        )
        .into_any_element()
}

fn docs_virtualized_list(cx: &mut Context<VirtualizedList>, draggable: bool) -> VirtualizedList {
    let count = if draggable { 48 } else { 1_000 };
    let mut list = VirtualizedList::new(count, cx, move |index, _window, _cx| {
        div()
            .flex()
            .items_center()
            .justify_between()
            .p_3()
            .rounded(px(8.0))
            .border_1()
            .border_color(rgb(0xe5e7eb))
            .child(
                Space::new()
                    .vertical()
                    .gap_xs()
                    .child(
                        Text::new(format!(
                            "{} #{:04}",
                            if draggable { "Task" } else { "Row" },
                            index + 1
                        ))
                        .bold(),
                    )
                    .child(Text::new(if draggable {
                        "Drag this row to reorder visible data."
                    } else {
                        "Rendered inside the native virtual viewport."
                    })),
            )
            .child(DocTag::new(if index % 2 == 0 { "even" } else { "odd" }).info())
            .into_any_element()
    });

    list.set_height(Some(px(320.0)));
    list.set_item_spacing(px(12.0));
    list.measure_all_items_for_scrollbar();
    if draggable {
        list.set_draggable(true);
        list.set_on_reorder(|from, to, _, _| {
            toast_success!("VirtualizedList reordered: {} -> {}", from + 1, to + 1);
        });
    }
    list
}

fn docs_virtualized_tree(cx: &mut Context<VirtualizedTree>, checkable: bool) -> VirtualizedTree {
    let mut tree = VirtualizedTree::new(docs_virtualized_tree_data(), cx)
        .height(px(360.0))
        .row_height(px(36.0))
        .default_expanded_keys(if checkable {
            vec!["dept-1".into(), "dept-1-team-1".into()]
        } else {
            vec!["dept-0".into(), "dept-0-team-0".into()]
        });

    if checkable {
        tree = tree
            .show_checkbox(true)
            .multiple(true)
            .default_selected_keys(vec!["dept-1-team-1-member-3".into()])
            .on_node_click(|id, _, _| {
                toast_success!("VirtualizedTree selected: {}", id);
            });
    }

    tree
}

fn docs_carousel_basic() -> impl IntoElement {
    Carousel::new(vec![
        CarouselItem::new("Native Rust UI")
            .description("Pure GPUI rendering with Liora components.")
            .accent(rgb(0x2563eb).into()),
        CarouselItem::new("Charts & Dashboards")
            .description("Native chart primitives for desktop apps.")
            .accent(rgb(0x16a34a).into()),
    ])
    .id("docs-carousel-basic")
    .height(px(240.0))
}

fn docs_carousel_custom() -> impl IntoElement {
    Carousel::new(vec![
        CarouselItem::new("Custom content")
            .description("The slot below is another Liora element.")
            .accent(rgb(0xf97316).into())
            .content(
                Flex::new()
                    .row()
                    .center()
                    .rounded_pill()
                    .bg(rgb(0xfff7ed).into())
                    .padding_x_units(12.0)
                    .padding_y_px(4.0)
                    .text_sm()
                    .text_color(rgb(0x9a3412).into())
                    .child("Composable slot"),
            ),
    ])
    .id("docs-carousel-custom")
    .show_arrows(false)
    .hide_indicators()
}

fn docs_code_block_basic() -> impl IntoElement {
    DocCodeBlock::new("cargo run -p liora-docs")
        .shell()
        .copyable(true)
        .selectable(true)
}

fn docs_code_block_language() -> impl IntoElement {
    DocCodeBlock::new(r#"fn main() { println!("Liora"); }"#)
        .language("rust")
        .copyable(true)
}

fn docs_code_block_theme() -> impl IntoElement {
    Space::new()
        .vertical()
        .gap_md()
        .child(
            DocCodeBlock::new("cargo run -p liora-docs")
                .shell()
                .auto_theme(),
        )
        .child(
            DocCodeBlock::new(r#"fn main() { println!("Liora"); }"#)
                .rust()
                .github_dark_theme(),
        )
        .child(
            DocCodeBlock::new("[package]\nname = \"liora\"")
                .toml()
                .highlighter(CodeHighlighter::Syntect)
                .theme(CodeTheme::Nord)
                .selectable(true),
        )
}

fn docs_code_block_inline() -> impl IntoElement {
    Flex::new()
        .row()
        .wrap()
        .align_center()
        .gap_sm()
        .child(Text::new("Run").sm())
        .child(DocCodeBlock::new("cargo check").shell().inline())
        .child(Text::new("before publishing docs snippets.").sm())
}

fn docs_qr_code_decode_upload() -> Upload {
    Upload::new()
        .accept(".png,.jpg,.jpeg,.gif,.bmp,.webp,image/*")
        .limit(1)
        .button_text("选择二维码图片")
        .tip("选择本地图片后自动调用 QrCode::decode_file")
        .width_lg()
        .files([UploadFile::new("qr-sample", "release-qr.png")
            .status(UploadStatus::Ready)
            .description("等待选择本地二维码图片")])
}

fn docs_qr_code_decode_demo(upload: Entity<Upload>) -> impl IntoElement {
    Space::new().vertical().gap_md().child(upload).child(
        Flex::new()
            .column()
            .gap_px(4.0)
            .padding_md()
            .rounded_units(12.0)
            .border()
            .child(Text::new("识别结果").sm().bold())
            .child(Text::new("选择图片后会显示二维码内容、纠错等级和版本。").sm()),
    )
}

fn docs_input_tag_basic(
    cx: &mut Context<liora_components::InputTag>,
) -> liora_components::InputTag {
    liora_components::InputTag::new(vec!["Rust", "GPUI", "Liora"], cx).placeholder("Add skill")
}

fn docs_input_tag_limited(
    cx: &mut Context<liora_components::InputTag>,
) -> liora_components::InputTag {
    liora_components::InputTag::new(vec!["Design", "Docs"], cx)
        .placeholder("Max 4")
        .max_tags(4)
}

fn docs_input_tag_duplicates(
    cx: &mut Context<liora_components::InputTag>,
) -> liora_components::InputTag {
    liora_components::InputTag::new(vec!["blue", "blue"], cx)
        .allow_duplicates(true)
        .placeholder("Duplicates allowed")
}

fn docs_mention_people(cx: &mut Context<liora_components::Mention>) -> liora_components::Mention {
    liora_components::Mention::new(
        vec![
            liora_components::MentionItem::new("alice", "Alice Chen").description("Design systems"),
            liora_components::MentionItem::new("bob", "Bob Smith")
                .description("Release engineering"),
            liora_components::MentionItem::new("carol", "Carol Li")
                .description("Docs and examples"),
            liora_components::MentionItem::new("dora", "Dora Wang")
                .description("Quality assurance"),
        ],
        cx,
    )
    .placeholder("Type @ to mention a teammate")
    .on_select(|item, _, _| toast_info!("Mention {}", item.label))
}

fn docs_mention_issues(cx: &mut Context<liora_components::Mention>) -> liora_components::Mention {
    liora_components::Mention::new(
        vec![
            liora_components::MentionItem::new("128", "#128 Improve chart hover"),
            liora_components::MentionItem::new("142", "#142 Package smoke scripts"),
            liora_components::MentionItem::new("176", "#176 Add TreeSelect"),
            liora_components::MentionItem::new("201", "#201 Polish docs navigation"),
        ],
        cx,
    )
    .trigger('#')
    .placeholder("Type # to reference an issue")
    .max_suggestions(4)
}

fn docs_mention_disabled(cx: &mut Context<liora_components::Mention>) -> liora_components::Mention {
    liora_components::Mention::new(
        vec![liora_components::MentionItem::new("alice", "Alice Chen")],
        cx,
    )
    .placeholder("Disabled mention")
    .disabled(true)
}

fn docs_tree_select_nodes() -> Vec<TreeSelectNode> {
    vec![
        TreeSelectNode::new("guide", "Guide")
            .child(TreeSelectNode::new("overview", "Overview"))
            .child(TreeSelectNode::new("quick_start", "Quick Start")),
        TreeSelectNode::new("components", "Components")
            .child(TreeSelectNode::new("button", "Button"))
            .child(TreeSelectNode::new("internal", "Internal Draft")),
        TreeSelectNode::new("charts", "Charts")
            .child(TreeSelectNode::new("line_chart", "LineChart"))
            .child(TreeSelectNode::new("ring_chart", "RingChart")),
    ]
}

fn docs_tree_select_single(cx: &mut Context<TreeSelect>) -> TreeSelect {
    TreeSelect::new(docs_tree_select_nodes(), cx)
        .placeholder("Choose documentation page")
        .selected(["quick_start"])
}

fn docs_tree_select_multiple(cx: &mut Context<TreeSelect>) -> TreeSelect {
    TreeSelect::new(docs_tree_select_nodes(), cx)
        .multiple(true)
        .selected(["button", "line_chart"])
        .disabled_keys(["internal"])
}

fn docs_tree_select_filterable(cx: &mut Context<TreeSelect>) -> TreeSelect {
    TreeSelect::new(docs_tree_select_nodes(), cx)
        .filterable(true)
        .placeholder("Search docs tree")
}

fn docs_watermark_surface(text: &'static str) -> impl IntoElement {
    Flex::new()
        .height_units(160.0)
        .padding_md()
        .rounded_units(12.0)
        .border()
        .child(Text::new(text))
}

fn docs_watermark_cover() -> impl IntoElement {
    Watermark::new(
        docs_watermark_surface("Internal report"),
        "LIORA CONFIDENTIAL",
    )
    .density(3, 4)
    .opacity(0.18)
}

fn docs_watermark_header() -> impl IntoElement {
    Watermark::new(docs_watermark_surface("Preview asset"), "PREVIEW")
        .header()
        .density(1, 3)
        .color(rgb(0x2563eb).into())
        .opacity(0.24)
}

fn docs_watermark_custom() -> impl IntoElement {
    Watermark::new(docs_watermark_surface("Design draft"), "DRAFT")
        .density(4, 5)
        .gap(px(72.0), px(48.0))
        .color(rgb(0xf97316).into())
        .opacity(0.22)
        .rotate(-32.0)
}

fn docs_timer_result() -> impl IntoElement {
    let timer = Timer::count_down(
        std::time::Duration::from_secs(300),
        std::time::Duration::from_secs(84),
    );
    let snapshot = timer.snapshot();

    Flex::new()
        .column()
        .gap_md()
        .child(
            timer
                .title("Deploy window")
                .display_unit(TimerUnit::Minutes),
        )
        .child(
            Flex::new()
                .row()
                .wrap()
                .gap_sm()
                .child(DocTag::new(format!(
                    "elapsed: {:.0}s",
                    snapshot.elapsed_as(TimerUnit::Seconds)
                )))
                .child(DocTag::new(format!(
                    "remaining: {:.1}m",
                    snapshot
                        .remaining_as(TimerUnit::Minutes)
                        .unwrap_or_default()
                )))
                .child(DocTag::new(format!("finished: {}", snapshot.finished))),
        )
}

fn docs_tour_launcher(
    label: &'static str,
    description: &'static str,
    starter: fn(&mut App),
) -> impl IntoElement {
    Space::new()
        .vertical()
        .gap_md()
        .child(Text::new(description).sm())
        .child(Button::new(label).primary().on_click(move |_, _, cx| {
            starter(cx);
        }))
}

fn docs_middle_tour(cx: &mut App) {
    Tour::new(vec![
        TourStep::new("第一步", "介绍入口。"),
        TourStep::new("第二步", "当前步骤前后按钮都可用。"),
        TourStep::new("第三步", "结束引导。"),
    ])
    .active_index(1)
    .previous_text("上一步")
    .next_text("下一步")
    .finish_text("完成")
    .show(cx);
}

fn docs_no_mask_tour(cx: &mut App) {
    Tour::new(vec![
        TourStep::new("透明遮罩", "Tour 仍然在顶层浮动，但不显示半透明遮罩。")
            .placement(TourPlacement::Center),
    ])
    .show_mask(false)
    .close_on_click_outside(true)
    .finish_text("完成")
    .show(cx);
}

fn docs_close_policy_tour(cx: &mut App) {
    Tour::new(vec![
        TourStep::new("确认引导", "ESC 和外部点击都不会关闭。"),
        TourStep::new("显式完成", "用户需要点击关闭图标或完成按钮。"),
    ])
    .close_on_escape(false)
    .close_on_click_outside(false)
    .finish_text("我已了解")
    .show(cx);
}

fn docs_tray_residency() -> impl IntoElement {
    Flex::new()
        .column()
        .gap_md()
        .child(docs_status_row("驻留模式", "enabled", rgb(0x16a34a).into()))
        .child(docs_status_row("托盘可见", "true", rgb(0x2563eb).into()))
        .child(docs_status_row(
            "关闭窗口",
            "hide-to-tray",
            rgb(0xf97316).into(),
        ))
}

fn docs_preview_tray_menu() -> Vec<TrayMenuItemSpec> {
    vec![
        TrayMenuItemSpec::action("Show Window", TrayCommand::Show),
        TrayMenuItemSpec::action("Hide Window", TrayCommand::Hide),
        TrayMenuItemSpec::check(
            "Keep Running in Tray",
            TrayCommand::Custom("resident-enabled".into()),
            true,
        ),
        TrayMenuItemSpec::separator(),
        TrayMenuItemSpec::submenu(
            "Icon State",
            vec![
                TrayMenuItemSpec::action("Default", TrayCommand::SetIcon("default".into())),
                TrayMenuItemSpec::action("Syncing", TrayCommand::SetIcon("syncing".into())),
                TrayMenuItemSpec::action("Error", TrayCommand::SetIcon("error".into())),
            ],
        ),
        TrayMenuItemSpec::separator(),
        TrayMenuItemSpec::action("Quit", TrayCommand::Quit),
    ]
}

fn docs_tray_install() -> impl IntoElement {
    Space::new()
        .vertical()
        .gap_md()
        .child(Text::new("TrayConfig::new(\"liora-gallery\")").sm().bold())
        .child(Text::new("tooltip + app-owned icon + app-owned menu").sm())
        .child(docs_tray_menu_preview(docs_preview_tray_menu()))
}

fn docs_tray_dynamic_icon() -> impl IntoElement {
    Flex::new()
        .row()
        .wrap()
        .gap_sm()
        .child(docs_icon_chip("default", rgb(0x2563eb).into()))
        .child(docs_icon_chip("syncing", rgb(0xf97316).into()))
        .child(docs_icon_chip("error", rgb(0xdc2626).into()))
        .child(DocTag::new(TrayCommand::SetIcon("syncing".into()).id()).round(true))
}

fn docs_tray_checkbox() -> impl IntoElement {
    let items = vec![
        TrayMenuItemSpec::check(
            "托盘图标点击时自动显示主窗口",
            TrayCommand::Custom("auto-show".into()),
            true,
        ),
        TrayMenuItemSpec::check(
            "静音通知",
            TrayCommand::Custom("mute-notifications".into()),
            false,
        ),
    ];
    docs_tray_menu_preview(items)
}

fn docs_tray_close_confirm() -> impl IntoElement {
    Flex::new()
        .column()
        .gap_md()
        .child(docs_close_action(TrayCloseAction::ExitProcess))
        .child(docs_close_action(TrayCloseAction::HideToTray))
        .child(docs_close_action(TrayCloseAction::Ask))
}

fn docs_tray_nested_menu() -> impl IntoElement {
    let items = vec![TrayMenuItemSpec::submenu(
        "项目",
        vec![
            TrayMenuItemSpec::action("打开最近项目", TrayCommand::Custom("open-recent".into())),
            TrayMenuItemSpec::submenu(
                "工作区",
                vec![TrayMenuItemSpec::submenu(
                    "生产环境",
                    vec![
                        TrayMenuItemSpec::action(
                            "打开仪表盘",
                            TrayCommand::Custom("workspace-prod-dashboard".into()),
                        ),
                        TrayMenuItemSpec::action(
                            "打开日志",
                            TrayCommand::Custom("workspace-prod-logs".into()),
                        ),
                    ],
                )],
            ),
        ],
    )];
    docs_tray_menu_preview(items)
}

fn docs_status_row(label: &'static str, value: &'static str, color: Hsla) -> impl IntoElement {
    Flex::new()
        .row()
        .align_center()
        .justify_between()
        .gap_md()
        .padding_md()
        .rounded_units(12.0)
        .border()
        .child(Text::new(label).sm())
        .child(
            Flex::new()
                .padding_x_px(10.0)
                .padding_y_px(3.0)
                .rounded_pill()
                .bg(color)
                .text_color(gpui::white())
                .text_xs()
                .child(value),
        )
}

fn docs_icon_chip(label: &'static str, color: Hsla) -> impl IntoElement {
    Flex::new()
        .row()
        .align_center()
        .gap_sm()
        .padding_md()
        .rounded_pill()
        .border()
        .child(Icon::new(IconName::Circle).size_units(14.0).color(color))
        .child(Text::new(label).sm())
}

fn docs_close_action(action: TrayCloseAction) -> impl IntoElement {
    let (label, value, color) = match action {
        TrayCloseAction::Ask => ("询问用户", "Ask", rgb(0x64748b).into()),
        TrayCloseAction::ExitProcess => ("关闭进程", "ExitProcess", rgb(0xdc2626).into()),
        TrayCloseAction::HideToTray => ("隐藏到托盘", "HideToTray", rgb(0x16a34a).into()),
    };
    docs_status_row(label, value, color)
}

fn docs_tray_menu_preview(items: Vec<TrayMenuItemSpec>) -> impl IntoElement {
    Flex::new()
        .column()
        .gap_sm()
        .padding_md()
        .rounded_units(14.0)
        .border()
        .children(
            items
                .iter()
                .flat_map(|item| docs_tray_menu_rows(item, 0))
                .collect::<Vec<_>>(),
        )
}

fn docs_tray_menu_rows(item: &TrayMenuItemSpec, depth: usize) -> Vec<AnyElement> {
    match item {
        TrayMenuItemSpec::Action {
            label,
            command,
            enabled,
        } => vec![docs_tray_menu_row(
            depth,
            label,
            command.id(),
            *enabled,
            IconName::MousePointerClick,
        )],
        TrayMenuItemSpec::Check {
            label,
            command,
            checked,
            enabled,
        } => vec![docs_tray_menu_row(
            depth,
            label,
            format!("{} · checked={checked}", command.id()),
            *enabled,
            IconName::Check,
        )],
        TrayMenuItemSpec::Submenu {
            label,
            enabled,
            children,
        } => {
            let mut rows = vec![docs_tray_menu_row(
                depth,
                label,
                "submenu".to_string(),
                *enabled,
                IconName::ChevronRight,
            )];
            rows.extend(
                children
                    .iter()
                    .flat_map(|child| docs_tray_menu_rows(child, depth + 1)),
            );
            rows
        }
        TrayMenuItemSpec::Separator => vec![
            Flex::new()
                .height_units(1.0)
                .bg(rgb(0xe2e8f0).into())
                .into_any_element(),
        ],
    }
}

fn docs_tray_menu_row(
    depth: usize,
    label: &str,
    command: String,
    enabled: bool,
    icon: IconName,
) -> AnyElement {
    Flex::new()
        .row()
        .align_center()
        .justify_between()
        .gap_md()
        .padding_x_px(12.0 + depth as f32 * 18.0)
        .padding_y_px(7.0)
        .rounded_units(10.0)
        .child(
            Flex::new()
                .row()
                .align_center()
                .gap_sm()
                .child(Icon::new(icon).size_units(14.0))
                .child(Text::new(label.to_string()).sm()),
        )
        .child(
            Text::new(if enabled {
                command
            } else {
                "disabled".to_string()
            })
            .sm()
            .text_color(rgb(0x64748b).into()),
        )
        .into_any_element()
}

fn docs_paragraph_wrapped() -> impl IntoElement {
    Paragraph::with_text(
        "Liora Paragraph renders prose as one selectable native text flow. This long paragraph intentionally wraps across multiple visual lines, so dragging from the first visual line into later visual lines should keep one continuous highlighted selection range.",
    )
}

fn docs_typography_paragraph(cx: &mut Context<LiveDemoContent>) -> impl IntoElement {
    let theme = cx.global::<Config>().theme.clone();
    Paragraph::new()
        .child(Text::new("Liora UI is a professional "))
        .child(
            Text::new("desktop UI library")
                .bold()
                .text_color(theme.primary.base),
        )
        .child(Text::new(" for Rust, built on top of ").text_color(theme.info.base))
        .child(Text::new("GPUI").italic().bg(theme.neutral.hover))
        .child(Text::new(". Inline "))
        .child(Text::new("code").code_style(&theme))
        .child(Text::new(" stays in the same wrapped paragraph."))
}

fn docs_selectable_text_group(cx: &mut Context<LiveDemoContent>) -> impl IntoElement {
    let theme = cx.global::<Config>().theme.clone();
    SelectableTextGroup::new()
        .id("docs-selectable-text-group-basic")
        .title(Title::new("Release notes").h2())
        .paragraph(
            Paragraph::new()
                .child(Text::new("Combine "))
                .child(Text::new("Text").code_style(&theme))
                .child(Text::new(" and "))
                .child(Text::new("Paragraph").code_style(&theme))
                .child(Text::new(" blocks in one native selection surface.")),
        )
        .paragraph(Paragraph::with_text(
            "Drag from the heading into this paragraph; selection and copy should cross block boundaries as one document-like range.",
        ))
}

fn docs_product_menu(id: &'static str) -> NavigationMenu {
    NavigationMenu::new()
        .id(id)
        .mode(NavigationMenuMode::Vertical)
        .default_active("dashboard")
        .item("dashboard", "Dashboard", Some(IconName::LayoutDashboard))
        .item("components", "Components", Some(IconName::Component))
        .item("releases", "Releases", Some(IconName::Rocket))
        .item("settings", "Settings", Some(IconName::Settings))
}

fn docs_inspector_menu(id: &'static str) -> NavigationMenu {
    NavigationMenu::new()
        .id(id)
        .mode(NavigationMenuMode::Vertical)
        .default_active("layout")
        .item("layout", "Layout", Some(IconName::PanelRight))
        .item("tokens", "Tokens", Some(IconName::Palette))
        .item("events", "Events", Some(IconName::Activity))
}

fn docs_compact_menu(id: &'static str) -> NavigationMenu {
    NavigationMenu::new()
        .id(id)
        .mode(NavigationMenuMode::Vertical)
        .default_active("overview")
        .item("overview", "Overview", Some(IconName::BookOpen))
        .item("authoring", "Authoring", Some(IconName::PencilLine))
        .item("release", "Release", Some(IconName::Rocket))
}

fn docs_workspace_menu(id: &'static str) -> NavigationMenu {
    NavigationMenu::new()
        .id(id)
        .mode(NavigationMenuMode::Vertical)
        .default_active("dashboard")
        .item("dashboard", "Dashboard", Some(IconName::LayoutDashboard))
        .item("projects", "Projects", Some(IconName::Blocks))
        .item("components", "Components", Some(IconName::Component))
        .item("settings", "Settings", Some(IconName::Settings))
}

fn docs_long_workspace_menu(id: &'static str) -> NavigationMenu {
    NavigationMenu::new()
        .id(id)
        .mode(NavigationMenuMode::Vertical)
        .default_active("overview")
        .item("overview", "Overview", Some(IconName::LayoutDashboard))
        .item("activity", "Activity", Some(IconName::Activity))
        .item("inbox", "Inbox", Some(IconName::Inbox))
        .item("calendar", "Calendar", Some(IconName::CalendarDays))
        .item("files", "Files", Some(IconName::Files))
        .item("components", "Components", Some(IconName::Component))
        .item("packages", "Packages", Some(IconName::Package))
        .item("experiments", "Experiments", Some(IconName::FlaskConical))
        .item("analytics", "Analytics", Some(IconName::ChartNoAxesColumn))
        .item("reports", "Reports", Some(IconName::FileText))
        .item("automations", "Automations", Some(IconName::Bot))
        .item("integrations", "Integrations", Some(IconName::Plug))
        .item("members", "Members", Some(IconName::Users))
        .item("billing", "Billing", Some(IconName::CreditCard))
        .item("support", "Support", Some(IconName::MessagesSquare))
        .item("settings", "Settings", Some(IconName::Settings))
}

fn docs_icon_rail_menu(id: &'static str) -> NavigationMenu {
    NavigationMenu::new()
        .id(id)
        .mode(NavigationMenuMode::Vertical)
        .default_active("home")
        .collapse(true)
        .item("home", "Home", Some(IconName::House))
        .item("search", "Search", Some(IconName::Search))
        .item("inbox", "Inbox", Some(IconName::Inbox))
        .item("settings", "Settings", Some(IconName::Settings))
}

fn docs_shell_minimal_demo(theme: &Theme) -> AnyElement {
    Card::new(
        Flex::new().height_units(300.0).overflow_hidden().child(
            Shell::new(
                Space::new()
                    .vertical()
                    .gap_md()
                    .child(Title::new("Embedded surface").h4())
                    .child(Text::new(
                        "Keep consistent shell background, padding, and overlay policy.",
                    ))
                    .child(Button::new("Run preview").primary()),
            )
            .id("docs-shell-minimal-live")
            .main_padding_units(24.0)
            .main_background(theme.neutral.card)
            .main_rounded_units(18.0)
            .overlay(Text::new("Overlay slot").xs())
            .overlay_position(liora_components::ShellOverlayPosition::BottomRight)
            .overlay_inset_units(18.0)
            .background(theme.neutral.body),
        ),
    )
    .no_shadow()
    .into_any_element()
}

fn docs_sidebar_custom_slots_demo(theme: &Theme) -> AnyElement {
    Card::new(
        Flex::new()
            .height_units(336.0)
            .row()
            .overflow_hidden()
            .child(
                Sidebar::new()
                    .id("docs-sidebar-custom-slots-live")
                    .expanded_width_units(320.0)
                    .header_padding_units(14.0)
                    .content_padding_units(12.0)
                    .footer_padding_units(14.0)
                    .gap_units(10.0)
                    .background(theme.warning.light_9)
                    .border(false)
                    .rounded_units(20.0)
                    .header(
                        Space::new()
                            .gap_sm()
                            .child(Icon::new(IconName::Rocket).size_units(20.0))
                            .child(Text::new("Release cockpit").bold()),
                    )
                    .children([
                        docs_quick_stat("Open PRs", "12"),
                        docs_quick_stat("Queued jobs", "7"),
                        docs_quick_stat("Warnings", "3"),
                    ])
                    .footer(
                        Space::new()
                            .vertical()
                            .gap_sm()
                            .child(Text::new("Custom footer slot").xs().bold())
                            .child(Button::new("Review release").small().primary()),
                    ),
            ),
    )
    .no_shadow()
    .into_any_element()
}

fn docs_quick_stat(label: &'static str, value: &'static str) -> impl IntoElement {
    Space::new()
        .gap_sm()
        .child(Text::new(label).xs())
        .child(Text::new(value).bold())
}

fn docs_scrollbar_basic_demo(
    cx: &mut Context<liora_components::Scrollbar>,
) -> liora_components::Scrollbar {
    liora_components::Scrollbar::new(cx, |_, cx| {
        let theme = cx.global::<Config>().theme.clone();
        Flex::new()
            .column()
            .gap_md()
            .padding_md()
            .children((1..=32).map(move |i| {
                Flex::new()
                    .row()
                    .align_center()
                    .justify_between()
                    .padding_sm()
                    .rounded_units(4.0)
                    .bg(if i % 2 == 0 {
                        theme.neutral.hover
                    } else {
                        theme.neutral.card
                    })
                    .child(Text::new(format!("Scrollable line {:02}", i)))
                    .child(DocTag::new(if i % 3 == 0 { "active" } else { "idle" }).info())
            }))
            .into_any_element()
    })
    .height(220.0)
}

fn docs_scrollbar_cards_demo(
    cx: &mut Context<liora_components::Scrollbar>,
) -> liora_components::Scrollbar {
    liora_components::Scrollbar::new(cx, |_, _| {
        Space::new()
            .vertical()
            .gap_md()
            .children((1..=12).map(|i| {
                Card::new(
                    Space::new()
                        .vertical()
                        .gap_xs()
                        .child(Text::new(format!("Workflow card #{:02}", i)).bold())
                        .child(
                            Text::new(
                                "Complex component trees can live inside a Scrollbar viewport.",
                            )
                            .wrap(),
                        )
                        .child(
                            Space::new()
                                .gap_xs()
                                .wrap()
                                .child(DocTag::new("scroll").success())
                                .child(DocTag::new("native").info())
                                .child(DocTag::new("gpui").warning()),
                        ),
                )
                .id(("workflow-card", i as usize))
                .no_shadow()
            }))
            .into_any_element()
    })
    .height(300.0)
}

fn docs_scrollbar_article_demo(
    cx: &mut Context<liora_components::Scrollbar>,
) -> liora_components::Scrollbar {
    liora_components::Scrollbar::new(cx, |_, _| {
        Space::new()
            .vertical()
            .gap_lg()
            .children((1..=8).map(|i| {
                Space::new()
                    .vertical()
                    .gap_xs()
                    .child(Text::new(format!("Section {}", i)).bold())
                    .child(Text::new("Long wrapped text remains selectable while the scrollbar reports a stable thumb height and position.").wrap())
            }))
            .into_any_element()
    })
    .height(260.0)
}

fn docs_scrollbar_compact_demo(
    cx: &mut Context<liora_components::Scrollbar>,
) -> liora_components::Scrollbar {
    liora_components::Scrollbar::new(cx, |_, _| {
        Space::new()
            .vertical()
            .gap_sm()
            .children((1..=18).map(|i| Text::new(format!("Compact item {}", i))))
            .into_any_element()
    })
    .height(120.0)
}

fn docs_accordion_basic_demo() -> liora_components::Accordion {
    liora_components::Accordion::new()
        .id("docs-accordion-basic-live")
        .default_open("account")
        .item_with_description(
            "account",
            "Account",
            "Sign-in, security, and notifications",
            |_, _| Text::new("Only one panel stays open in the default single mode."),
        )
        .item_with_description(
            "billing",
            "Billing",
            "Payment methods and invoices",
            |_, _| Text::new("Use Accordion for FAQ and settings sections."),
        )
}

fn docs_accordion_multiple_demo() -> liora_components::Accordion {
    liora_components::Accordion::new()
        .id("docs-accordion-multiple-live")
        .multiple()
        .default_open("status")
        .default_open("deploy")
        .item("status", "Service status", |_, _| {
            Text::new("Multiple panels can stay expanded.")
        })
        .item("deploy", "Deploy checks", |_, _| {
            Text::new("Good for checklists and audits.")
        })
}

fn docs_accordion_states_demo() -> liora_components::Accordion {
    liora_components::Accordion::new()
        .id("docs-accordion-states-live")
        .large()
        .bordered(false)
        .default_open("enabled")
        .item("enabled", "Enabled item", |_, _| {
            Text::new("Large borderless rows work well in docs.")
        })
        .disabled_item("locked", "Disabled item", |_, _| {
            Text::new("Disabled panels do not toggle.")
        })
}

fn docs_titlebar_surface(theme: &Theme, titlebar: TitleBar) -> impl IntoElement {
    Flex::new()
        .w_full()
        .overflow_hidden()
        .rounded_units(14.0)
        .border()
        .border_color(theme.neutral.border)
        .bg(theme.neutral.card)
        .child(titlebar)
}

fn docs_titlebar_controls_right_demo(theme: &Theme) -> AnyElement {
    Card::new(docs_titlebar_surface(
        theme,
        TitleBar::new()
            .id("docs-titlebar-controls-right-live")
            .title("Liora Studio")
            .subtitle("Theme-aware native chrome")
            .icon(Icon::new(IconName::Sparkles).size_units(16.0))
            .height_units(62.0)
            .padding_x_units(20.0)
            .gap_units(12.0)
            .actions_gap_units(8.0)
            .background(theme.neutral.card)
            .border_color(theme.neutral.border)
            .title_color(theme.neutral.text_1)
            .subtitle_color(theme.neutral.text_3)
            .content_align(TitleBarContentAlign::Start)
            .window_controls_position(WindowControlsPosition::Right)
            .window_controls(true)
            .action(Button::new("Share").small())
            .action(Button::new("Deploy").small().primary()),
    ))
    .no_shadow()
    .into_any_element()
}

fn docs_titlebar_controls_left_demo(theme: &Theme) -> AnyElement {
    Card::new(docs_titlebar_surface(
        theme,
        TitleBar::new()
            .id("docs-titlebar-controls-left-live")
            .title("Inspector")
            .subtitle("Left controls + manual drag policy")
            .icon(Icon::new(IconName::SlidersHorizontal).size_units(16.0))
            .compact()
            .draggable(false)
            .background(theme.neutral.popover)
            .border_color(theme.neutral.border)
            .title_color(theme.neutral.text_1)
            .subtitle_color(theme.neutral.text_3)
            .content_align(TitleBarContentAlign::End)
            .window_controls_position(WindowControlsPosition::Left)
            .window_controls(true)
            .action(Button::new("Reset").small()),
    ))
    .no_shadow()
    .into_any_element()
}

fn docs_titlebar_command_demo(theme: &Theme) -> AnyElement {
    Card::new(docs_titlebar_surface(
        theme,
        TitleBar::new()
            .id("docs-titlebar-command-live")
            .title("Command shell")
            .subtitle("Centered slot")
            .leading(
                Space::new()
                    .gap_xs()
                    .child(
                        Icon::new(IconName::Circle)
                            .size_units(10.0)
                            .color(theme.success.base),
                    )
                    .child(Text::new("Online").xs().bold()),
            )
            .center(
                Space::new()
                    .gap_sm()
                    .child(
                        Icon::new(IconName::Search)
                            .size_units(14.0)
                            .color(theme.primary.base),
                    )
                    .child(Text::new("Search commands or files…").sm()),
            )
            .actions([
                Button::new("Inspect").small(),
                Button::new("Publish").small().primary(),
            ])
            .height_units(58.0)
            .padding_x_units(18.0)
            .gap_units(10.0)
            .actions_gap_units(8.0)
            .background(theme.neutral.card)
            .border_color(theme.neutral.border)
            .title_color(theme.neutral.text_1)
            .subtitle_color(theme.neutral.text_3)
            .content_align(TitleBarContentAlign::Center)
            .window_controls(false),
    ))
    .no_shadow()
    .into_any_element()
}

fn docs_titlebar_borderless_demo(theme: &Theme) -> AnyElement {
    Card::new(docs_titlebar_surface(
        theme,
        TitleBar::new()
            .id("docs-titlebar-borderless-live")
            .borderless()
            .border(false)
            .title("Preview canvas")
            .subtitle("Embedded toolbar")
            .height_units(46.0)
            .padding_x_units(16.0)
            .background(theme.primary.light_9)
            .border_color(theme.primary.light_7)
            .title_color(theme.neutral.text_1)
            .subtitle_color(theme.neutral.text_2)
            .window_controls(false)
            .actions([Button::new("Fit").small(), Button::new("Export").small()]),
    ))
    .no_shadow()
    .into_any_element()
}

fn docs_virtualized_tree_data() -> Vec<TreeNode> {
    (0..24)
        .map(|dept| {
            let mut node = TreeNode::new(
                format!("dept-{dept}"),
                format!("Department {:02}", dept + 1),
            );
            for team in 0..8 {
                let mut team_node = TreeNode::new(
                    format!("dept-{dept}-team-{team}"),
                    format!("Team {:02}-{:02}", dept + 1, team + 1),
                );
                for member in 0..16 {
                    team_node = team_node.child(TreeNode::new(
                        format!("dept-{dept}-team-{team}-member-{member}"),
                        format!("Member {:02}-{:02}-{:02}", dept + 1, team + 1, member + 1),
                    ));
                }
                node = node.child(team_node);
            }
            node
        })
        .collect()
}

fn demo_row(children: Vec<AnyElement>) -> AnyElement {
    Space::new()
        .wrap()
        .gap_sm()
        .children(children)
        .into_any_element()
}

fn spinner_live_grid(children: Vec<AnyElement>) -> AnyElement {
    div()
        .flex()
        .flex_wrap()
        .gap_3()
        .children(children)
        .into_any_element()
}

fn spinner_live_text(title: &'static str, detail: &'static str) -> impl IntoElement {
    div().flex_1().min_w(px(0.0)).child(
        Space::new()
            .vertical()
            .gap_xs()
            .child(Text::new(title).bold().nowrap())
            .child(Text::new(detail).xs().wrap()),
    )
}

fn spinner_live_card(
    title: &'static str,
    detail: &'static str,
    spinner: liora_components::Spinner,
    bg: Hsla,
    border: Hsla,
) -> AnyElement {
    div()
        .w(px(320.0))
        .min_h(px(84.0))
        .flex()
        .items_center()
        .gap_4()
        .rounded_lg()
        .border_1()
        .border_color(border)
        .bg(bg)
        .p_4()
        .child(spinner_live_text(title, detail))
        .child(div().flex_none().child(spinner))
        .into_any_element()
}

fn spinner_live_status_card(
    title: &'static str,
    detail: &'static str,
    color: u32,
    bg: Hsla,
    border: Hsla,
) -> AnyElement {
    div()
        .w(px(320.0))
        .min_h(px(84.0))
        .flex()
        .items_center()
        .gap_4()
        .rounded_lg()
        .border_1()
        .border_color(border)
        .bg(bg)
        .p_4()
        .child(
            div().flex_none().child(
                liora_components::Spinner::new()
                    .large()
                    .color(rgb(color).into()),
            ),
        )
        .child(spinner_live_text(title, detail))
        .into_any_element()
}

fn dialog_body(message: &'static str) -> impl IntoElement {
    Space::new()
        .vertical()
        .gap_lg()
        .child(Text::new(message))
        .child(
            liora_components::Row::new()
                .justify(liora_components::RowJustify::End)
                .child(
                    Button::new("Close")
                        .primary()
                        .on_click(|_, _, cx| liora_components::Dialog::close(cx)),
                ),
        )
}

fn docs_anchor_shell(
    scroll_handle: ScrollHandle,
    anchor: Entity<Anchor>,
    cx: &mut Context<LiveDemoContent>,
) -> AnyElement {
    let theme = cx.global::<Config>().theme.clone();

    Flex::new()
        .row()
        .gap_lg()
        .height_units(420.0)
        .overflow_hidden()
        .border()
        .border_color(theme.neutral.border)
        .rounded_md()
        .padding_md()
        .child(
            Flex::new().column().width_percent(72.0).h_full().child(
                Flex::new()
                    .flex_1()
                    .id("docs-anchor-scroll-view")
                    .overflow_y_scroll()
                    .track_scroll(&scroll_handle)
                    .child(
                        Space::new()
                            .vertical()
                            .gap_xl()
                            .child(AnchorTarget::new(
                                "basic",
                                anchor.clone(),
                                docs_anchor_panel(&theme, "基础用法内容区域", 240.0),
                            ))
                            .child(AnchorTarget::new(
                                "api",
                                anchor.clone(),
                                docs_anchor_panel(&theme, "API 内容区域", 160.0),
                            ))
                            .child(AnchorTarget::new(
                                "attributes",
                                anchor.clone(),
                                docs_anchor_panel(&theme, "Attributes 内容区域", 260.0),
                            ))
                            .child(AnchorTarget::new(
                                "events",
                                anchor.clone(),
                                docs_anchor_panel(&theme, "Events 内容区域", 260.0),
                            ))
                            .child(Flex::new().height_units(180.0)),
                    ),
            ),
        )
        .child(Flex::new().width_percent(28.0).child(anchor))
        .into_any_element()
}

fn docs_anchor_panel(
    theme: &liora_theme::Theme,
    label: &'static str,
    height: f32,
) -> impl IntoElement {
    Flex::new()
        .height_units(height)
        .bg(theme.neutral.hover)
        .rounded_md()
        .center()
        .child(Text::new(label))
}

fn docs_backtop_shell(
    scroll_handle: ScrollHandle,
    backtop: Entity<Backtop>,
    cx: &mut Context<LiveDemoContent>,
) -> AnyElement {
    backtop_container_example::backtop_scroll_region(cx, scroll_handle, backtop).into_any_element()
}

fn docs_form_basic(
    inputs: &[Entity<Input>],
    selects: &[Entity<Select>],
    switches: &[Entity<Switch>],
) -> AnyElement {
    Form::new()
        .label_width(px(96.0))
        .item(
            FormItem::new()
                .label("Name")
                .required(true)
                .child(inputs[0].clone()),
        )
        .item(FormItem::new().label("Role").child(selects[0].clone()))
        .item(FormItem::new().label("Enabled").child(switches[0].clone()))
        .into_any_element()
}

fn docs_form_validation(inputs: &[Entity<Input>], textareas: &[Entity<Textarea>]) -> AnyElement {
    Form::new()
        .child(
            FormItem::new()
                .label("Title")
                .required(true)
                .error("Title is required")
                .child(inputs[0].clone()),
        )
        .child(
            FormItem::new()
                .label("Description")
                .child(textareas[0].clone()),
        )
        .into_any_element()
}

fn docs_form_inline(inputs: &[Entity<Input>], selects: &[Entity<Select>]) -> AnyElement {
    Form::new()
        .inline(true)
        .child(FormItem::new().label("Keyword").child(inputs[0].clone()))
        .child(FormItem::new().label("Status").child(selects[0].clone()))
        .child(FormItem::new().child(Button::new("Search").primary()))
        .into_any_element()
}

fn docs_preview_image_trigger() -> impl IntoElement {
    let remote = "https://cube.elemecdn.com/6/94/4d3ea53c084bad6931a56d5158a48jpeg.jpeg";

    Space::new()
        .wrap()
        .gap_md()
        .child(Preview::new(remote).child(Image::new(remote).thumbnail().cover().preview(false)))
}

fn docs_preview_custom_trigger(cx: &mut Context<LiveDemoContent>) -> impl IntoElement {
    let theme = cx.global::<Config>().theme.clone();
    let local = format!("file://{}/assets/local.jpeg", env!("CARGO_MANIFEST_DIR"));

    Preview::new(local).child(
        Card::new(
            Space::new()
                .gap_md()
                .child(
                    Icon::new(IconName::Image)
                        .size_lg()
                        .color(theme.primary.base),
                )
                .child(
                    Space::new()
                        .vertical()
                        .gap_xs()
                        .child(Text::new("点击查看大图").bold())
                        .child(Text::new("Preview 可以包裹卡片、按钮或其他元素。")),
                ),
        )
        .no_shadow(),
    )
}

fn docs_preview_escape() -> Preview {
    let remote = "https://cube.elemecdn.com/6/94/4d3ea53c084bad6931a56d5158a48jpeg.jpeg";

    Preview::new(remote)
        .close_on_escape(false)
        .close_on_click_outside(false)
        .hover_effect(false)
        .child(Button::new("打开预览（ESC / 外部点击不关闭）").primary())
}

fn docs_popover_basic() -> Popover {
    Popover::new(Button::new("Bottom Center").primary())
        .id("docs-popover-basic")
        .placement(Placement::Bottom)
        .content(|_, _| {
            Space::new()
                .vertical()
                .gap_sm()
                .child(Text::new("Title").bold())
                .child(Text::new("This is native GPUI popover content."))
                .child(
                    Button::new("Confirm")
                        .primary()
                        .small()
                        .on_click(|_, _, cx| {
                            clear_popover(&"docs-popover-basic".into(), cx);
                        }),
                )
        })
}

fn docs_popover_placements() -> impl IntoElement {
    Space::new().wrap().gap_sm().children([
        docs_popover_at("TopStart", Placement::TopStart),
        docs_popover_at("Top", Placement::Top),
        docs_popover_at("TopEnd", Placement::TopEnd),
        docs_popover_at("LeftStart", Placement::LeftStart),
        docs_popover_at("RightStart", Placement::RightStart),
        docs_popover_at("Left", Placement::Left),
        docs_popover_at("Right", Placement::Right),
        docs_popover_at("LeftEnd", Placement::LeftEnd),
        docs_popover_at("RightEnd", Placement::RightEnd),
        docs_popover_at("BottomStart", Placement::BottomStart),
        docs_popover_at("Bottom", Placement::Bottom),
        docs_popover_at("BottomEnd", Placement::BottomEnd),
    ])
}

fn docs_popover_at(label: &'static str, placement: Placement) -> Popover {
    Popover::new(Button::new(label).small())
        .id(format!("docs-popover-placement-{label}"))
        .placement(placement)
        .content(move |_, _| Text::new(format!("Placement: {placement:?}")))
}

fn docs_popover_close_strategy() -> impl IntoElement {
    Space::new()
        .wrap()
        .gap_lg()
        .child(
            Popover::new(Button::new("Manual Close Only").warning())
                .id("docs-popover-manual-close")
                .placement(Placement::Bottom)
                .close_on_click_outside(false)
                .close_on_escape(false)
                .content(|_, _| {
                    Space::new()
                        .vertical()
                        .gap_md()
                        .child(Text::new("Manual close").bold())
                        .child(Text::new("Backdrop and ESC are disabled for this popover."))
                        .child(Button::new("Close Popover").primary().small().on_click(
                            |_, _, cx| {
                                clear_popover(&"docs-popover-manual-close".into(), cx);
                            },
                        ))
                }),
        )
        .child(
            Popover::new(Button::new("Custom Offset"))
                .id("docs-popover-custom-offset")
                .placement(Placement::Bottom)
                .offset_lg()
                .content(|_, _| Text::new("Offset = 20px")),
        )
}

fn docs_popconfirm_basic() -> impl IntoElement {
    Space::new()
        .wrap()
        .gap_md()
        .child(
            Popconfirm::new(Button::new("Delete").danger())
                .id("docs-popconfirm-delete")
                .title("Are you sure to delete this task?")
                .on_confirm(|_, _| toast_success!("Deleted"))
                .on_cancel(|_, _| toast_warning!("Cancelled")),
        )
        .child(
            Popconfirm::new(Button::new("Archive"))
                .id("docs-popconfirm-archive")
                .title("Archive this item?")
                .confirm_text("Yes")
                .cancel_text("No"),
        )
}

fn docs_popconfirm_placements() -> impl IntoElement {
    Space::new().wrap().gap_md().children([
        docs_popconfirm_at("Top", Placement::Top),
        docs_popconfirm_at("Bottom", Placement::Bottom),
        docs_popconfirm_at("Left", Placement::Left),
        docs_popconfirm_at("Right", Placement::Right),
        docs_popconfirm_at("BottomEnd", Placement::BottomEnd),
    ])
}

fn docs_popconfirm_at(label: &'static str, placement: Placement) -> Popconfirm {
    Popconfirm::new(Button::new(label).small())
        .id(format!("docs-popconfirm-placement-{label}"))
        .title(format!("Confirm at {placement:?}?"))
        .placement(placement)
}

fn docs_popconfirm_custom_text() -> impl IntoElement {
    Space::new()
        .wrap()
        .gap_md()
        .child(
            Popconfirm::new(Button::new("Publish").success())
                .id("docs-popconfirm-publish")
                .title("Publish current draft?")
                .confirm_text("Publish")
                .cancel_text("Keep editing")
                .placement(Placement::Top),
        )
        .child(
            Popconfirm::new(Button::new("Danger action").danger())
                .id("docs-popconfirm-danger")
                .title("This action cannot be undone.")
                .confirm_text("I understand")
                .cancel_text("Abort")
                .close_on_escape(false)
                .close_on_click_outside(false)
                .placement(Placement::BottomStart),
        )
}

fn docs_dropdown_basic() -> Dropdown {
    Dropdown::new(Button::new("Actions"))
        .id("docs-dropdown-actions")
        .placement(Placement::BottomStart)
        .item("Create", |_, _| toast_info!("Create clicked"))
        .item("Duplicate", |_, _| toast_info!("Duplicate clicked"))
        .item("Archive", |_, _| toast_info!("Archive clicked"))
        .disabled_item("No permission")
}

fn docs_dropdown_placements() -> impl IntoElement {
    Space::new().wrap().gap_md().children([
        docs_dropdown_at("docs-dropdown-top", "Top", Placement::Top),
        docs_dropdown_at("docs-dropdown-bottom", "Bottom", Placement::Bottom),
        docs_dropdown_at("docs-dropdown-left", "Left", Placement::Left),
        docs_dropdown_at("docs-dropdown-right", "Right", Placement::Right),
    ])
}

fn docs_dropdown_at(id: &'static str, label: &'static str, placement: Placement) -> Dropdown {
    Dropdown::new(Button::new(label))
        .id(id)
        .placement(placement)
        .item("Action 1", |_, _| toast_info!("Action 1"))
        .item("Action 2", |_, _| toast_info!("Action 2"))
}

fn docs_dropdown_close_strategy() -> Dropdown {
    Dropdown::new(Button::new("Manual close menu"))
        .id("docs-dropdown-manual-close")
        .placement(Placement::BottomStart)
        .close_on_click_outside(false)
        .close_on_escape(false)
        .item("Save draft", |_, _| toast_info!("Save draft"))
        .item("Duplicate", |_, _| toast_info!("Duplicate"))
}

fn docs_dropdown_button_basic() -> impl IntoElement {
    Space::new().wrap().gap_md().children([
        DropdownButton::new("Actions")
            .id("docs-dropdown-button-actions")
            .primary()
            .item("Create task", |_, _| toast_success!("Create task"))
            .item("Duplicate", |_, _| toast_info!("Duplicate"))
            .item("Archive", |_, _| toast_info!("Archive")),
        DropdownButton::new("Export")
            .id("docs-dropdown-button-export")
            .icon_start(IconName::Download)
            .item("Export CSV", |_, _| toast_info!("Export CSV"))
            .item("Export JSON", |_, _| toast_info!("Export JSON")),
    ])
}

fn docs_dropdown_button_split() -> impl IntoElement {
    Space::new().wrap().gap_md().children([
        DropdownButton::new("Deploy")
            .id("docs-dropdown-button-split-deploy")
            .primary()
            .split(true)
            .icon_start(IconName::Rocket)
            .on_click(|_, _| toast_success!("Deploy clicked"))
            .menu_item(
                DropdownButtonItem::new("Preview deployment", |_, _| {
                    toast_info!("Preview deployment")
                })
                .icon(IconName::Eye),
            )
            .menu_item(
                DropdownButtonItem::new("Rollback", |_, _| toast_info!("Rollback"))
                    .icon(IconName::Undo2),
            )
            .danger_item("Delete release", |_, _| toast_info!("Delete release")),
        DropdownButton::new("Save")
            .id("docs-dropdown-button-split-save")
            .success()
            .split(true)
            .on_click(|_, _| toast_success!("Saved"))
            .item("Save as draft", |_, _| toast_info!("Save as draft"))
            .disabled_item("Locked by reviewer"),
        DropdownButton::new("Menu only")
            .id("docs-dropdown-button-split-menu-only")
            .split(true)
            .item("Preview deployment", |_, _| {
                toast_info!("Preview deployment")
            }),
    ])
}

fn docs_dropdown_button_item_states() -> DropdownButton {
    DropdownButton::new("Item states")
        .id("docs-dropdown-button-item-states")
        .menu_item(
            DropdownButtonItem::new("Rename", |_, _| toast_info!("Rename")).icon(IconName::Pencil),
        )
        .menu_item(
            DropdownButtonItem::new("Move", |_, _| toast_info!("Move")).icon(IconName::FolderInput),
        )
        .disabled_item("No permission")
        .danger_item("Delete permanently", |_, _| {
            toast_info!("Delete permanently")
        })
}

fn docs_dropdown_button_sizes() -> impl IntoElement {
    Space::new().wrap().gap_md().children([
        DropdownButton::new("Small")
            .id("docs-dropdown-button-small")
            .small()
            .item("Action", |_, _| toast_info!("Small action")),
        DropdownButton::new("Large top")
            .id("docs-dropdown-button-large-top")
            .large()
            .warning()
            .secondary()
            .placement(Placement::TopEnd)
            .item("Action", |_, _| toast_info!("Large action")),
        DropdownButton::new("Manual close")
            .id("docs-dropdown-button-manual-close")
            .close_on_click_outside(false)
            .close_on_escape(false)
            .item("Item click still closes", |_, _| toast_info!("Item click")),
    ])
}

fn docs_message_box_basic() -> impl IntoElement {
    Space::new()
        .wrap()
        .gap_md()
        .child(Button::new("Open Alert").on_click(|_, _, cx| {
            liora_components::alert("Alert Title", "This is an alert message.", cx);
        }))
        .child(Button::new("Open Confirm").primary().on_click(|_, _, cx| {
            liora_components::confirm(
                "Confirm Title",
                "Are you sure you want to proceed?",
                |_, cx| {
                    liora_components::alert(
                        "Confirmed",
                        "The confirmation closed before this follow-up opened.",
                        cx,
                    );
                },
                cx,
            );
        }))
}

fn docs_message_box_manual_close() -> impl IntoElement {
    Space::new()
        .wrap()
        .gap_md()
        .child(Button::new("Manual Alert").warning().on_click(|_, _, cx| {
            liora_components::MessageBox::new(
                "Manual Alert",
                "Use OK or the title-bar close button.",
            )
            .close_on_click_outside(false)
            .close_on_escape(false)
            .alert(cx);
        }))
        .child(Button::new("Manual Confirm").danger().on_click(|_, _, cx| {
            liora_components::MessageBox::new(
                "Manual Confirm",
                "Use Cancel, Confirm, or the title-bar close button.",
            )
            .close_on_click_outside(false)
            .close_on_escape(false)
            .confirm(|_, _| toast_success!("Manual confirm accepted"), cx);
        }))
}

fn docs_notification_types() -> impl IntoElement {
    notification_types_example::notification_types()
}

fn docs_upload_basic() -> Upload {
    Upload::new()
        .button_text("选择文件")
        .accept(".pdf,.fig,.txt")
        .max_size(5 * 1024 * 1024)
        .tip("仅接受 pdf/fig/txt，单文件 ≤ 5MB。")
        .width_lg()
        .add_file(
            UploadFile::new("spec", "产品需求说明.pdf")
                .size(428_000)
                .status(UploadStatus::Success),
        )
        .add_file(
            UploadFile::new("draft", "设计稿-v2.fig")
                .size(2_480_000)
                .status(UploadStatus::Uploading)
                .progress(68),
        )
}

fn docs_upload_drag() -> Upload {
    Upload::new()
        .drag(true)
        .multiple(true)
        .accept(".png,.jpg,.jpeg,.pdf")
        .max_size(2 * 1024 * 1024)
        .button_text("拖拽文件到这里上传")
        .tip("真实拖放接入可由宿主扩展；组件提供原生拖拽区域样式。")
        .width_lg()
        .add_file(
            UploadFile::new("error", "合同扫描件.jpg")
                .size(820_000)
                .status(UploadStatus::Error)
                .description("网络中断"),
        )
}

fn docs_upload_picture_card() -> Upload {
    Upload::new()
        .picture_card()
        .button_text("上传图片")
        .multiple(true)
        .accept("image/*")
        .max_size(2 * 1024 * 1024)
        .width_lg()
        .files([
            UploadFile::new("cover", "cover.png")
                .size(512_000)
                .status(UploadStatus::Success),
            UploadFile::new("banner", "banner.jpg")
                .size(1_240_000)
                .status(UploadStatus::Uploading)
                .progress(42),
        ])
}

fn docs_upload_limited() -> Upload {
    Upload::new()
        .limit(1)
        .accept(".zip,.txt")
        .max_size(10 * 1024 * 1024)
        .button_text("达到数量限制")
        .tip("limit=1 时已有文件，入口自动禁用。")
        .width_lg()
        .add_file(
            UploadFile::new("only", "唯一附件.zip")
                .size(5_120_000)
                .status(UploadStatus::Ready),
        )
}

fn docs_upload_disabled() -> Upload {
    Upload::new()
        .disabled(true)
        .button_text("禁用上传")
        .tip("禁用状态下入口不可用。")
        .width_lg()
}

fn docs_transfer_basic() -> Transfer {
    Transfer::new(docs_city_items())
        .titles("待选城市", "已选城市")
        .target_keys(["shanghai"])
        .checked_source_keys(["beijing", "shenzhen"])
}

fn docs_transfer_filterable() -> Transfer {
    Transfer::new(docs_role_items())
        .titles("全部角色", "已授权")
        .filterable(true)
        .source_filter("admin")
        .target_filter("ops")
        .target_keys(["ops"])
        .checked_source_keys(["admin"])
        .width_lg()
}

fn docs_transfer_disabled() -> Transfer {
    Transfer::new(vec![
        TransferItem::new("beijing", "北京"),
        TransferItem::new("shanghai", "上海"),
        TransferItem::new("disabled", "成都（禁用）")
            .description("不可移动")
            .disabled(true),
    ])
    .titles("源列表", "目标列表")
    .target_keys(["disabled"])
    .checked_target_keys(["disabled"])
}

fn docs_city_items() -> Vec<TransferItem> {
    vec![
        TransferItem::new("beijing", "北京").description("华北区域"),
        TransferItem::new("shanghai", "上海").description("华东区域"),
        TransferItem::new("shenzhen", "深圳").description("华南区域"),
        TransferItem::new("guangzhou", "广州").description("华南区域"),
    ]
}

fn docs_role_items() -> Vec<TransferItem> {
    vec![
        TransferItem::new("admin", "Admin 管理员").description("admin / full access"),
        TransferItem::new("editor", "Editor 编辑").description("content write"),
        TransferItem::new("viewer", "Viewer 只读").description("read only"),
        TransferItem::new("ops", "Ops 运维").description("ops / deploy"),
        TransferItem::new("auditor", "Auditor 审计").description("compliance"),
    ]
}

fn docs_tree_basic() -> Tree {
    Tree::new(vec![
        TreeNode::new("1", "一级 1")
            .child(TreeNode::new("1-1", "二级 1-1").child(TreeNode::new("1-1-1", "三级 1-1-1")))
            .child(TreeNode::new("1-2", "二级 1-2")),
        TreeNode::new("2", "一级 2").child(TreeNode::new("2-1", "二级 2-1")),
    ])
}

fn docs_tree_checkable() -> Tree {
    Tree::new(vec![
        TreeNode::new("docs", "docs").child(TreeNode::new("quick-start", "quick_start.md")),
        TreeNode::new("src", "src").child(TreeNode::new("components", "liora-components")),
    ])
    .show_checkbox(true)
    .multiple(true)
    .on_node_click(|id, _, _| toast_info!("selected node: {}", id))
}

fn docs_menu_horizontal() -> NavigationMenu {
    NavigationMenu::new()
        .id("docs-menu-horizontal")
        .mode(NavigationMenuMode::Horizontal)
        .default_active("1")
        .on_select(|id, _, _| toast_info!("active menu: {}", id))
        .item("1", "处理中心", Some(IconName::List))
        .submenu("2", "我的工作台", Some(IconName::Briefcase), |s| {
            s.item("2-1", "选项1", None).item("2-2", "选项2", None)
        })
        .item("3", "消息中心", Some(IconName::Bell))
}

fn docs_menu_vertical() -> NavigationMenu {
    NavigationMenu::new()
        .id("docs-menu-vertical")
        .mode(NavigationMenuMode::Vertical)
        .default_active("1")
        .on_select(|id, _, _| toast_info!("active menu: {}", id))
        .item("1", "导航一", Some(IconName::House))
        .submenu("2", "导航二", Some(IconName::Settings), |s| {
            s.item("2-1", "选项1", None)
                .item("2-2", "选项2", None)
                .group("分组一", |g| {
                    g.item("2-3", "选项3", None).item("2-4", "选项4", None)
                })
        })
        .item("3", "导航三", Some(IconName::MessageSquare))
}

fn docs_menu_collapsed() -> NavigationMenu {
    NavigationMenu::new()
        .id("docs-menu-collapsed")
        .mode(NavigationMenuMode::Vertical)
        .collapse(true)
        .default_active("1")
        .on_select(|id, _, _| toast_info!("active menu: {}", id))
        .item("1", "导航一", Some(IconName::House))
        .submenu("2", "导航二", Some(IconName::Settings), |s| {
            s.item("2-1", "选项1", None).item("2-2", "选项2", None)
        })
        .item("3", "导航三", Some(IconName::MessageSquare))
}

fn docs_drawer(
    title: &'static str,
    placement: liora_components::DrawerPlacement,
) -> liora_components::Drawer {
    liora_components::Drawer::new()
        .title(title)
        .placement(placement)
        .content(move |_, _| {
            Space::new()
                .vertical()
                .gap_lg()
                .child(Text::new(format!("This is a {:?} drawer.", placement)))
                .child(
                    Button::new("Close")
                        .primary()
                        .on_click(|_, _, cx| liora_components::Drawer::close(cx)),
                )
        })
}

fn docs_collapse(id: &'static str, accordion: bool) -> liora_components::Collapse {
    let collapse = liora_components::Collapse::new()
        .id(id)
        .item("consistency", "Consistency", |_, _| {
            Text::new("Consistent with real life: in line with process and intuition.")
        })
        .item("feedback", "Feedback", |_, _| {
            Text::new("Operation feedback: users clearly perceive style updates.")
        });

    if accordion {
        collapse.accordion()
    } else {
        collapse
    }
}

fn basic_tabs(id: &'static str) -> liora_components::Tabs {
    liora_components::Tabs::new("first")
        .id(id)
        .pane("first", "用户管理", |_, _| Text::new("用户管理内容"))
        .pane("second", "配置管理", |_, _| Text::new("配置管理内容"))
        .pane("third", "角色管理", |_, _| Text::new("角色管理内容"))
        .pane("fourth", "定时任务", |_, _| Text::new("定时任务内容"))
}

fn short_tabs(id: &'static str) -> liora_components::Tabs {
    liora_components::Tabs::new("first")
        .id(id)
        .pane("first", "用户管理", |_, _| Text::new("用户管理内容"))
        .pane("second", "配置管理", |_, _| Text::new("配置管理内容"))
}

fn basic_autocomplete_items() -> Vec<AutocompleteItem> {
    vec![
        AutocompleteItem::labeled("rust", "Rust"),
        AutocompleteItem::labeled("gpui", "GPUI"),
        AutocompleteItem::labeled("liora", "Liora UI"),
        AutocompleteItem::labeled("element-plus", "Element Plus"),
        AutocompleteItem::labeled("autocomplete", "Autocomplete"),
    ]
}

fn city_checkbox_group(cx: &mut Context<CheckboxGroup>) -> CheckboxGroup {
    CheckboxGroup::new(
        vec!["New York", "Washington", "Los Angeles", "Chicago"],
        vec![1],
        cx,
    )
    .button()
}

fn city_radio_group(cx: &mut Context<RadioGroup>) -> RadioGroup {
    RadioGroup::new(
        vec!["New York", "Washington", "Los Angeles", "Chicago"],
        1,
        cx,
    )
    .button()
}

fn styled_checkbox_cards(cx: &mut Context<CheckboxGroup>) -> CheckboxGroup {
    CheckboxGroup::new(vec!["CPU", "Memory", "Network"], vec![0, 2], cx)
        .horizontal()
        .option_style(
            CheckboxOptionStyle::new()
                .bg(rgb(0xf8fafc).into())
                .selected_bg(rgb(0xdbeafe).into())
                .selected_text_color(rgb(0x1d4ed8).into())
                .selected_border_color(rgb(0x3b82f6).into())
                .hover_bg(rgb(0xeff6ff).into())
                .radius(px(12.0))
                .padding(px(14.0), px(10.0)),
        )
}

fn styled_checkbox_chips(cx: &mut Context<CheckboxGroup>) -> CheckboxGroup {
    CheckboxGroup::new(vec!["Fast", "Stable", "Secure"], vec![1], cx)
        .horizontal()
        .option_style(
            CheckboxOptionStyle::new()
                .bg(gpui::transparent_black())
                .selected_bg(rgb(0x111827).into())
                .selected_text_color(gpui::white())
                .selected_border_color(rgb(0x111827).into())
                .radius(px(999.0))
                .padding(px(16.0), px(8.0))
                .show_indicator(false),
        )
}

fn rich_checkbox_options(cx: &mut Context<CheckboxGroup>) -> CheckboxGroup {
    CheckboxGroup::new(vec!["Analytics", "Alerts", "Exports"], vec![0, 1], cx)
        .horizontal()
        .option_style(
            CheckboxOptionStyle::new()
                .selected_bg(rgb(0xf0fdf4).into())
                .selected_text_color(rgb(0x166534).into())
                .selected_border_color(rgb(0x22c55e).into())
                .hover_bg(rgb(0xf8fafc).into())
                .radius(px(14.0))
                .padding(px(14.0), px(12.0))
                .gap(px(10.0)),
        )
        .option_renderer(|option| {
            let description = match option.index {
                0 => "趋势、漏斗和指标面板",
                1 => "阈值触发与通知策略",
                _ => "CSV / JSON 批量导出",
            };
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(option.label.clone())
                        .when(option.selected, |s| {
                            s.child(Icon::new(IconName::BadgeCheck).size_xs())
                        }),
                )
                .child(div().text_xs().child(description))
                .into_any_element()
        })
}

fn styled_radio_cards(cx: &mut Context<RadioGroup>) -> RadioGroup {
    RadioGroup::new(vec!["Daily", "Weekly", "Monthly"], 1, cx)
        .horizontal()
        .option_style(
            RadioOptionStyle::new()
                .bg(rgb(0xf8fafc).into())
                .selected_bg(rgb(0xecfeff).into())
                .selected_text_color(rgb(0x0e7490).into())
                .selected_border_color(rgb(0x06b6d4).into())
                .hover_bg(rgb(0xf0fdfa).into())
                .radius(px(12.0))
                .padding(px(14.0), px(10.0)),
        )
}

fn rich_radio_options(cx: &mut Context<RadioGroup>) -> RadioGroup {
    RadioGroup::new(vec!["Starter", "Team", "Enterprise"], 1, cx)
        .horizontal()
        .option_style(
            RadioOptionStyle::new()
                .selected_bg(rgb(0xfffbeb).into())
                .selected_text_color(rgb(0x92400e).into())
                .selected_border_color(rgb(0xf59e0b).into())
                .hover_bg(rgb(0xfffbeb).into())
                .radius(px(14.0))
                .padding(px(14.0), px(12.0))
                .gap(px(10.0)),
        )
        .option_renderer(|option| {
            let (icon, description) = match option.index {
                0 => (IconName::Rocket, "个人试用与轻量项目"),
                1 => (IconName::Users, "团队协作与权限控制"),
                _ => (IconName::Building2, "审计、SLA 和专属支持"),
            };
            div()
                .flex()
                .items_start()
                .gap_2()
                .child(Icon::new(icon).size_md())
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_1()
                                .child(option.label.clone())
                                .when(option.selected, |s| {
                                    s.child(Icon::new(IconName::CircleCheck).size_xs())
                                }),
                        )
                        .child(div().text_xs().child(description)),
                )
                .into_any_element()
        })
}

fn styled_radio_chips(cx: &mut Context<RadioGroup>) -> RadioGroup {
    RadioGroup::new(vec!["Low", "Medium", "High"], 2, cx)
        .horizontal()
        .option_style(
            RadioOptionStyle::new()
                .bg(gpui::transparent_black())
                .selected_bg(rgb(0x7c3aed).into())
                .selected_text_color(gpui::white())
                .selected_border_color(rgb(0x7c3aed).into())
                .radius(px(999.0))
                .padding(px(16.0), px(8.0))
                .show_indicator(false),
        )
}

fn demo_stack(children: Vec<AnyElement>) -> AnyElement {
    Space::new()
        .vertical()
        .gap_md()
        .children(children)
        .into_any_element()
}

fn render_code_block(
    language: Option<SharedString>,
    source: Option<SharedString>,
    code: SharedString,
    _theme: &liora_theme::Theme,
) -> AnyElement {
    let rendered_code = if let Some(source) = source {
        load_code_snippet(source.as_ref()).map_or_else(
            || SharedString::from(format!("// Missing external snippet: {}", source.as_ref())),
            |snippet| SharedString::from(snippet.to_string()),
        )
    } else {
        code
    };
    let mut code_block = DocCodeBlock::new(rendered_code);
    code_block = code_block.selectable(true).on_copy(|_, _, _| {
        toast_success!("Code copied");
    });
    if let Some(language) = language {
        code_block = code_block.language(language.as_ref());
    }
    code_block.into_any_element()
}

fn collect_live_demo_components(blocks: &[Block], components: &mut Vec<SharedString>) {
    for block in blocks {
        match block {
            Block::LiveDemo { component } => components.push(component.clone()),
            Block::BlockQuote(children) => collect_live_demo_components(children, components),
            Block::List { items, .. } => {
                for item in items {
                    collect_live_demo_components(item, components);
                }
            }
            Block::Table { .. }
            | Block::Paragraph(_)
            | Block::Heading { .. }
            | Block::CodeBlock { .. }
            | Block::Rule => {}
        }
    }
}

fn render_persistent_block(
    block: &Block,
    theme: &liora_theme::Theme,
    live_demos: &[Entity<LiveDemoHost>],
    demo_index: &mut usize,
    stable_path: &str,
) -> AnyElement {
    match block {
        Block::Paragraph(segments) => render_paragraph_with_id(
            segments.clone(),
            theme,
            format!("docs-md-{stable_path}-paragraph"),
        ),
        Block::Heading { level, content } => {
            let heading =
                Title::new(inline_plain_text(content)).id(format!("docs-md-{stable_path}-heading"));
            match level {
                HeadingLevel::H1 => heading.h1(),
                HeadingLevel::H2 => heading.h2(),
                HeadingLevel::H3 => heading.h3(),
                HeadingLevel::H4 => heading.h4(),
                HeadingLevel::H5 => heading.h5(),
                HeadingLevel::H6 => heading.h6(),
            }
            .into_any_element()
        }
        Block::BlockQuote(blocks) => div()
            .border_l_1()
            .border_color(theme.primary.base)
            .pl_4()
            .text_color(theme.neutral.text_2)
            .child(
                Space::new().vertical().gap_md().children(
                    blocks
                        .iter()
                        .enumerate()
                        .map(|(index, block)| {
                            render_persistent_block(
                                block,
                                theme,
                                live_demos,
                                demo_index,
                                &format!("{stable_path}-quote-{index}"),
                            )
                        })
                        .collect::<Vec<_>>(),
                ),
            )
            .into_any_element(),
        Block::List {
            ordered,
            start,
            items,
        } => render_persistent_list(
            *ordered,
            *start,
            items,
            theme,
            live_demos,
            demo_index,
            stable_path,
        ),
        Block::Table { headers, rows } => render_table(headers.clone(), rows.clone(), theme),
        Block::CodeBlock {
            language,
            source,
            code,
        } => render_code_block(language.clone(), source.clone(), code.clone(), theme),
        Block::LiveDemo { .. } => {
            let demo = live_demos.get(*demo_index).cloned();
            *demo_index += 1;
            demo.map_or_else(
                || Paragraph::with_text("Missing Liora demo host").into_any_element(),
                |demo| demo.into_any_element(),
            )
        }
        Block::Rule => div()
            .h(px(1.0))
            .w_full()
            .bg(theme.neutral.divider)
            .into_any_element(),
    }
}

fn render_persistent_list(
    ordered: bool,
    start: u64,
    items: &[Vec<Block>],
    theme: &liora_theme::Theme,
    live_demos: &[Entity<LiveDemoHost>],
    demo_index: &mut usize,
    stable_path: &str,
) -> AnyElement {
    let mut list = if ordered {
        liora_components::List::ordered().start(start as usize)
    } else {
        liora_components::List::unordered()
    }
    .indent(4)
    .marker_gap(2);

    for (index, item_blocks) in items.iter().enumerate() {
        let item_children = item_blocks
            .iter()
            .enumerate()
            .map(|(block_index, block)| {
                render_persistent_block(
                    block,
                    theme,
                    live_demos,
                    demo_index,
                    &format!("{stable_path}-item-{index}-block-{block_index}"),
                )
            })
            .collect::<Vec<_>>();

        list = list.item(liora_components::ListItem::element(
            Space::new().vertical().gap_sm().children(item_children),
        ));
    }

    list.into_any_element()
}

fn render_paragraph(segments: Vec<InlineSegment>, theme: &liora_theme::Theme) -> AnyElement {
    render_paragraph_with_id(segments, theme, liora_core::unique_id("markdown-paragraph"))
}

fn render_paragraph_with_id(
    segments: Vec<InlineSegment>,
    theme: &liora_theme::Theme,
    id: impl Into<SharedString>,
) -> AnyElement {
    Paragraph::new()
        .id(id)
        .children(segments.into_iter().map(|segment| segment.into_text(theme)))
        .into_any_element()
}

pub fn render_docs_shell(
    frame_mode: WindowFrameMode,
    on_frame_mode_change: fn(WindowFrameMode, &mut Window, &mut App),
    on_close: fn(&mut Window, &mut App),
    cx: &mut App,
) -> Entity<DocsShell> {
    let start_update = !cx.has_global::<DocsUpdaterState>();
    if start_update {
        cx.set_global(DocsUpdaterState {
            update_status: UpdatePanelStatus::Idle,
            install_plan: None,
        });
    }
    let view = cx.new(|cx| {
        cx.observe_global::<DocsUpdaterState>(|_, cx| cx.notify())
            .detach();
        let theme_mode = cx.global::<Config>().theme_mode;
        let shell = DocsShell {
            selected: 0,
            nav_filter: cx.new(|cx| {
                Input::new("", cx)
                    .placeholder(locales::docs::search_placeholder)
                    .filter(|value| !value.contains(['\n', '\r']))
            }),
            nav_menu: None,
            nav_query: String::new(),
            page_views: vec![None; DOC_PAGES.len()],
            theme_mode,
            theme_mode_segmented: cx.new(move |_| theme_mode_segmented(theme_mode)),
            locale_segmented: cx.new(|cx| locale_segmented(cx)),
            frame_mode,
            frame_mode_switch: cx.new(|cx| {
                Switch::new(frame_mode.is_custom(), cx).aria_label("Custom window frame")
            }),
            on_frame_mode_change,
            on_close,
        };
        shell.wire_shell_controls(cx);
        shell
    });
    if start_update {
        cx.defer(download_docs_update);
    }
    view
}

#[derive(Debug)]
enum UpdatePanelStatus {
    Idle,
    Checking,
    UpToDate(String),
    Available(String),
    Downloading(String),
    Downloaded(String),
    // Successful spawn is terminal here; the external installer owns completion.
    Installing(String),
    ManualInstall(String),
    Error(String),
}

struct DocsUpdaterState {
    update_status: UpdatePanelStatus,
    install_plan: Option<InstallPlan>,
}

impl gpui::Global for DocsUpdaterState {}

impl DocsUpdaterState {
    fn finish_download(
        &mut self,
        result: Result<Option<(String, InstallPlan)>, liora_updater::UpdaterError>,
    ) {
        match result {
            Ok(Some((version, plan))) => {
                self.install_plan = Some(plan);
                self.update_status = UpdatePanelStatus::Downloaded(version);
            }
            Ok(None) => {
                self.update_status = UpdatePanelStatus::UpToDate(env!("CARGO_PKG_VERSION").into());
            }
            Err(error) => self.update_status = UpdatePanelStatus::Error(error.to_string()),
        }
    }
}

impl UpdatePanelStatus {
    fn is_busy(&self) -> bool {
        matches!(self, Self::Checking | Self::Downloading(_))
    }

    fn label_color(&self, theme: &liora_theme::Theme) -> gpui::Hsla {
        if matches!(self, Self::Error(_)) {
            theme.danger.base
        } else {
            theme.primary.base
        }
    }

    fn label(&self, cx: &impl liora_core::LocalesContext) -> String {
        match self {
            Self::Idle => tr(cx, locales::update_status::idle).to_string(),
            Self::Checking => tr(cx, locales::update_status::checking).to_string(),
            Self::UpToDate(version) => {
                tr(cx, locales::update_status::up_to_date).replace("{version}", version)
            }
            Self::Available(version) => {
                tr(cx, locales::update_status::available).replace("{version}", version)
            }
            Self::Downloading(version) => {
                tr(cx, locales::update_status::downloading).replace("{version}", version)
            }
            Self::Downloaded(version) => {
                tr(cx, locales::update_status::downloaded).replace("{version}", version)
            }
            Self::Installing(detail) => {
                tr(cx, locales::update_status::installing).replace("{detail}", detail)
            }
            Self::ManualInstall(detail) => {
                tr(cx, locales::update_status::install_plan).replace("{detail}", detail)
            }
            Self::Error(error) => tr(cx, locales::update_status::error).replace("{error}", error),
        }
    }

    fn status_bar_icon(&self) -> &'static str {
        match self {
            Self::Checking | Self::Downloading(_) => "syncing",
            Self::Available(_)
            | Self::Downloaded(_)
            | Self::Installing(_)
            | Self::ManualInstall(_) => "update",
            Self::Error(_) => "error",
            Self::Idle | Self::UpToDate(_) => "ready",
        }
    }
}

pub struct DocsShell {
    selected: usize,
    nav_filter: Entity<Input>,
    nav_menu: Option<Entity<NavigationMenu>>,
    nav_query: String,
    page_views: Vec<Option<Entity<DocsPageView>>>,
    theme_mode: ThemeMode,
    theme_mode_segmented: Entity<Segmented>,
    locale_segmented: Entity<Segmented>,
    frame_mode: WindowFrameMode,
    frame_mode_switch: Entity<Switch>,
    on_frame_mode_change: fn(WindowFrameMode, &mut Window, &mut App),
    on_close: fn(&mut Window, &mut App),
}

fn docs_status_icon() -> Arc<RenderImage> {
    static ICON: OnceLock<Arc<RenderImage>> = OnceLock::new();
    ICON.get_or_init(|| {
        let image = ::image::load_from_memory(include_bytes!("../assets/status-icons/status.png"))
            .expect("Docs status icon asset must be a valid PNG")
            .into_rgba8();
        Arc::new(RenderImage::new([::image::Frame::new(image)]))
    })
    .clone()
}

fn docs_status_bar_icon(name: &str) -> Arc<RenderImage> {
    static READY: OnceLock<Arc<RenderImage>> = OnceLock::new();
    static SYNCING: OnceLock<Arc<RenderImage>> = OnceLock::new();
    static UPDATE: OnceLock<Arc<RenderImage>> = OnceLock::new();
    static ERROR: OnceLock<Arc<RenderImage>> = OnceLock::new();

    let (slot, bytes, label) = match name {
        "syncing" => (
            &SYNCING,
            include_bytes!("../assets/status-bar-icons/syncing.png").as_slice(),
            "Docs syncing status-bar icon",
        ),
        "update" => (
            &UPDATE,
            include_bytes!("../assets/status-bar-icons/update.png").as_slice(),
            "Docs update status-bar icon",
        ),
        "error" => (
            &ERROR,
            include_bytes!("../assets/status-bar-icons/error.png").as_slice(),
            "Docs error status-bar icon",
        ),
        _ => (
            &READY,
            include_bytes!("../assets/status-bar-icons/ready.png").as_slice(),
            "Docs ready status-bar icon",
        ),
    };

    slot.get_or_init(|| {
        let image = ::image::load_from_memory(bytes)
            .unwrap_or_else(|error| panic!("{label} asset must be a valid PNG: {error}"))
            .into_rgba8();
        Arc::new(RenderImage::new([::image::Frame::new(image)]))
    })
    .clone()
}

impl Render for DocsShell {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let selected = self.selected.min(DOC_PAGES.len().saturating_sub(1));
        self.selected = selected;

        let nav_menu = self.nav_menu(selected, cx);
        let page = &DOC_PAGES[selected];
        let page_view = self.page_view(selected, cx);
        let content_body = if page.title == "About" {
            self.render_about_panel(page_view.clone(), cx)
                .into_any_element()
        } else {
            page_view.into_any_element()
        };
        liora_components::message::render_messages(cx);
        liora_components::notification::render_notifications(cx);
        liora_components::image::render_image_preview(_window, cx);
        liora_core::render_active_tooltip_in_window(_window, cx);
        liora_core::render_active_popover_in_window(_window, cx);
        liora_core::render_active_modal_in_window(_window, cx);
        liora_core::render_active_drawer_in_window(_window, cx);

        let theme = cx.global::<Config>().theme.clone();
        let shell = Container::new()
            .header(
                div()
                    .w_full()
                    .min_h(px(84.0))
                    .py_2()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_4()
                    .child(
                        Space::new()
                            .gap_md()
                            .shrink()
                            .child(
                                div()
                                    .size(px(42.0))
                                    .flex_none()
                                    .rounded(px(13.0))
                                    .overflow_hidden()
                                    .child(img(docs_status_icon()).size(px(42.0))),
                            )
                            .child(
                                Space::new()
                                    .vertical()
                                    .gap_xs()
                                    .shrink()
                                    .child(Title::new("Liora Docs").h2())
                                    .child(Text::new(locales::docs::subtitle)),
                            ),
                    )
                    // GPUI's Linux backend stores system menus but cannot activate them.
                    .when(
                        cfg!(any(target_os = "linux", target_os = "freebsd")),
                        |header| header.child(crate::docs_help_fallback(cx)),
                    )
                    .child(
                        Space::new()
                            .gap_sm()
                            .child(Text::new(locales::docs::theme))
                            .child(self.theme_mode_segmented.clone()),
                    )
                    .child(
                        Space::new()
                            .gap_sm()
                            .child(Text::new(locales::language::label))
                            .child(self.locale_segmented.clone()),
                    )
                    .child(frame_mode_switch_row(
                        self.frame_mode_switch.clone(),
                        self.frame_mode,
                    )),
            )
            .header_height_auto()
            .aside(
                Sidebar::new()
                    .id("docs-sidebar")
                    .expanded_width(px(280.0))
                    .scrollable()
                    .header(div().w_full().p_2().child(self.nav_filter.clone()))
                    .child(nav_menu),
            )
            .aside_passthrough()
            .main_padding_xl()
            .child(
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .p_4()
                    .rounded(px(theme.radius.md))
                    .border_1()
                    .border_color(theme.neutral.border)
                    .bg(theme.neutral.card)
                    .overflow_hidden()
                    .child(Title::new(page.title).h3())
                    .child(div().flex_1().min_h_0().child(content_body)),
            )
            .footer(self.render_status_bar(page.title, cx))
            .footer_height(px(38.0))
            .overlay(PortalLayer);

        AppWindowFrame::new("Liora Docs", shell)
            .subtitle("Native documentation")
            .mode(self.frame_mode)
            .on_close(self.on_close)
    }
}

struct DocsPageView {
    virtual_list: Entity<VirtualizedList>,
    #[cfg(test)]
    live_demos: Vec<Entity<LiveDemoHost>>,
}

impl DocsPageView {
    fn new(markdown: &'static str, cx: &mut Context<Self>) -> Self {
        let document = MarkdownDocument::parse(markdown);
        let mut demo_components = Vec::new();
        collect_live_demo_components(&document.blocks, &mut demo_components);
        let live_demos: Vec<Entity<LiveDemoHost>> = demo_components
            .into_iter()
            .map(|component| cx.new(|cx| LiveDemoHost::new(component, cx)))
            .collect();

        let live_demo_indices = live_demo_indices_before(&document.blocks);
        let virtual_blocks = document.blocks.clone();
        let virtual_live_demos = live_demos.clone();
        let virtual_list = cx.new(|cx| {
            let mut list =
                VirtualizedList::new(document.blocks.len(), cx, move |index, _window, cx| {
                    let theme = cx.global::<Config>().theme.clone();
                    let Some(block) = virtual_blocks.get(index) else {
                        return div().into_any_element();
                    };
                    let mut demo_index = live_demo_indices[index];
                    let rendered_block = render_persistent_block(
                        block,
                        &theme,
                        &virtual_live_demos,
                        &mut demo_index,
                        &format!("block-{index}"),
                    );
                    div()
                        .w_full()
                        .pr(liora_components::scrollbar::virtual_scrollbar_hit_width())
                        .child(rendered_block)
                        .into_any_element()
                });
            list.set_item_spacing(px(20.0));
            list.measure_all_items_for_scrollbar();
            list
        });

        Self {
            virtual_list,
            #[cfg(test)]
            live_demos,
        }
    }
}

impl Render for DocsPageView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        self.virtual_list.clone()
    }
}

fn live_demo_indices_before(blocks: &[Block]) -> Vec<usize> {
    let mut indices = Vec::with_capacity(blocks.len());
    let mut live_demos = 0;
    for block in blocks {
        indices.push(live_demos);
        live_demos += count_live_demos_in_block(block);
    }
    indices
}

fn count_live_demos_in_block(block: &Block) -> usize {
    match block {
        Block::LiveDemo { .. } => 1,
        Block::BlockQuote(children) => children.iter().map(count_live_demos_in_block).sum(),
        Block::List { items, .. } => items
            .iter()
            .flat_map(|item| item.iter())
            .map(count_live_demos_in_block)
            .sum(),
        Block::Table { .. }
        | Block::Paragraph(_)
        | Block::Heading { .. }
        | Block::CodeBlock { .. }
        | Block::Rule => 0,
    }
}

fn current_platform_label() -> &'static str {
    match Platform::current() {
        Some(Platform::LinuxX64) => "Linux x64",
        Some(Platform::MacosArm64) => "macOS arm64",
        Some(Platform::WindowsX64) => "Windows x64",
        None => "Unsupported platform",
    }
}

const DOCS_UPDATE_APP: &str = "liora-docs";

fn liora_updater() -> Updater {
    Updater::new("yhyzgn", "liora")
}

fn docs_asset_selector(platform: Platform) -> AssetSelector {
    AssetSelector::for_platform(platform)
        .matching_prefix(DOCS_UPDATE_APP)
        .kind_priority([AssetKind::RawExecutable])
}

fn update_cache_dir(app: &str) -> Result<std::path::PathBuf, liora_updater::UpdaterError> {
    let base = std::env::var_os("LIORA_UPDATE_CACHE").map(std::path::PathBuf::from);
    liora_updater::private_update_cache_dir(app, env!("CARGO_PKG_VERSION"), base.as_deref())
}

fn check_docs_update(cx: &mut App) {
    if cx.global::<DocsUpdaterState>().update_status.is_busy() {
        return;
    }
    let updater = cx.global_mut::<DocsUpdaterState>();
    updater.update_status = UpdatePanelStatus::Checking;
    updater.install_plan = None;
    let async_cx = cx.to_async();
    let executor = cx.background_executor().clone();
    cx.foreground_executor()
        .spawn(async move {
            let result = executor
                .spawn(async move {
                    liora_updater()
                        .update_available(&format!("v{}", env!("CARGO_PKG_VERSION")), false)
                })
                .await;
            let _ = async_cx.update(move |cx| {
                cx.global_mut::<DocsUpdaterState>().update_status = match result {
                    Ok(None) => UpdatePanelStatus::UpToDate(env!("CARGO_PKG_VERSION").into()),
                    Ok(Some(release)) => UpdatePanelStatus::Available(release.tag),
                    Err(error) => UpdatePanelStatus::Error(error.to_string()),
                };
            });
        })
        .detach();
}

fn download_docs_update(cx: &mut App) {
    if cx.global::<DocsUpdaterState>().update_status.is_busy() {
        return;
    }
    let updater = cx.global_mut::<DocsUpdaterState>();
    updater.update_status = UpdatePanelStatus::Downloading("latest".into());
    updater.install_plan = None;
    let async_cx = cx.to_async();
    let executor = cx.background_executor().clone();
    cx.foreground_executor()
        .spawn(async move {
            let result = executor
                .spawn(async move { download_docs_update_sync(&liora_updater()) })
                .await;
            let _ = async_cx.update(move |cx| {
                cx.global_mut::<DocsUpdaterState>().finish_download(result);
            });
        })
        .detach();
}

fn download_docs_update_sync(
    updater: &Updater,
) -> Result<Option<(String, InstallPlan)>, liora_updater::UpdaterError> {
    let Some(platform) = Platform::current() else {
        return Ok(None);
    };
    let request = UpdateRequest::new(
        DOCS_UPDATE_APP,
        format!("v{}", env!("CARGO_PKG_VERSION")),
        platform,
        update_cache_dir(DOCS_UPDATE_APP)?,
    )
    .selector(docs_asset_selector(platform));
    let Some(update) = updater.prepare_update(&request)? else {
        return Ok(None);
    };
    Ok(Some((update.release.tag, update.install_plan)))
}

fn install_docs_update(cx: &mut App) {
    if cx.global::<DocsUpdaterState>().update_status.is_busy() {
        return;
    }
    let Some(plan) = &cx.global::<DocsUpdaterState>().install_plan else {
        let message = tr(cx, locales::update_status::download_first).to_string();
        cx.global_mut::<DocsUpdaterState>().update_status = UpdatePanelStatus::Error(message);
        return;
    };
    let description = install_plan_description(plan);
    let result = match &plan.action {
        InstallAction::RunExecutable { program, args } => Command::new(program).args(args).spawn(),
        InstallAction::OpenWithSystem { program, args } => Command::new(program).args(args).spawn(),
        InstallAction::Manual { .. } => {
            cx.global_mut::<DocsUpdaterState>().update_status =
                UpdatePanelStatus::ManualInstall(description);
            return;
        }
    };
    match result {
        Ok(mut child) => {
            cx.background_executor()
                .spawn(async move {
                    if let Err(error) = child.wait() {
                        eprintln!("failed to reap Liora Docs update command: {error}");
                    }
                })
                .detach();
            cx.global_mut::<DocsUpdaterState>().update_status =
                UpdatePanelStatus::Installing(description);
        }
        Err(error) => {
            cx.global_mut::<DocsUpdaterState>().update_status =
                UpdatePanelStatus::Error(error.to_string());
        }
    }
}

fn install_plan_description(plan: &InstallPlan) -> String {
    match &plan.action {
        InstallAction::RunExecutable { program, args } if args.is_empty() => {
            format!("Run {}", program.display())
        }
        InstallAction::RunExecutable { program, args } => {
            format!("Run {} {}", program.display(), args.join(" "))
        }
        InstallAction::OpenWithSystem { program, args } => {
            format!("Run {} {}", program, args.join(" "))
        }
        InstallAction::Manual { description } => description.clone(),
    }
}

fn locale_segmented(cx: &App) -> Segmented {
    Segmented::new(locale_segmented_options(cx))
        .id("docs-locale")
        .value(current_locale(cx).as_str())
}

fn locale_segmented_options(_cx: &impl liora_core::LocalesContext) -> Vec<SegmentedOption> {
    vec![
        SegmentedOption::new(locales::language::zh_cn, "zh-CN"),
        SegmentedOption::new(locales::language::en_us, "en-US"),
    ]
}

fn theme_mode_label(cx: &impl liora_core::LocalesContext, mode: ThemeMode) -> SharedString {
    tr(
        cx,
        match mode {
            ThemeMode::System => locales::theme_mode::system,
            ThemeMode::Light => locales::theme_mode::light,
            ThemeMode::Dark => locales::theme_mode::dark,
        },
    )
}

fn theme_mode_segmented(mode: ThemeMode) -> Segmented {
    Segmented::new(vec![
        SegmentedOption::new(locales::theme_mode::system, ThemeMode::System.value()),
        SegmentedOption::new(locales::theme_mode::light, ThemeMode::Light.value()),
        SegmentedOption::new(locales::theme_mode::dark, ThemeMode::Dark.value()),
    ])
    .id("docs-theme-mode")
    .value(mode.value())
}

impl DocsShell {
    pub(super) fn show_about(&mut self, cx: &mut Context<Self>) {
        if let Some(index) = DOC_PAGES.iter().position(|page| page.title == "About") {
            if self.selected != index {
                self.selected = index;
                cx.notify();
            }
        }
    }

    pub(super) fn frame_mode(&self) -> WindowFrameMode {
        self.frame_mode
    }

    pub(super) fn set_frame_mode(
        &mut self,
        mode: WindowFrameMode,
        cx: &mut Context<Self>,
    ) -> WindowFrameMode {
        let previous = self.frame_mode;
        self.frame_mode = mode;
        self.frame_mode_switch
            .update(cx, |switch, cx| switch.set_checked(mode.is_custom(), cx));
        cx.notify();
        previous
    }

    fn render_status_bar(
        &self,
        page_title: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let update_status = &cx.global::<DocsUpdaterState>().update_status;

        div()
            .flex()
            .items_center()
            .justify_between()
            .w_full()
            .gap_4()
            .child(
                Space::new()
                    .gap_sm()
                    .child(
                        div()
                            .size(px(22.0))
                            .rounded(px(7.0))
                            .overflow_hidden()
                            .child(
                                img(docs_status_bar_icon(update_status.status_bar_icon()))
                                    .size(px(22.0)),
                            ),
                    )
                    .child(Text::new(update_status.label(cx)).sm().nowrap()),
            )
            .child(
                Space::new()
                    .gap_sm()
                    .child(
                        Text::new(page_title)
                            .sm()
                            .text_color(theme.neutral.text_3)
                            .nowrap(),
                    )
                    .child(
                        DocTag::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                            .small()
                            .round(true),
                    ),
            )
    }

    fn render_about_panel(
        &self,
        page_view: Entity<DocsPageView>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let updater = cx.global::<DocsUpdaterState>();
        let busy = updater.update_status.is_busy();
        let can_install = !busy && updater.install_plan.is_some();

        let content = Space::new().vertical().gap_lg().child(page_view).child(
            Card::new(
                Space::new()
                    .vertical()
                    .gap_md()
                    .child(Title::new(locales::docs::about_updates).h3())
                    .child(
                        Space::new()
                            .gap_sm()
                            .wrap()
                            .child(
                                DocTag::new(format!("Docs {}", env!("CARGO_PKG_VERSION")))
                                    .success()
                                    .round(true),
                            )
                            .child(DocTag::new("GitHub Releases").round(true))
                            .child(DocTag::new(current_platform_label()).round(true)),
                    )
                    .child(Paragraph::with_text(locales::docs::update_body))
                    .child(
                        Text::new(updater.update_status.label(cx))
                            .text_color(updater.update_status.label_color(&theme))
                            .bold(),
                    )
                    .child(
                        Space::new()
                            .gap_sm()
                            .wrap()
                            .child(
                                Button::new(locales::docs::check_updates)
                                    .primary()
                                    .disabled(busy)
                                    .on_click(|_, _window, cx| check_docs_update(cx)),
                            )
                            .child(
                                Button::new(locales::docs::download_update)
                                    .disabled(busy)
                                    .on_click(|_, _window, cx| download_docs_update(cx)),
                            )
                            .child(
                                Button::new(locales::docs::install_plan_button)
                                    .disabled(!can_install)
                                    .on_click(|_, _window, cx| install_docs_update(cx)),
                            ),
                    ),
            )
            .no_shadow(),
        );

        div()
            .id("docs-about-scroll")
            .debug_selector(|| "docs-about-scroll".into())
            .size_full()
            .overflow_y_scroll()
            .child(content)
    }

    fn wire_shell_controls(&self, cx: &mut Context<Self>) {
        let docs = cx.entity().clone();
        cx.update_entity(&self.nav_filter, |input, _cx| {
            input.set_on_change({
                let docs = docs.clone();
                move |value, cx| {
                    let query = value.trim().to_lowercase();
                    let _ = docs.update(cx, |docs, cx| {
                        docs.set_nav_query(query, cx);
                    });
                }
            });
        });

        let docs = cx.entity().clone();
        cx.update_entity(&self.theme_mode_segmented, |segmented, _cx| {
            segmented.set_on_change(move |value, window, cx| {
                let Some(mode) = ThemeMode::from_value(value.as_ref()) else {
                    return;
                };
                apply_theme_mode(window, cx, mode);
                let _ = docs.update(cx, |docs, cx| {
                    docs.theme_mode = mode;
                    cx.notify();
                });
                toast_info!(
                    "{}",
                    tr(cx, locales::docs::theme_switched)
                        .replace("{mode}", theme_mode_label(cx, mode).as_ref())
                );
            });
        });

        cx.update_entity(&self.locale_segmented, |segmented, cx| {
            segmented.set_options(locale_segmented_options(cx));
        });

        let docs = cx.entity().clone();
        cx.update_entity(&self.locale_segmented, |segmented, _cx| {
            segmented.set_on_change(move |value, window, cx| {
                if crate::apply_docs_locale(window, cx, value.as_ref()).is_ok() {
                    let docs = docs.clone();
                    window.defer(cx, move |_window, cx| {
                        let _ = docs.update(cx, |docs, cx| {
                            cx.update_entity(&docs.locale_segmented, |segmented, cx| {
                                segmented.set_options(locale_segmented_options(cx));
                            });
                            cx.notify();
                        });
                        toast_info!("{}", tr(cx, locales::language::switched));
                    });
                }
            });
        });

        let on_frame_mode_change = self.on_frame_mode_change;
        cx.update_entity(&self.frame_mode_switch, |switch, _cx| {
            switch.set_on_change(move |enabled, window, cx| {
                let mode = WindowFrameMode::from_custom(enabled);
                on_frame_mode_change(mode, window, cx);
            });
        });
    }

    fn page_view(&mut self, selected: usize, cx: &mut Context<Self>) -> Entity<DocsPageView> {
        if let Some(page_view) = self.page_views.get(selected).and_then(Clone::clone) {
            return page_view;
        }

        let page_view = cx.new(|cx| DocsPageView::new(DOC_PAGES[selected].markdown, cx));
        if let Some(slot) = self.page_views.get_mut(selected) {
            *slot = Some(page_view.clone());
        }
        page_view
    }

    fn set_nav_query(&mut self, query: String, cx: &mut Context<Self>) {
        if self.nav_query == query {
            return;
        }
        self.nav_query = query;
        self.refresh_nav_menu_for_current_query(cx);
    }

    fn refresh_nav_menu_for_current_query(&mut self, cx: &mut Context<Self>) {
        let active_id = self.selected.to_string();
        let items = docs_nav_menu_items(&self.nav_query);
        if let Some(nav_menu) = &self.nav_menu {
            cx.update_entity(nav_menu, |menu, cx| {
                menu.set_items(items, cx);
                menu.set_active_index(active_id, cx);
            });
        }
    }

    fn nav_menu(&mut self, selected: usize, cx: &mut Context<Self>) -> Entity<NavigationMenu> {
        let active_id = selected.to_string();
        if let Some(nav_menu) = &self.nav_menu {
            cx.update_entity(nav_menu, |menu, cx| {
                menu.set_active_index(active_id, cx);
            });
            return nav_menu.clone();
        }

        let docs = cx.entity().downgrade();
        let query = self.nav_query.clone();
        let nav_menu = cx.new(move |_| build_docs_menu(selected, docs, &query));
        self.nav_menu = Some(nav_menu.clone());
        nav_menu
    }
}

fn build_docs_menu(selected: usize, docs: WeakEntity<DocsShell>, query: &str) -> NavigationMenu {
    NavigationMenu::new()
        .id("liora-docs-menu")
        .mode(NavigationMenuMode::Vertical)
        .default_active(selected.to_string())
        .with_items(docs_nav_menu_items(query))
        .on_select(move |id, _, cx| {
            let Ok(index) = id.parse::<usize>() else {
                return;
            };
            let _ = docs.update(cx, |docs, cx| {
                if docs.selected != index {
                    docs.selected = index;
                    cx.notify();
                }
            });
        })
}

fn docs_nav_menu_items(query: &str) -> Vec<liora_components::NavigationMenuNode> {
    let query = query.trim().to_lowercase();
    let mut indices = (0..DOC_PAGES.len()).collect::<Vec<_>>();
    indices.sort_by(|left, right| {
        let left_page = &DOC_PAGES[*left];
        let right_page = &DOC_PAGES[*right];
        let left_category = docs_nav_category_for(left_page.title);
        let right_category = docs_nav_category_for(right_page.title);
        left_category
            .order()
            .cmp(&right_category.order())
            .then_with(|| {
                docs_nav_sort_rank(left_page.title).cmp(&docs_nav_sort_rank(right_page.title))
            })
            .then_with(|| {
                category::component_key(left_page.title)
                    .cmp(category::component_key(right_page.title))
            })
            .then_with(|| left.cmp(right))
    });

    let mut groups = Vec::new();
    for group_category in category::Category::ALL {
        let children = indices
            .iter()
            .filter_map(|page_index| {
                let page = &DOC_PAGES[*page_index];
                let search_text = format!(
                    "{} {}",
                    page.title,
                    docs_nav_category_for(page.title).name()
                )
                .to_lowercase();
                (docs_nav_category_for(page.title) == *group_category
                    && (query.is_empty() || search_text.contains(&query)))
                .then(|| {
                    liora_components::NavigationMenuNode::Item(
                        liora_components::NavigationMenuItem {
                            id: page_index.to_string().into(),
                            label: page.title.into(),
                            icon: None,
                        },
                    )
                })
            })
            .collect::<Vec<_>>();

        if !children.is_empty() {
            groups.push(liora_components::NavigationMenuNode::Group(
                liora_components::NavigationMenuGroup {
                    title: group_category.name().into(),
                    children,
                },
            ));
        }
    }

    if groups.is_empty() {
        return vec![liora_components::NavigationMenuNode::Item(
            liora_components::NavigationMenuItem {
                id: "docs-empty".into(),
                label: "No matching docs".into(),
                icon: None,
            },
        )];
    }

    groups
}

fn docs_nav_sort_rank(title: &str) -> usize {
    match category::component_key(title) {
        "About" => 0,
        "Overview" => 10,
        "Quick" | "Quick Start" => 20,
        "Adoption" | "Adoption Guide" => 30,
        "Architecture" => 40,
        "Theme" => 50,
        "Locales" => 55,
        "Packaging" | "Packaging Workflow" => 60,
        "Release" | "Release Candidate" => 70,
        "Gallery" | "Gallery Dogfooding" => 80,
        "Dashboard" | "Dashboard Patterns" => 90,
        "Dashboard State" => 100,
        "Authoring" => 110,
        "Live" | "Live Demo" => 120,
        "Icon" => 0,
        "Icon Libraries" => 5,
        "Icon Optimizer" => 8,
        "Lucide" | "Lucide Icons" => 10,
        "Ant" | "Ant Design" | "Ant Design Icons" => 20,
        "Ionicons" => 30,
        "Tabler" | "Tabler Icons" => 40,
        "Carbon" | "Carbon Icons" => 50,
        "Material" | "Material Icons" => 60,
        _ => 1_000,
    }
}

fn docs_nav_category_for(title: &str) -> category::Category {
    match category::component_key(title) {
        "Icon" | "Icon Libraries" | "Icon Optimizer" | "Lucide" | "Lucide Icons" | "Ant"
        | "Ant Design" | "Ant Design Icons" | "Ionicons" | "Tabler" | "Tabler Icons" | "Carbon"
        | "Carbon Icons" | "Material" | "Material Icons" => category::Category::IconLibrary,
        "About" | "Overview" | "Quick" | "Quick Start" | "Architecture" | "Theme" | "Locales"
        | "Packaging" | "Packaging Workflow" | "Release" | "Release Candidate" | "Adoption"
        | "Adoption Guide" | "Gallery" | "Gallery Dogfooding" | "Dashboard"
        | "Dashboard Patterns" | "Dashboard State" | "Live" | "Live Demo" | "Authoring" => {
            category::Category::About
        }
        "Shell" | "TitleBar" | "Sidebar" | "Container" | "Dialog" | "Drawer" | "MessageBox"
        | "Popconfirm" | "Popover" | "Tooltip" | "Tour" | "Tray" | "PageHeader" | "Layout"
        | "Space" | "Grid" | "Affix" | "Anchor" | "Backtop" | "Splitter" | "Scrollbar" => {
            category::Category::WindowLayout
        }
        _ => category::Category::Control,
    }
}

fn render_list(
    ordered: bool,
    start: u64,
    items: Vec<Vec<Block>>,
    theme: &liora_theme::Theme,
    cx: &mut App,
) -> AnyElement {
    let mut list = if ordered {
        liora_components::List::ordered().start(start as usize)
    } else {
        liora_components::List::unordered()
    }
    .indent(4)
    .marker_gap(2);

    for item_blocks in items {
        let item_children = item_blocks
            .into_iter()
            .map(|block| block.render(theme, cx))
            .collect::<Vec<_>>();

        list = list.item(liora_components::ListItem::element(
            Space::new().vertical().gap_sm().children(item_children),
        ));
    }

    list.into_any_element()
}

fn render_table(
    headers: Vec<Vec<InlineSegment>>,
    rows: Vec<Vec<Vec<InlineSegment>>>,
    theme: &liora_theme::Theme,
) -> AnyElement {
    let column_count = headers
        .len()
        .max(rows.iter().map(Vec::len).max().unwrap_or_default());

    if column_count == 0 {
        return div().into_any_element();
    }

    let columns = (0..column_count)
        .map(|index| {
            let label = headers
                .get(index)
                .map(|header| inline_plain_text(header))
                .filter(|label| !label.is_empty())
                .unwrap_or_else(|| format!("Column {}", index + 1).into());
            liora_components::TableColumn::new(format!("col-{index}"), label).min_width_lg()
        })
        .collect::<Vec<_>>();

    let table_rows = rows
        .into_iter()
        .map(|cells| {
            (0..column_count).fold(liora_components::TableRow::new(), |row, index| {
                let cell = cells.get(index).cloned().unwrap_or_default();
                row.cell(
                    format!("col-{index}"),
                    render_table_cell(cell, theme, format!("markdown-table-cell-{index}")),
                )
            })
        })
        .collect::<Vec<_>>();

    liora_components::Table::new(columns)
        .rows(table_rows)
        .border(true)
        .stripe(true)
        .into_any_element()
}

fn render_table_cell(
    segments: Vec<InlineSegment>,
    theme: &liora_theme::Theme,
    id_prefix: impl AsRef<str>,
) -> AnyElement {
    if segments.is_empty() {
        return div().into_any_element();
    }

    Paragraph::new()
        .id(liora_core::unique_id(id_prefix.as_ref()))
        .children(segments.into_iter().map(|segment| segment.into_text(theme)))
        .into_any_element()
}

fn inline_plain_text(segments: &[InlineSegment]) -> SharedString {
    segments
        .iter()
        .map(|segment| segment.text.as_ref())
        .collect::<String>()
        .into()
}

impl InlineSegment {
    fn into_text(self, theme: &liora_theme::Theme) -> Text {
        let mut text = Text::new(self.text);

        if self.style.code {
            text = text.code_style(theme);
        }

        if self.style.strong {
            text = text.bold();
        }

        if self.style.emphasis {
            text = text.italic();
        }

        if self.style.strikethrough {
            text = text.strikethrough();
        }

        text
    }
}

#[cfg(test)]
mod tests {
    #[gpui::test]
    fn pagination_docs_retains_actual_virtualized_caller_through_keyboard_changes(
        cx: &mut gpui::TestAppContext,
    ) {
        let result = exercise_pagination_docs_keyboard(cx);
        assert!(result.is_ok(), "{result:?}");
    }

    fn exercise_pagination_docs_keyboard(
        cx: &mut gpui::TestAppContext,
    ) -> Result<(), Box<dyn std::error::Error>> {
        use super::*;

        struct PageWindow(Entity<DocsPageView>);
        impl Render for PageWindow {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().size_full().child(self.0.clone())
            }
        }

        cx.update(liora_components::init_liora);
        let document = MarkdownDocument::parse(PAGINATION_DOC);
        let row = document
            .blocks
            .iter()
            .position(|block| {
                matches!(block, Block::LiveDemo { component } if component.as_ref() == "PaginationAdvanced")
            })
            .ok_or("advanced Pagination row")?;
        let page = cx.new(|cx| DocsPageView::new(PAGINATION_DOC, cx));
        let hosts = page.read_with(cx, |page, _| page.live_demos.clone());
        let ids = hosts.iter().map(Entity::entity_id).collect::<Vec<_>>();
        let demo = hosts[2].read_with(cx, |host, _| host.demo.clone());
        let pagination = demo.read_with(cx, |demo, _| demo.paginations[0].entity_id());
        let list = page.read_with(cx, |page, _| page.virtual_list.clone());
        let state = list.read_with(cx, |list, _| list.list_state());
        let handle = cx.add_window(|_, _| PageWindow(page.clone()));
        let mut window = gpui::VisualTestContext::from_window(handle.into(), cx);
        window.simulate_resize(gpui::size(px(1200.0), px(650.0)));
        window.update(|window, cx| {
            window.draw(cx).clear(cx);
            state.scroll_to(gpui::ListOffset {
                item_ix: row,
                offset_in_item: px(0.0),
            });
            window.refresh();
        });
        window.update(|window, cx| window.draw(cx).clear(cx));
        let first = window
            .debug_bounds("docs-pagination-advanced-pager-1")
            .ok_or("actual advanced Docs pager")?;
        assert!(state.viewport_bounds().intersects(&first));
        window.simulate_click(first.center(), gpui::Modifiers::none());
        window.update(|window, cx| window.draw(cx).clear(cx));
        for _ in 0..5 {
            window.simulate_keystrokes("tab");
            window.update(|window, cx| window.draw(cx).clear(cx));
        }
        let focused = window.update(|window, cx| window.focused(cx));
        assert!(focused.is_some());
        for (key, selector) in [
            ("enter", "docs-pagination-advanced-pager-6"),
            ("space", "docs-pagination-advanced-pager-11"),
        ] {
            window.simulate_keystrokes(key);
            window.update(|window, cx| -> Result<(), Box<dyn std::error::Error>> {
                let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os)?;
                window.dispatch_event(
                    gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                    cx,
                );
                window.draw(cx).clear(cx);
                Ok(())
            })?;
            assert!(window.debug_bounds(selector).is_some());
            assert!(
                window
                    .debug_bounds("docs-pagination-advanced-pager-2")
                    .is_none()
            );
            assert_eq!(window.update(|window, cx| window.focused(cx)), focused);
        }
        window.simulate_keystrokes("shift-tab");
        window.update(|window, cx| window.draw(cx).clear(cx));
        assert_ne!(window.update(|window, cx| window.focused(cx)), focused);
        window.simulate_keystrokes("tab");
        page.update(cx, |_, cx| cx.notify());
        window.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(window.update(|window, cx| window.focused(cx)), focused);
        assert_eq!(
            demo.read_with(cx, |demo, _| demo.paginations[0].entity_id()),
            pagination
        );
        assert_eq!(
            page.read_with(cx, |page, _| page
                .live_demos
                .iter()
                .map(Entity::entity_id)
                .collect::<Vec<_>>()),
            ids
        );
        assert_eq!(
            page.read_with(cx, |page, _| page.virtual_list.entity_id()),
            list.entity_id()
        );
        Ok(())
    }

    #[test]
    fn input_tag_live_factories_release_rendered_owners_on_unmount() {
        let mut app = gpui::TestAppContext::single();
        app.update(liora_components::init_liora);
        for factory in [
            super::docs_input_tag_basic,
            super::docs_input_tag_limited,
            super::docs_input_tag_duplicates,
        ] {
            let handle = app.add_window(move |_, cx| factory(cx));
            let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
            window.update(|window, cx| window.draw(cx).clear(cx));
            let owner = handle
                .update(&mut app, |_, _, cx| cx.weak_entity())
                .unwrap();
            window.update(|window, _| window.remove_window());
            drop(window);
            app.run_until_parked();
            assert!(owner.upgrade().is_none());
        }
        app.quit();
    }

    #[test]
    fn city_radio_factory_arrows_change_selection_once() {
        use super::*;
        use gpui::Focusable;
        use std::{cell::RefCell, rc::Rc};
        let mut app = gpui::TestAppContext::single();
        app.update(liora_components::init_liora);
        let changes = Rc::new(RefCell::new(Vec::new()));
        let observed = changes.clone();
        let handle = app.add_window(move |_, cx| {
            city_radio_group(cx).on_change(move |index, _, _| observed.borrow_mut().push(index))
        });
        let group = handle.root(&mut app).unwrap();
        let focus = group.read_with(&app, |group, cx| group.focus_handle(cx));
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            window.draw(cx).clear(cx);
            window.focus(&focus, cx);
            window.draw(cx).clear(cx);
        });
        for key in ["right", "left", "up", "up"] {
            window.simulate_keystrokes(key);
            window.update(|window, cx| {
                let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap();
                window.dispatch_event(
                    gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                    cx,
                );
                window.draw(cx).clear(cx);
            });
        }
        assert_eq!(*changes.borrow(), [2, 1, 0]);
        app.quit();
    }

    #[test]
    fn city_checkbox_group_factory_keyboard_changes_selection_once() {
        use super::*;
        use std::{cell::RefCell, rc::Rc};
        fn press(window: &mut gpui::VisualTestContext, key: &str) {
            window.simulate_keystrokes(key);
            window.update(|window, cx| {
                let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap();
                window.dispatch_event(
                    gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                    cx,
                );
                window.draw(cx).clear(cx);
            });
        }

        let mut app = gpui::TestAppContext::single();
        app.update(liora_components::init_liora);
        let changes = Rc::new(RefCell::new(Vec::new()));
        let observed = changes.clone();
        let handle = app.add_window(move |_, cx| {
            city_checkbox_group(cx)
                .on_change(move |selected, _, _| observed.borrow_mut().push(selected))
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            window.draw(cx).clear(cx);
            window.focus_next(cx);
            window.draw(cx).clear(cx);
        });
        press(&mut window, "space");
        assert_eq!(*changes.borrow(), [vec![0, 1]]);
        press(&mut window, "enter");
        assert_eq!(*changes.borrow(), [vec![0, 1], vec![1]]);
        app.quit();
    }

    #[test]
    fn docs_theme_feedback_uses_existing_locale_keys() {
        let source = include_str!("markdown.rs");
        let callback = source
            .split("segmented.set_on_change(move |value, window, cx| {")
            .nth(1)
            .unwrap()
            .split("cx.update_entity(&self.locale_segmented")
            .next()
            .unwrap();
        assert!(callback.contains("tr(cx, locales::docs::theme_switched)"));
        assert!(callback.contains("theme_mode_label(cx, mode)"));
        assert!(!callback.contains("mode.label()"));
    }

    #[test]
    fn actual_otp_masked_live_demo_preserves_clipboard() {
        use gpui::{ClipboardItem, Focusable, TestAppContext, VisualTestContext};

        let mut app = TestAppContext::single();
        app.update(liora_components::init_liora);
        let handle =
            app.add_window(|_, cx| super::LiveDemoContent::new("OtpInputMasked".into(), cx));
        let demo = handle.root(&mut app).unwrap();
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        let input = window.update(|_, cx| demo.read(cx).otp_inputs[0].clone());
        window.update(|window, cx| {
            window.focus(&input.focus_handle(cx), cx);
            window.draw(cx).clear(cx);
            cx.write_to_clipboard(ClipboardItem::new_string("sentinel".into()));
        });
        window.simulate_keystrokes("ctrl-a");
        window.simulate_keystrokes("ctrl-c");
        window.update(|_, cx| {
            assert_eq!(input.read(cx).value(cx).as_ref(), "42");
            assert_eq!(input.read(cx).selected_range(cx), 0..2);
            assert_eq!(
                cx.read_from_clipboard()
                    .and_then(|item| item.text())
                    .as_deref(),
                Some("sentinel")
            );
        });
        app.quit();
    }

    #[gpui::test]
    fn docs_theme_mode_labels_follow_current_locale(cx: &mut gpui::TestAppContext) {
        use super::ThemeMode;

        cx.update(|cx| {
            crate::init_liora_with_options(cx, crate::docs_liora_options());
            for (locale, labels, prefix) in [
                (
                    "en-US",
                    ["System", "Light", "Dark"],
                    "Docs theme switched to ",
                ),
                ("zh-CN", ["系统", "亮色", "暗色"], "Docs 主题已切换为 "),
                (
                    "en-US",
                    ["System", "Light", "Dark"],
                    "Docs theme switched to ",
                ),
            ] {
                liora_core::set_locale(cx, locale).unwrap();
                for (mode, expected) in [ThemeMode::System, ThemeMode::Light, ThemeMode::Dark]
                    .into_iter()
                    .zip(labels)
                {
                    let label = super::theme_mode_label(cx, mode);
                    assert_eq!(label.as_ref(), expected, "{locale}");
                    assert_eq!(
                        liora_core::tr(cx, crate::locales::docs::theme_switched)
                            .replace("{mode}", label.as_ref()),
                        format!("{prefix}{expected}"),
                        "{locale}",
                    );
                }
            }
        });
    }

    #[gpui::test]
    fn docs_settings_font_size_emits_accessible_name(cx: &mut gpui::TestAppContext) {
        use gpui::{AppContext, Element, IntoElement, Render, accesskit::Node};

        cx.update(|cx| crate::init_liora_with_options(cx, crate::docs_liora_options()));
        let demo = cx.new(|cx| super::LiveDemoContent::new("SettingsPageBasic".into(), cx));
        let font_size = cx.update(|cx| demo.read(cx).settings_font_size.clone().unwrap());

        cx.add_empty_window().update(|window, cx| {
            font_size.update(cx, |input, cx| {
                let element = input.render(window, cx).into_element();
                assert_eq!(element.a11y_role(), Some(gpui::Role::TextInput));
                let mut node = Node::new(gpui::Role::TextInput);
                element.write_a11y_info(&mut node);
                assert_eq!(node.label(), Some("Font size"));
            });
        });
    }

    #[test]
    fn page_header_docs_back_keeps_focus_through_dispatched_traversal()
    -> Result<(), Box<dyn std::error::Error>> {
        use super::*;
        let mut app = gpui::TestAppContext::single();
        app.update(liora_components::init_liora);
        let handle = app.add_window(|_, cx| LiveDemoContent::new("PageHeaderExtra".into(), cx));
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.draw(cx).clear(cx));
        let back = window
            .debug_bounds("page-header-back")
            .ok_or("Docs Back bounds")?;
        window.simulate_click(back.center(), gpui::Modifiers::none());
        window.update(|window, cx| window.draw(cx).clear(cx));
        let focus = window.update(|window, cx| window.focused(cx));
        assert!(
            focus.is_some(),
            "pointer focuses the actual Docs Back control"
        );
        window.simulate_keystrokes("tab");
        window.update(|window, cx| window.draw(cx).clear(cx));
        assert_ne!(window.update(|window, cx| window.focused(cx)), focus);
        window.simulate_keystrokes("shift-tab");
        window.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(window.update(|window, cx| window.focused(cx)), focus);
        for key in ["enter", "space"] {
            window.simulate_keystrokes(key);
            window.update(|window, cx| -> Result<(), Box<dyn std::error::Error>> {
                let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os)?;
                window.dispatch_event(
                    gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                    cx,
                );
                window.draw(cx).clear(cx);
                Ok(())
            })?;
        }
        assert_eq!(window.debug_bounds("page-header-back"), Some(back));
        app.quit();
        Ok(())
    }

    #[gpui::test]
    fn menu_live_demo_records_exact_visible_callback_feedback(cx: &mut gpui::TestAppContext) {
        use super::*;
        cx.update(|cx| crate::init_liora_with_options(cx, crate::docs_liora_options()));
        let demo = cx.new(|cx| LiveDemoContent::new("MenuBar".into(), cx));
        let callback = menu_activation_callback(demo.downgrade());
        let handle = cx.add_window(|_, _| gpui::EmptyView);
        cx.update_window(handle.into(), |_, window, cx| {
            callback(
                liora_components::MenuAction::Save,
                &liora_components::MenuItem::save(),
                window,
                cx,
            );
            callback(
                liora_components::MenuAction::Custom("recent-docs".into()),
                &liora_components::MenuItem::new("recent-docs", "liora-docs"),
                window,
                cx,
            );
            assert_eq!(demo.read(cx).menu_activation_count, 2);
            assert_eq!(
                demo.read(cx).menu_last_command.as_deref(),
                Some("liora-docs")
            );
        })
        .unwrap();
    }

    #[gpui::test]
    fn docs_locale_switch_updates_retained_search_placeholder(cx: &mut gpui::TestAppContext) {
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            use gpui::{Element, accesskit::Node};

            cx.update(|cx| crate::init_liora_with_options(cx, crate::docs_liora_options()));
            let (root, input) = cx.update(|cx| {
                let root = render_docs_shell(
                    WindowFrameMode::System,
                    crate::set_docs_frame_mode,
                    crate::request_docs_window_close,
                    cx,
                );
                let input = root.update(cx, |docs, cx| {
                    cx.global_mut::<DocsUpdaterState>().update_status = UpdatePanelStatus::Checking;
                    docs.nav_query = "input".into();
                    docs.nav_filter
                        .update(cx, |input, cx| input.set_value("Input", cx));
                    docs.nav_filter.clone()
                });
                (root, input)
            });
            let input_id = input.entity_id();
            cx.add_empty_window().update(
                |window, cx| -> Result<(), Box<dyn std::error::Error>> {
                    for (locale, placeholder) in [
                        ("en-US", "Search docs"),
                        ("zh-CN", "搜索文档"),
                        ("en-US", "Search docs"),
                    ] {
                        crate::apply_docs_locale(window, cx, locale)?;
                        input.update(
                            cx,
                            |input, cx| -> Result<(), Box<dyn std::error::Error>> {
                                let element = input.render(window, cx).into_element();
                                let mut node = Node::new(
                                    element
                                        .a11y_role()
                                        .ok_or("Search input accessibility role missing")?,
                                );
                                element.write_a11y_info(&mut node);
                                assert_eq!(node.placeholder(), Some(placeholder), "{locale}");
                                assert_eq!(node.label(), Some(placeholder), "{locale}");
                                assert_eq!(node.value(), Some("Input"), "{locale}");
                                Ok(())
                            },
                        )?;
                        let docs = root.read(cx);
                        assert_eq!(docs.nav_filter.entity_id(), input_id, "{locale}");
                        assert_eq!(docs.nav_query, "input", "{locale}");
                    }
                    Ok(())
                },
            )?;
            Ok(())
        })();
        assert!(result.is_ok(), "{result:?}");
    }

    #[gpui::test]
    fn frame_mode_switch_preserves_root_input_navigation_and_geometry(
        cx: &mut gpui::TestAppContext,
    ) {
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            use gpui::{Bounds, WindowBounds, WindowOptions, point, px, size};

            cx.update(|cx| crate::init_liora_with_options(cx, crate::docs_liora_options()));
            let bounds = WindowBounds::Windowed(Bounds::new(
                point(px(73.), px(91.)),
                size(px(1100.), px(760.)),
            ));
            let (root, mut handle, child, demo_input) =
                cx.update(|cx| -> Result<_, Box<dyn std::error::Error>> {
                    let root = render_docs_shell(
                        WindowFrameMode::System,
                        crate::set_docs_frame_mode,
                        crate::request_docs_window_close,
                        cx,
                    );
                    let (child, demo_input) =
                        root.update(cx, |docs, cx| -> Result<_, Box<dyn std::error::Error>> {
                            cx.global_mut::<DocsUpdaterState>().update_status =
                                UpdatePanelStatus::Checking;
                            docs.selected = DOC_PAGES
                                .iter()
                                .position(|page| page.title == "Input")
                                .ok_or("Input docs page missing")?;
                            docs.nav_query = "input".into();
                            docs.nav_filter
                                .update(cx, |input, cx| input.set_value("Input", cx));
                            let page = docs.page_view(docs.selected, cx);
                            let host = page.read(cx).live_demos[0].clone();
                            let demo = host.read(cx).demo.clone();
                            let input = demo.read(cx).inputs[0].clone();
                            input.update(cx, |input, cx| input.set_value("Frame keep 73 α", cx));
                            Ok((page.entity_id(), input))
                        })?;
                    let handle: gpui::AnyWindowHandle = cx
                        .open_window(
                            WindowOptions {
                                window_bounds: Some(bounds),
                                ..Default::default()
                            },
                            |window, _| {
                                window.set_rem_size(px(19.));
                                root.clone()
                            },
                        )?
                        .into();
                    Ok((root, handle, child, demo_input))
                })?;

            for mode in [WindowFrameMode::Custom, WindowFrameMode::System] {
                let previous_window = handle.window_id();
                handle.update(cx, |_, window, cx| {
                    assert!(crate::window_frame::reopen_docs_window(mode, window, cx));
                })?;
                cx.run_until_parked();
                let windows = cx.windows();
                assert_eq!(windows.len(), 1);
                handle = windows[0];
                assert_ne!(handle.window_id(), previous_window);
                handle.update(
                    cx,
                    |actual, window, cx| -> Result<(), Box<dyn std::error::Error>> {
                        assert_eq!(actual.entity_id(), root.entity_id());
                        assert_eq!(window.window_bounds(), bounds);
                        assert_eq!(window.rem_size(), px(19.));
                        let docs = root.read(cx);
                        assert_eq!(DOC_PAGES[docs.selected].title, "Input");
                        assert_eq!(docs.nav_query, "input");
                        assert_eq!(docs.nav_filter.read(cx).value().as_ref(), "Input");
                        let page = docs.page_views[docs.selected]
                            .as_ref()
                            .ok_or("Retained Input page missing")?;
                        assert_eq!(page.entity_id(), child);
                        assert_eq!(docs.frame_mode, mode);
                        let host = page.read(cx).live_demos[0].read(cx);
                        let actual_input = &host.demo.read(cx).inputs[0];
                        assert_eq!(actual_input.entity_id(), demo_input.entity_id());
                        assert_eq!(actual_input.read(cx).value().as_ref(), "Frame keep 73 α");
                        demo_input.update(cx, |input, cx| {
                            use gpui::EntityInputHandler;
                            let end = input.value().len();
                            input.set_selection(end..end, cx);
                            input.replace_text_in_range(None, "!", window, cx);
                            assert_eq!(input.value().as_ref(), "Frame keep 73 α!");
                            input.set_value("Frame keep 73 α", cx);
                        });
                        Ok(())
                    },
                )??;
            }
            handle.update(cx, |_, window, _| window.remove_window())?;
            Ok(())
        })();
        assert!(result.is_ok(), "{result:?}");
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn updater_failed_download_cannot_install_a_previous_plan()
    -> Result<(), Box<dyn std::error::Error>> {
        const CHILD: &str = "LIORA_UPDATE_STATE_FAILURE_CHILD";
        if std::env::var_os(CHILD).is_some() {
            let mut cx = gpui::TestAppContext::single();
            init_updater_test(&mut cx);
            let plan = liora_updater::build_install_plan(
                "sample",
                liora_updater::Platform::LinuxX64,
                &liora_updater::ReleaseAsset {
                    name: "sample-linux-x64.tar.gz".into(),
                    download_url: String::new(),
                    size: 0,
                },
                "old-verified-package.tar.gz",
            );
            cx.update(|cx| {
                let updater = cx.global_mut::<DocsUpdaterState>();
                updater.install_plan = Some(plan);
                updater.update_status = UpdatePanelStatus::Downloaded("old".into());
                super::download_docs_update(cx);
            });
            cx.run_until_parked();
            cx.update(|cx| {
                assert!(
                    matches!(
                        cx.global::<DocsUpdaterState>().update_status,
                        super::UpdatePanelStatus::Error(_)
                    ),
                    "actual rejected cache must finish the asynchronous download with an error"
                );
                assert!(
                    cx.global::<DocsUpdaterState>().install_plan.is_none(),
                    "a failed download must not resurrect the old plan"
                );
                super::install_docs_update(cx);
                assert!(
                    matches!(
                        cx.global::<DocsUpdaterState>().update_status,
                        super::UpdatePanelStatus::Error(_)
                    ),
                    "install cannot execute the previous plan after failure"
                );
            });
            cx.quit();
            return Ok(());
        }
        use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
        let root = liora_updater::private_update_cache_dir(
            "liora-docs-state-tests",
            env!("CARGO_PKG_VERSION"),
            None,
        )?;
        let base = root.join(format!("failure-{}", std::process::id()));
        std::fs::DirBuilder::new().mode(0o700).create(&base)?;
        std::fs::set_permissions(&base, std::fs::Permissions::from_mode(0o777))?;
        let result = std::process::Command::new(std::env::current_exe()?)
            .args([
                "--exact",
                "markdown::tests::updater_failed_download_cannot_install_a_previous_plan",
                "--nocapture",
            ])
            .env(CHILD, "1")
            .env("LIORA_UPDATE_CACHE", &base)
            .output();
        std::fs::remove_dir(&base)?;
        let result = result?;
        assert!(
            result.status.success(),
            "{}{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        Ok(())
    }

    fn init_updater_test(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            crate::init_liora_with_options(cx, crate::docs_liora_options());
            cx.set_global(DocsUpdaterState {
                update_status: UpdatePanelStatus::Idle,
                install_plan: None,
            });
        });
    }

    #[gpui::test]
    fn updater_about_busy_controls_are_skipped_by_rendered_focus(cx: &mut gpui::TestAppContext) {
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            struct AboutControls {
                shell: Entity<DocsShell>,
                page: Entity<DocsPageView>,
                sentinel: gpui::FocusHandle,
            }
            impl Render for AboutControls {
                fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                    let panel = self.shell.update(cx, |shell, cx| {
                        shell
                            .render_about_panel(self.page.clone(), cx)
                            .into_any_element()
                    });
                    div()
                        .size_full()
                        .flex()
                        .flex_col()
                        .child(div().flex_1().min_h_0().child(panel))
                        .child(div().track_focus(&self.sentinel).child("Focus sentinel"))
                }
            }
            init_updater_test(cx);
            let shell = cx.update(|cx| {
                render_docs_shell(
                    WindowFrameMode::System,
                    crate::set_docs_frame_mode,
                    crate::request_docs_window_close,
                    cx,
                )
            });
            let page = cx.new(|cx| DocsPageView::new("", cx));
            let sentinel = cx.update(|cx| cx.focus_handle().tab_stop(true));
            let handle = cx.add_window(|_, _| AboutControls {
                shell,
                page,
                sentinel: sentinel.clone(),
            });
            let mut window = gpui::VisualTestContext::from_window(handle.into(), cx);
            window.update(|window, cx| {
                window.resize(gpui::size(px(1200.), px(900.)));
                cx.global_mut::<DocsUpdaterState>().install_plan =
                    Some(liora_updater::build_install_plan(
                        "sample",
                        liora_updater::Platform::LinuxX64,
                        &liora_updater::ReleaseAsset {
                            name: "sample-linux-x64.tar.gz".into(),
                            download_url: String::new(),
                            size: 0,
                        },
                        "constructed-package.tar.gz",
                    ));
            });
            for status in [
                UpdatePanelStatus::Checking,
                UpdatePanelStatus::Downloading("constructed".into()),
            ] {
                window.update(|window, cx| {
                    cx.global_mut::<DocsUpdaterState>().update_status = status;
                    window.draw(cx).clear(cx);
                    window.focus(&sentinel, cx);
                    window.focus_next(cx);
                    assert_eq!(window.focused(cx), Some(sentinel.clone()));
                    window.focus_prev(cx);
                    assert_eq!(window.focused(cx), Some(sentinel.clone()));
                });
            }
            window.update(|window, cx| {
                cx.global_mut::<DocsUpdaterState>().update_status =
                    UpdatePanelStatus::Downloaded("constructed".into());
                window.draw(cx).clear(cx);
                window.focus(&sentinel, cx);
                let mut controls = Vec::new();
                for _ in 0..3 {
                    window.focus_next(cx);
                    let focus = window
                        .focused(cx)
                        .ok_or("Rendered update control missing")?;
                    assert_ne!(focus, sentinel);
                    assert!(!controls.contains(&focus));
                    controls.push(focus);
                }
                window.focus_next(cx);
                assert_eq!(window.focused(cx), Some(sentinel.clone()));
                Ok::<(), Box<dyn std::error::Error>>(())
            })?;
            Ok(())
        })();
        assert!(result.is_ok(), "{result:?}");
    }

    #[gpui::test]
    fn updater_reopen_retains_busy_completion_and_constructed_plan(cx: &mut gpui::TestAppContext) {
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            use std::{cell::Cell, rc::Rc};

            init_updater_test(cx);
            cx.update(|cx| {
                cx.set_quit_mode(gpui::QuitMode::Explicit);
                cx.global_mut::<DocsUpdaterState>().update_status =
                    UpdatePanelStatus::Downloading("constructed".into());
            });
            let open_about = |cx: &mut gpui::TestAppContext| -> Result<gpui::AnyWindowHandle, Box<dyn std::error::Error>> {
            let handle: gpui::AnyWindowHandle = cx.update(|cx| {
                let mut options = crate::docs_window_options(cx, WindowFrameMode::System, None);
                // TestPlatform does not implement native maximize
                options.window_bounds = Some(gpui::WindowBounds::Windowed(gpui::Bounds::new(
                    gpui::point(px(0.), px(0.)),
                    gpui::size(px(1680.), px(1080.)),
                )));
                cx.open_window(options, |window, cx| {
                    liora_core::attach_system_theme_observer(window, cx);
                    render_docs_shell(
                        WindowFrameMode::System,
                        crate::set_docs_frame_mode,
                        crate::request_docs_window_close,
                        cx,
                    )
                })
            })?.into();
            handle.update(cx, |_, window, cx| -> Result<(), Box<dyn std::error::Error>> {
                let root = window.root::<DocsShell>().flatten().ok_or("Docs shell root missing")?;
                let about = DOC_PAGES
                    .iter()
                    .position(|page| page.title == "About")
                    .ok_or("About docs page missing")?;
                root.update(cx, |docs, _| docs.selected = about);
                Ok(())
            })??;
            Ok(handle)
        };
            let draw_status = |handle: gpui::AnyWindowHandle,
                               expected: &str,
                               cx: &mut gpui::TestAppContext|
             -> Result<(), Box<dyn std::error::Error>> {
                let label = handle.update(cx, |_, window, cx| {
                    window.draw(cx).clear(cx);
                    cx.global::<DocsUpdaterState>().update_status.label(cx)
                })?;
                assert_eq!(label, expected);
                Ok(())
            };

            let first = open_about(cx)?;
            first.update(cx, |_, window, cx| {
                crate::hide_docs_window_in_place(window, cx)
            })?;
            assert!(cx.windows().is_empty());
            let reopened = open_about(cx)?;
            let busy_label =
                cx.read(|cx| UpdatePanelStatus::Downloading("constructed".into()).label(cx));
            draw_status(reopened, &busy_label, cx)?;
            cx.update(|cx| {
                super::check_docs_update(cx);
                super::download_docs_update(cx);
                super::install_docs_update(cx);
                assert!(matches!(
                    &cx.global::<DocsUpdaterState>().update_status,
                    UpdatePanelStatus::Downloading(version) if version == "constructed"
                ));
            });

            let notifications = Rc::new(Cell::new(0));
            let observed = notifications.clone();
            let _subscription = reopened.update(
                cx,
                |_, window, cx| -> Result<_, Box<dyn std::error::Error>> {
                    let root = window
                        .root::<DocsShell>()
                        .flatten()
                        .ok_or("Docs shell root missing")?;
                    Ok(cx.observe(&root, move |_, _| observed.set(observed.get() + 1)))
                },
            )??;
            let plan = liora_updater::build_install_plan(
                "sample",
                liora_updater::Platform::LinuxX64,
                &liora_updater::ReleaseAsset {
                    name: "sample-linux-x64.tar.gz".into(),
                    download_url: String::new(),
                    size: 0,
                },
                "constructed-package.tar.gz",
            );
            let instructions = super::install_plan_description(&plan);
            let expected_plan = plan.clone();
            let completion = cx.update(|cx| {
                let async_cx = cx.to_async();
                cx.foreground_executor().spawn(async move {
                    async_cx.update(move |cx| {
                        cx.global_mut::<DocsUpdaterState>()
                            .finish_download(Ok(Some(("constructed".into(), plan))));
                    })
                })
            });
            cx.run_until_parked();
            cx.foreground_executor().block_test(completion);
            assert!(
                notifications.get() > 0,
                "the reopened shell must be notified of completion"
            );
            let downloaded_label =
                cx.read(|cx| UpdatePanelStatus::Downloaded("constructed".into()).label(cx));
            draw_status(reopened, &downloaded_label, cx)?;
            cx.read(|cx| {
                assert_eq!(
                    cx.global::<DocsUpdaterState>().install_plan.as_ref(),
                    Some(&expected_plan)
                );
            });

            reopened.update(cx, |_, window, cx| {
                crate::hide_docs_window_in_place(window, cx)
            })?;
            assert!(cx.windows().is_empty());
            let ready = open_about(cx)?;
            draw_status(ready, &downloaded_label, cx)?;
            cx.read(|cx| {
                assert_eq!(
                    cx.global::<DocsUpdaterState>().install_plan.as_ref(),
                    Some(&expected_plan)
                );
            });
            let mut window = gpui::VisualTestContext::from_window(ready, cx);
            window.update(|window, cx| {
                window.blur(cx);
                window.focus_prev(cx);
            });
            window.simulate_keystrokes("enter");
            window.update(|window, cx| -> Result<(), Box<dyn std::error::Error>> {
                let keystroke = gpui::Keystroke::parse_with_os("enter", cx.platform_info().os)?;
                window.dispatch_event(
                    gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                    cx,
                );
                Ok(())
            })?;
            cx.read(|cx| {
                assert_eq!(
                    cx.global::<DocsUpdaterState>().install_plan.as_ref(),
                    Some(&expected_plan)
                );
                assert!(matches!(
                    &cx.global::<DocsUpdaterState>().update_status,
                    UpdatePanelStatus::ManualInstall(detail) if detail == &instructions
                ));
            });
            ready.update(cx, |_, window, cx| {
                crate::hide_docs_window_in_place(window, cx)
            })?;

            for completion in [
                Ok(None),
                Err(liora_updater::UpdaterError::Io(std::io::Error::other(
                    "constructed completion error",
                ))),
            ] {
                let failed = completion.is_err();
                let shell = open_about(cx)?;
                cx.update(|cx| {
                    let updater = cx.global_mut::<DocsUpdaterState>();
                    updater.install_plan = None;
                    updater.update_status = UpdatePanelStatus::Downloading("constructed".into());
                });
                shell.update(cx, |_, window, cx| {
                    crate::hide_docs_window_in_place(window, cx)
                })?;
                assert!(cx.windows().is_empty());
                cx.update(|cx| {
                    cx.global_mut::<DocsUpdaterState>()
                        .finish_download(completion)
                });
                let expected = cx.read(|cx| {
                    let updater = cx.global::<DocsUpdaterState>();
                    assert!(updater.install_plan.is_none());
                    if failed {
                        assert!(
                            matches!(&updater.update_status, UpdatePanelStatus::Error(message)
                        if message.contains("constructed completion error"))
                        );
                    } else {
                        assert!(
                            matches!(&updater.update_status, UpdatePanelStatus::UpToDate(version)
                        if version == env!("CARGO_PKG_VERSION"))
                        );
                    }
                    updater.update_status.label(cx)
                });
                let reopened = open_about(cx)?;
                draw_status(reopened, &expected, cx)?;
                cx.read(|cx| assert!(cx.global::<DocsUpdaterState>().install_plan.is_none()));
                reopened.update(cx, |_, window, cx| {
                    crate::hide_docs_window_in_place(window, cx)
                })?;
                assert!(cx.windows().is_empty());
            }
            Ok(())
        })();
        assert!(result.is_ok(), "{result:?}");
    }

    #[cfg(target_os = "linux")]
    #[gpui::test]
    fn updater_install_reaps_launched_processes(cx: &mut gpui::TestAppContext) {
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            init_updater_test(cx);
            let directory = std::env::temp_dir()
                .join(format!("liora-docs-updater-reap-{}", std::process::id()));
            std::fs::create_dir(&directory)?;
            let mut unreaped = Vec::new();
            for (system_open, exit_code) in [(false, "0"), (true, "17")] {
                let pid_path = directory.join(if system_open { "open.pid" } else { "run.pid" });
                let args = vec![
                    "-c".into(),
                    "printf '%s' \"$$\" > \"$1\"; exit \"$2\"".into(),
                    "liora-updater-child".into(),
                    pid_path.display().to_string(),
                    exit_code.into(),
                ];
                let mut plan = liora_updater::build_install_plan(
                    "sample",
                    liora_updater::Platform::LinuxX64,
                    &liora_updater::ReleaseAsset {
                        name: "sample.AppImage".into(),
                        download_url: String::new(),
                        size: 0,
                    },
                    "/bin/sh",
                );
                plan.action = if system_open {
                    liora_updater::InstallAction::OpenWithSystem {
                        program: "/bin/sh".into(),
                        args,
                    }
                } else {
                    liora_updater::InstallAction::RunExecutable {
                        program: "/bin/sh".into(),
                        args,
                    }
                };
                cx.update(|cx| {
                    cx.global_mut::<DocsUpdaterState>().install_plan = Some(plan);
                    super::install_docs_update(cx);
                    assert!(matches!(
                        cx.global::<DocsUpdaterState>().update_status,
                        super::UpdatePanelStatus::Installing(_)
                    ));
                    assert!(!cx.global::<DocsUpdaterState>().update_status.is_busy());
                });
                let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
                let pid = loop {
                    if let Ok(pid) = std::fs::read_to_string(&pid_path)
                        && let Ok(pid) = pid.parse::<u32>()
                    {
                        break pid;
                    }
                    assert!(std::time::Instant::now() < deadline, "child did not start");
                    std::thread::sleep(std::time::Duration::from_millis(5));
                };
                let process = std::path::PathBuf::from(format!("/proc/{pid}/stat"));
                loop {
                    cx.run_until_parked();
                    let state = match std::fs::read_to_string(&process) {
                        Ok(state) => state,
                        Err(error) if error.kind() == std::io::ErrorKind::NotFound => break,
                        Err(error) => return Err(error.into()),
                    };
                    if std::time::Instant::now() >= deadline {
                        unreaped.push(state);
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
            }
            std::fs::remove_dir_all(directory)?;
            cx.update(|cx| {
                assert!(matches!(
                    cx.global::<DocsUpdaterState>().update_status,
                    super::UpdatePanelStatus::Installing(_)
                ));
                assert!(!cx.global::<DocsUpdaterState>().update_status.is_busy());
            });
            assert!(
                unreaped.is_empty(),
                "unreaped update children: {unreaped:?}"
            );
            Ok(())
        })();
        assert!(result.is_ok(), "{result:?}");
    }

    #[gpui::test]
    fn updater_install_manual_keeps_instructions_without_launching(cx: &mut gpui::TestAppContext) {
        init_updater_test(cx);
        let plan = liora_updater::build_install_plan(
            "sample",
            liora_updater::Platform::LinuxX64,
            &liora_updater::ReleaseAsset {
                name: "sample-linux-x64.tar.gz".into(),
                download_url: String::new(),
                size: 0,
            },
            "verified-package.tar.gz",
        );
        assert!(matches!(
            &plan.action,
            liora_updater::InstallAction::Manual { .. }
        ));
        let instructions = super::install_plan_description(&plan);
        cx.update(|cx| {
            let updater = cx.global_mut::<DocsUpdaterState>();
            updater.install_plan = Some(plan);
            updater.update_status = UpdatePanelStatus::Downloaded("verified".into());
            super::install_docs_update(cx);
            let status = &cx.global::<DocsUpdaterState>().update_status;
            assert!(
                !matches!(status, UpdatePanelStatus::Installing(_)),
                "manual instructions must not report an installer launch"
            );
            assert!(status.label(cx).contains(&instructions));
            assert!(!status.is_busy());
            assert_ne!(status.status_bar_icon(), "syncing");
        });
    }

    #[test]
    fn updater_install_launch_status_is_not_running_work() {
        let status = UpdatePanelStatus::Installing("launched".into());
        assert!(!status.is_busy());
        assert_ne!(status.status_bar_icon(), "syncing");
    }

    #[test]
    fn updater_error_label_uses_the_current_danger_color() {
        let error = UpdatePanelStatus::Error("status code 403".into());
        for theme in [liora_theme::Theme::light(), liora_theme::Theme::dark()] {
            assert_eq!(error.label_color(&theme), theme.danger.base);
            assert_ne!(error.label_color(&theme), theme.primary.base);
            assert_eq!(
                UpdatePanelStatus::Downloaded("verified".into()).label_color(&theme),
                theme.primary.base,
            );
        }
    }

    #[gpui::test]
    fn updater_download_invalidates_previous_install_plan(cx: &mut gpui::TestAppContext) {
        init_updater_test(cx);
        let plan = liora_updater::build_install_plan(
            "sample",
            liora_updater::Platform::LinuxX64,
            &liora_updater::ReleaseAsset {
                name: "sample-linux-x64.tar.gz".into(),
                download_url: String::new(),
                size: 0,
            },
            "old-verified-package.tar.gz",
        );
        cx.update(|cx| {
            let updater = cx.global_mut::<DocsUpdaterState>();
            updater.install_plan = Some(plan);
            updater.update_status = UpdatePanelStatus::Downloaded("old".into());
            super::download_docs_update(cx);
            assert!(
                cx.global::<DocsUpdaterState>().install_plan.is_none(),
                "starting a new download must revoke the old plan"
            );
            super::install_docs_update(cx);
            assert!(
                matches!(
                    cx.global::<DocsUpdaterState>().update_status,
                    super::UpdatePanelStatus::Downloading(_)
                ),
                "install must not replace an in-flight download status"
            );
        });
    }

    #[gpui::test]
    fn updater_in_flight_actions_cannot_replace_each_other(cx: &mut gpui::TestAppContext) {
        init_updater_test(cx);
        cx.update(|cx| {
            super::check_docs_update(cx);
            super::download_docs_update(cx);
            assert!(
                matches!(
                    cx.global::<DocsUpdaterState>().update_status,
                    super::UpdatePanelStatus::Checking
                ),
                "a download must not overlap the active check"
            );
        });
        cx.update(|cx| {
            cx.global_mut::<DocsUpdaterState>().update_status =
                UpdatePanelStatus::Downloading("active".into());
            super::check_docs_update(cx);
            assert!(matches!(cx.global::<DocsUpdaterState>().update_status, UpdatePanelStatus::Downloading(_)),
                "a check must not overlap the active download");
            super::download_docs_update(cx);
            assert!(matches!(&cx.global::<DocsUpdaterState>().update_status, UpdatePanelStatus::Downloading(tag) if tag == "active"),
                "a second download must not replace the active request");
        });
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn unsafe_update_cache_is_rejected_before_network() -> Result<(), Box<dyn std::error::Error>> {
        const CHILD: &str = "LIORA_CACHE_REGRESSION_CHILD";
        if std::env::var_os(CHILD).is_some() {
            let updater = super::liora_updater().with_api_base("http://127.0.0.1:9");
            let result = super::download_docs_update_sync(&updater);
            assert!(matches!(
                result,
                Err(liora_updater::UpdaterError::Io(error))
                    if error.kind() == std::io::ErrorKind::PermissionDenied
            ));
            return Ok(());
        }
        use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
        let root = liora_updater::private_update_cache_dir(
            "liora-docs-cache-tests",
            env!("CARGO_PKG_VERSION"),
            None,
        )?;
        let mut sequence = 0;
        let base = loop {
            let path = root.join(format!("rejection-{}-{sequence}", std::process::id()));
            match std::fs::DirBuilder::new().mode(0o700).create(&path) {
                Ok(()) => break path,
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => sequence += 1,
                Err(error) => return Err(error.into()),
            }
        };
        std::fs::set_permissions(&base, std::fs::Permissions::from_mode(0o777))?;
        let result = std::process::Command::new(std::env::current_exe()?)
            .args([
                "--exact",
                "markdown::tests::unsafe_update_cache_is_rejected_before_network",
                "--nocapture",
            ])
            .env(CHILD, "1")
            .env("LIORA_UPDATE_CACHE", &base)
            .output();
        std::fs::remove_dir_all(&base)?;
        let result = result?;
        assert!(
            result.status.success(),
            "{}{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(String::from_utf8_lossy(&result.stdout).contains("1 passed; 0 failed"));
        Ok(())
    }
    use super::*;

    #[gpui::test]
    fn closable_alert_dismissal_preserves_docs_virtual_row(cx: &mut gpui::TestAppContext) {
        struct PageWindow(Entity<DocsPageView>);
        impl Render for PageWindow {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().size_full().child(self.0.clone())
            }
        }
        cx.update(liora_components::init_liora);
        let document = MarkdownDocument::parse(ALERT_DOC);
        let demo_row = document
            .blocks
            .iter()
            .position(|block| {
                matches!(block, Block::LiveDemo { component } if component.as_ref() == "AlertClosable")
            })
            .expect("closable Alert live row");
        let page = cx.new(|cx| DocsPageView::new(ALERT_DOC, cx));
        let list = page.read_with(cx, |page, _| page.virtual_list.clone());
        let state = list.read_with(cx, |list, _| list.list_state());
        let page_id = page.entity_id();
        let list_id = list.entity_id();
        let retained_page = page.clone();
        let handle = cx.add_window(move |_, _| PageWindow(page));
        let mut window = gpui::VisualTestContext::from_window(handle.into(), cx);
        window.simulate_resize(gpui::size(px(1200.0), px(650.0)));
        window.update(|window, cx| {
            window.draw(cx).clear(cx);
            state.scroll_to(gpui::ListOffset {
                item_ix: demo_row,
                offset_in_item: px(0.0),
            });
            window.refresh();
        });
        window.update(|window, cx| window.draw(cx).clear(cx));
        let before = state.logical_scroll_top();
        let before_bounds = state.bounds_for_item(demo_row).expect("live row bounds");
        let close = window
            .debug_bounds("alert-close")
            .expect("live native close button");
        assert!(state.viewport_bounds().intersects(&close));
        let track_left = state.viewport_bounds().right()
            - liora_components::scrollbar::virtual_scrollbar_hit_width();
        assert!(
            close.right() <= track_left,
            "the complete close button must be clear of the overlay scrollbar track"
        );
        window.simulate_click(close.center(), gpui::Modifiers::none());
        window.update(|window, cx| window.draw(cx).clear(cx));
        let after = state.logical_scroll_top();
        let after_bounds = state
            .bounds_for_item(demo_row)
            .expect("retained live row bounds");
        assert_eq!(
            after.item_ix, before.item_ix,
            "dismissal must retain the live row anchor"
        );
        assert_eq!(after.offset_in_item, before.offset_in_item);
        assert!(state.viewport_bounds().intersects(&after_bounds));
        assert!(
            (after_bounds.origin.y - before_bounds.origin.y).abs() < px(2.0),
            "live row must not jump"
        );
        assert!(
            after_bounds.size.height < before_bounds.size.height,
            "the native callback must replace the second Alert with its shorter Restore button"
        );
        let remaining_close = window
            .debug_bounds("alert-close")
            .expect("the first sibling Alert must remain visible");
        assert!(remaining_close.top() < close.top());
        window.read(|cx| assert_eq!(handle.read(cx).unwrap().0.entity_id(), page_id));
        assert_eq!(
            retained_page.read_with(cx, |page, _| page.virtual_list.entity_id()),
            list_id
        );
    }

    #[gpui::test]
    fn virtualized_table_load_more_preserves_table_and_docs_scroll(cx: &mut gpui::TestAppContext) {
        struct PageWindow(Entity<DocsPageView>);
        impl Render for PageWindow {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().size_full().child(self.0.clone())
            }
        }
        cx.update(liora_components::init_liora);
        const MARKDOWN: &str = "# VirtualizedTable\n\nRetained data-table demo.\n\n::Demo{component=\"VirtualizedTableDataTable\"}::\n\nAfter the table.\n";
        let document = MarkdownDocument::parse(MARKDOWN);
        let demo_row = document
            .blocks
            .iter()
            .position(|block| {
                matches!(block, Block::LiveDemo { component } if component.as_ref() == "VirtualizedTableDataTable")
            })
            .expect("data-table live row");
        let page = cx.new(|cx| DocsPageView::new(MARKDOWN, cx));
        let list = page.read_with(cx, |page, _| page.virtual_list.clone());
        let outer = list.read_with(cx, |list, _| list.list_state());
        let demo = page.read_with(cx, |page, cx| {
            page.live_demos
                .iter()
                .find(|host| host.read(cx).component.as_ref() == "VirtualizedTableDataTable")
                .expect("retained data-table host")
                .read(cx)
                .demo
                .clone()
        });
        let page_id = page.entity_id();
        let list_id = list.entity_id();
        let retained_page = page.clone();
        let handle = cx.add_window(move |_, _| PageWindow(page));
        let mut window = gpui::VisualTestContext::from_window(handle.into(), cx);
        window.simulate_resize(gpui::size(px(1200.0), px(900.0)));
        window.update(|window, cx| {
            window.draw(cx).clear(cx);
            outer.scroll_to(gpui::ListOffset {
                item_ix: demo_row,
                offset_in_item: px(0.0),
            });
            window.refresh();
        });
        window.update(|window, cx| window.draw(cx).clear(cx));
        let table = demo.read_with(cx, |demo, _| {
            demo.virtualized_table_state
                .clone()
                .expect("mounted table handle")
        });
        assert_eq!(table.item_count(), 500);
        window.update(|window, _| {
            table.scroll_to(gpui::ListOffset {
                item_ix: 200,
                offset_in_item: px(7.0),
            });
            window.refresh();
        });
        window.update(|window, cx| window.draw(cx).clear(cx));
        let table_before = table.logical_scroll_top();
        let outer_before = outer.logical_scroll_top();
        let row_before = outer.bounds_for_item(demo_row).expect("live row bounds");
        let table_row_before = table
            .bounds_for_item(200)
            .expect("visible table row bounds");
        let viewport_before = table.viewport_bounds();
        let footer = gpui::point(
            viewport_before.center().x,
            viewport_before.bottom() + px(24.0),
        );
        assert!(
            row_before.contains(&footer),
            "actual footer must be inside the live row"
        );
        window.simulate_click(footer, gpui::Modifiers::none());
        window.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(
            table.item_count(),
            1_000,
            "existing footer must append one page"
        );
        assert_eq!(table.logical_scroll_top().item_ix, table_before.item_ix);
        assert_eq!(
            table.logical_scroll_top().offset_in_item,
            table_before.offset_in_item
        );
        assert_eq!(outer.logical_scroll_top().item_ix, outer_before.item_ix);
        assert_eq!(
            outer.logical_scroll_top().offset_in_item,
            outer_before.offset_in_item
        );
        assert_eq!(outer.bounds_for_item(demo_row).unwrap(), row_before);
        assert_eq!(table.viewport_bounds(), viewport_before);
        assert_eq!(table.bounds_for_item(200).unwrap(), table_row_before);

        table.scroll_to(gpui::ListOffset {
            item_ix: 750,
            offset_in_item: px(0.0),
        });
        window.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        });
        let appended = table
            .bounds_for_item(750)
            .expect("appended row is rendered");
        assert!(table.viewport_bounds().intersects(&appended));
        assert_eq!(outer.logical_scroll_top().item_ix, outer_before.item_ix);
        assert_eq!(
            outer.logical_scroll_top().offset_in_item,
            outer_before.offset_in_item
        );

        let footer = gpui::point(
            viewport_before.center().x,
            viewport_before.bottom() + px(24.0),
        );
        for expected in (1_500..=10_000).step_by(500).chain([10_000]) {
            window.simulate_click(footer, gpui::Modifiers::none());
            window.update(|window, cx| window.draw(cx).clear(cx));
            assert_eq!(table.item_count(), expected);
            assert_eq!(table.logical_scroll_top().item_ix, 750);
            assert_eq!(table.logical_scroll_top().offset_in_item, px(0.0));
            assert_eq!(outer.logical_scroll_top().item_ix, outer_before.item_ix);
            assert_eq!(
                outer.logical_scroll_top().offset_in_item,
                outer_before.offset_in_item
            );
            assert_eq!(outer.bounds_for_item(demo_row).unwrap(), row_before);
        }
        window.read(|cx| assert_eq!(handle.read(cx).unwrap().0.entity_id(), page_id));
        assert_eq!(
            retained_page.read_with(cx, |page, _| page.virtual_list.entity_id()),
            list_id
        );
    }

    #[gpui::test]
    fn form_basic_disabled_role_preserves_editing_and_tab_skips_to_switch(
        app: &mut gpui::TestAppContext,
    ) {
        use std::{cell::RefCell, rc::Rc};

        struct Page(Entity<LiveDemoContent>);
        impl Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                AppWindowFrame::new(
                    "Docs",
                    div().size_full().child(self.0.clone()).child(PortalLayer),
                )
            }
        }

        app.update(liora_components::init_liora);
        let demo = app.new(|cx| LiveDemoContent::new("FormBasic".into(), cx));
        let (name, role, enabled) = demo.read_with(app, |demo, _| {
            (
                demo.form_inputs[0].clone(),
                demo.form_selects[0].clone(),
                demo.form_switches[0].clone(),
            )
        });
        let role_changes = Rc::new(RefCell::new(Vec::new()));
        let enabled_changes = Rc::new(RefCell::new(Vec::new()));
        role.update(app, |role, _| {
            let changes = role_changes.clone();
            role.set_on_change(move |index, _, _| changes.borrow_mut().push(index));
        });
        enabled.update(app, |enabled, _| {
            let changes = enabled_changes.clone();
            enabled.set_on_change(move |checked, _, _| changes.borrow_mut().push(checked));
        });
        let handle = app.add_window(|_, _| Page(demo));
        let mut window = gpui::VisualTestContext::from_window(handle.into(), app);
        window.update(|window, cx| {
            window.draw(cx).clear(cx);
            window.focus_next(cx);
            assert!(name.focus_handle(cx).is_focused(window));
        });
        window.simulate_keystrokes("ctrl-a");
        window.simulate_input("Ada");
        window.update(|window, cx| window.draw(cx).clear(cx));
        let role_bounds = window
            .debug_bounds("select-plain-trigger")
            .expect("actual disabled Role trigger must render");
        window.simulate_click(role_bounds.center(), gpui::Modifiers::none());
        window.update(|window, cx| {
            window.draw(cx).clear(cx);
            assert!(name.focus_handle(cx).is_focused(window));
            assert_eq!(role.read(cx).selected_index(), Some(0));
        });
        window.simulate_input("!");
        window.simulate_keystrokes("tab");
        window.update(|window, cx| {
            window.draw(cx).clear(cx);
            assert!(enabled.focus_handle(cx).is_focused(window));
            assert_eq!(name.read(cx).value().as_ref(), "Ada!");
        });
        window.simulate_keystrokes("space");
        let released = window.update(|window, cx| -> Result<(), Box<dyn std::error::Error>> {
            let keystroke = gpui::Keystroke::parse_with_os("space", cx.platform_info().os)?;
            window.dispatch_event(
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                cx,
            );
            Ok(())
        });
        assert!(released.is_ok(), "{released:?}");
        assert!(!enabled.read_with(app, |enabled, _| enabled.checked()));
        window.simulate_keystrokes("shift-tab");
        window.update(|window, cx| {
            window.draw(cx).clear(cx);
            assert!(name.focus_handle(cx).is_focused(window));
            assert_eq!(role.read(cx).selected_index(), Some(0));
            assert_eq!(name.read(cx).value().as_ref(), "Ada!");
        });
        assert!(role_changes.borrow().is_empty());
        assert_eq!(*enabled_changes.borrow(), [false]);
    }

    #[gpui::test]
    fn form_validation_routes_typing_between_editors(app: &mut gpui::TestAppContext) {
        struct Page(Entity<LiveDemoContent>);
        impl Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                AppWindowFrame::new("Docs", self.0.clone())
            }
        }

        app.update(liora_components::init_liora);
        let demo = app.new(|cx| LiveDemoContent::new("FormValidation".into(), cx));
        let (title, description) = demo.read_with(app, |demo, _| {
            (demo.form_inputs[0].clone(), demo.form_textareas[0].clone())
        });
        let handle = app.add_window(|_, _| Page(demo));
        let mut window = gpui::VisualTestContext::from_window(handle.into(), app);
        window.update(|window, cx| {
            window.draw(cx).clear(cx);
            window.focus_next(cx);
            window.draw(cx).clear(cx);
            assert!(title.focus_handle(cx).is_focused(window));
        });
        window.simulate_input("Title");
        window.simulate_keystrokes("tab");
        window.update(|window, cx| {
            window.draw(cx).clear(cx);
            assert!(description.focus_handle(cx).is_focused(window));
        });
        window.simulate_keystrokes("ctrl-a");
        window.simulate_input("Body");
        window.simulate_keystrokes("shift-tab");
        window.update(|window, cx| {
            window.draw(cx).clear(cx);
            assert!(title.focus_handle(cx).is_focused(window));
        });
        window.simulate_input("!");
        window.update(|_, cx| {
            assert_eq!(title.read(cx).value().as_ref(), "Title!");
            assert_eq!(description.read(cx).value(cx).as_ref(), "Body");
        });
    }

    #[gpui::test]
    fn autocomplete_basic_focus_button_returns_to_editable_input(cx: &mut gpui::TestAppContext) {
        struct Page(Entity<LiveDemoContent>);
        impl Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                AppWindowFrame::new(
                    "Docs",
                    div().size_full().child(self.0.clone()).child(PortalLayer),
                )
            }
        }
        cx.update(liora_components::init_liora);
        let demo = cx.new(|cx| LiveDemoContent::new("AutocompleteBasic".into(), cx));
        let control = demo.read_with(cx, |demo, _| demo.autocompletes[0].clone());
        let focus = control.read_with(cx, |control, cx| control.focus_handle(cx));
        let handle = cx.add_window(move |_, _| Page(demo));
        let mut window = gpui::VisualTestContext::from_window(handle.into(), cx);
        window.update(|window, _| window.activate_window());
        window.run_until_parked();
        window.update(|window, cx| {
            window.draw(cx).clear(cx);
            focus.focus(window, cx);
        });
        window.update(|window, cx| window.draw(cx).clear(cx));
        window.simulate_keystrokes("tab");
        window.update(|window, _| assert!(!focus.is_focused(window)));
        window.update(|window, cx| window.draw(cx).clear(cx));
        window.simulate_keystrokes("enter");
        let release = window.update(|window, cx| -> Result<(), Box<dyn std::error::Error>> {
            let keystroke = gpui::Keystroke::parse_with_os("enter", cx.platform_info().os)?;
            window.dispatch_event(
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                cx,
            );
            Ok(())
        });
        assert!(release.is_ok(), "{release:?}");
        window.update(|window, _| assert!(focus.is_focused(window)));
        window.update(|window, cx| window.draw(cx).clear(cx));
        window.simulate_input("ru");
        for key in ["down", "enter"] {
            window.update(|window, cx| window.draw(cx).clear(cx));
            window.simulate_keystrokes(key);
        }
        assert_eq!(
            control.read_with(cx, |control, cx| control.value(cx)),
            "rust"
        );
    }

    #[gpui::test]
    fn select_basic_live_demo_dismisses_popup_on_escape(cx: &mut gpui::TestAppContext) {
        struct SelectDemoWindow(Entity<LiveDemoContent>);

        impl Render for SelectDemoWindow {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div()
                    .relative()
                    .size_full()
                    .child(self.0.clone())
                    .child(PortalLayer)
            }
        }

        cx.update(liora_components::init_liora);
        let demo = cx.new(|cx| LiveDemoContent::new("SelectBasic".into(), cx));
        let select = demo.read_with(cx, |demo, _| demo.selects[0].clone());
        let handle = cx.add_window(move |_, _| SelectDemoWindow(demo));
        let mut window = gpui::VisualTestContext::from_window(handle.into(), cx);
        let trigger = gpui::point(px(16.0), px(16.0));
        let apple = gpui::point(px(16.0), px(52.0));
        let modifiers = gpui::Modifiers::none();

        window.update(|window, cx| window.draw(cx).clear(cx));
        window.simulate_click(trigger, modifiers);
        window.update(|window, cx| window.draw(cx).clear(cx));
        window.simulate_keystrokes("escape");
        window.update(|window, cx| window.draw(cx).clear(cx));
        window.simulate_click(apple, modifiers);
        assert_eq!(
            select.read_with(cx, |select, _| select.selected_index()),
            Some(1)
        );

        // The same click must select Apple when the popup is open.
        window.simulate_click(trigger, modifiers);
        window.update(|window, cx| window.draw(cx).clear(cx));
        window.simulate_click(apple, modifiers);
        assert_eq!(
            select.read_with(cx, |select, _| select.selected_index()),
            Some(0)
        );
    }

    #[gpui::test]
    fn select_searchable_multiple_and_direct_list_docs_keyboard_outputs(
        cx: &mut gpui::TestAppContext,
    ) {
        struct Page(Entity<LiveDemoContent>);
        impl Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                liora_components::AppWindowFrame::new(
                    "Docs",
                    div().size_full().child(self.0.clone()).child(PortalLayer),
                )
            }
        }
        cx.update(liora_components::init_liora);
        for component in [
            "SelectSearchable",
            "SelectMultiple",
            "SearchableListBasic",
            "SearchableListFiltered",
            "SearchableListEmpty",
        ] {
            let demo = cx.new(|cx| LiveDemoContent::new(component.into(), cx));
            let root = demo.clone();
            let handle = cx.add_window(move |_, _| Page(root));
            let mut window = gpui::VisualTestContext::from_window(handle.into(), cx);
            window.update(|window, cx| window.draw(cx).clear(cx));
            window.update(|window, cx| window.focus_next(cx));
            for key in ["down", "end", "enter"] {
                window.simulate_keystrokes(key);
                window.update(|window, cx| window.draw(cx).clear(cx));
            }
            demo.read_with(cx, |demo, cx| {
                if component == "SelectSearchable" {
                    assert_eq!(
                        demo.select_advanceds[0].read(cx).selected_values_ref(),
                        &[SharedString::from("iced")]
                    );
                } else if component == "SelectMultiple" {
                    assert_eq!(
                        demo.select_advanceds[0].read(cx).selected_values_ref(),
                        &[
                            SharedString::from("button"),
                            SharedString::from("select-search"),
                            SharedString::from("status-bar")
                        ]
                    );
                } else {
                    assert_eq!(
                        demo.searchable_list_selected.as_deref(),
                        if component == "SearchableListEmpty" {
                            None
                        } else {
                            Some("status-bar")
                        }
                    );
                }
            });
            window.update(|window, _| window.remove_window());
        }
    }

    fn docs_menu_group<'a>(
        items: &'a [liora_components::NavigationMenuNode],
        title: &str,
    ) -> &'a liora_components::NavigationMenuGroup {
        items
            .iter()
            .find_map(|node| match node {
                liora_components::NavigationMenuNode::Group(group)
                    if group.title.as_ref() == title =>
                {
                    Some(group)
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("missing docs nav group {title}"))
    }

    fn docs_menu_group_labels(group: &liora_components::NavigationMenuGroup) -> Vec<&str> {
        group
            .children
            .iter()
            .map(|node| match node {
                liora_components::NavigationMenuNode::Item(item) => item.label.as_ref(),
                _ => panic!("Docs nav groups should contain leaf items"),
            })
            .collect()
    }

    #[test]
    fn quick_start_documents_app_level_font_customization() {
        assert!(QUICK_START_DOC.contains("## 9. 应用级字体自定义"));
        assert!(QUICK_START_DOC.contains(r#"src="quick_start/fonts.rs""#));
        assert!(QUICK_START_DOC.contains("Gallery 和 Docs 当前采用同一策略"));
        assert!(QUICK_START_DOC.contains("with_ui_weight(FontWeight::MEDIUM)"));
        assert!(QUICK_START_DOC.contains("with_code_weight"));
        let snippet = load_code_snippet("quick_start/fonts.rs").expect("font snippet should load");
        assert!(snippet.contains("FontWeight"));
        assert!(snippet.contains(".with_ui_weight(FontWeight::MEDIUM)"));
    }

    #[test]
    fn quick_start_documents_automatic_icon_optimizer_setup() {
        assert!(QUICK_START_DOC.contains("## 5. 启用自动图标资源优化"));
        assert!(QUICK_START_DOC.contains("liora-icons-optimizer = \"0.7.0\""));
        assert!(QUICK_START_DOC.contains("target/liora/icons/apps/<app>/assets/liora-icons"));
        assert!(QUICK_START_DOC.contains("不需要手动复制 SVG"));
        assert!(QUICK_START_DOC.contains("LIORA_ICON_DEBUG=1"));
        assert!(QUICK_START_DOC.contains("IconName::all()"));
        let cargo = load_code_snippet("quick_start/app_cargo.toml")
            .expect("quick start cargo snippet should load");
        assert!(cargo.contains("[build-dependencies]"));
        assert!(cargo.contains("liora-icons-optimizer = \"0.7.0\""));
    }

    #[test]
    fn quick_start_documents_platform_menu_setup() {
        assert!(QUICK_START_DOC.contains("## 7. 注册系统平台菜单"));
        assert!(QUICK_START_DOC.contains(r#"src="quick_start/platform_menu.rs""#));
        assert!(QUICK_START_DOC.contains("Menu::register"));
        assert!(load_code_snippet("quick_start/platform_menu.rs").is_some());
    }

    #[test]
    fn gallery_and_docs_share_misans_font_bootstrap_policy() {
        let gallery = include_str!("../../liora-gallery/src/main.rs");
        let docs = include_str!("main.rs");

        for source in [gallery, docs] {
            assert!(source.contains("FontLoadMode::ExternalThenEmbedded"));
            assert!(source.contains("MiSans-Medium.ttf"));
            assert!(source.contains(r#"require_family("MiSans")"#));
            assert!(source.contains(r#"with_ui_families(["MiSans", "Segoe UI", "Arial"])"#));
            assert!(source.contains(".with_ui_weight(FontWeight::MEDIUM)"));
        }
    }

    #[test]
    fn docs_shell_registers_theme_system_page() {
        let titles = DOC_PAGES.iter().map(|page| page.title).collect::<Vec<_>>();
        assert!(titles.contains(&"Theme"));
        assert!(THEME_SYSTEM_DOC.contains("ThemeMode::System"));
        assert!(THEME_SYSTEM_DOC.contains("liora::init_liora_with_mode"));
        assert!(THEME_SYSTEM_DOC.contains("attach_system_theme_observer"));
        assert!(THEME_SYSTEM_DOC.contains("observe_window_appearance"));
        assert!(load_code_snippet("theme/system_mode.rs").is_some());
    }

    #[test]
    fn docs_nav_menu_items_filters_pages_by_search_query() {
        let items = docs_nav_menu_items("codeeditor");
        let control_group = docs_menu_group(&items, "控件");
        let labels = docs_menu_group_labels(control_group);
        assert_eq!(labels, vec!["CodeEditor"]);

        let empty_items = docs_nav_menu_items("definitely-missing-docs-page");
        let liora_components::NavigationMenuNode::Item(empty_item) = &empty_items[0] else {
            panic!("empty docs search should render a placeholder item");
        };
        assert_eq!(empty_item.id.as_ref(), "docs-empty");
        assert_eq!(empty_item.label.as_ref(), "No matching docs");
    }

    #[test]
    fn docs_nav_menu_items_group_pages_by_category_then_title() {
        let items = docs_nav_menu_items("");

        let first_group_title = match &items[0] {
            liora_components::NavigationMenuNode::Group(group) => group.title.as_ref(),
            _ => panic!("Docs nav should start with the About group"),
        };
        assert_eq!(first_group_title, "About");

        let about_group = docs_menu_group(&items, "About");
        let about_labels = docs_menu_group_labels(about_group);
        assert_eq!(
            about_labels,
            vec![
                "About",
                "Overview",
                "Quick Start",
                "Adoption Guide",
                "Architecture",
                "Theme",
                "Locales",
                "Packaging Workflow",
                "Release Candidate",
                "Gallery Dogfooding",
                "Dashboard Patterns",
                "Dashboard State",
                "Authoring",
                "Live Demo",
            ],
            "About group should follow a human reading path instead of alphabetical order"
        );

        let window_group = docs_menu_group(&items, "窗体布局");
        let window_labels = docs_menu_group_labels(window_group);
        assert!(window_labels.contains(&"Container"));
        assert!(window_labels.contains(&"Grid"));
        assert!(window_labels.contains(&"Shell"));
        assert!(window_labels.contains(&"Sidebar"));
        assert!(window_labels.contains(&"TitleBar"));
        assert!(!window_labels.contains(&"Architecture"));
        assert!(!window_labels.contains(&"Authoring"));
        assert!(!window_labels.contains(&"Dashboard Patterns"));

        let icon_group = docs_menu_group(&items, "图标库");
        let icon_labels = docs_menu_group_labels(icon_group);
        assert_eq!(
            icon_labels,
            vec![
                "Icon",
                "Icon Libraries",
                "Icon Optimizer",
                "Lucide Icons",
                "Ant Design Icons",
                "Ionicons",
                "Tabler Icons",
                "Carbon Icons",
                "Material Icons",
            ],
            "Icon group should expose overview, optimizer guide, and one page per bundled icon pack"
        );

        let control_group = docs_menu_group(&items, "控件");
        let control_labels = docs_menu_group_labels(control_group);
        assert!(control_labels.contains(&"Accordion"));
        assert!(control_labels.contains(&"Alert"));
        assert!(control_labels.contains(&"Autocomplete"));
        assert!(control_labels.contains(&"Mention"));
    }

    #[test]
    fn docs_shell_registers_core_documentation_pages() {
        let titles = DOC_PAGES.iter().map(|page| page.title).collect::<Vec<_>>();

        assert!(titles.contains(&"Overview"));
        assert!(titles.contains(&"Quick Start"));
        assert!(titles.contains(&"Architecture"));
        assert!(titles.contains(&"About"));
        assert!(titles.contains(&"Button"));
        assert!(titles.contains(&"Grid"));
        assert!(GRID_DOC.contains("# Grid"));
        assert!(GRID_DOC.contains(r#"::Demo{component="Grid"}::"#));
        assert!(GRID_DOC.contains(r#"src="gallery/grid_demo.rs""#));
        assert!(titles.contains(&"CodeBlock"));
        assert!(titles.contains(&"Input"));
        assert!(titles.contains(&"Switch"));
        assert!(titles.contains(&"Message"));
        assert!(titles.contains(&"Live Demo"));
        assert!(titles.contains(&"Authoring"));
        assert!(DOC_PAGES.len() >= 8);
    }

    #[test]
    fn core_docs_include_operational_gpui_and_liora_guidance() {
        assert!(INTRO_DOC.contains("纯原生 GPUI"));
        assert!(INTRO_DOC.contains("crates/liora-components"));

        for snippet in [
            "quick_start/deps_fedora.sh",
            "quick_start/deps_ubuntu.sh",
            "quick_start/deps_macos.sh",
            "quick_start/deps_windows.ps1",
            "quick_start/create_project.sh",
            "quick_start/app_cargo.toml",
            "quick_start/main_window.rs",
            "quick_start/platform_menu.rs",
            "quick_start/component_view.rs",
            "quick_start/verify.sh",
        ] {
            assert!(QUICK_START_DOC.contains(&format!("src=\"{snippet}\"")));
            assert!(load_code_snippet(snippet).is_some());
        }

        assert!(QUICK_START_DOC.contains("Application"));
        assert!(QUICK_START_DOC.contains("Entity<View>"));
        assert!(QUICK_START_DOC.contains("cx.open_window"));
        assert!(ARCHITECTURE_DOC.contains("Workspace 分层"));
        assert!(ARCHITECTURE_DOC.contains("Live Demo 与代码片段"));
        assert!(ABOUT_DOC.contains("贡献文档的规则"));
        assert!(ABOUT_DOC.contains("GitHub Releases"));
    }

    #[test]
    fn adoption_docs_cover_gallery_docs_public_entrypoints() {
        let titles = DOC_PAGES.iter().map(|page| page.title).collect::<Vec<_>>();
        assert!(titles.contains(&"Adoption Guide"));
        assert!(titles.contains(&"Release Candidate"));
        assert!(ADOPTION_DOC.contains("cargo run -p liora-gallery"));
        assert!(ADOPTION_DOC.contains("cargo run -p liora-docs"));
        assert!(ADOPTION_DOC.contains("liora::init_liora(cx)"));
        assert!(ADOPTION_DOC.contains("liora::init_liora_with_mode"));
        assert!(ADOPTION_DOC.contains("Entity<T>"));
        assert!(!ADOPTION_DOC.contains("liora-minimal-app"));
        assert!(!ADOPTION_DOC.contains("liora-dashboard-app"));
        assert!(include_str!("../../../README.md").contains("cargo run -p liora-gallery"));
        assert!(
            include_str!("../../../CONTRIBUTING.md").contains("cargo doc --workspace --no-deps")
        );
    }

    #[test]
    fn gallery_dogfooding_is_documented_without_standalone_examples() {
        let titles = DOC_PAGES.iter().map(|page| page.title).collect::<Vec<_>>();
        assert!(titles.contains(&"Gallery Dogfooding"));
        assert!(DASHBOARD_APP_DOC.contains("Gallery Dogfooding"));
        assert!(DASHBOARD_APP_DOC.contains("cargo run -p liora-gallery"));
        assert!(DASHBOARD_APP_DOC.contains("cargo run -p liora-docs"));
        assert!(DASHBOARD_APP_DOC.contains(
            "Standalone `minimal-app` and `dashboard-app` binaries are intentionally removed"
        ));
        assert!(!include_str!("../../../Cargo.toml").contains("examples/dashboard-app"));
        assert!(!include_str!("../../../Cargo.toml").contains("examples/minimal-app"));
    }

    #[test]
    fn dashboard_patterns_keep_sample_code_out_of_components() {
        let titles = DOC_PAGES.iter().map(|page| page.title).collect::<Vec<_>>();
        assert!(titles.contains(&"Dashboard Patterns"));
        assert!(DASHBOARD_PATTERNS_DOC.contains("app_metric_card"));
        assert!(DASHBOARD_PATTERNS_DOC.contains("Keep business models"));
        assert!(DASHBOARD_PATTERNS_DOC.contains("window.refresh()"));
        assert!(!DASHBOARD_PATTERNS_DOC.contains("DashboardGrid"));
        assert!(!DASHBOARD_PATTERNS_DOC.contains("dashboard_card"));
        assert!(
            !include_str!("../../../crates/liora-components/src/lib.rs")
                .contains("pub mod dashboard")
        );
        assert!(
            include_str!("../../../apps/liora-gallery/src/main.rs")
                .contains("Gallery theme switched")
        );
    }

    #[test]
    fn dashboard_state_docs_keep_state_in_app_layer() {
        let titles = DOC_PAGES.iter().map(|page| page.title).collect::<Vec<_>>();
        assert!(titles.contains(&"Dashboard State"));
        assert!(DASHBOARD_STATE_DOC.contains("app layer"));
        assert!(DASHBOARD_STATE_DOC.contains("Entity<T>"));
        assert!(DASHBOARD_STATE_DOC.contains("cx.notify()"));
        assert!(DASHBOARD_STATE_DOC.contains("cargo check -p liora-gallery"));
        assert!(!DASHBOARD_STATE_DOC.contains("liora-dashboard-app"));
    }

    #[test]
    fn packaging_docs_explain_ci_and_release_workflow_boundaries() {
        assert!(PACKAGING_WORKFLOW_DOC.contains(".github/workflows/ci.yml"));
        assert!(PACKAGING_WORKFLOW_DOC.contains(".github/workflows/package.yml"));
        assert!(PACKAGING_WORKFLOW_DOC.contains(".github/workflows/release-sdk.yml"));
        assert!(PACKAGING_WORKFLOW_DOC.contains("Should publish release assets?"));
        assert!(PACKAGING_WORKFLOW_DOC.contains("`rust-quality`"));
        assert!(PACKAGING_WORKFLOW_DOC.contains("`packaging-dry-run`"));
        assert!(
            PACKAGING_WORKFLOW_DOC.contains("Only `v*` tag runs publish GitHub Release assets")
        );
        assert!(PACKAGING_WORKFLOW_DOC.contains("CRATES_IO_TOKEN"));
        assert!(PACKAGING_WORKFLOW_DOC.contains("multiple-location `gpui` dependency"));
        assert!(
            PACKAGING_WORKFLOW_DOC
                .contains("Docs is released as cross-platform raw executables only")
        );
        assert!(
            PACKAGING_WORKFLOW_DOC.contains(
                "Gallery is released as raw executables and as installer/package artifacts"
            )
        );
        assert!(PACKAGING_WORKFLOW_DOC.contains("If a step builds installers, uploads artifacts, or calls `gh release`, it belongs only in `package.yml`."));
        assert!(PACKAGING_WORKFLOW_DOC.contains(
            "If a step publishes crates.io SDK crates, it belongs only in `release-sdk.yml`."
        ));
    }

    #[test]
    fn ci_workflow_splits_workspace_and_packaging_dry_run_jobs() {
        let ci = include_str!("../../../.github/workflows/ci.yml");

        assert!(ci.contains("rust-quality:"));
        assert!(ci.contains("packaging-dry-run:"));
        assert!(ci.contains("cargo check --workspace --all-targets"));
        assert!(ci.contains("cargo run -p xtask -- package validate"));
        assert!(ci.contains("cargo run -p xtask -- package install-smoke --app gallery --format platform-defaults --dry-run"));
        assert!(ci.contains("Install Linux native build dependencies"));
        assert!(ci.contains("Install packaging dry-run tools"));
        assert!(!ci.contains("rpm"));
        assert!(!ci.contains("zsync"));
    }

    #[test]
    fn packaging_docs_and_workflows_include_release_readiness_gate() {
        let ci = include_str!("../../../.github/workflows/ci.yml");
        let package = include_str!("../../../.github/workflows/package.yml");
        let sdk = include_str!("../../../.github/workflows/release-sdk.yml");

        assert!(PACKAGING_WORKFLOW_DOC.contains("package release-readiness"));
        assert!(PACKAGING_WORKFLOW_DOC.contains("packaging/signing-policy.md"));
        assert!(PACKAGING_WORKFLOW_DOC.contains("LIORA_REQUIRE_SIGNING=true"));
        assert!(ci.contains("Release readiness dry-run policy check"));
        assert!(ci.contains("cargo run -p xtask -- package release-readiness"));
        assert!(package.contains("Check release readiness policy"));
        assert!(package.contains("cargo run --release -p xtask -- package validate"));
        assert!(package.contains("cargo run --release -p xtask -- package release-readiness"));
        assert!(package.contains("LIORA_REQUIRE_SIGNING"));
        assert!(package.contains("LIORA_MACOS_CODESIGN_IDENTITY"));
        assert!(package.contains("LIORA_WINDOWS_SIGNTOOL_CERT_PATH"));
        assert!(sdk.contains("CRATES_IO_TOKEN"));
        assert!(sdk.contains("Audit crates.io SDK metadata"));
        assert!(sdk.contains("Package independently publishable crates"));
        assert!(sdk.contains("Verify patched crates.io consumer"));
        assert!(sdk.contains("liora-theme liora-icons-optimizer liora-tray liora-packager liora-updater liora-core liora-icons liora-icons-lucide liora-icons-antd liora-icons-ionic liora-icons-tabler liora-icons-carbon liora-icons-material liora-components liora liora-webview"));
        assert!(sdk.contains("cargo publish -p"));
        assert!(!sdk.contains(concat!("cargo publish -p \"$crate\" ", "--", "token")));
    }

    #[gpui::test]
    fn clipboard_docs_shared_fallback_copies_fixed_text_after_tab(app: &mut gpui::TestAppContext) {
        struct ClipboardWindow(Entity<LiveDemoContent>);
        impl Render for ClipboardWindow {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                liora_components::AppWindowFrame::new("Docs Clipboard test", self.0.clone())
            }
        }
        app.update(liora_components::init_liora);
        let demo = app.new(|cx| LiveDemoContent::new("Clipboard".into(), cx));
        let retained = demo.read_with(app, |demo, _| {
            demo.gallery_demo.as_ref().unwrap().entity_id()
        });
        let handle = app.add_window(|_, _| ClipboardWindow(demo.clone()));
        let mut window = gpui::VisualTestContext::from_window(handle.into(), app);
        window.update(|window, cx| {
            window.resize(gpui::size(px(1200.), px(1000.)));
            window.draw(cx).clear(cx);
            window.focus_next(cx);
            window.draw(cx).clear(cx);
        });
        window.simulate_keystrokes("ctrl-a");
        window.simulate_input("edited live input");
        window.simulate_keystrokes("tab");
        window.update(|window, cx| window.draw(cx).clear(cx));
        let owner = window
            .update(|window, cx| window.focused(cx))
            .expect("Copy Tab owner");
        for key in ["enter", "space"] {
            app.write_to_clipboard(gpui::ClipboardItem::new_string("sentinel".into()));
            window.simulate_keystrokes(key);
            assert_eq!(
                app.read_from_clipboard()
                    .and_then(|item| item.text())
                    .as_deref(),
                Some("sentinel")
            );
            window.update(|window, cx| {
                window.dispatch_event(
                    gpui::PlatformInput::KeyUp(gpui::KeyUpEvent {
                        keystroke: gpui::Keystroke::parse(key).unwrap(),
                    }),
                    cx,
                );
                window.draw(cx).clear(cx);
            });
            assert_eq!(
                app.read_from_clipboard()
                    .and_then(|item| item.text())
                    .as_deref(),
                Some("Liora 原生剪贴板 🦀")
            );
        }
        window.simulate_keystrokes("tab");
        window.update(|window, cx| window.draw(cx).clear(cx));
        assert_ne!(
            window.update(|window, cx| window.focused(cx)),
            Some(owner.clone())
        );
        window.simulate_keystrokes("shift-tab");
        demo.update(app, |_, cx| cx.notify());
        window.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(window.update(|window, cx| window.focused(cx)), Some(owner));
        assert_eq!(
            demo.read_with(app, |demo, _| demo
                .gallery_demo
                .as_ref()
                .unwrap()
                .entity_id()),
            retained
        );
        app.quit();
    }

    #[test]
    fn icon_catalog_middle_ellipsis_keeps_prefix_and_suffix() {
        assert_eq!(
            middle_ellipsis(
                "IbmOpenshiftContainerPlatformOnVpcForRegulatedIndustries",
                24
            ),
            "IbmOpenshi...Industries"
        );
        assert_eq!(middle_ellipsis("ShortName", 24), "ShortName");
    }

    #[test]
    fn focus_trap_gallery_demo_renders_visible_interactive_surface() {
        let source = include_str!("../../liora-gallery/src/demos/focus_trap_demo.rs");

        assert!(source.contains("showcase_card_wide"));
        assert!(source.contains("Trap preview"));
        assert!(source.contains("Button::new(\"Focus previous\")"));
        assert!(source.contains("Input::new(\"\", cx)"));
        assert!(source.contains("FocusTrap::new().disabled()"));
    }

    #[test]
    fn workspace_package_manifests_have_rc_metadata() {
        let gpui_sdk_manifests = [
            include_str!("../../../crates/liora/Cargo.toml"),
            include_str!("../../../crates/liora-core/Cargo.toml"),
            include_str!("../../../crates/liora-theme/Cargo.toml"),
            include_str!("../../../crates/liora-components/Cargo.toml"),
            include_str!("../../../crates/liora-icons/Cargo.toml"),
            include_str!("../../../crates/liora-icons-lucide/Cargo.toml"),
            include_str!("../../../crates/liora-icons-antd/Cargo.toml"),
            include_str!("../../../crates/liora-icons-ionic/Cargo.toml"),
            include_str!("../../../crates/liora-icons-tabler/Cargo.toml"),
            include_str!("../../../crates/liora-icons-carbon/Cargo.toml"),
            include_str!("../../../crates/liora-icons-material/Cargo.toml"),
            include_str!("../../../crates/liora-tray/Cargo.toml"),
        ];

        for manifest in gpui_sdk_manifests {
            assert!(manifest.contains(r#"license = "Apache-2.0""#));
            assert!(manifest.contains(r#"repository = "https://github.com/yhyzgn/liora""#));
            assert!(manifest.contains("publish = true"));
            assert!(manifest.contains(r#"description = ""#));
        }

        let utility_manifests = [
            include_str!("../../../crates/liora-packager/Cargo.toml"),
            include_str!("../../../crates/liora-updater/Cargo.toml"),
        ];

        for manifest in utility_manifests {
            assert!(manifest.contains(r#"license = "Apache-2.0""#));
            assert!(manifest.contains(r#"repository = "https://github.com/yhyzgn/liora""#));
            assert!(manifest.contains("publish = true"));
            assert!(manifest.contains(r#"description = ""#));
        }

        let private_manifests = [
            include_str!("../../../apps/liora-gallery/Cargo.toml"),
            include_str!("../../../apps/liora-docs/Cargo.toml"),
            include_str!("../../../xtask/Cargo.toml"),
        ];

        for manifest in private_manifests {
            assert!(manifest.contains(r#"license = "Apache-2.0""#));
            assert!(manifest.contains(r#"repository = "https://github.com/yhyzgn/liora""#));
            assert!(manifest.contains("publish = false"));
            assert!(manifest.contains(r#"description = ""#));
        }

        assert!(
            include_str!("../../../packaging/linux/liora-gallery.metainfo.xml")
                .contains("<project_license>Apache-2.0</project_license>")
        );
        assert!(
            include_str!("../../../packaging/linux/liora-docs.metainfo.xml")
                .contains("<project_license>Apache-2.0</project_license>")
        );
    }

    #[test]
    fn virtualized_docs_explain_performance_and_state_model() {
        assert!(VIRTUALIZED_TABLE_DOC.contains("虚拟化性能表现"));
        assert!(VIRTUALIZED_TABLE_DOC.contains("持久 `ListState`"));
        assert!(VIRTUALIZED_TABLE_DOC.contains("splice"));
        assert!(VIRTUALIZED_LIST_DOC.contains("渲染比例约 1%"));
        assert!(VIRTUALIZED_TREE_DOC.contains("未展开分支不会生成行元素"));
    }

    #[test]
    fn menu_docs_cover_preview_and_descriptor_features() {
        assert!(MENU_DOC.contains("GPUI 官方 `Menu` / `MenuItem` / `App::set_menus`"));
        assert!(MENU_DOC.contains("分隔线"));
        assert!(MENU_DOC.contains("嵌套 submenu"));
        assert!(MENU_DOC.contains("GPUI 平台菜单注册"));
        assert!(MENU_DOC.contains("Window Fallback MenuBar"));
        assert!(MENU_DOC.contains("MenuBar"));
        assert!(MENU_DOC.contains("Action Catalog"));
        assert!(MENU_DOC.contains("平台菜单不属于 Docs 内容区的 GPUI 元素树"));
        assert!(MENU_DOC.contains("MenuPlatformRegistration"));
        assert!(MENU_DOC.contains("perform_builtin_actions(false)"));
        assert!(MENU_DOC.contains("OpenFile"));
        assert!(MENU_DOC.contains("OpenFolder"));
        assert!(MENU_DOC.contains("prompt_for_paths"));
        assert!(MENU_DOC.contains("prompt_for_new_path"));
        assert!(MENU_DOC.contains("on_paths_selected"));
        assert!(!MENU_DOC.contains("| 需求 / 环境 |"));
        assert!(MENU_DOC.contains("**需要接入操作系统菜单语义**"));
        assert!(MENU_DOC.contains("**Custom frame / client-side decorations**"));
        let source = include_str!("markdown.rs");
        let menu_bar_demo_source = source
            .split("fn menu_bar_demo")
            .nth(1)
            .and_then(|part| part.split("fn menu_action_catalog").next())
            .unwrap_or_default();
        assert!(menu_bar_demo_source.contains("MenuBar::new(["));
        assert!(!menu_bar_demo_source.contains("Space::new()"));
        assert!(!menu_bar_demo_source.contains(
            ".child(
            liora_components::Menu::new"
        ));
        assert!(load_code_snippet("menu/descriptor.rs").is_some());
        assert!(load_code_snippet("menu/bar.rs").is_some());
        assert!(load_code_snippet("menu/gpui_register.rs").is_some());
        assert!(load_code_snippet("menu/actions.rs").is_some());
    }

    #[test]
    fn component_docs_cover_gallery_registry_coverage() {
        let docs_titles = DOC_PAGES.iter().map(|page| page.title).collect::<Vec<_>>();
        let gallery_keys = liora_gallery::demos::registry()
            .into_iter()
            .map(|entry| entry.name.split_whitespace().next().unwrap())
            .collect::<Vec<_>>();

        for key in &gallery_keys {
            assert!(docs_titles.contains(key), "missing docs page for {key}");
        }
    }

    #[test]
    fn docs_cover_recent_gallery_shell_sidebar_titlebar_tray_mention_changes() {
        let titles = DOC_PAGES.iter().map(|page| page.title).collect::<Vec<_>>();
        for title in ["Shell", "Sidebar", "TitleBar", "Tray", "Mention"] {
            assert!(
                titles.contains(&title),
                "missing docs page for recent Gallery page {title}"
            );
        }

        assert!(SHELL_DOC.contains("ShellFullProduct"));
        assert!(SHELL_DOC.contains("ShellContentFirst"));
        assert!(SHELL_DOC.contains("ShellMinimal"));
        for snippet in [
            "shell/full_product.rs",
            "shell/content_first.rs",
            "shell/minimal.rs",
        ] {
            assert!(SHELL_DOC.contains(&format!("src=\"{snippet}\"")));
            assert!(load_code_snippet(snippet).is_some());
        }

        assert!(SIDEBAR_DOC.contains("SidebarBrand"));
        assert!(SIDEBAR_DOC.contains("SidebarScrollable"));
        assert!(SIDEBAR_DOC.contains("SidebarInspector"));
        assert!(SIDEBAR_DOC.contains("SidebarIconRail"));
        assert!(SIDEBAR_DOC.contains("SidebarCustomSlots"));
        for snippet in [
            "sidebar/brand.rs",
            "sidebar/scrollable.rs",
            "sidebar/inspector.rs",
            "sidebar/icon_rail.rs",
            "sidebar/custom_slots.rs",
        ] {
            assert!(SIDEBAR_DOC.contains(&format!("src=\"{snippet}\"")));
            assert!(load_code_snippet(snippet).is_some());
        }

        assert!(TITLEBAR_DOC.contains("TitleBarControlsRight"));
        assert!(TITLEBAR_DOC.contains("TitleBarControlsLeft"));
        assert!(TITLEBAR_DOC.contains("TitleBarCommandCenter"));
        assert!(TITLEBAR_DOC.contains("TitleBarBorderless"));
        for snippet in [
            "titlebar/window_controls_right.rs",
            "titlebar/window_controls_left.rs",
            "titlebar/command_center.rs",
            "titlebar/borderless.rs",
        ] {
            assert!(TITLEBAR_DOC.contains(&format!("src=\"{snippet}\"")));
            assert!(load_code_snippet(snippet).is_some());
        }

        assert!(TRAY_DOC.contains("TrayControlCenter"));
        assert!(TRAY_DOC.contains("状态栏驻留"));
        assert!(MENTION_DOC.contains("Up"));
        assert!(MENTION_DOC.contains("Down"));
        assert!(MENTION_DOC.contains("Enter"));
        assert!(MENTION_DOC.contains("回填"));
    }

    #[test]
    fn render_markdown_entrypoint_returns_native_element() {
        let _ = render_markdown("# Liora\n\nNative docs");
    }

    #[test]
    fn docs_shell_does_not_append_extra_smoke_button() {
        let source = include_str!("markdown.rs");

        assert_eq!(source.matches(r#"Button::new("Native action")"#).count(), 1);
        assert!(source.contains("DocsPageView"));
    }

    #[test]
    fn interactive_live_demos_are_persistent_entities() {
        let source = include_str!("markdown.rs");

        assert!(source.contains("struct LiveDemoHost"));
        assert!(source.contains("Entity<LiveDemoContent>"));
        assert!(source.contains("inputs: Vec<Entity<Input>>"));
        assert!(source.contains("switches: Vec<Entity<Switch>>"));
    }

    #[test]
    fn parses_heading_and_mixed_inline_paragraph_segments() {
        let document =
            MarkdownDocument::parse("# Liora\n\nHello **bold** and *italic* with `code`.");
        let blocks = document.blocks();

        assert_eq!(blocks.len(), 2);
        assert!(matches!(
            &blocks[0],
            Block::Heading {
                level: HeadingLevel::H1,
                ..
            }
        ));

        let Block::Paragraph(segments) = &blocks[1] else {
            panic!("expected paragraph");
        };

        assert!(segments.iter().any(|segment| segment.style.strong));
        assert!(segments.iter().any(|segment| segment.style.emphasis));
        assert!(segments.iter().any(|segment| segment.style.code));
    }

    #[test]
    fn parses_unordered_and_ordered_lists_with_nested_blocks() {
        let document = MarkdownDocument::parse("- One\n- Two\n\n3. Three\n4. Four");
        let blocks = document.blocks();

        assert_eq!(blocks.len(), 2);
        assert!(matches!(
            &blocks[0],
            Block::List {
                ordered: false,
                items,
                ..
            } if items.len() == 2
        ));
        assert!(matches!(
            &blocks[1],
            Block::List {
                ordered: true,
                start: 3,
                items,
            } if items.len() == 2
        ));
    }

    #[test]
    fn parses_markdown_tables_into_native_table_blocks() {
        let document = MarkdownDocument::parse("| Name | Role |\n| --- | --- |\n| Liora | SDK |\n");
        let blocks = document.blocks();

        let [Block::Table { headers, rows }] = blocks else {
            panic!("expected one table block");
        };

        assert_eq!(headers.len(), 2);
        assert_eq!(inline_plain_text(&headers[0]).as_ref(), "Name");
        assert_eq!(inline_plain_text(&headers[1]).as_ref(), "Role");
        assert_eq!(rows.len(), 1);
        assert_eq!(inline_plain_text(&rows[0][0]).as_ref(), "Liora");
        assert_eq!(inline_plain_text(&rows[0][1]).as_ref(), "SDK");
    }

    #[test]
    fn parses_blockquote_as_nested_block_stack() {
        let document = MarkdownDocument::parse("> Quote **strong**");
        let [Block::BlockQuote(children)] = document.blocks() else {
            panic!("expected one blockquote");
        };

        assert_eq!(children.len(), 1);
        assert!(matches!(&children[0], Block::Paragraph(_)));
    }

    #[test]
    fn parses_fenced_code_block_with_language() {
        let document = MarkdownDocument::parse("```rust src=\"button/types.rs\"\n```");
        let [
            Block::CodeBlock {
                language,
                source,
                code,
            },
        ] = document.blocks()
        else {
            panic!("expected one code block");
        };

        assert_eq!(language.as_ref().map(SharedString::as_ref), Some("rust"));
        assert_eq!(
            source.as_ref().map(SharedString::as_ref),
            Some("button/types.rs")
        );
        assert_eq!(code.as_ref(), "");
    }

    #[test]
    fn loads_external_code_snippets_by_path() {
        assert!(load_code_snippet("button/types.rs").is_some());
        assert!(load_code_snippet("code_block/theme.rs").is_some());
        assert!(load_code_snippet("code_editor/config_file.rs").is_some());
        assert!(load_code_snippet("quick_start/run.sh").is_some());
        assert!(load_code_snippet("missing.rs").is_none());
    }

    #[test]
    fn authored_page_snippets_are_available_to_docs_loader() {
        for page in DOC_PAGES {
            let document = MarkdownDocument::parse(page.markdown);
            for block in document.blocks() {
                assert_page_block_snippets_load(page.title, block);
            }
        }
    }

    fn assert_page_block_snippets_load(page_title: &str, block: &Block) {
        match block {
            Block::CodeBlock {
                source: Some(source),
                ..
            } => {
                assert!(
                    load_code_snippet(source.as_ref()).is_some(),
                    "{page_title} references missing docs loader snippet {source}"
                );
            }
            Block::BlockQuote(children) => {
                for child in children {
                    assert_page_block_snippets_load(page_title, child);
                }
            }
            Block::List { items, .. } => {
                for item in items {
                    for child in item {
                        assert_page_block_snippets_load(page_title, child);
                    }
                }
            }
            _ => {}
        }
    }

    #[test]
    fn quick_start_uses_unified_liora_application_init() {
        let quick_start = include_str!("../content/snippets/quick_start/main_window.rs");
        let gallery = include_str!("../../liora-gallery/src/main.rs");
        let docs = include_str!("main.rs");
        let components = include_str!("../../../crates/liora-components/src/lib.rs");

        for source in [quick_start, gallery, docs] {
            assert!(source.contains("init_liora(cx)"));
            assert!(!source.contains("MessageManager::init(cx)"));
            assert!(!source.contains("Input::register_key_bindings(cx)"));
        }
        assert!(quick_start.contains("init_liora_with_mode"));
        assert!(quick_start.contains("ThemeMode::Dark"));

        for registration in [
            "Input::register_key_bindings(cx)",
            "CodeBlock::register_key_bindings(cx)",
            "CodeEditor::register_key_bindings(cx)",
            "Preview::register_key_bindings(cx)",
            "Text::register_key_bindings(cx)",
            "Paragraph::register_key_bindings(cx)",
            "Title::register_key_bindings(cx)",
            "Tour::register_key_bindings(cx)",
        ] {
            assert!(
                components.contains(registration),
                "unified component init missing {registration}"
            );
        }
    }

    #[test]
    fn bar_chart_negative_live_example_uses_automatic_domain() {
        let chart = bar_chart_negative_example::bar_chart_negative();
        assert_eq!(chart.options().y_domain, None);
        assert_eq!(chart.series().len(), 1);
        assert_eq!(
            chart.series()[0]
                .points
                .iter()
                .map(|point| point.value)
                .collect::<Vec<_>>(),
            vec![-2.0, -1.0]
        );
        let document = MarkdownDocument::parse(BAR_CHART_DOC);
        let mut components = Vec::new();
        collect_live_demo_components(document.blocks(), &mut components);
        assert!(
            components
                .iter()
                .any(|component| component == "BarChartNegative")
        );
        assert_eq!(
            load_code_snippet("bar_chart/negative.rs"),
            Some(include_str!("../content/snippets/bar_chart/negative.rs"))
        );
    }

    #[gpui::test]
    fn group_box_basic_live_layout_matches_authored_snippet(cx: &mut gpui::TestAppContext) {
        use gpui::prelude::*;

        struct GroupBoxLayoutFixture {
            live: gpui::Entity<super::LiveDemoContent>,
        }

        impl gpui::Render for GroupBoxLayoutFixture {
            fn render(
                &mut self,
                _: &mut gpui::Window,
                _: &mut gpui::Context<Self>,
            ) -> impl gpui::IntoElement {
                gpui::div()
                    .flex()
                    .flex_col()
                    .w(gpui::px(600.0))
                    .child(
                        gpui::div()
                            .debug_selector(|| "group-box-live-layout".to_string())
                            .child(self.live.clone()),
                    )
                    .child(
                        gpui::div()
                            .debug_selector(|| "group-box-authored-layout".to_string())
                            .child(super::group_box_basic_example::group_box_basic()),
                    )
            }
        }

        cx.update(liora_components::init_liora);
        let handle = cx.add_window(|_, cx| GroupBoxLayoutFixture {
            live: cx.new(|cx| super::LiveDemoContent::new("GroupBoxBasic".into(), cx)),
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), cx);
        window.update(|window, cx| {
            window.resize(gpui::size(gpui::px(600.0), gpui::px(800.0)));
            window.draw(cx).clear(cx);
        });
        let actual = window.debug_bounds("group-box-live-layout").unwrap();
        let authored = window.debug_bounds("group-box-authored-layout").unwrap();
        assert!(authored.size.height > gpui::px(0.0));
        assert_eq!(actual.size.width, authored.size.width);
        assert_eq!(actual.size.height, authored.size.height);
    }

    #[gpui::test]
    fn result_statuses_live_layout_matches_authored_snippet(cx: &mut gpui::TestAppContext) {
        use gpui::prelude::*;

        struct ResultLayoutFixture {
            live: gpui::Entity<super::LiveDemoContent>,
        }

        impl gpui::Render for ResultLayoutFixture {
            fn render(
                &mut self,
                _: &mut gpui::Window,
                _: &mut gpui::Context<Self>,
            ) -> impl gpui::IntoElement {
                gpui::div()
                    .flex()
                    .flex_col()
                    .w(gpui::px(600.0))
                    .child(
                        gpui::div()
                            .w_full()
                            .flex_shrink_0()
                            .debug_selector(|| "result-live-layout".to_string())
                            .child(self.live.clone()),
                    )
                    .child(
                        gpui::div()
                            .w_full()
                            .flex_shrink_0()
                            .debug_selector(|| "result-authored-layout".to_string())
                            .child(super::result_statuses_example::result_statuses()),
                    )
            }
        }

        cx.update(liora_components::init_liora);
        let handle = cx.add_window(|_, cx| ResultLayoutFixture {
            live: cx.new(|cx| super::LiveDemoContent::new("ResultStatuses".into(), cx)),
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), cx);
        let requested_viewport = gpui::size(gpui::px(600.0), gpui::px(3200.0));
        window.simulate_resize(requested_viewport);
        window.update(|window, cx| {
            window.draw(cx).clear(cx);
        });
        let actual = window.debug_bounds("result-live-layout").unwrap();
        let authored = window.debug_bounds("result-authored-layout").unwrap();
        assert!(authored.size.height > gpui::px(0.0));
        let viewport = window.update(|window, _| window.viewport_size());
        assert_eq!(viewport, requested_viewport);
        assert!(actual.bottom() <= viewport.height);
        assert!(authored.bottom() <= viewport.height);
        assert_eq!(actual.size.width, gpui::px(600.0));
        assert_eq!(actual.size.width, authored.size.width);
        assert_eq!(actual.size.height, authored.size.height);
    }

    #[gpui::test]
    fn highlighted_text_live_copy_keeps_all_segments(app: &mut gpui::TestAppContext) {
        struct Page(Entity<LiveDemoContent>);
        impl Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                AppWindowFrame::new(
                    "Highlighted result",
                    div()
                        .debug_selector(|| "highlighted-live-copy".into())
                        .child(self.0.clone()),
                )
            }
        }

        app.update(liora_components::init_liora);
        let handle = app.add_window(|_, cx| {
            Page(cx.new(|cx| LiveDemoContent::new("HighlightedTextBasic".into(), cx)))
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), app);
        window.update(|window, cx| {
            window.resize(gpui::size(px(600.0), px(160.0)));
            window.draw(cx).clear(cx);
            cx.write_to_clipboard(gpui::ClipboardItem::new_string("before selection".into()));
        });
        let bounds = window.debug_bounds("highlighted-live-copy").unwrap();
        let position = gpui::point(bounds.left() + px(2.0), bounds.center().y);
        assert!(bounds.contains(&position));
        window.simulate_mouse_down(position, gpui::MouseButton::Left, gpui::Modifiers::none());
        window.simulate_mouse_up(position, gpui::MouseButton::Left, gpui::Modifiers::none());
        window.update(|window, cx| window.draw(cx).clear(cx));
        window.simulate_keystrokes("ctrl-a ctrl-c");
        window.update(|_, cx| {
            assert_eq!(
                cx.read_from_clipboard()
                    .and_then(|item| item.text())
                    .as_deref(),
                Some("搜索 Liora 🙂 文档")
            );
        });
    }

    #[gpui::test]
    fn typography_multilingual_actual_live_demo_preserves_native_copy(
        cx: &mut gpui::TestAppContext,
    ) {
        cx.update(liora_components::init_liora);
        cx.add_window(|_, cx| {
            let titles = LiveDemoContent::new("TypographyTitles".into(), cx);
            assert!(
                titles.gallery_demo.is_some(),
                "the actual shared Title factory must resolve"
            );
            titles
        });
        let handle =
            cx.add_window(|_, cx| LiveDemoContent::new("TypographyMultilingual".into(), cx));
        cx.update_window(handle.into(), |_, window, cx| {
            window.resize(gpui::size(px(1200.0), px(800.0)));
            window.draw(cx).clear(cx);
            let position = gpui::point(px(20.0), px(20.0));
            for event in [
                gpui::PlatformInput::MouseDown(gpui::MouseDownEvent { position, button: gpui::MouseButton::Left, ..Default::default() }),
                gpui::PlatformInput::MouseUp(gpui::MouseUpEvent { position, button: gpui::MouseButton::Left, ..Default::default() }),
            ] {
                window.dispatch_event(event, cx);
                window.draw(cx).clear(cx);
            }
            window.dispatch_keystroke(gpui::Keystroke::parse("ctrl-a").unwrap(), cx);
            window.dispatch_keystroke(gpui::Keystroke::parse("ctrl-c").unwrap(), cx);
            assert_eq!(cx.read_from_clipboard().and_then(|item| item.text()).as_deref(), Some("Latin: Liora 0123 · 中文：字体回退 · 日本語：表示 · 한국어: 글꼴 · Emoji: 😀 🚀 · Combining: e\u{301}"));
        }).unwrap();
    }

    #[gpui::test]
    fn area_chart_stacked_live_example_uses_signed_snippet_and_legends(
        cx: &mut gpui::TestAppContext,
    ) {
        cx.update(liora_components::init_liora);
        let chart = area_chart_stacked_example::area_chart_stacked();
        assert_eq!(chart.area_mode(), liora_components::AreaChartMode::Stacked);
        assert_eq!(chart.options().height, px(300.0));
        assert_eq!(
            liora_components::stacked_domain(chart.series()),
            Some((-5.0, 12.0))
        );
        assert_eq!(chart.series().len(), 3);
        for (current, (name, values)) in chart.series().iter().zip([
            ("Desktop", [10.0, 8.0]),
            ("Adjustments", [-5.0, -3.0]),
            ("Mobile", [2.0, 4.0]),
        ]) {
            assert_eq!(current.name.as_ref(), name);
            assert_eq!(current.points.len(), 2);
            for (point, value) in current.points.iter().zip(values) {
                assert_eq!(point.value, value);
            }
        }
        let expected = cx.update(|cx| {
            let palette =
                liora_components::ChartPalette::from_config(cx.global::<liora_core::Config>());
            [0, 1, 2].map(|index| gpui::Background::from(palette.series_color(index).opacity(0.72)))
        });
        let handle = cx.add_window(|_, cx| LiveDemoContent::new("AreaChartStacked".into(), cx));
        cx.update_window(handle.into(), |_, window, cx| {
            window.resize(gpui::size(px(1200.0), px(800.0)));
            window.draw(cx).clear(cx);
            let swatch_size = 10.0 * window.scale_factor();
            let swatches = window
                .painted_quads()
                .into_iter()
                .filter(|quad| {
                    quad.bounds.size.width.0 == swatch_size
                        && quad.bounds.size.height.0 == swatch_size
                })
                .map(|quad| quad.background)
                .collect::<Vec<_>>();
            assert_eq!(swatches.as_slice(), &expected);
        })
        .unwrap();
    }

    #[gpui::test]
    fn finite_chart_boundary_live_candlestick_paints_real_body(cx: &mut gpui::TestAppContext) {
        cx.update(liora_components::init_liora);
        let chart = area_chart_extreme_example::area_chart_extreme();
        assert_eq!(
            liora_components::chart::stacked_domain(chart.series()),
            Some((-f64::MAX, f64::MAX))
        );
        assert_eq!(
            sparkline_tiny_example::sparkline_tiny().resolved_domain(),
            Some((0.0, f64::from_bits(4)))
        );
        let handle =
            cx.add_window(|_, cx| LiveDemoContent::new("CandlestickChartExtreme".into(), cx));
        cx.update_window(handle.into(), |_, window, cx| {
            window.resize(gpui::size(px(800.0), px(400.0)));
            window.draw(cx).clear(cx);
            let bodies = window
                .painted_quads()
                .into_iter()
                .filter(|quad| {
                    quad.background == gpui::Background::from(gpui::blue())
                        && quad.bounds.size.height.0 > 50.0
                })
                .count();
            assert_eq!(bodies, 1);
        })
        .unwrap();
    }

    #[gpui::test]
    fn pie_ring_live_snippets_paint_explicit_fill_legends(cx: &mut gpui::TestAppContext) {
        cx.update(liora_components::init_liora);
        for (component, expected_counts) in [
            ("PieChartCustom", [1, 1, 1, 1]),
            ("RingChartCustom", [1, 1, 1, 1]),
            ("RingChartExternal", [2, 2, 2, 1]),
        ] {
            let handle = cx.add_window(|_, cx| LiveDemoContent::new(component.into(), cx));
            cx.update_window(handle.into(), |_, window, cx| {
                window.resize(gpui::size(px(1200.0), px(1200.0)));
                window.draw(cx).clear(cx);
                let quads = window.painted_quads();
                let swatch_size = 10.0 * window.scale_factor();
                for (color, expected) in [gpui::blue(), gpui::green(), gpui::yellow(), gpui::red()]
                    .into_iter()
                    .zip(expected_counts)
                {
                    let count = quads
                        .iter()
                        .filter(|quad| {
                            quad.bounds.size.width.0 == swatch_size
                                && quad.bounds.size.height.0 == swatch_size
                                && quad.background == gpui::Background::from(color)
                        })
                        .count();
                    assert_eq!(count, expected, "{component}: {color:?} legend swatches");
                }
            })
            .unwrap();
        }
    }

    #[test]
    fn rust_snippets_are_imported_by_compile_check_harness() {
        let harness = include_str!("bin/check_snippets.rs");

        for snippet in [
            "button/types.rs",
            "input/basic.rs",
            "switch/callback.rs",
            "message/types.rs",
            "typography/paragraph.rs",
            "virtualized_list/basic.rs",
            "line_chart/custom.rs",
            "bar_chart/custom.rs",
            "area_chart/custom.rs",
            "pie_chart/custom.rs",
            "code_editor/config_file.rs",
        ] {
            assert!(harness.contains(&format!("../../content/snippets/{snippet}")));
            assert!(load_code_snippet(snippet).is_some());
        }
        assert!(!harness.contains("quick_start/run.sh"));
    }

    #[test]
    fn tag_closable_host_retains_keyboard_focus_across_redraw() {
        let mut app = gpui::TestAppContext::single();
        app.update(liora_components::init_liora);
        let handle = app.open_window(gpui::size(px(600.0), px(160.0)), |_, cx| {
            LiveDemoHost::new("TagClosable".into(), cx)
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            window.draw(cx).clear(cx);
            window.focus_next(cx);
        });
        let first = window.update(|window, cx| window.focused(cx).unwrap());
        window.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        });
        assert!(window.update(|window, _| first.is_focused(window)));
        window.simulate_keystrokes("tab");
        let second = window.update(|window, cx| window.focused(cx).unwrap());
        assert_ne!(first, second);
        window.simulate_keystrokes("shift-tab");
        assert!(window.update(|window, _| first.is_focused(window)));
        app.quit();
    }

    #[test]
    fn button_group_docs_host_dispatches_clicks_and_keys_and_skips_delete()
    -> Result<(), Box<dyn std::error::Error>> {
        use liora_gallery::demos::button_demo::ButtonGroupDemo;
        use std::{cell::Cell, rc::Rc};

        let mut app = gpui::TestAppContext::single();
        app.update(liora_components::init_liora);
        let handle = app.add_window(|_, cx| LiveDemoHost::new("ButtonGroup".into(), cx));
        let host = handle.entity(&app)?;
        let demo = app
            .read(|cx| host.read(cx).demo.read(cx).gallery_demo.clone())
            .ok_or("missing ButtonGroup renderer")?
            .downcast::<ButtonGroupDemo>()
            .map_err(|_| "unexpected ButtonGroup renderer")?;
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        let (scale, mut buttons) = window.update(|window, cx| {
            window.draw(cx).clear(cx);
            // Border strips share one rectangle per button. Read them in row order.
            let bounds = window
                .painted_quads()
                .into_iter()
                .filter(|quad| quad.border_widths.top.0 > 0.0)
                .map(|quad| quad.bounds)
                .collect::<Vec<_>>();
            (window.scale_factor(), bounds)
        });
        buttons.sort_by(|a, b| {
            a.top()
                .0
                .total_cmp(&b.top().0)
                .then_with(|| a.left().0.total_cmp(&b.left().0))
        });
        buttons.dedup();
        assert_eq!(buttons.len(), 5);

        let notifications = Rc::new(Cell::new(0));
        let observed = notifications.clone();
        let _subscription =
            app.update(|cx| cx.observe(&demo, move |_, _| observed.set(observed.get() + 1)));
        let mut owners = Vec::new();
        for (index, bounds) in buttons.into_iter().enumerate() {
            let center = bounds.center();
            window.simulate_click(
                gpui::point(px(center.x.0 / scale), px(center.y.0 / scale)),
                gpui::Modifiers::none(),
            );
            window.update(|window, cx| window.draw(cx).clear(cx));
            if index == 4 {
                assert_eq!(notifications.get(), 4, "disabled Delete notified the demo");
                continue;
            }
            assert_eq!(notifications.get(), index + 1, "button {index}");
            let owner = window
                .update(|window, cx| window.focused(cx))
                .ok_or("click did not focus button")?;
            assert!(!owners.contains(&owner));
            owners.push(owner);
        }
        for (key, index) in [
            ("tab", 0),
            ("tab", 1),
            ("tab", 2),
            ("tab", 3),
            ("tab", 0),
            ("shift-tab", 3),
        ] {
            window.simulate_keystrokes(key);
            window.update(|window, cx| window.draw(cx).clear(cx));
            assert_eq!(
                window.update(|window, cx| window.focused(cx)),
                Some(owners[index].clone())
            );
        }
        assert_eq!(notifications.get(), 4);
        for (key, count) in [("enter", 5), ("space", 6)] {
            window.simulate_keystrokes(key);
            assert_eq!(notifications.get(), count - 1);
            window.update(|window, cx| -> Result<(), Box<dyn std::error::Error>> {
                let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os)?;
                window.dispatch_event(
                    gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                    cx,
                );
                window.draw(cx).clear(cx);
                Ok(())
            })?;
            assert_eq!(notifications.get(), count, "{key}");
        }
        app.quit();
        Ok(())
    }

    #[gpui::test]
    fn button_group_page_pairs_gallery_renderer_with_its_snippet(cx: &mut gpui::TestAppContext) {
        cx.update(liora_components::init_liora);
        let page = DOC_PAGES
            .iter()
            .find(|page| page.title == "Button")
            .expect("registered Button page");
        let document = MarkdownDocument::parse(page.markdown);
        let blocks = document.blocks();
        let row = blocks
            .iter()
            .position(|block| {
                matches!(block, Block::LiveDemo { component } if component == "ButtonGroup")
            })
            .expect("ButtonGroup example on the Button page");
        let example = blocks[row + 1..]
            .iter()
            .take_while(|block| {
                !matches!(
                    block,
                    Block::LiveDemo { .. }
                        | Block::Heading {
                            level: HeadingLevel::H2,
                            ..
                        }
                )
            })
            .find(|block| matches!(block, Block::CodeBlock { .. }));
        let Some(Block::CodeBlock {
            source: Some(path), ..
        }) = example
        else {
            panic!("missing ButtonGroup source example");
        };
        assert_eq!(path.as_ref(), "button/group.rs");
        assert_eq!(
            load_code_snippet(path.as_ref()),
            Some(include_str!("../content/snippets/button/group.rs"))
        );

        let view = cx.new(|cx| DocsPageView::new(page.markdown, cx));
        let index = live_demo_indices_before(blocks)[row];
        cx.read(|cx| {
            let host = view.read(cx).live_demos[index].read(cx);
            assert_eq!(host.component.as_ref(), "ButtonGroup");
            let renderer = host
                .demo
                .read(cx)
                .gallery_demo
                .clone()
                .expect("Gallery renderer");
            assert!(
                renderer
                    .downcast::<liora_gallery::demos::button_demo::ButtonGroupDemo>()
                    .is_ok()
            );
        });
    }

    #[gpui::test]
    fn accessible_layout_routes_preserve_pointer_focus_and_editing(app: &mut gpui::TestAppContext) {
        struct Page(gpui::AnyView);
        impl Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                self.0.clone()
            }
        }

        app.update(liora_components::init_liora);
        let layout = liora_gallery::demos::registry()
            .into_iter()
            .find(|entry| entry.name == "Layout 布局")
            .expect("Gallery Layout");
        let gallery = app.update(layout.render);
        let page = DOC_PAGES
            .iter()
            .find(|page| page.title == "Layout")
            .expect("Docs Layout");
        let document = MarkdownDocument::parse(page.markdown);
        let blocks = document.blocks();
        let row = blocks.iter().position(|block| {
            matches!(block, Block::LiveDemo { component } if component == "LayoutAccessible")
        }).expect("Accessible demo");
        let path = blocks[row + 1..]
            .iter()
            .take_while(|block| {
                !matches!(
                    block,
                    Block::LiveDemo { .. }
                        | Block::Heading {
                            level: HeadingLevel::H2,
                            ..
                        }
                )
            })
            .find_map(|block| match block {
                Block::CodeBlock {
                    source: Some(path), ..
                } => Some(path),
                _ => None,
            })
            .expect("Accessible example");
        assert_eq!(path.as_ref(), "layout/accessible.rs");
        assert_eq!(
            load_code_snippet(path.as_ref()),
            Some(include_str!("../content/snippets/layout/accessible.rs"))
        );
        let docs = app.new(|cx| DocsPageView::new(page.markdown, cx));
        let host = docs.read_with(app, |page, _| {
            page.live_demos[live_demo_indices_before(blocks)[row]].clone()
        });

        for (route, text) in [(gallery, "Gallery"), (host.into(), "Docs")] {
            let handle = app.add_window(|_, _| Page(route));
            let mut view = gpui::VisualTestContext::from_window(handle.into(), app);
            view.simulate_resize(gpui::size(px(1200.), px(1800.)));
            view.update(|window, cx| window.draw(cx).clear(cx));
            let group = view
                .debug_bounds("accessible:layout.project-name")
                .expect("project name wrapper");
            view.simulate_click(group.center(), Default::default());
            let editor =
                view.update(|window, cx| window.focused(cx).expect("click focuses editor"));
            view.simulate_input(text);
            view.update(|window, cx| {
                window.refresh();
                window.draw(cx).clear(cx);
                assert!(editor.is_focused(window));
            });
            view.simulate_keystrokes("home");
            view.simulate_input("X");
            view.simulate_keystrokes("ctrl-a ctrl-c");
            assert_eq!(
                app.read_from_clipboard().and_then(|item| item.text()),
                Some(format!("X{text}"))
            );
        }
    }

    #[test]
    fn affix_gallery_and_docs_callers_pin_scroll_and_restore_shipped_buttons()
    -> Result<(), Box<dyn std::error::Error>> {
        use super::*;
        use gpui::{Bounds, Hsla, Pixels, VisualTestContext, point, size};

        struct CallerPage(gpui::AnyView);
        impl Render for CallerPage {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div()
                    .relative()
                    .size_full()
                    .child(self.0.clone())
                    .child(PortalLayer)
            }
        }
        fn draw(window: &mut VisualTestContext) {
            // Affix measures flow, moves to its portal, then corrects measured content height.
            for _ in 0..3 {
                window.update(|window, cx| {
                    window.refresh();
                    window.draw(cx).clear(cx);
                    window.simulate_next_frame(cx);
                });
            }
        }
        fn button(window: &mut VisualTestContext, color: Hsla) -> Result<Bounds<Pixels>, String> {
            let bounds = window.update(|window, _| {
                let scale = window.scale_factor();
                window
                    .painted_quads()
                    .into_iter()
                    .filter(|quad| quad.background.as_solid() == Some(color))
                    .map(|quad| {
                        Bounds::new(
                            point(
                                px(quad.bounds.left().0 / scale),
                                px(quad.bounds.top().0 / scale),
                            ),
                            size(
                                px(quad.bounds.size.width.0 / scale),
                                px(quad.bounds.size.height.0 / scale),
                            ),
                        )
                    })
                    .collect::<Vec<_>>()
            });
            let [bounds] = bounds.as_slice() else {
                return Err(format!(
                    "expected one shipped Affix button, found {bounds:?}"
                ));
            };
            assert!(bounds.size.width > px(100.0));
            assert_eq!(bounds.size.height, px(34.0));
            Ok(*bounds)
        }
        fn scroll(window: &mut VisualTestContext, position: gpui::Point<Pixels>, delta: f32) {
            window.simulate_event(gpui::ScrollEvent {
                position,
                delta: gpui::ScrollDelta::Pixels(point(px(0.0), px(delta))),
                modifiers: Default::default(),
                touch_phase: gpui::TouchPhase::Moved,
                source: gpui::ScrollSource::Pointer,
            });
            draw(window);
        }
        let mut app = gpui::TestAppContext::single();
        app.update(liora_components::init_liora);
        app.update(|cx| {
            cx.set_reduce_motion(true);
            // Default primary/success share green; distinguish the two shipped button variants.
            let theme = &mut cx.global_mut::<liora_core::Config>().theme;
            theme.success.base = theme.info.base;
        });
        let theme = app.read(|cx| cx.global::<liora_core::Config>().theme.clone());
        let gallery = liora_gallery::demos::registry()
            .into_iter()
            .find(|entry| entry.name == "Affix 固钉")
            .ok_or("registered Gallery Affix page")?;
        let page = DOC_PAGES
            .iter()
            .find(|page| page.title == "Affix")
            .ok_or("registered Docs Affix page")?;
        let document = MarkdownDocument::parse(page.markdown);
        let indices = live_demo_indices_before(document.blocks());
        let docs = app.new(|cx| DocsPageView::new(page.markdown, cx));
        for component in [
            None,
            Some("AffixTop"),
            Some("AffixBottom"),
            Some("AffixContainer"),
        ] {
            let bottom = component == Some("AffixBottom");
            let view = if let Some(component) = component {
                let row = document.blocks().iter().position(|block| {
                    matches!(block, Block::LiveDemo { component: name } if name == component)
                }).ok_or_else(|| format!("registered Docs {component} live demo"))?;
                let host = docs.read_with(&app, |page, _| page.live_demos[indices[row]].clone());
                gpui::AnyView::from(host)
            } else {
                app.update(gallery.render)
            };
            let handle = app.add_window(move |_, _| CallerPage(view));
            let mut window = VisualTestContext::from_window(handle.into(), &app);
            let height = if bottom { 180.0 } else { 900.0 };
            window.simulate_resize(size(px(1000.0), px(height)));
            draw(&mut window);
            let color = if bottom {
                theme.success.base
            } else {
                theme.primary.base
            };
            let initial = button(&mut window, color)?;
            if bottom {
                assert_eq!(initial.bottom(), px(height - 20.0));
                window.simulate_resize(size(px(1000.0), px(900.0)));
                draw(&mut window);
                let restored = button(&mut window, color)?;
                assert!(restored.bottom() < px(880.0));
                assert_ne!(restored, initial);
                window.simulate_resize(size(px(1000.0), px(height)));
                draw(&mut window);
                assert_eq!(button(&mut window, color)?, initial);
            } else {
                assert!(initial.top() > px(80.0));
                let pointer = point(initial.right() + px(8.0), initial.center().y);
                scroll(&mut window, pointer, -400.0);
                let pinned = button(&mut window, color)?;
                assert_eq!(pinned.top(), px(80.0));
                assert_eq!(pinned.left(), initial.left());
                assert_eq!(pinned.size, initial.size);
                scroll(&mut window, pointer, 400.0);
                assert_eq!(button(&mut window, color)?, initial);
                if component.is_none() {
                    assert_eq!(button(&mut window, theme.success.base)?.bottom(), px(880.0));
                }
            }
            window.update(|window, cx| window.blur(cx));
            let measured = button(&mut window, color)?;
            window.simulate_click(measured.center(), gpui::Modifiers::none());
            assert!(window.update(|window, cx| window.focused(cx).is_some()));
            window.update(|window, _| window.remove_window());
        }
        app.quit();
        Ok(())
    }

    #[gpui::test]
    fn calendar_gallery_and_docs_callers_render_shipped_examples(app: &mut gpui::TestAppContext) {
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            use super::*;

            struct CallerPage(gpui::AnyView);
            impl Render for CallerPage {
                fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                    liora_components::message::render_messages(cx);
                    div()
                        .relative()
                        .size_full()
                        .child(self.0.clone())
                        .child(PortalLayer)
                }
            }

            fn cell_center(
                window: &mut gpui::VisualTestContext,
                selector: &'static str,
            ) -> Result<gpui::Point<gpui::Pixels>, Box<dyn std::error::Error>> {
                Ok(window
                    .debug_bounds(selector)
                    .ok_or_else(|| format!("missing measured element: {selector}"))?
                    .center())
            }

            // TestWindow does not activate the platform a11y adapter, so observe the existing
            // rendered MessageStatus bubble through painted info-color quads without a debug API.
            fn toast_quads(window: &mut gpui::VisualTestContext, info: gpui::Hsla) -> usize {
                window.update(|window, _| {
                    window
                        .painted_quads()
                        .iter()
                        .filter(|quad| {
                            quad.background.as_solid().is_some_and(|color| {
                                color.a >= 0.8 * info.a
                                    && color.h == info.h
                                    && color.s == info.s
                                    && color.l == info.l
                            })
                        })
                        .count()
                })
            }

            app.update(liora_components::init_liora);
            let info = app.read(|cx| cx.global::<liora_core::Config>().theme.info.base);
            let range_background = gpui::Background::from(app.read(|cx| {
                cx.global::<liora_core::Config>()
                    .theme
                    .primary
                    .base
                    .opacity(0.08)
            }));

            let gallery = liora_gallery::demos::registry()
                .into_iter()
                .find(|entry| entry.name == "Calendar 日历")
                .ok_or("Gallery Calendar")?;
            let gallery_view = app.update(gallery.render);
            let handle = app.add_window(move |_, _| CallerPage(gallery_view));
            let mut window = gpui::VisualTestContext::from_window(handle.into(), app);
            window.simulate_resize(gpui::size(px(1200.0), px(2000.0)));
            window.update(|window, cx| window.draw(cx).clear(cx));
            let before = toast_quads(&mut window, info);
            let center = cell_center(&mut window, "calendar-event-2026-06-18-2")?;
            window.simulate_click(center, gpui::Modifiers::none());
            window.run_until_parked();
            window.update(|window, cx| window.draw(cx).clear(cx));
            assert_eq!(
                toast_quads(&mut window, info),
                before + 1,
                "Gallery Calendar events example must emit selection feedback"
            );
            drop(window);

            let page = DOC_PAGES
                .iter()
                .find(|page| page.title == "Calendar")
                .ok_or("registered Docs Calendar page")?;
            let document = MarkdownDocument::parse(page.markdown);
            let blocks = document.blocks();
            let events_row = blocks
            .iter()
            .position(|block| {
                matches!(block, Block::LiveDemo { component } if component == "CalendarEvents")
            })
            .ok_or("CalendarEvents live demo")?;
            let range_row = blocks
            .iter()
            .position(|block| {
                matches!(block, Block::LiveDemo { component } if component == "CalendarRange")
            })
            .ok_or("CalendarRange live demo")?;
            for (row, expected_path, expected_source) in [
                (
                    events_row,
                    "calendar/events.rs",
                    include_str!("../content/snippets/calendar/events.rs"),
                ),
                (
                    range_row,
                    "calendar/range.rs",
                    include_str!("../content/snippets/calendar/range.rs"),
                ),
            ] {
                let path = blocks[row + 1..]
                    .iter()
                    .take_while(|block| {
                        !matches!(
                            block,
                            Block::LiveDemo { .. }
                                | Block::Heading {
                                    level: HeadingLevel::H2,
                                    ..
                                }
                        )
                    })
                    .find_map(|block| match block {
                        Block::CodeBlock {
                            source: Some(path), ..
                        } => Some(path),
                        _ => None,
                    })
                    .ok_or("Calendar snippet source")?;
                assert_eq!(path.as_ref(), expected_path);
                assert_eq!(load_code_snippet(path.as_ref()), Some(expected_source));
            }

            let docs = app.new(|cx| DocsPageView::new(page.markdown, cx));
            let indices = live_demo_indices_before(blocks);
            let events_host =
                docs.read_with(app, |page, _| page.live_demos[indices[events_row]].clone());
            let range_host =
                docs.read_with(app, |page, _| page.live_demos[indices[range_row]].clone());

            let events_view: gpui::AnyView = events_host.into();
            let handle = app.add_window(move |_, _| CallerPage(events_view));
            let mut window = gpui::VisualTestContext::from_window(handle.into(), app);
            window.simulate_resize(gpui::size(px(1200.0), px(1000.0)));
            window.update(|window, cx| window.draw(cx).clear(cx));
            for selector in [
                "calendar-event-2026-06-18-0",
                "calendar-event-2026-06-18-1",
                "calendar-event-2026-06-18-2",
            ] {
                assert!(
                    window.debug_bounds(selector).is_some(),
                    "Docs Events example missing {selector}"
                );
            }
            let before = toast_quads(&mut window, info);
            let center = cell_center(&mut window, "calendar-cell-2026-06-18")?;
            window.simulate_click(center, gpui::Modifiers::none());
            window.run_until_parked();
            window.update(|window, cx| window.draw(cx).clear(cx));
            assert_eq!(
                toast_quads(&mut window, info),
                before + 1,
                "Docs Events example must emit selection feedback"
            );
            drop(window);

            let range_view: gpui::AnyView = range_host.into();
            let handle = app.add_window(move |_, _| CallerPage(range_view));
            let mut window = gpui::VisualTestContext::from_window(handle.into(), app);
            window.simulate_resize(gpui::size(px(1200.0), px(1000.0)));
            window.update(|window, cx| window.draw(cx).clear(cx));
            for selector in ["calendar-cell-2026-07-01", "calendar-cell-2026-07-02"] {
                assert!(
                    window.debug_bounds(selector).is_none(),
                    "Docs Range example must hide {selector}"
                );
            }
            let scale = window.update(|window, _| window.scale_factor());
            for selector in [
                "calendar-cell-2026-06-10",
                "calendar-cell-2026-06-11",
                "calendar-cell-2026-06-12",
                "calendar-cell-2026-06-13",
                "calendar-cell-2026-06-14",
                "calendar-cell-2026-06-15",
                "calendar-cell-2026-06-16",
                "calendar-cell-2026-06-17",
                "calendar-cell-2026-06-18",
            ] {
                let bounds = window
                    .debug_bounds(selector)
                    .ok_or_else(|| format!("missing range cell {selector}"))?;
                let painted = bounds.scale(scale);
                window.update(|window, _| {
                    assert!(
                        window
                            .painted_quads()
                            .iter()
                            .any(|quad| quad.bounds == painted
                                && quad.background == range_background),
                        "{selector} must paint the range background"
                    );
                });
            }
            for selector in ["calendar-cell-2026-06-09", "calendar-cell-2026-06-19"] {
                let bounds = window
                    .debug_bounds(selector)
                    .ok_or_else(|| format!("missing non-range cell {selector}"))?;
                let painted = bounds.scale(scale);
                window.update(|window, _| {
                    assert!(
                        !window.painted_quads().iter().any(|quad| {
                            quad.bounds == painted
                                && quad
                                    .background
                                    .as_solid()
                                    .is_some_and(|color| color.a > 0.0)
                        }),
                        "{selector} must remain outside the range background"
                    );
                });
            }
            let before = toast_quads(&mut window, info);
            for selector in [
                "calendar-cell-2026-06-06",
                "calendar-cell-2026-06-07",
                "calendar-cell-2026-06-21",
            ] {
                let center = cell_center(&mut window, selector)?;
                window.simulate_click(center, gpui::Modifiers::none());
                window.run_until_parked();
                window.update(|window, cx| window.draw(cx).clear(cx));
                assert_eq!(
                    toast_quads(&mut window, info),
                    before,
                    "disabled {selector} must not emit selection feedback"
                );
            }
            let center = cell_center(&mut window, "calendar-cell-2026-06-30")?;
            window.simulate_click(center, gpui::Modifiers::none());
            window.run_until_parked();
            window.update(|window, cx| window.draw(cx).clear(cx));
            assert_eq!(
                toast_quads(&mut window, info),
                before + 1,
                "Docs Range example June 30 click must emit selection feedback"
            );
            Ok(())
        })();
        assert!(result.is_ok(), "{result:?}");
    }

    #[gpui::test]
    fn card_gallery_and_docs_callers_render_shipped_examples(app: &mut gpui::TestAppContext) {
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            use super::*;
            use gpui::{
                Bounds, Context, Hsla, IntoElement, Modifiers, Point, Quad, Render, ScaledPixels,
                VisualTestContext, Window, div, point, px, size,
            };

            struct CallerPage(gpui::AnyView);
            impl Render for CallerPage {
                fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                    liora_components::message::render_messages(cx);
                    div()
                        .relative()
                        .size_full()
                        .child(self.0.clone())
                        .child(PortalLayer)
                }
            }

            fn draw(window: &mut VisualTestContext) -> (f32, Vec<Quad>) {
                window.update(|window, cx| {
                    window.refresh();
                    window.draw(cx).clear(cx);
                    (window.scale_factor(), window.painted_quads())
                })
            }

            fn card_backgrounds(
                quads: &[Quad],
                theme: &liora_theme::Theme,
                scale: f32,
            ) -> Vec<Bounds<ScaledPixels>> {
                let radius = px(theme.radius.md).scale(scale);
                quads
                    .iter()
                    .filter(|quad| {
                        quad.background.as_solid() == Some(theme.neutral.card)
                            && quad.corner_radii.top_left == radius
                            && quad.corner_radii.bottom_right == radius
                    })
                    .map(|quad| quad.bounds)
                    .collect()
            }

            fn border_color(
                quads: &[Quad],
                bounds: Bounds<ScaledPixels>,
                scale: f32,
            ) -> Option<Hsla> {
                let border = px(1.0).scale(scale);
                quads.iter().find_map(|quad| {
                    (quad.bounds == bounds
                        && quad.border_widths.top == border
                        && quad.border_widths.right == border
                        && quad.border_widths.bottom == border
                        && quad.border_widths.left == border)
                        .then_some(quad.border_color)
                })
            }

            fn logical_center(bounds: Bounds<ScaledPixels>, scale: f32) -> Point<gpui::Pixels> {
                let center = bounds.center();
                point(px(center.x.0 / scale), px(center.y.0 / scale))
            }

            fn toast_quads(window: &mut VisualTestContext, info: Hsla) -> usize {
                window.update(|window, _| {
                    window
                        .painted_quads()
                        .iter()
                        .filter(|quad| {
                            quad.background.as_solid().is_some_and(|color| {
                                color.a >= 0.8 * info.a
                                    && color.h == info.h
                                    && color.s == info.s
                                    && color.l == info.l
                            })
                        })
                        .count()
                })
            }

            fn assert_card_widths(
                mut cards: Vec<Bounds<ScaledPixels>>,
                expected: &[f32],
                scale: f32,
                label: &str,
            ) -> Result<Vec<Bounds<ScaledPixels>>, Box<dyn std::error::Error>> {
                cards.sort_by(|a, b| {
                    a.top()
                        .0
                        .total_cmp(&b.top().0)
                        .then_with(|| a.left().0.total_cmp(&b.left().0))
                });
                let actual: Vec<f32> = cards.iter().map(|c| c.size.width.0 / scale).collect();
                assert_eq!(actual, expected, "{label} card widths");
                Ok(cards)
            }

            app.update(liora_components::init_liora);
            let theme = app.read(|cx| cx.global::<liora_core::Config>().theme.clone());
            let info = theme.info.base;

            let gallery = liora_gallery::demos::registry()
                .into_iter()
                .find(|entry| entry.name == "Card 卡片")
                .ok_or("Gallery Card")?;
            let gallery_view = app.update(gallery.render);
            let handle = app.add_window(move |_, _| CallerPage(gallery_view));
            let mut window = VisualTestContext::from_window(handle.into(), app);
            window.simulate_resize(size(px(1200.0), px(2200.0)));
            let (scale, quads) = draw(&mut window);
            let cards = card_backgrounds(&quads, &theme, scale);
            let cards = assert_card_widths(cards, &[300., 300., 400., 320.], scale, "Gallery")?;
            let hoverable = cards[1];
            window.simulate_mouse_move(
                logical_center(hoverable, scale),
                None,
                Modifiers::default(),
            );
            let (scale, quads) = draw(&mut window);
            let cards = card_backgrounds(&quads, &theme, scale);
            let cards =
                assert_card_widths(cards, &[300., 300., 400., 320.], scale, "Gallery hover")?;
            assert_eq!(
                border_color(&quads, cards[0], scale),
                Some(theme.neutral.border),
                "Gallery standard Card border"
            );
            assert_eq!(
                border_color(&quads, cards[1], scale),
                Some(theme.primary.base),
                "Gallery hoverable Card border"
            );
            drop(window);

            let page = DOC_PAGES
                .iter()
                .find(|page| page.title == "Card")
                .ok_or("registered Docs Card page")?;
            let document = MarkdownDocument::parse(page.markdown);
            let blocks = document.blocks();
            let mut rows = Vec::new();
            for component in ["CardBasic", "CardFooter", "CardLayout"] {
                let row = blocks
                    .iter()
                    .position(|block| {
                        matches!(block, Block::LiveDemo { component: name } if name == component)
                    })
                    .ok_or_else(|| format!("missing Docs live demo {component}"))?;
                rows.push(row);
            }
            for (row, expected_path, expected_source) in [
                (
                    rows[0],
                    "card/basic.rs",
                    include_str!("../content/snippets/card/basic.rs"),
                ),
                (
                    rows[1],
                    "card/footer.rs",
                    include_str!("../content/snippets/card/footer.rs"),
                ),
                (
                    rows[2],
                    "card/layout.rs",
                    include_str!("../content/snippets/card/layout.rs"),
                ),
            ] {
                let path = blocks[row + 1..]
                    .iter()
                    .take_while(|block| {
                        !matches!(
                            block,
                            Block::LiveDemo { .. }
                                | Block::Heading {
                                    level: HeadingLevel::H2,
                                    ..
                                }
                        )
                    })
                    .find_map(|block| match block {
                        Block::CodeBlock {
                            source: Some(path), ..
                        } => Some(path),
                        _ => None,
                    })
                    .ok_or("Card snippet source")?;
                assert_eq!(path.as_ref(), expected_path);
                assert_eq!(load_code_snippet(path.as_ref()), Some(expected_source));
            }
            let docs = app.new(|cx| DocsPageView::new(page.markdown, cx));
            let indices = live_demo_indices_before(blocks);
            let hosts: Vec<_> = rows
                .iter()
                .map(|row| app.read(|cx| docs.read(cx).live_demos[indices[*row]].clone()))
                .collect();

            let basic_view: gpui::AnyView = hosts[0].clone().into();
            let handle = app.add_window(move |_, _| CallerPage(basic_view));
            let mut window = VisualTestContext::from_window(handle.into(), app);
            window.simulate_resize(size(px(1000.0), px(600.0)));
            let (scale, quads) = draw(&mut window);
            let cards = card_backgrounds(&quads, &theme, scale);
            let cards = assert_card_widths(cards, &[300., 300.], scale, "Docs CardBasic")?;
            window.simulate_mouse_move(logical_center(cards[1], scale), None, Modifiers::default());
            let (scale, quads) = draw(&mut window);
            let cards = card_backgrounds(&quads, &theme, scale);
            let cards = assert_card_widths(cards, &[300., 300.], scale, "Docs CardBasic hover")?;
            assert_eq!(
                border_color(&quads, cards[0], scale),
                Some(theme.neutral.border),
                "Docs standard Card border"
            );
            assert_eq!(
                border_color(&quads, cards[1], scale),
                Some(theme.primary.base),
                "Docs hoverable Card border"
            );
            drop(window);

            let footer_view: gpui::AnyView = hosts[1].clone().into();
            let handle = app.add_window(move |_, _| CallerPage(footer_view));
            let mut window = VisualTestContext::from_window(handle.into(), app);
            window.simulate_resize(size(px(1000.0), px(600.0)));
            let (scale, quads) = draw(&mut window);
            let cards = card_backgrounds(&quads, &theme, scale);
            let cards = assert_card_widths(cards, &[400.], scale, "Docs CardFooter")?;
            let card = cards[0];
            assert!(
                quads.iter().any(|quad| {
                    card.contains(&quad.bounds.center())
                        && quad.background.as_solid() == Some(theme.neutral.hover)
                }),
                "Docs CardFooter must paint the footer background"
            );
            let save = quads
                .iter()
                .find(|quad| {
                    card.contains(&quad.bounds.center())
                        && quad.background.as_solid() == Some(theme.primary.base)
                })
                .ok_or("Docs CardFooter primary Save button")?;
            let before = toast_quads(&mut window, info);
            window.simulate_click(logical_center(save.bounds, scale), Modifiers::none());
            window.run_until_parked();
            let (_, _) = draw(&mut window);
            assert_eq!(
                toast_quads(&mut window, info),
                before + 1,
                "Docs CardFooter Save button must emit the demo toast"
            );
            drop(window);

            let layout_view: gpui::AnyView = hosts[2].clone().into();
            let handle = app.add_window(move |_, _| CallerPage(layout_view));
            let mut window = VisualTestContext::from_window(handle.into(), app);
            window.simulate_resize(size(px(1000.0), px(600.0)));
            let (scale, quads) = draw(&mut window);
            let cards = card_backgrounds(&quads, &theme, scale);
            let cards = assert_card_widths(cards, &[320.], scale, "Docs CardLayout visible card")?;
            let card = cards[0];
            assert!(
                card.size.height > px(150.0 + 32.0).scale(scale),
                "Docs CardLayout first Card must keep its 150 px body plus padding"
            );
            assert!(
                quads.iter().any(|quad| {
                    card.contains(&quad.bounds.center())
                        && quad.border_color == theme.neutral.border
                        && quad.border_widths.top == px(0.0).scale(scale)
                        && quad.border_widths.bottom == px(1.0).scale(scale)
                }),
                "Docs CardLayout custom header separator must paint in the visible scroll viewport"
            );
            Ok(())
        })();
        assert!(result.is_ok(), "{result:?}");
    }

    #[gpui::test]
    fn carousel_gallery_and_docs_callers_render_shipped_examples(app: &mut gpui::TestAppContext) {
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            use super::*;
            use gpui::{
                Bounds, Context, Hsla, IntoElement, Modifiers, Point, Quad, Render, ScaledPixels,
                VisualTestContext, Window, div, point, px, rgb, size,
            };
            use std::time::Duration;

            struct CallerPage(gpui::AnyView);
            impl Render for CallerPage {
                fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                    liora_components::message::render_messages(cx);
                    div()
                        .relative()
                        .size_full()
                        .child(self.0.clone())
                        .child(PortalLayer)
                }
            }

            fn draw(window: &mut VisualTestContext) -> (f32, Vec<Quad>) {
                window.update(|window, cx| {
                    window.refresh();
                    window.draw(cx).clear(cx);
                    (window.scale_factor(), window.painted_quads())
                })
            }

            fn logical_center(bounds: Bounds<ScaledPixels>, scale: f32) -> Point<gpui::Pixels> {
                let center = bounds.center();
                point(px(center.x.0 / scale), px(center.y.0 / scale))
            }

            fn same_color(actual: Hsla, expected: Hsla) -> bool {
                (actual.h - expected.h).abs() < 0.002
                    && (actual.s - expected.s).abs() < 0.002
                    && (actual.l - expected.l).abs() < 0.002
                    && (actual.a - expected.a).abs() < 0.002
            }

            fn carousel_frames(
                quads: &[Quad],
                theme: &liora_theme::Theme,
                scale: f32,
            ) -> Vec<Bounds<ScaledPixels>> {
                let mut frames: Vec<_> = quads
                    .iter()
                    .filter_map(|quad| {
                        let height = quad.bounds.size.height.0 / scale;
                        let solid_card = quad
                            .background
                            .as_solid()
                            .is_some_and(|color| same_color(color, theme.neutral.card));
                        let carousel_height =
                            (height - 220.0).abs() < 0.01 || (height - 240.0).abs() < 0.01;
                        (solid_card && carousel_height).then_some(quad.bounds)
                    })
                    .collect();
                frames.sort_by(|a, b| {
                    a.top()
                        .0
                        .total_cmp(&b.top().0)
                        .then_with(|| a.left().0.total_cmp(&b.left().0))
                });
                frames
            }

            fn assert_carousel_frames(
                quads: &[Quad],
                theme: &liora_theme::Theme,
                scale: f32,
                expected_heights: &[f32],
                label: &str,
            ) -> Result<Vec<Bounds<ScaledPixels>>, Box<dyn std::error::Error>> {
                let frames = carousel_frames(quads, theme, scale);
                let actual: Vec<f32> = frames
                    .iter()
                    .map(|frame| frame.size.height.0 / scale)
                    .collect();
                assert_eq!(actual, expected_heights, "{label} carousel frame heights");
                Ok(frames)
            }

            fn overlay_color(
                quads: &[Quad],
                frame: Bounds<ScaledPixels>,
                scale: f32,
            ) -> Option<Hsla> {
                quads.iter().find_map(|quad| {
                    let color = quad.background.as_solid()?;
                    let width = quad.bounds.size.width.0 / scale;
                    let height = quad.bounds.size.height.0 / scale;
                    (frame.contains(&quad.bounds.center())
                        && color.a > 0.05
                        && color.a < 0.2
                        && width > 100.0
                        && height > 100.0)
                        .then_some(color)
                })
            }

            fn assert_overlay(
                quads: &[Quad],
                frame: Bounds<ScaledPixels>,
                scale: f32,
                accent: Hsla,
                label: &str,
            ) -> Result<(), Box<dyn std::error::Error>> {
                let overlay = overlay_color(quads, frame, scale)
                    .ok_or_else(|| format!("missing {label} accent overlay"))?;
                assert!(
                    same_color(overlay, accent.opacity(0.12)),
                    "{label} accent overlay: {overlay:?}"
                );
                Ok(())
            }

            fn arrow_bounds(
                quads: &[Quad],
                frame: Bounds<ScaledPixels>,
                theme: &liora_theme::Theme,
                scale: f32,
            ) -> Vec<Bounds<ScaledPixels>> {
                let side = px(34.0).scale(scale);
                let background = theme.neutral.card.opacity(0.82);
                let hover_background = theme.neutral.hover;
                let mut arrows: Vec<_> = quads
                    .iter()
                    .filter_map(|quad| {
                        let color = quad.background.as_solid()?;
                        let size = quad.bounds.size;
                        let matches_size = (size.width.0 - side.0).abs() < 0.01
                            && (size.height.0 - side.0).abs() < 0.01;
                        (frame.contains(&quad.bounds.center())
                            && matches_size
                            && (same_color(color, background)
                                || same_color(color, hover_background)))
                        .then_some(quad.bounds)
                    })
                    .collect();
                arrows.sort_by(|a, b| a.left().0.total_cmp(&b.left().0));
                arrows
            }

            fn dot_bounds(
                quads: &[Quad],
                frame: Bounds<ScaledPixels>,
                scale: f32,
            ) -> Vec<(Bounds<ScaledPixels>, Hsla)> {
                let height = px(7.0).scale(scale);
                let active_width = px(22.0).scale(scale);
                let inactive_width = px(7.0).scale(scale);
                let top_limit = frame.top().0 - px(1.0).scale(scale).0;
                let bottom_limit = frame.bottom().0 + px(64.0).scale(scale).0;
                let left = frame.left().0;
                let right = frame.right().0;
                let mut dots: Vec<_> = quads
                    .iter()
                    .filter_map(|quad| {
                        let color = quad.background.as_solid()?;
                        let center = quad.bounds.center();
                        let size = quad.bounds.size;
                        let matches_height = (size.height.0 - height.0).abs() < 0.01;
                        let matches_width = (size.width.0 - active_width.0).abs() < 0.01
                            || (size.width.0 - inactive_width.0).abs() < 0.01;
                        (center.x.0 >= left
                            && center.x.0 <= right
                            && center.y.0 >= top_limit
                            && center.y.0 <= bottom_limit
                            && matches_height
                            && matches_width)
                            .then_some((quad.bounds, color))
                    })
                    .collect();
                dots.sort_by(|a, b| {
                    a.0.left()
                        .0
                        .total_cmp(&b.0.left().0)
                        .then_with(|| a.0.top().0.total_cmp(&b.0.top().0))
                });
                dots
            }

            fn assert_dots(
                dots: &[(Bounds<ScaledPixels>, Hsla)],
                count: usize,
                active: usize,
                accent: Hsla,
                theme: &liora_theme::Theme,
                scale: f32,
                label: &str,
            ) {
                assert_eq!(dots.len(), count, "{label} indicator count");
                let active_width = px(22.0).scale(scale).0;
                let inactive_width = px(7.0).scale(scale).0;
                for (index, (bounds, color)) in dots.iter().enumerate() {
                    let expected_width = if index == active {
                        active_width
                    } else {
                        inactive_width
                    };
                    assert!(
                        (bounds.size.width.0 - expected_width).abs() < 0.01,
                        "{label} indicator {index} width"
                    );
                    let expected_color = if index == active {
                        accent
                    } else {
                        theme.neutral.border
                    };
                    assert!(
                        same_color(*color, expected_color),
                        "{label} indicator {index} color: {color:?}"
                    );
                }
            }

            fn has_painted_background(
                quads: &[Quad],
                frame: Bounds<ScaledPixels>,
                color: Hsla,
            ) -> bool {
                quads.iter().any(|quad| {
                    frame.contains(&quad.bounds.center())
                        && quad
                            .background
                            .as_solid()
                            .is_some_and(|candidate| same_color(candidate, color))
                })
            }

            fn click_carousel(
                window: &mut VisualTestContext,
                bounds: Bounds<ScaledPixels>,
                scale: f32,
            ) -> (f32, Vec<Quad>) {
                window.simulate_click(logical_center(bounds, scale), Modifiers::none());
                window.run_until_parked();
                draw(window)
            }

            fn advance_interval(
                app: &gpui::TestAppContext,
                window: &mut VisualTestContext,
            ) -> (f32, Vec<Quad>) {
                app.executor().advance_clock(Duration::from_millis(1800));
                window.run_until_parked();
                draw(window)
            }

            app.update(liora_components::init_liora);
            let theme = app.read(|cx| cx.global::<liora_core::Config>().theme.clone());
            let blue: Hsla = rgb(0x2563eb).into();
            let green: Hsla = rgb(0x16a34a).into();
            let purple: Hsla = rgb(0x9333ea).into();
            let orange: Hsla = rgb(0xf97316).into();
            let pill: Hsla = rgb(0xfff7ed).into();

            let gallery = liora_gallery::demos::registry()
                .into_iter()
                .find(|entry| entry.name == "Carousel 走马灯")
                .ok_or("Gallery Carousel")?;
            let gallery_view = app.update(gallery.render);
            let handle = app.add_window(move |_, _| CallerPage(gallery_view));
            let mut window = VisualTestContext::from_window(handle.into(), app);
            window.simulate_resize(size(px(1200.0), px(2200.0)));
            let (scale, quads) = draw(&mut window);
            let frames =
                assert_carousel_frames(&quads, &theme, scale, &[240.0, 220.0, 220.0], "Gallery")?;
            let (basic, autoplay, custom) = (frames[0], frames[1], frames[2]);
            assert_overlay(&quads, basic, scale, blue, "Gallery basic")?;
            assert_overlay(&quads, autoplay, scale, blue, "Gallery autoplay")?;
            assert_overlay(&quads, custom, scale, orange, "Gallery custom")?;
            let basic_arrows = arrow_bounds(&quads, basic, &theme, scale);
            assert_eq!(basic_arrows.len(), 2, "Gallery basic arrows");
            let autoplay_arrows = arrow_bounds(&quads, autoplay, &theme, scale);
            assert_eq!(autoplay_arrows.len(), 2, "Gallery autoplay arrows");
            assert!(
                arrow_bounds(&quads, custom, &theme, scale).is_empty(),
                "Gallery custom hides arrows"
            );
            let basic_dots = dot_bounds(&quads, basic, scale);
            assert_dots(&basic_dots, 3, 0, blue, &theme, scale, "Gallery basic");
            assert!(
                basic_dots
                    .iter()
                    .all(|(bounds, _)| basic.contains(&bounds.center())),
                "Gallery basic inside indicators"
            );
            let autoplay_dots = dot_bounds(&quads, autoplay, scale);
            assert_dots(
                &autoplay_dots,
                3,
                0,
                blue,
                &theme,
                scale,
                "Gallery autoplay",
            );
            assert!(
                autoplay_dots
                    .iter()
                    .all(|(bounds, _)| bounds.center().y.0 >= autoplay.bottom().0),
                "Gallery autoplay outside indicators"
            );
            assert!(
                dot_bounds(&quads, custom, scale).is_empty(),
                "Gallery custom hides indicators"
            );
            assert!(
                has_painted_background(&quads, custom, pill),
                "Gallery custom slot background"
            );

            let (scale, quads) = click_carousel(&mut window, basic_arrows[0], scale);
            let frames = assert_carousel_frames(
                &quads,
                &theme,
                scale,
                &[240.0, 220.0, 220.0],
                "Gallery previous wrap",
            )?;
            let basic = frames[0];
            assert_overlay(&quads, basic, scale, purple, "Gallery basic previous wrap")?;
            assert_dots(
                &dot_bounds(&quads, basic, scale),
                3,
                2,
                purple,
                &theme,
                scale,
                "Gallery basic previous wrap",
            );

            let basic_arrows = arrow_bounds(&quads, basic, &theme, scale);
            let (scale, quads) = click_carousel(&mut window, basic_arrows[1], scale);
            let frames = assert_carousel_frames(
                &quads,
                &theme,
                scale,
                &[240.0, 220.0, 220.0],
                "Gallery next wrap",
            )?;
            let basic = frames[0];
            assert_overlay(&quads, basic, scale, blue, "Gallery next wrap")?;
            assert_dots(
                &dot_bounds(&quads, basic, scale),
                3,
                0,
                blue,
                &theme,
                scale,
                "Gallery next wrap",
            );

            let basic_dots = dot_bounds(&quads, basic, scale);
            let (scale, quads) = click_carousel(&mut window, basic_dots[1].0, scale);
            let frames = assert_carousel_frames(
                &quads,
                &theme,
                scale,
                &[240.0, 220.0, 220.0],
                "Gallery dot selection",
            )?;
            let basic = frames[0];
            assert_overlay(&quads, basic, scale, green, "Gallery dot selection")?;
            assert_dots(
                &dot_bounds(&quads, basic, scale),
                3,
                1,
                green,
                &theme,
                scale,
                "Gallery dot selection",
            );

            let (scale, quads) = advance_interval(app, &mut window);
            let frames = assert_carousel_frames(
                &quads,
                &theme,
                scale,
                &[240.0, 220.0, 220.0],
                "Gallery autoplay advance",
            )?;
            let autoplay = frames[1];
            assert_overlay(&quads, autoplay, scale, green, "Gallery autoplay advance")?;
            assert_dots(
                &dot_bounds(&quads, autoplay, scale),
                3,
                1,
                green,
                &theme,
                scale,
                "Gallery autoplay advance",
            );

            window.simulate_mouse_move(logical_center(autoplay, scale), None, Modifiers::default());
            let (scale, quads) = draw(&mut window);
            assert_carousel_frames(
                &quads,
                &theme,
                scale,
                &[240.0, 220.0, 220.0],
                "Gallery autoplay hover",
            )?;
            let (scale, quads) = advance_interval(app, &mut window);
            let frames = assert_carousel_frames(
                &quads,
                &theme,
                scale,
                &[240.0, 220.0, 220.0],
                "Gallery autoplay paused",
            )?;
            let autoplay = frames[1];
            assert_overlay(&quads, autoplay, scale, green, "Gallery autoplay paused")?;

            window.simulate_mouse_move(point(px(8.0), px(8.0)), None, Modifiers::default());
            let (scale, quads) = draw(&mut window);
            assert_carousel_frames(
                &quads,
                &theme,
                scale,
                &[240.0, 220.0, 220.0],
                "Gallery autoplay leave",
            )?;
            let (scale, quads) = advance_interval(app, &mut window);
            let frames = assert_carousel_frames(
                &quads,
                &theme,
                scale,
                &[240.0, 220.0, 220.0],
                "Gallery autoplay resumed",
            )?;
            let autoplay = frames[1];
            assert_overlay(&quads, autoplay, scale, purple, "Gallery autoplay resumed")?;
            drop(window);

            let page = DOC_PAGES
                .iter()
                .find(|page| page.title == "Carousel")
                .ok_or("registered Docs Carousel page")?;
            let document = MarkdownDocument::parse(page.markdown);
            let blocks = document.blocks();
            let mut rows = Vec::new();
            for component in ["CarouselBasic", "CarouselAutoplay", "CarouselCustom"] {
                let row = blocks
                    .iter()
                    .position(|block| {
                        matches!(block, Block::LiveDemo { component: name } if name == component)
                    })
                    .ok_or_else(|| format!("missing Docs live demo {component}"))?;
                rows.push(row);
            }
            for (row, expected_path, expected_source) in [
                (
                    rows[0],
                    "carousel/basic.rs",
                    include_str!("../content/snippets/carousel/basic.rs"),
                ),
                (
                    rows[1],
                    "carousel/autoplay.rs",
                    include_str!("../content/snippets/carousel/autoplay.rs"),
                ),
                (
                    rows[2],
                    "carousel/custom.rs",
                    include_str!("../content/snippets/carousel/custom.rs"),
                ),
            ] {
                let path = blocks[row + 1..]
                    .iter()
                    .take_while(|block| {
                        !matches!(
                            block,
                            Block::LiveDemo { .. }
                                | Block::Heading {
                                    level: HeadingLevel::H2,
                                    ..
                                }
                        )
                    })
                    .find_map(|block| match block {
                        Block::CodeBlock {
                            source: Some(path), ..
                        } => Some(path),
                        _ => None,
                    })
                    .ok_or("Carousel snippet source")?;
                assert_eq!(path.as_ref(), expected_path);
                assert_eq!(load_code_snippet(path.as_ref()), Some(expected_source));
            }
            let docs = app.new(|cx| DocsPageView::new(page.markdown, cx));
            let indices = live_demo_indices_before(blocks);
            let hosts: Vec<_> = rows
                .iter()
                .map(|row| app.read(|cx| docs.read(cx).live_demos[indices[*row]].clone()))
                .collect();

            let basic_view: gpui::AnyView = hosts[0].clone().into();
            let handle = app.add_window(move |_, _| CallerPage(basic_view));
            let mut window = VisualTestContext::from_window(handle.into(), app);
            window.simulate_resize(size(px(1000.0), px(600.0)));
            let (scale, quads) = draw(&mut window);
            let frames =
                assert_carousel_frames(&quads, &theme, scale, &[240.0], "Docs CarouselBasic")?;
            let frame = frames[0];
            assert_overlay(&quads, frame, scale, blue, "Docs CarouselBasic")?;
            let arrows = arrow_bounds(&quads, frame, &theme, scale);
            assert_eq!(arrows.len(), 2, "Docs CarouselBasic arrows");
            let dots = dot_bounds(&quads, frame, scale);
            assert_dots(&dots, 2, 0, blue, &theme, scale, "Docs CarouselBasic");
            assert!(
                dots.iter()
                    .all(|(bounds, _)| frame.contains(&bounds.center())),
                "Docs CarouselBasic inside indicators"
            );
            let (scale, quads) = click_carousel(&mut window, arrows[1], scale);
            let frames =
                assert_carousel_frames(&quads, &theme, scale, &[240.0], "Docs CarouselBasic next")?;
            let frame = frames[0];
            assert_overlay(&quads, frame, scale, green, "Docs CarouselBasic next")?;
            assert_dots(
                &dot_bounds(&quads, frame, scale),
                2,
                1,
                green,
                &theme,
                scale,
                "Docs CarouselBasic next",
            );
            let arrows = arrow_bounds(&quads, frame, &theme, scale);
            let (scale, quads) = click_carousel(&mut window, arrows[1], scale);
            let frames = assert_carousel_frames(
                &quads,
                &theme,
                scale,
                &[240.0],
                "Docs CarouselBasic boundary wrap",
            )?;
            let frame = frames[0];
            assert_overlay(
                &quads,
                frame,
                scale,
                blue,
                "Docs CarouselBasic boundary wrap",
            )?;
            assert_dots(
                &dot_bounds(&quads, frame, scale),
                2,
                0,
                blue,
                &theme,
                scale,
                "Docs CarouselBasic boundary wrap",
            );
            drop(window);

            let autoplay_view: gpui::AnyView = hosts[1].clone().into();
            let handle = app.add_window(move |_, _| CallerPage(autoplay_view));
            let mut window = VisualTestContext::from_window(handle.into(), app);
            window.simulate_resize(size(px(1000.0), px(600.0)));
            let (scale, quads) = draw(&mut window);
            let frames =
                assert_carousel_frames(&quads, &theme, scale, &[220.0], "Docs CarouselAutoplay")?;
            let frame = frames[0];
            assert_overlay(&quads, frame, scale, blue, "Docs CarouselAutoplay")?;
            let arrows = arrow_bounds(&quads, frame, &theme, scale);
            assert_eq!(arrows.len(), 2, "Docs CarouselAutoplay arrows");
            let dots = dot_bounds(&quads, frame, scale);
            assert_dots(&dots, 2, 0, blue, &theme, scale, "Docs CarouselAutoplay");
            assert!(
                dots.iter()
                    .all(|(bounds, _)| bounds.center().y.0 >= frame.bottom().0),
                "Docs CarouselAutoplay outside indicators"
            );
            let (scale, quads) = advance_interval(app, &mut window);
            let frames = assert_carousel_frames(
                &quads,
                &theme,
                scale,
                &[220.0],
                "Docs CarouselAutoplay advance",
            )?;
            let frame = frames[0];
            assert_overlay(
                &quads,
                frame,
                scale,
                purple,
                "Docs CarouselAutoplay advance",
            )?;
            assert_dots(
                &dot_bounds(&quads, frame, scale),
                2,
                1,
                purple,
                &theme,
                scale,
                "Docs CarouselAutoplay advance",
            );
            let (scale, quads) = advance_interval(app, &mut window);
            let frames = assert_carousel_frames(
                &quads,
                &theme,
                scale,
                &[220.0],
                "Docs CarouselAutoplay repeat",
            )?;
            let frame = frames[0];
            assert_overlay(&quads, frame, scale, blue, "Docs CarouselAutoplay repeat")?;
            assert_dots(
                &dot_bounds(&quads, frame, scale),
                2,
                0,
                blue,
                &theme,
                scale,
                "Docs CarouselAutoplay repeat",
            );
            drop(window);

            let custom_view: gpui::AnyView = hosts[2].clone().into();
            let handle = app.add_window(move |_, _| CallerPage(custom_view));
            let mut window = VisualTestContext::from_window(handle.into(), app);
            window.simulate_resize(size(px(1000.0), px(600.0)));
            let (scale, quads) = draw(&mut window);
            let frames =
                assert_carousel_frames(&quads, &theme, scale, &[220.0], "Docs CarouselCustom")?;
            let frame = frames[0];
            assert_overlay(&quads, frame, scale, orange, "Docs CarouselCustom")?;
            assert!(
                arrow_bounds(&quads, frame, &theme, scale).is_empty(),
                "Docs CarouselCustom hides arrows"
            );
            assert!(
                dot_bounds(&quads, frame, scale).is_empty(),
                "Docs CarouselCustom hides indicators"
            );
            assert!(
                has_painted_background(&quads, frame, pill),
                "Docs CarouselCustom slot background"
            );
            Ok(())
        })();
        assert!(result.is_ok(), "{result:?}");
    }

    #[gpui::test]
    fn cascader_gallery_and_docs_callers_exercise_shipped_examples(app: &mut gpui::TestAppContext) {
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            use super::*;
            use gpui::{
                Bounds, Context, Hsla, IntoElement, Modifiers, Point, Quad, Render, ScaledPixels,
                VisualTestContext, Window, div, point, px, size,
            };

            struct CallerPage(gpui::AnyView);
            impl Render for CallerPage {
                fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                    liora_components::message::render_messages(cx);
                    div()
                        .relative()
                        .size_full()
                        .child(self.0.clone())
                        .child(PortalLayer)
                }
            }

            fn draw(window: &mut VisualTestContext) -> (f32, Vec<Quad>) {
                window.update(|window, cx| {
                    window.refresh();
                    window.draw(cx).clear(cx);
                    (window.scale_factor(), window.painted_quads())
                })
            }

            fn logical_center(bounds: Bounds<ScaledPixels>, scale: f32) -> Point<gpui::Pixels> {
                let center = bounds.center();
                point(px(center.x.0 / scale), px(center.y.0 / scale))
            }

            fn same_color(actual: Option<Hsla>, expected: Hsla) -> bool {
                actual.is_some_and(|color| {
                    color.a + 1e-4 >= 0.8 * expected.a
                        && color.h == expected.h
                        && color.s == expected.s
                        && color.l == expected.l
                })
            }

            fn has_color(quad: &Quad, expected: Hsla) -> bool {
                same_color(quad.background.as_solid(), expected)
            }

            fn border_widths(quad: &Quad) -> [f32; 4] {
                [
                    quad.border_widths.top.0,
                    quad.border_widths.right.0,
                    quad.border_widths.bottom.0,
                    quad.border_widths.left.0,
                ]
            }

            fn is_trigger(quad: &Quad, scale: f32, theme: &liora_theme::Theme) -> bool {
                let width = quad.bounds.size.width.0 / scale;
                let height = quad.bounds.size.height.0 / scale;
                (width - 360.0).abs() <= 0.5
                    && (height - 34.0).abs() <= 0.5
                    && (has_color(quad, theme.neutral.card) || has_color(quad, theme.neutral.hover))
            }

            fn trigger_quads<'a>(
                quads: &'a [Quad],
                scale: f32,
                theme: &liora_theme::Theme,
            ) -> Vec<&'a Quad> {
                let mut triggers: Vec<_> = quads
                    .iter()
                    .filter(|quad| is_trigger(quad, scale, theme))
                    .collect();
                triggers.sort_by(|a, b| {
                    a.bounds
                        .top()
                        .0
                        .total_cmp(&b.bounds.top().0)
                        .then_with(|| a.bounds.left().0.total_cmp(&b.bounds.left().0))
                });
                triggers
            }

            fn popup_panel(
                quads: &[Quad],
                scale: f32,
                theme: &liora_theme::Theme,
                trigger: Bounds<ScaledPixels>,
            ) -> Option<Bounds<ScaledPixels>> {
                let radius = px(theme.radius.md).scale(scale);
                let expected_top = trigger.bottom().0 + px(4.0).scale(scale).0;
                quads.iter().find_map(|quad| {
                    let width = quad.bounds.size.width.0 / scale;
                    let height = quad.bounds.size.height.0 / scale;
                    let top_delta = (quad.bounds.top().0 - expected_top).abs();
                    let matches = has_color(quad, theme.neutral.card)
                        && top_delta <= 4.0 * scale
                        && quad.corner_radii.top_left == radius
                        && (330.0..=560.0).contains(&width)
                        && (50.0..=350.0).contains(&height);
                    matches.then_some(quad.bounds)
                })
            }

            fn option_columns(
                quads: &[Quad],
                scale: f32,
                theme: &liora_theme::Theme,
                panel: Bounds<ScaledPixels>,
            ) -> Vec<Vec<Bounds<ScaledPixels>>> {
                let active = theme.primary.base.opacity(0.1);
                let mut rows: Vec<Bounds<ScaledPixels>> = quads
                    .iter()
                    .filter_map(|quad| {
                        let width = quad.bounds.size.width.0 / scale;
                        let height = quad.bounds.size.height.0 / scale;
                        let matches = panel.contains(&quad.bounds.center())
                            && (width - 180.0).abs() <= 3.0
                            && (height - 34.0).abs() <= 1.0
                            && border_widths(quad).iter().all(|value| value.abs() <= 0.01)
                            && (has_color(quad, theme.neutral.card)
                                || has_color(quad, theme.neutral.hover)
                                || has_color(quad, active));
                        matches.then_some(quad.bounds)
                    })
                    .collect();
                rows.sort_by(|a, b| {
                    a.left()
                        .0
                        .total_cmp(&b.left().0)
                        .then_with(|| a.top().0.total_cmp(&b.top().0))
                });
                let mut columns: Vec<Vec<Bounds<ScaledPixels>>> = Vec::new();
                for row in rows {
                    match columns.last_mut() {
                        Some(column)
                            if (column[0].left().0 - row.left().0).abs() <= 2.0 * scale =>
                        {
                            column.push(row);
                        }
                        _ => columns.push(vec![row]),
                    }
                }
                for column in &mut columns {
                    column.sort_by(|a, b| a.top().0.total_cmp(&b.top().0));
                }
                columns
            }

            fn highlighted_rows(
                quads: &[Quad],
                scale: f32,
                theme: &liora_theme::Theme,
                panel: Bounds<ScaledPixels>,
            ) -> Vec<Bounds<ScaledPixels>> {
                let active = theme.primary.base.opacity(0.1);
                quads
                    .iter()
                    .filter_map(|quad| {
                        let width = quad.bounds.size.width.0 / scale;
                        let height = quad.bounds.size.height.0 / scale;
                        (panel.contains(&quad.bounds.center())
                            && has_color(quad, active)
                            && (height - 34.0).abs() <= 1.0
                            && width >= 250.0)
                            .then_some(quad.bounds)
                    })
                    .collect()
            }

            fn toast_quads(window: &mut VisualTestContext, info: Hsla) -> usize {
                window.update(|window, _| {
                    window
                        .painted_quads()
                        .iter()
                        .filter(|quad| {
                            quad.background.as_solid().is_some_and(|color| {
                                color.a >= 0.8 * info.a
                                    && color.h == info.h
                                    && color.s == info.s
                                    && color.l == info.l
                            })
                        })
                        .count()
                })
            }

            fn click_and_draw(
                window: &mut VisualTestContext,
                bounds: Bounds<ScaledPixels>,
                scale: f32,
            ) -> (f32, Vec<Quad>) {
                window.simulate_click(logical_center(bounds, scale), Modifiers::none());
                window.run_until_parked();
                draw(window)
            }

            fn find_clear_hover(
                window: &mut VisualTestContext,
                trigger: Bounds<ScaledPixels>,
                scale: f32,
                theme: &liora_theme::Theme,
            ) -> Option<Bounds<ScaledPixels>> {
                let center_y = trigger.center().y.0 / scale;
                let start_x = (trigger.left().0 + trigger.size.width.0 * 0.5) / scale;
                let end_x = (trigger.right().0 - px(2.0).scale(scale).0) / scale;
                let min_size = px(2.0).scale(scale).0;
                let max_size = px(24.0).scale(scale).0;
                let mut x = start_x;
                while x <= end_x {
                    window.simulate_mouse_move(
                        point(px(x), px(center_y)),
                        None,
                        Modifiers::default(),
                    );
                    let (_, quads) = draw(window);
                    if let Some(bounds) = quads.iter().find_map(|quad| {
                        (has_color(quad, theme.neutral.hover)
                            && trigger.contains(&quad.bounds.center())
                            && quad.bounds.size.width.0 > min_size
                            && quad.bounds.size.width.0 <= max_size
                            && quad.bounds.size.height.0 > min_size
                            && quad.bounds.size.height.0 <= max_size)
                            .then_some(quad.bounds)
                    }) {
                        return Some(bounds);
                    }
                    x += 4.0;
                }
                None
            }

            app.update(liora_components::init_liora);
            let theme = app.read(|cx| cx.global::<liora_core::Config>().theme.clone());
            let info = theme.info.base;

            let gallery = liora_gallery::demos::registry()
                .into_iter()
                .find(|entry| entry.name == "Cascader 级联选择器")
                .ok_or("Gallery Cascader")?;
            let gallery_view = app.update(gallery.render);
            let handle = app.add_window(move |_, _| CallerPage(gallery_view));
            let mut window = VisualTestContext::from_window(handle.into(), app);
            window.simulate_resize(size(px(1200.0), px(2200.0)));
            let (scale, quads) = draw(&mut window);
            let triggers = trigger_quads(&quads, scale, &theme);
            assert_eq!(
                triggers.len(),
                5,
                "Gallery Cascader must paint all five snippet triggers"
            );
            let gallery_search = triggers[3].bounds;
            let gallery_lazy = triggers[4].bounds;
            for (index, quad) in triggers.iter().enumerate() {
                let expected = if index == 2 {
                    theme.neutral.hover
                } else {
                    theme.neutral.card
                };
                assert!(
                    has_color(quad, expected),
                    "Gallery trigger {index} must paint the {} background",
                    if index == 2 { "disabled" } else { "enabled" }
                );
            }
            let before = toast_quads(&mut window, info);
            window.simulate_click(logical_center(gallery_search, scale), Modifiers::none());
            window.run_until_parked();
            let (scale, quads) = draw(&mut window);
            let panel = popup_panel(&quads, scale, &theme, gallery_search)
                .ok_or("Gallery filterable popup must open below its trigger")?;
            assert!(
                highlighted_rows(&quads, scale, &theme, panel).is_empty(),
                "Gallery filterable opens without a highlighted result"
            );
            window.simulate_keystrokes("down");
            window.run_until_parked();
            let (scale, quads) = draw(&mut window);
            let panel = popup_panel(&quads, scale, &theme, gallery_search)
                .ok_or("Gallery popup must remain open after Down")?;
            assert_eq!(
                highlighted_rows(&quads, scale, &theme, panel).len(),
                1,
                "Gallery Down must paint exactly one highlighted search result"
            );
            window.simulate_keystrokes("enter");
            window.run_until_parked();
            let (scale, quads) = draw(&mut window);
            assert_eq!(
                toast_quads(&mut window, info),
                before + 1,
                "Gallery filterable example must emit selection feedback"
            );
            assert!(
                popup_panel(&quads, scale, &theme, gallery_search).is_none(),
                "Gallery Enter selection must close the popup"
            );
            let before = toast_quads(&mut window, info);
            let (scale, quads) = click_and_draw(&mut window, gallery_lazy, scale);
            let panel = popup_panel(&quads, scale, &theme, gallery_lazy)
                .ok_or("Gallery lazy Cascader popup must open")?;
            let columns = option_columns(&quads, scale, &theme, panel);
            assert_eq!(columns.len(), 1, "Gallery lazy root options");
            assert_eq!(columns[0].len(), 3, "Gallery lazy root rows");
            let (scale, quads) = click_and_draw(&mut window, columns[0][0], scale);
            let panel = popup_panel(&quads, scale, &theme, gallery_lazy)
                .ok_or("Gallery lazy root branch must remain open after synchronous load")?;
            let columns = option_columns(&quads, scale, &theme, panel);
            assert_eq!(
                columns.len(),
                2,
                "Gallery lazy root branch opens child column"
            );
            assert_eq!(columns[1].len(), 2, "Gallery lazy loaded child rows");
            let (scale, quads) = click_and_draw(&mut window, columns[1][0], scale);
            let panel = popup_panel(&quads, scale, &theme, gallery_lazy)
                .ok_or("Gallery lazy nested branch must remain open after synchronous load")?;
            let columns = option_columns(&quads, scale, &theme, panel);
            assert_eq!(
                columns.len(),
                3,
                "Gallery lazy nested branch opens leaf column"
            );
            assert_eq!(columns[2].len(), 1, "Gallery lazy nested loaded leaf row");
            let (scale, quads) = click_and_draw(&mut window, columns[2][0], scale);
            assert_eq!(
                toast_quads(&mut window, info),
                before + 1,
                "Gallery lazy leaf selection must emit demo feedback"
            );
            assert!(
                popup_panel(&quads, scale, &theme, gallery_lazy).is_none(),
                "Gallery lazy leaf selection must close the popup"
            );
            drop(window);

            let page = DOC_PAGES
                .iter()
                .find(|page| page.title == "Cascader")
                .ok_or("registered Docs Cascader page")?;
            let document = MarkdownDocument::parse(page.markdown);
            let blocks = document.blocks();
            let mut rows = Vec::new();
            for component in ["CascaderBasic", "CascaderDisabled", "CascaderFilterable"] {
                let row = blocks
                    .iter()
                    .position(|block| {
                        matches!(block, Block::LiveDemo { component: name } if name == component)
                    })
                    .ok_or_else(|| format!("missing Docs live demo {component}"))?;
                rows.push(row);
            }
            let docs = app.new(|cx| DocsPageView::new(page.markdown, cx));
            let indices = live_demo_indices_before(blocks);
            let hosts: Vec<_> = rows
                .iter()
                .map(|row| app.read(|cx| docs.read(cx).live_demos[indices[*row]].clone()))
                .collect();

            let basic_view: gpui::AnyView = hosts[0].clone().into();
            let handle = app.add_window(move |_, _| CallerPage(basic_view));
            let mut window = VisualTestContext::from_window(handle.into(), app);
            window.simulate_resize(size(px(1000.0), px(600.0)));
            let (scale, quads) = draw(&mut window);
            let trigger = trigger_quads(&quads, scale, &theme)
                .first()
                .map(|quad| quad.bounds)
                .ok_or("Docs CascaderBasic trigger")?;
            let before = toast_quads(&mut window, info);
            let (scale, quads) = click_and_draw(&mut window, trigger, scale);
            let panel = popup_panel(&quads, scale, &theme, trigger)
                .ok_or("Docs CascaderBasic popup must open")?;
            let columns = option_columns(&quads, scale, &theme, panel);
            assert_eq!(columns.len(), 1, "CascaderBasic root options");
            assert_eq!(columns[0].len(), 3, "CascaderBasic root option rows");
            let (scale, quads) = click_and_draw(&mut window, columns[0][0], scale);
            let panel = popup_panel(&quads, scale, &theme, trigger)
                .ok_or("CascaderBasic branch must keep the popup open")?;
            let columns = option_columns(&quads, scale, &theme, panel);
            assert_eq!(columns.len(), 2, "CascaderBasic opens its child column");
            assert_eq!(columns[0].len(), 3, "CascaderBasic root rows stay painted");
            assert_eq!(columns[1].len(), 2, "CascaderBasic child rows");
            let (scale, quads) = click_and_draw(&mut window, columns[1][0], scale);
            let panel = popup_panel(&quads, scale, &theme, trigger)
                .ok_or("CascaderBasic second branch must keep the popup open")?;
            let columns = option_columns(&quads, scale, &theme, panel);
            assert_eq!(columns.len(), 3, "CascaderBasic opens its leaf column");
            assert_eq!(columns[2].len(), 2, "CascaderBasic leaf rows");
            let (scale, quads) = click_and_draw(&mut window, columns[2][0], scale);
            assert_eq!(
                toast_quads(&mut window, info),
                before + 1,
                "Docs CascaderBasic pointer selection must emit demo feedback"
            );
            let trigger = trigger_quads(&quads, scale, &theme)
                .first()
                .map(|quad| quad.bounds)
                .ok_or("Docs CascaderBasic trigger after selection")?;
            assert!(
                popup_panel(&quads, scale, &theme, trigger).is_none(),
                "Docs CascaderBasic selection must close the popup"
            );
            let clear_hover = find_clear_hover(&mut window, trigger, scale, &theme)
                .ok_or("Docs CascaderBasic must paint a hoverable clear affordance")?;
            let (scale, quads) = click_and_draw(&mut window, clear_hover, scale);
            assert_eq!(
                toast_quads(&mut window, info),
                before + 2,
                "Docs CascaderBasic clear must emit demo feedback"
            );
            assert!(
                popup_panel(&quads, scale, &theme, trigger).is_none(),
                "Docs CascaderBasic clear must keep the popup closed"
            );
            window.simulate_mouse_move(
                logical_center(clear_hover, scale),
                None,
                Modifiers::default(),
            );
            let (scale, quads) = draw(&mut window);
            let max_clear_size = px(24.0).scale(scale).0;
            assert!(
                quads.iter().all(|quad| {
                    !(has_color(quad, theme.neutral.hover)
                        && trigger.contains(&quad.bounds.center())
                        && quad.bounds.size.width.0 <= max_clear_size
                        && quad.bounds.size.height.0 <= max_clear_size)
                }),
                "Docs CascaderBasic clear must remove the clear affordance"
            );
            drop(window);

            let disabled_view: gpui::AnyView = hosts[1].clone().into();
            let handle = app.add_window(move |_, _| CallerPage(disabled_view));
            let mut window = VisualTestContext::from_window(handle.into(), app);
            window.simulate_resize(size(px(1000.0), px(600.0)));
            let (scale, quads) = draw(&mut window);
            let disabled = {
                let triggers = trigger_quads(&quads, scale, &theme);
                assert_eq!(triggers.len(), 1, "Docs CascaderDisabled trigger");
                assert!(
                    has_color(triggers[0], theme.neutral.hover),
                    "Docs CascaderDisabled trigger background"
                );
                triggers[0].bounds
            };
            let before = toast_quads(&mut window, info);
            let (scale, quads) = click_and_draw(&mut window, disabled, scale);
            assert!(
                popup_panel(&quads, scale, &theme, disabled).is_none(),
                "Docs CascaderDisabled click must not open the popup"
            );
            assert_eq!(
                toast_quads(&mut window, info),
                before,
                "Docs CascaderDisabled click must not emit feedback"
            );
            drop(window);

            let filterable_view: gpui::AnyView = hosts[2].clone().into();
            let handle = app.add_window(move |_, _| CallerPage(filterable_view));
            let mut window = VisualTestContext::from_window(handle.into(), app);
            window.simulate_resize(size(px(1000.0), px(600.0)));
            let (scale, quads) = draw(&mut window);
            let trigger = trigger_quads(&quads, scale, &theme)
                .first()
                .map(|quad| quad.bounds)
                .ok_or("Docs CascaderFilterable trigger")?;
            let before = toast_quads(&mut window, info);
            let (scale, quads) = click_and_draw(&mut window, trigger, scale);
            let panel = popup_panel(&quads, scale, &theme, trigger)
                .ok_or("Docs CascaderFilterable seeded query popup")?;
            let seeded_height = panel.size.height.0 / scale;
            assert!(
                highlighted_rows(&quads, scale, &theme, panel).is_empty(),
                "Docs CascaderFilterable opens without a highlighted result"
            );
            window.simulate_keystrokes("ctrl-a");
            window.simulate_input("不存在");
            window.run_until_parked();
            let (scale, quads) = draw(&mut window);
            let panel = popup_panel(&quads, scale, &theme, trigger)
                .ok_or("Docs CascaderFilterable no-match popup")?;
            let no_match_height = panel.size.height.0 / scale;
            assert!(
                (seeded_height - no_match_height - 34.0).abs() <= 1.0,
                "no-match query must shrink the result list by one 34 px row"
            );
            assert!(
                highlighted_rows(&quads, scale, &theme, panel).is_empty(),
                "no-match query must not paint a highlighted result"
            );
            window.simulate_keystrokes("enter");
            window.run_until_parked();
            let (scale, quads) = draw(&mut window);
            assert_eq!(
                toast_quads(&mut window, info),
                before,
                "Docs CascaderFilterable Enter without highlight must not submit"
            );
            assert!(
                popup_panel(&quads, scale, &theme, trigger).is_some(),
                "Docs CascaderFilterable popup must stay open after inert Enter"
            );
            window.simulate_keystrokes("ctrl-a");
            window.simulate_input("宁波");
            window.run_until_parked();
            let (scale, quads) = draw(&mut window);
            let panel = popup_panel(&quads, scale, &theme, trigger)
                .ok_or("Docs CascaderFilterable 宁波 popup")?;
            let restored_height = panel.size.height.0 / scale;
            assert!(
                (restored_height - seeded_height).abs() <= 1.0,
                "宁波 query must restore the two-row result list"
            );
            window.simulate_keystrokes("enter");
            window.run_until_parked();
            let (scale, quads) = draw(&mut window);
            assert_eq!(
                toast_quads(&mut window, info),
                before,
                "Docs CascaderFilterable Enter without highlight after query change must not submit"
            );
            assert!(
                popup_panel(&quads, scale, &theme, trigger).is_some(),
                "Docs CascaderFilterable popup must survive inert Enter"
            );
            window.simulate_keystrokes("down");
            window.run_until_parked();
            let (scale, quads) = draw(&mut window);
            let panel = popup_panel(&quads, scale, &theme, trigger)
                .ok_or("Docs CascaderFilterable popup after Down")?;
            assert_eq!(
                highlighted_rows(&quads, scale, &theme, panel).len(),
                1,
                "Docs CascaderFilterable Down must paint one highlighted result"
            );
            window.simulate_keystrokes("enter");
            window.run_until_parked();
            let (scale, quads) = draw(&mut window);
            assert_eq!(
                toast_quads(&mut window, info),
                before + 1,
                "Docs CascaderFilterable Enter selection must emit demo feedback"
            );
            assert!(
                popup_panel(&quads, scale, &theme, trigger).is_none(),
                "Docs CascaderFilterable selection must close the popup"
            );
            Ok(())
        })();
        assert!(result.is_ok(), "{result:?}");
    }

    #[test]
    fn p13_docs_live_demo_markers_have_precise_renderers() {
        let renderer = include_str!("markdown.rs");
        for (page_name, page) in [
            ("qr_code", QR_CODE_DOC),
            ("code_editor", CODE_EDITOR_DOC),
            ("virtualized_list", VIRTUALIZED_LIST_DOC),
        ] {
            assert!(
                !page.contains("::::Demo"),
                "{page_name} contains malformed live demo marker"
            );
            let document = MarkdownDocument::parse(page);
            let mut components = Vec::new();
            collect_live_demo_components(document.blocks(), &mut components);
            for component in components {
                assert!(
                    renderer.contains(&format!("\"{}\" =>", component.as_ref())),
                    "{page_name} live demo {component} should have a precise renderer"
                );
            }
        }
    }

    #[gpui::test]
    fn horizontal_list_helper_marker_retains_precise_native_demo(cx: &mut gpui::TestAppContext) {
        struct DemoWindow(Entity<LiveDemoContent>);
        impl Render for DemoWindow {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().w_full().child(self.0.clone())
            }
        }
        cx.update(liora_components::init_liora);
        assert!(!HORIZONTAL_LIST_DOC.contains("::::Demo"));
        let document = MarkdownDocument::parse(HORIZONTAL_LIST_DOC);
        let mut components = Vec::new();
        collect_live_demo_components(document.blocks(), &mut components);
        assert!(
            components
                .iter()
                .any(|name| name == "HorizontalListDragHelpers")
        );
        for marker in [
            "HorizontalListBasic",
            "HorizontalListDivider",
            "HorizontalListDraggable",
        ] {
            assert!(components.iter().any(|name| name == marker));
            let demo = cx.new(|cx| LiveDemoContent::new(marker.into(), cx));
            demo.read_with(cx, |demo, _| {
                assert_eq!(
                    demo.horizontal_lists.len(),
                    1,
                    "precise renderer for {marker}"
                );
                assert!(demo.gallery_demo.is_none());
            });
        }
        let demo = cx.new(|cx| LiveDemoContent::new("HorizontalListDragHelpers".into(), cx));
        let retained = demo.read_with(cx, |demo, _| {
            assert!(
                demo.horizontal_lists.is_empty(),
                "helper demo is not the whole list page"
            );
            demo.gallery_demo
                .as_ref()
                .expect("precise shared helper demo")
                .entity_id()
        });
        let unknown = cx.new(|cx| LiveDemoContent::new("UnknownHorizontalListDemo".into(), cx));
        assert!(unknown.read_with(cx, |demo, _| demo.gallery_demo.is_none()));
        let view = demo.clone();
        let handle = cx.add_window(move |_, _| DemoWindow(view));
        let mut window = gpui::VisualTestContext::from_window(handle.into(), cx);
        window.update(|window, cx| window.draw(cx).clear(cx));
        assert!(window.debug_bounds("helper-grip-0").is_some());
        window.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
            assert_eq!(
                demo.read(cx).gallery_demo.as_ref().unwrap().entity_id(),
                retained
            );
        });
        assert!(window.debug_bounds("helper-grip-2").is_some());
    }

    #[test]
    fn docs_rust_code_block_sources_are_compile_checked() {
        let harness = include_str!("bin/check_snippets.rs");
        let docs = [
            BUTTON_DOC,
            INPUT_DOC,
            SWITCH_DOC,
            MESSAGE_DOC,
            TYPOGRAPHY_DOC,
            VIRTUALIZED_LIST_DOC,
            LINE_CHART_DOC,
            BAR_CHART_DOC,
            AREA_CHART_DOC,
            PIE_CHART_DOC,
            PROGRESS_DOC,
        ];

        for doc in docs {
            let mut remaining = doc;
            while let Some(index) = remaining.find("```rust src=\"") {
                let after_marker = &remaining[index + "```rust src=\"".len()..];
                let Some(end_index) = after_marker.find('\"') else {
                    break;
                };
                let snippet = &after_marker[..end_index];
                assert!(
                    harness.contains(&format!("../../content/snippets/{snippet}")),
                    "{snippet} is referenced by docs but missing from check_snippets.rs"
                );
                remaining = &after_marker[end_index + 1..];
            }
        }
    }

    #[test]
    fn code_blocks_render_with_horizontal_scroll_shell() {
        let source = include_str!("../content/pages/code_block.md");

        assert!(source.contains("src=\"code_block/basic.rs\""));
        assert!(source.contains("src=\"code_block/theme.rs\""));
        assert!(load_code_snippet("code_block/basic.rs").is_some());
    }

    #[test]
    fn docs_reference_code_blocks_keep_authored_source_without_generated_comments() {
        let source = include_str!("markdown.rs");
        let render_code_block = &source[source
            .find("fn render_code_block(")
            .expect("render_code_block should exist")
            ..source
                .find("fn collect_live_demo_components(")
                .expect("collect_live_demo_components should follow")];

        assert!(render_code_block.contains("DocCodeBlock::new(rendered_code)"));
        assert!(!render_code_block.contains("reference_annotated_code"));
        assert!(!render_code_block.contains("explain_reference_statement"));
    }

    #[test]
    fn docs_live_demo_hosts_expand_to_available_content_width() {
        let source = include_str!("markdown.rs");
        let live_demo_host_render = &source[source
            .find("impl Render for LiveDemoHost")
            .expect("LiveDemoHost render impl should exist")
            ..source
                .find("struct LiveDemoContent")
                .expect("LiveDemoContent should follow")];

        assert!(live_demo_host_render.contains("Flex::new()"));
        assert!(live_demo_host_render.contains(".w_full()"));
        assert!(live_demo_host_render.contains(".child(self.demo.clone())"));
    }

    #[test]
    fn docs_markdown_code_block_copy_shows_success_toast() {
        let source = include_str!("markdown.rs");
        let render_code_block = &source[source
            .find("fn render_code_block(")
            .expect("render_code_block should exist")
            ..source
                .find("fn collect_live_demo_components(")
                .expect("collect_live_demo_components should follow")];

        assert!(render_code_block.contains(".on_copy("));
        assert!(render_code_block.contains("toast_success!"));
        assert!(render_code_block.contains("Code copied"));
    }

    #[test]
    fn docs_markdown_code_blocks_keep_selectable_text_enabled() {
        let source = include_str!("markdown.rs");
        let render_code_block = &source[source
            .find("fn render_code_block(")
            .expect("render_code_block should exist")
            ..source
                .find("fn collect_live_demo_components(")
                .expect("collect_live_demo_components should follow")];

        assert!(render_code_block.contains("selectable(true)"));
    }

    #[test]
    fn docs_markdown_text_uses_stable_selection_ids() {
        let source = include_str!("markdown.rs");
        let persistent_renderer = &source[source
            .find("fn render_persistent_block(")
            .expect("render_persistent_block should exist")
            ..source
                .find("fn render_persistent_list(")
                .expect("render_persistent_list should follow")];

        assert!(persistent_renderer.contains("stable_path: &str"));
        assert!(persistent_renderer.contains("docs-md-{stable_path}-paragraph"));
        assert!(persistent_renderer.contains("docs-md-{stable_path}-heading"));
        assert!(
            !persistent_renderer.contains("render_paragraph(segments.clone(), theme)"),
            "docs markdown paragraphs need stable ids so selection survives notify/repaint"
        );
    }

    #[test]
    fn docs_page_uses_gpui_virtual_list_for_visible_area_rendering() {
        let source = include_str!("markdown.rs");
        let docs_page_view = &source[source
            .find("struct DocsPageView")
            .expect("DocsPageView should exist")
            ..source
                .find("fn live_demo_indices_before")
                .expect("live_demo_indices_before should follow DocsPageView")];

        assert!(docs_page_view.contains("VirtualizedList::new(document.blocks.len()"));
        assert!(docs_page_view.contains("list.set_item_spacing(px(20.0))"));
        assert!(!docs_page_view.contains(".set_render_item"));
        assert!(docs_page_view.contains("live_demo_indices_before"));
    }

    #[test]
    fn docs_shell_uses_native_container_and_menu() {
        let source = include_str!("markdown.rs");
        let docs_shell_render = source
            .split("let shell = Container::new()")
            .nth(1)
            .and_then(|part| part.split("AppWindowFrame::new").next())
            .expect("Docs shell should build a Container before AppWindowFrame");

        assert!(source.contains("Container::new()"));
        assert!(docs_shell_render.contains("Sidebar::new()"));
        assert!(docs_shell_render.contains(".aside_passthrough()"));
        assert!(source.contains("AppWindowFrame::new"));
        assert!(docs_shell_render.contains(r#".id("docs-sidebar")"#));
        assert!(!docs_shell_render.contains(".aside_width_lg()"));
        assert!(source.contains("theme_mode_segmented"));
        assert!(source.contains("ThemeMode::System"));
        let docs_main = include_str!("main.rs");
        let attach_call = format!("{}(window, cx);", "attach_system_theme_observer");
        let open_window = &docs_main[docs_main
            .find("match cx.open_window")
            .expect("Docs should open a GPUI window")..];
        assert!(docs_main.contains("show: false,"));
        assert!(docs_main.contains("startup_maximized_window_bounds"));
        let attach_index = open_window
            .find(&attach_call)
            .expect("Docs should attach System theme before first render");
        let view_index = open_window
            .find("let view = markdown::render_docs_shell")
            .expect("Docs should build shell after theme attach");
        assert!(
            attach_index < view_index,
            "System theme must sync from the real window before docs shell creation to avoid first-frame theme flash"
        );
        let ok_branch = &docs_main[docs_main
            .find("Ok(handle) =>")
            .expect("Docs should handle opened window")..];
        assert!(ok_branch.contains("window.activate_window()"));
        assert!(source.contains("frame_mode_switch"));
        assert!(source.contains("Sidebar::new()"));
        assert!(source.contains("NavigationMenu::new()"));
        assert!(source.contains("nav_filter: Entity<Input>"));
        assert!(source.contains("nav_query: String"));
        assert!(source.contains("fn set_nav_query"));
        assert!(source.contains("fn refresh_nav_menu_for_current_query"));
        assert!(source.contains("menu.set_items(items, cx);"));
        assert!(source.contains("nav_menu: Option<Entity<NavigationMenu>>"));
        assert!(source.contains("menu.set_active_index(active_id, cx);"));
        assert!(source.contains("if docs.selected != index"));
        assert!(source.contains("shell.wire_shell_controls(cx);"));
        assert!(source.contains("check_docs_update"));
        assert!(source.contains("About / Updates"));
        assert!(source.contains("docs_status_bar_icon"));
        assert!(source.contains("../assets/status-bar-icons/ready.png"));
        assert!(source.contains("VirtualizedList::new"));
        assert!(source.contains("virtual_list: Entity<VirtualizedList>"));
        assert!(source.contains("measure_all_items_for_scrollbar"));
        assert!(source.contains(".flex_1().min_h_0().child(page_view)"));
        let docs_shell_bootstrap = &source[source
            .find("pub fn render_docs_shell")
            .expect("DocsShell bootstrap should exist")
            ..source
                .find("pub struct DocsShell")
                .expect("DocsShell struct should follow bootstrap")];
        assert!(docs_shell_bootstrap.contains("shell.wire_shell_controls(cx);"));
        assert!(!docs_shell_bootstrap.contains("nav_scroll: ScrollHandle"));
        assert!(!docs_shell_bootstrap.contains("ScrollHandle::new()"));
        let docs_shell_render = &source[source
            .find("impl Render for DocsShell")
            .expect("DocsShell render should exist")
            ..source
                .find("struct DocsPageView")
                .expect("DocsPageView should follow DocsShell")];
        assert!(!docs_shell_render.contains("self.wire_shell_controls(cx);"));
        assert!(!docs_shell_render.contains(r#".id("liora-docs-nav-scroll")"#));
        assert!(!docs_shell_render.contains(".overflow_y_scroll()"));
        assert!(!docs_shell_render.contains(".track_scroll(&self.nav_scroll)"));
        assert!(
            docs_shell_render
                .contains(".header(div().w_full().p_2().child(self.nav_filter.clone()))")
        );
        assert!(docs_shell_render.contains(".child(nav_menu)"));
        assert!(!docs_shell_render.contains(".aside_scroll()"));
        assert!(!docs_shell_render.contains(".main_scroll()"));
        assert!(docs_shell_render.contains(".overlay(PortalLayer)"));
    }

    #[test]
    fn markdown_lists_keep_inline_code_paragraphs_on_full_content_width() {
        let source = include_str!("markdown.rs");
        for (start, end) in [
            ("fn render_persistent_list(", "fn render_paragraph("),
            ("fn render_list(", "fn render_table("),
        ] {
            let list_renderer = &source[source.find(start).expect("list renderer should exist")
                ..source.find(end).expect("next function should exist")];

            assert!(list_renderer.contains("liora_components::List::"));
            assert!(list_renderer.contains("liora_components::ListItem::element"));
            assert!(list_renderer.contains(".indent(4)"));
            assert!(list_renderer.contains(".marker_gap(2)"));
            assert!(!list_renderer.contains(".relative()"));
            assert!(!list_renderer.contains(".pl_8()"));
            assert!(!list_renderer.contains(".absolute()"));
            assert!(
                !list_renderer.contains(".flex_row()"),
                "markdown lists should dogfood the Liora List component instead of hand-rolled row layout"
            );
        }
    }

    #[test]
    fn markdown_tables_render_through_liora_table_component() {
        let source = include_str!("markdown.rs");
        let table_renderer = &source[source
            .find("fn render_table(")
            .expect("table renderer should exist")
            ..source
                .find("fn inline_plain_text(")
                .expect("inline helper should follow table renderer")];

        assert!(table_renderer.contains("liora_components::Table::new"));
        assert!(table_renderer.contains("liora_components::TableColumn::new"));
        assert!(table_renderer.contains("liora_components::TableRow::new"));
        assert!(table_renderer.contains(".border(true)"));
        assert!(table_renderer.contains(".stripe(true)"));
    }

    #[test]
    fn markdown_inline_code_keeps_following_punctuation_in_same_paragraph() {
        let document = MarkdownDocument::parse(
            "- `crates/liora-components`：所有可复用组件，例如 `Button`、`Input`。",
        );

        let [Block::List { items, .. }] = document.blocks() else {
            panic!("expected list");
        };
        let [Block::Paragraph(segments)] = &items[0][..] else {
            panic!("expected list paragraph");
        };

        assert_eq!(segments[0].text.as_ref(), "crates/liora-components");
        assert!(segments[0].style.code);
        assert_eq!(segments[1].text.as_ref(), "：所有可复用组件，例如 ");
        assert_eq!(segments[2].text.as_ref(), "Button");
        assert!(segments[2].style.code);
        assert_eq!(segments[3].text.as_ref(), "、");
        assert_eq!(segments[4].text.as_ref(), "Input");
        assert!(segments[4].style.code);
        assert_eq!(segments[5].text.as_ref(), "。");
    }

    #[test]
    fn live_demo_indices_count_nested_demos_before_each_top_level_block() {
        let blocks = vec![
            Block::Paragraph(Vec::new()),
            Block::LiveDemo {
                component: "Input".into(),
            },
            Block::BlockQuote(vec![Block::LiveDemo {
                component: "Button".into(),
            }]),
            Block::List {
                ordered: false,
                start: 1,
                items: vec![vec![Block::LiveDemo {
                    component: "Text".into(),
                }]],
            },
        ];

        assert_eq!(live_demo_indices_before(&blocks), [0, 0, 1, 2]);
    }

    #[test]
    fn parses_live_demo_marker_as_real_block() {
        let document = MarkdownDocument::parse("Before\n\n::Demo{component=\"Button\"}::\n\nAfter");
        let blocks = document.blocks();

        assert_eq!(blocks.len(), 3);
        assert!(matches!(
            &blocks[1],
            Block::LiveDemo { component } if component.as_ref() == "Button"
        ));
        assert!(
            !blocks.iter().any(|block| {
                matches!(block, Block::Paragraph(segments) if segments.iter().any(|segment| segment.text.as_ref().contains("::Demo")))
            }),
            "live demo marker should not remain as literal paragraph text"
        );
    }

    #[test]
    fn splits_live_demo_markers_from_surrounding_text() {
        let parts = split_live_demo_parts("A ::Demo{component=\"Button\"}:: B");

        assert_eq!(parts.len(), 3);
        assert!(matches!(parts[0], TextPart::Text("A ")));
        assert!(
            matches!(&parts[1], TextPart::LiveDemo(component) if component.as_ref() == "Button")
        );
        assert!(matches!(parts[2], TextPart::Text(" B")));
    }

    #[test]
    fn component_docs_pair_live_effects_with_code_blocks() {
        let source = include_str!("../content/pages/button.md");

        for snippet in [
            "button/types.rs",
            "button/secondary.rs",
            "button/text.rs",
            "button/sizes.rs",
            "button/states.rs",
            "button/rounded.rs",
        ] {
            assert!(source.contains(&format!("src=\"{snippet}\"")));
            assert!(load_code_snippet(snippet).is_some());
        }
    }

    #[test]
    fn titlebar_docs_split_window_control_variants_into_separate_examples() {
        assert!(TITLEBAR_DOC.contains("TitleBarControlsRight"));
        assert!(TITLEBAR_DOC.contains("TitleBarControlsLeft"));
        assert!(TITLEBAR_DOC.contains("titlebar/window_controls_right.rs"));
        assert!(TITLEBAR_DOC.contains("titlebar/window_controls_left.rs"));
        assert!(load_code_snippet("titlebar/window_controls_right.rs").is_some());
        assert!(load_code_snippet("titlebar/window_controls_left.rs").is_some());

        let source = include_str!("markdown.rs")
            .split("mod tests")
            .next()
            .unwrap();
        assert!(source.contains("docs_titlebar_controls_right_demo"));
        assert!(source.contains("docs_titlebar_controls_left_demo"));
        assert!(!source.contains("fn docs_titlebar_controls_demo"));
    }

    #[test]
    fn split_sidebar_live_demos_use_component_local_menu_indices() {
        let source = include_str!("markdown.rs")
            .split("mod tests")
            .next()
            .unwrap();

        for stale_index in [
            "self.menus[2]",
            "self.menus[3]",
            "self.menus[4]",
            "self.menus[5]",
            "self.menus[6]",
        ] {
            assert!(
                !source.contains(stale_index),
                "split sidebar demos must not use stale whole-page menu index {stale_index}"
            );
        }
    }

    #[test]
    fn component_pages_do_not_repeat_same_live_demo_key_for_distinct_examples() {
        let pages = [
            ("calendar", CALENDAR_DOC),
            ("carousel", CAROUSEL_DOC),
            ("input_tag", INPUT_TAG_DOC),
            ("mention", MENTION_DOC),
            ("tree_select", TREE_SELECT_DOC),
            ("watermark", WATERMARK_DOC),
        ];

        for (name, doc) in pages {
            let mut seen = std::collections::HashSet::new();
            let mut remaining = doc;
            while let Some(index) = remaining.find("::Demo{component=\"") {
                let after = &remaining[index + "::Demo{component=\"".len()..];
                let end = after
                    .find('\"')
                    .expect("live demo marker should close component");
                let key = &after[..end];
                assert!(seen.insert(key), "{name}.md repeats live demo key {key}");
                remaining = &after[end + 1..];
            }
        }
    }

    #[test]
    fn split_component_pages_have_precise_live_demo_renderers() {
        let source = include_str!("markdown.rs")
            .split("mod tests")
            .next()
            .unwrap();
        for key in [
            "CalendarEvents",
            "CalendarRange",
            "CarouselBasic",
            "CarouselAutoplay",
            "CarouselCustom",
            "CodeBlockBasic",
            "CodeBlockLanguage",
            "CodeBlockTheme",
            "CodeBlockInline",
            "QrCodeDecode",
            "InputTagBasic",
            "InputTagLimited",
            "InputTagDuplicates",
            "MentionPeople",
            "MentionIssues",
            "MentionDisabled",
            "TreeSelectSingle",
            "TreeSelectMultiple",
            "TreeSelectFilterable",
            "WatermarkCover",
            "WatermarkHeader",
            "WatermarkCustom",
            "TimerResult",
            "TourMiddle",
            "TourNoMask",
            "TourClosePolicy",
            "TrayResidency",
            "TrayInstall",
            "TrayDynamicIcon",
            "TrayCheckbox",
            "TrayCloseConfirm",
            "TrayNestedMenu",
            "TypographyParagraph",
        ] {
            assert!(source.contains(key), "missing precise renderer for {key}");
        }
    }

    #[test]
    fn docs_do_not_render_whole_gallery_pages_for_split_component_examples() {
        let source = include_str!("markdown.rs")
            .split("mod tests")
            .next()
            .unwrap();

        for key in [
            "ShellFullProduct",
            "ShellContentFirst",
            "ShellMinimal",
            "SidebarBrand",
            "SidebarScrollable",
            "SidebarInspector",
            "SidebarIconRail",
            "SidebarCustomSlots",
            "AccordionBasic",
            "AccordionMultiple",
            "AccordionStates",
        ] {
            assert!(
                source.contains(key),
                "{key} should have an explicit docs renderer"
            );
        }

        assert!(source.contains("docs_shell_full_product_demo"));
        assert!(source.contains("docs_shell_content_first_demo"));
        assert!(source.contains("docs_shell_minimal_demo"));
        assert!(source.contains("docs_sidebar_brand_demo"));
        assert!(source.contains("docs_sidebar_scrollable_demo"));
        assert!(source.contains("docs_accordion_basic_demo"));
        assert!(ACCORDION_DOC.contains("AccordionBasic"));
        assert!(ACCORDION_DOC.contains("AccordionMultiple"));
        assert!(ACCORDION_DOC.contains("AccordionStates"));
    }

    #[test]
    fn corrected_component_pages_split_each_effect_before_its_code() {
        for (page, first_demo, snippets) in [
            (
                include_str!("../content/pages/alert.md"),
                "AlertTypes",
                &["alert/types.rs", "alert/description.rs"][..],
            ),
            (
                include_str!("../content/pages/tag.md"),
                "TagTypes",
                &[
                    "tag/types.rs",
                    "tag/closable.rs",
                    "tag/themes.rs",
                    "tag/sizes.rs",
                    "tag/round.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/autocomplete.md"),
                "AutocompleteBasic",
                &[
                    "autocomplete/basic.rs",
                    "autocomplete/custom.rs",
                    "autocomplete/no_suffix.rs",
                    "autocomplete/disabled.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/avatar.md"),
                "AvatarShapes",
                &["avatar/shapes.rs", "avatar/sizes.rs", "avatar/content.rs"][..],
            ),
            (
                include_str!("../content/pages/badge.md"),
                "BadgeBasic",
                &[
                    "badge/basic.rs",
                    "badge/max.rs",
                    "badge/dot.rs",
                    "badge/visibility.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/input_number.md"),
                "InputNumberBasic",
                &[
                    "input_number/basic.rs",
                    "input_number/vertical.rs",
                    "input_number/precision.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/textarea.md"),
                "TextareaBasic",
                &["textarea/basic.rs", "textarea/limit.rs"][..],
            ),
            (
                include_str!("../content/pages/checkbox.md"),
                "CheckboxBasic",
                &[
                    "checkbox/basic.rs",
                    "checkbox/group.rs",
                    "checkbox/buttons.rs",
                    "checkbox/custom.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/radio.md"),
                "RadioBasic",
                &[
                    "radio/basic.rs",
                    "radio/group.rs",
                    "radio/buttons.rs",
                    "radio/custom.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/select.md"),
                "SelectBasic",
                &[
                    "select/basic.rs",
                    "select/searchable.rs",
                    "select/grouped.rs",
                    "select/multiple.rs",
                    "select/footer.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/slider.md"),
                "SliderBasic",
                &["slider/basic.rs", "slider/step.rs"][..],
            ),
            (
                include_str!("../content/pages/rate.md"),
                "RateBasic",
                &["rate/basic.rs", "rate/custom.rs"][..],
            ),
            (
                include_str!("../content/pages/progress.md"),
                "ProgressBasic",
                &[
                    "progress/basic.rs",
                    "progress/inside.rs",
                    "progress/status.rs",
                    "progress/color.rs",
                    "progress/circle.rs",
                    "progress/custom.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/list.md"),
                "ListUnordered",
                &[
                    "list/unordered.rs",
                    "list/custom_unordered.rs",
                    "list/ordered.rs",
                    "list/custom_ordered.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/loading.md"),
                "LoadingBasic",
                &["loading/basic.rs", "loading/fullscreen.rs"][..],
            ),
            (
                include_str!("../content/pages/link.md"),
                "LinkVariants",
                &[
                    "link/variants.rs",
                    "link/underline.rs",
                    "link/states.rs",
                    "link/icons.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/skeleton.md"),
                "SkeletonBasic",
                &[
                    "skeleton/basic.rs",
                    "skeleton/variants.rs",
                    "skeleton/template.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/result.md"),
                "ResultSuccess",
                &["result/success.rs", "result/statuses.rs"][..],
            ),
            (
                include_str!("../content/pages/statistic.md"),
                "StatisticBasic",
                &[
                    "statistic/basic.rs",
                    "statistic/affix.rs",
                    "statistic/icons.rs",
                    "statistic/layout.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/card.md"),
                "CardBasic",
                &["card/basic.rs", "card/footer.rs", "card/layout.rs"][..],
            ),
            (
                include_str!("../content/pages/empty.md"),
                "EmptyBasic",
                &[
                    "empty/basic.rs",
                    "empty/description.rs",
                    "empty/image.rs",
                    "empty/extra.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/steps.md"),
                "StepsBasic",
                &[
                    "steps/basic.rs",
                    "steps/description.rs",
                    "steps/status.rs",
                    "steps/vertical.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/timeline.md"),
                "TimelineBasic",
                &[
                    "timeline/basic.rs",
                    "timeline/custom.rs",
                    "timeline/placement.rs",
                    "timeline/reverse.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/breadcrumb.md"),
                "BreadcrumbBasic",
                &[
                    "breadcrumb/basic.rs",
                    "breadcrumb/icon.rs",
                    "breadcrumb/separator.rs",
                    "breadcrumb/separator_icon.rs",
                    "breadcrumb/clickable.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/page_header.md"),
                "PageHeaderBasic",
                &[
                    "page_header/basic.rs",
                    "page_header/extra.rs",
                    "page_header/full.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/segmented.md"),
                "SegmentedBasic",
                &[
                    "segmented/basic.rs",
                    "segmented/disabled.rs",
                    "segmented/block.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/tooltip.md"),
                "TooltipBasic",
                &["tooltip/basic.rs", "tooltip/more.rs"][..],
            ),
            (
                include_str!("../content/pages/pagination.md"),
                "PaginationBasic",
                &[
                    "pagination/basic.rs",
                    "pagination/background.rs",
                    "pagination/advanced.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/tabs.md"),
                "TabsBasic",
                &[
                    "tabs/basic.rs",
                    "tabs/stretch.rs",
                    "tabs/card.rs",
                    "tabs/border_card.rs",
                    "tabs/position.rs",
                    "tabs/editable.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/layout.md"),
                "LayoutDivider",
                &[
                    "layout/divider.rs",
                    "layout/space.rs",
                    "layout/grid.rs",
                    "layout/accessible.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/container.md"),
                "ContainerSpace",
                &[
                    "container/space.rs",
                    "container/divider.rs",
                    "container/layout.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/shell.md"),
                "ShellFullProduct",
                &[
                    "shell/full_product.rs",
                    "shell/content_first.rs",
                    "shell/minimal.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/splitter.md"),
                "SplitterBasic",
                &["splitter/basic.rs"][..],
            ),
            (
                include_str!("../content/pages/scrollbar.md"),
                "ScrollbarBasic",
                &[
                    "scrollbar/basic.rs",
                    "scrollbar/cards.rs",
                    "scrollbar/article.rs",
                    "scrollbar/compact.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/descriptions.md"),
                "DescriptionsBasic",
                &[
                    "descriptions/basic.rs",
                    "descriptions/border.rs",
                    "descriptions/vertical.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/table.md"),
                "TableSortable",
                &[
                    "table/sortable.rs",
                    "table/basic.rs",
                    "table/stripe_border.rs",
                    "table/fixed_header.rs",
                    "table/loading.rs",
                    "table/empty.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/color_picker.md"),
                "ColorPickerBasic",
                &[
                    "color_picker/basic.rs",
                    "color_picker/presets.rs",
                    "color_picker/compact.rs",
                    "color_picker/disabled.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/time_picker.md"),
                "TimePickerBasic",
                &[
                    "time_picker/basic.rs",
                    "time_picker/formatted.rs",
                    "time_picker/stepped.rs",
                    "time_picker/no_seconds.rs",
                    "time_picker/disabled.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/icon.md"),
                "IconLucide",
                &[
                    "icon/lucide.rs",
                    "icon/libraries.rs",
                    "icon/colors.rs",
                    "icon/sizes.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/image.md"),
                "ImageBasic",
                &[
                    "image/basic.rs",
                    "image/fit.rs",
                    "image/states.rs",
                    "image/preview.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/cascader.md"),
                "CascaderBasic",
                &[
                    "cascader/basic.rs",
                    "cascader/selected.rs",
                    "cascader/disabled.rs",
                    "cascader/filterable.rs",
                    "cascader/lazy.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/accordion.md"),
                "AccordionBasic",
                &[
                    "accordion/basic.rs",
                    "accordion/multiple.rs",
                    "accordion/states.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/collapse.md"),
                "CollapseBasic",
                &["collapse/basic.rs", "collapse/accordion.rs"][..],
            ),
            (
                include_str!("../content/pages/date_picker.md"),
                "DatePickerBasic",
                &[
                    "date_picker/basic.rs",
                    "date_picker/formatted.rs",
                    "date_picker/range.rs",
                    "date_picker/month.rs",
                    "date_picker/month_range.rs",
                    "date_picker/year.rs",
                    "date_picker/year_range.rs",
                    "date_picker/disabled.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/date_time_picker.md"),
                "DateTimePickerBasic",
                &[
                    "date_time_picker/basic.rs",
                    "date_time_picker/formatted.rs",
                    "date_time_picker/stepped.rs",
                    "date_time_picker/no_seconds.rs",
                    "date_time_picker/range.rs",
                    "date_time_picker/disabled.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/dialog.md"),
                "DialogBasic",
                &[
                    "dialog/basic.rs",
                    "dialog/manual_close.rs",
                    "dialog/custom_content.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/dock_layout.md"),
                "DockLayoutWorkbench",
                &["dock_layout/workbench.rs", "dock_layout/inspector.rs"][..],
            ),
            (
                include_str!("../content/pages/drawer.md"),
                "DrawerPlacements",
                &[
                    "drawer/placements.rs",
                    "drawer/sizes.rs",
                    "drawer/manual_close.rs",
                    "drawer/sheet_placements.rs",
                    "drawer/sheet_controlled.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/affix.md"),
                "AffixTop",
                &["affix/top.rs", "affix/bottom.rs", "affix/container.rs"][..],
            ),
            (
                include_str!("../content/pages/anchor.md"),
                "AnchorBasic",
                &["anchor/basic.rs", "anchor/nested.rs", "anchor/targets.rs"][..],
            ),
            (
                include_str!("../content/pages/backtop.md"),
                "BacktopBasic",
                &[
                    "backtop/basic.rs",
                    "backtop/custom.rs",
                    "backtop/container.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/form.md"),
                "FormBasic",
                &["form/basic.rs", "form/validation.rs", "form/inline.rs"][..],
            ),
            (
                include_str!("../content/pages/preview.md"),
                "PreviewImageTrigger",
                &[
                    "preview/image_trigger.rs",
                    "preview/custom_trigger.rs",
                    "preview/escape.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/popover.md"),
                "PopoverBasic",
                &[
                    "popover/basic.rs",
                    "popover/placements.rs",
                    "popover/close_strategy.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/popconfirm.md"),
                "PopconfirmBasic",
                &[
                    "popconfirm/basic.rs",
                    "popconfirm/placements.rs",
                    "popconfirm/custom_text.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/dropdown.md"),
                "DropdownBasic",
                &[
                    "dropdown/basic.rs",
                    "dropdown/placements.rs",
                    "dropdown/close_strategy.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/dropdown_button.md"),
                "DropdownButtonBasic",
                &[
                    "dropdown_button/basic.rs",
                    "dropdown_button/split.rs",
                    "dropdown_button/item_states.rs",
                    "dropdown_button/sizes.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/message_box.md"),
                "MessageBoxBasic",
                &["message_box/basic.rs", "message_box/manual_close.rs"][..],
            ),
            (
                include_str!("../content/pages/notification.md"),
                "NotificationTypes",
                &["notification/types.rs"][..],
            ),
            (
                include_str!("../content/pages/upload.md"),
                "UploadBasic",
                &[
                    "upload/basic.rs",
                    "upload/drag.rs",
                    "upload/picture_card.rs",
                    "upload/limits.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/transfer.md"),
                "TransferBasic",
                &[
                    "transfer/basic.rs",
                    "transfer/filterable.rs",
                    "transfer/disabled.rs",
                ][..],
            ),
            (
                include_str!("../content/pages/tree.md"),
                "TreeBasic",
                &["tree/basic.rs", "tree/checkable.rs"][..],
            ),
            (
                include_str!("../content/pages/navigation_menu.md"),
                "NavigationMenuHorizontal",
                &[
                    "navigation_menu/horizontal.rs",
                    "navigation_menu/vertical.rs",
                    "navigation_menu/collapsed.rs",
                ][..],
            ),
        ] {
            assert!(!page.contains("## 完整示例"));
            assert!(!page.contains("src=\"gallery/"));
            assert!(page.contains(&format!("::Demo{{component=\"{first_demo}\"}}::")));

            for snippet in snippets {
                let marker = format!("src=\"{snippet}\"");
                let marker_index = page.find(&marker).expect("snippet should be referenced");
                let preceding_effect = page[..marker_index]
                    .rfind("### 效果")
                    .expect("code should follow an effect section");
                let preceding_code = page[..marker_index]
                    .rfind("### 代码")
                    .expect("snippet should be under a code section");

                assert!(
                    preceding_effect < preceding_code,
                    "each code snippet must be paired after its effect"
                );
                assert!(load_code_snippet(snippet).is_some());
            }
        }
    }

    #[test]
    fn spinner_docs_live_and_snippets_keep_fixed_card_layout() {
        let renderer = include_str!("markdown.rs");
        let sizes = include_str!("../content/snippets/spinner/sizes.rs");
        let colors = include_str!("../content/snippets/spinner/colors.rs");
        let composition = include_str!("../content/snippets/spinner/composition.rs");

        for source in [renderer, sizes, colors, composition] {
            assert!(source.contains(".w(px(320.0))"));
            assert!(source.contains(".flex_1().min_w(px(0.0))"));
            assert!(source.contains(".flex_none()"));
        }

        assert!(renderer.contains("fn spinner_live_grid"));
        assert!(renderer.contains("fn spinner_live_text"));
        assert!(sizes.contains("fn spinner_snippet_grid"));
        assert!(colors.contains("fn spinner_snippet_grid"));
    }

    #[test]
    fn live_demo_renderer_maps_button_to_native_liora_component() {
        let source = include_str!("../content/snippets/live_demo/button.rs");

        assert!(source.contains("Button::new(\"Native Button\")"));
        assert!(source.contains("toast_success!"));
        assert!(source.contains(".on_click(|_, _, _|"));
    }
}

#[cfg(test)]
#[path = "frame_setting_tests.rs"]
mod frame_setting_tests;

#[cfg(test)]
#[path = "markdown_alert_tests.rs"]
mod alert_tests;

#[cfg(test)]
#[path = "markdown_anchor_tests.rs"]
mod anchor_tests;

#[cfg(test)]
#[path = "markdown_area_chart_tests.rs"]
mod area_chart_tests;

#[cfg(test)]
#[path = "markdown_autocomplete_tests.rs"]
mod autocomplete_tests;

#[cfg(test)]
#[path = "markdown_backtop_tests.rs"]
mod backtop_tests;
