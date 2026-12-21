//! Reusable GitHub Release updater primitives for native Rust applications.
//!
//! `liora-updater` exposes generic update primitives (`Updater`, `AssetSelector`,
//! `UpdateRequest`, `PreparedUpdate`) that any application can configure for its
//! own GitHub repository, cache directory, and asset naming convention.
//!
//! The crate checks GitHub Releases, selects a platform asset, downloads it into
//! caller-controlled storage, verifies it against `SHA256SUMS.txt`,
//! and returns an explicit install plan. It never performs privileged or
//! system-wide installation as part of update checks or downloads.

mod cache;
mod http;
#[cfg(test)]
mod http_tests;
pub use cache::private_update_cache_dir;

use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    cmp::Ordering,
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io::{self, BufReader, Read, Write},
    path::{Path, PathBuf},
    process::{Command, ExitStatus},
    sync::atomic::{AtomicU64, Ordering as AtomicOrdering},
    time::Duration,
};

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use thiserror::Error;

/// Default GitHub REST API base URL used when no custom endpoint is configured.
pub const DEFAULT_API_BASE: &str = "https://api.github.com";
/// Stable checksums asset constant used by the liora updater API.
pub const CHECKSUMS_ASSET: &str = "SHA256SUMS.txt";
const DEFAULT_USER_AGENT: &str = concat!("liora-updater/", env!("CARGO_PKG_VERSION"));

/// Common desktop platforms encoded in release asset names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Platform {
    /// Targets Linux x86_64 release assets.
    LinuxX64,
    /// Targets macOS Apple Silicon release assets.
    MacosArm64,
    /// Targets Windows x86_64 release assets.
    WindowsX64,
}

impl Platform {
    /// Returns the platform or environment value for the current target.
    pub fn current() -> Option<Self> {
        match (std::env::consts::OS, std::env::consts::ARCH) {
            ("linux", "x86_64") => Some(Self::LinuxX64),
            ("macos", "aarch64") => Some(Self::MacosArm64),
            ("windows", "x86_64") => Some(Self::WindowsX64),
            _ => None,
        }
    }

    /// Asset-name fragment used by the default release package convention.
    pub fn asset_fragment(self) -> &'static str {
        match self {
            Self::LinuxX64 => "linux-x64",
            Self::MacosArm64 => "macos-arm64",
            Self::WindowsX64 => "windows-x64",
        }
    }

    /// Returns the operating-system fragment used in release asset names.
    pub fn os_name(self) -> &'static str {
        match self {
            Self::LinuxX64 => "linux",
            Self::MacosArm64 => "macos",
            Self::WindowsX64 => "windows",
        }
    }
}

/// Preferred asset style for a selected app/platform.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AssetKind {
    /// Raw executable release asset.
    RawExecutable,
    /// Platform installer/package asset where available.
    Installer,
    /// Portable archive such as `.tar.gz`.
    PortableArchive,
}

/// A GitHub release asset relevant to updates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseAsset {
    /// Display name shown to users for this item.
    pub name: String,
    /// Direct GitHub asset download URL.
    pub download_url: String,
    /// Required file size in bytes reported by GitHub release metadata.
    /// Downloads enforce this exact length; zero means an empty file, not unknown.
    /// `u64::MAX` is rejected because the extra-byte overrun probe would overflow.
    pub size: u64,
}

/// A GitHub release with parsed assets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    /// Git tag that identifies the release.
    pub tag: String,
    /// Display name shown to users for this item.
    pub name: Option<String>,
    /// Whether the GitHub release is marked as a prerelease.
    pub prerelease: bool,
    /// Whether the GitHub release is still a draft.
    pub draft: bool,
    /// Assets attached to the GitHub release.
    pub assets: Vec<ReleaseAsset>,
}

impl Release {
    /// Returns the release tag stripped of the leading `v` prefix when present.
    pub fn version(&self) -> Option<Version> {
        Version::parse_tag(&self.tag)
    }

    /// Finds the default checksum manifest asset attached to a release.
    pub fn checksum_asset(&self) -> Option<&ReleaseAsset> {
        self.checksum_asset_named(CHECKSUMS_ASSET)
    }

    /// Finds a checksum manifest asset by exact file name.
    pub fn checksum_asset_named(&self, name: &str) -> Option<&ReleaseAsset> {
        self.assets.iter().find(|asset| asset.name == name)
    }
}

/// Minimal semver-ish `vX.Y.Z` version used by release tags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Version {
    /// Major semantic-version component.
    pub major: u64,
    /// Minor semantic-version component.
    pub minor: u64,
    /// Patch semantic-version component.
    pub patch: u64,
}

impl Version {
    /// Parses a `vMAJOR.MINOR.PATCH` release tag into comparable version parts.
    pub fn parse_tag(tag: &str) -> Option<Self> {
        let version = tag.strip_prefix('v').unwrap_or(tag);
        let core = version
            .split_once(['-', '+'])
            .map_or(version, |(core, _)| core);
        let mut parts = core.split('.');
        let major = parts.next()?.parse().ok()?;
        let minor = parts.next()?.parse().ok()?;
        let patch = parts.next()?.parse().ok()?;
        if parts.next().is_some() {
            return None;
        }
        Some(Self {
            major,
            minor,
            patch,
        })
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch).cmp(&(other.major, other.minor, other.patch))
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Compare release tags by SemVer precedence, ignoring build metadata.
/// Tags may have a leading `v`. Invalid tags sort before valid tags and
/// are compared lexically with each other.
pub fn compare_release_tags(left: &str, right: &str) -> Ordering {
    fn parse(tag: &str) -> Result<semver::Version, semver::Error> {
        semver::Version::parse(tag.strip_prefix('v').unwrap_or(tag))
    }

    match (parse(left), parse(right)) {
        (Ok(left), Ok(right)) => left.cmp_precedence(&right),
        (Ok(_), Err(_)) => Ordering::Greater,
        (Err(_), Ok(_)) => Ordering::Less,
        (Err(_), Err(_)) => left.cmp(right),
    }
}

/// Parsed SHA256SUMS.txt entries keyed by release asset filename.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChecksumManifest {
    entries: BTreeMap<String, String>,
}

impl ChecksumManifest {
    /// Parses SHA-256 rows without splitting or trimming their asset filenames.
    pub fn parse(input: &str) -> Self {
        let mut entries = BTreeMap::new();
        for line in input.lines() {
            let line = line.trim_start();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((hex, name)) = line.split_once(char::is_whitespace) else {
                continue;
            };
            if hex.len() != 64 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                continue;
            }
            let name = name
                .strip_prefix(' ')
                .or_else(|| name.strip_prefix('*'))
                .unwrap_or(name);
            if name.is_empty() {
                continue;
            }
            entries.insert(name.to_string(), hex.to_ascii_lowercase());
        }
        Self { entries }
    }

    /// Returns the expected SHA-256 digest for a named asset.
    pub fn expected_sha256(&self, name: &str) -> Option<&str> {
        self.entries.get(name).map(String::as_str)
    }

    /// Returns whether this collection or manifest contains no entries.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// Generic asset selector for an application's release naming convention.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetSelector {
    name_prefix: Option<String>,
    platform_fragment: Option<String>,
    kind_priority: Vec<AssetKind>,
}

impl AssetSelector {
    /// Create a selector with the common preference order:
    /// installer/package, portable archive, raw executable.
    pub fn new() -> Self {
        Self {
            name_prefix: None,
            platform_fragment: None,
            kind_priority: vec![
                AssetKind::Installer,
                AssetKind::PortableArchive,
                AssetKind::RawExecutable,
            ],
        }
    }

    /// Create a selector matching a conventional `app-platform` asset scheme.
    pub fn for_platform(platform: Platform) -> Self {
        Self::new().matching_platform(platform)
    }

