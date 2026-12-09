use std::{
    fs, io,
    path::{Component, Path},
};

pub(super) fn validate_optional_tree(root: &Path, directory: &Path) -> io::Result<()> {
    let relative = directory.strip_prefix(root).map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "asset directory is outside the workspace",
        )
    })?;
    if relative
        .components()
        .any(|part| !matches!(part, Component::Normal(_)))
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid asset directory path",
        ));
    }
    let mut path = root.to_path_buf();
    for component in relative.components() {
        path.push(component);
        match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.is_dir() => {}
            Ok(_) => return Err(invalid_entry(&path)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error),
        }
    }
    validate_contents(directory)
}

fn validate_contents(directory: &Path) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        if kind.is_dir() {
            validate_contents(&entry.path())?;
        } else if !kind.is_file() {
            return Err(invalid_entry(&entry.path()));
        }
    }
    Ok(())
}

fn invalid_entry(path: &Path) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        format!(
            "asset paths must be real directories or regular files, not symlinks or special entries: {}",
            path.display()
        ),
    )
}
