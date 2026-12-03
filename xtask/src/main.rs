use std::{
    collections::BTreeMap,
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

use liora_packager::{
    AppMetadata, FontVariant, PackageFormat, PackageManifest, Platform, cargo_packager_formats,
    collect_package_artifacts, generated_config_path_for, generated_rpm_config_path_for,
    package_out_dir_for, release_binaries_dir, render_cargo_packager_config_for,
    render_generate_rpm_config_for, supplemental_formats, validate_app_packaging_layout,
};

mod package_manifest;

const CARGO_PACKAGER_VERSION: &str = "0.11.8";

fn main() {
    if let Err(error) = run() {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("package") => package(args.collect()),
        Some("help") | Some("--help") | Some("-h") | None => {
            print_help();
            Ok(())
        }
        Some(other) => Err(format!("unknown xtask command '{other}'")),
    }
}

fn package(args: Vec<String>) -> Result<(), String> {
    let command = PackageCommand::parse(args)?;
    match command.action {
        PackageAction::Validate => validate(),
        PackageAction::ReleaseReadiness => release_readiness(&command),
        PackageAction::Build => build(command.apps, command.font_variant),
        PackageAction::Smoke => smoke(command.apps, command.format, command.font_variant),
        PackageAction::InstallSmoke => install_smoke(
            command.apps,
            command.format,
            command.dry_run,
            command.execute_install,
            command.font_variant,
        ),
        PackageAction::Package | PackageAction::Ci => package_formats(command),
    }
}

fn validate() -> Result<(), String> {
    let root = workspace_root()?;
    let apps = package_apps_metadata();
    let report = validate_app_packaging_layout(&root, apps.iter());
    if report.is_ok() {
        println!("packaging layout OK");
        return Ok(());
    }

    for error in report.errors {
        eprintln!("- {error}");
    }
    Err("packaging layout validation failed".into())
}

fn release_readiness(command: &PackageCommand) -> Result<(), String> {
    let root = workspace_root()?;
    let mut report = ReleaseReadinessReport::default();

    match validate() {
        Ok(()) => report.pass(
            "packaging layout",
            "all required packaging resources are present",
        ),
        Err(error) => report.fail("packaging layout", error),
    }

    check_license_policy(&root, &mut report);
    check_release_tag_policy(&mut report);
    check_signing_policy(&mut report, rpm_artifacts_expected(command));
    check_release_workflow(&root, &mut report);
    check_sdk_release_workflow(&root, &mut report);

    write_release_readiness_report(&root, &report)?;
    report.print();

    if report.has_failures() {
        Err("release readiness gate failed".into())
    } else {
        println!("release readiness OK");
        Ok(())
    }
}

#[derive(Debug, Default)]
struct ReleaseReadinessReport {
    items: Vec<ReleaseReadinessItem>,
}

#[derive(Debug)]
struct ReleaseReadinessItem {
    name: String,
    status: ReleaseReadinessStatus,
    detail: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ReleaseReadinessStatus {
    Pass,
    Warn,
    Fail,
}

impl ReleaseReadinessStatus {
    fn label(self) -> &'static str {
        match self {
            Self::Pass => "PASS",
            Self::Warn => "WARN",
            Self::Fail => "FAIL",
        }
    }

    fn markdown_icon(self) -> &'static str {
        match self {
            Self::Pass => "✅",
            Self::Warn => "⚠️",
            Self::Fail => "❌",
        }
    }
}

impl ReleaseReadinessReport {
    fn pass(&mut self, name: impl Into<String>, detail: impl Into<String>) {
        self.push(name, ReleaseReadinessStatus::Pass, detail);
    }

    fn warn(&mut self, name: impl Into<String>, detail: impl Into<String>) {
        self.push(name, ReleaseReadinessStatus::Warn, detail);
    }

    fn fail(&mut self, name: impl Into<String>, detail: impl Into<String>) {
        self.push(name, ReleaseReadinessStatus::Fail, detail);
    }

    fn push(
        &mut self,
        name: impl Into<String>,
        status: ReleaseReadinessStatus,
        detail: impl Into<String>,
    ) {
        self.items.push(ReleaseReadinessItem {
            name: name.into(),
            status,
            detail: detail.into(),
        });
    }

    fn has_failures(&self) -> bool {
        self.items
            .iter()
            .any(|item| item.status == ReleaseReadinessStatus::Fail)
    }

    fn print(&self) {
        for item in &self.items {
            println!(
                "release-readiness [{}] {}: {}",
                item.status.label(),
                item.name,
                item.detail
            );
        }
    }

    fn to_markdown(&self) -> String {
        let mut text = String::from("# Liora release readiness report\n\n");
        text.push_str(
            "This report is generated by `cargo run -p xtask -- package release-readiness`.\n\n",
        );
        text.push_str("| Status | Gate | Detail |\n");
        text.push_str("| --- | --- | --- |\n");
        for item in &self.items {
            text.push_str("| ");
            text.push_str(item.status.markdown_icon());
            text.push(' ');
            text.push_str(item.status.label());
            text.push_str(" | ");
            text.push_str(&escape_markdown_table_cell(&item.name));
            text.push_str(" | ");
            text.push_str(&escape_markdown_table_cell(&item.detail));
            text.push_str(" |\n");
        }
        text.push_str("\nAdvisory policy items are informational. Failures block publishing.\n");
        text
    }
}

fn check_license_policy(root: &Path, report: &mut ReleaseReadinessReport) {
    let license_path = root.join("LICENSE.md");
    match fs::read_to_string(&license_path) {
        Ok(text) if text.contains("LicenseRef-Liora") => report.pass(
            "license policy",
            "LICENSE.md declares the repository's current LicenseRef-Liora proprietary policy",
        ),
        Ok(_) => report.fail(
            "license policy",
            "LICENSE.md exists but does not declare the LicenseRef-Liora package policy",
        ),
        Err(_) => report.fail(
            "license policy",
            "missing LICENSE.md; choose OSS license metadata or document LicenseRef-Liora proprietary policy before release",
        ),
    }
}

fn check_release_tag_policy(report: &mut ReleaseReadinessReport) {
    let version = app_version();
    let base_version = env!("CARGO_PKG_VERSION");
    if let Ok(ref_name) = env::var("GITHUB_REF_NAME") {
        if let Some(tag_version) = ref_name.strip_prefix('v') {
            if tag_version == base_version && tag_version == version {
                report.pass(
                    "release tag version",
                    format!("tag {ref_name} matches package version {base_version}"),
                );
            } else {
                report.fail(
                    "release tag version",
                    format!(
                        "tag {ref_name} must match crates/liora-packager version {base_version} and LIORA_PACKAGE_VERSION {version}"
                    ),
                );
            }
            return;
        }
    }

    if version.contains("-preview.") {
        report.pass(
            "release tag version",
            format!("preview package version {version} is allowed outside v* releases"),
        );
    } else {
        report.pass(
            "release tag version",
            format!(
                "local or branch validation is not a v* release tag; package version is {version}"
            ),
        );
    }
}

fn rpm_artifacts_expected(command: &PackageCommand) -> bool {
    !command.dry_run
        && (command.format == PackageFormat::Rpm
            || (command.format == PackageFormat::PlatformDefaults
                && command
                    .apps
                    .iter()
                    .any(|app| matches!(app, PackageApp::Gallery))))
}

fn check_signing_policy(report: &mut ReleaseReadinessReport, rpm_artifacts_expected: bool) {
    let require_signing = env_truthy("LIORA_REQUIRE_SIGNING");
    let allow_unsigned_release = env_truthy("LIORA_ALLOW_UNSIGNED_RELEASE");
    let platform = Platform::current();
    if platform == Platform::Linux && !rpm_artifacts_expected {
        report.pass(
            "RPM signing policy",
            "this run does not produce RPM packages",
        );
        return;
    }
    let missing = signing_env_missing(platform);
    if platform == Platform::Linux
        && let Err(error) = rpm_signing_key(true)
    {
        report.fail("RPM signing policy", error);
        return;
    }
    if missing.is_empty() {
        report.pass(
            "signing/notarization policy",
            format!("{} signing inputs are configured", platform.as_str()),
        );
    } else if require_signing {
        report.fail(
            "signing/notarization policy",
            format!(
                "LIORA_REQUIRE_SIGNING=true but missing {}",
                missing.join(", ")
            ),
        );
    } else if allow_unsigned_release {
        report.pass(
            "signing/notarization policy",
            format!(
                "unsigned build explicitly allowed by LIORA_ALLOW_UNSIGNED_RELEASE=true; provide {} and set LIORA_REQUIRE_SIGNING=true when signed release enforcement is required",
                missing.join(", ")
            ),
        );
    } else {
        report.warn(
            "signing/notarization policy",
            format!(
                "unsigned build allowed only when LIORA_ALLOW_UNSIGNED_RELEASE=true; otherwise provide {} or set LIORA_REQUIRE_SIGNING=true to fail closed",
                missing.join(", ")
            ),
        );
    }
}

fn signing_env_missing(platform: Platform) -> Vec<&'static str> {
    let required = match platform {
        Platform::Linux => &["LIORA_RPM_SIGNING_KEY"][..],
        Platform::Macos => &[
            "LIORA_MACOS_CODESIGN_IDENTITY",
            "LIORA_MACOS_NOTARY_APPLE_ID",
            "LIORA_MACOS_NOTARY_TEAM_ID",
            "LIORA_MACOS_NOTARY_PASSWORD",
        ][..],
        Platform::Windows => &[
            "LIORA_WINDOWS_SIGNTOOL_CERT_PATH",
            "LIORA_WINDOWS_SIGNTOOL_CERT_PASSWORD",
            "LIORA_WINDOWS_TIMESTAMP_URL",
        ][..],
    };

    required
        .iter()
        .copied()
        .filter(|key| {
            env::var(key)
                .map(|value| value.trim().is_empty())
                .unwrap_or(true)
        })
        .collect()
}

fn env_truthy(key: &str) -> bool {
    env::var(key)
        .map(|value| {
            matches!(
                value.to_ascii_lowercase().as_str(),
                "1" | "true" | "yes" | "on"
            )
        })
        .unwrap_or(false)
}

fn check_release_workflow(root: &Path, report: &mut ReleaseReadinessReport) {
    let workflow_path = root.join(".github/workflows/package.yml");
    match fs::read_to_string(&workflow_path) {
        Ok(text)
            if text.contains("release-readiness")
                && text.contains("gh release create")
                && text.contains("liora-release-gallery-packages-*")
                && text.contains("liora-release-binaries-*") =>
        {
            report.pass(
                "release workflow",
                "package.yml contains release readiness, Gallery package artifacts, raw binary artifacts, grouped release notes, and GitHub Release upload steps",
            );
        }
        Ok(_) => report.fail(
            "release workflow",
            "package.yml is missing release-readiness, Gallery package artifacts, raw binary artifacts, or GitHub Release publishing steps",
        ),
        Err(_) => report.fail("release workflow", "missing .github/workflows/package.yml"),
    }
}

const SDK_CRATES_IO_ORDER: &str = "liora-theme liora-icons-optimizer liora-tray liora-packager liora-updater liora-core liora-icons liora-icons-lucide liora-icons-antd liora-icons-ionic liora-icons-tabler liora-icons-carbon liora-icons-material liora-components liora liora-webview";

fn check_sdk_release_workflow(root: &Path, report: &mut ReleaseReadinessReport) {
    let workflow_path = root.join(".github/workflows/release-sdk.yml");
    match fs::read_to_string(&workflow_path) {
        Ok(text)
            if text.contains("CRATES_IO_TOKEN")
                && text.contains("cargo package -p")
                && text.contains("cargo publish -p")
                && !text.contains(concat!("cargo publish -p \"$crate\" ", "--", "token"))
                && text.lines().any(|line| {
                    line.trim()
                        .strip_prefix("CRATES_IO_CRATES:")
                        .is_some_and(|order| order.trim().trim_matches('"') == SDK_CRATES_IO_ORDER)
                }) =>
        {
            report.pass(
                "SDK release workflow",
                "release-sdk.yml verifies and publishes SDK crates, including icon libraries, utility crates, the facade, and opt-in liora-webview in dependency order with CARGO_REGISTRY_TOKEN authentication",
            );
        }
        Ok(_) => report.fail(
            "SDK release workflow",
            "release-sdk.yml is missing SDK package verification, publish commands, environment-token wiring, liora/liora-packager/liora-updater/liora-webview crates, dependency order, or deprecated token-argument guard",
        ),
        Err(_) => report.fail("SDK release workflow", "missing .github/workflows/release-sdk.yml"),
    }
}

fn write_release_readiness_report(
    root: &Path,
    report: &ReleaseReadinessReport,
) -> Result<(), String> {
    let package_dir = root.join("target/packages");
    fs::create_dir_all(&package_dir)
        .map_err(|error| format!("failed to create {}: {error}", package_dir.display()))?;
    let path = package_dir.join("release-readiness.md");
    fs::write(&path, report.to_markdown())
        .map_err(|error| format!("failed to write {}: {error}", path.display()))?;
    println!("release readiness report written: {}", path.display());
    Ok(())
}

fn escape_markdown_table_cell(value: &str) -> String {
    value.replace('|', "\\|").replace('\n', "<br>")
}

fn require_format_coverage(
    artifacts: &[liora_packager::PackageArtifact],
    formats: &[PackageFormat],
) -> Result<(), String> {
    for format in formats {
        if !artifacts.iter().any(|artifact| artifact.format == *format) {
            return Err(format!(
                "requested package format missing from artifacts: {}",
                format.as_str()
            ));
        }
    }
    Ok(())
}
fn smoke(
    apps: Vec<PackageApp>,
    format: PackageFormat,
    font_variant: FontVariant,
) -> Result<(), String> {
    let root = workspace_root()?;
    let platform = Platform::current();
    let formats: Vec<_> = if format == PackageFormat::PlatformDefaults {
        PackageFormat::defaults_for(platform).to_vec()
    } else {
        vec![format]
    };

    let mut checked = 0usize;
    for app in apps {
        let metadata = app.metadata();
        let out_dir = package_out_dir_for(&root, &metadata, platform, font_variant);
        let artifacts = collect_package_artifacts(
            &metadata.package,
            &app_version(),
            platform,
            &target_triple(),
            git_short_sha(&root).as_deref(),
            &out_dir,
            &formats,
        )
        .map_err(|error| {
            format!(
                "failed to inspect package artifacts from {}: {error}",
                out_dir.display()
            )
        })?;

        require_format_coverage(&artifacts, &formats)
            .map_err(|error| format!("{error}: app={}", metadata.package))?;

        for artifact in artifacts {
            smoke_artifact(&root, &metadata, platform, artifact.format, &artifact.path)?;
            checked += 1;
        }
    }

    println!("package smoke OK: checked {checked} artifact(s)");
    Ok(())
}

