use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, atomic::AtomicBool};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::atomic_write::write_atomic;
use super::download::{self, FetchError, download_to_part};

pub const APP_DISPLAY_NAME: &str = "Llama Manager RS";
pub const ASSET_NAME: &str = "llama-manager-rs.exe";
pub const LATEST_RELEASE_REDIRECT_URL: &str =
    "https://github.com/ShadowsDuck/llama-manager-rs/releases/latest";
pub const LATEST_RELEASE_URL: &str =
    "https://api.github.com/repos/ShadowsDuck/llama-manager-rs/releases/latest";
pub const RELEASES_PAGE_URL: &str = "https://github.com/ShadowsDuck/llama-manager-rs/releases";
pub const UPDATE_STATE_FILE: &str = "update-state.json";
pub const RESTART_MARKER: &str = "--restart-update";
pub const OLD_CLEANUP_DELAY: Duration = Duration::from_secs(30);
pub const STARTUP_CHECK_DELAY: Duration = Duration::from_secs(2);
pub const AUTO_CHECK_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);
pub const CHECK_CACHE_TTL_SECS: u64 = 5 * 60;
pub const MIN_RATE_LIMIT_RETRY_SECS: u64 = 60;
pub const RATE_LIMIT_MESSAGE: &str =
    "GitHub is temporarily limiting update checks. Try again later.";
const USER_AGENT: &str = "llama-manager-rs";
const GITHUB_ACCEPT: &str = "application/vnd.github+json";

pub fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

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
pub struct CachedRelease {
    #[serde(default)]
    pub tag: String,
    #[serde(default)]
    pub release_url: String,
    #[serde(default)]
    pub asset_download_url: Option<String>,
    #[serde(default)]
    pub asset_size: Option<u64>,
    #[serde(default)]
    pub asset_digest: Option<String>,
}

impl CachedRelease {
    fn from_update(update: &AvailableUpdate) -> Self {
        Self {
            tag: update.tag.clone(),
            release_url: update.release_url.clone(),
            asset_download_url: Some(update.asset.download_url.clone()),
            asset_size: Some(update.asset.size),
            asset_digest: update.asset.digest.clone(),
        }
    }

