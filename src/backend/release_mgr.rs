use flate2::read::MultiGzDecoder;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{ErrorKind, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, atomic::AtomicBool};

use super::models_mgr::{DownloadProgress, format_bytes};
use super::settings::AppSettings;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseAsset {
    pub name: String,
    pub size: u64,
    pub download_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseInfo {
    pub tag: String,
    pub name: String,
    pub published_at: String,
    pub assets: Vec<ReleaseAsset>,
    pub is_current: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledVersionInfo {
    pub id: String,
    pub tag: String,
    pub variant: String,
    pub variant_name: String,
    pub executable_path: String,
    pub size_bytes: u64,
    pub size_display: String,
    pub is_active: bool,
}

pub fn server_exe_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "llama-server.exe"
    } else {
        "llama-server"
    }
}

pub fn is_asset_compatible_with_host(asset_name: &str) -> bool {
    let name = asset_name.to_lowercase();
    if name.contains("xcframework") || name.ends_with(".dmg") || name.contains("android") {
        return false;
    }
    if cfg!(target_os = "windows") {
        if !name.contains("win") {
            return false;
        }
        if cfg!(target_arch = "aarch64") {
            return name.contains("arm64");
        }
        return (name.contains("x64") || name.contains("win"))
            && !name.contains("arm64")
            && !name.contains("ubuntu")
            && !name.contains("macos");
    }
    if cfg!(target_os = "linux") {
        if (!name.contains("ubuntu") && !name.contains("linux"))
            || name.contains("s390x")
            || name.contains("snapdragon")
        {
            return false;
        }
        if cfg!(target_arch = "aarch64") {
            return name.contains("arm64");
        }
        return name.contains("x64") && !name.contains("arm64");
    }
    if cfg!(target_os = "macos") {
        if !name.contains("macos") {
            return false;
        }
        if cfg!(target_arch = "aarch64") {
            return name.contains("arm64");
        }
        return name.contains("x64");
    }
    false
}

pub fn is_specialized_build(lower: &str) -> bool {
    [
        "openvino",
        "sycl",
        "opencl",
        "adreno",
        "snapdragon",
        "s390x",
        "xcframework",
    ]
    .iter()
    .any(|s| lower.contains(s))
}

pub fn cuda_version_of(lower: &str) -> String {
    if let Some(idx) = lower.find("cuda-") {
        let rest = &lower[idx + 5..];
        let mut dots = 0;
        let mut end = 0;
        for b in rest.bytes() {
            if b.is_ascii_digit() {
                end += 1;
            } else if b == b'.' && dots < 1 {
                dots += 1;
                end += 1;
            } else {
                break;
            }
        }
        if end > 0 {
            return rest[..end].trim_matches('.').to_string();
        }
    }
    for v in ["cu13", "cu12", "cu11"] {
        if lower.contains(v) {
            return v.to_string();
        }
    }
    String::new()
}

pub fn score_primary_asset(lower: &str, variant: &str) -> i32 {
    if !lower.starts_with("llama-") {
        return -1;
    }
    match variant {
        "metal" => {
            if !lower.contains("macos") {
                -1
            } else if lower.contains("arm64") {
                20
            } else {
                10
            }
        }
        "cuda" => {
            if !(lower.contains("cuda")
                || lower.contains("cu12")
                || lower.contains("cu13")
                || lower.contains("cu11"))
                || is_specialized_build(lower)
            {
                return -1;
            }
            let bonus = [
                ("13.4", 25),
                ("13.0", 24),
                ("12.8", 20),
                ("12.6", 18),
                ("12.4", 16),
                ("12.2", 14),
                ("11.8", 10),
            ]
            .iter()
            .filter(|(v, _)| lower.contains(v))
            .map(|(_, pts)| *pts)
            .max()
            .unwrap_or(0);
            10 + bonus
        }
        "rocm" => {
            if !lower.contains("rocm") {
                return -1;
            }
            let bonus = ["10.0", "6.2", "6.1", "6.0", "5.7"]
                .iter()
                .any(|v| lower.contains(v));
            if bonus { 15 } else { 10 }
        }
        "vulkan" => {
            if !lower.contains("vulkan") || is_specialized_build(lower) {
                -1
            } else {
                10
            }
        }
        "cpu" => {
            if is_specialized_build(lower)
                || lower.contains("cuda")
                || lower.contains("vulkan")
                || lower.contains("rocm")
                || lower.contains("sycl")
                || lower.contains("cudart")
            {
                return -1;
            }
            if lower.contains("cpu") || lower.contains("avx") {
                20
            } else if lower.contains("macos") {
                10
            } else {
                5
            }
        }
        _ => -1,
    }
}

pub fn variant_display_name(variant: &str) -> &'static str {
    match variant {
        "cuda" => "NVIDIA CUDA (RTX / GTX)",
        "vulkan" => "Vulkan GPU (AMD / Intel / NVIDIA)",
        "rocm" => "AMD ROCm",
        "metal" => "Apple Metal (Unified GPU)",
        _ => "Host CPU (AVX2 / ARM)",
    }
}

pub fn get_installed_versions(
    app_data_dir: &Path,
    active_version: &str,
) -> Vec<InstalledVersionInfo> {
    let backends_dir = app_data_dir.join("backends");
    let exe_name = server_exe_name();
    let mut versions = Vec::new();

    if let Ok(entries) = fs::read_dir(&backends_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let id = entry.file_name().to_string_lossy().to_string();
            let exe = path.join(exe_name);
            if !exe.exists() {
                continue;
            }
            let (tag, variant) = if let Some((t, v)) = id.rsplit_once('-') {
                (t.to_string(), v.to_string())
            } else {
                ("installed".to_string(), id.clone())
            };
            let size_bytes = dir_size(&path);
            versions.push(InstalledVersionInfo {
                is_active: id == active_version,
                id,
                tag,
                variant_name: variant_display_name(&variant).to_string(),
                variant,
                executable_path: exe.to_string_lossy().to_string(),
                size_display: format_bytes(size_bytes),
                size_bytes,
            });
        }
    }

    versions.sort_by(|a, b| b.id.cmp(&a.id));
    versions
}

pub fn resolve_active_bin_dir(
    app_data_dir: &Path,
    active_version: &str,
    active_backend: &str,
) -> PathBuf {
    let backends = app_data_dir.join("backends");
    let exe = server_exe_name();

    let active_dir = if active_version.is_empty() {
        None
    } else {
        let cand = backends.join(active_version);
        cand.join(exe).exists().then_some(cand)
    };
    let active_variant = active_version.rsplit_once('-').map(|(_, v)| v);

    // The backend picked in Settings wins over a stale active version. Without
    // this, switching CUDA -> Vulkan had no effect while an active version was
    // still recorded (C-04).
    if !active_backend.is_empty()
        && active_variant != Some(active_backend)
        && let Some(dir) = newest_bin_dir_for_variant(&backends, exe, Some(active_backend))
    {
        return dir;
    }
    if let Some(dir) = active_dir {
        return dir;
    }

    let preferred = (!active_backend.is_empty()).then_some(active_backend);
    newest_bin_dir_for_variant(&backends, exe, preferred)
        .unwrap_or_else(|| app_data_dir.join("bin"))
}

/// Returns the bin directory of the newest installed backend (highest id),
/// optionally restricted to one variant.
fn newest_bin_dir_for_variant(
    backends: &Path,
    exe: &str,
    variant: Option<&str>,
) -> Option<PathBuf> {
    let entries = fs::read_dir(backends).ok()?;
    entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if !path.is_dir() || !path.join(exe).exists() {
                return None;
            }
            let id = entry.file_name().to_string_lossy().to_string();
            if let Some(wanted) = variant {
                let dir_variant = id.rsplit_once('-').map(|(_, v)| v).unwrap_or(id.as_str());
                if dir_variant != wanted {
                    return None;
                }
            }
            Some((id, path))
        })
        .max_by(|a, b| a.0.cmp(&b.0))
        .map(|(_, path)| path)
}

