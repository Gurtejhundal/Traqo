//! Exact port of pure Traqo `backend/roadmap_parser.py` (commit `1210c37b`).
use regex::Regex;
use serde_json::{json, Map, Value};
use std::sync::OnceLock;

fn bullet_prefix_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(
            r"^\s*(?:[-*+]\s+|\d+[\.)]\s+|\[[ xXvV\u2713\u2714]\]\s+|[\u2610\u2611\u2612\u2022\u25e6\u2023\u2043\u2219\u2192]\s*)",
        )
        .unwrap()
    })
}
fn checked_task_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"^\s*(?:\[[xXvV\u2713\u2714]\]|[\u2611\u2612])(?:\s+|$)").unwrap())
}
fn fence_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"^\s*(?:`{3,}|~{3,})").unwrap())
}
fn clean_fence_line_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"^`{3,}.*$").unwrap())
}
fn clean_table_rule_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"^\|?[-:\s|]{3,}\|?$").unwrap())
}
fn heading_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(
            r"(?i)^\s*(?:#{1,6}\s*)?(?:(?:phase|month|week|day|module|unit|section|part|step|sprint|milestone|quarter|q)\s*[\divx]*|learning path|foundation|foundations|advanced|capstone|project|projects|assessment|review|final full mock|core strategy|version\s*[\d.]+\s*upgrades|target profile by month\s*\d+|non-negotiable operating rules|weekly time budget|milestone gates|roadmap overview|final checklist|final priority list|final coding revision set|mock mcqs|coding question\s*\d*)\b[\s:.-]*(.*)$",
        )
        .unwrap()
    })
}
fn numbered_heading_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"^\d{1,2}\.\s+[A-Z][A-Za-z0-9 ,'+/&().:-]{3,}$").unwrap())
}
fn md_heading_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"^\s*#{1,6}\s+\S+").unwrap())
}
fn md_heading_strip_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"^\s*#{1,6}\s*").unwrap())
}
fn granularity_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(
            r"(?i)\b(month|week|day|hour|phase|module|unit|section|part|step|sprint|milestone|quarter|q)\b",
        )
        .unwrap()
    })
}
fn day_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(?i)^(day\s*\d+\b.*)$").unwrap())
}
fn time_range_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(
            r"(?i)^\d{1,2}(?::\d{2})?\s*(?:am|pm)?\s*[-\u2013\u2014]\s*\d{1,2}(?::\d{2})?\s*(?:am|pm)?(?:\b.*)?$",
        )
        .unwrap()
    })
}
fn note_section_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(
            r"(?i)^(?:.+\s+revision notes?|.+\s+mcq points?|coding practice(?:\s+for .+)?|practice(?:\s+.+)?|requirements|queries|cover these topics(?: properly)?|advantages|disadvantages|types|examples|commands|uses|steps|features|important points|mock mcqs|what not to do|the exact codetantra method|final checklist for 30/30|final priority list)$",
        )
        .unwrap()
    })
}
fn qa_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"^(.+\?)\s+(.+)$").unwrap())
}
fn percent_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"^\d+\s*%").unwrap())
}
fn sql_stmt_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(
            r"(?i)^(select|insert|update|delete|create|alter|drop|truncate|grant|revoke|commit|rollback|savepoint|explain)\b",
        )
        .unwrap()
    })
}
fn acronym_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"^[A-Z0-9]{2,8}$").unwrap())
}
fn page_footer_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(?i)^Page\s+\d+\s+of\s+\d+$").unwrap())
}
fn ws_run_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"\s+").unwrap())
}

const DOCUMENT_ELEMENT_TYPES: &[&str] =
    &["heading", "paragraph", "list", "callout", "code", "table"];

pub fn normalize_text(text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    text.replace("\r\n", "\n")
        .replace('\r', "\n")
        .replace('\u{00a0}', " ")
        .replace('\u{feff}', "")
        .trim()
        .to_string()
}

fn clean_line(line: &str) -> String {
    let mut s = line.trim().to_string();
    s = clean_fence_line_re().replace(&s, "").trim().to_string();
    s = clean_table_rule_re().replace(&s, "").trim().to_string();
    s.replace(['\u{2013}', '\u{2014}'], "-")
}

