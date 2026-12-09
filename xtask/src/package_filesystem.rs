use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::{Component, Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

use liora_packager::{AppMetadata, FontVariant, validate_app_packaging_layout};

pub(super) fn validate_app_assets(
    root: &Path,
    app: &AppMetadata,
    font_variant: FontVariant,
) -> Result<(), String> {
    let report = validate_app_packaging_layout(root, [app]);
    if !report.is_ok() {
        return Err(report
            .errors
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("; "));
    }
    if font_variant.includes_fonts() {
        let fonts = app.app_assets_fonts_path(root);
        if validate_directory_ancestors(root, &fonts)? {
            validate_source_contents(&fonts)?;
        }
    }
    Ok(())
}

pub(super) fn write_generated_config(
    root: &Path,
    path: &Path,
    contents: &str,
) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| format!("config has no parent: {}", path.display()))?;
    validate_directory_ancestors(root, parent)?;
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() => {}
        Ok(_) => {
            return Err(format!(
                "not a regular config destination: {}",
                path.display()
            ));
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("failed to inspect {}: {error}", path.display())),
    }
    fs::create_dir_all(parent)
        .map_err(|error| format!("failed to create {}: {error}", parent.display()))?;
    let (temporary, mut file) = create_config_temp(parent)?;
    let result = file.write_all(contents.as_bytes());
    drop(file);
    // Replacing the directory entry avoids truncating another file through a hard link
    let result = result.and_then(|()| fs::rename(&temporary, path));
    if let Err(error) = result {
        fs::remove_file(&temporary).map_err(|cleanup| {
            format!(
                "failed to write {}: {error}; failed to clean {}: {cleanup}",
                path.display(),
                temporary.display()
            )
        })?;
        return Err(format!("failed to write {}: {error}", path.display()));
    }
    Ok(())
}

fn create_config_temp(parent: &Path) -> Result<(PathBuf, File), String> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    loop {
        let path = parent.join(format!(
            ".liora-packager-{}-{}.tmp",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => return Ok((path, file)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(format!("failed to create {}: {error}", path.display())),
        }
    }
}

fn validate_directory_ancestors(root: &Path, directory: &Path) -> Result<bool, String> {
    let relative = directory
        .strip_prefix(root)
        .map_err(|_| format!("path is outside the workspace: {}", directory.display()))?;
    if relative
        .components()
        .any(|part| !matches!(part, Component::Normal(_)))
    {
        return Err(format!("invalid packaging path: {}", directory.display()));
    }
    let mut current = root.to_path_buf();
    for part in std::iter::once(None).chain(relative.components().map(Some)) {
        if let Some(part) = part {
            current.push(part);
        }
        match fs::symlink_metadata(&current) {
            Ok(metadata) if metadata.is_dir() => {}
            Ok(_) => {
                return Err(format!(
                    "not a real packaging directory: {}",
                    current.display()
                ));
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
            Err(error) => return Err(format!("failed to inspect {}: {error}", current.display())),
        }
    }
    Ok(true)
}

fn validate_source_contents(source: &Path) -> Result<(), String> {
    for entry in fs::read_dir(source)
        .map_err(|error| format!("failed to read {}: {error}", source.display()))?
    {
        let entry =
            entry.map_err(|error| format!("failed to read {}: {error}", source.display()))?;
        let kind = entry
            .file_type()
            .map_err(|error| format!("failed to inspect {}: {error}", entry.path().display()))?;
        if kind.is_dir() {
            validate_source_contents(&entry.path())?;
        } else if !kind.is_file() {
            return Err(format!(
                "not a regular packaging asset: {}",
                entry.path().display()
            ));
        }
    }
    Ok(())
}

pub(super) fn copy_dir_if_exists(root: &Path, source: &Path, dest: &Path) -> Result<(), String> {
    if !validate_directory_ancestors(root, source)? {
        return Ok(());
    }
    copy_directory(source, dest)
}

fn copy_directory(source: &Path, dest: &Path) -> Result<(), String> {
    for entry in fs::read_dir(source)
        .map_err(|error| format!("failed to read {}: {error}", source.display()))?
    {
        let entry =
            entry.map_err(|error| format!("failed to read {}: {error}", source.display()))?;
        let source_path = entry.path();
        let dest_path = dest.join(entry.file_name());
        let kind = entry
            .file_type()
            .map_err(|error| format!("failed to inspect {}: {error}", source_path.display()))?;
        if kind.is_dir() {
            copy_directory(&source_path, &dest_path)?;
        } else if kind.is_file() {
            copy_file(&source_path, &dest_path)?;
        } else {
            return Err(format!(
                "not a regular packaging asset: {}",
                source_path.display()
            ));
        }
    }
    Ok(())
}

pub(super) fn copy_file(source: &Path, dest: &Path) -> Result<(), String> {
    let metadata = fs::symlink_metadata(source)
        .map_err(|error| format!("failed to inspect {}: {error}", source.display()))?;
    if !metadata.is_file() {
        return Err(format!(
            "not a regular packaging asset: {}",
            source.display()
        ));
    }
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

#[cfg(test)]
mod tests;
