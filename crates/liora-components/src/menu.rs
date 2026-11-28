//! Native Menu module.
//!
//! `Menu` is a platform-neutral app menu model that can be registered as
//! the official GPUI application menu via [`App::set_menus`] or rendered as a
//! Liora preview/custom-titlebar menu. Applications can use the same descriptor
//! for OS menus, custom titlebar menus, settings previews, and command-palette
//! bridges without coupling menu content to host applications.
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

use crate::dropdown::{menu_focus_with_identity, navigate_menu};
use crate::gpui_compat::element_id;
use crate::{Button, Popover, Text};
use gpui::{
    AnyElement, App, Entity, FocusHandle, IntoElement, Menu as GpuiPlatformMenu,
    MenuItem as GpuiPlatformMenuItem, MouseButton, OsAction, PathPromptOptions, RenderOnce, Role,
    SharedString, ViewElement as Component, Window, div, prelude::*, px,
};
use liora_core::{Config, LocalizedText};
use liora_icons::Icon;
use liora_icons_lucide::IconName;
use std::{path::PathBuf, sync::Arc};

type MenuSelectCallback = dyn Fn(MenuAction, &MenuItem, &mut Window, &mut App) + 'static;
type PathSelectCallback = dyn Fn(MenuAction, Option<Vec<PathBuf>>, &mut App) + 'static;

/// Static documentation for a built-in native menu action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuActionInfo {
    /// Stable action id used by command dispatchers.
    pub id: &'static str,
    /// Human-readable action name.
    pub name: &'static str,
    /// Short description of what the action represents.
    pub description: &'static str,
    /// Built-in effect performed by Liora when automatic effects are enabled.
    pub effect: &'static str,
    /// Whether Liora can perform the effect without application-specific state.
    pub handled_by_liora: bool,
}

/// Built-in menu actions that cover common desktop application commands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MenuAction {
    /// Opens a new application window. Applications usually map this to their own window factory.
    NewWindow,
    /// Opens a file or folder picker.
    Open,
    /// Opens a single-file picker.
    OpenFile,
    /// Opens a multiple-file picker.
    OpenFiles,
    /// Opens a single-folder picker.
    OpenFolder,
    /// Opens a multiple-folder picker.
    OpenFolders,
    /// Saves the active document.
    Save,
    /// Saves the active document through a save-as flow.
    SaveAs,
    /// Closes the active window or document.
    Close,
    /// Quits the current GPUI application.
    Quit,
    /// Opens the command palette.
    CommandPalette,
    /// Toggles a sidebar region.
    ToggleSidebar,
    /// Toggles a status bar region.
    ToggleStatusBar,
    /// Zooms in the active surface.
    ZoomIn,
    /// Zooms out the active surface.
    ZoomOut,
    /// Resets zoom for the active surface.
    ZoomReset,
    /// Opens an external URL through GPUI's platform integration.
    OpenUrl(SharedString),
    /// Copies text to the native clipboard.
    CopyText(SharedString),
    /// App-defined command id for custom dispatchers.
    Custom(SharedString),
}

impl MenuAction {
    /// Returns static metadata describing this action and its default effect.
    pub fn info(&self) -> MenuActionInfo {
        match self {
            Self::NewWindow => MenuActionInfo {
                id: "new-window",
                name: "NewWindow",
                description: "Request a new application window.",
                effect: "Dispatch only; application opens the window from on_select.",
                handled_by_liora: false,
            },
            Self::Open => MenuActionInfo {
                id: "open",
                name: "Open",
                description: "Open a system picker that accepts one file or folder.",
                effect: "Calls cx.prompt_for_paths(files=true, directories=true, multiple=false).",
                handled_by_liora: true,
            },
            Self::OpenFile => MenuActionInfo {
                id: "open-file",
                name: "OpenFile",
                description: "Open a system picker for one file.",
                effect: "Calls cx.prompt_for_paths(files=true, directories=false, multiple=false).",
                handled_by_liora: true,
            },
            Self::OpenFiles => MenuActionInfo {
                id: "open-files",
                name: "OpenFiles",
                description: "Open a system picker for multiple files.",
                effect: "Calls cx.prompt_for_paths(files=true, directories=false, multiple=true).",
                handled_by_liora: true,
            },
            Self::OpenFolder => MenuActionInfo {
                id: "open-folder",
                name: "OpenFolder",
                description: "Open a system picker for one folder.",
                effect: "Calls cx.prompt_for_paths(files=false, directories=true, multiple=false).",
                handled_by_liora: true,
            },
            Self::OpenFolders => MenuActionInfo {
                id: "open-folders",
                name: "OpenFolders",
                description: "Open a system picker for multiple folders.",
                effect: "Calls cx.prompt_for_paths(files=false, directories=true, multiple=true).",
                handled_by_liora: true,
            },
            Self::Save => MenuActionInfo {
                id: "save",
                name: "Save",
                description: "Request saving the active document.",
                effect: "Opens a Save As path dialog when no app-specific save handler is attached; application still writes content.",
                handled_by_liora: true,
            },
            Self::SaveAs => MenuActionInfo {
                id: "save-as",
                name: "SaveAs",
                description: "Request saving through a Save As flow.",
                effect: "Calls cx.prompt_for_new_path(current_dir, suggested_name). Application still writes content.",
                handled_by_liora: true,
            },
            Self::Close => MenuActionInfo {
                id: "close",
                name: "Close",
                description: "Request closing the active document or window.",
                effect: "Calls window.remove_window(); apps with close confirmation should disable automatic actions and handle on_select.",
                handled_by_liora: true,
            },
            Self::Quit => MenuActionInfo {
                id: "quit",
                name: "Quit",
                description: "Quit the current GPUI application.",
                effect: "Calls cx.quit() when automatic effects are enabled.",
                handled_by_liora: true,
            },
            Self::CommandPalette => MenuActionInfo {
                id: "command-palette",
                name: "CommandPalette",
                description: "Request opening the app command palette.",
                effect: "Dispatch only; application owns palette state.",
                handled_by_liora: false,
            },
            Self::ToggleSidebar => MenuActionInfo {
                id: "toggle-sidebar",
                name: "ToggleSidebar",
                description: "Request showing or hiding the sidebar.",
                effect: "Dispatch only; application owns shell layout state.",
                handled_by_liora: false,
            },
            Self::ToggleStatusBar => MenuActionInfo {
                id: "toggle-statusbar",
                name: "ToggleStatusBar",
                description: "Request showing or hiding the status bar.",
                effect: "Dispatch only; application owns shell layout state.",
                handled_by_liora: false,
            },
            Self::ZoomIn => MenuActionInfo {
                id: "zoom-in",
                name: "ZoomIn",
                description: "Request zooming in the active surface.",
                effect: "Increases the current window rem size for app-level UI zoom.",
                handled_by_liora: true,
            },
            Self::ZoomOut => MenuActionInfo {
                id: "zoom-out",
                name: "ZoomOut",
                description: "Request zooming out the active surface.",
                effect: "Decreases the current window rem size for app-level UI zoom.",
                handled_by_liora: true,
            },
            Self::ZoomReset => MenuActionInfo {
                id: "zoom-reset",
                name: "ZoomReset",
                description: "Request resetting active-surface zoom.",
                effect: "Resets the current window rem size to 16px.",
                handled_by_liora: true,
            },
            Self::OpenUrl(_) => MenuActionInfo {
                id: "open-url",
                name: "OpenUrl",
                description: "Open an external URL through the platform.",
                effect: "Calls cx.open_url(url) when automatic effects are enabled.",
                handled_by_liora: true,
            },
            Self::CopyText(_) => MenuActionInfo {
                id: "copy-text",
                name: "CopyText",
                description: "Copy text into the native clipboard.",
                effect: "Calls cx.write_to_clipboard(...) when automatic effects are enabled.",
                handled_by_liora: true,
            },
            Self::Custom(_) => MenuActionInfo {
                id: "custom",
                name: "Custom",
                description: "Application-defined command id.",
                effect: "Dispatch only; application handles it from on_select.",
                handled_by_liora: false,
            },
        }
    }

