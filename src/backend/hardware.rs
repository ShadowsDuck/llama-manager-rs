use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

use super::cmd_exec::hidden_command;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HardwareInfo {
    pub os: String,
    pub arch: String,
    pub platform_display: String,
    pub cpu_model: String,
    pub cores: usize,
    pub threads: usize,
    pub gpu_name: String,
    pub vram: String,
    pub vram_bytes: Option<u64>,
    pub has_nvidia: bool,
    pub has_vulkan: bool,
    pub has_metal: bool,
    pub has_rocm: bool,
    pub recommended_backend: String,
    pub available_backends: Vec<String>,
}

static CACHED_HARDWARE: OnceLock<HardwareInfo> = OnceLock::new();

pub fn detect_hardware() -> HardwareInfo {
    CACHED_HARDWARE
        .get_or_init(detect_hardware_uncached)
        .clone()
}

/// Instant non-blocking hardware placeholder for first-frame startup (< 1ms).
pub fn fast_hardware_placeholder() -> HardwareInfo {
    let threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);
    let cores = physical_cores(threads);
    let arch = match std::env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        other => other,
    };
    let os = std::env::consts::OS;
    let platform_display = match os {
        "windows" => format!("Windows ({arch})"),
        "macos" => format!("macOS ({arch})"),
        "linux" => format!("Linux ({arch})"),
        _ => format!("{os} ({arch})"),
    };
    let recommended = if os == "macos" { "metal" } else { "cpu" };
    HardwareInfo {
        os: os.into(),
        arch: arch.into(),
        platform_display,
        cpu_model: "Detecting CPU...".into(),
        cores,
        threads,
        gpu_name: "Detecting GPU...".into(),
        vram: "Scanning...".into(),
        vram_bytes: None,
        has_nvidia: false,
        has_vulkan: false,
        has_metal: os == "macos",
        has_rocm: false,
        recommended_backend: recommended.into(),
        available_backends: vec![recommended.into()],
    }
}

fn physical_cores(threads: usize) -> usize {
    sysinfo::System::new()
        .physical_core_count()
        .unwrap_or(threads)
        .clamp(1, threads.max(1))
}

fn detect_hardware_uncached() -> HardwareInfo {
    let threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);
    let cores = physical_cores(threads);
    let arch = match std::env::consts::ARCH {
        "x86_64" => "x64".to_string(),
        "aarch64" => "arm64".to_string(),
        other => other.to_string(),
    };
    let os = std::env::consts::OS.to_string();

    let mut info = HardwareInfo {
        os: os.clone(),
        arch: arch.clone(),
        platform_display: format!("{os} ({arch})"),
        cpu_model: "Standard Processor".to_string(),
        cores,
        threads,
        gpu_name: "Default Display Adapter".to_string(),
        vram: "Shared / System".to_string(),
        vram_bytes: None,
        has_nvidia: false,
        has_vulkan: false,
        has_metal: false,
        has_rocm: false,
        recommended_backend: "cpu".to_string(),
        available_backends: vec!["cpu".to_string()],
    };

    #[cfg(target_os = "windows")]
    detect_windows(&mut info);

    #[cfg(target_os = "linux")]
    detect_linux(&mut info);

    #[cfg(target_os = "macos")]
    detect_macos(&mut info);

    info
}

