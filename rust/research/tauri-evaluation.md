# Evaluation: Tauri 2 vs Electron 45 for Pure `Traqo + Pip`

## Scope
Evaluated strictly against the pure `Traqo + Pip` desktop shell in `desktop/` (`main.cjs`, `companion.cjs`, `browser.cjs`, `foreground.cjs`, `preload.cjs`, `backend.cjs`, `policy.cjs`, `study.mjs`), without sacrificing any existing feature, overlay behavior, security boundary, or visual fidelity.

## Electron API Surface Required by Pure `Traqo + Pip`

| Feature | Current Implementation | Tauri 2 Equivalent | Parity / Risk |
| --- | --- | --- | --- |
| Floating transparent Pip pet | `BrowserWindow({ frame: false, transparent: true, alwaysOnTop: true, skipTaskbar: true, hasShadow: false })` + `showInactive()` (`desktop/companion.cjs:56-95`) | `WebviewWindowBuilder::transparent(true).decorations(false).always_on_top(true).skip_taskbar(true).shadow(false)` | **Medium-high risk:** Linux X11/Wayland compositor transparency & `showInactive()` focus stealing differ across WebKitGTK; Windows WebView2 transparent window sizing/alpha flicker needs live testing. |
| 65 ms global cursor gaze tracking | `screen.getCursorScreenPoint()` (`desktop/companion.cjs:64-68`) | Custom Rust `#[tauri::command]` / polling thread (`cursor_position` + DPI scaling) | **Low-medium risk:** Multi-monitor negative coordinates & HiDPI scaling require testing on all 3 OSes. |
| System idle pause (180 s) | `powerMonitor.getSystemIdleTime()` (`desktop/companion.cjs:88`) | No built-in cross-platform Tauri core API; requires OS-specific crates (`GetLastInputInfo`, `CGEventSourceSecondsSinceLastEventType`, X11/Wayland D-Bus) | **Medium risk:** Wayland restricts global idle queries; adds native OS glue. |
| Desktop token injection outside renderer | `session.defaultSession.webRequest.onBeforeSendHeaders` stripping/setting `X-Traqo-Desktop-Token` (`desktop/main.cjs:119-125`) | No drop-in `onBeforeSendHeaders` interception across system WebViews (especially WKWebView/WebKitGTK); would require custom URI protocol proxy or IPC fetch adapter | **High risk / regression:** Changing same-origin `/api` fetches breaks byte-for-byte frontend preservation and desktop boundary guarantees unless carefully proxied in Rust. |
| Native PDF / DOCX save dialogs | `session.defaultSession.on('will-download', ...)` (`desktop/main.cjs:126-128`) | `tauri-plugin-dialog` + custom download handler (Blob downloads in WebView2/WebKitGTK behave inconsistently) | **Medium risk:** Would require modifying frontend export code or intercepting WebView download callbacks per OS. |
| Single-instance lock & focus | `app.requestSingleInstanceLock()` (`desktop/main.cjs:18-26`) | `tauri-plugin-single-instance` | **Low risk:** Good plugin parity. |
| Native menu & shortcuts | `Menu.buildFromTemplate` + `CmdOrCtrl+N` / `CmdOrCtrl+Shift+L` / `CmdOrCtrl+R` (`desktop/main.cjs:34-61`) | `tauri::menu` + `tauri-plugin-global-shortcut` | **Low risk:** Good parity. |
| `autoplayPolicy: 'no-user-gesture-required'` | Allows Pip `chirp.wav`/`trill.wav`/`yowl.wav` alerts without click (`desktop/companion.cjs:60`) | WebKitGTK / WKWebView enforce strict autoplay policies differently from Chromium | **Medium risk:** Alert sounds may be silently blocked on macOS/Linux without gesture unlocks. |
| Foreground app monitor & `WM_CLOSE` | `desktop/foreground.cjs` (Windows PowerShell + `user32.dll`) | Identical sidecar/native Win32 call | **Low risk:** Same Windows-only behavior. |
| `browser-pip` extension loopback bridge | `desktop/browser.cjs` (`127.0.0.1:47863`, origin check from `manifest.json` key) | Portable directly into Rust (`axum` listener inside `traqo-server` or Tauri setup) | **Low risk:** Already Rust-compatible in principle. |
| Security boundaries | `sandbox: true`, `contextIsolation: true`, `setPermissionRequestHandler(() => false)`, `will-attach-webview` prevent, `will-navigate` / `setWindowOpenHandler` (`desktop/main.cjs:71-95`) | Capability ACLs + navigation callbacks | **Medium risk:** WebView2/WKWebView/WebKitGTK CSP and iframe/blob quirks require full cross-OS E2E matrix. |
| Rendering consistency | Single Chromium (`Electron 45.2.1`) across Win/macOS/Linux | WebView2 (Win), WKWebView (macOS), WebKitGTK (Linux) | **High visual-regression risk:** `study.css`, SVG animations, `<dialog>`, scrollbars, font metrics, and `jspdf`/`docx` downloads vary across engines. |

## Local & CI Toolchain Constraints
- This Windows host uses `stable-x86_64-pc-windows-gnu` (WinLibs MinGW-w64) and has **no MSVC Build Tools (`cl.exe`)**, which Tauri 2 / `webview2-com` expects by default on Windows.
- Local Linux WebKitGTK and macOS WKWebView verification environments are not present.

## Verdict: **Retain Electron 45.2.1 for v2.0.0**
Per the strict parity requirement (*"evaluate Tauri without sacrificing functionality... preserve the current application exactly"*):
- Replacing Electron 45 with Tauri 2 right now cannot be verified locally without MSVC and would require altering the frontend download/API boundary (`onBeforeSendHeaders`, `will-download`), adding OS-specific idle-time & cursor crates, and accepting 3 different browser engines (WebView2/WKWebView/WebKitGTK) for Pip animations, `<dialog>`, and audio autoplay.
- Meanwhile, migrating the desktop API/database/MCP runtime to Rust (`traqo-server` + `traqo-mcp`) already achieved a **15.3× faster startup**, **85.7× faster shutdown**, and **9.6× lower idle backend RSS** with **zero** UI/UX or security-boundary regressions.
- **Re-evaluate Tauri 2 in v3.x** only once a dedicated cross-OS visual regression harness (Win x64/ARM64 MSVC, macOS, Linux Wayland+X11) and Rust custom-protocol header injection are proven against every `workspace.spec.cjs` + Pip overlay behavior.