    /// Returns a representative catalog of built-in and custom action variants.
    pub fn catalog() -> Vec<Self> {
        vec![
            Self::NewWindow,
            Self::Open,
            Self::OpenFile,
            Self::OpenFiles,
            Self::OpenFolder,
            Self::OpenFolders,
            Self::Save,
            Self::SaveAs,
            Self::Close,
            Self::Quit,
            Self::CommandPalette,
            Self::ToggleSidebar,
            Self::ToggleStatusBar,
            Self::ZoomIn,
            Self::ZoomOut,
            Self::ZoomReset,
            Self::OpenUrl("https://github.com/yhyzgn/liora".into()),
            Self::CopyText("liora".into()),
            Self::Custom("check-updates".into()),
        ]
    }

    /// Applies the built-in side effect for actions that can be handled generically.
    pub fn perform(&self, window: &mut Window, cx: &mut App) {
        self.perform_with_path_callback(window, cx, None);
    }

    fn perform_with_path_callback(
        &self,
        window: &mut Window,
        cx: &mut App,
        on_paths_selected: Option<Arc<PathSelectCallback>>,
    ) {
        match self {
            Self::Open => prompt_for_existing_paths(
                self.clone(),
                path_prompt(true, true, false, "Open file or folder"),
                on_paths_selected,
                cx,
            ),
            Self::OpenFile => prompt_for_existing_paths(
                self.clone(),
                path_prompt(true, false, false, "Open file"),
                on_paths_selected,
                cx,
            ),
            Self::OpenFiles => prompt_for_existing_paths(
                self.clone(),
                path_prompt(true, false, true, "Open files"),
                on_paths_selected,
                cx,
            ),
            Self::OpenFolder => prompt_for_existing_paths(
                self.clone(),
                path_prompt(false, true, false, "Open folder"),
                on_paths_selected,
                cx,
            ),
            Self::OpenFolders => prompt_for_existing_paths(
                self.clone(),
                path_prompt(false, true, true, "Open folders"),
                on_paths_selected,
                cx,
            ),
            Self::Save | Self::SaveAs => {
                let directory = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
                prompt_for_new_path(
                    self.clone(),
                    directory,
                    Some("Untitled"),
                    on_paths_selected,
                    cx,
                );
            }
            Self::Close => window.remove_window(),
            Self::Quit => cx.quit(),
            Self::ZoomIn => {
                window.set_rem_size(window.rem_size() + px(1.0));
                window.refresh();
            }
            Self::ZoomOut => {
                window.set_rem_size((window.rem_size() - px(1.0)).max(px(8.0)));
                window.refresh();
            }
            Self::ZoomReset => {
                window.set_rem_size(px(16.0));
                window.refresh();
            }
            Self::OpenUrl(url) => cx.open_url(url),
            Self::CopyText(text) => {
                cx.write_to_clipboard(gpui::ClipboardItem::new_string(text.to_string()))
            }
            _ => {}
        }
    }
}

fn path_prompt(
    files: bool,
    directories: bool,
    multiple: bool,
    prompt: &'static str,
) -> PathPromptOptions {
    PathPromptOptions {
        files,
        directories,
        multiple,
        prompt: Some(prompt.into()),
    }
}

fn prompt_for_existing_paths(
    action: MenuAction,
    options: PathPromptOptions,
    callback: Option<Arc<PathSelectCallback>>,
    cx: &mut App,
) {
    let receiver = cx.prompt_for_paths(options);
    let Some(callback) = callback else {
        return;
    };
    let app = cx.to_async();
    cx.foreground_executor()
        .spawn(async move {
            let selected = receiver.await.ok().and_then(Result::ok).flatten();
            let _ = app.update(|cx| callback(action, selected, cx));
        })
        .detach();
}

fn prompt_for_new_path(
    action: MenuAction,
    directory: PathBuf,
    suggested_name: Option<&str>,
    callback: Option<Arc<PathSelectCallback>>,
    cx: &mut App,
) {
    let receiver = cx.prompt_for_new_path(&directory, suggested_name);
    let Some(callback) = callback else {
        return;
    };
    let app = cx.to_async();
    cx.foreground_executor()
        .spawn(async move {
            let selected = receiver
                .await
                .ok()
                .and_then(Result::ok)
                .flatten()
                .map(|path| vec![path]);
            let _ = app.update(|cx| callback(action, selected, cx));
        })
        .detach();
}

/// Platform-neutral native menu item description.
#[derive(Clone, PartialEq, Eq)]
pub struct MenuItem {
    /// Stable command id emitted by application menu dispatchers.
    pub id: SharedString,
    /// User-facing menu label.
    pub label: LocalizedText,
    /// Optional keyboard shortcut shown at the row end.
    pub shortcut: Option<SharedString>,
    /// Whether this item is visible but disabled.
    pub disabled: bool,
    /// Optional nested submenu items.
    pub children: Vec<MenuItem>,
    /// Whether this row is a separator.
    pub separator: bool,
    /// Optional built-in or custom command action.
    pub action: Option<MenuAction>,
    /// Optional official GPUI OS action bridge for platform-native edit commands.
    pub os_action: Option<OsAction>,
}

