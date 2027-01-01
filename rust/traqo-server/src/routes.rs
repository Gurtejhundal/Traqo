use crate::db::{Database, DbError};
use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Multipart, Path as AxumPath, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, patch, post, put};
use axum::{Json, Router};
use chrono::NaiveDate;
use serde::Deserialize;
use serde_json::{json, Map, Value};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use tokio::sync::Semaphore;
use traqo_core::docx_importer::extract_docx_text;
use traqo_core::models::{
    decode_text_bytes, encode_json_object, normalize_block_type, normalize_date_range,
    normalize_name, MAX_BLOCK_DATA_BYTES, MAX_IMPORT_TASKS, MAX_PROPERTIES_DATA_BYTES,
    MAX_TASK_TITLE_LENGTH, MAX_TIMEFRAME_LABEL_LENGTH, MAX_UPLOAD_BYTES,
};
use traqo_core::roadmap_parser::{normalize_text, parse_json_roadmap, parse_roadmap, parse_tasks};

const TEXT_EXTENSIONS: &[&str] = &[
    ".txt",
    ".md",
    ".markdown",
    ".csv",
    ".json",
    ".yaml",
    ".yml",
    ".rst",
    ".log",
];

#[derive(Clone)]
pub struct AppState {
    pub db: Arc<Database>,
    pub pdf_helper: Option<(PathBuf, Vec<String>)>,
    pub pdf_limiter: Arc<Semaphore>,
}

#[derive(Debug)]
pub struct ApiError {
    pub status: StatusCode,
    pub detail: String,
}

impl ApiError {
    fn new(status: StatusCode, detail: impl Into<String>) -> Self {
        Self {
            status,
            detail: detail.into(),
        }
    }
    fn bad_request(detail: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, detail)
    }
    fn not_found(detail: impl Into<String>) -> Self {
        Self::new(StatusCode::NOT_FOUND, detail)
    }
    fn conflict(detail: impl Into<String>) -> Self {
        Self::new(StatusCode::CONFLICT, detail)
    }
}

impl From<DbError> for ApiError {
    fn from(err: DbError) -> Self {
        match err {
            DbError::Validation(msg) => Self::bad_request(msg),
            DbError::Sqlite(e) => Self::new(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, Json(json!({ "detail": self.detail }))).into_response()
    }
}

fn current_user(headers: &HeaderMap) -> String {
    let pick = |name: &str| {
        headers
            .get(name)
            .and_then(|v| v.to_str().ok())
            .map(str::trim)
            .filter(|s| !s.is_empty() && s.len() <= 200)
            .map(str::to_string)
    };
    pick("x-local-user-id")
        .or_else(|| pick("x-clerk-user-id"))
        .unwrap_or_else(|| "public_user".to_string())
}

fn parse_json_body<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<T, ApiError> {
    serde_json::from_slice(bytes).map_err(|e| {
        ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            format!("Invalid request body: {e}"),
        )
    })
}

fn ensure_unique_name(
    db: &Database,
    name: &str,
    user_id: &str,
    exclude_id: Option<i64>,
) -> Result<(), ApiError> {
    if db.roadmap_name_exists(name, user_id, exclude_id)? {
        return Err(ApiError::bad_request(
            "Roadmap with this name already exists.",
        ));
    }
    Ok(())
}