    /// Returns true when an asset name matches the configured app prefix.
    pub fn matching_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.name_prefix = Some(prefix.into());
        self
    }

    /// Returns true when an asset name targets the configured platform.
    pub fn matching_platform(mut self, platform: Platform) -> Self {
        self.platform_fragment = Some(platform.asset_fragment().to_string());
        self
    }

    /// Use a custom platform/name fragment when your release assets do not use
    /// the default `linux-x64`, `macos-arm64`, `windows-x64` convention.
    pub fn matching_platform_fragment(mut self, fragment: impl Into<String>) -> Self {
        self.platform_fragment = Some(fragment.into());
        self
    }

    /// Replace the asset-kind priority order. Empty input means "match any kind".
    pub fn kind_priority<I>(mut self, kinds: I) -> Self
    where
        I: IntoIterator<Item = AssetKind>,
    {
        self.kind_priority = dedupe_kinds(kinds);
        self
    }

    /// Returns the app-specific file-name prefix preferred by this selector.
    pub fn name_prefix(&self) -> Option<&str> {
        self.name_prefix.as_deref()
    }

    /// Returns the platform-specific name fragment preferred by this selector.
    pub fn platform_fragment(&self) -> Option<&str> {
        self.platform_fragment.as_deref()
    }

    /// Returns asset kinds in preferred selection order.
    pub fn kind_priority_order(&self) -> &[AssetKind] {
        &self.kind_priority
    }

    fn matches_name(&self, asset: &ReleaseAsset) -> bool {
        self.name_prefix
            .as_ref()
            .is_none_or(|prefix| asset.name.starts_with(prefix))
            && self
                .platform_fragment
                .as_ref()
                .is_none_or(|fragment| asset.name.contains(fragment))
    }
}

impl Default for AssetSelector {
    fn default() -> Self {
        Self::new()
    }
}

/// A full update request for one application.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateRequest {
    /// Application name prefix used when selecting release assets.
    pub app_name: String,
    /// Currently installed release tag used for update comparison.
    pub current_tag: String,
    /// Whether prerelease GitHub releases are eligible update candidates.
    pub include_prerelease: bool,
    /// Platform targeted by this package, artifact, or update plan.
    pub platform: Platform,
    /// Asset-selection strategy used to choose the downloadable artifact.
    pub selector: AssetSelector,
    /// Directory used to store downloaded release assets.
    pub cache_dir: PathBuf,
}

impl UpdateRequest {
    /// Creates `UpdateRequest` with default theme-driven styling and no optional callbacks attached.
    pub fn new(
        app_name: impl Into<String>,
        current_tag: impl Into<String>,
        platform: Platform,
        cache_dir: impl Into<PathBuf>,
    ) -> Self {
        let app_name = app_name.into();
        Self {
            selector: AssetSelector::for_platform(platform).matching_prefix(app_name.clone()),
            app_name,
            current_tag: current_tag.into(),
            include_prerelease: false,
            platform,
            cache_dir: cache_dir.into(),
        }
    }

    /// Configures whether prerelease GitHub releases may be selected.
    pub fn include_prerelease(mut self, include_prerelease: bool) -> Self {
        self.include_prerelease = include_prerelease;
        self
    }

    /// Replaces the asset-selection policy for this update request.
    pub fn selector(mut self, selector: AssetSelector) -> Self {
        self.selector = selector;
        self
    }
}

/// A downloaded, verified update ready for a visible install action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreparedUpdate {
    /// GitHub release metadata returned by the updater.
    pub release: Release,
    /// Selected release asset metadata.
    pub asset: ReleaseAsset,
    /// Local path of the downloaded release asset.
    pub asset_path: PathBuf,
    /// Installation plan derived from the selected release asset.
    pub install_plan: InstallPlan,
}

impl PreparedUpdate {
    /// Returns the selected release tag for this update result.
    pub fn release_tag(&self) -> &str {
        &self.release.tag
    }
}

/// An explicitly caller-owned installation plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallPlan {
    /// Application name prefix used when selecting release assets.
    pub app_name: String,
    /// Platform targeted by this package, artifact, or update plan.
    pub platform: Platform,
    /// Class of artifact selected for installation.
    pub asset_kind: AssetKind,
    /// File name of the selected release asset.
    pub asset_name: String,
    /// Local path of the downloaded release asset.
    pub asset_path: PathBuf,
    /// Installation action chosen for the artifact.
    pub action: InstallAction,
    /// Human-readable notes explaining installation behavior or limitations.
    pub notes: Vec<String>,
}

impl InstallPlan {
    /// Execute installer-style plans with `std::process::Command`.
    ///
    /// This method explicitly dispatches the plan's caller-owned action.
    /// [`build_install_plan`] creates launch actions only for platform-matched
    /// AppImage, DMG, setup EXE, and MSI assets. Other assets remain manual.
    pub fn install(&self) -> Result<InstallOutcome, UpdaterError> {
        let mut command = self.action.command()?;
        let status = command.status()?;
        Ok(InstallOutcome { status })
    }
}

#[derive(Debug)]
/// Exit status returned after executing an installer-style update action.
pub struct InstallOutcome {
    /// Current lifecycle status shown by this item.
    pub status: ExitStatus,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Executable, system-open, or manual action required to install an update asset.
pub enum InstallAction {
    /// Runs a downloaded executable installer directly.
    RunExecutable {
        /// Executable path to launch for installer-style assets.
        program: PathBuf,
        /// Command-line arguments passed to the executable.
        args: Vec<String>,
    },
    /// Opens an installer asset with the platform system opener.
    OpenWithSystem {
        /// System opener command used for platform-native installer assets.
        program: String,
        /// Command-line arguments passed to the opener command.
        args: Vec<String>,
    },
    /// Reports that the caller must guide the user through a manual install step.
    Manual {
        /// Human-readable explanation of the manual installation step.
        description: String,
    },
}

impl InstallAction {
    fn command(&self) -> Result<Command, UpdaterError> {
        match self {
            Self::RunExecutable { program, args } => {
                let mut command = Command::new(program);
                command.args(args);
                Ok(command)
            }
            Self::OpenWithSystem { program, args } => {
                let mut command = Command::new(program);
                command.args(args);
                Ok(command)
            }
            Self::Manual { description } => Err(UpdaterError::ManualInstall(description.clone())),
        }
    }
}

/// GitHub-backed updater client.
#[derive(Debug, Clone)]
pub struct Updater {
    owner: String,
    repo: String,
    api_base: String,
    user_agent: String,
    timeout: Duration,
    checksum_asset_name: String,
}

impl Updater {
    /// Creates `Updater` initialized from the supplied owner, and repo.
    pub fn new(owner: impl Into<String>, repo: impl Into<String>) -> Self {
        Self {
            owner: owner.into(),
            repo: repo.into(),
            api_base: DEFAULT_API_BASE.to_string(),
            user_agent: DEFAULT_USER_AGENT.to_string(),
            timeout: Duration::from_secs(30),
            checksum_asset_name: CHECKSUMS_ASSET.to_string(),
        }
    }

    /// Sets the api base value used by the component.
    pub fn with_api_base(mut self, api_base: impl Into<String>) -> Self {
        self.api_base = api_base.into();
        self
    }

    /// Sets the user agent value used by the component.
    pub fn with_user_agent(mut self, user_agent: impl Into<String>) -> Self {
        self.user_agent = user_agent.into();
        self
    }

    /// Sets the timeout value used by the component.
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Override the release asset that stores SHA-256 checksums.
    ///
    /// The default is `SHA256SUMS.txt`, but applications can use names such as
    /// `checksums.txt` or `sha256.txt` if their release pipeline emits those.
    pub fn with_checksum_asset_name(mut self, checksum_asset_name: impl Into<String>) -> Self {
        self.checksum_asset_name = checksum_asset_name.into();
        self
    }

    /// Fetches GitHub releases for the configured owner and repository.
    pub fn releases(&self) -> Result<Vec<Release>, UpdaterError> {
        let url = format!(
            "{}/repos/{}/{}/releases",
            self.api_base.trim_end_matches('/'),
            self.owner,
            self.repo
        );
        let response = self.get_text(&url)?;
        let releases: Vec<GithubRelease> = serde_json::from_str(&response)?;
        Ok(releases.into_iter().map(Release::from).collect())
    }

    /// Returns the newest eligible release according to the update request policy.
    pub fn latest_release(
        &self,
        include_prerelease: bool,
    ) -> Result<Option<Release>, UpdaterError> {
        let mut releases = self.releases()?;
        releases.retain(|release| !release.draft && (include_prerelease || !release.prerelease));
        releases.sort_by(|left, right| compare_release_tags(&right.tag, &left.tag));
        Ok(releases.into_iter().next())
    }

    /// Checks whether a newer eligible release and matching asset are available.
    pub fn update_available(
        &self,
        current_tag: &str,
        include_prerelease: bool,
    ) -> Result<Option<Release>, UpdaterError> {
        let Some(latest) = self.latest_release(include_prerelease)? else {
            return Ok(None);
        };
        if compare_release_tags(&latest.tag, current_tag).is_gt() {
            Ok(Some(latest))
        } else {
            Ok(None)
        }
    }