impl MenuItem {
    /// Creates a clickable menu command item.
    pub fn new(id: impl Into<SharedString>, label: impl Into<LocalizedText>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            shortcut: None,
            disabled: false,
            children: Vec::new(),
            separator: false,
            action: None,
            os_action: None,
        }
    }

    /// Creates a visual separator row.
    pub fn separator() -> Self {
        Self {
            id: "separator".into(),
            label: LocalizedText::literal(""),
            shortcut: None,
            disabled: true,
            children: Vec::new(),
            separator: true,
            action: None,
            os_action: None,
        }
    }

    /// Creates a menu item with a built-in action and conventional id.
    pub fn action(action: MenuAction, label: impl Into<LocalizedText>) -> Self {
        Self::new(action_id(&action), label).with_action(action)
    }

    /// Creates a built-in New Window item.
    pub fn new_window() -> Self {
        Self::action(MenuAction::NewWindow, "New Window").shortcut("Ctrl+Shift+N")
    }

    /// Creates a built-in Open item that accepts one file or folder.
    pub fn open() -> Self {
        Self::action(MenuAction::Open, "Open...").shortcut("Ctrl+O")
    }

    /// Creates a built-in Open File item.
    pub fn open_file() -> Self {
        Self::action(MenuAction::OpenFile, "Open File...").shortcut("Ctrl+O")
    }

    /// Creates a built-in Open Files item.
    pub fn open_files() -> Self {
        Self::action(MenuAction::OpenFiles, "Open Files...").shortcut("Ctrl+Shift+O")
    }

    /// Creates a built-in Open Folder item.
    pub fn open_folder() -> Self {
        Self::action(MenuAction::OpenFolder, "Open Folder...").shortcut("Ctrl+Alt+O")
    }

    /// Creates a built-in Open Folders item.
    pub fn open_folders() -> Self {
        Self::action(MenuAction::OpenFolders, "Open Folders...")
    }

    /// Creates a built-in Save item.
    pub fn save() -> Self {
        Self::action(MenuAction::Save, "Save").shortcut("Ctrl+S")
    }

    /// Creates a built-in Save As item.
    pub fn save_as() -> Self {
        Self::action(MenuAction::SaveAs, "Save As...").shortcut("Ctrl+Shift+S")
    }

    /// Creates a built-in Close item.
    pub fn close() -> Self {
        Self::action(MenuAction::Close, "Close").shortcut("Ctrl+W")
    }

    /// Creates a built-in Quit item.
    pub fn quit() -> Self {
        Self::action(MenuAction::Quit, "Quit").shortcut("Ctrl+Q")
    }

    /// Creates a built-in Command Palette item.
    pub fn command_palette() -> Self {
        Self::action(MenuAction::CommandPalette, "Command Palette").shortcut("Ctrl+K")
    }

    /// Creates a built-in Toggle Sidebar item.
    pub fn toggle_sidebar() -> Self {
        Self::action(MenuAction::ToggleSidebar, "Toggle Sidebar").shortcut("Ctrl+B")
    }

    /// Creates a built-in Toggle StatusBar item.
    pub fn toggle_statusbar() -> Self {
        Self::action(MenuAction::ToggleStatusBar, "Toggle StatusBar")
    }

    /// Creates a built-in Open URL item.
    pub fn open_url(label: impl Into<LocalizedText>, url: impl Into<SharedString>) -> Self {
        Self::action(MenuAction::OpenUrl(url.into()), label)
    }

    /// Creates a built-in Copy Text item.
    pub fn copy_text(label: impl Into<LocalizedText>, text: impl Into<SharedString>) -> Self {
        Self::action(MenuAction::CopyText(text.into()), label)
    }

    /// Creates an official GPUI Undo menu item bridged to [`OsAction::Undo`].
    pub fn undo() -> Self {
        Self::new("undo", "Undo")
            .shortcut("Ctrl+Z")
            .with_os_action(OsAction::Undo)
    }

    /// Creates an official GPUI Redo menu item bridged to [`OsAction::Redo`].
    pub fn redo() -> Self {
        Self::new("redo", "Redo")
            .shortcut("Ctrl+Shift+Z")
            .with_os_action(OsAction::Redo)
    }

    /// Creates an official GPUI Cut menu item bridged to [`OsAction::Cut`].
    pub fn cut() -> Self {
        Self::new("cut", "Cut")
            .shortcut("Ctrl+X")
            .with_os_action(OsAction::Cut)
    }

    /// Creates an official GPUI Copy menu item bridged to [`OsAction::Copy`].
    pub fn copy() -> Self {
        Self::new("copy", "Copy")
            .shortcut("Ctrl+C")
            .with_os_action(OsAction::Copy)
    }

    /// Creates an official GPUI Paste menu item bridged to [`OsAction::Paste`].
    pub fn paste() -> Self {
        Self::new("paste", "Paste")
            .shortcut("Ctrl+V")
            .with_os_action(OsAction::Paste)
    }

    /// Creates an official GPUI Select All menu item bridged to [`OsAction::SelectAll`].
    pub fn select_all() -> Self {
        Self::new("select-all", "Select All")
            .shortcut("Ctrl+A")
            .with_os_action(OsAction::SelectAll)
    }

    /// Sets the shortcut text shown for this command.
    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Assigns a built-in or custom action to this item.
    pub fn with_action(mut self, action: MenuAction) -> Self {
        self.action = Some(action);
        self
    }

    /// Assigns an official GPUI OS action bridge to this item.
    pub fn with_os_action(mut self, os_action: OsAction) -> Self {
        self.os_action = Some(os_action);
        self
    }

    /// Toggles disabled state.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Adds a child item for submenu descriptors.
    pub fn child(mut self, child: MenuItem) -> Self {
        self.children.push(child);
        self
    }

    /// Adds several child items for submenu descriptors.
    pub fn children(mut self, children: impl IntoIterator<Item = MenuItem>) -> Self {
        self.children.extend(children);
        self
    }

    /// Returns true when this item owns submenu children.
    pub fn has_children(&self) -> bool {
        !self.children.is_empty()
    }

    fn to_gpui_menu_item_with_mapper<F>(
        &self,
        cx: &impl liora_core::LocalesContext,
        mapper: &mut F,
    ) -> GpuiPlatformMenuItem
    where
        F: FnMut(&MenuItem) -> Box<dyn gpui::Action>,
    {
        if self.separator {
            return GpuiPlatformMenuItem::separator();
        }

        if self.has_children() {
            return GpuiPlatformMenuItem::submenu(
                GpuiPlatformMenu::new(self.label.resolve(cx))
                    .items(
                        self.children
                            .iter()
                            .map(|child| child.to_gpui_menu_item_with_mapper(cx, mapper))
                            .collect::<Vec<_>>(),
                    )
                    .disabled(self.disabled),
            );
        }

        GpuiPlatformMenuItem::Action {
            name: self.label.resolve(cx),
            action: mapper(self),
            os_action: self.os_action,
            checked: false,
            disabled: self.disabled,
        }
    }
}

/// Platform-neutral native menu description.
#[derive(Clone)]
pub struct Menu {
    /// Menu bar title, such as File/Edit/View.
    pub title: LocalizedText,
    /// Stable per-instance identifier for inline previews with duplicate titles.
    id: Option<SharedString>,
    /// Top-level menu rows.
    pub items: Vec<MenuItem>,
    preview_width: gpui::Pixels,
    on_select: Option<Arc<MenuSelectCallback>>,
    on_paths_selected: Option<Arc<PathSelectCallback>>,
    perform_builtin_actions: bool,
}

impl Menu {
    /// Creates an empty menu descriptor.
    pub fn new(title: impl Into<LocalizedText>) -> Self {
        Self {
            title: title.into(),
            id: None,
            items: Vec::new(),
            preview_width: px(280.0),
            on_select: None,
            on_paths_selected: None,
            perform_builtin_actions: true,
        }
    }

    /// Assigns a stable instance id when rendering multiple inline menus with the same title.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Adds one menu item.
    pub fn item(mut self, item: MenuItem) -> Self {
        self.items.push(item);
        self
    }

    /// Adds several menu items.
    pub fn items(mut self, items: impl IntoIterator<Item = MenuItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Sets the preview width used by custom titlebar previews.
    pub fn preview_width(mut self, width: impl Into<gpui::Pixels>) -> Self {
        self.preview_width = width.into().max(px(180.0));
        self
    }

    /// Configures whether built-in generic effects run before `on_select`.
    ///
    /// Keep this enabled for real application menus. Disable it for tests or command preview surfaces where actions such as Quit or
    /// OpenUrl should be demonstrated without side effects.
    pub fn perform_builtin_actions(mut self, perform: bool) -> Self {
        self.perform_builtin_actions = perform;
        self
    }

    /// Registers a callback for paths selected by Open/OpenFile/OpenFolder/SaveAs dialogs.
    pub fn on_paths_selected(
        mut self,
        callback: impl Fn(MenuAction, Option<Vec<PathBuf>>, &mut App) + 'static,
    ) -> Self {
        self.on_paths_selected = Some(Arc::new(callback));
        self
    }

    /// Registers a callback that receives built-in and custom actions.
    pub fn on_select(
        mut self,
        callback: impl Fn(MenuAction, &MenuItem, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Arc::new(callback));
        self
    }

    /// Returns total command rows including nested submenu commands, excluding separators.
    pub fn command_count(&self) -> usize {
        self.items.iter().map(count_commands).sum()
    }

    /// Converts this descriptor into GPUI's official application menu model.
    ///
    /// This follows the upstream GPUI `Menu` / `MenuItem` / `App::set_menus`
    /// API. Because GPUI menu execution is action based, the default conversion
    /// uses `gpui::NoAction` for command rows; use
    /// [`Menu::to_gpui_menu_with_action_mapper`] when a real application
    /// needs each row to invoke its own registered GPUI action.
    pub fn to_gpui_menu(&self, cx: &impl liora_core::LocalesContext) -> GpuiPlatformMenu {
        self.to_gpui_menu_with_action_mapper(cx, |_| Box::new(gpui::NoAction))
    }

    /// Converts this descriptor into GPUI's official application menu model and
    /// lets the application supply the GPUI action for each command row.
    pub fn to_gpui_menu_with_action_mapper<F>(
        &self,
        cx: &impl liora_core::LocalesContext,
        mut mapper: F,
    ) -> GpuiPlatformMenu
    where
        F: FnMut(&MenuItem) -> Box<dyn gpui::Action>,
    {
        GpuiPlatformMenu::new(self.title.resolve(cx)).items(
            self.items
                .iter()
                .map(|item| item.to_gpui_menu_item_with_mapper(cx, &mut mapper))
                .collect::<Vec<_>>(),
        )
    }

    /// Registers this descriptor as the official GPUI application menu bar.
    ///
    /// This is a convenience wrapper over `cx.set_menus([menu.to_gpui_menu()])`.
    /// It intentionally uses `gpui::NoAction` for command rows; applications
    /// that need executable native menu entries should call
    /// [`Menu::register_with_action_mapper`] instead.
    pub fn register(cx: &mut App, menus: impl IntoIterator<Item = Menu>) {
        let menus = menus
            .into_iter()
            .map(|menu| menu.to_gpui_menu(cx))
            .collect::<Vec<_>>();
        cx.set_menus(menus);
    }

    /// Registers descriptors as the official GPUI application menu bar while
    /// mapping each command row to an application-owned GPUI action.
    pub fn register_with_action_mapper<F>(
        cx: &mut App,
        menus: impl IntoIterator<Item = Menu>,
        mut mapper: F,
    ) where
        F: FnMut(&MenuItem) -> Box<dyn gpui::Action>,
    {
        cx.set_menus(
            menus
                .into_iter()
                .map(|menu| menu.to_gpui_menu_with_action_mapper(cx, &mut mapper)),
        );
    }
}

/// Compact in-window menu bar that renders top-level menu names in one row.
///
/// This is for custom titlebars and other in-window previews.
/// For the real OS/application menu bar, use [`Menu::register`]
/// or [`Menu::register_with_action_mapper`], which delegate to
/// GPUI's official `App::set_menus` API.
#[derive(Clone)]
pub struct MenuBar {
    menus: Vec<Menu>,
    perform_builtin_actions: bool,
    on_select: Option<Arc<MenuSelectCallback>>,
    on_paths_selected: Option<Arc<PathSelectCallback>>,
}

impl MenuBar {
    /// Creates a compact in-window menu bar from top-level menu descriptors.
    pub fn new(menus: impl IntoIterator<Item = Menu>) -> Self {
        Self {
            menus: menus.into_iter().collect(),
            perform_builtin_actions: false,
            on_select: None,
            on_paths_selected: None,
        }
    }

