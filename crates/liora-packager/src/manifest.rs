use std::{
    fs, io,
    path::{Path, PathBuf},
};

use crate::{Checksum, PackageFormat, Platform, sha256_app_bundle, sha256_file};

#[derive(Debug, Clone, PartialEq, Eq)]
/// Manifest entry describing one produced native package artifact.
pub struct PackageArtifact {
    /// Application metadata associated with this package artifact.
    pub app: String,
    /// Version string associated with this package, release, or update.
    pub version: String,
    /// Platform targeted by this package, artifact, or update plan.
    pub platform: Platform,
    /// Rust target triple used to build the artifact.
    pub target_triple: String,
    /// Optional source commit SHA associated with the artifact.
    pub git_sha: Option<String>,
    /// Package format represented by this artifact.
    pub format: PackageFormat,
    /// Filesystem path associated with this item.
    pub path: PathBuf,
    /// File SHA-256 or versioned app-bundle integrity, identified by its algorithm.
    pub checksum: Checksum,
    /// Whether the artifact is expected to be signed by the release process.
    pub signed: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
/// Release manifest that groups generated package artifacts and checksums.
pub struct PackageManifest {
    /// Package artifacts collected for the release manifest.
    pub artifacts: Vec<PackageArtifact>,
}

impl PackageManifest {
    /// Appends one entry to the collection while preserving existing entries.
    pub fn push(&mut self, artifact: PackageArtifact) {
        self.artifacts.push(artifact);
    }

    /// Appends multiple entries to the collection in iteration order.
    pub fn extend(&mut self, artifacts: impl IntoIterator<Item = PackageArtifact>) {
        self.artifacts.extend(artifacts);
    }

    /// Returns whether this collection or manifest contains no entries.
    pub fn is_empty(&self) -> bool {
        self.artifacts.is_empty()
    }

    /// Renders SHA256SUMS-compatible checksums, rejecting malformed file SHA-256 values.
    pub fn checksums_txt(&self) -> io::Result<String> {
        let mut out = String::new();
        for artifact in &self.artifacts {
            if artifact.checksum.algorithm != "sha256" {
                continue;
            }
            if !is_sha256_hex(&artifact.checksum.hex) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!(
                        "invalid SHA-256 checksum for package artifact {}",
                        artifact.path.display()
                    ),
                ));
            }
            out.push_str(&format!(
                "{}  {}\n",
                artifact.checksum.hex,
                artifact.path.display()
            ));
        }
        Ok(out)
    }

    /// Renders a Markdown table summarizing release artifacts and checksums.
    pub fn release_notes_markdown(&self) -> String {
        let mut out = String::from("# Native package release\n\n");
        if self.artifacts.is_empty() {
            out.push_str("No package artifacts were discovered. This file was generated before backend package outputs existed.\n");
            return out;
        }

        let mut current_platform = None;
        for artifact in &self.artifacts {
            if current_platform != Some(artifact.platform) {
                current_platform = Some(artifact.platform);
                out.push_str(&format!("\n## {}\n\n", artifact.platform.as_str()));
            }
            out.push_str(&format!(
                "- `{}` `{}` `{}` `{}`  \n  {}: `{}`{}\n",
                artifact.app,
                artifact.version,
                artifact.target_triple,
                artifact.format.as_str(),
                if artifact.checksum.algorithm == "sha256" {
                    "SHA256"
                } else {
                    artifact.checksum.algorithm
                },
                artifact.checksum.hex,
                artifact
                    .git_sha
                    .as_ref()
                    .map(|sha| format!("  \n  Git: `{sha}`"))
                    .unwrap_or_default()
            ));
        }
        out
    }

    /// Converts this value into json pretty.
    pub fn to_json_pretty(&self) -> String {
        let mut out = String::from("{\n  \"artifacts\": [");
        for (idx, artifact) in self.artifacts.iter().enumerate() {
            if idx > 0 {
                out.push(',');
            }
            out.push_str(&format!(
                "\n    {{\n      \"app\": \"{}\",\n      \"version\": \"{}\",\n      \"platform\": \"{}\",\n      \"targetTriple\": \"{}\",\n      \"gitSha\": {},\n      \"format\": \"{}\",\n      \"path\": \"{}\",\n      \"checksum\": {{ \"algorithm\": \"{}\", \"hex\": \"{}\" }},\n      \"signed\": {}\n    }}",
                escape(&artifact.app),
                escape(&artifact.version),
                artifact.platform.as_str(),
                escape(&artifact.target_triple),
                json_option_string(artifact.git_sha.as_deref()),
                artifact.format.as_str(),
                escape(&artifact.path.display().to_string()),
                escape(artifact.checksum.algorithm),
                escape(&artifact.checksum.hex),
                artifact.signed
            ));
        }
        out.push_str("\n  ]\n}\n");
        out
    }
}

