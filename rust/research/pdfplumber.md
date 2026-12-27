# Research: Replacing `pdfplumber` in Pure `Traqo + Pip`

## What Pure `Traqo + Pip` Uses
`backend/pdf_importer.py` relies on `pdfplumber` / `pdfminer.six` / `pypdfium2` for:
- Character-level coordinates, font metrics, and layout reconstruction.
- Visual table/grid detection and multi-line cell grouping.
- Preserving structured document outline elements alongside extracted tasks.

## Rust Ecosystem Assessment
| Option | Visual Table / Layout Fidelity | Cross-Platform Packaging | Verdict |
| --- | --- | --- | --- |
| `lopdf` / `pdf-extract` | No visual line-intersection table detection or reliable font/coordinate layout | Pure Rust | **Insufficient** — would regress document fidelity |
| `pdfium-render` + native PDFium | Requires re-implementing `pdfplumber` table/grid extraction in Rust | Requires prebuilt PDFium shared libraries across Win/macOS/Linux | **Deferred** — significant port + native supply-chain work |
| `backend/pdf_cli.py` → `traqu-pdf-helper` sidecar | 100% identical (`pdfplumber`/`pypdfium2`) | PyInstaller `--onedir` bundled in `dist/backend/traqu-pdf-helper/` | **Retained bridge** |

## Decision
Per the project rule (*"Never sacrifice working behavior to increase the Rust language percentage... explicitly report blockers instead of silently dropping features"*), `traqo-server` delegates only PDF extraction (`POST /api/roadmaps/import-file` for `.pdf`) over UTF-8 stdin/stdout JSON to `backend/pdf_cli.py` (packaged as `traqu-pdf-helper(.exe)`). Non-PDF uploads, parsing, SQLite storage, migrations, HTTP routing, and desktop hosting run natively in Rust.