#[cfg(target_os = "windows")]
fn detect_windows(info: &mut HardwareInfo) {
    info.platform_display = format!("Windows ({})", info.arch);

    if let Ok(out) = hidden_command("powershell")
        .args([
            "-NoProfile",
            "-Command",
            "Get-CimInstance Win32_Processor | Select-Object -First 1 Name, NumberOfCores, NumberOfLogicalProcessors | ConvertTo-Json",
        ])
        .output()
        && out.status.success() {
            let text = String::from_utf8_lossy(&out.stdout);
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&text) {
                if let Some(name) = val.get("Name").and_then(|v| v.as_str()) {
                    let trimmed = name.trim();
                    if !trimmed.is_empty() {
                        info.cpu_model = trimmed.to_string();
                    }
                }
                if let Some(c) = val.get("NumberOfCores").and_then(|v| v.as_u64())
                    && c > 0 {
                        info.cores = c as usize;
                    }
                if let Some(t) = val.get("NumberOfLogicalProcessors").and_then(|v| v.as_u64())
                    && t > 0 {
                        info.threads = t as usize;
                    }
            }
        }

    if let Ok(out) = hidden_command("powershell")
        .args([
            "-NoProfile",
            "-Command",
            "Get-CimInstance Win32_VideoController | Select-Object Name, AdapterRAM | ConvertTo-Json",
        ])
        .output()
        && out.status.success() {
            let text = String::from_utf8_lossy(&out.stdout);
            let lower = text.to_lowercase();
            let extracted_name = extract_gpu_name_from_json(&text);
            if lower.contains("nvidia") || lower.contains("geforce") || lower.contains("rtx") {
                info.has_nvidia = true;
                info.has_vulkan = true;
                info.recommended_backend = "cuda".to_string();
                info.gpu_name = extracted_name.unwrap_or_else(|| "NVIDIA GPU".to_string());
                info.vram = "Unknown".to_string();
                info.available_backends = vec!["cuda".into(), "vulkan".into(), "cpu".into()];
            } else if lower.contains("amd") || lower.contains("radeon") || lower.contains("intel") {
                info.has_vulkan = true;
                info.recommended_backend = "vulkan".to_string();
                info.gpu_name = extracted_name.unwrap_or_else(|| "Integrated / Vulkan GPU".to_string());
                info.vram = "Shared / System".to_string();
                info.available_backends = vec!["vulkan".into(), "cpu".into()];
            } else {
                info.gpu_name = extracted_name.unwrap_or_else(|| "Standard Graphics Adapter".to_string());
            }
        }

    if let Ok(out) = hidden_command("nvidia-smi")
        .args([
            "--query-gpu=gpu_name,memory.total",
            "--format=csv,noheader,nounits",
        ])
        .output()
        && out.status.success()
    {
        let text = String::from_utf8_lossy(&out.stdout);
        if let Some(first_line) = text.lines().next() {
            let parts: Vec<&str> = first_line.split(',').collect();
            if parts.len() >= 2 {
                info.gpu_name = parts[0].trim().to_string();
                if let Ok(mb) = parts[1].trim().parse::<u64>() {
                    info.vram = format!("{:.1} GB", mb as f64 / 1024.0);
                    info.vram_bytes = Some(mb.saturating_mul(1024 * 1024));
                }
                info.has_nvidia = true;
                info.has_vulkan = true;
                info.recommended_backend = "cuda".to_string();
                info.available_backends = vec!["cuda".into(), "vulkan".into(), "cpu".into()];
            }
        }
    }

    if let Some(bytes) = detect_windows_vram_total(&info.gpu_name) {
        info.vram_bytes = Some(bytes);
        info.vram = format!("{:.1} GB", bytes as f64 / (1024.0 * 1024.0 * 1024.0));
    }
}

#[cfg(target_os = "windows")]
fn detect_windows_vram_total(gpu_name: &str) -> Option<u64> {
    let script = "$items = Get-ItemProperty 'HKLM:\\SYSTEM\\CurrentControlSet\\Control\\Class\\{4d36e968-e325-11ce-bfc1-08002be10318}\\*' -ErrorAction SilentlyContinue | Where-Object { $_.'HardwareInformation.qwMemorySize' -gt 0 }; $items | Select-Object DriverDesc, @{n='Vram';e={$_.'HardwareInformation.qwMemorySize'}} | ConvertTo-Json -Compress";
    let out = hidden_command("powershell")
        .args(["-NoProfile", "-Command", script])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let value: serde_json::Value = serde_json::from_slice(&out.stdout).ok()?;
    let items: Vec<&serde_json::Value> = match &value {
        serde_json::Value::Array(items) => items.iter().collect(),
        other => vec![other],
    };
    let gpu_lower = gpu_name.to_ascii_lowercase();
    let mut best: Option<u64> = None;
    let mut matched: Option<u64> = None;
    for item in items {
        let Some(vram) = item.get("Vram").and_then(|v| {
            v.as_u64()
                .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
        }) else {
            continue;
        };
        if vram == 0 {
            continue;
        }
        best = Some(best.map_or(vram, |current| current.max(vram)));
        if let Some(desc) = item.get("DriverDesc").and_then(|v| v.as_str()) {
            let desc_lower = desc.to_ascii_lowercase();
            let family = ["nvidia", "geforce", "rtx", "amd", "radeon", "intel"]
                .into_iter()
                .find(|token| gpu_lower.contains(token) && desc_lower.contains(token));
            if family.is_some() {
                matched = Some(matched.map_or(vram, |current| current.max(vram)));
            }
        }
    }
    matched.or(best)
}

#[cfg(any(target_os = "linux", test))]
fn apply_rocm_detection(info: &mut HardwareInfo, kfd_present: bool, toolchain_present: bool) {
    if !kfd_present || !toolchain_present {
        return;
    }
    info.has_rocm = true;
    if !info.has_nvidia {
        info.gpu_name = "AMD Radeon (ROCm)".into();
        info.recommended_backend = "rocm".into();
    }
    if !info.available_backends.iter().any(|b| b == "rocm") {
        info.available_backends.push("rocm".into());
    }
}

#[cfg(target_os = "linux")]
fn rocm_smi_in_path() -> bool {
    std::env::var_os("PATH")
        .is_some_and(|path| std::env::split_paths(&path).any(|dir| dir.join("rocm-smi").exists()))
}

