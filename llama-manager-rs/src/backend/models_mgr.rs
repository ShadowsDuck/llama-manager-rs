use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, atomic::AtomicBool};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelInfo {
    pub name: String,
    pub path: String,
    pub size_bytes: u64,
    pub size_formatted: String,
    pub quant: String,
    pub is_external: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HuggingFaceFile {
    pub filename: String,
    pub size_bytes: u64,
    pub size_formatted: String,
    pub download_url: String,
    pub quant: String,
}

#[derive(Debug, Clone)]
pub struct DownloadProgress {
    pub filename: String,
    pub downloaded: u64,
    pub total: u64,
    pub percentage: f32,
    pub speed_bps: f64,
    pub status: String,
}

pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.0} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

pub fn detect_quant(filename: &str) -> String {
    let upper = filename.to_uppercase();
    for q in [
        "IQ1_S", "IQ1_M", "IQ2_XXS", "IQ2_XS", "IQ2_S", "IQ2_M", "IQ3_XXS", "IQ3_XS", "IQ3_S",
        "IQ3_M", "IQ4_NL", "IQ4_XS", "Q2_K_L", "Q2_K", "Q3_K_S", "Q3_K_M", "Q3_K_L", "Q4_K_S",
        "Q4_K_M", "Q4_0", "Q4_1", "Q5_K_S", "Q5_K_M", "Q5_0", "Q5_1", "Q6_K", "Q8_0", "BF16",
        "F16", "F32",
    ] {
        if upper.contains(q) {
            return q.to_string();
        }
    }
    "GGUF".to_string()
}

pub fn registry_path(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join("registered_models.json")
}

pub fn load_registered_paths(app_data_dir: &Path) -> Vec<String> {
    let p = registry_path(app_data_dir);
    fs::read_to_string(p)
        .ok()
        .and_then(|raw| serde_json::from_str::<Vec<String>>(&raw).ok())
        .unwrap_or_default()
}

pub fn save_registered_paths(app_data_dir: &Path, paths: &[String]) {
    let p = registry_path(app_data_dir);
    if let Ok(json) = serde_json::to_string_pretty(paths) {
        let _ = fs::write(p, json);
    }
}

/// Vision projectors (`*mmproj*.gguf`) cannot run as a main model, so they are
/// excluded from the selectable model list. The GGUF parser still finds them in
/// the model's folder for auto-detect.
pub fn is_projector_file(path: &Path) -> bool {
    path.file_name()
        .map(|name| name.to_string_lossy().to_lowercase().contains("mmproj"))
        .unwrap_or(false)
}

pub fn list_local_models(models_dir: &Path, app_data_dir: &Path) -> Vec<ModelInfo> {
    let mut models = Vec::new();
    let mut seen = HashSet::new();

    if models_dir.exists() {
        walk_models_dir(models_dir, models_dir, 0, &mut seen, &mut models);
    }

    for ext_path_str in load_registered_paths(app_data_dir) {
        let ext_path = PathBuf::from(&ext_path_str);
        if !ext_path.exists() {
            continue;
        }
        if is_projector_file(&ext_path) {
            continue;
        }
        let canon = fs::canonicalize(&ext_path).unwrap_or_else(|_| ext_path.clone());
        if seen.contains(&canon) {
            continue;
        }
        if let Ok(meta) = fs::metadata(&ext_path)
            && meta.len() >= 1024 * 1024
        {
            seen.insert(canon);
            let name = ext_path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("model.gguf")
                .to_string();
            models.push(ModelInfo {
                quant: detect_quant(&name),
                name,
                path: ext_path.to_string_lossy().to_string(),
                size_bytes: meta.len(),
                size_formatted: format_bytes(meta.len()),
                is_external: true,
            });
        }
    }

    models.sort_by_key(|a| a.name.to_lowercase());
    models
}

fn walk_models_dir(
    root: &Path,
    dir: &Path,
    depth: usize,
    seen: &mut HashSet<PathBuf>,
    out: &mut Vec<ModelInfo>,
) {
    if depth > 3 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let file_name = entry.file_name().to_string_lossy().to_string();
        if path.is_dir() {
            if file_name == "backends" || file_name == "bin" || file_name.starts_with('.') {
                continue;
            }
            walk_models_dir(root, &path, depth + 1, seen, out);
            continue;
        }
        if !file_name.to_lowercase().ends_with(".gguf") {
            continue;
        }
        if is_projector_file(&path) {
            continue;
        }
        let Ok(meta) = fs::metadata(&path) else {
            continue;
        };
        if meta.len() < 1024 * 1024 {
            continue;
        }
        let canon = fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
        if !seen.insert(canon) {
            continue;
        }
        let display_name = match path.strip_prefix(root).ok().and_then(|r| r.parent()) {
            Some(parent) if !parent.as_os_str().is_empty() => {
                format!("{file_name} ({})", parent.to_string_lossy())
            }
            _ => file_name.clone(),
        };
        out.push(ModelInfo {
            quant: detect_quant(&file_name),
            name: display_name,
            path: path.to_string_lossy().to_string(),
            size_bytes: meta.len(),
            size_formatted: format_bytes(meta.len()),
            is_external: false,
        });
    }
}

