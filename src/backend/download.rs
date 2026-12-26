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
use std::time::{Duration, Instant};

const CHUNK_BYTES: usize = 128 * 1024;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const API_READ_TIMEOUT: Duration = Duration::from_secs(60);
const DOWNLOAD_READ_TIMEOUT: Duration = Duration::from_secs(120);
pub(crate) const DOWNLOAD_CANCELLED: &str = "Download cancelled";
const MAX_DOWNLOAD_RETRIES: usize = 3;
const RETRY_BASE_DELAY: Duration = Duration::from_secs(1);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DownloadTarget {
    BackendRelease,
    AppUpdate,
}

pub fn route_download_progress<T>(
    target: DownloadTarget,
    active_download: &mut Option<T>,
    snapshot: Option<T>,
    percentage: Option<u8>,
    on_app_update: impl FnOnce(u8),
) {
    *active_download = snapshot;
    if target == DownloadTarget::AppUpdate
        && let Some(percent) = percentage
    {
        on_app_update(percent);
    }
}

struct AttemptFailure {
    message: String,
    retryable: bool,
}

impl AttemptFailure {
    fn new(message: impl Into<String>, retryable: bool) -> Self {
        Self {
            message: message.into(),
            retryable,
        }
    }
}

fn http_agent(read_timeout: Duration) -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(CONNECT_TIMEOUT)
        .timeout_read(read_timeout)
        .build()
}

#[derive(Debug)]
pub(super) enum FetchError {
    Request(String),
    Read(String),
}

pub(super) struct FetchResponse {
    pub(super) status: u16,
    pub(super) location: Option<String>,
    pub(super) etag: Option<String>,
    pub(super) retry_after: Option<String>,
    pub(super) rate_limit_remaining: Option<String>,
    pub(super) rate_limit_reset: Option<String>,
    pub(super) body: String,
}

pub(super) fn fetch_text(url: &str, user_agent: &str, accept: &str) -> Result<String, FetchError> {
    let agent = http_agent(API_READ_TIMEOUT);
    let response = agent
        .get(url)
        .set("User-Agent", user_agent)
        .set("Accept", accept)
        .call()
        .map_err(|error| FetchError::Request(error.to_string()))?;
    response
        .into_string()
        .map_err(|error| FetchError::Read(error.to_string()))
}

pub(super) fn fetch_response(
    url: &str,
    user_agent: &str,
    accept: &str,
    if_none_match: Option<&str>,
    follow_redirects: bool,
) -> Result<FetchResponse, FetchError> {
    let mut builder = ureq::AgentBuilder::new()
        .timeout_connect(CONNECT_TIMEOUT)
        .timeout_read(API_READ_TIMEOUT);
    if !follow_redirects {
        builder = builder.redirects(0);
    }
    let agent = builder.build();
    let mut request = agent
        .get(url)
        .set("User-Agent", user_agent)
        .set("Accept", accept);
    if let Some(etag) = if_none_match {
        request = request.set("If-None-Match", etag);
    }
    let response = match request.call() {
        Ok(response) => response,
        Err(ureq::Error::Status(_, response)) => response,
        Err(error) => return Err(FetchError::Request(error.to_string())),
    };
    let status = response.status();
    let location = response.header("location").map(str::to_string);
    let etag = response.header("etag").map(str::to_string);
    let retry_after = response.header("retry-after").map(str::to_string);
    let rate_limit_remaining = response.header("x-ratelimit-remaining").map(str::to_string);
    let rate_limit_reset = response.header("x-ratelimit-reset").map(str::to_string);
    let body = response
        .into_string()
        .map_err(|error| FetchError::Read(error.to_string()))?;
    Ok(FetchResponse {
        status,
        location,
        etag,
        retry_after,
        rate_limit_remaining,
        rate_limit_reset,
        body,
    })
}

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
    on_chunk: impl FnMut(u64, u64),
) -> Result<u64, String> {
    download_with_retry(
        url,
        part_path,
        expected_total,
        cancel,
        DOWNLOAD_READ_TIMEOUT,
        MAX_DOWNLOAD_RETRIES,
        RETRY_BASE_DELAY,
        on_chunk,
    )
}

fn download_cancelled(cancel: &Arc<AtomicBool>) -> Option<String> {
    cancel
        .load(Ordering::Relaxed)
        .then(|| DOWNLOAD_CANCELLED.to_string())
}

