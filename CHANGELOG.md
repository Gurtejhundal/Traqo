# Changelog

All notable changes to Traqo Desktop are documented here.

## 2.0.0 — Internal Rust Engine Migration (Pure Traqo + Pip)

### Changed
- Replaced the desktop Python HTTP/API/SQLite runtime (`backend/desktop_server.py` + FastAPI/SQLAlchemy) with a native Rust server (`traqo-server`, 129 locked crates, stripped release binary `7.76 MB` on Windows x64) built with `axum`, `tokio`, and bundled `rusqlite`.
- Measured locally on Windows x64 (3-run median, Python 3.12.16 vs stripped release `traqo-server.exe`):
  - Startup readiness: `943.5 ms` → `61.8 ms`
  - Graceful stdin-EOF shutdown: `299.8 ms` → `3.5 ms`
  - Idle working-set RSS: `75.32 MB` → `7.85 MB`
  - Loaded working-set RSS (after 10×40-task imports): `76.39 MB` → `10.35 MB`
  - 10×40-task import latency: `409.4 ms` → `144.7 ms`
- Layout-aware PDF import (`pdfplumber` / `pypdfium2`) is preserved via a focused `traqu-pdf-helper` sidecar (`backend/pdf_cli.py`) invoked over UTF-8 stdin/stdout JSON so document fidelity stays identical.
- Added `TRAQO_RUST_BACKEND_BIN` support in `desktop/backend.cjs` for testing source Electron builds against a compiled `traqo-server` binary.
- Updated `.github/workflows/desktop.yml` to build and test the Rust workspace (`cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`, `diff_core.py`, `diff_server.py`) before packaging installers on Linux x64, Windows x64, macOS arm64, and macOS Intel.
- Bumped package version to `2.0.0` while preserving `name: "traqo-desktop"`, `appId: "io.github.gurtejhundal.traqo"`, `productName: "Traqo"`, `artifactName: "Traqo-${version}-${os}-${arch}.${ext}"`, and `%APPDATA%\Traqo` user-data paths.

### Preserved Unchanged
- Exact `Traqo + Pip` UI, wine `#500b1b` companion aesthetic, Pip moods/sounds (`chirp.wav`, `trill.wav`, `yowl.wav`), focus timer, doomscroll detection, `browser-pip` extension, AI Rulebook, `scripts/traqo_mcp.py`, Electron 45 shell, 4-table SQLite schema, 24 HTTP routes, and owner-header isolation (`X-Local-User-Id` / `X-Clerk-User-Id` / `"public_user"`).
- Issue `#8` task reordering (`PUT /api/timeframes/{timeframe_id}/tasks/order` with nullable `tasks.position` append semantics).
- Daily pre-startup SQLite backup snapshots under `<dataDir>/backups/roadmap-YYYY-MM-DD.db`.

### Known Limits & Rollback
- Desktop installers are unsigned until code-signing and notarization credentials are configured.
- PDF layout extraction still ships Python `pdfplumber`/`pypdfium2` in the `traqu-pdf-helper` sidecar; scanned PDFs still require OCR before import.
- `scripts/traqo_mcp.py` remains Python and declares `mcp>=1.20,<2` (run via `uv run scripts/traqo_mcp.py`; `mcp 2.x` removes `mcp.server.fastmcp`).
- Cross-platform binaries (Linux x64, macOS arm64, macOS Intel) require their native GitHub Actions runners; only Windows x64 was built and verified locally.
- **Rollback:** Quit Traqo, restore the pre-upgrade `roadmap.db` from `<dataDir>/backups/` (or an external backup), and run the previous `Traqo` build against the unchanged 4-table SQLite schema.
