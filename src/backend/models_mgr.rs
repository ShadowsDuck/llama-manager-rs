use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use super::atomic_write::write_atomic;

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
        let _ = write_atomic(&p, json.as_bytes());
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
        let identity = file_identity(&ext_path);
        if seen.contains(&identity) {
            continue;
        }
        if let Ok(meta) = fs::metadata(&ext_path)
            && meta.len() >= 1024 * 1024
        {
            seen.insert(identity);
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
    seen: &mut HashSet<FileIdentity>,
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
        if !seen.insert(file_identity(&path)) {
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

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum FileIdentity {
    #[cfg(windows)]
    Windows {
        volume: u32,
        index: u64,
    },
    #[cfg(unix)]
    Unix {
        dev: u64,
        ino: u64,
    },
    Path(PathBuf),
}

fn file_identity(path: &Path) -> FileIdentity {
    #[cfg(windows)]
    {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::Foundation::HANDLE;
        use windows_sys::Win32::Storage::FileSystem::{
            BY_HANDLE_FILE_INFORMATION, GetFileInformationByHandle,
        };
        if let Ok(file) = fs::File::open(path) {
            let mut info: BY_HANDLE_FILE_INFORMATION = unsafe { std::mem::zeroed() };
            let ok =
                unsafe { GetFileInformationByHandle(file.as_raw_handle() as HANDLE, &mut info) };
            if ok != 0 {
                let index = ((info.nFileIndexHigh as u64) << 32) | u64::from(info.nFileIndexLow);
                if index != 0 {
                    return FileIdentity::Windows {
                        volume: info.dwVolumeSerialNumber,
                        index,
                    };
                }
            }
        }
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if let Ok(meta) = fs::metadata(path) {
            return FileIdentity::Unix {
                dev: meta.dev(),
                ino: meta.ino(),
            };
        }
    }
    let resolved = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    FileIdentity::Path(resolved)
}

fn same_file(a: &Path, b: &Path) -> bool {
    file_identity(a) == file_identity(b)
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
    let mut path_str = source_path.to_string_lossy().to_string();
    let mut paths = load_registered_paths(app_data_dir);
    if let Some(existing) = paths
        .iter()
        .find(|p| *p == &path_str || same_file(Path::new(p), source_path))
        .cloned()
    {
        path_str = existing;
    } else {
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

#[derive(Debug, Clone)]
pub struct ImportFailure {
    pub path: PathBuf,
    pub reason: String,
}

#[derive(Debug, Clone)]
pub struct ImportOutcome {
    pub imported: Vec<ModelInfo>,
    pub failed: Vec<ImportFailure>,
}

fn record_failure(outcome: &mut ImportOutcome, path: &Path, reason: &str) {
    outcome.failed.push(ImportFailure {
        path: path.to_path_buf(),
        reason: reason.to_string(),
    });
}

pub fn import_model_paths(app_data_dir: &Path, paths: &[PathBuf]) -> ImportOutcome {
    let mut outcome = ImportOutcome {
        imported: Vec::new(),
        failed: Vec::new(),
    };
    let mut seen: HashSet<FileIdentity> = HashSet::new();
    for path in paths {
        if !path.is_file() {
            record_failure(&mut outcome, path, "Not a file");
            continue;
        }
        let file_name = path
            .file_name()
            .map(|name| name.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        if !file_name.ends_with(".gguf") {
            record_failure(&mut outcome, path, "Not a GGUF file");
            continue;
        }
        if is_projector_file(path) {
            record_failure(
                &mut outcome,
                path,
                "Vision projector files cannot be imported as models",
            );
            continue;
        }
        if !seen.insert(file_identity(path)) {
            continue;
        }
        match register_external_model(app_data_dir, path) {
            Ok(info) => outcome.imported.push(info),
            Err(e) => record_failure(&mut outcome, path, &e),
        }
    }
    outcome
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

    #[test]
    fn hardlink_import_lists_once_and_is_usable() {
        let root = temp_root("hardlink-import");
        let data = root.join("data");
        let models = root.join("models");
        let outside = root.join("outside");
        fs::create_dir_all(&data).unwrap();
        fs::create_dir_all(&models).unwrap();
        fs::create_dir_all(&outside).unwrap();
        let original = outside.join("model.Q4_K_M.gguf");
        write_gguf(&original);
        let link = outside.join("model-hardlink.gguf");
        fs::hard_link(&original, &link).unwrap();

        register_external_model(&data, &original).unwrap();
        let info = register_external_model(&data, &link).unwrap();
        assert_eq!(load_registered_paths(&data).len(), 1);

        let listed = list_local_models(&models, &data);
        assert_eq!(
            listed.len(),
            1,
            "same file via hardlink must list once: {listed:?}"
        );
        assert_eq!(info.path, original.to_string_lossy().to_string());
        assert!(super::super::gguf_parser::validate_gguf_magic(Path::new(&info.path)).is_ok());
        assert!(listed[0].size_bytes >= 1024 * 1024);

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn symlink_import_lists_once_and_is_usable() {
        let root = temp_root("symlink-import");
        let data = root.join("data");
        let models = root.join("models");
        let outside = root.join("outside");
        fs::create_dir_all(&data).unwrap();
        fs::create_dir_all(&models).unwrap();
        fs::create_dir_all(&outside).unwrap();
        let target = outside.join("real-model.gguf");
        write_gguf(&target);
        let link = outside.join("linked-model.gguf");
        if !symlink_file(&target, &link) {
            #[cfg(unix)]
            panic!("symlink creation must succeed on unix");
            #[cfg(not(unix))]
            {
                let _ = fs::remove_dir_all(&root);
                return;
            }
        }

        let info = register_external_model(&data, &link).unwrap();
        register_external_model(&data, &target).unwrap();
        assert_eq!(load_registered_paths(&data).len(), 1);

        let listed = list_local_models(&models, &data);
        assert_eq!(
            listed.len(),
            1,
            "same file via symlink must list once: {listed:?}"
        );
        assert!(super::super::gguf_parser::validate_gguf_magic(Path::new(&info.path)).is_ok());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn walk_dedupes_hardlinked_files_in_models_dir() {
        let root = temp_root("walk-hardlink");
        let data = root.join("data");
        let models = root.join("models");
        fs::create_dir_all(&data).unwrap();
        fs::create_dir_all(&models).unwrap();
        let original = models.join("a-model.gguf");
        write_gguf(&original);
        fs::hard_link(&original, models.join("b-model.gguf")).unwrap();

        let listed = list_local_models(&models, &data);
        assert_eq!(
            listed.len(),
            1,
            "hardlinked files in models dir must list once: {listed:?}"
        );

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn batch_import_registers_gguf_files_and_reports_failures() {
        let root = temp_root("batch-import");
        let data = root.join("data");
        let models = root.join("models");
        let outside = root.join("outside");
        fs::create_dir_all(&data).unwrap();
        fs::create_dir_all(&models).unwrap();
        fs::create_dir_all(&outside).unwrap();
        let good = outside.join("good-model.gguf");
        write_gguf(&good);
        let bad_magic = outside.join("bad-model.gguf");
        fs::write(&bad_magic, vec![0u8; 1024 * 1024 + 1]).unwrap();
        let text_file = outside.join("notes.txt");
        fs::write(&text_file, b"not a model").unwrap();
        let projector = outside.join("model.mmproj-f16.gguf");
        write_gguf(&projector);

        let outcome = import_model_paths(
            &data,
            &[
                good.clone(),
                bad_magic.clone(),
                text_file.clone(),
                projector.clone(),
                outside.clone(),
            ],
        );

        assert_eq!(outcome.imported.len(), 1, "{outcome:?}");
        assert_eq!(outcome.imported[0].name, "good-model.gguf");
        assert_eq!(outcome.failed.len(), 4, "{outcome:?}");
        let reasons: Vec<String> = outcome.failed.iter().map(|f| f.reason.clone()).collect();
        assert!(reasons.iter().any(|e| e.contains("GGUF")), "{reasons:?}");
        assert!(
            reasons.iter().any(|e| e.contains("projector")),
            "{reasons:?}"
        );
        assert_eq!(list_local_models(&models, &data).len(), 1);

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn batch_import_dedupes_same_file_reached_twice() {
        let root = temp_root("batch-dedupe");
        let data = root.join("data");
        let outside = root.join("outside");
        fs::create_dir_all(&data).unwrap();
        fs::create_dir_all(&outside).unwrap();
        let original = outside.join("model.gguf");
        write_gguf(&original);
        let link = outside.join("model-copy.gguf");
        fs::hard_link(&original, &link).unwrap();

        let outcome = import_model_paths(&data, &[original, link]);

        assert_eq!(outcome.imported.len(), 1, "{outcome:?}");
        assert!(outcome.failed.is_empty(), "{outcome:?}");
        assert_eq!(load_registered_paths(&data).len(), 1);

        let _ = fs::remove_dir_all(&root);
    }

    fn symlink_file(target: &Path, link: &Path) -> bool {
        #[cfg(windows)]
        {
            std::os::windows::fs::symlink_file(target, link).is_ok()
        }
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(target, link).is_ok()
        }
        #[cfg(not(any(windows, unix)))]
        {
            let _ = (target, link);
            false
        }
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
