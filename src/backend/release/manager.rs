use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, atomic::AtomicBool};

use super::archive::{extract_archive, is_supported_archive};
use crate::backend::download;
use crate::backend::log_parse::format_bytes;
use crate::backend::models_mgr::DownloadProgress;
use crate::backend::settings::AppSettings;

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
    settings.activate_version(&chosen_id, &[(&chosen_id, &chosen_variant)]);
    lines
}

pub enum ReconcileRequest<'a> {
    Activate { id: &'a str },
    Repair { recommended: &'a str, os: &'a str },
    Refresh,
}

#[derive(Debug)]
pub struct ReconcileOutcome {
    pub installed: Vec<InstalledVersionInfo>,
    pub log_lines: Vec<String>,
}

pub fn is_release_installed(installed: &[InstalledVersionInfo], tag: &str, variant: &str) -> bool {
    installed
        .iter()
        .any(|iv| iv.tag == tag && iv.variant == variant)
}

pub fn reconcile_releases(
    app_data_dir: &Path,
    bootstrap_dir: &Path,
    settings: &mut AppSettings,
    request: ReconcileRequest<'_>,
) -> Result<ReconcileOutcome, String> {
    let previous_version = settings.active_version.clone();
    let previous_backend = settings.active_backend.clone();
    let mut log_lines = Vec::new();
    let mut changed = false;

    match request {
        ReconcileRequest::Activate { id } => {
            let versions = get_installed_versions(app_data_dir, &settings.active_version);
            let choices: Vec<(&str, &str)> = versions
                .iter()
                .map(|v| (v.id.as_str(), v.variant.as_str()))
                .collect();
            if !settings.activate_version(id, &choices) {
                return Err(format!("Backend version {id} is not installed"));
            }
            changed = true;
        }
        ReconcileRequest::Repair { recommended, os } => {
            log_lines = repair_active_backend(app_data_dir, settings, recommended, os);
            changed = !log_lines.is_empty();
        }
        ReconcileRequest::Refresh => {}
    }

    if changed && let Err(e) = crate::backend::settings::save_settings(bootstrap_dir, settings) {
        settings.active_version = previous_version;
        settings.active_backend = previous_backend;
        return Err(e);
    }

    let installed = get_installed_versions(app_data_dir, &settings.active_version);
    Ok(ReconcileOutcome {
        installed,
        log_lines,
    })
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
    let body = download::fetch_text(url, "llama-manager", "application/vnd.github+json").map_err(
        |error| match error {
            download::FetchError::Request(error) => {
                format!("GitHub API request failed: {error}")
            }
            download::FetchError::Read(error) => {
                format!("Failed to parse GitHub releases: {error}")
            }
        },
    )?;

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

    let raw: Vec<GhRelease> =
        serde_json::from_str(&body).map_err(|e| format!("Failed to parse GitHub releases: {e}"))?;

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

    download::download_to_part(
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
            let cudart_download = download::download_to_part(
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

    #[test]
    fn reconcile_releases_activate_persists_settings_and_marks_active() {
        let root = temp_root("reconcile-activate");
        let bootstrap = root.join("bootstrap");
        let data = root.join("data");
        let backends = data.join("backends");
        let exe = server_exe_name();
        create_backend(&backends, "b1000-cuda", exe);
        create_backend(&backends, "b2000-vulkan", exe);

        let mut settings = repair_settings("b1000-cuda", "cuda");
        let outcome = reconcile_releases(
            &data,
            &bootstrap,
            &mut settings,
            ReconcileRequest::Activate { id: "b2000-vulkan" },
        )
        .unwrap();

        assert_eq!(settings.active_version, "b2000-vulkan");
        assert_eq!(settings.active_backend, "vulkan");
        assert_eq!(outcome.installed.len(), 2);
        assert!(
            outcome
                .installed
                .iter()
                .any(|v| v.id == "b2000-vulkan" && v.is_active)
        );
        assert!(is_release_installed(&outcome.installed, "b2000", "vulkan"));
        assert!(!is_release_installed(&outcome.installed, "b2000", "cuda"));
        let saved = crate::backend::settings::load_settings(&bootstrap);
        assert_eq!(saved.settings.active_version, "b2000-vulkan");
        assert_eq!(saved.settings.active_backend, "vulkan");

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn reconcile_releases_repair_repoints_stale_active_and_persists_settings() {
        let root = temp_root("reconcile-repair");
        let bootstrap = root.join("bootstrap");
        let data = root.join("data");
        let backends = data.join("backends");
        let exe = server_exe_name();
        create_backend(&backends, "b1000-cuda", exe);

        let mut settings = repair_settings("b9999-cuda", "cuda");
        let outcome = reconcile_releases(
            &data,
            &bootstrap,
            &mut settings,
            ReconcileRequest::Repair {
                recommended: "cpu",
                os: "windows",
            },
        )
        .unwrap();

        assert!(!outcome.log_lines.is_empty());
        assert_eq!(settings.active_version, "b1000-cuda");
        assert_eq!(settings.active_backend, "cuda");
        assert_eq!(outcome.installed.len(), 1);
        assert!(outcome.installed[0].is_active);
        let saved = crate::backend::settings::load_settings(&bootstrap);
        assert_eq!(saved.settings.active_version, "b1000-cuda");

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn reconcile_releases_propagates_save_error_and_rolls_back_settings() {
        let root = temp_root("reconcile-save-err");
        fs::create_dir_all(&root).unwrap();
        let blocked_bootstrap = root.join("not-a-dir");
        fs::write(&blocked_bootstrap, b"blocker").unwrap();
        let data = root.join("data");
        let backends = data.join("backends");
        let exe = server_exe_name();
        create_backend(&backends, "b1000-cuda", exe);
        create_backend(&backends, "b2000-vulkan", exe);

        let mut settings = repair_settings("b1000-cuda", "cuda");
        let err = reconcile_releases(
            &data,
            &blocked_bootstrap,
            &mut settings,
            ReconcileRequest::Activate { id: "b2000-vulkan" },
        )
        .unwrap_err();
        assert!(!err.is_empty());
        assert_eq!(settings.active_version, "b1000-cuda");
        assert_eq!(settings.active_backend, "cuda");

        let mut stale_settings = repair_settings("b9999-cuda", "cuda");
        let err = reconcile_releases(
            &data,
            &blocked_bootstrap,
            &mut stale_settings,
            ReconcileRequest::Repair {
                recommended: "cpu",
                os: "windows",
            },
        )
        .unwrap_err();
        assert!(!err.is_empty());
        assert_eq!(stale_settings.active_version, "b9999-cuda");
        assert_eq!(stale_settings.active_backend, "cuda");

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn reconcile_releases_refresh_reflects_disk_without_saving() {
        let root = temp_root("reconcile-refresh");
        let blocked_bootstrap = root.join("not-a-dir");
        fs::create_dir_all(&root).unwrap();
        fs::write(&blocked_bootstrap, b"blocker").unwrap();
        let data = root.join("data");
        let backends = data.join("backends");
        create_backend(&backends, "b1000-cuda", server_exe_name());

        let mut settings = repair_settings("b1000-cuda", "cuda");
        let outcome = reconcile_releases(
            &data,
            &blocked_bootstrap,
            &mut settings,
            ReconcileRequest::Refresh,
        )
        .unwrap();

        assert!(outcome.log_lines.is_empty());
        assert_eq!(outcome.installed.len(), 1);
        assert!(outcome.installed[0].is_active);
        assert!(is_release_installed(&outcome.installed, "b1000", "cuda"));

        let _ = fs::remove_dir_all(&root);
    }
}
