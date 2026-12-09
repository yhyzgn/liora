#![cfg(unix)]

use std::{
    error::Error,
    fs::{self, DirBuilder},
    io,
    os::unix::fs::{DirBuilderExt, PermissionsExt, symlink},
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

use super::{copy_dir_if_exists, write_generated_config};

type TestResult = Result<(), Box<dyn Error>>;

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> io::Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let path = std::env::temp_dir().join(format!(
                "liora-package-filesystem-{}-{}",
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

#[test]
fn config_rejects_existing_and_broken_destination_links_without_touching_targets() -> TestResult {
    let fixture = Fixture::new()?;
    let sentinel = fixture.0.join("sentinel");
    fs::write(&sentinel, b"preserve")?;
    fs::create_dir(fixture.0.join("config"))?;
    let config = fixture.0.join("config/generated.toml");
    for target in [&sentinel, &fixture.0.join("missing")] {
        symlink(target, &config)?;
        assert!(write_generated_config(&fixture.0, &config, "new config").is_err());
        assert!(fs::symlink_metadata(&config)?.is_symlink());
        assert_eq!(fs::read(&sentinel)?, b"preserve");
        assert!(!fixture.0.join("missing").exists());
        fs::remove_file(&config)?;
    }
    Ok(())
}

#[test]
fn config_rejects_each_symlinked_ancestor_and_parent_traversal() -> TestResult {
    for relative in ["target", "target/config"] {
        let fixture = Fixture::new()?;
        let outside = fixture.0.join("outside");
        fs::create_dir(&outside)?;
        let link = fixture.0.join(relative);
        let parent = link
            .parent()
            .ok_or_else(|| io::Error::other("link has no parent"))?;
        fs::create_dir_all(parent)?;
        symlink(&outside, &link)?;
        assert!(
            write_generated_config(
                &fixture.0,
                &fixture.0.join("target/config/generated.toml"),
                "config"
            )
            .is_err()
        );
        assert_eq!(fs::read_dir(outside)?.count(), 0);
        assert!(
            write_generated_config(
                &fixture.0,
                &fixture.0.join("missing/../escaped.toml"),
                "config"
            )
            .is_err()
        );
        assert!(!fixture.0.join("escaped.toml").exists());
    }
    Ok(())
}

#[test]
fn config_replaces_regular_directory_entry_without_truncating_hardlink_or_leaving_temp()
-> TestResult {
    let fixture = Fixture::new()?;
    let sentinel = fixture.0.join("sentinel");
    fs::write(&sentinel, b"preserve")?;
    let parent = fixture.0.join("config");
    fs::create_dir(&parent)?;
    let config = parent.join("generated.toml");
    fs::hard_link(&sentinel, &config)?;
    write_generated_config(&fixture.0, &config, "first config")?;
    assert_eq!(fs::read(&sentinel)?, b"preserve");
    assert_eq!(fs::read(&config)?, b"first config");
    write_generated_config(&fixture.0, &config, "replacement")?;
    assert_eq!(fs::read(&config)?, b"replacement");
    assert_eq!(fs::read_dir(parent)?.count(), 1);
    Ok(())
}

#[test]
fn recursive_copy_rejects_root_ancestor_and_descendant_symlinks() -> TestResult {
    let fixture = Fixture::new()?;
    let outside = fixture.0.join("outside");
    fs::create_dir(&outside)?;
    fs::write(outside.join("sentinel"), b"preserve")?;
    let source = fixture.0.join("source");
    let dest = fixture.0.join("dest");
    symlink(&outside, &source)?;
    assert!(copy_dir_if_exists(&fixture.0, &source, &dest).is_err());
    assert!(copy_dir_if_exists(&fixture.0, &source.join("nested"), &dest).is_err());
    fs::remove_file(&source)?;
    fs::create_dir_all(source.join("nested"))?;
    let link = source.join("nested/link");
    for target in [
        &outside,
        &outside.join("sentinel"),
        &outside.join("missing"),
    ] {
        symlink(target, &link)?;
        assert!(copy_dir_if_exists(&fixture.0, &source, &dest).is_err());
        assert!(!dest.join("nested/link").exists());
        fs::remove_file(&link)?;
    }
    assert_eq!(fs::read(outside.join("sentinel"))?, b"preserve");
    Ok(())
}

#[test]
fn recursive_copy_preserves_regular_file_bytes_and_permissions_and_allows_absence() -> TestResult {
    let fixture = Fixture::new()?;
    let source = fixture.0.join("source");
    let dest = fixture.0.join("dest");
    copy_dir_if_exists(&fixture.0, &source, &dest)?;
    assert!(!dest.exists());
    fs::create_dir_all(source.join("nested"))?;
    fs::write(source.join("nested/file"), b"regular resource")?;
    fs::set_permissions(
        source.join("nested/file"),
        fs::Permissions::from_mode(0o600),
    )?;
    copy_dir_if_exists(&fixture.0, &source, &dest)?;
    assert_eq!(fs::read(dest.join("nested/file"))?, b"regular resource");
    assert_eq!(
        fs::metadata(dest.join("nested/file"))?.permissions().mode() & 0o777,
        0o600
    );
    Ok(())
}
