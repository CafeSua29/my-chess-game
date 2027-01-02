// UI tests: builds the debug chess-host and the app, then drives the app with Playwright: the
// bot games (app/e2e/smoke.mjs), what is built before a game and the pages beside it
// (app/e2e/club.mjs), other boards, water and hints in the fog (app/e2e/boards.mjs), the duck, bots
// watched and lessons (app/e2e/play.mjs), the study room of xiangqi and Pikafish (app/e2e/study.mjs), that of
// chess, repeating, files of other programs and help in a game (app/e2e/learn.mjs),
// then copies playing online (app/e2e/online.mjs), rated games between strangers
// (app/e2e/ladder.mjs), a run of the adventure (app/e2e/quest.mjs), the window itself
// (app/e2e/window.mjs) and the page of the apps for phones (app/e2e/mobile.mjs).
// Usage: npm run e2e             all of them, one after the other
//        npm run e2e -- club     only those named
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { buildEngine } from './build-engine.mjs';
import { ensureElectronBinary } from './lib/electron.mjs';
import { ensureFsf } from './lib/fsf.mjs';
import { isWindows, repoRoot, toolEnv } from './lib/proc.mjs';

const TESTS = ['smoke', 'club', 'boards', 'play', 'study', 'learn', 'online', 'ladder', 'quest', 'window', 'mobile'];
const named = process.argv.slice(2);
const unknown = named.find((name) => !TESTS.includes(name));
if (unknown !== undefined) {
  console.error(`unknown test "${unknown}": use ${TESTS.join(', ')}`);
  process.exit(1);
}

const appDir = path.join(repoRoot, 'app');
if (!fs.existsSync(path.join(appDir, 'node_modules'))) {
  console.error('app/node_modules is missing. Run "npm run setup" first.');
  process.exit(1);
}

try {
  buildEngine();
} catch (error) {
  console.error(error.message);
  process.exit(1);
}

for (const build of ['npm --prefix app run build', 'npm --prefix app run build:mobile']) {
  console.log(`> ${build}`);
  // npm is a .cmd file on Windows and needs a shell; the command has no user-controlled parts.
  const built = spawnSync(build, {
    cwd: repoRoot,
    env: toolEnv(),
    stdio: 'inherit',
    shell: true,
    windowsHide: isWindows,
  });
  if (built.status !== 0) {
    console.error('app build failed');
    process.exit(built.status ?? 1);
  }
}

try {
  ensureElectronBinary();
} catch (error) {
  console.error(error.message);
  process.exit(1);
}
try {
  await ensureFsf();
} catch (error) {
  // The UI test then checks that the fsf bot is not offered.
  console.error(`warning: ${error.message}`);
}

for (const test of TESTS.filter((name) => named.length === 0 || named.includes(name)).map((name) => `${name}.mjs`)) {
  console.log(`> node app/e2e/${test}`);
  const res = spawnSync(process.execPath, [path.join(appDir, 'e2e', test)], {
    cwd: repoRoot,
    env: { ...toolEnv(), CHESS_HOST_PROFILE: 'debug' },
    stdio: 'inherit',
    windowsHide: true,
    // Each test has its own timeout; this one only guards against a hung process.
    timeout: 450_000,
  });
  if (res.error) console.error(`${test} did not finish: ${res.error.message}`);
  if (res.status !== 0) process.exit(res.status ?? 1);
}
