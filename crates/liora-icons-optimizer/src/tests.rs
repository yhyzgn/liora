use super::*;
use std::{
    error::Error,
    sync::atomic::{AtomicU64, Ordering},
};

#[cfg(unix)]
use std::os::unix::fs::DirBuilderExt;

static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(0);

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new() -> io::Result<Self> {
        let path = env::temp_dir().join(format!(
            "liora-icon-unit-{}-{}",
            std::process::id(),
            NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed)
        ));
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)]
        builder.mode(0o700);
        builder.create(&path)?;
        Ok(Self(path))
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.0) {
            eprintln!(
                "icon unit fixture cleanup failed at {}: {error}",
                self.0.display()
            );
        }
    }
}

#[cfg(unix)]
#[test]
fn report_test_preserves_an_existing_legacy_temp_file() -> Result<(), Box<dyn Error>> {
    use std::io::Write;

    let path = env::temp_dir().join(format!(
        "liora-icon-report-{}-{}.md",
        std::process::id(),
        std::thread::current().name().unwrap_or("test")
    ));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?;
    file.write_all(b"existing caller-owned sentinel")?;
    drop(file);

    let result = report_documents_runtime_search_roots();

    let observed = fs::read(&path);
    match fs::remove_file(&path) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
    result?;
    assert_eq!(observed?, b"existing caller-owned sentinel");
    Ok(())
}

#[test]
fn default_paths_separate_app_bundles_from_reports() {
    let root = PathBuf::from("/workspace/liora");

    assert_eq!(
        default_asset_out_dir(&root, "sample-app"),
        root.join("target/liora/icons/apps/sample-app/assets/liora-icons")
    );
    assert_eq!(
        default_report_file(&root, "sample-app"),
        root.join("target/liora/icons/reports/sample-app.md")
    );
}

#[test]
fn report_documents_runtime_search_roots() -> Result<(), Box<dyn Error>> {
    let directory = TestDirectory::new()?;
    let report = OptimizationReport {
        package_name: "sample-app".to_string(),
        scanned_files: 1,
        source_dirs: vec![PathBuf::from("src")],
        asset_out_dir: PathBuf::from("target/liora/icons/apps/sample-app/assets/liora-icons"),
        report_file: directory.0.join("report.md"),
        copied: Vec::new(),
        missing: Vec::new(),
    };

    write_report(&report.report_file, &report)?;
    let text = fs::read_to_string(&report.report_file)?;

    assert!(text.contains("## Runtime search roots"));
    assert!(text.contains("target/liora/icons/apps/<app>/assets/liora-icons"));
    assert!(text.contains("do not need to copy files manually"));
    Ok(())
}

#[test]
fn scanner_finds_qualified_and_aliased_icons() {
    let text = r#"
            use liora_icons_lucide::IconName;
            use liora_icons_antd::IconName as AntdIconName;
            use liora::icons_tabler::IconName as TablerIconName;
            fn demo() {
                Icon::new(IconName::Search);
                Icon::new(AntdIconName::HomeOutlined);
                Icon::new(liora_icons_lucide::IconName::LoaderCircle);
                Icon::new(liora::icons_material::IconName::CheckCircleOutlined);
                Icon::new(TablerIconName::HomeFilled);
                let _ = liora_icons_carbon::IconName::all();
            }
        "#;
    let mut used = BTreeSet::new();
    SourceScanner::new().scan_text(text, &mut used);
    let names = used
        .into_iter()
        .map(|icon| format!("{}.{}", icon.set, icon.variant))
        .collect::<Vec<_>>();
    assert!(names.contains(&"lucide.Search".to_string()));
    assert!(names.contains(&"lucide.LoaderCircle".to_string()));
    assert!(names.contains(&"antd.HomeOutlined".to_string()));
    assert!(names.contains(&"tabler.HomeFilled".to_string()));
    assert!(names.contains(&"material.CheckCircleOutlined".to_string()));
    assert!(names.contains(&"carbon.*".to_string()));
}

#[test]
fn scanner_ignores_caller_owned_custom_svg_paths() {
    let text = r#"
            fn demo() {
                Icon::new("assets/icons/customer-logo.svg");
                Icon::new("file:///opt/acme/icons/status.svg");
                Icon::new(liora_icons::inline_svg_asset_path("<svg viewBox='0 0 24 24'/>"));
            }
        "#;
    let mut used = BTreeSet::new();

    SourceScanner::new().scan_text(text, &mut used);

    assert!(
        used.is_empty(),
        "optimizer should only bundle typed built-in IconName usages; custom app SVG assets remain regular GPUI assets"
    );
}

#[test]
fn copy_icon_svg_records_each_output_file_once() -> Result<(), Box<dyn Error>> {
    let directory = TestDirectory::new()?;
    let source_dir = directory.0.join("source-a&b%20");
    let output_dir = directory.0.join("output-a&b%20");
    fs::create_dir_all(&source_dir)?;
    let expected = b"<svg viewBox='0 0 24 24'/>";
    fs::write(source_dir.join("search.svg"), expected)?;

    let catalog = IconCatalog {
        svg_dir: source_dir,
        variant_to_file: BTreeMap::new(),
    };
    let mut copied = Vec::new();

    copy_icon_svg(
        &output_dir,
        &catalog,
        "lucide",
        "Search",
        "search.svg",
        &mut copied,
    )?;
    copy_icon_svg(
        &output_dir,
        &catalog,
        "lucide",
        "Search",
        "search.svg",
        &mut copied,
    )?;

    assert_eq!(copied.len(), 1);
    assert_eq!(copied[0].file, "search.svg");
    assert_eq!(fs::read(output_dir.join("lucide/search.svg"))?, expected);
    Ok(())
}

#[test]
fn pascal_case_matches_icon_build_scripts() {
    assert_eq!(to_pascal_case("loader-circle"), "LoaderCircle");
    assert_eq!(to_pascal_case("3d-rotation"), "I3dRotation");
    assert_eq!(to_pascal_case("a-i-enabled-e-d-t"), "AIEnabledEDT");
}
