//! Core runtime primitives for Liora native GPUI applications.
//!
//! This crate owns application-wide theme configuration, system-theme
//! synchronization, overlay/portal registries, z-index policy, and small
//! helpers shared by every Liora component crate. Applications normally call
//! `liora_components::init_liora` or `liora::init_liora`; use this crate
//! directly when building lower-level integrations or custom component crates.

use gpui::{
    App, Bounds, Context, Global, Hsla, Pixels, SharedString, Window, WindowAppearance,
    WindowBounds, prelude::*,
};

pub use gpui::FontWeight;

use std::borrow::Cow;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

pub mod fonts;
pub mod locales;
mod tooltip;

#[doc(hidden)]
pub use tooltip::render_trigger as render_tooltip_trigger;

pub use fonts::*;
pub use locales::*;

static NEXT_UNIQUE_ID: AtomicU64 = AtomicU64::new(1);

/// Ordered font fallback lists and optional default weights used by
/// Liora-rendered UI and code surfaces.
///
/// The default value intentionally leaves the UI list and weights empty, so GPUI
/// keeps using its platform/system default (`.SystemUIFont`) and normal text
/// weight. The code list is also optional; when it is empty, Liora selects an
/// installed concrete family from its built-in code-font stack. No font bytes
/// are bundled by the SDK. Applications that want branded typography can load
/// font bytes with [`load_custom_fonts`] and then provide ordered fallback lists
/// and default weights through [`FontConfig`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FontConfig {
    /// Ordered UI font candidates. The first currently available family wins;
    /// if none are visible to GPUI, the final candidate is used as the declared
    /// fallback.
    pub ui_families: Vec<SharedString>,
    /// Ordered code font candidates. The first currently available family wins;
    /// if none are visible to GPUI, the final candidate is used as the declared
    /// fallback. Empty lists use Liora's built-in concrete code-font stack.
    pub code_families: Vec<SharedString>,
    /// Optional default UI text weight. `None` keeps GPUI's normal/platform
    /// default weight; explicit per-component weights such as bold headings
    /// continue to override this value.
    pub ui_weight: Option<FontWeight>,
    /// Optional default code text weight. `None` keeps GPUI's normal/platform
    /// default weight for code surfaces.
    pub code_weight: Option<FontWeight>,
}

impl FontConfig {
    /// Returns the system-default typography policy.
    pub fn system() -> Self {
        Self::default()
    }

    /// Returns a config that uses `families` as the ordered UI fallback list.
    pub fn with_ui_families(
        mut self,
        families: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.ui_families = families.into_iter().map(Into::into).collect();
        self
    }

    /// Returns a config that uses `families` as the ordered code fallback list.
    pub fn with_code_families(
        mut self,
        families: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.code_families = families.into_iter().map(Into::into).collect();
        self
    }

    /// Returns a config that uses `weight` as the default UI text weight.
    pub fn with_ui_weight(mut self, weight: FontWeight) -> Self {
        self.ui_weight = Some(weight);
        self
    }

    /// Returns a config that uses `weight` as the default code text weight.
    pub fn with_code_weight(mut self, weight: FontWeight) -> Self {
        self.code_weight = Some(weight);
        self
    }

    /// Returns the ordered UI fallback list.
    pub fn ui_families(&self) -> &[SharedString] {
        &self.ui_families
    }

    /// Returns the ordered code fallback list.
    pub fn code_families(&self) -> &[SharedString] {
        &self.code_families
    }

    /// Returns the configured default UI text weight, if any.
    pub fn ui_weight(&self) -> Option<FontWeight> {
        self.ui_weight
    }

    /// Returns the configured default code text weight, if any.
    pub fn code_weight(&self) -> Option<FontWeight> {
        self.code_weight
    }
}

/// Complete options for initializing Liora core state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Options {
    /// Startup theme mode. Defaults to following the operating system.
    pub theme_mode: ThemeMode,
    /// Optional app typography overrides. Defaults to system font families and weights.
    pub fonts: FontConfig,
    /// Runtime locale resources config. Defaults to `en-US` with built-in fallback resources.
    pub locales: LocalesConfig,
}

impl Options {
    /// Creates options that follow the operating-system theme and font choices.
    pub fn system() -> Self {
        Self::default()
    }

    /// Returns options with an explicit theme mode.
    pub fn with_theme_mode(mut self, mode: ThemeMode) -> Self {
        self.theme_mode = mode;
        self
    }

    /// Returns options with custom Liora font families and default weights.
    pub fn with_fonts(mut self, fonts: FontConfig) -> Self {
        self.fonts = fonts;
        self
    }

    /// Returns options with an active locale.
    pub fn with_locale(mut self, locale: impl Into<LocaleId>) -> Self {
        self.locales = self.locales.with_locale(locale);
        self
    }

    /// Returns options with a fallback locale.
    pub fn with_fallback_locale(mut self, locale: impl Into<LocaleId>) -> Self {
        self.locales = self.locales.with_fallback_locale(locale);
        self
    }

    /// Returns options with a complete locales config.
    pub fn with_locales(mut self, locales: LocalesConfig) -> Self {
        self.locales = locales;
        self
    }

    /// Returns options with file-backed locales resources.
    pub fn with_locales_resources(mut self, resources: LocalesMap) -> Self {
        self.locales = self.locales.with_resources(resources);
        self
    }

    /// Loads all TOML language files from `dir` and returns options using them.
    pub fn try_with_locales_dir(mut self, dir: impl AsRef<Path>) -> Result<Self, LocalesLoadError> {
        self.locales = self.locales.try_with_locales_dir(dir)?;
        Ok(self)
    }

    /// Returns options with a custom translator. The translator is consulted before file-backed resources.
    pub fn with_translator(mut self, translator: impl Translator + 'static) -> Self {
        self.locales = self.locales.with_translator(translator);
        self
    }

    /// Returns options with a shared custom translator.
    pub fn with_shared_translator(mut self, translator: Arc<dyn Translator>) -> Self {
        self.locales = self.locales.with_shared_translator(translator);
        self
    }
}

/// Registers application-provided font files with GPUI's text system.
///
/// This function only makes font faces available for later resolution; it does
/// not change Liora's default typography. To actually use a family, pass a
/// matching [`FontConfig`] through [`init_liora_with_options`] or update the
/// running config with [`set_font_config`]. Font bytes normally come from
/// `include_bytes!`, an asset source, or an application settings directory.
/// Successful nonempty registration schedules all open windows to redraw without
/// changing the configured typography policy. Empty or failed registration does not.
pub fn load_custom_fonts(
    cx: &mut App,
    fonts: impl IntoIterator<Item = Cow<'static, [u8]>>,
) -> gpui::Result<()> {
    let fonts: Vec<_> = fonts.into_iter().collect();
    let loaded_any = !fonts.is_empty();
    cx.text_system().add_fonts(fonts)?;
    fonts::refresh_default_code_font(cx);
    if loaded_any {
        cx.refresh_windows();
    }
    Ok(())
}

/// Generate a process-wide unique, monotonically increasing numeric id.
pub fn next_unique_id() -> u64 {
    NEXT_UNIQUE_ID.fetch_add(1, Ordering::Relaxed)
}

