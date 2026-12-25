use std::collections::HashMap;
use std::time::Duration;

use serde_json::Value;

use super::instance::connect_host;

#[derive(Clone, Debug, Default)]
pub struct RuntimeSnapshot {
    pub predicted_tps: Option<f32>,
    pub prompt_tps: Option<f32>,
    pub avg_tps: Option<f32>,
    pub avg_prompt_tps: Option<f32>,
    pub prompt_tokens_total: Option<f64>,
    pub predicted_tokens_total: Option<f64>,
    pub prompt_seconds_total: Option<f64>,
    pub predicted_seconds_total: Option<f64>,
    pub requests_processing: Option<u32>,
    pub requests_deferred: Option<u32>,
    pub busy_slots: Option<u32>,
    pub total_slots: Option<u32>,
    pub ctx_total: Option<u32>,
    pub ctx_used: Option<u32>,
    pub decoded_tokens: Option<u64>,
    pub vision: Option<bool>,
    pub error: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HealthState {
    Loading,
    Ready,
    Unreachable,
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout(Duration::from_millis(700))
        .build()
}

pub fn base_url(host: &str, port: u16) -> String {
    format!("http://{}:{port}", connect_host(host))
}

pub fn fetch_health(host: &str, port: u16) -> HealthState {
    let url = format!("{}/health", base_url(host, port));
    match agent().get(&url).call() {
        Ok(resp) => {
            let status = resp.status();
            if status == 200 {
                HealthState::Ready
            } else if status == 503 {
                HealthState::Loading
            } else {
                HealthState::Unreachable
            }
        }
        Err(ureq::Error::Status(503, _)) => HealthState::Loading,
        Err(ureq::Error::Status(_, _)) => HealthState::Unreachable,
        Err(_) => HealthState::Unreachable,
    }
}

pub fn sample(host: &str, port: u16) -> RuntimeSnapshot {
    let mut snapshot = RuntimeSnapshot::default();
    let agent = agent();

    match get_text(&agent, &format!("{}/metrics", base_url(host, port))) {
        Ok(text) => apply_metrics(&mut snapshot, &text),
        Err(e) => snapshot.error = Some(e),
    }

    match get_json(&agent, &format!("{}/slots", base_url(host, port))) {
        Ok(json) => apply_slots(&mut snapshot, &json),
        Err(e) => {
            if snapshot.error.is_none() {
                snapshot.error = Some(e);
            }
        }
    }

    match get_json(&agent, &format!("{}/props", base_url(host, port))) {
        Ok(json) => apply_props(&mut snapshot, &json),
        Err(e) => {
            if snapshot.error.is_none() {
                snapshot.error = Some(e);
            }
        }
    }

    snapshot
}

fn get_text(agent: &ureq::Agent, url: &str) -> Result<String, String> {
    match agent.get(url).call() {
        Ok(resp) => resp.into_string().map_err(|e| format!("{url}: {e}")),
        Err(ureq::Error::Status(code, _)) => Err(format!("{url}: HTTP {code}")),
        Err(e) => Err(format!("{url}: {e}")),
    }
}

fn get_json(agent: &ureq::Agent, url: &str) -> Result<Value, String> {
    match agent.get(url).call() {
        Ok(resp) => resp.into_json::<Value>().map_err(|e| format!("{url}: {e}")),
        Err(ureq::Error::Status(code, _)) => Err(format!("{url}: HTTP {code}")),
        Err(e) => Err(format!("{url}: {e}")),
    }
}

pub fn parse_prometheus(text: &str) -> HashMap<String, f64> {
    let mut out = HashMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((name, value)) = line.split_once(char::is_whitespace) else {
            continue;
        };
        let Some(name) = name.strip_prefix("llamacpp:") else {
            continue;
        };
        if let Ok(value) = value.trim().parse::<f64>() {
            out.insert(name.to_string(), value);
        }
    }
    out
}

