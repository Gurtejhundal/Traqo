// Capture real Traqo v3.0.0 screenshots, walkthrough frames, and Pip leap animation frames.
const { _electron: electron } = require('@playwright/test');
const { mkdtempSync, mkdirSync, rmSync, writeFileSync } = require('node:fs');
const { pathToFileURL } = require('node:url');
const os = require('node:os');
const path = require('node:path');

const root = path.resolve(__dirname, '..');

function isoDay(offset) {
  const d = new Date();
  d.setDate(d.getDate() + offset);
  return [d.getFullYear(), d.getMonth() + 1, d.getDate()].map((n) => String(n).padStart(2, '0')).join('-');
}

const datedSample = () => [
  `Week 1 / Day 1 · ${isoDay(-3)}`,
  '- Audit existing layouts and motion friction',
  '- Define solid surface and elevation tokens',
  `Week 1 / Day 2 · ${isoDay(-2)}`,
  '- Add squircle corner geometry and concentric radii',
  '- Polish typography and tabular numerals',
  `Week 1 / Day 3 · ${isoDay(-1)}`,
  '- Carry unfinished review item forward',
  '- Wire rolling progress numbers',
  `Week 2 / Day 4 · ${isoDay(0)}`,
  '- Verify magnetic pill reversals and velocity snap',
  '- Test smooth 6-dot task drag reordering',
  '- Run Pip focus sprint on Instagram distraction guard',
  `Week 2 / Day 5 · ${isoDay(1)}`,
  '- Publish Traqo v3.0.0 installers across all 5 targets',
  '- Update README walkthroughs and GIFs',
  `Week 3 / Day 6 · ${isoDay(2)}`,
  '- Gather feedback on mobile half-sheets and touch targets',
  '- Tune HiDPI multi-monitor Pip leap offsets',
].join('\n');

