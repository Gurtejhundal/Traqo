//! Read-only stdio MCP server mirroring `scripts/traqo_mcp.py`.
//!
//! Exposes the exact three tools:
//! - `roadmap_rules()` -> study plan formatting rules text
//! - `list_roadmaps()` -> local `local_owner` roadmap IDs and names
//! - `roadmap_progress(roadmap_id)` -> sections, task titles, and completion flags

use rusqlite::{Connection, OpenFlags};
use serde_json::{json, Map, Value};
use std::env;
use std::fs;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};

const EMBEDDED_RULES: &str = include_str!("../../../frontend/src/roadmap-rules.txt");

fn default_data_dir() -> Result<PathBuf, String> {
    if let Ok(custom) = env::var("TRAQO_DATA_DIR") {
        let trimmed = custom.trim();
        if !trimmed.is_empty() {
            return Ok(PathBuf::from(trimmed));
        }
    }
    if cfg!(windows) {
        let appdata = env::var("APPDATA")
            .map_err(|_| "APPDATA environment variable is not set".to_string())?;
        Ok(PathBuf::from(appdata).join("Traqo"))
    } else if cfg!(target_os = "macos") {
        let home =
            env::var("HOME").map_err(|_| "HOME environment variable is not set".to_string())?;
        Ok(PathBuf::from(home)
            .join("Library")
            .join("Application Support")
            .join("Traqo"))
    } else {
        let base = env::var("XDG_CONFIG_HOME")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .or_else(|| {
                env::var("HOME")
                    .ok()
                    .map(|h| PathBuf::from(h).join(".config"))
            })
            .ok_or_else(|| "Neither XDG_CONFIG_HOME nor HOME is set".to_string())?;
        Ok(base.join("Traqo"))
    }
}

