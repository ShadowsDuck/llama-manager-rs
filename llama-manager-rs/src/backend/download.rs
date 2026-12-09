//! Shared, integrity-checked HTTP download used by models and release assets.
//!
//! A download always lands in a `.part` file first. The caller renames it only
//! after [`download_to_part`] confirms the byte count, so a dropped connection
//! can never be mistaken for a finished file (H-03).

use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

const CHUNK_BYTES: usize = 128 * 1024;

/// Downloads `url` into `part_path`, resuming an existing partial file when the
/// server supports byte ranges.
///
/// Returns the number of bytes stored in `part_path`. On any failure the
/// partial file is kept so a later retry can resume.
///
/// `expected_total` is a fallback size (for example the size reported by an
/// API). The HTTP headers win when both are present.
pub fn download_to_part(
    url: &str,
    part_path: &Path,
    expected_total: Option<u64>,
    cancel: &Arc<AtomicBool>,
    mut on_chunk: impl FnMut(u64, u64),
) -> Result<u64, String> {
    let existing = std::fs::metadata(part_path).map(|m| m.len()).unwrap_or(0);
    let mut req = ureq::get(url).set("User-Agent", "llama-manager");
    if existing > 0 {
        req = req.set("Range", &format!("bytes={existing}-"));
    }

    let resp = match req.call() {
        Ok(resp) => resp,
        // 416 with `Content-Range: bytes */<total>`: the partial file already
        // covers the whole asset, so there is nothing left to fetch.
        Err(ureq::Error::Status(416, resp)) if existing > 0 => {
            let total = resp
                .header("content-range")
                .and_then(|v| v.trim().strip_prefix("bytes */"))
                .and_then(|v| v.trim().parse::<u64>().ok());
            if total == Some(existing) {
                return Ok(existing);
            }
            return Err(format!(
                "Download failed: server rejected resume at byte {existing}"
            ));
        }
        Err(e) => return Err(format!("Download failed: {e}")),
    };

    let status = resp.status();
    if status != 200 && status != 206 {
        return Err(format!("Download failed: unexpected HTTP status {status}"));
    }

    let content_len = resp
        .header("content-length")
        .and_then(|v| v.trim().parse::<u64>().ok());

    let (start, total) = if status == 206 {
        let range = resp
            .header("content-range")
            .ok_or("Download failed: server sent 206 without Content-Range")?;
        let (range_start, range_total) = parse_content_range(range)
            .ok_or_else(|| format!("Download failed: invalid Content-Range '{range}'"))?;
        if range_start != existing {
            return Err(format!(
                "Download failed: server resumed at byte {range_start} but the partial file has {existing} bytes"
            ));
        }
        let total = range_total
            .or_else(|| content_len.map(|n| range_start + n))
            .or(expected_total);
        (existing, total)
    } else {
        // The server ignored the Range header: restart from scratch.
        if existing > 0 {
            let _ = std::fs::remove_file(part_path);
        }
        let total = content_len.or(expected_total);
        (0, total)
    };

    let total = total.unwrap_or(0);
    let mut file = if start > 0 {
        OpenOptions::new()
            .append(true)
            .open(part_path)
            .map_err(|e| format!("Cannot open partial download: {e}"))?
    } else {
        File::create(part_path).map_err(|e| format!("Cannot create partial download: {e}"))?
    };

    let mut reader = resp.into_reader();
    let mut buf = vec![0u8; CHUNK_BYTES];
    let mut received = start;
    on_chunk(received, total);

    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err("Download cancelled".into());
        }
        let n = reader
            .read(&mut buf)
            .map_err(|e| format!("Download interrupted: {e}"))?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n])
            .map_err(|e| format!("Cannot write partial download: {e}"))?;
        received += n as u64;
        if total > 0 && received > total {
            return Err(format!(
                "Download failed: server sent more than the declared {total} bytes"
            ));
        }
        on_chunk(received, total);
    }

    file.flush()
        .map_err(|e| format!("Cannot flush partial download: {e}"))?;
    let actual = file
        .metadata()
        .map_err(|e| format!("Cannot stat partial download: {e}"))?
        .len();
    drop(file);

    if total > 0 && actual != total {
        return Err(format!(
            "Download incomplete: saved {actual} of {total} bytes; kept {} for resume",
            part_path.display()
        ));
    }

    Ok(actual)
}