const leapStageHtml = `<!doctype html>
<html lang="en">
<meta charset="utf-8">
<title>Pip leap stage</title>
<style>
  html, body { margin: 0; width: 720px; height: 420px; overflow: hidden; background: #f7f7f5; font-family: "Segoe UI", system-ui, sans-serif; }
  .stage { position: relative; width: 720px; height: 420px; }
  .win { position: absolute; left: 28px; top: 24px; width: 664px; height: 372px; border-radius: 16px; background: #121214; border: 1px solid #2b2b30; box-shadow: 0 20px 50px rgba(0,0,0,.18); overflow: hidden; transition: opacity 220ms ease, transform 220ms ease; }
  .win.closed { opacity: 0; transform: scale(0.92); }
  .bar { height: 36px; display: flex; align-items: center; justify-content: space-between; padding: 0 12px 0 14px; background: #1c1c20; color: #f5f5f7; font-size: 13px; font-weight: 600; border-bottom: 1px solid #2b2b30; }
  .xbtn { width: 32px; height: 24px; display: grid; place-items: center; border-radius: 6px; color: #f5f5f7; font-size: 15px; transition: background 120ms ease; }
  .xbtn.hit { background: #c23247; color: #fff; }
  .feed { padding: 26px; display: grid; place-items: center; gap: 12px; height: 290px; color: rgba(255,255,255,.72); }
  .reel { width: 220px; height: 230px; border-radius: 16px; background: linear-gradient(155deg, #2d1420, #1e1e26 55%, #3d1624); border: 1px solid rgba(255,255,255,.1); display: grid; place-items: center; font-size: 13px; color: #ffdfc4; }
  .badge { position: absolute; left: 48px; bottom: 42px; padding: 6px 12px; border-radius: 999px; background: #500b1b; color: #fff; font-size: 12px; font-weight: 700; letter-spacing: .01em; }
  .pip-wrap { position: absolute; width: 108px; height: 108px; transform-origin: center bottom; }
  .pip-impact { transform-box: fill-box; transform-origin: center; }
</style>
<div class="stage">
  <div id="win" class="win">
    <div class="bar"><span>Instagram · Reels (blocked during focus)</span><span id="xbtn" class="xbtn">✕</span></div>
    <div class="feed"><div class="reel">“just one more reel…”</div><span>Focus timer paused · closing in <b id="cd">3</b>s</span></div>
  </div>
  <div id="badge" class="badge">Pip spotted doomscrolling!</div>
  <div id="pip" class="pip-wrap">
    <svg id="svg" viewBox="0 0 128 126" width="108" height="108">
      <g class="pip-body">
        <path id="tail" d="M89 102Q121 106 114 80" stroke="#350611" stroke-width="12" stroke-linecap="round" fill="none"/>
        <path fill="#430918" d="M38 66Q17 111 39 114H90Q107 109 89 66Z"/>
        <ellipse cx="64" cy="94" rx="20" ry="18" fill="#ffdfc4"/>
        <g id="head">
          <path d="M62 34Q59 15 46 14Q55 3 63 20Q68 3 83 10Q81 24 66 24L66 34" fill="#bc8756"/>
          <path d="M21 50Q13 8 27 16L46 29Q63 23 82 29L101 16Q114 9 107 51Q120 88 64 89Q9 88 21 50Z" fill="#590e20"/>
          <path d="M27 38L25 24L39 34M90 34L103 24L101 38" fill="#c17666"/>
          <path d="M29 64C29 43 47 36 64 48C81 36 99 43 99 64C99 90 29 90 29 64" fill="#fff0dd"/>
          <g fill="#e59290"><ellipse cx="39" cy="69" rx="6" ry="3"/><ellipse cx="89" cy="69" rx="6" ry="3"/></g>
          <g fill="none" stroke="#320810" stroke-width="3.4" stroke-linecap="round">
            <g fill="#320810"><ellipse cx="47" cy="60" rx="2" ry="4"/><ellipse cx="81" cy="60" rx="2" ry="4"/></g>
            <path id="brows" d="M39 50l15 6M89 50l-15 6"/>
            <path id="mouth" d="M58 73q6-7 12 0"/>
          </g>
        </g>
        <g fill="#741d2e"><ellipse cx="42" cy="109" rx="14" ry="7"/><ellipse cx="86" cy="109" rx="14" ry="7"/></g>
      </g>
      <g id="impact" style="display:none">
        <circle cx="96" cy="24" r="18" fill="none" stroke="#c23247" stroke-width="4"/>
        <path d="M96 4v8M116 24h-8M110 10l-6 6M82 10l6 6" stroke="#c23247" stroke-width="3.5" stroke-linecap="round"/>
        <ellipse cx="94" cy="28" rx="13" ry="10" fill="#741d2e"/>
        <g fill="#ffdfc4"><circle cx="88" cy="24" r="2.6"/><circle cx="94" cy="21" r="2.6"/><circle cx="100" cy="24" r="2.6"/><ellipse cx="94" cy="30" rx="4.5" ry="3.2"/></g>
      </g>
      <path id="bang" stroke="#c23247" stroke-width="4" stroke-linecap="round" d="M112 6v12m0 7v1"/>
    </svg>
  </div>
</div>
<script>
window.setLeapFrame = (p) => {
  const sx = 548, sy = 278, tx = 588, ty = 14;
  const dx = tx - sx, dy = ty - sy;
  const pip = document.getElementById('pip');
  const win = document.getElementById('win');
  const xbtn = document.getElementById('xbtn');
  const impact = document.getElementById('impact');
  const badge = document.getElementById('badge');
  const bang = document.getElementById('bang');
  const brows = document.getElementById('brows');
  const mouth = document.getElementById('mouth');
  const cd = document.getElementById('cd');
  let x = sx, y = sy, rot = 0, scx = 1, scy = 1;
  impact.style.display = 'none';
  xbtn.className = 'xbtn';
  win.className = 'win';
  bang.style.display = 'block';
  brows.style.display = 'block';
  mouth.setAttribute('d', 'M58 73q6-7 12 0');

  if (p < 0.16) {
    const q = p / 0.16;
    const sq = 1 + 0.24 * Math.sin(q * Math.PI * 0.5);
    scx = sq; scy = 1 / sq; rot = Math.sin(q * Math.PI * 5) * 4;
    badge.textContent = '1 · Angry crouch wind-up';
    cd.textContent = '1';
  } else if (p < 0.5) {
    const q = (p - 0.16) / 0.34;
    const ex = 1 - Math.pow(1 - q, 1.35);
    x = sx + dx * ex - Math.sin(q * Math.PI) * 95;
    y = sy + dy * q - 4 * 90 * q * (1 - q) * 0.35;
    const stretch = 1 + 0.22 * Math.sin(q * Math.PI);
    scx = 1 / stretch; scy = stretch;
    rot = -20 * Math.sin(q * Math.PI);
    badge.textContent = '2 · Parabolic leap to close button';
    cd.textContent = '0';
  } else if (p < 0.66) {
    const q = (p - 0.5) / 0.16;
    x = tx; y = ty;
    const slam = 1 + 0.26 * Math.sin(Math.min(1, q * 1.4) * Math.PI);
    scx = slam; scy = 1 / slam;
    impact.style.display = 'block';
    impact.setAttribute('transform', 'translate(0 ' + (q * -4) + ')');
    xbtn.className = 'xbtn hit';
    if (q > 0.35) win.className = 'win closed';
    badge.textContent = '3 · Paw slam! Sending WM_CLOSE';
  } else if (p < 0.88) {
    const q = (p - 0.66) / 0.22;
    const ey = q * q * (3 - 2 * q);
    x = tx - dx * q - Math.sin(q * Math.PI) * 32;
    y = ty - dy * ey - 4 * 38 * q * (1 - q);
    const stretch = 1 + 0.12 * Math.sin(q * Math.PI);
    scx = 1 / stretch; scy = stretch;
    rot = 14 * Math.sin(q * Math.PI);
    win.className = 'win closed';
    bang.style.display = 'none';
    brows.style.display = 'none';
    mouth.setAttribute('d', 'M56 68q4 7 8 0q4 7 8 0');
    badge.textContent = '4 · Return arc & smug landing';
  } else {
    const q = (p - 0.88) / 0.12;
    const bounce = Math.exp(-5 * q) * Math.cos(q * Math.PI * 3.5) * 0.2;
    scx = 1 + bounce; scy = 1 - bounce;
    win.className = 'win closed';
    bang.style.display = 'none';
    brows.style.display = 'none';
    mouth.setAttribute('d', 'M56 68q4 7 8 0q4 7 8 0');
    badge.textContent = 'Back on perch · focus saved!';
  }
  pip.style.left = Math.round(x) + 'px';
  pip.style.top = Math.round(y) + 'px';
  pip.style.transform = 'rotate(' + rot.toFixed(1) + 'deg) scale(' + scx.toFixed(3) + ', ' + scy.toFixed(3) + ')';
};
window.setLeapFrame(0.56);
</script>
</html>`;