fn open_ro_database() -> Result<Connection, String> {
    let db_path = default_data_dir()?.join("roadmap.db");
    if !db_path.is_file() {
        return Err(format!("Database not found at {}", db_path.display()));
    }
    Connection::open_with_flags(
        &db_path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(|e| format!("Failed to open database {}: {e}", db_path.display()))
}

fn load_rules() -> String {
    if let Ok(exe) = env::current_exe() {
        if let Some(candidate) = find_rules_from(&exe) {
            if let Ok(text) = fs::read_to_string(candidate) {
                return text;
            }
        }
    }
    EMBEDDED_RULES.to_string()
}

fn find_rules_from(start: &Path) -> Option<PathBuf> {
    let mut cur = start.parent()?;
    for _ in 0..5 {
        let rel = cur.join("frontend").join("src").join("roadmap-rules.txt");
        if rel.is_file() {
            return Some(rel);
        }
        cur = cur.parent()?;
    }
    None
}

fn tool_list_roadmaps() -> Result<Vec<Value>, String> {
    let conn = open_ro_database()?;
    let mut stmt = conn
        .prepare("SELECT id, name FROM roadmaps WHERE user_id = ?1 ORDER BY id DESC")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(["local_owner"], |row| {
            Ok(json!({
                "id": row.get::<_, i64>(0)?,
                "name": row.get::<_, String>(1)?,
            }))
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())
}

fn tool_roadmap_progress(roadmap_id: i64) -> Result<Vec<Value>, String> {
    let conn = open_ro_database()?;
    let mut stmt = conn
        .prepare(
            "SELECT f.label AS section, t.title, t.is_done \
             FROM roadmaps r JOIN timeframes f ON f.roadmap_id = r.id \
             JOIN tasks t ON t.timeframe_id = f.id \
             WHERE r.user_id = ?1 AND r.id = ?2 ORDER BY f.id, t.id",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(rusqlite::params!["local_owner", roadmap_id], |row| {
            Ok(json!({
                "section": row.get::<_, String>(0)?,
                "title": row.get::<_, String>(1)?,
                "is_done": row.get::<_, i64>(2)?,
            }))
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())
}

fn tools_schema() -> Value {
    json!({
        "tools": [
            {
                "name": "roadmap_rules",
                "description": "Get Traqo's instructions for writing an importable study plan.",
                "inputSchema": {
                    "type": "object",
                    "properties": {},
                    "title": "roadmap_rulesArguments"
                },
                "outputSchema": {
                    "type": "object",
                    "properties": { "result": { "type": "string", "title": "Result" } },
                    "required": ["result"],
                    "title": "roadmap_rulesOutput"
                }
            },
            {
                "name": "list_roadmaps",
                "description": "List local roadmap IDs and names.",
                "inputSchema": {
                    "type": "object",
                    "properties": {},
                    "title": "list_roadmapsArguments"
                },
                "outputSchema": {
                    "type": "object",
                    "properties": {
                        "result": {
                            "type": "array",
                            "items": { "type": "object", "additionalProperties": true },
                            "title": "Result"
                        }
                    },
                    "required": ["result"],
                    "title": "list_roadmapsOutput"
                }
            },
            {
                "name": "roadmap_progress",
                "description": "Read sections, task titles and completion for one roadmap.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "roadmap_id": { "type": "integer", "title": "Roadmap Id" }
                    },
                    "required": ["roadmap_id"],
                    "title": "roadmap_progressArguments"
                },
                "outputSchema": {
                    "type": "object",
                    "properties": {
                        "result": {
                            "type": "array",
                            "items": { "type": "object", "additionalProperties": true },
                            "title": "Result"
                        }
                    },
                    "required": ["result"],
                    "title": "roadmap_progressOutput"
                }
            }
        ]
    })
}

fn text_blocks_for_list(items: &[Value]) -> Value {
    Value::Array(
        items
            .iter()
            .map(|item| {
                let text = serde_json::to_string_pretty(item).unwrap_or_else(|_| item.to_string());
                json!({ "type": "text", "text": text })
            })
            .collect(),
    )
}

fn call_tool(params: &Value) -> Value {
    let name = params.get("name").and_then(Value::as_str).unwrap_or("");
    let args = params
        .get("arguments")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();

    let err_result = |msg: String| {
        json!({
            "content": [{ "type": "text", "text": msg }],
            "isError": true
        })
    };

    match name {
        "roadmap_rules" => {
            let text = load_rules();
            json!({
                "content": [{ "type": "text", "text": text }],
                "structuredContent": { "result": text },
                "isError": false
            })
        }
        "list_roadmaps" => match tool_list_roadmaps() {
            Ok(rows) => json!({
                "content": text_blocks_for_list(&rows),
                "structuredContent": { "result": rows },
                "isError": false
            }),
            Err(e) => err_result(e),
        },
        "roadmap_progress" => {
            let Some(rid) = args.get("roadmap_id").and_then(Value::as_i64) else {
                return err_result("Missing or invalid integer argument: roadmap_id".to_string());
            };
            match tool_roadmap_progress(rid) {
                Ok(rows) => json!({
                    "content": text_blocks_for_list(&rows),
                    "structuredContent": { "result": rows },
                    "isError": false
                }),
                Err(e) => err_result(e),
            }
        }
        _ => err_result(format!("Unknown tool: {name}")),
    }
}

fn handle_request(req: &Value) -> Option<Value> {
    let id = req.get("id")?.clone();
    let method = req.get("method").and_then(Value::as_str).unwrap_or("");
    let params = req
        .get("params")
        .cloned()
        .unwrap_or_else(|| Value::Object(Map::new()));

    let response = match method {
        "initialize" => {
            let pv = params
                .get("protocolVersion")
                .and_then(Value::as_str)
                .unwrap_or("2024-11-05");
            json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "protocolVersion": pv,
                    "capabilities": {
                        "experimental": {},
                        "prompts": { "listChanged": false },
                        "resources": { "subscribe": false, "listChanged": false },
                        "tools": { "listChanged": false }
                    },
                    "serverInfo": {
                        "name": "Traqo",
                        "version": env!("CARGO_PKG_VERSION")
                    }
                }
            })
        }
        "ping" => json!({ "jsonrpc": "2.0", "id": id, "result": {} }),
        "tools/list" => json!({ "jsonrpc": "2.0", "id": id, "result": tools_schema() }),
        "tools/call" => json!({ "jsonrpc": "2.0", "id": id, "result": call_tool(&params) }),
        _ => json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": {
                "code": -32601,
                "message": format!("Method not found: {method}")
            }
        }),
    };
    Some(response)
}

fn main() -> io::Result<()> {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());

    for line in stdin.lock().lines() {
        let line = line?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let req: Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(e) => {
                let err = json!({
                    "jsonrpc": "2.0",
                    "id": Value::Null,
                    "error": { "code": -32700, "message": format!("Parse error: {e}") }
                });
                writeln!(out, "{err}")?;
                out.flush()?;
                continue;
            }
        };
        if let Some(resp) = handle_request(&req) {
            writeln!(out, "{resp}")?;
            out.flush()?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_three_read_only_tools() {
        let list = tools_schema();
        let names: Vec<&str> = list["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["name"].as_str().unwrap())
            .collect();
        assert_eq!(
            names,
            vec!["roadmap_rules", "list_roadmaps", "roadmap_progress"]
        );
    }

    #[test]
    fn roadmap_rules_returns_embedded_text() {
        let res = call_tool(&json!({ "name": "roadmap_rules", "arguments": {} }));
        assert_eq!(res["isError"], false);
        assert_eq!(res["structuredContent"]["result"], EMBEDDED_RULES);
        assert!(!EMBEDDED_RULES.is_empty());
    }

    #[test]
    fn notifications_return_none() {
        assert!(handle_request(
            &json!({ "jsonrpc": "2.0", "method": "notifications/initialized" })
        )
        .is_none());
    }
}
