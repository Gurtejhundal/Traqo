# Traqo desktop

Traqo's desktop edition packages the existing React workspace, Pip companion, and a native Rust API/database engine (`traqo-server`) together. Layout-aware PDF import uses a focused `traqo-pdf-helper` sidecar (`pdfplumber` / `pypdfium2`). It runs offline without an account, an internet connection, Node.js, or Python installed on the user's computer.

## Architecture and choice of framework

In v2.0.0, the desktop HTTP/API/SQLite runtime (`backend/desktop_server.py`) was migrated to Rust (`axum` + `tokio` + bundled `rusqlite`), keeping the exact 4-table SQLite schema, 24 HTTP routes, and pure `Traqo + Pip` UI unchanged. Layout-aware PDF extraction stays on `pdfplumber` via a lightweight stdin/stdout JSON helper sidecar so document fidelity does not regress.

| Approach | Fit for this project |
| --- | --- |
| Electron 45 + native Rust service + PDF helper | Chosen. Preserves exact `Traqo + Pip` Chromium rendering, Pip overlay/window behavior, `contextBridge`, native menus, and PDF fidelity while cutting backend startup, memory, and import latency. |
| Tauri 2 | Evaluated and deferred; requires WebView2/WebKitGTK/macOS parity verification not available locally (no MSVC Build Tools or cross-OS runners on this host). |
| Python WebView wrapper | Reuses Python, but adds platform-specific WebView dependencies and a separate desktop integration layer. |

Measured locally on Windows x64 (3-run median, pure `Traqo + Pip` Python 3.12.16 vs stripped release `traqo-server.exe` `7.76 MB`): startup `943.5 ms → 61.8 ms`, shutdown `299.8 ms → 3.5 ms`, idle RSS `75.32 MB → 7.85 MB`, loaded RSS `76.39 MB → 10.35 MB`, 10×40-task import `409.4 ms → 144.7 ms`. Cross-platform performance has not been measured yet.

```mermaid
flowchart LR
    A[Desktop shortcut] --> B[Electron main process + Pip companion]
    B --> C[Sandboxed React workspace]
    B --> D[Native Rust service traqo-backend]
    C -->|Same-origin /api requests| D
    D --> E[SQLite in user-data folder]
    D -->|PDF uploads only| F[traqo-pdf-helper sidecar]
    D --> G[Pure-Rust DOCX / text parser]
    C --> H[Native PDF / Word save dialog]
```

Electron launches `backend/desktop_server.py` during Python-baseline development, `TRAQO_RUST_BACKEND_BIN` when testing a compiled Rust binary directly, or the packaged `traqo-backend(.exe)` after packaging. The service binds to `127.0.0.1` on a port assigned by the OS and reports the port through its stdout pipe. Electron waits for a Traqo-specific API response before showing the workspace.

The desktop host serves both the compiled Vite app (including `/pip/*.wav`) and `/api` from the same origin. BrowserRouter deep links survive reloads. Missing JS, CSS, and image files return 404 rather than the HTML fallback. Desktop builds force `/api` and the existing `local_owner` owner key, so web deployment environment values cannot send desktop requests to a hosted API.

## Desktop behavior

- Animated startup screen, with reduced-motion support.
- Native application menus, clipboard shortcuts, zoom, and full-screen mode.
- `Ctrl/Cmd+N`: new roadmap. `Ctrl/Cmd+Shift+L`: library. `Ctrl/Cmd+R`: reload.
- PDF and Word exports use the OS save dialog.
- Single-instance behavior brings the existing window forward.
- Window size and maximized state persist between launches.
- Closing the last window quits on Linux and Windows. On macOS, closing the window leaves the app available from its Dock icon; Quit stops the app and local service.
- The child service stops when its parent pipe closes, including after an Electron crash. Normal exit gives pending requests a short graceful-shutdown window.
- Startup failures and unexpected backend exits show a native error dialog with the data/log location.

## Local data and migration

| OS | Default workspace directory |
| --- | --- |
| Linux | `$XDG_CONFIG_HOME/Traqo`, normally `~/.config/Traqo` |
| Windows | `%APPDATA%\Traqo` |
| macOS | `~/Library/Application Support/Traqo` |

Use **File → Show Data Folder** to resolve the exact location on your machine. The folder contains `roadmap.db`, `window.json`, and `logs/desktop.log`. The log rotates after 2 MB. Installed program files and user data are separate, so replacing the app does not replace the workspace. `TRAQO_DATA_DIR` can select an alternate absolute data directory; the end-to-end tests use disposable temporary directories.

The desktop app starts with its own workspace. To bring an existing local web workspace across:

1. Quit Traqo and stop the web backend so neither database is being written.
2. Make backup copies of both databases.
3. Copy the web app's `backend/roadmap.db` into the desktop data folder as `roadmap.db`.
4. Reopen the desktop app. Existing schema migrations run at startup.

This migration preserves records using the default `local_owner` key. A web installation configured with another owner key needs its records migrated to that key separately. Pasting/importing a source roadmap is also supported, but does not preserve saved progress or task blocks like copying the database does.

## Desktop boundaries

