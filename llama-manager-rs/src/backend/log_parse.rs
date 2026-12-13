use crate::backend::gguf_parser::DetectedModelParams;
use crate::backend::server_mgr::{GPU_LAYERS_ALL_THRESHOLD, ServerConfig};

const MIB: f64 = 1024.0 * 1024.0;

#[derive(Clone, Debug, Default)]
pub struct LogMemory {
    pub weights_gpu: Option<u64>,
    pub kv_gpu: Option<u64>,
    pub buffers_gpu: Option<u64>,
    pub offloaded_layers: Option<u32>,
    pub total_layers: Option<u32>,
}

impl LogMemory {
    pub fn has_measured(&self) -> bool {
        self.weights_gpu.is_some() || self.kv_gpu.is_some() || self.buffers_gpu.is_some()
    }
}

#[derive(Clone, Debug, Default)]
pub struct ModelMemory {
    pub weights: Option<u64>,
    pub kv: Option<u64>,
    pub buffers: Option<u64>,
    pub other: Option<u64>,
    pub total: Option<u64>,
    pub measured: bool,
    pub partial: bool,
}

/// Pre-start estimate shown on the launcher and in the GPU memory card.
#[derive(Clone, Debug, Default)]
pub struct MemoryPlan {
    pub weights: Option<u64>,
    pub kv: Option<u64>,
    pub buffers: Option<u64>,
    pub total: Option<u64>,
}

pub fn estimate_memory(
    file_size: Option<u64>,
    params: Option<&DetectedModelParams>,
    cfg: &ServerConfig,
) -> MemoryPlan {
    let ratio = offload_ratio(cfg, params, &LogMemory::default());
    let weights = file_size.map(|size| (size as f64 * ratio) as u64);
    let kv = params.and_then(|p| estimate_kv_bytes(p, cfg, ratio));
    let buffers = (ratio > 0.0).then_some((0.45 * 1024.0 * 1024.0 * 1024.0) as u64);
    let total = [weights, kv, buffers]
        .into_iter()
        .flatten()
        .fold(0u64, u64::saturating_add);
    MemoryPlan {
        weights,
        kv,
        buffers,
        total: (total > 0).then_some(total),
    }
}

pub fn parse_logs(lines: &[String]) -> LogMemory {
    let mut memory = LogMemory::default();
    for line in lines {
        let clean = strip_ansi(line);
        if let Some((label, bytes)) = parse_buffer_line(&clean, "model buffer size") {
            if is_gpu_label(&label) {
                memory.weights_gpu = Some(memory.weights_gpu.unwrap_or(0) + bytes);
            }
        } else if let Some((label, bytes)) = parse_buffer_line(&clean, "KV buffer size") {
            if is_gpu_label(&label) {
                memory.kv_gpu = Some(memory.kv_gpu.unwrap_or(0) + bytes);
            }
        } else if let Some((label, bytes)) = parse_buffer_line(&clean, "compute buffer size") {
            if is_gpu_label(&label) {
                memory.buffers_gpu = Some(memory.buffers_gpu.unwrap_or(0) + bytes);
            }
        } else if let Some((label, bytes)) = parse_buffer_line(&clean, "output buffer size") {
            if is_gpu_label(&label) {
                memory.buffers_gpu = Some(memory.buffers_gpu.unwrap_or(0) + bytes);
            }
        } else if let Some(rest) = clean.split("offloaded ").nth(1) {
            let Some((offloaded, rest)) = rest.split_once('/') else {
                continue;
            };
            let Some((total, _)) = rest.split_once(' ') else {
                continue;
            };
            if let (Ok(offloaded), Ok(total)) =
                (offloaded.trim().parse::<u32>(), total.trim().parse::<u32>())
            {
                memory.offloaded_layers = Some(offloaded);
                memory.total_layers = Some(total);
            }
        }
    }
    memory
}

