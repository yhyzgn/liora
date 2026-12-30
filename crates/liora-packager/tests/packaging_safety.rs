#![cfg(unix)]

use std::{
    error::Error,
    fs::{self, DirBuilder},
    io,
    os::unix::{
        fs::{DirBuilderExt, PermissionsExt, symlink},
        net::UnixListener,
    },
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};

use liora_packager::{
    AppMetadata, FontVariant, PackageFormat, Platform, ValidationError, collect_package_artifacts,
    render_generate_rpm_config_for, sha256_app_bundle, validate_app_packaging_layout,
};

type TestResult = Result<(), Box<dyn Error>>;

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> io::Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let path = std::env::temp_dir().join(format!(
                "liora-packaging-safety-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match DirBuilder::new().mode(0o700).create(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error),
            }
        }
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.0) {
            eprintln!("fixture cleanup failed for {}: {error}", self.0.display());
        }
    }
}

fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::other("fixture has no parent"))?;
    fs::create_dir_all(parent)?;
    fs::write(path, bytes)
}

fn app() -> AppMetadata {
    AppMetadata::new(
        "sample",
        "dev.example.Sample",
        "Sample",
        "sample",
        "sample",
        "Utility",
        "Sample",
        "sample",
    )
}

#[test]
fn bundle_digest_changes_for_hidden_contents_directory_modes_and_special_bits() -> TestResult {
    let fixture = Fixture::new()?;
    assert_eq!(
        fs::metadata(&fixture.0)?.permissions().mode() & 0o777,
        0o700
    );
    let bundle = fixture.0.join("Sample.app");
    let contents = bundle.join("Contents");
    let executable = contents.join("MacOS/sample");
    write(&executable, b"executable fixture")?;
    fs::set_permissions(&contents, fs::Permissions::from_mode(0o755))?;
    fs::set_permissions(&executable, fs::Permissions::from_mode(0o755))?;
    let original = sha256_app_bundle(&bundle)?;
    assert_eq!(original.algorithm, "sha256-app-bundle-v1");
    let hidden = bundle.join(".hidden");
    write(&hidden, b"hidden contents")?;
    assert_ne!(sha256_app_bundle(&bundle)?, original);
    fs::remove_file(hidden)?;
    assert_eq!(sha256_app_bundle(&bundle)?, original);
    let permissions = fs::metadata(&contents)?.permissions();
    fs::set_permissions(&contents, fs::Permissions::from_mode(0o700))?;
    assert_ne!(sha256_app_bundle(&bundle)?, original);
    fs::set_permissions(&contents, permissions)?;
    fs::set_permissions(&executable, fs::Permissions::from_mode(0o4755))?;
    assert_ne!(sha256_app_bundle(&bundle)?, original);
    fs::set_permissions(&executable, fs::Permissions::from_mode(0o755))?;
    assert_eq!(sha256_app_bundle(&bundle)?, original);
    Ok(())
}

#[test]
fn bundle_rejects_root_alias_escaping_broken_cyclic_links_and_sockets() -> TestResult {
    let fixture = Fixture::new()?;
    let bundle = fixture.0.join("Sample.app");
    write(&bundle.join("file"), b"inside")?;
    let outside = fixture.0.join("outside");
    write(&outside, b"outside sentinel")?;
    let alias = fixture.0.join("Alias.app");
    symlink(&bundle, &alias)?;
    assert!(sha256_app_bundle(&alias).is_err());
    let link = bundle.join("link");
    for target in [
        Path::new("../outside"),
        Path::new("missing"),
        Path::new("link"),
        &outside,
    ] {
        symlink(target, &link)?;
        assert!(
            sha256_app_bundle(&bundle).is_err(),
            "accepted {}",
            target.display()
        );
        fs::remove_file(&link)?;
    }
    symlink("file", &link)?;
    assert!(sha256_app_bundle(&bundle).is_ok());
    let listener = UnixListener::bind(bundle.join("socket"))?;
    assert!(sha256_app_bundle(&bundle).is_err());
    drop(listener);
    assert_eq!(fs::read(outside)?, b"outside sentinel");
    Ok(())
}

#[test]
fn collector_does_not_discover_nested_packages_inside_unrequested_app() -> TestResult {
    let fixture = Fixture::new()?;
    write(
        &fixture.0.join("Sample.APP/Contents/hidden.deb"),
        b"nested package",
    )?;
    let ordinary = fixture.0.join("ordinary.deb");
    write(&ordinary, b"ordinary package")?;
    let artifacts = collect_package_artifacts(
        "sample",
        "1.0.0",
        Platform::Linux,
        "fixture",
        None,
        &fixture.0,
        &[PackageFormat::Deb],
    )?;
    assert_eq!(artifacts.len(), 1);
    assert_eq!(artifacts[0].path, ordinary);
    Ok(())
}

