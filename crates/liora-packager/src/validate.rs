use std::{
    fmt, fs,
    path::{Path, PathBuf},
};

mod asset_paths;

#[derive(Debug, Clone, PartialEq, Eq)]
/// Validation failures that can be reported by packaging layout checks.
pub enum ValidationError {
    /// Reports a required packaging path that does not exist.
    MissingPath {
        /// Human-readable label for the required packaging resource.
        label: String,
        /// Expected filesystem path that was missing.
        path: PathBuf,
    },
    /// Reports a packaging asset that exists but fails validation.
    InvalidAsset {
        /// Human-readable label for the invalid packaging resource.
        label: String,
        /// Filesystem path of the invalid asset.
        path: PathBuf,
        /// Explanation of why the asset failed validation.
        reason: String,
    },
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingPath { label, path } => {
                write!(f, "missing {label}: {}", path.display())
            }
            Self::InvalidAsset {
                label,
                path,
                reason,
            } => {
                write!(f, "invalid {label}: {} ({reason})", path.display())
            }
        }
    }
}

impl std::error::Error for ValidationError {}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
/// Result of validating the package layout and app assets.
pub struct ValidationReport {
    /// Validation errors collected while checking the operation.
    pub errors: Vec<ValidationError>,
}

impl ValidationReport {
    /// Returns whether validation completed without errors.
    pub fn is_ok(&self) -> bool {
        self.errors.is_empty()
    }

    fn require_directory(&mut self, label: impl Into<String>, path: PathBuf) {
        match fs::metadata(&path) {
            Ok(metadata) if metadata.is_dir() => {}
            Ok(_) => self.errors.push(ValidationError::InvalidAsset {
                label: label.into(),
                path,
                reason: "expected a directory".into(),
            }),
            Err(error) => self.record_io_error(label, path, error),
        }
    }

    fn record_io_error(&mut self, label: impl Into<String>, path: PathBuf, error: std::io::Error) {
        let label = label.into();
        self.errors
            .push(if error.kind() == std::io::ErrorKind::NotFound {
                ValidationError::MissingPath { label, path }
            } else {
                ValidationError::InvalidAsset {
                    label,
                    path,
                    reason: error.to_string(),
                }
            });
    }

    fn require_file_bytes(&mut self, label: &str, path: &Path) -> Option<Vec<u8>> {
        let result = fs::metadata(path).and_then(|metadata| {
            if metadata.is_file() {
                fs::read(path)
            } else {
                Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    "expected a regular file",
                ))
            }
        });
        match result {
            Ok(bytes) => Some(bytes),
            Err(error) => {
                self.record_io_error(label, path.to_path_buf(), error);
                None
            }
        }
    }

    fn require_text(&mut self, label: &str, path: &Path) -> Option<String> {
        let bytes = self.require_file_bytes(label, path)?;
        match String::from_utf8(bytes) {
            Ok(text) => Some(text),
            Err(_) => {
                self.errors.push(ValidationError::InvalidAsset {
                    label: label.into(),
                    path: path.to_path_buf(),
                    reason: "text file is not valid UTF-8".into(),
                });
                None
            }
        }
    }

    fn require_magic(&mut self, label: impl Into<String>, path: PathBuf, magic: &[u8]) {
        let label = label.into();
        if let Some(bytes) = self.require_file_bytes(&label, &path) {
            if !bytes.starts_with(magic) {
                self.errors.push(ValidationError::InvalidAsset {
                    label,
                    path,
                    reason: format!("unexpected file header; {} bytes", bytes.len()),
                });
            }
        }
    }

    fn require_svg(&mut self, label: impl Into<String>, path: PathBuf) {
        let label = label.into();
        if let Some(text) = self.require_text(&label, &path) {
            if !text.contains("<svg") || !text.contains("</svg>") {
                self.errors.push(ValidationError::InvalidAsset {
                    label,
                    path,
                    reason: format!("not an SVG document; {} bytes", text.len()),
                });
            }
        }
    }

    fn require_text_contains(
        &mut self,
        label: impl Into<String>,
        path: PathBuf,
        required: &[&str],
    ) {
        let label = label.into();
        if let Some(text) = self.require_text(&label, &path) {
            for value in required {
                if !text.contains(value) {
                    self.errors.push(ValidationError::InvalidAsset {
                        label,
                        path,
                        reason: format!("missing required text: {value}"),
                    });
                    return;
                }
            }
        }
    }
}

