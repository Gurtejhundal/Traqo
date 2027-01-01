const { test, expect, _electron: electron } = require('@playwright/test');
const { mkdtempSync, mkdirSync, readFileSync, readdirSync, rmSync } = require('node:fs');
const os = require('node:os');
const path = require('node:path');

const root = path.resolve(__dirname, '../..');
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

test('desktop imports, saves, exports, restarts, and shuts down its private service', async () => {
  const dataDir = mkdtempSync(path.join(os.tmpdir(), 'traqo-desktop-e2e-'));
  const captures = process.env.TRAQO_CAPTURE_DOCS === '1';
  const docs = path.join(root, 'docs/screenshots');
  const frames = path.join(root, 'test-results/demo-frames');
  mkdirSync(frames, { recursive: true });
  if (captures) mkdirSync(docs, { recursive: true });
  let frame = 0;
  let application;
  const errors = [];

  async function launch() {
    const env = { ...process.env, TRAQO_DATA_DIR: dataDir };
    // Remove this variable entirely: an empty Windows environment entry can
    // still select Electron's Node mode instead of starting a desktop process.
    delete env.ELECTRON_RUN_AS_NODE;
    application = await electron.launch({
      // Setup provisions the executable before either tests or packaging use it.
      executablePath: process.env.TRAQO_TEST_EXECUTABLE || require('electron'),
      args: [
        ...(process.env.TRAQO_TEST_NO_SANDBOX === '1' ? ['--no-sandbox'] : []),
        ...(process.env.TRAQO_TEST_EXECUTABLE ? [] : [root]),
      ],
      env,
    });
    const page = await application.firstWindow();
    page.on('pageerror', (error) => errors.push(error.message));
    page.on('console', (message) => { if (message.type() === 'error') console.error('Renderer:', message.text()); });
    await expect(page.getByRole('heading', { name: 'Your roadmaps' })).toBeVisible({ timeout: 60000 });
    return page;
  }

  async function capture(page, name) {
    if (!captures) return;
    await page.evaluate(() => window.scrollTo({ top: 0, behavior: 'instant' }));
    await page.screenshot({ path: path.join(frames, `${String(frame++).padStart(3, '0')}.png`) });
    if (name) await page.screenshot({ path: path.join(docs, `${name}.png`), fullPage: true });
  }

  async function newRoadmap() {
    await application.evaluate(({ Menu }) => {
      const file = Menu.getApplicationMenu().items.find((item) => item.label === 'File');
      file.submenu.items.find((item) => item.label === 'New Roadmap').click();
    });
  }

  try {
    let page = await launch();
    const origin = new URL(page.url()).origin;
    expect((await fetch(`${origin}/api/roadmaps`)).status).toBe(401);
    const badHostStatus = await new Promise((resolve, reject) => {
      require('node:http').get(`${origin}/`, { headers: { Host: 'evil.test' } }, (response) => {
        response.resume();
        resolve(response.statusCode);
      }).on('error', reject);
    });
    expect(badHostStatus).toBe(400);
    expect(await page.evaluate(() => typeof window.require)).toBe('undefined');
    expect(await page.evaluate(() => typeof window.process)).toBe('undefined');
    await capture(page);

    // Invoke the native menu directly; synthetic key events depend on OS focus.
    await newRoadmap();
    await expect(page.getByRole('heading', { name: 'Import a plan' })).toBeVisible();
    await page.getByRole('tab', { name: 'Paste text' }).click();
    await page.getByLabel('Roadmap name').fill('Product design · 4-week sprint');
    await page.getByLabel('Plan content').fill(sample);
    await capture(page, 'import');
    await page.getByRole('button', { name: 'Import roadmap', exact: true }).click();
    await expect(page.getByRole('heading', { name: 'Product design · 4-week sprint', exact: true })).toBeVisible();
    const roadmapURL = page.url();
    await capture(page);
    // Detail initially opens in overview; focus a section to reach task controls.
    const focus = page.getByRole('button', { name: 'Focus', exact: true });
    if (await focus.count()) await focus.click();
    const checks = page.getByRole('button', { name: /^Mark (complete|open):/ });
    await expect(checks.first()).toBeVisible();
    await checks.nth(0).click();
    await expect(checks.nth(0)).toHaveAttribute('aria-pressed', 'true');
    await expect(checks.nth(0)).toBeEnabled();
    await capture(page);
    await checks.nth(1).click();
    await expect(checks.nth(1)).toHaveAttribute('aria-pressed', 'true');
    await expect(checks.nth(1)).toBeEnabled();
    await expect(page.getByRole('progressbar', { name: 'Roadmap completion', exact: true })).toHaveAttribute('aria-valuenow', '13');
    await capture(page, 'roadmap');
    await page.reload();
    await expect(page.getByRole('progressbar', { name: 'Roadmap completion', exact: true })).toHaveAttribute('aria-valuenow', '13');

    // Native export dialogs are redirected to the isolated test directory.
    await application.evaluate(({ session }, dir) => {
      global.__traqoDownloads = [];
      session.defaultSession.on('will-download', (_event, item) => {
        global.__traqoDownloads.push({ filename: item.getFilename(), url: item.getURL() });
        item.setSavePath(`${dir}/${item.getFilename()}`);
      });
    }, dataDir);
    for (const format of ['PDF', 'Word']) {
      await page.getByRole('button', { name: /Save As/ }).click();
      await page.getByRole('menuitem', { name: new RegExp(format, 'i') }).click();
      const extension = format === 'PDF' ? '.pdf' : '.docx';
      try {
        await expect.poll(() => readdirSync(dataDir).some((file) => file.endsWith(extension)), { timeout: 15000 }).toBe(true);
      } catch (error) {
        console.error('Export diagnostics:', format, readdirSync(dataDir), await application.evaluate(() => global.__traqoDownloads), await page.locator('.inline-error').allTextContents());
        throw error;
      }
      const filename = path.join(dataDir, readdirSync(dataDir).find((file) => file.endsWith(extension)));
      await expect.poll(() => { try { return readFileSync(filename).length; } catch { return 0; } }).toBeGreaterThan(100);
      const bytes = readFileSync(filename);
      expect(bytes.subarray(0, format === 'PDF' ? 4 : 2).toString()).toBe(format === 'PDF' ? '%PDF' : 'PK');
    }

    // Re-import real exports to exercise frozen DOCX/PDF native dependencies.
    for (const extension of ['.docx', '.pdf']) {
      await newRoadmap();
      await expect(page.getByRole('heading', { name: 'Import a plan' })).toBeVisible();
      const name = `Round-trip ${extension}`;
      await page.getByLabel('Roadmap name').fill(name);
      await page.locator('#roadmap-file').setInputFiles(path.join(dataDir, readdirSync(dataDir).find((file) => file.endsWith(extension))));
      await page.getByRole('button', { name: 'Import roadmap', exact: true }).click();
      await expect(page.getByRole('heading', { name, exact: true })).toBeVisible();
      await expect(page.getByRole('progressbar', { name: 'Roadmap completion', exact: true })).toBeVisible();
      await page.getByRole('navigation', { name: 'Primary navigation' }).getByRole('link', { name: 'Library', exact: true }).click();
      page.once('dialog', (dialog) => dialog.accept());
      await page.getByRole('button', { name: `Delete ${name}`, exact: true }).click();
      await expect(page.getByRole('link', { name: `Open ${name}`, exact: true })).toHaveCount(0);
    }

    // Additional sample plans are isolated to this disposable profile.
    await page.evaluate(async () => {
      for (const [name, text] of [
        ['Learning Rust · foundations', 'Week 1: First principles\n- Set up the toolchain\n- Understand ownership and borrowing\n- Build a small CLI\n\nWeek 2: Going deeper\n- Explore traits and generics\n- Handle errors thoughtfully\n- Write integration tests'],
        ['A calmer morning routine', 'Week 1: Start small\n- Leave the phone outside the bedroom\n- Take a ten-minute walk\n- Write three priorities\n\nWeek 2: Find your rhythm\n- Read a chapter\n- Prepare a simple breakfast\n- Reflect on what worked'],
      ]) {
        const response = await fetch('/api/roadmaps', { method: 'POST', headers: { 'Content-Type': 'application/json', 'X-Local-User-Id': 'local_owner' }, body: JSON.stringify({ name, text }) });
        if (!response.ok) throw new Error(`Sample import failed: ${response.status}`);
      }
    });
    await page.getByRole('navigation', { name: 'Primary navigation' }).getByRole('link', { name: 'Library', exact: true }).click();
    await page.reload();
    await expect(page.getByRole('link', { name: /^Open / })).toHaveCount(3);
    await expect(page.getByRole('link', { name: 'Open Product design · 4-week sprint' })).toBeVisible();
    await capture(page, 'library');
    await application.close();
    application = undefined;
    await expect.poll(async () => { try { await fetch(`${origin}/api/`); return false; } catch { return true; } }).toBe(true);

    page = await launch();
    await page.getByRole('link', { name: 'Open Product design · 4-week sprint' }).click();
    await expect(page.getByRole('progressbar', { name: 'Roadmap completion', exact: true })).toHaveAttribute('aria-valuenow', '13');
    expect(new URL(roadmapURL).pathname).toBe(new URL(page.url()).pathname);
    expect(errors).toEqual([]);
  } finally {
    if (application) await application.close();
    rmSync(dataDir, { recursive: true, force: true });
  }
});