fn verify_rpm_assets(root: &Path, expected: &[&Path], absent: &[&Path]) -> TestResult {
    let config_path = root.join("generated-rpm.toml");
    fs::write(
        &config_path,
        render_generate_rpm_config_for(root, &app(), FontVariant::WithoutFonts),
    )?;
    let status = Command::new("python3")
        .args([
            "-I",
            "-c",
            r#"
import pathlib, sys, tomllib
with open(sys.argv[1], 'rb') as stream:
    assets = tomllib.load(stream)['package']['metadata']['generate-rpm']['assets']
count = int(sys.argv[2])
expected = sys.argv[3:3 + count]
absent = sys.argv[3 + count:]
for source in expected:
    matches = [a for a in assets if a['source'] == source]
    assert len(matches) == 1, (source, matches)
    assert matches[0]['mode'] == '644', matches
    assert matches[0]['dest'].startswith('/usr/lib/sample/assets/liora-icons/'), matches
    assert pathlib.Path(source).is_file(), source
for source in absent:
    assert all(a['source'] != source for a in assets), source
"#,
        ])
        .arg(&config_path)
        .arg(expected.len().to_string())
        .args(expected)
        .args(absent)
        .status()?;
    assert!(
        status.success(),
        "generated RPM asset verification failed: {status}"
    );
    Ok(())
}

fn assert_icon_tree_rejected(root: &Path) {
    let metadata = app();
    let icons = metadata.generated_icon_assets_path(root);
    let report = validate_app_packaging_layout(root, [&metadata]);
    assert!(
        report.errors.iter().any(|error| {
            matches!(error, ValidationError::InvalidAsset { path, .. } if path == &icons)
        }),
        "generated icon tree must be rejected: {icons:?}: {report:?}"
    );
}

#[test]
fn generated_icon_root_and_every_ancestor_reject_symlinks() -> TestResult {
    for relative in [
        "target",
        "target/liora",
        "target/liora/icons",
        "target/liora/icons/apps",
        "target/liora/icons/apps/sample",
        "target/liora/icons/apps/sample/assets",
        "target/liora/icons/apps/sample/assets/liora-icons",
    ] {
        let fixture = Fixture::new()?;
        let outside = fixture.0.join("outside");
        write(&outside.join("sentinel"), b"must not consume outside tree")?;
        let linked = fixture.0.join(relative);
        let parent = linked
            .parent()
            .ok_or_else(|| io::Error::other("link has no parent"))?;
        fs::create_dir_all(parent)?;
        symlink(&outside, &linked)?;
        assert_icon_tree_rejected(&fixture.0);
        assert_eq!(
            fs::read(outside.join("sentinel"))?,
            b"must not consume outside tree"
        );
    }
    Ok(())
}

#[test]
fn generated_icon_descendants_reject_file_directory_and_broken_symlinks() -> TestResult {
    let fixture = Fixture::new()?;
    let icons = app().generated_icon_assets_path(&fixture.0);
    let sentinel = fixture.0.join("sentinel");
    write(&sentinel, b"local-only sentinel")?;
    fs::create_dir_all(icons.join("nested"))?;
    for target in [&sentinel, &fixture.0, &fixture.0.join("missing")] {
        let link = icons.join("nested/link");
        symlink(target, &link)?;
        assert_icon_tree_rejected(&fixture.0);
        fs::remove_file(link)?;
    }
    assert_eq!(fs::read(sentinel)?, b"local-only sentinel");
    Ok(())
}

#[test]
fn generated_icon_regular_files_remain_caller_owned_and_optional() -> TestResult {
    let fixture = Fixture::new()?;
    let metadata = app();
    let icons = metadata.generated_icon_assets_path(&fixture.0);
    for create in [false, true] {
        let extra = icons.join("caller-owned/note.txt");
        if create {
            write(&extra, b"ordinary caller-owned resource")?;
        }
        let report = validate_app_packaging_layout(&fixture.0, [&metadata]);
        assert!(!report.errors.iter().any(|error| {
            matches!(error, ValidationError::InvalidAsset { path, .. } if path == &icons)
        }));
        if create {
            verify_rpm_assets(&fixture.0, &[&extra], &[])?;
        }
    }
    Ok(())
}
