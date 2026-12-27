use crate::models::ValidationError;
use quick_xml::events::Event;
use quick_xml::Reader;
use regex::Regex;
use std::io::{Cursor, Read};
use std::sync::OnceLock;
use zip::ZipArchive;

fn non_alnum_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"[^a-z0-9]+").unwrap())
}

#[derive(Debug, Clone)]
enum BodyItem {
    Paragraph(String),
    Table(Vec<TableRow>),
}

#[derive(Debug, Clone)]
struct TableRow {
    is_header: bool,
    cells: Vec<String>,
}

fn read_zip_entry(archive: &mut ZipArchive<Cursor<&[u8]>>, name: &str) -> Option<String> {
    let file = archive.by_name(name).ok()?;
    let mut buf = Vec::new();
    file.take(32 * 1024 * 1024).read_to_end(&mut buf).ok()?;
    String::from_utf8(buf).ok()
}

fn parse_docx_body(content: &[u8]) -> Result<Vec<BodyItem>, ValidationError> {
    let err =
        || ValidationError::BadRequest("Could not read text from this DOCX file.".to_string());
    let mut archive = ZipArchive::new(Cursor::new(content)).map_err(|_| err())?;
    let doc_xml = read_zip_entry(&mut archive, "word/document.xml").ok_or_else(err)?;

    let mut reader = Reader::from_str(&doc_xml);
    let mut items = Vec::new();
    let mut in_body = false;
    let mut tbl_depth: usize = 0;
    let mut cur_rows: Vec<TableRow> = Vec::new();
    let mut cur_row: Option<TableRow> = None;
    let mut cur_cell: Option<Vec<String>> = None;
    let mut cur_para: Option<String> = None;
    let mut in_text = false;

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => match e.local_name().as_ref() {
                b"body" => in_body = true,
                b"tbl" if in_body => {
                    tbl_depth += 1;
                    if tbl_depth == 1 {
                        cur_rows.clear();
                    }
                }
                b"tr" if tbl_depth == 1 => {
                    cur_row = Some(TableRow {
                        is_header: false,
                        cells: Vec::new(),
                    });
                }
                b"tblHeader" if tbl_depth == 1 => {
                    if let Some(r) = cur_row.as_mut() {
                        r.is_header = true;
                    }
                }
                b"tc" if tbl_depth == 1 => cur_cell = Some(Vec::new()),
                b"p" if in_body => cur_para = Some(String::new()),
                b"t" if cur_para.is_some() => in_text = true,
                _ => {}
            },
            Ok(Event::Empty(e)) => match e.local_name().as_ref() {
                b"tblHeader" if tbl_depth == 1 => {
                    if let Some(r) = cur_row.as_mut() {
                        r.is_header = true;
                    }
                }
                b"br" | b"cr" => {
                    if let Some(text) = cur_para.as_mut() {
                        text.push('\n');
                    }
                }
                b"tab" => {
                    if let Some(text) = cur_para.as_mut() {
                        text.push('\t');
                    }
                }
                _ => {}
            },
            Ok(Event::Text(t)) if in_text => {
                if let Some(text) = cur_para.as_mut() {
                    if let Ok(unescaped) = t.unescape() {
                        text.push_str(&unescaped);
                    }
                }
            }
            Ok(Event::End(e)) => match e.local_name().as_ref() {
                b"t" => in_text = false,
                b"p" if in_body => {
                    if let Some(text) = cur_para.take() {
                        if let Some(cell_paras) = cur_cell.as_mut() {
                            cell_paras.push(text);
                        } else if tbl_depth == 0 {
                            items.push(BodyItem::Paragraph(text));
                        }
                    }
                }
                b"tc" if tbl_depth == 1 => {
                    if let Some(cell_paras) = cur_cell.take() {
                        if let Some(r) = cur_row.as_mut() {
                            r.cells.push(cell_paras.join("\n"));
                        }
                    }
                }
                b"tr" if tbl_depth == 1 => {
                    if let Some(r) = cur_row.take() {
                        cur_rows.push(r);
                    }
                }
                b"tbl" if in_body => {
                    if tbl_depth == 1 {
                        items.push(BodyItem::Table(std::mem::take(&mut cur_rows)));
                    }
                    tbl_depth = tbl_depth.saturating_sub(1);
                }
                b"body" => in_body = false,
                _ => {}
            },
            Ok(Event::Eof) => break,
            Err(_) => return Err(err()),
            _ => {}
        }
    }

    Ok(items)
}

fn is_docx_table_header(row: &TableRow, cells: &[String], row_index: usize) -> bool {
    if row.is_header {
        return true;
    }
    if row_index != 0 || cells.len() < 2 {
        return false;
    }
    let header_labels = [
        "action",
        "assignee",
        "category",
        "completed",
        "deadline",
        "description",
        "done",
        "due",
        "due date",
        "item",
        "notes",
        "owner",
        "priority",
        "problem",
        "problem name",
        "section",
        "status",
        "task",
        "task name",
        "title",
        "topic",
    ];
    let task_labels = [
        "action",
        "description",
        "item",
        "problem",
        "problem name",
        "task",
        "task name",
        "title",
    ];
    let labels: Vec<String> = cells
        .iter()
        .map(|c| {
            non_alnum_re()
                .replace_all(&c.to_ascii_lowercase(), " ")
                .trim()
                .to_string()
        })
        .collect();
    let recognized = labels
        .iter()
        .filter(|l| header_labels.contains(&l.as_str()))
        .count();
    recognized >= 2 || (task_labels.contains(&labels[0].as_str()) && recognized >= 1)
}

/// Exact port of `backend/main.py::_extract_docx_text` (pure Traqo).
pub fn extract_docx_text(content: &[u8]) -> Result<String, ValidationError> {
    let items = parse_docx_body(content)?;
    let mut blocks = Vec::new();
    for item in items {
        match item {
            BodyItem::Paragraph(text) => {
                let t = text.trim();
                if !t.is_empty() {
                    blocks.push(t.to_string());
                }
            }
            BodyItem::Table(rows) => {
                for (row_index, row) in rows.iter().enumerate() {
                    let cells: Vec<String> = row
                        .cells
                        .iter()
                        .map(|c| c.trim().replace('\n', " "))
                        .filter(|c| !c.is_empty())
                        .collect();
                    if !cells.is_empty() && !is_docx_table_header(row, &cells, row_index) {
                        blocks.push(cells.join(" | "));
                    }
                }
            }
        }
    }
    let text = blocks.join("\n");
    if text.trim().is_empty() {
        return Err(ValidationError::BadRequest(
            "No readable text was found in this DOCX file.".to_string(),
        ));
    }
    Ok(text)
}
