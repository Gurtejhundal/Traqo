# README media

The README uses Traqo v3.0’s solid white-and-ink palette, quiet paper surfaces, crisp thin borders, and wine (`#500b1b`) accents — with zero glass blur.

| Asset | Source |
| --- | --- |
| `hero.gif`, `flow.gif`, `support.gif` | Vector illustrations authored in `artwork.html`, rendered at 10 fps with Pillow |
| `hero.png`, `flow.png`, `support.png` | Static frames from the same artwork for `prefers-reduced-motion: reduce` |
| `upi-qr.png` | Byte-for-byte copy of [the QR used by .cnote](https://github.com/Gurtejhundal/.cnote/blob/main/media/readme/upi-qr.png) |
| `../screenshots/desktop-demo.gif`, `library.png`, `overview.png`, `roadmap.png`, `import.png`, `rulebook.png`, `pip-focus.png` | Real Electron captures of Traqo v3.0 with sanitized sample plans |
| `../screenshots/pip-leap.gif`, `pip-leap.png` | Vector stage animation demonstrating Pip’s `study:leap` physics phases |

`upi-qr.png` is kept untouched (Git blob SHA `f9f7ab33d475e232664b0e765df41f266f4c1d95`). Payload:

```text
upi://pay?pa=gurtejbir.29107@okhdfcbank&pn=Gurtejbir%20Singh&cu=INR
```

## Regenerating assets

All media can be regenerated automatically on Windows via GitHub Actions:

```bash
gh workflow run media.yml --ref main
```

Or locally (requires Node.js 24, Electron, Rust, and Python 3.12 with Pillow):

```bash
node scripts/render-readme-pillow.cjs
node scripts/capture-showcase.cjs
.venv-desktop/Scripts/python.exe scripts/encode-gifs.py demo
.venv-desktop/Scripts/python.exe scripts/encode-gifs.py pip-leap
```

Every animated GIF in `README.md` is wrapped in `<picture>` with a static PNG fallback for `prefers-reduced-motion: reduce`.
