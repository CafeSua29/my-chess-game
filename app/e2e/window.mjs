// UI test of roadmap 53: the window. The three modes of the screen from the settings and by key, the
// title bar the page draws on Windows, the size of the interface, the menu of the Esc key with the clock
// standing meanwhile, the window coming back as it was left, and quitting from the menu.
// It covers the screen for a moment. Needs "electron-vite build" output in app/out and a debug
// chess-host; "npm run e2e" does both.
// Usage: node app/e2e/window.mjs
import fs from 'node:fs';
import path from 'node:path';
import { closeWindow, launchApp, openPage, outDir, rerunUnderXvfb } from './launch.mjs';

const TIMEOUT_MS = 120_000;
const PROFILE = 'profile-window';
const shotsDir = path.join(outDir, 'window');
/** Only Windows has a borderless mode and a title bar drawn by the page. */
const isWindows = process.platform === 'win32';

function check(condition, message) {
  if (!condition) throw new Error(message);
}

const step = (text) => console.log(`✓ ${text}`);
const same = (one, other) => JSON.stringify(one) === JSON.stringify(other);

/** What main knows of the game window. */
const look = (app) =>
  app.evaluate(({ BrowserWindow, screen }) => {
    const window = BrowserWindow.getAllWindows().find((entry) => entry.isVisible());
    return {
      bounds: window.getBounds(),
      screen: screen.getDisplayMatching(window.getBounds()).bounds,
      full: window.isFullScreen(),
      resizable: window.isResizable(),
      maximized: window.isMaximized(),
      zoom: Math.round(window.webContents.getZoomFactor() * 100),
    };
  });

