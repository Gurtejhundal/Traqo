"""End-to-end HTTP parity & disposable upgrade-migration tests for pure Traqo+Pip traqo-server."""
from __future__ import annotations

import io
import json
import os
from pathlib import Path
import shutil
import sqlite3
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request

ROOT = Path(__file__).resolve().parents[2]
SERVER_EXE = Path(
    os.environ.get(
        "TRAQO_TEST_SERVER_BIN",
        str(ROOT / "rust" / "target" / "release" / ("traqo-server.exe" if sys.platform == "win32" else "traqo-server")),
    )
)
BACKUP_ROOT = Path(r"C:\Users\gurte\Traqu-Backups\2026-12-27_204339")
TOKEN = "c" * 64


def start_server(data_dir: Path):
    env = {
        **os.environ,
        "TRAQO_DATA_DIR": str(data_dir),
        "TRAQO_FRONTEND_DIR": str(ROOT / "frontend" / "dist"),
        "TRAQO_DESKTOP_TOKEN": TOKEN,
    }
    proc = subprocess.Popen(
        [str(SERVER_EXE)],
        cwd=str(ROOT),
        env=env,
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
    )
    info = json.loads(proc.stdout.readline())
    assert info["event"] == "listening"
    return proc, f"http://127.0.0.1:{info['port']}"


def req(base: str, method: str, path: str, body=None, headers=None, raw_bytes=None, content_type=None):
    hdrs = {"X-Traqo-Desktop-Token": TOKEN, "X-Local-User-Id": "local_owner"}
    if headers:
        hdrs.update(headers)
    data = None
    if raw_bytes is not None:
        data = raw_bytes
        if content_type:
            hdrs["Content-Type"] = content_type
    elif body is not None:
        data = json.dumps(body).encode("utf-8")
        hdrs["Content-Type"] = "application/json"
    r = urllib.request.Request(base + path, data=data, headers=hdrs, method=method)
    try:
        with urllib.request.urlopen(r, timeout=15) as resp:
            raw = resp.read()
            ctype = resp.headers.get("Content-Type", "")
            return resp.status, json.loads(raw) if "application/json" in ctype else raw.decode("utf-8", "replace")
    except urllib.error.HTTPError as e:
        raw = e.read()
        ctype = e.headers.get("Content-Type", "")
        return e.code, json.loads(raw) if "application/json" in ctype else raw.decode("utf-8", "replace")


def stop_server(proc) -> float:
    if proc.poll() is None:
        t0 = time.perf_counter()
        proc.stdin.close()
        proc.wait(timeout=10)
        return (time.perf_counter() - t0) * 1000.0
    return 0.0