    /// Check, select, download, verify, and plan an update for one app.
    pub fn prepare_update(
        &self,
        request: &UpdateRequest,
    ) -> Result<Option<PreparedUpdate>, UpdaterError> {
        let Some(release) =
            self.update_available(&request.current_tag, request.include_prerelease)?
        else {
            return Ok(None);
        };
        let asset = select_asset_with(&release, &request.selector).ok_or_else(|| {
            UpdaterError::NoMatchingAsset {
                release: release.tag.clone(),
                selector: format!("{:?}", request.selector),
            }
        })?;
        let asset_path = self.download_verified_asset(&release, &asset, &request.cache_dir)?;
        let install_plan = build_install_plan(
            request.app_name.clone(),
            request.platform,
            &asset,
            asset_path.clone(),
        );
        Ok(Some(PreparedUpdate {
            release,
            asset,
            asset_path,
            install_plan,
        }))
    }

    /// Downloads the selected asset and verifies it against the release checksum manifest.
    ///
    /// The body must match `asset.size` exactly, including zero. At most that many
    /// bytes plus one are read; `u64::MAX` returns an I/O `InvalidData` error.
    /// Agreement with a downloaded checksum does not establish independent
    /// publisher trust.
    ///
    /// The caller must control the cache directory and its resolved ancestors,
    /// preventing untrusted concurrent modification through download and launch.
    /// Use `private_update_cache_dir` to establish a protected per-user cache.
    /// This raw-path API does not make an arbitrary shared directory race-safe.
    /// A verified same-directory staging file replaces a same-name asset using
    /// OS rename semantics; failures clean staging without deleting the destination.
    pub fn download_verified_asset(
        &self,
        release: &Release,
        asset: &ReleaseAsset,
        destination_dir: &Path,
    ) -> Result<PathBuf, UpdaterError> {
        fs::create_dir_all(destination_dir)?;
        let checksums = release
            .checksum_asset_named(&self.checksum_asset_name)
            .ok_or_else(|| UpdaterError::MissingChecksumAsset(self.checksum_asset_name.clone()))?;
        let checksum_text = self.get_text(&checksums.download_url)?;
        let manifest = ChecksumManifest::parse(&checksum_text);
        let expected = manifest
            .expected_sha256(&asset.name)
            .ok_or_else(|| UpdaterError::MissingChecksumEntry(asset.name.clone()))?;

        stage_verified_asset(asset, destination_dir, expected, || {
            Ok(self.get(&asset.download_url)?.into_body().into_reader())
        })
    }
}

fn stage_verified_asset<R: Read>(
    asset: &ReleaseAsset,
    destination_dir: &Path,
    expected: &str,
    open_response: impl FnOnce() -> Result<R, UpdaterError>,
) -> Result<PathBuf, UpdaterError> {
    let destination = destination_dir.join(safe_asset_filename(&asset.name));
    let (staging, mut file) = create_staging_file(destination_dir)?;
    let result = (|| {
        let limit = asset.size.checked_add(1).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "declared artifact size is too large",
            )
        })?;
        let response = open_response()?;
        let actual_size = io::copy(&mut response.take(limit), &mut file)?;
        if actual_size != asset.size {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "artifact length mismatch for {}: expected {} bytes, read {actual_size}",
                    asset.name, asset.size
                ),
            )
            .into());
        }
        file.flush()?;

        let actual = sha256_file(&staging)?;
        if actual != expected {
            return Err(UpdaterError::ChecksumMismatch {
                asset: asset.name.clone(),
                expected: expected.to_owned(),
                actual,
            });
        }

        #[cfg(unix)]
        if asset.name.ends_with(".AppImage") {
            let mut permissions = file.metadata()?.permissions();
            permissions.set_mode(permissions.mode() | 0o100);
            file.set_permissions(permissions)?;
        }
        Ok(())
    })();
    drop(file);

    if let Err(error) = result {
        remove_staging_file(&staging)?;
        return Err(error);
    }
    if let Err(error) = fs::rename(&staging, &destination) {
        remove_staging_file(&staging)?;
        return Err(error.into());
    }
    Ok(destination)
}

static NEXT_STAGING_ID: AtomicU64 = AtomicU64::new(0);

fn create_staging_file(directory: &Path) -> io::Result<(PathBuf, File)> {
    const ATTEMPTS: usize = 16;
    for _ in 0..ATTEMPTS {
        let id = NEXT_STAGING_ID.fetch_add(1, AtomicOrdering::Relaxed);
        let path = directory.join(format!(".liora-update-{}-{id}.part", std::process::id()));
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        match options.open(&path) {
            Ok(file) => return Ok((path, file)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "could not allocate a unique update staging file",
    ))
}

fn remove_staging_file(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

/// Select the best release asset using a generic selector.
pub fn select_asset_with(release: &Release, selector: &AssetSelector) -> Option<ReleaseAsset> {
    if selector.kind_priority.is_empty() {
        return release
            .assets
            .iter()
            .find(|asset| selector.matches_name(asset))
            .cloned();
    }

    selector.kind_priority.iter().find_map(|kind| {
        release
            .assets
            .iter()
            .filter(|asset| selector.matches_name(asset))
            .find(|asset| asset_matches_kind(&asset.name, *kind))
            .cloned()
    })
}

/// Build an install plan for a downloaded and verified release asset.
pub fn build_install_plan(
    app_name: impl Into<String>,
    platform: Platform,
    asset: &ReleaseAsset,
    asset_path: impl Into<PathBuf>,
) -> InstallPlan {
    let asset_path = asset_path.into();
    let asset_kind = classify_asset_kind(&asset.name);
    let (action, notes) = if matches!(
        asset_path.components().next(),
        Some(std::path::Component::Normal(_))
    ) {
        install_action(
            platform,
            asset_kind,
            &Path::new(".").join(&asset_path),
            &asset.name,
        )
    } else {
        install_action(platform, asset_kind, &asset_path, &asset.name)
    };
    InstallPlan {
        app_name: app_name.into(),
        platform,
        asset_kind,
        asset_name: asset.name.clone(),
        asset_path,
        action,
        notes,
    }
}

fn dedupe_kinds<I>(kinds: I) -> Vec<AssetKind>
where
    I: IntoIterator<Item = AssetKind>,
{
    let mut deduped = Vec::new();
    for kind in kinds {
        if !deduped.contains(&kind) {
            deduped.push(kind);
        }
    }
    deduped
}

fn asset_matches_kind(name: &str, kind: AssetKind) -> bool {
    match kind {
        AssetKind::RawExecutable => {
            !(name.ends_with(".AppImage")
                || name.ends_with(".deb")
                || name.ends_with(".rpm")
                || name.ends_with(".tar.gz")
                || name.ends_with(".dmg")
                || name.ends_with(".msi")
                || name.ends_with("-setup.exe"))
        }
        AssetKind::Installer => {
            name.ends_with(".AppImage")
                || name.ends_with(".deb")
                || name.ends_with(".rpm")
                || name.ends_with(".dmg")
                || name.ends_with(".msi")
                || name.ends_with("-setup.exe")
        }
        AssetKind::PortableArchive => name.ends_with(".tar.gz"),
    }
}

fn classify_asset_kind(name: &str) -> AssetKind {
    if name.ends_with(".tar.gz") {
        AssetKind::PortableArchive
    } else if asset_matches_kind(name, AssetKind::Installer) {
        AssetKind::Installer
    } else {
        AssetKind::RawExecutable
    }
}

fn install_action(
    platform: Platform,
    kind: AssetKind,
    path: &Path,
    name: &str,
) -> (InstallAction, Vec<String>) {
    match (platform, kind) {
        (_, AssetKind::RawExecutable) => (
            InstallAction::Manual {
                description: format!(
                    "{} is a raw executable. The caller should place it in an application-specific location and mark it executable if needed.",
                    name
                ),
            },
            vec!["No privileged installation is performed automatically.".to_string()],
        ),
        (Platform::LinuxX64, AssetKind::PortableArchive) => (
            InstallAction::Manual {
                description: format!(
                    "{} is a portable archive. Extract it to a caller-selected application directory.",
                    name
                ),
            },
            vec!["Archive extraction target should be chosen by the application/user.".to_string()],
        ),
        (Platform::LinuxX64, AssetKind::Installer) if name.ends_with(".AppImage") => (
            InstallAction::RunExecutable {
                program: path.to_path_buf(),
                args: Vec::new(),
            },
            vec!["Runs the AppImage directly; package installation is not attempted.".to_string()],
        ),
        (_, AssetKind::Installer) if name.ends_with(".rpm") => (
            InstallAction::Manual {
                description: format!(
                    "{} requires a signed RPM and a trusted publisher key before installation with dnf, zypper, or rpm.",
                    name
                ),
            },
            vec![
                "Verify the publisher's OpenPGP fingerprint independently before explicitly importing its public key with sudo rpm --import <key>.".to_string(),
                "Require a valid signature: rpmkeys --define '_pkgverify_level all' --checksig <package.rpm>. SHA-256 verification alone does not establish publisher trust.".to_string(),
                "Fedora/RHEL: sudo dnf --setopt=localpkg_gpgcheck=1 install ./<package.rpm>. openSUSE/SLES: sudo zypper install ./<package.rpm>. Installation and key trust remain caller-owned; do not auto-sign downloaded packages or disable signature checks.".to_string(),
            ],
        ),
        (Platform::LinuxX64, AssetKind::Installer) if name.ends_with(".deb") => (
            InstallAction::Manual {
                description: format!("{name} requires a package manager such as apt or a graphical installer."),
            },
            vec!["Package-manager installs may require privileges and must be initiated by the caller.".to_string()],
        ),
        (Platform::MacosArm64, AssetKind::Installer) if name.ends_with(".dmg") => (
            InstallAction::OpenWithSystem {
                program: "open".to_string(),
                args: vec![path.display().to_string()],
            },
            vec!["Opens the disk image; the user/caller completes app placement.".to_string()],
        ),
        (Platform::WindowsX64, AssetKind::Installer) if name.ends_with(".msi") => (
            InstallAction::OpenWithSystem {
                program: "msiexec".to_string(),
                args: vec!["/i".to_string(), path.display().to_string()],
            },
            vec!["Starts Windows Installer; elevation prompts remain under OS/user control.".to_string()],
        ),
        (Platform::WindowsX64, AssetKind::Installer) if name.ends_with("-setup.exe") => (
            InstallAction::RunExecutable {
                program: path.to_path_buf(),
                args: Vec::new(),
            },
            vec!["Starts the installer executable; elevation prompts remain under OS/user control.".to_string()],
        ),
        (_, AssetKind::Installer) => (
            InstallAction::Manual {
                description: format!("{name} is not a supported installer for {}.", platform.os_name()),
            },
            Vec::new(),
        ),
        (_, AssetKind::PortableArchive) => (
            InstallAction::Manual {
                description: format!("{} should be unpacked by the caller.", name),
            },
            vec!["Portable archive handling is caller-owned.".to_string()],
        ),
    }
}

fn safe_asset_filename(name: &str) -> &Path {
    Path::new(name)
        .file_name()
        .map(Path::new)
        .unwrap_or_else(|| Path::new("release-asset"))
}

fn sha256_file(path: &Path) -> Result<String, UpdaterError> {
    let mut reader = BufReader::new(File::open(path)?);
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; 16 * 1024];
    loop {
        let read = reader.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(lower_hex(hasher.finalize()))
}

fn lower_hex(bytes: impl AsRef<[u8]>) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let bytes = bytes.as_ref();
    let mut output = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        output.push(char::from(HEX[(byte >> 4) as usize]));
        output.push(char::from(HEX[(byte & 0x0f) as usize]));
    }
    output
}