fn install_smoke(
    apps: Vec<PackageApp>,
    format: PackageFormat,
    dry_run: bool,
    execute_install: bool,
    font_variant: FontVariant,
) -> Result<(), String> {
    let root = workspace_root()?;
    let platform = Platform::current();
    let formats: Vec<_> = if format == PackageFormat::PlatformDefaults {
        PackageFormat::defaults_for(platform).to_vec()
    } else {
        vec![format]
    };

    let mut plans = Vec::new();
    let mut checked = 0usize;
    for app in apps {
        let metadata = app.metadata();
        let out_dir = package_out_dir_for(&root, &metadata, platform, font_variant);
        if dry_run {
            for format in &formats {
                let path =
                    expected_artifact_path(&out_dir, &metadata, platform, *format, font_variant);
                let plan = install_smoke_plan(&metadata, platform, *format, &path);
                println!("{plan}");
                plans.push(plan);
                checked += 1;
            }
            continue;
        }

        let artifacts = collect_package_artifacts(
            &metadata.package,
            &app_version(),
            platform,
            &target_triple(),
            git_short_sha(&root).as_deref(),
            &out_dir,
            &formats,
        )
        .map_err(|error| {
            format!(
                "failed to inspect package artifacts from {}: {error}",
                out_dir.display()
            )
        })?;
        require_format_coverage(&artifacts, &formats)
            .map_err(|error| format!("{error}: app={}", metadata.package))?;

        for artifact in artifacts {
            smoke_artifact(&root, &metadata, platform, artifact.format, &artifact.path)?;
            let plan = install_smoke_plan(&metadata, platform, artifact.format, &artifact.path);
            println!("{plan}");
            if execute_install {
                execute_install_smoke(&root, &metadata, platform, artifact.format, &artifact.path)?;
            }
            plans.push(plan);
            checked += 1;
        }
    }

    write_install_smoke_plan(&root, &plans, execute_install)?;
    println!(
        "install-smoke {} OK: checked {checked} artifact(s)",
        if execute_install {
            "execute"
        } else if dry_run {
            "dry-run plan"
        } else {
            "plan"
        }
    );
    Ok(())
}

fn expected_artifact_path(
    out_dir: &Path,
    app: &AppMetadata,
    platform: Platform,
    format: PackageFormat,
    font_variant: FontVariant,
) -> PathBuf {
    let package = app.package.as_str();

    match (platform, format) {
        (_, PackageFormat::TarGz) => portable_tar_gz_path(
            out_dir,
            package,
            &app_version(),
            platform,
            &target_triple(),
            font_variant,
        ),
        (Platform::Linux, PackageFormat::Deb) => {
            out_dir.join(format!("{package}_{}_amd64.deb", app_version()))
        }
        (Platform::Linux, PackageFormat::Rpm) => {
            out_dir.join(format!("{package}-{}.x86_64.rpm", app_version()))
        }
        (Platform::Linux, PackageFormat::AppImage) => {
            out_dir.join(format!("{package}-{}.AppImage", app_version()))
        }
        (Platform::Macos, PackageFormat::App) => out_dir.join(format!("{}.app", app.name)),
        (Platform::Macos, PackageFormat::Dmg) => {
            out_dir.join(format!("{package}_{}.dmg", app_version()))
        }
        (Platform::Windows, PackageFormat::Nsis) => {
            out_dir.join(format!("{package}_{}_setup.exe", app_version()))
        }
        (Platform::Windows, PackageFormat::Msi) => {
            out_dir.join(format!("{package}_{}.msi", app_version()))
        }
        (_, other) => out_dir.join(format!("{package}-{}.{}", app_version(), other.as_str())),
    }
}

fn install_smoke_plan(
    app: &liora_packager::AppMetadata,
    platform: Platform,
    format: PackageFormat,
    path: &Path,
) -> String {
    let path = path.to_string_lossy();
    let shell_path = shell_quote(path.as_ref());
    let binary = shell_quote(&app.binary);
    let package = shell_quote(&app.package);
    match (platform, format) {
        (Platform::Linux, PackageFormat::Deb) => format!(
            "install-smoke plan: app={} format=deb\n  install: sudo dpkg -i {shell_path} || sudo apt-get -f install -y\n  smoke: timeout 15s {binary} || true  # GUI app may stay open until timeout\n  uninstall: sudo apt-get remove -y {package}",
            app.package
        ),
        (Platform::Linux, PackageFormat::Rpm) => format!(
            "install-smoke plan: app={} format=rpm\n  trust: verify the publisher's OpenPGP fingerprint independently, then sudo rpm --import <publisher-public-key>\n  verify: rpmkeys --define '_pkgverify_level all' --checksig {shell_path}\n  install (Fedora/RHEL): sudo dnf --setopt=localpkg_gpgcheck=1 install {shell_path}\n  install (openSUSE/SLES): sudo zypper install {shell_path}\n  smoke: timeout 15s {binary} || true  # GUI app may stay open until timeout\n  uninstall: sudo rpm -e {package}",
            app.package
        ),
        (Platform::Linux, PackageFormat::AppImage) => format!(
            "install-smoke plan: app={} format=appimage\n  install: chmod +x {shell_path}\n  smoke: timeout 15s {shell_path} || true  # GUI app may stay open until timeout\n  uninstall: rm -f <copied-appimage-if-installed>",
            app.package
        ),
        (_, PackageFormat::TarGz) => {
            let package_prefix = shell_quote(&format!("{}-", app.package));
            format!(
                "install-smoke plan: app={} format=tar.gz\n  install: mkdir -p target/install-smoke && tar -xzf {shell_path} -C target/install-smoke\n  smoke: verify launcher, bin/{}, icons and README exist\n  uninstall: rm -rf -- target/install-smoke/{package_prefix}*",
                app.package, app.binary
            )
        }
        (Platform::Macos, PackageFormat::App) => {
            let bundle_name = shell_quote(&format!("{}.app", app.name));
            let executable_name = shell_quote(&app.binary);
            let source_path = shell_quote(path.as_ref());
            format!(
                "install-smoke plan: app={} format=app\n  run:\n    (\n      set -eu\n      if ! install_dir=\"$(mktemp -d \"${{TMPDIR:-/tmp}}/liora-install-smoke.XXXXXX\")\"; then\n        printf '%s\\n' 'failed to create temporary install-smoke directory' >&2\n        exit 1\n      fi\n      if [ -z \"$install_dir\" ] || [ ! -d \"$install_dir\" ]; then\n        printf '%s\\n' 'mktemp did not create an install-smoke directory' >&2\n        exit 1\n      fi\n      trap 'rm -rf -- \"$install_dir\"' EXIT\n      bundle_path=\"$install_dir\"/{bundle_name}\n      executable_path=\"$bundle_path/Contents/MacOS\"/{executable_name}\n      cp -R -- {source_path} \"$bundle_path\"\n      test -f \"$executable_path\"\n      test -x \"$executable_path\"\n      open -W -n \"$bundle_path\"\n    )",
                app.package
            )
        }
        (Platform::Macos, PackageFormat::Dmg) => format!(
            "install-smoke plan: app={} format=dmg\n  install: hdiutil attach {shell_path}; copy .app to /tmp/liora-install-smoke\n  smoke: open copied .app if runner policy allows\n  uninstall: hdiutil detach <mount>; rm -rf /tmp/liora-install-smoke",
            app.package
        ),
        (Platform::Windows, PackageFormat::Nsis) => {
            let path = path.replace('%', "%LIORA_INSTALL_SMOKE_PERCENT%");
            format!(
                "install-smoke plan: app={} format=nsis\n  shell: interactive cmd.exe /V:OFF (not a batch file)\n  prepare: set \"LIORA_INSTALL_SMOKE_PERCENT=%\"\n  install: \"{path}\" /S /D=%TEMP%\\InstallSmoke\\{}\n  smoke: run installed {}.exe with timeout if runner policy allows\n  uninstall: invoke generated uninstaller silently, then remove temp directory",
                app.package, app.binary, app.binary
            )
        }
        (Platform::Windows, PackageFormat::Msi) => {
            let path = path.replace('%', "%LIORA_INSTALL_SMOKE_PERCENT%");
            format!(
                "install-smoke plan: app={} format=msi\n  shell: interactive cmd.exe /V:OFF (not a batch file)\n  prepare: set \"LIORA_INSTALL_SMOKE_PERCENT=%\"\n  install: msiexec /i \"{path}\" /qn TARGETDIR=\"%TEMP%\\InstallSmoke\\{}\"\n  smoke: run installed {}.exe with timeout if runner policy allows\n  uninstall: msiexec /x \"{path}\" /qn",
                app.package, app.binary, app.binary
            )
        }
        (_, other) => format!(
            "install-smoke plan: app={} format={}\n  artifact: {path}\n  install/uninstall smoke is platform-specific and currently plan-only",
            app.package,
            other.as_str()
        ),
    }
}

fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

fn execute_install_smoke(
    root: &Path,
    app: &liora_packager::AppMetadata,
    platform: Platform,
    format: PackageFormat,
    path: &Path,
) -> Result<(), String> {
    match format {
        PackageFormat::TarGz => execute_portable_install_smoke(root, app, platform, path),
        _ => Err(format!(
            "refusing to execute install-smoke for format={} without a dedicated safe executor; rerun without --execute-install to generate the plan",
            format.as_str()
        )),
    }
}

fn execute_portable_install_smoke(
    root: &Path,
    app: &liora_packager::AppMetadata,
    platform: Platform,
    path: &Path,
) -> Result<(), String> {
    smoke_portable_tar_gz(app, platform, path)?;
    let install_root = root.join("target").join("install-smoke").join(&app.package);
    if install_root.exists() {
        fs::remove_dir_all(&install_root)
            .map_err(|error| format!("failed to reset {}: {error}", install_root.display()))?;
    }

    let result = (|| {
        fs::create_dir_all(&install_root)
            .map_err(|error| format!("failed to create {}: {error}", install_root.display()))?;
        let status = Command::new("tar")
            .arg("-xzf")
            .arg(path)
            .arg("-C")
            .arg(&install_root)
            .status()
            .map_err(|error| format!("failed to spawn tar for install-smoke: {error}"))?;
        if !status.success() {
            return Err(format!(
                "portable install-smoke extraction failed: {}",
                path.display()
            ));
        }

        let mut found_launcher = false;
        for entry in fs::read_dir(&install_root)
            .map_err(|error| format!("failed to list {}: {error}", install_root.display()))?
        {
            let entry =
                entry.map_err(|error| format!("failed to read install-smoke entry: {error}"))?;
            let package_root = entry.path();
            let launcher = package_root.join(&app.binary);
            let bin_dir = package_root.join("bin");
            let bin_binary = bin_dir.join(&app.binary);
            if entry.file_type().is_ok_and(|kind| kind.is_dir())
                && launcher
                    .symlink_metadata()
                    .is_ok_and(|metadata| metadata.file_type().is_file())
                && fs::symlink_metadata(bin_dir).is_ok_and(|metadata| metadata.file_type().is_dir())
                && bin_binary
                    .symlink_metadata()
                    .is_ok_and(|metadata| metadata.file_type().is_file())
            {
                found_launcher = true;
                break;
            }
        }
        if !found_launcher {
            return Err(format!(
                "portable install-smoke did not find regular launcher and bin binary under {}",
                install_root.display()
            ));
        }
        Ok(())
    })();

    let cleanup = if install_root.exists() {
        fs::remove_dir_all(&install_root).map_err(|error| {
            format!(
                "failed to uninstall portable smoke dir {}: {error}",
                install_root.display()
            )
        })
    } else {
        Ok(())
    };
    result.and(cleanup)?;
    println!(
        "install-smoke execute OK: app={} format=tar.gz install-root={}",
        app.package,
        install_root.display()
    );
    Ok(())
}

fn write_install_smoke_plan(
    root: &Path,
    plans: &[String],
    execute_install: bool,
) -> Result<(), String> {
    let package_dir = root.join("target").join("packages");
    fs::create_dir_all(&package_dir)
        .map_err(|error| format!("failed to create {}: {error}", package_dir.display()))?;
    let path = package_dir.join("install-smoke-plan.md");
    let mut text = String::from("# Liora package install/uninstall smoke plan\n\n");
    text.push_str(if execute_install {
        "Mode: execute selected safe install smoke paths.\n\n"
    } else {
        "Mode: plan-only. No system package installation was performed.\n\n"
    });
    for plan in plans {
        text.push_str("```text\n");
        text.push_str(plan);
        text.push_str("\n```\n\n");
    }
    fs::write(&path, text)
        .map_err(|error| format!("failed to write {}: {error}", path.display()))?;
    println!("install-smoke plan written: {}", path.display());
    Ok(())
}

fn smoke_artifact(
    _root: &Path,
    app: &liora_packager::AppMetadata,
    platform: Platform,
    format: PackageFormat,
    path: &Path,
) -> Result<(), String> {
    match format {
        PackageFormat::TarGz => smoke_portable_tar_gz(app, platform, path),
        PackageFormat::Deb => require_magic(path, b"!<arch>\n", "deb ar archive"),
        PackageFormat::Rpm => require_magic(path, &[0xed, 0xab, 0xee, 0xdb], "rpm lead"),
        PackageFormat::Nsis => require_magic(path, b"MZ", "Windows executable"),
        PackageFormat::Msi => require_magic(
            path,
            &[0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1],
            "MSI compound document",
        ),
        PackageFormat::AppImage | PackageFormat::Dmg => {
            let len = fs::metadata(path)
                .map_err(|error| format!("failed to stat {}: {error}", path.display()))?
                .len();
            if len == 0 {
                Err(format!("package artifact is empty: {}", path.display()))
            } else {
                println!(
                    "package smoke OK: app={} format={} path={} bytes={}",
                    app.package,
                    format.as_str(),
                    path.display(),
                    len
                );
                Ok(())
            }
        }
        PackageFormat::App => smoke_app_bundle(app, path),
        PackageFormat::PlatformDefaults => Ok(()),
    }
}

