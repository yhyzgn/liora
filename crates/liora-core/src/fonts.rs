//! Application-level font loading and typography helpers.
//!
//! GPUI resolves text in two separate steps: first an application registers any
//! private font bytes with `App::text_system().add_fonts`, then elements refer to
//! a family name such as `"MiSans"`, `"Inter"`, or an already installed
//! system family such as `"Segoe UI"`. This module keeps those steps explicit so
//! a packaged application can mount large font files next to the executable while
//! a bare executable can still fall back to small embedded font bytes.
//!
//! Important: GPUI's `add_fonts` API reports transport/registration errors, but
//! some platform backends silently ignore font bytes they cannot parse. Use
//! [`FontLoadOptions::require_family`] when the application must know that a
//! selected family, such as `"MiSans"`, is actually visible after loading.

use gpui::{App, SharedString};
use std::{
    borrow::Cow,
    fs,
    path::{Path, PathBuf},
};

const DEFAULT_CODE_FAMILIES: &[&str] = &[
    "Consolas",
    "JetBrains Mono",
    "SF Mono",
    "Menlo",
    "Monaco",
    "Lilex",
    "DejaVu Sans Mono",
    "Liberation Mono",
    "Noto Sans Mono",
    "Ubuntu Mono",
    "Courier New",
];

// Keep the policy with each result so direct changes to public Config fields cannot
// silently reuse an answer resolved for a different fallback order.
struct ResolvedFonts {
    ui_candidates: Vec<SharedString>,
    code_candidates: Vec<SharedString>,
    ui: Option<SharedString>,
    code: SharedString,
}
impl gpui::Global for ResolvedFonts {}

fn default_code_font_from_available(available: &[String]) -> &'static str {
    DEFAULT_CODE_FAMILIES
        .iter()
        .copied()
        .find(|candidate| available.iter().any(|family| family.as_str() == *candidate))
        .unwrap_or("DejaVu Sans Mono")
}

fn resolve_code(candidates: &[SharedString], available: &[String]) -> SharedString {
    crate::resolve_font_family_from_available(candidates, available, None)
        .unwrap_or_else(|| default_code_font_from_available(available).into())
}

pub(crate) fn refresh_resolved_fonts(cx: &mut App) {
    // Hosts may register font bytes before initializing Liora. Startup resolves them later.
    let Some(config) = cx.try_global::<crate::Config>() else {
        return;
    };
    let fonts = &config.fonts;
    let available = cx.text_system().all_font_names();
    cx.set_global(ResolvedFonts {
        ui_candidates: fonts.ui_families.clone(),
        code_candidates: fonts.code_families.clone(),
        ui: crate::resolve_font_family_from_available(&fonts.ui_families, &available, None),
        code: resolve_code(&fonts.code_families, &available),
    });
}

pub(crate) fn resolved_ui(cx: &App, candidates: &[SharedString]) -> Option<SharedString> {
    if candidates.is_empty() {
        return None;
    }
    if let Some(cache) = cx
        .try_global::<ResolvedFonts>()
        .filter(|c| c.ui_candidates == candidates)
    {
        return cache.ui.clone();
    }
    // Manually installed or edited configurations bypass SDK initialization.
    crate::resolve_font_family_from_available(candidates, &cx.text_system().all_font_names(), None)
}

pub(crate) fn resolved_code(cx: &App, candidates: &[SharedString]) -> SharedString {
    if let Some(cache) = cx
        .try_global::<ResolvedFonts>()
        .filter(|c| c.code_candidates == candidates)
    {
        return cache.code.clone();
    }
    resolve_code(candidates, &cx.text_system().all_font_names())
}

/// Font file extensions that Liora will try to register with GPUI.
///
/// GPUI accepts raw font bytes and delegates parsing to its platform text
/// backend: font-kit/CoreText on macOS, DirectWrite on Windows, and
/// cosmic-text/fontdb on Linux. The exact parser support can vary by backend.
/// For maximum native compatibility prefer `ttf`, `otf`, `ttc`, or `otc`; web
/// formats are accepted as inputs but must be verified with
/// [`FontLoadOptions::require_family`] because a backend can ignore bytes it
/// cannot parse without returning an error.
pub const SUPPORTED_FONT_EXTENSIONS: &[&str] = &["ttf", "otf", "ttc", "otc", "woff", "woff2"];

