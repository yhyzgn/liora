use std::{
    collections::BTreeMap,
    fs,
    io::ErrorKind,
    path::{Component, Path, PathBuf},
};

use liora_packager::{
    Checksum, PackageArtifact, PackageFormat, PackageManifest, Platform, sha256_app_bundle,
    sha256_file,
};
use serde_json::Value;

pub(super) fn record_cargo_packager_version(
    versions: &mut BTreeMap<PathBuf, String>,
    artifacts: &[PackageArtifact],
    version: &str,
) {
    for artifact in artifacts {
        if artifact.format.cargo_packager_format().is_some() {
            versions.insert(artifact.path.clone(), version.to_string());
        }
    }
}

// Keep build-tool metadata private: adding a PackageArtifact field breaks SDK struct literals.
pub(super) fn to_json_pretty(
    manifest: &PackageManifest,
    versions: &BTreeMap<PathBuf, String>,
) -> Result<String, String> {
    let mut json: Value = serde_json::from_str(&manifest.to_json_pretty())
        .map_err(|error| format!("invalid generated package manifest: {error}"))?;
    let records = json["artifacts"]
        .as_array_mut()
        .ok_or("missing generated artifacts")?;
    for (record, artifact) in records.iter_mut().zip(&manifest.artifacts) {
        record["cargoPackagerVersion"] = versions
            .get(&artifact.path)
            .map(|version| Value::String(version.clone()))
            .unwrap_or(Value::Null);
    }
    let mut text = serde_json::to_string_pretty(&json)
        .map_err(|error| format!("failed to serialize package manifest: {error}"))?;
    text.push('\n');
    Ok(text)
}

// Preserve provenance only while the recorded bytes still match the artifact.
pub(super) fn merge_existing(
    root: &Path,
    manifest: &mut PackageManifest,
    replaced_dirs: &[PathBuf],
    cargo_packager_versions: &mut BTreeMap<PathBuf, String>,
) -> Result<(), String> {
    let package_dir = root.join("target/packages");
    let path = package_dir.join("package-manifest.json");
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("failed to read {}: {error}", path.display())),
    };
    let mut previous: Value = serde_json::from_slice(&bytes)
        .map_err(|error| format!("invalid {}: {error}", path.display()))?;
    let artifacts = previous
        .get_mut("artifacts")
        .and_then(Value::as_array_mut)
        .ok_or_else(|| format!("invalid artifacts in {}", path.display()))?;
    let canonical_package_dir = fs::canonicalize(&package_dir)
        .map_err(|error| format!("failed to resolve {}: {error}", package_dir.display()))?;
    for value in artifacts.drain(..) {
        let (artifact, cargo_packager_version) = parse_artifact(value)
            .map_err(|error| format!("invalid {}: {error}", path.display()))?;
        if !artifact.path.starts_with(&package_dir)
            || artifact
                .path
                .components()
                .any(|part| part == Component::ParentDir)
        {
            return Err(format!(
                "package artifact outside {}: {}",
                package_dir.display(),
                artifact.path.display()
            ));
        }
        if replaced_dirs
            .iter()
            .any(|dir| artifact.path.starts_with(dir))
        {
            continue;
        }
        let metadata = match fs::symlink_metadata(&artifact.path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(error) => {
                return Err(format!(
                    "failed to inspect {}: {error}",
                    artifact.path.display()
                ));
            }
        };
        if !(if artifact.format == PackageFormat::App {
            metadata.is_dir()
        } else {
            metadata.is_file()
        }) {
            return Err(format!(
                "package artifact has wrong filesystem kind: {}",
                artifact.path.display()
            ));
        }
        let canonical_artifact = fs::canonicalize(&artifact.path)
            .map_err(|error| format!("failed to resolve {}: {error}", artifact.path.display()))?;
        if !canonical_artifact.starts_with(&canonical_package_dir) {
            return Err(format!(
                "package artifact resolves outside {}: {}",
                package_dir.display(),
                artifact.path.display()
            ));
        }
        let checksum = if artifact.format == PackageFormat::App {
            sha256_app_bundle(&canonical_artifact)
        } else {
            sha256_file(&canonical_artifact)
        }
        .map_err(|error| format!("failed to hash {}: {error}", artifact.path.display()))?;
        if checksum != artifact.checksum {
            return Err(format!(
                "package artifact changed since packaging: {}",
                artifact.path.display()
            ));
        }
        if let Some(version) = cargo_packager_version {
            cargo_packager_versions.insert(artifact.path.clone(), version);
        }
        manifest.push(artifact);
    }
    manifest
        .artifacts
        .sort_unstable_by(|left, right| left.path.cmp(&right.path));
    Ok(())
}

fn take_string(value: &mut Value, key: &str) -> Result<String, String> {
    match value.get_mut(key).map(Value::take) {
        Some(Value::String(text)) => Ok(text),
        _ => Err(format!("expected string field {key}")),
    }
}

