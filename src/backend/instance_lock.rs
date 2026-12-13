//! Single-instance guard.
//!
//! The lock is scoped to the app data directory, so two portable copies in
//! different folders can run side by side while a second copy of the same
//! installation is rejected.

use std::path::Path;

#[derive(Debug)]
pub enum AcquireError {
    AlreadyRunning,
    Unavailable,
}

#[cfg(unix)]
pub use unix_impl::{InstanceLock, report_already_running};
#[cfg(windows)]
pub use windows_impl::{InstanceLock, report_already_running};

/// Acquires the lock for `app_data_dir`.
#[cfg(windows)]
pub fn acquire(app_data_dir: &Path) -> Result<InstanceLock, AcquireError> {
    windows_impl::InstanceLock::acquire(&lock_name(app_data_dir))
}

#[cfg(unix)]
pub fn acquire(app_data_dir: &Path) -> Result<InstanceLock, AcquireError> {
    unix_impl::InstanceLock::acquire(&app_data_dir.join(".instance.lock"))
}

/// Stable, path-derived name for the Windows named mutex (FNV-1a).
#[cfg(windows)]
fn lock_name(app_data_dir: &Path) -> String {
    let normalized = app_data_dir
        .to_string_lossy()
        .replace('\\', "/")
        .to_lowercase();
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in normalized.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("Local\\LlamaManagerRS-{hash:016x}")
}

#[cfg(windows)]
mod windows_impl {
    use windows_sys::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError};
    use windows_sys::Win32::System::Threading::CreateMutexW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONINFORMATION, MB_OK, MessageBoxW};

    use super::AcquireError;

    pub struct InstanceLock(*mut core::ffi::c_void);

    // SAFETY: the mutex handle is owned by this wrapper and only closed on drop.
    unsafe impl Send for InstanceLock {}

    impl InstanceLock {
        pub fn acquire(name: &str) -> Result<Self, AcquireError> {
            let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
            let handle = unsafe { CreateMutexW(std::ptr::null(), 1, wide.as_ptr()) };
            if handle.is_null() {
                return Err(AcquireError::Unavailable);
            }
            if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
                unsafe { CloseHandle(handle) };
                return Err(AcquireError::AlreadyRunning);
            }
            Ok(Self(handle))
        }
    }

    impl Drop for InstanceLock {
        fn drop(&mut self) {
            unsafe { CloseHandle(self.0) };
        }
    }

    pub fn report_already_running() {
        let text: Vec<u16> = "Llama Manager is already running in this installation."
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let caption: Vec<u16> = "Llama Manager"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                text.as_ptr(),
                caption.as_ptr(),
                MB_OK | MB_ICONINFORMATION,
            );
        }
    }
}

#[cfg(unix)]
mod unix_impl {
    use std::fs::{File, OpenOptions};
    use std::os::fd::AsRawFd;
    use std::path::Path;

    use super::AcquireError;

    pub struct InstanceLock(File);

    impl InstanceLock {
        pub fn acquire(path: &Path) -> Result<Self, AcquireError> {
            let file = OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(false)
                .open(path)
                .map_err(|_| AcquireError::Unavailable)?;
            let rc = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
            if rc == 0 {
                return Ok(Self(file));
            }
            match std::io::Error::last_os_error().raw_os_error() {
                Some(code) if code == libc::EWOULDBLOCK => Err(AcquireError::AlreadyRunning),
                _ => Err(AcquireError::Unavailable),
            }
        }
    }

    pub fn report_already_running() {
        eprintln!("Llama Manager is already running in this installation.");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_a_second_instance_and_releases_on_drop() {
        let dir =
            std::env::temp_dir().join(format!("llama-manager-lock-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();

        let first = acquire(&dir).expect("first acquire should succeed");
        match acquire(&dir) {
            Err(AcquireError::AlreadyRunning) => {}
            Ok(_) => panic!("second acquire unexpectedly succeeded"),
            Err(other) => panic!("expected AlreadyRunning, got {other:?}"),
        }

        drop(first);
        assert!(acquire(&dir).is_ok(), "lock should be released on drop");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
