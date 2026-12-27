"""Differential stdio JSON-RPC parity test: scripts/traqo_mcp.py vs Rust traqo-mcp."""
from __future__ import annotations

import json
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
PY_MCP = ROOT / "scripts" / "traqo_mcp.py"
RS_MCP = Path(
    os.environ.get(
        "TRAQO_TEST_MCP_BIN",
        str(ROOT / "rust" / "target" / "release" / ("traqo-mcp.exe" if sys.platform == "win32" else "traqo-mcp")),
    )
)


def seed_db(db_path: Path) -> None:
    con = sqlite3.connect(db_path)
    con.executescript(
        """
        CREATE TABLE roadmaps (id INTEGER PRIMARY KEY, user_id TEXT NOT NULL, name TEXT NOT NULL, document_json TEXT);
        CREATE TABLE timeframes (id INTEGER PRIMARY KEY, roadmap_id INTEGER NOT NULL, label TEXT NOT NULL, start_date TEXT, end_date TEXT);
        CREATE TABLE tasks (id INTEGER PRIMARY KEY, roadmap_id INTEGER NOT NULL, timeframe_id INTEGER NOT NULL, title TEXT NOT NULL, is_done INTEGER NOT NULL DEFAULT 0, properties_json TEXT, position INTEGER);
        INSERT INTO roadmaps (id, user_id, name) VALUES
          (1, 'local_owner', 'Alpha Plan'),
          (2, 'local_owner', 'Beta Plan · 日本語'),
          (3, 'someone_else', 'Private Plan');
        INSERT INTO timeframes (id, roadmap_id, label) VALUES
          (10, 1, 'Week 1'),
          (11, 1, 'Week 2'),
          (20, 2, 'Day 1'),
          (30, 3, 'Secret Day');
        INSERT INTO tasks (id, roadmap_id, timeframe_id, title, is_done, position) VALUES
          (100, 1, 10, 'Read notes', 1, 0),
          (101, 1, 10, 'Practice quiz', 0, 1),
          (102, 1, 11, 'Build project', 0, 0),
          (200, 2, 20, 'Verify Unicode ✓', 1, 0),
          (300, 3, 30, 'Hidden task', 0, 0);
        """
    )
    con.close()