/// Controls which resource location is used when loading app fonts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FontLoadMode {
    /// Only load fonts that were embedded in the executable with `include_bytes!`.
    Embedded,
    /// Only load fonts from external filesystem directories or GPUI assets.
    External,
    /// Prefer external files/assets, embedding if declared required families remain
    /// missing, or if none are declared and no external source was registered.
    #[default]
    ExternalThenEmbedded,
    /// Always register both external and embedded fonts. Use this when the app
    /// intentionally ships different families in different locations.
    Mixed,
}

/// One embedded font included in the executable.
#[derive(Clone, Debug)]
pub struct EmbeddedFont {
    /// Human-readable source name used in reports and logs.
    pub name: SharedString,
    /// Raw font bytes, commonly produced by `include_bytes!`.
    pub bytes: Cow<'static, [u8]>,
}

impl EmbeddedFont {
    /// Creates an embedded font from static or owned bytes.
    pub fn new(name: impl Into<SharedString>, bytes: impl Into<Cow<'static, [u8]>>) -> Self {
        Self {
            name: name.into(),
            bytes: bytes.into(),
        }
    }
}

/// Options used by [`load_app_fonts`] to combine embedded and mounted fonts.
#[derive(Clone, Debug, Default)]
pub struct FontLoadOptions {
    /// Resource selection policy.
    pub mode: FontLoadMode,
    /// External directories scanned recursively for supported font files.
    pub external_dirs: Vec<PathBuf>,
    /// Font asset paths resolved through the current GPUI [`gpui::AssetSource`].
    pub asset_paths: Vec<SharedString>,
    /// Embedded fallback fonts bundled into the executable.
    pub embedded_fonts: Vec<EmbeddedFont>,
    /// Family names that must be visible after loading.
    ///
    /// This is stronger than checking `FontLoadReport.loaded`: a GPUI backend can
    /// accept bytes and still fail to expose a family if the file format is not
    /// supported on that platform.
    pub required_families: Vec<SharedString>,
}

impl FontLoadOptions {
    /// Creates an option set for the supplied resource mode.
    pub fn new(mode: FontLoadMode) -> Self {
        Self {
            mode,
            external_dirs: Vec::new(),
            asset_paths: Vec::new(),
            embedded_fonts: Vec::new(),
            required_families: Vec::new(),
        }
    }

    /// Adds a recursively scanned external font directory.
    pub fn external_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.external_dirs.push(dir.into());
        self
    }

    /// Adds a GPUI asset path such as `"fonts/MiSans-Regular.ttf"`.
    pub fn asset_path(mut self, path: impl Into<SharedString>) -> Self {
        self.asset_paths.push(path.into());
        self
    }

    /// Adds one embedded font file to the fallback set.
    pub fn embedded(
        mut self,
        name: impl Into<SharedString>,
        bytes: impl Into<Cow<'static, [u8]>>,
    ) -> Self {
        self.embedded_fonts.push(EmbeddedFont::new(name, bytes));
        self
    }

    /// Requires a family name to be visible after loading completes.
    ///
    /// `ExternalThenEmbedded` uses this list to decide whether external files
    /// really satisfied the selected typography. If an external source returns
    /// `Ok(())` but the family is still absent, embedded fallback fonts are tried
    /// before the final report is produced.
    pub fn require_family(mut self, family: impl Into<SharedString>) -> Self {
        self.required_families.push(family.into());
        self
    }
}

/// Files discovered under an external font directory before GPUI registration.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FontDiscoveryReport {
    /// Supported font files found recursively, sorted for deterministic loading.
    pub font_files: Vec<PathBuf>,
    /// Regular files skipped because their extension is not in
    /// [`SUPPORTED_FONT_EXTENSIONS`].
    pub skipped_unsupported: usize,
}