fn is_heading(line: &str, next_line: Option<&str>) -> bool {
    if line.is_empty() {
        return false;
    }
    if numbered_heading_re().is_match(line) {
        return true;
    }
    if bullet_prefix_re().is_match(line) {
        return false;
    }
    if time_range_re().is_match(line) {
        return true;
    }
    if percent_re().is_match(line) || sql_stmt_re().is_match(line) || acronym_re().is_match(line) {
        return false;
    }
    if note_section_re().is_match(line) {
        return true;
    }
    if line.ends_with(':') {
        return true;
    }
    if md_heading_re().is_match(line) {
        return true;
    }
    if heading_re().is_match(line) {
        return true;
    }
    if let Some(next) = next_line {
        if bullet_prefix_re().is_match(next) && line.chars().count() <= 100 {
            return true;
        }
    }
    false
}

fn clean_heading(line: &str) -> String {
    let stripped = md_heading_strip_re().replace(line, "");
    let cleaned = stripped.trim().trim_end_matches(':').trim();
    if cleaned.is_empty() {
        "General".to_string()
    } else {
        cleaned.to_string()
    }
}

pub fn granularity(label: &str) -> String {
    let Some(caps) = granularity_re().captures(label) else {
        return "section".to_string();
    };
    let val = caps[1].to_lowercase();
    if val == "q" {
        "quarter".to_string()
    } else {
        val
    }
}

fn clean_task(line: &str) -> String {
    let s = bullet_prefix_re().replace(line, "");
    let s = s.trim();
    ws_run_re().replace_all(s, " ").into_owned()
}

fn prepare_lines(text: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let mut inside_fence = false;
    for raw_line in text.split('\n') {
        if fence_re().is_match(raw_line) {
            inside_fence = !inside_fence;
            continue;
        }
        if inside_fence {
            continue;
        }
        let cleaned = clean_line(raw_line);
        if !cleaned.is_empty() {
            lines.push(cleaned);
        }
    }
    if lines.is_empty() {
        return Vec::new();
    }
    let document_title = lines[0].clone();
    lines
        .into_iter()
        .enumerate()
        .filter(|(idx, line)| {
            !page_footer_re().is_match(line) && !(*idx > 0 && line == &document_title)
        })
        .map(|(_, line)| line)
        .collect()
}

fn looks_like_task(line: &str, has_context: bool) -> bool {
    if bullet_prefix_re().is_match(line) {
        return true;
    }
    if qa_re().is_match(line) {
        return true;
    }
    if has_context && line.chars().count() <= 180 && !line.ends_with(':') {
        return true;
    }
    false
}

fn compose_timeframe(day_label: &str, heading: &str) -> String {
    let heading = clean_heading(heading);
    if !day_label.is_empty()
        && !heading.is_empty()
        && !heading
            .to_lowercase()
            .starts_with(&day_label.to_lowercase())
    {
        return format!("{day_label} - {heading}");
    }
    if !heading.is_empty() {
        heading
    } else if !day_label.is_empty() {
        day_label.to_string()
    } else {
        "General".to_string()
    }
}

fn append_to_timeframe(base_label: &str, heading: &str) -> String {
    let heading = clean_heading(heading);
    if !base_label.is_empty()
        && !heading.is_empty()
        && !base_label.to_lowercase().contains(&heading.to_lowercase())
    {
        return format!("{base_label} - {heading}");
    }
    if !heading.is_empty() {
        heading
    } else if !base_label.is_empty() {
        base_label.to_string()
    } else {
        "General".to_string()
    }
}

pub fn json_boolean(value: &Value) -> bool {
    match value {
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
        Value::Null => false,
        Value::String(s) => matches!(
            s.trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "yes" | "y" | "x" | "done" | "complete" | "completed" | "checked"
        ),
        other => matches!(
            other.to_string().trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "yes" | "y" | "x" | "done" | "complete" | "completed" | "checked"
        ),
    }
}

