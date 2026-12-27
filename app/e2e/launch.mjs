// Starting the built app for the UI tests: each copy gets its own profile folder (local storage,
// saved games) under app/e2e/out, so tests never touch the player's real profile.
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import electronPath from 'electron';
import { _electron as electron } from 'playwright-core';

const here = path.dirname(fileURLToPath(import.meta.url));
export const appDir = path.resolve(here, '..');
export const outDir = path.join(here, 'out');
const isLinux = process.platform === 'linux';

/**
 * Linux without a display: runs the calling script again under a virtual one. Returns true when
 * that happened (the exit code is already set), false when the script should carry on itself.
 */
export function rerunUnderXvfb(scriptUrl, scriptArgs = []) {
  if (!isLinux || process.env.DISPLAY || process.env.WAYLAND_DISPLAY) return false;
  const probe = spawnSync('xvfb-run', ['--help'], { stdio: 'ignore' });
  if (probe.error) {
    console.log('SKIPPED: no display and xvfb-run is not installed (sudo apt install -y xvfb).');
    process.exitCode = 0;
    return true;
  }
  console.log('No display found: running under xvfb-run.');
  const res = spawnSync('xvfb-run', ['-a', process.execPath, fileURLToPath(scriptUrl), ...scriptArgs], { stdio: 'inherit' });
  process.exitCode = res.status ?? 1;
  return true;
}

/** Launches the app with the profile `name`; `env` is added to the environment. */
export async function launchApp(name, env = {}) {
  if (!fs.existsSync(path.join(appDir, 'out', 'main', 'index.js'))) {
    throw new Error('app/out is missing: run "npm run e2e" from the repo root');
  }
  const profile = path.join(outDir, name);
  // Ubuntu 23.10+ blocks unprivileged user namespaces through AppArmor, which breaks the Chromium
  // sandbox for an unpackaged Electron. The test window only loads local files.
  const args = [appDir, ...(isLinux ? ['--no-sandbox'] : [])];
  const app = await electron.launch({
    executablePath: electronPath,
    args,
    cwd: appDir,
    timeout: 60_000,
    env: {
      ...process.env,
      FOG_CHESS_USER_DATA: path.join(profile, 'user-data'),
      FOG_CHESS_SAVES_DIR: path.join(profile, 'saves'),
      ...env,
    },
  });
  // Taken now: the handle is no longer reachable through `app` once it has been closed.
  const child = app.process();
  return {
    electron: app,
    async close() {
      // Always close the app: a leftover window would keep the test (and the host binary) alive.
      await app.close().catch(() => {});
      if (child.exitCode === null && child.signalCode === null) child.kill();
    },
  };
}
