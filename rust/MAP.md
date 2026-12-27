# Traqo v2.0 Pure Rust Migration Map

Goal: Replace the pure `Traqo + Pip` Python backend runtime (`backend/`, 8 source modules, 4 SQLite tables, 24 HTTP routes) with a lean, parity-verified Rust server (`traqo-server`) while keeping the entire `Traqo + Pip` UI, companion, browser extension, MCP script, identifiers, and user data identical.

Baseline: `1210c37b375d4f0595015597d6b14ac4fdf00629` + 36 exact local Pip files  
Branch: `feat/traqo-pip-rust-v2` (`E:\Code\models\Projects\Traqo-v2-pure`)  
ADRs: `rust/DECISIONS.md`

| Unit | Source | Target | Status | Verification |
| --- | --- | --- | --- | --- |
| Models & validation | `backend/models.py` | `traqo-core::models` | done | `diff_core.py` 29/29 + `diff_server.py` |
| Roadmap parser | `backend/roadmap_parser.py` | `traqo-core::roadmap_parser` | done | `diff_core.py` 29/29 |
| DOCX extraction | `backend/main.py` (`_extract_docx_text`) | `traqo-core::docx_importer` | done | `diff_core.py` 29/29 + E2E DOCX round-trip |
| Database & migrations | `backend/database.py`, `backend/models_db.py`, `backend/db.py` | `traqo-server::db` | done | `cargo test` + `diff_server.py` (0 & 371-roadmap DB migrations) |
| HTTP API (24 routes) | `backend/main.py` | `traqo-server::routes` | done | `diff_server.py` + Electron E2E (source & packaged) |
| Desktop host & security | `backend/desktop_server.py` | `traqo-server::main` | done | token/Host/CSP/SPA/`/pip/*.wav`/stdin-EOF + Electron E2E |
| Layout-aware PDF import | `backend/pdf_importer.py` | `backend/pdf_cli.py` → `traqu-pdf-helper` sidecar | bridge retained | Exact `pdfplumber`/`pypdfium2` parity (`rust/research/pdfplumber.md`) |
| Read-only MCP server | `scripts/traqo_mcp.py` | `rust/traqo-mcp` → `traqo-mcp(.exe)` | done | `cargo test` 3/3 + `diff_mcp.py` 9/9 byte-for-byte vs `uv run scripts/traqo_mcp.py` |
| Pip companion & focus | `desktop/*.{cjs,mjs}`, `browser-pip/*`, `frontend/src/*` | Retained unchanged (Electron 45 / JS / React / CSS / WAV) | untouched | `npm test` 13/13, frontend 21/21, Electron E2E |
| Desktop shell | `desktop/` (Electron 45.2.1) | Tauri 2 evaluated (`rust/research/tauri-evaluation.md`) | retained Electron | ADR-005: avoids header/download/WebView/autoplay regressions |
| Verification obligations | `backend/` | `rust/research/obligations-report.md` | open (user decision) | `338` uncovered + `5` unattested families; `0` waived/attested |