    /// Configures whether built-in generic effects run when preview rows are clicked.
    pub fn perform_builtin_actions(mut self, perform: bool) -> Self {
        self.perform_builtin_actions = perform;
        self
    }

    /// Registers a callback for paths selected by Open/OpenFile/OpenFolder/SaveAs dialogs.
    pub fn on_paths_selected(
        mut self,
        callback: impl Fn(MenuAction, Option<Vec<PathBuf>>, &mut App) + 'static,
    ) -> Self {
        self.on_paths_selected = Some(Arc::new(callback));
        self
    }

    /// Registers a callback that receives built-in and custom actions.
    /// Enabled leaf selections close their own popup before invoking this callback.
    pub fn on_select(
        mut self,
        callback: impl Fn(MenuAction, &MenuItem, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Arc::new(callback));
        self
    }
}

impl RenderOnce for MenuBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let on_select = self.on_select.clone();
        let on_paths_selected = self.on_paths_selected.clone();
        let perform_builtin_actions = self.perform_builtin_actions;

        div()
            .flex()
            .items_center()
            .gap_1()
            .px_1()
            .py_1()
            .rounded(px(theme.radius.md))
            .border_1()
            .border_color(theme.neutral.border)
            .bg(theme.neutral.card)
            .children(
                self.menus
                    .into_iter()
                    .enumerate()
                    .map(move |(index, mut menu)| {
                        let title = menu.title.clone();
                        let title_text = title.resolve(cx);
                        let trigger_id =
                            menu_bar_trigger_id(index, title.stable_seed(), window, cx);
                        let trigger = Button::new(title_text)
                            .id(trigger_id.clone())
                            .text()
                            .rounded(px(theme.radius.sm));
                        menu.on_select = on_select.clone();
                        menu.on_paths_selected = on_paths_selected.clone();
                        menu.perform_builtin_actions = perform_builtin_actions;
                        let model = window.use_keyed_state(
                            element_id(format!("{trigger_id}-items")),
                            cx,
                            |_, _| Menu::new(""),
                        );
                        model.update(cx, |current, _| *current = menu);
                        let popup_id = trigger_id.clone();
                        Popover::new(trigger)
                            .id(trigger_id)
                            .placement(liora_core::Placement::BottomStart)
                            .offset(px(4.0))
                            .flush_content()
                            .content(move |window, cx| {
                                render_menu_items(&popup_id, &model, true, window, cx)
                            })
                            .into_any_element()
                    }),
            )
    }
}

impl IntoElement for MenuBar {
    type Element = Component<Self>;

    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

fn menu_bar_trigger_id(
    index: usize,
    title: &str,
    window: &mut Window,
    cx: &mut App,
) -> SharedString {
    let mut slug = title
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() {
                ch.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>();
    while slug.contains("--") {
        slug = slug.replace("--", "-");
    }
    let slug = slug.trim_matches('-');
    let slug = if slug.is_empty() { "menu" } else { slug };

    liora_core::stable_unique_id(
        format!("menu-bar-trigger:{index}:{slug}"),
        "menu-bar-trigger",
        window,
        cx,
    )
}

impl RenderOnce for Menu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let command_count = self.command_count();
        let key = self.id.as_ref().map_or_else(
            || format!("menu:{}", self.title.stable_seed()),
            |id| format!("menu:{id}"),
        );
        let id = liora_core::stable_unique_id(key, "menu", window, cx);
        let title = self.title.clone();
        let width = self.preview_width;
        let model =
            window.use_keyed_state(element_id(format!("{id}-items")), cx, |_, _| Menu::new(""));
        model.update(cx, |current, _| *current = self);
        div()
            .w(width)
            .rounded(px(theme.radius.md))
            .border_1()
            .border_color(theme.neutral.border)
            .bg(theme.neutral.card)
            .overflow_hidden()
            .child(
                div()
                    .px_3()
                    .py_2()
                    .bg(theme.neutral.hover)
                    .border_b_1()
                    .border_color(theme.neutral.border)
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(Text::new(title).bold())
                    .child(Text::new(format!("{} commands", command_count)).xs()),
            )
            .child(render_menu_items(&id, &model, false, window, cx))
    }
}

impl IntoElement for Menu {
    type Element = Component<Self>;

    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

fn count_commands(item: &MenuItem) -> usize {
    if item.separator {
        0
    } else {
        1 + item.children.iter().map(count_commands).sum::<usize>()
    }
}

fn action_id(action: &MenuAction) -> SharedString {
    match action {
        MenuAction::NewWindow => "new-window".into(),
        MenuAction::Open => "open".into(),
        MenuAction::Save => "save".into(),
        MenuAction::OpenFile => "open-file".into(),
        MenuAction::OpenFiles => "open-files".into(),
        MenuAction::OpenFolder => "open-folder".into(),
        MenuAction::OpenFolders => "open-folders".into(),
        MenuAction::SaveAs => "save-as".into(),
        MenuAction::Close => "close".into(),
        MenuAction::Quit => "quit".into(),
        MenuAction::CommandPalette => "command-palette".into(),
        MenuAction::ToggleSidebar => "toggle-sidebar".into(),
        MenuAction::ToggleStatusBar => "toggle-statusbar".into(),
        MenuAction::ZoomIn => "zoom-in".into(),
        MenuAction::ZoomOut => "zoom-out".into(),
        MenuAction::ZoomReset => "zoom-reset".into(),
        MenuAction::OpenUrl(_) => "open-url".into(),
        MenuAction::CopyText(_) => "copy-text".into(),
        MenuAction::Custom(id) => id.clone(),
    }
}

fn collect_menu_rows<'a>(
    items: &'a [MenuItem],
    depth: usize,
    rows: &mut Vec<(usize, &'a MenuItem)>,
) {
    for item in items {
        rows.push((depth, item));
        collect_menu_rows(&item.children, depth + 1, rows);
    }
}

fn menu_item_at<'a>(items: &'a [MenuItem], index: &mut usize) -> Option<&'a MenuItem> {
    for item in items {
        if *index == 0 {
            return Some(item);
        }
        *index -= 1;
        if let Some(item) = menu_item_at(&item.children, index) {
            return Some(item);
        }
    }
    None
}

