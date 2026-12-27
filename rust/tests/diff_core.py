"""Differential parity harness: pure Traqo+Pip Python backend vs traqo-diff-cli."""
from __future__ import annotations

import base64
import io
import json
import os
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "backend"))

import db as py_db  # noqa: E402
from docx import Document  # noqa: E402
from main import _extract_docx_text, _normalize_date_range  # noqa: E402
import roadmap_parser  # noqa: E402

DIFF_CLI = Path(
    os.environ.get(
        "TRAQO_TEST_DIFF_CLI",
        str(ROOT / "rust" / "target" / "release" / ("traqo-diff-cli.exe" if sys.platform == "win32" else "traqo-diff-cli")),
    )
)


def call_rust(op: str, payload: dict) -> dict:
    proc = subprocess.run(
        [str(DIFF_CLI)],
        input=json.dumps({"op": op, "payload": payload}),
        text=True,
        encoding="utf-8",
        capture_output=True,
        check=True,
    )
    return json.loads(proc.stdout)


def make_normal_docx() -> bytes:
    doc = Document()
    doc.add_heading("Week 1", level=1)
    doc.add_paragraph("Kickoff checklist")
    tbl = doc.add_table(rows=3, cols=3)
    for i, h in enumerate(["Task", "Status", "Notes"]):
        tbl.cell(0, i).text = h
    tbl.cell(1, 0).text = "Write specs"
    tbl.cell(1, 1).text = "Done"
    tbl.cell(1, 2).text = "Draft v1"
    tbl.cell(2, 0).text = "Build prototype"
    tbl.cell(2, 1).text = "Pending"
    tbl.cell(2, 2).text = "Use Rust"
    buf = io.BytesIO()
    doc.save(buf)
    return buf.getvalue()


def main() -> int:
    cases = []
    samples = [
        ("md_day", "# Week 1: Start\n## Day 1\n- [ ] First task\n- [x] Second task\n[x] Bare checked\n"),
        ("numbered_heading", "Title\n1. Setup Environment\n- Install tools\nTitle\nPage 1 of 3\n- Keep task\n"),
        ("sql_and_percent", "Module 1\n50% done target\nSELECT * FROM users\n- Practice joins\n"),
        ("fence_skip", "Week 1\n```\n- ignored inside fence\n```\n- kept outside\n"),
        ("unicode", "Day 1\n- Café résumé 日本語 🚀\n✓ Checked\n"),
        ("fallback", "Just one sentence. And another one!\nFinal thought"),
        ("empty", "   \r\n\u00a0 "),
        ("json_plain", json.dumps({"tasks": ["Bare item", {"title": "Full", "timeframe": "W1", "timeframe_id": 7, "is_done": "yes", "start_date": "2026-01-01", "end_date": None, "properties": {"k": "v"}, "blocks": [{"type": "NOTE", "data": {"text": "hi"}, "position": 2, "id": 9}]}], "document": [{"type": "heading", "text": "Intro", "level": 9, "page": 1, "section_path": ["A", 2, None]}, {"type": "paragraph", "text": ""}, {"type": "callout", "title": "Tip", "text": "Small steps"}, {"type": "list", "items": ["one", "", 2, True]}, {"type": "table", "headers": ["H1", "H2"], "rows": [["a", "b"], ["", ""]]}, {"type": "unknown", "text": "fallback"}]})),
        ("json_non_str_title", '{"tasks":[{"title":123}]}'),
    ]
    for label, text in samples:
        cases.append((f"parse_tasks.{label}", "parse_tasks", {"text": text}, lambda t=text: roadmap_parser.parse_tasks(t)))
        cases.append((f"parse_roadmap.{label}", "parse_roadmap", {"text": text}, lambda t=text: roadmap_parser.parse_roadmap(t)))
    cases.append(("parse_json_roadmap.rich", "parse_json_roadmap", {"text": samples[7][1]}, lambda: roadmap_parser.parse_json_roadmap(samples[7][1])))
    normal_docx = make_normal_docx()
    cases.append(("extract_docx_text.normal", "extract_docx_text", {"b64": base64.b64encode(normal_docx).decode()}, lambda: _extract_docx_text(normal_docx)))
    cases.append(("extract_docx_text.corrupt", "extract_docx_text", {"b64": base64.b64encode(b"bad").decode()}, lambda: _extract_docx_text(b"bad")))
    for label, s, e in [("ok", "2026-01-01", "2026-02-01"), ("empty", "", None), ("reversed", "2026-03-01", "2026-02-01"), ("bad_fmt", "01-02-2026", None), ("bad_cal", "2026-02-30", None)]:
        cases.append((f"date_range.{label}", "normalize_date_range", {"start_date": s, "end_date": e}, lambda sv=s, ev=e: (lambda r: {"start_date": r[0], "end_date": r[1]})(_normalize_date_range(sv, ev))))
    for label, raw in [("ok", " Note_1-a "), ("bad_start", "1bad"), ("bad_char", "a b")]:
        cases.append((f"block.{label}", "normalize_block_type", {"raw": raw}, lambda r=raw: py_db._normalize_block_type(r)))

    passed = 0
    failures = []
    for name, op, payload, py_fn in cases:
        py_err = None
        py_res = None
        try:
            py_res = py_fn()
        except Exception as exc:
            py_err = str(exc)
        rust_out = call_rust(op, payload)
        if py_err is not None:
            if rust_out["ok"]:
                failures.append((name, f"EXPECTED ERR ({py_err!r}) got OK: {rust_out['result']!r}"))
            else:
                passed += 1
        elif not rust_out["ok"]:
            failures.append((name, f"EXPECTED OK ({py_res!r}) got ERR: {rust_out['error']!r}"))
        elif rust_out["result"] != py_res:
            failures.append((name, f"MISMATCH:\n  PY:   {json.dumps(py_res, ensure_ascii=False, sort_keys=True)}\n  RUST: {json.dumps(rust_out['result'], ensure_ascii=False, sort_keys=True)}"))
        else:
            passed += 1
    print(f"Pure Traqo+Pip differential core parity: {passed}/{len(cases)} passed")
    for name, err in failures:
        print(f"FAIL [{name}]: {err}")
    return 0 if not failures else 1


if __name__ == "__main__":
    raise SystemExit(main())