fn apply_metrics(snapshot: &mut RuntimeSnapshot, text: &str) {
    let metrics = parse_prometheus(text);
    let get = |name: &str| metrics.get(name).copied();

    snapshot.predicted_tps = get("predicted_tokens_seconds").map(|v| v as f32);
    snapshot.prompt_tps = get("prompt_tokens_seconds").map(|v| v as f32);
    snapshot.prompt_tokens_total = get("prompt_tokens_total");
    snapshot.predicted_tokens_total = get("tokens_predicted_total");
    snapshot.prompt_seconds_total = get("prompt_seconds_total");
    snapshot.predicted_seconds_total = get("tokens_predicted_seconds_total");
    snapshot.requests_processing = get("requests_processing").map(|v| v.max(0.0) as u32);
    snapshot.requests_deferred = get("requests_deferred").map(|v| v.max(0.0) as u32);

    let predicted_total = get("tokens_predicted_total");
    let predicted_seconds = get("tokens_predicted_seconds_total");
    if let (Some(total), Some(seconds)) = (predicted_total, predicted_seconds)
        && seconds > 0.0
    {
        snapshot.avg_tps = Some((total / seconds) as f32);
    }
    let prompt_total = get("prompt_tokens_total");
    let prompt_seconds = get("prompt_seconds_total");
    if let (Some(total), Some(seconds)) = (prompt_total, prompt_seconds)
        && seconds > 0.0
    {
        snapshot.avg_prompt_tps = Some((total / seconds) as f32);
    }
}

fn apply_slots(snapshot: &mut RuntimeSnapshot, json: &Value) {
    let Some(slots) = json.as_array() else {
        return;
    };
    let mut busy = 0u32;
    let mut used = 0u32;
    let mut decoded_busy = 0u64;
    for slot in slots {
        let is_processing = slot
            .get("is_processing")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        if is_processing {
            busy += 1;
        }
        let prompt = slot
            .get("n_prompt_tokens")
            .and_then(Value::as_u64)
            .unwrap_or(0) as u32;
        let decoded = slot
            .get("next_token")
            .and_then(Value::as_array)
            .and_then(|items| items.first())
            .and_then(|item| item.get("n_decoded"))
            .and_then(Value::as_u64)
            .unwrap_or(0);
        if is_processing {
            decoded_busy = decoded_busy.saturating_add(decoded);
        }
        used = used.max(prompt.saturating_add(decoded as u32));
    }
    snapshot.busy_slots = Some(busy);
    snapshot.ctx_used = Some(used);
    snapshot.decoded_tokens = Some(decoded_busy);
}

pub fn live_decode_tps(prev: &RuntimeSnapshot, curr: &RuntimeSnapshot, elapsed_secs: f64) -> f32 {
    if let (Some(prev_tok), Some(curr_tok), Some(prev_sec), Some(curr_sec)) = (
        prev.predicted_tokens_total,
        curr.predicted_tokens_total,
        prev.predicted_seconds_total,
        curr.predicted_seconds_total,
    ) {
        let dt = curr_tok - prev_tok;
        let ds = curr_sec - prev_sec;
        if dt > 0.0 && ds > 0.0 {
            return (dt / ds) as f32;
        }
    }
    if let (Some(prev_dec), Some(curr_dec)) = (prev.decoded_tokens, curr.decoded_tokens)
        && curr_dec > prev_dec
        && elapsed_secs > 0.0
    {
        return ((curr_dec - prev_dec) as f64 / elapsed_secs) as f32;
    }
    curr.predicted_tps.filter(|v| *v > 0.0).unwrap_or(0.0)
}

fn apply_props(snapshot: &mut RuntimeSnapshot, json: &Value) {
    if let Some(total) = json.get("total_slots").and_then(Value::as_u64) {
        snapshot.total_slots = Some(total as u32);
    }
    if let Some(vision) = json
        .get("modalities")
        .and_then(|m| m.get("vision"))
        .and_then(Value::as_bool)
    {
        snapshot.vision = Some(vision);
    }
    let n_ctx = json
        .get("default_generation_settings")
        .and_then(|s| s.get("n_ctx"))
        .and_then(Value::as_u64)
        .map(|v| v as u32);
    if let Some(n_ctx) = n_ctx {
        snapshot.ctx_total = Some(n_ctx);
    }
}

