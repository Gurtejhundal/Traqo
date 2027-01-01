use chrono::{Local, NaiveDate};
use indexmap::IndexMap;
use regex::Regex;
use rusqlite::{backup::Backup, params, Connection, OptionalExtension, Transaction};
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::path::Path;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;
use traqo_core::models::{
    decode_json_object, encode_json_object, normalize_block_type, reject_non_finite,
    MAX_BLOCK_DATA_BYTES, MAX_BULK_BLOCK_TASKS, MAX_BULK_BLOCK_TOTAL_BYTES,
    MAX_PROPERTIES_DATA_BYTES,
};
use traqo_core::roadmap_parser::sanitize_document_elements;

#[derive(Debug, thiserror::Error)]
pub enum DbError {
    #[error("{0}")]
    Validation(String),
    #[error("Database error: {0}")]
    Sqlite(#[from] rusqlite::Error),
}

pub struct Database {
    conn: Mutex<Connection>,
}

const CREATE_SCHEMA_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS roadmaps (
    id INTEGER NOT NULL PRIMARY KEY,
    user_id VARCHAR(200) NOT NULL,
    name VARCHAR(200) NOT NULL,
    raw_text TEXT NOT NULL,
    document_json TEXT NOT NULL,
    created_at VARCHAR NOT NULL
);
CREATE INDEX IF NOT EXISTS ix_roadmaps_id ON roadmaps (id);
CREATE INDEX IF NOT EXISTS ix_roadmaps_user_id ON roadmaps (user_id);
CREATE INDEX IF NOT EXISTS ix_roadmaps_name ON roadmaps (name);

CREATE TABLE IF NOT EXISTS timeframes (
    id INTEGER NOT NULL PRIMARY KEY,
    roadmap_id INTEGER NOT NULL,
    label VARCHAR(500) NOT NULL,
    granularity VARCHAR(40) NOT NULL,
    start_date VARCHAR,
    end_date VARCHAR,
    FOREIGN KEY(roadmap_id) REFERENCES roadmaps (id) ON DELETE CASCADE
);
CREATE INDEX IF NOT EXISTS ix_timeframes_id ON timeframes (id);

CREATE TABLE IF NOT EXISTS tasks (
    id INTEGER NOT NULL PRIMARY KEY,
    timeframe_id INTEGER NOT NULL,
    carry_reviewed BOOLEAN,
    carried_from VARCHAR,
    position INTEGER,
    title TEXT NOT NULL,
    details VARCHAR,
    is_done BOOLEAN NOT NULL,
    properties_json TEXT NOT NULL,
    created_at VARCHAR NOT NULL,
    FOREIGN KEY(timeframe_id) REFERENCES timeframes (id) ON DELETE CASCADE
);
CREATE INDEX IF NOT EXISTS ix_tasks_id ON tasks (id);

CREATE TABLE IF NOT EXISTS task_blocks (
    id INTEGER NOT NULL PRIMARY KEY,
    task_id INTEGER NOT NULL,
    type VARCHAR(40) NOT NULL,
    data_json TEXT NOT NULL,
    position INTEGER NOT NULL,
    created_at VARCHAR NOT NULL,
    updated_at VARCHAR NOT NULL,
    FOREIGN KEY(task_id) REFERENCES tasks (id) ON DELETE CASCADE
);
CREATE INDEX IF NOT EXISTS ix_task_blocks_id ON task_blocks (id);
CREATE INDEX IF NOT EXISTS ix_task_blocks_task_id ON task_blocks (task_id);
"#;

fn local_now_iso() -> String {
    Local::now()
        .naive_local()
        .format("%Y-%m-%dT%H:%M:%S%.6f")
        .to_string()
}

fn encode_props(val: &Value) -> Result<String, DbError> {
    encode_json_object(val, "Task properties", MAX_PROPERTIES_DATA_BYTES)
        .map_err(|e| DbError::Validation(e.to_string()))
}

fn encode_block_data(val: &Value) -> Result<String, DbError> {
    encode_json_object(val, "Block data", MAX_BLOCK_DATA_BYTES)
        .map_err(|e| DbError::Validation(e.to_string()))
}

fn decode_document(raw: &str) -> Vec<Value> {
    let Ok(parsed) = serde_json::from_str::<Value>(if raw.is_empty() { "[]" } else { raw }) else {
        return Vec::new();
    };
    if reject_non_finite(&parsed).is_err() {
        return Vec::new();
    }
    sanitize_document_elements(&parsed)
}

fn snapshot_local_database(db_path: &Path) {
    if !db_path.is_file() {
        return;
    }
    let Ok(meta) = fs::metadata(db_path) else {
        return;
    };
    if meta.len() == 0 {
        return;
    }
    let Some(parent) = db_path.parent() else {
        return;
    };
    let backup_dir = parent.join("backups");
    if fs::create_dir_all(&backup_dir).is_err() {
        return;
    }
    let today = Local::now().format("%Y-%m-%d").to_string();
    let dest = backup_dir.join(format!("roadmap-{today}.db"));
    if dest.exists() {
        return;
    }
    let tmp = dest.with_extension("pending");
    let ok = (|| -> Result<(), rusqlite::Error> {
        let src = Connection::open(db_path)?;
        let mut dst = Connection::open(&tmp)?;
        let backup = Backup::new(&src, &mut dst)?;
        backup.run_to_completion(5, Duration::from_millis(50), None)?;
        Ok(())
    })();
    if ok.is_ok() {
        let _ = fs::rename(&tmp, &dest);
    } else {
        let _ = fs::remove_file(&tmp);
    }
}

fn table_columns(conn: &Connection, table: &str) -> Result<HashSet<String>, rusqlite::Error> {
    let mut stmt = conn.prepare(&format!("PRAGMA table_info(\"{table}\")"))?;
    let cols = stmt
        .query_map([], |row| row.get::<_, String>(1))?
        .collect::<Result<HashSet<_>, _>>()?;
    Ok(cols)
}

fn run_lightweight_migrations(conn: &Connection) -> Result<(), rusqlite::Error> {
    let existing_tables: HashSet<String> = {
        let mut stmt = conn.prepare("SELECT name FROM sqlite_master WHERE type='table'")?;
        let r = stmt.query_map([], |row| row.get::<_, String>(0))?;
        r.collect::<Result<HashSet<_>, _>>()?
    };
    let migrations: &[(&str, &[(&str, &str)])] = &[
        (
            "roadmaps",
            &[
                ("user_id", "user_id VARCHAR DEFAULT 'public_user'"),
                ("document_json", "document_json TEXT DEFAULT '[]'"),
            ],
        ),
        (
            "timeframes",
            &[
                ("start_date", "start_date VARCHAR"),
                ("end_date", "end_date VARCHAR"),
            ],
        ),
        (
            "tasks",
            &[
                ("carry_reviewed", "carry_reviewed BOOLEAN"),
                ("carried_from", "carried_from VARCHAR"),
                ("position", "position INTEGER"),
                ("properties_json", "properties_json TEXT DEFAULT '{}'"),
            ],
        ),
    ];
    for (table, cols) in migrations {
        if !existing_tables.contains(*table) {
            continue;
        }
        let existing_cols = table_columns(conn, table)?;
        for (col_name, ddl) in *cols {
            if !existing_cols.contains(*col_name) {
                conn.execute_batch(&format!("ALTER TABLE {table} ADD COLUMN {ddl}"))?;
            }
        }
    }
    if existing_tables.contains("roadmaps") {
        conn.execute(
            "UPDATE roadmaps SET user_id = 'public_user' WHERE user_id IS NULL OR user_id = ''",
            [],
        )?;
    }
    Ok(())
}

fn legacy_truthy(val: &Value) -> bool {
    match val {
        Value::Bool(b) => *b,
        Value::Null => false,
        Value::String(s) => matches!(
            s.trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "yes" | "y" | "x" | "done" | "checked"
        ),
        other => matches!(
            other.to_string().trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "yes" | "y" | "x" | "done" | "checked"
        ),
    }
}

fn legacy_falsey(val: &Value) -> bool {
    match val {
        Value::Bool(false) | Value::Null => true,
        Value::String(s) => matches!(
            s.trim().to_ascii_lowercase().as_str(),
            "" | "0" | "false" | "no" | "n" | "off" | "unchecked"
        ),
        other => matches!(
            other.to_string().trim().to_ascii_lowercase().as_str(),
            "" | "0" | "false" | "no" | "n" | "off" | "unchecked"
        ),
    }
}

fn legacy_revision_count(val: &Value) -> Option<i64> {
    static POS_INT: OnceLock<Regex> = OnceLock::new();
    let re = POS_INT.get_or_init(|| Regex::new(r"^\+?\d+$").unwrap());
    match val {
        Value::Bool(_) | Value::Null => None,
        Value::Number(n) => n.as_i64().filter(|&v| v > 0),
        Value::String(s) => {
            let raw = s.trim();
            if re.is_match(raw) {
                raw.parse::<i64>().ok().filter(|&v| v > 0)
            } else {
                None
            }
        }
        _ => None,
    }
}

fn migrate_legacy_task_properties(conn: &mut Connection) -> Result<(), DbError> {
    let tx = conn.transaction()?;
    let rows: Vec<(i64, String)> = {
        let mut stmt = tx.prepare("SELECT id, properties_json FROM tasks")?;
        let r = stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
        r.collect::<Result<Vec<_>, _>>()?
    };
    let mut changed = false;
    for (task_id, props_json) in rows {
        let mut props = decode_json_object(&props_json);
        let rev_keys: Vec<String> = props
            .keys()
            .filter(|k| {
                matches!(
                    k.trim().to_ascii_lowercase().as_str(),
                    "revision" | "revision count" | "revisions"
                )
            })
            .cloned()
            .collect();
        let revisit_keys: Vec<String> = props
            .keys()
            .filter(|k| {
                matches!(
                    k.trim().to_ascii_lowercase().as_str(),
                    "revisit" | "visit again"
                )
            })
            .cloned()
            .collect();
        if rev_keys.is_empty() && revisit_keys.is_empty() {
            continue;
        }
        let max_pos: i64 = tx.query_row(
            "SELECT COALESCE(MAX(position), -1) FROM task_blocks WHERE task_id = ?1 AND position >= 0",
            params![task_id],
            |row| row.get(0),
        )?;
        let mut next_pos = max_pos + 1;
        let mut task_changed = false;
        let now = local_now_iso();
        for key in rev_keys {
            let val = props.get(&key).cloned().unwrap_or(Value::Null);
            if let Some(count) = legacy_revision_count(&val) {
                props.shift_remove(&key);
                task_changed = true;
                let data = json!({ "label": "Revision", "value": count, "step": 1 }).to_string();
                tx.execute(
                    "INSERT INTO task_blocks (task_id, type, data_json, position, created_at, updated_at) VALUES (?1, 'counter', ?2, ?3, ?4, ?4)",
                    params![task_id, data, next_pos, now],
                )?;
                next_pos += 1;
            } else if legacy_falsey(&val) {
                props.shift_remove(&key);
                task_changed = true;
            }
        }
        for key in revisit_keys {
            let val = props.get(&key).cloned().unwrap_or(Value::Null);
            if legacy_truthy(&val) {
                props.shift_remove(&key);
                task_changed = true;
                let data = json!({ "label": "Revisit", "bookmarked": true }).to_string();
                tx.execute(
                    "INSERT INTO task_blocks (task_id, type, data_json, position, created_at, updated_at) VALUES (?1, 'bookmark', ?2, ?3, ?4, ?4)",
                    params![task_id, data, next_pos, now],
                )?;
                next_pos += 1;
            } else if legacy_falsey(&val) {
                props.shift_remove(&key);
                task_changed = true;
            }
        }
        if task_changed {
            let enc = encode_props(&Value::Object(props))?;
            tx.execute(
                "UPDATE tasks SET properties_json = ?1 WHERE id = ?2",
                params![enc, task_id],
            )?;
            changed = true;
        }
    }
    if changed {
        tx.commit()?;
    }
    Ok(())
}

fn section_date(start_date: Option<&str>, label: &str) -> Option<String> {
    // A date manually assigned in Traqo takes precedence over the heading.
    if let Some(sd) = start_date.filter(|s| !s.is_empty()) {
        return Some(sd.to_string());
    }
    static ISO_DATE_RE: OnceLock<Regex> = OnceLock::new();
    let re = ISO_DATE_RE.get_or_init(|| Regex::new(r"\d{4}-\d{2}-\d{2}").unwrap());
    let mut matches = Vec::new();
    for m in re.find_iter(label) {
        let before_digit = label[..m.start()]
            .chars()
            .next_back()
            .is_some_and(char::is_numeric);
        let after_digit = label[m.end()..]
            .chars()
            .next()
            .is_some_and(char::is_numeric);
        if !before_digit && !after_digit {
            matches.push(m.as_str());
        }
    }
    if matches.len() == 1 {
        return NaiveDate::parse_from_str(matches[0], "%Y-%m-%d")
            .ok()
            .map(|d| d.format("%Y-%m-%d").to_string());
    }
    None
}

impl Database {
    pub fn open(db_path: &Path) -> Result<Self, DbError> {
        snapshot_local_database(db_path);
        let mut conn = Connection::open(db_path)?;
        conn.execute_batch("PRAGMA foreign_keys=ON; PRAGMA busy_timeout=30000;")?;
        conn.execute_batch(CREATE_SCHEMA_SQL)?;
        run_lightweight_migrations(&conn)?;
        migrate_legacy_task_properties(&mut conn)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    #[cfg(test)]
    fn open_in_memory() -> Result<Self, DbError> {
        let conn = Connection::open_in_memory()?;
        conn.execute_batch("PRAGMA foreign_keys=ON; PRAGMA busy_timeout=30000;")?;
        conn.execute_batch(CREATE_SCHEMA_SQL)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|p| p.into_inner())
    }

