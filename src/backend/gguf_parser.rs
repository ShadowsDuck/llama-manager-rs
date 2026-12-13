use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;
use std::time::Instant;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectedModelParams {
    pub architecture: String,
    pub block_count: usize,
    pub context_length: usize,
    pub recommended_context: usize,
    pub embedding_length: usize,
    pub head_count: usize,
    pub head_count_kv: usize,
    pub key_length: usize,
    pub value_length: usize,
    pub has_sampling: bool,
    pub temperature: Option<f64>,
    pub top_p: Option<f64>,
    pub top_k: Option<usize>,
    pub min_p: Option<f64>,
    pub repeat_penalty: Option<f64>,
    pub rope_freq_base: f64,
    pub rope_scale: f64,
    pub has_thinking: bool,
    pub reasoning_format: String,
    pub enable_jinja: bool,
    pub has_mtp: bool,
    pub mtp_layers: usize,
    pub draft_spec_type: String,
    pub mmproj_path: String,
    pub summary: String,
}

#[derive(Debug, Clone)]
enum MetaValue {
    UInt(u64),
    Int(i64),
    Float(f64),
    Bool(bool),
    Str(String),
}

fn read_u8<R: Read>(r: &mut R) -> Result<u8, String> {
    let mut buf = [0u8; 1];
    r.read_exact(&mut buf).map_err(|e| e.to_string())?;
    Ok(buf[0])
}

fn read_u16<R: Read>(r: &mut R) -> Result<u16, String> {
    let mut buf = [0u8; 2];
    r.read_exact(&mut buf).map_err(|e| e.to_string())?;
    Ok(u16::from_le_bytes(buf))
}

fn read_i16<R: Read>(r: &mut R) -> Result<i16, String> {
    let mut buf = [0u8; 2];
    r.read_exact(&mut buf).map_err(|e| e.to_string())?;
    Ok(i16::from_le_bytes(buf))
}

fn read_u32<R: Read>(r: &mut R) -> Result<u32, String> {
    let mut buf = [0u8; 4];
    r.read_exact(&mut buf).map_err(|e| e.to_string())?;
    Ok(u32::from_le_bytes(buf))
}

fn read_i32<R: Read>(r: &mut R) -> Result<i32, String> {
    let mut buf = [0u8; 4];
    r.read_exact(&mut buf).map_err(|e| e.to_string())?;
    Ok(i32::from_le_bytes(buf))
}

fn read_f32<R: Read>(r: &mut R) -> Result<f32, String> {
    let mut buf = [0u8; 4];
    r.read_exact(&mut buf).map_err(|e| e.to_string())?;
    Ok(f32::from_le_bytes(buf))
}

fn read_u64<R: Read>(r: &mut R) -> Result<u64, String> {
    let mut buf = [0u8; 8];
    r.read_exact(&mut buf).map_err(|e| e.to_string())?;
    Ok(u64::from_le_bytes(buf))
}

fn read_i64<R: Read>(r: &mut R) -> Result<i64, String> {
    let mut buf = [0u8; 8];
    r.read_exact(&mut buf).map_err(|e| e.to_string())?;
    Ok(i64::from_le_bytes(buf))
}

fn read_f64<R: Read>(r: &mut R) -> Result<f64, String> {
    let mut buf = [0u8; 8];
    r.read_exact(&mut buf).map_err(|e| e.to_string())?;
    Ok(f64::from_le_bytes(buf))
}

fn discard_bytes<R: Read>(r: &mut R, mut n: u64) -> Result<(), String> {
    let mut buf = [0u8; 8192];
    while n > 0 {
        let to_read = (n as usize).min(buf.len());
        r.read_exact(&mut buf[..to_read])
            .map_err(|e| e.to_string())?;
        n -= to_read as u64;
    }
    Ok(())
}

const MAX_STRING_LEN: u64 = 10 * 1024 * 1024;

