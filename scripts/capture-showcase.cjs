// Capture real Traqo + Pip v2.0 screenshots and animated walkthrough frames from the packaged app.
const { _electron: electron } = require('@playwright/test');
const { mkdtempSync, mkdirSync, rmSync } = require('node:fs');
const os = require('node:os');
const path = require('node:path');

const root = path.resolve(__dirname, '..');
const sample = `# Product design · 4-week sprint

## Week 1: Discover the problem
- Interview five people about their daily planning habits
- Map the current journey and identify friction
- Write a focused problem statement
- Review research with the team

## Week 2: Explore directions
- Sketch three possible approaches
- Build a low-fidelity prototype
- Run a quick usability study
- Capture findings and decide what to refine

## Week 3: Make it tangible
- Design the core screens
- Document reusable components
- Prototype the end-to-end experience
- Review accessibility and keyboard navigation

## Week 4: Ship and learn
- Prepare the handoff
- Test the release with real users
- Measure the first week of usage
- Write a retrospective and next steps`;

(async () => {
  const exe = process.env.TRAQO_TEST_EXECUTABLE || path.join(root, 'release/win-unpacked/Traqo.exe');
  const dataDir = mkdtempSync(path.join(os.tmpdir(), 'traqo-showcase-'));
  const docsDir = path.join(root, 'docs/screenshots');
  const framesDir = path.join(root, 'test-results/showcase-frames');
  rmSync(framesDir, { recursive: true, force: true });
  mkdirSync(docsDir, { recursive: true });
  mkdirSync(framesDir, { recursive: true });

  let app;
  let frame = 0;
  const saveFrame = async (page) => {
    await page.evaluate(() => window.scrollTo({ top: 0, behavior: 'instant' }));
    await page.waitForTimeout(250);
    await page.screenshot({ path: path.join(framesDir, `${String(frame++).padStart(3, '0')}.png`) });
  };

  try {
    const env = { ...process.env, TRAQO_DATA_DIR: dataDir };
    delete env.ELECTRON_RUN_AS_NODE;
    delete env.TRAQO_BACKEND_PYTHON;
    delete env.TRAQO_RUST_BACKEND_BIN;
    app = await electron.launch({
      executablePath: exe,
      args: process.env.TRAQO_TEST_NO_SANDBOX === '1' ? ['--no-sandbox'] : [],
      env,
    });
    const page = await app.firstWindow();
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.getByRole('heading', { name: 'Your roadmaps' }).waitFor({ timeout: 60000 });
    // Keep floating desktop pet off during main-window captures; we capture Pip in navbar + Focus dialog.
    await saveFrame(page);

    // Seed two calm companion plans first so the final library looks lived-in and realistic.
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

    // 1. Navigate to Import a plan + capture AI Rulebook modal
    await app.evaluate(({ Menu }) => {
      const file = Menu.getApplicationMenu().items.find((item) => item.label === 'File');
      file.submenu.items.find((item) => item.label === 'New Roadmap').click();
    });
    await page.getByRole('heading', { name: 'Import a plan' }).waitFor();
    await page.getByRole('tab', { name: 'Paste text' }).click();
    await page.getByLabel('Roadmap name').fill('Product design · 4-week sprint');
    await page.getByLabel('Plan content').fill(sample);
    await page.screenshot({ path: path.join(docsDir, 'import.png'), fullPage: true });
    await saveFrame(page);

    await page.getByRole('button', { name: 'AI rulebook', exact: true }).click();
    await page.getByRole('heading', { name: 'AI rulebook', exact: true }).waitFor();
    await page.waitForTimeout(250);
    await page.screenshot({ path: path.join(docsDir, 'rulebook.png') });
    await saveFrame(page);
    await page.getByRole('button', { name: 'Close rulebook' }).click();
    await page.waitForTimeout(200);

    // 2. Import roadmap & enter Focus view
    await page.getByRole('button', { name: 'Import roadmap', exact: true }).click();
    await page.getByRole('heading', { name: 'Product design · 4-week sprint', exact: true }).waitFor();
    const focusBtn = page.getByRole('button', { name: 'Focus', exact: true });
    if (await focusBtn.count()) await focusBtn.click();
    await saveFrame(page);

    // Check off two tasks in real time for walkthrough frames
    const checks = page.getByRole('button', { name: /^Mark (complete|open):/ });
    await checks.nth(0).waitFor();
    await checks.nth(0).click();
    await page.waitForTimeout(200);
    await saveFrame(page);
    await checks.nth(1).click();
    await page.waitForTimeout(300);
    await page.screenshot({ path: path.join(docsDir, 'roadmap.png'), fullPage: true });
    await saveFrame(page);

    // 3. Open Pip Focus & Companion Settings dialog
    await page.getByRole('button', { name: 'Focus and daily progress' }).click();
    await page.getByRole('dialog', { name: 'Daily focus' }).waitFor();
    await page.waitForTimeout(250);
    await page.screenshot({ path: path.join(docsDir, 'pip-focus.png') });
    await saveFrame(page);
    await page.getByRole('button', { name: 'Close focus panel' }).click();
    await page.waitForTimeout(200);

    // 4. Return to Library showing smiling Pip and updated 13% wine bar
    await page.getByRole('navigation', { name: 'Primary navigation' }).getByRole('link', { name: 'Library', exact: true }).click();
    await page.getByRole('link', { name: 'Open Product design · 4-week sprint' }).waitFor();
    await page.waitForTimeout(250);
    await page.screenshot({ path: path.join(docsDir, 'library.png'), fullPage: true });
    await saveFrame(page);

    console.log(`Captured ${frame} showcase frames and 5 PNG screenshots into docs/screenshots/`);
  } finally {
    if (app) await app.close();
    rmSync(dataDir, { recursive: true, force: true });
  }
})().catch((err) => {
  console.error(err);
  process.exit(1);
});
