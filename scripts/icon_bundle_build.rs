use liora_icons_optimizer::{OptimizationReport, Optimizer};
use std::{
    collections::BTreeMap,
    env,
    error::Error,
    fs::{self, OpenOptions, TryLockError},
    io,
    path::{Path, PathBuf},
};

#[cfg(test)]
pub enum Stage {
    Contended,
    Optimized,
}

pub fn run(
    #[cfg(test)] mut checkpoint: impl FnMut(Stage) -> io::Result<()>,
) -> Result<(), Box<dyn Error>> {
    let manifest_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").ok_or_else(|| {
        io::Error::other("CARGO_MANIFEST_DIR must be set for the app icon bundle")
    })?);
    let workspace_root = manifest_dir
        .parent()
        .and_then(Path::parent)
        .ok_or_else(|| io::Error::other("app must be under workspace/apps"))?;
    let package = env::var("CARGO_PKG_NAME")?;
    let out_dir = PathBuf::from(
        env::var_os("OUT_DIR").ok_or_else(|| io::Error::other("OUT_DIR must be set"))?,
    );
    println!(
        "cargo:rerun-if-changed={}",
        workspace_root
            .join("scripts/icon_bundle_build.rs")
            .display()
    );
    let lock_dir = workspace_root.join("target/liora/icons/locks");
    fs::create_dir_all(&lock_dir)?;
    // Keep the lock inode outside the optimizer's deleted assets and never unlink it
    let lock = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(lock_dir.join(format!("{package}.lock")))?;
    match lock.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => {
            #[cfg(test)]
            checkpoint(Stage::Contended)?;
            lock.lock()?;
        }
        Err(TryLockError::Error(error)) => return Err(error.into()),
    }
    let report = Optimizer::new()
        .workspace_root(workspace_root)
        .scan_dir("src")
        .scan_dir("content/snippets")
        .bundle_auto()
        .try_run()?;
    #[cfg(test)]
    checkpoint(Stage::Optimized)?;
    write_embedded_icon_bundle(&report, &out_dir)?;
    drop(lock);
    Ok(())
}

fn write_embedded_icon_bundle(report: &OptimizationReport, out_dir: &Path) -> io::Result<()> {
    let source_path = out_dir.join("embedded_icon_bundle.rs");
    let bundle_path = out_dir.join("embedded_icon_bundle.bin");
    let mut embedded_icons = BTreeMap::new();
    for icon in &report.copied {
        embedded_icons
            .entry(format!("{}/{}", icon.set, icon.file))
            .or_insert_with(|| icon.path.clone());
    }

    let mut bundle = Vec::new();
    let mut index = Vec::new();
    for (key, path) in embedded_icons {
        let start = bundle.len();
        let bytes = fs::read(&path)?;
        bundle.extend_from_slice(&bytes);
        index.push((key, start, bytes.len()));
    }
    fs::write(&bundle_path, bundle)?;

    let bundle_path = bundle_path.to_string_lossy().replace('\\', "\\\\");
    let mut out = String::new();
    out.push_str(&format!(
        "const BUNDLE: &[u8] = include_bytes!({bundle_path:?});\n"
    ));
    out.push_str("const INDEX: &[(&str, usize, usize)] = &[\n");
    for (key, start, len) in index {
        out.push_str(&format!("    ({key:?}, {start}, {len}),\n"));
    }
    out.push_str("];\n");
    out.push_str("pub fn load(path: &str) -> Option<&'static [u8]> {\n");
    out.push_str("    let index = INDEX.binary_search_by(|(key, _, _)| key.cmp(&path)).ok()?;\n");
    out.push_str("    let (_, start, len) = INDEX[index];\n");
    out.push_str("    Some(&BUNDLE[start..start + len])\n");
    out.push_str("}\n");
    fs::write(source_path, out)
}