fn is_sha256_hex(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// Discovers generated package artifacts and attaches checksum metadata for release manifests.
pub fn collect_package_artifacts(
    app: &str,
    version: &str,
    platform: Platform,
    target_triple: &str,
    git_sha: Option<&str>,
    out_dir: &Path,
    formats: &[PackageFormat],
) -> io::Result<Vec<PackageArtifact>> {
    let mut artifacts = Vec::new();
    if !out_dir.exists() {
        return Ok(artifacts);
    }
    collect_package_artifacts_in_dir(
        app,
        version,
        platform,
        target_triple,
        git_sha,
        out_dir,
        formats,
        &mut artifacts,
    )?;
    artifacts.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(artifacts)
}

fn collect_package_artifacts_in_dir(
    app: &str,
    version: &str,
    platform: Platform,
    target_triple: &str,
    git_sha: Option<&str>,
    dir: &Path,
    formats: &[PackageFormat],
    artifacts: &mut Vec<PackageArtifact>,
) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let file_type = entry.file_type()?;
        let format = PackageFormat::from_artifact_path(&path);
        let app_bundle = format == Some(PackageFormat::App);
        if file_type.is_dir() && !app_bundle {
            if entry.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            collect_package_artifacts_in_dir(
                app,
                version,
                platform,
                target_triple,
                git_sha,
                &path,
                formats,
                artifacts,
            )?;
            continue;
        }
        if app_bundle && !file_type.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("app artifact must be a directory: {}", path.display()),
            ));
        }
        if !file_type.is_file() && !(app_bundle && file_type.is_dir()) {
            continue;
        }
        let Some(format) = format else {
            continue;
        };
        if !formats.contains(&format) {
            continue;
        }
        artifacts.push(PackageArtifact {
            app: app.to_string(),
            version: version.to_string(),
            platform,
            target_triple: target_triple.to_string(),
            git_sha: git_sha.map(ToOwned::to_owned),
            format,
            checksum: if app_bundle {
                sha256_app_bundle(&path)?
            } else {
                sha256_file(&path)?
            },
            path,
            signed: false,
        });
    }
    Ok(())
}

fn json_option_string(value: Option<&str>) -> String {
    value
        .map(|value| format!("\"{}\"", escape(value)))
        .unwrap_or_else(|| "null".to_string())
}

