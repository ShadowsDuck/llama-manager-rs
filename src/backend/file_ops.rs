use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(super) enum FileIdentity {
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

pub(super) fn file_identity(path: &Path) -> FileIdentity {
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

pub(super) fn same_file(a: &Path, b: &Path) -> bool {
    file_identity(a) == file_identity(b)
}

#[cfg(test)]
pub(super) fn symlink_file(target: &Path, link: &Path) -> bool {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path(label: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        std::env::temp_dir().join(format!(
            "llama-manager-file-ops-{label}-{}-{nanos}",
            std::process::id()
        ))
    }

    #[test]
    fn same_file_matches_hardlinks_and_rejects_different_files() {
        let dir = temp_path("hardlink");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let original = dir.join("a.gguf");
        let link = dir.join("b.gguf");
        let other = dir.join("c.gguf");
        fs::write(&original, b"hello").unwrap();
        fs::hard_link(&original, &link).unwrap();
        fs::write(&other, b"world").unwrap();

        assert!(same_file(&original, &original));
        assert!(same_file(&original, &link));
        assert!(!same_file(&original, &other));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_files_fall_back_to_distinct_paths() {
        let dir = temp_path("fallback");
        let missing = dir.join("missing.gguf");
        assert_eq!(file_identity(&missing), FileIdentity::Path(missing.clone()));
        assert!(same_file(&missing, &missing));
        assert_ne!(
            file_identity(&missing),
            file_identity(&dir.join("other.gguf"))
        );
    }
}