fn validate_parsed_tasks(
    tasks: &[Value],
    preserve_timeframe_ids: bool,
    allow_empty: bool,
) -> Result<Vec<Value>, ApiError> {
    if tasks.is_empty() && !allow_empty {
        return Err(ApiError::bad_request(
            "No trackable tasks were found in this roadmap.",
        ));
    }
    if tasks.len() > MAX_IMPORT_TASKS {
        return Err(ApiError::bad_request(format!(
            "A roadmap can contain at most {MAX_IMPORT_TASKS} tasks."
        )));
    }
    let mut validated = Vec::with_capacity(tasks.len());
    for (idx, raw) in tasks.iter().enumerate() {
        let num = idx + 1;
        let Some(obj) = raw.as_object() else {
            return Err(ApiError::bad_request(format!(
                "Task {num}: invalid task object"
            )));
        };
        let Some(raw_title) = obj.get("title").and_then(Value::as_str) else {
            return Err(ApiError::bad_request(format!(
                "Task {num}: title is required"
            )));
        };
        let title = raw_title.trim().to_string();
        if title.is_empty() {
            return Err(ApiError::bad_request(format!(
                "Task {num} title is required."
            )));
        }
        if raw_title.chars().count() > MAX_TASK_TITLE_LENGTH {
            return Err(ApiError::bad_request(format!(
                "Task {num}: String should have at most {MAX_TASK_TITLE_LENGTH} characters"
            )));
        }
        let raw_tf = obj
            .get("timeframe")
            .and_then(Value::as_str)
            .unwrap_or("General");
        if raw_tf.chars().count() > MAX_TIMEFRAME_LABEL_LENGTH {
            return Err(ApiError::bad_request(format!(
                "Task {num}: String should have at most {MAX_TIMEFRAME_LABEL_LENGTH} characters"
            )));
        }
        let tf = if raw_tf.trim().is_empty() {
            "General".to_string()
        } else {
            raw_tf.trim().to_string()
        };

        let mut item = Map::new();
        item.insert("title".to_string(), Value::String(title));
        item.insert("timeframe".to_string(), Value::String(tf));
        item.insert(
            "is_done".to_string(),
            json!(obj.get("is_done").and_then(Value::as_bool).unwrap_or(false)),
        );
        if let Some(gran) = obj.get("granularity").and_then(Value::as_str) {
            if gran.chars().count() > 40 {
                return Err(ApiError::bad_request(format!(
                    "Task {num}: granularity exceeds 40 characters"
                )));
            }
            item.insert("granularity".to_string(), json!(gran));
        }
        if preserve_timeframe_ids {
            if let Some(tid) = obj.get("timeframe_id").and_then(Value::as_i64) {
                if tid < 1 {
                    return Err(ApiError::bad_request(format!(
                        "Task {num}: timeframe_id must be >= 1"
                    )));
                }
                item.insert("timeframe_id".to_string(), json!(tid));
            }
        }
        if obj.contains_key("start_date") || obj.contains_key("end_date") {
            let sd = obj.get("start_date").and_then(Value::as_str);
            let ed = obj.get("end_date").and_then(Value::as_str);
            let (ns, ne) =
                normalize_date_range(sd, ed).map_err(|e| ApiError::bad_request(e.to_string()))?;
            if obj.contains_key("start_date") {
                item.insert(
                    "start_date".to_string(),
                    ns.map(Value::String).unwrap_or(Value::Null),
                );
            }
            if obj.contains_key("end_date") {
                item.insert(
                    "end_date".to_string(),
                    ne.map(Value::String).unwrap_or(Value::Null),
                );
            }
        }
        let props = obj
            .get("properties")
            .cloned()
            .unwrap_or_else(|| Value::Object(Map::new()));
        encode_json_object(&props, "Task properties", MAX_PROPERTIES_DATA_BYTES)
            .map_err(|e| ApiError::bad_request(format!("Task {num}: {e}")))?;
        item.insert("properties".to_string(), props);

        let mut clean_blocks = Vec::new();
        if let Some(Value::Array(blocks)) = obj.get("blocks") {
            for b in blocks {
                let Some(bm) = b.as_object() else {
                    return Err(ApiError::bad_request(format!(
                        "Task {num}: block must be an object"
                    )));
                };
                let btype = bm.get("type").and_then(Value::as_str).unwrap_or("");
                let norm = normalize_block_type(btype)
                    .map_err(|e| ApiError::bad_request(format!("Task {num}: {e}")))?;
                let bdata = bm
                    .get("data")
                    .cloned()
                    .unwrap_or_else(|| Value::Object(Map::new()));
                encode_json_object(&bdata, "Block data", MAX_BLOCK_DATA_BYTES)
                    .map_err(|e| ApiError::bad_request(format!("Task {num}: {e}")))?;
                let mut cb = Map::new();
                cb.insert("type".to_string(), Value::String(norm));
                cb.insert("data".to_string(), bdata);
                if let Some(pos) = bm.get("position").and_then(Value::as_i64) {
                    if pos >= 0 {
                        cb.insert("position".to_string(), json!(pos));
                    }
                }
                clean_blocks.push(Value::Object(cb));
            }
        }
        item.insert("blocks".to_string(), Value::Array(clean_blocks));
        validated.push(Value::Object(item));
    }
    Ok(validated)
}