#[allow(clippy::too_many_arguments)]
fn download_with_retry(
    url: &str,
    part_path: &Path,
    expected_total: Option<u64>,
    cancel: &Arc<AtomicBool>,
    read_timeout: Duration,
    max_retries: usize,
    base_delay: Duration,
    mut on_chunk: impl FnMut(u64, u64),
) -> Result<u64, String> {
    let mut retries_done = 0usize;
    loop {
        match download_once(
            url,
            part_path,
            expected_total,
            cancel,
            read_timeout,
            &mut on_chunk,
        ) {
            Ok(bytes) => return Ok(bytes),
            Err(fail) => {
                if let Some(err) = download_cancelled(cancel) {
                    return Err(err);
                }
                if !fail.retryable || retries_done >= max_retries {
                    let attempts = retries_done + 1;
                    return Err(if attempts > 1 {
                        format!("{} (failed after {attempts} attempts)", fail.message)
                    } else {
                        fail.message
                    });
                }
                retries_done += 1;
                let factor = 1u32 << (retries_done - 1).min(30);
                let delay = base_delay.checked_mul(factor).unwrap_or(base_delay);
                sleep_backoff(delay, cancel)?;
            }
        }
    }
}

fn sleep_backoff(delay: Duration, cancel: &Arc<AtomicBool>) -> Result<(), String> {
    let deadline = Instant::now() + delay;
    loop {
        if let Some(err) = download_cancelled(cancel) {
            return Err(err);
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Ok(());
        }
        std::thread::sleep(remaining.min(Duration::from_millis(10)));
    }
}