The desktop API requires a random 256-bit session credential. Electron attaches it only to requests for the exact local origin; renderer JavaScript does not receive it. Other local processes and ordinary browser tabs receive 401 for API requests without that credential. Host validation rejects unrelated hostnames to limit DNS rebinding.

The renderer uses `sandbox: true`, context isolation, disabled Node integration, a Content Security Policy, denied permission requests, and blocked webviews. External HTTP(S)/mail links open in the system handler. Other protocols are rejected. External pages cannot navigate into the privileged app window. These settings follow [Electron's security guidance](https://www.electronjs.org/docs/latest/tutorial/security).

This is a single-user desktop workspace. SQLite is stored as a normal local file, without application-level encryption. The web API's existing local-owner header is not multi-user authentication. The desktop session gate applies only to the desktop host; the ordinary web backend retains its current behavior.

## Develop and package

Use Node.js 24, Rust stable (`rustfmt`, `clippy`), and Python 3.12 (only needed for building `traqo-pdf-helper` and running differential/backend reference tests).

```bash
npm ci
npm run setup
npm start
```

`setup` creates `.venv-desktop`, installs the Python dependencies, and installs the frontend's locked dependency tree. Set `TRAQO_PYTHON` to the Python executable used to create the environment if your system does not expose `python3` (Unix) or `python` (Windows). `TRAQO_BACKEND_PYTHON` is an optional override for an already provisioned backend interpreter; `TRAQO_RUST_BACKEND_BIN` lets source Electron runs launch a compiled `traqo-server` binary directly.

```bash
npm run build    # Compiled frontend, native Rust traqo-backend, and traqo-pdf-helper sidecar
npm run pack     # Unpacked desktop app in release/
npm run dist     # Installers in release/
```

Build on the target OS and CPU architecture. Rust binaries (`traqo-backend`, `traqo-mcp`) and the `pdfplumber`/`pypdfium2` sidecar are built natively per runner. The workflow builds all 5 desktop targets: Ubuntu 22.04 x64, Windows x64, Windows ARM64 (`windows-11-arm`), macOS arm64, and macOS Intel. Linux builds made on a newer local distribution may require newer system libraries than the Ubuntu-built artifacts.

Installer output follows `Traqo-2.2.0-<os>-<arch>.<ext>`. macOS DMG and ZIP artifacts are separate for Apple Silicon and Intel. Linux builds provide AppImage and `.deb`; Windows builds provide an NSIS installer. Binary resources and `browser-pip` live outside the ASAR archive using [electron-builder extraResources](https://www.electron.build/docs/contents/).

The workflow creates downloadable build artifacts for 30 days. It does not automatically create a public GitHub Release. Signing is disabled in the default CI workflow. Trusted Windows signatures and Apple signing/notarization must be configured before a signed public release; signing credentials are not included in this repository.

## Verification and media

```bash
npm test
npm test --prefix frontend
npm run lint --prefix frontend
cargo fmt --manifest-path rust/Cargo.toml --check
cargo clippy --manifest-path rust/Cargo.toml --workspace --all-targets -- -D warnings
cargo test --manifest-path rust/Cargo.toml --workspace
cd backend
../.venv-desktop/bin/python -m pytest -q
```

On Windows, use `..\.venv-desktop\Scripts\python.exe -m pytest -q` for the final command. From the repository root, after building:

```bash
TRAQO_TEST_SERVER_BIN=dist/backend/traqo-backend/traqo-backend python rust/tests/diff_server.py
npm run test:desktop
```

The Playwright test opens the real Electron app with an isolated profile. It checks native menu navigation, roadmap import, task progress, reload/deep links, PDF and DOCX file signatures and re-imports, restart persistence, rejection of unauthenticated API calls, hostile Host rejection, renderer isolation, and service shutdown. CI runs the same test against the packaged executable on each OS, which verifies that the bundled Rust server and `traqo-pdf-helper` sidecar work without a system Python.

For headless Linux CI, use `xvfb-run --auto-servernum npm run test:desktop`. `TRAQO_TEST_NO_SANDBOX=1` applies only an explicit test launch flag on CI hosts that cannot run Chromium's sandbox. The production app does not disable its sandbox.

The screenshots in this repository are real Electron renderer captures with sample plans in a disposable profile. Regenerate them with:

```bash
TRAQO_CAPTURE_DOCS=1 npm run test:desktop
node scripts/make-demo.cjs
```

The second command needs `ffmpeg` on PATH. It creates a looping GIF from the captured desktop states. No personal roadmap data is used.

## Remaining limits

- Scanned PDFs need OCR before import; the desktop wrapper does not add OCR.
- `traqo-pdf-helper` still bundles Python `pdfplumber`/`pypdfium2` for layout-aware PDF extraction.
- `scripts/traqo_mcp.py` remains Python and declares `mcp>=1.20,<2` (run via `uv run scripts/traqo_mcp.py`).
- This version does not include an automatic updater, cloud sync, or encrypted storage.
- Installers are unsigned until signing credentials are configured.
- Each platform's CI result is the evidence for its build; a Windows test cannot establish that Linux or macOS works.
