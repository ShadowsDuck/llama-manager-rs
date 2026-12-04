use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use super::models_mgr::{DownloadProgress, format_bytes};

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
pub struct BackendVariantInfo {
    pub variant: String,
    pub name: String,
    pub version: String,
    pub executable_path: String,
    pub installed: bool,
    pub is_active: bool,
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

pub fn default_backend_for_host() -> &'static str {
    if cfg!(target_os = "macos") {
        "metal"
    } else {
        "cpu"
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
    ["openvino", "sycl", "opencl", "adreno", "snapdragon", "s390x", "xcframework"]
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

pub fn get_installed_versions(app_data_dir: &Path, active_version: &str) -> Vec<InstalledVersionInfo> {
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

pub fn resolve_active_bin_dir(app_data_dir: &Path, active_version: &str, active_backend: &str) -> PathBuf {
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

pub fn uninstall_version(app_data_dir: &Path, id: &str) -> Result<(), String> {
    let dir = app_data_dir.join("backends").join(id);
    if dir.exists() {
        fs::remove_dir_all(&dir).map_err(|e| format!("Failed to uninstall {id}: {e}"))?;
    }
    Ok(())
}

pub fn fetch_github_releases(active_tag: &str) -> Result<Vec<ReleaseInfo>, String> {
    let url = "https://api.github.com/repos/ggml-org/llama.cpp/releases?per_page=15";
    let resp = ureq::get(url)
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
    let candidates = if cfg!(target_os = "macos") {
        vec!["metal", "cpu"]
    } else if cfg!(target_os = "linux") {
        vec!["cuda", "vulkan", "rocm", "cpu"]
    } else {
        vec!["cuda", "vulkan", "cpu"]
    };

    let mut found: Vec<String> = candidates
        .into_iter()
        .filter(|v| {
            release
                .assets
                .iter()
                .any(|a| score_primary_asset(&a.name.to_lowercase(), v) >= 0)
        })
        .map(str::to_string)
        .collect();

    if found.is_empty() {
        found = vec!["cuda".into(), "vulkan".into(), "cpu".into()];
    }
    found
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
            if score >= 0 {
                Some((score, a))
            } else {
                None
            }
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
    let _ = fs::create_dir_all(&dest_dir);

    let archive_path = dest_dir.join(&best.name);
    on_progress(DownloadProgress {
        filename: best.name.clone(),
        downloaded: 0,
        total: best.size,
        percentage: 0.0,
        speed_bps: 0.0,
        status: format!("Downloading {}...", best.name),
    });

    let resp = ureq::get(&best.download_url)
        .set("User-Agent", "llama-manager")
        .call()
        .map_err(|e| format!("Failed to download {}: {e}", best.name))?;

    let mut out = File::create(&archive_path).map_err(|e| e.to_string())?;
    let mut reader = resp.into_reader();
    let mut buf = vec![0u8; 128 * 1024];
    let mut downloaded = 0u64;
    let total = best.size.max(1);
    let started_at = std::time::Instant::now();
    let mut last_tick = std::time::Instant::now();

    loop {
        if cancel.load(Ordering::Relaxed) {
            drop(out);
            let _ = fs::remove_dir_all(&dest_dir);
            return Err("Download cancelled".into());
        }
        let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        out.write_all(&buf[..n]).map_err(|e| e.to_string())?;
        downloaded += n as u64;
        if last_tick.elapsed().as_millis() >= 150 {
            let pct = ((downloaded as f32 / total as f32) * 100.0).min(100.0);
            let speed_bps = downloaded as f64 / started_at.elapsed().as_secs_f64().max(0.1);
            on_progress(DownloadProgress {
                filename: best.name.clone(),
                downloaded,
                total,
                percentage: pct,
                speed_bps,
                status: format!("Downloading {} ({pct:.1}%)", best.name),
            });
            last_tick = std::time::Instant::now();
        }
    }
    drop(out);

    if best.name.to_lowercase().ends_with(".zip") {
        on_progress(DownloadProgress {
            filename: best.name.clone(),
            downloaded: total,
            total,
            percentage: 98.0,
            speed_bps: 0.0,
            status: format!("Extracting {}...", best.name),
        });
        extract_zip_flat(&archive_path, &dest_dir)?;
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
            if let Ok(r) = ureq::get(&cudart.download_url)
                .set("User-Agent", "llama-manager")
                .call()
            {
                let cudart_zip = dest_dir.join(&cudart.name);
                if let Ok(mut f) = File::create(&cudart_zip) {
                    let _ = std::io::copy(&mut r.into_reader(), &mut f);
                }
                if cudart.name.to_lowercase().ends_with(".zip") {
                    let _ = extract_zip_flat(&cudart_zip, &dest_dir);
                }
                let _ = fs::remove_file(&cudart_zip);
            }
        }
    }

    let exe = dest_dir.join(server_exe_name());
    if !exe.exists() {
        return Err(format!(
            "Extracted release but {} was not found",
            server_exe_name()
        ));
    }

    let size_bytes = dir_size(&dest_dir);
    Ok(InstalledVersionInfo {
        id: version_id,
        tag: release.tag.clone(),
        variant: variant.to_string(),
        variant_name: variant_display_name(variant).to_string(),
        executable_path: exe.to_string_lossy().to_string(),
        size_bytes,
        size_display: format_bytes(size_bytes),
        is_active: true,
    })
}

fn extract_zip_flat(src_zip: &Path, dst_dir: &Path) -> Result<(), String> {
    let f = File::open(src_zip).map_err(|e| e.to_string())?;
    let mut archive = zip::ZipArchive::new(f).map_err(|e| e.to_string())?;

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        if entry.is_dir() {
            continue;
        }
        let Some(file_name) = Path::new(entry.name()).file_name().map(|n| n.to_os_string()) else {
            continue;
        };
        let out_path = dst_dir.join(file_name);
        let mut out_file = File::create(&out_path).map_err(|e| e.to_string())?;
        std::io::copy(&mut entry, &mut out_file).map_err(|e| e.to_string())?;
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
}
