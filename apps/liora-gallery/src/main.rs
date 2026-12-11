#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use gpui::{
    AnyView, App, AssetSource, Context, FontWeight, Global, Render, RenderImage, SharedString,
    Window, WindowOptions, div, img, prelude::*, px, size,
};
use liora_components::{
    AppWindowFrame, Button, Card, Checkbox, Container, Dialog, Input, Menu, MenuBar, MenuItem,
    NavigationMenu, NavigationMenuMode, NavigationMenuNode, Paragraph, PortalLayer, Segmented,
    SegmentedOption, Sidebar, Space, Spinner, Switch, Tag, Text, Title, TitleBar, WindowFrameMode,
    apply_window_frame_mode, frame_mode_switch_row, init_liora_with_options, toast_info,
    toast_success,
};
use liora_core::{
    Config, FontConfig, FontLoadMode, FontLoadOptions, LinuxDesktopIdentity, LinuxDesktopPngIcon,
    LocalesMap, Options, ThemeMode, apply_locale, apply_theme_mode, attach_system_theme_observer,
    current_locale, ensure_linux_desktop_identity, linux_desktop_entry,
    linux_desktop_png_icon_path, load_app_fonts, startup_maximized_window_bounds, tr,
};
use liora_gallery::{category, demos, tray_menu::gallery_tray_menu};
use liora_tray::{
    MouseButton, MouseButtonState, Tray, TrayCloseAction, TrayCommand, TrayConfig,
    TrayControlCenter, TrayIconEvent, icon_from_png_bytes, solid_icon,
};
use liora_updater::{
    AssetKind, AssetSelector, InstallAction, InstallPlan, Platform, UpdateRequest, Updater,
};

pub mod locales {
    include!(concat!(env!("OUT_DIR"), "/locales_keys.rs"));
}

mod embedded_icon_bundle {
    include!(concat!(env!("OUT_DIR"), "/embedded_icon_bundle.rs"));
}

mod window_frame;
use window_frame::set_gallery_frame_mode;

use std::{
    borrow::Cow,
    process::Command,
    sync::{
        Arc, OnceLock,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::Duration,
};

pub struct Gallery {
    entries: Vec<demos::DemoEntry>,
    active_demo_index: Option<usize>,
    active_demo: Option<AnyView>,
    pending_demo_index: Option<usize>,
    nav_index: Vec<GalleryNavEntry>,
    selected: usize,
    nav_filter: gpui::Entity<Input>,
    nav_menu: Option<gpui::Entity<NavigationMenu>>,
    nav_query: String,
    nav_refresh_pending: bool,
    theme_mode: ThemeMode,
    theme_mode_segmented: gpui::Entity<Segmented>,
    locale_segmented: gpui::Entity<Segmented>,
    frame_mode: WindowFrameMode,
    frame_mode_switch: gpui::Entity<Switch>,
    refresh_revision: u32,
    updater_status: UpdatePanelStatus,
    install_plan: Option<InstallPlan>,
}

#[derive(Debug, Clone)]
struct GalleryNavEntry {
    label: SharedString,
    search_text: String,
}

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
            Self::UpToDate(version) => locale_template(cx, locales::update_status::up_to_date)
                .replace("{version}", version),
            Self::Available(version) => {
                locale_template(cx, locales::update_status::available).replace("{version}", version)
            }
            Self::Downloading(version) => locale_template(cx, locales::update_status::downloading)
                .replace("{version}", version),
            Self::Downloaded(version) => locale_template(cx, locales::update_status::downloaded)
                .replace("{version}", version),
            Self::Installing(detail) => {
                locale_template(cx, locales::update_status::installing).replace("{detail}", detail)
            }
            Self::ManualInstall(detail) => {
                tr(cx, locales::update_status::install_plan).replace("{detail}", detail)
            }
            Self::Error(error) => {
                locale_template(cx, locales::update_status::error).replace("{error}", error)
            }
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

fn locale_template(
    cx: &impl liora_core::LocalesContext,
    key: impl liora_core::IntoLocalesKey,
) -> String {
    tr(cx, key).to_string()
}

#[derive(Debug, Clone, Copy)]
struct GalleryAssetSource;

impl AssetSource for GalleryAssetSource {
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
fn gallery_asset_source_loads_literal_dev_path_bytes() {
    let root = std::env::temp_dir().join(format!(
        "liora-gallery-icon-{}-{}-a&b%20 #=",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&root).unwrap();
    let file = root.join("icon.svg");
    let expected = br#"<svg xmlns="http://www.w3.org/2000/svg" data-test="gallery-dev-path"/>"#;
    std::fs::write(&file, expected).unwrap();
    let path = liora_icons::icon_svg_asset_path(
        "__gallery_dev_path_test__",
        "unbundled.svg",
        Some(file.to_str().unwrap().to_owned()),
    );
    let result = GalleryAssetSource.load(&path);
    std::fs::remove_dir_all(&root).unwrap();
    let bytes = result.unwrap().expect("development SVG should load");
    assert_eq!(bytes.as_ref(), &expected[..]);
}

fn embedded_gallery_locales() -> LocalesMap {
    LocalesMap::builtin()
        .override_locale(
            "en-US",
            liora_core::parse_toml_translations(include_str!("../assets/locales/en-US.toml"))
                .expect("embedded Gallery en-US locale must parse"),
        )
        .override_locale(
            "zh-CN",
            liora_core::parse_toml_translations(include_str!("../assets/locales/zh-CN.toml"))
                .expect("embedded Gallery zh-CN locale must parse"),
        )
}

fn theme_mode_label(cx: &impl liora_core::LocalesContext, mode: ThemeMode) -> String {
    match mode {
        ThemeMode::System => tr(cx, locales::theme_mode::system).to_string(),
        ThemeMode::Light => tr(cx, locales::theme_mode::light).to_string(),
        ThemeMode::Dark => tr(cx, locales::theme_mode::dark).to_string(),
    }
}

fn localized_platform_label(cx: &impl liora_core::LocalesContext) -> String {
    match Platform::current() {
        Some(Platform::LinuxX64) => tr(cx, locales::platform::linux_x64).to_string(),
        Some(Platform::MacosArm64) => tr(cx, locales::platform::macos_arm64).to_string(),
        Some(Platform::WindowsX64) => tr(cx, locales::platform::windows_x64).to_string(),
        None => tr(cx, locales::platform::unsupported).to_string(),
    }
}

fn localized_tray_tooltip(cx: &impl liora_core::LocalesContext, name: &str) -> String {
    match name {
        "syncing" => tr(cx, locales::tray::tooltip_syncing).to_string(),
        "error" => tr(cx, locales::tray::tooltip_error).to_string(),
        _ => tr(cx, locales::tray::tooltip_default).to_string(),
    }
}

struct GalleryTrayState {
    tray: Tray,
    window: Option<gpui::AnyWindowHandle>,
    window_visible: bool,
    resident_enabled: bool,
    tray_visible: bool,
    auto_show: bool,
    close_dialog_open: bool,
    frame_mode: WindowFrameMode,
}

impl Global for GalleryTrayState {}

fn run_gallery() {
    gpui_platform::application()
        .with_assets(GalleryAssetSource)
        .run(|cx: &mut App| {
            install_gallery_fonts(cx);
            init_liora_with_options(cx, gallery_liora_options());
            register_gallery_desktop_identity();
            register_gallery_system_menus(cx);

            install_gallery_tray(cx);
            if let Some(handle) = open_gallery_window(cx) {
                if cx.has_global::<GalleryTrayState>() {
                    cx.global_mut::<GalleryTrayState>().window = Some(handle);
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

fn gallery_input_edit_action(os_action: Option<gpui::OsAction>) -> Option<Box<dyn gpui::Action>> {
    match os_action {
        Some(gpui::OsAction::Cut) => Some(Box::new(liora_components::input::Cut)),
        Some(gpui::OsAction::Copy) => Some(Box::new(liora_components::input::Copy)),
        Some(gpui::OsAction::Paste) => Some(Box::new(liora_components::input::Paste)),
        Some(gpui::OsAction::SelectAll) => Some(Box::new(liora_components::input::SelectAll)),
        _ => None,
    }
}

/// Registers the gallery example menu through GPUI's official application menu API.
fn register_gallery_system_menus(cx: &mut App) {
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
                        if let Ok(gallery) = root.downcast::<Gallery>() {
                            select_gallery_about(&gallery, cx);
                        }
                    }) {
                        eprintln!("failed to show Gallery About: {error}");
                    }
                });
            }
        });
        cx.set_global(MenuZoomHandlers);
    }
    Menu::register_with_action_mapper(
        cx,
        [
            Menu::new(locales::menu::file).item(MenuItem::quit()),
            Menu::new(locales::menu::edit)
                .item(MenuItem::cut())
                .item(MenuItem::copy())
                .item(MenuItem::paste())
                .item(MenuItem::separator())
                .item(MenuItem::select_all()),
            Menu::new(locales::menu::view)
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
            Menu::new(locales::menu::help)
                .item(MenuItem::open_url(
                    tr(cx, locales::menu::github),
                    GITHUB_REPOSITORY_URL,
                ))
                .item(MenuItem::new(
                    "about-gallery",
                    tr(cx, locales::menu::about_gallery),
                )),
        ],
        |item| {
            if let Some(action) = gallery_input_edit_action(item.os_action) {
                return action;
            }
            match &item.action {
                Some(liora_components::MenuAction::Quit) => Box::new(MenuQuit),
                None if item.id.as_ref() == "about-gallery" => Box::new(MenuAbout),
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
        },
    );
}

// This app uses init_liora_with_options instead of init_liora(cx) because it sets app fonts.
fn gallery_liora_options() -> Options {
    let resources = embedded_gallery_locales();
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
            eprintln!("Liora Gallery locales loading report: {error}");
            options
        }
    }
}