/// One font source that could not be read or registered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FontLoadFailure {
    /// File path, asset path, or embedded source label.
    pub source: String,
    /// Error message returned by the filesystem, asset source, or GPUI backend.
    pub error: String,
}

/// Summary returned after attempting to load app fonts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FontLoadReport {
    /// Number of font faces or font files passed to GPUI successfully.
    pub loaded: usize,
    /// External files skipped because their extension is not supported.
    pub skipped_unsupported: usize,
    /// External directories that do not exist. Missing directories are not fatal
    /// because packaged and source-tree layouts often differ.
    pub missing_external_dirs: Vec<PathBuf>,
    /// Sources that existed but failed to read, resolve, or register.
    pub failures: Vec<FontLoadFailure>,
    /// Required families that are still not visible to GPUI after all selected
    /// sources and fallbacks have been attempted.
    pub missing_required_families: Vec<SharedString>,
}

impl FontLoadReport {
    /// Returns `true` when at least one font source was passed to GPUI without
    /// a transport-level error.
    ///
    /// This does not prove a specific family became available. Use
    /// [`FontLoadOptions::require_family`] and inspect
    /// [`FontLoadReport::missing_required_families`] for that stronger check.
    pub fn loaded_any(&self) -> bool {
        self.loaded > 0
    }

    /// Returns `true` when all families listed with
    /// [`FontLoadOptions::require_family`] were visible after loading.
    pub fn required_families_available(&self) -> bool {
        self.missing_required_families.is_empty()
    }

    fn extend(&mut self, other: Self) {
        self.loaded += other.loaded;
        self.skipped_unsupported += other.skipped_unsupported;
        self.missing_external_dirs
            .extend(other.missing_external_dirs);
        self.failures.extend(other.failures);
        self.missing_required_families
            .extend(other.missing_required_families);
    }

    fn failure(&mut self, source: impl Into<String>, error: impl ToString) {
        self.failures.push(FontLoadFailure {
            source: source.into(),
            error: error.to_string(),
        });
    }
}

/// Returns whether the path has a font extension Liora should try to register.
pub fn is_supported_font_path(path: impl AsRef<Path>) -> bool {
    path.as_ref()
        .extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| {
            SUPPORTED_FONT_EXTENSIONS
                .iter()
                .any(|supported| extension.eq_ignore_ascii_case(supported))
        })
        .unwrap_or(false)
}

/// Recursively discovers supported font files under `dir`.
pub fn discover_font_files(dir: impl AsRef<Path>) -> std::io::Result<FontDiscoveryReport> {
    let mut report = FontDiscoveryReport::default();
    discover_font_files_inner(dir.as_ref(), &mut report)?;
    report.font_files.sort();
    Ok(report)
}

fn discover_font_files_inner(dir: &Path, report: &mut FontDiscoveryReport) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            discover_font_files_inner(&path, report)?;
        } else if file_type.is_file() {
            if is_supported_font_path(&path) {
                report.font_files.push(path);
            } else {
                report.skipped_unsupported += 1;
            }
        }
    }
    Ok(())
}

/// Registers embedded font bytes with GPUI.
/// Successful nonempty registration schedules all open windows to redraw.
pub fn load_embedded_fonts(
    cx: &mut App,
    fonts: impl IntoIterator<Item = EmbeddedFont>,
) -> FontLoadReport {
    let mut report = FontLoadReport::default();
    for font in fonts {
        match cx.text_system().add_fonts(vec![font.bytes]) {
            Ok(()) => report.loaded += 1,
            Err(error) => report.failure(font.name.to_string(), error),
        }
    }
    if report.loaded_any() {
        refresh_resolved_fonts(cx);
        cx.refresh_windows();
    }
    report
}

