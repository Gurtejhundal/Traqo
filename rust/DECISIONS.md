# Traqo v2.0 Rust Migration — Architecture Decision Records

## ADR-001: Baseline Selection and Backup Safety
Status: accepted
- Active target baseline: exact local `Traqo + Pip` checkout at `E:\Code\models\Projects\Traqu` (base commit `1210c37b375d4f0595015597d6b14ac4fdf00629` + 14 modified tracked files + 22 untracked Pip/MCP/browser-extension files, verified 36/36 SHA-256 identical).
- **Explicit exclusion:** Do NOT mix in `origin/main` (`259c33dc`, Traqu 1.8.2, Qu, Profile Studio, onboarding, reminders, recovery, Android, or website). Only the `#8` task reordering contract (`PUT /api/timeframes/{timeframe_id}/tasks/order` + nullable `tasks.position`) is implemented in the backend to match the local `Traqo + Pip` checkout.
- Dedicated migration worktree/branch: `E:\Code\models\Projects\Traqo-v2-pure` on `feat/traqo-pip-rust-v2`.
- Untouched originals: `E:\Code\models\Projects\Traqu`, `E:\Code\models\Projects\Traqu-order8`, `C:\Users\gurte\AppData\Roaming\Traqo`, and GitHub `main`.
- Verified external backups (owner-only ACLs):
  - `C:\Users\gurte\Traqu-Backups\2026-12-27_204339` (full working-tree copy, `traqu-all-refs.bundle`, online SQLite snapshots of `appdata-Traqo\roadmap.db` and `repo-backend-roadmap.db`, verified restore copy).
  - `C:\Users\gurte\Traqu-Backups\rust-work_2026-12-27_211645` (backup of earlier Rust migration attempt).

## ADR-002: Migration Tooling Pin
Status: accepted
- Tool: `erkamyaman/rust-anything` pinned to `v6.4.1` (tag SHA `0247141d8c6c628933e0e2b2860735b1c685fb49`, MIT).
- Binary: `C:\Users\gurte\.local\bin\rust-anything.exe`.
- Local host toolchains: `rustc`/`cargo` `1.101.0` (`stable-x86_64-pc-windows-gnu` with `rustfmt` and `clippy`, WinLibs MinGW-w64 `gcc`), `node v24.22.1`, `git 2.56.1`, Python `3.12.16` (shared venv at `E:\Code\models\Projects\Traqu-v2\.venv-desktop`), `uv`. MSVC Build Tools (`cl.exe`) and `ffmpeg` are not installed locally.
- Honest `rust-anything obligations` status on `backend/`: exited `1` with `343` obligations blocking `app lift` (`338` without unit-level recorded cases under `rust/`, plus `5` families partial/unknown). None waived or attested; differential Python-vs-Rust tests verify the ported surface directly.

## ADR-003: Preserve Exact Product Experience, Identifiers & Data Schema
Status: accepted
- Product identity stays `Traqo` (`name: "traqo-desktop"`, `appId: "io.github.gurtejhundal.traqo"`, `productName: "Traqo"`, `desktopName: "Traqo"`, `artifactName: "Traqo-${version}-${os}-${arch}.${ext}"`, userData `%APPDATA%\Traqo`, `X-Traqo-Desktop-Token`, `X-Local-User-Id` / `X-Clerk-User-Id` / `"public_user"`).
- SQLite stays at the exact 4-table schema (`roadmaps`, `timeframes`, `tasks` with nullable `position`, `task_blocks`). No `workspace_profiles`, `daily_activity`, `revision`, or `timeframes.position` columns added.
- Exact 24 HTTP routes and response shapes preserved (e.g., `export` returns `{"name", "tasks", "document"}`).
- All Pip companion files (`frontend/src/components/{Pip,Study,Rulebook}.jsx`, `study.css`, `roadmap-rules.txt`, `studyClient.js`, `frontend/public/pip/*.wav`, `desktop/{browser,companion,foreground,preload,study}.*`, `browser-pip/*`, `scripts/traqo_mcp.py`, wine `#500b1b` palette) are preserved untouched.

## ADR-004: Lean Pure-Rust Engine + `pdfplumber` Sidecar
Status: accepted
- Workspace `rust/` (129 locked crates, zero new crates added for `traqo-mcp`, `[profile.release] strip = true`):
  - `traqo-core`: exact port of pure `Traqo` `roadmap_parser.py`, `models.py` (`MAX_IMPORT_TASKS = 10_000`), and `_extract_docx_text`.
  - `traqo-server`: `axum` 0.8 + `rusqlite` 0.32 (`bundled`, `backup`) + `tokio` implementing the 24 routes, legacy column migrations, daily pre-startup SQLite backup snapshots, `#8` task reordering, `X-Traqo-Desktop-Token`, `TrustedHost` `127.0.0.1`, CSP (allowing `/pip/*.wav`), `/api/` alias, SPA fallback, stdin-EOF shutdown, and `{"event":"listening","port":...}` startup protocol.
  - `traqo-mcp`: zero-extra-dep pure-Rust stdio JSON-RPC MCP server (`3.14 MB` release binary on Windows x64) mirroring `scripts/traqo_mcp.py` byte-for-byte (`9/9` checks in `rust/tests/diff_mcp.py`). `scripts/traqo_mcp.py` stays as reference oracle.
- `backend/pdf_cli.py` (packaged as `dist/backend/traqu-pdf-helper/traqu-pdf-helper(.exe)` via PyInstaller) preserves exact `pdfplumber`/`pypdfium2` layout-aware PDF extraction without regressing visual tables or document fidelity. See `rust/research/pdfplumber.md`.

## ADR-005: Desktop Shell Evaluation (Electron 45 Retained)
Status: accepted
- Retain **Electron 45.2.1** rather than switching to Tauri 2: see full API-by-API evaluation in `rust/research/tauri-evaluation.md` (header token injection outside renderer, `will-download`, transparent floating Pip window + `showInactive()`, global cursor gaze, 180 s system idle pause, autoplay policy, 3-engine WebView differences, and lack of MSVC Build Tools / WebKitGTK locally).

## ADR-006: Permissive Crate Licensing Only
Status: accepted
- Dependencies in `rust/Cargo.toml` are restricted to permissively licensed crates compatible with desktop distribution (no GPL/AGPL crates).