(async () => {
  const exe = process.env.TRAQO_TEST_EXECUTABLE;
  const dataDir = mkdtempSync(path.join(os.tmpdir(), 'traqo-showcase-'));
  const docsDir = path.join(root, 'docs/screenshots');
  const framesDir = path.join(root, 'test-results/showcase-frames');
  const leapDir = path.join(root, 'test-results/pip-leap-frames');
  rmSync(framesDir, { recursive: true, force: true });
  rmSync(leapDir, { recursive: true, force: true });
  mkdirSync(docsDir, { recursive: true });
  mkdirSync(framesDir, { recursive: true });
  mkdirSync(leapDir, { recursive: true });

  let app;
  let frame = 0;
  const saveFrame = async (page) => {
    await page.evaluate(() => window.scrollTo({ top: 0, behavior: 'instant' }));
    await page.waitForTimeout(260);
    await page.screenshot({ path: path.join(framesDir, `${String(frame++).padStart(3, '0')}.png`) });
  };

  try {
    const env = { ...process.env, TRAQO_DATA_DIR: dataDir };
    delete env.ELECTRON_RUN_AS_NODE;
    if (exe) {
      delete env.TRAQO_BACKEND_PYTHON;
      delete env.TRAQO_RUST_BACKEND_BIN;
    }
    app = await electron.launch({
      executablePath: exe || require('electron'),
      args: [
        ...(process.env.TRAQO_TEST_NO_SANDBOX === '1' ? ['--no-sandbox'] : []),
        ...(exe ? [] : [root]),
      ],
      env,
    });
    const page = await app.firstWindow();
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.getByRole('heading', { name: 'Your roadmaps' }).waitFor({ timeout: 60000 });
    await saveFrame(page);

    // Seed two realistic companion roadmaps.
    await page.evaluate(async () => {
      for (const [name, text] of [
        ['Learning Rust · foundations', 'Week 1: First principles\n- Set up the toolchain\n- Understand ownership and borrowing\n- Build a small CLI\n\nWeek 2: Going deeper\n- Explore traits and generics\n- Handle errors thoughtfully\n- Write integration tests'],
        ['A calmer morning routine', 'Week 1: Start small\n- Leave the phone outside the bedroom\n- Take a ten-minute walk\n- Write three priorities\n\nWeek 2: Find your rhythm\n- Read a chapter\n- Prepare a simple breakfast\n- Reflect on what worked'],
      ]) {
        const res = await fetch('/api/roadmaps', {
          method: 'POST',
          headers: { 'Content-Type': 'application/json', 'X-Local-User-Id': 'local_owner' },
          body: JSON.stringify({ name, text }),
        });
        if (!res.ok) throw new Error(`Seed failed: ${res.status}`);
      }
    });

    // 1. Import screen & AI rulebook
    await app.evaluate(({ Menu }) => {
      const file = Menu.getApplicationMenu().items.find((item) => item.label === 'File');
      file.submenu.items.find((item) => item.label === 'New Roadmap').click();
    });
    await page.getByRole('heading', { name: 'Import a plan' }).waitFor();
    await page.getByRole('tab', { name: 'Paste text' }).click();
    await page.getByLabel('Roadmap name').fill('Traqo v3.0 · dated sprint');
    await page.getByLabel('Plan content').fill(datedSample());
    await page.waitForTimeout(250);
    await page.screenshot({ path: path.join(docsDir, 'import.png'), fullPage: true });
    await saveFrame(page);

    await page.getByRole('button', { name: 'AI rulebook', exact: true }).click();
    await page.getByRole('heading', { name: 'AI rulebook', exact: true }).waitFor();
    await page.waitForTimeout(250);
    await page.screenshot({ path: path.join(docsDir, 'rulebook.png') });
    await saveFrame(page);
    await page.getByRole('button', { name: 'Close rulebook' }).click();
    await page.waitForTimeout(220);

    // 2. Import roadmap -> dated Focus view opens directly on Today
    await page.getByRole('button', { name: 'Import roadmap', exact: true }).click();
    await page.getByRole('heading', { name: 'Traqo v3.0 · dated sprint', exact: true }).waitFor();
    await page.waitForTimeout(300);

    // Check off two tasks so progress rolls upward cleanly
    const checks = page.getByRole('button', { name: /^Mark (complete|open):/ });
    await checks.nth(0).waitFor();
    await checks.nth(0).click();
    await page.waitForTimeout(260);
    await checks.nth(1).click();
    await page.waitForTimeout(300);
    await page.screenshot({ path: path.join(docsDir, 'roadmap.png'), fullPage: true });
    await saveFrame(page);

    // 3. Switch to Overview to capture the collapsible Week Tree
    const overviewBtn = page.getByRole('button', { name: 'Overview', exact: true });
    if (await overviewBtn.count()) {
      await overviewBtn.click();
      await page.waitForTimeout(380);
      await page.screenshot({ path: path.join(docsDir, 'overview.png'), fullPage: true });
      await saveFrame(page);
    }

    // 4. Open Pip Daily Focus & Companion Settings dialog
    await page.getByRole('button', { name: 'Focus and daily progress' }).click();
    await page.getByRole('dialog', { name: 'Daily focus' }).waitFor();
    const settings = page.locator('.pip-settings summary');
    if (await settings.count()) await settings.click();
    await page.waitForTimeout(300);
    await page.screenshot({ path: path.join(docsDir, 'pip-focus.png') });
    await saveFrame(page);
    await page.getByRole('button', { name: 'Close focus panel' }).click();
    await page.waitForTimeout(220);

    // 5. Return to Library showing smiling Pip and updated wine bar
    await page.getByRole('navigation', { name: 'Primary navigation' }).getByRole('link', { name: 'Library', exact: true }).click();
    await page.getByRole('link', { name: 'Open Traqo v3.0 · dated sprint' }).waitFor();
    await page.waitForTimeout(300);
    await page.screenshot({ path: path.join(docsDir, 'library.png'), fullPage: true });
    await saveFrame(page);

    console.log(`Captured ${frame} showcase frames and 6 PNG screenshots into docs/screenshots/`);
  } finally {
    if (app) await app.close();
    rmSync(dataDir, { recursive: true, force: true });
  }

  // 6. Render Pip leap-to-close-button animation frames (real Electron Chromium, exact SVG & phase math).
  const tmpLeap = mkdtempSync(path.join(os.tmpdir(), 'traqo-leap-'));
  const htmlPath = path.join(tmpLeap, 'leap.html');
  const mainPath = path.join(tmpLeap, 'main.cjs');
  writeFileSync(htmlPath, leapStageHtml);
  writeFileSync(mainPath, `
const { app, BrowserWindow } = require('electron');
app.whenReady().then(() => {
  const win = new BrowserWindow({ show: false, width: 720, height: 420, useContentSize: true });
  win.loadURL(${JSON.stringify(pathToFileURL(htmlPath).href)});
});
`);
  const env2 = { ...process.env };
  delete env2.ELECTRON_RUN_AS_NODE;
  const leapApp = await electron.launch({
    executablePath: require('electron'),
    args: [...(process.env.TRAQO_TEST_NO_SANDBOX === '1' ? ['--no-sandbox'] : []), mainPath],
    env: env2,
  });
  try {
    const lpage = await leapApp.firstWindow();
    await lpage.setViewportSize({ width: 720, height: 420 });
    await lpage.waitForFunction(() => typeof window.setLeapFrame === 'function');
    const total = 34;
    for (let i = 0; i < total; i++) {
      await lpage.evaluate((p) => window.setLeapFrame(p), i / (total - 1));
      await lpage.waitForTimeout(40);
      await lpage.screenshot({ path: path.join(leapDir, `${String(i).padStart(3, '0')}.png`) });
    }
    await lpage.evaluate(() => window.setLeapFrame(0.55));
    await lpage.waitForTimeout(40);
    await lpage.screenshot({ path: path.join(docsDir, 'pip-leap.png') });
    console.log(`Captured ${total} Pip leap frames and pip-leap.png`);
  } finally {
    await leapApp.close();
    rmSync(tmpLeap, { recursive: true, force: true });
  }
})().catch((err) => {
  console.error(err);
  process.exit(1);
});
