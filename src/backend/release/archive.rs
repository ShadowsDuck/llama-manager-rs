use flate2::read::MultiGzDecoder;
use std::fs::{self, File};
use std::io::{ErrorKind, Read, Write};
use std::path::{Component, Path, PathBuf};

use super::manager::server_exe_name;

/// Total extracted payload allowed per archive. Llama.cpp GPU packages are
/// under ~3 GB extracted; 8 GiB leaves headroom while stopping zip bombs.
const MAX_EXTRACTED_BYTES: u64 = 8 * 1024 * 1024 * 1024;
/// Maximum number of entries in one archive.
const MAX_ARCHIVE_ENTRIES: usize = 20_000;
/// Metadata entries (PAX headers, GNU long names) can never be large.
const MAX_TAR_METADATA_BYTES: u64 = 1024 * 1024;

pub(super) fn is_supported_archive(name: &str) -> bool {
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
pub(super) fn extract_archive(src_archive: &Path, dest: &Path) -> Result<(), String> {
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
