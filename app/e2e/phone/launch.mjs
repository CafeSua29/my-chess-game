// The page of the phones (app/out/mobile) in a window of this computer, with chess-host behind it: what
// a phone draws and hears, without a phone. android.mjs tests the app itself.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import electronPath from 'electron';
import { _electron as electron } from 'playwright-core';
import { appDir, outDir } from '../launch.mjs';

const here = path.dirname(fileURLToPath(import.meta.url));
const repoRoot = path.resolve(appDir, '..');
const pageDir = path.join(appDir, 'out', 'mobile');
/** Where Capacitor shows the page on Android. */
const ORIGIN = 'https://localhost';
const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css' };
const suffix = process.platform === 'win32' ? '.exe' : '';

/** The screens tested, in points of CSS, with what the system keeps of their edges. */
export const SCREENS = {
  small: { width: 360, height: 640, insets: { top: 24, bottom: 0 } },
  phone: { width: 393, height: 852, insets: { top: 50, bottom: 34 } },
  lying: { width: 852, height: 393, insets: { left: 50, right: 50, bottom: 21 } },
  tablet: { width: 820, height: 1180, insets: { top: 24, bottom: 20 } },
};

/** What a finger does on `page`; `cdp` is a session of its DevTools. */
export function fingers(page, cdp) {
  const touch = (type, points) => cdp.send('Input.dispatchTouchEvent', { type, touchPoints: points });
  /** The middle of what `selector` names, scrolled into sight; it must be what a finger would hit there. */
  const spot = async (selector) => {
    const target = page.locator(selector).first();
    await target.waitFor({ state: 'visible', timeout: 15_000 });
    const at = await target.evaluate((element) => {
      element.scrollIntoView({ block: 'nearest', inline: 'nearest' });
      const box = element.getBoundingClientRect();
      const [x, y] = [box.x + box.width / 2, box.y + box.height / 2];
      const hit = document.elementFromPoint(x, y);
      const met = hit !== null && (element.contains(hit) || hit.contains(element));
      return { x, y, over: met ? null : (hit?.outerHTML.slice(0, 160) ?? 'nothing') };
    });
    if (at.over !== null) throw new Error(`a finger on ${selector} meets ${at.over}`);
    return { x: at.x, y: at.y };
  };
  return {
    async tap(selector) {
      const at = await spot(selector);
      // A finger does not wait for the page: on a slow phone the answer to its start comes so late
      // that the tap would be a hold.
      await Promise.all([touch('touchStart', [at]), touch('touchEnd', [])]);
    },
    async hold(selector, ms) {
      await touch('touchStart', [await spot(selector)]);
      await page.waitForTimeout(ms);
      await touch('touchEnd', []);
    },
    async drag(from, to) {
      const [start, end] = [await spot(from), await spot(to)];
      await touch('touchStart', [start]);
      for (const part of [0.2, 0.6, 1]) {
        await touch('touchMove', [{ x: start.x + (end.x - start.x) * part, y: start.y + (end.y - start.y) * part }]);
      }
      await touch('touchEnd', []);
    },
  };
}

/** Launches the page as on `system` with the profile `name`. */
export async function launchPhone(name, { system = 'android', screen = SCREENS.phone, env = {} } = {}) {
  if (!fs.existsSync(path.join(pageDir, 'index.html'))) {
    throw new Error('app/out/mobile is missing: run "npm run e2e" from the repo root');
  }
  const profile = path.join(outDir, name);
  const app = await electron.launch({
    executablePath: electronPath,
    args: [path.join(here, 'main.cjs'), ...(process.platform === 'linux' ? ['--no-sandbox'] : [])],
    timeout: 60_000,
    env: {
      ...process.env,
      // Nothing of a test goes out to the Internet.
      FOG_CHESS_SIGNAL_URLS: 'none',
      FOG_CHESS_ICE: 'none',
      ...env,
      PHONE_PROFILE: profile,
      PHONE_SYSTEM: system,
      PHONE_HOST: path.join(repoRoot, 'target', process.env.CHESS_HOST_PROFILE ?? 'debug', `chess-host${suffix}`),
      PHONE_HOST_ARGS: JSON.stringify(['--data', path.join(repoRoot, 'data'), '--saves', path.join(profile, 'saves')]),
    },
  });
  const child = app.process();
  const page = await app.firstWindow();
  await page.route(`${ORIGIN}/**`, (route) => {
    const file = path.join(pageDir, new URL(route.request().url()).pathname.replace(/\/$/, '/index.html'));
    if (!fs.existsSync(file)) return route.fulfill({ status: 404 });
    return route.fulfill({ path: file, contentType: TYPES[path.extname(file)] });
  });
  const cdp = await page.context().newCDPSession(page);
  await cdp.send('Emulation.setTouchEmulationEnabled', { enabled: true, maxTouchPoints: 5 });

  /** Turns the phone, or makes it another one. */
  const show = async ({ width, height, insets }) => {
    await cdp.send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 0, mobile: true });
    await cdp.send('Emulation.setSafeAreaInsetsOverride', { insets });
  };
  await show(screen);
  await page.goto(`${ORIGIN}/`);
  return {
    page,
    show,
    /** (Playwright's own picture would give the page the size of the window again.) */
    async picture(file) {
      const { data } = await cdp.send('Page.captureScreenshot', { format: 'png' });
      fs.writeFileSync(file, Buffer.from(data, 'base64'));
    },
    ...fingers(page, cdp),
    async close() {
      await app.close().catch(() => {});
      if (child.exitCode === null && child.signalCode === null) child.kill();
    },
  };
}
