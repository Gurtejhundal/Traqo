# Changelog

All notable changes to Traqo Desktop are documented here.

## 3.0.0 — Apple UI Design v2 & Pip Doomscroll Leap

### Added
- **Pip angry leap-to-close-button physics (`companion.cjs`, `Pip.jsx`, `Study.jsx`, `study.css`):** When doomscrolling is detected, Pip crouches with an angry wiggle, leaps along a 60fps parabolic arc above maximized windows right to the foreground window's `X` close button, slams its paw down with an impact burst to trigger `WM_CLOSE`, and drops back to its perch with damped landing squash.
- **Rolling numeric transitions (`RollingNumber.jsx`, `rollingDigits.js`):** Accessible tabular-nums digit rolling on roadmap progress counts, percentages, and Pip streak/active counters — rolls only changed digits in travel direction and exposes one clean formatted label to assistive tech.
- **Haptic feedback helper (`haptic.js`):** Capability-checked vibration feedback on confirmed task completion and drag-reorder commits (silent no-op on desktop and reduced motion).
- **Apple UI Design v2 foundations:** Semantic motion tokens (`--motion-fast/short/normal/emphasized`), restrained 3-level elevation tokens (`--elev-1/2/3`), concentric corner tokens (`--radius-xs` through `--radius-xl`), symbol swap animation (`.symbol-swap`), mobile bottom-anchored sheet presentation for Focus/Rulebook dialogs with safe-area padding, crisp `:focus-visible` wine focus rings, `44px` coarse-pointer touch targets, and `forced-colors` support.
- **Magnetic pill velocity & cancellation:** Added `80ms` release velocity projection, duplicate-click suppression after drag, clean `pointercancel` restoration, and live `prefers-reduced-motion` listener in `useSlidingIndicator.js`.

### Fixed
- **Instagram & PWA app detection (`foreground.cjs`, `study.mjs`):** Added local-only window title matching for browser/PWA hosts (`msedge`, `chrome`, `ApplicationFrameHost`, etc.) and returned foreground window `rect` for exact close-button targeting. Doomscroll apps (`Instagram`, `TikTok`, `Reddit`) now warn for 10 seconds before Pip leaps to close them (`WhatsApp` stays 15 min, other apps stay 3 min).
- **Task drag reliability (`index.css`, `TaskGrip.jsx`):** Fixed `.stagger-item` fill mode (`backwards`) and moved drag tracking to `window` pointer listeners.

### Changed
- **Removed Liquid Glass:** Replaced all `backdrop-filter` blur and translucent `--glass-bg` surfaces with crisp, solid, high-contrast surfaces matching Traqo's white/ink and wine `#500b1b` design language.
- Bumped package, lockfile, and Rust workspace versions to `3.0.0`.

## 2.4.0 — Magnetic Navigation Pill, Static Navbar & Motion System

### Added
- **Magnetic, elastic dual-edge pill (`magneticPill.js`, `useSlidingIndicator.js`):** Single persistent `::before` Liquid Glass selection pill driven by independent leading (`k=360, d=29`) and trailing (`k=205, d=24`) springs across `Navbar`, `Import` tabs, `Overview`/`Focus`, and `All`/`Open`/`Done`. Supports rapid mid-flight reversals with continuous momentum and pointer drag-to-scrub with magnetic snapping.
- **Motion & transition system:** Centralized motion tokens, `interpolate-size: allow-keywords` + native `details::details-content` smooth expand/collapse on both open and close, route/tab/section panel transitions (never animating initial mount), discrete dialog open/close transitions (`@starting-style` + `allow-discrete`), smooth roadmap delete exit (`.is-exiting`), and capped staggered reveals.

### Fixed
- **Static navbar during rapid switching:** Added `scrollbar-gutter: stable` on `html`, locked a fixed-size `.nav-companion-slot` in `Navbar.jsx`, and removed `:active` squash deformation from `.nav-link-container` so the header stays completely stationary when clicking fast between `Library` and `New`.

### Changed
- Bumped package, lockfile, and Rust workspace versions to `2.4.0`.

## 2.3.0 — Overview Scroll Stack, Squircle Curvature & Apple Typography

### Added
- **iOS lock-screen scroll stack (Overview):** Scroll-linked, reversible, interruptible, damped-spring notification stack for Overview section/week lists (`frontend/src/utils/scrollStack.js`, `scrollStack.test.js`, `RoadmapView.jsx`), respecting `prefers-reduced-motion`, active search, keyboard focus, and short lists.
- **Continuous squircle corners:** Added concentric `--radius-*` tokens and native CSS `corner-shape: squircle` across cards, dialogs, menus, segmented controls, buttons, inputs, sidebar items, drag cards, and checkboxes, with an SVG superellipse `clip-path` fallback for `.custom-checkbox` when unsupported.
- **Apple-inspired typography:** Native SF Pro system font stack with Inter fallback, optical sizing, antialiased rendering, 4-level adaptive opacity hierarchy (`--text`, `--text-secondary`, `--text-muted`, `--text-quaternary`), tighter heading tracking, and tabular numerals.