/// Generate a process-wide unique id string with a stable component prefix.
///
/// Important: GPUI interactive state is keyed by `ElementId`, so call this only
/// when constructing a persistent component/entity instance. Do not call it from
/// a per-frame `render` path for a `RenderOnce` component, because that would
/// assign a new ID every frame and break hover/click/portal state.
pub fn unique_id(prefix: &str) -> gpui::SharedString {
    format!("{}-{}", prefix, next_unique_id()).into()
}

/// Return a stable process-wide unique id for the current element path.
///
/// This is safe inside render paths because GPUI stores the generated value in
/// keyed element state and reuses it for the same element across frames. The
/// `key` must itself be stable for the visual element being rendered.
pub fn stable_unique_id(
    key: impl Into<gpui::SharedString>,
    prefix: &str,
    window: &mut Window,
    cx: &mut App,
) -> gpui::SharedString {
    let key = gpui::ElementId::from(key.into());
    window
        .use_keyed_state(key, cx, move |_, _| unique_id(prefix))
        .read(cx)
        .clone()
}

/// Documents and exposes the popper module APIs.
pub mod popper;

pub use popper::*;

pub use liora_theme::Theme;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
/// Options that control theme mode behavior.
pub enum ThemeMode {
    #[default]
    /// Follows the operating system appearance when resolving the active theme.
    System,
    /// Forces the light Liora theme regardless of system appearance.
    Light,
    /// Forces the dark Liora theme regardless of system appearance.
    Dark,
}

impl ThemeMode {
    /// Returns the stable user-facing label for this value.
    pub fn label(self) -> &'static str {
        match self {
            Self::System => "System",
            Self::Light => "Light",
            Self::Dark => "Dark",
        }
    }

    /// Returns the serialized value used by forms, configuration, or persistence.
    pub fn value(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    /// Parses a serialized value into the corresponding strongly typed option.
    pub fn from_value(value: &str) -> Option<Self> {
        match value {
            "system" => Some(Self::System),
            "light" => Some(Self::Light),
            "dark" => Some(Self::Dark),
            _ => None,
        }
    }

    /// Resolves this mode into a concrete light or dark theme.
    pub fn resolve(self, appearance: WindowAppearance) -> Theme {
        match self {
            Self::System => theme_for_window_appearance(appearance),
            Self::Light => Theme::light(),
            Self::Dark => Theme::dark(),
        }
    }

    /// Creates this value from theme.
    pub fn from_theme(theme: &Theme) -> Self {
        match theme.name.as_str() {
            "dark" => Self::Dark,
            _ => Self::Light,
        }
    }
}

/// Return startup bounds for a window that should request GPUI maximized state.
///
/// This helper uses the official pinned Zed GPUI git API surface. It preserves
/// the caller's `WindowBounds::Maximized` intent and uses the primary display
/// bounds as the restore/fallback geometry; exact first-frame behavior is
/// decided by the upstream GPUI backend selected by the application root.
pub fn startup_maximized_window_bounds(
    cx: &App,
    fallback_size: gpui::Size<Pixels>,
) -> WindowBounds {
    let bounds = cx
        .primary_display()
        .map(|display| display.bounds())
        .unwrap_or(Bounds {
            origin: gpui::Point::default(),
            size: fallback_size,
        });
    WindowBounds::Maximized(bounds)
}

/// Metadata and icon bytes used to publish a Linux desktop identity.
///
/// Wayland does not let a client set a titlebar or taskbar icon directly.
/// Compositors resolve the icon by matching the window `app_id` to a desktop
/// entry and then loading that entry's `Icon=` name from the icon theme. Liora
/// apps call [`ensure_linux_desktop_identity`] before opening their first GPUI
/// window so `cargo run -p <app>` gets the same icon identity as an installed
/// package without requiring root privileges.
#[derive(Clone, Debug)]
pub struct LinuxDesktopIdentity<'a> {
    /// Stable GPUI/Wayland app id and desktop/icon filename stem.
    pub app_id: &'a str,
    /// Complete `.desktop` file contents for this app.
    pub desktop_entry: Cow<'a, str>,
    /// PNG icon bytes installed into hicolor size directories.
    pub png_icons: &'a [LinuxDesktopPngIcon<'a>],
    /// SVG icon bytes installed into hicolor scalable apps.
    pub svg_icon: &'a [u8],
}

/// PNG icon bytes for one hicolor app-icon size bucket.
#[derive(Clone, Copy, Debug)]
pub struct LinuxDesktopPngIcon<'a> {
    /// Square icon size in logical pixels.
    pub size: u16,
    /// PNG bytes for this size, normally 8-bit RGBA for maximum shell support.
    pub bytes: &'a [u8],
}

/// Builds a user-level Linux desktop entry for a running Liora app.
///
/// Packaged installers use the static files under `packaging/linux`. Direct
/// development runs should instead register the currently running executable,
/// because `TryExec=<binary>` entries can be ignored when `cargo run` launches a
/// target/debug binary that is not on `PATH`.
pub fn linux_desktop_entry(
    name: &str,
    generic_name: &str,
    comment: &str,
    executable: &std::path::Path,
    icon: &str,
    categories: &str,
    keywords: &str,
) -> String {
    format!(
        "[Desktop Entry]\nVersion=1.0\nType=Application\nName={name}\nGenericName={generic_name}\nComment={comment}\nExec={}\nIcon={icon}\nCategories={categories}\nKeywords={keywords}\nStartupNotify=true\nTerminal=false\n",
        desktop_exec_value(executable),
    )
}

/// Returns the user-scoped hicolor app-icon path for an app id and icon size.
///
/// Use this when generating a development `.desktop` entry that should bypass
/// desktop-environment icon-theme cache latency by pointing `Icon=` at the
/// exact PNG file Liora registers.
///
/// Returns `None` when neither environment variable provides an absolute data root.
pub fn linux_desktop_png_icon_path(app_id: &str, size: u16) -> Option<std::path::PathBuf> {
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    {
        linux_xdg_data_home().ok().map(|data_home| {
            data_home
                .join("icons")
                .join("hicolor")
                .join(format!("{size}x{size}"))
                .join("apps")
                .join(format!("{app_id}.png"))
        })
    }

    #[cfg(not(any(target_os = "linux", target_os = "freebsd")))]
    {
        let _ = (app_id, size);
        None
    }
}

fn desktop_exec_value(executable: &std::path::Path) -> String {
    let value = executable.to_string_lossy();
    if value
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '/' | '.' | '_' | '-' | '+'))
    {
        value.into_owned()
    } else {
        format!("\"{}\"", value.replace('\\', "\\\\").replace('\"', "\\\""))
    }
}