def test_api_contract():
    with tempfile.TemporaryDirectory(prefix="traqo-pure-rs-") as tmp:
        t0 = time.perf_counter()
        proc, base = start_server(Path(tmp) / "data")
        startup_ms = (time.perf_counter() - t0) * 1000.0
        try:
            st, b = req(base, "GET", "/api/", headers={"X-Traqo-Desktop-Token": "wrong"})
            assert st == 401 and b == {"detail": "Desktop session required."}, (st, b)
            st, b = req(base, "GET", "/api/")
            assert st == 200 and b == {"message": "Welcome to Roadmap Tracer API"}, (st, b)

            # Create roadmap + verify pure export shape (no revision/version fields).
            st, created = req(base, "POST", "/api/roadmaps", {"name": "Pip Plan", "text": "Day 1\n- Read chapter\n- Review notes\nDay 2\n- Take quiz"})
            assert st == 200 and created["tasks"] == 3, created
            rid = created["id"]

            st, exp = req(base, "GET", f"/api/roadmaps/{rid}/export")
            assert st == 200 and set(exp.keys()) == {"name", "tasks", "document"}, exp
            assert "revision" not in exp and "id" not in exp["tasks"][0], exp

            # Owner isolation via X-Local-User-Id
            st, other = req(base, "GET", "/api/roadmaps", headers={"X-Local-User-Id": "someone_else"})
            assert st == 200 and other == [], other

            # Issue #8 reorder with NULL-position append
            st, tasks = req(base, "GET", f"/api/roadmaps/{rid}/tasks")
            t1, t2, other_day = tasks[0], tasks[1], tasks[2]
            day = t1["timeframe_id"]
            st, _ = req(base, "PUT", f"/api/tasks/{t2['id']}/status", {"is_done": True})
            assert st == 200
            st, _ = req(base, "PUT", f"/api/timeframes/{day}/tasks/order", [t2["id"], t1["id"]], headers={"X-Local-User-Id": "other"})
            assert st == 404
            st, _ = req(base, "PUT", f"/api/timeframes/{day}/tasks/order", [t1["id"], other_day["id"]])
            assert st == 409
            st, _ = req(base, "PUT", f"/api/timeframes/{day}/tasks/order", [t2["id"], t1["id"]])
            assert st == 200
            st, added = req(base, "POST", "/api/tasks", {"roadmap_id": rid, "timeframe_id": day, "title": "Recap"})
            assert st == 200
            st, after = req(base, "GET", f"/api/roadmaps/{rid}/tasks")
            assert [t["id"] for t in after] == [t2["id"], t1["id"], added["id"], other_day["id"]], after
            assert after[0]["is_done"] is True

            # Blocks CRUD + bulk
            st, blk = req(base, "POST", f"/api/tasks/{t1['id']}/blocks", {"type": "note", "data": {"text": "Pip notes"}})
            assert st == 201 and blk["position"] == 0
            st, patched = req(base, "PATCH", f"/api/task-blocks/{blk['id']}", {"data": {"text": "Edited"}})
            assert st == 200 and patched["data"]["text"] == "Edited"
            st, bulk = req(base, "POST", "/api/task-blocks/bulk", {"task_ids": [t1["id"], t2["id"]], "type": "bookmark", "data": {"bookmarked": True}})
            assert st == 201 and len(bulk["blocks"]) == 2
            st, _ = req(base, "DELETE", f"/api/task-blocks/{blk['id']}")
            assert st == 200

            # Raw PUT update (no revision required in pure Traqo)
            st, _ = req(base, "PUT", f"/api/roadmaps/{rid}", {"text": "Day 1\n- Read chapter\n- Review notes\n- Extra"})
            assert st == 200

            # Multipart PDF upload via pdf_cli.py / traqu-pdf-helper bridge
            try:
                from reportlab.pdfgen import canvas as pdf_canvas
                pdf_buf = io.BytesIO()
                c = pdf_canvas.Canvas(pdf_buf)
                c.drawString(72, 740, "Day 1")
                c.drawString(72, 700, "[ ] Verify PDF upload")
                c.drawString(72, 660, "[x] Verify persistence")
                c.save()
                boundary = "----TraqoPureBoundary"
                body = (
                    f"--{boundary}\r\n"
                    'Content-Disposition: form-data; name="name"\r\n\r\nPDF Test Plan\r\n'
                    f"--{boundary}\r\n"
                    'Content-Disposition: form-data; name="file"; filename="plan.pdf"\r\n'
                    "Content-Type: application/pdf\r\n\r\n"
                ).encode("utf-8") + pdf_buf.getvalue() + f"\r\n--{boundary}--\r\n".encode("utf-8")
                st, imp = req(base, "POST", "/api/roadmaps/import-file", raw_bytes=body, content_type=f"multipart/form-data; boundary={boundary}")
                assert st == 200 and imp["document_elements"] >= 1, (st, imp)
                print(f"  PDF multipart import-file PASSED (tasks={imp['tasks']}, elements={imp['document_elements']})")
            except ImportError:
                print("  SKIP PDF upload check (reportlab absent)")

            # Pip static assets served cleanly + SPA fallback
            st, wav_or_err = req(base, "GET", "/pip/chirp.wav", headers={"X-Traqo-Desktop-Token": ""})
            assert st == 200, st
            st, html = req(base, "GET", "/roadmap/1", headers={"X-Traqo-Desktop-Token": ""})
            assert st == 200 and "<html" in html.lower(), st

            st, _ = req(base, "DELETE", f"/api/roadmaps/{rid}")
            assert st == 200

            # Dated roadmaps + one-time carry-over review contract (v2.1.0)
            st, dated = req(
                base,
                "POST",
                "/api/roadmaps",
                {
                    "name": "Dated Parity Plan",
                    "text": "Day 1 2026-12-26\n- Read notes\n- Skip this\nDay 3 2026-12-28\n- Next lesson",
                },
            )
            assert st == 200 and dated["tasks"] == 3, dated
            drid = dated["id"]
            st, dtasks = req(base, "GET", f"/api/roadmaps/{drid}/tasks")
            assert st == 200 and len(dtasks) == 3
            first, second, future = dtasks
            assert first["scheduled_date"] == "2026-12-26", first
            assert first["carry_reviewed"] is False and first["carried_from"] is None
            payload = {
                "today": "2026-12-27",
                "destination": "2026-12-27",
                "reviewed": [first["id"], second["id"]],
                "selected": [first["id"]],
            }
            review_path = f"/api/roadmaps/{drid}/carry-review"
            st, _ = req(base, "POST", review_path, payload, headers={"X-Local-User-Id": "other"})
            assert st == 404, st
            st, _ = req(base, "POST", review_path, {**payload, "destination": "2026-12-26"})
            assert st == 400, st
            st, _ = req(base, "POST", review_path, payload)
            assert st == 200, st
            st, after_rows = req(base, "GET", f"/api/roadmaps/{drid}/tasks")
            rows = {t["id"]: t for t in after_rows}
            assert rows[first["id"]]["carried_from"] == "2026-12-26"
            assert rows[first["id"]]["scheduled_date"] == "2026-12-27"
            assert rows[first["id"]]["carry_reviewed"] is True
            assert rows[second["id"]]["carry_reviewed"] is True
            assert rows[second["id"]]["scheduled_date"] == "2026-12-26"
            assert rows[future["id"]] == future
            st, _ = req(base, "POST", review_path, payload)
            assert st == 409, st
            st, _ = req(base, "DELETE", f"/api/roadmaps/{drid}")
            assert st == 200

            print(f"Pure Traqo+Pip API contract PASSED (startup={startup_ms:.1f}ms, shutdown={stop_server(proc):.1f}ms)")
        finally:
            stop_server(proc)