pub fn repair_variant_for_host(configured: &str, recommended: &str, os: &str) -> String {
    let trimmed = configured.trim();
    let mut variant = if !trimmed.is_empty() {
        trimmed.to_string()
    } else if !recommended.trim().is_empty() {
        recommended.trim().to_string()
    } else if os == "macos" {
        "metal".to_string()
    } else {
        "cpu".to_string()
    };
    match os {
        "macos" if matches!(variant.as_str(), "cuda" | "vulkan" | "rocm") => {
            variant = "metal".to_string();
        }
        "windows" if matches!(variant.as_str(), "metal" | "rocm") => {
            variant = "cpu".to_string();
        }
        "linux" if variant == "metal" => {
            variant = "cpu".to_string();
        }
        _ => {}
    }
    variant
}

pub fn repair_active_backend(
    app_data_dir: &Path,
    settings: &mut AppSettings,
    recommended: &str,
    os: &str,
) -> Vec<String> {
    let mut lines = Vec::new();
    let backends_dir = app_data_dir.join("backends");
    if !backends_dir.is_dir() {
        match fs::create_dir_all(&backends_dir) {
            Ok(()) => lines.push(format!(
                "[repair] Created missing backends directory {}",
                backends_dir.display()
            )),
            Err(e) => lines.push(format!(
                "[repair] Could not create backends directory {}: {e}",
                backends_dir.display()
            )),
        }
    }
    let host_variant = repair_variant_for_host(&settings.active_backend, recommended, os);
    if host_variant != settings.active_backend {
        lines.push(format!(
            "[repair] Backend variant {} is not usable on {os}; corrected to {host_variant}",
            settings.active_backend
        ));
        settings.active_backend = host_variant;
    }
    let usable = |v: &InstalledVersionInfo| {
        repair_variant_for_host(&v.variant, recommended, os) == v.variant
    };
    let installed = get_installed_versions(app_data_dir, &settings.active_version);
    if installed.is_empty() {
        if !settings.active_version.is_empty() {
            lines.push(format!(
                "[repair] Active version {} is not installed; cleared",
                settings.active_version
            ));
            settings.active_version.clear();
        }
        return lines;
    }
    if let Some(current) = installed
        .iter()
        .find(|v| v.id == settings.active_version)
        .filter(|v| usable(v))
    {
        if current.variant != settings.active_backend {
            lines.push(format!(
                "[repair] Active backend corrected to {} for {}",
                current.variant, current.id
            ));
            settings.active_backend = current.variant.clone();
        }
        return lines;
    }
    let chosen = installed
        .iter()
        .find(|v| usable(v) && v.variant == settings.active_backend)
        .or_else(|| installed.iter().find(|v| usable(v)))
        .or_else(|| installed.first())
        .expect("installed is non-empty");
    let chosen_id = chosen.id.clone();
    let chosen_variant = chosen.variant.clone();
    lines.push(format!(
        "[repair] Active version {} is not installed; activated {} ({})",
        if settings.active_version.is_empty() {
            "<none>".to_string()
        } else {
            settings.active_version.clone()
        },
        chosen_id,
        chosen_variant
    ));
    settings.activate_version(&chosen_id, &installed);
    lines
}

pub fn uninstall_version(app_data_dir: &Path, id: &str) -> Result<(), String> {
    let dir = app_data_dir.join("backends").join(id);
    if dir.exists() {
        fs::remove_dir_all(&dir).map_err(|e| format!("Failed to uninstall {id}: {e}"))?;
    }
    Ok(())
}

pub fn fetch_github_releases(active_tag: &str) -> Result<Vec<ReleaseInfo>, String> {
    let url = "https://api.github.com/repos/ggml-org/llama.cpp/releases?per_page=15";
    let agent = super::download::http_agent(super::download::API_READ_TIMEOUT);
    let resp = agent
        .get(url)
        .set("User-Agent", "llama-manager")
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("GitHub API request failed: {e}"))?;

    #[derive(Deserialize)]
    struct GhAsset {
        name: String,
        size: u64,
        browser_download_url: String,
    }
    #[derive(Deserialize)]
    struct GhRelease {
        tag_name: String,
        name: String,
        published_at: String,
        #[serde(default)]
        assets: Vec<GhAsset>,
    }

    let raw: Vec<GhRelease> = resp
        .into_json()
        .map_err(|e| format!("Failed to parse GitHub releases: {e}"))?;

    let releases = raw
        .into_iter()
        .map(|r| {
            let assets = r
                .assets
                .into_iter()
                .filter(|a| is_asset_compatible_with_host(&a.name))
                .map(|a| ReleaseAsset {
                    name: a.name,
                    size: a.size,
                    download_url: a.browser_download_url,
                })
                .collect();
            ReleaseInfo {
                is_current: !active_tag.is_empty() && r.tag_name == active_tag,
                tag: r.tag_name,
                name: r.name,
                published_at: r.published_at.chars().take(10).collect(),
                assets,
            }
        })
        .collect();

    Ok(releases)
}

pub fn variant_dropdown_label(variant: &str) -> &'static str {
    match variant {
        "cuda" => "CUDA (NVIDIA)",
        "vulkan" => "Vulkan (AMD / Universal)",
        "rocm" => "ROCm (AMD)",
        "metal" => "Metal (Apple Silicon)",
        _ => "CPU (Standard)",
    }
}

pub fn variant_from_dropdown_label(label: &str) -> &'static str {
    let l = label.to_lowercase();
    if l.contains("cuda") {
        "cuda"
    } else if l.contains("vulkan") {
        "vulkan"
    } else if l.contains("rocm") {
        "rocm"
    } else if l.contains("metal") {
        "metal"
    } else {
        "cpu"
    }
}

pub fn available_variants_for_release(release: &ReleaseInfo) -> Vec<String> {
    let candidates: Vec<&str> = if cfg!(target_os = "macos") {
        vec!["metal", "cpu"]
    } else {
        vec!["cuda", "rocm", "vulkan", "cpu"]
    };

    let mut found: Vec<String> = candidates
        .iter()
        .filter(|v| {
            release
                .assets
                .iter()
                .any(|a| score_primary_asset(&a.name.to_lowercase(), v) >= 0)
        })
        .map(|v| v.to_string())
        .collect();

    if found.is_empty() {
        found = candidates.iter().map(|v| v.to_string()).collect();
    }
    found
}

struct StagingGuard {
    dir: PathBuf,
    armed: bool,
}