#[cfg(unix)]
fn smoke_app_bundle(app: &liora_packager::AppMetadata, path: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let contents = path.join("Contents");
    let info = contents.join("Info.plist");
    if !fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_dir())
        || !fs::metadata(&info).is_ok_and(|metadata| metadata.is_file() && metadata.len() > 0)
    {
        return Err(format!(
            "invalid macOS app bundle structure: {}",
            path.display()
        ));
    }
    let binary = contents.join("MacOS").join(&app.binary);
    let metadata = fs::symlink_metadata(&binary)
        .map_err(|error| format!("missing bundle executable {}: {error}", binary.display()))?;
    if !metadata.is_file() || metadata.len() == 0 || metadata.permissions().mode() & 0o111 == 0 {
        return Err(format!(
            "bundle executable is not an executable file: {}",
            binary.display()
        ));
    }
    println!(
        "package smoke OK: app={} format=app bundle={}",
        app.package,
        path.display()
    );
    Ok(())
}

#[cfg(not(unix))]
fn smoke_app_bundle(_app: &liora_packager::AppMetadata, path: &Path) -> Result<(), String> {
    Err(format!(
        "macOS app bundle smoke requires Unix filesystem semantics: {}",
        path.display()
    ))
}

fn smoke_portable_tar_gz(
    app: &liora_packager::AppMetadata,
    platform: Platform,
    path: &Path,
) -> Result<(), String> {
    let output = Command::new("tar")
        .arg("-tzf")
        .arg(path)
        .output()
        .map_err(|error| format!("failed to spawn tar for {}: {error}", path.display()))?;
    if !output.status.success() {
        return Err(format!(
            "portable tar.gz listing failed for {}: {}",
            path.display(),
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    let entries = String::from_utf8_lossy(&output.stdout);
    let top = entries
        .lines()
        .find_map(|entry| entry.split('/').next())
        .filter(|entry| !entry.is_empty())
        .ok_or_else(|| format!("portable tar.gz is empty: {}", path.display()))?;

    let required = [
        format!("{top}/bin/{}", app.binary),
        format!("{top}/icons/{}.png", app.icon_stem),
        format!("{top}/icons/{}.svg", app.icon_stem),
        format!("{top}/{}", app.binary),
        format!("{top}/README.md"),
    ];
    for required_entry in required {
        if !tar_listing_contains(&entries, &required_entry) {
            return Err(format!(
                "portable tar.gz missing required entry `{required_entry}` in {}",
                path.display()
            ));
        }
    }

    if platform == Platform::Linux {
        for required_entry in [
            format!("{top}/share/applications/{}.desktop", app.binary),
            format!("{top}/share/metainfo/{}.metainfo.xml", app.binary),
            format!("{top}/share/icons/hicolor/16x16/apps/{}.png", app.binary),
            format!("{top}/share/icons/hicolor/512x512/apps/{}.png", app.binary),
            format!("{top}/install-desktop.sh"),
            format!("{top}/uninstall-desktop.sh"),
        ] {
            if !tar_listing_contains(&entries, &required_entry) {
                return Err(format!(
                    "portable tar.gz missing Linux metadata entry `{required_entry}` in {}",
                    path.display()
                ));
            }
        }
    }

    println!(
        "package smoke OK: app={} format=tar.gz path={}",
        app.package,
        path.display()
    );
    Ok(())
}

fn tar_listing_contains(entries: &str, required_entry: &str) -> bool {
    entries.lines().any(|entry| entry == required_entry)
}

fn require_magic(path: &Path, magic: &[u8], label: &str) -> Result<(), String> {
    let bytes =
        fs::read(path).map_err(|error| format!("failed to read {}: {error}", path.display()))?;
    if bytes.starts_with(magic) {
        println!(
            "package smoke OK: {} path={} bytes={}",
            label,
            path.display(),
            bytes.len()
        );
        Ok(())
    } else {
        Err(format!(
            "package artifact has unexpected header for {label}: {}",
            path.display()
        ))
    }
}

fn build(apps: Vec<PackageApp>, font_variant: FontVariant) -> Result<(), String> {
    for app in apps {
        let mut args = vec!["build", "--release", "-p", app.package()];
        if font_variant == FontVariant::WithFonts {
            args.extend(["--features", "embedded-fonts"]);
        }
        let status = Command::new("cargo")
            .args(args)
            .status()
            .map_err(|error| format!("failed to spawn cargo build: {error}"))?;
        if !status.success() {
            return Err(format!("cargo build failed for {}", app.package()));
        }
    }
    Ok(())
}

fn package_formats(command: PackageCommand) -> Result<(), String> {
    validate()?;
    let root = workspace_root()?;
    let platform = Platform::current();
    let formats: Vec<_> = if command.format == PackageFormat::PlatformDefaults {
        PackageFormat::defaults_for(platform).to_vec()
    } else {
        vec![command.format]
    };
    let cargo_formats = cargo_packager_formats(&formats);
    // Check the invoked tool before building or replacing any previous package output.
    let cargo_packager_version = if !command.dry_run && !cargo_formats.is_empty() {
        Some(cargo_packager_version()?)
    } else {
        None
    };
    let rpm_signing_key = if platform == Platform::Linux && formats.contains(&PackageFormat::Rpm) {
        rpm_signing_key(!command.dry_run)?
    } else {
        None
    };
    let variants = if command.all_font_variants {
        &[FontVariant::WithoutFonts, FontVariant::WithFonts][..]
    } else {
        std::slice::from_ref(&command.font_variant)
    };
    let mut replaced_dirs = Vec::new();
    for &variant in variants {
        for app in &command.apps {
            replaced_dirs.push(package_out_dir_for(
                &root,
                &app.metadata(),
                platform,
                variant,
            ));
        }
    }
    package_variant_summaries(
        &root,
        variants,
        command.dry_run,
        &replaced_dirs,
        |variant, manifest, versions| {
            // Both variants use target/release; package each build before replacing it.
            if !command.skip_build {
                build(command.apps.clone(), variant)?;
            }
            package_one_variant(
                &root,
                &command,
                platform,
                &formats,
                rpm_signing_key.as_deref(),
                variant,
                manifest,
                versions,
                cargo_packager_version.as_deref(),
            )
        },
    )
}

fn package_variant_summaries(
    root: &Path,
    variants: &[FontVariant],
    dry_run: bool,
    replaced_dirs: &[PathBuf],
    mut package_variant: impl FnMut(
        FontVariant,
        &mut PackageManifest,
        &mut BTreeMap<PathBuf, String>,
    ) -> Result<(), String>,
) -> Result<(), String> {
    let mut manifest = PackageManifest::default();
    let mut versions = BTreeMap::new();
    if !dry_run {
        validate_package_output_ancestors(root, &root.join("target/packages"))?;
        // Validate and retain sibling provenance before invalidating the on-disk generation.
        package_manifest::merge_existing(root, &mut manifest, replaced_dirs, &mut versions)?;
        invalidate_package_summaries(root)?;
    }
    let result = (|| {
        for &variant in variants {
            let before = manifest.artifacts.len();
            package_variant(variant, &mut manifest, &mut versions)?;
            if !dry_run && variants.len() > 1 && manifest.artifacts.len() == before {
                return Err(format!(
                    "no package artifacts found for {}",
                    variant.as_str()
                ));
            }
        }
        if !dry_run {
            write_manifest_outputs(root, manifest, replaced_dirs, versions)?;
        }
        Ok(())
    })();
    if let Err(error) = result {
        if !dry_run {
            invalidate_package_summaries(root)
                .map_err(|cleanup| format!("{error}; summary invalidation failed: {cleanup}"))?;
        }
        return Err(error);
    }
    Ok(())
}

fn validate_package_output_ancestors(root: &Path, out_dir: &Path) -> Result<(), String> {
    let relative = out_dir.strip_prefix(root).map_err(|_| {
        format!(
            "package output {} is outside {}",
            out_dir.display(),
            root.display()
        )
    })?;
    let mut directory = PathBuf::with_capacity(out_dir.as_os_str().len());
    directory.push(root);
    for component in relative.components() {
        let std::path::Component::Normal(name) = component else {
            return Err(format!(
                "invalid package output path: {}",
                out_dir.display()
            ));
        };
        directory.push(name);
        match fs::symlink_metadata(&directory) {
            Ok(metadata) if metadata.file_type().is_dir() => {}
            Ok(_) => {
                return Err(format!(
                    "not a real package output directory: {}",
                    directory.display()
                ));
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(format!(
                    "failed to inspect {}: {error}",
                    directory.display()
                ));
            }
        }
    }
    Ok(())
}

fn invalidate_package_summaries(root: &Path) -> Result<(), String> {
    validate_package_output_ancestors(root, &root.join("target/packages"))?;
    for name in ["package-manifest.json", "checksums.txt", "release-notes.md"] {
        let path = root.join("target/packages").join(name);
        match fs::remove_file(&path) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("failed to invalidate {}: {error}", path.display())),
        }
    }
    Ok(())
}

fn package_one_variant(
    root: &Path,
    command: &PackageCommand,
    platform: Platform,
    formats: &[PackageFormat],
    rpm_signing_key: Option<&Path>,
    font_variant: FontVariant,
    manifest: &mut PackageManifest,
    cargo_packager_versions: &mut BTreeMap<PathBuf, String>,
    cargo_packager_version: Option<&str>,
) -> Result<(), String> {
    let cargo_formats = cargo_packager_formats(formats);
    for &app in &command.apps {
        let metadata = app.metadata();
        let supplemental = supplemental_formats(formats);
        let out_dir = package_out_dir_for(root, &metadata, platform, font_variant);
        prepare_package_output(root, &out_dir, command.dry_run)?;
        let binaries_dir = release_binaries_dir(root);
        let target_triple = target_triple();
        let git_sha = git_short_sha(root);
        let mut signed_rpm_path = None;

        if !cargo_formats.is_empty() {
            let config_path = generated_config_path_for(root, &metadata, font_variant);
            let config_text = render_cargo_packager_config_for(
                root,
                &metadata,
                &cargo_formats,
                &out_dir,
                &binaries_dir,
                font_variant,
            );
            if let Some(parent) = config_path.parent() {
                fs::create_dir_all(parent)
                    .map_err(|error| format!("failed to create {}: {error}", parent.display()))?;
            }
            fs::write(&config_path, config_text)
                .map_err(|error| format!("failed to write {}: {error}", config_path.display()))?;

            let args = cargo_packager_args(&config_path, &out_dir, &binaries_dir, &cargo_formats);
            println!(
                "cargo-packager config: app={} path={}",
                metadata.package,
                config_path.display()
            );
            if command.dry_run {
                println!("dry-run: cargo {}", args.join(" "));
            } else {
                run_cargo_packager(&args)?;
            }
        }

        for format in supplemental {
            if format == PackageFormat::TarGz {
                let archive_path = portable_tar_gz_path(
                    &out_dir,
                    &metadata.package,
                    &app_version(),
                    platform,
                    &target_triple,
                    font_variant,
                );
                println!(
                    "portable tar.gz package: app={} path={}",
                    metadata.package,
                    archive_path.display()
                );
                if command.dry_run {
                    println!(
                        "dry-run: stage release binary, icons, metadata, README and launcher; tar -czf {} -C <staging-parent> <staging-dir>",
                        archive_path.display()
                    );
                } else {
                    build_portable_tar_gz(
                        root,
                        &metadata,
                        platform,
                        &target_triple,
                        git_sha.as_deref(),
                        &out_dir,
                        &archive_path,
                        font_variant,
                    )?;
                }
            } else if format == PackageFormat::Rpm && platform == Platform::Linux {
                let config_path = generated_rpm_config_path_for(root, &metadata, font_variant);
                if let Some(parent) = config_path.parent() {
                    fs::create_dir_all(parent).map_err(|error| {
                        format!("failed to create {}: {error}", parent.display())
                    })?;
                }
                fs::write(
                    &config_path,
                    render_generate_rpm_config_for(root, &metadata, font_variant),
                )
                .map_err(|error| format!("failed to write {}: {error}", config_path.display()))?;
                let rpm_path = expected_artifact_path(
                    &out_dir,
                    &metadata,
                    platform,
                    PackageFormat::Rpm,
                    font_variant,
                );
                let args = generate_rpm_args(root, app, &config_path, &rpm_path, rpm_signing_key);
                println!(
                    "generate-rpm config: app={} path={}",
                    metadata.package,
                    config_path.display()
                );
                if command.dry_run {
                    println!("dry-run: cargo {}", args.join(" "));
                } else {
                    fs::create_dir_all(&out_dir).map_err(|error| {
                        format!("failed to create {}: {error}", out_dir.display())
                    })?;
                    run_generate_rpm(&args)?;
                    if rpm_signing_key.is_some() {
                        signed_rpm_path = Some(rpm_path);
                    }
                }
            } else {
                println!(
                    "supplemental package pending: app={} platform={} format={} output={}",
                    metadata.package,
                    platform.as_str(),
                    format.as_str(),
                    out_dir.display()
                );
            }
        }

        if !command.dry_run {
            let mut artifacts = collect_package_artifacts(
                &metadata.package,
                &app_version(),
                platform,
                &target_triple,
                git_sha.as_deref(),
                &out_dir,
                formats,
            )
            .map_err(|error| {
                format!(
                    "failed to collect package artifacts from {}: {error}",
                    out_dir.display()
                )
            })?;
            require_format_coverage(&artifacts, formats)
                .map_err(|error| format!("{error}: app={}", metadata.package))?;
            println!(
                "discovered {} package artifact(s): app={} output={}",
                artifacts.len(),
                metadata.package,
                out_dir.display()
            );
            for artifact in &mut artifacts {
                artifact.signed = signed_rpm_path.as_deref() == Some(artifact.path.as_path());
            }
            if let Some(version) = cargo_packager_version {
                package_manifest::record_cargo_packager_version(
                    cargo_packager_versions,
                    &artifacts,
                    version,
                );
            }
            manifest.extend(artifacts);
        }
    }

    Ok(())
}

fn prepare_package_output(root: &Path, out_dir: &Path, dry_run: bool) -> Result<(), String> {
    if dry_run {
        return Ok(());
    }
    validate_package_output_ancestors(root, out_dir)?;
    if out_dir.exists() {
        fs::remove_dir_all(out_dir)
            .map_err(|error| format!("failed to reset {}: {error}", out_dir.display()))?;
    }
    fs::create_dir_all(out_dir)
        .map_err(|error| format!("failed to create {}: {error}", out_dir.display()))
}

fn portable_tar_gz_path(
    out_dir: &Path,
    package: &str,
    version: &str,
    platform: Platform,
    target_triple: &str,
    font_variant: FontVariant,
) -> PathBuf {
    out_dir.join(format!(
        "{package}-{version}-{}-{target_triple}-{}.tar.gz",
        platform.as_str(),
        font_variant.as_str()
    ))
}

fn build_portable_tar_gz(
    root: &Path,
    app: &liora_packager::AppMetadata,
    platform: Platform,
    target_triple: &str,
    git_sha: Option<&str>,
    out_dir: &Path,
    archive_path: &Path,
    font_variant: FontVariant,
) -> Result<(), String> {
    let binary_path = root.join("target/release").join(&app.binary);
    if !binary_path.is_file() {
        return Err(format!(
            "release binary not found for portable tar.gz: {}; run `cargo run -p xtask -- package build --app {}` first or omit --skip-build",
            binary_path.display(),
            app.key()
        ));
    }

    fs::create_dir_all(out_dir)
        .map_err(|error| format!("failed to create {}: {error}", out_dir.display()))?;

    let stage_name = format!(
        "{}-{}-{}-{target_triple}-{}",
        app.package,
        app_version(),
        platform.as_str(),
        font_variant.as_str()
    );
    let stage_root = out_dir.join("portable-staging").join(&stage_name);
    if stage_root.exists() {
        fs::remove_dir_all(&stage_root)
            .map_err(|error| format!("failed to reset {}: {error}", stage_root.display()))?;
    }

    fs::create_dir_all(stage_root.join("bin"))
        .map_err(|error| format!("failed to create staging bin directory: {error}"))?;
    fs::create_dir_all(stage_root.join("icons"))
        .map_err(|error| format!("failed to create staging icons directory: {error}"))?;
    fs::create_dir_all(stage_root.join("share/icons/hicolor"))
        .map_err(|error| format!("failed to create staging hicolor directory: {error}"))?;
    fs::create_dir_all(stage_root.join("share/applications"))
        .map_err(|error| format!("failed to create staging desktop directory: {error}"))?;
    fs::create_dir_all(stage_root.join("share/metainfo"))
        .map_err(|error| format!("failed to create staging metainfo directory: {error}"))?;

    copy_file(&binary_path, &stage_root.join("bin").join(&app.binary))?;
    copy_file(
        &root
            .join("packaging/icons")
            .join(format!("{}.png", app.icon_stem)),
        &stage_root
            .join("icons")
            .join(format!("{}.png", app.icon_stem)),
    )?;
    copy_file(
        &root
            .join("packaging/icons")
            .join(format!("{}.svg", app.icon_stem)),
        &stage_root
            .join("icons")
            .join(format!("{}.svg", app.icon_stem)),
    )?;
    for size in [16, 24, 32, 48, 64, 128, 256, 512] {
        copy_file(
            &app.hicolor_png_path(root, size),
            &stage_root
                .join("share/icons/hicolor")
                .join(format!("{size}x{size}"))
                .join("apps")
                .join(format!("{}.png", app.binary)),
        )?;
    }

    copy_dir_if_exists(
        &app.generated_icon_assets_path(root),
        &stage_root.join("assets/liora-icons"),
    )?;

    if font_variant.includes_fonts() {
        copy_dir_if_exists(
            &app.app_assets_fonts_path(root),
            &stage_root.join("assets/fonts"),
        )?;
    }

    if platform == Platform::Linux {
        copy_file(
            &app.linux_desktop_path(root),
            &stage_root
                .join("share/applications")
                .join(format!("{}.desktop", app.binary)),
        )?;
        copy_file(
            &app.linux_metainfo_path(root),
            &stage_root
                .join("share/metainfo")
                .join(format!("{}.metainfo.xml", app.binary)),
        )?;
        write_portable_linux_desktop_scripts(&stage_root, app)?;
    }

    write_portable_launcher(&stage_root.join(app.binary.as_str()), &app.binary)?;
    write_portable_readme(
        &stage_root.join("README.md"),
        app,
        platform,
        target_triple,
        git_sha,
    )?;

    if archive_path.exists() {
        fs::remove_file(archive_path)
            .map_err(|error| format!("failed to replace {}: {error}", archive_path.display()))?;
    }
    let parent = stage_root
        .parent()
        .ok_or_else(|| format!("staging path has no parent: {}", stage_root.display()))?;
    let status = Command::new("tar")
        .arg("-czf")
        .arg(archive_path)
        .arg("-C")
        .arg(parent)
        .arg(&stage_name)
        .status()
        .map_err(|error| format!("failed to spawn tar: {error}"))?;
    if !status.success() {
        return Err("portable tar.gz backend failed; ensure system `tar` is available".into());
    }
    println!("portable tar.gz written: {}", archive_path.display());
    Ok(())
}

fn copy_dir_if_exists(source: &Path, dest: &Path) -> Result<(), String> {
    if !source.exists() {
        return Ok(());
    }

    for entry in fs::read_dir(source)
        .map_err(|error| format!("failed to read {}: {error}", source.display()))?
    {
        let entry = entry.map_err(|error| {
            format!(
                "failed to read directory entry in {}: {error}",
                source.display()
            )
        })?;
        let source_path = entry.path();
        let dest_path = dest.join(entry.file_name());
        let file_type = entry
            .file_type()
            .map_err(|error| format!("failed to inspect {}: {error}", source_path.display()))?;
        if file_type.is_dir() {
            copy_dir_if_exists(&source_path, &dest_path)?;
        } else if file_type.is_file() {
            copy_file(&source_path, &dest_path)?;
        }
    }
    Ok(())
}

fn copy_file(source: &Path, dest: &Path) -> Result<(), String> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("failed to create {}: {error}", parent.display()))?;
    }
    fs::copy(source, dest).map_err(|error| {
        format!(
            "failed to copy {} to {}: {error}",
            source.display(),
            dest.display()
        )
    })?;
    Ok(())
}

