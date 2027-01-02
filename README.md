<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="docs/readme/hero.png">
    <img src="docs/readme/hero.gif" alt="Traqo v3.0 — big plans, small steady wins. A calm solid white-and-ink workspace with wine checkboxes, Overview/Focus sliding pill, rolling progress bar, and Pip smiling in the corner." width="1200">
  </picture>
</p>

<p align="center">
  <b>your next chapter, one checkbox at a time.</b><br>
  Turn any PDF, Word doc, or pasted sprint into a calm, dated roadmap — with collapsible weeks, crisp solid surfaces, a native Rust engine, and <b>Pip</b> guarding your focus.
</p>

<p align="center">
  <a href="#get-the-app"><b>↓ Get Traqo 3.0</b></a> &nbsp; · &nbsp;
  <a href="#see-it-in-action"><b>See it in action</b></a> &nbsp; · &nbsp;
  <a href="#meet-pip"><b>Meet Pip</b></a> &nbsp; · &nbsp;
  <a href="#whats-new-in-v30"><b>What’s new in v3.0</b></a> &nbsp; · &nbsp;
  <a href="#run-from-source"><b>Run from source</b></a> &nbsp; · &nbsp;
  <a href="#support-the-next-update"><b>Side quest</b></a>
</p>

<p align="center">
  <code>Windows x64 / ARM64 · macOS · Linux</code> &nbsp;
  <code>offline ready</code> &nbsp;
  <code>no account</code> &nbsp;
  <code>Rust engine</code> &nbsp;
  <code>local SQLite</code> &nbsp;
  <code>no glass blur</code>
</p>

---

## From “saved for later” to “done.”

The study plan is buried in a PDF. The sprint outline lives in a chat. Today’s actual step is hiding somewhere on page 37.

**Traqo gives the plan a quiet place to live.** Import it, keep its sections and supporting context, group dates into a collapsible week tree, and work through **one clear day at a time**. Check off a task and watch the counter roll. Drag priorities into place. Let **Pip** keep time—and leap straight to the close button if you drift into Shorts, Reels, or Instagram.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/readme/flow.png">
  <img src="docs/readme/flow.gif" alt="Three-step Traqo v3.0 workflow: bring a dated plan via PDF, DOCX, pasted text, or the AI rulebook; focus and guard with Pip; keep rolling progress saved locally in SQLite via Rust." width="1200">
</picture>

<sub>The animations above illustrate the flow. Every app screenshot and walkthrough GIF below comes directly from the running Traqo v3.0 desktop app with sample plans.</sub>

## Get the app

<table>
  <tr>
    <td align="center" valign="top" width="300">
      <p><img src="docs/readme/os/windows.svg" width="28" height="28" alt="Windows"></p>
      <h3>Windows</h3>
      <p>
        <a href="https://github.com/Gurtejhundal/Traqo/releases/download/v3.0.0/Traqo-3.0.0-win-x64.exe"><b>↓ x64 (Intel / AMD)</b></a><br>
        <a href="https://github.com/Gurtejhundal/Traqo/releases/download/v3.0.0/Traqo-3.0.0-win-arm64.exe"><b>↓ ARM64</b></a>
      </p>
      <sub>Windows 10 / 11 · .exe</sub>
    </td>
    <td align="center" valign="top" width="300">
      <p><img src="docs/readme/os/apple.svg" width="28" height="28" alt="macOS"></p>
      <h3>macOS</h3>
      <p>
        <a href="https://github.com/Gurtejhundal/Traqo/releases/download/v3.0.0/Traqo-3.0.0-mac-arm64.dmg"><b>↓ Apple Silicon</b></a> · <a href="https://github.com/Gurtejhundal/Traqo/releases/download/v3.0.0/Traqo-3.0.0-mac-arm64.zip">ZIP</a><br>
        <a href="https://github.com/Gurtejhundal/Traqo/releases/download/v3.0.0/Traqo-3.0.0-mac-x64.dmg"><b>↓ Intel</b></a> · <a href="https://github.com/Gurtejhundal/Traqo/releases/download/v3.0.0/Traqo-3.0.0-mac-x64.zip">ZIP</a>
      </p>
      <sub>macOS 13+ · .dmg / .zip</sub>
    </td>
    <td align="center" valign="top" width="300">
      <p><img src="docs/readme/os/linux.svg" width="28" height="28" alt="Linux"></p>
      <h3>Linux</h3>
      <p>
        <a href="https://github.com/Gurtejhundal/Traqo/releases/download/v3.0.0/Traqo-3.0.0-linux-x86_64.AppImage"><b>↓ AppImage (x64)</b></a><br>
        <a href="https://github.com/Gurtejhundal/Traqo/releases/download/v3.0.0/Traqo-3.0.0-linux-amd64.deb"><b>↓ DEB (amd64)</b></a>
      </p>
      <sub>Ubuntu 22.04+ · x64 only</sub>
    </td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/Gurtejhundal/Traqo/releases/latest"><b>v3.0.0 (Latest)</b></a>
  &nbsp; · &nbsp;
  <a href="https://github.com/Gurtejhundal/Traqo/releases/download/v3.0.0/SHA256SUMS.txt">SHA-256 checksums</a>
  &nbsp; · &nbsp;
  <a href="https://github.com/Gurtejhundal/Traqo/releases">All releases</a>