/// Validates the shared packaging directory and brand resources.
pub fn validate_packaging_layout(root: impl Into<PathBuf>) -> ValidationReport {
    let root = root.into();
    let mut report = ValidationReport::default();

    report.require_directory("packaging directory", root.join("packaging"));
    report.require_directory("packaging icons directory", root.join("packaging/icons"));
    report.require_directory("packaging linux directory", root.join("packaging/linux"));
    report.require_directory("packaging macos directory", root.join("packaging/macos"));
    report.require_directory(
        "packaging windows directory",
        root.join("packaging/windows"),
    );
    report.require_text_contains(
        "macOS entitlements plist",
        root.join("packaging/macos/Entitlements.plist"),
        &["<plist", "<dict>", "</dict>", "</plist>"],
    );

    report
}

/// Validates shared packaging resources plus caller-provided app metadata.
pub fn validate_app_packaging_layout<'a>(
    root: impl Into<PathBuf>,
    apps: impl IntoIterator<Item = &'a crate::AppMetadata>,
) -> ValidationReport {
    let root = root.into();
    let mut report = validate_packaging_layout(root.clone());

    for metadata in apps {
        report.require_text_contains(
            format!("{} packager config", metadata.binary),
            metadata.packager_config_path(&root),
            &[],
        );
        report.require_text_contains(
            format!("{} linux desktop entry", metadata.binary),
            metadata.linux_desktop_path(&root),
            &[],
        );
        report.require_text_contains(
            format!("{} linux metainfo", metadata.binary),
            metadata.linux_metainfo_path(&root),
            &[],
        );
        require_icon_set(&mut report, &root, &metadata.icon_stem, &metadata.name);
        for size in [16, 24, 32, 48, 64, 128, 256, 512] {
            report.require_magic(
                format!("{} hicolor {size}x{size} icon", metadata.name),
                metadata.hicolor_png_path(&root, size),
                b"\x89PNG\r\n\x1a\n",
            );
        }
        validate_windows_resources(&mut report, &root, metadata);
        let icons = metadata.generated_icon_assets_path(&root);
        if let Err(error) = asset_paths::validate_optional_tree(&root, &icons) {
            report.errors.push(ValidationError::InvalidAsset {
                label: format!("{} generated icon assets", metadata.name),
                path: icons,
                reason: error.to_string(),
            });
        }
    }

    report
}

fn validate_windows_resources(
    report: &mut ValidationReport,
    root: &Path,
    metadata: &crate::AppMetadata,
) {
    let manifest_path = metadata.windows_common_controls_manifest_path(root);
    report.require_text_contains(
        "Windows Common Controls v6 manifest reference",
        manifest_path,
        &[
            "Microsoft.Windows.Common-Controls",
            "version=\"6.0.0.0\"",
            "publicKeyToken=\"6595b64144ccf1df\"",
            "processorArchitecture=\"*\"",
            "requestedExecutionLevel level=\"asInvoker\"",
        ],
    );

    let expected_icon = format!("../../packaging/icons/{}.ico", metadata.icon_stem);
    let expected_original_filename = format!("{}.exe", metadata.binary);
    report.require_text_contains(
        format!("{} Windows resource build script", metadata.name),
        metadata.windows_resource_build_script_path(root),
        &[
            ".set_icon",
            &expected_icon,
            "ProductName",
            &metadata.name,
            "FileDescription",
            "CompanyName",
            "OriginalFilename",
            &expected_original_filename,
        ],
    );
}

