use std::process::Command;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

/// Configures a `Command` to run without spawning a console window on Windows.
pub fn hidden_command(program: &str) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(target_os = "windows")]
    {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

pub fn trim_working_set() {
    #[cfg(target_os = "windows")]
    unsafe {
        use windows_sys::Win32::System::Threading::{GetCurrentProcess, SetProcessWorkingSetSize};
        SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
    }
}

pub fn open_folder(path: &str) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    let program = "explorer";
    #[cfg(target_os = "macos")]
    let program = "open";
    #[cfg(all(unix, not(target_os = "macos")))]
    let program = "xdg-open";

    hidden_command(program)
        .arg(path)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Returns true when a TCP listener can bind to `host:port` right now.
///
/// This is a cheap pre-flight check. The listener is dropped immediately, so a
/// racing process can still take the port afterwards; the spawn path remains the
/// final authority.
pub fn port_available(host: &str, port: u16) -> bool {
    let host = match host.trim() {
        "" | "localhost" => "127.0.0.1",
        other => other,
    };
    std::net::TcpListener::bind((host, port)).is_ok()
}

/// Returns the PID of the process listening on `port`, if it can be determined.
pub fn listener_pid(port: u16) -> Option<u32> {
    #[cfg(target_os = "windows")]
    {
        // Query the OS table directly instead of parsing localized `netstat`
        // output (and avoid spawning a process on the UI thread).
        listener_pid_v4(port).or_else(|| listener_pid_v6(port))
    }
    #[cfg(not(target_os = "windows"))]
    {
        let port_arg = format!("-iTCP:{port}");
        let output = hidden_command("lsof")
            .args(["-nP", port_arg.as_str(), "-sTCP:LISTEN", "-t"])
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        String::from_utf8_lossy(&output.stdout)
            .lines()
            .find_map(|line| line.trim().parse::<u32>().ok())
    }
}

/// Allocates the buffer for `GetExtendedTcpTable` for the given address family.
#[cfg(target_os = "windows")]
fn tcp_table_buffer(family: u32) -> Option<Vec<u32>> {
    use windows_sys::Win32::Foundation::ERROR_INSUFFICIENT_BUFFER;
    use windows_sys::Win32::NetworkManagement::IpHelper::{
        GetExtendedTcpTable, TCP_TABLE_OWNER_PID_LISTENER,
    };

    let mut required: u32 = 0;
    let status = unsafe {
        GetExtendedTcpTable(
            std::ptr::null_mut(),
            &mut required,
            0,
            family,
            TCP_TABLE_OWNER_PID_LISTENER,
            0,
        )
    };
    if status != ERROR_INSUFFICIENT_BUFFER || required == 0 {
        return None;
    }

    let words = required.div_ceil(4) as usize;
    let mut buffer = vec![0u32; words];
    let mut size = (words * 4) as u32;
    let status = unsafe {
        GetExtendedTcpTable(
            buffer.as_mut_ptr().cast(),
            &mut size,
            0,
            family,
            TCP_TABLE_OWNER_PID_LISTENER,
            0,
        )
    };
    (status == 0).then_some(buffer)
}

#[cfg(target_os = "windows")]
fn listener_pid_v4(port: u16) -> Option<u32> {
    use windows_sys::Win32::NetworkManagement::IpHelper::MIB_TCPROW_OWNER_PID;

    const AF_INET: u32 = 2;
    let buffer = tcp_table_buffer(AF_INET)?;
    let row_size = std::mem::size_of::<MIB_TCPROW_OWNER_PID>();
    let row_words = row_size / std::mem::size_of::<u32>();
    let entries = (buffer[0] as usize).min(buffer.len().saturating_sub(1) / row_words);
    let rows = unsafe {
        std::slice::from_raw_parts(
            buffer.as_ptr().add(1) as *const MIB_TCPROW_OWNER_PID,
            entries,
        )
    };
    rows.iter()
        .find(|row| u16::from_be((row.dwLocalPort & 0xffff) as u16) == port)
        .map(|row| row.dwOwningPid)
}

#[cfg(target_os = "windows")]
fn listener_pid_v6(port: u16) -> Option<u32> {
    use windows_sys::Win32::NetworkManagement::IpHelper::MIB_TCP6ROW_OWNER_PID;

    const AF_INET6: u32 = 23;
    let buffer = tcp_table_buffer(AF_INET6)?;
    let row_size = std::mem::size_of::<MIB_TCP6ROW_OWNER_PID>();
    let row_words = row_size / std::mem::size_of::<u32>();
    let entries = (buffer[0] as usize).min(buffer.len().saturating_sub(1) / row_words);
    let rows = unsafe {
        std::slice::from_raw_parts(
            buffer.as_ptr().add(1) as *const MIB_TCP6ROW_OWNER_PID,
            entries,
        )
    };
    rows.iter()
        .find(|row| u16::from_be((row.dwLocalPort & 0xffff) as u16) == port)
        .map(|row| row.dwOwningPid)
}

/// Best-effort executable name for a PID, used to make port-conflict errors clear.
pub fn process_name(pid: u32) -> Option<String> {
    #[cfg(target_os = "windows")]
    {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::Threading::{
            OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
        };

        let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        if handle.is_null() {
            return None;
        }
        let mut buffer = [0u16; 1024];
        let mut size = buffer.len() as u32;
        let ok = unsafe { QueryFullProcessImageNameW(handle, 0, buffer.as_mut_ptr(), &mut size) };
        unsafe { CloseHandle(handle) };
        if ok == 0 {
            return None;
        }
        std::path::Path::new(&String::from_utf16_lossy(&buffer[..size as usize]))
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let pid_arg = pid.to_string();
        let output = hidden_command("ps")
            .args(["-p", pid_arg.as_str(), "-o", "comm="])
            .output()
            .ok()?;
        let name = String::from_utf8_lossy(&output.stdout).trim().to_string();
        (!name.is_empty()).then_some(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_a_bound_port() {
        let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        assert!(!port_available("127.0.0.1", port));
        assert!(!port_available("localhost", port));
        drop(listener);
        assert!(port_available("127.0.0.1", port));
    }

    #[test]
    fn finds_the_pid_owning_a_local_listener() {
        let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        assert_eq!(
            listener_pid(port),
            Some(std::process::id()),
            "the OS table should map port {port} back to this process"
        );
    }

    #[test]
    fn reports_this_process_name() {
        let name = process_name(std::process::id()).expect("own process name");
        assert!(!name.is_empty());
    }
}
