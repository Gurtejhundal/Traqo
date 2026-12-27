use chrono::NaiveDate;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::sync::OnceLock;

pub const MAX_ROADMAP_NAME_LENGTH: usize = 200;
pub const MAX_ROADMAP_TEXT_LENGTH: usize = 8 * 1024 * 1024;
pub const MAX_TASK_TITLE_LENGTH: usize = 4000;
pub const MAX_TIMEFRAME_LABEL_LENGTH: usize = 500;
pub const MAX_UPLOAD_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_PROPERTIES_DATA_BYTES: usize = 256 * 1024;
pub const MAX_BLOCK_DATA_BYTES: usize = 64 * 1024;
pub const MAX_BULK_BLOCK_TASKS: usize = 5000;
pub const MAX_BULK_BLOCK_TOTAL_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_IMPORT_TASKS: usize = 10_000;

#[derive(Debug, thiserror::Error)]
pub enum ValidationError {
    #[error("{0}")]
    BadRequest(String),
}

pub fn normalize_name(name: &str) -> Result<String, ValidationError> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(ValidationError::BadRequest(
            "Roadmap name is required.".to_string(),
        ));
    }
    if trimmed.chars().count() > MAX_ROADMAP_NAME_LENGTH {
        return Err(ValidationError::BadRequest(format!(
            "String should have at most {MAX_ROADMAP_NAME_LENGTH} characters"
        )));
    }
    Ok(trimmed.to_string())
}

pub fn normalize_date_range(
    start_date: Option<&str>,
    end_date: Option<&str>,
) -> Result<(Option<String>, Option<String>), ValidationError> {
    static DATE_RE: OnceLock<Regex> = OnceLock::new();
    let re = DATE_RE.get_or_init(|| Regex::new(r"^\d{4}-\d{2}-\d{2}$").unwrap());

    let parse_one = |label: &str, raw: Option<&str>| -> Result<Option<String>, ValidationError> {
        let Some(v) = raw else { return Ok(None) };
        let candidate = v.trim();
        if candidate.is_empty() {
            return Ok(None);
        }
        if !re.is_match(candidate) {
            return Err(ValidationError::BadRequest(format!(
                "{label} must use YYYY-MM-DD format."
            )));
        }
        let parsed = NaiveDate::parse_from_str(candidate, "%Y-%m-%d")
            .map_err(|_| ValidationError::BadRequest(format!("{label} is not a valid date.")))?;
        Ok(Some(parsed.format("%Y-%m-%d").to_string()))
    };

    let s = parse_one("Start date", start_date)?;
    let e = parse_one("End date", end_date)?;
    if let (Some(sv), Some(ev)) = (s.as_deref(), e.as_deref()) {
        if sv > ev {
            return Err(ValidationError::BadRequest(
                "Start date cannot be after end date.".to_string(),
            ));
        }
    }
    Ok((s, e))
}

pub fn normalize_block_type(raw: &str) -> Result<String, ValidationError> {
    static BLOCK_RE: OnceLock<Regex> = OnceLock::new();
    let re = BLOCK_RE.get_or_init(|| Regex::new(r"^[a-z][a-z0-9_-]{0,39}$").unwrap());
    let normalized = raw.trim().to_ascii_lowercase();
    if !re.is_match(&normalized) {
        return Err(ValidationError::BadRequest(
            "Block type must start with a letter and contain only lowercase letters, numbers, underscores, or hyphens."
                .to_string(),
        ));
    }
    Ok(normalized)
}

pub fn reject_non_finite(value: &Value) -> Result<(), ValidationError> {
    match value {
        Value::Number(n) => {
            if n.as_f64().is_some_and(|f| !f.is_finite()) {
                return Err(ValidationError::BadRequest(
                    "Non-finite JSON number is not supported.".to_string(),
                ));
            }
            Ok(())
        }
        Value::Array(items) => {
            for item in items {
                reject_non_finite(item)?;
            }
            Ok(())
        }
        Value::Object(map) => {
            for v in map.values() {
                reject_non_finite(v)?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

pub fn encode_json_object(
    value: &Value,
    label: &str,
    max_bytes: usize,
) -> Result<String, ValidationError> {
    if !value.is_object() {
        return Err(ValidationError::BadRequest(format!(
            "{label} must be a JSON object."
        )));
    }
    reject_non_finite(value)?;
    let encoded = serde_json::to_string(value)
        .map_err(|_| ValidationError::BadRequest(format!("{label} must be valid JSON.")))?;
    if encoded.len() > max_bytes {
        return Err(ValidationError::BadRequest(format!(
            "{label} must be {} KB or smaller.",
            max_bytes / 1024
        )));
    }
    Ok(encoded)
}

pub fn decode_json_object(raw: &str) -> Map<String, Value> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Map::new();
    }
    match serde_json::from_str::<Value>(trimmed) {
        Ok(Value::Object(map)) if reject_non_finite(&Value::Object(map.clone())).is_ok() => map,
        _ => Map::new(),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskBlockInput {
    #[serde(rename = "type")]
    pub block_type: String,
    #[serde(default = "empty_obj")]
    pub data: Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<i64>,
}

fn empty_obj() -> Value {
    Value::Object(Map::new())
}

pub fn decode_text_bytes(content: &[u8]) -> Result<String, ValidationError> {
    let probe_len = content.len().min(2048);
    if content[..probe_len].contains(&0) {
        return Err(ValidationError::BadRequest(
            "This file looks binary. Upload a PDF or a text-based roadmap file.".to_string(),
        ));
    }
    let stripped = content.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(content);
    if let Ok(s) = std::str::from_utf8(stripped) {
        return Ok(s.to_string());
    }
    let (cow, _, had_errors) = encoding_rs::WINDOWS_1252.decode(content);
    if !had_errors {
        return Ok(cow.into_owned());
    }
    Ok(content.iter().map(|&b| b as char).collect())
}