    fn roadmap_counts(
        conn: &Connection,
        roadmap_ids: &[i64],
    ) -> Result<HashMap<i64, (i64, i64)>, rusqlite::Error> {
        let mut map = HashMap::new();
        if roadmap_ids.is_empty() {
            return Ok(map);
        }
        let ph = vec!["?"; roadmap_ids.len()].join(",");
        let sql = format!(
            "SELECT tf.roadmap_id, COUNT(t.id), COALESCE(SUM(CASE WHEN t.is_done = 1 THEN 1 ELSE 0 END), 0)
             FROM timeframes tf LEFT JOIN tasks t ON t.timeframe_id = tf.id
             WHERE tf.roadmap_id IN ({ph}) GROUP BY tf.roadmap_id"
        );
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(rusqlite::params_from_iter(roadmap_ids.iter()), |row| {
            Ok((
                row.get::<_, i64>(0)?,
                (row.get::<_, i64>(1)?, row.get::<_, i64>(2)?),
            ))
        })?;
        for r in rows {
            let (rid, pair) = r?;
            map.insert(rid, pair);
        }
        Ok(map)
    }

    fn fetch_blocks(conn: &Connection, task_id: i64) -> Result<Vec<Value>, rusqlite::Error> {
        let mut stmt = conn.prepare(
            "SELECT id, task_id, type, data_json, position, created_at, updated_at
             FROM task_blocks WHERE task_id = ?1 ORDER BY position ASC, id ASC",
        )?;
        let rows = stmt.query_map(params![task_id], |row| {
            let dj: String = row.get(3)?;
            Ok(json!({
                "id": row.get::<_, i64>(0)?,
                "task_id": row.get::<_, i64>(1)?,
                "type": row.get::<_, String>(2)?,
                "data": Value::Object(decode_json_object(&dj)),
                "position": row.get::<_, i64>(4)?,
                "created_at": row.get::<_, String>(5)?,
                "updated_at": row.get::<_, String>(6)?,
            }))
        })?;
        rows.collect()
    }