fn parse_artifact(mut value: Value) -> Result<(PackageArtifact, Option<String>), String> {
    let platform = match take_string(&mut value, "platform")?.as_str() {
        "linux" => Platform::Linux,
        "macos" => Platform::Macos,
        "windows" => Platform::Windows,
        other => return Err(format!("unknown platform {other}")),
    };
    let git_sha = match value
        .get_mut("gitSha")
        .map(Value::take)
        .unwrap_or(Value::Null)
    {
        Value::Null => None,
        Value::String(sha) => Some(sha),
        _ => return Err("expected string or null gitSha".into()),
    };
    let cargo_packager_version = match value
        .get_mut("cargoPackagerVersion")
        .map(Value::take)
        .unwrap_or(Value::Null)
    {
        Value::Null => None,
        Value::String(version) => Some(version),
        _ => return Err("expected string or null cargoPackagerVersion".into()),
    };
    let format: PackageFormat = take_string(&mut value, "format")?.parse()?;
    let algorithm = if format == PackageFormat::App {
        "sha256-app-bundle-v1"
    } else {
        "sha256"
    };
    let checksum = value.get_mut("checksum").ok_or("missing checksum")?;
    if take_string(checksum, "algorithm")? != algorithm {
        return Err("unsupported checksum algorithm".into());
    }
    let hex = take_string(checksum, "hex")?;
    if hex.len() != 64 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("invalid SHA-256 digest".into());
    }
    let artifact = PackageArtifact {
        app: take_string(&mut value, "app")?,
        version: take_string(&mut value, "version")?,
        platform,
        target_triple: take_string(&mut value, "targetTriple")?,
        git_sha,
        format,
        path: take_string(&mut value, "path")?.into(),
        checksum: Checksum { algorithm, hex },
        signed: value["signed"].as_bool().ok_or("expected boolean signed")?,
    };
    Ok((artifact, cargo_packager_version))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn retains_app_bundles_only_with_matching_kind_algorithm_and_digest() {
        let root =
            std::env::temp_dir().join(format!("liora-retained-bundle-{}", std::process::id()));
        let package_dir = root.join("target/packages");
        let bundle = package_dir.join("sample/macos/with-fonts/Sample.app");
        fs::create_dir_all(bundle.join("Contents")).unwrap();
        fs::write(bundle.join("Contents/Info.plist"), b"plist").unwrap();
        let artifact = PackageArtifact {
            app: "sample".into(),
            version: "old-version".into(),
            platform: Platform::Macos,
            target_triple: "old-target".into(),
            git_sha: Some("old-source".into()),
            format: liora_packager::PackageFormat::App,
            path: bundle.clone(),
            checksum: liora_packager::sha256_app_bundle(&bundle).unwrap(),
            signed: true,
        };
        let stored = PackageManifest {
            artifacts: vec![artifact.clone()],
        }
        .to_json_pretty();
        let path = package_dir.join("package-manifest.json");
        fs::write(&path, &stored).unwrap();
        let mut retained = PackageManifest::default();
        merge_existing(&root, &mut retained, &[], &mut BTreeMap::new()).unwrap();
        assert_eq!(retained.artifacts, vec![artifact]);
        for invalid in [
            stored.replace("sha256-app-bundle-v1", "sha256"),
            stored.replace("sha256-app-bundle-v1", "sha256-app-bundle-v2"),
            stored.replace("\"format\": \"app\"", "\"format\": \"dmg\""),
        ] {
            fs::write(&path, invalid).unwrap();
            assert!(
                merge_existing(
                    &root,
                    &mut PackageManifest::default(),
                    &[],
                    &mut BTreeMap::new(),
                )
                .is_err()
            );
        }
        fs::write(&path, &stored).unwrap();
        fs::write(bundle.join("Contents/Info.plist"), b"changed").unwrap();
        let error = merge_existing(
            &root,
            &mut PackageManifest::default(),
            &[],
            &mut BTreeMap::new(),
        )
        .unwrap_err();
        assert!(error.contains("changed since packaging"), "{error}");
        fs::remove_dir_all(&bundle).unwrap();
        fs::write(&bundle, b"not a directory").unwrap();
        assert!(
            merge_existing(
                &root,
                &mut PackageManifest::default(),
                &[],
                &mut BTreeMap::new(),
            )
            .is_err()
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn cargo_packager_provenance_excludes_supplemental_artifacts() {
        let root =
            std::env::temp_dir().join(format!("liora-backend-provenance-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        for name in ["gallery.deb", "gallery.rpm", "gallery.tar.gz"] {
            fs::write(root.join(name), name).unwrap();
        }
        let artifacts = liora_packager::collect_package_artifacts(
            "liora-gallery",
            "1.2.3",
            Platform::Linux,
            "original-target",
            None,
            &root,
            &[
                liora_packager::PackageFormat::Deb,
                liora_packager::PackageFormat::Rpm,
                liora_packager::PackageFormat::TarGz,
            ],
        )
        .unwrap();
        let mut versions = BTreeMap::new();
        record_cargo_packager_version(&mut versions, &artifacts, "0.11.8");
        let manifest = PackageManifest { artifacts };
        let json: Value =
            serde_json::from_str(&to_json_pretty(&manifest, &versions).unwrap()).unwrap();
        assert_eq!(json["artifacts"].as_array().unwrap().len(), 3);
        for record in json["artifacts"].as_array().unwrap() {
            if record["format"] == "deb" {
                assert_eq!(record["cargoPackagerVersion"], "0.11.8");
            } else {
                assert_eq!(record["cargoPackagerVersion"], Value::Null);
            }
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn cargo_packager_provenance_roundtrips_actual_version_and_accepts_legacy_records() {
        let record = serde_json::json!({
            "app": "liora-gallery", "version": "1.2.3", "platform": "windows",
            "targetTriple": "original-target", "gitSha": "original-source",
            "cargoPackagerVersion": "0.11.8",
            "format": "nsis", "path": "package path/字体.exe",
            "checksum": {"algorithm": "sha256", "hex": "a".repeat(64)},
            "signed": false
        });
        for version in [
            Some(Value::String("0.11.8".into())),
            Some(Value::Null),
            None,
        ] {
            let mut stored = record.clone();
            match &version {
                Some(version) => stored["cargoPackagerVersion"] = version.clone(),
                None => {
                    stored
                        .as_object_mut()
                        .unwrap()
                        .remove("cargoPackagerVersion");
                }
            }
            let (artifact, observed_version) = parse_artifact(stored).unwrap();
            let mut versions = BTreeMap::new();
            if let Some(observed_version) = observed_version {
                versions.insert(artifact.path.clone(), observed_version);
            }
            let manifest = PackageManifest {
                artifacts: vec![artifact],
            };
            let serialized: Value =
                serde_json::from_str(&to_json_pretty(&manifest, &versions).unwrap()).unwrap();
            assert_eq!(
                serialized["artifacts"][0]["cargoPackagerVersion"],
                version.unwrap_or(Value::Null)
            );
        }
        let mut invalid = record;
        invalid["cargoPackagerVersion"] = Value::Bool(true);
        assert!(parse_artifact(invalid).is_err());
    }

    #[test]
    fn stored_records_preserve_platform_and_nullable_provenance() {
        for platform in ["linux", "macos", "windows"] {
            for git_sha in [Value::Null, Value::String("original-source".into())] {
                let record = serde_json::json!({
                    "app": "liora-gallery", "version": "1.2.3", "platform": platform,
                    "targetTriple": "original-target", "gitSha": git_sha,
                    "format": "rpm", "path": "package path/字体.rpm",
                    "checksum": {"algorithm": "sha256", "hex": "a".repeat(64)},
                    "signed": true
                });
                let (artifact, _) = parse_artifact(record).unwrap();
                assert_eq!(artifact.platform.as_str(), platform);
                assert_eq!(artifact.git_sha.as_deref(), git_sha.as_str());
                assert_eq!(artifact.path, Path::new("package path/字体.rpm"));
                assert!(artifact.signed);
            }
        }
    }

    #[test]
    fn malformed_stored_records_return_errors_instead_of_panicking() {
        for record in [
            Value::Null,
            Value::Bool(true),
            serde_json::json!([]),
            serde_json::json!({"platform": 3}),
            serde_json::json!({"platform": "linux", "checksum": false}),
            serde_json::json!({"platform": "linux", "checksum": {"algorithm": "md5"}}),
            serde_json::json!({"platform": "linux", "checksum": {"algorithm": "sha256", "hex": "invalid"}}),
        ] {
            assert!(parse_artifact(record).is_err());
        }
    }

    #[cfg(unix)]
    #[test]
    fn retained_artifact_cannot_escape_through_symlinked_parent() {
        use std::os::unix::fs::symlink;

        let root =
            std::env::temp_dir().join(format!("liora-manifest-symlink-{}", std::process::id()));
        let package_dir = root.join("target/packages");
        let outside_dir = root.join("outside");
        fs::create_dir_all(&package_dir).unwrap();
        fs::create_dir_all(&outside_dir).unwrap();
        let outside_file = outside_dir.join("artifact.rpm");
        fs::write(&outside_file, "outside package").unwrap();
        symlink(&outside_dir, package_dir.join("linked")).unwrap();
        let artifact = PackageArtifact {
            app: "liora-gallery".into(),
            version: "1.2.3".into(),
            platform: Platform::Linux,
            target_triple: "x86_64-unknown-linux-gnu".into(),
            git_sha: None,
            format: liora_packager::PackageFormat::Rpm,
            path: package_dir.join("linked/artifact.rpm"),
            checksum: sha256_file(&outside_file).unwrap(),
            signed: false,
        };
        fs::write(
            package_dir.join("package-manifest.json"),
            PackageManifest {
                artifacts: vec![artifact],
            }
            .to_json_pretty(),
        )
        .unwrap();

        let error = merge_existing(
            &root,
            &mut PackageManifest::default(),
            &[],
            &mut BTreeMap::new(),
        )
        .unwrap_err();
        assert!(error.contains("resolves outside"), "{error}");
        fs::remove_dir_all(root).unwrap();
    }
}