impl Drop for StagingGuard {
    fn drop(&mut self) {
        if self.armed {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }
}

fn swap_staging_into_place(staging_dir: &Path, dest_dir: &Path) -> Result<(), String> {
    if let Some(parent) = dest_dir.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::rename(staging_dir, dest_dir).map_err(|e| e.to_string())
}

pub fn download_and_install_release(
    app_data_dir: &Path,
    release: &ReleaseInfo,
    variant: &str,
    cancel: &Arc<AtomicBool>,
    mut on_progress: impl FnMut(DownloadProgress),
) -> Result<InstalledVersionInfo, String> {
    let best = release
        .assets
        .iter()
        .filter_map(|a| {
            let score = score_primary_asset(&a.name.to_lowercase(), variant);
            if score >= 0 { Some((score, a)) } else { None }
        })
        .max_by_key(|(score, _)| *score)
        .map(|(_, a)| a)
        .ok_or_else(|| {
            format!(
                "No compatible {variant} asset found in release {}",
                release.tag
            )
        })?;

    let version_id = format!("{}-{variant}", release.tag);
    let dest_dir = app_data_dir.join("backends").join(&version_id);
    let staging_dir = app_data_dir.join(format!(".staging-{version_id}"));
    let _ = fs::remove_dir_all(&staging_dir);
    fs::create_dir_all(&staging_dir).map_err(|e| e.to_string())?;
    let mut staging_guard = StagingGuard {
        dir: staging_dir.clone(),
        armed: true,
    };

    let archive_path = staging_dir.join(&best.name);
    let part_path = staging_dir.join(format!("{}.part", best.name));
    on_progress(DownloadProgress {
        filename: best.name.clone(),
        downloaded: 0,
        total: best.size,
        percentage: 0.0,
        speed_bps: 0.0,
        status: format!("Downloading {}...", best.name),
    });

    let started_at = std::time::Instant::now();
    let mut last_tick = std::time::Instant::now();
    let mut announced = false;

    super::download::download_to_part(
        &best.download_url,
        &part_path,
        (best.size > 0).then_some(best.size),
        cancel,
        |received, total| {
            let total = total.max(1);
            if !announced || received == total || last_tick.elapsed().as_millis() >= 150 {
                announced = true;
                last_tick = std::time::Instant::now();
                let pct = ((received as f32 / total as f32) * 100.0).min(100.0);
                let speed_bps = received as f64 / started_at.elapsed().as_secs_f64().max(0.1);
                on_progress(DownloadProgress {
                    filename: best.name.clone(),
                    downloaded: received,
                    total,
                    percentage: pct,
                    speed_bps,
                    status: format!("Downloading {} ({pct:.1}%)", best.name),
                });
            }
        },
    )?;
    fs::rename(&part_path, &archive_path).map_err(|e| e.to_string())?;

    if is_supported_archive(&best.name) {
        on_progress(DownloadProgress {
            filename: best.name.clone(),
            downloaded: best.size,
            total: best.size,
            percentage: 98.0,
            speed_bps: 0.0,
            status: format!("Extracting {}...", best.name),
        });
        if let Err(e) = extract_archive(&archive_path, &staging_dir) {
            let _ = fs::remove_file(&archive_path);
            return Err(e);
        }
    }
    let _ = fs::remove_file(&archive_path);

    // For CUDA on Windows, also grab matching cudart-* asset if present
    if variant == "cuda" {
        let cuda_ver = cuda_version_of(&best.name.to_lowercase());
        if let Some(cudart) = release.assets.iter().find(|a| {
            let l = a.name.to_lowercase();
            l.starts_with("cudart-") && (cuda_ver.is_empty() || l.contains(&cuda_ver))
        }) {
            on_progress(DownloadProgress {
                filename: cudart.name.clone(),
                downloaded: 0,
                total: cudart.size,
                percentage: 99.0,
                speed_bps: 0.0,
                status: format!("Downloading CUDA runtime {}...", cudart.name),
            });
            let cudart_zip = staging_dir.join(&cudart.name);
            let cudart_part = staging_dir.join(format!("{}.part", cudart.name));
            let cudart_download = super::download::download_to_part(
                &cudart.download_url,
                &cudart_part,
                (cudart.size > 0).then_some(cudart.size),
                cancel,
                |_, _| {},
            );
            if let Err(e) = cudart_download {
                return Err(format!(
                    "Failed to download CUDA runtime {}: {e}",
                    cudart.name
                ));
            }
            fs::rename(&cudart_part, &cudart_zip).map_err(|e| e.to_string())?;
            if is_supported_archive(&cudart.name) {
                extract_archive(&cudart_zip, &staging_dir)?;
            }
            let _ = fs::remove_file(&cudart_zip);
        }
    }

    let exe = staging_dir.join(server_exe_name());
    if !exe.exists() {
        return Err(format!(
            "Extracted release but {} was not found",
            server_exe_name()
        ));
    }

    let size_bytes = dir_size(&staging_dir);
    swap_staging_into_place(&staging_dir, &dest_dir)?;
    staging_guard.armed = false;
    Ok(InstalledVersionInfo {
        id: version_id,
        tag: release.tag.clone(),
        variant: variant.to_string(),
        variant_name: variant_display_name(variant).to_string(),
        executable_path: dest_dir
            .join(server_exe_name())
            .to_string_lossy()
            .to_string(),
        size_bytes,
        size_display: format_bytes(size_bytes),
        is_active: true,
    })
}

/// Total extracted payload allowed per archive. Llama.cpp GPU packages are
/// under ~3 GB extracted; 8 GiB leaves headroom while stopping zip bombs.
const MAX_EXTRACTED_BYTES: u64 = 8 * 1024 * 1024 * 1024;
/// Maximum number of entries in one archive.
const MAX_ARCHIVE_ENTRIES: usize = 20_000;
/// Metadata entries (PAX headers, GNU long names) can never be large.
const MAX_TAR_METADATA_BYTES: u64 = 1024 * 1024;

pub fn is_supported_archive(name: &str) -> bool {
    let lower = name.to_lowercase();
    lower.ends_with(".zip")
        || lower.ends_with(".tar.gz")
        || lower.ends_with(".tgz")
        || lower.ends_with(".tar")
}

/// Extracts a `.zip`, `.tar`/`.tar.gz` archive into `dest`.
///
/// Safety (L-02): absolute paths, drive prefixes and `..` components are
/// rejected, entries are counted and the total extracted payload is capped, and
/// symlinks from the archive are materialised as regular files only when they
/// resolve inside `dest`.
pub fn extract_archive(src_archive: &Path, dest: &Path) -> Result<(), String> {
    let name = src_archive
        .file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let result = if name.ends_with(".tar.gz") || name.ends_with(".tgz") {
        let file = File::open(src_archive).map_err(|e| e.to_string())?;
        extract_tar(MultiGzDecoder::new(file), dest)
    } else if name.ends_with(".tar") {
        let file = File::open(src_archive).map_err(|e| e.to_string())?;
        extract_tar(file, dest)
    } else if name.ends_with(".zip") {
        extract_zip(src_archive, dest)
    } else {
        return Err(format!(
            "Unsupported archive format: {}",
            src_archive.display()
        ));
    };
    result?;

    // Releases are usually packaged inside a single wrapper directory (or the
    // archive sits next to the files being extracted). Hide the archive itself
    // from the wrapper check, then lift the wrapper contents into `dest`.
    flatten_single_root_dir(dest, Some(src_archive))?;
    hoist_server_dir(dest)?;
    Ok(())
}

fn too_many_entries_error() -> String {
    format!("Archive has more than {MAX_ARCHIVE_ENTRIES} entries; refusing to extract")
}

struct ExtractBudget {
    remaining_bytes: u64,
    entries: usize,
}

impl ExtractBudget {
    fn new() -> Self {
        Self {
            remaining_bytes: MAX_EXTRACTED_BYTES,
            entries: 0,
        }
    }

    fn account_entry(&mut self) -> Result<(), String> {
        if self.entries >= MAX_ARCHIVE_ENTRIES {
            return Err(too_many_entries_error());
        }
        self.entries += 1;
        Ok(())
    }

