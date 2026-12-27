// Render docs/readme/artwork.html frames using Electron's built-in Chromium, then encode via Pillow.
const { _electron: electron } = require('@playwright/test');
const { spawnSync } = require('node:child_process');
const { mkdtempSync, mkdirSync, writeFileSync, rmSync } = require('node:fs');
const { pathToFileURL } = require('node:url');
const os = require('node:os');
const path = require('node:path');

const root = path.resolve(__dirname, '..');
const python = process.env.TRAQO_BACKEND_PYTHON || path.join(root, '.venv-desktop', process.platform === 'win32' ? 'Scripts/python.exe' : 'bin/python');

(async () => {
  const output = path.join(root, 'docs/readme');
  const tmpDir = mkdtempSync(path.join(os.tmpdir(), 'traqo-readme-'));
  const env = { ...process.env };
  delete env.ELECTRON_RUN_AS_NODE;
  // Launch Electron directly against artwork.html using a tiny inline main script via -e? No, launch packaged Traqo? Better use electron's node_modules path with artwork dir!
  const helper = path.join(tmpDir, 'render-main.cjs');
  writeFileSync(helper, `
const { app, BrowserWindow } = require('electron');
app.whenReady().then(() => {
  const win = new BrowserWindow({ show: false, width: 1220, height: 620, webPreferences: { offscreen: true } });
  win.loadURL(${JSON.stringify(pathToFileURL(path.join(output, 'artwork.html')).href)});
});
`);
  const app = await electron.launch({
    executablePath: require('electron'),
    args: [helper],
    env,
  });
  try {
    const page = await app.firstWindow();
    await page.waitForFunction(() => typeof window.renderReadme === 'function');
    const fps = 10;
    for (const [kind, duration] of [['hero', 7], ['flow', 7], ['support', 5]]) {
      const dir = path.join(tmpDir, kind);
      mkdirSync(dir, { recursive: true });
      for (let i = 0; i < duration * fps; i++) {
        const b64 = await page.evaluate(({ k, t }) => window.renderReadme(k, t), { k: kind, t: i / fps });
        writeFileSync(path.join(dir, `${String(i).padStart(3, '0')}.png`), Buffer.from(b64, 'base64'));
      }
      const still = await page.evaluate((k) => window.renderReadme(k, 4.5), kind);
      writeFileSync(path.join(output, `${kind}.png`), Buffer.from(still, 'base64'));
    }
    const enc = spawnSync(python, [path.join(root, 'scripts/encode-gifs.py'), 'readme', tmpDir], { cwd: root, stdio: 'inherit' });
    if (enc.status !== 0) throw new Error(`encode-gifs.py exited ${enc.status}`);
  } finally {
    await app.close();
    rmSync(tmpDir, { recursive: true, force: true });
  }
})().catch((err) => {
  console.error(err);
  process.exit(1);
});
