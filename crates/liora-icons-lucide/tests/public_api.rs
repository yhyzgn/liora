use gpui::AssetSource;
use liora_icons::IntoIconPath;
use liora_icons_lucide::IconName;
use std::collections::{BTreeSet, HashSet};
use std::error::Error;
use std::fs;
use std::io;
use std::path::Path;

const SET: &str = "lucide";

fn disk_files() -> Result<BTreeSet<String>, Box<dyn Error>> {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/svgs");
    let mut files = BTreeSet::new();
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().is_some_and(|extension| extension == "svg") {
            assert!(entry.file_type()?.is_file(), "not a regular SVG: {path:?}");
            let file = entry.file_name().into_string().map_err(|name| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("non-UTF-8 file: {name:?}"),
                )
            })?;
            assert!(files.insert(file), "duplicate disk filename: {path:?}");
        }
    }
    Ok(files)
}

fn check_icon(icon: IconName, file: &str) -> Result<(), Box<dyn Error>> {
    assert_eq!(icon.set(), SET, "{icon:?}");
    assert_eq!(icon.file(), file, "{icon:?}");
    let disk_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets/svgs")
        .join(file);
    let expected_path = format!(
        "liora-icon://{SET}/{file}?dev={}/assets/svgs/{file}",
        env!("CARGO_MANIFEST_DIR")
    );
    let path = icon.icon_path();
    // All raw paths remain stable unless this feature embeds the specific icon.
    if !cfg!(feature = "embed-common") || !path.starts_with(liora_icons::INLINE_SVG_ASSET_PREFIX) {
        assert_eq!(path.as_ref(), expected_path, "{icon:?}");
    }
    assert_eq!(icon.svg_path(), path.as_ref(), "{icon:?}");
    let loaded = liora_icons::IconAssetSource
        .load(&path)?
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, format!("{icon:?}: {path}")))?;
    let expected = fs::read(&disk_path)?;
    assert!(!expected.is_empty(), "empty SVG: {disk_path:?}");
    assert!(
        loaded.as_ref() == expected.as_slice(),
        "{icon:?}: loaded bytes differ from {disk_path:?}"
    );
    Ok(())
}

#[test]
fn every_public_icon_matches_exactly_one_real_asset() -> Result<(), Box<dyn Error>> {
    let icons = IconName::all();
    assert!(!icons.is_empty(), "{SET} enumeration is empty");
    let unique_icons: HashSet<_> = icons.iter().copied().collect();
    assert_eq!(unique_icons.len(), icons.len(), "duplicate enum entries");
    let files: BTreeSet<_> = icons.iter().map(|icon| icon.file().to_owned()).collect();
    assert_eq!(files.len(), icons.len(), "duplicate public filenames");
    let paths: BTreeSet<_> = icons.iter().map(IntoIconPath::icon_path).collect();
    assert_eq!(paths.len(), icons.len(), "duplicate public paths");
    let svg_paths: BTreeSet<_> = icons.iter().map(IconName::svg_path).collect();
    assert_eq!(svg_paths.len(), icons.len(), "duplicate SVG paths");
    let disk = disk_files()?;
    let missing_from_api: Vec<_> = disk.difference(&files).collect();
    let missing_from_disk: Vec<_> = files.difference(&disk).collect();
    assert!(
        missing_from_api.is_empty() && missing_from_disk.is_empty(),
        "disk-only: {missing_from_api:?}; API-only: {missing_from_disk:?}"
    );
    for icon in icons {
        check_icon(*icon, icon.file())?;
    }
    println!(
        "{SET}: verified {} public icons against {} disk assets",
        icons.len(),
        disk.len()
    );
    Ok(())
}

#[test]
fn special_variants_keep_independent_expected_mappings() -> Result<(), Box<dyn Error>> {
    for (icon, file) in [
        (IconName::Axis3d, "axis-3d.svg"),
        (IconName::FileAxis3d, "file-axis-3d.svg"),
        (IconName::AtSign, "at-sign.svg"),
    ] {
        assert!(
            IconName::all().contains(&icon),
            "{icon:?} is not enumerated"
        );
        check_icon(icon, file)?;
    }
    Ok(())
}

#[test]
fn common_icons_resolve_without_development_paths_only_when_opted_in() {
    // Check both public entry points independently of any staged bundle or source directory.
    for icon in [
        IconName::Search,
        IconName::Check,
        IconName::Settings,
        IconName::House,
        IconName::X,
    ] {
        let path = icon.svg_path();
        assert_eq!(path, icon.icon_path().as_ref());
        assert_eq!(
            path.starts_with(liora_icons::INLINE_SVG_ASSET_PREFIX),
            cfg!(feature = "embed-common")
        );
        assert_eq!(path.contains("?dev="), !cfg!(feature = "embed-common"));
    }
    assert!(
        IconName::FileAxis3d
            .svg_path()
            .starts_with(liora_icons::ICON_SVG_ASSET_PREFIX)
    );
}