    fn reserve(&mut self, bytes: u64) -> Result<(), String> {
        if bytes > self.remaining_bytes {
            return Err(format!(
                "Archive exceeds the {MAX_EXTRACTED_BYTES} byte extraction limit"
            ));
        }
        self.remaining_bytes -= bytes;
        Ok(())
    }
}

/// Rejects absolute paths, drive prefixes and any `..` component.
fn safe_relative_path(name: &str) -> Option<PathBuf> {
    let path = Path::new(name);
    if path.is_absolute() {
        return None;
    }
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => out.push(part),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    (!out.as_os_str().is_empty()).then_some(out)
}

fn is_empty_relative_path(name: &str) -> bool {
    normalize_relative(Path::new(name)).is_some_and(|p| p.as_os_str().is_empty())
}

/// Lexically normalises a relative path and returns `None` if it escapes root.
fn normalize_relative(path: &Path) -> Option<PathBuf> {
    let mut out = PathBuf::new();
    let mut depth = 0usize;
    for component in path.components() {
        match component {
            Component::Normal(part) => {
                out.push(part);
                depth += 1;
            }
            Component::CurDir => {}
            Component::ParentDir => {
                if depth == 0 {
                    return None;
                }
                out.pop();
                depth -= 1;
            }
            Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    Some(out)
}

fn write_entry<R: Read>(
    reader: &mut R,
    out_path: &Path,
    declared_size: u64,
    budget: &mut ExtractBudget,
) -> Result<(), String> {
    budget.reserve(declared_size)?;
    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create {}: {e}", parent.display()))?;
    }
    let mut out = File::create(out_path)
        .map_err(|e| format!("Failed to create {}: {e}", out_path.display()))?;
    let mut buf = [0u8; 64 * 1024];
    let mut remaining = declared_size;
    while remaining > 0 {
        let want = remaining.min(buf.len() as u64) as usize;
        let n = reader
            .read(&mut buf[..want])
            .map_err(|e| format!("Failed to read archive entry: {e}"))?;
        if n == 0 {
            return Err("Archive entry is truncated".into());
        }
        out.write_all(&buf[..n])
            .map_err(|e| format!("Failed to write {}: {e}", out_path.display()))?;
        remaining -= n as u64;
    }
    Ok(())
}

#[cfg(unix)]
fn set_file_mode(path: &Path, mode: Option<u32>) {
    use std::os::unix::fs::PermissionsExt;
    if let Some(mode) = mode {
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(mode & 0o777));
    }
}

#[cfg(not(unix))]
fn set_file_mode(_path: &Path, _mode: Option<u32>) {}

/// A symlink/hardlink found in an archive, deferred until all regular files
/// are on disk so a link may point at a member that appears later.
struct ArchiveLink {
    rel: PathBuf,
    target: String,
    /// Tar hardlink targets are relative to the archive root; symlink targets
    /// are relative to the directory containing the link.
    root_relative: bool,
}

fn extract_zip(src_zip: &Path, dst_dir: &Path) -> Result<(), String> {
    let file = File::open(src_zip).map_err(|e| e.to_string())?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
    if archive.len() > MAX_ARCHIVE_ENTRIES {
        return Err(too_many_entries_error());
    }
    let mut budget = ExtractBudget::new();
    let mut links: Vec<ArchiveLink> = Vec::new();

    for i in 0..archive.len() {
        budget.account_entry()?;
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let entry_name = entry.name().map_err(|e| e.to_string())?;
        let Some(rel) = safe_relative_path(&entry_name) else {
            if is_empty_relative_path(&entry_name) {
                continue;
            }
            return Err(format!("Unsafe path in archive: {}", entry_name));
        };
        if entry.is_dir() {
            fs::create_dir_all(dst_dir.join(&rel))
                .map_err(|e| format!("Failed to create {}: {e}", rel.display()))?;
            continue;
        }
        let mode = entry.unix_mode();
        let declared_size = entry.size();
        if mode.is_some_and(|m| m & 0o170000 == 0o120000) {
            if declared_size > MAX_TAR_METADATA_BYTES {
                return Err(format!("Symlink target for {} is too large", rel.display()));
            }
            let mut target = String::new();
            entry
                .read_to_string(&mut target)
                .map_err(|e| format!("Failed to read symlink {}: {e}", rel.display()))?;
            links.push(ArchiveLink {
                rel,
                target,
                root_relative: false,
            });
            continue;
        }
        let out_path = dst_dir.join(&rel);
        write_entry(&mut entry, &out_path, declared_size, &mut budget)?;
        set_file_mode(&out_path, mode);
    }

    materialize_links(dst_dir, links, &mut budget)
}

fn extract_tar<R: Read>(reader: R, dst_dir: &Path) -> Result<(), String> {
    let mut reader = reader;
    let mut budget = ExtractBudget::new();
    let mut links: Vec<ArchiveLink> = Vec::new();
    let mut pending_path: Option<String> = None;
    let mut pending_link: Option<String> = None;

    while let Some(block) = read_block(&mut reader)? {
        if block.iter().all(|b| *b == 0) {
            break;
        }
        budget.account_entry()?;
        let header = parse_tar_header(&block)?;

        let mut path = if header.prefix.is_empty() {
            header.name.clone()
        } else {
            format!("{}/{}", header.prefix, header.name)
        };
        if let Some(long_path) = pending_path.take() {
            path = long_path;
        }

        match header.kind {
            b'L' => {
                let data = read_tar_metadata(&mut reader, header.size)?;
                pending_path = Some(trim_nul(&data));
                continue;
            }
            b'K' => {
                let data = read_tar_metadata(&mut reader, header.size)?;
                pending_link = Some(trim_nul(&data));
                continue;
            }
            b'x' => {
                let data = read_tar_metadata(&mut reader, header.size)?;
                if let Some(value) = pax_value(&data, "path") {
                    pending_path = Some(value);
                }
                if let Some(value) = pax_value(&data, "linkpath") {
                    pending_link = Some(value);
                }
                continue;
            }
            b'g' => {
                skip_bytes(&mut reader, padded(header.size))?;
                continue;
            }
            _ => {}
        }

        let Some(rel) = safe_relative_path(&path) else {
            if is_empty_relative_path(&path) {
                pending_link = None;
                skip_bytes(&mut reader, padded(header.size))?;
                continue;
            }
            return Err(format!("Unsafe path in archive: {path}"));
        };

        match header.kind {
            b'5' => {
                pending_link = None;
                fs::create_dir_all(dst_dir.join(&rel))
                    .map_err(|e| format!("Failed to create {}: {e}", rel.display()))?;
                skip_bytes(&mut reader, padded(header.size))?;
            }
            b'2' | b'1' => {
                links.push(ArchiveLink {
                    rel,
                    target: pending_link.take().unwrap_or(header.link_name),
                    root_relative: header.kind == b'1',
                });
                skip_bytes(&mut reader, padded(header.size))?;
            }
            b'0' | 0 | b'7' => {
                pending_link = None;
                let out_path = dst_dir.join(&rel);
                write_entry(&mut reader, &out_path, header.size, &mut budget)?;
                set_file_mode(&out_path, Some(header.mode));
                skip_bytes(&mut reader, padded(header.size) - header.size)?;
            }
            _ => {
                // Devices, FIFOs and other types are not needed by llama.cpp.
                skip_bytes(&mut reader, padded(header.size))?;
            }
        }
    }

    materialize_links(dst_dir, links, &mut budget)
}

fn read_block<R: Read>(reader: &mut R) -> Result<Option<[u8; 512]>, String> {
    let mut block = [0u8; 512];
    match reader.read_exact(&mut block) {
        Ok(()) => Ok(Some(block)),
        Err(e) if e.kind() == ErrorKind::UnexpectedEof => Ok(None),
        Err(e) => Err(format!("Failed to read tar header: {e}")),
    }
}

fn skip_bytes<R: Read>(reader: &mut R, mut remaining: u64) -> Result<(), String> {
    if remaining == 0 {
        return Ok(());
    }
    let mut buf = [0u8; 16 * 1024];
    while remaining > 0 {
        let want = remaining.min(buf.len() as u64) as usize;
        let n = reader
            .read(&mut buf[..want])
            .map_err(|e| format!("Failed to skip archive data: {e}"))?;
        if n == 0 {
            return Err("Archive is truncated".into());
        }
        remaining -= n as u64;
    }
    Ok(())
}

fn padded(size: u64) -> u64 {
    size.div_ceil(512) * 512
}

fn trim_nul(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|b| *b == 0).unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..end]).trim().to_string()
}

