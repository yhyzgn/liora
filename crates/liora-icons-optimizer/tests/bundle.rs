use liora_icons_optimizer::{OptimizationReport, Optimizer, OptimizerError};
use std::{
    collections::BTreeSet,
    error::Error,
    fs, io,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

#[cfg(unix)]
use std::os::unix::fs::DirBuilderExt;

type TestResult = Result<(), Box<dyn Error>>;

const SETS: [&str; 6] = ["lucide", "antd", "ionic", "tabler", "carbon", "material"];
static NEXT_FIXTURE: AtomicU64 = AtomicU64::new(0);

struct Fixture {
    root: PathBuf,
}

impl Fixture {
    fn new() -> Result<Self, Box<dyn Error>> {
        let root = std::env::temp_dir().join(format!(
            "liora-optimizer-bundle-{}-{}",
            std::process::id(),
            NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed)
        ));
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)]
        builder.mode(0o700);
        builder.create(&root)?;
        let fixture = Self { root };
        fixture.workspace()?;
        Ok(fixture)
    }

    fn write(&self, relative: &str, bytes: impl AsRef<[u8]>) -> io::Result<()> {
        let path = self.root.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, bytes)
    }

    fn workspace(&self) -> io::Result<()> {
        let mut manifest = String::from(
            "[package]\nname = 'fixture-app'\nversion = '0.1.0'\nedition = '2024'\n\
             [workspace]\nmembers = ['unused']\nresolver = '2'\n\
             [dependencies]\nliora-shared = { path = 'shared' }\n",
        );
        for set in SETS {
            manifest.push_str(&format!("liora-icons-{set} = {{ path = '{set}' }}\n"));
            self.write(
                &format!("{set}/Cargo.toml"),
                format!(
                    "[package]\nname = 'liora-icons-{set}'\nversion = '0.1.0'\nedition = '2024'\n"
                ),
            )?;
            self.write(&format!("{set}/src/lib.rs"), "")?;
            self.write(
                &format!("{set}/assets/svgs/search.svg"),
                format!("<svg data-library='{set}'/>"),
            )?;
        }
        self.write("Cargo.toml", manifest)?;
        for (directory, name) in [("shared", "liora-shared"), ("unused", "liora-unused")] {
            self.write(
                &format!("{directory}/Cargo.toml"),
                format!("[package]\nname = '{name}'\nversion = '0.1.0'\nedition = '2024'\n"),
            )?;
            self.write(&format!("{directory}/src/lib.rs"), "")?;
        }
        self.write("src/lib.rs", "")?;
        Ok(())
    }

    fn optimizer(&self) -> Optimizer {
        Optimizer::new()
            .manifest_dir(&self.root)
            .workspace_root(&self.root)
            .asset_out_dir(self.output())
            .report_file(self.root.join("reports/icons.md"))
    }

    fn output(&self) -> PathBuf {
        self.root.join("bundle")
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.root) {
            eprintln!(
                "optimizer fixture cleanup failed at {}: {error}",
                self.root.display()
            );
        }
    }
}

fn copied_files(report: &OptimizationReport) -> BTreeSet<(String, String)> {
    report
        .copied
        .iter()
        .map(|icon| (icon.set.clone(), icon.file.clone()))
        .collect()
}

#[test]
fn public_bundle_copies_exact_assets_from_host_and_reachable_dependency() -> TestResult {
    let fixture = Fixture::new()?;
    fixture.write(
        "src/lib.rs",
        "use liora_icons_lucide::IconName;\n\
         use liora_icons_antd::IconName as AntdIcon;\n\
         fn icons() { let _ = IconName::Search; let _ = AntdIcon::Search; }",
    )?;
    fixture.write(
        "src/nested/icons.rs",
        "fn icons() { let _ = liora::icons_material::IconName::Search; }",
    )?;
    fixture.write(
        "shared/src/lib.rs",
        "fn icons() { let _ = liora_icons_carbon::IconName::all(); }",
    )?;
    fixture.write("carbon/assets/svgs/3d-view.svg", "<svg data-icon='3d'/>")?;
    fixture.write(
        "unused/src/lib.rs",
        "fn icons() { let _ = liora_icons_ionic::IconName::Search; }",
    )?;
    fixture.write(
        "src/target/ignored.rs",
        "liora_icons_tabler::IconName::Search",
    )?;
    fixture.write(
        "src/.git/ignored.rs",
        "liora_icons_tabler::IconName::Search",
    )?;
    fixture.write("src/ignored.txt", "liora_icons_tabler::IconName::Search")?;

    let report = fixture.optimizer().bundle_auto().try_run()?;

    assert_eq!(report.scanned_files, 3);
    assert!(report.missing.is_empty());
    let expected = BTreeSet::from([
        ("lucide".to_owned(), "search.svg".to_owned()),
        ("antd".to_owned(), "search.svg".to_owned()),
        ("material".to_owned(), "search.svg".to_owned()),
        ("carbon".to_owned(), "search.svg".to_owned()),
        ("carbon".to_owned(), "3d-view.svg".to_owned()),
    ]);
    assert_eq!(copied_files(&report), expected);
    for icon in &report.copied {
        let source = fixture
            .root
            .join(&icon.set)
            .join("assets/svgs")
            .join(&icon.file);
        assert_eq!(fs::read(&icon.path)?, fs::read(source)?);
        assert_eq!(icon.path, fixture.output().join(&icon.set).join(&icon.file));
    }
    assert!(!fixture.output().join("ionic").exists());
    assert!(!fixture.output().join("tabler").exists());
    let report_text = fs::read_to_string(&report.report_file)?;
    for icon in &report.copied {
        assert!(report_text.contains(&format!(
            "| `{}` | `{}` | `{}` |",
            icon.set, icon.variant, icon.file
        )));
    }
    Ok(())
}