#[cfg(target_os = "linux")]
fn detect_linux(info: &mut HardwareInfo) {
    info.platform_display = format!("Linux ({})", info.arch);
    if let Ok(data) = std::fs::read_to_string("/proc/cpuinfo") {
        let mut count = 0usize;
        for line in data.lines() {
            if line.starts_with("model name") {
                if let Some((_, val)) = line.split_once(':') {
                    info.cpu_model = val.trim().to_string();
                }
            }
            if line.starts_with("processor") {
                count += 1;
            }
        }
        if count > 0 {
            info.threads = count;
            info.cores = physical_cores(count);
        }
    }

    if let Ok(out) = hidden_command("nvidia-smi")
        .args([
            "--query-gpu=gpu_name,memory.total",
            "--format=csv,noheader,nounits",
        ])
        .output()
    {
        if out.status.success() {
            let text = String::from_utf8_lossy(&out.stdout);
            if let Some(first_line) = text.lines().next() {
                let parts: Vec<&str> = first_line.split(',').collect();
                if parts.len() >= 2 {
                    info.gpu_name = parts[0].trim().to_string();
                    if let Ok(mb) = parts[1].trim().parse::<u64>() {
                        info.vram = format!("{} GB", mb / 1024);
                        info.vram_bytes = Some(mb.saturating_mul(1024 * 1024));
                    }
                    info.has_nvidia = true;
                    info.recommended_backend = "cuda".to_string();
                    info.available_backends.push("cuda".into());
                }
            }
        }
    }

    let toolchain_present = rocm_smi_in_path() || std::path::Path::new("/opt/rocm").exists();
    apply_rocm_detection(
        info,
        std::path::Path::new("/dev/kfd").exists(),
        toolchain_present,
    );
}

#[cfg(target_os = "macos")]
fn detect_macos(info: &mut HardwareInfo) {
    if info.arch == "arm64" {
        info.platform_display = "macOS (Apple Silicon)".to_string();
        info.has_metal = true;
        info.gpu_name = "Apple Silicon Metal GPU".to_string();
        info.recommended_backend = "metal".to_string();
        info.available_backends = vec!["metal".into(), "cpu".into()];
    } else {
        info.platform_display = "macOS (Intel x64)".to_string();
    }
}

fn extract_gpu_name_from_json(json_str: &str) -> Option<String> {
    let val: serde_json::Value = serde_json::from_str(json_str).ok()?;
    match val {
        serde_json::Value::Array(arr) => arr
            .iter()
            .filter_map(|item| item.get("Name").and_then(|v| v.as_str()))
            .find(|name| {
                let l = name.to_lowercase();
                l.contains("nvidia")
                    || l.contains("rtx")
                    || l.contains("geforce")
                    || l.contains("amd")
                    || l.contains("radeon")
            })
            .or_else(|| {
                arr.first()
                    .and_then(|item| item.get("Name").and_then(|v| v.as_str()))
            })
            .map(|s| s.trim().to_string()),
        serde_json::Value::Object(map) => map
            .get("Name")
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::physical_cores;

    #[test]
    fn rocm_detection_recommends_rocm_without_nvidia() {
        let mut info = super::HardwareInfo {
            has_nvidia: false,
            recommended_backend: "cpu".into(),
            available_backends: vec!["cpu".into()],
            ..super::fast_hardware_placeholder()
        };
        super::apply_rocm_detection(&mut info, true, true);
        assert!(info.has_rocm);
        assert_eq!(info.recommended_backend, "rocm");
        assert_eq!(info.gpu_name, "AMD Radeon (ROCm)");
        assert!(info.available_backends.contains(&"rocm".to_string()));
    }

    #[test]
    fn rocm_detection_keeps_cuda_recommendation_with_nvidia() {
        let mut info = super::HardwareInfo {
            has_nvidia: true,
            recommended_backend: "cuda".into(),
            available_backends: vec!["cuda".into(), "cpu".into()],
            ..super::fast_hardware_placeholder()
        };
        super::apply_rocm_detection(&mut info, true, true);
        assert!(info.has_rocm);
        assert_eq!(info.recommended_backend, "cuda");
        assert!(info.available_backends.contains(&"rocm".to_string()));
    }

    #[test]
    fn rocm_detection_requires_kfd_and_toolchain() {
        let mut info = super::HardwareInfo {
            has_rocm: false,
            ..super::fast_hardware_placeholder()
        };
        super::apply_rocm_detection(&mut info, true, false);
        assert!(!info.has_rocm);
        super::apply_rocm_detection(&mut info, false, true);
        assert!(!info.has_rocm);
    }

    #[test]
    fn physical_cores_stay_within_the_logical_count() {
        for threads in 1..=16 {
            let cores = physical_cores(threads);
            assert!((1..=threads).contains(&cores));
        }
    }
}