fn require_icon_set(
    report: &mut ValidationReport,
    root: &std::path::Path,
    stem: &str,
    label: &str,
) {
    let dir = root.join("packaging/icons");
    report.require_svg(format!("{label} svg icon"), dir.join(format!("{stem}.svg")));
    report.require_magic(
        format!("{label} png icon"),
        dir.join(format!("{stem}.png")),
        b"\x89PNG\r\n\x1a\n",
    );
    report.require_magic(
        format!("{label} ico icon"),
        dir.join(format!("{stem}.ico")),
        b"\x00\x00\x01\x00",
    );
    report.require_magic(
        format!("{label} icns icon"),
        dir.join(format!("{stem}.icns")),
        b"icns",
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_root(name: &str) -> PathBuf {
        let root = std::env::temp_dir()
            .join(format!("liora-packager-tests-{}", std::process::id()))
            .join(name);
        let _ = fs::remove_dir_all(&root);
        root
    }

    fn write_file(path: &Path, bytes: &[u8]) {
        fs::create_dir_all(path.parent().expect("fixture path has a parent"))
            .expect("create fixture parent");
        fs::write(path, bytes).expect("write fixture file");
    }

    fn write_icon_set(root: &Path, stem: &str) {
        let icon_dir = root.join("packaging/icons");
        write_file(
            &icon_dir.join(format!("{stem}.svg")),
            b"<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>",
        );
        write_file(
            &icon_dir.join(format!("{stem}.png")),
            b"\x89PNG\r\n\x1a\npng",
        );
        write_file(
            &icon_dir.join(format!("{stem}.ico")),
            b"\x00\x00\x01\x00ico",
        );
        write_file(&icon_dir.join(format!("{stem}.icns")), b"icns");
    }

    fn write_shared_layout(root: &Path) {
        fs::create_dir_all(root.join("packaging/linux")).expect("create linux packaging dir");
        fs::create_dir_all(root.join("packaging/macos")).expect("create macos packaging dir");
        fs::create_dir_all(root.join("packaging/windows")).expect("create windows packaging dir");
        write_file(
            &root.join("packaging/macos/Entitlements.plist"),
            b"<plist version=\"1.0\"><dict></dict></plist>",
        );
    }

    fn write_app_layout(root: &Path, app: &crate::AppMetadata) {
        write_file(&app.packager_config_path(root), b"name = \"sample-app\"\n");
        write_file(&app.linux_desktop_path(root), b"[Desktop Entry]\n");
        write_file(&app.linux_metainfo_path(root), b"<component></component>\n");
        write_icon_set(root, &app.icon_stem);
        for size in [16, 24, 32, 48, 64, 128, 256, 512] {
            write_file(&app.hicolor_png_path(root, size), b"\x89PNG\r\n\x1a\npng");
        }
        write_file(
            &app.windows_common_controls_manifest_path(root),
            br#"
<assembly>
  <dependency>
    <dependentAssembly>
      <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*" />
    </dependentAssembly>
  </dependency>
  <trustInfo>
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="asInvoker" uiAccess="false" />
      </requestedPrivileges>
    </security>
  </trustInfo>
</assembly>
"#,
        );
        write_file(
            &app.windows_resource_build_script_path(root),
            br#"
fn main() {
    let mut resource = winresource::WindowsResource::new();
    resource.set_icon("../../packaging/icons/sample-app.ico");
    resource.set("ProductName", "Sample App");
    resource.set("FileDescription", "Sample native app.");
    resource.set("CompanyName", "Example");
    resource.set("OriginalFilename", "sample-app.exe");
}
"#,
        );
    }

    fn sample_app() -> crate::AppMetadata {
        crate::AppMetadata::new(
            "sample",
            "dev.example.Sample",
            "Sample App",
            "sample-app",
            "sample-app",
            "Utility",
            "Sample native app.",
            "sample-app",
        )
    }

    #[test]
    fn empty_layout_reports_missing_paths() {
        let report = validate_packaging_layout("target/definitely-missing-liora-packaging-layout");
        assert!(!report.is_ok());
        assert!(
            report
                .errors
                .iter()
                .any(|error| error.to_string().contains("packaging directory"))
        );
    }

    #[test]
    fn app_layout_validation_uses_caller_provided_metadata() {
        let root = test_root("validate-sample-app-layout");
        let app = sample_app();
        write_shared_layout(&root);
        write_app_layout(&root, &app);
        let report = validate_app_packaging_layout(&root, [&app]);

        assert!(
            report.is_ok(),
            "packaging validation should pass for caller-owned app fixture: {:#?}",
            report.errors
        );
    }

    #[test]
    fn directory_at_required_file_path_is_invalid() {
        let root = test_root("validate-directory-instead-of-file");
        let app = sample_app();
        write_shared_layout(&root);
        write_app_layout(&root, &app);

        let paths = [
            app.packager_config_path(&root),
            app.linux_desktop_path(&root),
            app.linux_metainfo_path(&root),
            app.icon_png_path(&root),
            app.icon_svg_path(&root),
            app.icon_ico_path(&root),
            app.icon_icns_path(&root),
            app.hicolor_png_path(&root, 16),
            app.windows_common_controls_manifest_path(&root),
            app.windows_resource_build_script_path(&root),
            root.join("packaging/macos/Entitlements.plist"),
        ];
        for path in &paths {
            fs::remove_file(path).expect("remove required file");
            fs::create_dir(path).expect("replace required file with directory");
        }

        let report = validate_app_packaging_layout(&root, [&app]);
        for path in &paths {
            assert!(
                report.errors.iter().any(|error| {
                    matches!(error, ValidationError::InvalidAsset { path: actual, .. } if actual == path)
                }),
                "directory {} must not satisfy a required file: {:#?}",
                path.display(),
                report.errors
            );
            fs::remove_dir(path).expect("remove replacement directory");
        }

        let report = validate_app_packaging_layout(&root, [&app]);
        for path in &paths {
            assert!(report.errors.iter().any(|error| {
                matches!(error, ValidationError::MissingPath { path: actual, .. } if actual == path)
            }), "missing {} must remain MissingPath: {:#?}", path.display(), report.errors);
        }
    }

    #[test]
    fn invalid_utf8_required_text_resource_is_invalid() {
        let root = test_root("validate-invalid-utf8-resource");
        let app = sample_app();
        write_shared_layout(&root);
        write_app_layout(&root, &app);
        let paths = [
            app.packager_config_path(&root),
            app.linux_desktop_path(&root),
            app.linux_metainfo_path(&root),
            app.icon_svg_path(&root),
            app.windows_common_controls_manifest_path(&root),
            app.windows_resource_build_script_path(&root),
            root.join("packaging/macos/Entitlements.plist"),
        ];
        for path in &paths {
            write_file(path, b"\xff\xfe");
        }

        let report = validate_app_packaging_layout(&root, [&app]);
        for path in paths {
            assert!(
                report.errors.iter().any(|error| {
                    matches!(error, ValidationError::InvalidAsset { path: actual, .. } if actual == &path)
                }),
                "invalid UTF-8 in {} must fail validation: {:#?}",
                path.display(),
                report.errors
            );
        }
    }

    #[test]
    fn referenced_entitlements_are_required_but_optional_assets_are_not() {
        let root = test_root("validate-referenced-entitlements");
        let app = sample_app();
        write_shared_layout(&root);
        write_app_layout(&root, &app);
        assert!(!app.app_assets_fonts_path(&root).exists());
        assert!(!app.generated_icon_assets_path(&root).exists());
        assert!(validate_app_packaging_layout(&root, [&app]).is_ok());

        let path = root.join("packaging/macos/Entitlements.plist");
        fs::remove_file(&path).expect("remove referenced entitlements");
        let report = validate_app_packaging_layout(&root, [&app]);
        assert!(report.errors.iter().any(|error| {
            matches!(error, ValidationError::MissingPath { path: actual, .. } if actual == &path)
        }));

        write_file(&path, b"not a plist");
        let report = validate_app_packaging_layout(&root, [&app]);
        assert!(report.errors.iter().any(|error| {
            matches!(error, ValidationError::InvalidAsset { path: actual, .. } if actual == &path)
        }));
    }

    #[test]
    fn required_directories_reject_regular_files() {
        for relative in [
            "packaging",
            "packaging/icons",
            "packaging/linux",
            "packaging/macos",
            "packaging/windows",
        ] {
            let root = test_root(&format!(
                "validate-directory-{}",
                relative.replace('/', "-")
            ));
            let path = root.join(relative);
            write_file(&path, b"not a directory");
            let report = validate_packaging_layout(&root);
            assert!(report.errors.iter().any(|error| {
                matches!(error, ValidationError::InvalidAsset { path: actual, .. } if actual == &path)
            }), "file {} must not satisfy a required directory: {:#?}", path.display(), report.errors);
        }
    }

    #[cfg(unix)]
    #[test]
    fn non_not_found_filesystem_errors_are_invalid() {
        let root = test_root("validate-symlink-loop");
        let app = sample_app();
        write_shared_layout(&root);
        write_app_layout(&root, &app);
        let paths = [
            app.icon_png_path(&root),
            app.icon_svg_path(&root),
            app.windows_common_controls_manifest_path(&root),
            app.packager_config_path(&root),
            root.join("packaging/macos/Entitlements.plist"),
        ];
        for path in &paths {
            fs::remove_file(path).expect("remove required file");
            std::os::unix::fs::symlink(path.file_name().unwrap(), path)
                .expect("create symlink loop");
            assert_ne!(
                fs::read(path).unwrap_err().kind(),
                std::io::ErrorKind::NotFound
            );
        }
        let report = validate_app_packaging_layout(&root, [&app]);
        for path in &paths {
            assert!(report.errors.iter().any(|error| {
                matches!(error, ValidationError::InvalidAsset { path: actual, .. } if actual == path)
            }), "unreadable {} must be InvalidAsset: {:#?}", path.display(), report.errors);
        }
    }

    #[test]
    fn current_layout_keeps_shared_packaging_resources_valid() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let report = validate_packaging_layout(root);

        assert!(
            report.is_ok(),
            "shared packaging validation should pass for current layout: {:#?}",
            report.errors
        );
    }
}
