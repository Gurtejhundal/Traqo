<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="docs/readme/hero.png">
    <img src="docs/readme/hero.gif" alt="Traqo v2.0 — big plans, small steady wins. A calm white-and-ink roadmap illustration with wine checkboxes, Pip focus, and a local Rust engine." width="1200">
  </picture>
</p>

<p align="center"><b>your next chapter, one checkbox at a time.</b><br>Turn a PDF, a Word document, or that very ambitious pasted plan into a roadmap you can actually follow — now powered by a native Rust engine with Pip beside you.</p>

<p align="center">
  <a href="#get-the-app"><b>↓ Get the app</b></a> &nbsp; · &nbsp;
  <a href="#see-it-in-action"><b>See it in action</b></a> &nbsp; · &nbsp;
  <a href="#meet-pip"><b>Meet Pip</b></a> &nbsp; · &nbsp;
  <a href="#run-from-source"><b>Run from source</b></a> &nbsp; · &nbsp;
  <a href="#support-the-next-update"><b>The side quest 🎮</b></a>
</p>

<p align="center"><code>Linux · Windows x64/ARM64 · macOS</code> &nbsp; <code>offline ready</code> &nbsp; <code>no account</code> &nbsp; <code>Rust engine</code> &nbsp; <code>local SQLite</code></p>

---

## From “saved for later” to “done.”

The study plan is in a PDF. The project roadmap is in a chat. The next step is somewhere on page 37.

**Traqo gives the plan a place to live.** Import it, keep its sections and useful context, then work through one clear area at a time. Check something off. Add a note. Let **Pip** keep the timer and guard your focus. Come back tomorrow with your progress still right where you left it.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/readme/flow.png">
  <img src="docs/readme/flow.gif" alt="Illustrated workflow: bring a plan with PDF, DOCX, pasted text, or the AI rulebook; stay focused with Pip; and save progress locally in SQLite via Rust." width="1200">
</picture>

<sub>The animations above illustrate the workflow. The captures below come straight from the real packaged Traqo + Pip v2.0 desktop app.</sub>

## Get the app

Pick your computer. Bring a plan. Start with today.

<table>
  <tr>
    <td colspan="2" valign="top">
      <h3><img src="docs/readme/os/windows.svg" width="22" height="22" alt="Windows"> &nbsp; Windows</h3>
      <p>Recommended desktop build — drag tasks, open dated plans on today, and work locally offline.</p>
      <p>
        <a href="https://github.com/Gurtejhundal/Traqu/releases/download/v2.1.0/Traqo-2.1.0-win-x64.exe"><b>↓ Windows x64 (Intel / AMD)</b></a>
        &nbsp; · &nbsp;
        <a href="https://github.com/Gurtejhundal/Traqu/releases/download/v2.1.0/Traqo-2.1.0-win-arm64.exe"><b>↓ Windows ARM64</b></a>
      </p>
      <sub>Windows 10 / 11 (x64) · Windows 11 (ARM64) · NSIS setup installer (<code>.exe</code>)</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3><img src="docs/readme/os/apple.svg" width="22" height="22" alt="macOS"> &nbsp; macOS</h3>
      <p>Apple Silicon and Intel builds.</p>
      <p>
        <a href="https://github.com/Gurtejhundal/Traqu/releases/download/v2.1.0/Traqo-2.1.0-mac-arm64.dmg"><b>↓ Apple Silicon (DMG)</b></a> &nbsp; · &nbsp; <a href="https://github.com/Gurtejhundal/Traqu/releases/download/v2.1.0/Traqo-2.1.0-mac-arm64.zip">ZIP</a><br>
        <a href="https://github.com/Gurtejhundal/Traqu/releases/download/v2.1.0/Traqo-2.1.0-mac-x64.dmg"><b>↓ Intel (DMG)</b></a> &nbsp; · &nbsp; <a href="https://github.com/Gurtejhundal/Traqu/releases/download/v2.1.0/Traqo-2.1.0-mac-x64.zip">ZIP</a>
      </p>
      <sub>macOS 13 or newer · DMG or ZIP</sub>
    </td>
    <td width="50%" valign="top">
      <h3><img src="docs/readme/os/linux.svg" width="22" height="22" alt="Linux"> &nbsp; Linux</h3>
      <p>64-bit Intel / AMD desktop packages.</p>
      <p>
        <a href="https://github.com/Gurtejhundal/Traqu/releases/download/v2.1.0/Traqo-2.1.0-linux-x86_64.AppImage"><b>↓ AppImage (x86_64)</b></a><br>
        <a href="https://github.com/Gurtejhundal/Traqu/releases/download/v2.1.0/Traqo-2.1.0-linux-amd64.deb"><b>↓ DEB (amd64)</b></a>
      </p>
      <sub>Ubuntu 22.04+ baseline · no Linux ARM build</sub>
    </td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/Gurtejhundal/Traqu/releases/latest"><b>↓ Open latest release (v2.1.0)</b></a>
  &nbsp; · &nbsp;
  <a href="https://github.com/Gurtejhundal/Traqu/releases/download/v2.1.0/SHA256SUMS.txt"><b>SHA-256 checksums</b></a>
  &nbsp; · &nbsp;
  <a href="https://github.com/Gurtejhundal/Traqu/releases">All releases</a>