fn read_tar_metadata<R: Read>(reader: &mut R, size: u64) -> Result<Vec<u8>, String> {
    if size > MAX_TAR_METADATA_BYTES {
        return Err("Tar metadata entry is too large".into());
    }
    let mut data = vec![0u8; size as usize];
    reader
        .read_exact(&mut data)
        .map_err(|e| format!("Failed to read tar metadata: {e}"))?;
    skip_bytes(reader, padded(size) - size)?;
    Ok(data)
}

/// Reads a `key=value` record from a POSIX pax extended header.
fn pax_value(data: &[u8], key: &str) -> Option<String> {
    let text = String::from_utf8_lossy(data);
    for line in text.lines() {
        let line = line.trim_end_matches('\n');
        let payload = line.split_once(' ').map(|(_, rest)| rest).unwrap_or(line);
        if let Some(value) = payload.strip_prefix(&format!("{key}=")) {
            return Some(value.to_string());
        }
    }
    None
}

struct TarHeader {
    name: String,
    prefix: String,
    link_name: String,
    size: u64,
    mode: u32,
    kind: u8,
}

fn parse_tar_header(block: &[u8; 512]) -> Result<TarHeader, String> {
    let stored_checksum = parse_tar_number(&block[148..156])?;
    let checksum: u64 = block
        .iter()
        .enumerate()
        .map(|(i, byte)| {
            if (148..156).contains(&i) {
                b' ' as u64
            } else {
                *byte as u64
            }
        })
        .sum();
    if stored_checksum != checksum {
        return Err("Tar header checksum mismatch (archive is corrupt)".into());
    }

    Ok(TarHeader {
        name: trim_nul(&block[0..100]),
        prefix: trim_nul(&block[345..500]),
        link_name: trim_nul(&block[157..257]),
        size: parse_tar_number(&block[124..136])?,
        mode: parse_tar_number(&block[100..108])? as u32,
        kind: block[156],
    })
}

fn parse_tar_number(field: &[u8]) -> Result<u64, String> {
    if field.first().is_some_and(|b| b & 0x80 != 0) {
        // GNU base-256 encoding for values that do not fit in octal.
        let mut value = (field[0] & 0x7f) as u64;
        for byte in &field[1..] {
            value = value
                .checked_mul(256)
                .and_then(|v| v.checked_add(*byte as u64))
                .ok_or_else(|| "Tar numeric field overflows".to_string())?;
        }
        return Ok(value);
    }
    let text = String::from_utf8_lossy(field);
    let text = text.trim_matches(|c: char| c == '\0' || c == ' ');
    if text.is_empty() {
        return Ok(0);
    }
    u64::from_str_radix(text, 8).map_err(|_| "Invalid octal field in tar header".to_string())
}

/// Copies symlink/hardlink targets from the archive as regular files when the
/// target stays inside `dest`. Windows cannot create symlinks without extra
/// privileges, and llama.cpp needs the library files either way. Copies count
/// against the same extraction budget as regular entries, so an archive
/// cannot bypass the size limit by linking to one large file many times.
/// Links whose target escapes `dest` (or is absent) are skipped.
fn materialize_links(
    dst_dir: &Path,
    links: Vec<ArchiveLink>,
    budget: &mut ExtractBudget,
) -> Result<(), String> {
    for link in links {
        let combined = if link.root_relative {
            PathBuf::from(&link.target)
        } else {
            match link.rel.parent() {
                Some(parent) => parent.join(&link.target),
                None => PathBuf::from(&link.target),
            }
        };
        let Some(normalized) = normalize_relative(&combined) else {
            continue;
        };
        copy_link_target(dst_dir, &link.rel, &normalized, budget)?;
    }
    Ok(())
}

fn copy_link_target(
    dst_dir: &Path,
    link_rel: &Path,
    target_rel: &Path,
    budget: &mut ExtractBudget,
) -> Result<(), String> {
    let target = dst_dir.join(target_rel);
    let link = dst_dir.join(link_rel);
    if link.exists() || !target.is_file() {
        return Ok(());
    }
    let size = fs::metadata(&target).map(|m| m.len()).unwrap_or(0);
    budget.reserve(size)?;
    if let Some(parent) = link.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create {}: {e}", parent.display()))?;
    }
    fs::copy(&target, &link)
        .map_err(|e| format!("Failed to materialise {}: {e}", link.display()))?;
    Ok(())
}

/// Moves the contents of a single wrapper directory up into `dest`.
fn flatten_single_root_dir(dest: &Path, exclude: Option<&Path>) -> Result<(), String> {
    let Ok(entries) = fs::read_dir(dest) else {
        return Ok(());
    };
    let excluded = exclude.and_then(|p| p.canonicalize().ok());
    let mut dirs = Vec::new();
    let mut files = 0usize;
    for entry in entries.flatten() {
        let path = entry.path();
        if excluded
            .as_ref()
            .is_some_and(|e| path.canonicalize().ok().as_ref() == Some(e))
        {
            continue;
        }
        if path.is_dir() {
            dirs.push(path);
        } else {
            files += 1;
        }
    }
    if files > 0 || dirs.len() != 1 {
        return Ok(());
    }
    let root = dirs.remove(0);
    move_dir_contents(&root, dest)?;
    let _ = fs::remove_dir(&root);
    Ok(())
}

/// Moves the directory that holds `llama-server` up into `dest`, in case the
/// archive wraps its payload in a directory that is not the only root entry.
fn hoist_server_dir(dest: &Path) -> Result<(), String> {
    let exe = server_exe_name();
    if dest.join(exe).exists() {
        return Ok(());
    }
    let Some(found) = find_file_recursive(dest, exe, 0) else {
        return Ok(());
    };
    let Some(server_dir) = found.parent() else {
        return Ok(());
    };
    if server_dir == dest {
        return Ok(());
    }
    move_dir_contents(server_dir, dest)
}

fn find_file_recursive(dir: &Path, file_name: &str, depth: usize) -> Option<PathBuf> {
    if depth > 4 {
        return None;
    }
    let entries = fs::read_dir(dir).ok()?;
    let mut dirs = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file() && path.file_name().is_some_and(|n| n == file_name) {
            return Some(path);
        }
        if path.is_dir() {
            dirs.push(path);
        }
    }
    dirs.into_iter()
        .find_map(|d| find_file_recursive(&d, file_name, depth + 1))
}

fn move_dir_contents(from: &Path, to: &Path) -> Result<(), String> {
    let entries =
        fs::read_dir(from).map_err(|e| format!("Failed to read {}: {e}", from.display()))?;
    let items: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    for item in items {
        let Some(name) = item.file_name() else {
            continue;
        };
        let target = to.join(name);
        if target.exists() {
            continue;
        }
        fs::rename(&item, &target).map_err(|e| {
            format!(
                "Failed to move {} to {}: {e}",
                item.display(),
                target.display()
            )
        })?;
    }
    Ok(())
}