fn write_portable_linux_desktop_scripts(
    stage_root: &Path,
    app: &liora_packager::AppMetadata,
) -> Result<(), String> {
    let install_script = format!(
        r#"#!/usr/bin/env sh
set -eu
DIR="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
DATA_HOME="${{XDG_DATA_HOME:-$HOME/.local/share}}"
mkdir -p "$DATA_HOME/applications" "$DATA_HOME/icons/hicolor"
launcher="$DIR/{binary}"
desktop_newline="$(printf '\n_')"
desktop_newline="${{desktop_newline%_}}"
desktop_tab="$(printf '\t')"
desktop_cr="$(printf '\r')"
desktop_string_value() {{
  value=$1
  while [ -n "$value" ]; do
    character=${{value%"${{value#?}}"}}
    value=${{value#?}}
    case "$character" in
      '\') printf '%s' '\\' ;;
      "$desktop_newline") printf '%s' '\n' ;;
      "$desktop_tab") printf '%s' '\t' ;;
      "$desktop_cr") printf '%s' '\r' ;;
      *) printf '%s' "$character" ;;
    esac
  done
}}
desktop_exec_value() {{
  value=$1
  printf '"'
  while [ -n "$value" ]; do
    character=${{value%"${{value#?}}"}}
    value=${{value#?}}
    case "$character" in
      '\') printf '%s' '\\\\' ;;
      '"'|'$'|'`') printf '%s%s' '\\' "$character" ;;
      '%') printf '%s' '%%' ;;
      "$desktop_newline") printf '%s' '\n' ;;
      "$desktop_tab") printf '%s' '\t' ;;
      "$desktop_cr") printf '%s' '\r' ;;
      *) printf '%s' "$character" ;;
    esac
  done
  printf '"'
}}
exec_value="$(desktop_exec_value "$launcher")"
# Desktop Entry forbids '=' in the executable itself, but not in its arguments.
case "$launcher" in
  *=*) exec_value="/bin/sh -c $(desktop_exec_value 'exec "$1"') sh $exec_value" ;;
esac
try_exec_value="$(desktop_string_value "$launcher")"
in_desktop_entry=0
while IFS= read -r line || [ -n "$line" ]; do
  case "$line" in
    '[Desktop Entry]')
      in_desktop_entry=1
      printf '%s\n' "$line"
      ;;
    '['*']')
      in_desktop_entry=0
      printf '%s\n' "$line"
      ;;
    Exec=*)
      if [ "$in_desktop_entry" -eq 1 ]; then
        printf 'Exec=%s\n' "$exec_value"
      else
        printf '%s\n' "$line"
      fi
      ;;
    TryExec=*)
      if [ "$in_desktop_entry" -eq 1 ]; then
        printf 'TryExec=%s\n' "$try_exec_value"
      else
        printf '%s\n' "$line"
      fi
      ;;
    *) printf '%s\n' "$line" ;;
  esac
done < "$DIR/share/applications/{binary}.desktop" > "$DATA_HOME/applications/{binary}.desktop"
for size in 16 24 32 48 64 128 256 512; do
  mkdir -p "$DATA_HOME/icons/hicolor/${{size}}x${{size}}/apps"
  cp "$DIR/share/icons/hicolor/${{size}}x${{size}}/apps/{binary}.png" "$DATA_HOME/icons/hicolor/${{size}}x${{size}}/apps/{binary}.png"
done
mkdir -p "$DATA_HOME/icons/hicolor/scalable/apps"
cp "$DIR/icons/{icon_stem}.svg" "$DATA_HOME/icons/hicolor/scalable/apps/{binary}.svg"
if command -v update-desktop-database >/dev/null 2>&1; then update-desktop-database "$DATA_HOME/applications" >/dev/null 2>&1 || true; fi
if command -v kbuildsycoca6 >/dev/null 2>&1; then kbuildsycoca6 --noincremental >/dev/null 2>&1 || true; fi
if command -v kbuildsycoca5 >/dev/null 2>&1; then kbuildsycoca5 --noincremental >/dev/null 2>&1 || true; fi
echo "Installed {name} desktop integration into $DATA_HOME"
"#,
        binary = app.binary,
        icon_stem = app.icon_stem,
        name = app.name
    );
    let uninstall_script = format!(
        r#"#!/usr/bin/env sh
set -eu
DATA_HOME="${{XDG_DATA_HOME:-$HOME/.local/share}}"
rm -f "$DATA_HOME/applications/{binary}.desktop"
for size in 16 24 32 48 64 128 256 512; do
  rm -f "$DATA_HOME/icons/hicolor/${{size}}x${{size}}/apps/{binary}.png"
done
rm -f "$DATA_HOME/icons/hicolor/scalable/apps/{binary}.svg"
if command -v update-desktop-database >/dev/null 2>&1; then update-desktop-database "$DATA_HOME/applications" >/dev/null 2>&1 || true; fi
if command -v kbuildsycoca6 >/dev/null 2>&1; then kbuildsycoca6 --noincremental >/dev/null 2>&1 || true; fi
if command -v kbuildsycoca5 >/dev/null 2>&1; then kbuildsycoca5 --noincremental >/dev/null 2>&1 || true; fi
echo "Removed {name} desktop integration from $DATA_HOME"
"#,
        binary = app.binary,
        name = app.name
    );
    write_executable_script(&stage_root.join("install-desktop.sh"), &install_script)?;
    write_executable_script(&stage_root.join("uninstall-desktop.sh"), &uninstall_script)
}