</p>

<details>
<summary>Installation help, platform notes &amp; earlier releases</summary>

- **Windows:** run the setup `.exe` and choose an installation folder.
- **macOS:** open the `.dmg` and drag **Traqo** to Applications (or extract the `.zip`).
- **Linux:** install the `.deb` with your package manager, or make the `.AppImage` executable and open it (may need FUSE 2). Linux ARM builds are not provided.
- **Android:** not part of the `v2.1.0` desktop line. The earlier `v1.8.2` desktop and `android-v1.8.2` releases remain available under [All releases](https://github.com/Gurtejhundal/Traqu/releases) and on `backup/main-v1.8.2`, alongside [`v2.0.0`](https://github.com/Gurtejhundal/Traqu/releases/tag/v2.0.0).
- **Verify downloads:** run `sha256sum -c SHA256SUMS.txt` (or `Get-FileHash <file> -Algorithm SHA256` on Windows).
- **Signing &amp; updates:** all desktop builds are currently **unsigned** (Windows SmartScreen or macOS Privacy &amp; Security may prompt on first launch). Automatic updates are not enabled; update manually by running a newer installer—your SQLite data stays separate from the installed app.

Installed apps bundle the native Rust server (`traqo-backend`), the read-only Rust MCP binary (`traqo-mcp`), the `pdfplumber` PDF helper (`traqu-pdf-helper`), the `browser-pip` extension, and the Electron workspace. You do not need Rust, Python, or Node.js installed.

</details>

> **Latest release:** [`v2.1.0` — Dated Roadmaps & Drag Reordering](https://github.com/Gurtejhundal/Traqu/releases/tag/v2.1.0) · Drag tasks within a day using the six-dot handle (keeping up/down buttons and saved order), open dated roadmaps on today with collapsed **Past** days, preview **Tomorrow** or **Next planned day**, and review unfinished tasks from the last 3 days once. See [`CHANGELOG.md`](CHANGELOG.md) for details.

## See it in action

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="docs/screenshots/roadmap.png">
    <img src="docs/screenshots/desktop-demo.gif" alt="Real packaged Traqo + Pip v2.0 walkthrough: browse the library, import a roadmap, view the AI rulebook, complete tasks, open Pip’s daily focus panel, and return to the library." width="1080">
  </picture>
</p>

<p align="center"><sub>Real packaged Electron captures (v2.0.0) · sample plans · no personal workspace data</sub></p>

<table>
  <tr><th>Your plans, together</th><th>One section, in focus</th></tr>
  <tr>
    <td valign="top"><a href="docs/screenshots/library.png"><img src="docs/screenshots/library.png" alt="Traqo library with Pip companion, three sample roadmaps, and completion progress" width="460"></a></td>
    <td valign="top"><a href="docs/screenshots/roadmap.png"><img src="docs/screenshots/roadmap.png" alt="A focused roadmap section with contents navigation, Continue roadmap button, wine checkmarks, and progress" width="460"></a></td>
  </tr>
  <tr><th>Pip keeps time & streaks</th><th>Copy-ready AI rulebook</th></tr>
  <tr>
    <td valign="top"><a href="docs/screenshots/pip-focus.png"><img src="docs/screenshots/pip-focus.png" alt="Pip daily focus dialog showing streak progress, timer selector, Start focus button, and Companion settings" width="460"></a></td>
    <td valign="top"><a href="docs/screenshots/rulebook.png"><img src="docs/screenshots/rulebook.png" alt="AI rulebook dialog with copyable prompt instructions for generating importable Traqo study plans" width="460"></a></td>
  </tr>
</table>

<details>
<summary>Take a closer look at importing a plan</summary>

![Paste a roadmap or upload a document](docs/screenshots/import.png)

</details>

## Meet Pip

Pip is a quiet, wine-colored desktop cat companion built directly into Traqo:

- **Focus sessions & daily streaks:** pick `2`, `5`, `15`, `25`, or `45` minutes, track daily active dots, and pause automatically after 3 idle minutes.
- **Moods & sounds:** awake, happy, sleepy, bored, dizzy on quick pets, and angry during distraction warnings (with optional `chirp.wav`, `trill.wav`, and `yowl.wav` alerts).
- **Floating desktop companion:** optional always-on-top window whose eyes gently follow your cursor.
- **Browser focus (`browser-pip/`):** load the unpacked extension in Chrome or Edge to keep regular YouTube lectures open while warning before closing Shorts, Reels, sustained social feeds, or extended WhatsApp Web chats (15 min limit).
- **Windows desktop app nudges:** optionally pause focus and warn 15 seconds before gently sending `WM_CLOSE` to selected distracting apps (no titles, URLs, keys, or screen contents are ever collected).
- **AI rulebook & Continue roadmap:** copy structured formatting rules into ChatGPT, Claude, or another assistant so generated plans import cleanly—or append new sections onto an existing roadmap.

## What changed in v2.0.0 (same experience, faster engine)

Traqo v2.0.0 keeps the exact `Traqo + Pip` design, 4-table SQLite database, 24 HTTP routes, identifiers, and user-data folder while replacing the Python runtime backend and MCP script with native Rust (`traqo-server` + `traqo-mcp`).

Measured locally on **Windows x64** (3-run median, pure `Traqo + Pip` Python 3.12.16 vs stripped release `traqo-server.exe`, `7.76 MB`):

| Metric | Python `desktop_server.py` | Rust `traqo-server.exe` | Change |
| --- | --- | --- | --- |
| Startup readiness | `943.5 ms` | `61.8 ms` | **15.3× faster** |
| Graceful stdin-EOF shutdown | `299.8 ms` | `3.5 ms` | **85.7× faster** |
| Idle working-set RSS | `75.32 MB` | `7.85 MB` | **9.6× lower** |
| Loaded RSS (10×40-task imports) | `76.39 MB` | `10.35 MB` | **7.4× lower** |
| 10×40-task import latency | `409.4 ms` | `144.7 ms` | **2.8× faster** |

`traqo-mcp` is a standalone `3.14 MB` zero-extra-dependency Rust stdio MCP server (`roadmap_rules`, `list_roadmaps`, `roadmap_progress`) matching `scripts/traqo_mcp.py` 9/9 over JSON-RPC. Layout-aware PDF import keeps `pdfplumber`/`pypdfium2` via the focused `traqu-pdf-helper` sidecar so tables and outline semantics stay identical.

## A little less friction. A little more follow-through.

| When your plan looks like… | Traqo helps you… |
| --- | --- |
| A long PDF, DOCX, or pasted chat response | Import it into sections and tasks |
| Weeks, phases, sprints, or several parallel tracks | Keep a structure you can navigate |
| Notes, tables, code, and supporting material | Keep useful context with the roadmap |
| Too much to look at all at once | Choose a section and focus on the next step |
| “I should probably revisit this” | Add notes, checklists, counters, bookmarks, labels, or due dates |
| A plan you want to take elsewhere | Export to PDF or Word |
| Something you want to keep to yourself | Work locally, with no account or hosted sign-in |

**Your work stays on your computer.** The desktop app starts its own private local service and saves roadmaps in SQLite inside your OS user-data folder, with daily pre-startup snapshots under `backups/roadmap-YYYY-MM-DD.db`. Updating the app keeps that folder separate from the installed program.

Use **File → Show Data Folder** to find your workspace and **File → Show Logs** for diagnostics. On Linux and Windows, press **Alt** to reveal the menu.

## Small shortcuts. Useful momentum.

| Action | Linux / Windows | macOS |
| --- | --- | --- |
| New roadmap | `Ctrl + N` | `Cmd + N` |
| Back to the library | `Ctrl + Shift + L` | `Cmd + Shift + L` |
| Reload the workspace | `Ctrl + R` | `Cmd + R` |

## Agent / MCP integration

Traqo exposes three **read-only** stdio MCP tools (`roadmap_rules`, `list_roadmaps`, `roadmap_progress`) reading your local `roadmap.db` in `?mode=ro` mode:

- **Packaged Rust binary (no Python needed):** `traqo-mcp` (or `traqo-mcp.exe` inside the installed `resources/backend/traqo-backend/` folder)
- **Source Python fallback:** `uv run --script scripts/traqo_mcp.py` (configured in `.mcp.json` and `.codex/config.toml`; requires `mcp>=1.20,<2`)

## Run from source

For development, use **Node.js 24**, **Rust stable** (`rustfmt`, `clippy`), and **Python 3.12** (used for building `traqu-pdf-helper` and running differential reference tests):

```bash
npm ci
npm run setup
npm start
```

Build an installer for your current OS with `npm run dist`. Output goes into `release/`. Each OS and CPU architecture builds natively in [`.github/workflows/desktop.yml`](.github/workflows/desktop.yml).

| Need the details? | Start here |
| --- | --- |
| Desktop architecture, builds, tests, and moving an existing database | [Desktop guide](docs/DESKTOP.md) |
| Release notes, verified benchmarks, and rollback steps | [Changelog](CHANGELOG.md) |
| Rust ADRs, Tauri 2 evaluation, `pdfplumber` research, and obligations report | [`rust/DECISIONS.md`](rust/DECISIONS.md) · [`rust/MAP.md`](rust/MAP.md) |
| Run the web app and API separately, or use the Windows browser launcher | [Development guide](docs/DEVELOPMENT.md) |
| Source and regeneration notes for these animations | [README media](docs/readme/README.md) |

React + Vite for the workspace and Pip companion. Rust (`axum`, `tokio`, `rusqlite`) for the local desktop engine and MCP server, plus `traqu-pdf-helper` (`pdfplumber`) for layout-aware PDF import. Electron 45 for the desktop shell.

<details>
<summary>Practical limits, platform scope & rollback</summary>

- **PDFs:** Selectable text is required; scanned image PDFs need OCR before import. `traqu-pdf-helper` still bundles Python `pdfplumber`/`pypdfium2` to preserve visual table/outline fidelity.
- **Tauri 2:** Evaluated in [`rust/research/tauri-evaluation.md`](rust/research/tauri-evaluation.md); Electron 45 is retained for v2.0.0 so header-injected tokens, `will-download`, floating Pip transparency, cursor gaze, system idle pause, audio autoplay, and cross-OS Chromium rendering stay identical.
- **`rust-anything` obligations:** `obligations --check` on `backend/` exits `1` (`338` uncovered items + `5` unattested families; `0` waived/attested). See [`rust/research/obligations-report.md`](rust/research/obligations-report.md).
- **Web & Android scope:** Pure `Traqo + Pip` retains `vercel.json` web deployment (`frontend/` + Python `backend/main.py` with `DATABASE_URL` SQLite/PostgreSQL). There is **no Android / Capacitor project** in this baseline.
- **Security & signing:** Single-user local workspace (`local_owner` is not multi-user auth), no cloud sync, no automatic updates, no database encryption, and **unsigned installers** until signing/notarization credentials are configured.
- **Rollback:** Quit Traqo, restore `roadmap.db` from `<dataDir>/backups/` (or your own external backup), and launch the previous `Traqo` build against the unchanged 4-table SQLite schema.

</details>

## Support the next update

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="docs/readme/support.png">
    <img src="docs/readme/support.gif" alt="An animated controller for an optional side quest: support Traqo’s next update and the console fund." width="960">
  </picture>
</p>

If Traqo helps you turn a plan into progress, you can help fuel the next update—or the ongoing PS5 side quest. Support is completely optional, and a GitHub star is appreciated too.

<p align="center">
  <a href="docs/readme/upi-qr.png"><img src="docs/readme/upi-qr.png" alt="UPI payment QR for Gurtejbir Singh, reused unchanged from the .cnote README" width="205" height="205"></a><br>
  <b>Scan with a UPI app · any amount helps.</b><br>
  <sub>Gurtejbir Singh · <code>gurtejbir.29107@okhdfcbank</code></sub>
</p>

---

<p align="center"><b>Traqo</b> — plan. focus. follow through.<br><sub>Made by <a href="https://github.com/Gurtejhundal">Gurtejbir Singh</a> · your plans, at your pace.</sub></p>