pub fn register_external_model(
    app_data_dir: &Path,
    source_path: &Path,
) -> Result<ModelInfo, String> {
    super::gguf_parser::validate_gguf_magic(source_path)
        .map_err(|e| format!("Cannot import file: {e}"))?;
    let meta = fs::metadata(source_path).map_err(|e| format!("Cannot read file: {e}"))?;
    if meta.len() < 1024 * 1024 {
        return Err("Selected file is smaller than 1 MB or invalid GGUF".into());
    }
    let path_str = source_path.to_string_lossy().to_string();
    let mut paths = load_registered_paths(app_data_dir);
    if !paths.iter().any(|p| p == &path_str) {
        paths.push(path_str.clone());
        save_registered_paths(app_data_dir, &paths);
    }
    let name = source_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("model.gguf")
        .to_string();
    Ok(ModelInfo {
        quant: detect_quant(&name),
        name,
        path: path_str,
        size_bytes: meta.len(),
        size_formatted: format_bytes(meta.len()),
        is_external: true,
    })
}

pub fn delete_model(
    app_data_dir: &Path,
    model_path: &Path,
    is_external: bool,
) -> Result<(), String> {
    let target = model_path.to_string_lossy().to_string();
    let mut paths = load_registered_paths(app_data_dir);
    let before = paths.len();
    paths.retain(|p| p != &target);
    if paths.len() != before {
        save_registered_paths(app_data_dir, &paths);
    }
    if !is_external && model_path.exists() {
        fs::remove_file(model_path).map_err(|e| format!("Failed to delete model file: {e}"))?;
    }
    Ok(())
}

pub fn fetch_hf_repo_ggufs(repo_id: &str) -> Result<Vec<HuggingFaceFile>, String> {
    let repo = repo_id.trim();
    if repo.is_empty() {
        return Err("Repository ID cannot be empty".into());
    }
    let url = format!("https://huggingface.co/api/models/{repo}");
    let agent = super::download::http_agent(super::download::API_READ_TIMEOUT);
    let resp = agent
        .get(&url)
        .set("User-Agent", "llama-manager")
        .call()
        .map_err(|e| format!("Hugging Face request failed: {e}"))?;

    #[derive(Deserialize)]
    struct HfModelResp {
        #[serde(default)]
        siblings: Vec<HfSibling>,
    }
    #[derive(Deserialize)]
    struct HfSibling {
        rfilename: String,
        #[serde(default)]
        size: u64,
    }

    let data: HfModelResp = resp
        .into_json()
        .map_err(|e| format!("Failed to parse Hugging Face response: {e}"))?;

    let files = data
        .siblings
        .into_iter()
        .filter(|s| s.rfilename.to_lowercase().ends_with(".gguf"))
        .map(|s| {
            let filename = Path::new(&s.rfilename)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(&s.rfilename)
                .to_string();
            let download_url =
                format!("https://huggingface.co/{repo}/resolve/main/{}", s.rfilename);
            HuggingFaceFile {
                quant: detect_quant(&s.rfilename),
                filename,
                size_bytes: s.size,
                size_formatted: if s.size > 0 {
                    format_bytes(s.size)
                } else {
                    "Unknown".into()
                },
                download_url,
            }
        })
        .collect();

    Ok(files)
}