fn install_gallery_fonts(cx: &mut App) {
    let options = FontLoadOptions::new(app_font_load_mode()).require_family("MiSans");

    let mut options = add_embedded_app_fonts(options);

    for dir in app_font_dirs("liora-gallery") {
        options = options.external_dir(dir);
    }

    let report = load_app_fonts(cx, options);
    if !report.failures.is_empty() || !report.required_families_available() {
        eprintln!("Liora Gallery font loading report: {report:?}");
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

fn open_gallery_window(cx: &mut App) -> Option<gpui::AnyWindowHandle> {
    let frame_mode = gallery_frame_mode(cx);
    match cx.open_window(
        gallery_window_options(cx, frame_mode, None),
        |window, cx| {
            attach_system_theme_observer(window, cx);

            let entries = demos::registry();
            let nav_index = gallery_nav_index(&entries, cx);
            let view = cx.new(|cx| {
                let theme_mode = cx.global::<Config>().theme_mode;
                let selected = default_gallery_selection(&entries);
                let gallery = Gallery {
                    entries,
                    active_demo_index: None,
                    active_demo: None,
                    pending_demo_index: None,
                    nav_index,
                    selected,
                    nav_filter: cx.new(|cx| {
                        Input::new("", cx)
                            .placeholder(locales::gallery::search_placeholder)
                            .filter(|value| !value.contains(['\n', '\r']))
                    }),
                    nav_menu: None,
                    nav_query: String::new(),
                    nav_refresh_pending: false,
                    theme_mode,
                    theme_mode_segmented: cx.new(move |cx| theme_mode_segmented(theme_mode, cx)),
                    locale_segmented: cx.new(|cx| locale_segmented(cx)),
                    frame_mode,
                    frame_mode_switch: cx.new(|cx| {
                        Switch::new(frame_mode.is_custom(), cx).aria_label("Custom window frame")
                    }),
                    refresh_revision: 0,
                    updater_status: UpdatePanelStatus::Idle,
                    install_plan: None,
                };
                gallery.wire_shell_controls(cx);
                gallery
            });
            window.on_window_should_close(cx, |window, cx| {
                handle_gallery_window_should_close(window, cx)
            });
            view
        },
    ) {
        Ok(handle) => {
            let any_handle: gpui::AnyWindowHandle = handle.into();
            let _ = any_handle.update(cx, |_, window, _| window.activate_window());
            Some(any_handle)
        }
        Err(error) => {
            eprintln!("failed to open Liora Gallery window: {error:?}");
            None
        }
    }
}

fn gallery_window_options(
    cx: &App,
    frame_mode: WindowFrameMode,
    current: Option<&Window>,
) -> WindowOptions {
    apply_window_frame_mode(
        WindowOptions {
            show: false,
            window_bounds: Some(current.map(Window::window_bounds).unwrap_or_else(|| {
                if cx.is_test() {
                    gpui::WindowBounds::Windowed(gpui::Bounds::new(
                        gpui::point(px(0.), px(0.)),
                        size(px(1920.), px(1080.)),
                    ))
                } else {
                    startup_maximized_window_bounds(cx, size(px(1920.), px(1080.)))
                }
            })),
            titlebar: Some(gpui::TitlebarOptions {
                title: Some(tr(cx, locales::gallery::window_title)),
                ..Default::default()
            }),
            app_id: Some("liora-gallery".into()),
            display_id: current.and_then(|window| window.display(cx).map(|display| display.id())),
            ..Default::default()
        },
        frame_mode,
    )
}

fn register_gallery_desktop_identity() {
    let desktop_icon = linux_desktop_png_icon_path("liora-gallery", 512)
        .map(|path| path.to_string_lossy().into_owned())
        .unwrap_or_else(|| "liora-gallery".to_string());

    let desktop_entry = std::env::current_exe()
        .map(|executable| {
            linux_desktop_entry(
                "Liora Gallery",
                "Component Gallery",
                "Native GPUI component gallery for Liora.",
                &executable,
                &desktop_icon,
                "Development;Utility;",
                "gpui;liora;components;gallery;",
            )
        })
        .map(std::borrow::Cow::Owned)
        .unwrap_or_else(|_| {
            std::borrow::Cow::Borrowed(include_str!(
                "../../../packaging/linux/liora-gallery.desktop"
            ))
        });

    if let Err(error) = ensure_linux_desktop_identity(LinuxDesktopIdentity {
        app_id: "liora-gallery",
        desktop_entry,
        png_icons: &[
            LinuxDesktopPngIcon {
                size: 16,
                bytes: include_bytes!("../assets/app-icons/liora-gallery-16.png"),
            },
            LinuxDesktopPngIcon {
                size: 24,
                bytes: include_bytes!("../assets/app-icons/liora-gallery-24.png"),
            },
            LinuxDesktopPngIcon {
                size: 32,
                bytes: include_bytes!("../assets/app-icons/liora-gallery-32.png"),
            },
            LinuxDesktopPngIcon {
                size: 48,
                bytes: include_bytes!("../assets/app-icons/liora-gallery-48.png"),
            },
            LinuxDesktopPngIcon {
                size: 64,
                bytes: include_bytes!("../assets/app-icons/liora-gallery-64.png"),
            },
            LinuxDesktopPngIcon {
                size: 128,
                bytes: include_bytes!("../assets/app-icons/liora-gallery-128.png"),
            },
            LinuxDesktopPngIcon {
                size: 256,
                bytes: include_bytes!("../assets/app-icons/liora-gallery-256.png"),
            },
            LinuxDesktopPngIcon {
                size: 512,
                bytes: include_bytes!("../assets/app-icons/liora-gallery.png"),
            },
        ],
        svg_icon: include_bytes!("../assets/app-icons/liora-gallery.svg"),
    }) {
        eprintln!("failed to register Liora Gallery desktop identity: {error}");
    }
}

fn install_gallery_tray(cx: &mut App) {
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

    let mut config = TrayConfig::new("liora-gallery")
        .tooltip(tr(cx, locales::tray::tooltip_default).to_string())
        .menu(gallery_tray_menu());
    if let Some(icon) = gallery_tray_icon("default") {
        config = config.icon(icon);
    }

    match Tray::install(config) {
        Ok(tray) => {
            cx.set_global(GalleryTrayState {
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
            eprintln!("failed to install Liora Gallery tray icon: {error}");
            return;
        }
    }

    cx.spawn(async move |cx: &mut gpui::AsyncApp| {
        loop {
            liora_tray::pump_platform_events();
            while let Ok(command) = rx.try_recv() {
                let _ = cx.update(|cx| handle_gallery_tray_command(command, cx));
            }
            cx.background_executor()
                .timer(Duration::from_millis(100))
                .await;
        }
    })
    .detach();
}

fn gallery_frame_mode(cx: &App) -> WindowFrameMode {
    cx.has_global::<GalleryTrayState>()
        .then(|| cx.global::<GalleryTrayState>().frame_mode)
        .unwrap_or_default()
}

fn request_gallery_window_close(window: &mut Window, cx: &mut App) {
    if !cx.has_global::<GalleryTrayState>() || !cx.has_global::<TrayControlCenter>() {
        window.remove_window();
        return;
    }

    match cx
        .global::<TrayControlCenter>()
        .state
        .remembered_close_action
    {
        TrayCloseAction::ExitProcess => cx.quit(),
        TrayCloseAction::HideToTray => hide_gallery_window_in_place(window, cx),
        TrayCloseAction::Ask => {
            if !cx.global::<GalleryTrayState>().close_dialog_open {
                cx.global_mut::<GalleryTrayState>().close_dialog_open = true;
                show_gallery_close_confirm(window, cx);
            }
        }
    }
}

fn handle_gallery_tray_command(command: TrayCommand, cx: &mut App) {
    match command {
        TrayCommand::Show => show_gallery_window(cx),
        TrayCommand::Hide => hide_gallery_window(cx),
        TrayCommand::Toggle => toggle_gallery_window(cx),
        TrayCommand::Quit => cx.quit(),
        TrayCommand::SetIcon(name) => {
            if cx.has_global::<GalleryTrayState>() {
                let tooltip = localized_tray_tooltip(cx, name.as_str());
                let state = cx.global_mut::<GalleryTrayState>();
                if let Some(icon) = gallery_tray_icon(&name) {
                    if let Err(error) = state.tray.set_icon(icon) {
                        eprintln!("failed to update Liora Gallery tray icon: {error}");
                    }
                }
                let _ = state.tray.set_tooltip(Some(&tooltip));
            }
            if cx.has_global::<TrayControlCenter>() {
                cx.global_mut::<TrayControlCenter>().set_active_icon(name);
            }
        }
        TrayCommand::Custom(name) if name == "tray-icon-activated" => {
            handle_gallery_tray_icon_activation(cx);
        }
        TrayCommand::Custom(name) if name == "auto-show" => {
            if cx.has_global::<GalleryTrayState>() {
                let auto_show = {
                    let state = cx.global_mut::<GalleryTrayState>();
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
            if cx.has_global::<GalleryTrayState>() {
                let resident_enabled = !cx.global::<GalleryTrayState>().resident_enabled;
                if !update_gallery_tray_visibility(cx, resident_enabled, Some(resident_enabled)) {
                    let resident_enabled = cx.global::<GalleryTrayState>().resident_enabled;
                    let _ = cx.global_mut::<GalleryTrayState>().tray.set_check_state(
                        &TrayCommand::Custom("resident-enabled".into()),
                        resident_enabled,
                    );
                    return;
                }
                let _ = cx.global_mut::<GalleryTrayState>().tray.set_check_state(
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
                .has_global::<GalleryTrayState>()
                .then(|| !cx.global::<GalleryTrayState>().tray_visible)
                .unwrap_or(true);
            set_gallery_tray_visible(cx, visible);
        }
        TrayCommand::Custom(name) => {
            eprintln!("Liora Gallery tray custom command: {name}");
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

fn handle_gallery_tray_icon_activation(cx: &mut App) {
    if cx.has_global::<GalleryTrayState>() {
        let command = tray_icon_activation_command(cx.global::<GalleryTrayState>().auto_show);
        handle_gallery_tray_command(command, cx);
    }
}

fn show_gallery_window(cx: &mut App) {
    if !cx.has_global::<GalleryTrayState>() {
        return;
    }

    let existing = cx.global::<GalleryTrayState>().window;
    if let Some(handle) = existing {
        if handle
            .update(cx, |_, window, _| window.activate_window())
            .is_ok()
        {
            let state = cx.global_mut::<GalleryTrayState>();
            state.window_visible = true;
            return;
        }
    }

    if let Some(handle) = open_gallery_window(cx) {
        let state = cx.global_mut::<GalleryTrayState>();
        state.window = Some(handle);
        state.window_visible = true;
    }
}

fn prepare_gallery_hide_to_tray(cx: &mut App) -> bool {
    if !cx.has_global::<GalleryTrayState>() {
        return true;
    }

    if cx.global::<GalleryTrayState>().resident_enabled {
        if !set_gallery_tray_visible(cx, true) {
            return false;
        }
        cx.set_quit_mode(gpui::QuitMode::Explicit);
    }

    let state = cx.global_mut::<GalleryTrayState>();
    state.window_visible = false;
    state.window = None;
    true
}

fn hide_gallery_window_in_place(window: &mut Window, cx: &mut App) {
    if prepare_gallery_hide_to_tray(cx) {
        window.remove_window();
    }
}

fn hide_gallery_window(cx: &mut App) {
    if !cx.has_global::<GalleryTrayState>() {
        return;
    }

    let existing = cx.global::<GalleryTrayState>().window;
    if let Some(handle) = existing {
        let _ = handle.update(cx, |_, window, cx| hide_gallery_window_in_place(window, cx));
    } else {
        prepare_gallery_hide_to_tray(cx);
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

fn update_gallery_tray_visibility(
    cx: &mut App,
    visible: bool,
    resident_enabled_after_success: Option<bool>,
) -> bool {
    if !cx.has_global::<GalleryTrayState>() {
        return false;
    }

    let result = {
        let GalleryTrayState {
            tray,
            tray_visible,
            resident_enabled,
            ..
        } = cx.global_mut::<GalleryTrayState>();
        apply_tray_visibility(
            tray_visible,
            resident_enabled,
            visible,
            resident_enabled_after_success,
            |visible| tray.set_visible(visible),
        )
    };
    if let Err(error) = result {
        eprintln!("failed to update Liora Gallery tray visibility: {error}");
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

fn set_gallery_tray_visible(cx: &mut App, visible: bool) -> bool {
    update_gallery_tray_visibility(cx, visible, None)
}

fn toggle_gallery_window(cx: &mut App) {
    let should_hide = cx
        .has_global::<GalleryTrayState>()
        .then(|| cx.global::<GalleryTrayState>().window_visible)
        .unwrap_or(false);

    if should_hide {
        hide_gallery_window(cx);
    } else {
        show_gallery_window(cx);
    }
}

fn handle_gallery_window_should_close(window: &mut Window, cx: &mut App) -> bool {
    if !cx.has_global::<GalleryTrayState>() || !cx.has_global::<TrayControlCenter>() {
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
            hide_gallery_window_in_place(window, cx);
            false
        }
        TrayCloseAction::Ask => {
            if !cx.global::<GalleryTrayState>().close_dialog_open {
                cx.global_mut::<GalleryTrayState>().close_dialog_open = true;
                show_gallery_close_confirm(window, cx);
            }
            false
        }
    }
}

fn show_gallery_close_confirm(window: &mut Window, cx: &mut App) {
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
        .id("gallery-close-confirm")
        .title(tr(cx, locales::close_confirm::gallery_title))
        .immediate()
        .close_on_click_outside(false)
        .close_on_escape(true)
        .on_close(|_, cx| reset_gallery_close_confirm(cx))
        .content(move |_window, cx| {
            let remember_for_exit = remember.clone();
            let remember_for_hide = remember.clone();

            Space::new()
                .vertical()
                .gap_lg()
                .grow()
                .shrink()
                .child(Paragraph::with_text(tr(
                    cx,
                    locales::close_confirm::gallery_body,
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
                                reset_gallery_close_confirm(cx);
                                Dialog::close(cx);
                                hide_gallery_window_in_place(window, cx);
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
                                    reset_gallery_close_confirm(cx);
                                    Dialog::close(cx);
                                    cx.quit();
                                }),
                        ),
                )
        })
        .show_in_window(window, cx);
}

fn reset_gallery_close_confirm(cx: &mut App) {
    if cx.has_global::<GalleryTrayState>() {
        cx.global_mut::<GalleryTrayState>().close_dialog_open = false;
    }
}

fn gallery_tray_icon(name: &str) -> Option<liora_tray::TrayIconImage> {
    let bytes = match name {
        "syncing" => include_bytes!("../assets/tray-icons/syncing.png").as_slice(),
        "error" => include_bytes!("../assets/tray-icons/error.png").as_slice(),
        _ => include_bytes!("../assets/tray-icons/default.png").as_slice(),
    };
    match icon_from_png_bytes(bytes) {
        Ok(icon) => Some(icon),
        Err(error) => {
            eprintln!(
                "failed to load Liora Gallery tray icon asset '{name}': {error}; using fallback icon"
            );
            match solid_icon([32, 96, 255, 255], 32) {
                Ok(icon) => Some(icon),
                Err(error) => {
                    eprintln!("failed to create fallback Liora Gallery tray icon: {error}");
                    None
                }
            }
        }
    }
}

#[cfg(test)]
mod shell_tests {
    #[test]
    fn gallery_shell_uses_container_and_menu() {
        let source = include_str!("main.rs");

        assert!(source.contains("Container::new()"));
        assert!(source.contains("Sidebar::new()"));
        assert!(source.contains("NavigationMenu::new()"));
        assert!(source.contains(".no_shrink()"));
        assert!(source.contains("init_liora(cx)"));
        assert!(source.contains("gpui_platform::application()"));
        assert!(source.contains("with_assets(GalleryAssetSource)"));
        assert!(source.contains("mod embedded_icon_bundle"));
        assert!(source.contains("embedded_icon_bundle::load(resource)"));
        assert!(source.contains("embedded_gallery_locales()"));
        assert!(source.contains("with_locales_resources(resources)"));
        assert!(source.contains("include_str!(\"../assets/locales/en-US.toml\")"));
        assert!(source.contains("include_str!(\"../assets/locales/zh-CN.toml\")"));
        assert!(source.contains("nav_filter"));
        assert!(source.contains(".filter(|value| !value.contains(['\\n', '\\r']))"));
        assert!(source.contains("nav_menu: Option"));
        assert!(source.contains(r#".id("gallery-sidebar")"#));
        assert!(source.contains(".aside_passthrough()"));
        assert!(source.contains("self.nav_menu = Some"));
        assert!(source.contains("frame_mode_switch"));
        assert!(source.contains("AppWindowFrame::new"));
        assert!(source.contains("theme_mode_segmented"));
        assert!(source.contains("ThemeMode::System"));
        let attach_call = format!("{}(window, cx);", "attach_system_theme_observer");
        let open_window = &source[source
            .find("match cx.open_window")
            .expect("Gallery should open a GPUI window")..];
        assert!(source.contains("show: false,"));
        assert!(source.contains("startup_maximized_window_bounds"));
        assert!(source.contains("app_id: Some(\"liora-gallery\".into())"));
        assert!(source.contains("register_gallery_desktop_identity();"));
        assert!(source.contains("app_id: \"liora-gallery\""));
        assert!(source.contains("packaging/linux/liora-gallery.desktop"));
        assert!(source.contains("LinuxDesktopPngIcon"));
        assert!(source.contains("../assets/app-icons/liora-gallery-16.png"));
        assert!(source.contains("../assets/app-icons/liora-gallery-48.png"));
        assert!(source.contains("../assets/app-icons/liora-gallery-128.png"));
        assert!(source.contains("../assets/app-icons/liora-gallery.png"));
        assert!(source.contains("../assets/app-icons/liora-gallery.svg"));
        assert!(source.contains("gallery_status_icon"));
        assert!(source.contains("../assets/status-icons/status.png"));
        assert!(source.contains("gallery_status_bar_icon"));
        assert!(source.contains("../assets/status-bar-icons/ready.png"));
        assert!(source.contains("../assets/tray-icons/default.png"));
        let attach_index = open_window
            .find(&attach_call)
            .expect("Gallery should attach System theme before first render");
        let entries_index = open_window
            .find("let entries = demos::registry();")
            .expect("Gallery should build demos after theme attach");
        assert!(
            attach_index < entries_index,
            "System theme must sync from the real window before demo/view creation to avoid first-frame theme flash"
        );
        let ok_branch = &source[source
            .find("Ok(handle) =>")
            .expect("Gallery should handle opened window")..];
        assert!(ok_branch.contains("window.activate_window()"));
        assert!(source.contains("Gallery theme switched"));
        assert!(source.contains("About / 关于"));
        let production_shell = source
            .rsplit("let shell = Container::new()")
            .next()
            .expect("Gallery production shell should exist")
            .split("AppWindowFrame::new")
            .next()
            .expect("Gallery shell should end before app frame");
        assert!(!production_shell.contains(".aside_width_lg()"));
        assert!(source.contains("check_gallery_update"));
        assert!(source.contains("MiSans-Medium.ttf"));
        assert!(source.contains("require_family(\"MiSans\")"));
        assert!(source.contains(".with_ui_weight(FontWeight::MEDIUM)"));
    }
}

fn gallery_status_icon() -> Arc<RenderImage> {
    static ICON: OnceLock<Arc<RenderImage>> = OnceLock::new();
    ICON.get_or_init(|| {
        let image = ::image::load_from_memory(include_bytes!("../assets/status-icons/status.png"))
            .expect("Gallery status icon asset must be a valid PNG")
            .into_rgba8();
        Arc::new(RenderImage::new([::image::Frame::new(image)]))
    })
    .clone()
}

fn gallery_status_bar_icon(name: &str) -> Arc<RenderImage> {
    static READY: OnceLock<Arc<RenderImage>> = OnceLock::new();
    static SYNCING: OnceLock<Arc<RenderImage>> = OnceLock::new();
    static UPDATE: OnceLock<Arc<RenderImage>> = OnceLock::new();
    static ERROR: OnceLock<Arc<RenderImage>> = OnceLock::new();

    let (slot, bytes, label) = match name {
        "syncing" => (
            &SYNCING,
            include_bytes!("../assets/status-bar-icons/syncing.png").as_slice(),
            "Gallery syncing status-bar icon",
        ),
        "update" => (
            &UPDATE,
            include_bytes!("../assets/status-bar-icons/update.png").as_slice(),
            "Gallery update status-bar icon",
        ),
        "error" => (
            &ERROR,
            include_bytes!("../assets/status-bar-icons/error.png").as_slice(),
            "Gallery error status-bar icon",
        ),
        _ => (
            &READY,
            include_bytes!("../assets/status-bar-icons/ready.png").as_slice(),
            "Gallery ready status-bar icon",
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

impl Render for Gallery {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let selected = self.selected.min(self.entries.len());
        self.selected = selected;

        let nav_menu = self.gallery_nav_menu(selected, cx);

        let selected_entry = self.entries.get(selected).copied();
        let selected_demo = self.selected_demo(selected, cx);
        let fill_demo = selected_entry.is_some_and(|entry| {
            matches!(
                entry.name,
                "PdfReader PDF 阅读器" | "MarkdownView 动态富文本"
            )
        });
        let selected_label = selected_entry
            .map(|entry| entry.name.to_string())
            .unwrap_or_else(|| tr(cx, locales::gallery::about_label).to_string());

        let header_main = div()
            .w_full()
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
                            .child(img(gallery_status_icon()).size(px(42.0))),
                    )
                    .child(
                        Space::new()
                            .vertical()
                            .gap_xs()
                            .shrink()
                            .child(Title::new(locales::gallery::title).h2())
                            .child(Text::new(
                                locale_template(cx, locales::gallery::subtitle)
                                    .replace("{count}", &self.entries.len().to_string()),
                            )),
                    ),
            )
            .child(
                Space::new()
                    .gap_md()
                    .wrap()
                    .shrink()
                    .child(
                        Tag::new(format!("rev {}", self.refresh_revision))
                            .success()
                            .round(true),
                    )
                    .child(Button::new(locales::gallery::refresh).primary().on_click({
                        let gallery = cx.entity().clone();
                        move |_, _window, cx| {
                            let _ = gallery.update(cx, |gallery, cx| {
                                gallery.refresh_revision += 1;
                                cx.notify();
                            });
                            toast_success!("{}", tr(cx, locales::gallery::refreshed));
                        }
                    }))
                    .child(
                        Space::new()
                            .gap_sm()
                            .child(Text::new(locales::gallery::theme))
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
            );

        let content_body = if selected == self.entries.len() {
            self.render_about_panel(cx).into_any_element()
        } else if let Some(selected_entry) = selected_entry {
            let header = Space::new()
                .vertical()
                .gap_xs()
                .child(Title::new(selected_entry.name).h3())
                .child(Paragraph::with_text(selected_entry.description));

            if fill_demo {
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .min_h_0()
                    .child(div().flex_none().child(header))
                    .child(
                        div().flex_1().min_h_0().child(match selected_demo {
                            Some(demo) => demo.into_any_element(),
                            None => self
                                .render_demo_loading_panel(selected_entry.name, cx)
                                .into_any_element(),
                        }),
                    )
                    .into_any_element()
            } else {
                let mut panel = Space::new().vertical().gap_lg().child(header);
                if let Some(selected_demo) = selected_demo {
                    panel = panel.child(selected_demo);
                } else {
                    panel = panel.child(self.render_demo_loading_panel(selected_entry.name, cx));
                }
                panel.into_any_element()
            }
        } else {
            Paragraph::with_text(locales::gallery::no_entry).into_any_element()
        };

        let content = if fill_demo {
            let theme = &cx.global::<Config>().theme;
            div()
                .id("gallery-filling-demo")
                .debug_selector(|| "gallery-filling-demo".into())
                .flex_1()
                .min_h_0()
                .w_full()
                .p_4()
                .bg(theme.neutral.card)
                .border_1()
                .border_color(theme.neutral.border)
                .rounded(px(theme.radius.md))
                .overflow_hidden()
                .child(content_body)
                .into_any_element()
        } else {
            Card::new(content_body)
                .no_shadow()
                .no_shrink()
                .into_any_element()
        };

        liora_components::message::render_messages(cx);
        liora_components::notification::render_notifications(cx);
        liora_components::image::render_image_preview(_window, cx);
        liora_core::render_active_tooltip_in_window(_window, cx);
        liora_core::render_active_popover_in_window(_window, cx);
        liora_core::render_active_modal_in_window(_window, cx);
        liora_core::render_active_drawer_in_window(_window, cx);

        let gallery = cx.entity();
        let header = div()
            .w_full()
            .min_h(px(112.0))
            .py_2()
            .flex()
            .flex_col()
            .gap_2()
            .child(gallery_fallback_menu_bar(cx, gallery))
            .child(header_main);

        let mut shell = Container::new()
            .header(header)
            .header_height_auto()
            .aside(
                Sidebar::new()
                    .id("gallery-sidebar")
                    .expanded_width(px(280.0))
                    .scrollable()
                    .header(div().w_full().p_2().child(self.nav_filter.clone()))
                    .child(nav_menu),
            )
            .aside_passthrough()
            .main_padding_xl()
            .child(content)
            .footer(self.render_status_bar(selected_label, cx))
            .footer_height(px(38.0))
            .overlay(PortalLayer);
        if !fill_demo {
            shell = shell.main_scroll();
        }

        AppWindowFrame::new(tr(cx, locales::gallery::window_title), shell)
            .titlebar(gallery_titlebar())
            .mode(self.frame_mode)
            .on_close(request_gallery_window_close)
    }
}

impl Gallery {
    fn set_frame_mode(&mut self, mode: WindowFrameMode, cx: &mut Context<Self>) -> WindowFrameMode {
        let previous = self.frame_mode;
        self.frame_mode = mode;
        self.frame_mode_switch
            .update(cx, |switch, cx| switch.set_checked(mode.is_custom(), cx));
        cx.notify();
        previous
    }

    fn render_status_bar(
        &self,
        selected_label: String,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();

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
                                img(gallery_status_bar_icon(
                                    self.updater_status.status_bar_icon(),
                                ))
                                .size(px(22.0)),
                            ),
                    )
                    .child(Text::new(self.updater_status.label(cx)).sm().nowrap()),
            )
            .child(
                Space::new()
                    .gap_sm()
                    .child(
                        Text::new(selected_label)
                            .sm()
                            .text_color(theme.neutral.text_3)
                            .nowrap(),
                    )
                    .child(
                        Tag::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                            .small()
                            .round(true),
                    ),
            )
    }

    fn gallery_nav_menu(
        &mut self,
        selected: usize,
        cx: &mut Context<Self>,
    ) -> gpui::Entity<NavigationMenu> {
        let active_id = gallery_nav_item_id(selected);

        if let Some(nav_menu) = &self.nav_menu {
            cx.update_entity(nav_menu, |menu, cx| {
                menu.set_active_index(active_id, cx);
            });
            return nav_menu.clone();
        }

        let items = gallery_nav_menu_items(&self.nav_index, &self.nav_query, cx);
        let gallery = cx.entity().downgrade();
        let nav_menu = cx.new(|_cx| {
            NavigationMenu::new()
                .id("gallery-nav-menu")
                .mode(NavigationMenuMode::Vertical)
                .default_active(active_id)
                .with_items(items)
                .on_select(move |id, _window, cx| {
                    let Some(entry_index) = gallery_nav_index_from_id(&id) else {
                        return;
                    };
                    let _ = gallery.update(cx, |gallery, cx| {
                        if gallery.selected != entry_index {
                            gallery.selected = entry_index;
                            cx.notify();
                        }
                    });
                })
        });
        self.nav_menu = Some(nav_menu.clone());
        nav_menu
    }

    fn selected_demo(&mut self, selected: usize, cx: &mut Context<Self>) -> Option<AnyView> {
        let Some(entry) = self.entries.get(selected).copied() else {
            self.clear_active_demo();
            return None;
        };
        if self.active_demo_index == Some(selected) {
            self.pending_demo_index = None;
            return self.active_demo.clone();
        }

        if self.pending_demo_index != Some(selected) {
            self.active_demo_index = None;
            self.active_demo = None;
            self.pending_demo_index = Some(selected);
            let gallery = cx.entity().clone();
            cx.spawn(async move |_gallery, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(1))
                    .await;
                let _ = gallery.update(cx, |gallery, cx| {
                    if gallery.selected != selected || gallery.pending_demo_index != Some(selected)
                    {
                        return;
                    }
                    gallery.active_demo = Some((entry.render)(cx));
                    gallery.active_demo_index = Some(selected);
                    gallery.pending_demo_index = None;
                    cx.notify();
                });
            })
            .detach();
        }

        None
    }

    fn clear_active_demo(&mut self) {
        self.active_demo_index = None;
        self.active_demo = None;
        self.pending_demo_index = None;
    }

    fn render_demo_loading_panel(
        &self,
        selected_name: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();

        div()
            .flex()
            .items_center()
            .justify_center()
            .w_full()
            .min_h(px(180.0))
            .gap_3()
            .text_color(theme.neutral.text_3)
            .child(Spinner::new().small().color(theme.primary.base))
            .child(
                Text::new(
                    locale_template(cx, locales::gallery::loading_demo)
                        .replace("{name}", selected_name),
                )
                .sm(),
            )
    }

    fn set_nav_query_deferred(&mut self, query: String, cx: &mut Context<Self>) {
        if self.nav_query == query {
            return;
        }
        self.nav_query = query;

        if self.nav_refresh_pending {
            return;
        }
        self.nav_refresh_pending = true;
        cx.spawn(async move |gallery, cx| {
            // Coalesce bursts of keystrokes into one menu rebuild. The input
            // entity still updates immediately; the filtered navigation tree
            // refreshes on the next executor turn without an artificial frame
            // delay in the visible search field.
            cx.background_executor()
                .timer(Duration::from_millis(0))
                .await;
            let _ = gallery.update(cx, |gallery, cx| {
                gallery.nav_refresh_pending = false;
                gallery.refresh_nav_menu_for_current_query(cx);
            });
        })
        .detach();
    }

    fn refresh_nav_menu_for_current_query(&mut self, cx: &mut Context<Self>) {
        let items = gallery_nav_menu_items(&self.nav_index, &self.nav_query, cx);
        let active_id = gallery_nav_item_id(self.selected);
        if let Some(nav_menu) = &self.nav_menu {
            cx.update_entity(nav_menu, |menu, cx| {
                menu.set_items(items, cx);
                menu.set_active_index(active_id, cx);
            });
        } else {
            cx.notify();
        }
    }

    fn render_about_panel(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let gallery = cx.entity().clone();
        let busy = self.updater_status.is_busy();
        let can_install = !busy && self.install_plan.is_some();

        Space::new()
            .vertical()
            .gap_lg()
            .child(
                Space::new()
                    .vertical()
                    .gap_xs()
                    .child(Title::new(locales::gallery::about_title).h3())
                    .child(Paragraph::with_text(locales::gallery::about_body)),
            )
            .child(
                Space::new()
                    .gap_sm()
                    .wrap()
                    .child(
                        Tag::new(
                            locale_template(cx, locales::gallery::version)
                                .replace("{version}", env!("CARGO_PKG_VERSION")),
                        )
                        .success()
                        .round(true),
                    )
                    .child(Tag::new(locales::gallery::pure_rust_gpui).round(true))
                    .child(Tag::new(localized_platform_label(cx)).round(true)),
            )
            .child(Paragraph::with_text(tr(
                cx,
                locales::gallery::update_channel,
            )))
            .child(
                Card::new(
                    Space::new()
                        .vertical()
                        .gap_md()
                        .child(Title::new(locales::gallery::validates_title).h4())
                        .child(Paragraph::with_text(tr(
                            cx,
                            locales::gallery::validates_body,
                        )))
                        .child(
                            Space::new()
                                .gap_sm()
                                .wrap()
                                .child(Tag::new(locales::gallery::tag_dogfooding).round(true))
                                .child(Tag::new(locales::gallery::tag_theme_parity).round(true))
                                .child(Tag::new(locales::gallery::tag_installer_assets).round(true))
                                .child(Tag::new(locales::gallery::tag_no_webview).round(true)),
                        ),
                )
                .no_shadow(),
            )
            .child(
                Card::new(
                    Space::new()
                        .vertical()
                        .gap_md()
                        .child(Title::new(locales::gallery::contract_title).h4())
                        .child(Paragraph::with_text(tr(
                            cx,
                            locales::gallery::contract_body,
                        )))
                        .child(
                            Space::new()
                                .gap_sm()
                                .wrap()
                                .child(Tag::new(locales::gallery::tag_components_first).round(true))
                                .child(Tag::new(locales::gallery::tag_official_gpui).round(true))
                                .child(Tag::new(locales::gallery::tag_readme_sync).round(true)),
                        ),
                )
                .no_shadow(),
            )
            .child(
                Card::new(
                    Space::new()
                        .vertical()
                        .gap_md()
                        .child(
                            Text::new(self.updater_status.label(cx))
                                .text_color(self.updater_status.label_color(&theme))
                                .bold(),
                        )
                        .child(
                            Space::new()
                                .gap_sm()
                                .wrap()
                                .child(
                                    Button::new(locales::gallery::check_updates)
                                        .primary()
                                        .disabled(busy)
                                        .on_click({
                                            let gallery = gallery.clone();
                                            move |_, _window, cx| {
                                                check_gallery_update(gallery.clone(), cx)
                                            }
                                        }),
                                )
                                .child(
                                    Button::new(locales::gallery::download_update)
                                        .disabled(busy)
                                        .on_click({
                                            let gallery = gallery.clone();
                                            move |_, _window, cx| {
                                                download_gallery_update(gallery.clone(), cx)
                                            }
                                        }),
                                )
                                .child(
                                    Button::new(locales::gallery::install_update)
                                        .disabled(!can_install)
                                        .on_click({
                                            let gallery = gallery.clone();
                                            move |_, _window, cx| {
                                                install_gallery_update(gallery.clone(), cx)
                                            }
                                        }),
                                ),
                        ),
                )
                .no_shadow(),
            )
    }

    fn wire_shell_controls(&self, cx: &mut Context<Self>) {
        let gallery = cx.entity().clone();
        cx.update_entity(&self.nav_filter, |input, _cx| {
            input.set_on_change({
                let gallery = gallery.clone();
                move |value, cx| {
                    let query = value.trim().to_lowercase();
                    let _ = gallery.update(cx, |gallery, cx| {
                        gallery.set_nav_query_deferred(query, cx);
                    });
                }
            });
        });

        let gallery = cx.entity().clone();
        cx.update_entity(&self.theme_mode_segmented, |segmented, _cx| {
            segmented.set_on_change(move |value, window, cx| {
                let Some(mode) = ThemeMode::from_value(value.as_ref()) else {
                    return;
                };
                apply_theme_mode(window, cx, mode);
                let _ = gallery.update(cx, |gallery, cx| {
                    gallery.theme_mode = mode;
                    cx.notify();
                });
                toast_info!(
                    "{}",
                    locale_template(cx, locales::gallery::theme_switched)
                        .replace("{mode}", &theme_mode_label(cx, mode))
                );
            });
        });

        cx.update_entity(&self.locale_segmented, |segmented, cx| {
            segmented.set_options(locale_segmented_options(cx));
        });

        let gallery = cx.entity().clone();
        cx.update_entity(&self.locale_segmented, |segmented, _cx| {
            segmented.set_on_change(move |value, window, cx| {
                if apply_locale(window, cx, value.as_ref()).is_ok() {
                    let gallery = gallery.clone();
                    window.defer(cx, move |_window, cx| {
                        let _ = gallery.update(cx, |gallery, cx| {
                            cx.update_entity(&gallery.locale_segmented, |segmented, cx| {
                                segmented.set_options(locale_segmented_options(cx));
                            });
                            cx.update_entity(&gallery.theme_mode_segmented, |segmented, cx| {
                                segmented.set_options(theme_mode_segmented_options(cx));
                            });
                            cx.update_entity(&gallery.nav_filter, |input, cx| {
                                input.set_placeholder(
                                    tr(cx, locales::gallery::search_placeholder),
                                    cx,
                                );
                            });
                            gallery.nav_index = gallery_nav_index(&gallery.entries, cx);
                            gallery.refresh_nav_menu_for_current_query(cx);
                            register_gallery_system_menus(cx);
                            if cx.has_global::<GalleryTrayState>() {
                                let active_icon = cx
                                    .has_global::<TrayControlCenter>()
                                    .then(|| {
                                        cx.global::<TrayControlCenter>().state.active_icon.clone()
                                    })
                                    .unwrap_or_else(|| "default".into());
                                let tooltip = localized_tray_tooltip(cx, &active_icon);
                                let _ = cx
                                    .global_mut::<GalleryTrayState>()
                                    .tray
                                    .set_tooltip(Some(&tooltip));
                            }
                            cx.notify();
                        });
                        toast_info!("{}", tr(cx, locales::language::switched));
                    });
                }
            });
        });

        cx.update_entity(&self.frame_mode_switch, |switch, _cx| {
            switch.set_on_change(move |enabled, window, cx| {
                let mode = WindowFrameMode::from_custom(enabled);
                set_gallery_frame_mode(mode, window, cx);
            });
        });
    }
}

fn check_gallery_update(gallery: gpui::Entity<Gallery>, cx: &mut App) {
    if gallery.read(cx).updater_status.is_busy() {
        return;
    }
    let _ = gallery.update(cx, |gallery, cx| {
        gallery.updater_status = UpdatePanelStatus::Checking;
        gallery.install_plan = None;
        cx.notify();
    });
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
                let _ = gallery.update(cx, |gallery, cx| {
                    gallery.updater_status = match result {
                        Ok(None) => UpdatePanelStatus::UpToDate(env!("CARGO_PKG_VERSION").into()),
                        Ok(Some(release)) => UpdatePanelStatus::Available(release.tag),
                        Err(error) => UpdatePanelStatus::Error(error.to_string()),
                    };
                    cx.notify();
                });
            });
        })
        .detach();
}

fn download_gallery_update(gallery: gpui::Entity<Gallery>, cx: &mut App) {
    if gallery.read(cx).updater_status.is_busy() {
        return;
    }
    let _ = gallery.update(cx, |gallery, cx| {
        gallery.updater_status = UpdatePanelStatus::Downloading("latest".into());
        gallery.install_plan = None;
        cx.notify();
    });
    let async_cx = cx.to_async();
    let executor = cx.background_executor().clone();
    cx.foreground_executor()
        .spawn(async move {
            let result = executor
                .spawn(async move { download_gallery_update_sync(&liora_updater()) })
                .await;
            let _ = async_cx.update(move |cx| {
                let _ = gallery.update(cx, |gallery, cx| {
                    match result {
                        Ok(Some((version, plan))) => {
                            gallery.install_plan = Some(plan);
                            gallery.updater_status = UpdatePanelStatus::Downloaded(version);
                        }
                        Ok(None) => {
                            gallery.updater_status =
                                UpdatePanelStatus::UpToDate(env!("CARGO_PKG_VERSION").into());
                        }
                        Err(error) => {
                            gallery.updater_status = UpdatePanelStatus::Error(error.to_string())
                        }
                    }
                    cx.notify();
                });
            });
        })
        .detach();
}

fn install_gallery_update(gallery: gpui::Entity<Gallery>, cx: &mut App) {
    if gallery.read(cx).updater_status.is_busy() {
        return;
    }
    let _ = gallery.update(cx, |gallery, cx| {
        let Some(plan) = &gallery.install_plan else {
            gallery.updater_status = UpdatePanelStatus::Error(
                tr(cx, locales::update_status::download_first).to_string(),
            );
            cx.notify();
            return;
        };
        let description = install_plan_description(plan);
        let result = match &plan.action {
            InstallAction::RunExecutable { program, args } => {
                Command::new(program).args(args).spawn()
            }
            InstallAction::OpenWithSystem { program, args } => {
                Command::new(program).args(args).spawn()
            }
            InstallAction::Manual { .. } => {
                gallery.updater_status = UpdatePanelStatus::ManualInstall(description);
                cx.notify();
                return;
            }
        };
        match result {
            Ok(mut child) => {
                cx.background_executor()
                    .spawn(async move {
                        if let Err(error) = child.wait() {
                            eprintln!("failed to reap Liora Gallery update command: {error}");
                        }
                    })
                    .detach();
                gallery.updater_status = UpdatePanelStatus::Installing(description);
            }
            Err(error) => gallery.updater_status = UpdatePanelStatus::Error(error.to_string()),
        }
        cx.notify();
    });
}

const GALLERY_UPDATE_APP: &str = "liora-gallery";

fn liora_updater() -> Updater {
    Updater::new("yhyzgn", "liora")
}

fn gallery_asset_selector(platform: Platform) -> AssetSelector {
    let priority = match platform {
        Platform::LinuxX64 => [
            AssetKind::Installer,
            AssetKind::PortableArchive,
            AssetKind::RawExecutable,
        ]
        .as_slice()
        .to_vec(),
        Platform::MacosArm64 | Platform::WindowsX64 => {
            [AssetKind::Installer, AssetKind::RawExecutable]
                .as_slice()
                .to_vec()
        }
    };
    AssetSelector::for_platform(platform)
        .matching_prefix(GALLERY_UPDATE_APP)
        .kind_priority(priority)
}

fn update_cache_dir(app: &str) -> Result<std::path::PathBuf, liora_updater::UpdaterError> {
    let base = std::env::var_os("LIORA_UPDATE_CACHE").map(std::path::PathBuf::from);
    liora_updater::private_update_cache_dir(app, env!("CARGO_PKG_VERSION"), base.as_deref())
}

fn download_gallery_update_sync(
    updater: &Updater,
) -> Result<Option<(String, InstallPlan)>, liora_updater::UpdaterError> {
    let Some(platform) = Platform::current() else {
        return Ok(None);
    };
    let request = UpdateRequest::new(
        GALLERY_UPDATE_APP,
        format!("v{}", env!("CARGO_PKG_VERSION")),
        platform,
        update_cache_dir(GALLERY_UPDATE_APP)?,
    )
    .selector(gallery_asset_selector(platform));
    let Some(update) = updater.prepare_update(&request)? else {
        return Ok(None);
    };
    Ok(Some((update.release.tag, update.install_plan)))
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
        .id("gallery-locale")
        .value(current_locale(cx).as_str())
}

fn locale_segmented_options(_cx: &App) -> Vec<SegmentedOption> {
    vec![
        SegmentedOption::new(locales::language::zh_cn, "zh-CN"),
        SegmentedOption::new(locales::language::en_us, "en-US"),
    ]
}

fn theme_mode_segmented(mode: ThemeMode, cx: &App) -> Segmented {
    Segmented::new(theme_mode_segmented_options(cx))
        .id("gallery-theme-mode")
        .value(mode.value())
}

fn theme_mode_segmented_options(cx: &impl liora_core::LocalesContext) -> Vec<SegmentedOption> {
    vec![
        SegmentedOption::new(
            tr(cx, locales::theme_mode::system),
            ThemeMode::System.value(),
        ),
        SegmentedOption::new(locales::theme_mode::light, ThemeMode::Light.value()),
        SegmentedOption::new(locales::theme_mode::dark, ThemeMode::Dark.value()),
    ]
}

fn gallery_nav_index(
    entries: &[demos::DemoEntry],
    cx: &impl liora_core::LocalesContext,
) -> Vec<GalleryNavEntry> {
    entries
        .iter()
        .enumerate()
        .map(|(_index, entry)| GalleryNavEntry {
            label: entry.name.into(),
            search_text: format!("{} {}", entry.name, entry.description).to_lowercase(),
        })
        .chain(std::iter::once(GalleryNavEntry {
            label: tr(cx, locales::gallery::about_nav),
            search_text: tr(cx, locales::gallery::about_search).to_string(),
        }))
        .collect()
}

/// Builds the visible in-window menu bar used by the custom Gallery titlebar.
fn gallery_titlebar() -> TitleBar {
    TitleBar::new()
        .title("Liora UI Gallery")
        .subtitle("Native component gallery")
}

/// Builds the in-window fallback menu bar that mirrors the registered GPUI platform menu.
///
/// `Menu::register` delegates to GPUI/OS integration, but that platform menu
/// is not guaranteed to be visible inside a Linux/Windows application window.
/// Gallery renders this fallback in the content header so both system-frame and
/// custom-frame modes demonstrate the same command structure.
fn gallery_fallback_menu_bar(
    cx: &impl liora_core::LocalesContext,
    gallery: gpui::Entity<Gallery>,
) -> MenuBar {
    MenuBar::new([
        Menu::new(locales::menu::file)
            .perform_builtin_actions(false)
            .item(MenuItem::quit()),
        Menu::new(locales::menu::edit)
            .perform_builtin_actions(false)
            .item(MenuItem::cut())
            .item(MenuItem::copy())
            .item(MenuItem::paste())
            .item(MenuItem::separator())
            .item(MenuItem::select_all()),
        Menu::new(locales::menu::view)
            .perform_builtin_actions(false)
            .item(MenuItem::action(
                liora_components::MenuAction::ZoomIn,
                "Zoom In",
            ))
            .item(MenuItem::action(
                liora_components::MenuAction::ZoomOut,
                "Zoom Out",
            ))
            .item(MenuItem::action(
                liora_components::MenuAction::ZoomReset,
                "Reset Zoom",
            )),
        Menu::new(locales::menu::help)
            .perform_builtin_actions(false)
            .item(MenuItem::open_url(
                tr(cx, locales::menu::github),
                GITHUB_REPOSITORY_URL,
            ))
            .item(MenuItem::new(
                "about-gallery",
                tr(cx, locales::menu::about_gallery),
            )),
    ])
    .perform_builtin_actions(false)
    .on_select(move |action, item, window, cx| {
        if let Some(edit) = gallery_input_edit_action(item.os_action) {
            window.dispatch_action(edit, cx);
            return;
        }
        if matches!(
            action,
            liora_components::MenuAction::ZoomIn
                | liora_components::MenuAction::ZoomOut
                | liora_components::MenuAction::ZoomReset
                | liora_components::MenuAction::Quit
        ) || matches!(&action, liora_components::MenuAction::OpenUrl(url) if url.as_ref() == GITHUB_REPOSITORY_URL)
        {
            action.perform(window, cx);
        } else if matches!(
            &action,
            liora_components::MenuAction::Custom(id) if id.as_ref() == "about-gallery"
        ) {
            select_gallery_about(&gallery, cx);
        }
    })
}

fn select_gallery_about(gallery: &gpui::Entity<Gallery>, cx: &mut App) {
    gallery.update(cx, |gallery, cx| {
        let about_index = gallery.entries.len();
        if gallery.selected != about_index {
            gallery.selected = about_index;
            cx.notify();
        }
    });
}

fn default_gallery_selection(entries: &[demos::DemoEntry]) -> usize {
    entries.len()
}

fn gallery_nav_visible_indices(index: &[GalleryNavEntry], query: &str) -> Vec<usize> {
    index
        .iter()
        .enumerate()
        .filter_map(|(idx, entry)| {
            (query.is_empty() || entry.search_text.contains(query)).then_some(idx)
        })
        .collect()
}

fn gallery_nav_item_id(index: usize) -> SharedString {
    format!("gallery-nav-{index}").into()
}

fn gallery_nav_index_from_id(id: &str) -> Option<usize> {
    id.strip_prefix("gallery-nav-")?.parse().ok()
}

fn gallery_category_name(
    category: category::Category,
    cx: &impl liora_core::LocalesContext,
) -> String {
    match category {
        category::Category::About => tr(cx, locales::category::about).to_string(),
        category::Category::IconLibrary => tr(cx, locales::category::icon_library).to_string(),
        category::Category::WindowLayout => tr(cx, locales::category::window_layout).to_string(),
        category::Category::Control => tr(cx, locales::category::control).to_string(),
    }
}

fn gallery_nav_menu_items(
    index: &[GalleryNavEntry],
    query: &str,
    cx: &impl liora_core::LocalesContext,
) -> Vec<NavigationMenuNode> {
    let mut visible = gallery_nav_visible_indices(index, query);
    if visible.is_empty() {
        return vec![NavigationMenuNode::Item(
            liora_components::NavigationMenuItem {
                id: "gallery-nav-empty".into(),
                label: tr(cx, locales::gallery::no_matches),
                icon: None,
            },
        )];
    }

    visible.sort_by(|left, right| {
        let left_entry = &index[*left];
        let right_entry = &index[*right];
        let left_category = category::category_for(left_entry.label.as_ref());
        let right_category = category::category_for(right_entry.label.as_ref());
        left_category
            .order()
            .cmp(&right_category.order())
            .then_with(|| {
                category::component_key(left_entry.label.as_ref())
                    .cmp(category::component_key(right_entry.label.as_ref()))
            })
            .then_with(|| left.cmp(right))
    });

    let mut groups: Vec<NavigationMenuNode> = Vec::new();
    for group_category in category::Category::ALL {
        let children = visible
            .iter()
            .filter_map(|entry_index| {
                let entry = index.get(*entry_index)?;
                (category::category_for(entry.label.as_ref()) == *group_category).then(|| {
                    NavigationMenuNode::Item(liora_components::NavigationMenuItem {
                        id: gallery_nav_item_id(*entry_index),
                        label: entry.label.clone(),
                        icon: None,
                    })
                })
            })
            .collect::<Vec<_>>();

        if !children.is_empty() {
            groups.push(NavigationMenuNode::Group(
                liora_components::NavigationMenuGroup {
                    title: gallery_category_name(*group_category, cx).into(),
                    children,
                },
            ));
        }
    }

    groups
}

#[cfg(test)]
mod shell_regression_tests {
    #[gpui::test]
    fn help_about_registered_action_selects_existing_page(cx: &mut gpui::TestAppContext) {
        use gpui::OwnedMenuItem;

        let gallery = updater_test_gallery(cx);
        for locale in ["en-US", "zh-CN"] {
            let action = cx.update(|cx| {
                liora_core::set_locale(cx, locale).unwrap();
                gallery.update(cx, |gallery, _| gallery.selected = 0);
                super::register_gallery_system_menus(cx);
                super::register_gallery_system_menus(cx);
                let label = liora_core::tr(cx, super::locales::menu::about_gallery);
                cx.get_menus()
                    .into_iter()
                    .flatten()
                    .flat_map(|menu| menu.items)
                    .find_map(|item| match item {
                        OwnedMenuItem::Action { name, action, .. } if name == label => Some(action),
                        _ => None,
                    })
                    .expect("registered About menu item")
            });
            cx.update(|cx| cx.dispatch_action(action.as_ref()));
            cx.run_until_parked();
            cx.read(|cx| {
                let gallery = gallery.read(cx);
                assert_eq!(gallery.selected, gallery.entries.len());
                assert!(gallery.active_demo.is_none());
                assert!(gallery.nav_filter.read(cx).value().is_empty());
            });
        }
    }

    #[test]
    fn help_github_registered_action_opens_canonical_url() -> Result<(), Box<dyn std::error::Error>>
    {
        use gpui::{OwnedMenuItem, TestAppContext};

        let app = TestAppContext::single();
        app.update(|cx| super::init_liora_with_options(cx, super::gallery_liora_options()));
        for (locale, label) in [
            ("en-US", "Liora on GitHub"),
            ("zh-CN", "在 GitHub 查看 Liora"),
        ] {
            app.update(|cx| -> Result<(), Box<dyn std::error::Error>> {
                liora_core::set_locale(cx, locale)?;
                super::register_gallery_system_menus(cx);
                super::register_gallery_system_menus(cx);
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

    #[test]
    fn help_github_fallback_closes_and_reopens() -> Result<(), Box<dyn std::error::Error>> {
        use gpui::{
            Context, IntoElement, Render, TestAppContext, VisualTestContext, Window, div, point,
            prelude::*, px,
        };

        struct HelpWindow {
            gallery: gpui::Entity<super::Gallery>,
        }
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
                            .debug_selector(|| "help-bar".into())
                            .child(super::gallery_fallback_menu_bar(cx, self.gallery.clone())),
                    )
                    .child(liora_components::PortalLayer)
            }
        }

        let mut app = TestAppContext::single();
        let gallery = updater_test_gallery(&mut app);
        app.update(|cx| -> Result<(), Box<dyn std::error::Error>> {
            liora_core::set_locale(cx, "en-US")?;
            super::register_gallery_system_menus(cx);
            Ok(())
        })?;
        let window_gallery = gallery.clone();
        let handle = app.add_window(move |_, _| HelpWindow {
            gallery: window_gallery,
        });
        let mut window = VisualTestContext::from_window(handle.into(), &mut app);
        window.update(|window, cx| {
            window.activate_window();
            window.draw(cx).clear(cx);
        });
        let bar = window
            .debug_bounds("help-bar")
            .ok_or_else(|| std::io::Error::other("missing Help bar bounds"))?;
        let trigger = point(bar.left() + bar.size.width * 0.875, bar.center().y);
        assert!(window.opened_url().is_none());
        for _ in 0..2 {
            window.simulate_click(trigger, gpui::Modifiers::none());
            window.update(|window, cx| {
                assert_eq!(cx.global::<liora_core::ActivePopover>().0.len(), 1);
                window.draw(cx).clear(cx);
            });
            window.simulate_click(
                point(trigger.x + px(20.0), bar.bottom() + px(24.0)),
                gpui::Modifiers::none(),
            );
            window.run_until_parked();
            assert_eq!(
                window.opened_url().as_deref(),
                Some("https://github.com/yhyzgn/liora")
            );
            window.update(|_, cx| assert!(cx.global::<liora_core::ActivePopover>().0.is_empty()));
        }
        app.quit();
        Ok(())
    }

    #[gpui::test]
    fn fallback_menu_zoom_and_edit_preserve_navigation_and_input(cx: &mut gpui::TestAppContext) {
        use gpui::{
            Context, Focusable, IntoElement, OwnedMenuItem, Render, VisualTestContext, Window, div,
            point, prelude::*, px,
        };

        fn press(window: &mut VisualTestContext, key: &str) {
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

        struct MenuWindow {
            input: gpui::Entity<liora_components::Input>,
            gallery: gpui::Entity<super::Gallery>,
        }
        impl Render for MenuWindow {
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
                            .debug_selector(|| "zoom-menu-bar".into())
                            .child(super::gallery_fallback_menu_bar(cx, self.gallery.clone())),
                    )
                    .child(self.input.clone())
                    .child(liora_components::PortalLayer)
            }
        }

        let gallery = updater_test_gallery(cx);
        let input = gallery.update(cx, |gallery, cx| {
            gallery.selected = 1;
            gallery.nav_query = "Input".into();
            gallery
                .nav_filter
                .update(cx, |input, cx| input.set_value("Input", cx));
            gallery.nav_filter.clone()
        });
        cx.update(|cx| liora_core::set_locale(cx, "en-US").unwrap());
        let menu_gallery = gallery.clone();
        let target = cx.add_window(move |_, _| MenuWindow {
            input,
            gallery: menu_gallery,
        });
        let mut target_window = VisualTestContext::from_window(target.into(), cx);
        target_window.update(|window, cx| {
            window.set_rem_size(px(16.0));
            window.activate_window();
            window.draw(cx).clear(cx);
        });

        for (row, before, expected) in [(0, 16.0, 17.0), (1, 17.0, 16.0), (2, 21.0, 16.0)] {
            target_window.update(|window, cx| {
                window.set_rem_size(px(before));
                window.draw(cx).clear(cx);
            });
            let bar = target_window.debug_bounds("zoom-menu-bar").unwrap();
            // English File/Edit/View/Help have four compact triggers; View is the third.
            target_window.simulate_click(
                point(bar.left() + bar.size.width * 0.625, bar.center().y),
                gpui::Modifiers::none(),
            );
            target_window.update(|window, cx| {
                assert_eq!(cx.global::<liora_core::ActivePopover>().0.len(), 1);
                window.draw(cx).clear(cx);
            });
            press(&mut target_window, "home");
            for _ in 0..row {
                press(&mut target_window, "down");
            }
            press(&mut target_window, "enter");
            target_window.run_until_parked();
            target_window.update(|window, cx| {
                assert_eq!(window.rem_size(), px(expected));
                assert!(cx.global::<liora_core::ActivePopover>().0.is_empty());
                let gallery = gallery.read(cx);
                assert_eq!(gallery.selected, 1);
                assert_eq!(gallery.nav_query, "Input");
                assert_eq!(gallery.nav_filter.read(cx).value().as_ref(), "Input");
            });
        }

        for registered in [false, true] {
            target_window.update(|_, cx| {
                super::register_gallery_system_menus(cx);
                cx.write_to_clipboard(gpui::ClipboardItem::new_string("unchanged".into()));
            });
            for (row, os_action, expected_value, expected_clipboard) in [
                (3, gpui::OsAction::SelectAll, "Input", "unchanged"),
                (1, gpui::OsAction::Copy, "Input", "Input"),
                (0, gpui::OsAction::Cut, "", "Input"),
                (2, gpui::OsAction::Paste, "Input", "Input"),
            ] {
                target_window.update(|window, cx| {
                    let input = gallery.read(cx).nav_filter.clone();
                    window.focus(&input.read(cx).focus_handle(cx), cx);
                    window.draw(cx).clear(cx);
                    assert!(input.read(cx).focus_handle(cx).is_focused(window));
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
                            .expect("registered edit action")
                    });
                    cx.update(|cx| cx.dispatch_action(action.as_ref()));
                } else {
                    let bar = target_window.debug_bounds("zoom-menu-bar").unwrap();
                    target_window.simulate_click(
                        point(bar.left() + bar.size.width * 0.375, bar.center().y),
                        gpui::Modifiers::none(),
                    );
                    target_window.update(|window, cx| {
                        assert_eq!(cx.global::<liora_core::ActivePopover>().0.len(), 1);
                        window.draw(cx).clear(cx);
                    });
                    press(&mut target_window, "home");
                    for _ in 0..row {
                        press(&mut target_window, "down");
                    }
                    press(&mut target_window, "enter");
                }
                target_window.run_until_parked();
                target_window.update(|window, cx| {
                    let input = &gallery.read(cx).nav_filter;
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

    #[gpui::test]
    fn system_menu_zoom_changes_only_the_active_window(cx: &mut gpui::TestAppContext) {
        use gpui::{
            Context, EmptyView, Focusable, IntoElement, OwnedMenuItem, Render, VisualTestContext,
            Window, div, prelude::*, px, rems,
        };

        struct ZoomWindow {
            input: gpui::Entity<liora_components::Input>,
        }
        impl Render for ZoomWindow {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .debug_selector(|| "zoom-rem-probe".into())
                            .w(rems(2.0))
                            .h(px(1.0)),
                    )
                    .child(self.input.clone())
            }
        }

        cx.update(|cx| super::init_liora_with_options(cx, super::gallery_liora_options()));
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

        for (locale, labels) in [
            ("en-US", ["Zoom In", "Zoom Out", "Reset Zoom"]),
            ("zh-CN", ["放大", "缩小", "重置缩放"]),
        ] {
            cx.update(|cx| {
                liora_core::set_locale(cx, locale).unwrap();
                // Locale refresh replaces descriptors, not action listeners.
                super::register_gallery_system_menus(cx);
                super::register_gallery_system_menus(cx);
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

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn updater_failed_download_cannot_install_a_previous_plan() {
        const CHILD: &str = "LIORA_UPDATE_STATE_FAILURE_CHILD";
        if std::env::var_os(CHILD).is_some() {
            let mut cx = gpui::TestAppContext::single();
            let view = updater_test_gallery(&mut cx);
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
                view.update(cx, |view, _| {
                    view.install_plan = Some(plan);
                    view.updater_status = super::UpdatePanelStatus::Downloaded("old".into());
                });
                super::download_gallery_update(view.clone(), cx);
            });
            cx.run_until_parked();
            cx.update(|cx| {
                assert!(
                    matches!(
                        view.read(cx).updater_status,
                        super::UpdatePanelStatus::Error(_)
                    ),
                    "actual rejected cache must finish the asynchronous download with an error"
                );
                assert!(
                    view.read(cx).install_plan.is_none(),
                    "a failed download must not resurrect the old plan"
                );
                super::install_gallery_update(view.clone(), cx);
                assert!(
                    matches!(
                        view.read(cx).updater_status,
                        super::UpdatePanelStatus::Error(_)
                    ),
                    "install cannot execute the previous plan after failure"
                );
            });
            cx.quit();
            return;
        }
        use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
        let root = liora_updater::private_update_cache_dir(
            "liora-gallery-state-tests",
            env!("CARGO_PKG_VERSION"),
            None,
        )
        .unwrap();
        let base = root.join(format!("failure-{}", std::process::id()));
        std::fs::DirBuilder::new()
            .mode(0o700)
            .create(&base)
            .unwrap();
        std::fs::set_permissions(&base, std::fs::Permissions::from_mode(0o777)).unwrap();
        let result = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "shell_regression_tests::updater_failed_download_cannot_install_a_previous_plan",
                "--nocapture",
            ])
            .env(CHILD, "1")
            .env("LIORA_UPDATE_CACHE", &base)
            .output()
            .unwrap();
        std::fs::remove_dir(&base).unwrap();
        assert!(
            result.status.success(),
            "{}{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
    }

    fn updater_test_gallery(cx: &mut gpui::TestAppContext) -> gpui::Entity<super::Gallery> {
        cx.update(|cx| super::init_liora_with_options(cx, super::gallery_liora_options()));
        let handle = cx.update(|cx| super::open_gallery_window(cx).unwrap());
        handle
            .update(cx, |root, _, _| root.downcast::<super::Gallery>().unwrap())
            .unwrap()
    }

    #[cfg(target_os = "linux")]
    #[gpui::test]
    fn updater_install_reaps_launched_processes(cx: &mut gpui::TestAppContext) {
        let view = updater_test_gallery(cx);
        let directory =
            std::env::temp_dir().join(format!("liora-gallery-updater-reap-{}", std::process::id()));
        std::fs::create_dir(&directory).unwrap();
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
                view.update(cx, |view, _| view.install_plan = Some(plan));
                super::install_gallery_update(view.clone(), cx);
                assert!(matches!(
                    view.read(cx).updater_status,
                    super::UpdatePanelStatus::Installing(_)
                ));
                assert!(!view.read(cx).updater_status.is_busy());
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
                    Err(error) => panic!("cannot inspect update child: {error}"),
                };
                if std::time::Instant::now() >= deadline {
                    unreaped.push(state);
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        }
        std::fs::remove_dir_all(directory).unwrap();
        cx.update(|cx| {
            assert!(matches!(
                view.read(cx).updater_status,
                super::UpdatePanelStatus::Installing(_)
            ));
            assert!(!view.read(cx).updater_status.is_busy());
        });
        assert!(
            unreaped.is_empty(),
            "unreaped update children: {unreaped:?}"
        );
    }

    #[gpui::test]
    fn updater_install_manual_keeps_instructions_without_launching(cx: &mut gpui::TestAppContext) {
        let view = updater_test_gallery(cx);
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
            view.update(cx, |view, _| {
                view.install_plan = Some(plan);
                view.updater_status = super::UpdatePanelStatus::Downloaded("verified".into());
            });
            super::install_gallery_update(view.clone(), cx);
            let status = &view.read(cx).updater_status;
            assert!(
                !matches!(status, super::UpdatePanelStatus::Installing(_)),
                "manual instructions must not report an installer launch"
            );
            assert!(status.label(cx).contains(&instructions));
            assert!(!status.is_busy());
            assert_ne!(status.status_bar_icon(), "syncing");
        });
    }

    #[test]
    fn updater_install_launch_status_is_not_running_work() {
        let status = super::UpdatePanelStatus::Installing("launched".into());
        assert!(!status.is_busy());
        assert_ne!(status.status_bar_icon(), "syncing");
    }

    #[test]
    fn updater_error_label_uses_the_current_danger_color() {
        let error = super::UpdatePanelStatus::Error("status code 403".into());
        for theme in [liora_theme::Theme::light(), liora_theme::Theme::dark()] {
            assert_eq!(error.label_color(&theme), theme.danger.base);
            assert_ne!(error.label_color(&theme), theme.primary.base);
            assert_eq!(
                super::UpdatePanelStatus::Downloaded("verified".into()).label_color(&theme),
                theme.primary.base,
            );
        }
    }

    #[gpui::test]
    fn updater_download_invalidates_previous_install_plan(cx: &mut gpui::TestAppContext) {
        let view = updater_test_gallery(cx);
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
            view.update(cx, |view, _| {
                view.install_plan = Some(plan);
                view.updater_status = super::UpdatePanelStatus::Downloaded("old".into());
            });
            super::download_gallery_update(view.clone(), cx);
            assert!(
                view.read(cx).install_plan.is_none(),
                "starting a new download must revoke the old plan"
            );
            super::install_gallery_update(view.clone(), cx);
            assert!(
                matches!(
                    view.read(cx).updater_status,
                    super::UpdatePanelStatus::Downloading(_)
                ),
                "install must not replace an in-flight download status"
            );
        });
    }

    #[gpui::test]
    fn updater_in_flight_actions_cannot_replace_each_other(cx: &mut gpui::TestAppContext) {
        let view = updater_test_gallery(cx);
        cx.update(|cx| {
            super::check_gallery_update(view.clone(), cx);
            super::download_gallery_update(view.clone(), cx);
            assert!(
                matches!(
                    view.read(cx).updater_status,
                    super::UpdatePanelStatus::Checking
                ),
                "a download must not overlap the active check"
            );
        });
        cx.update(|cx| {
            view.update(cx, |view, _| view.updater_status = super::UpdatePanelStatus::Downloading("active".into()));
            super::check_gallery_update(view.clone(), cx);
            assert!(matches!(view.read(cx).updater_status, super::UpdatePanelStatus::Downloading(_)),
                "a check must not overlap the active download");
            super::download_gallery_update(view.clone(), cx);
            assert!(matches!(&view.read(cx).updater_status, super::UpdatePanelStatus::Downloading(tag) if tag == "active"),
                "a second download must not replace the active request");
        });
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn unsafe_update_cache_is_rejected_before_network() {
        const CHILD: &str = "LIORA_CACHE_REGRESSION_CHILD";
        if std::env::var_os(CHILD).is_some() {
            let updater = super::liora_updater().with_api_base("http://127.0.0.1:9");
            let result = super::download_gallery_update_sync(&updater);
            assert!(matches!(
                result,
                Err(liora_updater::UpdaterError::Io(error))
                    if error.kind() == std::io::ErrorKind::PermissionDenied
            ));
            return;
        }
        use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
        let root = liora_updater::private_update_cache_dir(
            "liora-gallery-cache-tests",
            env!("CARGO_PKG_VERSION"),
            None,
        )
        .unwrap();
        let mut sequence = 0;
        let base = loop {
            let path = root.join(format!("rejection-{}-{sequence}", std::process::id()));
            match std::fs::DirBuilder::new().mode(0o700).create(&path) {
                Ok(()) => break path,
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => sequence += 1,
                Err(error) => panic!("cannot create owned cache fixture: {error}"),
            }
        };
        std::fs::set_permissions(&base, std::fs::Permissions::from_mode(0o777)).unwrap();
        let result = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "shell_regression_tests::unsafe_update_cache_is_rejected_before_network",
                "--nocapture",
            ])
            .env(CHILD, "1")
            .env("LIORA_UPDATE_CACHE", &base)
            .output()
            .unwrap();
        std::fs::remove_dir_all(&base).unwrap();
        assert!(
            result.status.success(),
            "{}{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(String::from_utf8_lossy(&result.stdout).contains("1 passed; 0 failed"));
    }
    use super::{
        GalleryNavEntry, gallery_nav_index_from_id, gallery_nav_item_id, gallery_nav_menu_items,
        gallery_nav_visible_indices,
    };

    #[gpui::test]
    fn gallery_locale_switch_refreshes_cached_navigation(cx: &mut gpui::TestAppContext) {
        use gpui::{Context, IntoElement, Render, Window, div, prelude::*, px};

        struct NavigationWindow {
            locale: gpui::Entity<liora_components::Segmented>,
            filter: gpui::Entity<liora_components::Input>,
            menu: gpui::Entity<liora_components::NavigationMenu>,
        }
        impl Render for NavigationWindow {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .items_start()
                    .child(
                        div()
                            .flex()
                            .debug_selector(|| "locale-picker".into())
                            .child(self.locale.clone()),
                    )
                    .child(
                        div()
                            .w(px(280.0))
                            .debug_selector(|| "nav-search".into())
                            .child(self.filter.clone()),
                    )
                    .child(
                        div()
                            .w(px(280.0))
                            .h(px(90.0))
                            .overflow_hidden()
                            .flex()
                            .flex_col()
                            .debug_selector(|| "cached-navigation".into())
                            .child(self.menu.clone()),
                    )
            }
        }

        let gallery = updater_test_gallery(cx);
        let (locale, filter, menu, about) = gallery.update(cx, |gallery, cx| {
            gallery.selected = 1;
            gallery.nav_query.clear();
            let menu = gallery.gallery_nav_menu(1, cx);
            (
                gallery.locale_segmented.clone(),
                gallery.nav_filter.clone(),
                menu,
                gallery.entries.len(),
            )
        });
        let menu_id = menu.entity_id();
        let input = filter.clone();
        let handle = cx.add_window(move |_, _| NavigationWindow {
            locale,
            filter,
            menu,
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), cx);
        window.update(|window, cx| window.draw(cx).clear(cx));

        let search = window.debug_bounds("nav-search").unwrap();
        window.simulate_click(search.center(), gpui::Modifiers::none());
        window.simulate_input("关于");
        window.run_until_parked();
        window.update(|window, cx| {
            assert_eq!(input.read(cx).value().as_ref(), "关于");
            assert_eq!(gallery.read(cx).nav_query, "关于");
            window.draw(cx).clear(cx);
        });

        // The actual input callback must filter the already-materialized menu.
        let bounds = window.debug_bounds("cached-navigation").unwrap();
        window.simulate_click(
            gpui::point(bounds.center().x, bounds.bottom() - px(25.0)),
            gpui::Modifiers::none(),
        );
        window.update(|_, cx| assert_eq!(gallery.read(cx).selected, about));
        window.update(|_, cx| {
            gallery.update(cx, |gallery, cx| {
                gallery.selected = 1;
                gallery.gallery_nav_menu(1, cx);
            });
        });
        window.update(|window, cx| window.draw(cx).clear(cx));

        let picker = window.debug_bounds("locale-picker").unwrap();
        window.simulate_click(
            gpui::point(picker.right() - px(12.0), picker.center().y),
            gpui::Modifiers::none(),
        );
        window.run_until_parked();
        window.update(|window, cx| {
            assert_eq!(super::current_locale(cx).as_str(), "en-US");
            assert_eq!(input.read(cx).value().as_ref(), "关于");
            let gallery = gallery.read(cx);
            assert_eq!(
                gallery.selected, 1,
                "locale change must retain the destination"
            );
            assert_eq!(
                gallery.nav_query, "关于",
                "locale change must retain the query"
            );
            assert_eq!(gallery.nav_menu.as_ref().unwrap().entity_id(), menu_id);
            assert_eq!(gallery.nav_index[about].label.as_ref(), "About");
            assert_eq!(gallery.nav_index[about].search_text, "about updates");
            window.draw(cx).clear(cx);
        });

        let bounds = window.debug_bounds("cached-navigation").unwrap();
        window.simulate_click(
            gpui::point(bounds.center().x, bounds.bottom() - px(25.0)),
            gpui::Modifiers::none(),
        );
        window.update(|_, cx| {
            assert_eq!(
                gallery.read(cx).selected,
                1,
                "the English no-match row must replace the clickable Chinese About row"
            )
        });

        let picker = window.debug_bounds("locale-picker").unwrap();
        window.simulate_click(
            gpui::point(picker.left() + px(12.0), picker.center().y),
            gpui::Modifiers::none(),
        );
        window.run_until_parked();
        window.update(|window, cx| {
            assert_eq!(super::current_locale(cx).as_str(), "zh-CN");
            assert_eq!(input.read(cx).value().as_ref(), "关于");
            let gallery = gallery.read(cx);
            assert_eq!(gallery.selected, 1);
            assert_eq!(gallery.nav_query, "关于");
            assert_eq!(gallery.nav_menu.as_ref().unwrap().entity_id(), menu_id);
            assert_eq!(gallery.nav_index[about].label.as_ref(), "About / 关于");
            window.draw(cx).clear(cx);
        });
        let bounds = window.debug_bounds("cached-navigation").unwrap();
        window.simulate_click(
            gpui::point(bounds.center().x, bounds.bottom() - px(25.0)),
            gpui::Modifiers::none(),
        );
        window.update(|_, cx| {
            assert_eq!(
                gallery.read(cx).selected,
                about,
                "the retained menu callback must select the restored Chinese About row"
            )
        });
    }

    #[test]
    fn close_confirm_body_allows_content_to_shrink_and_wrap() {
        let source = include_str!("main.rs")
            .split("mod shell_regression_tests")
            .next()
            .unwrap();

        assert!(source.contains("fn show_gallery_close_confirm"));
        assert!(source.contains(".shrink()"));
        assert!(source.contains("Paragraph::with_text"));
    }

    #[test]
    fn close_confirm_dismissal_resets_flag_and_escape_is_enabled() {
        let source = include_str!("main.rs")
            .split("mod shell_regression_tests")
            .next()
            .unwrap();

        let confirm = source
            .split("fn show_gallery_close_confirm")
            .nth(1)
            .expect("Gallery close confirmation should exist")
            .split("fn gallery_tray_icon")
            .next()
            .expect("Gallery close confirmation should appear before tray icon helper");

        assert!(confirm.contains(".close_on_escape(true)"));
        assert!(!confirm.contains(".close_on_escape(false)"));
        assert!(confirm.contains(".immediate()"));
        assert!(confirm.contains(".show_in_window(window, cx)"));
        assert!(confirm.contains(".on_close(|_, cx| reset_gallery_close_confirm(cx))"));
        assert_eq!(
            confirm.matches("reset_gallery_close_confirm(cx);").count(),
            2
        );
        assert_eq!(confirm.matches("Checkbox::new(false, cx)").count(), 1);
        assert_eq!(confirm.matches("cx.new(move |cx| {").count(), 1);
        assert!(confirm.contains(".child(checkbox.clone())"));
        assert!(source.contains("fn reset_gallery_close_confirm(cx: &mut App)"));
    }

    fn gallery_test_locales() -> liora_core::LocalesConfig {
        liora_core::LocalesConfig::default()
            .try_with_locales_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/locales"))
            .expect("gallery test locales should load")
    }

    fn sample_nav_entries() -> Vec<GalleryNavEntry> {
        vec![
            GalleryNavEntry {
                label: "Shell".into(),
                search_text: "shell frame window".into(),
            },
            GalleryNavEntry {
                label: "Input".into(),
                search_text: "input search form".into(),
            },
            GalleryNavEntry {
                label: "About / 关于".into(),
                search_text: "about 关于 gallery".into(),
            },
            GalleryNavEntry {
                label: "Dialog".into(),
                search_text: "dialog frame window".into(),
            },
        ]
    }

    fn menu_group_labels(group: &liora_components::NavigationMenuGroup) -> Vec<&str> {
        group
            .children
            .iter()
            .map(|node| match node {
                liora_components::NavigationMenuNode::Item(item) => item.label.as_ref(),
                _ => panic!("Gallery nav groups should contain leaf items"),
            })
            .collect()
    }

    fn menu_group_ids(group: &liora_components::NavigationMenuGroup) -> Vec<&str> {
        group
            .children
            .iter()
            .map(|node| match node {
                liora_components::NavigationMenuNode::Item(item) => item.id.as_ref(),
                _ => panic!("Gallery nav groups should contain leaf items"),
            })
            .collect()
    }

    #[test]
    fn gallery_nav_visible_indices_preserve_original_selection_ids() {
        let entries = sample_nav_entries();

        assert_eq!(gallery_nav_visible_indices(&entries, ""), vec![0, 1, 2, 3]);
        assert_eq!(gallery_nav_visible_indices(&entries, "input"), vec![1]);
        assert_eq!(gallery_nav_visible_indices(&entries, "关于"), vec![2]);
        assert!(gallery_nav_visible_indices(&entries, "missing").is_empty());
        assert_eq!(gallery_nav_item_id(12).as_ref(), "gallery-nav-12");
        assert_eq!(gallery_nav_index_from_id("gallery-nav-12"), Some(12));
        assert_eq!(gallery_nav_index_from_id("gallery-nav-empty"), None);
    }

    #[test]
    fn gallery_nav_menu_items_group_by_component_category_then_label() {
        let entries = sample_nav_entries();
        let locales = gallery_test_locales();
        let items = gallery_nav_menu_items(&entries, "", &locales);

        assert_eq!(items.len(), 3);

        let liora_components::NavigationMenuNode::Group(about_group) = &items[0] else {
            panic!("About should be the first standalone Gallery nav group");
        };
        assert_eq!(about_group.title.as_ref(), "About");
        assert_eq!(menu_group_labels(about_group), vec!["About / 关于"]);

        let liora_components::NavigationMenuNode::Group(window_group) = &items[1] else {
            panic!("Gallery nav should group visible menu items by component category");
        };
        assert_eq!(window_group.title.as_ref(), "Window / Layout");
        assert_eq!(menu_group_labels(window_group), vec!["Dialog", "Shell"]);

        let liora_components::NavigationMenuNode::Group(control_group) = &items[2] else {
            panic!("Controls should be grouped after window layout entries");
        };
        assert_eq!(control_group.title.as_ref(), "Controls");
        assert_eq!(menu_group_labels(control_group), vec!["Input"]);
        assert_eq!(menu_group_ids(control_group), vec!["gallery-nav-1"]);

        let empty_items = gallery_nav_menu_items(&entries, "missing", &locales);
        let liora_components::NavigationMenuNode::Item(empty_item) = &empty_items[0] else {
            panic!("Gallery nav empty state should still be a Menu item");
        };
        assert_eq!(empty_item.id.as_ref(), "gallery-nav-empty");
    }

    #[test]
    fn gallery_nav_filter_keeps_matching_groups_only() {
        let entries = sample_nav_entries();
        let locales = gallery_test_locales();
        let items = gallery_nav_menu_items(&entries, "input", &locales);

        assert_eq!(items.len(), 1);
        let liora_components::NavigationMenuNode::Group(control_group) = &items[0] else {
            panic!("Filtered Gallery nav should keep category headings for matching items");
        };
        assert_eq!(control_group.title.as_ref(), "Controls");
        assert_eq!(menu_group_labels(control_group), vec!["Input"]);
        assert_eq!(menu_group_ids(control_group), vec!["gallery-nav-1"]);
    }

    #[cfg(target_os = "linux")]
    #[test]
    #[ignore = "requires a GTK display for the native tray"]
    fn remembered_hide_respects_disabled_residency() {
        use super::*;
        use gpui::{EmptyView, TestAppContext};

        let mut app = TestAppContext::single();
        app.update(|cx| init_liora_with_options(cx, gallery_liora_options()));
        app.update(install_gallery_tray);
        app.update(|cx| {
            cx.global_mut::<TrayControlCenter>()
                .set_remembered_close_action(TrayCloseAction::HideToTray);
        });

        for disable_residency in [false, true] {
            let window = app.add_window(|_, _| EmptyView);
            app.update(|cx| {
                let state = cx.global_mut::<GalleryTrayState>();
                state.window = Some(window.into());
                state.window_visible = true;
                if !disable_residency {
                    for expected in [false, true] {
                        handle_gallery_tray_command(
                            TrayCommand::Custom("resident-enabled".into()),
                            cx,
                        );
                        assert_eq!(cx.windows().len(), 1);
                        let state = cx.global::<GalleryTrayState>();
                        let shared = &cx.global::<TrayControlCenter>().state;
                        assert_eq!(state.resident_enabled, expected);
                        assert_eq!(state.tray_visible, expected);
                        assert_eq!(shared.resident_enabled, expected);
                        assert_eq!(shared.tray_visible, expected);
                    }
                }
                if disable_residency {
                    handle_gallery_tray_command(TrayCommand::Custom("resident-enabled".into()), cx);
                }
                assert_eq!(cx.windows().len(), 1);
            });
            app.update_window(window.into(), |_, window, cx| {
                if disable_residency {
                    request_gallery_window_close(window, cx);
                } else {
                    assert!(!handle_gallery_window_should_close(window, cx));
                }
            })
            .unwrap();
            app.read(|cx| {
                assert!(cx.windows().is_empty());
                let state = cx.global::<GalleryTrayState>();
                assert_eq!(state.resident_enabled, !disable_residency);
                assert_eq!(state.tray_visible, !disable_residency);
                assert!(state.window.is_none());
            });
        }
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
            .split("if !update_gallery_tray_visibility")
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
    fn gallery_hide_to_tray_removes_window_without_quitting_process() {
        let source = include_str!("main.rs")
            .split("mod shell_regression_tests")
            .next()
            .unwrap();

        let prepare = source
            .split("fn prepare_gallery_hide_to_tray")
            .nth(1)
            .expect("Gallery hide-to-tray preparation should exist")
            .split("fn hide_gallery_window_in_place")
            .next()
            .expect("Gallery preparation should end before in-place hide helper");
        assert!(prepare.contains("cx.set_quit_mode(gpui::QuitMode::Explicit)"));
        assert!(prepare.contains("set_gallery_tray_visible(cx, true)"));
        let show = prepare.find("set_gallery_tray_visible(cx, true)").unwrap();
        let quit = prepare
            .find("cx.set_quit_mode(gpui::QuitMode::Explicit)")
            .unwrap();
        assert!(
            show < quit,
            "resident mode changes only after the tray is visible"
        );
        assert!(prepare.contains("if !set_gallery_tray_visible(cx, true)"));
        assert!(prepare.contains("window_visible = false"));
        assert!(prepare.contains("state.window = None"));

        let hide = source
            .split("fn hide_gallery_window_in_place")
            .nth(1)
            .expect("Gallery in-place hide helper should exist")
            .split("fn hide_gallery_window")
            .next()
            .expect("Gallery in-place hide helper should end before command hide helper");
        assert!(hide.contains("prepare_gallery_hide_to_tray(cx)"));
        assert!(hide.contains("if prepare_gallery_hide_to_tray(cx)"));
        assert!(hide.contains("window.remove_window()"));
        assert!(!hide.contains("window.minimize_window()"));

        let close = source
            .split("fn handle_gallery_window_should_close")
            .nth(1)
            .expect("Gallery should-close handler should exist")
            .split("fn show_gallery_close_confirm")
            .next()
            .expect("Gallery should-close handler should end before close confirmation");
        let hide_arm = close
            .split("TrayCloseAction::HideToTray =>")
            .nth(1)
            .expect("Hide-to-tray close branch should exist")
            .split("TrayCloseAction::Ask =>")
            .next()
            .expect("Hide-to-tray branch should end before Ask branch");
        assert!(hide_arm.contains("hide_gallery_window_in_place(window, cx)"));
        assert!(hide_arm.contains("false"));
        assert!(!hide_arm.contains("true"));
        assert!(hide_arm.contains("hide_gallery_window_in_place(window, cx)"));
    }

    #[gpui::test]
    fn frame_mode_switch_preserves_root_input_navigation_and_geometry(
        cx: &mut gpui::TestAppContext,
    ) {
        use gpui::{Bounds, WindowBounds, WindowOptions, point, px, size};

        cx.update(|cx| super::init_liora_with_options(cx, super::gallery_liora_options()));
        let startup = cx.update(|cx| super::open_gallery_window(cx).unwrap());
        let root = startup
            .update(cx, |root, _, _| root.downcast::<super::Gallery>().unwrap())
            .unwrap();
        let (child, demo_input) = root.update(cx, |gallery, cx| {
            let selected = gallery
                .entries
                .iter()
                .position(|entry| entry.name == "Input 输入框")
                .unwrap();
            gallery.selected = selected;
            gallery.active_demo_index = Some(selected);
            let demo = (gallery.entries[selected].render)(cx);
            let input_demo = demo
                .clone()
                .downcast::<super::demos::form_controls_demo::InputUsage>()
                .unwrap();
            let input = input_demo.update(cx, |demo, cx| {
                let input = demo.plain_input();
                input.update(cx, |input, cx| input.set_value("Frame keep 73 α", cx));
                input
            });
            gallery.active_demo = Some(demo.clone());
            gallery.nav_query = "input".into();
            gallery
                .nav_filter
                .update(cx, |input, cx| input.set_value("Input", cx));
            (demo.entity_id(), input)
        });
        let bounds = WindowBounds::Windowed(Bounds::new(
            point(px(73.), px(91.)),
            size(px(1100.), px(760.)),
        ));
        let mut handle: gpui::AnyWindowHandle = cx.update(|cx| {
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(bounds),
                    ..Default::default()
                },
                |window, _| {
                    window.set_rem_size(px(19.));
                    root.clone()
                },
            )
            .unwrap()
            .into()
        });
        startup
            .update(cx, |_, window, _| window.remove_window())
            .unwrap();

        for mode in [
            super::WindowFrameMode::Custom,
            super::WindowFrameMode::System,
        ] {
            let previous_window = handle.window_id();
            handle
                .update(cx, |_, window, cx| {
                    assert!(super::window_frame::reopen_gallery_window(mode, window, cx));
                })
                .unwrap();
            cx.run_until_parked();
            let windows = cx.windows();
            assert_eq!(windows.len(), 1);
            handle = windows[0];
            assert_ne!(handle.window_id(), previous_window);
            handle
                .update(cx, |actual, window, cx| {
                    assert_eq!(actual.entity_id(), root.entity_id());
                    assert_eq!(window.window_bounds(), bounds);
                    assert_eq!(window.rem_size(), px(19.));
                    let gallery = root.read(cx);
                    assert_eq!(gallery.entries[gallery.selected].name, "Input 输入框");
                    assert_eq!(gallery.nav_query, "input");
                    assert_eq!(gallery.nav_filter.read(cx).value().as_ref(), "Input");
                    assert_eq!(gallery.active_demo.as_ref().unwrap().entity_id(), child);
                    assert_eq!(demo_input.read(cx).value().as_ref(), "Frame keep 73 α");
                    let active = gallery
                        .active_demo
                        .clone()
                        .unwrap()
                        .downcast::<super::demos::form_controls_demo::InputUsage>()
                        .unwrap();
                    assert_eq!(
                        active.read(cx).plain_input().entity_id(),
                        demo_input.entity_id()
                    );
                    assert_eq!(gallery.frame_mode, mode);
                    demo_input.update(cx, |input, cx| {
                        use gpui::EntityInputHandler;
                        let end = input.value().len();
                        input.set_selection(end..end, cx);
                        input.replace_text_in_range(None, "!", window, cx);
                        assert_eq!(input.value().as_ref(), "Frame keep 73 α!");
                        input.set_value("Frame keep 73 α", cx);
                    });
                })
                .unwrap();
        }
        handle
            .update(cx, |_, window, _| window.remove_window())
            .unwrap();
    }

    #[test]
    fn gallery_nav_menu_does_not_rebuild_filtered_items_during_parent_render() {
        let source = include_str!("main.rs");
        let render_update = source
            .split("if let Some(nav_menu) = &self.nav_menu")
            .nth(1)
            .and_then(|part| part.split("return nav_menu.clone();").next())
            .unwrap();

        assert!(!render_update.contains("gallery_nav_menu_items"));
        assert!(render_update.contains("menu.set_active_index(active_id, cx);"));
    }

    #[test]
    fn gallery_nav_menu_uses_real_layout_tree_for_scrollable_menu() {
        let source = include_str!("main.rs");
        let render = source
            .split("impl Render for Gallery")
            .nth(1)
            .expect("Gallery render impl should exist")
            .split("impl Gallery")
            .next()
            .expect("Gallery render impl should end before inherent impl");

        assert!(render.contains("let nav_menu = self.gallery_nav_menu(selected, cx);"));
        assert!(!render.contains("AnyView::from(self.gallery_nav_menu(selected, cx))"));
        assert!(!render.contains(".cached("));
    }

    #[test]
    fn gallery_defaults_to_component_overview_instead_of_button_demo() {
        let source = include_str!("main.rs")
            .split("mod shell_regression_tests")
            .next()
            .unwrap();

        assert!(
            source.contains("fn default_gallery_selection"),
            "Gallery should centralize its startup selection instead of relying on registry order"
        );
        assert!(
            source.contains("let selected = default_gallery_selection(&entries);")
                && source.contains("selected,"),
            "Gallery startup should use the explicit default selection"
        );
        assert!(
            !source.contains("selected: 0,"),
            "Gallery should not default to the first registry item because that currently selects Button"
        );
    }

    #[test]
    fn gallery_nav_does_not_eagerly_build_every_demo_or_rebind_controls_on_render() {
        let source = include_str!("main.rs")
            .split("mod shell_regression_tests")
            .next()
            .unwrap();
        let open_window = source
            .split("fn open_gallery_window")
            .nth(1)
            .expect("Gallery window bootstrap should exist")
            .split("fn gallery_window_options")
            .next()
            .expect("bootstrap should appear before window options");
        let render = source
            .split("impl Render for Gallery")
            .nth(1)
            .expect("Gallery render impl should exist")
            .split("impl Gallery")
            .next()
            .expect("Gallery render impl should appear before methods");

        assert!(source.contains("active_demo_index: Option<usize>"));
        assert!(source.contains("active_demo: Option<AnyView>"));
        assert!(source.contains("pending_demo_index: Option<usize>"));
        assert!(source.contains("fn selected_demo(&mut self"));
        assert!(source.contains("cx.spawn(async move |_gallery, cx|"));
        assert!(source.contains("timer(Duration::from_millis(1))"));
        assert!(source.contains("self.render_demo_loading_panel"));
        assert!(source.contains("self.active_demo = None;"));
        assert!(source.contains("gallery.active_demo = Some((entry.render)(cx));"));
        assert!(source.contains("fn clear_active_demo(&mut self)"));
        assert!(!open_window.contains("let demo_cache = vec![None; entries.len()];"));
        assert!(!open_window.contains("entries.iter().map(|entry| (entry.render)(cx)).collect()"));
        assert!(!source.contains("demo_cache: Vec<Option<AnyView>>"));
        assert!(!source.contains("demos: Vec<AnyView>"));
        assert!(!source.contains("self.demos.get(selected)"));
        assert!(!render.contains("self.active_demo = Some((entry.render)(cx));"));
        assert!(!render.contains("self.wire_shell_controls(cx);"));
    }

    #[test]
    fn gallery_startup_does_not_auto_download_updates_on_ui_thread() {
        let source = include_str!("main.rs")
            .split("mod shell_regression_tests")
            .next()
            .unwrap();
        let open_window = source
            .split("fn open_gallery_window")
            .nth(1)
            .expect("Gallery window bootstrap should exist")
            .split("fn gallery_window_options")
            .next()
            .expect("bootstrap should appear before window options");

        assert!(!open_window.contains("download_gallery_update("));
        assert!(!open_window.contains("auto_update_view"));
        assert!(source.contains("Button::new(locales::gallery::check_updates)"));
        assert!(source.contains("Button::new(locales::gallery::download_update)"));
    }
}

fn main() {
    run_gallery();
}

#[cfg(all(test, debug_assertions))]
mod document_surface_tests {
    use gpui::Focusable;

    use super::*;

    fn select_document(root: AnyView, name: &str, cx: &mut App) {
        let gallery = root.downcast::<Gallery>().expect("Gallery root");
        gallery.update(cx, |gallery, cx| {
            let index = gallery
                .entries
                .iter()
                .position(|entry| entry.name.starts_with(name))
                .expect("document demo");
            gallery.selected = index;
            gallery.active_demo = Some((gallery.entries[index].render)(cx));
            gallery.active_demo_index = Some(index);
            cx.notify();
        });
    }

    #[test]
    fn actual_gallery_document_surface() {
        if std::env::var_os("LIORA_NATIVE_SMOKE").is_some() {
            gpui_platform::application()
                .with_assets(GalleryAssetSource)
                .run(|cx| {
                    install_gallery_fonts(cx);
                    init_liora_with_options(cx, gallery_liora_options());
                    let handle = open_gallery_window(cx).expect("Gallery window");
                    handle
                        .update(cx, |root, window, cx| {
                            window.resize(size(px(3840.), px(2114.)));
                            window.bounds_changed(cx);
                            let name = std::env::var("LIORA_DOCUMENT_DEMO")
                                .unwrap_or_else(|_| "PdfReader".into());
                            select_document(root, &name, cx);
                            apply_theme_mode(window, cx, ThemeMode::Dark);
                        })
                        .unwrap();
                    println!("READY: actual Gallery document surface");
                    let executor = cx.background_executor().clone();
                    cx.spawn(async move |cx| {
                        executor.timer(Duration::from_secs(20)).await;
                        cx.update(|cx| cx.quit());
                    })
                    .detach();
                });
        } else {
            let mut app = gpui::TestAppContext::single();
            app.update(|cx| init_liora_with_options(cx, gallery_liora_options()));
            let handle = app.update(|cx| open_gallery_window(cx).unwrap());
            for name in ["PdfReader", "MarkdownView"] {
                let document = handle
                    .update(&mut app, |root, _, cx| {
                        select_document(root.clone(), name, cx);
                        if name != "MarkdownView" {
                            return None;
                        }
                        let gallery = root.downcast::<Gallery>().unwrap();
                        let demo = gallery
                            .read(cx)
                            .active_demo
                            .clone()
                            .unwrap()
                            .downcast::<demos::markdown_demo::MarkdownDemo>()
                            .unwrap();
                        let document = demo.read(cx).document();
                        document.update(cx, |editor, cx| {
                            let source =
                                format!("{}{}", editor.source(), "\n\nMore content.\n".repeat(200));
                            editor.set_source(source, cx);
                        });
                        Some(document)
                    })
                    .unwrap();
                let scroll = document
                    .as_ref()
                    .map(|document| app.update(|cx| document.read(cx).scroll_handle()));
                let mut cx = gpui::VisualTestContext::from_window(handle, &app);
                for (width, height) in [(1568., 863.), (3840., 2114.)] {
                    if let Some(document) = &document {
                        cx.update(|_, cx| {
                            let end = document.read(cx).source().len();
                            document.update(cx, |editor, cx| editor.set_selection(end..end, cx));
                        });
                        scroll
                            .as_ref()
                            .unwrap()
                            .scroll_to(gpui::ListOffset::default());
                    }
                    for _ in 0..4 {
                        cx.update(|window, cx| {
                            window.resize(size(px(width), px(height)));
                            window.bounds_changed(cx);
                            window.refresh();
                            window.draw(cx).clear(cx);
                            assert_eq!(window.viewport_size(), size(px(width), px(height)));
                        });
                        cx.run_until_parked();
                    }
                    let card = cx.debug_bounds("gallery-filling-demo").unwrap();
                    let reader = if let Some(scroll) = &scroll {
                        scroll.viewport_bounds()
                    } else {
                        cx.debug_bounds("pdf-reader-root").unwrap()
                    };
                    assert!(
                        card.top() >= px(112.) && card.right() <= px(width),
                        "card must stay inside Gallery main pane: {card:?}"
                    );
                    assert!(
                        card.bottom() <= px(height - 38.) && card.bottom() >= px(height - 150.),
                        "card must fill the viewport above the footer, not overflow it: {card:?}"
                    );
                    assert!(
                        (card.bottom() - reader.bottom() - px(17.)).abs() < px(2.),
                        "{name} must reach the Gallery card bottom: {card:?} {reader:?}"
                    );
                    assert!(
                        reader.size.height > px(height * 0.5),
                        "{name} must use the right pane, not a fixed-height strip: {reader:?}"
                    );
                    if let (Some(scroll), Some(document)) = (&scroll, &document) {
                        cx.update(|window, cx| {
                            let source = document.read(cx).source().to_string();
                            let position = reader.origin + gpui::point(px(30.), px(16.));
                            window.dispatch_event(
                                gpui::PlatformInput::MouseDown(gpui::MouseDownEvent {
                                    position,
                                    button: gpui::MouseButton::Left,
                                    click_count: 1,
                                    ..Default::default()
                                }),
                                cx,
                            );
                            window.dispatch_event(
                                gpui::PlatformInput::MouseUp(gpui::MouseUpEvent {
                                    position,
                                    button: gpui::MouseButton::Left,
                                    click_count: 1,
                                    ..Default::default()
                                }),
                                cx,
                            );
                            assert!(document.focus_handle(cx).is_focused(window));
                            let caret = document.read(cx).selection();
                            assert!(
                                caret.is_empty()
                                    && (2..source.find('\n').unwrap()).contains(&caret.start)
                            );
                            let mut expected = source.clone();
                            expected.insert(caret.start, 'x');
                            window.draw(cx).clear(cx);
                            window.dispatch_keystroke(gpui::Keystroke::parse("x").unwrap(), cx);
                            assert_eq!(document.read(cx).source(), expected);
                            window.draw(cx).clear(cx);
                            assert_eq!(scroll.logical_scroll_top().item_ix, 0);
                            assert_eq!(scroll.logical_scroll_top().offset_in_item, px(0.));
                            document.update(cx, |editor, cx| {
                                assert!(editor.undo(cx));
                                assert_eq!(editor.source(), source);
                            });
                            window.draw(cx).clear(cx);
                        });
                        let before = scroll.logical_scroll_top();
                        cx.update(|window, cx| {
                            window.dispatch_event(
                                gpui::PlatformInput::Scroll(gpui::ScrollEvent {
                                    position: reader.center(),
                                    delta: gpui::ScrollDelta::Pixels(gpui::point(
                                        px(0.),
                                        px(-120.),
                                    )),
                                    touch_phase: gpui::TouchPhase::Moved,
                                    ..Default::default()
                                }),
                                cx,
                            );
                            window.draw(cx).clear(cx);
                        });
                        let after = scroll.logical_scroll_top();
                        assert!(
                            after.item_ix > before.item_ix
                                || after.offset_in_item > before.offset_in_item,
                            "wheel input must scroll Markdown inside the actual Gallery at {width}x{height}"
                        );
                        continue;
                    }
                    let viewport = cx.debug_bounds("pdf-reader-viewport").unwrap();
                    let page = cx.debug_bounds("pdf-reader-page-1").unwrap();
                    eprintln!("Gallery {width}x{height}: viewport={viewport:?} page={page:?}");
                    assert!(
                        page.size.height > viewport.size.height * 0.5,
                        "FitPage must produce a visible page, not a one-pixel raster: {page:?} {viewport:?}"
                    );
                    assert!(
                        page.top() >= viewport.top() && page.bottom() <= viewport.bottom(),
                        "FitPage must remain inside the visible viewport: {page:?} {viewport:?}"
                    );
                }
            }
            app.quit();
        }
    }
}

#[cfg(test)]
mod frame_setting_tests;