fn render_menu_items(
    id: &SharedString,
    model: &Entity<Menu>,
    popup: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let return_focus = popup
        .then(|| {
            window
                .use_keyed_state(
                    element_id(format!("{id}-return-focus")),
                    cx,
                    |window, cx| window.focused(cx).map(|handle| handle.downgrade()),
                )
                .read(cx)
                .clone()
        })
        .flatten();
    model.update(cx, |menu, cx| {
        let theme = cx.global::<Config>().theme.clone();
        let mut rows = Vec::new();
        collect_menu_rows(&menu.items, 0, &mut rows);
        let identity = |index: usize| rows[index].1.id.clone();
        let focus = menu_focus_with_identity(
            id,
            rows.len(),
            window,
            cx,
            |index, _| !rows[index].1.disabled && !rows[index].1.separator,
            Some(&identity),
        );
        let root = focus.read(cx).root.clone();
        let navigation = focus.clone();
        let navigation_id = id.clone();
        div()
            .id(element_id(format!("{id}-menu")))
            .role(Role::Menu)
            .track_focus(&root)
            .when(popup, |s| s.w(menu.preview_width).py_1())
            .when(!popup, |s| s.w_full())
            .on_key_down(move |event, window, cx| {
                // Inline previews keep ordinary host Tab traversal; only popups dismiss.
                if popup || event.keystroke.key != "tab" {
                    navigate_menu(&navigation_id, &navigation, event, window, cx);
                }
            })
            .children(rows.into_iter().enumerate().map(|(index, (depth, item))| {
                render_menu_item(
                    item,
                    depth,
                    index,
                    &theme,
                    model.clone(),
                    focus.read(cx).rows[index].clone().tab_stop(!popup),
                    id,
                    popup,
                    return_focus.clone(),
                    cx,
                )
            }))
            .into_any_element()
    })
}