fn read_magic<R: Read>(r: &mut R) -> Result<(), String> {
    let mut magic = [0u8; 4];
    r.read_exact(&mut magic)
        .map_err(|e| format!("failed to read magic header: {e}"))?;
    if &magic != b"GGUF" {
        return Err(format!(
            "not a valid GGUF file (magic header {:?})",
            String::from_utf8_lossy(&magic)
        ));
    }
    Ok(())
}

pub fn validate_gguf_magic(file_path: &Path) -> Result<(), String> {
    let mut f = File::open(file_path).map_err(|e| format!("failed to open GGUF file: {e}"))?;
    read_magic(&mut f)
}

fn scalar_size(val_type: u32) -> Option<u64> {
    match val_type {
        0 | 1 | 7 => Some(1),
        2 | 3 => Some(2),
        4..=6 => Some(4),
        10..=12 => Some(8),
        _ => None,
    }
}

fn read_gguf_string<R: Read>(r: &mut R) -> Result<String, String> {
    let len = read_u64(r)?;
    if len > MAX_STRING_LEN {
        return Err(format!("string length exceeds sanity threshold: {len}"));
    }
    let mut buf = vec![0u8; len as usize];
    r.read_exact(&mut buf).map_err(|e| e.to_string())?;
    Ok(String::from_utf8_lossy(&buf).into_owned())
}

fn skip_gguf_value<R: Read>(r: &mut R, val_type: u32) -> Result<(), String> {
    match val_type {
        0 | 1 | 7 => discard_bytes(r, 1),
        2 | 3 => discard_bytes(r, 2),
        4..=6 => discard_bytes(r, 4),
        10..=12 => discard_bytes(r, 8),
        8 => {
            let s_len = read_u64(r)?;
            discard_bytes(r, s_len)
        }
        9 => {
            let arr_type = read_u32(r)?;
            let arr_len = read_u64(r)?;
            if arr_type == 9 {
                for _ in 0..arr_len {
                    skip_gguf_value(r, 9)?;
                }
                return Ok(());
            }
            if arr_type == 8 {
                for _ in 0..arr_len {
                    let s_len = read_u64(r)?;
                    discard_bytes(r, s_len)?;
                }
                return Ok(());
            }
            let Some(elem_size) = scalar_size(arr_type) else {
                return Err(format!("unknown GGUF array element type {arr_type}"));
            };
            let total = arr_len
                .checked_mul(elem_size)
                .ok_or_else(|| format!("array byte length overflows: {arr_len} elements"))?;
            discard_bytes(r, total)
        }
        other => Err(format!("unknown GGUF value type {other}")),
    }
}