def run_session(cmd: list[str], data_dir: Path) -> list[dict]:
    env = {**os.environ, "TRAQO_DATA_DIR": str(data_dir)}
    proc = subprocess.Popen(
        cmd,
        cwd=str(ROOT),
        env=env,
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        encoding="utf-8",
    )
    try:
        def rpc(msg: dict):
            proc.stdin.write(json.dumps(msg) + "\n")
            proc.stdin.flush()
            if "id" in msg:
                line = proc.stdout.readline()
                assert line, f"EOF waiting for reply to {msg}"
                return json.loads(line)
            return None

        r_init = rpc(
            {
                "jsonrpc": "2.0",
                "id": 1,
                "method": "initialize",
                "params": {
                    "protocolVersion": "2024-11-05",
                    "capabilities": {},
                    "clientInfo": {"name": "diff-mcp", "version": "1.0"},
                },
            }
        )
        rpc({"jsonrpc": "2.0", "method": "notifications/initialized"})
        r_list = rpc({"jsonrpc": "2.0", "id": 2, "method": "tools/list"})
        r_rules = rpc({"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {"name": "roadmap_rules", "arguments": {}}})
        r_rms = rpc({"jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": {"name": "list_roadmaps", "arguments": {}}})
        r_prog1 = rpc({"jsonrpc": "2.0", "id": 5, "method": "tools/call", "params": {"name": "roadmap_progress", "arguments": {"roadmap_id": 1}}})
        r_prog2 = rpc({"jsonrpc": "2.0", "id": 6, "method": "tools/call", "params": {"name": "roadmap_progress", "arguments": {"roadmap_id": 2}}})
        r_prog3 = rpc({"jsonrpc": "2.0", "id": 7, "method": "tools/call", "params": {"name": "roadmap_progress", "arguments": {"roadmap_id": 3}}})
        r_prog99 = rpc({"jsonrpc": "2.0", "id": 8, "method": "tools/call", "params": {"name": "roadmap_progress", "arguments": {"roadmap_id": 99}}})
        r_unk = rpc({"jsonrpc": "2.0", "id": 9, "method": "tools/call", "params": {"name": "nope", "arguments": {}}})
        return [r_init, r_list, r_rules, r_rms, r_prog1, r_prog2, r_prog3, r_prog99, r_unk]
    finally:
        if proc.stdin:
            proc.stdin.close()
        proc.wait(timeout=15)


def main() -> int:
    rust_only = "--rust-only" in sys.argv[1:]
    with tempfile.TemporaryDirectory(prefix="traqo-mcp-diff-") as td:
        data_dir = Path(td)
        seed_db(data_dir / "roadmap.db")
        rs_res = run_session([str(RS_MCP)], data_dir)

        assert rs_res[0]["result"]["serverInfo"]["name"] == "Traqo"
        rs_tools = {t["name"]: t["description"] for t in rs_res[1]["result"]["tools"]}
        assert set(rs_tools.keys()) == {"roadmap_rules", "list_roadmaps", "roadmap_progress"}, rs_tools
        assert rs_res[2]["result"]["isError"] is False and len(rs_res[2]["result"]["content"][0]["text"]) > 200
        assert rs_res[3]["result"]["structuredContent"] == {"result": [{"id": 2, "name": "Beta Plan · 日本語"}, {"id": 1, "name": "Alpha Plan"}]}
        assert len(rs_res[4]["result"]["structuredContent"]["result"]) == 3
        assert rs_res[5]["result"]["structuredContent"]["result"] == [{"section": "Day 1", "title": "Verify Unicode ✓", "is_done": 1}]
        assert rs_res[6]["result"]["structuredContent"]["result"] == []
        assert rs_res[7]["result"]["structuredContent"]["result"] == []
        assert rs_res[8]["result"]["isError"] is True
        if rust_only:
            print("diff_mcp (--rust-only) PASSED: 9/9 JSON-RPC checks passed")
            return 0

        py_res = run_session(["uv", "run", str(PY_MCP)], data_dir)
        assert py_res[0]["result"]["serverInfo"]["name"] == "Traqo"
        assert py_res[0]["result"]["protocolVersion"] == rs_res[0]["result"]["protocolVersion"]
        py_tools = {t["name"]: t["description"] for t in py_res[1]["result"]["tools"]}
        assert py_tools == rs_tools, (py_tools, rs_tools)

        for idx, label in [
            (2, "roadmap_rules"),
            (3, "list_roadmaps"),
            (4, "roadmap_progress(1)"),
            (5, "roadmap_progress(2 unicode)"),
            (6, "roadmap_progress(3 other owner)"),
            (7, "roadmap_progress(99 missing)"),
        ]:
            assert py_res[idx]["result"]["isError"] == rs_res[idx]["result"]["isError"] is False, (label, py_res[idx], rs_res[idx])
            assert py_res[idx]["result"]["structuredContent"] == rs_res[idx]["result"]["structuredContent"], (
                label,
                py_res[idx]["result"]["structuredContent"],
                rs_res[idx]["result"]["structuredContent"],
            )
            assert py_res[idx]["result"]["content"] == rs_res[idx]["result"]["content"], (
                label,
                py_res[idx]["result"]["content"],
                rs_res[idx]["result"]["content"],
            )

        assert py_res[8]["result"]["isError"] is True and rs_res[8]["result"]["isError"] is True
        print("diff_mcp PASSED: 9/9 JSON-RPC checks matched scripts/traqo_mcp.py identically")
        return 0


if __name__ == "__main__":
    raise SystemExit(main())