fn parse_buffer_line(line: &str, marker: &str) -> Option<(String, u64)> {
    let idx = line.find(marker)?;
    let before = line[..idx].trim_end();
    let label = before
        .rsplit(char::is_whitespace)
        .next()
        .unwrap_or("")
        .trim()
        .to_string();
    let after = line[idx + marker.len()..].split_once('=')?.1;
    let value = after
        .split_whitespace()
        .next()?
        .trim()
        .parse::<f64>()
        .ok()?;
    if value <= 0.0 {
        return None;
    }
    Some((label, (value * MIB) as u64))
}

fn is_gpu_label(label: &str) -> bool {
    let upper = label.to_ascii_uppercase();
    !upper.is_empty() && !upper.contains("CPU")
}

pub fn strip_ansi(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\u{1b}' && chars.peek() == Some(&'[') {
            chars.next();
            for next in chars.by_ref() {
                if ('@'..='~').contains(&next) {
                    break;
                }
            }
            continue;
        }
        if ch != '\r' {
            out.push(ch);
        }
    }
    out
}

pub fn build_model_memory(
    file_size: Option<u64>,
    params: Option<&DetectedModelParams>,
    cfg: &ServerConfig,
    logs: &LogMemory,
    vram_used: Option<u64>,
    llama_vram: Option<u64>,
) -> ModelMemory {
    let ratio = offload_ratio(cfg, params, logs);
    let mut memory = ModelMemory::default();

    let estimated_weights = file_size.map(|size| (size as f64 * ratio) as u64);
    let estimated_kv = params.and_then(|p| estimate_kv_bytes(p, cfg, ratio));

    memory.weights = logs.weights_gpu.or(estimated_weights);
    memory.kv = logs.kv_gpu.or(estimated_kv);
    memory.buffers = logs.buffers_gpu;

    memory.measured = logs.weights_gpu.is_some() || logs.kv_gpu.is_some();
    memory.partial = logs.has_measured() && !(logs.weights_gpu.is_some() && logs.kv_gpu.is_some());

    let components = [memory.weights, memory.kv, memory.buffers]
        .into_iter()
        .flatten()
        .sum::<u64>();
    memory.total = llama_vram
        .filter(|value| *value > 0)
        .or((components > 0).then_some(components));

    memory.other = match (vram_used, llama_vram) {
        (Some(used), Some(llama)) => Some(used.saturating_sub(llama)),
        (Some(used), None) if used > 0 => Some(used),
        _ => None,
    };

    memory
}

fn offload_ratio(
    cfg: &ServerConfig,
    params: Option<&DetectedModelParams>,
    logs: &LogMemory,
) -> f64 {
    if cfg.execution_mode == "cpu" || cfg.gpu_layers <= 0 {
        return 0.0;
    }
    if let (Some(offloaded), Some(total)) = (logs.offloaded_layers, logs.total_layers)
        && total > 0
    {
        return (offloaded as f64 / total as f64).clamp(0.0, 1.0);
    }
    let layers = params.map(|p| p.block_count).unwrap_or(0);
    if layers > 0 {
        (cfg.gpu_layers as f64 / layers as f64).clamp(0.0, 1.0)
    } else if cfg.gpu_layers >= GPU_LAYERS_ALL_THRESHOLD {
        1.0
    } else {
        0.0
    }
}

fn estimate_kv_bytes(params: &DetectedModelParams, cfg: &ServerConfig, ratio: f64) -> Option<u64> {
    let layers = params.block_count;
    let heads = params.head_count;
    let kv_heads = params.head_count_kv.max(1);
    if layers == 0 || heads == 0 || params.embedding_length == 0 {
        return None;
    }
    let head_dim = params.embedding_length / heads;
    let key_len = if params.key_length > 0 {
        params.key_length
    } else {
        head_dim
    };
    let value_len = if params.value_length > 0 {
        params.value_length
    } else {
        head_dim
    };
    if key_len == 0 || value_len == 0 {
        return None;
    }

    let bytes_k = cache_bytes_per_element(&cfg.cache_type_k);
    let bytes_v = cache_bytes_per_element(&cfg.cache_type_v);
    let ctx = cfg.context_size.max(1) as f64;
    let per_token = kv_heads as f64 * (key_len as f64 * bytes_k + value_len as f64 * bytes_v);
    let total = per_token * layers as f64 * ctx;
    Some((total * ratio) as u64)
}