fn download_once(
    url: &str,
    part_path: &Path,
    expected_total: Option<u64>,
    cancel: &Arc<AtomicBool>,
    read_timeout: Duration,
    mut on_chunk: impl FnMut(u64, u64),
) -> Result<u64, AttemptFailure> {
    let existing = std::fs::metadata(part_path).map(|m| m.len()).unwrap_or(0);
    let agent = http_agent(read_timeout);
    let mut req = agent.get(url).set("User-Agent", "llama-manager");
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
            return Err(AttemptFailure::new(
                format!("Download failed: server rejected resume at byte {existing}"),
                false,
            ));
        }
        Err(e) => {
            if let Some(err) = download_cancelled(cancel) {
                return Err(AttemptFailure::new(err, false));
            }
            let retryable = match &e {
                ureq::Error::Status(code, _) => *code >= 500,
                ureq::Error::Transport(_) => true,
            };
            return Err(AttemptFailure::new(
                format!("Download failed: {e}"),
                retryable,
            ));
        }
    };

    let status = resp.status();
    if status != 200 && status != 206 {
        return Err(AttemptFailure::new(
            format!("Download failed: unexpected HTTP status {status}"),
            status >= 500,
        ));
    }

    let content_len = resp
        .header("content-length")
        .and_then(|v| v.trim().parse::<u64>().ok());

    let (start, total) = if status == 206 {
        let range = resp.header("content-range").ok_or_else(|| {
            AttemptFailure::new(
                "Download failed: server sent 206 without Content-Range",
                false,
            )
        })?;
        let (range_start, range_total) = parse_content_range(range).ok_or_else(|| {
            AttemptFailure::new(
                format!("Download failed: invalid Content-Range '{range}'"),
                false,
            )
        })?;
        if range_start != existing {
            return Err(AttemptFailure::new(
                format!(
                    "Download failed: server resumed at byte {range_start} but the partial file has {existing} bytes"
                ),
                false,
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
            .map_err(|e| AttemptFailure::new(format!("Cannot open partial download: {e}"), false))?
    } else {
        File::create(part_path).map_err(|e| {
            AttemptFailure::new(format!("Cannot create partial download: {e}"), false)
        })?
    };

    let mut reader = resp.into_reader();
    let mut buf = vec![0u8; CHUNK_BYTES];
    let mut received = start;
    on_chunk(received, total);

    loop {
        if let Some(err) = download_cancelled(cancel) {
            return Err(AttemptFailure::new(err, false));
        }
        let n = match reader.read(&mut buf) {
            Ok(n) => n,
            Err(e) => {
                if let Some(err) = download_cancelled(cancel) {
                    return Err(AttemptFailure::new(err, false));
                }
                return Err(AttemptFailure::new(
                    format!("Download interrupted: {e}"),
                    true,
                ));
            }
        };
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n]).map_err(|e| {
            AttemptFailure::new(format!("Cannot write partial download: {e}"), false)
        })?;
        received += n as u64;
        if total > 0 && received > total {
            return Err(AttemptFailure::new(
                format!("Download failed: server sent more than the declared {total} bytes"),
                false,
            ));
        }
        on_chunk(received, total);
    }

    file.flush()
        .map_err(|e| AttemptFailure::new(format!("Cannot flush partial download: {e}"), false))?;
    let actual = file
        .metadata()
        .map_err(|e| AttemptFailure::new(format!("Cannot stat partial download: {e}"), false))?
        .len();
    drop(file);

    if total > 0 && actual != total {
        return Err(AttemptFailure::new(
            format!(
                "Download incomplete: saved {actual} of {total} bytes; kept {} for resume",
                part_path.display()
            ),
            true,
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
    use std::net::{TcpListener, TcpStream};
    use std::path::PathBuf;
    use std::thread::JoinHandle;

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

    fn serve_once(response: Vec<u8>) -> (String, JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let request = read_request_header(&mut stream);
            stream.write_all(&response).unwrap();
            request
        });
        (format!("http://{addr}/file.bin"), handle)
    }

    fn serve_sequence(responses: Vec<Vec<u8>>) -> (String, JoinHandle<Vec<String>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = std::thread::spawn(move || {
            let mut requests = Vec::new();
            for response in &responses {
                let (mut stream, _) = listener.accept().unwrap();
                let request = read_request_header(&mut stream);
                stream.write_all(response).unwrap();
                requests.push(request);
            }
            requests
        });
        (format!("http://{addr}/file.bin"), handle)
    }

    fn serve_stalled() -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        std::thread::spawn(move || {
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
            let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 10\r\n\r\nhell");
            let _ = stream.flush();
            std::thread::sleep(std::time::Duration::from_secs(30));
        });
        format!("http://{addr}/file.bin")
    }

    fn serve_silent() -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0u8; 1024];
            let _ = stream.read(&mut buf);
            std::thread::sleep(std::time::Duration::from_secs(30));
        });
        format!("http://{addr}/file.bin")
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

        let err = download_with_retry(
            &url,
            &part,
            None,
            &not_cancelled(),
            DOWNLOAD_READ_TIMEOUT,
            0,
            Duration::ZERO,
            |_, _| {},
        )
        .unwrap_err();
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

        let err = download_with_retry(
            &url,
            &part,
            Some(10),
            &not_cancelled(),
            DOWNLOAD_READ_TIMEOUT,
            0,
            Duration::ZERO,
            |_, _| {},
        )
        .unwrap_err();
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
    fn stalled_body_errors_instead_of_hanging() {
        let (dir, part) = temp_part("stall");
        let url = serve_stalled();

        let started = std::time::Instant::now();
        let err = download_with_retry(
            &url,
            &part,
            None,
            &not_cancelled(),
            std::time::Duration::from_millis(200),
            0,
            std::time::Duration::ZERO,
            |_, _| {},
        )
        .unwrap_err();

        assert!(
            started.elapsed() < std::time::Duration::from_secs(5),
            "stall took {:?}",
            started.elapsed()
        );
        assert!(err.contains("interrupted"), "unexpected error: {err}");
        assert_eq!(std::fs::read(&part).unwrap(), b"hell");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cancel_during_stall_returns_cancelled() {
        let (dir, part) = temp_part("stall-cancel");
        let url = serve_stalled();
        let cancel = not_cancelled();
        let thread_cancel = cancel.clone();
        let thread_part = part.clone();
        let started = std::time::Instant::now();
        let handle = std::thread::spawn(move || {
            download_with_retry(
                &url,
                &thread_part,
                None,
                &thread_cancel,
                std::time::Duration::from_millis(200),
                0,
                std::time::Duration::ZERO,
                |_, _| {},
            )
        });
        std::thread::sleep(std::time::Duration::from_millis(100));
        cancel.store(true, Ordering::SeqCst);

        let err = handle.join().unwrap().unwrap_err();
        assert_eq!(err, "Download cancelled");
        assert!(
            started.elapsed() < std::time::Duration::from_secs(5),
            "took {:?}",
            started.elapsed()
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cancel_before_headers_returns_cancelled() {
        let (dir, part) = temp_part("silent-cancel");
        let url = serve_silent();
        let cancel = not_cancelled();
        let thread_cancel = cancel.clone();
        let thread_part = part.clone();
        let started = std::time::Instant::now();
        let handle = std::thread::spawn(move || {
            download_with_retry(
                &url,
                &thread_part,
                None,
                &thread_cancel,
                std::time::Duration::from_millis(200),
                0,
                std::time::Duration::ZERO,
                |_, _| {},
            )
        });
        std::thread::sleep(std::time::Duration::from_millis(100));
        cancel.store(true, Ordering::SeqCst);

        let err = handle.join().unwrap().unwrap_err();
        assert_eq!(err, "Download cancelled");
        assert!(
            started.elapsed() < std::time::Duration::from_secs(5),
            "took {:?}",
            started.elapsed()
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn http_agents_carry_connect_and_read_timeouts() {
        let api = format!("{:?}", http_agent(API_READ_TIMEOUT));
        assert!(api.contains("timeout_connect: Some(10s)"), "{api}");
        assert!(api.contains("timeout_read: Some(60s)"), "{api}");

        let download = format!("{:?}", http_agent(DOWNLOAD_READ_TIMEOUT));
        assert!(
            download.contains("timeout_connect: Some(10s)"),
            "{download}"
        );
        assert!(download.contains("timeout_read: Some(120s)"), "{download}");
    }

    #[test]
    fn retries_interrupted_download_and_resumes_from_part() {
        let (dir, part) = temp_part("retry-resume");
        let (url, server) = serve_sequence(vec![
            b"HTTP/1.1 200 OK\r\nContent-Length: 10\r\nConnection: close\r\n\r\n0123".to_vec(),
            b"HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 4-9/10\r\nContent-Length: 6\r\nConnection: close\r\n\r\n456789".to_vec(),
        ]);

        let bytes = download_with_retry(
            &url,
            &part,
            None,
            &not_cancelled(),
            DOWNLOAD_READ_TIMEOUT,
            3,
            std::time::Duration::from_millis(10),
            |_, _| {},
        )
        .unwrap();
        let requests = server.join().unwrap();

        assert_eq!(bytes, 10);
        assert_eq!(std::fs::read(&part).unwrap(), b"0123456789");
        assert_eq!(requests.len(), 2);
        assert!(
            requests[1].to_lowercase().contains("range: bytes=4-"),
            "retry did not resume: {}",
            requests[1]
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn gives_up_after_retries_and_keeps_part() {
        let (dir, part) = temp_part("retry-give-up");
        let truncated =
            b"HTTP/1.1 200 OK\r\nContent-Length: 10\r\nConnection: close\r\n\r\n0123".to_vec();
        let (url, server) = serve_sequence(vec![truncated; 4]);

        let err = download_with_retry(
            &url,
            &part,
            None,
            &not_cancelled(),
            DOWNLOAD_READ_TIMEOUT,
            3,
            std::time::Duration::from_millis(10),
            |_, _| {},
        )
        .unwrap_err();
        let requests = server.join().unwrap();

        assert!(err.contains("after 4 attempts"), "unexpected error: {err}");
        assert_eq!(requests.len(), 4);
        assert_eq!(std::fs::read(&part).unwrap(), b"0123");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cancel_during_backoff_stops_without_waiting() {
        let (dir, part) = temp_part("retry-cancel");
        let truncated =
            b"HTTP/1.1 200 OK\r\nContent-Length: 10\r\nConnection: close\r\n\r\n0123".to_vec();
        let (url, server) = serve_sequence(vec![truncated]);
        let cancel = not_cancelled();
        let thread_cancel = cancel.clone();
        let thread_part = part.clone();
        let thread_url = url.clone();
        let started = std::time::Instant::now();
        let handle = std::thread::spawn(move || {
            download_with_retry(
                &thread_url,
                &thread_part,
                None,
                &thread_cancel,
                DOWNLOAD_READ_TIMEOUT,
                3,
                std::time::Duration::from_secs(30),
                |_, _| {},
            )
        });
        std::thread::sleep(std::time::Duration::from_millis(300));
        cancel.store(true, Ordering::SeqCst);

        let err = handle.join().unwrap().unwrap_err();
        server.join().unwrap();

        assert_eq!(err, DOWNLOAD_CANCELLED);
        assert!(
            started.elapsed() < std::time::Duration::from_secs(5),
            "took {:?}",
            started.elapsed()
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn parses_content_range_forms() {
        assert_eq!(parse_content_range("bytes 0-99/100"), Some((0, Some(100))));
        assert_eq!(parse_content_range("bytes 50-99/*"), Some((50, None)));
        assert_eq!(parse_content_range("garbage"), None);
    }

    #[test]
    fn fetch_text_sends_headers_and_returns_body() {
        let body = r#"{"ok":true}"#;
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        );
        let (url, server) = serve_once(response.into_bytes());

        let text = fetch_text(&url, "test-agent", "application/json").unwrap();
        let request = server.join().unwrap();

        assert_eq!(text, body);
        let lower = request.to_lowercase();
        assert!(lower.contains("user-agent: test-agent"), "{request}");
        assert!(lower.contains("accept: application/json"), "{request}");
    }

    #[test]
    fn route_download_progress_isolates_release_and_app_update_targets() {
        let mut active = None;
        let mut app_updates = Vec::new();

        route_download_progress(
            DownloadTarget::BackendRelease,
            &mut active,
            Some("release-42"),
            Some(42),
            |pct| app_updates.push(pct),
        );
        assert_eq!(active, Some("release-42"));
        assert!(app_updates.is_empty());

        route_download_progress(
            DownloadTarget::AppUpdate,
            &mut active,
            Some("app-64"),
            Some(64),
            |pct| app_updates.push(pct),
        );
        assert_eq!(active, Some("app-64"));
        assert_eq!(app_updates, vec![64]);

        route_download_progress(DownloadTarget::AppUpdate, &mut active, None, None, |pct| {
            app_updates.push(pct)
        });
        assert_eq!(active, None);
        assert_eq!(app_updates, vec![64]);
    }
}