fn dir_size(path: &Path) -> u64 {
    let Ok(entries) = fs::read_dir(path) else {
        return 0;
    };
    entries
        .flatten()
        .map(|e| {
            let p = e.path();
            if p.is_dir() {
                dir_size(&p)
            } else {
                fs::metadata(&p).map(|m| m.len()).unwrap_or(0)
            }
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_cuda_versions_and_rejects_specialized_cpu() {
        assert_eq!(
            cuda_version_of("llama-b11683-bin-ubuntu-cuda-12.8-x64.tar.gz"),
            "12.8"
        );
        assert_eq!(
            cuda_version_of("cudart-llama-bin-win-cuda-12.4-x64.zip"),
            "12.4"
        );
        assert!(score_primary_asset("llama-b11683-bin-win-openvino-2026.4.1-x64.zip", "cpu") < 0);
        assert!(score_primary_asset("llama-b11683-bin-win-cpu-x64.zip", "cpu") >= 0);

        let s134 = score_primary_asset("llama-b11718-bin-win-cuda-13.4-x64.zip", "cuda");
        let s128 = score_primary_asset("llama-b11718-bin-win-cuda-12.8-x64.zip", "cuda");
        let s124 = score_primary_asset("llama-b11718-bin-win-cuda-12.4-x64.zip", "cuda");
        assert!(s134 > s128 && s128 > s124);
    }

    #[test]
    fn backend_selection_overrides_stale_active_version() {
        let root = temp_root("resolve-active-bin");
        let backends = root.join("backends");
        let exe = server_exe_name();
        create_backend(&backends, "b11718-cuda", exe);
        create_backend(&backends, "b11718-vulkan", exe);

        // Stale active version (cuda) + newly selected backend (vulkan): vulkan wins.
        assert_eq!(
            resolve_active_bin_dir(&root, "b11718-cuda", "vulkan"),
            backends.join("b11718-vulkan")
        );
        // Matching selection keeps the explicitly activated version.
        assert_eq!(
            resolve_active_bin_dir(&root, "b11718-cuda", "cuda"),
            backends.join("b11718-cuda")
        );

        create_backend(&backends, "b12000-vulkan", exe);
        // Missing version falls back to the newest dir of the chosen variant.
        assert_eq!(
            resolve_active_bin_dir(&root, "b99999-vulkan", "vulkan"),
            backends.join("b12000-vulkan")
        );
        // Nothing selected -> newest installed backend.
        assert_eq!(
            resolve_active_bin_dir(&root, "", ""),
            backends.join("b12000-vulkan")
        );
        // Nothing installed -> legacy bin fallback.
        assert_eq!(
            resolve_active_bin_dir(&root.join("empty"), "", ""),
            root.join("empty").join("bin")
        );

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rocm_scoring_matches_legacy_scores() {
        assert_eq!(
            score_primary_asset("llama-b1-bin-ubuntu-rocm-x64.tar.gz", "rocm"),
            10
        );
        assert_eq!(
            score_primary_asset("llama-b1-bin-ubuntu-rocm-6.2-x64.tar.gz", "rocm"),
            15
        );
        assert_eq!(
            score_primary_asset("llama-b1-bin-ubuntu-rocm-5.7-x64.tar.gz", "rocm"),
            15
        );
        assert_eq!(
            score_primary_asset("llama-b1-bin-ubuntu-rocm-10.0-x64.tar.gz", "rocm"),
            15
        );
        assert_eq!(
            score_primary_asset("llama-b1-bin-ubuntu-rocm-6.1-x64.tar.gz", "rocm"),
            15
        );
        assert_eq!(
            score_primary_asset("llama-b1-bin-ubuntu-rocm-6.0-x64.tar.gz", "rocm"),
            15
        );
        assert!(score_primary_asset("llama-b1-bin-ubuntu-cuda-12.8-x64.tar.gz", "rocm") < 0);
        assert!(score_primary_asset("llama-b1-bin-ubuntu-rocm-6.2-x64.tar.gz", "cpu") < 0);
        assert!(score_primary_asset("llama-b1-bin-ubuntu-rocm-6.2-x64.tar.gz", "cuda") < 0);
    }

    #[test]
    fn available_variants_include_rocm_when_rocm_asset_present() {
        if cfg!(target_os = "macos") {
            return;
        }
        let release = ReleaseInfo {
            tag: "b1".into(),
            name: "b1".into(),
            published_at: "2026-01-01".into(),
            is_current: false,
            assets: vec![
                ReleaseAsset {
                    name: "llama-b1-bin-ubuntu-rocm-6.2-x64.tar.gz".into(),
                    size: 1,
                    download_url: String::new(),
                },
                ReleaseAsset {
                    name: "llama-b1-bin-ubuntu-x64.tar.gz".into(),
                    size: 1,
                    download_url: String::new(),
                },
            ],
        };
        let variants = available_variants_for_release(&release);
        assert!(variants.contains(&"rocm".to_string()), "{variants:?}");
    }

    #[test]
    fn repair_variant_for_host_maps_unusable_variants() {
        assert_eq!(repair_variant_for_host("rocm", "cuda", "windows"), "cpu");
        assert_eq!(repair_variant_for_host("metal", "cuda", "windows"), "cpu");
        assert_eq!(repair_variant_for_host("metal", "cuda", "linux"), "cpu");
        assert_eq!(repair_variant_for_host("cuda", "metal", "macos"), "metal");
        assert_eq!(repair_variant_for_host("rocm", "metal", "macos"), "metal");
        assert_eq!(repair_variant_for_host("vulkan", "metal", "macos"), "metal");
        assert_eq!(repair_variant_for_host("vulkan", "cuda", "linux"), "vulkan");
        assert_eq!(repair_variant_for_host("rocm", "vulkan", "linux"), "rocm");
        assert_eq!(repair_variant_for_host("", "vulkan", "windows"), "vulkan");
        assert_eq!(repair_variant_for_host("", "", "windows"), "cpu");
        assert_eq!(repair_variant_for_host("", "", "macos"), "metal");
        assert_eq!(
            repair_variant_for_host("  cuda  ", "cpu", "windows"),
            "cuda"
        );
    }

    fn repair_settings(version: &str, backend: &str) -> AppSettings {
        AppSettings {
            models_dir: String::new(),
            app_data_dir: String::new(),
            active_backend: backend.to_string(),
            active_version: version.to_string(),
            default_model: String::new(),
            auto_update: true,
        }
    }

    #[test]
    fn repair_active_backend_repoints_stale_active_version() {
        let root = temp_root("repair-active");
        let backends = root.join("backends");
        let exe = server_exe_name();
        create_backend(&backends, "b1000-cuda", exe);
        create_backend(&backends, "b2000-vulkan", exe);

        let mut settings = repair_settings("b9999-cuda", "cuda");
        let lines = repair_active_backend(&root, &mut settings, "cpu", "windows");
        assert_eq!(settings.active_version, "b1000-cuda");
        assert_eq!(settings.active_backend, "cuda");
        assert!(!lines.is_empty());

        let mut settings = repair_settings("b2000-vulkan", "cuda");
        repair_active_backend(&root, &mut settings, "cpu", "windows");
        assert_eq!(settings.active_version, "b2000-vulkan");
        assert_eq!(settings.active_backend, "vulkan");

        let mut settings = repair_settings("b1000-cuda", "cuda");
        let lines = repair_active_backend(&root, &mut settings, "cpu", "windows");
        assert_eq!(settings.active_version, "b1000-cuda");
        assert_eq!(settings.active_backend, "cuda");
        assert!(lines.is_empty(), "{lines:?}");

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn repair_active_backend_does_not_restore_host_unusable_variant() {
        let root = temp_root("repair-host-variant");
        let backends = root.join("backends");
        let exe = server_exe_name();
        create_backend(&backends, "b1000-rocm", exe);
        create_backend(&backends, "b2000-cpu", exe);

        let mut settings = repair_settings("b1000-rocm", "rocm");
        repair_active_backend(&root, &mut settings, "vulkan", "windows");
        assert_eq!(settings.active_version, "b2000-cpu");
        assert_eq!(settings.active_backend, "cpu");

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn repair_active_backend_clears_active_when_nothing_installed() {
        let root = temp_root("repair-empty");
        let mut settings = repair_settings("b1000-rocm", "rocm");
        let lines = repair_active_backend(&root, &mut settings, "vulkan", "windows");
        assert_eq!(settings.active_version, "");
        assert_eq!(settings.active_backend, "cpu");
        assert!(root.join("backends").is_dir());
        assert!(lines.iter().any(|l| l.contains("backends")), "{lines:?}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn extracts_tar_gz_and_hoists_wrapper_dir() {
        let root = temp_root("tar-gz");
        let dst = root.join("dst");
        fs::create_dir_all(&dst).unwrap();
        let mut tar = Vec::new();
        push_tar_file(&mut tar, "llama-b1/llama-server", b"binary");
        push_tar_file(&mut tar, "llama-b1/libggml.so", b"library");
        let archive = root.join("llama-b1-bin-ubuntu-x64.tar.gz");
        fs::write(&archive, gzip(&finish_tar(tar))).unwrap();

        extract_archive(&archive, &dst).unwrap();

        assert_eq!(fs::read(dst.join("llama-server")).unwrap(), b"binary");
        assert_eq!(fs::read(dst.join("libggml.so")).unwrap(), b"library");
        assert!(!dst.join("llama-b1").exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn extracts_zip_with_flat_layout() {
        let root = temp_root("zip-flat");
        let dst = root.join("dst");
        fs::create_dir_all(&dst).unwrap();
        let archive = root.join("llama-b1-bin-win-cpu-x64.zip");
        write_zip(
            &archive,
            &[("llama-server.exe", b"exe"), ("ggml-cpu.dll", b"dll")],
        );

        extract_archive(&archive, &dst).unwrap();

        assert_eq!(fs::read(dst.join("llama-server.exe")).unwrap(), b"exe");
        assert_eq!(fs::read(dst.join("ggml-cpu.dll")).unwrap(), b"dll");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_parent_dir_paths_in_tar_and_zip() {
        let root = temp_root("archive-traversal");
        let tar_dst = root.join("tar-dst");
        fs::create_dir_all(&tar_dst).unwrap();
        let tar_archive = root.join("evil.tar.gz");
        let mut tar = Vec::new();
        push_tar_file(&mut tar, "../escape.txt", b"pwned");
        fs::write(&tar_archive, gzip(&finish_tar(tar))).unwrap();
        let tar_err = extract_archive(&tar_archive, &tar_dst).unwrap_err();
        assert!(tar_err.contains("Unsafe path"), "{tar_err}");
        assert!(!root.join("escape.txt").exists());

        let zip_dst = root.join("zip-dst");
        fs::create_dir_all(&zip_dst).unwrap();
        let zip_archive = root.join("evil.zip");
        write_zip(&zip_archive, &[("../escape.txt", b"pwned")]);
        let zip_err = extract_archive(&zip_archive, &zip_dst).unwrap_err();
        assert!(zip_err.contains("Unsafe path"), "{zip_err}");
        assert!(!root.join("escape.txt").exists());

        let abs_dst = root.join("abs-dst");
        fs::create_dir_all(&abs_dst).unwrap();
        let abs_archive = root.join("abs.tar.gz");
        let mut tar = Vec::new();
        push_tar_file(&mut tar, "/tmp/escape.txt", b"pwned");
        fs::write(&abs_archive, gzip(&finish_tar(tar))).unwrap();
        let abs_err = extract_archive(&abs_archive, &abs_dst).unwrap_err();
        assert!(abs_err.contains("Unsafe path"), "{abs_err}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_tar_entry_over_the_size_limit() {
        let root = temp_root("tar-bomb");
        let dst = root.join("dst");
        fs::create_dir_all(&dst).unwrap();
        let mut tar = Vec::new();
        let header = tar_header("bomb.bin", b'0', 0o644, MAX_EXTRACTED_BYTES + 1, "");
        tar.extend_from_slice(&header);
        let archive = root.join("bomb.tar.gz");
        fs::write(&archive, gzip(&finish_tar(tar))).unwrap();

        let err = extract_archive(&archive, &dst).unwrap_err();
        assert!(err.contains("extraction limit"), "{err}");
        assert!(!dst.join("bomb.bin").exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn materializes_symlinks_inside_dest_only() {
        let root = temp_root("tar-symlink");
        let dst = root.join("dst");
        fs::create_dir_all(&dst).unwrap();
        let mut tar = Vec::new();
        push_tar_file(&mut tar, "lib/libggml.so.0", b"library");
        push_tar_link(&mut tar, "lib/libggml.so", "libggml.so.0");
        push_tar_link(&mut tar, "lib/escape.so", "../../outside.so");
        let archive = root.join("libs.tar.gz");
        fs::write(&archive, gzip(&finish_tar(tar))).unwrap();

        extract_archive(&archive, &dst).unwrap();

        assert_eq!(fs::read(dst.join("libggml.so")).unwrap(), b"library");
        assert!(!dst.join("escape.so").exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn reads_pax_and_gnu_long_paths() {
        let root = temp_root("tar-long-paths");
        let dst = root.join("dst");
        fs::create_dir_all(&dst).unwrap();
        let mut tar = Vec::new();
        push_tar_entry(
            &mut tar,
            "PaxHeaders/x",
            b'x',
            b"30 path=llama-b1/llama-server\n",
            "",
        );
        push_tar_file(&mut tar, "ignored", b"binary");
        let long_name = "llama-b1/libggml-long-name.so\0";
        push_tar_entry(&mut tar, "././@LongLink", b'L', long_name.as_bytes(), "");
        push_tar_file(&mut tar, "ignored2", b"library");
        let archive = root.join("long.tar.gz");
        fs::write(&archive, gzip(&finish_tar(tar))).unwrap();

        extract_archive(&archive, &dst).unwrap();

        assert_eq!(fs::read(dst.join("llama-server")).unwrap(), b"binary");
        assert_eq!(
            fs::read(dst.join("libggml-long-name.so")).unwrap(),
            b"library"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn extracts_plain_tar_and_resolves_hardlinks_from_root() {
        let root = temp_root("tar-hardlink");
        let dst = root.join("dst");
        fs::create_dir_all(&dst).unwrap();
        let mut tar = Vec::new();
        push_tar_file(&mut tar, "lib/libggml.so.0", b"library");
        // Tar hardlink targets are archive-root relative, not relative to the
        // directory holding the link (unlike symlinks).
        push_tar_entry(&mut tar, "lib/libggml.so", b'1', &[], "lib/libggml.so.0");
        let archive = root.join("libs.tar");
        fs::write(&archive, finish_tar(tar)).unwrap();

        extract_archive(&archive, &dst).unwrap();

        assert_eq!(fs::read(dst.join("libggml.so.0")).unwrap(), b"library");
        assert_eq!(fs::read(dst.join("libggml.so")).unwrap(), b"library");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn reads_pax_linkpath_for_symlinks() {
        let root = temp_root("tar-pax-linkpath");
        let dst = root.join("dst");
        fs::create_dir_all(&dst).unwrap();
        let mut tar = Vec::new();
        push_tar_file(&mut tar, "libggml.so.0", b"library");
        push_tar_entry(
            &mut tar,
            "PaxHeaders/x",
            b'x',
            b"31 linkpath=libggml.so.0\n",
            "",
        );
        // The truncated header linkname must be replaced by the PAX linkpath.
        push_tar_link(&mut tar, "libggml.so", "truncated");
        let archive = root.join("libs.tar.gz");
        fs::write(&archive, gzip(&finish_tar(tar))).unwrap();

        extract_archive(&archive, &dst).unwrap();

        assert_eq!(fs::read(dst.join("libggml.so")).unwrap(), b"library");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn extracts_tar_with_dot_root_entry_and_nested_dirs() {
        let root = temp_root("tar-dot-root");
        let dst = root.join("dst");
        fs::create_dir_all(&dst).unwrap();
        let mut tar = Vec::new();
        push_tar_entry(&mut tar, ".", b'5', &[], "");
        push_tar_entry(&mut tar, "./llama-b1/", b'5', &[], "");
        push_tar_file(&mut tar, "./llama-b1/llama-server", b"binary");
        push_tar_file(&mut tar, "./llama-b1/lib/libggml.so", b"library");
        let archive = root.join("llama-b1-bin-ubuntu-x64.tar.gz");
        fs::write(&archive, gzip(&finish_tar(tar))).unwrap();

        extract_archive(&archive, &dst).unwrap();

        assert_eq!(fs::read(dst.join("llama-server")).unwrap(), b"binary");
        assert_eq!(
            fs::read(dst.join("lib").join("libggml.so")).unwrap(),
            b"library"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_zip_with_too_many_entries_before_extracting() {
        let root = temp_root("zip-too-many");
        let dst = root.join("dst");
        fs::create_dir_all(&dst).unwrap();
        let archive = root.join("many.zip");
        {
            let file = File::create(&archive).unwrap();
            let mut zip = zip::ZipWriter::new(file);
            let options = zip::write::SimpleFileOptions::default();
            for i in 0..=MAX_ARCHIVE_ENTRIES {
                zip.start_file(format!("f{i}.bin"), options).unwrap();
            }
            zip.finish().unwrap();
        }

        let err = extract_archive(&archive, &dst).unwrap_err();

        assert!(err.contains("more than"), "{err}");
        assert!(err.contains("entries"), "{err}");
        assert_eq!(fs::read_dir(&dst).unwrap().count(), 0);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    #[ignore = "needs a real release asset path in LLAMA_ASSET_PATH"]
    fn extracts_real_release_asset_from_env() {
        let Ok(path) = std::env::var("LLAMA_ASSET_PATH") else {
            return;
        };
        let root = temp_root("real-asset");
        let dst = root.join("dst");
        fs::create_dir_all(&dst).unwrap();

        extract_archive(Path::new(&path), &dst).unwrap();

        let found = find_file_recursive(&dst, "llama-server", 0)
            .expect("llama-server not found in extracted asset");
        let mut magic = [0u8; 4];
        File::open(&found).unwrap().read_exact(&mut magic).unwrap();
        let is_elf = magic == [0x7f, b'E', b'L', b'F'];
        let is_mach_o = magic == [0xfe, 0xed, 0xfa, 0xcf]
            || magic == [0xcf, 0xfa, 0xed, 0xfe]
            || magic == [0xca, 0xfe, 0xba, 0xbe];
        assert!(is_elf || is_mach_o, "unexpected magic: {magic:02x?}");
        let size = fs::metadata(&found).unwrap().len();
        println!(
            "server at {} ({} bytes, magic {:02x?})",
            found.display(),
            size,
            magic
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn supported_archive_names() {
        assert!(is_supported_archive("llama-b1-bin-ubuntu-x64.tar.gz"));
        assert!(is_supported_archive("llama-b1-bin-win-cpu-x64.zip"));
        assert!(is_supported_archive("llama-b1.tgz"));
        assert!(is_supported_archive("llama-b1.tar"));
        assert!(!is_supported_archive("run.cmd"));
    }

    fn tar_header(name: &str, kind: u8, mode: u32, size: u64, link: &str) -> [u8; 512] {
        let mut header = [0u8; 512];
        header[..name.len()].copy_from_slice(name.as_bytes());
        tar_octal(&mut header[100..108], mode as u64);
        tar_octal(&mut header[108..116], 0);
        tar_octal(&mut header[116..124], 0);
        tar_octal(&mut header[124..136], size);
        tar_octal(&mut header[136..148], 0);
        header[148..156].fill(b' ');
        header[156] = kind;
        if !link.is_empty() {
            header[157..157 + link.len()].copy_from_slice(link.as_bytes());
        }
        header[257..263].copy_from_slice(b"ustar\0");
        header[263..265].copy_from_slice(b"00");
        let checksum: u64 = header.iter().map(|b| *b as u64).sum();
        tar_octal(&mut header[148..156], checksum);
        header
    }

    fn tar_octal(field: &mut [u8], value: u64) {
        let width = field.len() - 1;
        let digits = format!("{value:o}");
        if digits.len() > width {
            // GNU base-256 encoding for values that do not fit in octal.
            field.fill(0);
            field[0] = 0x80;
            let start = field.len() - 8;
            field[start..].copy_from_slice(&value.to_be_bytes());
            return;
        }
        let padded = format!("{digits:0>width$}");
        field[..width].copy_from_slice(padded.as_bytes());
        field[width] = 0;
    }

    fn push_tar_entry(tar: &mut Vec<u8>, name: &str, kind: u8, data: &[u8], link: &str) {
        tar.extend_from_slice(&tar_header(name, kind, 0o755, data.len() as u64, link));
        tar.extend_from_slice(data);
        let padding = padded(data.len() as u64) as usize - data.len();
        tar.extend(std::iter::repeat_n(0u8, padding));
    }

    fn push_tar_file(tar: &mut Vec<u8>, name: &str, data: &[u8]) {
        push_tar_entry(tar, name, b'0', data, "");
    }

    fn push_tar_link(tar: &mut Vec<u8>, name: &str, target: &str) {
        push_tar_entry(tar, name, b'2', &[], target);
    }

    fn finish_tar(mut tar: Vec<u8>) -> Vec<u8> {
        tar.extend(std::iter::repeat_n(0u8, 1024));
        tar
    }

    fn gzip(data: &[u8]) -> Vec<u8> {
        use flate2::Compression;
        use flate2::write::GzEncoder;
        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(data).unwrap();
        encoder.finish().unwrap()
    }

    fn write_zip(path: &Path, entries: &[(&str, &[u8])]) {
        let file = File::create(path).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        let options = zip::write::SimpleFileOptions::default();
        for (name, data) in entries {
            zip.start_file(*name, options).unwrap();
            zip.write_all(data).unwrap();
        }
        zip.finish().unwrap();
    }

    fn temp_root(label: &str) -> PathBuf {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "llama-manager-{label}-{}-{nanos}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    fn create_backend(backends: &Path, id: &str, exe: &str) {
        let dir = backends.join(id);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(exe), b"").unwrap();
    }

    #[test]
    fn installed_versions_only_count_dirs_with_exe_on_disk() {
        let root = temp_root("installed-versions");
        let backends = root.join("backends");
        let exe = server_exe_name();
        create_backend(&backends, "b1-vulkan", exe);
        fs::create_dir_all(backends.join("b2-cuda")).unwrap();

        let versions = get_installed_versions(&root, "b1-vulkan");

        assert_eq!(versions.len(), 1);
        assert_eq!(versions[0].id, "b1-vulkan");
        assert_eq!(versions[0].variant, "vulkan");
        assert!(versions[0].is_active);

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn staging_swap_moves_into_place() {
        let root = temp_root("staging-swap");
        let dest = root.join("backends").join("b1-cuda");
        let staging = root.join(".staging-b1-cuda");
        fs::create_dir_all(&staging).unwrap();
        fs::write(staging.join("llama-server.exe"), b"new").unwrap();
        swap_staging_into_place(&staging, &dest).unwrap();
        assert!(!staging.exists());
        assert!(dest.join("llama-server.exe").exists());
        let _ = fs::remove_dir_all(&root);
    }
}