    fn fetch_task_dict(conn: &Connection, task_id: i64) -> Result<Option<Value>, rusqlite::Error> {
        let row = conn
            .query_row(
                "SELECT t.id, t.title, t.is_done, t.timeframe_id, tf.label, tf.start_date, tf.end_date, tf.granularity, t.carry_reviewed, t.carried_from, t.created_at, t.properties_json
                 FROM tasks t JOIN timeframes tf ON tf.id = t.timeframe_id WHERE t.id = ?1",
                params![task_id],
                |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, bool>(2)?,
                        row.get::<_, i64>(3)?,
                        row.get::<_, String>(4)?,
                        row.get::<_, Option<String>>(5)?,
                        row.get::<_, Option<String>>(6)?,
                        row.get::<_, String>(7)?,
                        row.get::<_, Option<bool>>(8)?,
                        row.get::<_, Option<String>>(9)?,
                        row.get::<_, String>(10)?,
                        row.get::<_, String>(11)?,
                    ))
                },
            )
            .optional()?;
        let Some((
            id,
            title,
            is_done,
            tf_id,
            tf_label,
            sd,
            ed,
            gran,
            carry_reviewed,
            carried_from,
            created_at,
            pj,
        )) = row
        else {
            return Ok(None);
        };
        let scheduled_date = section_date(sd.as_deref(), &tf_label);
        let blocks = Self::fetch_blocks(conn, id)?;
        Ok(Some(json!({
            "id": id,
            "title": title,
            "is_done": is_done,
            "timeframe_id": tf_id,
            "timeframe_label": tf_label,
            "start_date": sd,
            "end_date": ed,
            "granularity": gran,
            "scheduled_date": scheduled_date,
            "carry_reviewed": carry_reviewed.unwrap_or(false),
            "carried_from": carried_from,
            "created_at": created_at,
            "properties": Value::Object(decode_json_object(&pj)),
            "blocks": blocks,
        })))
    }

    pub fn get_roadmaps(&self, user_id: &str) -> Result<Vec<Value>, DbError> {
        let conn = self.lock();
        let mut stmt = conn.prepare(
            "SELECT id, name, created_at FROM roadmaps WHERE user_id = ?1 ORDER BY created_at DESC",
        )?;
        let rows: Vec<(i64, String, String)> = stmt
            .query_map(params![user_id], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        let ids: Vec<i64> = rows.iter().map(|r| r.0).collect();
        let counts = Self::roadmap_counts(&conn, &ids)?;
        Ok(rows
            .into_iter()
            .map(|(id, name, created_at)| {
                let (total, completed) = counts.get(&id).copied().unwrap_or((0, 0));
                json!({
                    "id": id,
                    "name": name,
                    "created_at": created_at,
                    "total_tasks": total,
                    "completed_tasks": completed,
                })
            })
            .collect())
    }

    pub fn get_roadmap(&self, roadmap_id: i64, user_id: &str) -> Result<Option<Value>, DbError> {
        let conn = self.lock();
        let row = conn
            .query_row(
                "SELECT id, name, created_at, raw_text FROM roadmaps WHERE id = ?1 AND user_id = ?2",
                params![roadmap_id, user_id],
                |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, String>(3)?,
                    ))
                },
            )
            .optional()?;
        let Some((id, name, created_at, raw_text)) = row else {
            return Ok(None);
        };
        let counts = Self::roadmap_counts(&conn, &[id])?;
        let (total, completed) = counts.get(&id).copied().unwrap_or((0, 0));
        Ok(Some(json!({
            "id": id,
            "name": name,
            "created_at": created_at,
            "total_tasks": total,
            "completed_tasks": completed,
            "raw_text": raw_text,
        })))
    }

    pub fn roadmap_name_exists(
        &self,
        name: &str,
        user_id: &str,
        exclude_roadmap_id: Option<i64>,
    ) -> Result<bool, DbError> {
        let conn = self.lock();
        let normalized = name.trim().to_lowercase();
        let exists = if let Some(ex) = exclude_roadmap_id {
            conn.query_row(
                "SELECT 1 FROM roadmaps WHERE user_id = ?1 AND LOWER(TRIM(name)) = ?2 AND id != ?3 LIMIT 1",
                params![user_id, normalized, ex],
                |row| row.get::<_, i64>(0),
            )
            .optional()?
        } else {
            conn.query_row(
                "SELECT 1 FROM roadmaps WHERE user_id = ?1 AND LOWER(TRIM(name)) = ?2 LIMIT 1",
                params![user_id, normalized],
                |row| row.get::<_, i64>(0),
            )
            .optional()?
        };
        Ok(exists.is_some())
    }

    pub fn roadmap_exists(&self, roadmap_id: i64, user_id: &str) -> Result<bool, DbError> {
        let conn = self.lock();
        let found: Option<i64> = conn
            .query_row(
                "SELECT 1 FROM roadmaps WHERE id = ?1 AND user_id = ?2 LIMIT 1",
                params![roadmap_id, user_id],
                |row| row.get(0),
            )
            .optional()?;
        Ok(found.is_some())
    }

    pub fn get_roadmap_document(
        &self,
        roadmap_id: i64,
        user_id: &str,
    ) -> Result<Option<Vec<Value>>, DbError> {
        let conn = self.lock();
        let doc: Option<String> = conn
            .query_row(
                "SELECT document_json FROM roadmaps WHERE id = ?1 AND user_id = ?2",
                params![roadmap_id, user_id],
                |row| row.get(0),
            )
            .optional()?;
        Ok(doc.map(|s| decode_document(&s)))
    }

    pub fn delete_roadmap(&self, roadmap_id: i64, user_id: &str) -> Result<bool, DbError> {
        let conn = self.lock();
        let n = conn.execute(
            "DELETE FROM roadmaps WHERE id = ?1 AND user_id = ?2",
            params![roadmap_id, user_id],
        )?;
        Ok(n > 0)
    }

    pub fn rename_roadmap(
        &self,
        roadmap_id: i64,
        new_name: &str,
        user_id: &str,
    ) -> Result<bool, DbError> {
        let conn = self.lock();
        let n = conn.execute(
            "UPDATE roadmaps SET name = ?1 WHERE id = ?2 AND user_id = ?3",
            params![new_name, roadmap_id, user_id],
        )?;
        Ok(n > 0)
    }

    fn replace_roadmap_tasks_tx(
        tx: &Transaction<'_>,
        roadmap_id: i64,
        tasks: &[Value],
    ) -> Result<(), DbError> {
        // Delete existing timeframes (or cascade tasks/blocks) — wait, preserve timeframe IDs when `timeframe_id` matches!
        // Match pure Traqo `db.py::_replace_roadmap_tasks`: delete & rebuild OR update existing `timeframe_id` in place.
        let now = local_now_iso();
        let existing_fids: HashSet<i64> = {
            let mut stmt = tx.prepare("SELECT id FROM timeframes WHERE roadmap_id = ?1")?;
            let r = stmt.query_map(params![roadmap_id], |row| row.get(0))?;
            r.collect::<Result<HashSet<_>, _>>()?
        };
        let mut existing_labels: HashMap<String, Vec<i64>> = HashMap::new();
        {
            let mut stmt = tx.prepare(
                "SELECT id, label FROM timeframes WHERE roadmap_id = ?1 ORDER BY id ASC",
            )?;
            let r = stmt.query_map(params![roadmap_id], |row| {
                Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
            })?;
            for pair in r {
                let (id, label) = pair?;
                existing_labels.entry(label).or_default().push(id);
            }
        }
        // Clear old tasks (cascade deletes task_blocks) so order matches the incoming list cleanly.
        for fid in &existing_fids {
            tx.execute("DELETE FROM tasks WHERE timeframe_id = ?1", params![fid])?;
        }

        #[derive(Hash, Eq, PartialEq)]
        enum FrameKey {
            Id(i64),
            Run(usize),
        }

        let mut frame_map: IndexMap<FrameKey, i64> = IndexMap::new();
        let mut kept_frames: HashSet<i64> = HashSet::new();
        let mut fallback_run = 0usize;
        let mut prev_label: Option<String> = None;
        let mut prev_fallback = false;

        for item in tasks {
            let Some(obj) = item.as_object() else {
                return Err(DbError::Validation("Invalid task object.".to_string()));
            };
            let title = obj
                .get("title")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_string();
            if title.is_empty() {
                return Err(DbError::Validation("Task title is required.".to_string()));
            }
            let label = obj
                .get("timeframe")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .or_else(|| obj.get("timeframe_label").and_then(Value::as_str))
                .unwrap_or("General")
                .trim()
                .to_string();
            let mut frame_id = obj.get("timeframe_id").and_then(Value::as_i64);
            if frame_id.is_none() {
                if let Some(matches) = existing_labels.get(&label) {
                    if matches.len() == 1 {
                        frame_id = Some(matches[0]);
                    }
                }
            }
            let key = if let Some(fid) = frame_id {
                if !existing_fids.contains(&fid) {
                    return Err(DbError::Validation(
                        "Timeframe does not belong to this roadmap.".to_string(),
                    ));
                }
                prev_fallback = false;
                FrameKey::Id(fid)
            } else {
                if !prev_fallback || prev_label.as_deref() != Some(&label) {
                    fallback_run += 1;
                }
                prev_fallback = true;
                prev_label = Some(label.clone());
                FrameKey::Run(fallback_run)
            };

            let resolved_fid = if let Some(&fid) = frame_map.get(&key) {
                fid
            } else {
                let fid = match frame_id {
                    Some(id) if existing_fids.contains(&id) => id,
                    _ => {
                        tx.execute(
                            "INSERT INTO timeframes (roadmap_id, label, granularity, start_date, end_date) VALUES (?1, ?2, 'section', NULL, NULL)",
                            params![roadmap_id, label],
                        )?;
                        tx.last_insert_rowid()
                    }
                };
                let gran = obj
                    .get("granularity")
                    .and_then(Value::as_str)
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or("section")
                    .trim();
                tx.execute(
                    "UPDATE timeframes SET label = ?1, granularity = ?2 WHERE id = ?3",
                    params![label, gran, fid],
                )?;
                if let Some(sd) = obj.get("start_date") {
                    tx.execute(
                        "UPDATE timeframes SET start_date = ?1 WHERE id = ?2",
                        params![sd.as_str(), fid],
                    )?;
                }
                if let Some(ed) = obj.get("end_date") {
                    tx.execute(
                        "UPDATE timeframes SET end_date = ?1 WHERE id = ?2",
                        params![ed.as_str(), fid],
                    )?;
                }
                frame_map.insert(key, fid);
                kept_frames.insert(fid);
                fid
            };

            let is_done = obj.get("is_done").and_then(Value::as_bool).unwrap_or(false);
            let props_val = obj
                .get("properties")
                .filter(|v| !v.is_null())
                .cloned()
                .unwrap_or_else(|| Value::Object(Map::new()));
            let props_enc = encode_props(&props_val)?;
            tx.execute(
                "INSERT INTO tasks (timeframe_id, position, title, details, is_done, properties_json, created_at) VALUES (?1, NULL, ?2, NULL, ?3, ?4, ?5)",
                params![resolved_fid, title, is_done, props_enc, now],
            )?;
            let task_id = tx.last_insert_rowid();

            if let Some(Value::Array(blocks)) = obj.get("blocks") {
                let mut ordered: Vec<(usize, &Map<String, Value>, i64)> = Vec::new();
                for (idx, b) in blocks.iter().enumerate() {
                    let Some(bm) = b.as_object() else {
                        return Err(DbError::Validation(
                            "Task blocks must be a list of objects.".to_string(),
                        ));
                    };
                    let pos = bm
                        .get("position")
                        .and_then(Value::as_i64)
                        .filter(|&p| p >= 0)
                        .unwrap_or(idx as i64);
                    ordered.push((idx, bm, pos));
                }
                ordered.sort_by_key(|a| (a.2, a.0));
                for (pos, (_, bm, _)) in ordered.into_iter().enumerate() {
                    let btype =
                        normalize_block_type(bm.get("type").and_then(Value::as_str).unwrap_or(""))
                            .map_err(|e| DbError::Validation(e.to_string()))?;
                    let bdata_val = bm
                        .get("data")
                        .filter(|v| !v.is_null())
                        .cloned()
                        .unwrap_or_else(|| Value::Object(Map::new()));
                    let bdata = encode_block_data(&bdata_val)?;
                    tx.execute(
                        "INSERT INTO task_blocks (task_id, type, data_json, position, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
                        params![task_id, btype, bdata, pos as i64, now],
                    )?;
                }
            }
        }
        for fid in existing_fids {
            if !kept_frames.contains(&fid) {
                tx.execute("DELETE FROM timeframes WHERE id = ?1", params![fid])?;
            }
        }
        Ok(())
    }

    pub fn save_imported_roadmap(
        &self,
        name: &str,
        tasks: &[Value],
        user_id: &str,
        raw_text: &str,
        document: &[Value],
    ) -> Result<i64, DbError> {
        let mut conn = self.lock();
        let tx = conn.transaction()?;
        let doc_json =
            serde_json::to_string(document).map_err(|e| DbError::Validation(e.to_string()))?;
        let now = local_now_iso();
        tx.execute(
            "INSERT INTO roadmaps (user_id, name, raw_text, document_json, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![user_id, name, raw_text, doc_json, now],
        )?;
        let rid = tx.last_insert_rowid();
        Self::replace_roadmap_tasks_tx(&tx, rid, tasks)?;
        tx.commit()?;
        Ok(rid)
    }

    pub fn update_roadmap_content(
        &self,
        roadmap_id: i64,
        new_text: &str,
        parsed_tasks: &[Value],
        user_id: &str,
    ) -> Result<bool, DbError> {
        let mut conn = self.lock();
        let tx = conn.transaction()?;
        let exists: Option<i64> = tx
            .query_row(
                "SELECT id FROM roadmaps WHERE id = ?1 AND user_id = ?2",
                params![roadmap_id, user_id],
                |row| row.get(0),
            )
            .optional()?;
        if exists.is_none() {
            return Ok(false);
        }

        let existing_rows: Vec<(i64, i64, String, String, bool, String)> = {
            let mut stmt = tx.prepare(
                "SELECT t.id, tf.id, tf.label, t.title, t.is_done, t.properties_json
                 FROM tasks t JOIN timeframes tf ON tf.id = t.timeframe_id
                 WHERE tf.roadmap_id = ?1
                 ORDER BY tf.id ASC, (t.position IS NULL) ASC, t.position ASC, t.id ASC",
            )?;
            let r = stmt.query_map(params![roadmap_id], |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                ))
            })?;
            r.collect::<Result<Vec<_>, _>>()?
        };
        let mut existing_by_key: HashMap<(String, String), VecDeque<Map<String, Value>>> =
            HashMap::new();
        for (tid, fid, label, title, is_done, pj) in existing_rows {
            let blocks: Vec<Value> = {
                let mut bs = tx.prepare(
                    "SELECT type, data_json, position FROM task_blocks WHERE task_id = ?1 ORDER BY position ASC, id ASC",
                )?;
                let br = bs.query_map(params![tid], |row| {
                    let dj: String = row.get(1)?;
                    Ok(json!({
                        "type": row.get::<_, String>(0)?,
                        "data": Value::Object(decode_json_object(&dj)),
                        "position": row.get::<_, i64>(2)?,
                    }))
                })?;
                br.collect::<Result<Vec<_>, _>>()?
            };
            let mut m = Map::new();
            m.insert("timeframe_id".to_string(), json!(fid));
            m.insert("is_done".to_string(), json!(is_done));
            m.insert(
                "properties".to_string(),
                Value::Object(decode_json_object(&pj)),
            );
            m.insert("blocks".to_string(), Value::Array(blocks));
            existing_by_key
                .entry((label, title))
                .or_default()
                .push_back(m);
        }

        let mut merged = Vec::with_capacity(parsed_tasks.len());
        for item in parsed_tasks {
            if item.get("type").and_then(Value::as_str) != Some("task") {
                continue;
            }
            let title = item
                .get("title")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let tf = item
                .get("timeframe_label")
                .and_then(Value::as_str)
                .unwrap_or("General")
                .to_string();
            let mut m = Map::new();
            m.insert("title".to_string(), Value::String(title.clone()));
            m.insert("timeframe".to_string(), Value::String(tf.clone()));
            if let Some(tid) = item.get("timeframe_id").filter(|v| !v.is_null()) {
                m.insert("timeframe_id".to_string(), tid.clone());
            }
            m.insert(
                "granularity".to_string(),
                item.get("granularity")
                    .cloned()
                    .unwrap_or_else(|| json!("section")),
            );
            m.insert(
                "is_done".to_string(),
                item.get("is_done").cloned().unwrap_or_else(|| json!(false)),
            );
            if let Some(q) = existing_by_key.get_mut(&(tf, title)) {
                if let Some(prev) = q.pop_front() {
                    for (k, v) in prev {
                        m.insert(k, v);
                    }
                }
            }
            merged.push(Value::Object(m));
        }

        tx.execute(
            "UPDATE roadmaps SET raw_text = ?1 WHERE id = ?2",
            params![new_text, roadmap_id],
        )?;
        Self::replace_roadmap_tasks_tx(&tx, roadmap_id, &merged)?;
        tx.commit()?;
        Ok(true)
    }

    pub fn update_roadmap_smart(
        &self,
        roadmap_id: i64,
        name: &str,
        tasks: &[Value],
        user_id: &str,
    ) -> Result<bool, DbError> {
        let mut conn = self.lock();
        let tx = conn.transaction()?;
        let exists: Option<i64> = tx
            .query_row(
                "SELECT id FROM roadmaps WHERE id = ?1 AND user_id = ?2",
                params![roadmap_id, user_id],
                |row| row.get(0),
            )
            .optional()?;
        if exists.is_none() {
            return Ok(false);
        }
        tx.execute(
            "UPDATE roadmaps SET name = ?1 WHERE id = ?2",
            params![name, roadmap_id],
        )?;
        Self::replace_roadmap_tasks_tx(&tx, roadmap_id, tasks)?;
        tx.commit()?;
        Ok(true)
    }

    pub fn review_tasks(
        &self,
        roadmap_id: i64,
        user_id: &str,
        today: NaiveDate,
        reviewed: &[i64],
        selected: &[i64],
        destination: NaiveDate,
    ) -> Result<Option<bool>, DbError> {
        let mut conn = self.lock();
        let tx = conn.transaction()?;
        let plan_exists: Option<i64> = tx
            .query_row(
                "SELECT id FROM roadmaps WHERE id = ?1 AND user_id = ?2",
                params![roadmap_id, user_id],
                |row| row.get(0),
            )
            .optional()?;
        if plan_exists.is_none() {
            return Ok(None);
        }

        let reviewed_set: HashSet<i64> = reviewed.iter().copied().collect();
        let moving: HashSet<i64> = selected.iter().copied().collect();
        if reviewed.is_empty()
            || reviewed_set.len() != reviewed.len()
            || !moving.is_subset(&reviewed_set)
        {
            return Ok(Some(false));
        }

        struct ReviewCandidate {
            id: i64,
            is_done: bool,
            carry_reviewed: Option<bool>,
            position: Option<i64>,
            label: String,
            start_date: Option<String>,
        }

        let mut rows: Vec<ReviewCandidate> = Vec::with_capacity(reviewed.len());
        for chunk in reviewed.chunks(500) {
            let ph = vec!["?"; chunk.len()].join(",");
            let sql = format!(
                "SELECT t.id, t.is_done, t.carry_reviewed, t.position, tf.label, tf.start_date
                 FROM tasks t JOIN timeframes tf ON tf.id = t.timeframe_id
                 WHERE tf.roadmap_id = ? AND t.id IN ({ph})"
            );
            let mut pvec: Vec<rusqlite::types::Value> = Vec::with_capacity(chunk.len() + 1);
            pvec.push(roadmap_id.into());
            for &id in chunk {
                pvec.push(id.into());
            }
            let mut stmt = tx.prepare(&sql)?;
            let found = stmt.query_map(rusqlite::params_from_iter(pvec), |row| {
                Ok(ReviewCandidate {
                    id: row.get(0)?,
                    is_done: row.get(1)?,
                    carry_reviewed: row.get(2)?,
                    position: row.get(3)?,
                    label: row.get(4)?,
                    start_date: row.get(5)?,
                })
            })?;
            for item in found {
                rows.push(item?);
            }
        }
        if rows.len() != reviewed.len() {
            return Ok(Some(false));
        }

        let mut origins: HashMap<i64, String> = HashMap::with_capacity(rows.len());
        for row in &rows {
            if row.is_done || row.carry_reviewed.unwrap_or(false) {
                return Ok(Some(false));
            }
            let Some(source) = section_date(row.start_date.as_deref(), &row.label) else {
                return Ok(Some(false));
            };
            let Ok(source_date) = NaiveDate::parse_from_str(&source, "%Y-%m-%d") else {
                return Ok(Some(false));
            };
            let age_days = (today - source_date).num_days();
            if !(1..=3).contains(&age_days) {
                return Ok(Some(false));
            }
            origins.insert(row.id, source);
        }

        let mut dest_frame_id: Option<i64> = None;
        let mut next_position: i64 = 0;
        if !moving.is_empty() {
            let target = destination.format("%Y-%m-%d").to_string();
            let frames: Vec<(i64, String, Option<String>)> = {
                let mut stmt = tx.prepare(
                    "SELECT id, label, start_date FROM timeframes WHERE roadmap_id = ?1 ORDER BY id ASC",
                )?;
                let r = stmt.query_map(params![roadmap_id], |row| {
                    Ok((row.get(0)?, row.get(1)?, row.get(2)?))
                })?;
                r.collect::<Result<Vec<_>, _>>()?
            };
            let existing_fid = frames
                .iter()
                .find(|(_, label, sd)| {
                    section_date(sd.as_deref(), label).as_deref() == Some(&target)
                })
                .map(|(id, _, _)| *id);
            let fid = if let Some(id) = existing_fid {
                id
            } else {
                tx.execute(
                    "INSERT INTO timeframes (roadmap_id, label, granularity, start_date, end_date) VALUES (?1, ?2, 'day', ?2, NULL)",
                    params![roadmap_id, target],
                )?;
                tx.last_insert_rowid()
            };
            // Normalize legacy null positions in display order before appending.
            let existing_task_ids: Vec<i64> = {
                let mut stmt = tx.prepare(
                    "SELECT id FROM tasks WHERE timeframe_id = ?1 ORDER BY (position IS NULL) ASC, position ASC, id ASC",
                )?;
                let r = stmt.query_map(params![fid], |row| row.get(0))?;
                r.collect::<Result<Vec<_>, _>>()?
            };
            for (index, tid) in existing_task_ids.iter().enumerate() {
                tx.execute(
                    "UPDATE tasks SET position = ?1 WHERE id = ?2",
                    params![index as i64, tid],
                )?;
            }
            next_position = existing_task_ids.len() as i64;
            dest_frame_id = Some(fid);
        }

        rows.sort_by(|a, b| {
            let oa = &origins[&a.id];
            let ob = &origins[&b.id];
            (oa, a.position.is_none(), a.position.unwrap_or(0), a.id).cmp(&(
                ob,
                b.position.is_none(),
                b.position.unwrap_or(0),
                b.id,
            ))
        });

        for row in rows {
            if moving.contains(&row.id) {
                let fid =
                    dest_frame_id.expect("destination frame resolved when moving is non-empty");
                tx.execute(
                    "UPDATE tasks SET carry_reviewed = 1, carried_from = ?1, timeframe_id = ?2, position = ?3 WHERE id = ?4",
                    params![origins[&row.id], fid, next_position, row.id],
                )?;
                next_position += 1;
            } else {
                tx.execute(
                    "UPDATE tasks SET carry_reviewed = 1 WHERE id = ?1",
                    params![row.id],
                )?;
            }
        }

        tx.commit()?;
        Ok(Some(true))
    }

    pub fn get_tasks(&self, roadmap_id: i64, user_id: &str) -> Result<Vec<Value>, DbError> {
        let conn = self.lock();
        let mut stmt = conn.prepare(
            "SELECT t.id, t.title, t.is_done, t.timeframe_id, tf.label, tf.start_date, tf.end_date, tf.granularity, t.carry_reviewed, t.carried_from, t.created_at, t.properties_json
             FROM tasks t
             JOIN timeframes tf ON tf.id = t.timeframe_id
             JOIN roadmaps r ON r.id = tf.roadmap_id
             WHERE tf.roadmap_id = ?1 AND r.user_id = ?2
             ORDER BY tf.id ASC, (t.position IS NULL) ASC, t.position ASC, t.id ASC",
        )?;
        let rows: Vec<_> = stmt
            .query_map(params![roadmap_id, user_id], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, bool>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, Option<String>>(5)?,
                    row.get::<_, Option<String>>(6)?,
                    row.get::<_, String>(7)?,
                    row.get::<_, Option<bool>>(8)?,
                    row.get::<_, Option<String>>(9)?,
                    row.get::<_, String>(10)?,
                    row.get::<_, String>(11)?,
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        let mut out = Vec::with_capacity(rows.len());
        for (
            id,
            title,
            is_done,
            tf_id,
            tf_label,
            sd,
            ed,
            gran,
            carry_reviewed,
            carried_from,
            created_at,
            pj,
        ) in rows
        {
            let scheduled_date = section_date(sd.as_deref(), &tf_label);
            let blocks = Self::fetch_blocks(&conn, id)?;
            out.push(json!({
                "id": id,
                "title": title,
                "is_done": is_done,
                "timeframe_id": tf_id,
                "timeframe_label": tf_label,
                "start_date": sd,
                "end_date": ed,
                "granularity": gran,
                "scheduled_date": scheduled_date,
                "carry_reviewed": carry_reviewed.unwrap_or(false),
                "carried_from": carried_from,
                "created_at": created_at,
                "properties": Value::Object(decode_json_object(&pj)),
                "blocks": blocks,
            }));
        }
        Ok(out)
    }

    pub fn create_task(
        &self,
        roadmap_id: i64,
        timeframe_label: &str,
        title: &str,
        user_id: &str,
        timeframe_id: Option<i64>,
    ) -> Result<Option<Value>, DbError> {
        let mut conn = self.lock();
        let tx = conn.transaction()?;
        let exists: Option<i64> = tx
            .query_row(
                "SELECT id FROM roadmaps WHERE id = ?1 AND user_id = ?2",
                params![roadmap_id, user_id],
                |row| row.get(0),
            )
            .optional()?;
        if exists.is_none() {
            return Ok(None);
        }
        let label = if timeframe_label.trim().is_empty() {
            "General"
        } else {
            timeframe_label.trim()
        };
        let fid = if let Some(req_fid) = timeframe_id {
            let found: Option<i64> = tx
                .query_row(
                    "SELECT id FROM timeframes WHERE id = ?1 AND roadmap_id = ?2",
                    params![req_fid, roadmap_id],
                    |row| row.get(0),
                )
                .optional()?;
            let Some(id) = found else { return Ok(None) };
            id
        } else {
            let found: Option<i64> = tx
                .query_row(
                    "SELECT id FROM timeframes WHERE roadmap_id = ?1 AND label = ?2 LIMIT 1",
                    params![roadmap_id, label],
                    |row| row.get(0),
                )
                .optional()?;
            if let Some(id) = found {
                id
            } else {
                tx.execute(
                    "INSERT INTO timeframes (roadmap_id, label, granularity, start_date, end_date) VALUES (?1, ?2, 'section', NULL, NULL)",
                    params![roadmap_id, label],
                )?;
                tx.last_insert_rowid()
            }
        };
        let now = local_now_iso();
        // New tasks keep position = NULL so they append after explicitly ordered tasks (matches pure Traqo).
        tx.execute(
            "INSERT INTO tasks (timeframe_id, position, title, details, is_done, properties_json, created_at) VALUES (?1, NULL, ?2, NULL, 0, '{}', ?3)",
            params![fid, title.trim(), now],
        )?;
        let tid = tx.last_insert_rowid();
        let created = Self::fetch_task_dict(&tx, tid)?;
        tx.commit()?;
        Ok(created)
    }

    pub fn reorder_tasks(
        &self,
        timeframe_id: i64,
        task_ids: &[i64],
        user_id: &str,
    ) -> Result<Option<bool>, DbError> {
        let mut conn = self.lock();
        let tx = conn.transaction()?;
        let found: Option<i64> = tx
            .query_row(
                "SELECT tf.id FROM timeframes tf JOIN roadmaps r ON r.id = tf.roadmap_id WHERE tf.id = ?1 AND r.user_id = ?2",
                params![timeframe_id, user_id],
                |row| row.get(0),
            )
            .optional()?;
        if found.is_none() {
            return Ok(None);
        }
        let existing: HashSet<i64> = {
            let mut stmt = tx.prepare("SELECT id FROM tasks WHERE timeframe_id = ?1")?;
            let r = stmt.query_map(params![timeframe_id], |row| row.get(0))?;
            r.collect::<Result<HashSet<_>, _>>()?
        };
        let requested: HashSet<i64> = task_ids.iter().copied().collect();
        if existing.len() != task_ids.len() || existing != requested {
            return Ok(Some(false));
        }
        for (pos, tid) in task_ids.iter().enumerate() {
            tx.execute(
                "UPDATE tasks SET position = ?1 WHERE id = ?2",
                params![pos as i64, tid],
            )?;
        }
        tx.commit()?;
        Ok(Some(true))
    }

    pub fn update_task_status(
        &self,
        task_id: i64,
        is_done: bool,
        user_id: &str,
    ) -> Result<bool, DbError> {
        let conn = self.lock();
        let found: Option<i64> = conn
            .query_row(
                "SELECT t.id FROM tasks t JOIN timeframes tf ON tf.id = t.timeframe_id JOIN roadmaps r ON r.id = tf.roadmap_id WHERE t.id = ?1 AND r.user_id = ?2",
                params![task_id, user_id],
                |row| row.get(0),
            )
            .optional()?;
        if found.is_none() {
            return Ok(false);
        }
        conn.execute(
            "UPDATE tasks SET is_done = ?1 WHERE id = ?2",
            params![is_done, task_id],
        )?;
        Ok(true)
    }

    pub fn update_task_title(
        &self,
        task_id: i64,
        title: &str,
        user_id: &str,
    ) -> Result<Option<Value>, DbError> {
        let mut conn = self.lock();
        let tx = conn.transaction()?;
        let found: Option<i64> = tx
            .query_row(
                "SELECT t.id FROM tasks t JOIN timeframes tf ON tf.id = t.timeframe_id JOIN roadmaps r ON r.id = tf.roadmap_id WHERE t.id = ?1 AND r.user_id = ?2",
                params![task_id, user_id],
                |row| row.get(0),
            )
            .optional()?;
        if found.is_none() {
            return Ok(None);
        }
        tx.execute(
            "UPDATE tasks SET title = ?1 WHERE id = ?2",
            params![title.trim(), task_id],
        )?;
        let out = Self::fetch_task_dict(&tx, task_id)?;
        tx.commit()?;
        Ok(out)
    }

    pub fn update_task_properties(
        &self,
        task_id: i64,
        properties: &Value,
        user_id: &str,
    ) -> Result<Option<Value>, DbError> {
        let enc = encode_props(properties)?;
        let mut conn = self.lock();
        let tx = conn.transaction()?;
        let found: Option<i64> = tx
            .query_row(
                "SELECT t.id FROM tasks t JOIN timeframes tf ON tf.id = t.timeframe_id JOIN roadmaps r ON r.id = tf.roadmap_id WHERE t.id = ?1 AND r.user_id = ?2",
                params![task_id, user_id],
                |row| row.get(0),
            )
            .optional()?;
        if found.is_none() {
            return Ok(None);
        }
        tx.execute(
            "UPDATE tasks SET properties_json = ?1 WHERE id = ?2",
            params![enc, task_id],
        )?;
        let out = Self::fetch_task_dict(&tx, task_id)?;
        tx.commit()?;
        Ok(out)
    }

    pub fn delete_task(&self, task_id: i64, user_id: &str) -> Result<bool, DbError> {
        let conn = self.lock();
        let found: Option<i64> = conn
            .query_row(
                "SELECT t.id FROM tasks t JOIN timeframes tf ON tf.id = t.timeframe_id JOIN roadmaps r ON r.id = tf.roadmap_id WHERE t.id = ?1 AND r.user_id = ?2",
                params![task_id, user_id],
                |row| row.get(0),
            )
            .optional()?;
        if found.is_none() {
            return Ok(false);
        }
        conn.execute("DELETE FROM tasks WHERE id = ?1", params![task_id])?;
        Ok(true)
    }

    pub fn get_task_blocks(
        &self,
        task_id: i64,
        user_id: &str,
    ) -> Result<Option<Vec<Value>>, DbError> {
        let conn = self.lock();
        let found: Option<i64> = conn
            .query_row(
                "SELECT t.id FROM tasks t JOIN timeframes tf ON tf.id = t.timeframe_id JOIN roadmaps r ON r.id = tf.roadmap_id WHERE t.id = ?1 AND r.user_id = ?2",
                params![task_id, user_id],
                |row| row.get(0),
            )
            .optional()?;
        if found.is_none() {
            return Ok(None);
        }
        Ok(Some(Self::fetch_blocks(&conn, task_id)?))
    }

    pub fn create_task_block(
        &self,
        task_id: i64,
        block_type: &str,
        data: &Value,
        position: Option<i64>,
        user_id: &str,
    ) -> Result<Option<Value>, DbError> {
        let norm_type =
            normalize_block_type(block_type).map_err(|e| DbError::Validation(e.to_string()))?;
        let enc_data = encode_block_data(data)?;
        let mut conn = self.lock();
        let tx = conn.transaction()?;
        let found: Option<i64> = tx
            .query_row(
                "SELECT t.id FROM tasks t JOIN timeframes tf ON tf.id = t.timeframe_id JOIN roadmaps r ON r.id = tf.roadmap_id WHERE t.id = ?1 AND r.user_id = ?2",
                params![task_id, user_id],
                |row| row.get(0),
            )
            .optional()?;
        if found.is_none() {
            return Ok(None);
        }
        let siblings: Vec<i64> = {
            let mut stmt = tx.prepare(
                "SELECT id FROM task_blocks WHERE task_id = ?1 ORDER BY position ASC, id ASC",
            )?;
            let r = stmt.query_map(params![task_id], |row| row.get(0))?;
            r.collect::<Result<Vec<_>, _>>()?
        };
        let insert_at = match position {
            None => siblings.len(),
            Some(p) => (p.max(0) as usize).min(siblings.len()),
        };
        let now = local_now_iso();
        tx.execute(
            "INSERT INTO task_blocks (task_id, type, data_json, position, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
            params![task_id, norm_type, enc_data, insert_at as i64, now],
        )?;
        let new_id = tx.last_insert_rowid();
        let mut ordered = siblings;
        ordered.insert(insert_at, new_id);
        for (pos, bid) in ordered.into_iter().enumerate() {
            tx.execute(
                "UPDATE task_blocks SET position = ?1 WHERE id = ?2",
                params![pos as i64, bid],
            )?;
        }
        tx.commit()?;
        Ok(Some(json!({
            "id": new_id,
            "task_id": task_id,
            "type": norm_type,
            "data": Value::Object(decode_json_object(&enc_data)),
            "position": insert_at as i64,
            "created_at": now,
            "updated_at": now,
        })))
    }

    pub fn create_task_blocks_bulk(
        &self,
        task_ids: &[i64],
        block_type: &str,
        data: &Value,
        user_id: &str,
    ) -> Result<Option<Vec<Value>>, DbError> {
        let mut seen = HashSet::new();
        let unique_ids: Vec<i64> = task_ids
            .iter()
            .copied()
            .filter(|id| seen.insert(*id))
            .collect();
        if unique_ids.is_empty() {
            return Err(DbError::Validation(
                "At least one task is required.".to_string(),
            ));
        }
        if unique_ids.len() > MAX_BULK_BLOCK_TASKS {
            return Err(DbError::Validation(format!(
                "A bulk block can target at most {MAX_BULK_BLOCK_TASKS} tasks."
            )));
        }
        let norm_type =
            normalize_block_type(block_type).map_err(|e| DbError::Validation(e.to_string()))?;
        let enc_data = encode_block_data(data)?;
        if enc_data.len() * unique_ids.len() > MAX_BULK_BLOCK_TOTAL_BYTES {
            return Err(DbError::Validation(
                "Bulk block data would exceed the 16 MB write limit. Use a smaller block or fewer tasks."
                    .to_string(),
            ));
        }

        let mut conn = self.lock();
        let tx = conn.transaction()?;
        let mut found_map: HashMap<i64, i64> = HashMap::new();
        for chunk in unique_ids.chunks(500) {
            let ph = vec!["?"; chunk.len()].join(",");
            let sql = format!(
                "SELECT t.id, tf.roadmap_id FROM tasks t JOIN timeframes tf ON tf.id = t.timeframe_id JOIN roadmaps r ON r.id = tf.roadmap_id
                 WHERE t.id IN ({ph}) AND r.user_id = ?"
            );
            let mut pvec: Vec<rusqlite::types::Value> = chunk.iter().map(|&id| id.into()).collect();
            pvec.push(user_id.to_string().into());
            let mut stmt = tx.prepare(&sql)?;
            let rows = stmt.query_map(rusqlite::params_from_iter(pvec), |row| {
                Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?))
            })?;
            for r in rows {
                let (tid, rid) = r?;
                found_map.insert(tid, rid);
            }
        }
        if found_map.len() != unique_ids.len() {
            return Ok(None);
        }
        let roadmap_ids: HashSet<i64> = found_map.values().copied().collect();
        if roadmap_ids.len() != 1 {
            return Ok(None);
        }

        let now = local_now_iso();
        let decoded_data = Value::Object(decode_json_object(&enc_data));
        let mut created = Vec::with_capacity(unique_ids.len());
        for tid in unique_ids {
            let max_pos: i64 = tx.query_row(
                "SELECT COALESCE(MAX(position), -1) FROM task_blocks WHERE task_id = ?1",
                params![tid],
                |row| row.get(0),
            )?;
            let next_pos = max_pos + 1;
            tx.execute(
                "INSERT INTO task_blocks (task_id, type, data_json, position, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
                params![tid, norm_type, enc_data, next_pos, now],
            )?;
            let bid = tx.last_insert_rowid();
            created.push(json!({
                "id": bid,
                "task_id": tid,
                "type": norm_type,
                "data": decoded_data,
                "position": next_pos,
                "created_at": now,
                "updated_at": now,
            }));
        }
        tx.commit()?;
        Ok(Some(created))
    }

    pub fn update_task_block(
        &self,
        block_id: i64,
        updates: &Map<String, Value>,
        user_id: &str,
    ) -> Result<Option<Value>, DbError> {
        let mut conn = self.lock();
        let tx = conn.transaction()?;
        let row = tx
            .query_row(
                "SELECT b.task_id, b.type, b.data_json, b.position, b.created_at
                 FROM task_blocks b
                 JOIN tasks t ON t.id = b.task_id
                 JOIN timeframes tf ON tf.id = t.timeframe_id
                 JOIN roadmaps r ON r.id = tf.roadmap_id
                 WHERE b.id = ?1 AND r.user_id = ?2",
                params![block_id, user_id],
                |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, i64>(3)?,
                        row.get::<_, String>(4)?,
                    ))
                },
            )
            .optional()?;
        let Some((task_id, mut btype, mut bdata, mut pos, created_at)) = row else {
            return Ok(None);
        };
        if let Some(tval) = updates.get("type").and_then(Value::as_str) {
            btype = normalize_block_type(tval).map_err(|e| DbError::Validation(e.to_string()))?;
        }
        if let Some(dval) = updates.get("data") {
            bdata = encode_block_data(dval)?;
        }
        let now = local_now_iso();
        tx.execute(
            "UPDATE task_blocks SET type = ?1, data_json = ?2, updated_at = ?3 WHERE id = ?4",
            params![btype, bdata, now, block_id],
        )?;
        if let Some(pval) = updates.get("position").and_then(Value::as_i64) {
            let siblings: Vec<i64> = {
                let mut stmt = tx.prepare(
                    "SELECT id FROM task_blocks WHERE task_id = ?1 ORDER BY position ASC, id ASC",
                )?;
                let r = stmt.query_map(params![task_id], |row| row.get(0))?;
                r.collect::<Result<Vec<_>, _>>()?
            };
            let mut ordered: Vec<i64> = siblings.into_iter().filter(|&id| id != block_id).collect();
            let new_pos = (pval.max(0) as usize).min(ordered.len());
            ordered.insert(new_pos, block_id);
            for (i, sid) in ordered.into_iter().enumerate() {
                tx.execute(
                    "UPDATE task_blocks SET position = ?1 WHERE id = ?2",
                    params![i as i64, sid],
                )?;
            }
            pos = new_pos as i64;
        }
        tx.commit()?;
        Ok(Some(json!({
            "id": block_id,
            "task_id": task_id,
            "type": btype,
            "data": Value::Object(decode_json_object(&bdata)),
            "position": pos,
            "created_at": created_at,
            "updated_at": now,
        })))
    }

    pub fn delete_task_block(&self, block_id: i64, user_id: &str) -> Result<bool, DbError> {
        let mut conn = self.lock();
        let tx = conn.transaction()?;
        let task_id: Option<i64> = tx
            .query_row(
                "SELECT b.task_id
                 FROM task_blocks b
                 JOIN tasks t ON t.id = b.task_id
                 JOIN timeframes tf ON tf.id = t.timeframe_id
                 JOIN roadmaps r ON r.id = tf.roadmap_id
                 WHERE b.id = ?1 AND r.user_id = ?2",
                params![block_id, user_id],
                |row| row.get(0),
            )
            .optional()?;
        let Some(task_id) = task_id else {
            return Ok(false);
        };
        tx.execute("DELETE FROM task_blocks WHERE id = ?1", params![block_id])?;
        let siblings: Vec<i64> = {
            let mut stmt = tx.prepare(
                "SELECT id FROM task_blocks WHERE task_id = ?1 ORDER BY position ASC, id ASC",
            )?;
            let r = stmt.query_map(params![task_id], |row| row.get(0))?;
            r.collect::<Result<Vec<_>, _>>()?
        };
        for (pos, sid) in siblings.into_iter().enumerate() {
            tx.execute(
                "UPDATE task_blocks SET position = ?1 WHERE id = ?2",
                params![pos as i64, sid],
            )?;
        }
        tx.commit()?;
        Ok(true)
    }

    pub fn update_timeframe_task_status(
        &self,
        timeframe_id: i64,
        is_done: bool,
        user_id: &str,
    ) -> Result<Option<usize>, DbError> {
        let conn = self.lock();
        let found: Option<i64> = conn
            .query_row(
                "SELECT tf.id FROM timeframes tf JOIN roadmaps r ON r.id = tf.roadmap_id WHERE tf.id = ?1 AND r.user_id = ?2",
                params![timeframe_id, user_id],
                |row| row.get(0),
            )
            .optional()?;
        if found.is_none() {
            return Ok(None);
        }
        let updated = conn.execute(
            "UPDATE tasks SET is_done = ?1 WHERE timeframe_id = ?2",
            params![is_done, timeframe_id],
        )?;
        Ok(Some(updated))
    }

    pub fn get_timeframes(&self, roadmap_id: i64, user_id: &str) -> Result<Vec<Value>, DbError> {
        let conn = self.lock();
        let mut stmt = conn.prepare(
            "SELECT tf.id, tf.label, tf.granularity, tf.start_date, tf.end_date
             FROM timeframes tf JOIN roadmaps r ON r.id = tf.roadmap_id
             WHERE tf.roadmap_id = ?1 AND r.user_id = ?2
             ORDER BY tf.id ASC",
        )?;
        let rows = stmt
            .query_map(params![roadmap_id, user_id], |row| {
                Ok(json!({
                    "id": row.get::<_, i64>(0)?,
                    "label": row.get::<_, String>(1)?,
                    "granularity": row.get::<_, String>(2)?,
                    "start_date": row.get::<_, Option<String>>(3)?,
                    "end_date": row.get::<_, Option<String>>(4)?,
                }))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn update_timeframe_dates(
        &self,
        timeframe_id: i64,
        start_date: Option<&str>,
        end_date: Option<&str>,
        user_id: &str,
    ) -> Result<bool, DbError> {
        let conn = self.lock();
        let found: Option<i64> = conn
            .query_row(
                "SELECT tf.id FROM timeframes tf JOIN roadmaps r ON r.id = tf.roadmap_id WHERE tf.id = ?1 AND r.user_id = ?2",
                params![timeframe_id, user_id],
                |row| row.get(0),
            )
            .optional()?;
        if found.is_none() {
            return Ok(false);
        }
        conn.execute(
            "UPDATE timeframes SET start_date = ?1, end_date = ?2 WHERE id = ?3",
            params![start_date, end_date, timeframe_id],
        )?;
        Ok(true)
    }

    pub fn export_roadmap_data(
        &self,
        roadmap_id: i64,
        user_id: &str,
    ) -> Result<Option<Value>, DbError> {
        let conn = self.lock();
        let rrow = conn
            .query_row(
                "SELECT name, document_json FROM roadmaps WHERE id = ?1 AND user_id = ?2",
                params![roadmap_id, user_id],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
            )
            .optional()?;
        let Some((name, doc_json)) = rrow else {
            return Ok(None);
        };
        let mut stmt = conn.prepare(
            "SELECT t.id, t.title, tf.label, tf.id, tf.granularity, tf.start_date, tf.end_date, t.is_done, t.properties_json
             FROM tasks t JOIN timeframes tf ON tf.id = t.timeframe_id
             WHERE tf.roadmap_id = ?1
             ORDER BY tf.id ASC, (t.position IS NULL) ASC, t.position ASC, t.id ASC",
        )?;
        let rows: Vec<_> = stmt
            .query_map(params![roadmap_id], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, Option<String>>(5)?,
                    row.get::<_, Option<String>>(6)?,
                    row.get::<_, bool>(7)?,
                    row.get::<_, String>(8)?,
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        let mut export_tasks = Vec::with_capacity(rows.len());
        for (tid, title, tf_label, tf_id, gran, sd, ed, is_done, pj) in rows {
            let blocks = Self::fetch_blocks(&conn, tid)?;
            export_tasks.push(json!({
                "title": title,
                "timeframe": tf_label,
                "timeframe_id": tf_id,
                "granularity": gran,
                "start_date": sd,
                "end_date": ed,
                "is_done": is_done,
                "properties": Value::Object(decode_json_object(&pj)),
                "blocks": blocks,
            }));
        }
        Ok(Some(json!({
            "name": name,
            "tasks": export_tasks,
            "document": decode_document(&doc_json),
        })))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reorder_appends_new_tasks_with_null_position() {
        let db = Database::open_in_memory().unwrap();
        let tasks = vec![
            json!({"title": "Read chapter", "timeframe": "Day 1", "is_done": false}),
            json!({"title": "Review notes", "timeframe": "Day 1", "is_done": false}),
        ];
        let rid = db
            .save_imported_roadmap(
                "Order",
                &tasks,
                "local_owner",
                "Day 1\n- Read chapter\n- Review notes",
                &[],
            )
            .unwrap();
        let tfs = db.get_timeframes(rid, "local_owner").unwrap();
        let day = tfs[0]["id"].as_i64().unwrap();
        let list = db.get_tasks(rid, "local_owner").unwrap();
        let (first, second) = (
            list[0]["id"].as_i64().unwrap(),
            list[1]["id"].as_i64().unwrap(),
        );

        assert_eq!(
            db.reorder_tasks(day, &[second, first], "another").unwrap(),
            None
        );
        assert_eq!(
            db.reorder_tasks(day, &[first], "local_owner").unwrap(),
            Some(false)
        );
        assert_eq!(
            db.reorder_tasks(day, &[second, first], "local_owner")
                .unwrap(),
            Some(true)
        );
        let added = db
            .create_task(rid, "", "Recap", "local_owner", Some(day))
            .unwrap()
            .unwrap();
        let after = db.get_tasks(rid, "local_owner").unwrap();
        let ids: Vec<i64> = after.iter().map(|t| t["id"].as_i64().unwrap()).collect();
        assert_eq!(ids, vec![second, first, added["id"].as_i64().unwrap()]);
    }

    #[test]
    fn section_date_extracts_unique_valid_iso_date_with_manual_override() {
        assert_eq!(
            section_date(Some("2027-01-05"), "Day 1 2026-12-26").as_deref(),
            Some("2027-01-05")
        );
        assert_eq!(
            section_date(Some(""), "Day 1 2026-12-26").as_deref(),
            Some("2026-12-26")
        );
        assert_eq!(
            section_date(None, "2026-12-26 - Plan").as_deref(),
            Some("2026-12-26")
        );
        assert_eq!(section_date(None, "2026-12-26 to 2026-12-27"), None);
        assert_eq!(section_date(None, "2026-02-30"), None);
        assert_eq!(section_date(None, "ref12026-12-26"), None);
        assert_eq!(section_date(None, "2026-12-260"), None);
        assert_eq!(section_date(None, "Week 1"), None);
    }

    #[test]
    fn dated_carry_review_moves_skips_normalizes_and_prevents_repeat() {
        let db = Database::open_in_memory().unwrap();
        let tasks = vec![
            json!({"title": "Too old", "timeframe": "Day 0 2026-12-23", "is_done": false}),
            json!({"title": "Read notes", "timeframe": "Day 1 2026-12-26", "is_done": false}),
            json!({"title": "Skip this", "timeframe": "Day 1 2026-12-26", "is_done": false}),
            json!({"title": "Existing today A", "timeframe": "Today 2026-12-27", "is_done": false}),
            json!({"title": "Existing today B", "timeframe": "Today 2026-12-27", "is_done": false}),
            json!({"title": "Next lesson", "timeframe": "Day 3 2026-12-28", "is_done": false}),
        ];
        let rid = db
            .save_imported_roadmap("Dates", &tasks, "local_owner", "", &[])
            .unwrap();
        let list = db.get_tasks(rid, "local_owner").unwrap();
        let (old, first, second, today_a, today_b, future) = (
            list[0]["id"].as_i64().unwrap(),
            list[1]["id"].as_i64().unwrap(),
            list[2]["id"].as_i64().unwrap(),
            list[3]["id"].as_i64().unwrap(),
            list[4]["id"].as_i64().unwrap(),
            list[5]["id"].as_i64().unwrap(),
        );
        let today = NaiveDate::from_ymd_opt(2026, 12, 27).unwrap();
        assert_eq!(list[1]["scheduled_date"].as_str(), Some("2026-12-26"));
        assert_eq!(list[1]["carry_reviewed"].as_bool(), Some(false));
        assert!(list[1]["carried_from"].is_null());

        // Owner isolation, duplicate ids, and tasks older than 3 days are rejected.
        assert_eq!(
            db.review_tasks(rid, "other", today, &[first, second], &[first], today)
                .unwrap(),
            None
        );
        assert_eq!(
            db.review_tasks(rid, "local_owner", today, &[first, first], &[first], today)
                .unwrap(),
            Some(false)
        );
        assert_eq!(
            db.review_tasks(rid, "local_owner", today, &[old], &[old], today)
                .unwrap(),
            Some(false)
        );

        assert_eq!(
            db.review_tasks(rid, "local_owner", today, &[first, second], &[first], today)
                .unwrap(),
            Some(true)
        );
        let after = db.get_tasks(rid, "local_owner").unwrap();
        let by_id: HashMap<i64, &Value> = after
            .iter()
            .map(|t| (t["id"].as_i64().unwrap(), t))
            .collect();
        assert_eq!(by_id[&first]["carried_from"].as_str(), Some("2026-12-26"));
        assert_eq!(by_id[&first]["scheduled_date"].as_str(), Some("2026-12-27"));
        assert_eq!(by_id[&first]["carry_reviewed"].as_bool(), Some(true));
        assert_eq!(by_id[&second]["carry_reviewed"].as_bool(), Some(true));
        assert_eq!(
            by_id[&second]["scheduled_date"].as_str(),
            Some("2026-12-26")
        );
        assert!(by_id[&second]["carried_from"].is_null());
        assert_eq!(by_id[&future]["carry_reviewed"].as_bool(), Some(false));

        // Existing NULL-position tasks on destination keep order ahead of the moved task.
        let today_ids: Vec<i64> = after
            .iter()
            .filter(|t| t["scheduled_date"].as_str() == Some("2026-12-27"))
            .map(|t| t["id"].as_i64().unwrap())
            .collect();
        assert_eq!(today_ids, vec![today_a, today_b, first]);

        // Reviewing again is rejected with conflict semantics.
        assert_eq!(
            db.review_tasks(rid, "local_owner", today, &[first, second], &[first], today)
                .unwrap(),
            Some(false)
        );
    }

    #[test]
    fn v200_database_migrates_cleanly_with_backup() {
        let dir = std::env::temp_dir().join(format!(
            "traqo-v200-mig-{}",
            chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let db_path = dir.join("roadmap.db");
        {
            let conn = Connection::open(&db_path).unwrap();
            conn.execute_batch(
                "CREATE TABLE roadmaps (id INTEGER PRIMARY KEY, user_id VARCHAR(200) NOT NULL, name VARCHAR(200) NOT NULL, raw_text TEXT NOT NULL, document_json TEXT NOT NULL, created_at VARCHAR NOT NULL);
                 CREATE TABLE timeframes (id INTEGER PRIMARY KEY, roadmap_id INTEGER NOT NULL, label VARCHAR(500) NOT NULL, granularity VARCHAR(40) NOT NULL, start_date VARCHAR, end_date VARCHAR);
                 CREATE TABLE tasks (id INTEGER PRIMARY KEY, timeframe_id INTEGER NOT NULL, position INTEGER, title TEXT NOT NULL, details VARCHAR, is_done BOOLEAN NOT NULL, properties_json TEXT NOT NULL, created_at VARCHAR NOT NULL);
                 CREATE TABLE task_blocks (id INTEGER PRIMARY KEY, task_id INTEGER NOT NULL, type VARCHAR(40) NOT NULL, data_json TEXT NOT NULL, position INTEGER NOT NULL, created_at VARCHAR NOT NULL, updated_at VARCHAR NOT NULL);
                 INSERT INTO roadmaps VALUES (1, 'local_owner', 'Legacy Plan', '', '[]', '2026-12-27T00:00:00');
                 INSERT INTO timeframes VALUES (10, 1, 'Day 1 2026-12-26', 'day', NULL, NULL);
                 INSERT INTO tasks VALUES (100, 10, 1, 'First after reorder', NULL, 0, '{}', '2026-12-27T00:00:00');
                 INSERT INTO tasks VALUES (101, 10, 0, 'Second after reorder', NULL, 1, '{}', '2026-12-27T00:00:00');
                 INSERT INTO task_blocks VALUES (200, 100, 'note', '{\"text\":\"Kept\"}', 0, '2026-12-27T00:00:00', '2026-12-27T00:00:00');",
            )
            .unwrap();
        }

        let db = Database::open(&db_path).unwrap();
        let backups: Vec<_> = fs::read_dir(dir.join("backups"))
            .unwrap()
            .filter_map(Result::ok)
            .collect();
        assert_eq!(backups.len(), 1);

        let tasks = db.get_tasks(1, "local_owner").unwrap();
        assert_eq!(tasks.len(), 2);
        assert_eq!(tasks[0]["id"].as_i64(), Some(101));
        assert_eq!(tasks[1]["id"].as_i64(), Some(100));
        assert_eq!(tasks[1]["blocks"][0]["data"]["text"].as_str(), Some("Kept"));
        assert_eq!(tasks[1]["scheduled_date"].as_str(), Some("2026-12-26"));
        assert_eq!(tasks[1]["carry_reviewed"].as_bool(), Some(false));
        assert!(tasks[1]["carried_from"].is_null());

        let today = NaiveDate::from_ymd_opt(2026, 12, 27).unwrap();
        let future = NaiveDate::from_ymd_opt(2026, 12, 29).unwrap();
        assert_eq!(
            db.review_tasks(1, "local_owner", today, &[100], &[100], future)
                .unwrap(),
            Some(true)
        );
        drop(db);

        // Reopen to confirm persistence across restarts.
        let reopened = Database::open(&db_path).unwrap();
        let after = reopened.get_tasks(1, "local_owner").unwrap();
        let moved = after
            .iter()
            .find(|t| t["id"].as_i64() == Some(100))
            .unwrap();
        assert_eq!(moved["scheduled_date"].as_str(), Some("2026-12-29"));
        assert_eq!(moved["carried_from"].as_str(), Some("2026-12-26"));
        assert_eq!(moved["carry_reviewed"].as_bool(), Some(true));
        let _ = fs::remove_dir_all(&dir);
    }
}