/** Waits until the window is as `wanted` says: the system takes a moment to move it. */
async function until(app, wanted, what) {
  let seen;
  for (let tries = 0; tries < 50; tries += 1) {
    seen = await look(app);
    if (wanted(seen)) return seen;
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
  throw new Error(`${what}: the window is ${JSON.stringify(seen)}`);
}

async function open(errors) {
  const app = await launchApp(PROFILE);
  const page = await app.electron.firstWindow();
  page.on('console', (message) => {
    if (message.type() === 'error') errors.push(message.text());
  });
  page.on('pageerror', (error) => errors.push(String(error)));
  await page.waitForSelector('.main-menu');
  // Shown only once the page has said in which mode.
  await app.electron.evaluate(async ({ BrowserWindow }) => {
    while (!BrowserWindow.getAllWindows().some((entry) => entry.isVisible()))
      await new Promise((resolve) => setTimeout(resolve, 50));
  });
  return { app, page };
}

async function run() {
  fs.rmSync(shotsDir, { recursive: true, force: true });
  fs.mkdirSync(shotsDir, { recursive: true });
  fs.rmSync(path.join(outDir, PROFILE), { recursive: true, force: true });
  const errors = [];
  const opened = [];
  const start = async () => {
    const next = await open(errors);
    opened.push(next);
    return next;
  };
  let timer;
  try {
    const timeout = new Promise((_, reject) => {
      timer = setTimeout(() => reject(new Error(`timed out after ${TIMEOUT_MS / 1000}s`)), TIMEOUT_MS);
    });
    await Promise.race([scenario(start), timeout]);
    check(errors.length === 0, `errors in the console: ${errors.join(' | ')}`);
  } catch (error) {
    await opened
      .at(-1)
      ?.page.screenshot({ path: path.join(shotsDir, 'failed.png'), timeout: 5_000 })
      .catch(() => {});
    throw error;
  } finally {
    clearTimeout(timer);
    for (const { app } of opened) await app.close();
  }
}

async function scenario(start) {
  let { app, page } = await start();
  const shot = async (name) => {
    const file = path.join(shotsDir, name);
    await page.screenshot({ path: file });
    console.log(`  screenshot: ${path.relative(process.cwd(), file)}`);
  };
  const count = (selector) => page.locator(selector).count();
  const active = () => page.locator('[data-setting="windowMode"] .active').getAttribute('data-window-mode');

  // ---------- a window with a title bar ----------
  const first = await look(app.electron);
  check(
    !first.full && first.bounds.width === 1320 && first.bounds.height === 860,
    `the first start opens a window: ${JSON.stringify(first)}`,
  );
  if (isWindows) {
    const bar = await page.locator('.window-bar').boundingBox();
    const rail = await page.locator('.rail').boundingBox();
    check(
      bar?.y === 0 && bar.height === 32 && rail?.y === 32,
      `the title bar has the top of the window to itself: ${JSON.stringify({ bar, rail })}`,
    );
    const bottom = await page.evaluate(() => [
      document.querySelector('.rail').getBoundingClientRect().bottom,
      innerHeight,
    ]);
    check(bottom[0] === bottom[1], `the page ends where the window does: ${bottom}`);
    await page.click('.bar-maximize');
    await until(app.electron, (now) => now.maximized, 'maximized by the bar');
    await page.waitForSelector('.bar-maximize[aria-label="Thu lại"]');
    await page.click('.bar-maximize');
    await until(app.electron, (now) => !now.maximized && same(now.bounds, first.bounds), 'its size again');
    step('the title bar of the page: maximized the window and gave it back its size');
  } else {
    check((await count('.window-bar')) === 0, 'the system draws the title bar');
  }
  await shot('01-window.png');

  // ---------- the modes ----------
  await page.click('[data-nav="settings"]');
  const modes = await page
    .locator('[data-setting="windowMode"] [data-window-mode]')
    .evaluateAll((list) => list.map((entry) => entry.dataset.windowMode));
  check(
    same(modes, isWindows ? ['windowed', 'borderless', 'fullscreen'] : ['windowed', 'fullscreen']),
    `the modes of this system, found ${modes}`,
  );
  if (isWindows) {
    await page.click('[data-window-mode="borderless"]');
    const covering = await until(app.electron, (now) => same(now.bounds, now.screen), 'borderless');
    check(!covering.full && !covering.resizable, 'borderless is no full screen, and has no edge to drag');
    check((await count('.window-bar')) === 0, 'borderless: no title bar');
    await shot('02-borderless.png');
    await page.keyboard.press('F11');
    await until(app.electron, (now) => same(now.bounds, first.bounds) && now.resizable, 'F11 back to the window');
    check((await active()) === 'windowed', 'the settings follow the key');
    await page.keyboard.press('Alt+Enter');
    await until(
      app.electron,
      (now) => same(now.bounds, now.screen) && !now.full,
      'Alt+Enter covers the screen as last time',
    );
  }
  await page.click('[data-window-mode="fullscreen"]');
  await until(app.electron, (now) => now.full, 'full screen');
  check((await active()) === 'fullscreen', 'the settings show the full screen');
  await page.keyboard.press('F11');
  await until(app.electron, (now) => !now.full && same(now.bounds, first.bounds), 'out of the full screen');
  await page.click('.rail-window');
  await until(app.electron, (now) => now.full, 'the button of the rail covers the screen as last time');
  await page.click('.rail-window');
  await until(app.electron, (now) => !now.full && same(now.bounds, first.bounds), 'the button of the rail goes back');
  step(
    `changed between ${modes.join(', ')} from the settings, by key and by the rail; the window came back where it was`,
  );

  // ---------- the size of the interface ----------
  await page.keyboard.press('Control+=');
  await until(app.electron, (now) => now.zoom === 110, 'Ctrl +');
  await page.click('[data-zoom="larger"]');
  await page.click('[data-zoom="larger"]');
  // 1320 × 860 has room for 132 %, not for the 150 % asked for.
  const capped = await until(app.electron, (now) => now.zoom > 125, 'as large as fits');
  check(capped.zoom < 150, `the page is not enlarged beyond the window, found ${capped.zoom}%`);
  await page.waitForSelector(`[data-zoom-capped="${capped.zoom}"]`);
  check(await page.evaluate(() => innerWidth >= 1000), 'the page keeps the width it needs');
  await shot('03-enlarged.png');
  // A picture of a part of the page is of that part, however large it is drawn.
  const picture = await page.evaluate(async () => {
    const box = document.querySelector('.rail').getBoundingClientRect();
    const png = await window.chess.takeImage({ x: box.x, y: box.y, width: box.width, height: box.height });
    const image = await createImageBitmap(new Blob([png], { type: 'image/png' }));
    return {
      found: [image.width, image.height],
      wanted: [box.width * devicePixelRatio, box.height * devicePixelRatio],
    };
  });
  check(
    picture.found.every((length, side) => Math.abs(length - picture.wanted[side]) <= 4),
    `a picture of the rail: ${JSON.stringify(picture)}`,
  );
  await page.keyboard.press('Control+0');
  await until(app.electron, (now) => now.zoom === 100, 'Ctrl 0');
  step(`enlarged the interface up to ${capped.zoom}%, took a picture of a part of it, and went back to 100%`);

  // ---------- the menu over a game ----------
  await openPage(page, 'play');
  await page.click('button[data-step="game"]');
  await page.click('[data-games-preset]');
  await page.selectOption('select[name="variant"]', 'standard');
  await page.click('button.setup-next');
  await page.click('[data-count-field="people"] [data-count-value="1"]');
  await page.click('button.setup-next');
  await page.selectOption('select[name="bot"]', 'random');
  await page.click('.setup button[data-color="White"]');
  await page.selectOption('select[name="clock"]', '10+0');
  await page.click('button.start-game');
  await page.waitForSelector('.board[data-variant="standard"] [data-square="e2"]', { timeout: 30_000 });
  await page.click('[data-square="e2"]');
  await page.click('[data-square="e4"]');
  await page.waitForFunction(() => document.querySelectorAll('.move-list .move').length === 2, null, {
    timeout: 30_000,
  });
  await page.waitForSelector('.status:not([data-waiting])');
  // Esc first lets go of the piece, and only then opens the menu.
  await page.click('[data-square="d2"]');
  await page.waitForSelector('[data-square="d2"].selected');
  await page.keyboard.press('Escape');
  await page.waitForSelector('[data-square="d2"]:not(.selected)');
  check((await count('.game-menu')) === 0, 'Esc with a piece picked up opens no menu');
  await page.keyboard.press('Escape');
  await page.waitForSelector('.game-menu');
  await page.waitForSelector('.pause-cover');
  await shot('04-menu.png');
  await page.click('.menu-save');
  await page.waitForSelector('.menu-save:disabled:has-text("Đã lưu")');
  // The keys of the game do nothing under the menu; Esc closes it, and the clock goes on.
  await page.keyboard.press('Escape');
  await page.waitForSelector('.game-menu', { state: 'detached' });
  await page.waitForSelector('.pause-cover', { state: 'detached' });
  step('Esc let go of the piece, then opened the menu: the clock stood, the game was saved, and Esc went on with it');

  await page.keyboard.press('Escape');
  await page.waitForSelector('.pause-cover');
  await page.click('.menu-home');
  await page.waitForSelector('.menu-card[data-menu="continue"]');
  await page.keyboard.press('Escape');
  await page.waitForSelector('.game-menu');
  await page.click('.menu-settings');
  await page.waitForSelector('.settings');
  check((await count('.game-menu')) === 0, 'the settings close the menu');
  // Left through the menu, the game waits with its clock standing.
  await openPage(page, 'play');
  await page.waitForSelector('.pause-cover');
  step('went to the main menu and the settings: the game waits with its clock standing');

  // ---------- the window as it was left ----------
  const moved = { x: first.screen.x + 60, y: first.screen.y + 40, width: 1100, height: 700 };
  await app.electron.evaluate(({ BrowserWindow }, bounds) => {
    BrowserWindow.getAllWindows()
      .find((entry) => entry.isVisible())
      .setBounds(bounds);
  }, moved);
  const placed = await until(app.electron, (now) => now.bounds.width === 1100, 'moved');
  // The least window there is: every button of the rail is in it, and the menu begins where it can be seen.
  await app.electron.evaluate(({ BrowserWindow }) => {
    BrowserWindow.getAllWindows()
      .find((entry) => entry.isVisible())
      .setSize(1000, 640);
  });
  await until(app.electron, (now) => now.bounds.width === 1000 && now.bounds.height === 640, 'the least size');
  await page.click('[data-nav="home"]');
  await page.waitForSelector('.main-menu');
  const fits = await page.evaluate(() => {
    const bar = document.querySelector('.window-bar')?.getBoundingClientRect().bottom ?? 0;
    const ends = [...document.querySelectorAll('.rail button')].map((button) => button.getBoundingClientRect().bottom);
    return {
      rail: Math.max(...ends),
      window: innerHeight,
      head: document.querySelector('.menu-head').getBoundingClientRect().top,
      bar,
    };
  });
  await shot('05-least.png');
  check(
    fits.rail <= fits.window && fits.head >= fits.bar,
    `everything of the least window can be reached: ${JSON.stringify(fits)}`,
  );
  await app.electron.evaluate(({ BrowserWindow }, bounds) => {
    BrowserWindow.getAllWindows()
      .find((entry) => entry.isVisible())
      .setBounds(bounds);
  }, placed.bounds);
  await until(app.electron, (now) => same(now.bounds, placed.bounds), 'its size again');
  await page.click('[data-nav="settings"]');
  const last = isWindows ? 'borderless' : 'fullscreen';
  await page.click(`[data-window-mode="${last}"]`);
  await until(app.electron, (now) => (isWindows ? same(now.bounds, now.screen) : now.full), last);
  await app.close();
  ({ app, page } = await start());
  await until(
    app.electron,
    (now) => (isWindows ? same(now.bounds, now.screen) : now.full),
    `opened again in the mode ${last}`,
  );
  await page.keyboard.press('F11');
  await until(
    app.electron,
    (now) => !now.full && same(now.bounds, placed.bounds),
    'the window where it was before the app was closed',
  );
  step(`closed in the mode ${last} and opened again: the same mode, and the window behind it in its place`);

  // ---------- closing it by its own button ----------
  const elsewhere = { ...placed.bounds, x: placed.bounds.x + 40, y: placed.bounds.y + 30 };
  await app.electron.evaluate(({ BrowserWindow }, bounds) => {
    BrowserWindow.getAllWindows()
      .find((entry) => entry.isVisible())
      .setBounds(bounds);
  }, elsewhere);
  const left = await until(app.electron, (now) => now.bounds.x !== placed.bounds.x, 'moved again');
  const closed = new Promise((resolve) => app.electron.process().once('exit', resolve));
  await closeWindow(app.electron, page);
  await closed;
  ({ app, page } = await start());
  await until(app.electron, (now) => !now.full && same(now.bounds, left.bounds), 'the window where it was closed');
  step('closed by the button of the window and opened again in the same place');

  // ---------- quitting ----------
  await page.click('[data-nav="home"]');
  await shot('06-home.png');
  const child = app.electron.process();
  const gone = new Promise((resolve) => child.once('exit', resolve));
  await page.click('.quit-game');
  await gone;
  step('quit from the main menu, without a question: nothing was at stake');
}

if (!rerunUnderXvfb(import.meta.url)) {
  run().then(
    () => console.log('WINDOW TEST PASSED'),
    (error) => {
      console.error(`WINDOW TEST FAILED: ${error.message}`);
      process.exitCode = 1;
    },
  );
}