fn invoke_pdf_helper(
    helper: &(PathBuf, Vec<String>),
    content: &[u8],
) -> Result<(String, Vec<Value>, Vec<Value>), ApiError> {
    let mut cmd = Command::new(&helper.0);
    cmd.args(&helper.1)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|_| {
        ApiError::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Layout-aware PDF import is not installed on the backend. Install pdfplumber.",
        )
    })?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(content)
            .map_err(|e| ApiError::bad_request(format!("Could not read PDF: {e}")))?;
    }
    let output = child
        .wait_with_output()
        .map_err(|e| ApiError::bad_request(format!("Could not read PDF: {e}")))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        if stderr.contains("pdfplumber") {
            return Err(ApiError::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Layout-aware PDF import is not installed on the backend. Install pdfplumber.",
            ));
        }
        let msg = stderr.trim();
        return Err(ApiError::bad_request(if msg.is_empty() {
            "Could not read text from this PDF."
        } else {
            msg
        }));
    }
    let resp: Value = serde_json::from_slice(&output.stdout)
        .map_err(|_| ApiError::bad_request("Could not read text from this PDF."))?;
    if resp.get("ok").and_then(Value::as_bool) != Some(true) {
        let st = resp
            .get("status")
            .and_then(Value::as_u64)
            .and_then(|s| StatusCode::from_u16(s as u16).ok())
            .unwrap_or(StatusCode::BAD_REQUEST);
        let msg = resp
            .get("detail")
            .and_then(Value::as_str)
            .unwrap_or("Could not read text from this PDF.");
        return Err(ApiError::new(st, msg));
    }
    let text = resp["text"].as_str().unwrap_or("").to_string();
    if text.trim().is_empty() {
        return Err(ApiError::bad_request(
            "No readable text was found in this PDF. Scanned image PDFs need OCR first.",
        ));
    }
    let outline = resp["outline"].as_array().cloned().unwrap_or_default();
    let tasks = resp["tasks"].as_array().cloned().unwrap_or_default();
    Ok((text, tasks, outline))
}

async fn read_import_multipart(
    mut multipart: Multipart,
) -> Result<(String, String, String, Vec<u8>), ApiError> {
    let mut name_field = None;
    let mut file_data: Option<(String, String, Vec<u8>)> = None;
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| ApiError::bad_request(format!("Invalid multipart upload: {e}")))?
    {
        let fname = field.name().unwrap_or("").to_string();
        if fname == "name" {
            let text = field
                .text()
                .await
                .map_err(|e| ApiError::bad_request(e.to_string()))?;
            name_field = Some(text);
        } else if fname == "file" {
            let filename = field.file_name().unwrap_or("").to_string();
            let ctype = field.content_type().unwrap_or("").to_string();
            let mut buf = Vec::new();
            let mut f = field;
            while let Some(chunk) = f
                .chunk()
                .await
                .map_err(|e| ApiError::bad_request(e.to_string()))?
            {
                if buf.len() + chunk.len() > MAX_UPLOAD_BYTES {
                    return Err(ApiError::new(
                        StatusCode::PAYLOAD_TOO_LARGE,
                        format!(
                            "Roadmap file must be {} MB or smaller.",
                            MAX_UPLOAD_BYTES / (1024 * 1024)
                        ),
                    ));
                }
                buf.extend_from_slice(&chunk);
            }
            file_data = Some((filename, ctype, buf));
        }
    }
    let name = name_field
        .ok_or_else(|| ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "Missing name field."))?;
    let (filename, ctype, data) = file_data
        .ok_or_else(|| ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "Missing file field."))?;
    Ok((name, filename, ctype, data))
}

#[derive(Deserialize)]
struct RoadmapCreateReq {
    name: String,
    text: String,
}

#[derive(Deserialize)]
struct RoadmapUpdateReq {
    text: String,
}

#[derive(Deserialize)]
struct RoadmapNameReq {
    name: String,
}

#[derive(Deserialize)]
struct TaskCreateReq {
    roadmap_id: i64,
    timeframe_id: Option<i64>,
    timeframe_label: Option<String>,
    title: String,
}

#[derive(Deserialize)]
struct TaskUpdateReq {
    is_done: bool,
}

#[derive(Deserialize)]
struct TaskTitleReq {
    title: String,
}

#[derive(Deserialize)]
struct TaskPropsReq {
    properties: Value,
}

#[derive(Deserialize)]
struct TaskBlockCreateReq {
    #[serde(rename = "type")]
    block_type: String,
    #[serde(default = "empty_obj")]
    data: Value,
    position: Option<i64>,
}
fn empty_obj() -> Value {
    Value::Object(Map::new())
}

#[derive(Deserialize)]
struct TaskBlockBulkReq {
    task_ids: Vec<i64>,
    #[serde(rename = "type")]
    block_type: String,
    #[serde(default = "empty_obj")]
    data: Value,
}

#[derive(Deserialize)]
struct TimeframeDateReq {
    start_date: Option<String>,
    end_date: Option<String>,
}

#[derive(Deserialize)]
struct CarryReviewReq {
    today: String,
    destination: String,
    reviewed: Vec<i64>,
    selected: Vec<i64>,
}

fn parse_iso_date(raw: &str, field: &str) -> Result<NaiveDate, ApiError> {
    if raw.len() == 10 {
        if let Ok(parsed) = NaiveDate::parse_from_str(raw, "%Y-%m-%d") {
            return Ok(parsed);
        }
    }
    Err(ApiError::new(
        StatusCode::UNPROCESSABLE_ENTITY,
        format!("Invalid {field} date; expected YYYY-MM-DD."),
    ))
}

