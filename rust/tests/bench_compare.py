"""Apples-to-apples local benchmark: pure Traqo+Pip Python desktop_server.py vs Rust traqo-server.exe."""
from __future__ import annotations

import ctypes
from ctypes import wintypes
import json
import os
from pathlib import Path
import statistics
import subprocess
import sys
import tempfile
import time
import urllib.request

ROOT = Path(__file__).resolve().parents[2]
PY_EXE = Path(os.environ.get("TRAQO_BACKEND_PYTHON", r"E:\Code\models\Projects\Traqu-v2\.venv-desktop\Scripts\python.exe"))
PY_SCRIPT = ROOT / "backend" / "desktop_server.py"
RS_EXE = ROOT / "rust" / "target" / "release" / "traqo-server.exe"
FE_DIR = ROOT / "frontend" / "dist"
TOKEN = "d" * 64
SAMPLE_PLAN = "\n".join(
    ["# Week 1: Benchmark"]
    + [f"## Day {d}\n- Task {d}A\n- Task {d}B" for d in range(1, 21)]
)


class PROCESS_MEMORY_COUNTERS(ctypes.Structure):
    _fields_ = [
        ("cb", wintypes.DWORD), ("PageFaultCount", wintypes.DWORD),
        ("PeakWorkingSetSize", ctypes.c_size_t), ("WorkingSetSize", ctypes.c_size_t),
        ("QuotaPeakPagedPoolUsage", ctypes.c_size_t), ("QuotaPagedPoolUsage", ctypes.c_size_t),
        ("QuotaPeakNonPagedPoolUsage", ctypes.c_size_t), ("QuotaNonPagedPoolUsage", ctypes.c_size_t),
        ("PagefileUsage", ctypes.c_size_t), ("PeakPagefileUsage", ctypes.c_size_t),
    ]


class PROCESSENTRY32W(ctypes.Structure):
    _fields_ = [
        ("dwSize", wintypes.DWORD), ("cntUsage", wintypes.DWORD),
        ("th32ProcessID", wintypes.DWORD), ("th32DefaultHeapID", ctypes.c_size_t),
        ("th32ModuleID", wintypes.DWORD), ("cntThreads", wintypes.DWORD),
        ("th32ParentProcessID", wintypes.DWORD), ("pcPriClassBase", ctypes.c_long),
        ("dwFlags", wintypes.DWORD), ("szExeFile", wintypes.WCHAR * 260),
    ]


def working_set_mb(root_pid: int) -> float:
    k32, psapi = ctypes.windll.kernel32, ctypes.windll.psapi
    snap = k32.CreateToolhelp32Snapshot(0x00000002, 0)
    children: dict[int, list[int]] = {}
    if snap != wintypes.HANDLE(-1).value:
        try:
            pe = PROCESSENTRY32W()
            pe.dwSize = ctypes.sizeof(pe)
            ok = k32.Process32FirstW(snap, ctypes.byref(pe))
            while ok:
                children.setdefault(pe.th32ParentProcessID, []).append(pe.th32ProcessID)
                ok = k32.Process32NextW(snap, ctypes.byref(pe))
        finally:
            k32.CloseHandle(snap)
    total, stack = 0, [root_pid]
    while stack:
        pid = stack.pop()
        stack.extend(children.get(pid, []))
        h = k32.OpenProcess(0x0400 | 0x0010, False, pid)
        if not h:
            continue
        try:
            pmc = PROCESS_MEMORY_COUNTERS()
            pmc.cb = ctypes.sizeof(pmc)
            if psapi.GetProcessMemoryInfo(h, ctypes.byref(pmc), pmc.cb):
                total += pmc.WorkingSetSize
        finally:
            k32.CloseHandle(h)
    return total / (1024 * 1024)


def api(base: str, method: str, path: str, body=None):
    data = json.dumps(body).encode("utf-8") if body is not None else None
    hdrs = {"X-Traqo-Desktop-Token": TOKEN, "X-Local-User-Id": "local_owner"}
    if data is not None:
        hdrs["Content-Type"] = "application/json"
    with urllib.request.urlopen(urllib.request.Request(base + path, data=data, headers=hdrs, method=method), timeout=30) as resp:
        return json.loads(resp.read())


def bench_target(name: str, cmd: list[str], runs: int = 3) -> dict:
    startups, shutdowns, rss_idle, rss_loaded, import_ms = [], [], [], [], []
    for run_idx in range(runs):
        with tempfile.TemporaryDirectory(prefix=f"traqo-bench-{name}-") as tmp:
            env = {**os.environ, "TRAQO_DATA_DIR": tmp, "TRAQO_FRONTEND_DIR": str(FE_DIR), "TRAQO_DESKTOP_TOKEN": TOKEN, "PYTHONUNBUFFERED": "1"}
            t0 = time.perf_counter()
            proc = subprocess.Popen(cmd, cwd=str(ROOT), env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
            try:
                info = json.loads(proc.stdout.readline())
                base = f"http://127.0.0.1:{info['port']}"
                while True:
                    try:
                        if api(base, "GET", "/api/").get("message") == "Welcome to Roadmap Tracer API":
                            break
                    except Exception:
                        time.sleep(0.01)
                startups.append((time.perf_counter() - t0) * 1000.0)
                rss_idle.append(working_set_mb(proc.pid))
                ti = time.perf_counter()
                for i in range(10):
                    api(base, "POST", "/api/roadmaps", {"name": f"Plan {run_idx}-{i}", "text": SAMPLE_PLAN})
                import_ms.append((time.perf_counter() - ti) * 1000.0)
                rss_loaded.append(working_set_mb(proc.pid))
            finally:
                ts = time.perf_counter()
                proc.stdin.close()
                proc.wait(timeout=10)
                shutdowns.append((time.perf_counter() - ts) * 1000.0)
    return {
        "name": name,
        "startup_ms_median": round(statistics.median(startups), 1),
        "shutdown_ms_median": round(statistics.median(shutdowns), 1),
        "rss_idle_mb_median": round(statistics.median(rss_idle), 2),
        "rss_loaded_mb_median": round(statistics.median(rss_loaded), 2),
        "import_10x40tasks_ms_median": round(statistics.median(import_ms), 1),
    }


def main() -> int:
    print(json.dumps({
        "python": bench_target("python", [str(PY_EXE), str(PY_SCRIPT)]),
        "rust_release": bench_target("rust_release", [str(RS_EXE)]),
        "rust_release_binary_mb": round(RS_EXE.stat().st_size / (1024 * 1024), 2),
    }, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