fn py_str_simple(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::Bool(true) => "True".to_string(),
        Value::Bool(false) => "False".to_string(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

fn py_str_raw(value: &Value) -> String {
    match value {
        Value::Null => "None".to_string(),
        Value::Bool(true) => "True".to_string(),
        Value::Bool(false) => "False".to_string(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

fn json_blocks(value: Option<&Value>) -> Vec<Value> {
    let Some(Value::Array(items)) = value else {
        return Vec::new();
    };
    let mut blocks = Vec::new();
    for (index, block) in items.iter().enumerate() {
        let Some(obj) = block.as_object() else {
            continue;
        };
        let block_type = obj
            .get("type")
            .map(py_str_simple)
            .unwrap_or_default()
            .trim()
            .to_lowercase();
        let Some(data) = obj.get("data").filter(|d| d.is_object()) else {
            continue;
        };
        if block_type.is_empty() {
            continue;
        }
        let pos = obj
            .get("position")
            .and_then(|v| v.as_i64())
            .filter(|&p| p >= 0)
            .unwrap_or(index as i64);
        let mut out = Map::new();
        out.insert("type".to_string(), Value::String(block_type));
        out.insert("data".to_string(), data.clone());
        out.insert("position".to_string(), json!(pos));
        blocks.push(Value::Object(out));
    }
    blocks
}

fn format_py_float(f: f64) -> String {
    if f.fract() == 0.0 && f.abs() < 1e16 {
        format!("{f:.1}")
    } else {
        f.to_string()
    }
}

fn display_value(value: Option<&Value>) -> Option<String> {
    match value {
        None | Some(Value::Null) => Some(String::new()),
        Some(Value::String(s)) => Some(s.clone()),
        Some(Value::Bool(true)) => Some("true".to_string()),
        Some(Value::Bool(false)) => Some("false".to_string()),
        Some(Value::Number(n)) => {
            if let Some(i) = n.as_i64() {
                Some(i.to_string())
            } else if let Some(u) = n.as_u64() {
                Some(u.to_string())
            } else {
                n.as_f64().filter(|f| f.is_finite()).map(format_py_float)
            }
        }
        _ => None,
    }
}

fn bounded_integer(value: Option<&Value>, min: i64, max: i64) -> Option<i64> {
    let val = value?;
    let parsed = match val {
        Value::Bool(_) => return None,
        Value::Number(n) => n.as_i64().or_else(|| n.as_f64().map(|f| f as i64))?,
        Value::String(s) => s.trim().parse::<i64>().ok()?,
        _ => return None,
    };
    Some(parsed.clamp(min, max))
}

fn document_context(element: &Map<String, Value>) -> Map<String, Value> {
    let mut ctx = Map::new();
    if let Some(page) = bounded_integer(element.get("page"), 0, 1_000_000) {
        ctx.insert("page".to_string(), json!(page));
    }
    if let Some(Value::Array(path)) = element.get("section_path") {
        let mut safe = Vec::new();
        for v in path {
            if let Some(s) = display_value(Some(v)) {
                if !s.is_empty() {
                    safe.push(Value::String(s));
                }
            }
        }
        ctx.insert("section_path".to_string(), Value::Array(safe));
    }
    ctx
}

fn sanitize_document_element(element: &Map<String, Value>) -> Option<Value> {
    let element_type = element
        .get("type")
        .and_then(Value::as_str)
        .filter(|t| DOCUMENT_ELEMENT_TYPES.contains(t))
        .unwrap_or("paragraph");
    let mut sanitized = Map::new();
    sanitized.insert("type".to_string(), Value::String(element_type.to_string()));
    for (k, v) in document_context(element) {
        sanitized.insert(k, v);
    }

    if matches!(element_type, "heading" | "paragraph" | "code") {
        let text = display_value(element.get("text"))?;
        if text.is_empty() {
            return None;
        }
        sanitized.insert("text".to_string(), Value::String(text));
        if element_type == "heading" {
            let level = bounded_integer(element.get("level"), 1, 6).unwrap_or(3);
            let level = if level == 0 { 3 } else { level };
            sanitized.insert("level".to_string(), json!(level));
        }
        return Some(Value::Object(sanitized));
    }

    if element_type == "callout" {
        let mut has_content = false;
        if let Some(title) = display_value(element.get("title")).filter(|s| !s.is_empty()) {
            sanitized.insert("title".to_string(), Value::String(title));
            has_content = true;
        }
        if let Some(text) = display_value(element.get("text")).filter(|s| !s.is_empty()) {
            sanitized.insert("text".to_string(), Value::String(text));
            has_content = true;
        }
        return if has_content {
            Some(Value::Object(sanitized))
        } else {
            None
        };
    }

    if element_type == "list" {
        let raw_items = element.get("items")?.as_array()?;
        let items: Vec<Value> = raw_items
            .iter()
            .filter_map(|v| {
                display_value(Some(v))
                    .filter(|s| !s.is_empty())
                    .map(Value::String)
            })
            .collect();
        if items.is_empty() {
            return None;
        }
        sanitized.insert("items".to_string(), Value::Array(items));
        return Some(Value::Object(sanitized));
    }

    let raw_columns = element
        .get("columns")
        .filter(|v| !v.is_null())
        .or_else(|| element.get("headers"));
    let mut columns = Vec::new();
    if let Some(Value::Array(arr)) = raw_columns {
        for v in arr {
            columns.push(Value::String(display_value(Some(v)).unwrap_or_default()));
        }
    }

    let mut rows = Vec::new();
    if let Some(Value::Array(raw_rows)) = element.get("rows") {
        for raw_row in raw_rows {
            let row_slice: Vec<&Value> = match raw_row {
                Value::Array(a) => a.iter().collect(),
                other => vec![other],
            };
            let row: Vec<String> = row_slice
                .into_iter()
                .map(|v| display_value(Some(v)).unwrap_or_default())
                .collect();
            if row.iter().any(|c| !c.is_empty()) {
                rows.push(Value::Array(row.into_iter().map(Value::String).collect()));
            }
        }
    }
    if columns.is_empty() && rows.is_empty() {
        return None;
    }
    sanitized.insert("columns".to_string(), Value::Array(columns));
    sanitized.insert("rows".to_string(), Value::Array(rows));
    Some(Value::Object(sanitized))
}

pub fn sanitize_document_elements(elements: &Value) -> Vec<Value> {
    let Some(arr) = elements.as_array() else {
        return Vec::new();
    };
    arr.iter()
        .filter_map(|el| el.as_object().and_then(sanitize_document_element))
        .collect()
}

pub fn parse_json_roadmap(text: &str) -> Option<Value> {
    let payload = serde_json::from_str::<Value>(text).ok()?;
    let raw_tasks = if let Some(obj) = payload.as_object() {
        obj.get("tasks").and_then(Value::as_array)
    } else {
        payload.as_array()
    };
    let mut tasks = Vec::new();
    if let Some(items) = raw_tasks {
        for item in items {
            let (title, timeframe, is_done, gran, properties, blocks, obj_opt) = match item {
                Value::String(s) => (
                    s.trim().to_string(),
                    "General".to_string(),
                    false,
                    "section".to_string(),
                    Value::Object(Map::new()),
                    Vec::new(),
                    None,
                ),
                Value::Object(obj) => {
                    let title = obj
                        .get("title")
                        .map(py_str_raw)
                        .unwrap_or_default()
                        .trim()
                        .to_string();
                    let tf_raw = obj
                        .get("timeframe")
                        .filter(|v| match v {
                            Value::String(s) => !s.is_empty(),
                            Value::Null => false,
                            Value::Bool(b) => *b,
                            _ => true,
                        })
                        .or_else(|| obj.get("timeframe_label"))
                        .map(py_str_simple)
                        .unwrap_or_default();
                    let tf = if tf_raw.trim().is_empty() {
                        "General".to_string()
                    } else {
                        tf_raw.trim().to_string()
                    };
                    let is_done = obj.get("is_done").map(json_boolean).unwrap_or(false);
                    let gran_raw = obj
                        .get("granularity")
                        .map(py_str_simple)
                        .unwrap_or_default();
                    let gran = if gran_raw.trim().is_empty() {
                        granularity(&tf)
                    } else {
                        gran_raw.trim().to_string()
                    };
                    let props = obj
                        .get("properties")
                        .filter(|v| v.is_object())
                        .cloned()
                        .unwrap_or_else(|| Value::Object(Map::new()));
                    let blocks = json_blocks(obj.get("blocks"));
                    (title, tf, is_done, gran, props, blocks, Some(obj))
                }
                _ => continue,
            };

            if !title.is_empty() {
                let mut parsed = Map::new();
                parsed.insert("title".to_string(), Value::String(title));
                parsed.insert("timeframe".to_string(), Value::String(timeframe));
                parsed.insert("is_done".to_string(), Value::Bool(is_done));
                parsed.insert("granularity".to_string(), Value::String(gran));
                parsed.insert("properties".to_string(), properties);
                parsed.insert("blocks".to_string(), Value::Array(blocks));
                if let Some(obj) = obj_opt {
                    for df in ["start_date", "end_date"] {
                        if let Some(val) = obj.get(df) {
                            if val.is_null() {
                                parsed.insert(df.to_string(), Value::Null);
                            } else {
                                parsed.insert(
                                    df.to_string(),
                                    Value::String(py_str_simple(val).trim().to_string()),
                                );
                            }
                        }
                    }
                    if let Some(tid) = obj
                        .get("timeframe_id")
                        .and_then(Value::as_i64)
                        .filter(|&v| v > 0)
                    {
                        parsed.insert("timeframe_id".to_string(), json!(tid));
                    }
                }
                tasks.push(Value::Object(parsed));
            }
        }
    }
    let doc = payload
        .as_object()
        .and_then(|o| o.get("document"))
        .map(sanitize_document_elements)
        .unwrap_or_default();
    Some(json!({ "tasks": tasks, "document": doc }))
}

fn split_fallback_sentences(text: &str) -> Vec<String> {
    let mut chunks = Vec::new();
    let mut start = 0;
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut i = 0;
    while i < chars.len() {
        let (byte_idx, ch) = chars[i];
        if ch == '\n' {
            chunks.push(&text[start..byte_idx]);
            while i < chars.len() && chars[i].1 == '\n' {
                i += 1;
            }
            start = if i < chars.len() {
                chars[i].0
            } else {
                text.len()
            };
            continue;
        }
        if matches!(ch, '.' | '!' | '?') && i + 1 < chars.len() && chars[i + 1].1.is_whitespace() {
            let split_at = chars[i + 1].0;
            chunks.push(&text[start..split_at]);
            i += 1;
            while i < chars.len() && chars[i].1.is_whitespace() {
                i += 1;
            }
            start = if i < chars.len() {
                chars[i].0
            } else {
                text.len()
            };
            continue;
        }
        i += 1;
    }
    if start <= text.len() {
        chunks.push(&text[start..]);
    }
    chunks
        .into_iter()
        .map(|c| {
            c.trim_matches(|ch: char| ch.is_whitespace() || ch == '-')
                .to_string()
        })
        .filter(|s| !s.is_empty())
        .collect()
}

pub fn parse_tasks(text: &str) -> Vec<Value> {
    let normalized = normalize_text(text);
    if normalized.is_empty() {
        return Vec::new();
    }
    if let Some(roadmap) = parse_json_roadmap(&normalized) {
        if let Some(arr) = roadmap.get("tasks").and_then(Value::as_array) {
            return arr.clone();
        }
    }

    let mut tasks = Vec::new();
    let mut current_timeframe = "General".to_string();
    let mut base_timeframe = "General".to_string();
    let mut current_day = String::new();
    let mut pending_time = String::new();
    let cleaned_lines = prepare_lines(&normalized);

    for (index, line) in cleaned_lines.iter().enumerate() {
        let next_line = cleaned_lines.get(index + 1).map(String::as_str);

        if index == 0 && current_timeframe == "General" && !looks_like_task(line, false) {
            current_timeframe = clean_heading(line);
            base_timeframe = current_timeframe.clone();
            continue;
        }

        if is_heading(line, next_line) {
            let heading = clean_heading(line);
            if day_re().is_match(&heading) {
                current_day = heading.clone();
                pending_time.clear();
                current_timeframe = heading.clone();
                base_timeframe = heading;
                continue;
            }
            if time_range_re().is_match(&heading) {
                pending_time = heading;
                current_timeframe = compose_timeframe(&current_day, &pending_time);
                base_timeframe = current_timeframe.clone();
                continue;
            }
            if !pending_time.is_empty() {
                current_timeframe =
                    compose_timeframe(&current_day, &format!("{pending_time} - {heading}"));
                base_timeframe = current_timeframe.clone();
                pending_time.clear();
            } else if note_section_re().is_match(&heading) && base_timeframe != "General" {
                current_timeframe = append_to_timeframe(&base_timeframe, &heading);
            } else {
                current_timeframe = compose_timeframe(&current_day, &heading);
                base_timeframe = current_timeframe.clone();
            }
            continue;
        }

        if looks_like_task(line, current_timeframe != "General") {
            let title = clean_task(line);
            if !title.is_empty() {
                tasks.push(json!({
                    "title": title,
                    "timeframe": current_timeframe,
                    "is_done": checked_task_re().is_match(line),
                    "granularity": granularity(&current_timeframe),
                }));
            }
        }
    }

    if tasks.is_empty() {
        for sentence in split_fallback_sentences(&normalized) {
            tasks.push(json!({
                "title": sentence,
                "timeframe": "General",
                "is_done": false,
                "granularity": "section"
            }));
        }
    }

    tasks
}

pub fn parse_roadmap(text: &str) -> Vec<Value> {
    parse_tasks(text)
        .into_iter()
        .filter_map(|task| {
            let obj = task.as_object()?;
            let tf = obj
                .get("timeframe")
                .and_then(Value::as_str)
                .unwrap_or("General");
            let gran = obj
                .get("granularity")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .unwrap_or_else(|| granularity(tf));
            let mut item = Map::new();
            item.insert("type".to_string(), Value::String("task".to_string()));
            item.insert(
                "title".to_string(),
                obj.get("title").cloned().unwrap_or(json!("")),
            );
            item.insert("timeframe_label".to_string(), Value::String(tf.to_string()));
            item.insert("granularity".to_string(), Value::String(gran));
            item.insert(
                "is_done".to_string(),
                Value::Bool(obj.get("is_done").and_then(Value::as_bool).unwrap_or(false)),
            );
            if let Some(tid) = obj.get("timeframe_id").filter(|v| !v.is_null()) {
                item.insert("timeframe_id".to_string(), tid.clone());
            }
            Some(Value::Object(item))
        })
        .collect()
}
