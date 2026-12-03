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

/// Terminates lingering `llama-server` processes on Windows/Unix if needed.
pub fn kill_zombie_servers() {
    #[cfg(target_os = "windows")]
    {
        let _ = hidden_command("taskkill")
            .args(["/F", "/IM", "llama-server.exe"])
            .output();
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = hidden_command("pkill")
            .args(["-f", "llama-server"])
            .output();
    }
}