#[derive(Debug, Error)]
/// Errors that can occur while checking, downloading, verifying, or installing updates.
pub enum UpdaterError {
    #[error("GitHub request failed: {0}")]
    /// Reports a http failure.
    Http(#[from] Box<ureq::Error>),
    #[error("I/O failed: {0}")]
    /// Reports a io failure.
    Io(#[from] io::Error),
    #[error("GitHub JSON response was invalid: {0}")]
    /// Reports a json failure.
    Json(#[from] serde_json::Error),
    #[error("release is missing checksum asset {0}")]
    /// Reports a missing checksum asset failure.
    MissingChecksumAsset(String),
    #[error("SHA256SUMS.txt has no entry for {0}")]
    /// Reports a missing checksum entry failure.
    MissingChecksumEntry(String),
    #[error("checksum mismatch for {asset}: expected {expected}, got {actual}")]
    /// Reports a checksum mismatch failure.
    ChecksumMismatch {
        /// Asset name whose checksum was verified.
        asset: String,
        /// Expected SHA-256 digest read from the checksum manifest.
        expected: String,
        /// Actual SHA-256 digest computed from the downloaded asset.
        actual: String,
    },
    #[error("release {release} has no asset matching selector {selector}")]
    /// Indicates that a release did not contain an asset accepted by the selector.
    NoMatchingAsset {
        /// Release tag or version whose assets were inspected.
        release: String,
        /// Selector description that failed to match any release asset.
        selector: String,
    },
    #[error("install action is manual: {0}")]
    /// Reports a manual install failure.
    ManualInstall(String),
}

impl From<ureq::Error> for UpdaterError {
    fn from(error: ureq::Error) -> Self {
        Self::Http(Box::new(error))
    }
}

#[derive(Debug, Deserialize)]
struct GithubRelease {
    tag_name: String,
    name: Option<String>,
    prerelease: bool,
    draft: bool,
    assets: Vec<GithubAsset>,
}

#[derive(Debug, Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
    size: u64,
}

impl From<GithubRelease> for Release {
    fn from(value: GithubRelease) -> Self {
        Self {
            tag: value.tag_name,
            name: value.name,
            prerelease: value.prerelease,
            draft: value.draft,
            assets: value.assets.into_iter().map(ReleaseAsset::from).collect(),
        }
    }
}

impl From<GithubAsset> for ReleaseAsset {
    fn from(value: GithubAsset) -> Self {
        Self {
            name: value.name,
            download_url: value.browser_download_url,
            size: value.size,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        net::TcpListener,
        thread::{self, JoinHandle},
        time::{Duration, Instant},
    };

    const TRANSPORT_TEST_ARTIFACT: &[u8] = b"complete verified artifact";

    #[test]
    fn artifact_length_controls_promotion_without_network() -> io::Result<()> {
        struct Reader<'a, 'b> {
            body: &'a mut io::Cursor<&'b [u8]>,
            error: Option<io::ErrorKind>,
        }
        impl Read for Reader<'_, '_> {
            fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
                let read = self.body.read(buffer)?;
                match (read, self.error) {
                    (0, Some(kind)) => Err(io::Error::new(kind, "artifact reader failed")),
                    _ => Ok(read),
                }
            }
        }

        for (case, declared, content, error, bytes_read) in [
            ("exact", 6, &b"abcdef"[..], None, 6),
            ("short", 7, &b"abcdef"[..], None, 6),
            ("overlong", 3, &b"abcdef"[..], None, 4),
            ("zero-exact", 0, &b""[..], None, 0),
            ("zero-overlong", 0, &b"abcdef"[..], None, 1),
            ("overflow", u64::MAX, &b"abcdef"[..], None, 0),
            (
                "reset",
                6,
                &b"abc"[..],
                Some(io::ErrorKind::ConnectionReset),
                3,
            ),
            (
                "unexpected-eof",
                6,
                &b"abc"[..],
                Some(io::ErrorKind::UnexpectedEof),
                3,
            ),
            ("checksum", 6, &b"abcdef"[..], None, 6),
            ("archive", 6, &b"abcdef"[..], None, 6),
        ] {
            let directory = test_directory(&format!("bounded-{case}"))?;
            let asset = ReleaseAsset {
                name: if case == "archive" {
                    "sample.tar.gz"
                } else {
                    "sample.AppImage"
                }
                .into(),
                download_url: String::new(),
                size: declared,
            };
            let destination = directory.join(&asset.name);
            fs::write(&destination, b"previous cached bytes")?;
            let expected = lower_hex(Sha256::digest(if case == "checksum" {
                &b"different bytes"[..]
            } else {
                content
            }));
            let mut body = io::Cursor::new(content);
            let reader = Reader {
                body: &mut body,
                error,
            };
            let mut opened = false;
            let result = stage_verified_asset(&asset, &directory, &expected, || {
                opened = true;
                Ok(reader)
            });
            assert_eq!(opened, case != "overflow", "{case}");
            assert_eq!(body.position(), bytes_read, "{case}");
            assert_eq!(fs::read_dir(&directory)?.count(), 1, "{case}");
            if matches!(case, "exact" | "zero-exact" | "archive") {
                let promoted = match result {
                    Ok(path) => path,
                    Err(error) => {
                        return Err(io::Error::other(format!("{case}: {error:?}")));
                    }
                };
                assert_eq!(promoted, destination, "{case}");
                assert_eq!(fs::read(&destination)?, content, "{case}");
                #[cfg(unix)]
                assert_eq!(
                    fs::metadata(&destination)?.permissions().mode() & 0o777,
                    if case == "archive" { 0o600 } else { 0o700 },
                    "{case}"
                );
            } else {
                if case == "checksum" {
                    match result {
                        Err(UpdaterError::ChecksumMismatch {
                            asset: name,
                            expected: digest,
                            actual,
                        }) => {
                            assert_eq!(name, asset.name);
                            assert_eq!(digest, expected);
                            assert_eq!(actual, lower_hex(Sha256::digest(content)));
                        }
                        other => {
                            return Err(io::Error::other(format!("{case}: {other:?}")));
                        }
                    }
                } else {
                    match result {
                        Err(UpdaterError::Io(actual)) => {
                            assert_eq!(
                                actual.kind(),
                                error.unwrap_or(io::ErrorKind::InvalidData),
                                "{case}"
                            );
                            if error.is_some() {
                                assert_eq!(actual.to_string(), "artifact reader failed");
                            }
                        }
                        other => {
                            return Err(io::Error::other(format!("{case}: {other:?}")));
                        }
                    }
                }
                assert_eq!(fs::read(&destination)?, b"previous cached bytes", "{case}");
            }
            fs::remove_dir_all(directory)?;
        }
        Ok(())
    }

    #[test]
    fn response_factory_runs_only_after_staging_and_failure_cleans_it() -> Result<(), UpdaterError>
    {
        let directory = test_directory("response-factory")?;
        let asset = ReleaseAsset {
            name: "sample.AppImage".into(),
            download_url: String::new(),
            size: 6,
        };
        let destination = directory.join(&asset.name);
        fs::write(&destination, b"previous cached bytes")?;
        let mut opened = false;
        let result = stage_verified_asset(&asset, &directory.join("missing"), "", || {
            opened = true;
            Ok(io::empty())
        });
        assert!(!opened);
        assert!(
            matches!(result, Err(UpdaterError::Io(error)) if error.kind() == io::ErrorKind::NotFound)
        );
        let result = stage_verified_asset(
            &asset,
            &directory,
            "",
            || -> Result<io::Empty, UpdaterError> {
                let staging = fs::read_dir(&directory)?
                    .filter_map(|entry| match entry {
                        Ok(entry) if entry.path() != destination => Some(Ok(entry)),
                        Ok(_) => None,
                        Err(error) => Some(Err(error)),
                    })
                    .next()
                    .transpose()?
                    .ok_or_else(|| {
                        io::Error::other("response acquisition must happen after staging creation")
                    })?;
                #[cfg(unix)]
                assert_eq!(staging.metadata()?.permissions().mode() & 0o777, 0o600);
                #[cfg(not(unix))]
                assert!(staging.metadata()?.is_file());
                Err(io::Error::new(io::ErrorKind::ConnectionRefused, "response failed").into())
            },
        );
        assert!(
            matches!(result, Err(UpdaterError::Io(error)) if error.kind() == io::ErrorKind::ConnectionRefused && error.to_string() == "response failed")
        );
        assert_eq!(fs::read(&destination)?, b"previous cached bytes");
        assert_eq!(fs::read_dir(&directory)?.count(), 1);
        fs::remove_dir_all(directory)?;
        Ok(())
    }

    #[test]
    fn prepare_update_selects_and_verifies_the_newest_eligible_release() -> Result<(), UpdaterError>
    {
        let content = b"verified composed update".to_vec();
        let asset_name = "sample-app-v0.10.0-linux-x64.AppImage";
        let checksum = format!("{}  {asset_name}\n", lower_hex(Sha256::digest(&content)));
        let (download_base, download_server) = test_server(vec![
            ("/checksums", checksum.as_bytes().to_vec()),
            ("/artifact", content.clone()),
        ])?;
        let asset = |name: &str, route: &str, size: usize| {
            serde_json::json!({
                "name": name,
                "browser_download_url": format!("{download_base}{route}"),
                "size": size,
            })
        };
        let release = |tag: &str, draft: bool, prerelease: bool, assets: Vec<serde_json::Value>| {
            serde_json::json!({
                "tag_name": tag,
                "name": tag,
                "draft": draft,
                "prerelease": prerelease,
                "assets": assets,
            })
        };
        let releases = serde_json::json!([
            release(
                "v0.9.9",
                false,
                false,
                vec![asset(
                    "sample-app-v0.9.9-linux-x64.AppImage",
                    "/older",
                    content.len()
                )]
            ),
            release(
                "v99.0.0",
                true,
                false,
                vec![asset(
                    "sample-app-v99.0.0-linux-x64.AppImage",
                    "/draft",
                    content.len()
                )]
            ),
            release(
                "v0.10.0",
                false,
                false,
                vec![
                    asset("sample-app-v0.10.0-linux-x64", "/raw", content.len()),
                    asset(
                        "other-app-v0.10.0-linux-x64.AppImage",
                        "/wrong-app",
                        content.len()
                    ),
                    asset(
                        "sample-app-v0.10.0-windows-x64-setup.exe",
                        "/wrong-platform",
                        content.len()
                    ),
                    asset(asset_name, "/artifact", content.len()),
                    asset(CHECKSUMS_ASSET, "/checksums", checksum.len()),
                ]
            ),
            release(
                "v100.0.0-rc.1",
                false,
                true,
                vec![asset(
                    "sample-app-v100.0.0-rc.1-linux-x64.AppImage",
                    "/prerelease",
                    content.len()
                )]
            ),
        ]);
        let (api_base, api_server) = test_server(vec![(
            "/repos/owner/repo/releases",
            serde_json::to_vec(&releases)?,
        )])?;
        let directory = test_directory("composed-success")?;
        let request = UpdateRequest::new("sample-app", "v0.9.0", Platform::LinuxX64, &directory);
        let prepared = Updater::new("owner", "repo")
            .with_api_base(api_base)
            .prepare_update(&request)?
            .ok_or_else(|| {
                io::Error::other("a newer stable release must produce a verified update")
            })?;
        join_server(api_server)?;
        join_server(download_server)?;

        let expected_path = directory.join(asset_name);
        assert_eq!(prepared.release_tag(), "v0.10.0");
        assert!(!prepared.release.draft);
        assert!(!prepared.release.prerelease);
        assert_eq!(prepared.asset.name, asset_name);
        assert_eq!(prepared.asset.size, content.len() as u64);
        assert_eq!(prepared.asset_path, expected_path);
        assert_eq!(fs::read(&prepared.asset_path)?, content);
        assert_eq!(prepared.install_plan.app_name, "sample-app");
        assert_eq!(prepared.install_plan.platform, Platform::LinuxX64);
        assert_eq!(prepared.install_plan.asset_kind, AssetKind::Installer);
        assert_eq!(prepared.install_plan.asset_name, asset_name);
        assert_eq!(prepared.install_plan.asset_path, expected_path);
        assert_eq!(
            prepared.install_plan.action,
            InstallAction::RunExecutable {
                program: expected_path,
                args: Vec::new(),
            }
        );
        assert_eq!(fs::read_dir(&directory)?.count(), 1);
        fs::remove_dir_all(directory)?;
        Ok(())
    }

    #[test]
    fn checksum_exact_names_preserve_spaces_and_asterisks() {
        let hash = "ab".repeat(32);
        let manifest = ChecksumManifest::parse(&format!(
            "{hash}  sample.AppImage debug\n{hash}  *leading-star\n{hash} **binary-leading-star\n{hash}   leading-space \n"
        ));
        assert_eq!(manifest.expected_sha256("sample.AppImage"), None);
        for name in [
            "sample.AppImage debug",
            "*leading-star",
            "*binary-leading-star",
            " leading-space ",
        ] {
            assert_eq!(
                manifest.expected_sha256(name),
                Some(hash.as_str()),
                "exact name: {name:?}"
            );
        }
        assert_eq!(manifest.expected_sha256("leading-star"), None);
        assert_eq!(manifest.expected_sha256("binary-leading-star"), None);
    }

    #[test]
    fn checksum_exact_names_cannot_authorize_a_truncated_asset() -> io::Result<()> {
        let (base, server) = test_server(vec![(
            "/checksums",
            format!("{}  sample.AppImage debug\n", "ab".repeat(32)).into_bytes(),
        )])?;
        let mut release = release_with_assets(&[CHECKSUMS_ASSET, "sample.AppImage"]);
        release.assets[0].download_url = format!("{base}/checksums");
        release.assets[1].download_url = format!("{base}/must-not-download");
        let destination = test_directory("exact-checksum-name")?;
        let result = Updater::new("owner", "repo").download_verified_asset(
            &release,
            &release.assets[1],
            &destination,
        );
        join_server(server)?;
        assert!(
            matches!(result, Err(UpdaterError::MissingChecksumEntry(name)) if name == "sample.AppImage")
        );
        assert_eq!(fs::read_dir(&destination)?.count(), 0);
        fs::remove_dir(destination)?;
        Ok(())
    }

    #[test]
    fn checksum_exact_names_allow_verified_downloads_with_spaces()
    -> Result<(), Box<dyn std::error::Error>> {
        let content = b"verified artifact with spaces".to_vec();
        let checksum = format!(
            "{}  sample release.AppImage\n",
            lower_hex(Sha256::digest(&content))
        );
        let (base, server) = test_server(vec![
            ("/checksums", checksum.into_bytes()),
            ("/artifact", content.clone()),
        ])?;
        let mut release = release_with_assets(&[CHECKSUMS_ASSET, "sample release.AppImage"]);
        release.assets[0].download_url = format!("{base}/checksums");
        release.assets[1].download_url = format!("{base}/artifact");
        release.assets[1].size = content.len() as u64;
        let directory = test_directory("checksum-spaces")?;
        let path = Updater::new("owner", "repo").download_verified_asset(
            &release,
            &release.assets[1],
            &directory,
        )?;
        join_server(server)?;
        assert_eq!(path, directory.join("sample release.AppImage"));
        assert_eq!(fs::read(&path)?, content);
        assert_eq!(fs::read_dir(&directory)?.count(), 1);
        fs::remove_dir_all(directory)?;
        Ok(())
    }

    #[test]
    fn download_transport_failure_before_response_returns_error_and_cleans_staging()
    -> io::Result<()> {
        assert_prepare_update_transport_failure(
            "closed-before-response",
            TestResponse::CloseBeforeResponse,
        )
    }

    #[test]
    fn download_transport_failure_with_truncated_body_returns_error_and_cleans_staging()
    -> io::Result<()> {
        assert_prepare_update_transport_failure(
            "truncated-body",
            TestResponse::Truncated {
                body: b"partial artifact".to_vec(),
                declared_length: TRANSPORT_TEST_ARTIFACT.len(),
            },
        )
    }

    fn assert_prepare_update_transport_failure(
        case: &str,
        asset_response: TestResponse,
    ) -> io::Result<()> {
        let asset_name = "sample-v0.3.0-linux-x64.AppImage";
        let content = TRANSPORT_TEST_ARTIFACT;
        let checksum = format!("{}  {asset_name}\n", lower_hex(Sha256::digest(content)));
        let truncated_body = matches!(&asset_response, TestResponse::Truncated { .. });

        let (asset_base, asset_server) = test_server_with_responses(vec![
            (
                "/checksums",
                TestResponse::Complete(checksum.as_bytes().to_vec()),
            ),
            ("/artifact", asset_response),
        ])?;
        let release = serde_json::json!({
            "tag_name": "v0.3.0",
            "name": "v0.3.0",
            "draft": false,
            "prerelease": false,
            "assets": [
                {
                    "name": CHECKSUMS_ASSET,
                    "browser_download_url": format!("{asset_base}/checksums"),
                    "size": checksum.len(),
                },
                {
                    "name": asset_name,
                    "browser_download_url": format!("{asset_base}/artifact"),
                    "size": content.len(),
                },
            ],
        });
        let (api_base, api_server) = test_server(vec![(
            "/repos/owner/repo/releases",
            serde_json::to_vec(&vec![release])?,
        )])?;
        let directory = test_directory(case)?;
        let destination = directory.join(asset_name);
        let protected = directory.join("existing");
        fs::write(&destination, b"previous cached bytes")?;
        fs::write(&protected, b"protected bytes")?;
        let request = UpdateRequest::new("sample", "v0.2.0", Platform::LinuxX64, &directory)
            .selector(AssetSelector::for_platform(Platform::LinuxX64).matching_prefix("sample"));

        let result = Updater::new("owner", "repo")
            .with_api_base(api_base)
            .with_timeout(Duration::from_secs(2))
            .prepare_update(&request);

        join_server(api_server)?;
        join_server(asset_server)?;
        assert!(
            match (truncated_body, result) {
                (true, Err(UpdaterError::Io(error))) => {
                    error.kind() == io::ErrorKind::UnexpectedEof
                }
                (false, Err(UpdaterError::Http(_))) => true,
                _ => false,
            },
            "transport failure did not surface for {case}"
        );
        assert_eq!(fs::read(&destination)?, b"previous cached bytes");
        assert_eq!(fs::read(&protected)?, b"protected bytes");
        assert_eq!(fs::read_dir(&directory)?.count(), 2);
        fs::remove_dir_all(directory)?;
        Ok(())
    }

    fn asset(name: &str) -> ReleaseAsset {
        ReleaseAsset {
            name: name.to_string(),
            download_url: format!("https://example.invalid/{name}"),
            size: 42,
        }
    }

    fn release_with_assets(names: &[&str]) -> Release {
        Release {
            tag: "v0.2.0".to_string(),
            name: None,
            prerelease: false,
            draft: false,
            assets: names.iter().map(|name| asset(name)).collect(),
        }
    }

    pub(super) enum TestResponse {
        Complete(Vec<u8>),
        CloseBeforeResponse,
        Raw {
            response: Vec<u8>,
            user_agent: &'static str,
            pause_after: Duration,
        },
        Truncated {
            body: Vec<u8>,
            declared_length: usize,
        },
    }

    fn join_server(server: JoinHandle<io::Result<()>>) -> io::Result<()> {
        server
            .join()
            .map_err(|_| io::Error::other("loopback server failed"))?
    }

    fn test_server(
        responses: Vec<(&'static str, Vec<u8>)>,
    ) -> io::Result<(String, JoinHandle<io::Result<()>>)> {
        test_server_with_responses(
            responses
                .into_iter()
                .map(|(path, body)| (path, TestResponse::Complete(body)))
                .collect(),
        )
    }

    pub(super) fn test_server_with_responses(
        responses: Vec<(&'static str, TestResponse)>,
    ) -> io::Result<(String, JoinHandle<io::Result<()>>)> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        listener.set_nonblocking(true)?;
        let base_url = format!("http://{}", listener.local_addr()?);
        let handle = thread::spawn(move || -> io::Result<()> {
            let deadline = Instant::now() + Duration::from_secs(5);
            for (expected_path, response) in responses {
                let (mut stream, _) = loop {
                    match listener.accept() {
                        Ok(connection) => break connection,
                        Err(error)
                            if error.kind() == io::ErrorKind::WouldBlock
                                && Instant::now() < deadline =>
                        {
                            thread::sleep(Duration::from_millis(5));
                        }
                        Err(error) => return Err(error),
                    }
                };
                stream.set_read_timeout(Some(Duration::from_secs(2)))?;
                stream.set_write_timeout(Some(Duration::from_secs(2)))?;
                let mut request = Vec::new();
                let mut buffer = [0_u8; 1024];
                loop {
                    let read = stream.read(&mut buffer)?;
                    if read == 0 {
                        break;
                    }
                    request.extend_from_slice(&buffer[..read]);
                    if request.windows(4).any(|window| window == b"\r\n\r\n") {
                        break;
                    }
                }
                let request_line = format!("GET {expected_path} HTTP/1.1");
                let request = String::from_utf8_lossy(&request);
                if !request.starts_with(&request_line) {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("unexpected request line for {expected_path}"),
                    ));
                }
                let user_agent = match &response {
                    TestResponse::Raw { user_agent, .. } => *user_agent,
                    _ => DEFAULT_USER_AGENT,
                };
                for header in [
                    "Accept: application/vnd.github+json".to_string(),
                    format!("User-Agent: {user_agent}"),
                ] {
                    if !request
                        .lines()
                        .any(|line| line.eq_ignore_ascii_case(&header))
                    {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            format!("missing expected header {header}"),
                        ));
                    }
                }
                match response {
                    TestResponse::Raw {
                        response,
                        pause_after,
                        ..
                    } => {
                        stream.write_all(&response)?;
                        thread::sleep(pause_after);
                    }
                    TestResponse::Complete(body) => {
                        write!(
                            stream,
                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            body.len()
                        )?;
                        stream.write_all(&body)?;
                    }
                    TestResponse::CloseBeforeResponse => {}
                    TestResponse::Truncated {
                        body,
                        declared_length,
                    } => {
                        write!(
                            stream,
                            "HTTP/1.1 200 OK\r\nContent-Length: {declared_length}\r\nConnection: close\r\n\r\n"
                        )?;
                        stream.write_all(&body)?;
                    }
                }
            }
            Ok(())
        });
        Ok((base_url, handle))
    }

    fn test_directory(name: &str) -> io::Result<PathBuf> {
        let path =
            std::env::temp_dir().join(format!("liora-updater-{name}-{}", std::process::id()));
        match fs::remove_dir_all(&path) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        fs::create_dir_all(&path)?;
        Ok(path)
    }

    #[cfg(all(unix, any(target_os = "linux", target_os = "macos")))]
    #[test]
    fn protected_cache_download_retains_the_resolved_path_in_its_plan() -> Result<(), UpdaterError>
    {
        let fixture = cache::tests::Fixture::new("protected-download");
        let cache = cache::private_update_cache_dir("sample", "1.2.3", Some(&fixture.0))?;
        let content = b"verified private AppImage".to_vec();
        let checksum = format!("{}  sample.AppImage\n", lower_hex(Sha256::digest(&content)));
        let (base_url, server) = test_server(vec![
            ("/checksums", checksum.into_bytes()),
            ("/asset", content.clone()),
        ])?;
        let mut release = release_with_assets(&[CHECKSUMS_ASSET, "sample.AppImage"]);
        release.assets[0].download_url = format!("{base_url}/checksums");
        release.assets[1].download_url = format!("{base_url}/asset");
        release.assets[1].size = content.len() as u64;
        let path = Updater::new("owner", "repo").download_verified_asset(
            &release,
            &release.assets[1],
            &cache,
        )?;
        join_server(server)?;
        assert_eq!(path.parent(), Some(cache.as_path()));
        assert_eq!(fs::read(&path)?, content);
        let plan = build_install_plan(
            "sample",
            Platform::LinuxX64,
            &release.assets[1],
            path.clone(),
        );
        assert!(
            matches!(plan.action, InstallAction::RunExecutable { program, .. } if program == path)
        );
        assert_eq!(fs::read_dir(&cache)?.count(), 1);
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn verified_linux_appimage_download_is_owner_executable() -> Result<(), UpdaterError> {
        use std::os::unix::fs::PermissionsExt;

        let content = b"verified AppImage payload".to_vec();
        let checksum = format!("{}  sample.AppImage\n", lower_hex(Sha256::digest(&content)));
        let (base_url, server) = test_server(vec![
            ("/checksums", checksum.into_bytes()),
            ("/asset", content),
        ])?;
        let asset = ReleaseAsset {
            name: "sample.AppImage".to_string(),
            download_url: format!("{base_url}/asset"),
            size: 25,
        };
        let release = Release {
            tag: "v0.2.0".to_string(),
            name: None,
            prerelease: false,
            draft: false,
            assets: vec![
                ReleaseAsset {
                    name: CHECKSUMS_ASSET.to_string(),
                    download_url: format!("{base_url}/checksums"),
                    size: 80,
                },
                asset.clone(),
            ],
        };
        let destination_dir = test_directory("appimage-executable")?;
        let path = Updater::new("owner", "repo").download_verified_asset(
            &release,
            &asset,
            &destination_dir,
        )?;

        join_server(server)?;
        assert_ne!(fs::metadata(path)?.permissions().mode() & 0o100, 0);
        fs::remove_dir_all(destination_dir)?;
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn verified_non_appimage_download_does_not_gain_owner_execute() -> Result<(), UpdaterError> {
        use std::os::unix::fs::PermissionsExt;

        let content = b"verified archive payload".to_vec();
        let checksum = format!("{}  sample.tar.gz\n", lower_hex(Sha256::digest(&content)));
        let (base_url, server) = test_server(vec![
            ("/checksums", checksum.into_bytes()),
            ("/asset", content),
        ])?;
        let asset = ReleaseAsset {
            name: "sample.tar.gz".to_string(),
            download_url: format!("{base_url}/asset"),
            size: 24,
        };
        let release = Release {
            tag: "v0.2.0".to_string(),
            name: None,
            prerelease: false,
            draft: false,
            assets: vec![
                ReleaseAsset {
                    name: CHECKSUMS_ASSET.to_string(),
                    download_url: format!("{base_url}/checksums"),
                    size: 80,
                },
                asset.clone(),
            ],
        };
        let destination_dir = test_directory("non-appimage")?;
        let path = Updater::new("owner", "repo").download_verified_asset(
            &release,
            &asset,
            &destination_dir,
        )?;

        join_server(server)?;
        assert_eq!(fs::metadata(path)?.permissions().mode() & 0o100, 0);
        fs::remove_dir_all(destination_dir)?;
        Ok(())
    }

    #[test]
    fn checksum_mismatch_removes_downloaded_appimage() -> Result<(), UpdaterError> {
        let content = b"tampered AppImage payload".to_vec();
        let checksum = format!(
            "{}  sample.AppImage\n",
            lower_hex(Sha256::digest(b"trusted payload"))
        );
        let (base_url, server) = test_server(vec![
            ("/checksums", checksum.into_bytes()),
            ("/asset", content),
        ])?;
        let asset = ReleaseAsset {
            name: "sample.AppImage".to_string(),
            download_url: format!("{base_url}/asset"),
            size: 25,
        };
        let release = Release {
            tag: "v0.2.0".to_string(),
            name: None,
            prerelease: false,
            draft: false,
            assets: vec![
                ReleaseAsset {
                    name: CHECKSUMS_ASSET.to_string(),
                    download_url: format!("{base_url}/checksums"),
                    size: 80,
                },
                asset.clone(),
            ],
        };
        let destination_dir = test_directory("checksum-mismatch")?;
        let result = Updater::new("owner", "repo").download_verified_asset(
            &release,
            &asset,
            &destination_dir,
        );

        join_server(server)?;
        assert!(matches!(result, Err(UpdaterError::ChecksumMismatch { .. })));
        assert!(!destination_dir.join(&asset.name).exists());
        fs::remove_dir_all(destination_dir)?;
        Ok(())
    }

    #[test]
    fn verified_download_replaces_existing_file_and_cleans_staging() -> io::Result<()> {
        assert_download_replacement("replace", true)
    }

    #[test]
    fn checksum_failure_preserves_existing_file_and_cleans_staging() -> io::Result<()> {
        assert_download_replacement("mismatch", false)
    }

    #[test]
    fn replacement_failure_preserves_destination_and_cleans_staging() -> io::Result<()> {
        assert_download_replacement("rename-error", true)
    }

    #[cfg(unix)]
    #[test]
    fn verified_download_replaces_link_without_changing_target() -> io::Result<()> {
        assert_download_replacement("symlink", true)?;
        assert_download_replacement("hardlink", true)
    }

    fn assert_download_replacement(case: &str, valid_checksum: bool) -> io::Result<()> {
        let destination_dir = test_directory(case)?;
        let destination = destination_dir.join("sample.AppImage");
        let protected = destination_dir.join("existing");
        fs::write(&protected, b"existing bytes")?;
        if case == "rename-error" {
            fs::create_dir(&destination)?;
            fs::write(destination.join("keep"), b"existing bytes")?;
        } else {
            #[cfg(unix)]
            match case {
                "symlink" => std::os::unix::fs::symlink(&protected, &destination)?,
                "hardlink" => fs::hard_link(&protected, &destination)?,
                _ => fs::write(&destination, b"existing bytes")?,
            }
            #[cfg(not(unix))]
            fs::write(&destination, b"existing bytes")?;
        }

        let content = b"verified replacement".to_vec();
        let expected = if valid_checksum {
            content.as_slice()
        } else {
            b"different bytes"
        };
        let expected_digest = lower_hex(Sha256::digest(expected));
        let actual_digest = lower_hex(Sha256::digest(&content));
        let checksum = format!("{expected_digest}  sample.AppImage\n");
        let (base_url, server) = test_server(vec![
            ("/checksums", checksum.into_bytes()),
            ("/asset", content.clone()),
        ])?;
        let mut release = release_with_assets(&[CHECKSUMS_ASSET, "sample.AppImage"]);
        release.assets[0].download_url = format!("{base_url}/checksums");
        release.assets[1].download_url = format!("{base_url}/asset");
        release.assets[1].size = content.len() as u64;
        let result = Updater::new("owner", "repo").download_verified_asset(
            &release,
            &release.assets[1],
            &destination_dir,
        );
        join_server(server)?;

        if case == "rename-error" {
            assert!(matches!(result, Err(UpdaterError::Io(_))));
            assert_eq!(fs::read(destination.join("keep"))?, b"existing bytes");
        } else if valid_checksum {
            assert_eq!(
                result.map_err(|error| io::Error::other(format!("download failed: {error:?}")))?,
                destination
            );
            assert_eq!(fs::read(&destination)?, content);
            assert!(fs::symlink_metadata(&destination)?.file_type().is_file());
        } else {
            assert!(matches!(
                result,
                Err(UpdaterError::ChecksumMismatch { asset, expected, actual })
                    if asset == "sample.AppImage"
                        && expected == expected_digest
                        && actual == actual_digest
            ));
            assert_eq!(fs::read(&destination)?, b"existing bytes");
        }
        assert_eq!(fs::read(&protected)?, b"existing bytes");
        assert_eq!(fs::read_dir(&destination_dir)?.count(), 2);
        fs::remove_dir_all(destination_dir)?;
        Ok(())
    }

    #[test]
    fn version_tags_compare_semverish_values() {
        assert_eq!(compare_release_tags("v0.1.3", "v0.1.2"), Ordering::Greater);
        assert_eq!(compare_release_tags("0.2.0", "v0.10.0"), Ordering::Less);
        assert_eq!(compare_release_tags("v1.0.0", "v1.0.0"), Ordering::Equal);
        assert_eq!(compare_release_tags("nightly", "v0.1.0"), Ordering::Less);
        assert_eq!(Version::parse_tag("v2.3.4-beta.1").unwrap().patch, 4);
        assert_eq!(
            compare_release_tags("v0.6.2-rc.1", "v0.6.2"),
            Ordering::Less
        );
        assert_eq!(
            compare_release_tags("v0.6.2-rc.2", "v0.6.2-rc.10"),
            Ordering::Less
        );
        assert_eq!(
            compare_release_tags("v0.6.2+build.1", "v0.6.2+build.2"),
            Ordering::Equal
        );
    }

    #[test]
    fn generic_asset_selector_supports_custom_apps() {
        let release = release_with_assets(&[
            "acme-notes_0.4.0_x86_64.AppImage",
            "acme-notes_0.4.0_x86_64.tar.gz",
            "sample-app-v0.2.0-linux-x64.AppImage",
        ]);
        let selector = AssetSelector::new()
            .matching_prefix("acme-notes")
            .matching_platform_fragment("x86_64")
            .kind_priority([AssetKind::PortableArchive, AssetKind::Installer]);

        let selected = select_asset_with(&release, &selector).unwrap();
        assert_eq!(selected.name, "acme-notes_0.4.0_x86_64.tar.gz");
    }

    #[test]
    fn update_request_defaults_to_app_prefix_and_platform() {
        let request = UpdateRequest::new(
            "acme-notes",
            "v0.3.0",
            Platform::LinuxX64,
            "/tmp/acme-updates",
        );
        assert_eq!(request.selector.name_prefix(), Some("acme-notes"));
        assert_eq!(request.selector.platform_fragment(), Some("linux-x64"));
        assert!(!request.include_prerelease);
    }

    #[test]
    fn asset_selection_prefers_installers_by_platform() {
        let release = release_with_assets(&[
            "sample-app-v0.2.0-linux-x64",
            "sample-app-v0.2.0-linux-x64.tar.gz",
            "sample-app-v0.2.0-linux-x64.AppImage",
            "manual-app-v0.2.0-linux-x64",
            "SHA256SUMS.txt",
        ]);

        let selected = select_asset_with(
            &release,
            &AssetSelector::for_platform(Platform::LinuxX64)
                .matching_prefix("sample-app")
                .kind_priority([AssetKind::Installer, AssetKind::PortableArchive]),
        )
        .unwrap();
        assert_eq!(selected.name, "sample-app-v0.2.0-linux-x64.AppImage");

        let selected = select_asset_with(
            &release,
            &AssetSelector::for_platform(Platform::LinuxX64)
                .matching_prefix("sample-app")
                .kind_priority([AssetKind::PortableArchive, AssetKind::Installer]),
        )
        .unwrap();
        assert_eq!(selected.name, "sample-app-v0.2.0-linux-x64.tar.gz");
    }

    #[test]
    fn asset_selection_can_be_restricted_to_raw_executables() {
        let release = release_with_assets(&[
            "manual-app-v0.2.0-windows-x64.exe",
            "sample-app-v0.2.0-windows-x64-setup.exe",
        ]);

        let selected = select_asset_with(
            &release,
            &AssetSelector::for_platform(Platform::WindowsX64)
                .matching_prefix("manual-app")
                .kind_priority([AssetKind::RawExecutable]),
        )
        .unwrap();
        assert_eq!(selected.name, "manual-app-v0.2.0-windows-x64.exe");
    }

    #[test]
    fn checksum_manifest_parses_sha256sum_formats() {
        let manifest = ChecksumManifest::parse(
            "# comment\n\
             e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  manual-app-v0.1.3-linux-x64\n\
             ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad *sample-app-v0.1.3-linux-x64.AppImage\n\
             not-a-checksum  ignored\n",
        );
        assert_eq!(
            manifest.expected_sha256("manual-app-v0.1.3-linux-x64"),
            Some("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855")
        );
        assert_eq!(
            manifest.expected_sha256("sample-app-v0.1.3-linux-x64.AppImage"),
            Some("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
        );
        assert!(manifest.expected_sha256("ignored").is_none());
    }

    #[cfg(unix)]
    #[test]
    fn generated_install_commands_treat_relative_assets_as_paths() {
        for (platform, name, asset_path, expected_program, expected_args) in [
            (
                Platform::LinuxX64,
                "sample.AppImage",
                PathBuf::from("sample.AppImage"),
                "./sample.AppImage",
                Vec::<&str>::new(),
            ),
            (
                Platform::MacosArm64,
                "-a.dmg",
                PathBuf::from("-a.dmg"),
                "open",
                vec!["./-a.dmg"],
            ),
            (
                Platform::MacosArm64,
                "-cache/-a.dmg",
                PathBuf::from("-cache/-a.dmg"),
                "open",
                vec!["./-cache/-a.dmg"],
            ),
            (
                Platform::LinuxX64,
                "sample.AppImage",
                PathBuf::from("/opt/sample.AppImage"),
                "/opt/sample.AppImage",
                Vec::<&str>::new(),
            ),
        ] {
            let plan = build_install_plan("sample-app", platform, &asset(name), asset_path);
            let command = plan.action.command().unwrap();
            assert_eq!(command.get_program(), expected_program);
            assert_eq!(command.get_args().collect::<Vec<_>>(), expected_args);
        }
    }

    #[test]
    fn install_plan_does_not_auto_privilege_package_manager_assets() {
        for extension in ["deb", "rpm"] {
            let asset = asset(&format!("sample-app-v0.2.0-linux-x64.{extension}"));
            let plan = build_install_plan(
                "sample-app",
                Platform::LinuxX64,
                &asset,
                PathBuf::from(format!("/tmp/sample.{extension}")),
            );
            assert!(matches!(plan.action, InstallAction::Manual { .. }));
            assert!(matches!(
                plan.install(),
                Err(UpdaterError::ManualInstall(_))
            ));
        }
    }

    #[test]
    fn install_plan_keeps_unsupported_installer_formats_manual() {
        for (platform, name) in [
            (Platform::MacosArm64, "sample.rpm"),
            (Platform::MacosArm64, "sample.AppImage"),
            (Platform::WindowsX64, "sample.deb"),
            (Platform::WindowsX64, "sample.dmg"),
            (Platform::LinuxX64, "sample.msi"),
        ] {
            let plan = build_install_plan("sample-app", platform, &asset(name), name);
            assert!(
                matches!(plan.action, InstallAction::Manual { .. }),
                "{platform:?} plan for {name} must be manual, got {:?}",
                plan.action
            );
            assert!(matches!(
                plan.install(),
                Err(UpdaterError::ManualInstall(_))
            ));
        }
    }
}