fn parse_gguf_metadata(file_path: &Path) -> Result<HashMap<String, MetaValue>, String> {
    let f = File::open(file_path).map_err(|e| format!("failed to open GGUF file: {e}"))?;
    let mut br = BufReader::with_capacity(2 * 1024 * 1024, f);

    read_magic(&mut br)?;

    let version = read_u32(&mut br)?;
    if !(2..=3).contains(&version) {
        return Err(format!(
            "unsupported GGUF version {version} (only v2 and v3 supported)"
        ));
    }

    let tensor_count = read_u64(&mut br)?;
    let kv_count = read_u64(&mut br)?;
    let mut meta = HashMap::with_capacity(kv_count.min(4096) as usize);

    for i in 0..kv_count {
        let key = read_gguf_string(&mut br)
            .map_err(|e| format!("error reading metadata key #{i}: {e}"))?;
        let val_type = read_u32(&mut br)?;
        match val_type {
            0 => {
                meta.insert(key, MetaValue::UInt(read_u8(&mut br)? as u64));
            }
            1 => {
                meta.insert(key, MetaValue::Int(read_u8(&mut br)? as i8 as i64));
            }
            2 => {
                meta.insert(key, MetaValue::UInt(read_u16(&mut br)? as u64));
            }
            3 => {
                meta.insert(key, MetaValue::Int(read_i16(&mut br)? as i64));
            }
            4 => {
                meta.insert(key, MetaValue::UInt(read_u32(&mut br)? as u64));
            }
            5 => {
                meta.insert(key, MetaValue::Int(read_i32(&mut br)? as i64));
            }
            6 => {
                meta.insert(key, MetaValue::Float(read_f32(&mut br)? as f64));
            }
            7 => {
                meta.insert(key, MetaValue::Bool(read_u8(&mut br)? != 0));
            }
            8 => {
                let s = read_gguf_string(&mut br)?;
                meta.insert(key, MetaValue::Str(s));
            }
            10 => {
                meta.insert(key, MetaValue::UInt(read_u64(&mut br)?));
            }
            11 => {
                meta.insert(key, MetaValue::Int(read_i64(&mut br)?));
            }
            12 => {
                meta.insert(key, MetaValue::Float(read_f64(&mut br)?));
            }
            9 => {
                skip_gguf_value(&mut br, 9)?;
            }
            other => {
                return Err(format!("unknown GGUF value type {other} for key {key}"));
            }
        }
    }

    let has_mtp_kv = meta.keys().any(|k| {
        let lk = k.to_lowercase();
        lk.ends_with(".nextn_predict_layers")
            || lk.ends_with(".num_nextn_predict_layers")
            || lk.ends_with(".mtp_layers")
    });

    if !has_mtp_kv && tensor_count > 0 && tensor_count <= 20_000 {
        for _ in 0..tensor_count {
            let Ok(t_name) = read_gguf_string(&mut br) else {
                break;
            };
            let lt = t_name.to_lowercase();
            if lt.contains(".nextn.")
                || lt.starts_with("nextn.")
                || lt.contains(".mtp.")
                || lt.starts_with("mtp.")
            {
                meta.insert("_has_mtp_tensors".to_string(), MetaValue::Bool(true));
                break;
            }
            let Ok(n_dims) = read_u32(&mut br) else {
                break;
            };
            if n_dims > 16 {
                break;
            }
            if discard_bytes(&mut br, (n_dims as u64) * 8 + 4 + 8).is_err() {
                break;
            }
        }
    }

    Ok(meta)
}

fn get_meta_int(meta: &HashMap<String, MetaValue>, keys: &[String]) -> Option<usize> {
    for k in keys {
        if let Some(val) = meta.get(k) {
            match val {
                MetaValue::UInt(v) => return Some(*v as usize),
                MetaValue::Int(v) if *v >= 0 => return Some(*v as usize),
                MetaValue::Float(v) if *v >= 0.0 => return Some(*v as usize),
                _ => {}
            }
        }
    }
    None
}

fn get_meta_float(meta: &HashMap<String, MetaValue>, keys: &[String]) -> Option<f64> {
    for k in keys {
        if let Some(val) = meta.get(k) {
            match val {
                MetaValue::Float(v) => return Some(*v),
                MetaValue::UInt(v) => return Some(*v as f64),
                MetaValue::Int(v) => return Some(*v as f64),
                _ => {}
            }
        }
    }
    None
}