fn render_menu_item(
    item: &MenuItem,
    depth: usize,
    index: usize,
    theme: &liora_theme::Theme,
    model: Entity<Menu>,
    focus: FocusHandle,
    id: &SharedString,
    popup: bool,
    return_focus: Option<gpui::WeakFocusHandle>,
    cx: &App,
) -> AnyElement {
    if item.separator {
        return div()
            .h(px(1.0))
            .mx_2()
            .my_1()
            .bg(theme.neutral.divider)
            .into_any_element();
    }

    let disabled = item.disabled;
    let has_children = item.has_children();
    let row_id = format!("{id}-item-{index}");
    let popup_id = popup.then(|| id.clone());
    let focus_color = theme.primary.base;
    div()
        .id(element_id(row_id.clone()))
        .debug_selector(move || row_id.clone())
        .role(Role::MenuItem)
        .aria_label(item.label.resolve(cx))
        .a11y_synthetic_children(move |builder| {
            if disabled {
                builder.parent_node().set_disabled();
            }
        })
        .w_full()
        .min_h(px(32.0))
        .px_3()
        .rounded(px(theme.radius.sm))
        .bg(gpui::transparent_black())
        .border_1()
        .border_color(gpui::transparent_black())
        .pl(px(12.0 + depth as f32 * 16.0))
        .flex()
        .items_center()
        .justify_between()
        .text_color(if disabled {
            theme.neutral.text_disabled
        } else {
            theme.neutral.text_1
        })
        .when(disabled, |s| {
            s.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        })
        .when(!disabled, |s| {
            s.track_focus(&focus)
                .cursor_pointer()
                .focus_visible(move |s| s.border_color(focus_color))
                .hover(|s| s.cursor_pointer().bg(theme.neutral.hover))
                .on_click(move |_, window, cx| {
                    let menu = model.read(cx);
                    let mut current_index = index;
                    let Some(item) = menu_item_at(&menu.items, &mut current_index)
                        .filter(|item| !item.disabled && !item.separator)
                        .cloned()
                    else {
                        return;
                    };
                    let callback = menu.on_select.clone();
                    let paths = menu.on_paths_selected.clone();
                    let perform = menu.perform_builtin_actions;
                    let action = item
                        .action
                        .clone()
                        .unwrap_or_else(|| MenuAction::Custom(item.id.clone()));
                    if !item.has_children() {
                        if let Some(id) = &popup_id {
                            liora_core::clear_popover(id, cx);
                            if let Some(target) =
                                return_focus.as_ref().and_then(|target| target.upgrade())
                            {
                                window.focus(&target, cx);
                            }
                        }
                    }
                    if perform {
                        action.perform_with_path_callback(window, cx, paths);
                    }
                    if let Some(callback) = callback {
                        callback(action, &item, window, cx);
                    }
                    cx.stop_propagation();
                })
        })
        .child(
            Text::new(item.label.clone())
                .sm()
                .selectable(false)
                .text_color(if disabled {
                    theme.neutral.text_disabled
                } else {
                    theme.neutral.text_1
                }),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .when_some(item.shortcut.clone(), |s, shortcut| {
                    s.child(
                        Text::new(shortcut)
                            .xs()
                            .selectable(false)
                            .text_color(theme.neutral.text_3),
                    )
                })
                .when(has_children, |s| {
                    s.child(
                        Icon::new(IconName::ChevronRight)
                            .size(px(13.0))
                            .color(theme.neutral.text_3),
                    )
                }),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_bar_focuses_its_trigger_for_escape_and_keyboard_activation() {
        use gpui::{Context, Focusable, Render, VisualTestContext, point};
        use std::{
            cell::{Cell, RefCell},
            rc::Rc,
        };

        struct FocusWindow {
            input: gpui::Entity<crate::Input>,
            bar: MenuBar,
        }
        impl Render for FocusWindow {
            fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                liora_core::render_active_popover_in_window(window, cx);
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .items_start()
                    .child(
                        div()
                            .w(px(200.0))
                            .debug_selector(|| "menu-focus-input".into())
                            .child(self.input.clone()),
                    )
                    .child(
                        div()
                            .flex()
                            .debug_selector(|| "menu-focus-bar".into())
                            .child(self.bar.clone()),
                    )
                    .child(crate::PortalLayer)
            }
        }
        fn press(window: &mut VisualTestContext, key: &str) {
            window.simulate_keystrokes(key);
            window.update(|window, cx| {
                let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap();
                window.dispatch_event(
                    gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                    cx,
                );
            });
        }

        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let input = app.new(|cx| crate::Input::new("icon", cx));
        let origin = Rc::new(RefCell::new(None::<SharedString>));
        let selected = Rc::new(Cell::new(0));
        let replacement = app.new(|_| gpui::EmptyView);
        let replacement_id = replacement.entity_id();
        let callback_origin = origin.clone();
        let callback_selected = selected.clone();
        let bar = MenuBar::new([Menu::new("File").item(MenuItem::new("leaf", "Leaf"))]).on_select(
            move |_, _, _, cx| {
                let id = callback_origin.borrow().as_ref().unwrap().clone();
                assert!(!liora_core::is_popover_active(&id, cx));
                liora_core::set_active_popover(id, replacement.clone().into(), cx);
                callback_selected.set(callback_selected.get() + 1);
            },
        );
        let view_input = input.clone();
        let handle = app.add_window(move |_, _| FocusWindow {
            input: view_input,
            bar,
        });
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.draw(cx).clear(cx));
        let input_bounds = window.debug_bounds("menu-focus-input").unwrap();
        window.simulate_click(input_bounds.center(), gpui::Modifiers::none());
        window.update(|window, cx| assert!(input.read(cx).focus_handle(cx).is_focused(window)));
        let bar = window.debug_bounds("menu-focus-bar").unwrap();
        window.simulate_click(bar.center(), gpui::Modifiers::none());
        window.update(|window, cx| {
            let entries = &cx.global::<liora_core::ActivePopover>().0;
            assert_eq!(entries.len(), 1);
            *origin.borrow_mut() = Some(entries[0].id.clone());
            window.draw(cx).clear(cx);
        });
        press(&mut window, "escape");
        window.update(|_, cx| {
            assert!(cx.global::<liora_core::ActivePopover>().0.is_empty());
            assert_eq!(input.read(cx).value().as_ref(), "icon");
        });
        for key in ["enter", "space"] {
            press(&mut window, key);
            window.update(|window, cx| {
                assert!(liora_core::is_popover_active(
                    origin.borrow().as_ref().unwrap(),
                    cx
                ));
                window.draw(cx).clear(cx);
            });
            press(&mut window, "escape");
            window.update(|_, cx| assert!(cx.global::<liora_core::ActivePopover>().0.is_empty()));
            assert_eq!(selected.get(), 0);
        }
        window.simulate_click(bar.center(), gpui::Modifiers::none());
        window.update(|window, cx| window.draw(cx).clear(cx));
        window.simulate_click(
            point(bar.center().x, bar.bottom() + px(24.0)),
            gpui::Modifiers::none(),
        );
        window.update(|_, cx| {
            let entries = &cx.global::<liora_core::ActivePopover>().0;
            assert_eq!(entries.len(), 1);
            assert_eq!(&entries[0].id, origin.borrow().as_ref().unwrap());
            assert_eq!(entries[0].view.entity_id(), replacement_id);
            assert_eq!(input.read(cx).value().as_ref(), "icon");
        });
        assert_eq!(selected.get(), 1);
        app.quit();
    }

    #[test]
    fn menu_bar_dismisses_only_its_leaf_before_reopening_callback() {
        use gpui::{Context, Render, VisualTestContext, point};
        use std::{
            cell::{Cell, RefCell},
            rc::Rc,
        };

        struct SelectionWindow {
            bar: MenuBar,
            preview: Menu,
        }
        impl Render for SelectionWindow {
            fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                liora_core::render_active_popover_in_window(window, cx);
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .items_start()
                    .child(
                        div()
                            .flex()
                            .debug_selector(|| "menu-test-bar".into())
                            .child(self.bar.clone()),
                    )
                    .child(
                        div()
                            .flex()
                            .debug_selector(|| "menu-test-preview".into())
                            .child(self.preview.clone()),
                    )
                    .child(crate::PortalLayer)
            }
        }

        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let selected = Rc::new(Cell::new(0));
        let origin = Rc::new(RefCell::new(None::<SharedString>));
        let replacement = app.new(|_| gpui::EmptyView);
        let unrelated = app.new(|_| gpui::EmptyView);
        let bar_selected = selected.clone();
        let callback_origin = origin.clone();
        let bar = MenuBar::new([Menu::new("File")
            .item(MenuItem::new("disabled", "Disabled").disabled(true))
            .item(MenuItem::new("parent", "Parent").child(MenuItem::new("leaf", "Leaf")))])
        .on_select(move |_, item, _, cx| {
            let id = callback_origin.borrow().as_ref().unwrap().clone();
            assert_eq!(liora_core::is_popover_active(&id, cx), item.has_children());
            if !item.has_children() {
                liora_core::set_active_popover(id, replacement.clone().into(), cx);
            }
            bar_selected.set(bar_selected.get() + 1);
        });
        let preview_selected = selected.clone();
        let preview = Menu::new("Preview")
            .perform_builtin_actions(false)
            .item(MenuItem::new("preview", "Preview leaf"))
            .on_select(move |_, _, _, _| preview_selected.set(preview_selected.get() + 1));
        let handle = app.add_window(move |_, _| SelectionWindow { bar, preview });
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.draw(cx).clear(cx));

        let preview = window.debug_bounds("menu-test-preview").unwrap();
        window.simulate_click(
            point(preview.center().x, preview.bottom() - px(16.0)),
            gpui::Modifiers::none(),
        );
        assert_eq!(selected.get(), 1);
        window.update(|window, cx| window.draw(cx).clear(cx));

        let bar = window.debug_bounds("menu-test-bar").unwrap();
        window.simulate_click(bar.center(), gpui::Modifiers::none());
        window.update(|window, cx| {
            let id = cx
                .global::<liora_core::ActivePopover>()
                .0
                .iter()
                .find(|entry| entry.id.as_ref() != "unrelated-menu-test")
                .expect("the real menu trigger opens its own popup")
                .id
                .clone();
            *origin.borrow_mut() = Some(id);
            liora_core::set_active_popover("unrelated-menu-test".into(), unrelated.into(), cx);
            assert!(liora_core::is_popover_active(
                &"unrelated-menu-test".into(),
                cx
            ));
            window.draw(cx).clear(cx);
        });
        for (row, expected_selections) in [(0, 1), (1, 2), (2, 3)] {
            window.simulate_click(
                point(bar.center().x, bar.bottom() + px(24.0 + row as f32 * 32.0)),
                gpui::Modifiers::none(),
            );
            assert_eq!(selected.get(), expected_selections);
            window.update(|window, cx| {
                assert!(liora_core::is_popover_active(
                    &"unrelated-menu-test".into(),
                    cx
                ));
                assert!(liora_core::is_popover_active(
                    origin.borrow().as_ref().unwrap(),
                    cx
                ));
                window.draw(cx).clear(cx);
            });
        }
        app.quit();
    }

    #[test]
    fn menu_tracks_items_and_submenus() {
        let menu = Menu::new("File")
            .item(MenuItem::open())
            .item(MenuItem::separator())
            .item(MenuItem::new("recent", "Open Recent").child(MenuItem::new("recent-1", "liora")));
        assert_eq!(menu.items.len(), 3);
        assert_eq!(menu.command_count(), 3);
        assert_eq!(
            menu.items[0].shortcut.as_ref().map(|s| s.as_ref()),
            Some("Ctrl+O")
        );
        assert_eq!(menu.items[0].action, Some(MenuAction::Open));
        assert!(MenuAction::Open.info().handled_by_liora);
        assert!(MenuAction::OpenFolder.info().handled_by_liora);
        assert!(MenuAction::SaveAs.info().handled_by_liora);
        let locales = liora_core::LocalesConfig::default();
        let gpui_menu = menu.to_gpui_menu(&locales);
        assert_eq!(gpui_menu.name.as_ref(), "File");
        assert_eq!(gpui_menu.items.len(), 3);
        let edit_menu = Menu::new("Edit")
            .item(MenuItem::undo())
            .item(MenuItem::copy())
            .item(MenuItem::paste())
            .to_gpui_menu(&locales);
        assert_eq!(edit_menu.name.as_ref(), "Edit");
        match &edit_menu.items[1] {
            GpuiPlatformMenuItem::Action { os_action, .. } => {
                assert!(*os_action == Some(OsAction::Copy))
            }
            _ => panic!("copy should convert to a GPUI action item"),
        }
        assert!(MenuAction::CopyText("liora".into()).info().handled_by_liora);
    }

    gpui::actions!(menu_keyboard_regression, [SaveDocument]);

    #[derive(Clone)]
    struct KeyboardWindow {
        popup: bool,
        before: gpui::FocusHandle,
        after: gpui::FocusHandle,
        selected: std::rc::Rc<std::cell::RefCell<Vec<SharedString>>>,
        saves: std::rc::Rc<std::cell::Cell<usize>>,
        replace: std::rc::Rc<std::cell::RefCell<Option<SharedString>>>,
        revision: usize,
        items: Option<Vec<MenuItem>>,
    }

    impl gpui::Render for KeyboardWindow {
        fn render(
            &mut self,
            window: &mut Window,
            cx: &mut gpui::Context<Self>,
        ) -> impl IntoElement {
            liora_core::render_active_popover_in_window(window, cx);
            let selected = self.selected.clone();
            let replace = self.replace.clone();
            let revision = self.revision;
            let callback = move |action, item: &MenuItem, window: &mut Window, cx: &mut App| {
                selected.borrow_mut().push(if revision == 0 {
                    item.id.clone()
                } else {
                    format!("{}:{revision}", item.id).into()
                });
                if action == MenuAction::Save {
                    window.dispatch_action(Box::new(SaveDocument), cx);
                }
                if let Some(id) = &*replace.borrow() {
                    assert!(cx.global::<liora_core::ActivePopover>().0.is_empty());
                    let replacement = cx.new(|_| gpui::EmptyView);
                    liora_core::set_active_popover(id.clone(), replacement.into(), cx);
                }
            };
            let mut menu = Menu::new("Keyboard commands")
                .perform_builtin_actions(false)
                .item(MenuItem::new("first", "First"))
                .item(MenuItem::new("disabled", "Disabled").disabled(true))
                .item(MenuItem::separator())
                .item(
                    MenuItem::new("parent", "Parent")
                        .child(MenuItem::new("nested-disabled", "Nested disabled").disabled(true))
                        .child(MenuItem::new("nested", "Nested")),
                )
                .item(MenuItem::save());
            if let Some(items) = &self.items {
                menu.items.clone_from(items);
            }
            let menu = if self.popup {
                MenuBar::new([menu]).on_select(callback).into_any_element()
            } else {
                menu.on_select(callback).into_any_element()
            };
            let saves = self.saves.clone();
            div()
                .size_full()
                .flex()
                .flex_col()
                .items_start()
                .on_key_down(|event, window, cx| {
                    if event.keystroke.key == "tab" && !event.keystroke.modifiers.control {
                        if event.keystroke.modifiers.shift {
                            window.focus_prev(cx);
                        } else {
                            window.focus_next(cx);
                        }
                        window.prevent_default();
                        cx.stop_propagation();
                    }
                })
                .child(div().id("before").track_focus(&self.before).size(px(12.)))
                .child(
                    div()
                        .on_action(move |_: &SaveDocument, _, _| saves.set(saves.get() + 1))
                        .child(menu),
                )
                .child(div().id("after").track_focus(&self.after).size(px(12.)))
                .child(crate::PortalLayer)
        }
    }

    fn keyboard_fixture(popup: bool) -> (gpui::TestAppContext, gpui::WindowHandle<KeyboardWindow>) {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let handle = app.open_window(gpui::size(px(480.), px(480.)), |_, cx| KeyboardWindow {
            popup,
            before: cx.focus_handle().tab_stop(true),
            after: cx.focus_handle().tab_stop(true),
            selected: Default::default(),
            saves: Default::default(),
            replace: Default::default(),
            revision: 0,
            items: None,
        });
        app.update_window(handle.into(), |view, window, cx| {
            let view = view.downcast::<KeyboardWindow>().unwrap().read(cx).clone();
            menu_draw(window, cx);
            window.focus(&view.before, cx);
            menu_press(window, cx, "tab");
            menu_draw(window, cx);
            if popup {
                menu_press(window, cx, "enter");
                menu_draw(window, cx);
                window.simulate_next_frame(cx);
                assert_eq!(
                    cx.global::<liora_core::ActivePopover>().0.len(),
                    1,
                    "precondition: open through the real MenuBar button"
                );
            }
        })
        .unwrap();
        (app, handle)
    }

    fn menu_draw(window: &mut Window, cx: &mut App) {
        window.simulate_next_frame(cx);
        window.draw(cx).clear(cx);
    }

    fn menu_key(window: &mut Window, cx: &mut App, key: &str, down: bool, held: bool) {
        let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap();
        window.dispatch_event(
            if down {
                gpui::PlatformInput::KeyDown(gpui::KeyDownEvent {
                    keystroke,
                    is_held: held,
                    prefer_character_input: false,
                })
            } else {
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke })
            },
            cx,
        );
    }

    fn menu_press(window: &mut Window, cx: &mut App, key: &str) {
        menu_key(window, cx, key, true, false);
        menu_key(window, cx, key, false, false);
    }

    #[test]
    fn menu_keyboard_rows_navigate_and_activate_exactly_once() {
        for popup in [true, false] {
            for activation in ["enter", "space"] {
                for (keys, expected) in [
                    (&[][..], "first"),
                    (&["down"][..], "parent"),
                    (&["down", "down"][..], "nested"),
                    (&["up"][..], "save"),
                    (&["end"][..], "save"),
                    (&["end", "home"][..], "first"),
                    (&["end", "down"][..], "first"),
                    (&["end", "up"][..], "nested"),
                ] {
                    let (mut app, handle) = keyboard_fixture(popup);
                    app.update_window(handle.into(), |view, window, cx| {
                        let view = view.downcast::<KeyboardWindow>().unwrap().read(cx).clone();
                        for key in keys {
                            menu_press(window, cx, key);
                            menu_draw(window, cx);
                        }
                        menu_key(window, cx, activation, true, false);
                        menu_draw(window, cx);
                        menu_key(window, cx, activation, true, true);
                        assert!(
                            view.selected.borrow().is_empty(),
                            "activate only on release"
                        );
                        menu_key(window, cx, activation, false, false);
                        assert_eq!(
                            &*view.selected.borrow(),
                            &[SharedString::from(expected)],
                            "popup={popup}, keys={keys:?}, activation={activation}"
                        );
                        assert_eq!(
                            cx.global::<liora_core::ActivePopover>().0.is_empty(),
                            !popup || expected != "parent"
                        );
                    })
                    .unwrap();
                    app.update_window(handle.into(), |view, _, cx| {
                        let view = view.downcast::<KeyboardWindow>().unwrap().read(cx).clone();
                        assert_eq!(
                            view.saves.get(),
                            usize::from(expected == "save"),
                            "Save must reach the application's GPUI action handler exactly once"
                        );
                    })
                    .unwrap();
                    app.quit();
                }
            }
        }
    }

    #[test]
    fn menu_keyboard_inline_keeps_ordinary_tab_entry_and_exit() {
        let (mut app, handle) = keyboard_fixture(false);
        app.update_window(handle.into(), |view, window, cx| {
            let view = view.downcast::<KeyboardWindow>().unwrap().read(cx).clone();
            assert!(!view.before.is_focused(window));
            assert!(!view.after.is_focused(window));
            menu_press(window, cx, "shift-tab");
            assert!(view.before.is_focused(window));
            menu_press(window, cx, "tab");
            for _ in 0..4 {
                menu_press(window, cx, "tab");
            }
            assert!(
                view.after.is_focused(window),
                "four enabled command stops, no separators/disabled"
            );
            menu_press(window, cx, "shift-tab");
            menu_press(window, cx, "enter");
            assert_eq!(&*view.selected.borrow(), &[SharedString::from("save")]);
        })
        .unwrap();
        app.quit();
    }

    #[test]
    fn menu_keyboard_popup_dismisses_without_activation_or_focus_theft() {
        for key in ["escape", "tab", "shift-tab"] {
            let (mut app, handle) = keyboard_fixture(true);
            app.update_window(handle.into(), |view, window, cx| {
                let view = view.downcast::<KeyboardWindow>().unwrap().read(cx).clone();
                menu_press(window, cx, key);
                assert!(cx.global::<liora_core::ActivePopover>().0.is_empty());
                assert!(view.selected.borrow().is_empty());
            })
            .unwrap();
            app.update_window(handle.into(), |view, window, cx| {
                let view = view.downcast::<KeyboardWindow>().unwrap().read(cx).clone();
                let landing = window
                    .focused(cx)
                    .expect("dismissal retains a live focus target");
                if key == "escape" {
                    assert!(!view.before.is_focused(window));
                    assert!(!view.after.is_focused(window));
                    menu_press(window, cx, "enter");
                    assert_eq!(
                        cx.global::<liora_core::ActivePopover>().0.len(),
                        1,
                        "Escape returns to the live MenuBar opener"
                    );
                } else {
                    let expected = if key == "tab" {
                        &view.before
                    } else {
                        &view.after
                    };
                    assert!(
                        expected.is_focused(window),
                        "{key} follows host traversal order"
                    );
                    menu_draw(window, cx);
                    assert_eq!(window.focused(cx), Some(landing.clone()));
                    menu_press(window, cx, "escape");
                    assert_eq!(window.focused(cx), Some(landing));
                }
            })
            .unwrap();
            app.quit();
        }
    }

    #[test]
    fn menu_keyboard_leaf_closes_before_same_id_replacement() {
        let (mut app, handle) = keyboard_fixture(true);
        handle
            .update(&mut app, |view, _, cx| {
                view.revision = 1;
                cx.notify();
            })
            .unwrap();
        app.update_window(handle.into(), |view, window, cx| {
            let view = view.downcast::<KeyboardWindow>().unwrap().read(cx).clone();
            let origin = cx.global::<liora_core::ActivePopover>().0[0].id.clone();
            let selected = view.selected.clone();
            *view.replace.borrow_mut() = Some(origin.clone());
            window.refresh();
            menu_draw(window, cx);
            menu_press(window, cx, "space");
            assert_eq!(&*selected.borrow(), &[SharedString::from("first:1")]);
            assert!(liora_core::is_popover_active(&origin, cx));
            assert!(
                cx.global::<liora_core::ActivePopover>().0[0]
                    .view
                    .clone()
                    .downcast::<gpui::EmptyView>()
                    .is_ok()
            );
        })
        .unwrap();
        app.quit();
    }

    #[test]
    fn menu_keyboard_empty_and_disabled_popups_keep_dismissal() {
        for items in [
            vec![],
            vec![
                MenuItem::new("disabled", "Disabled").disabled(true),
                MenuItem::separator(),
            ],
        ] {
            let (mut app, handle) = keyboard_fixture(true);
            app.update_window(handle.into(), |_, window, cx| {
                menu_press(window, cx, "escape")
            })
            .unwrap();
            handle
                .update(&mut app, |view, _, cx| {
                    view.items = Some(items);
                    cx.notify();
                })
                .unwrap();
            app.update_window(handle.into(), |view, window, cx| {
                let view = view.downcast::<KeyboardWindow>().unwrap().read(cx).clone();
                menu_draw(window, cx);
                menu_press(window, cx, "enter");
                menu_draw(window, cx);
                window.simulate_next_frame(cx);
                for key in ["up", "down", "home", "end", "enter", "space"] {
                    menu_press(window, cx, key);
                }
                assert!(view.selected.borrow().is_empty());
                assert_eq!(cx.global::<liora_core::ActivePopover>().0.len(), 1);
                menu_press(window, cx, "escape");
                assert!(cx.global::<liora_core::ActivePopover>().0.is_empty());
            })
            .unwrap();
            app.quit();
        }
    }
    #[test]
    fn menu_keyboard_popup_initial_focus_is_guarded_and_skips_unavailable_rows() {
        let (mut app, handle) = keyboard_fixture(true);
        app.update_window(handle.into(), |_, window, cx| {
            menu_press(window, cx, "escape")
        })
        .unwrap();
        handle
            .update(&mut app, |view, _, cx| {
                view.items = Some(vec![
                    MenuItem::new("disabled", "Disabled").disabled(true),
                    MenuItem::separator(),
                    MenuItem::new("available", "Available"),
                ]);
                cx.notify();
            })
            .unwrap();
        app.update_window(handle.into(), |view, window, cx| {
            let view = view.downcast::<KeyboardWindow>().unwrap().read(cx).clone();
            menu_draw(window, cx);
            menu_press(window, cx, "enter");
            window.draw(cx).clear(cx);
            menu_press(window, cx, "escape");
            window.focus(&view.after, cx);
            window.simulate_next_frame(cx);
            assert!(
                view.after.is_focused(window),
                "closed popup's deferred focus must not steal host focus"
            );
            assert!(cx.global::<liora_core::ActivePopover>().0.is_empty());
            window.focus(&view.before, cx);
            menu_press(window, cx, "tab");
            menu_press(window, cx, "enter");
            menu_draw(window, cx);
            window.simulate_next_frame(cx);
            menu_press(window, cx, "space");
            assert_eq!(&*view.selected.borrow(), &[SharedString::from("available")]);
            assert!(cx.global::<liora_core::ActivePopover>().0.is_empty());
        })
        .unwrap();
        app.quit();
    }

    #[test]
    fn menu_keyboard_replacing_or_removing_armed_commands_never_activates_successors() {
        for popup in [true, false] {
            for remove in [true, false] {
                let (mut app, handle) = keyboard_fixture(popup);
                app.update_window(handle.into(), |_, window, cx| {
                    menu_key(window, cx, "space", true, false);
                })
                .unwrap();
                handle
                    .update(&mut app, |view, _, cx| {
                        view.items = Some(if remove {
                            vec![
                                MenuItem::new("parent", "Parent")
                                    .child(MenuItem::new("nested", "Nested")),
                                MenuItem::save(),
                            ]
                        } else {
                            vec![
                                MenuItem::new("replacement", "Replacement"),
                                MenuItem::save(),
                            ]
                        });
                        cx.notify();
                    })
                    .unwrap();
                app.update_window(handle.into(), |view, window, cx| {
                    let view = view.downcast::<KeyboardWindow>().unwrap().read(cx).clone();
                    menu_draw(window, cx);
                    window.simulate_next_frame(cx);
                    menu_key(window, cx, "space", false, false);
                    assert!(
                        view.selected.borrow().is_empty(),
                        "replacement/removal must cancel the armed command"
                    );
                })
                .unwrap();
                app.quit();
            }
        }
    }

    #[test]
    fn menu_keyboard_inline_recovers_only_its_own_unavailable_focus() {
        for remove in [true, false] {
            let (mut app, handle) = keyboard_fixture(false);
            handle
                .update(&mut app, |view, _, cx| {
                    view.items = Some(if remove {
                        vec![MenuItem::new("next", "Next"), MenuItem::save()]
                    } else {
                        vec![
                            MenuItem::new("first", "First").disabled(true),
                            MenuItem::new("next", "Next"),
                            MenuItem::save(),
                        ]
                    });
                    cx.notify();
                })
                .unwrap();
            app.update_window(handle.into(), |view, window, cx| {
                let view = view.downcast::<KeyboardWindow>().unwrap().read(cx).clone();
                menu_draw(window, cx);
                window.simulate_next_frame(cx);
                menu_press(window, cx, "down");
                menu_press(window, cx, "space");
                assert_eq!(&*view.selected.borrow(), &[SharedString::from("save")]);
                menu_press(window, cx, "tab");
                assert!(view.after.is_focused(window));
                menu_draw(window, cx);
                assert!(
                    view.after.is_focused(window),
                    "inline redraw must not steal unrelated host focus"
                );
            })
            .unwrap();
            app.quit();
        }
    }

    #[test]
    fn menu_keyboard_explicit_ids_isolate_duplicate_titles() {
        use std::{cell::RefCell, rc::Rc};
        struct SameTitleMenus(Rc<RefCell<Vec<SharedString>>>, FocusHandle);
        impl gpui::Render for SameTitleMenus {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let first = self.0.clone();
                let second = self.0.clone();
                div()
                    .flex()
                    .flex_col()
                    .on_key_down(|event, window, cx| {
                        if event.keystroke.key == "tab" {
                            window.focus_next(cx);
                            window.prevent_default();
                            cx.stop_propagation();
                        }
                    })
                    .child(div().id("before").size(px(20.)).track_focus(&self.1))
                    .child(
                        Menu::new("Commands")
                            .id("first-commands")
                            .perform_builtin_actions(false)
                            .item(MenuItem::new("first", "First"))
                            .on_select(move |_, item, _, _| {
                                first.borrow_mut().push(item.id.clone())
                            }),
                    )
                    .child(
                        Menu::new("Commands")
                            .id("second-commands")
                            .perform_builtin_actions(false)
                            .item(MenuItem::new("second", "Second"))
                            .on_select(move |_, item, _, _| {
                                second.borrow_mut().push(item.id.clone())
                            }),
                    )
            }
        }
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let selected = Rc::new(RefCell::new(Vec::new()));
        let state = selected.clone();
        let handle =
            app.add_window(move |_, cx| SameTitleMenus(state, cx.focus_handle().tab_stop(true)));
        app.update_window(handle.into(), |view, window, cx| {
            menu_draw(window, cx);
            let before = view
                .downcast::<SameTitleMenus>()
                .unwrap()
                .read(cx)
                .1
                .clone();
            window.focus(&before, cx);
            menu_press(window, cx, "tab");
            menu_press(window, cx, "space");
            menu_press(window, cx, "tab");
            menu_press(window, cx, "enter");
            assert_eq!(
                &*selected.borrow(),
                &[SharedString::from("first"), SharedString::from("second")]
            );
        })
        .unwrap();
        app.quit();
    }
}