def test_migration(label: str, src_db: Path):
    if not src_db.is_file():
        print(f"SKIP migration [{label}]")
        return
    with tempfile.TemporaryDirectory(prefix=f"traqo-mig-{label}-") as tmp:
        data_dir = Path(tmp) / "data"
        data_dir.mkdir()
        dst = data_dir / "roadmap.db"
        shutil.copy2(src_db, dst)

        def counts(p: Path):
            con = sqlite3.connect(p)
            cur = con.cursor()
            out = {t: cur.execute(f"SELECT COUNT(*) FROM {t}").fetchone()[0] for t in ("roadmaps", "timeframes", "tasks", "task_blocks")}
            con.close()
            return out

        before = counts(dst)
        proc, base = start_server(data_dir)
        try:
            st, _ = req(base, "GET", "/api/")
            assert st == 200
            after = counts(dst)
            con = sqlite3.connect(dst)
            ic = con.execute("PRAGMA integrity_check").fetchone()[0]
            con.close()
            assert ic == "ok"
            for t in ("roadmaps", "timeframes", "tasks"):
                assert before[t] == after[t], (t, before[t], after[t])
            backups = list((data_dir / "backups").glob("roadmap-*.db"))
            assert len(backups) == 1
            print(f"Pure migration [{label}] PASSED: before={before} after={after} integrity=ok")
        finally:
            stop_server(proc)


def test_v200_upgrade():
    with tempfile.TemporaryDirectory(prefix="traqo-v200-upgrade-") as tmp:
        data_dir = Path(tmp) / "data"
        data_dir.mkdir()
        db_path = data_dir / "roadmap.db"
        con = sqlite3.connect(db_path)
        con.executescript(
            """
            CREATE TABLE roadmaps (id INTEGER PRIMARY KEY, user_id VARCHAR(200) NOT NULL, name VARCHAR(200) NOT NULL, raw_text TEXT NOT NULL, document_json TEXT NOT NULL, created_at VARCHAR NOT NULL);
            CREATE TABLE timeframes (id INTEGER PRIMARY KEY, roadmap_id INTEGER NOT NULL, label VARCHAR(500) NOT NULL, granularity VARCHAR(40) NOT NULL, start_date VARCHAR, end_date VARCHAR);
            CREATE TABLE tasks (id INTEGER PRIMARY KEY, timeframe_id INTEGER NOT NULL, position INTEGER, title TEXT NOT NULL, details VARCHAR, is_done BOOLEAN NOT NULL, properties_json TEXT NOT NULL, created_at VARCHAR NOT NULL);
            CREATE TABLE task_blocks (id INTEGER PRIMARY KEY, task_id INTEGER NOT NULL, type VARCHAR(40) NOT NULL, data_json TEXT NOT NULL, position INTEGER NOT NULL, created_at VARCHAR NOT NULL, updated_at VARCHAR NOT NULL);
            INSERT INTO roadmaps VALUES (1, 'local_owner', 'Upgraded v2 Plan', '', '[]', '2026-12-27T00:00:00');
            INSERT INTO timeframes VALUES (10, 1, 'Day 1 2026-12-26', 'day', NULL, NULL);
            INSERT INTO tasks VALUES (100, 10, 1, 'Task B', NULL, 0, '{}', '2026-12-27T00:00:00');
            INSERT INTO tasks VALUES (101, 10, 0, 'Task A', NULL, 1, '{}', '2026-12-27T00:00:00');
            INSERT INTO task_blocks VALUES (200, 100, 'note', '{"text":"Legacy note"}', 0, '2026-12-27T00:00:00', '2026-12-27T00:00:00');
            """
        )
        con.commit()
        con.close()

        proc, base = start_server(data_dir)
        try:
            st, tasks = req(base, "GET", "/api/roadmaps/1/tasks")
            assert st == 200 and [t["id"] for t in tasks] == [101, 100], tasks
            assert tasks[1]["blocks"][0]["data"]["text"] == "Legacy note"
            assert tasks[1]["scheduled_date"] == "2026-12-26"
            assert tasks[1]["carry_reviewed"] is False and tasks[1]["carried_from"] is None
            backups = list((data_dir / "backups").glob("roadmap-*.db"))
            assert len(backups) == 1
            print("Synthetic v2.0.0 -> v2.1.0 SQLite upgrade PASSED")
        finally:
            stop_server(proc)


def main() -> int:
    test_api_contract()
    test_v200_upgrade()
    test_migration("appdata-Traqo", BACKUP_ROOT / "appdata-Traqo" / "roadmap.db")
    test_migration("legacy-371-roadmaps", BACKUP_ROOT / "repo-backend-roadmap.db")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
