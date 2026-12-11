#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

pub mod locales {
    include!(concat!(env!("OUT_DIR"), "/locales_keys.rs"));
}

mod embedded_icon_bundle {
    include!(concat!(env!("OUT_DIR"), "/embedded_icon_bundle.rs"));
}

mod markdown;
mod window_frame;
use window_frame::set_docs_frame_mode;

use gpui::{
    App, AppContext, AssetSource, FontWeight, Global, SharedString, Window, WindowOptions, px, size,
};
use liora_components::{
    Button, Checkbox, Dialog, Menu, MenuItem, Paragraph, Space, WindowFrameMode,
    apply_window_frame_mode, init_liora_with_options,
};
use liora_core::{
    FontConfig, FontLoadMode, FontLoadOptions, LinuxDesktopIdentity, LinuxDesktopPngIcon,
    LocalesLoadError, LocalesMap, Options, apply_locale, attach_system_theme_observer,
    ensure_linux_desktop_identity, linux_desktop_entry, linux_desktop_png_icon_path,
    load_app_fonts, startup_maximized_window_bounds, tr,
};
use liora_tray::{
    MouseButton, MouseButtonState, Tray, TrayCloseAction, TrayCommand, TrayConfig,
    TrayControlCenter, TrayIconEvent, icon_from_png_bytes, solid_icon,
};
use std::{
    borrow::Cow,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::Duration,
};

struct DocsTrayState {
    tray: Tray,
    window: Option<gpui::AnyWindowHandle>,
    window_visible: bool,
    resident_enabled: bool,
    tray_visible: bool,
    auto_show: bool,
    close_dialog_open: bool,
    frame_mode: WindowFrameMode,
}

impl Global for DocsTrayState {}

#[derive(Debug, Clone, Copy)]
struct DocsAssetSource;

impl AssetSource for DocsAssetSource {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        if let Some(request) = path.strip_prefix(liora_icons::ICON_SVG_ASSET_PREFIX) {
            let (resource, _) = request.split_once('?').unwrap_or((request, ""));
            if let Some(bytes) = embedded_icon_bundle::load(resource) {
                return Ok(Some(Cow::Borrowed(bytes)));
            }
        }
        liora_icons::IconAssetSource.load(path)
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        liora_icons::IconAssetSource.list(path)
    }
}