fn write_executable_script(path: &Path, script: &str) -> Result<(), String> {
    fs::write(path, script)
        .map_err(|error| format!("failed to write {}: {error}", path.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = fs::metadata(path)
            .map_err(|error| format!("failed to stat {}: {error}", path.display()))?
            .permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(path, permissions)
            .map_err(|error| format!("failed to chmod {}: {error}", path.display()))?;
    }
    Ok(())
}

fn write_portable_launcher(path: &Path, binary: &str) -> Result<(), String> {
    let script = format!(
        "#!/usr/bin/env sh\nset -eu\nDIR=\"$(CDPATH= cd -- \"$(dirname -- \"$0\")\" && pwd)\"\nexec \"$DIR/bin/{binary}\" \"$@\"\n"
    );
    fs::write(path, script)
        .map_err(|error| format!("failed to write {}: {error}", path.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = fs::metadata(path)
            .map_err(|error| format!("failed to stat {}: {error}", path.display()))?
            .permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(path, permissions)
            .map_err(|error| format!("failed to chmod {}: {error}", path.display()))?;
    }
    Ok(())
}

fn write_portable_readme(
    path: &Path,
    app: &liora_packager::AppMetadata,
    platform: Platform,
    target_triple: &str,
    git_sha: Option<&str>,
) -> Result<(), String> {
    let git_line = git_sha
        .map(|sha| format!("- Git SHA: `{sha}`\n"))
        .unwrap_or_default();
    let text = format!(
        "# {name} portable archive\n\nThis archive contains a pure Rust + GPUI native Liora application. It does not bundle or require Tauri, WebView, HTML/CSS, or browser runtime architecture.\n\n## Metadata\n\n- Package: `{package}`\n- Version: `{version}`\n- Platform: `{platform}`\n- Target triple: `{target_triple}`\n{git_line}\n## Run\n\n```bash\n./{binary}\n# or\n./bin/{binary}\n```\n\nLinux desktop metadata is included under `share/` when the archive is built on Linux. Run `./install-desktop.sh` from the extracted archive to register the app in your desktop application menu, and `./uninstall-desktop.sh` to remove that registration.\n",
        name = app.name,
        package = app.package,
        version = app_version(),
        platform = platform.as_str(),
        binary = app.binary,
    );
    fs::write(path, text).map_err(|error| format!("failed to write {}: {error}", path.display()))
}

fn target_triple() -> String {
    env::var("CARGO_BUILD_TARGET")
        .or_else(|_| env::var("TARGET"))
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| {
            rustc_host_triple()
                .unwrap_or_else(|| format!("{}-{}", env::consts::ARCH, env::consts::OS))
        })
}

fn rustc_host_triple() -> Option<String> {
    let output = Command::new("rustc").arg("-vV").output().ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .find_map(|line| line.strip_prefix("host: ").map(str::to_string))
}

fn git_short_sha(root: &Path) -> Option<String> {
    let output = Command::new("git")
        .args(["rev-parse", "--short=12", "HEAD"])
        .current_dir(root)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let sha = String::from_utf8_lossy(&output.stdout).trim().to_string();
    (!sha.is_empty()).then_some(sha)
}

fn write_manifest_outputs(
    root: &std::path::Path,
    mut manifest: PackageManifest,
    replaced_dirs: &[PathBuf],
    mut cargo_packager_versions: BTreeMap<PathBuf, String>,
) -> Result<(), String> {
    package_manifest::merge_existing(
        root,
        &mut manifest,
        replaced_dirs,
        &mut cargo_packager_versions,
    )?;
    let package_dir = root.join("target/packages");
    fs::create_dir_all(&package_dir)
        .map_err(|error| format!("failed to create {}: {error}", package_dir.display()))?;
    let manifest_path = package_dir.join("package-manifest.json");
    fs::write(
        &manifest_path,
        package_manifest::to_json_pretty(&manifest, &cargo_packager_versions)?,
    )
    .map_err(|error| format!("failed to write {}: {error}", manifest_path.display()))?;
    let checksum_path = package_dir.join("checksums.txt");
    fs::write(&checksum_path, manifest.checksums_txt())
        .map_err(|error| format!("failed to write {}: {error}", checksum_path.display()))?;
    let release_notes_path = package_dir.join("release-notes.md");
    fs::write(&release_notes_path, manifest.release_notes_markdown())
        .map_err(|error| format!("failed to write {}: {error}", release_notes_path.display()))?;
    if manifest.is_empty() {
        println!(
            "package manifest written with no artifacts yet: {}",
            manifest_path.display()
        );
    } else {
        println!(
            "package manifest written: {} ({} artifact(s))",
            manifest_path.display(),
            manifest.artifacts.len()
        );
        println!("checksums written: {}", checksum_path.display());
        println!("release notes written: {}", release_notes_path.display());
    }
    Ok(())
}

fn app_version() -> String {
    env::var("LIORA_PACKAGE_VERSION").unwrap_or_else(|_| env!("CARGO_PKG_VERSION").to_string())
}

fn cargo_packager_args(
    config_path: &std::path::Path,
    out_dir: &std::path::Path,
    binaries_dir: &std::path::Path,
    formats: &[PackageFormat],
) -> Vec<String> {
    let format_arg = formats
        .iter()
        .filter_map(|format| format.cargo_packager_format())
        .collect::<Vec<_>>()
        .join(",");
    vec![
        "packager".into(),
        "--config".into(),
        config_path.display().to_string(),
        "--out-dir".into(),
        out_dir.display().to_string(),
        "--binaries-dir".into(),
        binaries_dir.display().to_string(),
        "--formats".into(),
        format_arg,
    ]
}

fn rpm_signing_required(
    github_ref: Option<&str>,
    package_channel: Option<&str>,
    require_signing: bool,
) -> bool {
    require_signing
        || github_ref.is_some_and(|value| value.starts_with("refs/tags/v"))
        || package_channel == Some("release")
}

fn rpm_signing_key(enforce_requirement: bool) -> Result<Option<PathBuf>, String> {
    let key = env::var_os("LIORA_RPM_SIGNING_KEY");
    let github_ref = env::var("GITHUB_REF").ok();
    let package_channel = env::var("LIORA_PACKAGE_CHANNEL").ok();
    let required = enforce_requirement
        && rpm_signing_required(
            github_ref.as_deref(),
            package_channel.as_deref(),
            env_truthy("LIORA_REQUIRE_SIGNING"),
        );
    match key {
        Some(key) => {
            let path = PathBuf::from(key);
            if !path.is_file() {
                return Err(format!("LIORA_RPM_SIGNING_KEY is not a file: {}", path.display()));
            }
            Ok(Some(path))
        }
        None if required => Err(
            "RPM releases require LIORA_RPM_SIGNING_KEY pointing to an ASCII-armored OpenPGP private key; unsigned RPM releases are not allowed".into(),
        ),
        None => Ok(None),
    }
}

fn generate_rpm_args(
    root: &std::path::Path,
    app: PackageApp,
    config_path: &std::path::Path,
    output_path: &std::path::Path,
    signing_key: Option<&Path>,
) -> Vec<String> {
    let package_dir = root.join("apps").join(app.package());
    let mut args = vec![
        "generate-rpm".into(),
        "--package".into(),
        package_dir.display().to_string(),
        "--output".into(),
        output_path.display().to_string(),
        "--metadata-overwrite".into(),
        format!("{}#package.metadata.generate-rpm", config_path.display()),
        "--auto-req".into(),
        "builtin".into(),
    ];
    if let Some(key) = signing_key {
        args.extend(["--signing-key".into(), key.display().to_string()]);
    }
    args
}

fn run_generate_rpm(args: &[String]) -> Result<(), String> {
    let status = Command::new("cargo")
        .args(args)
        .status()
        .map_err(|error| format!("failed to spawn cargo generate-rpm: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(
            "cargo generate-rpm failed; install backend with `cargo install cargo-generate-rpm --locked` and ensure rpm build prerequisites are available"
                .into(),
        )
    }
}

fn parse_cargo_packager_version(output: &str) -> Result<&str, String> {
    match output.trim().strip_prefix("cargo-packager ") {
        Some(version) if version == CARGO_PACKAGER_VERSION => Ok(version),
        _ => Err(format!(
            "expected cargo-packager {CARGO_PACKAGER_VERSION}, got {:?}; install backend with `cargo install cargo-packager --version ={CARGO_PACKAGER_VERSION} --locked`",
            output.trim()
        )),
    }
}

fn cargo_packager_version() -> Result<String, String> {
    let output = Command::new("cargo")
        .args(["packager", "--version"])
        .output()
        .map_err(|error| format!("failed to query cargo packager version: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "cargo packager --version failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let text = String::from_utf8(output.stdout)
        .map_err(|error| format!("invalid cargo packager version output: {error}"))?;
    parse_cargo_packager_version(&text).map(str::to_string)
}

fn run_cargo_packager(args: &[String]) -> Result<(), String> {
    let status = Command::new("cargo")
        .args(args)
        .status()
        .map_err(|error| format!("failed to spawn cargo packager: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "cargo packager failed; install backend with `cargo install cargo-packager --version ={CARGO_PACKAGER_VERSION} --locked` and ensure platform tools are available"
        ))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum PackageApp {
    Gallery,
    Docs,
}

impl PackageApp {
    fn key(self) -> &'static str {
        match self {
            Self::Gallery => "gallery",
            Self::Docs => "docs",
        }
    }

    fn package(self) -> &'static str {
        match self {
            Self::Gallery => "liora-gallery",
            Self::Docs => "liora-docs",
        }
    }

    fn metadata(self) -> AppMetadata {
        match self {
            Self::Gallery => AppMetadata::new(
                self.key(),
                "dev.liora.Gallery",
                "Liora Gallery",
                self.package(),
                self.package(),
                "DeveloperTool",
                "Native GPUI component gallery for Liora.",
                "liora-gallery",
            )
            .with_license("LicenseRef-Liora")
            .with_homepage("https://github.com/yhyzgn/liora")
            .with_authors(["Liora Contributors"])
            .with_publisher("Liora")
            .with_copyright("Copyright © Liora Contributors"),
            Self::Docs => AppMetadata::new(
                self.key(),
                "dev.liora.Docs",
                "Liora Docs",
                self.package(),
                self.package(),
                "DeveloperTool",
                "Native GPUI documentation app for Liora.",
                "liora-docs",
            )
            .with_license("LicenseRef-Liora")
            .with_homepage("https://github.com/yhyzgn/liora")
            .with_authors(["Liora Contributors"])
            .with_publisher("Liora")
            .with_copyright("Copyright © Liora Contributors"),
        }
    }
}

impl std::str::FromStr for PackageApp {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "gallery" | "liora-gallery" => Ok(Self::Gallery),
            "docs" | "liora-docs" => Ok(Self::Docs),
            other => Err(format!("unknown app '{other}'")),
        }
    }
}

fn package_apps() -> Vec<PackageApp> {
    vec![PackageApp::Gallery, PackageApp::Docs]
}

fn package_apps_metadata() -> Vec<AppMetadata> {
    package_apps()
        .into_iter()
        .map(PackageApp::metadata)
        .collect()
}