    fn tag_only(tag: &str, release_url: &str) -> Self {
        Self {
            tag: tag.to_string(),
            release_url: release_url.to_string(),
            ..Default::default()
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdaterStateFile {
    #[serde(default)]
    pub last_run_version: Option<String>,
    #[serde(default)]
    pub cached_release: Option<CachedRelease>,
    #[serde(default)]
    pub checked_at: Option<u64>,
    #[serde(default)]
    pub retry_at: Option<u64>,
    #[serde(default)]
    pub etag: Option<String>,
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

    pub fn clear_cached_release(&mut self) {
        self.cached_release = None;
        self.checked_at = None;
        self.etag = None;
    }
}

pub fn clear_cached_release_file(bootstrap_dir: &Path) -> Result<(), String> {
    let mut state = UpdaterStateFile::load(bootstrap_dir);
    state.clear_cached_release();
    state.save(bootstrap_dir)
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

#[derive(Clone, Deserialize)]
struct GithubAsset {
    name: String,
    #[serde(default)]
    size: u64,
    browser_download_url: String,
    #[serde(default)]
    digest: Option<String>,
}

#[derive(Clone, Deserialize)]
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

fn parse_current_version(current_version: &str) -> Result<Version, UpdateError> {
    Version::parse(current_version).ok_or_else(|| {
        UpdateError::new(
            format!("Invalid current version '{current_version}'"),
            Some(RELEASES_PAGE_URL.to_string()),
        )
    })
}

fn parse_release(body: &str) -> Result<GithubRelease, UpdateError> {
    serde_json::from_str(body).map_err(|error| {
        UpdateError::new(
            format!("Failed to parse latest release: {error}"),
            Some(RELEASES_PAGE_URL.to_string()),
        )
    })
}

fn release_url_or_default(html_url: &str) -> String {
    if html_url.trim().is_empty() {
        RELEASES_PAGE_URL.to_string()
    } else {
        html_url.to_string()
    }
}

fn evaluate_release(
    current: Version,
    release: &GithubRelease,
) -> Result<CheckOutcome, UpdateError> {
    let release_url = release_url_or_default(&release.html_url);
    if release.prerelease || release.draft {
        return Ok(CheckOutcome::UpToDate);
    }
    let Some(latest) = parse_version_tag(&release.tag_name) else {
        return Ok(CheckOutcome::UpToDate);
    };
    if !latest.is_newer_than(&current) {
        return Ok(CheckOutcome::UpToDate);
    }
    let Some(asset) = release.assets.iter().find(|asset| asset.name == ASSET_NAME) else {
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
        tag: release.tag_name.clone(),
        release_url,
        asset: UpdateAsset {
            name: asset.name.clone(),
            size: asset.size,
            download_url: asset.browser_download_url.clone(),
            digest: asset.digest.clone(),
        },
    }))
}

fn evaluate_cached_release(current: Version, cached: &CachedRelease) -> Option<CheckOutcome> {
    let Some(latest) = parse_version_tag(&cached.tag) else {
        return Some(CheckOutcome::UpToDate);
    };
    if !latest.is_newer_than(&current) {
        return Some(CheckOutcome::UpToDate);
    }
    let download_url = cached.asset_download_url.clone()?;
    let size = cached.asset_size?;
    let release_url = if cached.release_url.trim().is_empty() {
        RELEASES_PAGE_URL.to_string()
    } else {
        cached.release_url.clone()
    };
    Some(CheckOutcome::Available(AvailableUpdate {
        version: latest,
        tag: cached.tag.clone(),
        release_url,
        asset: UpdateAsset {
            name: ASSET_NAME.to_string(),
            size,
            download_url,
            digest: cached.asset_digest.clone(),
        },
    }))
}

pub fn parse_redirect_tag(location: &str) -> Option<String> {
    let path = location.trim().split(['?', '#']).next()?;
    let (_, tag) = path.rsplit_once("/releases/tag/")?;
    let tag = tag.trim_end_matches('/');
    if tag.is_empty() || tag.contains('/') {
        return None;
    }
    parse_version_tag(tag)?;
    Some(tag.to_string())
}

struct RedirectTag {
    tag: String,
    release_url: String,
}

fn fetch_redirect_tag(url: &str) -> Option<RedirectTag> {
    let response = download::fetch_response(url, USER_AGENT, "text/html", None, false).ok()?;
    if !(300..400).contains(&response.status) {
        return None;
    }
    let location = response.location?;
    let tag = parse_redirect_tag(&location)?;
    Some(RedirectTag {
        tag,
        release_url: location,
    })
}

fn update_fetch_error(error: FetchError) -> UpdateError {
    let message = match error {
        FetchError::Request(error) => format!("Update check failed: {error}"),
        FetchError::Read(error) => format!("Failed to read update response: {error}"),
    };
    UpdateError::new(message, Some(RELEASES_PAGE_URL.to_string()))
}

fn rate_limit_error() -> UpdateError {
    UpdateError::new(RATE_LIMIT_MESSAGE, Some(RELEASES_PAGE_URL.to_string()))
}

fn api_retry_blocked(state: &UpdaterStateFile, now: u64) -> bool {
    state.retry_at.is_some_and(|retry_at| now < retry_at)
}

fn parse_retry_after(value: &str, now: u64) -> Option<u64> {
    let seconds = value.trim().parse::<u64>().ok()?;
    Some(now.saturating_add(seconds))
}

fn rate_limit_retry_at(
    now: u64,
    retry_after: Option<&str>,
    remaining: Option<&str>,
    reset: Option<&str>,
) -> u64 {
    if let Some(retry_at) = retry_after.and_then(|value| parse_retry_after(value, now)) {
        return retry_at;
    }
    if remaining.map(str::trim) == Some("0")
        && let Some(reset) = reset.and_then(|value| value.trim().parse::<u64>().ok())
    {
        return reset;
    }
    now.saturating_add(MIN_RATE_LIMIT_RETRY_SECS)
}

fn is_rate_limit_response(
    status: u16,
    retry_after: Option<&str>,
    remaining: Option<&str>,
    body: &str,
) -> bool {
    if status == 429 {
        return true;
    }
    if status != 403 {
        return false;
    }
    if retry_after.is_some() || remaining.map(str::trim) == Some("0") {
        return true;
    }
    let body = body.to_ascii_lowercase();
    body.contains("rate limit") || body.contains("abuse")
}

fn fetch_api_update(
    state: &mut UpdaterStateFile,
    current: Version,
    api_url: &str,
    now: u64,
) -> Result<CheckOutcome, UpdateError> {
    let etag = state
        .etag
        .as_deref()
        .filter(|_| state.cached_release.is_some());
    let response = download::fetch_response(api_url, USER_AGENT, GITHUB_ACCEPT, etag, true)
        .map_err(update_fetch_error)?;
    match response.status {
        200 => {
            let release = parse_release(&response.body)?;
            let outcome = evaluate_release(current, &release)?;
            let cached = match &outcome {
                CheckOutcome::Available(update) => CachedRelease::from_update(update),
                CheckOutcome::UpToDate => CachedRelease::tag_only(
                    &release.tag_name,
                    &release_url_or_default(&release.html_url),
                ),
            };
            state.cached_release = Some(cached);
            state.checked_at = Some(now);
            state.etag = response.etag;
            state.retry_at = None;
            Ok(outcome)
        }
        304 => {
            let Some(cached) = state.cached_release.as_ref() else {
                return Err(UpdateError::new(
                    "Update check failed: HTTP 304 without cached release data",
                    Some(RELEASES_PAGE_URL.to_string()),
                ));
            };
            let outcome = evaluate_cached_release(current, cached).ok_or_else(|| {
                UpdateError::new(
                    "Update check failed: cached release data is incomplete",
                    Some(RELEASES_PAGE_URL.to_string()),
                )
            })?;
            state.checked_at = Some(now);
            if response.etag.is_some() {
                state.etag = response.etag;
            }
            state.retry_at = None;
            Ok(outcome)
        }
        403 | 429
            if is_rate_limit_response(
                response.status,
                response.retry_after.as_deref(),
                response.rate_limit_remaining.as_deref(),
                &response.body,
            ) =>
        {
            state.retry_at = Some(rate_limit_retry_at(
                now,
                response.retry_after.as_deref(),
                response.rate_limit_remaining.as_deref(),
                response.rate_limit_reset.as_deref(),
            ));
            Err(rate_limit_error())
        }
        status => Err(UpdateError::new(
            format!("Update check failed: HTTP {status}"),
            Some(RELEASES_PAGE_URL.to_string()),
        )),
    }
}

pub fn check_for_update_with_state(
    state: &mut UpdaterStateFile,
    current_version: &str,
    redirect_url: &str,
    api_url: &str,
    now: u64,
) -> Result<CheckOutcome, UpdateError> {
    let current = parse_current_version(current_version)?;
    if let (Some(checked_at), Some(cached)) = (state.checked_at, state.cached_release.as_ref())
        && now.saturating_sub(checked_at) < CHECK_CACHE_TTL_SECS
        && let Some(outcome) = evaluate_cached_release(current, cached)
    {
        return Ok(outcome);
    }
    if let Some(redirect) = fetch_redirect_tag(redirect_url)
        && let Some(latest) = parse_version_tag(&redirect.tag)
    {
        if !latest.is_newer_than(&current) {
            state.cached_release = Some(CachedRelease::tag_only(
                &redirect.tag,
                &redirect.release_url,
            ));
            state.checked_at = Some(now);
            state.etag = None;
            return Ok(CheckOutcome::UpToDate);
        }
        if api_retry_blocked(state, now) {
            return Err(rate_limit_error());
        }
        return fetch_api_update(state, current, api_url, now);
    }
    if api_retry_blocked(state, now) {
        return Err(rate_limit_error());
    }
    fetch_api_update(state, current, api_url, now)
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

pub fn download_and_stage_update_with_state(
    bootstrap_dir: &Path,
    exe_path: &Path,
    update: &AvailableUpdate,
    cancel: &Arc<AtomicBool>,
    on_progress: impl FnMut(u64, u64),
) -> Result<PathBuf, String> {
    let result = download_and_stage_update(exe_path, update, cancel, on_progress);
    if let Err(error) = &result
        && error.as_str() != download::DOWNLOAD_CANCELLED
    {
        let _ = clear_cached_release_file(bootstrap_dir);
    }
    result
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

    fn parse_latest_release(
        current_version: &str,
        body: &str,
    ) -> Result<CheckOutcome, UpdateError> {
        let current = parse_current_version(current_version)?;
        let release = parse_release(body)?;
        evaluate_release(current, &release)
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
            cached_release: Some(CachedRelease::from_update(&available_update(
                "v0.2.0",
                Some(HELLO_DIGEST),
            ))),
            checked_at: Some(1000),
            retry_at: Some(2000),
            etag: Some("\"release-1\"".into()),
        };
        saved.save(&dir).unwrap();
        assert_eq!(UpdaterStateFile::load(&dir), saved);

        fs::write(&path, r#"{"last_run_version":"0.1.0"}"#).unwrap();
        let loaded = UpdaterStateFile::load(&dir);
        assert_eq!(loaded.last_run_version.as_deref(), Some("0.1.0"));
        assert_eq!(loaded.cached_release, None);
        assert_eq!(loaded.checked_at, None);
        assert_eq!(loaded.retry_at, None);
        assert_eq!(loaded.etag, None);

        fs::write(&path, "{not json").unwrap();
        assert_eq!(UpdaterStateFile::load(&dir), UpdaterStateFile::default());

        let rewritten = UpdaterStateFile {
            last_run_version: Some("0.3.0".into()),
            ..Default::default()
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

    fn response_with(status: &str, headers: &[(&str, &str)], body: &str) -> Vec<u8> {
        let mut response = format!(
            "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n",
            body.len()
        );
        for (name, value) in headers {
            response.push_str(&format!("{name}: {value}\r\n"));
        }
        response.push_str("\r\n");
        response.push_str(body);
        response.into_bytes()
    }

    fn redirect_response(location: &str) -> Vec<u8> {
        response_with("302 Found", &[("Location", location)], "")
    }

    fn release_tag_location(tag: &str) -> String {
        format!("https://github.com/ShadowsDuck/llama-manager-rs/releases/tag/{tag}")
    }

    fn serve_sequence(responses: Vec<Vec<u8>>) -> (String, std::thread::JoinHandle<Vec<String>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = std::thread::spawn(move || {
            let mut requests = Vec::with_capacity(responses.len());
            for response in responses {
                let (mut stream, _) = listener.accept().unwrap();
                let request = read_request_header(&mut stream);
                stream.write_all(&response).unwrap();
                requests.push(request);
            }
            requests
        });
        (format!("http://{addr}"), handle)
    }

    fn unreachable_base() -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        drop(listener);
        format!("http://{addr}")
    }

    #[test]
    fn parse_redirect_tag_extracts_semver_tag_from_location() {
        assert_eq!(
            parse_redirect_tag(&release_tag_location("v0.2.0")).as_deref(),
            Some("v0.2.0")
        );
        assert_eq!(
            parse_redirect_tag(&format!("{}?source=latest", release_tag_location("0.2.0")))
                .as_deref(),
            Some("0.2.0")
        );
        assert_eq!(
            parse_redirect_tag(&format!("{}/", release_tag_location("v0.2.0"))).as_deref(),
            Some("v0.2.0")
        );
        assert_eq!(
            parse_redirect_tag("https://github.com/ShadowsDuck/llama-manager-rs/releases/latest"),
            None
        );
        assert_eq!(parse_redirect_tag(&release_tag_location("latest")), None);
        assert_eq!(parse_redirect_tag(&release_tag_location("v0.2")), None);
        assert_eq!(
            parse_redirect_tag(&format!("{}/extra", release_tag_location("v0.2.0"))),
            None
        );
        assert_eq!(parse_redirect_tag(""), None);
    }

    #[test]
    fn latest_release_request_uses_redirect_then_api_and_caches_release() {
        let body = release_json(
            "v0.2.0",
            false,
            &asset_json(ASSET_NAME, 5, Some(HELLO_DIGEST)),
        );
        let (base, server) = serve_sequence(vec![
            redirect_response(&release_tag_location("v0.2.0")),
            response_with(
                "200 OK",
                &[
                    ("Content-Type", "application/json"),
                    ("ETag", "\"release-1\""),
                ],
                &body,
            ),
        ]);
        let mut state = UpdaterStateFile::default();
        let outcome = check_for_update_with_state(
            &mut state,
            "0.1.0",
            &format!("{base}/releases/latest"),
            &format!("{base}/api/releases/latest"),
            1000,
        )
        .unwrap();
        let requests = server.join().unwrap();
        assert_eq!(requests.len(), 2);
        assert!(
            requests[0].starts_with("GET /releases/latest HTTP/1.1"),
            "{}",
            requests[0]
        );
        let api_request = requests[1].to_lowercase();
        assert!(
            requests[1].starts_with("GET /api/releases/latest HTTP/1.1"),
            "{}",
            requests[1]
        );
        assert!(
            api_request.contains("user-agent: llama-manager-rs"),
            "{}",
            requests[1]
        );
        assert!(
            api_request.contains("accept: application/vnd.github+json"),
            "{}",
            requests[1]
        );
        assert!(!api_request.contains("if-none-match"), "{}", requests[1]);
        let CheckOutcome::Available(update) = outcome else {
            panic!("expected available update");
        };
        assert_eq!(update.version_label(), "v0.2.0");
        assert_eq!(update.tag, "v0.2.0");
        assert_eq!(state.etag.as_deref(), Some("\"release-1\""));
        assert_eq!(state.checked_at, Some(1000));
        assert_eq!(state.retry_at, None);
        let cached = state.cached_release.expect("release cached");
        assert_eq!(cached.tag, "v0.2.0");
        assert_eq!(cached.release_url, release_tag_location("v0.2.0"));
        assert_eq!(
            cached.asset_download_url.as_deref(),
            Some("https://example.test/llama-manager-rs.exe")
        );
        assert_eq!(cached.asset_size, Some(5));
        assert_eq!(cached.asset_digest.as_deref(), Some(HELLO_DIGEST));
    }

    #[test]
    fn redirect_up_to_date_skips_api_for_equal_or_older_tags() {
        for tag in ["v0.1.0", "v0.0.9"] {
            let location = release_tag_location(tag);
            let (base, server) = serve_sequence(vec![redirect_response(&location)]);
            let mut state = UpdaterStateFile::default();
            let outcome = check_for_update_with_state(
                &mut state,
                "0.1.0",
                &format!("{base}/releases/latest"),
                &format!("{base}/api/releases/latest"),
                500,
            )
            .unwrap();
            let requests = server.join().unwrap();
            assert_eq!(requests.len(), 1);
            assert_eq!(outcome, CheckOutcome::UpToDate);
            let cached = state.cached_release.expect("tag cached");
            assert_eq!(cached.tag, tag);
            assert_eq!(cached.release_url, location);
            assert_eq!(cached.asset_download_url, None);
            assert_eq!(state.checked_at, Some(500));
            assert_eq!(state.etag, None);
        }
    }

    #[test]
    fn redirect_without_parseable_tag_falls_back_to_api() {
        let body = release_json(
            "v0.2.0",
            false,
            &asset_json(ASSET_NAME, 5, Some(HELLO_DIGEST)),
        );
        let redirects = vec![
            response_with("200 OK", &[], ""),
            redirect_response("https://github.com/ShadowsDuck/llama-manager-rs/releases"),
            redirect_response(&release_tag_location("latest")),
            response_with("500 Internal Server Error", &[], ""),
        ];
        for redirect in redirects {
            let (base, server) = serve_sequence(vec![
                redirect,
                response_with(
                    "200 OK",
                    &[("Content-Type", "application/json"), ("ETag", "\"r\"")],
                    &body,
                ),
            ]);
            let mut state = UpdaterStateFile::default();
            let outcome = check_for_update_with_state(
                &mut state,
                "0.1.0",
                &format!("{base}/releases/latest"),
                &format!("{base}/api/releases/latest"),
                1000,
            )
            .unwrap();
            let requests = server.join().unwrap();
            assert_eq!(requests.len(), 2);
            assert!(matches!(outcome, CheckOutcome::Available(_)));
            assert!(state.cached_release.is_some());
        }

        let (base, server) = serve_sequence(vec![response_with(
            "200 OK",
            &[("Content-Type", "application/json")],
            &body,
        )]);
        let mut state = UpdaterStateFile::default();
        let outcome = check_for_update_with_state(
            &mut state,
            "0.1.0",
            &format!("{}/releases/latest", unreachable_base()),
            &format!("{base}/api/releases/latest"),
            1000,
        )
        .unwrap();
        let requests = server.join().unwrap();
        assert_eq!(requests.len(), 1);
        assert!(matches!(outcome, CheckOutcome::Available(_)));
    }

    #[test]
    fn cache_reuses_successful_check_for_five_minutes_and_compares_running_version() {
        let base = unreachable_base();
        let redirect_url = format!("{base}/releases/latest");
        let api_url = format!("{base}/api/releases/latest");
        let update = available_update("v0.2.0", Some(HELLO_DIGEST));
        let mut state = UpdaterStateFile {
            cached_release: Some(CachedRelease::from_update(&update)),
            checked_at: Some(1000),
            ..Default::default()
        };
        let fresh_now = 1000 + CHECK_CACHE_TTL_SECS - 1;
        assert_eq!(
            check_for_update_with_state(&mut state, "0.1.0", &redirect_url, &api_url, fresh_now)
                .unwrap(),
            CheckOutcome::Available(update.clone())
        );
        assert_eq!(
            check_for_update_with_state(&mut state, "0.2.0", &redirect_url, &api_url, fresh_now)
                .unwrap(),
            CheckOutcome::UpToDate
        );
        assert_eq!(
            check_for_update_with_state(&mut state, "0.3.0", &redirect_url, &api_url, fresh_now)
                .unwrap(),
            CheckOutcome::UpToDate
        );

        let mut up_to_date_state = UpdaterStateFile {
            cached_release: Some(CachedRelease::tag_only("v0.1.0", RELEASES_PAGE_URL)),
            checked_at: Some(1000),
            ..Default::default()
        };
        assert_eq!(
            check_for_update_with_state(
                &mut up_to_date_state,
                "0.1.0",
                &redirect_url,
                &api_url,
                fresh_now
            )
            .unwrap(),
            CheckOutcome::UpToDate
        );

        let error = check_for_update_with_state(
            &mut state,
            "0.1.0",
            &redirect_url,
            &api_url,
            1000 + CHECK_CACHE_TTL_SECS,
        )
        .unwrap_err();
        assert!(
            error.message.contains("Update check failed"),
            "{}",
            error.message
        );
        assert_eq!(error.release_url.as_deref(), Some(RELEASES_PAGE_URL));
    }

    #[test]
    fn conditional_api_request_reuses_cached_release_on_304() {
        let cached_update = available_update("v0.2.0", Some(HELLO_DIGEST));
        let mut state = UpdaterStateFile {
            cached_release: Some(CachedRelease::from_update(&cached_update)),
            checked_at: Some(1000),
            etag: Some("W/\"release-1\"".into()),
            ..Default::default()
        };
        let (base, server) = serve_sequence(vec![
            redirect_response(&release_tag_location("v0.2.0")),
            response_with("304 Not Modified", &[], ""),
        ]);
        let now = 1000 + CHECK_CACHE_TTL_SECS;
        let outcome = check_for_update_with_state(
            &mut state,
            "0.1.0",
            &format!("{base}/releases/latest"),
            &format!("{base}/api/releases/latest"),
            now,
        )
        .unwrap();
        let requests = server.join().unwrap();
        assert_eq!(requests.len(), 2);
        let api_request = requests[1].to_lowercase();
        assert!(
            api_request.contains("if-none-match: w/\"release-1\""),
            "{}",
            requests[1]
        );
        assert_eq!(outcome, CheckOutcome::Available(cached_update.clone()));
        assert_eq!(state.checked_at, Some(now));
        assert_eq!(state.etag.as_deref(), Some("W/\"release-1\""));
        assert_eq!(
            state.cached_release,
            Some(CachedRelease::from_update(&cached_update))
        );
    }

    #[test]
    fn rate_limit_retry_times_follow_headers() {
        let now = 1000;
        assert_eq!(
            rate_limit_retry_at(now, Some("120"), Some("0"), Some("5000")),
            1120
        );
        assert_eq!(
            rate_limit_retry_at(now, None, Some("0"), Some("5000")),
            5000
        );
        assert_eq!(rate_limit_retry_at(now, Some(" 15 "), None, None), 1015);
        assert_eq!(
            rate_limit_retry_at(now, None, None, Some("5000")),
            1000 + MIN_RATE_LIMIT_RETRY_SECS
        );
        assert_eq!(
            rate_limit_retry_at(now, Some("not-a-number"), Some("0"), Some("5000")),
            5000
        );
        assert_eq!(
            rate_limit_retry_at(now, Some("bad"), None, None),
            1000 + MIN_RATE_LIMIT_RETRY_SECS
        );
        assert_eq!(
            rate_limit_retry_at(now, None, Some("0"), None),
            1000 + MIN_RATE_LIMIT_RETRY_SECS
        );
        assert_eq!(
            rate_limit_retry_at(now, None, Some("55"), Some("5000")),
            1000 + MIN_RATE_LIMIT_RETRY_SECS
        );
        assert!(parse_retry_after("Wed, 21 Oct 2015 07:28:00 GMT", now).is_none());
    }

    #[test]
    fn rate_limit_detection_distinguishes_non_rate_limit_403() {
        assert!(is_rate_limit_response(429, None, None, ""));
        assert!(is_rate_limit_response(403, Some("60"), None, ""));
        assert!(is_rate_limit_response(403, None, Some("0"), ""));
        assert!(is_rate_limit_response(
            403,
            None,
            None,
            "API rate limit exceeded"
        ));
        assert!(is_rate_limit_response(
            403,
            None,
            None,
            "You have exceeded a secondary rate limit"
        ));
        assert!(is_rate_limit_response(403, None, None, "abuse detection"));
        assert!(!is_rate_limit_response(403, None, None, "Forbidden"));
        assert!(!is_rate_limit_response(403, None, Some("5"), ""));
        assert!(!is_rate_limit_response(500, None, Some("0"), "rate limit"));
    }

    #[test]
    fn api_rate_limit_sets_retry_at_and_returns_rate_limit_message() {
        let cases = vec![
            (
                response_with("403 Forbidden", &[("Retry-After", "120")], ""),
                1120,
            ),
            (
                response_with(
                    "403 Forbidden",
                    &[
                        ("X-RateLimit-Remaining", "0"),
                        ("X-RateLimit-Reset", "5000"),
                    ],
                    "",
                ),
                5000,
            ),
            (
                response_with("403 Forbidden", &[], "API rate limit exceeded"),
                1060,
            ),
            (response_with("429 Too Many Requests", &[], ""), 1060),
        ];
        for (api_response, expected_retry_at) in cases {
            let (base, server) = serve_sequence(vec![
                redirect_response(&release_tag_location("v0.2.0")),
                api_response,
            ]);
            let mut state = UpdaterStateFile::default();
            let error = check_for_update_with_state(
                &mut state,
                "0.1.0",
                &format!("{base}/releases/latest"),
                &format!("{base}/api/releases/latest"),
                1000,
            )
            .unwrap_err();
            let requests = server.join().unwrap();
            assert_eq!(requests.len(), 2);
            assert_eq!(error.message, RATE_LIMIT_MESSAGE);
            assert_eq!(error.release_url.as_deref(), Some(RELEASES_PAGE_URL));
            assert_eq!(state.retry_at, Some(expected_retry_at));
            assert_eq!(state.cached_release, None);
        }
    }

    #[test]
    fn non_rate_limit_403_is_a_normal_error_without_retry_cooldown() {
        let (base, server) = serve_sequence(vec![
            redirect_response(&release_tag_location("v0.2.0")),
            response_with(
                "403 Forbidden",
                &[("X-RateLimit-Remaining", "42")],
                "Forbidden",
            ),
        ]);
        let mut state = UpdaterStateFile::default();
        let error = check_for_update_with_state(
            &mut state,
            "0.1.0",
            &format!("{base}/releases/latest"),
            &format!("{base}/api/releases/latest"),
            1000,
        )
        .unwrap_err();
        let requests = server.join().unwrap();
        assert_eq!(requests.len(), 2);
        assert!(
            error.message.contains("Update check failed"),
            "{}",
            error.message
        );
        assert_ne!(error.message, RATE_LIMIT_MESSAGE);
        assert_eq!(error.release_url.as_deref(), Some(RELEASES_PAGE_URL));
        assert_eq!(state.retry_at, None);
        assert_eq!(state.cached_release, None);
    }

    #[test]
    fn retry_at_blocks_api_but_not_redirect_check() {
        let (base, server) =
            serve_sequence(vec![redirect_response(&release_tag_location("v0.2.0"))]);
        let mut state = UpdaterStateFile {
            retry_at: Some(2000),
            ..Default::default()
        };
        let error = check_for_update_with_state(
            &mut state,
            "0.1.0",
            &format!("{base}/releases/latest"),
            &format!("{base}/api/releases/latest"),
            1000,
        )
        .unwrap_err();
        let requests = server.join().unwrap();
        assert_eq!(requests.len(), 1);
        assert_eq!(error.message, RATE_LIMIT_MESSAGE);
        assert_eq!(error.release_url.as_deref(), Some(RELEASES_PAGE_URL));
        assert_eq!(state.retry_at, Some(2000));
        assert_eq!(state.cached_release, None);

        let (base, server) =
            serve_sequence(vec![redirect_response(&release_tag_location("v0.1.0"))]);
        let mut state = UpdaterStateFile {
            retry_at: Some(2000),
            ..Default::default()
        };
        let outcome = check_for_update_with_state(
            &mut state,
            "0.1.0",
            &format!("{base}/releases/latest"),
            &format!("{base}/api/releases/latest"),
            1000,
        )
        .unwrap();
        let requests = server.join().unwrap();
        assert_eq!(requests.len(), 1);
        assert_eq!(outcome, CheckOutcome::UpToDate);
        assert_eq!(state.retry_at, Some(2000));
        assert_eq!(state.cached_release.unwrap().tag, "v0.1.0");

        assert!(api_retry_blocked(
            &UpdaterStateFile {
                retry_at: Some(2000),
                ..Default::default()
            },
            1999
        ));
        assert!(!api_retry_blocked(
            &UpdaterStateFile {
                retry_at: Some(2000),
                ..Default::default()
            },
            2000
        ));
        assert!(!api_retry_blocked(&UpdaterStateFile::default(), 1000));
    }

    #[test]
    fn network_failure_returns_error_with_release_page_link() {
        let base = unreachable_base();
        let mut state = UpdaterStateFile::default();
        let error = check_for_update_with_state(
            &mut state,
            "0.1.0",
            &format!("{base}/releases/latest"),
            &format!("{base}/api/releases/latest"),
            1000,
        )
        .unwrap_err();
        assert!(
            error.message.contains("Update check failed"),
            "{}",
            error.message
        );
        assert_eq!(error.release_url.as_deref(), Some(RELEASES_PAGE_URL));
    }

    #[test]
    fn clearing_cached_release_preserves_version_and_retry_state() {
        let dir = temp_dir("clear-cache");
        let state = UpdaterStateFile {
            last_run_version: Some("0.1.0".into()),
            cached_release: Some(CachedRelease::from_update(&available_update(
                "v0.2.0",
                Some(HELLO_DIGEST),
            ))),
            checked_at: Some(1000),
            retry_at: Some(2000),
            etag: Some("\"etag\"".into()),
        };
        state.save(&dir).unwrap();
        clear_cached_release_file(&dir).unwrap();
        let loaded = UpdaterStateFile::load(&dir);
        assert_eq!(loaded.last_run_version.as_deref(), Some("0.1.0"));
        assert_eq!(loaded.cached_release, None);
        assert_eq!(loaded.checked_at, None);
        assert_eq!(loaded.retry_at, Some(2000));
        assert_eq!(loaded.etag, None);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn failed_download_or_digest_verification_clears_cached_release() {
        let dir = temp_dir("download-clears-cache");
        let bootstrap = dir.join("bootstrap");
        let exe = dir.join("llama-manager-rs.exe");
        fs::write(&exe, b"old").unwrap();
        let cached_state = || UpdaterStateFile {
            cached_release: Some(CachedRelease::from_update(&available_update(
                "v0.2.0",
                Some(HELLO_DIGEST),
            ))),
            checked_at: Some(1000),
            etag: Some("\"etag\"".into()),
            ..Default::default()
        };

        cached_state().save(&bootstrap).unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let _ = read_request_header(&mut stream);
            let _ = stream.write_all(&response_with("200 OK", &[], "hello"));
        });
        let bad_digest = format!("sha256:{}", "0".repeat(64));
        let mut update = available_update("v0.2.0", Some(&bad_digest));
        update.asset.size = 5;
        update.asset.download_url = format!("http://{addr}/llama-manager-rs.exe");
        let error = download_and_stage_update_with_state(
            &bootstrap,
            &exe,
            &update,
            &Arc::new(AtomicBool::new(false)),
            |_, _| {},
        )
        .unwrap_err();
        server.join().unwrap();
        assert!(error.contains("mismatch"), "{error}");
        assert_eq!(UpdaterStateFile::load(&bootstrap).cached_release, None);
        assert_eq!(fs::read(&exe).unwrap(), b"old");

        cached_state().save(&bootstrap).unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let _ = read_request_header(&mut stream);
            let _ = stream.write_all(&response_with("404 Not Found", &[], ""));
        });
        let mut update = available_update("v0.2.0", Some(HELLO_DIGEST));
        update.asset.download_url = format!("http://{addr}/llama-manager-rs.exe");
        let error = download_and_stage_update_with_state(
            &bootstrap,
            &exe,
            &update,
            &Arc::new(AtomicBool::new(false)),
            |_, _| {},
        )
        .unwrap_err();
        server.join().unwrap();
        assert!(error.contains("Download failed"), "{error}");
        assert_eq!(UpdaterStateFile::load(&bootstrap).cached_release, None);
        assert_eq!(fs::read(&exe).unwrap(), b"old");
        let _ = fs::remove_dir_all(&dir);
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