### Fixed
- **Edit page Back button:** Added `justify-self: start` on `.edit-header > .btn-secondary` and `gap: 16px` on `.edit-header` so `← Back` no longer stretches into the `Edit roadmap` heading.
- **Past (N) sidebar alignment:** Wrapped `Past ({past.length})` in `<span>` inside `DateContents.jsx` so it sits flush next to its chevron like week headings.
- **Volume-preserving elastic press:** Replaced the duplicate `scale` rule in `study.css` and tuned `:active` squash-and-stretch transforms (`sx * sy ≈ 1`) with controlled spring overshoot recovery.

### Changed
- Bumped package, lockfile, and Rust workspace versions to `2.3.0`.

## 2.2.0 — Week Tree Navigation, Smooth Drag, Pip Drift Fix & Liquid Glass Motion

### Added
- **Collapsible week tree in sidebar & overview:** Dated roadmaps whose section labels use `Week X / Day Y` now group into expandable week headings inside both the Contents sidebar (`Past (N)` expands into past weeks; the current week opens automatically) and the Overview section index, sharing one `weekGroups()` helper in `frontend/src/utils/schedule.js`. Undated and non-`Week / Day` roadmaps stay unchanged.
- **Spring-based Liquid Glass microinteractions:** Added frosted glass surfaces, wine `#500b1b` accent tokens, elastic squash-and-stretch press feedback, subtle overshoot release, fluid spring progress bars, checkbox pop, and animated `<details>` chevron/tree reveals on existing controls (all respecting `prefers-reduced-motion`).

### Fixed
- **Smooth 6-dot task dragging:** Upgraded `TaskGrip.jsx` to 60fps `requestAnimationFrame` + `translate3d` GPU transforms so the dragged task lifts under the cursor while sibling rows slide smoothly out of the way, preserving filtered task positions and keyboard reordering.
- **Pip floating window downward drift:** Fixed `desktop/companion.cjs` to round window coordinates and use `setBounds({ x, y, width, height })` with fixed DIP dimensions instead of `setPosition()`, preventing Windows HiDPI scaling creep while dragging Pip.
- **Wine accent on status indicators:** Highlighted `Today`, `Current`, active sidebar items, `Tomorrow`/next-day previews, carried-from labels, and overview progress bars with the app's existing wine `#500b1b` accent.
- **Consistent `Traqo` internal naming:** Renamed `traqu-pdf-helper` to `traqo-pdf-helper` across build/CI/server code and preferred `TRAQO_CORS_ORIGINS` / `TRAQO_TEST_DATABASE_URL` (keeping `TRAQU_*` env vars as fallbacks). GitHub repository URLs remain unchanged so existing links keep working.

### Changed
- Bumped package, lockfile, and Rust workspace versions to `2.2.0`.

## 2.1.0 — Dated Roadmaps, Carry-Over Review & Drag Reordering

### Added
- **Drag-to-reorder task grip (`e257ddf`):** Drag tasks within a day or section using the six-dot handle on the left (also supports `ArrowUp` / `ArrowDown` keyboard reordering). Filtered/hidden tasks preserve their underlying positions, and existing up/down buttons and saved task order remain unchanged.
- **Dated roadmap navigation (`ab1ff04`):** Dated roadmaps open directly on today's section, collapse earlier days under **Past**, show a compact **Tomorrow** preview, and display a clear empty-today notice with the **Next planned day** when nothing is scheduled today. Undated roadmaps keep their existing behavior.
- **One-time unfinished task review (`ab1ff04`):** Unfinished tasks from the last 3 days can be selected and moved to a chosen date (today or future) or skipped. Choices are saved in SQLite (`carry_reviewed`, `carried_from`) so users are asked only once, and moved tasks show their original date (`from YYYY-MM-DD`).

### Fixed
- **Rust desktop backend parity:** Ported `section_date`, `POST /api/roadmaps/{roadmap_id}/carry-review`, lightweight `tasks.carry_reviewed` / `tasks.carried_from` migrations, and `scheduled_date` / `carry_reviewed` / `carried_from` task fields to `traqo-server` so packaged desktop builds on Windows, macOS, and Linux support the new v2.1.0 features natively.
- **Upgrade & E2E verification:** Added Rust unit tests, `diff_server.py` HTTP parity and synthetic v2.0.0 → v2.1.0 SQLite migration checks, and Playwright desktop end-to-end coverage for drag reordering, up/down buttons, dated views, carry-over choices, original-date labels, undated roadmap compatibility, and persistence across restarts.

### Changed
- Bumped package, lockfile, and Rust workspace versions to `2.1.0` while preserving `appId`, `productName`, artifact naming (`Traqo-${version}-${os}-${arch}.${ext}`), and existing user-data directories.
- Restored the organized operating-system icon download table in `README.md` for `v2.1.0`.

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