#[test]
fn repeated_bundle_replaces_stale_assets_without_touching_caller_files() -> TestResult {
    let fixture = Fixture::new()?;
    fixture.write("src/lib.rs", "liora_icons_lucide::IconName::Search")?;
    fixture.write("customer/logo.svg", "caller-owned")?;
    let first = fixture
        .optimizer()
        .scan_dir("src")
        .bundle_auto()
        .try_run()?;
    assert_eq!(first.copied.len(), 1);
    fixture.write("bundle/stale.svg", "stale")?;
    fixture.write("src/lib.rs", "liora_icons_antd::IconName::Search")?;

    let second = fixture
        .optimizer()
        .scan_dir(fixture.root.join("src"))
        .scan_dir("absent")
        .bundle_auto()
        .try_run()?;

    assert_eq!(
        copied_files(&second),
        BTreeSet::from([("antd".into(), "search.svg".into())])
    );
    assert!(!fixture.output().join("lucide/search.svg").exists());
    assert!(!fixture.output().join("stale.svg").exists());
    assert_eq!(
        fs::read(fixture.output().join("antd/search.svg"))?,
        fs::read(fixture.root.join("antd/assets/svgs/search.svg"))?
    );
    assert_eq!(
        fs::read_to_string(fixture.root.join("customer/logo.svg"))?,
        "caller-owned"
    );
    Ok(())
}

#[test]
fn disabled_optimizer_never_loads_metadata_or_changes_existing_output() -> TestResult {
    let fixture = Fixture::new()?;
    fixture.write("bundle/keep.svg", "keep")?;
    fixture.write("Cargo.toml", "not a valid Cargo manifest")?;

    let report = fixture.optimizer().try_run()?;

    assert_eq!(report.scanned_files, 0);
    assert!(report.copied.is_empty());
    assert!(report.report_file.as_os_str().is_empty());
    assert_eq!(
        fs::read_to_string(fixture.output().join("keep.svg"))?,
        "keep"
    );
    assert!(!fixture.root.join("reports").exists());
    Ok(())
}

#[test]
fn metadata_failure_preserves_previous_bundle_and_returns_context() -> TestResult {
    let fixture = Fixture::new()?;
    fixture.write("Cargo.toml", "not a valid Cargo manifest")?;
    fixture.write("bundle/keep.svg", "keep")?;

    let result = fixture.optimizer().bundle_auto().try_run();

    assert!(
        matches!(result, Err(OptimizerError::CargoMetadataFailed { manifest_dir, stderr })
        if manifest_dir == fixture.root && !stderr.is_empty())
    );
    assert_eq!(
        fs::read_to_string(fixture.output().join("keep.svg"))?,
        "keep"
    );
    Ok(())
}

#[test]
fn invalid_source_preserves_previous_bundle_and_identifies_the_file() -> TestResult {
    let fixture = Fixture::new()?;
    fixture.write("src/broken.rs", [0xff, 0xfe])?;
    fixture.write("bundle/keep.svg", "keep")?;

    let result = fixture.optimizer().bundle_auto().try_run();

    assert!(matches!(result, Err(OptimizerError::Io { path, source })
        if path == fixture.root.join("src/broken.rs") && source.kind() == io::ErrorKind::InvalidData));
    assert_eq!(
        fs::read_to_string(fixture.output().join("keep.svg"))?,
        "keep"
    );
    Ok(())
}

#[test]
fn missing_variants_are_reported_and_empty_catalogs_are_supported() -> TestResult {
    let fixture = Fixture::new()?;
    fixture.write("src/lib.rs", "liora_icons_lucide::IconName::Unknown")?;
    fs::remove_dir_all(fixture.root.join("lucide/assets"))?;

    let report = fixture.optimizer().bundle_auto().try_run()?;

    assert!(report.copied.is_empty());
    assert_eq!(report.missing, ["lucide.Unknown (variant not found)"]);
    assert!(fs::read_to_string(report.report_file)?.contains("lucide.Unknown (variant not found)"));
    assert!(fixture.output().is_dir());
    Ok(())
}

#[test]
fn output_file_collision_returns_io_error_without_overwriting_it() -> TestResult {
    let fixture = Fixture::new()?;
    fixture.write("bundle", "not a directory")?;

    let result = fixture.optimizer().bundle_auto().try_run();

    assert!(matches!(result, Err(OptimizerError::Io { path, .. }) if path == fixture.output()));
    assert_eq!(fs::read_to_string(fixture.output())?, "not a directory");
    Ok(())
}