fn get_meta_str(meta: &HashMap<String, MetaValue>, keys: &[&str]) -> Option<String> {
    for k in keys {
        if let Some(MetaValue::Str(s)) = meta.get(*k) {
            let trimmed = s.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    None
}

pub fn extract_model_parameters(file_path: &Path) -> Result<DetectedModelParams, String> {
    let start = Instant::now();
    let meta = parse_gguf_metadata(file_path)?;
    let elapsed_ms = start.elapsed().as_millis();

    let arch = get_meta_str(&meta, &["general.architecture"]).unwrap_or_else(|| "model".into());

    let block_count = get_meta_int(
        &meta,
        &[
            format!("{arch}.block_count"),
            "general.block_count".into(),
            "llm.block_count".into(),
        ],
    )
    .unwrap_or(0);

    let mut context_length = get_meta_int(
        &meta,
        &[
            format!("{arch}.context_length"),
            "general.context_length".into(),
            "llm.context_length".into(),
        ],
    )
    .unwrap_or(0);
    if context_length == 0 {
        context_length = 4096;
    }

    let recommended_context = if context_length > 32768 {
        16384
    } else {
        context_length
    };

    let embedding_length = get_meta_int(
        &meta,
        &[
            format!("{arch}.embedding_length"),
            "general.embedding_length".into(),
        ],
    )
    .unwrap_or(0);

    let head_count = get_meta_int(
        &meta,
        &[
            format!("{arch}.attention.head_count"),
            "general.attention.head_count".into(),
        ],
    )
    .unwrap_or(0);

    let head_count_kv = get_meta_int(
        &meta,
        &[
            format!("{arch}.attention.head_count_kv"),
            "general.attention.head_count_kv".into(),
        ],
    )
    .unwrap_or(head_count);

    let key_length = get_meta_int(
        &meta,
        &[
            format!("{arch}.attention.key_length"),
            "general.attention.key_length".into(),
        ],
    )
    .unwrap_or(0);

    let value_length = get_meta_int(
        &meta,
        &[
            format!("{arch}.attention.value_length"),
            "general.attention.value_length".into(),
        ],
    )
    .unwrap_or(0);

    let rope_freq_base = get_meta_float(
        &meta,
        &[
            format!("{arch}.rope.freq_base"),
            "general.rope.freq_base".into(),
        ],
    )
    .filter(|v| *v > 0.0)
    .unwrap_or(0.0);

    let rope_scale = get_meta_float(
        &meta,
        &[
            format!("{arch}.rope.scale_linear"),
            "general.rope.scale_linear".into(),
        ],
    )
    .filter(|v| *v > 0.0)
    .unwrap_or(0.0);

    let mut has_sampling = false;
    let temperature = get_meta_float(
        &meta,
        &[
            "general.sampling.temp".into(),
            "general.sampling.temperature".into(),
        ],
    )
    .filter(|v| *v >= 0.0)
    .map(|v| {
        has_sampling = true;
        (v * 100.0).round() / 100.0
    });

    let top_p = get_meta_float(&meta, &["general.sampling.top_p".into()])
        .filter(|v| *v > 0.0 && *v <= 1.0)
        .map(|v| {
            has_sampling = true;
            (v * 100.0).round() / 100.0
        });

    let top_k = get_meta_int(&meta, &["general.sampling.top_k".into()]).filter(|v| {
        if *v > 0 {
            has_sampling = true;
            true
        } else {
            false
        }
    });

    let min_p = get_meta_float(&meta, &["general.sampling.min_p".into()])
        .filter(|v| *v > 0.0 && *v <= 1.0)
        .map(|v| {
            has_sampling = true;
            (v * 100.0).round() / 100.0
        });

    let repeat_penalty = get_meta_float(
        &meta,
        &[
            "general.sampling.repeat_penalty".into(),
            "general.sampling.repetition_penalty".into(),
        ],
    )
    .filter(|v| *v > 0.0)
    .map(|v| {
        has_sampling = true;
        (v * 100.0).round() / 100.0
    });

    let chat_template = get_meta_str(&meta, &["tokenizer.chat_template"]).unwrap_or_default();
    let lower_template = chat_template.to_lowercase();
    let mut enable_jinja = chat_template.contains("{%") || chat_template.contains("{{");

    let has_thinking = lower_template.contains("<think>")
        || lower_template.contains("preserve_thinking")
        || lower_template.contains("reasoning_content")
        || lower_template.contains("deepseek")
        || lower_template.contains("thought");

    let reasoning_format = if has_thinking {
        enable_jinja = true;
        "deepseek-legacy".to_string()
    } else {
        "none".to_string()
    };

    let mut mtp_layers = get_meta_int(
        &meta,
        &[
            format!("{arch}.nextn_predict_layers"),
            format!("{arch}.num_nextn_predict_layers"),
            format!("{arch}.mtp_layers"),
            "general.nextn_predict_layers".into(),
        ],
    )
    .unwrap_or(0);

    if mtp_layers == 0 {
        for k in meta.keys() {
            let lk = k.to_lowercase();
            if (lk.ends_with(".nextn_predict_layers")
                || lk.ends_with(".num_nextn_predict_layers")
                || lk.ends_with(".mtp_layers"))
                && let Some(v) = get_meta_int(&meta, std::slice::from_ref(k))
                && v > 0
            {
                mtp_layers = v;
                break;
            }
        }
    }

    let (has_mtp, mtp_layers, draft_spec_type) = if mtp_layers > 0 {
        (true, mtp_layers, "draft-mtp".to_string())
    } else if matches!(meta.get("_has_mtp_tensors"), Some(MetaValue::Bool(true))) {
        (true, 1, "draft-mtp".to_string())
    } else {
        (false, 0, String::new())
    };

    let mut mmproj_path = String::new();
    let base_no_ext = file_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();
    if let Some(dir) = file_path.parent()
        && let Ok(entries) = std::fs::read_dir(dir)
    {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            let lower = name.to_lowercase();
            if lower.ends_with(".gguf")
                && lower.contains("mmproj")
                && (lower.starts_with(&base_no_ext) || mmproj_path.is_empty())
            {
                mmproj_path = entry.path().to_string_lossy().to_string();
            }
        }
    }

    let mut summary_parts = vec![format!("{block_count} layers")];
    if context_length >= 1024 {
        summary_parts.push(format!("{}K context (native)", context_length / 1024));
    } else {
        summary_parts.push(format!("{context_length} context"));
    }
    if has_sampling {
        if let Some(t) = temperature {
            summary_parts.push(format!("temp {t:.2}"));
        }
        if let Some(p) = top_p {
            summary_parts.push(format!("top_p {p:.2}"));
        }
    }
    if has_thinking {
        summary_parts.push("reasoning/thinking enabled".into());
    }
    if has_mtp {
        summary_parts.push(format!("MTP ({mtp_layers} layer) auto-enabled"));
    }
    if !mmproj_path.is_empty() {
        summary_parts.push("vision projector linked".into());
    }
    summary_parts.push(format!("parsed in {elapsed_ms}ms"));

    Ok(DetectedModelParams {
        architecture: arch,
        block_count,
        context_length,
        recommended_context,
        embedding_length,
        head_count,
        head_count_kv,
        key_length,
        value_length,
        has_sampling,
        temperature,
        top_p,
        top_k,
        min_p,
        repeat_penalty,
        rope_freq_base,
        rope_scale,
        has_thinking,
        reasoning_format,
        enable_jinja,
        has_mtp,
        mtp_layers,
        draft_spec_type,
        mmproj_path,
        summary: summary_parts.join(" · "),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn parses_synthetic_gguf_v3_header() {
        let dir = temp_gguf_path("synthetic-header");
        let mut f = File::create(&dir).unwrap();
        write_header(&mut f, 0, 3);
        write_kv_str(&mut f, "general.architecture", "qwen2");
        write_kv_u32(&mut f, "qwen2.block_count", 28);
        write_kv_u32(&mut f, "qwen2.context_length", 32768);
        drop(f);

        let parsed = extract_model_parameters(&dir).unwrap();
        let _ = std::fs::remove_file(&dir);

        assert_eq!(parsed.architecture, "qwen2");
        assert_eq!(parsed.block_count, 28);
        assert_eq!(parsed.context_length, 32768);
        assert_eq!(parsed.recommended_context, 32768);
    }

    #[test]
    fn validate_magic_accepts_gguf_and_rejects_other_files() {
        let valid = temp_gguf_path("magic-valid");
        File::create(&valid).unwrap().write_all(b"GGUF").unwrap();
        assert!(validate_gguf_magic(&valid).is_ok());

        let invalid = temp_gguf_path("magic-invalid");
        File::create(&invalid).unwrap().write_all(b"NOPE").unwrap();
        let err = validate_gguf_magic(&invalid).unwrap_err();
        assert!(err.contains("GGUF"), "unexpected error: {err}");

        let _ = std::fs::remove_file(&valid);
        let _ = std::fs::remove_file(&invalid);
    }

    #[test]
    fn unknown_array_type_is_rejected_without_panic() {
        let path = temp_gguf_path("unknown-array");
        let mut f = File::create(&path).unwrap();
        write_header(&mut f, 0, 3);

        write_kv_str(&mut f, "general.architecture", "qwen2");
        write_str(&mut f, "qwen2.array");
        f.write_all(&9u32.to_le_bytes()).unwrap();
        f.write_all(&99u32.to_le_bytes()).unwrap();
        f.write_all(&1u64.to_le_bytes()).unwrap();
        write_kv_u32(&mut f, "qwen2.block_count", 28);
        drop(f);

        let err = extract_model_parameters(&path).unwrap_err();
        let _ = std::fs::remove_file(&path);

        assert!(
            err.contains("unknown GGUF array element type 99"),
            "unexpected error: {err}"
        );
    }

    #[test]
    fn nested_array_is_skipped() {
        let path = temp_gguf_path("nested-array");
        let mut f = File::create(&path).unwrap();
        write_header(&mut f, 0, 2);

        write_kv_str(&mut f, "general.architecture", "qwen2");
        write_str(&mut f, "qwen2.nested");
        f.write_all(&9u32.to_le_bytes()).unwrap();
        f.write_all(&9u32.to_le_bytes()).unwrap();
        f.write_all(&1u64.to_le_bytes()).unwrap();
        f.write_all(&4u32.to_le_bytes()).unwrap();
        f.write_all(&2u64.to_le_bytes()).unwrap();
        f.write_all(&7u32.to_le_bytes()).unwrap();
        f.write_all(&9u32.to_le_bytes()).unwrap();
        drop(f);

        let parsed = extract_model_parameters(&path).unwrap();
        let _ = std::fs::remove_file(&path);

        assert_eq!(parsed.architecture, "qwen2");
    }

    #[test]
    fn oversized_string_length_errors_without_allocating() {
        let path = temp_gguf_path("oversized-string");
        let mut f = File::create(&path).unwrap();
        write_header(&mut f, 0, 1);

        f.write_all(&u64::MAX.to_le_bytes()).unwrap();
        drop(f);

        let err = extract_model_parameters(&path).unwrap_err();
        let _ = std::fs::remove_file(&path);

        assert!(err.contains("sanity"), "unexpected error: {err}");
    }

    fn temp_gguf_path(label: &str) -> std::path::PathBuf {
        static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let seq = COUNTER.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        std::env::temp_dir().join(format!(
            "llama_mgr_gguf_{label}_{}_{nanos}_{seq}.gguf",
            std::process::id()
        ))
    }

    fn write_header(f: &mut File, tensors: u64, kv_count: u64) {
        f.write_all(b"GGUF").unwrap();
        f.write_all(&3u32.to_le_bytes()).unwrap();
        f.write_all(&tensors.to_le_bytes()).unwrap();
        f.write_all(&kv_count.to_le_bytes()).unwrap();
    }

    fn write_str(f: &mut File, s: &str) {
        f.write_all(&(s.len() as u64).to_le_bytes()).unwrap();
        f.write_all(s.as_bytes()).unwrap();
    }

    fn write_kv_str(f: &mut File, key: &str, value: &str) {
        write_str(f, key);
        f.write_all(&8u32.to_le_bytes()).unwrap();
        write_str(f, value);
    }

    fn write_kv_u32(f: &mut File, key: &str, value: u32) {
        write_str(f, key);
        f.write_all(&4u32.to_le_bytes()).unwrap();
        f.write_all(&value.to_le_bytes()).unwrap();
    }
}