</p>

<details>
<summary>Install &amp; release notes</summary>

- **Windows:** run the `.exe` setup installer.
- **macOS:** open the `.dmg` and drag **Traqo** to Applications, or extract the `.zip`.
- **Linux:** install the `.deb`, or mark the `.AppImage` executable (may need FUSE 2). Linux ARM builds are not provided.
- **Unsigned &amp; manual updates:** installers are unsigned (SmartScreen / Gatekeeper may prompt). Auto-update is not enabled; download newer installers directly—your local data directory stays separate and intact.
- **Verify downloads:** `sha256sum -c SHA256SUMS.txt` (or `Get-FileHash <file> -Algorithm SHA256` in PowerShell).
- **Earlier releases:** `v2.4.0`, `v2.3.0`, `v2.2.0`, `v2.1.0`, `v2.0.0`, `v1.8.2`, and `android-v1.8.2` are under [All releases](https://github.com/Gurtejhundal/Traqo/releases) (Android is not part of `v2.x–v3.x`). Full changelog: [`CHANGELOG.md`](CHANGELOG.md).

</details>

## See it in action

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="docs/screenshots/overview.png">
    <img src="docs/screenshots/desktop-demo.gif" alt="Real Traqo v3.0 desktop walkthrough: browse the library, import a dated roadmap, open the AI rulebook, check off tasks on Today, explore the collapsible week tree in Overview, open Pip’s daily focus dialog, and return to the library." width="1080">
  </picture>
</p>

<p align="center"><sub>Real Traqo v3.0 captures · sample dated plans · zero personal workspace data</sub></p>

<table>
  <tr><th>Collapsible week tree &amp; wine accents</th><th>Focused Today view &amp; drag grip</th></tr>
  <tr>
    <td valign="top"><a href="docs/screenshots/overview.png"><img src="docs/screenshots/overview.png" alt="Traqo v3.0 Overview showing a collapsible week tree with Week 1 collapsed, Week 2 expanded with a wine Current badge, Past (3) disclosure, and solid crisp surfaces" width="460"></a></td>
    <td valign="top"><a href="docs/screenshots/roadmap.png"><img src="docs/screenshots/roadmap.png" alt="Traqo v3.0 Focus view showing Today’s dated tasks, 6-dot drag grips, carry-over card, tomorrow preview, and rolling progress bar" width="460"></a></td>
  </tr>
  <tr><th>Your plans, together</th><th>Pip focus &amp; streaks</th></tr>
  <tr>
    <td valign="top"><a href="docs/screenshots/library.png"><img src="docs/screenshots/library.png" alt="Traqo v3.0 Library showing smiling Pip, three sample roadmaps, static top navbar with sliding pill, and wine completion bars" width="460"></a></td>
    <td valign="top"><a href="docs/screenshots/pip-focus.png"><img src="docs/screenshots/pip-focus.png" alt="Pip daily focus dialog showing streak progress dots, rolling counters, duration picker, and Start focus button" width="460"></a></td>
  </tr>
  <tr><th>Import a plan (dated or undated)</th><th>Copy-ready AI rulebook</th></tr>
  <tr>
    <td valign="top"><a href="docs/screenshots/import.png"><img src="docs/screenshots/import.png" alt="Traqo v3.0 Import a plan view with solid Upload/Paste sliding pill and a dated sprint outline" width="460"></a></td>
    <td valign="top"><a href="docs/screenshots/rulebook.png"><img src="docs/screenshots/rulebook.png" alt="Solid crisp AI rulebook dialog with copyable instructions for generating Traqo-ready study plans" width="460"></a></td>
  </tr>
</table>

## Meet Pip

Pip is a wine-colored desktop cat companion built directly into Traqo — quiet when you’re working, dramatic when you’re doomscrolling.

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="docs/screenshots/pip-leap.png">
    <img src="docs/screenshots/pip-leap.gif" alt="Illustration of Pip’s leap-to-close-button physics: angry crouch wind-up, parabolic arc to the window’s X button, paw slam sending WM_CLOSE, and smug return landing." width="680">
  </picture>
</p>

<p align="center"><sub>Vector stage demo of Pip’s real <code>study:leap</code> physics phases (crouch → parabolic jump → paw slam + <code>WM_CLOSE</code> → return arc → damped land).</sub></p>

- **Focus timer &amp; streaks:** pick `2`, `5`, `15`, `25`, or `45` minutes; auto-pauses after 3 idle minutes; tracks daily active dots and rolling streaks.
- **Moods &amp; sounds:** awake, happy, sleepy, bored, dizzy on quick pets, and angry during distraction warnings (optional `chirp.wav`, `trill.wav`, and `yowl.wav` alerts).
- **Floating companion:** optional always-on-top cat window whose eyes follow your cursor across your display — fixed HiDPI bounds prevent downward drift during drags.
- **Browser focus (`browser-pip/`):** load the unpacked extension in Chrome or Edge to keep regular YouTube lectures open while warning before closing Shorts, Reels, endless feeds, or long WhatsApp Web sessions (15 min limit).
- **Windows app &amp; PWA guard:** matches both native executable names and browser/PWA window titles locally inside the PowerShell helper (titles are never stored, returned, or logged). Turn on **Companion settings → Close selected windows at the limit** so Pip leaps in after a **10-second** countdown for `Instagram`, `TikTok`, and `Reddit` (`WhatsApp` gets 15 min; other apps get 3 min).
- **AI rulebook &amp; Continue roadmap:** copy clean formatting rules into ChatGPT, Claude, or another assistant—or append new sections straight onto an existing roadmap.

## What’s new in v3.0

Traqo v3.0 brings **Apple UI Design v2** concepts into Traqo’s white-and-ink + wine (`#500b1b`) design language — **without Liquid Glass blur** — alongside dated roadmaps, week trees, smooth drag reordering, and Pip’s leap physics:

| Area | What changed |
| --- | --- |
| **Crisp solid surfaces (no glass)** | Removed all `backdrop-filter` blur and translucent `--glass-bg` layers in favor of clean, high-contrast solid surfaces and 3-level elevation tokens (`--elev-1/2/3`). |
| **Geometry &amp; typography** | Concentric squircle corner radii (`--radius-xs`–`--radius-xl`, CSS `corner-shape: squircle` with SVG fallback), SF Pro / Inter system font stack, optical sizing, tighter heading tracking, and `tabular-nums`. |
| **Magnetic elastic pill &amp; static navbar** | Single persistent dual-edge spring pill (`useSlidingIndicator.js`) across the navbar, Import tabs, and Overview/Focus/filter controls — supports rapid reversals, drag-to-scrub with `80ms` velocity projection, and zero navbar jitter (`scrollbar-gutter: stable`). |
| **Rolling numbers &amp; motion** | Accessible `RollingNumber` counters roll only changed digits on progress, percentages, and streaks; smooth `details::details-content` disclosures, capped stagger reveals, smooth delete exits, discrete dialog transitions, and `.symbol-swap`. |
| **Mobile sheets &amp; accessibility** | Bottom-anchored sheet layout for Focus and Rulebook dialogs on narrow screens (`safe-area-inset-bottom`), crisp wine `:focus-visible` rings, `44px` coarse-pointer touch targets, `forced-colors` rules, capability-checked haptics (`haptic.js`), and full `prefers-reduced-motion` support. |
| **Collapsible week tree &amp; drag grip** | `Week 1`, `Week 2`, … grouped in both sidebar and Overview with `Past (N)` collapsed by default, `Today` / `Current` wine badges, 3-day carry-over card, and smooth 60fps 6-dot `TaskGrip` reordering tracked on `window` pointer listeners. |
| **Pip leap-to-close &amp; PWA fix** | Local-only Edge/Chrome PWA detection (`Instagram`, `TikTok`, `Reddit` 10s countdown) plus Pip’s 60fps parabolic jump, paw slam, and `WM_CLOSE` strike. |

## Same fast, local Rust engine

Under the hood, Traqo keeps its **4-table SQLite schema**, `local_owner` single-user local workspace, and native Rust backend (`traqo-server` + `traqo-mcp`) introduced in v2.0.0.

Measured locally on **Windows x64** (3-run median, pure `Traqo + Pip` Python 3.12.16 vs stripped release `traqo-server.exe`, `7.76 MB`):

| Metric | Python `desktop_server.py` | Rust `traqo-server.exe` | Change |
| --- | --- | --- | --- |
| Startup readiness | `943.5 ms` | `61.8 ms` | **15.3× faster** |
| Graceful stdin-EOF shutdown | `299.8 ms` | `3.5 ms` | **85.7× faster** |
| Idle working-set RSS | `75.32 MB` | `7.85 MB` | **9.6× lower** |
| Loaded RSS (10×40-task imports) | `76.39 MB` | `10.35 MB` | **7.4× lower** |
| 10×40-task import latency | `409.4 ms` | `144.7 ms` | **2.8× faster** |

Layout-aware PDF import keeps `pdfplumber` / `pypdfium2` via the focused `traqo-pdf-helper` sidecar so table and outline fidelity stays intact.

## Everything stays on your computer

| When your plan looks like… | Traqo helps you… |
| --- | --- |
| A long PDF, DOCX, or pasted chat response | Import it into structured sections and tasks |
| Weeks, days, phases, or parallel tracks | Navigate cleanly with the collapsible week tree |
| Unfinished tasks from yesterday | Review and carry over only the last 3 days |
| Out-of-order priorities | Drag tasks smoothly with the 6-dot grip or arrow keys |
| Notes, tables, code, and links | Keep context attached instead of scattered |
| Distracting apps or feeds | Let Pip keep time and leap in to close them |
| A plan you want elsewhere | Export to PDF or Word |

Your desktop data lives in SQLite inside your OS user-data folder, with daily pre-startup snapshots under `backups/roadmap-YYYY-MM-DD.db`. Use **File → Show Data Folder** or **File → Show Logs** (press **Alt** on Windows/Linux to reveal the menu).

### Keyboard shortcuts

| Action | Linux / Windows | macOS |
| --- | --- | --- |
| New roadmap | `Ctrl + N` | `Cmd + N` |
| Back to library | `Ctrl + Shift + L` | `Cmd + Shift + L` |
| Reload workspace | `Ctrl + R` | `Cmd + R` |
| Reorder focused task grip | `↑` / `↓` | `↑` / `↓` |

### Agent / MCP integration

Traqo exposes three **read-only** stdio MCP tools (`roadmap_rules`, `list_roadmaps`, `roadmap_progress`) reading `roadmap.db` in `?mode=ro` mode:

- **Packaged Rust binary (no Python needed):** `traqo-mcp` (or `traqo-mcp.exe` inside `resources/backend/traqo-backend/`)
- **Source Python fallback:** `uv run --script scripts/traqo_mcp.py` (configured in `.mcp.json` and `.codex/config.toml`; requires `mcp>=1.20,<2`)

## Run from source

Requirements: **Node.js 24**, **Rust stable** (`rustfmt`, `clippy`), and **Python 3.12** (for `traqo-pdf-helper` and differential parity tests).

```bash
npm ci
npm run setup
npm start
```

Build an installer for your OS with `npm run dist` (output lands in `release/`). All 5 OS/architecture targets build and pass E2E tests natively in [`.github/workflows/desktop.yml`](.github/workflows/desktop.yml).

| Documentation | Link |
| --- | --- |
| Desktop architecture, builds, tests & backups | [`docs/DESKTOP.md`](docs/DESKTOP.md) |
| Full changelog & version history | [`CHANGELOG.md`](CHANGELOG.md) |
| Rust ADRs, Tauri 2 evaluation & obligations | [`rust/DECISIONS.md`](rust/DECISIONS.md) · [`rust/MAP.md`](rust/MAP.md) |
| Web/API development setup | [`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md) |
| Regenerating README artwork & captures | [`docs/readme/README.md`](docs/readme/README.md) · [`.github/workflows/media.yml`](.github/workflows/media.yml) |

<details>
<summary>Practical limits, platform scope & rollback</summary>

- **PDFs:** Selectable text is required; scanned image PDFs need OCR before import. `traqo-pdf-helper` still bundles Python `pdfplumber` / `pypdfium2` to preserve visual table/outline fidelity.
- **Tauri 2:** Evaluated in [`rust/research/tauri-evaluation.md`](rust/research/tauri-evaluation.md); Electron 45 is retained so header-injected tokens, `will-download`, floating Pip transparency, cursor gaze, system idle pause, audio autoplay, and cross-OS Chromium rendering stay identical.
- **Windows closing toggle:** Pip only closes desktop windows when **Companion settings → Close selected windows at the limit** is checked (`prefs.close: true`). Multi-monitor HiDPI close-button targeting may need minor offset tuning on scaled displays.
- **Web & Android scope:** Retains `vercel.json` web deployment (`frontend/` + Python `backend/main.py` with `DATABASE_URL` SQLite/PostgreSQL). There is **no Android / Capacitor project** in `v2.x–v3.x`.
- **Security & signing:** Single-user local workspace (no multi-user auth, cloud sync, auto-updates, or database encryption), and **unsigned desktop installers** until signing/notarization credentials are configured.
- **Rollback:** Quit Traqo, restore `roadmap.db` from `<dataDir>/backups/`, and launch an earlier build against the unchanged 4-table SQLite schema.

</details>

## Support the next update

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="docs/readme/support.png">
    <img src="docs/readme/support.gif" alt="An animated controller for an optional side quest: support Traqo’s next update and the console fund." width="960">
  </picture>
</p>

If Traqo helps you turn a plan into progress, you can help fuel the next update—or the ongoing PS5 side quest. Support is completely optional, and a GitHub star means a lot too.

<p align="center">
  <a href="docs/readme/upi-qr.png"><img src="docs/readme/upi-qr.png" alt="UPI payment QR for Gurtejbir Singh, reused unchanged from the .cnote README" width="205" height="205"></a><br>
  <b>Scan with a UPI app · any amount helps.</b><br>
  <sub>Gurtejbir Singh · <code>gurtejbir.29107@okhdfcbank</code></sub>
</p>

---

<p align="center"><b>Traqo</b> — plan. focus. follow through.<br><sub>Made by <a href="https://github.com/Gurtejhundal">Gurtejbir Singh</a> · your plans, at your pace.</sub></p>