pub fn download_model_with_progress(
    url: &str,
    models_dir: &Path,
    filename: &str,
    cancel: &Arc<AtomicBool>,
    mut on_progress: impl FnMut(DownloadProgress),
) -> Result<PathBuf, String> {
    let _ = fs::create_dir_all(models_dir);
    let clean_name = Path::new(filename)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("model.gguf");
    let dest_path = models_dir.join(clean_name);
    let part_path = models_dir.join(format!("{clean_name}.part"));

    let started_at = std::time::Instant::now();
    let mut last_emit = std::time::Instant::now();
    let mut announced = false;

    let downloaded =
        super::download::download_to_part(url, &part_path, None, cancel, |received, total| {
            let elapsed = started_at.elapsed().as_secs_f64().max(0.1);
            let pct = if total > 0 {
                (received as f32 / total as f32) * 100.0
            } else {
                0.0
            };
            if !announced || received == total || last_emit.elapsed().as_millis() >= 150 {
                announced = true;
                last_emit = std::time::Instant::now();
                on_progress(DownloadProgress {
                    filename: clean_name.to_string(),
                    downloaded: received,
                    total,
                    percentage: pct,
                    speed_bps: received as f64 / elapsed,
                    status: if total > 0 {
                        format!("Downloading {clean_name} ({pct:.1}%)")
                    } else {
                        format!("Downloading {clean_name}...")
                    },
                });
            }
        })?;

    if dest_path.exists() {
        let _ = fs::remove_file(&dest_path);
    }
    fs::rename(&part_path, &dest_path).map_err(|e| e.to_string())?;
    on_progress(DownloadProgress {
        filename: clean_name.to_string(),
        downloaded,
        total: downloaded,
        percentage: 100.0,
        speed_bps: 0.0,
        status: format!("Completed {clean_name}"),
    });
    Ok(dest_path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    #[test]
    fn projector_files_are_not_listed_as_models() {
        let root = temp_root("list-models");
        let models = root.join("models");
        fs::create_dir_all(&models).unwrap();
        write_gguf(&models.join("Index-Translate-9B.Q4_K_M.gguf"));
        write_gguf(&models.join("Index-Translate-9B.mmproj-f16.gguf"));
        write_gguf(&models.join("MODEL.MMPROJ.gguf"));

        let listed = list_local_models(&models, &root);
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].name, "Index-Translate-9B.Q4_K_M.gguf");
        assert!(is_projector_file(Path::new(
            "x/Index-Translate-9B.mmproj-f16.gguf"
        )));
        assert!(is_projector_file(Path::new("x/MODEL.MMPROJ.gguf")));
        assert!(!is_projector_file(Path::new(
            "x/Index-Translate-9B.Q4_K_M.gguf"
        )));

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_file_without_gguf_magic() {
        let root = temp_root("reject-magic");
        let data = root.join("data");
        fs::create_dir_all(&data).unwrap();
        let file = root.join("not-a-model.gguf");
        fs::write(&file, vec![0u8; 1024 * 1024 + 1]).unwrap();

        let err = register_external_model(&data, &file).unwrap_err();
        assert!(err.contains("GGUF"), "unexpected error: {err}");
        assert!(load_registered_paths(&data).is_empty());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn delete_unregisters_external_model_and_keeps_file() {
        let root = temp_root("delete-external");
        let data = root.join("data");
        let models = root.join("models");
        let outside = root.join("outside");
        fs::create_dir_all(&data).unwrap();
        fs::create_dir_all(&models).unwrap();
        fs::create_dir_all(&outside).unwrap();
        let file = outside.join("external-model.gguf");
        write_gguf(&file);
        register_external_model(&data, &file).unwrap();

        let listed = list_local_models(&models, &data);
        assert_eq!(listed.len(), 1);
        assert!(listed[0].is_external);

        delete_model(&data, Path::new(&listed[0].path), listed[0].is_external).unwrap();
        assert!(file.exists());
        assert!(load_registered_paths(&data).is_empty());
        assert!(list_local_models(&models, &data).is_empty());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn delete_walk_found_model_removes_file_and_registration() {
        let root = temp_root("delete-walk-found");
        let data = root.join("data");
        let drive = root.join("drive");
        let downloads = drive.join("Users").join("ShadowsDuck").join("Downloads");
        fs::create_dir_all(&data).unwrap();
        fs::create_dir_all(&downloads).unwrap();
        let file = downloads.join("Qwen3.5-2B-UD-IQ2_XXS.gguf");
        write_gguf(&file);
        register_external_model(&data, &file).unwrap();

        let listed = list_local_models(&drive, &data);
        assert_eq!(listed.len(), 1);
        assert!(!listed[0].is_external);

        delete_model(&data, Path::new(&listed[0].path), listed[0].is_external).unwrap();
        assert!(!file.exists());
        assert!(load_registered_paths(&data).is_empty());
        assert!(list_local_models(&drive, &data).is_empty());

        let _ = fs::remove_dir_all(&root);
    }

    fn write_gguf(path: &Path) {
        let mut bytes = vec![0u8; 1024 * 1024 + 1];
        bytes[..4].copy_from_slice(b"GGUF");
        fs::write(path, bytes).unwrap();
    }

    fn temp_root(label: &str) -> PathBuf {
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
}