/// Installs a user-scoped Linux desktop entry and hicolor icons for an app.
///
/// The operation is intentionally best-effort and idempotent: it writes only under
/// an absolute `$XDG_DATA_HOME` or absolute `$HOME/.local/share`, and skips targets
/// other than Linux and FreeBSD. An unset, empty, or relative override falls back
/// to absolute `$HOME/.local/share`; without a valid absolute root, it returns `NotFound`.
/// Applications should call this before creating their first window and log
/// failures, because the app can still run when icon registration is unavailable.
pub fn ensure_linux_desktop_identity(identity: LinuxDesktopIdentity<'_>) -> std::io::Result<()> {
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    {
        ensure_linux_desktop_identity_impl(linux_xdg_data_home()?, identity, true)
    }

    #[cfg(not(any(target_os = "linux", target_os = "freebsd")))]
    {
        let _ = identity;
        Ok(())
    }
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn ensure_linux_desktop_identity_impl(
    data_home: std::path::PathBuf,
    identity: LinuxDesktopIdentity<'_>,
    refresh_cache: bool,
) -> std::io::Result<()> {
    let mut changed = write_if_changed(
        &data_home
            .join("applications")
            .join(format!("{}.desktop", identity.app_id)),
        identity.desktop_entry.as_bytes(),
    )?;
    for icon in identity.png_icons {
        changed |= write_if_changed(
            &data_home
                .join("icons")
                .join("hicolor")
                .join(format!("{}x{}", icon.size, icon.size))
                .join("apps")
                .join(format!("{}.png", identity.app_id)),
            icon.bytes,
        )?;
    }
    changed |= write_if_changed(
        &data_home
            .join("icons")
            .join("hicolor")
            .join("scalable")
            .join("apps")
            .join(format!("{}.svg", identity.app_id)),
        identity.svg_icon,
    )?;
    changed |= ensure_hicolor_index_theme(&data_home)?;
    if changed && refresh_cache {
        refresh_linux_desktop_identity_cache(&data_home);
    }
    Ok(())
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn refresh_linux_desktop_identity_cache(data_home: &std::path::Path) {
    let apps_dir = data_home.join("applications");
    let _ = std::fs::remove_file(
        data_home
            .join("icons")
            .join("hicolor")
            .join(".icon-theme.cache"),
    );
    let _ = std::process::Command::new("update-desktop-database")
        .arg(&apps_dir)
        .status();
    for command in ["kbuildsycoca6", "kbuildsycoca5"] {
        let _ = std::process::Command::new(command)
            .arg("--noincremental")
            .status();
    }
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn ensure_hicolor_index_theme(data_home: &std::path::Path) -> std::io::Result<bool> {
    write_if_changed(
        &data_home.join("icons").join("hicolor").join("index.theme"),
        HICOLOR_INDEX_THEME.as_bytes(),
    )
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
const HICOLOR_INDEX_THEME: &str = "[Icon Theme]\nName=Hicolor\nComment=Fallback icon theme\nHidden=true\nDirectories=16x16/apps,24x24/apps,32x32/apps,48x48/apps,64x64/apps,128x128/apps,256x256/apps,512x512/apps,scalable/apps\n\n[16x16/apps]\nSize=16\nContext=Applications\nType=Threshold\n\n[24x24/apps]\nSize=24\nContext=Applications\nType=Threshold\n\n[32x32/apps]\nSize=32\nContext=Applications\nType=Threshold\n\n[48x48/apps]\nSize=48\nContext=Applications\nType=Threshold\n\n[64x64/apps]\nSize=64\nContext=Applications\nType=Threshold\n\n[128x128/apps]\nSize=128\nContext=Applications\nType=Threshold\n\n[256x256/apps]\nSize=256\nContext=Applications\nType=Threshold\n\n[512x512/apps]\nSize=512\nContext=Applications\nType=Threshold\n\n[scalable/apps]\nSize=512\nMinSize=16\nMaxSize=512\nContext=Applications\nType=Scalable\n";

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn linux_xdg_data_home() -> std::io::Result<std::path::PathBuf> {
    let data_home = std::env::var_os("XDG_DATA_HOME");
    let home = std::env::var_os("HOME");
    linux_xdg_home_from(data_home.as_deref(), home.as_deref(), &[".local", "share"]).ok_or_else(
        || {
            std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "neither XDG_DATA_HOME nor HOME provides an absolute path",
            )
        },
    )
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn write_if_changed(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<bool> {
    if std::fs::read(path).is_ok_and(|existing| existing == bytes) {
        return Ok(false);
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, bytes)?;
    Ok(true)
}

fn startup_system_appearance(cx: &App) -> WindowAppearance {
    if cx.is_window_appearance_initialized() {
        cx.window_appearance()
    } else {
        platform_system_appearance().unwrap_or_else(|| cx.window_appearance())
    }
}

#[cfg(test)]
thread_local! {
    static CURRENT_SYSTEM_APPEARANCE_CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn current_system_appearance(window: &Window) -> WindowAppearance {
    #[cfg(test)]
    CURRENT_SYSTEM_APPEARANCE_CALLS.set(CURRENT_SYSTEM_APPEARANCE_CALLS.get() + 1);

    if window.is_appearance_initialized() {
        return window.appearance();
    }

    platform_system_appearance().unwrap_or_else(|| window.appearance())
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn platform_system_appearance() -> Option<WindowAppearance> {
    gtk_theme_env_appearance()
        .or_else(gtk_settings_appearance)
        .or_else(gsettings_color_scheme_appearance)
}

#[cfg(not(any(target_os = "linux", target_os = "freebsd")))]
fn platform_system_appearance() -> Option<WindowAppearance> {
    None
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn gtk_theme_env_appearance() -> Option<WindowAppearance> {
    std::env::var("GTK_THEME")
        .ok()
        .and_then(|theme| appearance_from_theme_name(&theme))
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn gtk_settings_appearance() -> Option<WindowAppearance> {
    let config_home = std::env::var_os("XDG_CONFIG_HOME");
    let home = std::env::var_os("HOME");
    gtk_settings_appearance_from(config_home.as_deref(), home.as_deref())
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn gtk_settings_appearance_from(
    config_home: Option<&std::ffi::OsStr>,
    home: Option<&std::ffi::OsStr>,
) -> Option<WindowAppearance> {
    let config_home = linux_xdg_home_from(config_home, home, &[".config"])?;
    ["gtk-4.0", "gtk-3.0"]
        .into_iter()
        .map(|version| config_home.join(version).join("settings.ini"))
        .filter_map(|path| std::fs::read_to_string(path).ok())
        .find_map(|settings| appearance_from_gtk_settings(&settings))
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn linux_xdg_home_from(
    xdg_home: Option<&std::ffi::OsStr>,
    home: Option<&std::ffi::OsStr>,
    fallback: &[&str],
) -> Option<std::path::PathBuf> {
    if let Some(xdg_home) = xdg_home.map(Path::new).filter(|path| path.is_absolute()) {
        return Some(xdg_home.to_path_buf());
    }
    home.map(Path::new)
        .filter(|path| path.is_absolute())
        .map(|home| {
            fallback
                .iter()
                .fold(home.to_path_buf(), |path, part| path.join(part))
        })
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn gsettings_color_scheme_appearance() -> Option<WindowAppearance> {
    let output = std::process::Command::new("gsettings")
        .args(["get", "org.gnome.desktop.interface", "color-scheme"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let value = String::from_utf8_lossy(&output.stdout);
    appearance_from_color_scheme(&value)
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn appearance_from_color_scheme(value: &str) -> Option<WindowAppearance> {
    let value = value
        .trim()
        .trim_matches('\'')
        .trim_matches('"')
        .to_ascii_lowercase();
    if value.contains("prefer-dark") {
        Some(WindowAppearance::Dark)
    } else if value.contains("prefer-light") || value == "default" {
        Some(WindowAppearance::Light)
    } else {
        None
    }
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn appearance_from_gtk_settings(settings: &str) -> Option<WindowAppearance> {
    let mut theme = None;
    let mut prefer_dark = None;
    for line in settings.lines() {
        let line = line.trim();
        if line.starts_with('#') || line.starts_with(';') || line.is_empty() {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let value = value.trim();
        if key == "gtk-application-prefer-dark-theme" {
            if value == "1" || value.eq_ignore_ascii_case("true") {
                prefer_dark = Some(true);
            } else if value == "0" || value.eq_ignore_ascii_case("false") {
                prefer_dark = Some(false);
            }
        }
        if key == "gtk-theme-name"
            && let Some(appearance) = appearance_from_theme_name(value)
        {
            theme = Some(appearance);
        }
    }
    if prefer_dark == Some(true) {
        Some(WindowAppearance::Dark)
    } else {
        theme.or(prefer_dark.map(|_| WindowAppearance::Light))
    }
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn appearance_from_theme_name(theme: &str) -> Option<WindowAppearance> {
    let theme = theme.to_ascii_lowercase();
    if theme.contains("dark") {
        Some(WindowAppearance::Dark)
    } else if theme.contains("light") {
        Some(WindowAppearance::Light)
    } else {
        None
    }
}

/// Maps a GPUI window appearance to the matching Liora theme.
pub fn theme_for_window_appearance(appearance: WindowAppearance) -> Theme {
    match appearance {
        WindowAppearance::Light | WindowAppearance::VibrantLight => Theme::light(),
        WindowAppearance::Dark | WindowAppearance::VibrantDark => Theme::dark(),
    }
}

/// Runtime state used by Liora config behavior.
pub struct Config {
    /// Active Liora theme tokens stored in GPUI global state.
    pub theme: Theme,
    /// Configured theme mode used to resolve light or dark tokens.
    pub theme_mode: ThemeMode,
    /// Optional UI/code font family overrides.
    pub fonts: FontConfig,
    /// Runtime locale resources state.
    pub locales: LocalesConfig,
    /// Base for the public z-index helper scale; clamped on read so all offsets fit.
    /// Built-in overlays do not use this value.
    pub z_index_base: u32,
}

impl Global for Config {}

impl Config {
    /// Updates the stored theme mode value and keeps the existing component identity.
    pub fn set_theme_mode(&mut self, mode: ThemeMode, appearance: WindowAppearance) {
        self.theme_mode = mode;
        self.theme = mode.resolve(appearance);
    }

    /// Replaces the app typography policy while preserving the active theme.
    pub fn set_font_config(&mut self, fonts: FontConfig) {
        self.fonts = fonts;
    }

    /// Replaces the app locales policy while preserving the active theme.
    /// Advances the stored locale version with saturation, ignoring the incoming version.
    pub fn set_locales_config(&mut self, mut locales: LocalesConfig) {
        locales.version = self.locales.version.saturating_add(1);
        self.locales = locales;
    }

    /// Synchronizes the active theme from the current system/window appearance.
    pub fn sync_system_theme(&mut self, appearance: WindowAppearance) -> bool {
        if self.theme_mode != ThemeMode::System {
            return false;
        }
        let theme = ThemeMode::System.resolve(appearance);
        let changed = self.theme.name != theme.name;
        self.theme = theme;
        changed
    }
}

/// Initializes Liora core state with an explicit concrete theme.
pub fn init_liora(cx: &mut App, theme: Theme) {
    let theme_mode = ThemeMode::from_theme(&theme);
    set_core_config(
        cx,
        Config {
            theme,
            theme_mode,
            fonts: FontConfig::default(),
            locales: LocalesConfig::default(),
            z_index_base: 1000,
        },
    );
}

fn set_core_config(cx: &mut App, config: Config) {
    cx.set_global(config);
    fonts::refresh_default_code_font(cx);
    cx.set_global(crate::popper::ZIndexStack::default());
    cx.set_global(crate::popper::ActiveTooltip(Vec::new()));
    cx.set_global(crate::popper::ActivePopover(Vec::new()));
    cx.set_global(crate::popper::ActiveModal(Vec::new()));
    cx.set_global(crate::popper::ActiveDrawer(Vec::new()));
}

/// Initializes Liora core state from a theme mode, including system mode resolution.
pub fn init_liora_with_mode(cx: &mut App, mode: ThemeMode) {
    init_liora_with_options(cx, Options::default().with_theme_mode(mode));
}

/// Initializes Liora core state from full startup options.
pub fn init_liora_with_options(cx: &mut App, options: Options) {
    let appearance = startup_system_appearance(cx);
    set_core_config(
        cx,
        Config {
            theme: options.theme_mode.resolve(appearance),
            theme_mode: options.theme_mode,
            fonts: options.fonts,
            locales: options.locales,
            z_index_base: 1000,
        },
    );
}

/// Replaces Liora font-family overrides and schedules all open windows to redraw.
///
/// Returning to an empty code list also refreshes the cached default after font
/// bytes registered directly through GPUI. SDK font loaders refresh it themselves.
pub fn set_font_config(cx: &mut App, fonts: FontConfig) {
    cx.global_mut::<Config>().set_font_config(fonts);
    if cx.global::<Config>().fonts.code_families.is_empty() {
        fonts::refresh_default_code_font(cx);
    }
    cx.refresh_windows();
}

/// Resolves an ordered fallback list against families currently visible to GPUI.
///
/// GPUI's public text style currently accepts one `font_family` value, so Liora
/// performs the ordered fallback selection before assigning that field. If no
/// candidate is reported as available, Liora returns the last configured
/// candidate because callers normally put the broadest platform fallback there.
pub fn resolve_font_family_from_available(
    candidates: &[SharedString],
    available: &[String],
    default: Option<SharedString>,
) -> Option<SharedString> {
    if candidates.is_empty() {
        return default;
    }

    candidates
        .iter()
        .find(|candidate| available.iter().any(|family| family == candidate.as_ref()))
        .cloned()
        .or_else(|| candidates.last().cloned())
}

/// Returns the resolved UI font family, if the app overrides the system default.
pub fn ui_font_family(cx: &App) -> Option<SharedString> {
    let config = cx.global::<Config>();
    if config.fonts.ui_families.is_empty() {
        return None;
    }
    let available = cx.text_system().all_font_names();
    resolve_font_family_from_available(&config.fonts.ui_families, &available, None)
}

/// Returns the configured default UI text weight, if the app overrides it.
pub fn ui_font_weight(cx: &App) -> Option<FontWeight> {
    cx.global::<Config>().fonts.ui_weight
}

/// Returns the resolved code font family, using a cached concrete default when unset.
///
/// The default stack requires an installed or registered font; it does not supply
/// fonts or guarantee monospace/CJK/emoji coverage when no candidate is available.
pub fn code_font_family(cx: &App) -> SharedString {
    let config = cx.global::<Config>();
    if config.fonts.code_families.is_empty() {
        return fonts::default_code_font_family(cx);
    }
    let available = cx.text_system().all_font_names();
    resolve_font_family_from_available(&config.fonts.code_families, &available, None)
        .expect("nonempty code font candidates")
}

/// Returns the configured default code text weight, if the app overrides it.
pub fn code_font_weight(cx: &App) -> Option<FontWeight> {
    cx.global::<Config>().fonts.code_weight
}

/// Applies a new theme mode and schedules all open GPUI windows to redraw.
pub fn apply_theme_mode(window: &mut Window, cx: &mut App, mode: ThemeMode) {
    let appearance = (mode == ThemeMode::System)
        .then(|| current_system_appearance(window))
        .unwrap_or(WindowAppearance::Light);
    cx.global_mut::<Config>().set_theme_mode(mode, appearance);
    cx.refresh_windows();
}

/// Synchronizes the active theme from the current system/window appearance.
pub fn sync_system_theme(window: &mut Window, cx: &mut App) {
    if cx.global::<Config>().theme_mode != ThemeMode::System {
        return;
    }
    let appearance = current_system_appearance(window);
    if cx.global_mut::<Config>().sync_system_theme(appearance) {
        cx.refresh_windows();
    }
}

/// Attach System theme tracking to a concrete GPUI window.
///
/// `init_liora_with_mode(cx, ThemeMode::System)` runs before a window exists and
/// can only use the app-level appearance snapshot. Following Zed's main-window
/// pattern, create the window with `WindowOptions { show: false, .. }`, call this
/// at the start of the `open_window` callback before constructing the root view,
/// then activate the returned window handle after `open_window` completes.
pub fn attach_system_theme_observer(window: &mut Window, cx: &mut App) {
    sync_system_theme(window, cx);
    window.observe_window_appearance(sync_system_theme).detach();
}

/// Renders active popovers owned by this window plus legacy app-wide entries.
pub fn render_active_popover_in_window(window: &mut gpui::Window, cx: &mut App) {
    let owner = window.window_handle();
    for entry in cx.global::<crate::popper::ActivePopover>().0.clone() {
        if crate::popper::active_popover_owner(&entry.id, cx).is_none_or(|window| window == owner) {
            push_portal(move |_, _| entry.view.into_any_element(), cx);
        }
    }
}

/// Renders the render active modal in window layer into native GPUI elements.
/// Renders active modals owned by this window plus legacy app-wide modal entries.
pub fn render_active_modal_in_window(window: &mut gpui::Window, cx: &mut App) {
    let window_handle = window.window_handle();
    for entry in cx.global::<crate::popper::ActiveModal>().0.clone() {
        if crate::popper::active_modal_owner(&entry.id, cx)
            .is_none_or(|owner| owner == window_handle)
        {
            push_portal(
                move |_window, _cx| entry.view.clone().into_any_element(),
                cx,
            );
        }
    }
}

/// Renders the render active drawer in window layer into native GPUI elements.
pub fn render_active_drawer_in_window(_window: &mut gpui::Window, cx: &mut App) {
    for entry in cx.global::<crate::popper::ActiveDrawer>().0.clone() {
        push_portal(
            move |_window, _cx| entry.view.clone().into_any_element(),
            cx,
        );
    }
}

/// Splits tooltip content into GPUI-safe display lines.
///
/// GPUI's low-level text shaper accepts a single line only and intentionally
/// panics when a string contains newlines. Chart tooltips and downstream apps
/// may provide multiline help text, so overlay rendering normalizes content at
/// the Liora boundary before measuring each line independently.
pub fn tooltip_content_lines(content: &SharedString) -> Vec<SharedString> {
    let lines: Vec<SharedString> = content
        .split('\n')
        .map(|line| line.trim_end_matches('\r'))
        .map(SharedString::from)
        .collect();

    if lines.is_empty() {
        vec![SharedString::default()]
    } else {
        lines
    }
}

/// Renders the render active tooltip in window layer into native GPUI elements.
pub fn render_active_tooltip_in_window(window: &mut gpui::Window, cx: &mut App) {
    tooltip::render_active(window, cx);
}

#[cfg(test)]
mod tooltip_text_tests {
    use super::*;

    #[test]
    fn tooltip_content_lines_preserves_multiline_tooltips_without_newline_lines() {
        let lines = tooltip_content_lines(&SharedString::from("Mon\nO 100  H 110\nL 96  C 108"));

        assert_eq!(lines, vec!["Mon", "O 100  H 110", "L 96  C 108"]);
        assert!(lines.iter().all(|line| !line.contains('\n')));
    }
}

#[cfg(test)]
mod theme_mode_tests {
    use super::*;
    struct ThemeSurface;

    impl Render for ThemeSurface {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            gpui::div()
        }
    }

    #[test]
    fn theme_changes_repaint_all_open_windows() {
        use std::{cell::Cell, rc::Rc};

        struct RenderCounter(Rc<Cell<usize>>);

        impl Render for RenderCounter {
            fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                self.0.set(self.0.get() + 1);
                gpui::div().bg(cx.global::<Config>().theme.neutral.body)
            }
        }

        let mut app = gpui::TestAppContext::single();
        app.update(|cx| init_liora_with_mode(cx, ThemeMode::Light));
        let renders = [Rc::new(Cell::new(0)), Rc::new(Cell::new(0))];
        let first = app.add_window(|_, _| RenderCounter(renders[0].clone()));
        let _second = app.add_window(|_, _| RenderCounter(renders[1].clone()));
        app.update(|_| {});
        app.run_until_parked();
        assert!(renders.iter().all(|count| count.get() > 0));

        let before_mode_change = renders.each_ref().map(|count| count.get());
        app.update_window(first.into(), |_, window, cx| {
            apply_theme_mode(window, cx, ThemeMode::Dark);
        })
        .unwrap();
        app.run_until_parked();
        for (index, count) in renders.iter().enumerate() {
            assert!(
                count.get() > before_mode_change[index],
                "window {index} did not repaint after a mode change"
            );
        }

        app.update(|cx| {
            cx.global_mut::<Config>()
                .set_theme_mode(ThemeMode::System, WindowAppearance::Dark);
        });
        let before_system_change = renders.each_ref().map(|count| count.get());
        app.update_window(first.into(), |_, window, cx| {
            assert_eq!(window.appearance(), WindowAppearance::Light);
            // Exercise the same readiness-aware resolver used by window notifications.
            sync_system_theme(window, cx);
        })
        .unwrap();
        app.run_until_parked();
        for (index, count) in renders.iter().enumerate() {
            assert!(
                count.get() > before_system_change[index],
                "window {index} did not repaint after an observed System change"
            );
        }
        app.quit();
    }

    #[test]
    fn fixed_theme_modes_skip_system_appearance_lookup() {
        use gpui::{TestAppContext, px, size};

        let mut app = TestAppContext::single();
        app.update(|cx| init_liora_with_mode(cx, ThemeMode::Light));
        let window = app.open_window(size(px(320.), px(240.)), |_, _| ThemeSurface);

        app.update_window(window.into(), |_, window, cx| {
            CURRENT_SYSTEM_APPEARANCE_CALLS.set(0);

            apply_theme_mode(window, cx, ThemeMode::Dark);
            assert_eq!(CURRENT_SYSTEM_APPEARANCE_CALLS.get(), 0);
            assert_eq!(cx.global::<Config>().theme.name, "dark");

            sync_system_theme(window, cx);
            assert_eq!(CURRENT_SYSTEM_APPEARANCE_CALLS.get(), 0);

            apply_theme_mode(window, cx, ThemeMode::System);
            assert_eq!(CURRENT_SYSTEM_APPEARANCE_CALLS.get(), 1);
            sync_system_theme(window, cx);
            assert_eq!(CURRENT_SYSTEM_APPEARANCE_CALLS.get(), 2);
        })
        .unwrap();
        app.quit();
    }

    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    #[test]
    fn gtk_startup_xdg_paths_require_absolute_override_or_home() {
        use std::{ffi::OsStr, path::PathBuf};

        for (config_home, home, expected) in [
            (Some("/custom/xdg"), Some("/home/user"), Some("/custom/xdg")),
            (Some("/custom/xdg"), None, Some("/custom/xdg")),
            (None, Some("/home/user"), Some("/home/user/.config")),
            (Some(""), Some("/home/user"), Some("/home/user/.config")),
            (
                Some("relative/config"),
                Some("/home/user"),
                Some("/home/user/.config"),
            ),
            (None, None, None),
            (Some(""), None, None),
            (Some("relative/config"), None, None),
            (None, Some(""), None),
            (None, Some("relative/home"), None),
        ] {
            assert_eq!(
                linux_xdg_home_from(
                    config_home.map(OsStr::new),
                    home.map(OsStr::new),
                    &[".config"]
                ),
                expected.map(PathBuf::from),
                "config_home={config_home:?}, home={home:?}"
            );
        }
    }

    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    #[test]
    fn linux_xdg_data_home_uses_only_absolute_roots() {
        use std::{ffi::OsStr, path::PathBuf};

        for (data_home, home, expected) in [
            (
                Some("/custom/data"),
                Some("/home/user"),
                Some("/custom/data"),
            ),
            (Some("/custom/data"), None, Some("/custom/data")),
            (None, Some("/home/user"), Some("/home/user/.local/share")),
            (
                Some(""),
                Some("/home/user"),
                Some("/home/user/.local/share"),
            ),
            (
                Some("relative/data"),
                Some("/home/user"),
                Some("/home/user/.local/share"),
            ),
            (None, None, None),
            (Some(""), None, None),
            (Some("relative/data"), None, None),
            (None, Some(""), None),
            (None, Some("relative/home"), None),
            (Some(""), Some("relative/home"), None),
            (Some("relative/data"), Some("relative/home"), None),
        ] {
            assert_eq!(
                linux_xdg_home_from(
                    data_home.map(OsStr::new),
                    home.map(OsStr::new),
                    &[".local", "share"]
                ),
                expected.map(PathBuf::from),
                "data_home={data_home:?}, home={home:?}"
            );
        }
    }

    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    #[test]
    fn linux_xdg_home_from_preserves_non_utf8_data_paths() {
        use std::os::unix::ffi::OsStrExt;

        let data_home = std::ffi::OsStr::from_bytes(b"/custom/\xff/data");
        assert_eq!(
            linux_xdg_home_from(Some(data_home), None, &[".local", "share"]),
            Some(std::path::PathBuf::from(data_home))
        );

        let home = std::ffi::OsStr::from_bytes(b"/home/\xfe");
        assert_eq!(
            linux_xdg_home_from(None, Some(home), &[".local", "share"]),
            Some(std::path::PathBuf::from(home).join(".local").join("share"))
        );
    }

    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    #[test]
    fn gtk_startup_xdg_override_reads_custom_settings_before_conflicting_home() {
        use std::fs;

        let temp_root = std::env::temp_dir().join(format!(
            "liora-gtk-startup-xdg-{}-{}",
            std::process::id(),
            next_unique_id()
        ));
        fs::create_dir_all(&temp_root).expect("test temp root should be creatable");
        let temp_root = temp_root
            .canonicalize()
            .expect("test root should be absolute");
        let home = temp_root.join("home");
        let config_home = temp_root.join("custom-config");
        for (root, version, settings) in [
            (
                home.join(".config"),
                "gtk-4.0",
                "[Settings]\ngtk-theme-name=Adwaita-light\n",
            ),
            (
                config_home.clone(),
                "gtk-3.0",
                "[Settings]\ngtk-theme-name=Adwaita-light\n",
            ),
            (
                config_home.clone(),
                "gtk-4.0",
                "[Settings]\ngtk-theme-name=Adwaita-dark\ngtk-application-prefer-dark-theme=false\n",
            ),
        ] {
            let directory = root.join(version);
            fs::create_dir_all(&directory).expect("GTK settings directory should be creatable");
            fs::write(directory.join("settings.ini"), settings)
                .expect("GTK settings fixture should be writable");
        }

        assert_eq!(
            gtk_settings_appearance_from(Some(config_home.as_os_str()), Some(home.as_os_str())),
            Some(WindowAppearance::Dark)
        );
        assert_eq!(
            gtk_settings_appearance_from(Some(config_home.as_os_str()), None),
            Some(WindowAppearance::Dark)
        );
        for config_override in [
            None,
            Some(std::ffi::OsStr::new("")),
            Some(std::ffi::OsStr::new("relative/config")),
        ] {
            assert_eq!(
                gtk_settings_appearance_from(config_override, Some(home.as_os_str())),
                Some(WindowAppearance::Light)
            );
            assert_eq!(gtk_settings_appearance_from(config_override, None), None);
        }

        fs::remove_file(config_home.join("gtk-4.0/settings.ini")).unwrap();
        assert_eq!(
            gtk_settings_appearance_from(Some(config_home.as_os_str()), Some(home.as_os_str())),
            Some(WindowAppearance::Light)
        );
        fs::remove_file(config_home.join("gtk-3.0/settings.ini")).unwrap();
        assert_eq!(
            gtk_settings_appearance_from(Some(config_home.as_os_str()), Some(home.as_os_str())),
            None
        );
        fs::remove_dir_all(temp_root).expect("test temp root should be removable");
    }

    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    #[test]
    fn linux_startup_appearance_parses_synchronous_dark_preferences() {
        assert_eq!(
            appearance_from_color_scheme("'prefer-dark'"),
            Some(WindowAppearance::Dark)
        );
        assert_eq!(
            appearance_from_color_scheme("prefer-light"),
            Some(WindowAppearance::Light)
        );
        assert_eq!(
            appearance_from_gtk_settings(
                "[Settings]\ngtk-application-prefer-dark-theme=true\ngtk-theme-name=Breeze\n"
            ),
            Some(WindowAppearance::Dark)
        );
        assert_eq!(
            appearance_from_theme_name("Adwaita-dark"),
            Some(WindowAppearance::Dark)
        );
    }

    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    #[test]
    fn gtk_startup_theme_honors_dark_preference_independently_of_line_order() {
        for (theme, prefer_dark, expected) in [
            ("Adwaita-light", true, WindowAppearance::Dark),
            ("Adwaita-dark", false, WindowAppearance::Dark),
            ("Adwaita-light", false, WindowAppearance::Light),
            ("Breeze", true, WindowAppearance::Dark),
            ("Breeze", false, WindowAppearance::Light),
        ] {
            let theme_line = format!("gtk-theme-name={theme}\n");
            let preference_line = format!("gtk-application-prefer-dark-theme={prefer_dark}\n");
            for settings in [
                format!("[Settings]\n{theme_line}{preference_line}"),
                format!("[Settings]\n{preference_line}{theme_line}"),
            ] {
                assert_eq!(
                    appearance_from_gtk_settings(&settings),
                    Some(expected),
                    "{settings}"
                );
            }
        }
    }

    #[test]
    fn theme_mode_values_and_labels_are_stable() {
        assert_eq!(ThemeMode::System.value(), "system");
        assert_eq!(ThemeMode::Light.label(), "Light");
        assert_eq!(ThemeMode::from_value("dark"), Some(ThemeMode::Dark));
        assert_eq!(ThemeMode::from_theme(&Theme::dark()), ThemeMode::Dark);
        assert_eq!(ThemeMode::from_theme(&Theme::light()), ThemeMode::Light);
        assert_eq!(ThemeMode::from_value("unknown"), None);
    }

    #[test]
    fn system_theme_resolves_from_window_appearance() {
        assert_eq!(
            ThemeMode::System.resolve(WindowAppearance::Light).name,
            Theme::light().name
        );
        assert_eq!(
            ThemeMode::System
                .resolve(WindowAppearance::VibrantDark)
                .name,
            Theme::dark().name
        );
    }

    #[test]
    fn config_syncs_only_in_system_mode() {
        let mut config = Config {
            theme: Theme::light(),
            theme_mode: ThemeMode::Light,
            fonts: FontConfig::default(),
            locales: LocalesConfig::default(),
            z_index_base: 1000,
        };
        assert!(!config.sync_system_theme(WindowAppearance::Dark));
        assert_eq!(config.theme.name, "light");

        config.set_theme_mode(ThemeMode::System, WindowAppearance::Dark);
        assert_eq!(config.theme.name, "dark");
        assert!(!config.sync_system_theme(WindowAppearance::VibrantDark));
        assert!(config.sync_system_theme(WindowAppearance::Light));
        assert_eq!(config.theme.name, "light");
    }

    #[test]
    fn initialized_appearance_before_liora_init_needs_no_observer_history() {
        let mut app = gpui::TestAppContext::single();
        for (appearance, expected) in [
            (WindowAppearance::Dark, "dark"),
            (WindowAppearance::Light, "light"),
        ] {
            app.set_window_appearance(Some(appearance));
            app.update(|cx| {
                init_liora_with_mode(cx, ThemeMode::System);
                assert_eq!(cx.global::<Config>().theme.name, expected);
            });
            let handle = app.add_window(|_, _| ThemeSurface);
            app.update_window(handle.into(), |_, window, cx| {
                attach_system_theme_observer(window, cx);
                assert_eq!(cx.global::<Config>().theme.name, expected);
                window.remove_window();
            })
            .unwrap();
        }
        app.quit();
    }

    #[test]
    fn initialized_appearance_overrides_startup_and_preserves_fixed_modes() {
        let mut app = gpui::TestAppContext::single();
        app.update(|cx| init_liora(cx, Theme::dark()));
        let handle = app.add_window(|_, _| ThemeSurface);
        app.update_window(handle.into(), |_, window, cx| {
            assert!(window.is_appearance_initialized());
            assert_eq!(window.appearance(), WindowAppearance::Light);
            cx.global_mut::<Config>()
                .set_theme_mode(ThemeMode::System, WindowAppearance::Dark);
            attach_system_theme_observer(window, cx);
            assert_eq!(cx.global::<Config>().theme.name, "light");
        })
        .unwrap();

        for (fixed, observed, expected) in [
            (ThemeMode::Light, WindowAppearance::Dark, "dark"),
            (ThemeMode::Dark, WindowAppearance::Light, "light"),
        ] {
            app.update_window(handle.into(), |_, window, cx| {
                apply_theme_mode(window, cx, fixed);
            })
            .unwrap();
            app.simulate_window_appearance_change(handle.into(), observed);
            app.run_until_parked();
            app.update_window(handle.into(), |_, window, cx| {
                assert_eq!(cx.global::<Config>().theme.name, fixed.value());
                apply_theme_mode(window, cx, ThemeMode::System);
                assert_eq!(cx.global::<Config>().theme.name, expected);
                sync_system_theme(window, cx);
                assert_eq!(cx.global::<Config>().theme.name, expected);
            })
            .unwrap();
        }

        let late = app.add_window(|_, _| ThemeSurface);
        app.simulate_window_appearance_change(late.into(), WindowAppearance::Dark);
        app.run_until_parked();
        app.update_window(late.into(), |_, window, cx| {
            assert_eq!(window.appearance(), WindowAppearance::Dark);
            cx.global_mut::<Config>()
                .set_theme_mode(ThemeMode::System, WindowAppearance::Light);
            attach_system_theme_observer(window, cx);
            assert_eq!(cx.global::<Config>().theme.name, "dark");
        })
        .unwrap();
        app.quit();
    }

    #[test]
    fn font_config_defaults_to_system_fonts_and_keeps_custom_families_explicit() {
        let default = FontConfig::default();
        assert!(default.ui_families.is_empty());
        assert!(default.code_families.is_empty());
        assert_eq!(default.ui_weight(), None);
        assert_eq!(default.code_weight(), None);

        let custom = FontConfig::system()
            .with_ui_families(["Inter", "Segoe UI"])
            .with_code_families(["JetBrains Mono", "DejaVu Sans Mono"])
            .with_ui_weight(FontWeight::MEDIUM)
            .with_code_weight(FontWeight::NORMAL);
        assert_eq!(
            custom.ui_families(),
            &[SharedString::from("Inter"), SharedString::from("Segoe UI")]
        );
        assert_eq!(
            custom.code_families(),
            &[
                SharedString::from("JetBrains Mono"),
                SharedString::from("DejaVu Sans Mono")
            ]
        );
        assert_eq!(custom.ui_weight(), Some(FontWeight::MEDIUM));
        assert_eq!(custom.code_weight(), Some(FontWeight::NORMAL));
        let options = Options::system()
            .with_theme_mode(ThemeMode::Dark)
            .with_fonts(custom.clone());
        assert_eq!(options.theme_mode, ThemeMode::Dark);
        assert_eq!(options.fonts, custom);
        assert_eq!(options.locales.locale.as_str(), "en-US");
    }

    #[test]
    fn font_config_accepts_ordered_fallback_family_lists() {
        let custom = FontConfig::system()
            .with_ui_families(["MiSans", "Segoe UI", "Arial"])
            .with_code_families(["JetBrains Mono", "SF Mono", "DejaVu Sans Mono"])
            .with_ui_weight(FontWeight::MEDIUM);

        assert_eq!(
            custom.ui_families(),
            &[
                SharedString::from("MiSans"),
                SharedString::from("Segoe UI"),
                SharedString::from("Arial")
            ]
        );
        assert_eq!(
            custom.code_families(),
            &[
                SharedString::from("JetBrains Mono"),
                SharedString::from("SF Mono"),
                SharedString::from("DejaVu Sans Mono")
            ]
        );
        assert_eq!(custom.ui_weight(), Some(FontWeight::MEDIUM));
    }

    #[test]
    fn font_family_resolution_uses_first_available_then_final_fallback() {
        let candidates = [
            SharedString::from("MiSans"),
            SharedString::from("Segoe UI"),
            SharedString::from("Arial"),
        ];
        let available = [String::from("Segoe UI")];

        assert_eq!(
            resolve_font_family_from_available(&candidates, &available, None).as_deref(),
            Some("Segoe UI")
        );
        assert_eq!(
            resolve_font_family_from_available(&candidates, &[], None).as_deref(),
            Some("Arial")
        );
        assert_eq!(
            resolve_font_family_from_available(&[], &available, Some("DejaVu Sans Mono".into()))
                .as_deref(),
            Some("DejaVu Sans Mono")
        );
    }
}

/// Returns the active Liora theme stored in the GPUI application context.
pub fn liora_theme<'a, V>(cx: &'a Context<'a, V>) -> &'a Theme {
    &cx.global::<Config>().theme
}

/// Convenience accessors for reading Liora theme data from GPUI contexts.
pub trait ContextExt {
    /// Returns the active Liora theme for the current context.
    fn liora(&self) -> &Theme;
}

impl<'a, V> ContextExt for Context<'a, V> {
    fn liora(&self) -> &Theme {
        liora_theme(self)
    }
}

/// Element extension points reserved for applying Liora-wide styling helpers.
pub trait ElementExt {
    /// Returns the active Liora theme for the current context.
    fn liora(self, cx: &mut App) -> Self;
}

impl ElementExt for gpui::Div {
    fn liora(self, _cx: &mut App) -> Self {
        self
    }
}

const Z_INDEX_TOOLTIP_OFFSET: u32 = 400;

fn z_index_base<V>(cx: &Context<'_, V>) -> u32 {
    cx.global::<Config>()
        .z_index_base
        .min(u32::MAX - Z_INDEX_TOOLTIP_OFFSET)
}

/// Returns the z-index reserved for popup overlays.
pub fn z_index_popup<V>(cx: &Context<'_, V>) -> u32 {
    z_index_base(cx) + 100
}

/// Returns the z-index reserved for modal overlays.
pub fn z_index_modal<V>(cx: &Context<'_, V>) -> u32 {
    z_index_base(cx) + 200
}

/// Returns the z-index reserved for notifications.
pub fn z_index_notification<V>(cx: &Context<'_, V>) -> u32 {
    z_index_base(cx) + 300
}

/// Returns the z-index reserved for tooltip overlays.
pub fn z_index_tooltip<V>(cx: &Context<'_, V>) -> u32 {
    z_index_base(cx) + Z_INDEX_TOOLTIP_OFFSET
}

#[cfg(test)]
mod z_index_tests {
    use super::*;

    fn assert_indices(base: u32, expected: [u32; 4]) {
        let app = gpui::TestAppContext::single();
        app.update(|cx| {
            cx.set_global(Config {
                theme: Theme::light(),
                theme_mode: ThemeMode::Light,
                fonts: FontConfig::default(),
                locales: LocalesConfig::default(),
                z_index_base: base,
            });
            let _entity = cx.new(|cx| {
                let actual = [
                    z_index_popup(cx),
                    z_index_modal(cx),
                    z_index_notification(cx),
                    z_index_tooltip(cx),
                ];
                assert_eq!(actual, expected);
                assert!(actual.windows(2).all(|pair| pair[0] < pair[1]));
                assert_eq!(cx.global::<Config>().z_index_base, base);
            });
        });
        app.quit();
    }

    #[test]
    fn ordinary_base_preserves_category_offsets() {
        assert_indices(50_000, [50_100, 50_200, 50_300, 50_400]);
    }

    #[test]
    fn maximum_bases_keep_categories_distinct_and_ordered() {
        let expected = [u32::MAX - 300, u32::MAX - 200, u32::MAX - 100, u32::MAX];
        for base in [u32::MAX - 400, u32::MAX - 399, u32::MAX] {
            assert_indices(base, expected);
        }
    }
}

/// Converts a packed RGB integer into a GPUI HSLA color.
pub fn hex_color(hex: u32) -> Hsla {
    gpui::rgb(hex).into()
}

#[cfg(test)]
mod unique_id_tests {
    use super::*;

    #[test]
    fn generated_ids_are_prefixed_and_unique() {
        let first = unique_id("component");
        let second = unique_id("component");

        assert!(first.as_ref().starts_with("component-"));
        assert!(second.as_ref().starts_with("component-"));
        assert_ne!(first, second);
    }
}

#[cfg(test)]
mod desktop_identity_tests {
    use super::*;

    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    #[test]
    fn linux_desktop_identity_installs_desktop_entry_and_hicolor_icons() {
        let temp_root = std::env::temp_dir().join(format!(
            "liora-desktop-identity-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&temp_root);
        std::fs::create_dir_all(&temp_root).expect("test temp root should be creatable");

        ensure_linux_desktop_identity_impl(
            temp_root.clone(),
            LinuxDesktopIdentity {
                app_id: "liora-test",
                desktop_entry: Cow::Borrowed(
                    "[Desktop Entry]\nType=Application\nName=Liora Test\nIcon=liora-test\n",
                ),
                png_icons: &[LinuxDesktopPngIcon {
                    size: 48,
                    bytes: b"png",
                }],
                svg_icon: b"svg",
            },
            false,
        )
        .expect("identity registration should write into the supplied XDG data home");

        assert_eq!(
            std::fs::read_to_string(temp_root.join("applications/liora-test.desktop"))
                .expect("desktop entry should be installed"),
            "[Desktop Entry]\nType=Application\nName=Liora Test\nIcon=liora-test\n"
        );
        assert_eq!(
            std::fs::read(temp_root.join("icons/hicolor/48x48/apps/liora-test.png"))
                .expect("PNG hicolor icon should be installed"),
            b"png"
        );
        assert_eq!(
            std::fs::read(temp_root.join("icons/hicolor/scalable/apps/liora-test.svg"))
                .expect("SVG hicolor icon should be installed"),
            b"svg"
        );
        assert!(
            std::fs::read_to_string(temp_root.join("icons/hicolor/index.theme"))
                .expect("hicolor index theme should be installed")
                .contains("Directories=16x16/apps")
        );

        let _ = std::fs::remove_dir_all(temp_root);
    }
}