pub fn build_api_router(state: AppState) -> Router {
    Router::new()
        .route(
            "/",
            get(|| async { Json(json!({ "message": "Welcome to Roadmap Tracer API" })) }),
        )
        .route(
            "/roadmaps",
            get(|State(st): State<AppState>, headers: HeaderMap| async move {
                let uid = current_user(&headers);
                Ok::<_, ApiError>(Json(Value::Array(st.db.get_roadmaps(&uid)?)))
            })
            .post(
                |State(st): State<AppState>, headers: HeaderMap, body: Bytes| async move {
                    let uid = current_user(&headers);
                    let req: RoadmapCreateReq = parse_json_body(&body)?;
                    let name =
                        normalize_name(&req.name).map_err(|e| ApiError::bad_request(e.to_string()))?;
                    let text = normalize_text(&req.text);
                    if text.is_empty() {
                        return Err(ApiError::bad_request("Roadmap text is required."));
                    }
                    ensure_unique_name(&st.db, &name, &uid, None)?;
                    let raw = parse_tasks(&text);
                    let tasks = validate_parsed_tasks(&raw, true, false)?;
                    let rid = st
                        .db
                        .save_imported_roadmap(&name, &tasks, &uid, &text, &[])?;
                    Ok::<_, ApiError>(Json(json!({
                        "id": rid,
                        "message": "Roadmap created successfully",
                        "tasks": tasks.len()
                    })))
                },
            ),
        )
        .route(
            "/roadmaps/import",
            post(
                |State(st): State<AppState>, headers: HeaderMap, body: Bytes| async move {
                    let uid = current_user(&headers);
                    let payload: Value = parse_json_body(&body)?;
                    let raw_name = payload.get("name").and_then(Value::as_str).unwrap_or("");
                    let name = normalize_name(raw_name)
                        .map_err(|e| ApiError::bad_request(e.to_string()))?;
                    ensure_unique_name(&st.db, &name, &uid, None)?;
                    let raw_tasks = payload
                        .get("tasks")
                        .and_then(Value::as_array)
                        .ok_or_else(|| {
                            ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "tasks must be a list")
                        })?;
                    let tasks = validate_parsed_tasks(raw_tasks, false, false)?;
                    let rid = st.db.save_imported_roadmap(&name, &tasks, &uid, "", &[])?;
                    Ok::<_, ApiError>(Json(json!({
                        "id": rid,
                        "message": "Roadmap imported successfully",
                        "tasks": tasks.len()
                    })))
                },
            ),
        )
        .route(
            "/roadmaps/import-file",
            post(
                |State(st): State<AppState>, headers: HeaderMap, multipart: Multipart| async move {
                    let uid = current_user(&headers);
                    let (raw_name, filename, ctype, data) = read_import_multipart(multipart).await?;
                    let roadmap_name = normalize_name(&raw_name)
                        .map_err(|e| ApiError::bad_request(e.to_string()))?;
                    ensure_unique_name(&st.db, &roadmap_name, &uid, None)?;
                    if data.is_empty() {
                        return Err(ApiError::bad_request("Uploaded file is empty."));
                    }
                    let ext = Path::new(&filename)
                        .extension()
                        .and_then(|e| e.to_str())
                        .map(|s| format!(".{}", s.to_ascii_lowercase()))
                        .unwrap_or_default();

                    let (raw_text, extracted_tasks, mut document) =
                        if ext == ".pdf" || ctype == "application/pdf" {
                            let Some(helper) = st.pdf_helper.clone() else {
                                return Err(ApiError::new(
                                    StatusCode::INTERNAL_SERVER_ERROR,
                                    "Layout-aware PDF import is not installed on the backend. Install pdfplumber.",
                                ));
                            };
                            let _permit = st.pdf_limiter.acquire().await.map_err(|_| {
                                ApiError::new(
                                    StatusCode::SERVICE_UNAVAILABLE,
                                    "PDF limiter closed.",
                                )
                            })?;
                            let bytes = data;
                            let (t, ts, doc) =
                                tokio::task::spawn_blocking(move || invoke_pdf_helper(&helper, &bytes))
                                    .await
                                    .map_err(|e| {
                                        ApiError::new(
                                            StatusCode::INTERNAL_SERVER_ERROR,
                                            e.to_string(),
                                        )
                                    })??;
                            (t, Some(ts), doc)
                        } else if ext == ".docx" {
                            let bytes = data;
                            let text =
                                tokio::task::spawn_blocking(move || extract_docx_text(&bytes))
                                    .await
                                    .map_err(|e| {
                                        ApiError::new(
                                            StatusCode::INTERNAL_SERVER_ERROR,
                                            e.to_string(),
                                        )
                                    })?
                                    .map_err(|e| ApiError::bad_request(e.to_string()))?;
                            (text, None, Vec::new())
                        } else if TEXT_EXTENSIONS.contains(&ext.as_str())
                            || ctype.starts_with("text/")
                        {
                            let decoded = decode_text_bytes(&data).map_err(|e| {
                                ApiError::new(StatusCode::UNSUPPORTED_MEDIA_TYPE, e.to_string())
                            })?;
                            (decoded, None, Vec::new())
                        } else {
                            let decoded = decode_text_bytes(&data).map_err(|_| {
                                ApiError::new(
                                    StatusCode::UNSUPPORTED_MEDIA_TYPE,
                                    "Unsupported file type. Use PDF, DOCX, or a text-based format such as txt, md, csv, json, yaml, or log.",
                                )
                            })?;
                            (decoded, None, Vec::new())
                        };

                    let text = normalize_text(&raw_text);
                    let json_rm = if extracted_tasks.is_none() {
                        parse_json_roadmap(&text)
                    } else {
                        None
                    };
                    let tasks = if let Some(jr) = json_rm {
                        document = jr["document"].as_array().cloned().unwrap_or_default();
                        validate_parsed_tasks(
                            jr["tasks"].as_array().map(|a| a.as_slice()).unwrap_or(&[]),
                            true,
                            false,
                        )?
                    } else if let Some(ext_tasks) = extracted_tasks {
                        ext_tasks
                    } else {
                        validate_parsed_tasks(&parse_tasks(&text), true, false)?
                    };

                    let rid = st.db.save_imported_roadmap(
                        &roadmap_name,
                        &tasks,
                        &uid,
                        &text,
                        &document,
                    )?;
                    Ok::<_, ApiError>(Json(json!({
                        "id": rid,
                        "message": "Roadmap file imported successfully",
                        "tasks": tasks.len(),
                        "filename": filename,
                        "document_elements": document.len(),
                        "no_trackable_items": tasks.is_empty()
                    })))
                },
            ),
        )
        .route(
            "/roadmaps/{roadmap_id}",
            get(
                |State(st): State<AppState>,
                 headers: HeaderMap,
                 AxumPath(roadmap_id): AxumPath<i64>| async move {
                    let uid = current_user(&headers);
                    let rm = st
                        .db
                        .get_roadmap(roadmap_id, &uid)?
                        .ok_or_else(|| ApiError::not_found("Roadmap not found"))?;
                    Ok::<_, ApiError>(Json(rm))
                },
            )
            .delete(
                |State(st): State<AppState>,
                 headers: HeaderMap,
                 AxumPath(roadmap_id): AxumPath<i64>| async move {
                    let uid = current_user(&headers);
                    if !st.db.delete_roadmap(roadmap_id, &uid)? {
                        return Err(ApiError::not_found("Roadmap not found"));
                    }
                    Ok::<_, ApiError>(Json(json!({ "message": "Roadmap deleted" })))
                },
            )
            .put(
                |State(st): State<AppState>,
                 headers: HeaderMap,
                 AxumPath(roadmap_id): AxumPath<i64>,
                 body: Bytes| async move {
                    let uid = current_user(&headers);
                    let req: RoadmapUpdateReq = parse_json_body(&body)?;
                    let text = normalize_text(&req.text);
                    if text.is_empty() {
                        return Err(ApiError::bad_request("Roadmap text is required."));
                    }
                    let _ = validate_parsed_tasks(&parse_tasks(&text), true, false)?;
                    let parsed = parse_roadmap(&text);
                    if !st.db.update_roadmap_content(roadmap_id, &text, &parsed, &uid)? {
                        return Err(ApiError::not_found("Roadmap not found"));
                    }
                    Ok::<_, ApiError>(Json(json!({ "message": "Roadmap updated" })))
                },
            ),
        )
        .route(
            "/roadmaps/{roadmap_id}/document",
            get(
                |State(st): State<AppState>,
                 headers: HeaderMap,
                 AxumPath(roadmap_id): AxumPath<i64>| async move {
                    let uid = current_user(&headers);
                    let doc = st
                        .db
                        .get_roadmap_document(roadmap_id, &uid)?
                        .ok_or_else(|| ApiError::not_found("Roadmap not found"))?;
                    Ok::<_, ApiError>(Json(json!({ "version": 1, "elements": doc })))
                },
            ),
        )
        .route(
            "/roadmaps/{roadmap_id}/export",
            get(
                |State(st): State<AppState>,
                 headers: HeaderMap,
                 AxumPath(roadmap_id): AxumPath<i64>| async move {
                    let uid = current_user(&headers);
                    let data = st
                        .db
                        .export_roadmap_data(roadmap_id, &uid)?
                        .ok_or_else(|| ApiError::not_found("Roadmap not found"))?;
                    Ok::<_, ApiError>(Json(data))
                },
            ),
        )
        .route(
            "/roadmaps/{roadmap_id}/tasks",
            get(
                |State(st): State<AppState>,
                 headers: HeaderMap,
                 AxumPath(roadmap_id): AxumPath<i64>| async move {
                    let uid = current_user(&headers);
                    if !st.db.roadmap_exists(roadmap_id, &uid)? {
                        return Err(ApiError::not_found("Roadmap not found"));
                    }
                    Ok::<_, ApiError>(Json(Value::Array(st.db.get_tasks(roadmap_id, &uid)?)))
                },
            ),
        )
        .route(
            "/roadmaps/{roadmap_id}/smart",
            put(
                |State(st): State<AppState>,
                 headers: HeaderMap,
                 AxumPath(roadmap_id): AxumPath<i64>,
                 body: Bytes| async move {
                    let uid = current_user(&headers);
                    if !st.db.roadmap_exists(roadmap_id, &uid)? {
                        return Err(ApiError::not_found("Roadmap not found"));
                    }
                    let payload: Value = parse_json_body(&body)?;
                    let raw_name = payload.get("name").and_then(Value::as_str).unwrap_or("");
                    let name = normalize_name(raw_name)
                        .map_err(|e| ApiError::bad_request(e.to_string()))?;
                    ensure_unique_name(&st.db, &name, &uid, Some(roadmap_id))?;
                    let raw_tasks = payload
                        .get("tasks")
                        .and_then(Value::as_array)
                        .ok_or_else(|| {
                            ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "tasks must be a list")
                        })?;
                    let tasks = validate_parsed_tasks(raw_tasks, true, false)?;
                    if !st.db.update_roadmap_smart(roadmap_id, &name, &tasks, &uid)? {
                        return Err(ApiError::not_found("Roadmap not found"));
                    }
                    Ok::<_, ApiError>(Json(json!({ "message": "Roadmap updated successfully" })))
                },
            ),
        )
        .route(
            "/roadmaps/{roadmap_id}/name",
            put(
                |State(st): State<AppState>,
                 headers: HeaderMap,
                 AxumPath(roadmap_id): AxumPath<i64>,
                 body: Bytes| async move {
                    let uid = current_user(&headers);
                    if !st.db.roadmap_exists(roadmap_id, &uid)? {
                        return Err(ApiError::not_found("Roadmap not found"));
                    }
                    let req: RoadmapNameReq = parse_json_body(&body)?;
                    let name = normalize_name(&req.name)
                        .map_err(|e| ApiError::bad_request(e.to_string()))?;
                    ensure_unique_name(&st.db, &name, &uid, Some(roadmap_id))?;
                    if !st.db.rename_roadmap(roadmap_id, &name, &uid)? {
                        return Err(ApiError::not_found("Roadmap not found"));
                    }
                    Ok::<_, ApiError>(Json(json!({ "message": "Roadmap renamed" })))
                },
            ),
        )
        .route(
            "/roadmaps/{roadmap_id}/carry-review",
            post(
                |State(st): State<AppState>,
                 headers: HeaderMap,
                 AxumPath(roadmap_id): AxumPath<i64>,
                 body: Bytes| async move {
                    let uid = current_user(&headers);
                    let req: CarryReviewReq = parse_json_body(&body)?;
                    let today = parse_iso_date(&req.today, "today")?;
                    let destination = parse_iso_date(&req.destination, "destination")?;
                    if !req.selected.is_empty() && destination < today {
                        return Err(ApiError::bad_request("Choose today or a future date"));
                    }
                    match st.db.review_tasks(
                        roadmap_id,
                        &uid,
                        today,
                        &req.reviewed,
                        &req.selected,
                        destination,
                    )? {
                        None => Err(ApiError::not_found("Roadmap not found")),
                        Some(false) => {
                            Err(ApiError::conflict("Tasks changed. Refresh before reviewing."))
                        }
                        Some(true) => Ok(Json(json!({ "message": "Review saved" }))),
                    }
                },
            ),
        )
        .route(
            "/roadmaps/{roadmap_id}/timeframes",
            get(
                |State(st): State<AppState>,
                 headers: HeaderMap,
                 AxumPath(roadmap_id): AxumPath<i64>| async move {
                    let uid = current_user(&headers);
                    if !st.db.roadmap_exists(roadmap_id, &uid)? {
                        return Err(ApiError::not_found("Roadmap not found"));
                    }
                    Ok::<_, ApiError>(Json(Value::Array(st.db.get_timeframes(roadmap_id, &uid)?)))
                },
            ),
        )
        .route(
            "/timeframes/{timeframe_id}/tasks/order",
            put(
                |State(st): State<AppState>,
                 headers: HeaderMap,
                 AxumPath(timeframe_id): AxumPath<i64>,
                 body: Bytes| async move {
                    let uid = current_user(&headers);
                    let task_ids: Vec<i64> = parse_json_body(&body)?;
                    match st.db.reorder_tasks(timeframe_id, &task_ids, &uid)? {
                        None => Err(ApiError::not_found("Timeframe not found")),
                        Some(false) => {
                            Err(ApiError::conflict("Task list changed. Refresh and try again."))
                        }
                        Some(true) => Ok(Json(json!({ "message": "Task order saved" }))),
                    }
                },
            ),
        )
        .route(
            "/timeframes/{timeframe_id}/dates",
            put(
                |State(st): State<AppState>,
                 headers: HeaderMap,
                 AxumPath(timeframe_id): AxumPath<i64>,
                 body: Bytes| async move {
                    let uid = current_user(&headers);
                    let req: TimeframeDateReq = parse_json_body(&body)?;
                    let (sd, ed) =
                        normalize_date_range(req.start_date.as_deref(), req.end_date.as_deref())
                            .map_err(|e| ApiError::bad_request(e.to_string()))?;
                    if !st.db.update_timeframe_dates(
                        timeframe_id,
                        sd.as_deref(),
                        ed.as_deref(),
                        &uid,
                    )? {
                        return Err(ApiError::not_found("Timeframe not found"));
                    }
                    Ok::<_, ApiError>(Json(json!({ "message": "Timeframe dates updated" })))
                },
            ),
        )
        .route(
            "/timeframes/{timeframe_id}/tasks/status",
            put(
                |State(st): State<AppState>,
                 headers: HeaderMap,
                 AxumPath(timeframe_id): AxumPath<i64>,
                 body: Bytes| async move {
                    let uid = current_user(&headers);
                    let req: TaskUpdateReq = parse_json_body(&body)?;
                    let updated = st
                        .db
                        .update_timeframe_task_status(timeframe_id, req.is_done, &uid)?
                        .ok_or_else(|| ApiError::not_found("Timeframe not found"))?;
                    Ok::<_, ApiError>(Json(json!({
                        "message": "Timeframe task status updated",
                        "updated": updated
                    })))
                },
            ),
        )
        .route(
            "/tasks",
            post(
                |State(st): State<AppState>, headers: HeaderMap, body: Bytes| async move {
                    let uid = current_user(&headers);
                    let req: TaskCreateReq = parse_json_body(&body)?;
                    let title = req.title.trim();
                    if title.is_empty() {
                        return Err(ApiError::bad_request("Task title is required"));
                    }
                    if req.title.chars().count() > MAX_TASK_TITLE_LENGTH {
                        return Err(ApiError::new(
                            StatusCode::UNPROCESSABLE_ENTITY,
                            "Task title exceeds maximum length.",
                        ));
                    }
                    let tf_label = req.timeframe_label.as_deref().unwrap_or("").trim();
                    if req.timeframe_id.is_none() && tf_label.is_empty() {
                        return Err(ApiError::bad_request("Timeframe ID or label is required"));
                    }
                    let created = st
                        .db
                        .create_task(req.roadmap_id, tf_label, title, &uid, req.timeframe_id)?
                        .ok_or_else(|| ApiError::not_found("Roadmap not found"))?;
                    Ok::<_, ApiError>(Json(created))
                },
            ),
        )
        .route(
            "/tasks/{task_id}",
            put(
                |State(st): State<AppState>,
                 headers: HeaderMap,
                 AxumPath(task_id): AxumPath<i64>,
                 body: Bytes| async move {
                    let uid = current_user(&headers);
                    let req: TaskTitleReq = parse_json_body(&body)?;
                    let title = req.title.trim();
                    if title.is_empty() {
                        return Err(ApiError::bad_request("Task title is required"));
                    }
                    let updated = st
                        .db
                        .update_task_title(task_id, title, &uid)?
                        .ok_or_else(|| ApiError::not_found("Task not found"))?;
                    Ok::<_, ApiError>(Json(updated))
                },
            )
            .delete(
                |State(st): State<AppState>,
                 headers: HeaderMap,
                 AxumPath(task_id): AxumPath<i64>| async move {
                    let uid = current_user(&headers);
                    if !st.db.delete_task(task_id, &uid)? {
                        return Err(ApiError::not_found("Task not found"));
                    }
                    Ok::<_, ApiError>(Json(json!({ "message": "Task deleted" })))
                },
            ),
        )
        .route(
            "/tasks/{task_id}/status",
            put(
                |State(st): State<AppState>,
                 headers: HeaderMap,
                 AxumPath(task_id): AxumPath<i64>,
                 body: Bytes| async move {
                    let uid = current_user(&headers);
                    let req: TaskUpdateReq = parse_json_body(&body)?;
                    if !st.db.update_task_status(task_id, req.is_done, &uid)? {
                        return Err(ApiError::not_found("Task not found"));
                    }
                    Ok::<_, ApiError>(Json(json!({ "message": "Task status updated" })))
                },
            ),
        )
        .route(
            "/tasks/{task_id}/properties",
            put(
                |State(st): State<AppState>,
                 headers: HeaderMap,
                 AxumPath(task_id): AxumPath<i64>,
                 body: Bytes| async move {
                    let uid = current_user(&headers);
                    let req: TaskPropsReq = parse_json_body(&body)?;
                    let updated = st
                        .db
                        .update_task_properties(task_id, &req.properties, &uid)?
                        .ok_or_else(|| ApiError::not_found("Task not found"))?;
                    Ok::<_, ApiError>(Json(updated))
                },
            ),
        )
        .route(
            "/tasks/{task_id}/blocks",
            get(
                |State(st): State<AppState>,
                 headers: HeaderMap,
                 AxumPath(task_id): AxumPath<i64>| async move {
                    let uid = current_user(&headers);
                    let blocks = st
                        .db
                        .get_task_blocks(task_id, &uid)?
                        .ok_or_else(|| ApiError::not_found("Task not found"))?;
                    Ok::<_, ApiError>(Json(Value::Array(blocks)))
                },
            )
            .post(
                |State(st): State<AppState>,
                 headers: HeaderMap,
                 AxumPath(task_id): AxumPath<i64>,
                 body: Bytes| async move {
                    let uid = current_user(&headers);
                    let req: TaskBlockCreateReq = parse_json_body(&body)?;
                    let block = st
                        .db
                        .create_task_block(task_id, &req.block_type, &req.data, req.position, &uid)?
                        .ok_or_else(|| ApiError::not_found("Task not found"))?;
                    Ok::<_, ApiError>((StatusCode::CREATED, Json(block)))
                },
            ),
        )
        .route(
            "/task-blocks/bulk",
            post(
                |State(st): State<AppState>, headers: HeaderMap, body: Bytes| async move {
                    let uid = current_user(&headers);
                    let req: TaskBlockBulkReq = parse_json_body(&body)?;
                    let blocks = st
                        .db
                        .create_task_blocks_bulk(&req.task_ids, &req.block_type, &req.data, &uid)?
                        .ok_or_else(|| ApiError::not_found("One or more tasks were not found"))?;
                    Ok::<_, ApiError>((StatusCode::CREATED, Json(json!({ "blocks": blocks }))))
                },
            ),
        )
        .route(
            "/task-blocks/{block_id}",
            patch(
                |State(st): State<AppState>,
                 headers: HeaderMap,
                 AxumPath(block_id): AxumPath<i64>,
                 body: Bytes| async move {
                    let uid = current_user(&headers);
                    let raw: Value = parse_json_body(&body)?;
                    let Some(updates) = raw.as_object() else {
                        return Err(ApiError::new(
                            StatusCode::UNPROCESSABLE_ENTITY,
                            "Expected JSON object.",
                        ));
                    };
                    if updates.is_empty() {
                        return Err(ApiError::bad_request("At least one block field is required"));
                    }
                    if updates.get("type").is_some_and(Value::is_null)
                        || updates.get("data").is_some_and(Value::is_null)
                    {
                        return Err(ApiError::bad_request("Block type and data cannot be null"));
                    }
                    let block = st
                        .db
                        .update_task_block(block_id, updates, &uid)?
                        .ok_or_else(|| ApiError::not_found("Task block not found"))?;
                    Ok::<_, ApiError>(Json(block))
                },
            )
            .delete(
                |State(st): State<AppState>,
                 headers: HeaderMap,
                 AxumPath(block_id): AxumPath<i64>| async move {
                    let uid = current_user(&headers);
                    if !st.db.delete_task_block(block_id, &uid)? {
                        return Err(ApiError::not_found("Task block not found"));
                    }
                    Ok::<_, ApiError>(Json(json!({ "message": "Task block deleted" })))
                },
            ),
        )
        .layer(DefaultBodyLimit::max(16 * 1024 * 1024))
        .with_state(state)
}
