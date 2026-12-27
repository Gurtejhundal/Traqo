# `rust-anything obligations` Standing Report — Pure `Traqo + Pip` v2.0.0

Generated honestly against `E:\Code\models\Projects\Traqo-v2-pure\backend` using `erkamyaman/rust-anything v6.4.1` (`rust-anything obligations backend --check --json`).

**Standing: EXIT 1 (not lifted via `rust-anything app lift`)**
- **Waived by user:** `0`
- **Families attested by user:** `0`
- **Manual bindings (`rust/obligations-bindings.toml`):** `0`
- **Total uncovered obligations:** `338`
- **Unattested/partial families:** `5` (`command`, `flag`, `route`, `env`, `error-path`)

Per `rust-anything`'s `whole-app.md` Rules 1–3, **no waivers, attestations, or manual bindings were written** because each requires explicit item-by-item user approval.

## Breakdown of the 338 Uncovered Obligations
| Family | Count | Why `obligations --check` Flags Them |
| --- | ---: | --- |
| `export` | `214` | Standalone `traqo-server` / `traqo-core` / `traqo-mcp` binaries replace the Python modules directly without PyO3 per-module `rust/<unit>` bridge crates that `obligations` scans. |
| `route` | `27` | FastAPI route decorators in `backend/main.py` are covered by `rust/tests/diff_server.py` and Electron E2E, not yet recorded via `rust-anything app record --http`. |
| `env` | `7` | `DATABASE_URL`, `FRONTEND_URL`, `TRAQO_DATA_DIR`, `TRAQO_DESKTOP_TOKEN`, `TRAQO_FRONTEND_DIR`, `TRAQU_CORS_ORIGINS`, `VERCEL` (web deployment envs are outside the local desktop server). |
| `error-path` | `90` | Explicit `raise` statements across `main.py`, `db.py`, `models.py`, `pdf_importer.py`, `pdf_cli.py`, etc. |

### By Source File
| File | Uncovered | Notes |
| --- | ---: | --- |
| `main.py` | `126` | 24 HTTP routes ported to `rust/traqo-server/src/routes.rs`; verified by `diff_server.py` + Electron E2E. |
| `models.py` | `58` | Validation rules & limits ported to `rust/traqo-core/src/models.rs`; verified by `diff_core.py` + `diff_server.py`. |
| `db.py` | `56` | 4-table SQLite persistence, migrations & `#8` reorder ported to `rust/traqo-server/src/db.rs`; verified by `cargo test` + `diff_server.py`. |
| `models_db.py` | `37` | SQLAlchemy ORM definitions replaced by explicit `rusqlite` DDL & migrations in `db.rs`. |
| `roadmap_parser.py` | `20` | Ported to `rust/traqo-core/src/roadmap_parser.rs`; verified by `diff_core.py` (29/29). |
| `pdf_importer.py` | `15` | **Retained in Python** via `traqu-pdf-helper` sidecar (`rust/research/pdfplumber.md`). |
| `database.py` | `8` | Desktop SQLite engine replaced by `rusqlite`; web `DATABASE_URL` / PostgreSQL remains Python (`vercel.json`). |
| `desktop_server.py` | `5` | Replaced by `rust/traqo-server/src/main.rs`; verified by `diff_server.py` + packaged Electron E2E. |
| `check_db.py` | `4` | Ad-hoc inspection script (not part of desktop runtime). |
| `pdf_cli.py` | `2` | Active Python bridge binary (`traqu-pdf-helper`). |
| Environment literals | `7` | `DATABASE_URL`, `FRONTEND_URL`, `TRAQO_DATA_DIR`, `TRAQO_DESKTOP_TOKEN`, `TRAQO_FRONTEND_DIR`, `TRAQU_CORS_ORIGINS`, `VERCEL`. |

## Unattested Families
| Family | State | Listed | Unlisted | Reason Reported by Tool |
| --- | --- | ---: | ---: | --- |
| `command` | `unknown` | `0` | `3` | 3 sites could not be enumerated (first at `database.py:5`). |
| `flag` | `unknown` | `0` | `3` | 3 sites could not be enumerated (first at `database.py:5`). |
| `route` | `partial` | `27` | `7` | 7 sites could not be enumerated (first at `database.py:5`). |
| `env` | `partial` | `7` | `4` | 4 sites could not be enumerated (first at `database.py:5`). |
| `error-path` | `partial` | `90` | `0` | Explicit failure statements listed; called-code errors and HTTP responses not followed. |

## What Would Close `app lift` (Requires User Approval)
1. **Non-applicable / out-of-desktop items:** `check_db.py` (utility script), `VERCEL` / `DATABASE_URL` / `FRONTEND_URL` / `TRAQU_CORS_ORIGINS` (web deployment only), `pdf_importer.py` + `pdf_cli.py` (intentionally retained sidecar).
2. **Whole-app HTTP recording:** If you want `rust-anything app lift` enforced, run `rust-anything app record` with `--http` against `backend/desktop_server.py` and an isolated `--fresh` DB plus `--inputs` covering all 24 routes and error paths, then review each remaining `export` / family entry before approving any `obligations waive` or `obligations attest`.
3. **Current independent evidence (passing):** `diff_core.py` (29/29), `diff_server.py` (source + packaged without `TRAQO_BACKEND_PYTHON`, 0 & 371-roadmap migrations), `diff_mcp.py` (9/9 vs `scripts/traqo_mcp.py`), PDF parity (3/3 `outline_equal=True`), `cargo test`, `cargo clippy -D warnings`, `cargo fmt --check`, and Electron E2E (Python baseline, Rust source, packaged `Traqo.exe`).