/// Reads and registers explicit font files.
/// Successful nonempty registration schedules all open windows to redraw.
pub fn load_font_files(cx: &mut App, paths: impl IntoIterator<Item = PathBuf>) -> FontLoadReport {
    let mut report = FontLoadReport::default();
    for path in paths {
        if !is_supported_font_path(&path) {
            report.skipped_unsupported += 1;
            continue;
        }
        match fs::read(&path) {
            Ok(bytes) => match cx.text_system().add_fonts(vec![Cow::Owned(bytes)]) {
                Ok(()) => report.loaded += 1,
                Err(error) => report.failure(path.display().to_string(), error),
            },
            Err(error) => report.failure(path.display().to_string(), error),
        }
    }
    if report.loaded_any() {
        refresh_resolved_fonts(cx);
        cx.refresh_windows();
    }
    report
}

/// Recursively reads and registers fonts from an external directory.
///
/// Discovery must complete for this root before any of its files are registered.
/// A discovery error skips the whole root. After discovery, individual file read
/// or registration failures are reported without stopping later files.
pub fn load_fonts_from_dir(cx: &mut App, dir: impl AsRef<Path>) -> FontLoadReport {
    let dir = dir.as_ref();
    match discover_font_files(dir) {
        Ok(discovery) => {
            let mut report = load_font_files(cx, discovery.font_files);
            report.skipped_unsupported += discovery.skipped_unsupported;
            report
        }
        // A failed lookup of a child is not a missing font root.
        Err(error)
            if error.kind() == std::io::ErrorKind::NotFound
                && matches!(dir.try_exists(), Ok(false)) =>
        {
            FontLoadReport {
                missing_external_dirs: vec![dir.to_path_buf()],
                ..Default::default()
            }
        }
        Err(error) => {
            let mut report = FontLoadReport::default();
            report.failure(dir.display().to_string(), error);
            report
        }
    }
}

/// Resolves and registers font bytes from GPUI's configured asset source.
/// Successful nonempty registration schedules all open windows to redraw.
pub fn load_font_assets(
    cx: &mut App,
    paths: impl IntoIterator<Item = SharedString>,
) -> FontLoadReport {
    let mut report = FontLoadReport::default();
    let asset_source = cx.asset_source().clone();
    for path in paths {
        if !is_supported_font_path(path.as_ref()) {
            report.skipped_unsupported += 1;
            continue;
        }
        match asset_source.load(path.as_ref()) {
            Ok(Some(bytes)) => match cx.text_system().add_fonts(vec![bytes]) {
                Ok(()) => report.loaded += 1,
                Err(error) => report.failure(path.to_string(), error),
            },
            Ok(None) => report.failure(path.to_string(), "asset not found"),
            Err(error) => report.failure(path.to_string(), error),
        }
    }
    if report.loaded_any() {
        refresh_resolved_fonts(cx);
        cx.refresh_windows();
    }
    report
}

/// Loads application fonts according to `options`.
pub fn load_app_fonts(cx: &mut App, options: FontLoadOptions) -> FontLoadReport {
    let required_families = options.required_families;
    let mut report = match options.mode {
        FontLoadMode::Embedded => load_embedded_fonts(cx, options.embedded_fonts),
        FontLoadMode::External => {
            load_external_fonts(cx, options.external_dirs, options.asset_paths)
        }
        FontLoadMode::Mixed => {
            let mut report = load_external_fonts(cx, options.external_dirs, options.asset_paths);
            report.extend(load_embedded_fonts(cx, options.embedded_fonts));
            report
        }
        FontLoadMode::ExternalThenEmbedded => {
            let mut report = load_external_fonts(cx, options.external_dirs, options.asset_paths);
            let missing_after_external = missing_required_families(cx, &required_families);
            let should_try_embedded = if required_families.is_empty() {
                !report.loaded_any()
            } else {
                !missing_after_external.is_empty()
            };

            if should_try_embedded {
                report.extend(load_embedded_fonts(cx, options.embedded_fonts));
            } else {
                report.missing_required_families = missing_after_external;
                return report;
            }
            report
        }
    };

    report.missing_required_families = missing_required_families(cx, &required_families);
    report
}

