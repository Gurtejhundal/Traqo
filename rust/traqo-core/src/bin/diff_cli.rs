use base64::Engine;
use serde_json::{json, Value};
use std::io::{self, Read};
use traqo_core::docx_importer::extract_docx_text;
use traqo_core::models::{normalize_block_type, normalize_date_range};
use traqo_core::roadmap_parser::{
    parse_json_roadmap, parse_roadmap, parse_tasks, sanitize_document_elements,
};

fn run(op: &str, payload: &Value) -> Result<Value, String> {
    match op {
        "parse_tasks" => Ok(Value::Array(parse_tasks(
            payload["text"].as_str().unwrap_or(""),
        ))),
        "parse_roadmap" => Ok(Value::Array(parse_roadmap(
            payload["text"].as_str().unwrap_or(""),
        ))),
        "parse_json_roadmap" => {
            Ok(parse_json_roadmap(payload["text"].as_str().unwrap_or("")).unwrap_or(Value::Null))
        }
        "sanitize_document" => Ok(Value::Array(sanitize_document_elements(
            payload.get("elements").unwrap_or(&Value::Null),
        ))),
        "extract_docx_text" => {
            let b64 = payload["b64"].as_str().unwrap_or("");
            let raw = base64::engine::general_purpose::STANDARD
                .decode(b64)
                .map_err(|e| e.to_string())?;
            extract_docx_text(&raw)
                .map(Value::String)
                .map_err(|e| e.to_string())
        }
        "normalize_date_range" => {
            let s = payload.get("start_date").and_then(Value::as_str);
            let e = payload.get("end_date").and_then(Value::as_str);
            let (ns, ne) = normalize_date_range(s, e).map_err(|err| err.to_string())?;
            Ok(json!({ "start_date": ns, "end_date": ne }))
        }
        "normalize_block_type" => normalize_block_type(payload["raw"].as_str().unwrap_or(""))
            .map(Value::String)
            .map_err(|err| err.to_string()),
        other => Err(format!("Unknown op: {other}")),
    }
}

fn main() {
    let mut input = String::new();
    if let Err(e) = io::stdin().read_to_string(&mut input) {
        eprintln!("stdin read error: {e}");
        std::process::exit(2);
    }
    let req: Value = match serde_json::from_str(&input) {
        Ok(v) => v,
        Err(e) => {
            println!(
                "{}",
                json!({ "ok": false, "error": format!("bad json: {e}") })
            );
            std::process::exit(1);
        }
    };
    let op = req["op"].as_str().unwrap_or("");
    let payload = req.get("payload").unwrap_or(&Value::Null);
    match run(op, payload) {
        Ok(val) => println!("{}", json!({ "ok": true, "result": val })),
        Err(err) => println!("{}", json!({ "ok": false, "error": err })),
    }
}