/// Parses `Content-Range: bytes <start>-<end>/<total>` (`*` means unknown).
fn parse_content_range(value: &str) -> Option<(u64, Option<u64>)> {
    let rest = value.trim().strip_prefix("bytes")?.trim_start();
    let (range, total) = rest.split_once('/')?;
    let start = range.split_once('-')?.0.trim().parse::<u64>().ok()?;
    let total = match total.trim() {
        "*" => None,
        t => Some(t.parse::<u64>().ok()?),
    };
    Some((start, total))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::path::PathBuf;
    use std::thread::JoinHandle;

    fn serve_once(response: Vec<u8>) -> (String, JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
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
            stream.write_all(&response).unwrap();
            String::from_utf8_lossy(&request).to_string()
        });
        (format!("http://{addr}/file.bin"), handle)
    }

    fn not_cancelled() -> Arc<AtomicBool> {
        Arc::new(AtomicBool::new(false))
    }

    fn temp_part(label: &str) -> (PathBuf, PathBuf) {
        let dir = std::env::temp_dir().join(format!(
            "llama-manager-download-{label}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let part = dir.join("file.bin.part");
        (dir, part)
    }

    #[test]
    fn completes_when_body_matches_content_length() {
        let (dir, part) = temp_part("ok");
        let (url, server) = serve_once(
            b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\nhello".to_vec(),
        );

        let bytes = download_to_part(&url, &part, None, &not_cancelled(), |_, _| {}).unwrap();
        server.join().unwrap();

        assert_eq!(bytes, 5);
        assert_eq!(std::fs::read(&part).unwrap(), b"hello");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn truncated_body_keeps_part_and_errors() {
        let (dir, part) = temp_part("truncated");
        let (url, server) = serve_once(
            b"HTTP/1.1 200 OK\r\nContent-Length: 10\r\nConnection: close\r\n\r\nhell".to_vec(),
        );

        let err = download_to_part(&url, &part, None, &not_cancelled(), |_, _| {}).unwrap_err();
        server.join().unwrap();

        assert!(
            err.contains("interrupted") || err.contains("incomplete"),
            "unexpected error: {err}"
        );
        assert!(part.exists(), "partial file should be kept for resume");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn resumes_from_existing_part_with_206() {
        let (dir, part) = temp_part("resume");
        std::fs::write(&part, b"abc").unwrap();
        let (url, server) = serve_once(
            b"HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 3-5/6\r\nContent-Length: 3\r\nConnection: close\r\n\r\ndef"
                .to_vec(),
        );

        let bytes = download_to_part(&url, &part, None, &not_cancelled(), |_, _| {}).unwrap();
        let request = server.join().unwrap();

        assert_eq!(bytes, 6);
        assert_eq!(std::fs::read(&part).unwrap(), b"abcdef");
        assert!(
            request.to_lowercase().contains("range: bytes=3-"),
            "request had no resume header: {request}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn restarts_when_server_ignores_range() {
        let (dir, part) = temp_part("restart");
        std::fs::write(&part, b"stale").unwrap();
        let (url, server) = serve_once(
            b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\nfresh".to_vec(),
        );

        download_to_part(&url, &part, None, &not_cancelled(), |_, _| {}).unwrap();
        server.join().unwrap();

        assert_eq!(std::fs::read(&part).unwrap(), b"fresh");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_resume_at_the_wrong_offset() {
        let (dir, part) = temp_part("offset");
        std::fs::write(&part, b"abc").unwrap();
        let (url, server) = serve_once(
            b"HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 1-5/6\r\nContent-Length: 5\r\nConnection: close\r\n\r\nbcdef"
                .to_vec(),
        );

        let err = download_to_part(&url, &part, None, &not_cancelled(), |_, _| {}).unwrap_err();
        server.join().unwrap();

        assert!(err.contains("resumed at byte 1"), "unexpected error: {err}");
        assert_eq!(std::fs::read(&part).unwrap(), b"abc");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn uses_expected_total_when_headers_omit_size() {
        let (dir, part) = temp_part("expected");
        let (url, server) =
            serve_once(b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\nhello".to_vec());

        let bytes = download_to_part(&url, &part, Some(5), &not_cancelled(), |_, _| {}).unwrap();
        server.join().unwrap();

        assert_eq!(bytes, 5);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_short_body_against_expected_total() {
        let (dir, part) = temp_part("short");
        let (url, server) =
            serve_once(b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\nhell".to_vec());

        let err = download_to_part(&url, &part, Some(10), &not_cancelled(), |_, _| {}).unwrap_err();
        server.join().unwrap();

        assert!(err.contains("incomplete"), "unexpected error: {err}");
        assert_eq!(std::fs::read(&part).unwrap(), b"hell");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_unexpected_http_status() {
        let (dir, part) = temp_part("status");
        let (url, server) = serve_once(
            b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
        );

        let err = download_to_part(&url, &part, None, &not_cancelled(), |_, _| {}).unwrap_err();
        server.join().unwrap();

        assert!(err.contains("404"), "unexpected error: {err}");
        assert!(!part.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn treats_complete_part_as_done_on_416() {
        let (dir, part) = temp_part("complete");
        std::fs::write(&part, b"hello").unwrap();
        let (url, server) = serve_once(
            b"HTTP/1.1 416 Range Not Satisfiable\r\nContent-Range: bytes */5\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                .to_vec(),
        );

        let bytes = download_to_part(&url, &part, None, &not_cancelled(), |_, _| {}).unwrap();
        server.join().unwrap();

        assert_eq!(bytes, 5);
        assert_eq!(std::fs::read(&part).unwrap(), b"hello");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_416_when_part_is_not_complete() {
        let (dir, part) = temp_part("416-short");
        std::fs::write(&part, b"hell").unwrap();
        let (url, server) = serve_once(
            b"HTTP/1.1 416 Range Not Satisfiable\r\nContent-Range: bytes */5\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                .to_vec(),
        );

        let err = download_to_part(&url, &part, None, &not_cancelled(), |_, _| {}).unwrap_err();
        server.join().unwrap();

        assert!(err.contains("rejected resume"), "unexpected error: {err}");
        assert_eq!(std::fs::read(&part).unwrap(), b"hell");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn parses_content_range_forms() {
        assert_eq!(parse_content_range("bytes 0-99/100"), Some((0, Some(100))));
        assert_eq!(parse_content_range("bytes 50-99/*"), Some((50, None)));
        assert_eq!(parse_content_range("garbage"), None);
    }
}