#[test]
fn docs_asset_source_loads_literal_dev_path_bytes() {
    let root = std::env::temp_dir().join(format!(
        "liora-docs-icon-{}-{}-a&b%20 #=",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&root).unwrap();
    let file = root.join("icon.svg");
    let expected = br#"<svg xmlns="http://www.w3.org/2000/svg" data-test="docs-dev-path"/>"#;
    std::fs::write(&file, expected).unwrap();
    let path = liora_icons::icon_svg_asset_path(
        "__docs_dev_path_test__",
        "unbundled.svg",
        Some(file.to_str().unwrap().to_owned()),
    );
    let result = DocsAssetSource.load(&path);
    std::fs::remove_dir_all(&root).unwrap();
    let bytes = result.unwrap().expect("development SVG should load");
    assert_eq!(bytes.as_ref(), &expected[..]);
}

fn embedded_docs_locales() -> LocalesMap {
    LocalesMap::builtin()
        .override_locale(
            "en-US",
            liora_core::parse_toml_translations(include_str!("../assets/locales/en-US.toml"))
                .expect("embedded Docs en-US locale must parse"),
        )
        .override_locale(
            "zh-CN",
            liora_core::parse_toml_translations(include_str!("../assets/locales/zh-CN.toml"))
                .expect("embedded Docs zh-CN locale must parse"),
        )
}

fn run_docs() {
    gpui_platform::application()
        .with_assets(DocsAssetSource)
        .run(|cx: &mut App| {
            install_docs_fonts(cx);
            init_liora_with_options(cx, docs_liora_options());
            register_docs_desktop_identity();
            register_docs_system_menus(cx);

            install_docs_tray(cx);
            if let Some(handle) = open_docs_window(cx) {
                if cx.has_global::<DocsTrayState>() {
                    cx.global_mut::<DocsTrayState>().window = Some(handle);
                }
            }
        });
}

const GITHUB_REPOSITORY_URL: &str = "https://github.com/yhyzgn/liora";

gpui::actions!(
    menu_zoom,
    [
        MenuZoomIn,
        MenuZoomOut,
        MenuZoomReset,
        MenuOpenGithub,
        MenuAbout,
        MenuQuit
    ]
);

struct MenuZoomHandlers;
impl Global for MenuZoomHandlers {}

fn perform_menu_zoom(action: liora_components::MenuAction, cx: &mut App) {
    if let Some(window) = cx.active_window() {
        cx.defer(move |cx| {
            if let Err(error) = window.update(cx, |_, window, cx| action.perform(window, cx)) {
                eprintln!("failed to zoom the active window: {error}");
            }
        });
    }
}

fn docs_input_edit_action(os_action: Option<gpui::OsAction>) -> Option<Box<dyn gpui::Action>> {
    match os_action {
        Some(gpui::OsAction::Cut) => Some(Box::new(liora_components::input::Cut)),
        Some(gpui::OsAction::Copy) => Some(Box::new(liora_components::input::Copy)),
        Some(gpui::OsAction::Paste) => Some(Box::new(liora_components::input::Paste)),
        Some(gpui::OsAction::SelectAll) => Some(Box::new(liora_components::input::SelectAll)),
        _ => None,
    }
}

fn docs_menu_descriptors(cx: &impl liora_core::LocalesContext) -> [Menu; 4] {
    [
        Menu::new(tr(cx, locales::menu::file)).item(MenuItem::quit()),
        Menu::new(tr(cx, locales::menu::edit))
            .item(MenuItem::cut())
            .item(MenuItem::copy())
            .item(MenuItem::paste())
            .item(MenuItem::separator())
            .item(MenuItem::select_all()),
        Menu::new(tr(cx, locales::menu::view))
            .item(MenuItem::action(
                liora_components::MenuAction::ZoomIn,
                tr(cx, locales::menu::zoom_in),
            ))
            .item(MenuItem::action(
                liora_components::MenuAction::ZoomOut,
                tr(cx, locales::menu::zoom_out),
            ))
            .item(MenuItem::action(
                liora_components::MenuAction::ZoomReset,
                tr(cx, locales::menu::reset_zoom),
            )),
        Menu::new(tr(cx, locales::menu::help))
            .item(MenuItem::open_url(
                tr(cx, locales::menu::github),
                GITHUB_REPOSITORY_URL,
            ))
            .item(MenuItem::new(
                "about-docs",
                tr(cx, locales::menu::about_docs),
            )),
    ]
}

/// Registers executable Docs host commands through GPUI's application menu API.
fn register_docs_system_menus(cx: &mut App) {
    if !cx.has_global::<MenuZoomHandlers>() {
        cx.on_action(|_: &MenuZoomIn, cx| {
            perform_menu_zoom(liora_components::MenuAction::ZoomIn, cx)
        });
        cx.on_action(|_: &MenuZoomOut, cx| {
            perform_menu_zoom(liora_components::MenuAction::ZoomOut, cx)
        });
        cx.on_action(|_: &MenuZoomReset, cx| {
            perform_menu_zoom(liora_components::MenuAction::ZoomReset, cx)
        });
        cx.on_action(|_: &MenuOpenGithub, cx| cx.open_url(GITHUB_REPOSITORY_URL));
        cx.on_action(|_: &MenuQuit, cx| cx.quit());
        cx.on_action(|_: &MenuAbout, cx| {
            if let Some(window) = cx.active_window() {
                cx.defer(move |cx| {
                    if let Err(error) = window.update(cx, |root, _, cx| {
                        if let Ok(docs) = root.downcast::<markdown::DocsShell>() {
                            docs.update(cx, |docs, cx| docs.show_about(cx));
                        }
                    }) {
                        eprintln!("failed to show Docs About: {error}");
                    }
                });
            }
        });
        cx.set_global(MenuZoomHandlers);
    }
    let menus = docs_menu_descriptors(cx);
    Menu::register_with_action_mapper(cx, menus, |item| {
        if let Some(edit) = docs_input_edit_action(item.os_action) {
            return edit;
        }
        match &item.action {
            Some(liora_components::MenuAction::Quit) => Box::new(MenuQuit),
            None if item.id.as_ref() == "about-docs" => Box::new(MenuAbout),
            Some(liora_components::MenuAction::ZoomIn) => Box::new(MenuZoomIn),
            Some(liora_components::MenuAction::ZoomOut) => Box::new(MenuZoomOut),
            Some(liora_components::MenuAction::ZoomReset) => Box::new(MenuZoomReset),
            Some(liora_components::MenuAction::OpenUrl(url))
                if url.as_ref() == GITHUB_REPOSITORY_URL =>
            {
                Box::new(MenuOpenGithub)
            }
            _ => Box::new(gpui::NoAction),
        }
    });
}

fn docs_help_fallback(cx: &impl liora_core::LocalesContext) -> liora_components::MenuBar {
    liora_components::MenuBar::new(docs_menu_descriptors(cx))
        .perform_builtin_actions(false)
        .on_select(|action, item, window, cx| {
            if let Some(edit) = docs_input_edit_action(item.os_action) {
                window.dispatch_action(edit, cx);
                return;
            }
            match &action {
                liora_components::MenuAction::Quit
                | liora_components::MenuAction::ZoomIn
                | liora_components::MenuAction::ZoomOut
                | liora_components::MenuAction::ZoomReset => action.perform(window, cx),
                liora_components::MenuAction::OpenUrl(url)
                    if url.as_ref() == GITHUB_REPOSITORY_URL =>
                {
                    window.dispatch_action(Box::new(MenuOpenGithub), cx)
                }
                liora_components::MenuAction::Custom(id) if id.as_ref() == "about-docs" => {
                    window.dispatch_action(Box::new(MenuAbout), cx)
                }
                _ => {}
            }
        })
}

fn apply_docs_locale(
    window: &mut Window,
    cx: &mut App,
    locale: &str,
) -> Result<(), LocalesLoadError> {
    apply_locale(window, cx, locale)?;
    window.set_window_title(tr(cx, locales::docs::window_title).as_ref());
    register_docs_system_menus(cx);
    Ok(())
}

// This app uses init_liora_with_options instead of init_liora(cx) because it sets app fonts.
fn docs_liora_options() -> Options {
    let resources = embedded_docs_locales();
    let options = Options::system()
        .with_locale("zh-CN")
        .with_fallback_locale("en-US")
        .with_locales_resources(resources)
        .with_fonts(
            FontConfig::system()
                .with_ui_families(["MiSans", "Segoe UI", "Arial"])
                .with_ui_weight(FontWeight::MEDIUM),
        );

    match options.clone().try_with_locales_dir(app_locales_dir()) {
        Ok(options) => options,
        Err(error) => {
            eprintln!("Liora Docs locales loading report: {error}");
            options
        }
    }
}

fn install_docs_fonts(cx: &mut App) {
    let options = FontLoadOptions::new(app_font_load_mode()).require_family("MiSans");

    let mut options = add_embedded_app_fonts(options);

    for dir in app_font_dirs("liora-docs") {
        options = options.external_dir(dir);
    }

    let report = load_app_fonts(cx, options);
    if !report.failures.is_empty() || !report.required_families_available() {
        eprintln!("Liora Docs font loading report: {report:?}");
    }
}

fn app_font_load_mode() -> FontLoadMode {
    if cfg!(feature = "embedded-fonts") {
        FontLoadMode::ExternalThenEmbedded
    } else {
        FontLoadMode::External
    }
}

#[cfg(feature = "embedded-fonts")]
fn add_embedded_app_fonts(options: FontLoadOptions) -> FontLoadOptions {
    options.embedded(
        "MiSans-Medium.ttf",
        std::borrow::Cow::Borrowed(
            include_bytes!("../assets/fonts/MiSans/MiSans-Medium.ttf").as_slice(),
        ),
    )
}

#[cfg(not(feature = "embedded-fonts"))]
fn add_embedded_app_fonts(options: FontLoadOptions) -> FontLoadOptions {
    options
}

fn app_font_dirs(binary: &str) -> Vec<std::path::PathBuf> {
    let mut dirs = Vec::new();
    dirs.push(std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/fonts"));

    if let Ok(exe) = std::env::current_exe() {
        if let Some(exe_dir) = exe.parent() {
            dirs.push(exe_dir.join("assets/fonts"));
            dirs.push(exe_dir.join("..").join("assets/fonts"));
            dirs.push(exe_dir.join("..").join("Resources").join("assets/fonts"));
        }
    }

    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    dirs.push(
        std::path::PathBuf::from("/usr/lib")
            .join(binary)
            .join("assets/fonts"),
    );

    dirs
}

fn app_locales_dir() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/locales")
}

fn open_docs_window(cx: &mut App) -> Option<gpui::AnyWindowHandle> {
    let frame_mode = docs_frame_mode(cx);
    match cx.open_window(docs_window_options(cx, frame_mode, None), |window, cx| {
        attach_system_theme_observer(window, cx);

        let view = markdown::render_docs_shell(
            frame_mode,
            set_docs_frame_mode,
            request_docs_window_close,
            cx,
        );
        window.on_window_should_close(cx, |window, cx| handle_docs_window_should_close(window, cx));
        view
    }) {
        Ok(handle) => {
            let any_handle: gpui::AnyWindowHandle = handle.into();
            let _ = any_handle.update(cx, |_, window, _| window.activate_window());
            Some(any_handle)
        }
        Err(error) => {
            eprintln!("failed to open Liora Docs window: {error:?}");
            None
        }
    }
}

fn docs_window_options(
    cx: &App,
    frame_mode: WindowFrameMode,
    current: Option<&Window>,
) -> WindowOptions {
    apply_window_frame_mode(
        WindowOptions {
            show: false,
            window_bounds: Some(current.map(Window::window_bounds).unwrap_or_else(|| {
                startup_maximized_window_bounds(cx, size(px(1680.0), px(1080.0)))
            })),
            titlebar: Some(gpui::TitlebarOptions {
                title: Some(tr(cx, locales::docs::window_title)),
                ..Default::default()
            }),
            app_id: Some("liora-docs".into()),
            display_id: current.and_then(|window| window.display(cx).map(|display| display.id())),
            ..Default::default()
        },
        frame_mode,
    )
}

fn register_docs_desktop_identity() {
    let desktop_icon = linux_desktop_png_icon_path("liora-docs", 512)
        .map(|path| path.to_string_lossy().into_owned())
        .unwrap_or_else(|| "liora-docs".to_string());

    let desktop_entry = std::env::current_exe()
        .map(|executable| {
            linux_desktop_entry(
                "Liora Docs",
                "Documentation",
                "Native GPUI documentation app for Liora.",
                &executable,
                &desktop_icon,
                "Development;Documentation;",
                "gpui;liora;docs;documentation;",
            )
        })
        .map(std::borrow::Cow::Owned)
        .unwrap_or_else(|_| {
            std::borrow::Cow::Borrowed(include_str!("../../../packaging/linux/liora-docs.desktop"))
        });

    if let Err(error) = ensure_linux_desktop_identity(LinuxDesktopIdentity {
        app_id: "liora-docs",
        desktop_entry,
        png_icons: &[
            LinuxDesktopPngIcon {
                size: 16,
                bytes: include_bytes!("../assets/app-icons/liora-docs-16.png"),
            },
            LinuxDesktopPngIcon {
                size: 24,
                bytes: include_bytes!("../assets/app-icons/liora-docs-24.png"),
            },
            LinuxDesktopPngIcon {
                size: 32,
                bytes: include_bytes!("../assets/app-icons/liora-docs-32.png"),
            },
            LinuxDesktopPngIcon {
                size: 48,
                bytes: include_bytes!("../assets/app-icons/liora-docs-48.png"),
            },
            LinuxDesktopPngIcon {
                size: 64,
                bytes: include_bytes!("../assets/app-icons/liora-docs-64.png"),
            },
            LinuxDesktopPngIcon {
                size: 128,
                bytes: include_bytes!("../assets/app-icons/liora-docs-128.png"),
            },
            LinuxDesktopPngIcon {
                size: 256,
                bytes: include_bytes!("../assets/app-icons/liora-docs-256.png"),
            },
            LinuxDesktopPngIcon {
                size: 512,
                bytes: include_bytes!("../assets/app-icons/liora-docs.png"),
            },
        ],
        svg_icon: include_bytes!("../assets/app-icons/liora-docs.svg"),
    }) {
        eprintln!("failed to register Liora Docs desktop identity: {error}");
    }
}

fn docs_tray_menu() -> Vec<liora_tray::TrayMenuItemSpec> {
    use liora_tray::{TrayCommand, TrayMenuItemSpec};

    vec![
        TrayMenuItemSpec::action("Show Window", TrayCommand::Show),
        TrayMenuItemSpec::action("Hide Window", TrayCommand::Hide),
        TrayMenuItemSpec::check(
            "Keep Running in Tray",
            TrayCommand::Custom("resident-enabled".into()),
            true,
        ),
        TrayMenuItemSpec::check(
            "Show on Tray Icon Click",
            TrayCommand::Custom("auto-show".into()),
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

fn install_docs_tray(cx: &mut App) {
    let (tx, rx) = mpsc::channel::<TrayCommand>();
    let menu_tx = tx.clone();
    liora_tray::MenuEvent::set_event_handler(Some(Arc::new(
        move |event: liora_tray::MenuEvent| {
            if let Some(command) = TrayCommand::from_id(event.id().as_ref()) {
                let _ = menu_tx.send(command);
            }
        },
    )));

    let tray_tx = tx.clone();
    TrayIconEvent::set_event_handler(Some(move |event| {
        if matches!(
            event,
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } | TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                ..
            }
        ) {
            let _ = tray_tx.send(TrayCommand::Custom("tray-icon-activated".into()));
        }
    }));

    let mut config = TrayConfig::new("liora-docs")
        .tooltip("Liora Docs")
        .menu(docs_tray_menu());
    if let Some(icon) = docs_tray_icon("default") {
        config = config.icon(icon);
    }

    match Tray::install(config) {
        Ok(tray) => {
            cx.set_global(DocsTrayState {
                tray,
                window: None,
                window_visible: true,
                resident_enabled: true,
                tray_visible: true,
                auto_show: true,
                close_dialog_open: false,
                frame_mode: WindowFrameMode::System,
            });
            cx.set_global(TrayControlCenter::new(tx.clone()));
        }
        Err(error) => {
            eprintln!("failed to install Liora Docs tray icon: {error}");
            return;
        }
    }

    cx.spawn(async move |cx: &mut gpui::AsyncApp| {
        loop {
            liora_tray::pump_platform_events();
            while let Ok(command) = rx.try_recv() {
                let _ = cx.update(|cx| handle_docs_tray_command(command, cx));
            }
            cx.background_executor()
                .timer(Duration::from_millis(100))
                .await;
        }
    })
    .detach();
}

fn docs_frame_mode(cx: &App) -> WindowFrameMode {
    cx.has_global::<DocsTrayState>()
        .then(|| cx.global::<DocsTrayState>().frame_mode)
        .unwrap_or_default()
}

fn request_docs_window_close(window: &mut Window, cx: &mut App) {
    if !cx.has_global::<DocsTrayState>() || !cx.has_global::<TrayControlCenter>() {
        window.remove_window();
        return;
    }

    match cx
        .global::<TrayControlCenter>()
        .state
        .remembered_close_action
    {
        TrayCloseAction::ExitProcess => cx.quit(),
        TrayCloseAction::HideToTray => hide_docs_window_in_place(window, cx),
        TrayCloseAction::Ask => {
            if !cx.global::<DocsTrayState>().close_dialog_open {
                cx.global_mut::<DocsTrayState>().close_dialog_open = true;
                show_docs_close_confirm(window, cx);
            }
        }
    }
}

fn handle_docs_tray_command(command: TrayCommand, cx: &mut App) {
    match command {
        TrayCommand::Show => show_docs_window(cx),
        TrayCommand::Hide => hide_docs_window(cx),
        TrayCommand::Toggle => toggle_docs_window(cx),
        TrayCommand::Quit => cx.quit(),
        TrayCommand::SetIcon(name) => {
            if cx.has_global::<DocsTrayState>() {
                let state = cx.global_mut::<DocsTrayState>();
                if let Some(icon) = docs_tray_icon(&name) {
                    if let Err(error) = state.tray.set_icon(icon) {
                        eprintln!("failed to update Liora Docs tray icon: {error}");
                    }
                }
                let _ = state.tray.set_tooltip(Some(match name.as_str() {
                    "syncing" => "Liora Docs · Syncing",
                    "error" => "Liora Docs · Error",
                    _ => "Liora Docs",
                }));
            }
            if cx.has_global::<TrayControlCenter>() {
                cx.global_mut::<TrayControlCenter>().set_active_icon(name);
            }
        }
        TrayCommand::Custom(name) if name == "tray-icon-activated" => {
            handle_docs_tray_icon_activation(cx);
        }
        TrayCommand::Custom(name) if name == "auto-show" => {
            if cx.has_global::<DocsTrayState>() {
                let auto_show = {
                    let state = cx.global_mut::<DocsTrayState>();
                    state.auto_show = !state.auto_show;
                    let _ = state
                        .tray
                        .set_check_state(&TrayCommand::Custom("auto-show".into()), state.auto_show);
                    state.auto_show
                };
                if cx.has_global::<TrayControlCenter>() {
                    cx.global_mut::<TrayControlCenter>()
                        .set_auto_show(auto_show);
                }
            }
        }
        TrayCommand::Custom(name) if name == "resident-enabled" => {
            if cx.has_global::<DocsTrayState>() {
                let resident_enabled = !cx.global::<DocsTrayState>().resident_enabled;
                if !update_docs_tray_visibility(cx, resident_enabled, Some(resident_enabled)) {
                    let resident_enabled = cx.global::<DocsTrayState>().resident_enabled;
                    let _ = cx.global_mut::<DocsTrayState>().tray.set_check_state(
                        &TrayCommand::Custom("resident-enabled".into()),
                        resident_enabled,
                    );
                    return;
                }
                let _ = cx.global_mut::<DocsTrayState>().tray.set_check_state(
                    &TrayCommand::Custom("resident-enabled".into()),
                    resident_enabled,
                );
                cx.set_quit_mode(if resident_enabled {
                    gpui::QuitMode::Explicit
                } else {
                    gpui::QuitMode::LastWindowClosed
                });
                // GPUI checks LastWindowClosed on removal, not on mode changes.
                if !resident_enabled && cx.windows().is_empty() {
                    cx.quit();
                }
            }
        }
        TrayCommand::Custom(name) if name == "tray-visible" => {
            let visible = cx
                .has_global::<DocsTrayState>()
                .then(|| !cx.global::<DocsTrayState>().tray_visible)
                .unwrap_or(true);
            set_docs_tray_visible(cx, visible);
        }
        TrayCommand::Custom(name) => {
            eprintln!("Liora Docs tray custom command: {name}");
        }
    }
}

fn tray_icon_activation_command(auto_show: bool) -> TrayCommand {
    if auto_show {
        TrayCommand::Show
    } else {
        TrayCommand::Toggle
    }
}

fn handle_docs_tray_icon_activation(cx: &mut App) {
    if cx.has_global::<DocsTrayState>() {
        let command = tray_icon_activation_command(cx.global::<DocsTrayState>().auto_show);
        handle_docs_tray_command(command, cx);
    }
}

fn show_docs_window(cx: &mut App) {
    if !cx.has_global::<DocsTrayState>() {
        return;
    }

    let existing = cx.global::<DocsTrayState>().window;
    if let Some(handle) = existing {
        if handle
            .update(cx, |_, window: &mut Window, _| window.activate_window())
            .is_ok()
        {
            cx.global_mut::<DocsTrayState>().window_visible = true;
            return;
        }
    }

    if let Some(handle) = open_docs_window(cx) {
        let state = cx.global_mut::<DocsTrayState>();
        state.window = Some(handle);
        state.window_visible = true;
    }
}

fn prepare_docs_hide_to_tray(cx: &mut App) -> bool {
    if !cx.has_global::<DocsTrayState>() {
        return true;
    }

    if cx.global::<DocsTrayState>().resident_enabled {
        if !set_docs_tray_visible(cx, true) {
            return false;
        }
        cx.set_quit_mode(gpui::QuitMode::Explicit);
    }

    let state = cx.global_mut::<DocsTrayState>();
    state.window_visible = false;
    state.window = None;
    true
}

fn hide_docs_window_in_place(window: &mut Window, cx: &mut App) {
    if prepare_docs_hide_to_tray(cx) {
        window.remove_window();
    }
}

fn hide_docs_window(cx: &mut App) {
    if !cx.has_global::<DocsTrayState>() {
        return;
    }

    let existing = cx.global::<DocsTrayState>().window;
    if let Some(handle) = existing {
        let _ = handle.update(cx, |_, window: &mut Window, cx| {
            hide_docs_window_in_place(window, cx)
        });
    } else {
        prepare_docs_hide_to_tray(cx);
    }
}

fn apply_tray_visibility<E>(
    tray_visible: &mut bool,
    resident_enabled: &mut bool,
    visible: bool,
    resident_enabled_after_success: Option<bool>,
    set_backend_visible: impl FnOnce(bool) -> Result<(), E>,
) -> Result<(), E> {
    set_backend_visible(visible)?;
    *tray_visible = visible;
    if let Some(resident_enabled_after_success) = resident_enabled_after_success {
        *resident_enabled = resident_enabled_after_success;
    } else if visible {
        *resident_enabled = true;
    }
    Ok(())
}

fn update_docs_tray_visibility(
    cx: &mut App,
    visible: bool,
    resident_enabled_after_success: Option<bool>,
) -> bool {
    if !cx.has_global::<DocsTrayState>() {
        return false;
    }

    let result = {
        let DocsTrayState {
            tray,
            tray_visible,
            resident_enabled,
            ..
        } = cx.global_mut::<DocsTrayState>();
        apply_tray_visibility(
            tray_visible,
            resident_enabled,
            visible,
            resident_enabled_after_success,
            |visible| tray.set_visible(visible),
        )
    };
    if let Err(error) = result {
        eprintln!("failed to update Liora Docs tray visibility: {error}");
        liora_components::toast_error!("Could not update tray visibility");
        return false;
    }

    if cx.has_global::<TrayControlCenter>() {
        let control = cx.global_mut::<TrayControlCenter>();
        if let Some(resident_enabled) = resident_enabled_after_success {
            control.set_resident_enabled(resident_enabled);
        }
        control.set_tray_visible(visible);
    }
    true
}

fn set_docs_tray_visible(cx: &mut App, visible: bool) -> bool {
    update_docs_tray_visibility(cx, visible, None)
}

fn toggle_docs_window(cx: &mut App) {
    let should_hide = cx
        .has_global::<DocsTrayState>()
        .then(|| cx.global::<DocsTrayState>().window_visible)
        .unwrap_or(false);

    if should_hide {
        hide_docs_window(cx);
    } else {
        show_docs_window(cx);
    }
}

fn handle_docs_window_should_close(window: &mut Window, cx: &mut App) -> bool {
    if !cx.has_global::<DocsTrayState>() || !cx.has_global::<TrayControlCenter>() {
        return true;
    }

    match cx
        .global::<TrayControlCenter>()
        .state
        .remembered_close_action
    {
        TrayCloseAction::ExitProcess => {
            cx.quit();
            false
        }
        TrayCloseAction::HideToTray => {
            hide_docs_window_in_place(window, cx);
            false
        }
        TrayCloseAction::Ask => {
            if !cx.global::<DocsTrayState>().close_dialog_open {
                cx.global_mut::<DocsTrayState>().close_dialog_open = true;
                show_docs_close_confirm(window, cx);
            }
            false
        }
    }
}

fn show_docs_close_confirm(window: &mut Window, cx: &mut App) {
    let remember = Arc::new(AtomicBool::new(false));
    let remember_for_checkbox = remember.clone();
    let checkbox = cx.new(move |cx| {
        Checkbox::new(false, cx)
            .label(locales::close_confirm::remember)
            .on_change({
                let remember = remember_for_checkbox.clone();
                move |checked, _, _| remember.store(checked, Ordering::Relaxed)
            })
    });

    Dialog::new()
        .id("docs-close-confirm")
        .title(tr(cx, locales::close_confirm::docs_title))
        .immediate()
        .close_on_click_outside(false)
        .close_on_escape(true)
        .on_close(|_, cx| reset_docs_close_confirm(cx))
        .content(move |_window, cx| {
            let remember_for_exit = remember.clone();
            let remember_for_hide = remember.clone();

            Space::new()
                .vertical()
                .gap_lg()
                .grow()
                .child(Paragraph::with_text(tr(
                    cx,
                    locales::close_confirm::docs_body,
                )))
                .child(checkbox.clone())
                .child(
                    Space::new()
                        .gap_md()
                        .wrap()
                        .child(Button::new(locales::close_confirm::hide_to_tray).on_click(
                            move |_, window, cx| {
                                if remember_for_hide.load(Ordering::Relaxed)
                                    && cx.has_global::<TrayControlCenter>()
                                {
                                    cx.global_mut::<TrayControlCenter>()
                                        .set_remembered_close_action(TrayCloseAction::HideToTray);
                                }
                                reset_docs_close_confirm(cx);
                                Dialog::close(cx);
                                hide_docs_window_in_place(window, cx);
                            },
                        ))
                        .child(
                            Button::new(locales::close_confirm::exit_process)
                                .danger()
                                .on_click(move |_, _, cx| {
                                    if remember_for_exit.load(Ordering::Relaxed)
                                        && cx.has_global::<TrayControlCenter>()
                                    {
                                        cx.global_mut::<TrayControlCenter>()
                                            .set_remembered_close_action(
                                                TrayCloseAction::ExitProcess,
                                            );
                                    }
                                    reset_docs_close_confirm(cx);
                                    Dialog::close(cx);
                                    cx.quit();
                                }),
                        ),
                )
        })
        .show_in_window(window, cx);
}

fn reset_docs_close_confirm(cx: &mut App) {
    if cx.has_global::<DocsTrayState>() {
        cx.global_mut::<DocsTrayState>().close_dialog_open = false;
    }
}

fn docs_tray_icon(name: &str) -> Option<liora_tray::TrayIconImage> {
    let bytes = match name {
        "syncing" => include_bytes!("../assets/tray-icons/syncing.png").as_slice(),
        "error" => include_bytes!("../assets/tray-icons/error.png").as_slice(),
        _ => include_bytes!("../assets/tray-icons/default.png").as_slice(),
    };
    match icon_from_png_bytes(bytes) {
        Ok(icon) => Some(icon),
        Err(error) => {
            eprintln!(
                "failed to load Liora Docs tray icon asset '{name}': {error}; using fallback icon"
            );
            match solid_icon([139, 92, 246, 255], 32) {
                Ok(icon) => Some(icon),
                Err(error) => {
                    eprintln!("failed to create fallback Liora Docs tray icon: {error}");
                    None
                }
            }
        }
    }
}

fn main() {
    run_docs();
}

#[cfg(test)]
mod shell_tests {
    use gpui::AppContext;

    fn press_menu_key(window: &mut gpui::VisualTestContext, key: &str) {
        window.update(|window, cx| {
            window.simulate_next_frame(cx);
            window.draw(cx).clear(cx);
        });
        window.simulate_keystrokes(key);
        window.update(|window, cx| {
            let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap();
            window.dispatch_event(
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                cx,
            );
        });
    }

    #[test]
    fn help_about_registered_action_renders_existing_docs_page() {
        use gpui::{OwnedMenuItem, TestAppContext, VisualTestContext, px};

        for locale in ["en-US", "zh-CN"] {
            let mut app = TestAppContext::single();
            let handle: gpui::AnyWindowHandle = app.update(|cx| {
                super::init_liora_with_options(cx, super::docs_liora_options());
                liora_core::set_locale(cx, locale).unwrap();
                super::register_docs_system_menus(cx);
                super::register_docs_system_menus(cx);
                let frame_mode = super::docs_frame_mode(cx);
                let mut options = super::docs_window_options(cx, frame_mode, None);
                // TestPlatform has no native maximize; retain the real root and viewport checks.
                options.window_bounds = Some(gpui::WindowBounds::Windowed(gpui::Bounds::new(
                    gpui::point(px(0.0), px(0.0)),
                    gpui::size(px(1680.0), px(1080.0)),
                )));
                cx.open_window(options, |_, cx| {
                    super::markdown::render_docs_shell(
                        frame_mode,
                        super::set_docs_frame_mode,
                        super::request_docs_window_close,
                        cx,
                    )
                })
                .unwrap()
                .into()
            });
            handle
                .update(&mut app, |_, window, _| window.activate_window())
                .unwrap();
            let mut window = VisualTestContext::from_window(handle, &mut app);
            window.update(|window, cx| window.draw(cx).clear(cx));
            assert!(window.debug_bounds("docs-about-scroll").is_none());
            let action = window.read(|cx| {
                let label = liora_core::tr(cx, super::locales::menu::about_docs);
                cx.get_menus()
                    .unwrap()
                    .into_iter()
                    .flat_map(|menu| menu.items)
                    .find_map(|item| match item {
                        OwnedMenuItem::Action { name, action, .. } if name == label => Some(action),
                        _ => None,
                    })
                    .expect("registered Docs About action")
            });
            app.update(|cx| cx.dispatch_action(action.as_ref()));
            window.run_until_parked();
            window.update(|window, cx| window.draw(cx).clear(cx));
            let bounds = window
                .debug_bounds("docs-about-scroll")
                .expect("rendered Docs About page");
            window.update(|window, _| {
                let viewport = window.viewport_size();
                assert!(bounds.size.width > px(0.0) && bounds.size.height > px(0.0));
                assert!(bounds.left() >= px(0.0) && bounds.top() >= px(0.0));
                assert!(bounds.right() <= viewport.width && bounds.bottom() <= viewport.height);
            });
            app.quit();
        }
    }

    #[test]
    fn help_github_registered_action_opens_canonical_url() -> Result<(), Box<dyn std::error::Error>>
    {
        use gpui::{OwnedMenuItem, TestAppContext};

        let app = TestAppContext::single();
        app.update(|cx| super::init_liora_with_options(cx, super::docs_liora_options()));
        for (locale, label) in [
            ("en-US", "Liora on GitHub"),
            ("zh-CN", "在 GitHub 查看 Liora"),
        ] {
            app.update(|cx| -> Result<(), Box<dyn std::error::Error>> {
                liora_core::set_locale(cx, locale)?;
                super::register_docs_system_menus(cx);
                super::register_docs_system_menus(cx);
                Ok(())
            })?;
            let action = app
                .read(|cx| {
                    cx.get_menus()
                        .into_iter()
                        .flatten()
                        .flat_map(|menu| menu.items)
                        .find_map(|item| match item {
                            OwnedMenuItem::Action { name, action, .. } if name == label => {
                                Some(action)
                            }
                            _ => None,
                        })
                })
                .ok_or_else(|| std::io::Error::other("missing registered GitHub Help action"))?;
            assert!(!action.as_any().is::<gpui::NoAction>());
            app.update(|cx| cx.dispatch_action(action.as_ref()));
            assert_eq!(
                app.opened_url().as_deref(),
                Some("https://github.com/yhyzgn/liora")
            );
        }
        app.quit();
        Ok(())
    }

    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    #[test]
    fn help_github_fallback_click_dispatches_registered_action()
    -> Result<(), Box<dyn std::error::Error>> {
        use gpui::{
            Context, IntoElement, Render, TestAppContext, VisualTestContext, Window, div, point,
            prelude::*,
        };

        struct HelpWindow;
        impl Render for HelpWindow {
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
                            .debug_selector(|| "docs-help-bar".into())
                            .child(super::docs_help_fallback(cx)),
                    )
                    .child(liora_components::PortalLayer)
            }
        }

        let mut app = TestAppContext::single();
        app.update(|cx| super::init_liora_with_options(cx, super::docs_liora_options()));
        let handle = app.add_window(|_, _| HelpWindow);
        let mut window = VisualTestContext::from_window(handle.into(), &mut app);
        for locale in ["en-US", "zh-CN"] {
            window.update(|window, cx| {
                liora_core::set_locale(cx, locale).unwrap();
                super::register_docs_system_menus(cx);
                super::register_docs_system_menus(cx);
                window.activate_window();
                window.draw(cx).clear(cx);
            });
            let bar = window
                .debug_bounds("docs-help-bar")
                .ok_or_else(|| std::io::Error::other("missing Docs Help bar"))?;
            for _ in 0..2 {
                window.simulate_click(
                    point(bar.left() + bar.size.width * 0.875, bar.center().y),
                    gpui::Modifiers::none(),
                );
                window.update(|window, cx| {
                    assert_eq!(cx.global::<liora_core::ActivePopover>().0.len(), 1);
                    window.draw(cx).clear(cx);
                });
                press_menu_key(&mut window, "home");
                press_menu_key(&mut window, "enter");
                window.run_until_parked();
                assert_eq!(
                    window.opened_url().as_deref(),
                    Some("https://github.com/yhyzgn/liora")
                );
                window
                    .update(|_, cx| assert!(cx.global::<liora_core::ActivePopover>().0.is_empty()));
            }
        }
        app.quit();
        Ok(())
    }

    #[gpui::test]
    fn system_and_fallback_menu_zoom_and_edit_preserve_focused_input(
        cx: &mut gpui::TestAppContext,
    ) {
        use gpui::{
            Context, EmptyView, Focusable, IntoElement, OwnedMenuItem, Render, VisualTestContext,
            Window, div, point, prelude::*, px, rems,
        };

        struct ZoomWindow {
            input: gpui::Entity<liora_components::Input>,
        }
        impl Render for ZoomWindow {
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
                            .debug_selector(|| "docs-test-menu-bar".into())
                            .child(super::docs_help_fallback(cx)),
                    )
                    .child(
                        div()
                            .debug_selector(|| "zoom-rem-probe".into())
                            .w(rems(2.0))
                            .h(px(1.0)),
                    )
                    .child(self.input.clone())
                    .child(liora_components::PortalLayer)
            }
        }

        cx.update(|cx| super::init_liora_with_options(cx, super::docs_liora_options()));
        let other = cx.add_window(|_, _| EmptyView);
        other
            .update(cx, |_, window, _| window.set_rem_size(px(23.0)))
            .unwrap();
        let target = cx.add_window(|_, cx| ZoomWindow {
            input: cx.new(|cx| liora_components::Input::new("zoom query α", cx)),
        });
        let input = target.update(cx, |view, _, _| view.input.clone()).unwrap();
        let mut target_window = VisualTestContext::from_window(target.into(), cx);
        target_window.update(|window, cx| {
            window.set_rem_size(px(16.0));
            window.activate_window();
            window.focus(&input.read(cx).focus_handle(cx), cx);
            window.draw(cx).clear(cx);
        });

        for registered in [true, false] {
            for (locale, labels) in [
                ("en-US", ["Zoom In", "Zoom Out", "Reset Zoom"]),
                ("zh-CN", ["放大", "缩小", "重置缩放"]),
            ] {
                cx.update(|cx| {
                    liora_core::set_locale(cx, locale).unwrap();
                    // Locale refresh replaces descriptors, not action listeners.
                    super::register_docs_system_menus(cx);
                    super::register_docs_system_menus(cx);
                });
                for (label, before, expected) in [
                    (labels[0], 16.0, 17.0),
                    (labels[1], 17.0, 16.0),
                    (labels[2], 21.0, 16.0),
                    (labels[1], 8.0, 8.0),
                ] {
                    target_window.update(|window, cx| {
                        window.set_rem_size(px(before));
                        window.draw(cx).clear(cx);
                    });
                    assert_eq!(
                        target_window
                            .debug_bounds("zoom-rem-probe")
                            .unwrap()
                            .size
                            .width,
                        px(before * 2.0)
                    );
                    if registered {
                        let action = cx.read(|cx| {
                            cx.get_menus()
                                .unwrap()
                                .into_iter()
                                .flat_map(|menu| menu.items)
                                .find_map(|item| match item {
                                    OwnedMenuItem::Action { name, action, .. } if name == label => {
                                        Some(action)
                                    }
                                    _ => None,
                                })
                                .expect("registered zoom command")
                        });
                        cx.update(|cx| cx.dispatch_action(action.as_ref()));
                    } else {
                        let bar = target_window.debug_bounds("docs-test-menu-bar").unwrap();
                        target_window.simulate_click(
                            point(bar.left() + bar.size.width * 0.625, bar.center().y),
                            gpui::Modifiers::none(),
                        );
                        target_window.update(|window, cx| {
                            assert_eq!(cx.global::<liora_core::ActivePopover>().0.len(), 1);
                            window.draw(cx).clear(cx);
                        });
                        press_menu_key(&mut target_window, "home");
                        let row = labels
                            .iter()
                            .position(|candidate| *candidate == label)
                            .unwrap();
                        for _ in 0..row {
                            press_menu_key(&mut target_window, "down");
                        }
                        press_menu_key(&mut target_window, "enter");
                    }
                    cx.run_until_parked();
                    // The test effect-cycle redraws only dirty windows; no refresh/draw/input follows the action.
                    assert_eq!(
                        target_window
                            .debug_bounds("zoom-rem-probe")
                            .unwrap()
                            .size
                            .width,
                        px(expected * 2.0)
                    );
                    target_window.update(|window, cx| {
                        assert_eq!(window.rem_size(), px(expected), "{locale}: {label}");
                        assert_eq!(input.read(cx).value().as_ref(), "zoom query α");
                        assert!(input.read(cx).focus_handle(cx).is_focused(window));
                    });
                    other
                        .update(cx, |_, window, _| assert_eq!(window.rem_size(), px(23.0)))
                        .unwrap();
                }
            }
        }

        target_window.update(|window, cx| {
            liora_core::set_locale(cx, "en-US").unwrap();
            super::register_docs_system_menus(cx);
            window.draw(cx).clear(cx);
        });
        for registered in [true, false] {
            target_window.update(|_, cx| {
                cx.write_to_clipboard(gpui::ClipboardItem::new_string("unchanged".into()))
            });
            for (row, os_action, expected_value, expected_clipboard) in [
                (3, gpui::OsAction::SelectAll, "zoom query α", "unchanged"),
                (1, gpui::OsAction::Copy, "zoom query α", "zoom query α"),
                (0, gpui::OsAction::Cut, "", "zoom query α"),
                (2, gpui::OsAction::Paste, "zoom query α", "zoom query α"),
            ] {
                target_window.update(|window, cx| {
                    window.focus(&input.read(cx).focus_handle(cx), cx);
                    window.draw(cx).clear(cx);
                });
                if registered {
                    let action = target_window.read(|cx| {
                        cx.get_menus()
                            .unwrap()
                            .into_iter()
                            .flat_map(|menu| menu.items)
                            .find_map(|item| match item {
                                OwnedMenuItem::Action {
                                    action,
                                    os_action: Some(actual),
                                    ..
                                } if actual == os_action => Some(action),
                                _ => None,
                            })
                            .expect("registered Docs edit action")
                    });
                    cx.update(|cx| cx.dispatch_action(action.as_ref()));
                } else {
                    let bar = target_window.debug_bounds("docs-test-menu-bar").unwrap();
                    target_window.simulate_click(
                        point(bar.left() + bar.size.width * 0.375, bar.center().y),
                        gpui::Modifiers::none(),
                    );
                    target_window.update(|window, cx| {
                        assert_eq!(cx.global::<liora_core::ActivePopover>().0.len(), 1);
                        window.draw(cx).clear(cx);
                    });
                    press_menu_key(&mut target_window, "home");
                    for _ in 0..row {
                        press_menu_key(&mut target_window, "down");
                    }
                    press_menu_key(&mut target_window, "enter");
                }
                target_window.run_until_parked();
                target_window.update(|window, cx| {
                    assert_eq!(input.read(cx).value().as_ref(), expected_value);
                    assert!(input.read(cx).focus_handle(cx).is_focused(window));
                    if matches!(os_action, gpui::OsAction::SelectAll | gpui::OsAction::Copy) {
                        assert_eq!(
                            input.read(cx).selected_range(),
                            0..expected_value.len(),
                            "registered={registered} row={row}"
                        );
                    }
                    assert!(cx.global::<liora_core::ActivePopover>().0.is_empty());
                    assert_eq!(
                        cx.read_from_clipboard()
                            .and_then(|item| item.text())
                            .as_deref(),
                        Some(expected_clipboard)
                    );
                });
            }
        }
    }

    #[test]
    fn docs_shell_registers_wayland_desktop_identity() {
        let source = include_str!("main.rs");

        assert!(source.contains("register_docs_desktop_identity();"));
        assert!(source.contains("gpui_platform::application()"));
        assert!(source.contains("with_assets(DocsAssetSource)"));
        assert!(source.contains("mod embedded_icon_bundle"));
        assert!(source.contains("embedded_icon_bundle::load(resource)"));
        assert!(source.contains("embedded_docs_locales()"));
        assert!(source.contains("with_locales_resources(resources)"));
        assert!(source.contains("include_str!(\"../assets/locales/en-US.toml\")"));
        assert!(source.contains("include_str!(\"../assets/locales/zh-CN.toml\")"));
        assert!(source.contains(r#"app_id: Some("liora-docs".into())"#));
        assert!(source.contains(r#"app_id: "liora-docs""#));
        assert!(source.contains("packaging/linux/liora-docs.desktop"));
        assert!(source.contains("LinuxDesktopPngIcon"));
        assert!(source.contains("../assets/app-icons/liora-docs-16.png"));
        assert!(source.contains("../assets/app-icons/liora-docs-48.png"));
        assert!(source.contains("../assets/app-icons/liora-docs-128.png"));
        assert!(source.contains("../assets/app-icons/liora-docs.png"));
        assert!(source.contains("../assets/app-icons/liora-docs.svg"));
    }

    #[test]
    fn docs_system_menus_register_localized_labels() {
        use super::{embedded_docs_locales, register_docs_system_menus};
        use gpui::{OwnedMenuItem, TestAppContext};
        use liora_core::{LocalesConfig, set_locale, set_locales_config};

        let app = TestAppContext::single();
        app.update(|cx| {
            liora_core::init_liora(cx, liora_theme::Theme::light());
            set_locales_config(
                cx,
                LocalesConfig::default().with_resources(embedded_docs_locales()),
            );

            for (locale, titles, view_labels, help_labels) in [
                (
                    "zh-CN",
                    ["文件", "编辑", "视图", "帮助"],
                    ["放大", "缩小", "重置缩放"],
                    ["在 GitHub 查看 Liora", "关于 Liora Docs"],
                ),
                (
                    "en-US",
                    ["File", "Edit", "View", "Help"],
                    ["Zoom In", "Zoom Out", "Reset Zoom"],
                    ["Liora on GitHub", "About Liora Docs"],
                ),
            ] {
                set_locale(cx, locale).unwrap();
                register_docs_system_menus(cx);
                let menus = cx.get_menus().expect("GPUI test platform records menus");
                let [file, edit, view, help] = menus.as_slice() else {
                    panic!("expected four Docs system menus for {locale}");
                };
                assert_eq!(
                    [file, edit, view, help].map(|menu| menu.name.as_ref()),
                    titles,
                    "{locale}"
                );

                let zoom_items = &view.items;
                for (items, labels) in [
                    (zoom_items, &view_labels[..]),
                    (&help.items, &help_labels[..]),
                ] {
                    assert_eq!(items.len(), labels.len(), "{locale}");
                    for (item, label) in items.iter().zip(labels) {
                        let OwnedMenuItem::Action { name, .. } = item else {
                            panic!("expected a command labeled {label} for {locale}");
                        };
                        assert_eq!(name, label, "{locale}");
                    }
                }
            }
        });
        app.quit();
    }

    #[test]
    fn docs_locale_title_initial_options_use_current_locale() {
        let app = gpui::TestAppContext::single();
        app.update(|cx| {
            liora_core::init_liora_with_options(
                cx,
                liora_core::Options::system()
                    .with_locales_resources(super::embedded_docs_locales()),
            );
            for (locale, expected) in [
                ("zh-CN", "Liora Docs — 原生主窗口"),
                ("en-US", "Liora Docs — Native Main Window"),
            ] {
                liora_core::set_locale(cx, locale).unwrap();
                for mode in [
                    super::WindowFrameMode::System,
                    super::WindowFrameMode::Custom,
                ] {
                    let options = super::docs_window_options(cx, mode, None);
                    assert_eq!(options.titlebar.unwrap().title.unwrap().as_ref(), expected);
                }
            }
        });
        app.quit();
    }

    #[test]
    fn docs_locale_title_switch_updates_retained_window() {
        let mut app = gpui::TestAppContext::single();
        app.update(|cx| {
            liora_core::init_liora_with_options(
                cx,
                liora_core::Options::system()
                    .with_locales_resources(super::embedded_docs_locales()),
            );
        });
        let handle = app.add_window(|_, _| gpui::EmptyView);
        let mut window_cx = gpui::VisualTestContext::from_window(handle.into(), &app);
        for (locale, expected) in [
            ("zh-CN", "Liora Docs — 原生主窗口"),
            ("en-US", "Liora Docs — Native Main Window"),
            ("zh-CN", "Liora Docs — 原生主窗口"),
        ] {
            app.update_window(handle.into(), |_, window, cx| {
                super::apply_docs_locale(window, cx, locale).unwrap();
            })
            .unwrap();
            assert_eq!(window_cx.window_title().as_deref(), Some(expected));
        }
        app.quit();
    }

    #[test]
    fn docs_locale_switch_refreshes_registered_system_menus()
    -> Result<(), Box<dyn std::error::Error>> {
        use super::{apply_docs_locale, embedded_docs_locales, register_docs_system_menus};
        use gpui::{AppContext, EmptyView, OwnedMenuItem, TestAppContext};
        use liora_core::{LocalesConfig, set_locale, set_locales_config};

        let mut app = TestAppContext::single();
        app.update(|cx| {
            liora_core::init_liora(cx, liora_theme::Theme::light());
            set_locales_config(
                cx,
                LocalesConfig::default().with_resources(embedded_docs_locales()),
            );
            assert!(set_locale(cx, "zh-CN").is_ok());
            register_docs_system_menus(cx);
        });

        let handle = app.add_window(|_, _| EmptyView);
        app.update_window(handle.into(), |_, window, cx| {
            apply_docs_locale(window, cx, "en-US")
        })??;
        let menus = app
            .read(|cx| cx.get_menus())
            .ok_or("GPUI test platform did not record menus")?;
        let [file, _, _, help] = menus.as_slice() else {
            return Err("expected four Docs system menus".into());
        };
        assert_eq!(file.name.as_ref(), "File");
        let Some(OwnedMenuItem::Action { name, .. }) = help.items.first() else {
            return Err("expected a localized Docs help action".into());
        };
        assert_eq!(name, "Liora on GitHub");
        app.quit();
        Ok(())
    }

    #[cfg(target_os = "linux")]
    #[test]
    #[ignore = "requires a GTK display for the native tray"]
    fn remembered_hide_respects_disabled_residency() {
        use super::*;
        use gpui::{EmptyView, TestAppContext};

        let mut app = TestAppContext::single();
        app.update(install_docs_tray);
        app.update(|cx| {
            cx.global_mut::<TrayControlCenter>()
                .set_remembered_close_action(TrayCloseAction::HideToTray);
        });

        for disable_residency in [false, true] {
            let window = app.add_window(|_, _| EmptyView);
            app.update(|cx| {
                let state = cx.global_mut::<DocsTrayState>();
                state.window = Some(window.into());
                state.window_visible = true;
                if !disable_residency {
                    for expected in [false, true] {
                        handle_docs_tray_command(
                            TrayCommand::Custom("resident-enabled".into()),
                            cx,
                        );
                        assert_eq!(cx.windows().len(), 1);
                        let state = cx.global::<DocsTrayState>();
                        let shared = &cx.global::<TrayControlCenter>().state;
                        assert_eq!(state.resident_enabled, expected);
                        assert_eq!(state.tray_visible, expected);
                        assert_eq!(shared.resident_enabled, expected);
                        assert_eq!(shared.tray_visible, expected);
                    }
                }
                if disable_residency {
                    handle_docs_tray_command(TrayCommand::Custom("resident-enabled".into()), cx);
                }
                assert_eq!(cx.windows().len(), 1);
            });
            app.update_window(window.into(), |_, window, cx| {
                if disable_residency {
                    request_docs_window_close(window, cx);
                } else {
                    assert!(!handle_docs_window_should_close(window, cx));
                }
            })
            .unwrap();
            app.read(|cx| {
                assert!(cx.windows().is_empty());
                let state = cx.global::<DocsTrayState>();
                assert_eq!(state.resident_enabled, !disable_residency);
                assert_eq!(state.tray_visible, !disable_residency);
                assert!(state.window.is_none());
            });
        }
    }

    #[test]
    fn docs_auto_show_menu_describes_tray_click_behavior() {
        let menu = super::docs_tray_menu();
        assert!(matches!(
            &menu[3],
            liora_tray::TrayMenuItemSpec::Check {
                label,
                command: liora_tray::TrayCommand::Custom(id),
                ..
            } if label == "Show on Tray Icon Click" && id == "auto-show"
        ));
    }

    #[test]
    fn tray_icon_activation_uses_auto_show_without_changing_explicit_commands() {
        assert_eq!(
            super::tray_icon_activation_command(true),
            super::TrayCommand::Show
        );
        assert_eq!(
            super::tray_icon_activation_command(false),
            super::TrayCommand::Toggle
        );
    }

    #[test]
    fn failed_tray_visibility_change_preserves_host_state() {
        let (mut tray_visible, mut resident_enabled) = (true, true);
        let result = super::apply_tray_visibility(
            &mut tray_visible,
            &mut resident_enabled,
            false,
            Some(false),
            |visible| {
                assert!(!visible);
                Err("injected backend visibility failure")
            },
        );

        assert_eq!(result, Err("injected backend visibility failure"));
        assert_eq!((tray_visible, resident_enabled), (true, true));
        let failure = include_str!("main.rs")
            .split("TrayCommand::Custom(name) if name == \"resident-enabled\"")
            .nth(1)
            .expect("residency command should exist")
            .split("if !update_docs_tray_visibility")
            .nth(1)
            .expect("residency command should restore its check after failure")
            .split("return;")
            .next()
            .unwrap();
        assert!(failure.contains("set_check_state"));
        assert!(failure.contains("resident_enabled"));
    }

    #[test]
    fn hiding_visible_tray_preserves_residency() {
        let (mut tray_visible, mut resident_enabled) = (true, true);
        super::apply_tray_visibility(
            &mut tray_visible,
            &mut resident_enabled,
            false,
            None,
            |_| Ok::<_, ()>(()),
        )
        .unwrap();

        assert_eq!((tray_visible, resident_enabled), (false, true));
    }

    #[test]
    fn docs_hide_to_tray_removes_window_without_quitting_process() {
        let source = include_str!("main.rs");

        let prepare = source
            .split("fn prepare_docs_hide_to_tray")
            .nth(1)
            .expect("Docs hide-to-tray preparation should exist")
            .split("fn hide_docs_window_in_place")
            .next()
            .expect("Docs preparation should end before in-place hide helper");
        assert!(prepare.contains("cx.set_quit_mode(gpui::QuitMode::Explicit)"));
        assert!(prepare.contains("set_docs_tray_visible(cx, true)"));
        let show = prepare.find("set_docs_tray_visible(cx, true)").unwrap();
        let quit = prepare
            .find("cx.set_quit_mode(gpui::QuitMode::Explicit)")
            .unwrap();
        assert!(
            show < quit,
            "resident mode changes only after the tray is visible"
        );
        assert!(prepare.contains("if !set_docs_tray_visible(cx, true)"));
        assert!(prepare.contains("window_visible = false"));
        assert!(prepare.contains("state.window = None"));

        let hide = source
            .split("fn hide_docs_window_in_place")
            .nth(1)
            .expect("Docs in-place hide helper should exist")
            .split("fn hide_docs_window")
            .next()
            .expect("Docs in-place hide helper should end before command hide helper");
        assert!(hide.contains("prepare_docs_hide_to_tray(cx)"));
        assert!(hide.contains("if prepare_docs_hide_to_tray(cx)"));
        assert!(hide.contains("window.remove_window()"));
        assert!(!hide.contains("window.minimize_window()"));

        let close = source
            .split("fn handle_docs_window_should_close")
            .nth(1)
            .expect("Docs should-close handler should exist")
            .split("fn show_docs_close_confirm")
            .next()
            .expect("Docs should-close handler should end before close confirmation");
        let hide_arm = close
            .split("TrayCloseAction::HideToTray =>")
            .nth(1)
            .expect("Hide-to-tray close branch should exist")
            .split("TrayCloseAction::Ask =>")
            .next()
            .expect("Hide-to-tray branch should end before Ask branch");
        assert!(hide_arm.contains("hide_docs_window_in_place(window, cx)"));
        assert!(hide_arm.contains("false"));
        assert!(!hide_arm.contains("true"));
        assert!(hide_arm.contains("hide_docs_window_in_place(window, cx)"));
    }

    #[test]
    fn docs_close_confirmation_uses_existing_locale_keys() {
        let source = include_str!("main.rs");
        let confirm = source
            .split("fn show_docs_close_confirm")
            .nth(1)
            .unwrap()
            .split("fn reset_docs_close_confirm")
            .next()
            .unwrap();
        for key in [
            "remember",
            "docs_title",
            "docs_body",
            "hide_to_tray",
            "exit_process",
        ] {
            assert!(
                confirm.contains(&format!("locales::close_confirm::{key}")),
                "{key}",
            );
        }
    }

    #[test]
    fn close_confirm_dismissal_resets_flag_and_escape_is_enabled() {
        let source = include_str!("main.rs");

        let confirm = source
            .split("fn show_docs_close_confirm")
            .nth(1)
            .expect("Docs close confirmation should exist")
            .split("fn docs_tray_icon")
            .next()
            .expect("Docs close confirmation should appear before tray icon helper");

        assert!(confirm.contains(".close_on_escape(true)"));
        assert!(!confirm.contains(".close_on_escape(false)"));
        assert!(confirm.contains(".immediate()"));
        assert!(confirm.contains(".show_in_window(window, cx)"));
        assert!(confirm.contains(".on_close(|_, cx| reset_docs_close_confirm(cx))"));
        assert_eq!(confirm.matches("reset_docs_close_confirm(cx);").count(), 2);
        assert_eq!(confirm.matches("Checkbox::new(false, cx)").count(), 1);
        assert_eq!(confirm.matches("cx.new(move |cx| {").count(), 1);
        assert!(confirm.contains(".child(checkbox.clone())"));
        assert!(source.contains("fn reset_docs_close_confirm(cx: &mut App)"));
    }
}

#[cfg(test)]
mod font_loading_tests {
    #[test]
    fn docs_font_loading_requires_misans_family() {
        let source = include_str!("main.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("docs app should have production source before tests");

        assert!(source.contains("MiSans-Medium.ttf"));
        assert!(source.contains("require_family(\"MiSans\")"));
        assert!(!source.contains("MiSans-Medium.woff2"));
    }
}
