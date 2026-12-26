use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, atomic::AtomicBool};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::atomic_write::write_atomic;
use super::download::{self, FetchError, download_to_part};

pub const APP_DISPLAY_NAME: &str = "Llama Manager RS";
pub const ASSET_NAME: &str = "llama-manager-rs.exe";
pub const LATEST_RELEASE_URL: &str =
    "https://api.github.com/repos/ShadowsDuck/llama-manager-rs/releases/latest";
pub const RELEASES_PAGE_URL: &str = "https://github.com/ShadowsDuck/llama-manager-rs/releases";
pub const UPDATE_STATE_FILE: &str = "update-state.json";
pub const RESTART_MARKER: &str = "--restart-update";
pub const OLD_CLEANUP_DELAY: Duration = Duration::from_secs(30);
pub const STARTUP_CHECK_DELAY: Duration = Duration::from_secs(2);
pub const AUTO_CHECK_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);

pub fn current_version() -> &'static str {
    crate::APP_VERSION
}

pub fn current_version_label() -> String {
    Version::parse(current_version())
        .map(|version| version.display())
        .unwrap_or_else(|| format!("v{}", current_version()))
}

pub fn release_tag_url(version_label: &str) -> String {
    format!("{RELEASES_PAGE_URL}/tag/{version_label}")
}

