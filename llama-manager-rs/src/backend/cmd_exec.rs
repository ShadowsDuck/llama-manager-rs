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
        let output = hidden_command("netstat")
            .args(["-ano", "-p", "TCP"])
            .output()
            .ok()?;
        let text = String::from_utf8_lossy(&output.stdout);
        parse_listener_pid(&text, port)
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

/// Parses `netstat -ano` output without relying on the localized state column.
///
/// A listening socket is identified structurally: its foreign address is a
/// wildcard (`0.0.0.0:0`, `[::]:0` or `*:*`) and its local address ends with the
/// requested port. The PID is always the last column.
#[cfg(any(target_os = "windows", test))]
fn parse_listener_pid(text: &str, port: u16) -> Option<u32> {
    let suffix = format!(":{port}");
    text.lines().find_map(|line| {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() < 5 || !cols[0].eq_ignore_ascii_case("tcp") {
            return None;
        }
        if !matches!(cols[2], "0.0.0.0:0" | "[::]:0" | "*:*") {
            return None;
        }
        if !cols[1].ends_with(&suffix) {
            return None;
        }
        cols[cols.len() - 1].parse::<u32>().ok()
    })
}

/// Best-effort executable name for a PID, used to make port-conflict errors clear.
pub fn process_name(pid: u32) -> Option<String> {
    #[cfg(target_os = "windows")]
    {
        let filter = format!("PID eq {pid}");
        let output = hidden_command("tasklist")
            .args(["/FI", filter.as_str(), "/FO", "CSV", "/NH"])
            .output()
            .ok()?;
        let text = String::from_utf8_lossy(&output.stdout);
        let line = text.lines().next()?.trim();
        if !line.starts_with('"') {
            return None;
        }
        line.trim_start_matches('"')
            .split('"')
            .next()
            .filter(|name| !name.is_empty())
            .map(str::to_string)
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
    fn parses_listening_pid_regardless_of_state_locale() {
        let english = "  TCP    127.0.0.1:8080    0.0.0.0:0    LISTENING    4321\r\n";
        assert_eq!(parse_listener_pid(english, 8080), Some(4321));

        let localized = "  TCP    0.0.0.0:8080    0.0.0.0:0    กำลังฟัง    99\r\n";
        assert_eq!(parse_listener_pid(localized, 8080), Some(99));

        let ipv6 = "  TCP    [::]:8080    [::]:0    LISTENING    77\r\n";
        assert_eq!(parse_listener_pid(ipv6, 8080), Some(77));
    }

    #[test]
    fn ignores_other_ports_and_connected_sockets() {
        let text = concat!(
            "  TCP    127.0.0.1:8081    0.0.0.0:0    LISTENING    1\r\n",
            "  TCP    127.0.0.1:8080    10.0.0.2:5555    ESTABLISHED    2\r\n",
        );
        assert_eq!(parse_listener_pid(text, 8080), None);
    }

    #[test]
    fn detects_a_bound_port() {
        let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        assert!(!port_available("127.0.0.1", port));
        assert!(!port_available("localhost", port));
        drop(listener);
        assert!(port_available("127.0.0.1", port));
    }
}