fn load_external_fonts(
    cx: &mut App,
    external_dirs: Vec<PathBuf>,
    asset_paths: Vec<SharedString>,
) -> FontLoadReport {
    let mut report = FontLoadReport::default();
    for dir in external_dirs {
        report.extend(load_fonts_from_dir(cx, dir));
    }
    report.extend(load_font_assets(cx, asset_paths));
    report
}

/// Returns whether the named family is currently visible to GPUI.
///
/// This works for system-installed families and for memory fonts after they are
/// registered. It is a diagnostic helper; applications may still set a family
/// optimistically and rely on GPUI's fallback stack if a platform reports names
/// differently.
pub fn is_font_family_available(cx: &App, family: &str) -> bool {
    cx.text_system()
        .all_font_names()
        .iter()
        .any(|name| name == family)
}

fn missing_required_families(cx: &App, families: &[SharedString]) -> Vec<SharedString> {
    if families.is_empty() {
        return Vec::new();
    }

    let available = cx.text_system().all_font_names();
    families
        .iter()
        .filter(|family| {
            available
                .binary_search_by(|name| name.as_str().cmp(family.as_ref()))
                .is_err()
        })
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };

    #[test]
    fn default_code_font_uses_concrete_available_families_in_order() {
        for family in [
            "DejaVu Sans Mono",
            "Liberation Mono",
            "Noto Sans Mono",
            "Ubuntu Mono",
        ] {
            assert_eq!(
                default_code_font_from_available(&["Arial".into(), family.into()]),
                family
            );
        }
        assert_eq!(
            default_code_font_from_available(&[
                "DejaVu Sans Mono".into(),
                "SF Mono".into(),
                "JetBrains Mono".into(),
                "Consolas".into(),
            ]),
            "Consolas"
        );
        // No font is supplied by a family name; the last resort may be unavailable.
        assert_eq!(default_code_font_from_available(&[]), "DejaVu Sans Mono");
    }

    #[test]
    fn font_config_changes_repaint_all_open_windows() {
        use crate::{Config, FontConfig, Theme, init_liora, set_font_config};
        use std::{cell::RefCell, rc::Rc};

        struct FontSurface(Rc<RefCell<Vec<FontConfig>>>);

        impl gpui::Render for FontSurface {
            fn render(
                &mut self,
                _: &mut gpui::Window,
                cx: &mut gpui::Context<Self>,
            ) -> impl gpui::IntoElement {
                self.0
                    .borrow_mut()
                    .push(cx.global::<Config>().fonts.clone());
                gpui::div()
            }
        }

        let mut app = gpui::TestAppContext::single();
        app.update(|cx| init_liora(cx, Theme::light()));
        let renders = [
            Rc::new(RefCell::new(Vec::new())),
            Rc::new(RefCell::new(Vec::new())),
        ];
        let _first = app.add_window(|_, _| FontSurface(renders[0].clone()));
        let _second = app.add_window(|_, _| FontSurface(renders[1].clone()));
        app.update(|_| {});
        app.run_until_parked_with_frame();
        assert!(renders.iter().all(|frames| !frames.borrow().is_empty()));

        for fonts in [
            FontConfig::system()
                .with_ui_families(["runtime UI"])
                .with_code_families(["runtime code"]),
            FontConfig::system(),
        ] {
            let before = renders.each_ref().map(|frames| frames.borrow().len());
            app.update(|cx| set_font_config(cx, fonts.clone()));
            app.run_until_parked_with_frame();
            for (index, frames) in renders.iter().enumerate() {
                let frames = frames.borrow();
                assert!(
                    frames.len() > before[index],
                    "window {index} did not repaint after a font config change"
                );
                assert_eq!(frames.last(), Some(&fonts));
            }
        }
    }

    #[test]
    fn runtime_font_registration_repaints_open_windows_only_after_success() {
        use crate::{Theme, init_liora, load_custom_fonts};
        use gpui::ParentElement;
        use std::{cell::Cell, rc::Rc};

        struct FontSurface(Rc<Cell<usize>>);

        impl gpui::Render for FontSurface {
            fn render(
                &mut self,
                _: &mut gpui::Window,
                _: &mut gpui::Context<Self>,
            ) -> impl gpui::IntoElement {
                self.0.set(self.0.get() + 1);
                gpui::div().child("Runtime font sample")
            }
        }

        let mut app = gpui::TestAppContext::single();
        app.update(|cx| init_liora(cx, Theme::light()));
        let renders = [Rc::new(Cell::new(0)), Rc::new(Cell::new(0))];
        let _first = app.add_window(|_, _| FontSurface(renders[0].clone()));
        let _second = app.add_window(|_, _| FontSurface(renders[1].clone()));
        app.update(|_| {});
        app.run_until_parked_with_frame();
        assert!(renders.iter().all(|frames| frames.get() > 0));

        let before = renders.each_ref().map(|frames| frames.get());
        let missing = temp_dir("liora-missing-runtime-font").join("missing.ttf");
        app.update(|cx| {
            assert_eq!(load_embedded_fonts(cx, []).loaded, 0);
            assert_eq!(load_font_files(cx, []).loaded, 0);
            assert_eq!(load_font_assets(cx, []).loaded, 0);
            load_custom_fonts(cx, []).unwrap();
            let report = load_font_files(cx, [missing]);
            assert_eq!(report.loaded, 0);
            assert_eq!(report.failures.len(), 1);
        });
        app.run_until_parked_with_frame();
        assert_eq!(renders.each_ref().map(|frames| frames.get()), before);

        // TestPlatform accepts registration bytes without decoding fonts; this tests redraw demand.
        for custom in [false, true] {
            let before = renders.each_ref().map(|frames| frames.get());
            app.update(|cx| {
                let bytes = Cow::Borrowed(b"headless registration bytes".as_slice());
                if custom {
                    load_custom_fonts(cx, [bytes]).unwrap();
                } else {
                    let report = load_embedded_fonts(cx, [EmbeddedFont::new("runtime.ttf", bytes)]);
                    assert_eq!(report.loaded, 1);
                    assert!(report.failures.is_empty());
                }
            });
            app.run_until_parked_with_frame();
            for (index, frames) in renders.iter().enumerate() {
                assert!(
                    frames.get() > before[index],
                    "window {index} did not repaint after runtime font registration (custom={custom})"
                );
            }
        }
    }

    #[test]
    fn repeated_reads_use_cached_families_until_config_or_registration_changes() {
        use crate::{
            Config, FontConfig, Options, code_font_family, init_liora_with_options,
            load_custom_fonts, set_font_config, ui_font_family,
        };
        let app = gpui::TestAppContext::single();
        app.update(|cx| {
            let fonts = FontConfig::system()
                .with_ui_families(["missing", "ui fallback"])
                .with_code_families(["missing", "code fallback"]);
            init_liora_with_options(cx, Options::system().with_fonts(fonts.clone()));
            assert_eq!(ui_font_family(cx).as_deref(), Some("ui fallback"));
            assert_eq!(code_font_family(cx), "code fallback");
            // Sentinels distinguish a cache hit from resolving the same names again.
            let cache = cx.global_mut::<ResolvedFonts>();
            cache.ui = Some("cached ui".into());
            cache.code = "cached code".into();
            for _ in 0..100 {
                assert_eq!(ui_font_family(cx).as_deref(), Some("cached ui"));
                assert_eq!(code_font_family(cx), "cached code");
            }
            cx.global_mut::<Config>().fonts.ui_families.reverse();
            assert_eq!(ui_font_family(cx).as_deref(), Some("missing"));
            set_font_config(cx, fonts);
            assert_eq!(ui_font_family(cx).as_deref(), Some("ui fallback"));
            assert_eq!(code_font_family(cx), "code fallback");
            cx.global_mut::<ResolvedFonts>().ui = Some("registration pending".into());
            load_custom_fonts(cx, []).unwrap();
            assert_eq!(ui_font_family(cx).as_deref(), Some("registration pending"));
            load_custom_fonts(cx, [Cow::Borrowed(b"test font".as_slice())]).unwrap();
            assert_eq!(ui_font_family(cx).as_deref(), Some("ui fallback"));
            set_font_config(cx, FontConfig::system());
            assert_eq!(ui_font_family(cx), None);
        });
    }

    #[test]
    fn manually_installed_config_can_resolve_code_fonts_without_a_cache() {
        use crate::{Config, FontConfig, LocalesConfig, Theme, ThemeMode, code_font_family};

        let app = gpui::TestAppContext::single();
        app.update(|cx| {
            cx.set_global(Config {
                theme: Theme::light(),
                theme_mode: ThemeMode::Light,
                fonts: FontConfig::system(),
                locales: LocalesConfig::default(),
                z_index_base: 1000,
            });
            assert_eq!(code_font_family(cx), "DejaVu Sans Mono");
            cx.global_mut::<Config>().set_font_config(
                FontConfig::system().with_code_families(["explicit unavailable family"]),
            );
            assert_eq!(code_font_family(cx), "explicit unavailable family");
        });
    }

    #[test]
    fn supported_font_extensions_cover_native_and_web_font_files() {
        for path in [
            "Inter.ttf",
            "Inter.otf",
            "MiSans.ttc",
            "MiSans.otc",
            "Brand.woff",
            "Brand.woff2",
            "UpperCase.TTF",
        ] {
            assert!(is_supported_font_path(path), "{path} should be accepted");
        }

        for path in ["README.md", "font.txt", "no-extension"] {
            assert!(!is_supported_font_path(path), "{path} should be rejected");
        }
    }

    #[test]
    fn discover_font_files_recurses_and_skips_unsupported_files() {
        let root = temp_dir("liora-font-discovery");
        let nested = root.join("nested");
        fs::create_dir_all(&nested).unwrap();
        fs::write(root.join("MiSans-Regular.ttf"), b"fake").unwrap();
        fs::write(nested.join("MiSans-Regular.woff2"), b"fake").unwrap();
        fs::write(nested.join("README.md"), b"ignore").unwrap();

        let report = discover_font_files(&root).unwrap();
        let names = report
            .font_files
            .iter()
            .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
            .collect::<Vec<_>>();

        assert_eq!(names, vec!["MiSans-Regular.ttf", "MiSans-Regular.woff2"]);
        assert_eq!(report.skipped_unsupported, 1);

        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn external_font_loading_distinguishes_missing_and_invalid_directories() -> std::io::Result<()>
    {
        let root = temp_dir("liora-font-load");
        fs::create_dir(&root)?;
        let missing = root.join("missing");
        let file = root.join("not-a-directory");
        fs::write(&file, b"")?;
        let invalid = file.join("fonts");

        let report = gpui::TestAppContext::single().update(|cx| {
            load_app_fonts(
                cx,
                FontLoadOptions::new(FontLoadMode::External)
                    .external_dir(&missing)
                    .external_dir(&invalid),
            )
        });
        fs::remove_dir_all(root)?;

        assert_eq!(report.missing_external_dirs, [missing], "{report:?}");
        assert!(
            matches!(report.failures.as_slice(), [failure] if failure.source == invalid.to_string_lossy()),
            "{report:?}"
        );
        Ok(())
    }

    #[test]
    fn load_options_default_to_external_then_embedded_for_package_friendly_apps() {
        let options = FontLoadOptions::new(FontLoadMode::ExternalThenEmbedded)
            .external_dir("assets/fonts")
            .embedded("Inter-Regular.ttf", b"font-bytes" as &'static [u8])
            .require_family("Inter");

        assert_eq!(options.mode, FontLoadMode::ExternalThenEmbedded);
        assert_eq!(options.external_dirs.len(), 1);
        assert_eq!(options.embedded_fonts.len(), 1);
        assert_eq!(
            options.required_families.as_slice(),
            [SharedString::from("Inter")]
        );
    }

    #[test]
    fn report_tracks_missing_required_families() {
        let report = FontLoadReport {
            missing_required_families: vec![SharedString::from("MiSans")],
            ..Default::default()
        };

        assert!(!report.required_families_available());
    }

    fn temp_dir(label: &str) -> std::path::PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("{label}-{unique}"))
    }
}