fn cache_bytes_per_element(cache_type: &str) -> f64 {
    match cache_type.trim().to_ascii_lowercase().as_str() {
        "q8_0" => 34.0 / 32.0,
        "q4_0" => 18.0 / 32.0,
        "q4_1" => 20.0 / 32.0,
        "q5_0" => 22.0 / 32.0,
        "q5_1" => 24.0 / 32.0,
        _ => 2.0,
    }
}

pub fn format_bytes(bytes: u64) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = KIB * 1024.0;
    const GIB: f64 = MIB * 1024.0;
    let bytes = bytes as f64;
    if bytes >= GIB {
        format!("{:.1} GB", bytes / GIB)
    } else if bytes >= MIB {
        format!("{:.0} MB", bytes / MIB)
    } else if bytes >= KIB {
        format!("{:.0} KB", bytes / KIB)
    } else {
        format!("{bytes:.0} B")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_gpu_buffer_lines() {
        let logs = vec![
            "load_tensors:      Vulkan0 model buffer size = 1024.00 MiB".to_string(),
            "llama_kv_cache:    Vulkan0 KV buffer size = 512.00 MiB".to_string(),
            "llama_context:     Vulkan0 compute buffer size = 256.00 MiB".to_string(),
            "llama_context:     Vulkan0  output buffer size = 64.00 MiB".to_string(),
            "load_tensors: offloaded 20/33 layers to GPU".to_string(),
        ];
        let parsed = parse_logs(&logs);
        assert_eq!(parsed.weights_gpu, Some(1024 * 1024 * 1024));
        assert_eq!(parsed.kv_gpu, Some(512 * 1024 * 1024));
        assert_eq!(parsed.buffers_gpu, Some(320 * 1024 * 1024));
        assert_eq!(parsed.offloaded_layers, Some(20));
        assert_eq!(parsed.total_layers, Some(33));
    }

    #[test]
    fn ignores_cpu_buffers() {
        let logs = vec!["load_tensors: CPU model buffer size = 1024.00 MiB".to_string()];
        let parsed = parse_logs(&logs);
        assert!(parsed.weights_gpu.is_none());
    }

    #[test]
    fn strips_ansi_sequences() {
        assert_eq!(strip_ansi("\u{1b}[31mred\u{1b}[0m"), "red");
    }

    #[test]
    fn kv_estimate_shrinks_for_quantized_cache_types() {
        let params = DetectedModelParams {
            architecture: String::new(),
            block_count: 10,
            context_length: 0,
            recommended_context: 0,
            embedding_length: 128,
            head_count: 2,
            head_count_kv: 1,
            key_length: 64,
            value_length: 64,
            has_sampling: false,
            temperature: None,
            top_p: None,
            top_k: None,
            min_p: None,
            repeat_penalty: None,
            rope_freq_base: 0.0,
            rope_scale: 0.0,
            has_thinking: false,
            reasoning_format: String::new(),
            enable_jinja: false,
            has_mtp: false,
            mtp_layers: 0,
            draft_spec_type: String::new(),
            mmproj_path: String::new(),
            summary: String::new(),
        };
        let kv = |cache_type_k: &str, cache_type_v: &str| {
            let cfg = ServerConfig {
                gpu_layers: 99,
                context_size: 4096,
                cache_type_k: cache_type_k.to_string(),
                cache_type_v: cache_type_v.to_string(),
                ..ServerConfig::default()
            };
            estimate_memory(None, Some(&params), &cfg).kv
        };
        assert_eq!(kv("f16", "f16"), Some(10_485_760));
        assert_eq!(kv("q8_0", "q8_0"), Some(5_570_560));
        assert_eq!(kv("q4_0", "q4_0"), Some(2_949_120));
        assert_eq!(kv("q8_0", "f16"), Some(8_028_160));
    }
}
