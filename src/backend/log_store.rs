use std::collections::HashMap;
use std::ops::Range;
use std::time::SystemTime;

use chrono::{DateTime, Local, Timelike};

use super::log_parse::strip_ansi;

pub const APP_CAP: usize = 1000;
pub const SERVER_CAP: usize = 600;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogLevel {
    Debug,
    Info,
    Warn,
    Error,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstanceSnapshot {
    pub id: u64,
    pub name: String,
    pub port: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LogSource {
    App,
    Server(InstanceSnapshot),
}

impl LogSource {
    fn same_buffer(&self, other: &LogSource) -> bool {
        match (self, other) {
            (LogSource::App, LogSource::App) => true,
            (LogSource::Server(a), LogSource::Server(b)) => a.id == b.id,
            _ => false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct LogLine {
    pub seq: u64,
    pub received_at: SystemTime,
    pub time_label: String,
    pub source: LogSource,
    pub level: LogLevel,
    pub category: Option<String>,
    pub message: String,
    pub raw: String,
}

impl LogLine {
    pub fn is_app(&self) -> bool {
        matches!(self.source, LogSource::App)
    }

    pub fn instance_id(&self) -> Option<u64> {
        match &self.source {
            LogSource::App => None,
            LogSource::Server(snapshot) => Some(snapshot.id),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LogSegment {
    #[default]
    All,
    App,
    Server,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LevelFilter {
    #[default]
    All,
    WarningsAndErrors,
    ErrorsOnly,
}

impl LevelFilter {
    fn min_level(self) -> Option<LogLevel> {
        match self {
            LevelFilter::All => None,
            LevelFilter::WarningsAndErrors => Some(LogLevel::Warn),
            LevelFilter::ErrorsOnly => Some(LogLevel::Error),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct LogQuery<'a> {
    pub segment: LogSegment,
    pub level: LevelFilter,
    pub search: Option<&'a str>,
    pub instance_id: Option<u64>,
}

impl Default for LogQuery<'_> {
    fn default() -> Self {
        Self {
            segment: LogSegment::All,
            level: LevelFilter::All,
            search: None,
            instance_id: None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LogCounts {
    pub total: usize,
    pub app: usize,
    pub server: usize,
}

#[derive(Clone, Debug, Default)]
pub struct LogViewSnapshot {
    pub lines: Vec<LogLine>,
    pub counts: LogCounts,
    pub instances: Vec<InstanceSnapshot>,
    pub clear_enabled: bool,
    pub effective_instance_id: Option<u64>,
}

pub struct LogStore {
    lines: Vec<LogLine>,
    next_seq: u64,
    version: u64,
    instance_versions: HashMap<u64, u64>,
}

impl Default for LogStore {
    fn default() -> Self {
        Self::new()
    }
}

impl LogStore {
    pub fn new() -> Self {
        Self {
            lines: Vec::new(),
            next_seq: 0,
            version: 0,
            instance_versions: HashMap::new(),
        }
    }

    pub fn append(&mut self, source: LogSource, raw: impl Into<String>) {
        self.append_at(source, raw, SystemTime::now());
    }

    pub fn append_at(
        &mut self,
        source: LogSource,
        raw: impl Into<String>,
        received_at: SystemTime,
    ) {
        let raw = raw.into();
        let (level, category, message) = parse_line(&raw, matches!(source, LogSource::Server(_)));
        let line = LogLine {
            seq: self.next_seq,
            received_at,
            time_label: time_label(received_at),
            source: source.clone(),
            level,
            category,
            message,
            raw,
        };
        self.next_seq += 1;
        self.version += 1;

        let cap = match &source {
            LogSource::App => APP_CAP,
            LogSource::Server(snapshot) => {
                *self.instance_versions.entry(snapshot.id).or_insert(0) += 1;
                SERVER_CAP
            }
        };

        self.lines.push(line);
        if self.buffer_len(&source) > cap
            && let Some(pos) = self
                .lines
                .iter()
                .position(|l| l.source.same_buffer(&source))
        {
            self.lines.remove(pos);
        }
    }

    fn buffer_len(&self, source: &LogSource) -> usize {
        self.lines
            .iter()
            .filter(|l| l.source.same_buffer(source))
            .count()
    }

    pub fn query(&self, query: &LogQuery) -> Vec<LogLine> {
        let needle = query
            .search
            .map(|text| text.trim().to_lowercase())
            .filter(|text| !text.is_empty());
        let min_level = query.level.min_level();
        let mut out: Vec<LogLine> = self
            .lines
            .iter()
            .filter(|line| {
                let segment_ok = match query.segment {
                    LogSegment::All => true,
                    LogSegment::App => line.is_app(),
                    LogSegment::Server => !line.is_app(),
                };
                let instance_ok = match (query.segment, query.instance_id) {
                    (LogSegment::App, _) | (_, None) => true,
                    (LogSegment::All, Some(id)) => line.is_app() || line.instance_id() == Some(id),
                    (LogSegment::Server, Some(id)) => line.instance_id() == Some(id),
                };
                let level_ok = min_level.is_none_or(|min| line.level >= min);
                let search_ok = needle.as_ref().is_none_or(|text| {
                    line.category
                        .as_deref()
                        .is_some_and(|category| category.to_lowercase().contains(text))
                        || line.message.to_lowercase().contains(text)
                });
                segment_ok && instance_ok && level_ok && search_ok
            })
            .cloned()
            .collect();
        out.sort_by(|a, b| a.received_at.cmp(&b.received_at).then(a.seq.cmp(&b.seq)));
        out
    }

    pub fn view_snapshot(&self, query: &LogQuery) -> LogViewSnapshot {
        let counts = self.counts();
        let instances = self.retained_instances();
        let has_selected = query
            .instance_id
            .is_some_and(|id| instances.iter().any(|snap| snap.id == id));
        let effective_instance_id = if has_selected {
            query.instance_id
        } else {
            None
        };
        let effective_query = LogQuery {
            instance_id: effective_instance_id,
            ..*query
        };
        let lines = self.query(&effective_query);
        let clear_enabled = match (query.segment, effective_instance_id) {
            (LogSegment::App, _) => counts.app > 0,
            (LogSegment::Server, None) => counts.server > 0,
            (LogSegment::Server, Some(_)) => true,
            (LogSegment::All, None) => counts.total > 0,
            (LogSegment::All, Some(_)) => true,
        };
        LogViewSnapshot {
            lines,
            counts,
            instances,
            clear_enabled,
            effective_instance_id,
        }
    }

    pub fn retained_instances(&self) -> Vec<InstanceSnapshot> {
        let mut latest: HashMap<u64, (SystemTime, u64, InstanceSnapshot)> = HashMap::new();
        for line in &self.lines {
            if let LogSource::Server(snapshot) = &line.source {
                latest
                    .entry(snapshot.id)
                    .and_modify(|entry| {
                        if (line.received_at, line.seq) >= (entry.0, entry.1) {
                            *entry = (line.received_at, line.seq, snapshot.clone());
                        }
                    })
                    .or_insert_with(|| (line.received_at, line.seq, snapshot.clone()));
            }
        }
        let mut ordered: Vec<(SystemTime, u64, InstanceSnapshot)> = latest.into_values().collect();
        ordered.sort_by(|a, b| {
            a.2.port
                .cmp(&b.2.port)
                .then_with(|| b.0.cmp(&a.0))
                .then_with(|| b.1.cmp(&a.1))
        });
        ordered.into_iter().map(|(_, _, snap)| snap).collect()
    }

    pub fn export_text(&self, query: &LogQuery) -> String {
        self.query(query)
            .iter()
            .map(|line| line.raw.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn counts(&self) -> LogCounts {
        let app = self.lines.iter().filter(|line| line.is_app()).count();
        LogCounts {
            total: self.lines.len(),
            app,
            server: self.lines.len() - app,
        }
    }

    pub fn len(&self) -> usize {
        self.lines.len()
    }

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    pub fn raw_lines(&self, instance_id: u64) -> Vec<String> {
        self.lines
            .iter()
            .filter(|line| line.instance_id() == Some(instance_id))
            .map(|line| line.raw.clone())
            .collect()
    }

    pub fn clear(&mut self, scope: LogSegment) {
        match scope {
            LogSegment::All => self.lines.clear(),
            LogSegment::App => self.lines.retain(|line| !line.is_app()),
            LogSegment::Server => self.lines.retain(|line| line.is_app()),
        }
        self.version += 1;
        if scope != LogSegment::App {
            for version in self.instance_versions.values_mut() {
                *version += 1;
            }
        }
    }

    pub fn clear_instance(&mut self, instance_id: u64) {
        self.lines
            .retain(|line| line.instance_id() != Some(instance_id));
        self.version += 1;
        *self.instance_versions.entry(instance_id).or_insert(0) += 1;
    }

    pub fn clear_scoped(&mut self, scope: LogSegment, instance_id: Option<u64>) {
        match (scope, instance_id) {
            (LogSegment::App, _) => self.clear(LogSegment::App),
            (LogSegment::Server, None) => self.clear(LogSegment::Server),
            (LogSegment::Server, Some(id)) => self.clear_instance(id),
            (LogSegment::All, None) => self.clear(LogSegment::All),
            (LogSegment::All, Some(id)) => {
                self.lines
                    .retain(|line| !line.is_app() && line.instance_id() != Some(id));
                self.version += 1;
                *self.instance_versions.entry(id).or_insert(0) += 1;
            }
        }
    }

    pub fn version(&self) -> u64 {
        self.version
    }

    pub fn instance_version(&self, instance_id: u64) -> u64 {
        self.instance_versions
            .get(&instance_id)
            .copied()
            .unwrap_or(0)
    }
}

pub fn source_label(line: &LogLine) -> String {
    match &line.source {
        LogSource::App => "App".to_string(),
        LogSource::Server(snapshot) => short_source_name(&snapshot.name, snapshot.port),
    }
}

pub fn instance_option_labels(
    instances: &[InstanceSnapshot],
    running_ids: &[u64],
) -> Vec<(Option<u64>, String)> {
    let base_for = |snap: &InstanceSnapshot| {
        let name = short_source_name(&snap.name, snap.port);
        if snap.name.trim().is_empty() {
            name
        } else {
            format!(":{} {name}", snap.port)
        }
    };
    let mut base_counts: HashMap<String, usize> = HashMap::new();
    for snap in instances {
        *base_counts.entry(base_for(snap)).or_insert(0) += 1;
    }
    let mut out = Vec::with_capacity(instances.len() + 1);
    out.push((None, "All instances".to_string()));
    for snap in instances {
        let base = base_for(snap);
        let mut label = if base_counts.get(&base).copied().unwrap_or(0) > 1 {
            format!("{base} #{}", snap.id)
        } else {
            base
        };
        if !running_ids.contains(&snap.id) {
            label.push_str(" (stopped)");
        }
        out.push((Some(snap.id), label));
    }
    out
}

fn short_source_name(name: &str, port: u16) -> String {
    let name = name.trim();
    if name.is_empty() {
        return format!(":{port}");
    }
    name.split('-').take(3).collect::<Vec<_>>().join("-")
}

pub fn find_ranges(haystack: &str, needle: &str) -> Vec<Range<usize>> {
    if needle.is_empty() || needle.len() > haystack.len() {
        return Vec::new();
    }
    let hay = haystack.as_bytes();
    let need = needle.as_bytes();
    let mut ranges = Vec::new();
    let mut start = 0;
    while start + need.len() <= hay.len() {
        if haystack.is_char_boundary(start)
            && haystack.is_char_boundary(start + need.len())
            && hay[start..start + need.len()].eq_ignore_ascii_case(need)
        {
            ranges.push(start..start + need.len());
            start += need.len();
        } else {
            start += 1;
        }
    }
    ranges
}

fn parse_line(raw: &str, is_server: bool) -> (LogLevel, Option<String>, String) {
    let text = strip_ansi(raw);
    if is_server && let Some((level, tag, message)) = parse_server_line(&text) {
        return (level, Some(tag), message);
    }
    let tags = leading_tags(&text);
    let mut level = LogLevel::Info;
    let mut category = None;
    let mut consumed = 0;
    if let Some((first, first_end)) = tags.first() {
        match level_of(first) {
            Some(parsed) => {
                level = parsed;
                consumed = *first_end;
                if let Some((second, second_end)) = tags.get(1) {
                    category = Some(second.clone());
                    consumed = *second_end;
                }
            }
            None => {
                category = Some(first.clone());
                consumed = *first_end;
            }
        }
    }
    let message = text[consumed..].trim_start().to_string();
    (level, category, message)
}

fn parse_server_line(text: &str) -> Option<(LogLevel, String, String)> {
    let (uptime, rest) = text.trim_start().split_once(' ')?;
    if !valid_uptime(uptime) {
        return None;
    }
    let (letter, rest) = rest.trim_start().split_once(' ')?;
    let level = match letter {
        "W" => LogLevel::Warn,
        "E" => LogLevel::Error,
        "I" | "D" | "V" => LogLevel::Info,
        _ => return None,
    };
    let rest = rest.trim_start();
    let (tag, message) = match rest.split_once(' ') {
        Some((tag, message)) => (tag, message.trim_start()),
        None => (rest, ""),
    };
    Some((
        level,
        tag.trim_end_matches(':').to_string(),
        message.to_string(),
    ))
}

fn valid_uptime(text: &str) -> bool {
    let parts: Vec<&str> = text.split('.').collect();
    parts.len() == 4
        && !parts[0].is_empty()
        && parts[0].chars().all(|ch| ch.is_ascii_digit())
        && parts[1].len() == 2
        && parts[2].len() == 3
        && parts[3].len() == 3
        && parts[1..]
            .iter()
            .all(|part| part.chars().all(|ch| ch.is_ascii_digit()))
}

fn leading_tags(text: &str) -> Vec<(String, usize)> {
    let mut tags = Vec::new();
    let mut index = skip_whitespace(text, 0);
    while text[index..].starts_with('[') {
        let Some(close) = text[index + 1..].find(']') else {
            break;
        };
        let end = index + 1 + close;
        let content = text[index + 1..end].trim().to_string();
        if content.is_empty() {
            break;
        }
        tags.push((content, end + 1));
        index = skip_whitespace(text, end + 1);
    }
    tags
}

fn skip_whitespace(text: &str, mut index: usize) -> usize {
    while index < text.len() && text[index..].starts_with(char::is_whitespace) {
        index += text[index..].chars().next().map_or(1, char::len_utf8);
    }
    index
}

fn level_of(tag: &str) -> Option<LogLevel> {
    match tag.to_ascii_lowercase().as_str() {
        "error" => Some(LogLevel::Error),
        "warn" | "warning" => Some(LogLevel::Warn),
        "info" => Some(LogLevel::Info),
        "debug" => Some(LogLevel::Debug),
        _ => None,
    }
}

fn time_label(received_at: SystemTime) -> String {
    let local: DateTime<Local> = received_at.into();
    format_hms(local.hour() * 3600 + local.minute() * 60 + local.second())
}

fn format_hms(total_secs: u32) -> String {
    format!(
        "{:02}:{:02}:{:02}",
        (total_secs / 3600) % 24,
        (total_secs / 60) % 60,
        total_secs % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(secs: u64) -> SystemTime {
        std::time::UNIX_EPOCH + std::time::Duration::from_secs(secs)
    }

    fn app() -> LogSource {
        LogSource::App
    }

    fn server(id: u64, name: &str, port: u16) -> LogSource {
        LogSource::Server(InstanceSnapshot {
            id,
            name: name.to_string(),
            port,
        })
    }

    fn raws(lines: &[LogLine]) -> Vec<&str> {
        lines.iter().map(|line| line.raw.as_str()).collect()
    }

    #[test]
    fn parses_level_first_tag() {
        let mut store = LogStore::new();
        store.append(app(), "[error] boom");
        let lines = store.query(&LogQuery::default());
        assert_eq!(lines[0].level, LogLevel::Error);
        assert_eq!(lines[0].category, None);
        assert_eq!(lines[0].message, "boom");
        assert_eq!(lines[0].raw, "[error] boom");
    }

    #[test]
    fn parses_level_tag_with_second_category_tag() {
        let mut store = LogStore::new();
        store.append(app(), "[warn] [config] careful");
        let lines = store.query(&LogQuery::default());
        assert_eq!(lines[0].level, LogLevel::Warn);
        assert_eq!(lines[0].category.as_deref(), Some("config"));
        assert_eq!(lines[0].message, "careful");
    }

    #[test]
    fn parses_category_first_tag_as_info() {
        let mut store = LogStore::new();
        store.append(app(), "[config] Saved model.gguf");
        store.append(app(), "[llama-manager] llama-server pid 42");
        let lines = store.query(&LogQuery::default());
        assert_eq!(lines[0].level, LogLevel::Info);
        assert_eq!(lines[0].category.as_deref(), Some("config"));
        assert_eq!(lines[0].message, "Saved model.gguf");
        assert_eq!(lines[1].category.as_deref(), Some("llama-manager"));
        assert_eq!(lines[1].message, "llama-server pid 42");
    }

    #[test]
    fn parses_no_tag_as_info_without_category() {
        let mut store = LogStore::new();
        store.append(
            server(1, "ModelA", 8080),
            "load_tensors: Vulkan0 model buffer size = 1.00 MiB",
        );
        let lines = store.query(&LogQuery::default());
        assert_eq!(lines[0].level, LogLevel::Info);
        assert_eq!(lines[0].category, None);
        assert_eq!(
            lines[0].message,
            "load_tensors: Vulkan0 model buffer size = 1.00 MiB"
        );
    }

    #[test]
    fn parses_debug_below_info_and_warning_alias() {
        let mut store = LogStore::new();
        store.append(app(), "[debug] trace details");
        store.append(app(), "[WARNING] hot");
        store.append(app(), "[info] note");
        let lines = store.query(&LogQuery::default());
        assert_eq!(lines[0].level, LogLevel::Debug);
        assert_eq!(lines[1].level, LogLevel::Warn);
        assert_eq!(lines[2].level, LogLevel::Info);
        assert!(LogLevel::Debug < LogLevel::Info);
    }

    #[test]
    fn parses_server_uptime_level_prefix() {
        let mut store = LogStore::new();
        store.append(
            server(1, "ModelA", 8080),
            "0.00.083.504 W srv  server_setup: security: no API key is set",
        );
        store.append(
            server(1, "ModelA", 8080),
            "0.00.082.838 I srv  llama_server: initializing ...",
        );
        store.append(server(1, "ModelA", 8080), "0.00.090.000 E srv  fatal thing");
        store.append(
            server(1, "ModelA", 8080),
            "0.00.091.000 D cmn  debug detail",
        );
        store.append(
            server(1, "ModelA", 8080),
            "0.00.092.000 V cmn  verbose detail",
        );
        store.append(
            server(1, "ModelA", 8080),
            "0.00.099.870 W load: special_eos_id is not in special_eog_ids",
        );
        let lines = store.query(&LogQuery::default());
        assert_eq!(lines[0].level, LogLevel::Warn);
        assert_eq!(lines[0].category.as_deref(), Some("srv"));
        assert_eq!(
            lines[0].message,
            "server_setup: security: no API key is set"
        );
        assert_eq!(
            lines[0].raw,
            "0.00.083.504 W srv  server_setup: security: no API key is set"
        );
        assert_eq!(lines[1].level, LogLevel::Info);
        assert_eq!(lines[1].category.as_deref(), Some("srv"));
        assert_eq!(lines[1].message, "llama_server: initializing ...");
        assert_eq!(lines[2].level, LogLevel::Error);
        assert_eq!(lines[3].level, LogLevel::Info);
        assert_eq!(lines[4].level, LogLevel::Info);
        assert_eq!(lines[5].level, LogLevel::Warn);
        assert_eq!(lines[5].category.as_deref(), Some("load"));
        assert_eq!(lines[5].message, "special_eos_id is not in special_eog_ids");
    }

    #[test]
    fn server_lines_without_prefix_stay_info() {
        let mut store = LogStore::new();
        store.append(
            server(1, "ModelA", 8080),
            "load_tensors: offloaded 43/43 layers to GPU",
        );
        store.append(
            server(1, "ModelA", 8080),
            "0.00.083.504 X srv  unknown letter",
        );
        store.append(server(1, "ModelA", 8080), "12.34 wrong shape entirely");
        let lines = store.query(&LogQuery::default());
        assert!(lines.iter().all(|line| line.level == LogLevel::Info));
        assert!(lines.iter().all(|line| line.category.is_none()));
        assert_eq!(lines[1].message, "0.00.083.504 X srv  unknown letter");
    }

    #[test]
    fn source_label_always_shows_short_model_name() {
        let mut store = LogStore::new();
        store.append_at(server(1, "gemma-4-E4B-it-qat-UD", 8080), "one", at(1));
        store.append_at(server(2, "Hy-MT3-1.8B", 8080), "two", at(2));
        store.append_at(app(), "app line", at(3));
        store.append_at(server(3, "", 8081), "empty name", at(4));
        let lines = store.query(&LogQuery::default());
        assert_eq!(source_label(&lines[0]), "gemma-4-E4B");
        assert_eq!(source_label(&lines[1]), "Hy-MT3-1.8B");
        assert_eq!(source_label(&lines[2]), "App");
        assert_eq!(source_label(&lines[3]), ":8081");
    }

    #[test]
    fn never_guesses_level_from_wording() {
        let mut store = LogStore::new();
        store.append(app(), "something failed badly, this is an error");
        let lines = store.query(&LogQuery::default());
        assert_eq!(lines[0].level, LogLevel::Info);
    }

    #[test]
    fn merges_sources_by_receive_time_then_append_order() {
        let mut store = LogStore::new();
        store.append_at(app(), "app later", at(30));
        store.append_at(server(1, "A", 8080), "server one", at(10));
        store.append_at(server(2, "B", 8081), "server two", at(20));
        store.append_at(app(), "app same second", at(10));
        let lines = store.query(&LogQuery::default());
        assert_eq!(
            raws(&lines),
            ["server one", "app same second", "server two", "app later"]
        );
    }

    #[test]
    fn caps_evict_oldest_of_that_buffer_only() {
        let mut store = LogStore::new();
        store.append_at(server(1, "A", 8080), "keep me", at(1));
        for index in 0..APP_CAP {
            store.append_at(app(), format!("app {index}"), at(2 + index as u64));
        }
        store.append_at(app(), "app overflow", at(5000));
        let app_lines = store.query(&LogQuery {
            segment: LogSegment::App,
            ..LogQuery::default()
        });
        assert_eq!(app_lines.len(), APP_CAP);
        assert_eq!(app_lines[0].raw, "app 1");
        assert_eq!(app_lines.last().unwrap().raw, "app overflow");
        let server_lines = store.query(&LogQuery {
            segment: LogSegment::Server,
            ..LogQuery::default()
        });
        assert_eq!(raws(&server_lines), ["keep me"]);
    }

    #[test]
    fn server_cap_is_per_instance() {
        let mut store = LogStore::new();
        for index in 0..SERVER_CAP + 1 {
            store.append_at(
                server(1, "A", 8080),
                format!("one {index}"),
                at(index as u64),
            );
        }
        store.append_at(server(2, "B", 8081), "two here", at(9000));
        assert_eq!(store.raw_lines(1).len(), SERVER_CAP);
        assert_eq!(store.raw_lines(1)[0], "one 1");
        assert_eq!(store.raw_lines(2), ["two here"]);
    }

    #[test]
    fn search_matches_category_and_message_case_insensitively_and_literally() {
        let mut store = LogStore::new();
        store.append(app(), "[config] Loaded model.gguf");
        store.append(app(), "[runtime] Stopped ModelA");
        store.append(app(), "ratio a.*b literal");
        let by_category = store.query(&LogQuery {
            search: Some("CONFIG"),
            ..LogQuery::default()
        });
        assert_eq!(raws(&by_category), ["[config] Loaded model.gguf"]);
        let by_message = store.query(&LogQuery {
            search: Some("loaded"),
            ..LogQuery::default()
        });
        assert_eq!(raws(&by_message), ["[config] Loaded model.gguf"]);
        let literal = store.query(&LogQuery {
            search: Some("a.*b"),
            ..LogQuery::default()
        });
        assert_eq!(raws(&literal), ["ratio a.*b literal"]);
        let restored = store.query(&LogQuery {
            search: Some("  "),
            ..LogQuery::default()
        });
        assert_eq!(restored.len(), 3);
    }

    #[test]
    fn level_floors_apply_to_parsed_level_only() {
        let mut store = LogStore::new();
        store.append(app(), "[debug] trace");
        store.append(app(), "[info] note");
        store.append(server(1, "A", 8080), "server output mentions error");
        store.append(app(), "[warn] careful");
        store.append(app(), "[error] broken");
        let all = store.query(&LogQuery::default());
        assert_eq!(all.len(), 5);
        let warnings = store.query(&LogQuery {
            level: LevelFilter::WarningsAndErrors,
            ..LogQuery::default()
        });
        assert_eq!(raws(&warnings), ["[warn] careful", "[error] broken"]);
        let errors = store.query(&LogQuery {
            level: LevelFilter::ErrorsOnly,
            ..LogQuery::default()
        });
        assert_eq!(raws(&errors), ["[error] broken"]);
    }

    #[test]
    fn segment_level_and_search_combine_conjunctively() {
        let mut store = LogStore::new();
        store.append(app(), "[error] config broke");
        store.append(server(1, "A", 8080), "[error] config broke too");
        store.append(server(1, "A", 8080), "[error] other failure");
        let lines = store.query(&LogQuery {
            segment: LogSegment::Server,
            level: LevelFilter::ErrorsOnly,
            search: Some("config"),
            ..LogQuery::default()
        });
        assert_eq!(raws(&lines), ["[error] config broke too"]);
    }

    #[test]
    fn counts_show_retained_totals_ignoring_filters() {
        let mut store = LogStore::new();
        store.append(app(), "[error] one");
        store.append(server(1, "A", 8080), "two");
        store.append(server(2, "B", 8081), "three");
        assert_eq!(
            store.counts(),
            LogCounts {
                total: 3,
                app: 1,
                server: 2,
            }
        );
        let filtered = store.query(&LogQuery {
            level: LevelFilter::ErrorsOnly,
            ..LogQuery::default()
        });
        assert_eq!(filtered.len(), 1);
        assert_eq!(store.counts().total, 3);
    }

    #[test]
    fn clear_scopes_retain_the_other_buffers() {
        let mut store = LogStore::new();
        store.append(app(), "app one");
        store.append(server(1, "A", 8080), "server one");
        store.append(server(2, "B", 8081), "server two");

        store.clear(LogSegment::App);
        assert_eq!(
            store.counts(),
            LogCounts {
                total: 2,
                app: 0,
                server: 2,
            }
        );

        store.append(app(), "app two");
        let version_before = store.instance_version(1);
        store.clear(LogSegment::Server);
        assert_eq!(
            store.counts(),
            LogCounts {
                total: 1,
                app: 1,
                server: 0,
            }
        );
        assert!(store.instance_version(1) > version_before);
        assert!(store.raw_lines(1).is_empty());

        store.clear(LogSegment::All);
        assert!(store.is_empty());
    }

    #[test]
    fn clear_instance_removes_only_that_instance() {
        let mut store = LogStore::new();
        store.append(app(), "app one");
        store.append(server(1, "A", 8080), "one");
        store.append(server(2, "B", 8081), "two");
        store.clear_instance(1);
        assert_eq!(raws(&store.query(&LogQuery::default())), ["app one", "two"]);
        assert_eq!(store.raw_lines(2), ["two"]);
    }

    #[test]
    fn export_text_is_exactly_the_filtered_raw_lines() {
        let mut store = LogStore::new();
        store.append(app(), "[error] one");
        store.append(app(), "[info] two");
        store.append(server(1, "A", 8080), "three");
        let text = store.export_text(&LogQuery {
            level: LevelFilter::ErrorsOnly,
            ..LogQuery::default()
        });
        assert_eq!(text, "[error] one");
        let all = store.export_text(&LogQuery::default());
        assert_eq!(all, "[error] one\n[info] two\nthree");
    }

    #[test]
    fn vram_parsing_from_store_matches_direct_raw_input() {
        let raw_lines: Vec<String> = [
            "0.00.001.000 I mdl  load_tensors:      Vulkan0 model buffer size = 1024.00 MiB",
            "0.00.002.000 I kv   llama_kv_cache:    Vulkan0 KV buffer size = 512.00 MiB",
            "0.00.003.000 I ctx  llama_context:     Vulkan0 compute buffer size = 256.00 MiB",
            "0.00.004.000 I ctx  llama_context:     Vulkan0  output buffer size = 64.00 MiB",
            "0.00.005.000 I mdl  load_tensors: offloaded 20/33 layers to GPU",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect();
        let mut store = LogStore::new();
        for (index, line) in raw_lines.iter().enumerate() {
            store.append_at(server(7, "A", 8080), line.clone(), at(index as u64));
        }
        store.append_at(app(), "unrelated app line", at(99));
        let from_store = super::super::log_parse::parse_logs(&store.raw_lines(7));
        let direct = super::super::log_parse::parse_logs(&raw_lines);
        assert_eq!(from_store.weights_gpu, direct.weights_gpu);
        assert_eq!(from_store.kv_gpu, direct.kv_gpu);
        assert_eq!(from_store.buffers_gpu, direct.buffers_gpu);
        assert_eq!(from_store.offloaded_layers, direct.offloaded_layers);
        assert_eq!(from_store.total_layers, direct.total_layers);
        assert!(from_store.has_measured());
    }

    #[test]
    fn find_ranges_locates_case_insensitive_matches() {
        assert_eq!(
            find_ranges("Hello hello HELLO", "hello"),
            [0..5, 6..11, 12..17]
        );
        assert!(find_ranges("hello", "").is_empty());
        assert!(find_ranges("hello", "bye").is_empty());
    }

    #[test]
    fn formats_time_of_day() {
        assert_eq!(format_hms(0), "00:00:00");
        assert_eq!(format_hms(3661), "01:01:01");
        assert_eq!(format_hms(86399), "23:59:59");
    }

    #[test]
    fn view_snapshot_filters_by_instance_and_keeps_app_lines_on_all() {
        let mut store = LogStore::new();
        store.append_at(app(), "[config] app line", at(1));
        store.append_at(server(1, "Qwen-7B-Q4", 8080), "qwen line", at(2));
        store.append_at(server(2, "Llama-8B-Q4", 8081), "llama line", at(3));

        let all = store.view_snapshot(&LogQuery {
            segment: LogSegment::All,
            instance_id: Some(1),
            ..LogQuery::default()
        });
        assert_eq!(
            all.counts,
            LogCounts {
                total: 3,
                app: 1,
                server: 2
            }
        );
        assert_eq!(
            all.instances.iter().map(|i| i.id).collect::<Vec<_>>(),
            vec![1, 2]
        );
        assert_eq!(
            all.lines.iter().map(|l| l.raw.as_str()).collect::<Vec<_>>(),
            vec!["[config] app line", "qwen line"]
        );
        assert!(all.clear_enabled);

        let srv = store.view_snapshot(&LogQuery {
            segment: LogSegment::Server,
            instance_id: Some(2),
            ..LogQuery::default()
        });
        assert_eq!(
            srv.lines.iter().map(|l| l.raw.as_str()).collect::<Vec<_>>(),
            vec!["llama line"]
        );
        assert!(srv.clear_enabled);

        let missing = store.view_snapshot(&LogQuery {
            segment: LogSegment::Server,
            instance_id: Some(99),
            ..LogQuery::default()
        });
        assert_eq!(missing.effective_instance_id, None);
        assert_eq!(
            missing
                .lines
                .iter()
                .map(|l| l.raw.as_str())
                .collect::<Vec<_>>(),
            vec!["qwen line", "llama line"]
        );
        assert!(missing.clear_enabled);
    }

    #[test]
    fn retained_instances_order_by_port_then_newest_first() {
        let mut store = LogStore::new();
        store.append_at(server(1, "A", 8082), "a1", at(10));
        store.append_at(server(2, "B", 8080), "b1", at(10));
        store.append_at(server(3, "C", 8081), "c1", at(20));
        store.append_at(server(4, "D", 8080), "d1", at(10));
        let ids: Vec<u64> = store
            .retained_instances()
            .into_iter()
            .map(|i| i.id)
            .collect();
        assert_eq!(ids, vec![4, 2, 3, 1]);
    }

    #[test]
    fn clear_scoped_removes_only_matching_segment_and_instance() {
        let mut store = LogStore::new();
        store.append_at(app(), "app one", at(1));
        store.append_at(server(1, "A", 8080), "srv one", at(2));
        store.append_at(server(2, "B", 8081), "srv two", at(3));

        store.clear_scoped(LogSegment::Server, Some(1));
        assert_eq!(
            store.counts(),
            LogCounts {
                total: 2,
                app: 1,
                server: 1
            }
        );
        assert!(store.raw_lines(1).is_empty());
        assert_eq!(store.raw_lines(2), vec!["srv two"]);

        store.append_at(server(3, "C", 8082), "srv three", at(4));
        store.clear_scoped(LogSegment::All, Some(2));
        assert_eq!(
            store.counts(),
            LogCounts {
                total: 1,
                app: 0,
                server: 1
            }
        );
        assert_eq!(store.raw_lines(3), vec!["srv three"]);
    }

    #[test]
    fn instance_option_labels_mark_stopped_and_disambiguate_duplicates() {
        let instances = vec![
            InstanceSnapshot {
                id: 3,
                name: "Qwen-7B-Q4.gguf".into(),
                port: 8080,
            },
            InstanceSnapshot {
                id: 2,
                name: "Llama-8B-Q4.gguf".into(),
                port: 8081,
            },
            InstanceSnapshot {
                id: 1,
                name: "Qwen-7B-Q4.gguf".into(),
                port: 8080,
            },
        ];
        let labels = instance_option_labels(&instances, &[3]);
        assert_eq!(
            labels,
            vec![
                (None, "All instances".to_string()),
                (Some(3), ":8080 Qwen-7B-Q4.gguf #3".to_string()),
                (Some(2), ":8081 Llama-8B-Q4.gguf (stopped)".to_string()),
                (Some(1), ":8080 Qwen-7B-Q4.gguf #1 (stopped)".to_string()),
            ]
        );
    }
}