pub fn updates_supported() -> bool {
    cfg!(all(target_os = "windows", not(debug_assertions)))
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdaterStateFile {
    #[serde(default)]
    pub last_run_version: Option<String>,
}

impl UpdaterStateFile {
    pub fn load(bootstrap_dir: &Path) -> Self {
        let path = bootstrap_dir.join(UPDATE_STATE_FILE);
        fs::read_to_string(path)
            .ok()
            .and_then(|contents| serde_json::from_str(&contents).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, bootstrap_dir: &Path) -> Result<(), String> {
        fs::create_dir_all(bootstrap_dir).map_err(|error| error.to_string())?;
        let data = serde_json::to_string_pretty(self).map_err(|error| error.to_string())?;
        write_atomic(&bootstrap_dir.join(UPDATE_STATE_FILE), data.as_bytes())
            .map_err(|error| error.to_string())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StartupUpdateDecision {
    pub show_toast: bool,
    pub save_current: bool,
}

pub fn startup_update_decision(
    current_version: &str,
    stored_version: Option<&str>,
    old_exists: bool,
) -> StartupUpdateDecision {
    let Some(current) = Version::parse(current_version) else {
        return StartupUpdateDecision {
            show_toast: false,
            save_current: false,
        };
    };
    match stored_version.and_then(Version::parse) {
        Some(stored) if current > stored => StartupUpdateDecision {
            show_toast: true,
            save_current: true,
        },
        Some(stored) if current < stored => StartupUpdateDecision {
            show_toast: false,
            save_current: true,
        },
        Some(_) => StartupUpdateDecision {
            show_toast: false,
            save_current: false,
        },
        None => StartupUpdateDecision {
            show_toast: old_exists,
            save_current: true,
        },
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

impl Version {
    pub fn parse(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        let trimmed = trimmed
            .strip_prefix('v')
            .or_else(|| trimmed.strip_prefix('V'))
            .unwrap_or(trimmed);
        let mut parts = trimmed.split('.');
        let major = parse_version_number(parts.next()?)?;
        let minor = parse_version_number(parts.next()?)?;
        let patch = parse_version_number(parts.next()?)?;
        if parts.next().is_some() {
            return None;
        }
        Some(Self {
            major,
            minor,
            patch,
        })
    }

    pub fn display(&self) -> String {
        format!("v{}.{}.{}", self.major, self.minor, self.patch)
    }

    pub fn is_newer_than(&self, current: &Self) -> bool {
        self > current
    }
}

fn parse_version_number(part: &str) -> Option<u64> {
    if part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    part.parse().ok()
}

pub fn parse_version_tag(tag: &str) -> Option<Version> {
    Version::parse(tag)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateAsset {
    pub name: String,
    pub size: u64,
    pub download_url: String,
    pub digest: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AvailableUpdate {
    pub version: Version,
    pub tag: String,
    pub release_url: String,
    pub asset: UpdateAsset,
}

impl AvailableUpdate {
    pub fn version_label(&self) -> String {
        self.version.display()
    }

    pub fn has_usable_digest(&self) -> bool {
        matches!(resolve_digest(self.asset.digest.as_deref()), Ok(Some(_)))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateError {
    pub message: String,
    pub release_url: Option<String>,
}

impl UpdateError {
    fn new(message: impl Into<String>, release_url: Option<String>) -> Self {
        Self {
            message: message.into(),
            release_url,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CheckOutcome {
    UpToDate,
    Available(AvailableUpdate),
}

#[derive(Deserialize)]
struct GithubAsset {
    name: String,
    #[serde(default)]
    size: u64,
    browser_download_url: String,
    #[serde(default)]
    digest: Option<String>,
}

#[derive(Deserialize)]
struct GithubRelease {
    tag_name: String,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    assets: Vec<GithubAsset>,
}

pub fn parse_latest_release(
    current_version: &str,
    body: &str,
) -> Result<CheckOutcome, UpdateError> {
    let release: GithubRelease = serde_json::from_str(body).map_err(|error| {
        UpdateError::new(
            format!("Failed to parse latest release: {error}"),
            Some(RELEASES_PAGE_URL.to_string()),
        )
    })?;
    evaluate_release(current_version, release)
}

fn evaluate_release(
    current_version: &str,
    release: GithubRelease,
) -> Result<CheckOutcome, UpdateError> {
    let release_url = if release.html_url.trim().is_empty() {
        RELEASES_PAGE_URL.to_string()
    } else {
        release.html_url.clone()
    };
    if release.prerelease || release.draft {
        return Ok(CheckOutcome::UpToDate);
    }
    let current = Version::parse(current_version).ok_or_else(|| {
        UpdateError::new(
            format!("Invalid current version '{current_version}'"),
            Some(RELEASES_PAGE_URL.to_string()),
        )
    })?;
    let Some(latest) = parse_version_tag(&release.tag_name) else {
        return Ok(CheckOutcome::UpToDate);
    };
    if !latest.is_newer_than(&current) {
        return Ok(CheckOutcome::UpToDate);
    }
    let Some(asset) = release
        .assets
        .into_iter()
        .find(|asset| asset.name == ASSET_NAME)
    else {
        return Err(UpdateError::new(
            format!(
                "Release {} does not include the Windows x64 asset {}",
                release.tag_name, ASSET_NAME
            ),
            Some(release_url),
        ));
    };
    Ok(CheckOutcome::Available(AvailableUpdate {
        version: latest,
        tag: release.tag_name,
        release_url,
        asset: UpdateAsset {
            name: asset.name,
            size: asset.size,
            download_url: asset.browser_download_url,
            digest: asset.digest,
        },
    }))
}

pub fn check_for_update(current_version: &str) -> Result<CheckOutcome, UpdateError> {
    check_for_update_at(LATEST_RELEASE_URL, current_version)
}

pub fn check_for_update_at(url: &str, current_version: &str) -> Result<CheckOutcome, UpdateError> {
    let body = download::fetch_text(url, "llama-manager-rs", "application/vnd.github+json")
        .map_err(|error| {
            let message = match error {
                FetchError::Request(error) => format!("Update check failed: {error}"),
                FetchError::Read(error) => format!("Failed to read update response: {error}"),
            };
            UpdateError::new(message, Some(RELEASES_PAGE_URL.to_string()))
        })?;
    parse_latest_release(current_version, &body)
}

pub fn parse_sha256_digest(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    let Some((prefix, rest)) = trimmed.split_once(':') else {
        return Err("Malformed SHA-256 digest: missing sha256: prefix".to_string());
    };
    if !prefix.eq_ignore_ascii_case("sha256") {
        return Err("Malformed SHA-256 digest: missing sha256: prefix".to_string());
    }
    if rest.len() != 64 || !rest.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("Malformed SHA-256 digest: expected 64 hex characters".to_string());
    }
    Ok(rest.to_ascii_lowercase())
}

pub fn resolve_digest(raw: Option<&str>) -> Result<Option<String>, String> {
    raw.map(parse_sha256_digest).transpose()
}

fn require_usable_digest(raw: Option<&str>) -> Result<String, String> {
    resolve_digest(raw)?
        .ok_or_else(|| "Missing SHA-256 digest: the download cannot be verified".to_string())
}

fn sha256_file(path: &Path) -> Result<String, String> {
    let mut file =
        File::open(path).map_err(|error| format!("Cannot open downloaded update: {error}"))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = file
            .read(&mut buffer)
            .map_err(|error| format!("Cannot read downloaded update: {error}"))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    let digest = hasher.finalize();
    Ok(digest
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>())
}

pub fn verify_download(
    path: &Path,
    expected_size: u64,
    digest: Option<&str>,
) -> Result<(), String> {
    let actual_size = fs::metadata(path)
        .map_err(|error| format!("Cannot read downloaded update: {error}"))?
        .len();
    if expected_size > 0 && actual_size != expected_size {
        return Err(format!(
            "Downloaded update size {actual_size} does not match expected size {expected_size}"
        ));
    }
    let expected_digest = require_usable_digest(digest)?;
    let actual_digest = sha256_file(path)?;
    if actual_digest != expected_digest {
        return Err(format!(
            "SHA-256 mismatch: expected {expected_digest}, got {actual_digest}"
        ));
    }
    Ok(())
}

fn executable_file_name(exe_path: &Path) -> String {
    exe_path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| ASSET_NAME.to_string())
}

pub fn old_executable_path(exe_path: &Path) -> PathBuf {
    exe_path.with_file_name(format!("{}.old", executable_file_name(exe_path)))
}

fn download_part_path(exe_path: &Path, version_label: &str) -> PathBuf {
    exe_path.with_file_name(format!(
        "{}.{}.part",
        executable_file_name(exe_path),
        version_label
    ))
}

pub fn stage_update(exe_path: &Path, downloaded_path: &Path) -> Result<PathBuf, String> {
    let old_path = old_executable_path(exe_path);
    if old_path.exists() {
        fs::remove_file(&old_path).map_err(|error| {
            format!(
                "Cannot replace previous backup {}: {error}",
                old_path.display()
            )
        })?;
    }
    fs::rename(exe_path, &old_path).map_err(|error| {
        format!("Cannot move the running executable (the install folder may be read-only): {error}")
    })?;
    if let Err(error) = fs::rename(downloaded_path, exe_path) {
        return match fs::rename(&old_path, exe_path) {
            Ok(()) => Err(format!(
                "Cannot replace the executable (the install folder may be read-only): {error}. The original executable was restored."
            )),
            Err(restore_error) => Err(format!(
                "Cannot replace the executable: {error}. Could not restore the original from {}: {restore_error}",
                old_path.display()
            )),
        };
    }
    Ok(old_path)
}

pub fn download_and_stage_update(
    exe_path: &Path,
    update: &AvailableUpdate,
    cancel: &Arc<AtomicBool>,
    mut on_progress: impl FnMut(u64, u64),
) -> Result<PathBuf, String> {
    require_usable_digest(update.asset.digest.as_deref())?;
    let part_path = download_part_path(exe_path, &update.version_label());
    if let Err(error) = download_to_part(
        &update.asset.download_url,
        &part_path,
        (update.asset.size > 0).then_some(update.asset.size),
        cancel,
        &mut on_progress,
    ) {
        if error.contains("Cannot create partial download") {
            return Err(format!(
                "Cannot write the update beside the executable (the folder may be read-only): {error}"
            ));
        }
        return Err(error);
    }
    if let Err(error) = verify_download(
        &part_path,
        update.asset.size,
        update.asset.digest.as_deref(),
    ) {
        let _ = fs::remove_file(&part_path);
        return Err(error);
    }
    match stage_update(exe_path, &part_path) {
        Ok(old_path) => Ok(old_path),
        Err(error) => {
            let _ = fs::remove_file(&part_path);
            Err(error)
        }
    }
}

pub fn spawn_restarted_app(exe_path: &Path) -> Result<(), String> {
    Command::new(exe_path)
        .arg(RESTART_MARKER)
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("Could not start the updated executable: {error}"))
}

pub fn cleanup_old_executable(exe_path: &Path) -> Result<bool, String> {
    let old_path = old_executable_path(exe_path);
    if !old_path.exists() {
        return Ok(false);
    }
    fs::remove_file(&old_path)
        .map_err(|error| format!("Could not delete {}: {error}", old_path.display()))?;
    Ok(true)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdatePhase {
    Idle,
    Checking,
    UpToDate,
    Available(AvailableUpdate),
    Downloading {
        version: String,
        percent: u8,
    },
    Staged {
        version: String,
    },
    Error {
        message: String,
        release_url: Option<String>,
    },
}

impl UpdatePhase {
    pub fn is_busy(&self) -> bool {
        matches!(self, Self::Checking | Self::Downloading { .. })
    }

    pub fn is_staged(&self) -> bool {
        matches!(self, Self::Staged { .. })
    }

    pub fn release_page_url(&self) -> Option<&str> {
        match self {
            Self::Error { release_url, .. } => release_url.as_deref(),
            Self::Available(update) if !update.has_usable_digest() => Some(&update.release_url),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpdateStatusTone {
    Muted,
    Foreground,
    Info,
    Warning,
    Error,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateStatusSummary {
    pub text: String,
    pub tone: UpdateStatusTone,
}

#[derive(Clone, Debug)]
pub struct UpdateState {
    pub phase: UpdatePhase,
    pub last_check: Option<Instant>,
}

impl Default for UpdateState {
    fn default() -> Self {
        Self {
            phase: UpdatePhase::Idle,
            last_check: None,
        }
    }
}

impl UpdateState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_busy(&self) -> bool {
        self.phase.is_busy()
    }

    pub fn is_staged(&self) -> bool {
        self.phase.is_staged()
    }

    pub fn begin_check(&mut self) -> Result<(), String> {
        if self.phase.is_staged() {
            return Err("An update is ready. Restart to apply it first.".to_string());
        }
        if self.phase.is_busy() {
            return Err("An update operation is already in progress.".to_string());
        }
        self.phase = UpdatePhase::Checking;
        Ok(())
    }

    pub fn apply_check_result(
        &mut self,
        result: Result<CheckOutcome, UpdateError>,
    ) -> Option<CheckOutcome> {
        if self.phase.is_staged() {
            return None;
        }
        self.last_check = Some(Instant::now());
        match result {
            Ok(outcome) => {
                self.phase = match &outcome {
                    CheckOutcome::UpToDate => UpdatePhase::UpToDate,
                    CheckOutcome::Available(update) => UpdatePhase::Available(update.clone()),
                };
                Some(outcome)
            }
            Err(error) => {
                self.phase = UpdatePhase::Error {
                    message: error.message,
                    release_url: error.release_url,
                };
                None
            }
        }
    }

    pub fn begin_download(&mut self) -> Result<AvailableUpdate, String> {
        if self.phase.is_staged() {
            return Err("An update is ready. Restart to apply it first.".to_string());
        }
        if self.phase.is_busy() {
            return Err("An update operation is already in progress.".to_string());
        }
        let UpdatePhase::Available(update) = &self.phase else {
            return Err("No update is available to download.".to_string());
        };
        if !update.has_usable_digest() {
            return Err(
                "This update can't be verified. Download it from the release page.".to_string(),
            );
        }
        let update = update.clone();
        self.phase = UpdatePhase::Downloading {
            version: update.version_label(),
            percent: 0,
        };
        Ok(update)
    }

    pub fn set_download_progress(&mut self, percent: u8) {
        if let UpdatePhase::Downloading {
            percent: current, ..
        } = &mut self.phase
        {
            *current = percent.min(100);
        }
    }

    pub fn mark_staged(&mut self, version: impl Into<String>) {
        self.phase = UpdatePhase::Staged {
            version: version.into(),
        };
    }

    pub fn apply_download_failure(
        &mut self,
        message: impl Into<String>,
        release_url: Option<String>,
    ) {
        if self.phase.is_staged() {
            return;
        }
        self.phase = UpdatePhase::Error {
            message: message.into(),
            release_url,
        };
    }

    pub fn cancel_download(&mut self, update: AvailableUpdate) {
        if self.phase.is_staged() {
            return;
        }
        self.phase = UpdatePhase::Available(update);
    }

    pub fn status_summary(&self) -> Option<UpdateStatusSummary> {
        let summary = match &self.phase {
            UpdatePhase::Idle | UpdatePhase::Checking | UpdatePhase::UpToDate => {
                UpdateStatusSummary {
                    text: "Current version of the application.".to_string(),
                    tone: UpdateStatusTone::Muted,
                }
            }
            UpdatePhase::Available(update) if !update.has_usable_digest() => UpdateStatusSummary {
                text: "This update can't be verified. Download it from the release page."
                    .to_string(),
                tone: UpdateStatusTone::Warning,
            },
            UpdatePhase::Available(_)
            | UpdatePhase::Downloading { .. }
            | UpdatePhase::Staged { .. } => UpdateStatusSummary {
                text: "Update available.".to_string(),
                tone: UpdateStatusTone::Info,
            },
            UpdatePhase::Error { message, .. } => UpdateStatusSummary {
                text: message.clone(),
                tone: UpdateStatusTone::Error,
            },
        };
        Some(summary)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PrimaryAction {
    CheckForUpdates,
    Checking,
    UpToDate,
    Download,
    Downloading,
    Install,
}

impl PrimaryAction {
    pub fn label(&self) -> String {
        match self {
            Self::CheckForUpdates => "Check for updates".to_string(),
            Self::Checking => "Checking…".to_string(),
            Self::UpToDate => "Up to Date".to_string(),
            Self::Download => "Download".to_string(),
            Self::Downloading => "Downloading...".to_string(),
            Self::Install => "Install".to_string(),
        }
    }

    pub fn is_disabled(&self) -> bool {
        matches!(self, Self::Checking | Self::Downloading)
    }
}

pub fn primary_action(phase: &UpdatePhase) -> Option<PrimaryAction> {
    match phase {
        UpdatePhase::Idle | UpdatePhase::Error { .. } => Some(PrimaryAction::CheckForUpdates),
        UpdatePhase::Checking => Some(PrimaryAction::Checking),
        UpdatePhase::UpToDate => Some(PrimaryAction::UpToDate),
        UpdatePhase::Available(update) if update.has_usable_digest() => {
            Some(PrimaryAction::Download)
        }
        UpdatePhase::Available(_) => None,
        UpdatePhase::Downloading { .. } => Some(PrimaryAction::Downloading),
        UpdatePhase::Staged { .. } => Some(PrimaryAction::Install),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::net::{TcpListener, TcpStream};

    const HELLO_DIGEST: &str =
        "sha256:2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";

    fn temp_dir(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "llama-manager-updater-{label}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn release_json(tag: &str, prerelease: bool, assets: &str) -> String {
        format!(
            r#"{{"tag_name":"{tag}","html_url":"https://github.com/ShadowsDuck/llama-manager-rs/releases/tag/{tag}","prerelease":{prerelease},"assets":[{assets}]}}"#
        )
    }

    fn asset_json(name: &str, size: u64, digest: Option<&str>) -> String {
        let digest_field = match digest {
            Some(value) => format!(r#","digest":"{value}""#),
            None => String::new(),
        };
        format!(
            r#"{{"name":"{name}","size":{size},"browser_download_url":"https://example.test/{name}"{digest_field}}}"#
        )
    }

    fn available_update(tag: &str, digest: Option<&str>) -> AvailableUpdate {
        match parse_latest_release(
            "0.1.0",
            &release_json(tag, false, &asset_json(ASSET_NAME, 5, digest)),
        )
        .unwrap()
        {
            CheckOutcome::Available(update) => update,
            CheckOutcome::UpToDate => panic!("expected available update"),
        }
    }

    #[test]
    fn parses_tags_with_or_without_v_and_rejects_non_semver() {
        assert_eq!(
            parse_version_tag("v1.2.3"),
            Some(Version {
                major: 1,
                minor: 2,
                patch: 3
            })
        );
        assert_eq!(parse_version_tag("1.2.3"), parse_version_tag("v1.2.3"));
        assert_eq!(parse_version_tag("V2.0.0").unwrap().display(), "v2.0.0");
        assert_eq!(parse_version_tag("v1.2"), None);
        assert_eq!(parse_version_tag("v1.2.3.4"), None);
        assert_eq!(parse_version_tag("v1.2.3-beta"), None);
        assert_eq!(parse_version_tag("latest"), None);
        assert_eq!(parse_version_tag("v1.x.3"), None);
    }

    #[test]
    fn newer_equal_and_older_tags_compare_by_numbers() {
        let current = Version::parse("0.1.0").unwrap();
        assert!(Version::parse("0.2.0").unwrap().is_newer_than(&current));
        assert!(Version::parse("0.1.1").unwrap().is_newer_than(&current));
        assert!(Version::parse("1.0.0").unwrap().is_newer_than(&current));
        assert!(!Version::parse("0.1.0").unwrap().is_newer_than(&current));
        assert!(!Version::parse("0.0.9").unwrap().is_newer_than(&current));
        assert!(
            Version::parse("0.10.0")
                .unwrap()
                .is_newer_than(&Version::parse("0.2.0").unwrap())
        );
        assert!(
            !Version::parse("0.2.0")
                .unwrap()
                .is_newer_than(&Version::parse("0.10.0").unwrap())
        );
    }

    #[test]
    fn updater_state_file_round_trips_and_treats_missing_or_corrupt_as_empty() {
        let dir = temp_dir("state-file");
        let path = dir.join(UPDATE_STATE_FILE);
        assert_eq!(UpdaterStateFile::load(&dir), UpdaterStateFile::default());

        let saved = UpdaterStateFile {
            last_run_version: Some("0.2.0".into()),
        };
        saved.save(&dir).unwrap();
        assert_eq!(UpdaterStateFile::load(&dir), saved);

        fs::write(&path, "{not json").unwrap();
        assert_eq!(UpdaterStateFile::load(&dir), UpdaterStateFile::default());

        let rewritten = UpdaterStateFile {
            last_run_version: Some("0.3.0".into()),
        };
        rewritten.save(&dir).unwrap();
        assert_eq!(UpdaterStateFile::load(&dir), rewritten);
        let leftovers: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .filter(|entry| entry.file_name().to_string_lossy().contains(".tmp."))
            .collect();
        assert!(leftovers.is_empty(), "temp files left: {leftovers:?}");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn startup_update_decision_covers_newer_equal_downgrade_and_missing() {
        let show = StartupUpdateDecision {
            show_toast: true,
            save_current: true,
        };
        let save_quietly = StartupUpdateDecision {
            show_toast: false,
            save_current: true,
        };
        let nothing = StartupUpdateDecision {
            show_toast: false,
            save_current: false,
        };
        assert_eq!(startup_update_decision("0.2.0", Some("0.1.0"), false), show);
        assert_eq!(
            startup_update_decision("0.2.0", Some("v0.1.0"), false),
            show
        );
        assert_eq!(
            startup_update_decision("0.1.0", Some("0.1.0"), false),
            nothing
        );
        assert_eq!(
            startup_update_decision("0.1.0", Some("0.1.0"), true),
            nothing
        );
        assert_eq!(
            startup_update_decision("0.1.0", Some("0.2.0"), false),
            save_quietly
        );
        assert_eq!(startup_update_decision("0.1.0", None, true), show);
        assert_eq!(startup_update_decision("0.1.0", None, false), save_quietly);
        assert_eq!(
            startup_update_decision("0.1.0", Some("garbage"), false),
            save_quietly
        );
        assert_eq!(
            startup_update_decision("0.1.0", Some("garbage"), true),
            show
        );
    }

    #[test]
    fn release_tag_url_uses_running_version_label() {
        assert_eq!(current_version_label(), format!("v{}", current_version()));
        assert_eq!(
            release_tag_url("v0.2.0"),
            "https://github.com/ShadowsDuck/llama-manager-rs/releases/tag/v0.2.0"
        );
    }

    #[test]
    fn latest_release_offers_only_strictly_newer_exact_asset() {
        let body = release_json(
            "v0.2.0",
            false,
            &asset_json(ASSET_NAME, 5, Some(HELLO_DIGEST)),
        );
        let outcome = parse_latest_release("0.1.0", &body).unwrap();
        let CheckOutcome::Available(update) = outcome else {
            panic!("expected available update");
        };
        assert_eq!(update.version_label(), "v0.2.0");
        assert_eq!(update.asset.name, ASSET_NAME);
        assert_eq!(update.asset.size, 5);
        assert_eq!(
            update.release_url,
            "https://github.com/ShadowsDuck/llama-manager-rs/releases/tag/v0.2.0"
        );
        assert!(update.has_usable_digest());

        let without_v = release_json(
            "0.2.0",
            false,
            &asset_json(ASSET_NAME, 5, Some(HELLO_DIGEST)),
        );
        assert!(matches!(
            parse_latest_release("0.1.0", &without_v).unwrap(),
            CheckOutcome::Available(_)
        ));

        let equal = release_json(
            "0.1.0",
            false,
            &asset_json(ASSET_NAME, 5, Some(HELLO_DIGEST)),
        );
        assert_eq!(
            parse_latest_release("0.1.0", &equal).unwrap(),
            CheckOutcome::UpToDate
        );
        let older = release_json(
            "v0.0.9",
            false,
            &asset_json(ASSET_NAME, 5, Some(HELLO_DIGEST)),
        );
        assert_eq!(
            parse_latest_release("0.1.0", &older).unwrap(),
            CheckOutcome::UpToDate
        );
        let non_semver = release_json(
            "nightly",
            false,
            &asset_json(ASSET_NAME, 5, Some(HELLO_DIGEST)),
        );
        assert_eq!(
            parse_latest_release("0.1.0", &non_semver).unwrap(),
            CheckOutcome::UpToDate
        );
        let prerelease = release_json(
            "v9.0.0",
            true,
            &asset_json(ASSET_NAME, 5, Some(HELLO_DIGEST)),
        );
        assert_eq!(
            parse_latest_release("0.1.0", &prerelease).unwrap(),
            CheckOutcome::UpToDate
        );
    }

    #[test]
    fn missing_or_wrong_named_asset_is_an_error_with_release_link() {
        let missing = release_json("v0.2.0", false, "");
        let error = parse_latest_release("0.1.0", &missing).unwrap_err();
        assert!(error.message.contains(ASSET_NAME), "{}", error.message);
        assert_eq!(
            error.release_url.as_deref(),
            Some("https://github.com/ShadowsDuck/llama-manager-rs/releases/tag/v0.2.0")
        );

        let wrong = release_json(
            "v0.2.0",
            false,
            &asset_json("llama-manager-rs.zip", 5, Some(HELLO_DIGEST)),
        );
        let error = parse_latest_release("0.1.0", &wrong).unwrap_err();
        assert!(error.message.contains(ASSET_NAME), "{}", error.message);
        assert!(error.release_url.is_some());

        let similar = release_json(
            "v0.2.0",
            false,
            &asset_json("llama-manager-rs.exe.sig", 5, Some(HELLO_DIGEST)),
        );
        assert!(parse_latest_release("0.1.0", &similar).is_err());
    }

    #[test]
    fn parses_sha256_digest_forms_and_rejects_malformed() {
        let upper = HELLO_DIGEST.replace("sha256:", "SHA256:").to_uppercase();
        assert_eq!(
            parse_sha256_digest(&upper).unwrap(),
            HELLO_DIGEST.trim_start_matches("sha256:")
        );
        assert!(
            parse_sha256_digest("sha256:abc")
                .unwrap_err()
                .contains("64")
        );
        assert!(
            parse_sha256_digest(&format!("md5:{}", "a".repeat(64)))
                .unwrap_err()
                .contains("sha256")
        );
        assert!(parse_sha256_digest(&"a".repeat(64)).is_err());
        assert!(parse_sha256_digest(&format!("sha256:{}", "g".repeat(64))).is_err());
        assert_eq!(resolve_digest(None).unwrap(), None);
        assert_eq!(
            resolve_digest(Some(HELLO_DIGEST)).unwrap().as_deref(),
            Some(HELLO_DIGEST.trim_start_matches("sha256:"))
        );
    }

    #[test]
    fn verify_accepts_match_and_rejects_mismatch_malformed_and_size() {
        let dir = temp_dir("verify");
        let file = dir.join("download.bin");
        fs::write(&file, b"hello").unwrap();

        assert!(verify_download(&file, 5, Some(HELLO_DIGEST)).is_ok());
        assert!(verify_download(&file, 0, Some(HELLO_DIGEST)).is_ok());
        assert!(
            verify_download(&file, 5, None)
                .unwrap_err()
                .contains("Missing SHA-256 digest")
        );

        let mismatch = HELLO_DIGEST.replace("2cf2", "0000");
        let error = verify_download(&file, 5, Some(&mismatch)).unwrap_err();
        assert!(error.contains("mismatch"), "{error}");
        assert!(verify_download(&file, 5, Some("sha256:nope")).is_err());
        assert!(verify_download(&file, 5, Some("not-a-digest")).is_err());
        assert!(
            verify_download(&file, 6, Some(HELLO_DIGEST))
                .unwrap_err()
                .contains("size")
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn stages_download_and_replaces_existing_old_backup() {
        let dir = temp_dir("stage");
        let exe = dir.join("llama-manager-rs.exe");
        let download = dir.join("pending.exe");
        let old = old_executable_path(&exe);
        fs::write(&exe, b"old").unwrap();
        fs::write(&old, b"older").unwrap();
        fs::write(&download, b"new").unwrap();

        let returned_old = stage_update(&exe, &download).unwrap();
        assert_eq!(returned_old, old);
        assert_eq!(fs::read(&exe).unwrap(), b"new");
        assert_eq!(fs::read(&old).unwrap(), b"old");
        assert!(!download.exists());

        fs::remove_file(&old).unwrap();
        fs::write(&download, b"newer").unwrap();
        stage_update(&exe, &download).unwrap();
        assert_eq!(fs::read(&exe).unwrap(), b"newer");
        assert_eq!(fs::read(&old).unwrap(), b"new");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn staging_failure_restores_original_executable_name() {
        let dir = temp_dir("rollback");
        let exe = dir.join("llama-manager-rs.exe");
        let missing_download = dir.join("missing.exe");
        let old = old_executable_path(&exe);
        fs::write(&exe, b"original").unwrap();

        let error = stage_update(&exe, &missing_download).unwrap_err();
        assert!(error.contains("restored"), "{error}");
        assert_eq!(fs::read(&exe).unwrap(), b"original");
        assert!(!old.exists());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn restart_spawn_reports_missing_executable() {
        let dir = temp_dir("restart");
        let missing = dir.join("missing.exe");
        let error = spawn_restarted_app(&missing).unwrap_err();
        assert!(error.contains("Could not start"), "{error}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn cleanup_deletes_old_and_retries_after_failure() {
        let dir = temp_dir("cleanup");
        let exe = dir.join("llama-manager-rs.exe");
        let old = old_executable_path(&exe);
        assert!(!cleanup_old_executable(&exe).unwrap());

        fs::write(&old, b"previous").unwrap();
        assert!(cleanup_old_executable(&exe).unwrap());
        assert!(!old.exists());
        assert!(!cleanup_old_executable(&exe).unwrap());

        fs::create_dir(&old).unwrap();
        fs::write(old.join("blocked"), b"x").unwrap();
        assert!(cleanup_old_executable(&exe).is_err());
        assert!(old.exists());
        fs::remove_dir_all(&old).unwrap();
        fs::write(&old, b"previous").unwrap();
        assert!(cleanup_old_executable(&exe).unwrap());
        assert!(!old.exists());

        let _ = fs::remove_dir_all(&dir);
    }

    fn update_state_available(digest: Option<&str>) -> UpdateState {
        let mut state = UpdateState::new();
        assert!(state.begin_check().is_ok());
        state.apply_check_result(Ok(CheckOutcome::Available(available_update(
            "v0.2.0", digest,
        ))));
        state
    }

    #[test]
    fn primary_action_maps_every_phase() {
        let with_digest = available_update("v0.2.0", Some(HELLO_DIGEST));
        let without_digest = available_update("v0.2.0", None);
        let malformed_digest = available_update("v0.2.0", Some("sha256:bad"));

        assert_eq!(
            primary_action(&UpdatePhase::Idle),
            Some(PrimaryAction::CheckForUpdates)
        );
        assert_eq!(
            primary_action(&UpdatePhase::UpToDate),
            Some(PrimaryAction::UpToDate)
        );
        assert_eq!(
            primary_action(&UpdatePhase::Checking),
            Some(PrimaryAction::Checking)
        );
        assert_eq!(
            primary_action(&UpdatePhase::Error {
                message: "boom".into(),
                release_url: None
            }),
            Some(PrimaryAction::CheckForUpdates)
        );
        assert_eq!(
            primary_action(&UpdatePhase::Downloading {
                version: "v0.2.0".into(),
                percent: 42
            }),
            Some(PrimaryAction::Downloading)
        );
        assert_eq!(
            primary_action(&UpdatePhase::Staged {
                version: "v0.2.0".into()
            }),
            Some(PrimaryAction::Install)
        );
        assert_eq!(
            primary_action(&UpdatePhase::Available(with_digest)),
            Some(PrimaryAction::Download)
        );
        assert_eq!(
            primary_action(&UpdatePhase::Available(without_digest)),
            None
        );
        assert_eq!(
            primary_action(&UpdatePhase::Available(malformed_digest)),
            None
        );
    }

    #[test]
    fn primary_action_labels_and_disabled_states() {
        assert_eq!(PrimaryAction::CheckForUpdates.label(), "Check for updates");
        assert_eq!(PrimaryAction::Checking.label(), "Checking…");
        assert_eq!(PrimaryAction::UpToDate.label(), "Up to Date");
        assert_eq!(PrimaryAction::Download.label(), "Download");
        assert_eq!(PrimaryAction::Downloading.label(), "Downloading...");
        assert_eq!(PrimaryAction::Install.label(), "Install");
        assert!(PrimaryAction::Checking.is_disabled());
        assert!(PrimaryAction::Downloading.is_disabled());
        assert!(!PrimaryAction::CheckForUpdates.is_disabled());
        assert!(!PrimaryAction::UpToDate.is_disabled());
        assert!(!PrimaryAction::Download.is_disabled());
        assert!(!PrimaryAction::Install.is_disabled());
    }

    #[test]
    fn single_operation_guard_rejects_overlapping_operations() {
        let mut state = UpdateState::new();
        assert!(state.begin_check().is_ok());
        assert!(state.begin_check().is_err());
        assert!(state.begin_download().is_err());
        assert!(
            state
                .apply_check_result(Ok(CheckOutcome::UpToDate))
                .is_some()
        );

        assert!(state.begin_check().is_ok());
        state.apply_check_result(Ok(CheckOutcome::Available(available_update(
            "v0.2.0",
            Some(HELLO_DIGEST),
        ))));
        assert!(state.begin_download().is_ok());
        assert!(state.begin_check().is_err());
        assert!(state.begin_download().is_err());
        state.set_download_progress(255);
        assert_eq!(
            state.phase,
            UpdatePhase::Downloading {
                version: "v0.2.0".into(),
                percent: 100
            }
        );
    }

    #[test]
    fn staged_update_refuses_checks_and_stages() {
        let mut state = update_state_available(Some(HELLO_DIGEST));
        state.mark_staged("v0.2.0");
        assert!(state.is_staged());
        assert!(state.begin_check().is_err());
        assert!(state.begin_download().is_err());

        let newer = available_update("v0.3.0", Some(HELLO_DIGEST));
        let applied = state.apply_check_result(Ok(CheckOutcome::Available(newer)));
        assert!(applied.is_none());
        assert_eq!(
            state.phase,
            UpdatePhase::Staged {
                version: "v0.2.0".into()
            }
        );

        state.apply_download_failure("failed", None);
        assert_eq!(
            state.phase,
            UpdatePhase::Staged {
                version: "v0.2.0".into()
            }
        );
    }

    #[test]
    fn usable_digest_distinguishes_absence_and_malformed() {
        assert!(available_update("v0.2.0", Some(HELLO_DIGEST)).has_usable_digest());
        assert!(!available_update("v0.2.0", None).has_usable_digest());
        assert!(!available_update("v0.2.0", Some("sha256:bad")).has_usable_digest());
    }

    #[test]
    fn unusable_digest_exposes_release_page_and_blocks_download() {
        for digest in [None, Some("sha256:bad")] {
            let mut state = update_state_available(digest);
            assert!(state.begin_download().is_err());
            assert!(matches!(state.phase, UpdatePhase::Available(_)));
            assert!(state.phase.release_page_url().is_some());
        }
    }

    #[test]
    fn status_summary_covers_every_phase_and_digest_warning() {
        let mut state = UpdateState::new();
        let current = Some(UpdateStatusSummary {
            text: "Current version of the application.".to_string(),
            tone: UpdateStatusTone::Muted,
        });
        assert_eq!(state.status_summary(), current);

        state.begin_check().unwrap();
        assert_eq!(state.status_summary(), current);

        state.apply_check_result(Ok(CheckOutcome::UpToDate));
        assert_eq!(state.status_summary(), current);

        let valid = available_update("v0.2.0", Some(HELLO_DIGEST));
        state.phase = UpdatePhase::Available(valid);
        assert_eq!(
            state.status_summary(),
            Some(UpdateStatusSummary {
                text: "Update available.".to_string(),
                tone: UpdateStatusTone::Info,
            })
        );

        let unusable = Some(UpdateStatusSummary {
            text: "This update can't be verified. Download it from the release page.".to_string(),
            tone: UpdateStatusTone::Warning,
        });
        state.phase = UpdatePhase::Available(available_update("v0.2.0", None));
        assert_eq!(state.status_summary(), unusable);

        state.phase = UpdatePhase::Available(available_update("v0.2.0", Some("sha256:bad")));
        assert_eq!(state.status_summary(), unusable);

        state.phase = UpdatePhase::Downloading {
            version: "v0.2.0".to_string(),
            percent: 37,
        };
        assert_eq!(
            state.status_summary(),
            Some(UpdateStatusSummary {
                text: "Update available.".to_string(),
                tone: UpdateStatusTone::Info,
            })
        );

        state.mark_staged("v0.2.0");
        assert_eq!(
            state.status_summary(),
            Some(UpdateStatusSummary {
                text: "Update available.".to_string(),
                tone: UpdateStatusTone::Info,
            })
        );

        state.phase = UpdatePhase::Error {
            message: "Network offline".to_string(),
            release_url: None,
        };
        assert_eq!(
            state.status_summary(),
            Some(UpdateStatusSummary {
                text: "Network offline".to_string(),
                tone: UpdateStatusTone::Error,
            })
        );
    }

    #[test]
    fn cancel_download_restores_available_and_preserves_staged() {
        let mut state = update_state_available(Some(HELLO_DIGEST));
        let update = state.begin_download().unwrap();
        state.cancel_download(update.clone());
        assert_eq!(state.phase, UpdatePhase::Available(update.clone()));

        state.mark_staged("v0.2.0");
        state.cancel_download(update);
        assert_eq!(
            state.phase,
            UpdatePhase::Staged {
                version: "v0.2.0".to_string(),
            }
        );
    }

    fn read_request_header(stream: &mut TcpStream) -> String {
        let mut request = Vec::new();
        let mut buf = [0u8; 1024];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 {
                break;
            }
            request.extend_from_slice(&buf[..n]);
            if request.windows(4).any(|w| w == b"\r\n\r\n") {
                break;
            }
        }
        String::from_utf8_lossy(&request).to_string()
    }

    fn serve_response(response: Vec<u8>) -> (String, std::thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let request = read_request_header(&mut stream);
            stream.write_all(&response).unwrap();
            request
        });
        (format!("http://{addr}/releases/latest"), handle)
    }

    #[test]
    fn latest_release_request_uses_user_agent_and_github_headers() {
        let body = release_json(
            "v0.2.0",
            false,
            &asset_json(ASSET_NAME, 5, Some(HELLO_DIGEST)),
        );
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        );
        let (url, server) = serve_response(response.into_bytes());

        let outcome = check_for_update_at(&url, "0.1.0").unwrap();
        let request = server.join().unwrap();
        let lower = request.to_lowercase();
        assert!(
            request.starts_with("GET /releases/latest HTTP/1.1"),
            "{request}"
        );
        assert!(lower.contains("user-agent: llama-manager-rs"), "{request}");
        assert!(
            lower.contains("accept: application/vnd.github+json"),
            "{request}"
        );
        let CheckOutcome::Available(update) = outcome else {
            panic!("expected available update");
        };
        assert_eq!(update.version_label(), "v0.2.0");
        assert_eq!(update.tag, "v0.2.0");
    }

    #[test]
    fn network_failure_returns_error_with_release_page_link() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        drop(listener);
        let error =
            check_for_update_at(&format!("http://{addr}/releases/latest"), "0.1.0").unwrap_err();
        assert!(
            error.message.contains("Update check failed"),
            "{}",
            error.message
        );
        assert_eq!(error.release_url.as_deref(), Some(RELEASES_PAGE_URL));
    }

    #[test]
    fn download_and_stage_rejects_unusable_digest_without_touching_executable() {
        let dir = temp_dir("download-unusable-digest");
        let exe = dir.join("llama-manager-rs.exe");
        fs::write(&exe, b"old").unwrap();

        let missing = available_update("v0.2.0", None);
        let error =
            download_and_stage_update(&exe, &missing, &Arc::new(AtomicBool::new(false)), |_, _| {})
                .unwrap_err();
        assert!(error.contains("Missing SHA-256 digest"), "{error}");

        let malformed = available_update("v0.2.0", Some("sha256:bad"));
        let error = download_and_stage_update(
            &exe,
            &malformed,
            &Arc::new(AtomicBool::new(false)),
            |_, _| {},
        )
        .unwrap_err();
        assert!(error.contains("64"), "{error}");

        assert_eq!(fs::read(&exe).unwrap(), b"old");
        assert!(!old_executable_path(&exe).exists());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn downloads_verifies_and_stages_beside_executable() {
        let dir = temp_dir("download-stage");
        let exe = dir.join("llama-manager-rs.exe");
        fs::write(&exe, b"old").unwrap();
        let body = b"hello".to_vec();
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            String::from_utf8_lossy(&body)
        );
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let _ = read_request_header(&mut stream);
            stream.write_all(response.as_bytes()).unwrap();
        });
        let mut update = available_update("v0.2.0", Some(HELLO_DIGEST));
        update.asset.size = 5;
        update.asset.download_url = format!("http://{addr}/llama-manager-rs.exe");
        let cancel = Arc::new(AtomicBool::new(false));
        let mut progress_seen = false;
        let old_path = download_and_stage_update(&exe, &update, &cancel, |received, total| {
            if received == 5 && total == 5 {
                progress_seen = true;
            }
        })
        .unwrap();
        server.join().unwrap();

        assert!(progress_seen);
        assert_eq!(fs::read(&exe).unwrap(), b"hello");
        assert_eq!(fs::read(&old_path).unwrap(), b"old");
        assert_eq!(old_path, old_executable_path(&exe));
        let leftovers: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .filter(|entry| the_entry_is_part(entry.path().as_path()))
            .collect();
        assert!(leftovers.is_empty(), "part files left: {leftovers:?}");

        let _ = fs::remove_dir_all(&dir);
    }

    fn the_entry_is_part(path: &Path) -> bool {
        path.extension().is_some_and(|ext| ext == "part")
    }

    #[test]
    fn download_and_stage_rejects_digest_mismatch_without_touching_executable() {
        let dir = temp_dir("download-bad-digest");
        let exe = dir.join("llama-manager-rs.exe");
        fs::write(&exe, b"old").unwrap();
        let body = b"hello";
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            String::from_utf8_lossy(body)
        );
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let _ = read_request_header(&mut stream);
            stream.write_all(response.as_bytes()).unwrap();
        });
        let bad_digest = format!("sha256:{}", "0".repeat(64));
        let mut update = available_update("v0.2.0", Some(&bad_digest));
        update.asset.size = 5;
        update.asset.download_url = format!("http://{addr}/llama-manager-rs.exe");

        let cancel = Arc::new(AtomicBool::new(false));
        let error = download_and_stage_update(&exe, &update, &cancel, |_, _| {}).unwrap_err();
        server.join().unwrap();
        assert!(error.contains("mismatch"), "{error}");
        assert_eq!(fs::read(&exe).unwrap(), b"old");
        assert!(!old_executable_path(&exe).exists());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn cancelled_download_does_not_touch_executable() {
        let dir = temp_dir("download-cancel");
        let exe = dir.join("llama-manager-rs.exe");
        fs::write(&exe, b"old").unwrap();
        let body = b"hello";
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            String::from_utf8_lossy(body)
        );
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let _ = read_request_header(&mut stream);
            let _ = stream.write_all(response.as_bytes());
        });
        let mut update = available_update("v0.2.0", Some(HELLO_DIGEST));
        update.asset.size = 5;
        update.asset.download_url = format!("http://{addr}/llama-manager-rs.exe");
        let cancel = Arc::new(AtomicBool::new(true));

        let error = download_and_stage_update(&exe, &update, &cancel, |_, _| {}).unwrap_err();
        server.join().unwrap();
        assert_eq!(error, "Download cancelled");
        assert_eq!(fs::read(&exe).unwrap(), b"old");
        assert!(!old_executable_path(&exe).exists());

        let _ = fs::remove_dir_all(&dir);
    }
}
