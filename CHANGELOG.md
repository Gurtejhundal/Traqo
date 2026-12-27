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
- Ported the read-only stdio MCP server (`scripts/traqo_mcp.py`) to a zero-extra-dependency native Rust binary (`traqo-mcp`, `3.14 MB` on Windows x64) verified 9/9 byte-for-byte against `uv run scripts/traqo_mcp.py` (`rust/tests/diff_mcp.py`). `scripts/traqo_mcp.py` remains as reference oracle.
- Added `rust/research/tauri-evaluation.md` (retaining Electron 45.2.1 for v2.0.0 parity) and `rust/research/obligations-report.md` (honest `rust-anything obligations --check` standing: `338` uncovered + `5` unattested families, `0` waived/attested).
- Refreshed README hero/flow/support artwork (wine `#500b1b` accent + Pip/Rust messaging) and captured fresh real packaged `Traqo.exe` v2.0.0 screenshots (`library.png`, `import.png`, `roadmap.png`, `pip-focus.png`, `rulebook.png`) and animated walkthrough (`desktop-demo.gif`) via `scripts/capture-showcase.cjs`, `scripts/render-readme-pillow.cjs`, and `scripts/encode-gifs.py`.
- Updated `.github/workflows/desktop.yml` to build and test the Rust workspace (`cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`, `diff_core.py`, `diff_server.py`, `traqo-mcp` smoke check), generate `SHA256SUMS.txt` and `build-manifest.json`, and package all **5 desktop targets** (Linux x64, Windows x64, Windows ARM64 via `windows-11-arm`, macOS arm64, macOS Intel) without touching `main` or auto-publishing a release.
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