/// Send a tiny OpenAI-compatible chat request so the user can verify that the
/// instance really answers, not just that its HTTP port is open.
pub fn test_request(host: &str, port: u16) -> Result<String, String> {
    let url = format!("{}/v1/chat/completions", base_url(host, port));
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(60))
        .build();
    let body = serde_json::json!({
        "model": "local",
        "messages": [{"role": "user", "content": "Reply with exactly: OK"}],
        "max_tokens": 8,
        "temperature": 0
    });
    let response = match agent.post(&url).send_json(body) {
        Ok(response) => response,
        Err(ureq::Error::Status(code, _)) => return Err(format!("{url}: HTTP {code}")),
        Err(error) => return Err(format!("{url}: {error}")),
    };
    let json: Value = response
        .into_json()
        .map_err(|error| format!("{url}: {error}"))?;
    let text = json
        .pointer("/choices/0/message/content")
        .and_then(Value::as_str)
        .unwrap_or("(empty response)")
        .trim()
        .to_string();
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn base_url_uses_shared_connect_host_normalization() {
        assert_eq!(base_url("0.0.0.0", 8080), "http://127.0.0.1:8080");
        assert_eq!(base_url(" 10.0.0.5 ", 8080), "http://10.0.0.5:8080");
    }

    #[test]
    fn context_total_is_the_per_slot_context() {
        let mut snapshot = RuntimeSnapshot::default();
        apply_props(
            &mut snapshot,
            &json!({
                "total_slots": 4,
                "default_generation_settings": {"n_ctx": 8192}
            }),
        );
        assert_eq!(snapshot.total_slots, Some(4));
        assert_eq!(snapshot.ctx_total, Some(8192));
    }

    #[test]
    fn context_used_reports_the_busiest_slot() {
        let mut snapshot = RuntimeSnapshot::default();
        apply_slots(
            &mut snapshot,
            &json!([
                {"is_processing": true, "n_prompt_tokens": 100, "next_token": [{"n_decoded": 10}]},
                {"is_processing": false, "n_prompt_tokens": 300, "next_token": [{"n_decoded": 20}]}
            ]),
        );
        assert_eq!(snapshot.busy_slots, Some(1));
        assert_eq!(snapshot.ctx_used, Some(320));
        assert_eq!(snapshot.decoded_tokens, Some(10));
    }

    #[test]
    fn live_decode_tps_prefers_counter_delta() {
        let prev = RuntimeSnapshot {
            predicted_tokens_total: Some(100.0),
            predicted_seconds_total: Some(2.0),
            predicted_tps: Some(0.0),
            ..Default::default()
        };
        let curr = RuntimeSnapshot {
            predicted_tokens_total: Some(220.0),
            predicted_seconds_total: Some(4.0),
            predicted_tps: Some(0.0),
            ..Default::default()
        };
        assert_eq!(live_decode_tps(&prev, &curr, 2.0), 60.0);
    }

    #[test]
    fn live_decode_tps_falls_back_to_slot_decoded_delta() {
        let prev = RuntimeSnapshot {
            decoded_tokens: Some(100),
            predicted_tps: Some(0.0),
            ..Default::default()
        };
        let curr = RuntimeSnapshot {
            decoded_tokens: Some(224),
            predicted_tps: Some(0.0),
            ..Default::default()
        };
        assert_eq!(live_decode_tps(&prev, &curr, 2.0), 62.0);
    }

    #[test]
    fn live_decode_tps_returns_zero_when_idle_or_reset() {
        let prev = RuntimeSnapshot {
            decoded_tokens: Some(200),
            predicted_tps: Some(0.0),
            ..Default::default()
        };
        let curr = RuntimeSnapshot {
            decoded_tokens: Some(10),
            predicted_tps: Some(0.0),
            ..Default::default()
        };
        assert_eq!(live_decode_tps(&prev, &curr, 2.0), 0.0);
    }
}