#[derive(Debug)]
struct PackageCommand {
    action: PackageAction,
    apps: Vec<PackageApp>,
    format: PackageFormat,
    dry_run: bool,
    skip_build: bool,
    execute_install: bool,
    font_variant: FontVariant,
    all_font_variants: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PackageAction {
    Validate,
    ReleaseReadiness,
    Build,
    Smoke,
    InstallSmoke,
    Package,
    Ci,
}

impl PackageCommand {
    fn parse(args: Vec<String>) -> Result<Self, String> {
        let mut action = PackageAction::Package;
        let mut app: Option<PackageApp> = None;
        let mut all_apps = false;
        let mut format = PackageFormat::PlatformDefaults;
        let mut dry_run = false;
        let mut skip_build = false;
        let mut execute_install = false;
        let mut font_variant = FontVariant::WithoutFonts;
        let mut all_font_variants = false;
        let mut iter = args.into_iter();

        while let Some(arg) = iter.next() {
            match arg.as_str() {
                "validate" => action = PackageAction::Validate,
                "release-readiness" => action = PackageAction::ReleaseReadiness,
                "build" => action = PackageAction::Build,
                "smoke" => action = PackageAction::Smoke,
                "install-smoke" => action = PackageAction::InstallSmoke,
                "ci" => action = PackageAction::Ci,
                "--all-apps" => all_apps = true,
                "--dry-run" => dry_run = true,
                "--skip-build" => skip_build = true,
                "--execute-install" => execute_install = true,
                "--app" => {
                    let value = iter.next().ok_or("--app requires a value")?;
                    app = Some(value.parse()?);
                }
                "--format" => {
                    let value = iter.next().ok_or("--format requires a value")?;
                    format = value.parse()?;
                }
                "--font-variant" => {
                    let value = iter.next().ok_or("--font-variant requires a value")?;
                    all_font_variants = value == "all";
                    font_variant = if all_font_variants {
                        FontVariant::WithoutFonts
                    } else {
                        value.parse()?
                    };
                }
                "--help" | "-h" => {
                    print_help();
                    std::process::exit(0);
                }
                other => return Err(format!("unknown package argument '{other}'")),
            }
        }

        if dry_run && execute_install {
            return Err("--dry-run cannot be combined with --execute-install".into());
        }

        if all_font_variants {
            if !matches!(action, PackageAction::Package | PackageAction::Ci) {
                return Err("--font-variant all is only supported for packaging".into());
            }
            if skip_build && !dry_run {
                return Err(
                    "--font-variant all requires building each variant; remove --skip-build".into(),
                );
            }
        }

        let apps = if all_apps {
            package_apps()
        } else {
            vec![app.unwrap_or(PackageApp::Gallery)]
        };

        Ok(Self {
            action,
            apps,
            format,
            dry_run,
            skip_build,
            execute_install,
            font_variant,
            all_font_variants,
        })
    }
}

fn workspace_root() -> Result<PathBuf, String> {
    env::current_dir().map_err(|error| format!("failed to read current directory: {error}"))
}

fn print_help() {
    println!(
        "Liora xtask\n\n  cargo run -p xtask -- package validate\n  cargo run -p xtask -- package build --app gallery\n  cargo run -p xtask -- package --app docs --format appimage\n  cargo run -p xtask -- package --app docs --format deb --dry-run --skip-build\n  cargo run -p xtask -- package ci --all-apps --format platform-defaults\n  cargo run -p xtask -- package smoke --all-apps --format platform-defaults
  cargo run -p xtask -- package install-smoke --all-apps --format platform-defaults --dry-run\n\nOptions:\n  --app <gallery|docs>\n  --all-apps\n  --format <appimage|deb|rpm|tar.gz|app|dmg|nsis|msi|platform-defaults>\n  --dry-run      generate backend config and print cargo-packager invocation\n  --skip-build   reuse target/release binaries instead of building first
  --font-variant <without-fonts|with-fonts|all>  default: without-fonts; all is packaging-only and requires a build unless dry-run
  --execute-install  execute only safe install-smoke paths (currently portable tar.gz)"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn font_summary_mode_validation() {
        let parse =
            |args: &[&str]| PackageCommand::parse(args.iter().map(ToString::to_string).collect());
        assert_eq!(parse(&[]).unwrap().font_variant, FontVariant::WithoutFonts);
        assert_eq!(
            parse(&["build", "--font-variant", "with-fonts"])
                .unwrap()
                .font_variant,
            FontVariant::WithFonts
        );
        assert!(parse(&["ci", "--font-variant", "all"]).is_ok());
        assert!(parse(&["--font-variant", "all"]).is_ok());
        assert!(parse(&["ci", "--font-variant", "all", "--skip-build"]).is_err());
        assert!(parse(&["build", "--font-variant", "all"]).is_err());
    }

    const TEST_VARIANTS: [FontVariant; 2] = [FontVariant::WithoutFonts, FontVariant::WithFonts];
    const SUMMARIES: [&str; 3] = ["package-manifest.json", "checksums.txt", "release-notes.md"];

    fn rpm_fixture(variant: FontVariant) -> liora_packager::PackageArtifact {
        let signed = variant == FontVariant::WithoutFonts;
        liora_packager::PackageArtifact {
            app: "liora-gallery".into(),
            version: "1.2.3".into(),
            platform: Platform::Linux,
            target_triple: "x86_64-unknown-linux-gnu".into(),
            git_sha: Some("123abc".into()),
            format: PackageFormat::Rpm,
            path: format!(
                "target/packages/liora-gallery/linux/{}/gallery.rpm",
                variant.as_str()
            )
            .into(),
            checksum: liora_packager::Checksum {
                algorithm: "sha256",
                hex: if signed { "a" } else { "b" }.repeat(64),
            },
            signed,
        }
    }

    #[test]
    fn font_summary_invalidates_failed_real_generation_but_preserves_dry_run() {
        let root =
            env::temp_dir().join(format!("liora-font-summary-failure-{}", std::process::id()));
        let out = root.join("target/packages");
        fs::create_dir_all(&out).unwrap();
        for backend_error in [true, false] {
            for name in SUMMARIES {
                fs::write(
                    out.join(name),
                    if name == SUMMARIES[0] {
                        "{\"artifacts\":[]}"
                    } else {
                        "old"
                    },
                )
                .unwrap();
            }
            assert!(
                package_variant_summaries(
                    &root,
                    &TEST_VARIANTS,
                    false,
                    &[],
                    |variant, manifest, _| {
                        if variant == FontVariant::WithoutFonts {
                            manifest.push(rpm_fixture(variant));
                        } else if backend_error {
                            return Err("backend failed".into());
                        }
                        Ok(())
                    }
                )
                .is_err()
            );
            for name in SUMMARIES {
                assert!(!out.join(name).exists());
            }
        }
        for name in SUMMARIES {
            fs::write(
                out.join(name),
                if name == SUMMARIES[0] {
                    "{\"artifacts\":[]}"
                } else {
                    "old"
                },
            )
            .unwrap();
        }
        package_variant_summaries(&root, &TEST_VARIANTS, true, &[], |_, _, _| Ok(())).unwrap();
        for name in SUMMARIES {
            assert_eq!(
                fs::read_to_string(out.join(name)).unwrap(),
                if name == SUMMARIES[0] {
                    "{\"artifacts\":[]}"
                } else {
                    "old"
                }
            );
        }
        fs::remove_dir_all(&root).unwrap();
        package_variant_summaries(&root, &TEST_VARIANTS, true, &[], |_, _, _| Ok(())).unwrap();
        assert!(!out.exists());
    }

    #[test]
    fn font_summary_write_failure_does_not_leave_a_usable_partial_manifest() {
        let root = env::temp_dir().join(format!("liora-font-summary-write-{}", std::process::id()));
        let out = root.join("target/packages");
        fs::create_dir_all(&out).unwrap();
        let result =
            package_variant_summaries(&root, &TEST_VARIANTS, false, &[], |variant, manifest, _| {
                manifest.push(rpm_fixture(variant));
                fs::create_dir_all(out.join(SUMMARIES[1])).unwrap();
                Ok(())
            });
        assert!(result.is_err());
        for name in SUMMARIES {
            assert!(!out.join(name).is_file());
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn font_summary_rejects_symlinked_output_ancestors_before_deletion() {
        let root =
            env::temp_dir().join(format!("liora-font-summary-symlink-{}", std::process::id()));
        let outside = root.join("outside");
        fs::create_dir_all(outside.join("packages")).unwrap();
        for name in SUMMARIES {
            fs::write(outside.join("packages").join(name), "preserved").unwrap();
        }
        for link_target in [true, false] {
            let workspace = root.join(if link_target {
                "target-link"
            } else {
                "packages-link"
            });
            fs::create_dir_all(&workspace).unwrap();
            if link_target {
                std::os::unix::fs::symlink(&outside, workspace.join("target")).unwrap();
            } else {
                fs::create_dir_all(workspace.join("target")).unwrap();
                std::os::unix::fs::symlink(
                    outside.join("packages"),
                    workspace.join("target/packages"),
                )
                .unwrap();
            }
            assert!(
                package_variant_summaries(&workspace, &TEST_VARIANTS, false, &[], |_, _, _| {
                    panic!("must reject containment before generation")
                })
                .is_err()
            );
            for name in SUMMARIES {
                assert_eq!(
                    fs::read_to_string(outside.join("packages").join(name)).unwrap(),
                    "preserved"
                );
            }
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn install_smoke_rejects_dry_run_with_execute_install() {
        for action in ["install-smoke", "ci"] {
            let result = PackageCommand::parse(vec![
                action.into(),
                "--dry-run".into(),
                "--execute-install".into(),
            ]);
            assert!(result.is_err());
        }
    }

    #[test]
    fn package_validate_accepts_canonical_apps() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("xtask crate has workspace root");
        let apps = package_apps_metadata();
        let report = validate_app_packaging_layout(root, apps.iter());
        assert!(
            report.is_ok(),
            "canonical app resources must validate: {:?}",
            report.errors
        );
    }

    #[test]
    fn requested_formats_must_all_be_present() {
        let artifacts = [liora_packager::PackageArtifact {
            app: "sample".into(),
            version: "1".into(),
            platform: Platform::Macos,
            target_triple: "aarch64-apple-darwin".into(),
            git_sha: None,
            format: PackageFormat::Dmg,
            path: "sample.dmg".into(),
            checksum: liora_packager::Checksum {
                algorithm: "sha256",
                hex: "0".repeat(64),
            },
            signed: false,
        }];
        assert!(require_format_coverage(&artifacts, &[PackageFormat::Dmg]).is_ok());
        assert!(
            require_format_coverage(&artifacts, PackageFormat::defaults_for(Platform::Macos))
                .unwrap_err()
                .contains("app")
        );
        assert!(require_format_coverage(&[], &[PackageFormat::App]).is_err());
        let mut complete = artifacts.to_vec();
        complete.push(liora_packager::PackageArtifact {
            format: PackageFormat::App,
            ..artifacts[0].clone()
        });
        assert!(
            require_format_coverage(&complete, PackageFormat::defaults_for(Platform::Macos))
                .is_ok()
        );
    }

    #[cfg(unix)]
    #[test]
    fn app_smoke_checks_bundle_metadata_executable_and_does_not_launch_it() {
        use std::os::unix::fs::PermissionsExt;
        let root = env::temp_dir().join(format!("liora-app-smoke-{}", std::process::id()));
        let app = root.join("Sample.app");
        let binary = app.join("Contents/MacOS/sample");
        fs::create_dir_all(binary.parent().unwrap()).unwrap();
        fs::write(app.join("Contents/Info.plist"), "plist").unwrap();
        fs::write(&binary, b"fixture").unwrap();
        fs::set_permissions(&binary, fs::Permissions::from_mode(0o755)).unwrap();
        let metadata = AppMetadata::new(
            "sample",
            "dev.liora.sample",
            "Sample",
            "sample",
            "sample",
            "Utility",
            "Sample",
            "sample",
        );
        assert!(
            smoke_artifact(&root, &metadata, Platform::Macos, PackageFormat::App, &app).is_ok()
        );
        fs::set_permissions(&binary, fs::Permissions::from_mode(0o644)).unwrap();
        assert!(
            smoke_artifact(&root, &metadata, Platform::Macos, PackageFormat::App, &app).is_err()
        );
        fs::remove_file(&binary).unwrap();
        fs::create_dir(&binary).unwrap();
        assert!(
            smoke_artifact(&root, &metadata, Platform::Macos, PackageFormat::App, &app).is_err()
        );
        fs::remove_dir(&binary).unwrap();
        fs::write(&binary, b"fixture").unwrap();
        fs::set_permissions(&binary, fs::Permissions::from_mode(0o755)).unwrap();
        fs::write(app.join("Contents/Info.plist"), b"").unwrap();
        assert!(
            smoke_artifact(&root, &metadata, Platform::Macos, PackageFormat::App, &app).is_err()
        );
        fs::remove_dir_all(&app).unwrap();
        fs::write(&app, b"not a bundle").unwrap();
        assert!(
            smoke_artifact(&root, &metadata, Platform::Macos, PackageFormat::App, &app).is_err()
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn cargo_packager_installs_are_exactly_pinned_on_every_platform() {
        let workflow = include_str!("../../.github/workflows/package.yml");
        let installs: Vec<_> = workflow
            .lines()
            .filter(|line| line.contains("cargo install cargo-packager"))
            .collect();
        assert_eq!(installs.len(), 3);
        let expected =
            format!("cargo install cargo-packager --version ={CARGO_PACKAGER_VERSION} --locked");
        for install in installs {
            assert!(
                install.ends_with(&expected),
                "unpinned cargo-packager install: {install}"
            );
        }
    }

    #[test]
    fn cargo_packager_version_requires_the_observed_reviewed_release() {
        assert_eq!(
            parse_cargo_packager_version("cargo-packager 0.11.8\n").unwrap(),
            "0.11.8"
        );
        for output in [
            "",
            "0.11.8",
            "cargo-packager 0.11.7",
            "cargo-packager 0.11.80",
            "cargo-packager 0.11.8-extra",
            "cargo-packager 0.11.8\nextra",
        ] {
            let error = parse_cargo_packager_version(output).unwrap_err();
            assert!(error.contains("cargo install cargo-packager --version =0.11.8 --locked"));
        }
    }

    #[test]
    fn summaries_keep_both_font_variants() {
        let root = env::temp_dir().join(format!("liora-font-summaries-{}", std::process::id()));
        let app = PackageApp::Gallery.metadata();
        let mut generated = Vec::new();
        let docs = PackageApp::Docs.metadata();
        let sibling = package_out_dir_for(&root, &docs, Platform::Linux, FontVariant::WithoutFonts);
        fs::create_dir_all(&sibling).unwrap();
        fs::write(sibling.join("docs.deb"), b"retained docs").unwrap();
        let previous = PackageManifest {
            artifacts: collect_package_artifacts(
                &docs.package,
                "0.9.0",
                Platform::Linux,
                "previous-target",
                Some("previous-source"),
                &sibling,
                &[PackageFormat::Deb],
            )
            .unwrap(),
        };
        write_manifest_outputs(&root, previous, &[], BTreeMap::new()).unwrap();
        let replaced: Vec<_> = TEST_VARIANTS
            .iter()
            .map(|&variant| package_out_dir_for(&root, &app, Platform::Linux, variant))
            .collect();
        package_variant_summaries(
            &root,
            &TEST_VARIANTS,
            false,
            &replaced,
            |variant, manifest, versions| {
                let backend_version = if variant == FontVariant::WithoutFonts {
                    "0.11.7"
                } else {
                    "0.11.8"
                };
                let dir = package_out_dir_for(&root, &app, Platform::Linux, variant);
                fs::create_dir_all(&dir).unwrap();
                fs::write(dir.join("gallery.deb"), variant.as_str()).unwrap();
                let artifacts = collect_package_artifacts(
                    &app.package,
                    "1.2.3",
                    Platform::Linux,
                    "x86_64-unknown-linux-gnu",
                    Some("source123"),
                    &dir,
                    &[PackageFormat::Deb],
                )
                .unwrap();
                package_manifest::record_cargo_packager_version(
                    versions,
                    &artifacts,
                    backend_version,
                );
                generated.extend(artifacts.iter().map(|artifact| {
                    (
                        artifact.path.clone(),
                        artifact.checksum.hex.clone(),
                        backend_version,
                    )
                }));
                manifest.extend(artifacts);
                Ok(())
            },
        )
        .unwrap();
        let summary = root.join("target/packages");
        let json = fs::read_to_string(summary.join("package-manifest.json")).unwrap();
        let checksums = fs::read_to_string(summary.join("checksums.txt")).unwrap();
        let notes = fs::read_to_string(summary.join("release-notes.md")).unwrap();
        let records: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(
            records["artifacts"].as_array().unwrap().len(),
            generated.len() + 1
        );
        let retained = records["artifacts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|record| record["app"] == docs.package)
            .unwrap();
        assert_eq!(retained["version"], "0.9.0");
        assert_eq!(retained["targetTriple"], "previous-target");
        assert_eq!(retained["gitSha"], "previous-source");
        for (path, checksum, backend_version) in &generated {
            assert!(
                json.contains(checksum),
                "variant missing from manifest: {}",
                path.display()
            );
            assert!(checksums.contains(&format!("{checksum}  {}\n", path.display())));
            assert!(
                notes.contains(checksum),
                "variant missing from release notes"
            );
            let record = records["artifacts"]
                .as_array()
                .unwrap()
                .iter()
                .find(|record| record["path"].as_str() == path.to_str())
                .unwrap();
            assert_eq!(record["cargoPackagerVersion"], *backend_version);
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn summary_rebuild_retires_selected_scope_and_rejects_changed_siblings() {
        let root = env::temp_dir().join(format!("liora-summary-rebuild-{}", std::process::id()));
        let gallery = PackageApp::Gallery.metadata();
        let docs = PackageApp::Docs.metadata();
        let selected =
            package_out_dir_for(&root, &gallery, Platform::Linux, FontVariant::WithoutFonts);
        let sibling = package_out_dir_for(&root, &gallery, Platform::Linux, FontVariant::WithFonts);
        let other_app =
            package_out_dir_for(&root, &docs, Platform::Linux, FontVariant::WithoutFonts);
        let mut initial = PackageManifest::default();
        for (app, dir, signed) in [
            (&gallery, &selected, false),
            (&gallery, &sibling, true),
            (&docs, &other_app, false),
        ] {
            fs::create_dir_all(dir).unwrap();
            fs::write(dir.join("original.rpm"), dir.to_str().unwrap()).unwrap();
            let mut artifacts = collect_package_artifacts(
                &app.package,
                "1.2.3",
                Platform::Linux,
                "x86_64-unknown-linux-gnu",
                Some("original-source"),
                dir,
                &[PackageFormat::Rpm],
            )
            .unwrap();
            artifacts[0].signed = signed;
            initial.extend(artifacts);
        }
        write_manifest_outputs(&root, initial, &[], BTreeMap::new()).unwrap();
        prepare_package_output(&root, &selected, false).unwrap();
        fs::write(selected.join("replacement.deb"), "replacement package").unwrap();
        let replacement = PackageManifest {
            artifacts: collect_package_artifacts(
                &gallery.package,
                "2.0.0",
                Platform::Linux,
                "x86_64-unknown-linux-gnu",
                Some("replacement-source"),
                &selected,
                &[PackageFormat::Deb],
            )
            .unwrap(),
        };
        write_manifest_outputs(
            &root,
            replacement,
            std::slice::from_ref(&selected),
            BTreeMap::new(),
        )
        .unwrap();
        let summary = root.join("target/packages");
        let manifest_path = summary.join("package-manifest.json");
        let json: serde_json::Value =
            serde_json::from_slice(&fs::read(&manifest_path).unwrap()).unwrap();
        let artifacts = json["artifacts"].as_array().unwrap();
        assert_eq!(artifacts.len(), 3);
        assert!(!artifacts.iter().any(|artifact| artifact["path"] == selected.join("original.rpm").to_str().unwrap()));
        let retained = artifacts
            .iter()
            .find(|artifact| artifact["path"] == sibling.join("original.rpm").to_str().unwrap())
            .unwrap();
        assert_eq!(retained["signed"], true);
        assert_eq!(retained["version"], "1.2.3");
        assert_eq!(retained["gitSha"], "original-source");
        assert!(
            artifacts
                .iter()
                .any(|artifact| artifact["app"] == docs.package)
        );

        prepare_package_output(&root, &selected, false).unwrap();
        write_manifest_outputs(
            &root,
            PackageManifest::default(),
            &[selected],
            BTreeMap::new(),
        )
        .unwrap();
        fs::remove_file(other_app.join("original.rpm")).unwrap();
        write_manifest_outputs(&root, PackageManifest::default(), &[], BTreeMap::new()).unwrap();
        let json: serde_json::Value =
            serde_json::from_slice(&fs::read(&manifest_path).unwrap()).unwrap();
        assert_eq!(json["artifacts"].as_array().unwrap().len(), 1);
        assert_eq!(
            json["artifacts"][0]["path"],
            sibling.join("original.rpm").to_str().unwrap()
        );

        let files = ["package-manifest.json", "checksums.txt", "release-notes.md"];
        let before: Vec<_> = files
            .iter()
            .map(|name| fs::read(summary.join(name)).unwrap())
            .collect();
        fs::write(sibling.join("original.rpm"), "changed package bytes").unwrap();
        let error = write_manifest_outputs(&root, PackageManifest::default(), &[], BTreeMap::new())
            .unwrap_err();
        assert!(error.contains("changed since packaging"), "{error}");
        for (name, bytes) in files.iter().zip(before) {
            assert_eq!(fs::read(summary.join(name)).unwrap(), bytes);
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn package_output_reset_only_clears_selected_app_and_variant() {
        let root =
            env::temp_dir().join(format!("liora-package-output-reset-{}", std::process::id()));
        let app = PackageApp::Gallery.metadata();
        let selected = package_out_dir_for(&root, &app, Platform::Linux, FontVariant::WithoutFonts);
        let sibling_variant =
            package_out_dir_for(&root, &app, Platform::Linux, FontVariant::WithFonts);
        let sibling_app = package_out_dir_for(
            &root,
            &PackageApp::Docs.metadata(),
            Platform::Linux,
            FontVariant::WithoutFonts,
        );
        for dir in [&selected, &sibling_variant, &sibling_app] {
            fs::create_dir_all(dir.join("backend-intermediates")).unwrap();
            fs::write(dir.join("old-package.deb"), b"old package").unwrap();
            fs::write(dir.join("backend-intermediates/stale"), b"stale").unwrap();
        }

        prepare_package_output(&root, &selected, false).unwrap();

        assert!(selected.is_dir());
        assert_eq!(fs::read_dir(&selected).unwrap().count(), 0);
        for dir in [&sibling_variant, &sibling_app] {
            assert_eq!(
                fs::read(dir.join("old-package.deb")).unwrap(),
                b"old package"
            );
            assert!(dir.join("backend-intermediates/stale").is_file());
        }
        let artifact = selected.join("current-package.deb");
        fs::write(&artifact, b"current package").unwrap();
        let artifacts = collect_package_artifacts(
            &app.package,
            "1.2.3",
            Platform::Linux,
            "x86_64-unknown-linux-gnu",
            None,
            &selected,
            &[PackageFormat::Deb],
        )
        .unwrap();
        assert_eq!(artifacts.len(), 1);
        assert_eq!(artifacts[0].path, artifact);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn package_output_dry_run_preserves_existing_and_missing_directories() {
        let root = env::temp_dir().join(format!(
            "liora-package-output-dry-run-{}",
            std::process::id()
        ));
        fs::create_dir_all(&root).unwrap();
        let artifact = root.join("old-package.deb");
        fs::write(&artifact, b"old package").unwrap();

        prepare_package_output(&root, &root, true).unwrap();
        prepare_package_output(&root, &root.join("missing"), true).unwrap();

        assert_eq!(fs::read(artifact).unwrap(), b"old package");
        assert!(!root.join("missing").exists());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn package_output_rejects_non_directory_components_without_mutation() {
        let root =
            env::temp_dir().join(format!("liora-package-output-files-{}", std::process::id()));
        for (index, relative) in [
            "target",
            "target/packages",
            "target/packages/liora-gallery",
            "target/packages/liora-gallery/linux",
            "target/packages/liora-gallery/linux/without-fonts",
        ]
        .iter()
        .enumerate()
        {
            let workspace = root.join(index.to_string());
            let file = workspace.join(relative);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(&file, b"preserve").unwrap();
            let selected = package_out_dir_for(
                &workspace,
                &PackageApp::Gallery.metadata(),
                Platform::Linux,
                FontVariant::WithoutFonts,
            );
            assert!(prepare_package_output(&workspace, &selected, false).is_err());
            assert_eq!(fs::read(file).unwrap(), b"preserve");
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn package_output_rejects_linked_components_before_backend_dispatch() {
        let root =
            env::temp_dir().join(format!("liora-package-output-links-{}", std::process::id()));
        let app = PackageApp::Gallery.metadata();
        let variant = FontVariant::WithoutFonts;
        let command = PackageCommand::parse(vec![
            "--app".into(),
            "gallery".into(),
            "--format".into(),
            "deb".into(),
            "--skip-build".into(),
        ])
        .unwrap();
        for (index, relative) in [
            "target",
            "target/packages",
            "target/packages/liora-gallery",
            "target/packages/liora-gallery/linux",
            "target/packages/liora-gallery/linux/without-fonts",
        ]
        .iter()
        .enumerate()
        {
            let workspace = root.join(format!("workspace-{index}"));
            let outside = root.join(format!("outside-{index}"));
            let linked = workspace.join(relative);
            let selected = package_out_dir_for(&workspace, &app, Platform::Linux, variant);
            let outside_selected = outside.join(selected.strip_prefix(&linked).unwrap());
            fs::create_dir_all(&outside_selected).unwrap();
            fs::write(outside_selected.join("precious-file"), b"external contents").unwrap();
            fs::write(outside.join("other-output"), b"external sibling").unwrap();
            fs::create_dir_all(linked.parent().unwrap()).unwrap();
            std::os::unix::fs::symlink(&outside, &linked).unwrap();

            prepare_package_output(&workspace, &selected, true).unwrap();
            let mut manifest = PackageManifest::default();
            let result = package_one_variant(
                &workspace,
                &command,
                Platform::Linux,
                &[PackageFormat::Deb],
                None,
                variant,
                &mut manifest,
                &mut BTreeMap::new(),
                None,
            );
            let error = result.unwrap_err();
            assert!(error.contains(&linked.display().to_string()));
            assert_eq!(
                fs::read(outside_selected.join("precious-file")).unwrap(),
                b"external contents"
            );
            assert_eq!(
                fs::read(outside.join("other-output")).unwrap(),
                b"external sibling"
            );
            assert!(
                fs::symlink_metadata(&linked)
                    .unwrap()
                    .file_type()
                    .is_symlink()
            );
            // Backend dispatch requires writing this config first.
            assert!(!generated_config_path_for(&workspace, &app, variant).exists());
            assert!(manifest.artifacts.is_empty());
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn sdk_crates_do_not_reference_repository_demo_apps() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let crates = root.join("crates");
        let forbidden = [
            concat!("liora", "-gallery"),
            concat!("liora", "-docs"),
            concat!("Liora ", "Gallery"),
            concat!("Liora ", "Docs"),
            concat!("Update", "App"),
            concat!("Known", "App"),
        ];
        let mut offenders = Vec::new();
        collect_sdk_boundary_offenders(&crates, &forbidden, &mut offenders);
        assert!(
            offenders.is_empty(),
            "SDK crates must not reference repository demo apps or app presets: {offenders:#?}"
        );
    }

    fn collect_sdk_boundary_offenders(
        path: &Path,
        forbidden: &[&str],
        offenders: &mut Vec<String>,
    ) {
        let entries = std::fs::read_dir(path)
            .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display()));
        for entry in entries {
            let entry = entry.expect("read dir entry");
            let path = entry.path();
            if path.is_dir() {
                if path.file_name().and_then(|name| name.to_str()) != Some("target") {
                    collect_sdk_boundary_offenders(&path, forbidden, offenders);
                }
                continue;
            }
            let Some(ext) = path.extension().and_then(|ext| ext.to_str()) else {
                continue;
            };
            if !matches!(ext, "rs" | "md" | "toml") {
                continue;
            }
            let text = std::fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display()));
            for term in forbidden {
                if text.contains(term) {
                    offenders.push(format!("{} contains {}", path.display(), term));
                    break;
                }
            }
        }
    }

    #[test]
    fn target_triple_prefers_explicit_env() {
        // SAFETY: This unit test mutates process environment and does not spawn
        // threads. It restores the variables before returning.
        unsafe {
            env::set_var("CARGO_BUILD_TARGET", "aarch64-apple-darwin");
            env::remove_var("TARGET");
        }
        assert_eq!(target_triple(), "aarch64-apple-darwin");
        unsafe {
            env::remove_var("CARGO_BUILD_TARGET");
        }
    }

    #[test]
    fn portable_tar_gz_name_contains_package_version_platform_and_target() {
        let path = portable_tar_gz_path(
            Path::new("out"),
            "liora-gallery",
            "1.2.3-preview.4.abcdef0",
            Platform::Linux,
            "x86_64-unknown-linux-gnu",
            FontVariant::WithFonts,
        );
        assert_eq!(
            path,
            Path::new("out").join(
                "liora-gallery-1.2.3-preview.4.abcdef0-linux-x86_64-unknown-linux-gnu-with-fonts.tar.gz"
            )
        );
    }

    #[test]
    fn portable_tar_listing_checks_required_entries() {
        let entries = "liora-gallery/\nliora-gallery/bin/\nliora-gallery/bin/liora-gallery\nliora-gallery/assets/fonts/\nliora-gallery/README.md\n";
        assert!(tar_listing_contains(
            entries,
            "liora-gallery/bin/liora-gallery"
        ));
        assert!(!tar_listing_contains(entries, "liora-gallery/bin"));
        assert!(tar_listing_contains(
            "liora-gallery/bin\n",
            "liora-gallery/bin"
        ));
        assert!(!tar_listing_contains(
            "liora-gallery/bin/liora-gallery/\n",
            "liora-gallery/bin/liora-gallery"
        ));
        assert!(tar_listing_contains(entries, "liora-gallery/README.md"));
        assert!(!tar_listing_contains(entries, "liora-gallery/missing"));

        let root = env::temp_dir().join(format!("liora-tar-listing-{}", std::process::id()));
        let source = root.join("fixture/liora-gallery");
        let archive = root.join("fixture.tar.gz");
        fs::create_dir_all(source.join("bin")).unwrap();
        fs::write(source.join("bin/liora-gallery"), "fixture").unwrap();
        assert!(
            Command::new("tar")
                .arg("-czf")
                .arg(&archive)
                .arg("-C")
                .arg(root.join("fixture"))
                .arg("liora-gallery")
                .status()
                .unwrap()
                .success()
        );
        let output = Command::new("tar")
            .arg("-tzf")
            .arg(&archive)
            .output()
            .unwrap();
        assert!(output.status.success());
        let listing = String::from_utf8_lossy(&output.stdout);
        assert!(listing.lines().any(|entry| entry == "liora-gallery/bin/"));
        assert!(!tar_listing_contains(&listing, "liora-gallery/bin"));
        assert!(tar_listing_contains(
            &listing,
            "liora-gallery/bin/liora-gallery"
        ));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn portable_install_smoke_requires_regular_files_and_cleans_extraction() {
        let app = PackageApp::Gallery.metadata();
        for (case, invalid_entry) in [
            ("launcher-dir", Some("liora-gallery")),
            ("binary-dir", Some("bin/liora-gallery")),
            ("valid", None),
        ] {
            let root =
                env::temp_dir().join(format!("liora-install-smoke-{case}-{}", std::process::id()));
            let source = root.join("fixture/liora-gallery");
            let archive = root.join("fixture.tar.gz");
            fs::create_dir_all(source.join("bin")).unwrap();
            fs::create_dir_all(source.join("icons")).unwrap();
            for name in [
                "liora-gallery",
                "bin/liora-gallery",
                "README.md",
                "icons/liora-gallery.png",
                "icons/liora-gallery.svg",
            ] {
                if invalid_entry == Some(name) {
                    fs::create_dir(source.join(name)).unwrap();
                } else {
                    fs::write(source.join(name), "fixture").unwrap();
                }
            }
            assert!(
                Command::new("tar")
                    .arg("-czf")
                    .arg(&archive)
                    .arg("-C")
                    .arg(root.join("fixture"))
                    .arg("liora-gallery")
                    .status()
                    .unwrap()
                    .success()
            );

            let result = execute_portable_install_smoke(&root, &app, Platform::Macos, &archive);

            if invalid_entry.is_some() {
                let error = result.unwrap_err();
                assert!(
                    error.contains("missing required entry")
                        || error.contains("regular launcher and bin binary")
                );
            } else {
                result.unwrap();
            }
            assert!(!root.join("target/install-smoke/liora-gallery").exists());
            fs::remove_dir_all(root).unwrap();
        }
    }

    #[cfg(unix)]
    #[test]
    fn portable_install_smoke_rejects_symlinks_and_cleans_extraction() {
        let app = PackageApp::Gallery.metadata();
        for (index, linked_entry) in ["liora-gallery", "bin/liora-gallery", "bin"]
            .into_iter()
            .enumerate()
        {
            let root = env::temp_dir().join(format!(
                "liora-install-smoke-symlink-{index}-{}",
                std::process::id()
            ));
            let source = root.join("fixture/liora-gallery");
            let archive = root.join("fixture.tar.gz");
            fs::create_dir_all(source.join("bin")).unwrap();
            fs::create_dir_all(source.join("icons")).unwrap();
            for name in [
                "liora-gallery",
                "bin/liora-gallery",
                "README.md",
                "icons/liora-gallery.png",
                "icons/liora-gallery.svg",
            ] {
                fs::write(source.join(name), "fixture").unwrap();
            }
            let entry = source.join(linked_entry);
            fs::rename(&entry, source.join("link-target")).unwrap();
            let target = if linked_entry == "bin/liora-gallery" {
                "../link-target"
            } else {
                "link-target"
            };
            std::os::unix::fs::symlink(target, entry).unwrap();
            assert!(
                Command::new("tar")
                    .arg("-czf")
                    .arg(&archive)
                    .arg("-C")
                    .arg(root.join("fixture"))
                    .arg("liora-gallery")
                    .status()
                    .unwrap()
                    .success()
            );

            let result = execute_portable_install_smoke(&root, &app, Platform::Macos, &archive);

            assert!(result.is_err());
            assert!(!root.join("target/install-smoke/liora-gallery").exists());
            fs::remove_dir_all(root).unwrap();
        }
    }

    #[test]
    fn install_smoke_command_parse_defaults_to_plan_only() {
        let command = PackageCommand::parse(vec![
            "install-smoke".into(),
            "--all-apps".into(),
            "--format".into(),
            "tar.gz".into(),
        ])
        .unwrap();

        assert_eq!(command.action, PackageAction::InstallSmoke);
        assert_eq!(command.format, PackageFormat::TarGz);
        assert!(!command.dry_run);
        assert!(!command.execute_install);
        assert_eq!(command.apps.len(), package_apps().len());
    }

    #[test]
    fn install_smoke_execute_flag_is_explicit() {
        let command = PackageCommand::parse(vec![
            "install-smoke".into(),
            "--format".into(),
            "tar.gz".into(),
            "--execute-install".into(),
        ])
        .unwrap();

        assert!(command.execute_install);
    }

    #[test]
    fn install_smoke_dry_run_is_plan_only() {
        let command = PackageCommand::parse(vec![
            "install-smoke".into(),
            "--all-apps".into(),
            "--format".into(),
            "platform-defaults".into(),
            "--dry-run".into(),
        ])
        .unwrap();

        assert_eq!(command.action, PackageAction::InstallSmoke);
        assert!(command.dry_run);
        assert!(!command.execute_install);
    }

    #[test]
    fn rpm_signing_is_required_for_release_channels_tags_and_strict_mode() {
        for (github_ref, channel, strict, expected) in [
            (Some("refs/tags/v1.2.3"), None, false, true),
            (None, Some("release"), false, true),
            (None, Some("preview"), false, false),
            (Some("refs/heads/main"), None, false, false),
            (None, None, true, true),
        ] {
            assert_eq!(
                rpm_signing_required(github_ref, channel, strict),
                expected,
                "github_ref={github_ref:?} channel={channel:?} strict={strict}"
            );
        }
    }

    #[test]
    fn rpm_readiness_only_requires_keys_for_actual_rpm_builds() {
        for (args, expected) in [
            (vec![], true),
            (vec!["--dry-run"], false),
            (vec!["--app", "docs"], false),
            (vec!["--format", "deb"], false),
            (vec!["--app", "docs", "--format", "rpm"], true),
        ] {
            let command =
                PackageCommand::parse(args.into_iter().map(String::from).collect()).unwrap();
            assert_eq!(rpm_artifacts_expected(&command), expected);
        }
    }

    #[test]
    fn expected_tar_gz_path_matches_portable_backend_name() {
        let app = PackageApp::Gallery.metadata();
        let path = expected_artifact_path(
            Path::new("target/packages/liora-gallery/linux"),
            &app,
            Platform::Linux,
            PackageFormat::TarGz,
            FontVariant::WithoutFonts,
        );

        assert!(path.to_string_lossy().contains("liora-gallery-"));
        assert!(path.to_string_lossy().ends_with(".tar.gz"));
    }

    #[test]
    fn macos_app_install_smoke_plan_uses_exact_product_bundles_safely() {
        let out_dir = Path::new("/tmp/liora output/O'Brien");
        for (package_app, bundle_name, binary) in [
            (PackageApp::Gallery, "Liora Gallery.app", "liora-gallery"),
            (PackageApp::Docs, "Liora Docs.app", "liora-docs"),
        ] {
            let metadata = package_app.metadata();
            let path = expected_artifact_path(
                out_dir,
                &metadata,
                Platform::Macos,
                PackageFormat::App,
                FontVariant::WithoutFonts,
            );
            assert_eq!(path, out_dir.join(bundle_name));

            let source_path = format!(
                "'/tmp/liora output/O'\\''Brien{}{bundle_name}'",
                std::path::MAIN_SEPARATOR
            );
            let plan = install_smoke_plan(&metadata, Platform::Macos, PackageFormat::App, &path);
            assert!(plan.contains("set -eu"));
            assert!(plan.contains(
                r#"if ! install_dir="$(mktemp -d "${TMPDIR:-/tmp}/liora-install-smoke.XXXXXX")"; then"#,
            ));
            assert!(plan.contains(r#"if [ -z "$install_dir" ] || [ ! -d "$install_dir" ]; then"#));
            assert!(plan.contains(r#"trap 'rm -rf -- "$install_dir"' EXIT"#));
            let mktemp_guard = plan.find("if ! install_dir=").unwrap();
            let mktemp_exit = mktemp_guard + plan[mktemp_guard..].find("exit 1").unwrap();
            let invalid_dir_guard = plan.find("if [ -z \"$install_dir\"").unwrap();
            let invalid_dir_exit =
                invalid_dir_guard + plan[invalid_dir_guard..].find("exit 1").unwrap();
            let cleanup = plan.find("trap 'rm -rf -- \"$install_dir\"' EXIT").unwrap();
            assert!(mktemp_guard < mktemp_exit);
            assert!(mktemp_exit < invalid_dir_guard);
            assert!(invalid_dir_guard < invalid_dir_exit);
            assert!(invalid_dir_exit < cleanup);
            assert!(plan.contains(&format!(r#"bundle_path="$install_dir"/'{bundle_name}'"#)));
            assert!(plan.contains(&format!(
                r#"executable_path="$bundle_path/Contents/MacOS"/'{binary}'"#
            )));
            assert!(
                plan.contains("test -f \"$executable_path\"\n      test -x \"$executable_path\"")
            );
            assert!(plan.contains(&format!("cp -R -- {source_path} \"$bundle_path\"")));
            assert!(plan.contains(r#"open -W -n "$bundle_path""#));
            assert!(!plan.contains("*.app"));
            assert!(!plan.contains("--smoke"));
            let error = execute_install_smoke(
                Path::new("unused-root"),
                &metadata,
                Platform::Macos,
                PackageFormat::App,
                &path,
            )
            .unwrap_err();
            assert!(error.starts_with("refusing to execute install-smoke for format=app"));
        }
    }

    #[test]
    fn install_smoke_plans_quote_paths_for_target_shells() {
        let app = PackageApp::Gallery.metadata();
        let linux_path = Path::new("/tmp/liora output/O'Brien.tar.gz");
        let quoted_path = shell_quote(linux_path.to_str().unwrap());
        let quoted_binary = shell_quote(&app.binary);
        let quoted_package = shell_quote(&app.package);

        let deb = install_smoke_plan(&app, Platform::Linux, PackageFormat::Deb, linux_path);
        assert!(deb.contains(&format!("sudo dpkg -i {quoted_path}")));
        assert!(deb.contains(&format!("timeout 15s {quoted_binary}")));
        assert!(deb.contains(&format!("sudo apt-get remove -y {quoted_package}")));

        let rpm = install_smoke_plan(&app, Platform::Linux, PackageFormat::Rpm, linux_path);
        assert!(rpm.contains(&format!("--checksig {quoted_path}")));
        assert!(rpm.contains(&format!("install {quoted_path}")));
        assert!(rpm.contains(&format!("sudo rpm -e {quoted_package}")));

        let appimage =
            install_smoke_plan(&app, Platform::Linux, PackageFormat::AppImage, linux_path);
        assert!(appimage.contains(&format!("chmod +x {quoted_path}")));
        assert!(appimage.contains(&format!("timeout 15s {quoted_path}")));

        let tar_gz = install_smoke_plan(&app, Platform::Linux, PackageFormat::TarGz, linux_path);
        assert!(tar_gz.contains(&format!("tar -xzf {quoted_path}")));
        assert!(tar_gz.contains(&format!(
            "rm -rf -- target/install-smoke/{}*",
            shell_quote(&format!("{}-", app.package))
        )));

        let dmg_path = Path::new("/tmp/liora output/O'Brien.dmg");
        let dmg = install_smoke_plan(&app, Platform::Macos, PackageFormat::Dmg, dmg_path);
        assert!(dmg.contains(&format!(
            "hdiutil attach {}",
            shell_quote(dmg_path.to_str().unwrap())
        )));

        let nsis_path = r"C:\Liora output\%TEMP%\O'Brien!.exe";
        let nsis = install_smoke_plan(
            &app,
            Platform::Windows,
            PackageFormat::Nsis,
            Path::new(nsis_path),
        );
        assert!(nsis.contains("shell: interactive cmd.exe /V:OFF (not a batch file)"));
        assert!(nsis.contains("prepare: set \"LIORA_INSTALL_SMOKE_PERCENT=%\""));
        assert!(nsis.contains(&format!(
            "install: \"{}\" /S /D=%TEMP%\\InstallSmoke\\{}",
            nsis_path.replace('%', "%LIORA_INSTALL_SMOKE_PERCENT%"),
            app.binary
        )));

        let msi_path = r"C:\Liora output\%TEMP%\O'Brien!.msi";
        let msi = install_smoke_plan(
            &app,
            Platform::Windows,
            PackageFormat::Msi,
            Path::new(msi_path),
        );
        assert!(msi.contains("shell: interactive cmd.exe /V:OFF (not a batch file)"));
        assert!(msi.contains("prepare: set \"LIORA_INSTALL_SMOKE_PERCENT=%\""));
        assert!(msi.contains(&format!(
            "install: msiexec /i \"{}\" /qn TARGETDIR=\"%TEMP%\\InstallSmoke\\{}\"",
            msi_path.replace('%', "%LIORA_INSTALL_SMOKE_PERCENT%"),
            app.binary
        )));
        assert!(msi.contains(&format!(
            "uninstall: msiexec /x \"{}\" /qn",
            msi_path.replace('%', "%LIORA_INSTALL_SMOKE_PERCENT%")
        )));
    }

    #[cfg(unix)]
    #[test]
    fn portable_linux_install_rewrites_exec_and_tryexec_for_the_bundle_path() {
        let app = PackageApp::Gallery.metadata();
        let root = env::temp_dir().join(format!(
            "liora portable'\" $%`;&()#?*\\-{}",
            std::process::id()
        ));
        let stage_root = root.join("portable bundle");
        let data_home = root.join("xdg data");
        let fake_bin = root.join("fake bin");
        let desktop_source = stage_root
            .join("share/applications")
            .join(format!("{}.desktop", app.binary));
        fs::create_dir_all(desktop_source.parent().unwrap()).unwrap();
        fs::create_dir_all(stage_root.join("icons")).unwrap();
        fs::write(
            &desktop_source,
            "[Desktop Entry]\nType=Application\nName=Portable Test\nExec=liora-gallery\nTryExec=liora-gallery\n\n[Desktop Action NewWindow]\nName=New Window\nExec=liora-gallery --new-window\n",
        )
        .unwrap();
        for size in [16, 24, 32, 48, 64, 128, 256, 512] {
            let icons = stage_root
                .join("share/icons/hicolor")
                .join(format!("{size}x{size}/apps"));
            fs::create_dir_all(&icons).unwrap();
            fs::write(icons.join(format!("{}.png", app.binary)), b"icon").unwrap();
        }
        fs::write(
            stage_root
                .join("icons")
                .join(format!("{}.svg", app.icon_stem)),
            "icon",
        )
        .unwrap();
        write_portable_launcher(&stage_root.join(&app.binary), &app.binary).unwrap();
        write_portable_linux_desktop_scripts(&stage_root, &app).unwrap();

        fs::create_dir_all(&fake_bin).unwrap();
        for command in ["update-desktop-database", "kbuildsycoca6", "kbuildsycoca5"] {
            write_executable_script(&fake_bin.join(command), "#!/bin/sh\nexit 0\n").unwrap();
        }
        let mut path_entries = vec![fake_bin];
        path_entries.extend(env::split_paths(&env::var_os("PATH").unwrap_or_default()));
        let path = env::join_paths(path_entries).unwrap();
        let output = Command::new(stage_root.join("install-desktop.sh"))
            .env("HOME", root.join("home"))
            .env("XDG_DATA_HOME", &data_home)
            .env("PATH", &path)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "installer failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let installed = fs::read_to_string(
            data_home
                .join("applications")
                .join(format!("{}.desktop", app.binary)),
        )
        .unwrap();
        let launcher = stage_root.join(&app.binary).to_string_lossy().into_owned();
        let mut expected_exec = String::from("\"");
        for character in launcher.chars() {
            match character {
                '\\' => expected_exec.push_str(r"\\\\"),
                '"' => {
                    expected_exec.push_str(r"\\");
                    expected_exec.push('"');
                }
                '$' => expected_exec.push_str(r"\\$"),
                '`' => expected_exec.push_str(r"\\`"),
                '%' => expected_exec.push_str("%%"),
                character => expected_exec.push(character),
            }
        }
        expected_exec.push('"');
        let expected_exec_line = format!("Exec={expected_exec}");
        let expected_try_exec = format!("TryExec={}", launcher.replace('\\', r"\\"));
        assert!(
            installed
                .lines()
                .any(|line| line == expected_exec_line.as_str())
        );
        assert!(
            installed
                .lines()
                .any(|line| line == expected_try_exec.as_str())
        );
        assert!(installed.contains(
            "[Desktop Action NewWindow]\nName=New Window\nExec=liora-gallery --new-window\n"
        ));
        let equals_stage_root = root.join("portable=bundle");
        fs::rename(&stage_root, &equals_stage_root).unwrap();
        let output = Command::new(equals_stage_root.join("install-desktop.sh"))
            .env("HOME", root.join("home"))
            .env("XDG_DATA_HOME", &data_home)
            .env("PATH", &path)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "installer failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let installed = fs::read_to_string(
            data_home
                .join("applications")
                .join(format!("{}.desktop", app.binary)),
        )
        .unwrap();
        let equals_exec = expected_exec.replace("portable bundle", "portable=bundle");
        let expected_equals_exec = format!(r#"Exec=/bin/sh -c "exec \\"\\$1\\"" sh {equals_exec}"#);
        assert!(installed.lines().any(|line| line == expected_equals_exec));
        let expected_equals_try_exec =
            expected_try_exec.replace("portable bundle", "portable=bundle");
        assert!(
            installed
                .lines()
                .any(|line| line == expected_equals_try_exec)
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn release_readiness_action_parses() {
        let command = PackageCommand::parse(vec!["release-readiness".into()]).unwrap();
        assert_eq!(command.action, PackageAction::ReleaseReadiness);
    }

    #[test]
    fn sdk_release_readiness_accepts_current_publish_order() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("xtask crate has workspace root");
        let mut report = ReleaseReadinessReport::default();

        check_sdk_release_workflow(root, &mut report);

        assert!(
            !report.has_failures(),
            "current SDK release workflow failed readiness check: {:?}",
            report.items
        );
    }

    #[test]
    fn sdk_release_readiness_uses_publish_env_not_audit_list() {
        let expected = SDK_CRATES_IO_ORDER;
        let root = env::temp_dir().join(format!("liora-readiness-{}", std::process::id()));
        let workflow_dir = root.join(".github/workflows");
        fs::create_dir_all(&workflow_dir).unwrap();
        fs::write(
            workflow_dir.join("release-sdk.yml"),
            format!(
                "CRATES_IO_TOKEN\ncargo package -p\ncargo publish -p\nCRATES_IO_CRATES: \"wrong order\"\nmetadata audit: {expected}\n"
            ),
        )
        .unwrap();
        let mut report = ReleaseReadinessReport::default();

        check_sdk_release_workflow(&root, &mut report);

        let rejected_wrong_order = report.has_failures();
        fs::remove_dir_all(root).unwrap();
        assert!(
            rejected_wrong_order,
            "workflow passed despite wrong CRATES_IO_CRATES order"
        );
    }

    #[test]
    fn release_readiness_markdown_escapes_table_cells() {
        let mut report = ReleaseReadinessReport::default();
        report.warn("a|b", "line 1\nline 2");
        let text = report.to_markdown();
        assert!(text.contains("a\\|b"));
        assert!(text.contains("line 1<br>line 2"));
    }
}