test('dated roadmaps, carry-over review, drag grip, and saved order persist across restart', async () => {
  const dataDir = mkdtempSync(path.join(os.tmpdir(), 'traqo-desktop-dated-'));
  let application;
  const errors = [];

  function isoDay(offset) {
    const d = new Date();
    d.setDate(d.getDate() + offset);
    return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
  }

  async function launch() {
    const env = { ...process.env, TRAQO_DATA_DIR: dataDir };
    delete env.ELECTRON_RUN_AS_NODE;
    application = await electron.launch({
      executablePath: process.env.TRAQO_TEST_EXECUTABLE || require('electron'),
      args: [
        ...(process.env.TRAQO_TEST_NO_SANDBOX === '1' ? ['--no-sandbox'] : []),
        ...(process.env.TRAQO_TEST_EXECUTABLE ? [] : [root]),
      ],
      env,
    });
    const page = await application.firstWindow();
    page.on('pageerror', (error) => errors.push(error.message));
    page.on('console', (message) => { if (message.type() === 'error') console.error('Renderer:', message.text()); });
    await expect(page.getByRole('heading', { name: 'Your roadmaps' })).toBeVisible({ timeout: 60000 });
    return page;
  }

  async function taskTitles(page) {
    return page.locator('.task-item .task-title').evaluateAll((els) =>
      els.map((el) => el.childNodes[0].textContent.trim()),
    );
  }

  try {
    const older = isoDay(-4);
    const yesterday = isoDay(-1);
    const today = isoDay(0);
    const tomorrow = isoDay(1);
    const later = isoDay(3);

    const datedText = [
      `Day 0 ${older}`,
      '- Too old task',
      `Day 1 ${yesterday}`,
      '- Carry me forward',
      '- Skip me once',
      `Day 2 ${today}`,
      '- Today alpha',
      '- Today beta',
      `Day 3 ${tomorrow}`,
      '- Tomorrow preview item',
    ].join('\n');

    const gapText = [
      `Future ${later}`,
      '- Later milestone',
    ].join('\n');

    let page = await launch();
    const created = await page.evaluate(async ({ datedText, gapText }) => {
      const headers = { 'Content-Type': 'application/json', 'X-Local-User-Id': 'local_owner' };
      const r1 = await fetch('/api/roadmaps', { method: 'POST', headers, body: JSON.stringify({ name: 'Dated Sprint', text: datedText }) });
      const r2 = await fetch('/api/roadmaps', { method: 'POST', headers, body: JSON.stringify({ name: 'Gap Plan', text: gapText }) });
      if (!r1.ok || !r2.ok) throw new Error(`Seed failed: ${r1.status} / ${r2.status}`);
      return [await r1.json(), await r2.json()];
    }, { datedText, gapText });
    expect(created[0].tasks).toBe(6);

    // Dated roadmap opens directly on today, collapses Past, previews Tomorrow, and offers 3-day carry-over only.
    await page.reload();
    await page.getByRole('link', { name: 'Open Dated Sprint' }).click();
    await expect(page.getByRole('heading', { name: `Day 2 ${today}` })).toBeVisible();
    await expect(page.locator('.toc-list details')).not.toHaveAttribute('open', /.*/);
    await expect(page.locator('.toc-list summary')).toContainText('Past (2)');
    await expect(page.getByRole('button', { name: new RegExp(`Tomorrow · ${tomorrow}`) })).toBeVisible();

    const carrySummary = page.locator('.daily-card summary', { hasText: '2 unfinished tasks from the last 3 days' });
    await expect(carrySummary).toBeVisible();
    await carrySummary.click();
    await expect(page.locator('.daily-card label', { hasText: 'Too old task' })).toHaveCount(0);
    await page.locator('.daily-card label', { hasText: 'Skip me once' }).locator('input[type="checkbox"]').uncheck();
    await page.getByRole('button', { name: 'Add to…' }).click();
    await page.getByRole('button', { name: 'Move selected' }).click();

    await expect(page.locator('.daily-card summary')).toHaveCount(0);
    await expect(page.locator('.task-item', { hasText: 'Carry me forward' }).locator('.carry-source')).toHaveText(`from ${yesterday}`);
    expect(await taskTitles(page)).toEqual(['Today alpha', 'Today beta', 'Carry me forward']);

    // Drag the moved task via the left-hand six-dot grip to the top of today.
    const srcGrip = page.getByRole('button', { name: 'Reorder Carry me forward' });
    const dstRow = page.locator('.task-item').first();
    const srcBox = await srcGrip.boundingBox();
    const dstBox = await dstRow.boundingBox();
    await page.mouse.move(srcBox.x + srcBox.width / 2, srcBox.y + srcBox.height / 2);
    await page.mouse.down();
    await page.mouse.move(dstBox.x + dstBox.width / 2, dstBox.y + 4, { steps: 6 });
    await page.mouse.up();
    await expect.poll(() => taskTitles(page)).toEqual(['Carry me forward', 'Today alpha', 'Today beta']);

    // Use existing down button to move it into the middle slot.
    await page.getByRole('button', { name: 'Move down: Carry me forward' }).click();
    await expect.poll(() => taskTitles(page)).toEqual(['Today alpha', 'Carry me forward', 'Today beta']);

    // Filtered reorder preserves the position of hidden tasks.
    await page.getByRole('button', { name: 'Mark complete: Today alpha' }).click();
    await expect(page.getByRole('button', { name: 'Mark open: Today alpha' })).toHaveAttribute('aria-pressed', 'true');
    await page.getByRole('button', { name: 'Open', exact: true }).click();
    await expect.poll(() => taskTitles(page)).toEqual(['Carry me forward', 'Today beta']);
    const filtSrc = page.getByRole('button', { name: 'Reorder Today beta' });
    const filtDst = page.locator('.task-item').first();
    await filtSrc.scrollIntoViewIfNeeded();
    await page.evaluate(() => new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r))));
    const fSrcBox = await filtSrc.boundingBox();
    const fDstBox = await filtDst.boundingBox();
    const dragInfo = await page.evaluate(({ sx, sy, dx, dy }) => {
      const hit = document.elementFromPoint(sx, sy);
      return {
        scrollY: window.scrollY,
        hitTag: hit ? `${hit.tagName}.${hit.className}` : null,
        hitLabel: hit?.closest('button')?.getAttribute('aria-label') || null,
        sx, sy, dx, dy,
      };
    }, {
      sx: fSrcBox.x + fSrcBox.width / 2,
      sy: fSrcBox.y + fSrcBox.height / 2,
      dx: fDstBox.x + fDstBox.width / 2,
      dy: fDstBox.y + 4,
    });
    console.log('Filtered drag info:', JSON.stringify(dragInfo));
    await page.mouse.move(fSrcBox.x + fSrcBox.width / 2, fSrcBox.y + fSrcBox.height / 2);
    await page.mouse.down();
    await page.mouse.move(fDstBox.x + fDstBox.width / 2, fDstBox.y + 4, { steps: 6 });
    await page.mouse.up();
    await expect.poll(() => taskTitles(page)).toEqual(['Today beta', 'Carry me forward']);
    await page.getByRole('button', { name: 'All', exact: true }).click();
    await expect.poll(() => taskTitles(page)).toEqual(['Today alpha', 'Today beta', 'Carry me forward']);

    // Restart Electron and verify task order, original-date label, and one-time review dismissal persist.
    await application.close();
    application = undefined;
    page = await launch();
    await page.getByRole('link', { name: 'Open Dated Sprint' }).click();
    await expect(page.getByRole('heading', { name: `Day 2 ${today}` })).toBeVisible();
    await expect(page.locator('.daily-card summary')).toHaveCount(0);
    await expect.poll(() => taskTitles(page)).toEqual(['Today alpha', 'Today beta', 'Carry me forward']);
    await expect(page.locator('.task-item', { hasText: 'Carry me forward' }).locator('.carry-source')).toHaveText(`from ${yesterday}`);

    // Gap dated roadmap explains empty today and distinguishes next planned day.
    await page.getByRole('navigation', { name: 'Primary navigation' }).getByRole('link', { name: 'Library', exact: true }).click();
    await page.getByRole('link', { name: 'Open Gap Plan' }).click();
    await expect(page.getByText(`Nothing planned for today · ${today}`)).toBeVisible();
    await expect(page.getByRole('button', { name: new RegExp(`Next planned day · ${later}`) })).toBeVisible();
    await expect(page.getByRole('button', { name: /^Tomorrow ·/ })).toHaveCount(0);

    expect(errors).toEqual([]);
  } finally {
    if (application) await application.close();
    rmSync(dataDir, { recursive: true, force: true });
  }
});