fn escape(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\u{08}' => escaped.push_str("\\b"),
            '\u{09}' => escaped.push_str("\\t"),
            '\u{0a}' => escaped.push_str("\\n"),
            '\u{0c}' => escaped.push_str("\\f"),
            '\u{0d}' => escaped.push_str("\\r"),
            control if control <= '\u{1f}' => {
                const HEX: &[u8; 16] = b"0123456789abcdef";
                let byte = control as u8;
                escaped.push_str("\\u00");
                escaped.push(HEX[(byte >> 4) as usize] as char);
                escaped.push(HEX[(byte & 0x0f) as usize] as char);
            }
            character => escaped.push(character),
        }
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn published_bundle_manifest_is_consumed_by_python_verifier() {
        use std::io::Write;
        use std::os::unix::fs::{PermissionsExt, symlink};
        use std::process::{Command, Stdio};

        let root = std::env::temp_dir().join(format!("liora-python-bundle-{}", std::process::id()));
        let bundle = root.join("Liora 字体 \"Gallery\"\t.app");
        let binary = bundle.join("Contents/MacOS/liora-gallery");
        fs::create_dir_all(binary.parent().unwrap()).unwrap();
        fs::write(&binary, b"harmless fixture, never executed").unwrap();
        fs::set_permissions(&binary, fs::Permissions::from_mode(0o755)).unwrap();
        fs::write(bundle.join("Contents/Info.plist"), br#"<?xml version="1.0"?><plist version="1.0"><dict><key>CFBundleIdentifier</key><string>dev.liora.Gallery</string><key>CFBundleExecutable</key><string>liora-gallery</string></dict></plist>"#).unwrap();
        fs::create_dir(bundle.join("empty")).unwrap();
        fs::write(root.join("outside"), b"external sentinel").unwrap();
        #[cfg(target_os = "linux")]
        {
            use std::os::unix::ffi::OsStringExt;

            // macOS filesystems reject invalid UTF-8 filenames with EILSEQ.
            fs::write(
                bundle.join(std::ffi::OsString::from_vec(vec![b'.', 0xff])),
                b"raw name",
            )
            .unwrap();
        }
        symlink("Contents", bundle.join("current")).unwrap();
        let manifest = PackageManifest {
            artifacts: collect_package_artifacts(
                "liora-gallery",
                "1",
                Platform::Macos,
                "fixture",
                None,
                &root,
                &[PackageFormat::App],
            )
            .unwrap(),
        };
        let script = r#"
import json, os, sys
from pathlib import Path
from scripts.verify_macos_app import checked_binary, tree_digest
entry = json.load(sys.stdin)['artifacts'][0]
bundle = Path(entry['path'])
checksum = entry['checksum']
binary = checked_binary(bundle, checksum)
assert binary == bundle / 'Contents/MacOS/liora-gallery'
def rejected():
    try:
        checked_binary(bundle, checksum)
    except (ValueError, OSError, RuntimeError):
        return
    raise AssertionError('tampered producer bundle was accepted')
original = binary.read_bytes()
binary.write_bytes(b'tampered')
rejected()
binary.write_bytes(original)
mode = binary.stat().st_mode & 0o7777
binary.chmod(mode ^ 0o100)
rejected()
binary.chmod(mode)
link = bundle / 'current'
link.unlink()
link.symlink_to('./Contents')
rejected()
link.unlink()
link.symlink_to('Contents')
assert tree_digest(bundle) == checksum['hex']
for target in ('../outside', 'missing', 'current'):
    link.unlink()
    link.symlink_to(target)
    rejected()
link.unlink()
link.symlink_to(str(bundle / 'Contents'))
rejected()
"#;
        let workspace = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let mut child = Command::new("python3")
            .args(["-s", "-c", script])
            .current_dir(workspace)
            .env("PYTHONPATH", "")
            .env("PYTHONNOUSERSITE", "1")
            .env("PYTHONDONTWRITEBYTECODE", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(manifest.to_json_pretty().as_bytes())
            .unwrap();
        let output = child.wait_with_output().unwrap();
        assert_eq!(
            fs::read(root.join("outside")).unwrap(),
            b"external sentinel"
        );
        fs::remove_dir_all(root).unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    #[cfg(unix)]
    #[test]
    fn app_bundles_are_single_artifacts_not_nested_packages() {
        let root = std::env::temp_dir().join(format!("liora-app-collector-{}", std::process::id()));
        fs::create_dir_all(root.join("Sample.ApP/Contents")).unwrap();
        fs::write(
            root.join("Sample.ApP/Contents/embedded.dmg"),
            b"not a package",
        )
        .unwrap();
        fs::write(root.join("Sample.dmg"), b"disk image").unwrap();
        let collect = |formats: &[PackageFormat]| {
            collect_package_artifacts(
                "sample",
                "1",
                Platform::Macos,
                "aarch64-apple-darwin",
                None,
                &root,
                formats,
            )
            .unwrap()
        };
        let artifacts = collect(&[PackageFormat::App, PackageFormat::Dmg]);
        assert_eq!(artifacts.len(), 2);
        let bundle = artifacts
            .iter()
            .find(|artifact| artifact.format == PackageFormat::App)
            .unwrap();
        assert_eq!(bundle.checksum.algorithm, "sha256-app-bundle-v1");
        let manifest = PackageManifest { artifacts };
        let checksums = manifest.checksums_txt().unwrap();
        assert!(!checksums.contains("Sample.ApP"));
        assert!(checksums.contains("Sample.dmg"));
        assert!(
            manifest
                .release_notes_markdown()
                .contains("sha256-app-bundle-v1")
        );
        assert_eq!(collect(&[PackageFormat::Dmg]).len(), 1);
        fs::write(root.join("fake.app"), b"not a directory").unwrap();
        for format in [PackageFormat::App, PackageFormat::Dmg] {
            assert!(
                collect_package_artifacts(
                    "sample",
                    "1",
                    Platform::Macos,
                    "target",
                    None,
                    &root,
                    &[format]
                )
                .is_err()
            );
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn manifest_serializes_artifact_fields() {
        let checksum = "a".repeat(64);
        let mut manifest = PackageManifest::default();
        manifest.push(PackageArtifact {
            app: "sample-app".into(),
            version: "0.1.0".into(),
            platform: Platform::Linux,
            target_triple: "x86_64-unknown-linux-gnu".into(),
            git_sha: Some("abc1234".into()),
            format: PackageFormat::AppImage,
            path: "target/packages/sample-app.AppImage".into(),
            checksum: Checksum {
                algorithm: "sha256",
                hex: "a".repeat(64),
            },
            signed: false,
        });

        let json = manifest.to_json_pretty();
        assert_eq!(
            json,
            "{\n  \"artifacts\": [\n    {\n      \"app\": \"sample-app\",\n      \"version\": \"0.1.0\",\n      \"platform\": \"linux\",\n      \"targetTriple\": \"x86_64-unknown-linux-gnu\",\n      \"gitSha\": \"abc1234\",\n      \"format\": \"appimage\",\n      \"path\": \"target/packages/sample-app.AppImage\",\n      \"checksum\": { \"algorithm\": \"sha256\", \"hex\": \"CHECKSUM\" },\n      \"signed\": false\n    }\n  ]\n}\n".replace("CHECKSUM", &checksum)
        );
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        let artifact = &parsed["artifacts"][0];
        assert_eq!(artifact["app"], "sample-app");
        assert_eq!(artifact["targetTriple"], "x86_64-unknown-linux-gnu");
        assert_eq!(artifact["gitSha"], "abc1234");
        assert_eq!(artifact["format"], "appimage");
        assert_eq!(artifact["signed"], false);
        assert!(
            manifest
                .checksums_txt()
                .unwrap()
                .contains(&format!("{checksum}  target/packages/sample-app.AppImage"))
        );
        let notes = manifest.release_notes_markdown();
        assert!(notes.contains("# Native package release"));
        assert!(notes.contains(&format!("SHA256: `{checksum}`")));
        assert!(notes.contains("Git: `abc1234`"));
        assert!(!notes.contains("\\n  Git"));
    }

    #[test]
    fn checksums_txt_rejects_malformed_sha256() {
        let manifest = PackageManifest {
            artifacts: vec![PackageArtifact {
                app: "sample-app".into(),
                version: "1".into(),
                platform: Platform::Linux,
                target_triple: "fixture".into(),
                git_sha: None,
                format: PackageFormat::AppImage,
                path: "sample.AppImage".into(),
                checksum: Checksum {
                    algorithm: "sha256",
                    hex: "not-a-sha256".into(),
                },
                signed: false,
            }],
        };

        assert_eq!(
            manifest.checksums_txt().unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
    }

    #[test]
    fn serializes_control_characters_as_valid_json_strings() {
        let controls: String = (0..=0x1f).filter_map(char::from_u32).collect();
        let special = format!("value{controls}\\\"");
        let algorithm = "sha\n\t\0\u{1f}\\\"";
        let manifest = PackageManifest {
            artifacts: vec![PackageArtifact {
                app: special.clone(),
                version: special.clone(),
                platform: Platform::Linux,
                target_triple: special.clone(),
                git_sha: Some(special.clone()),
                format: PackageFormat::AppImage,
                path: special.clone().into(),
                checksum: Checksum {
                    algorithm,
                    hex: special.clone(),
                },
                signed: false,
            }],
        };

        let json = manifest.to_json_pretty();
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        let artifact = &parsed["artifacts"][0];
        assert_eq!(artifact["app"].as_str(), Some(special.as_str()));
        assert_eq!(artifact["version"].as_str(), Some(special.as_str()));
        assert_eq!(artifact["targetTriple"].as_str(), Some(special.as_str()));
        assert_eq!(artifact["gitSha"].as_str(), Some(special.as_str()));
        assert_eq!(artifact["path"].as_str(), Some(special.as_str()));
        assert_eq!(artifact["checksum"]["algorithm"].as_str(), Some(algorithm));
        assert_eq!(artifact["checksum"]["hex"].as_str(), Some(special.as_str()));
    }

    #[test]
    fn collects_matching_package_artifacts() {
        let root = std::env::temp_dir().join(format!("liora-packager-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let artifact = root.join("sample-app_0.1.0_amd64.deb");
        fs::write(&artifact, b"deb").unwrap();
        fs::write(root.join("ignore.txt"), b"ignore").unwrap();
        fs::create_dir_all(root.join(".cargo-packager/deb/internal")).unwrap();
        fs::write(
            root.join(".cargo-packager/deb/internal/control.tar.gz"),
            b"internal",
        )
        .unwrap();

        let artifacts = collect_package_artifacts(
            "sample-app",
            "0.1.0",
            Platform::Linux,
            "x86_64-unknown-linux-gnu",
            None,
            &root,
            &[PackageFormat::Deb],
        )
        .unwrap();
        assert_eq!(artifacts.len(), 1);
        assert_eq!(artifacts[0].path, artifact);
        assert_eq!(artifacts[0].format, PackageFormat::Deb);
        assert_eq!(artifacts[0].target_triple, "x86_64-unknown-linux-gnu");
        assert_eq!(artifacts[0].git_sha, None);
        assert_eq!(artifacts[0].checksum.algorithm, "sha256");

        let _ = fs::remove_dir_all(&root);
    }
}
