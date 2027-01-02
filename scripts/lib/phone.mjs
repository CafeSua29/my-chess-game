// What the apps for phones have in common: their page (app/src/mobile), and the data and licences that
// go with them.
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { step } from './cross.mjs';
import { isWindows, repoRoot, toolEnv } from './proc.mjs';

export const appDir = path.join(repoRoot, 'app');
export const dataDir = path.join(repoRoot, 'data');

/** Builds the page and has Capacitor put it into the project of `platform` ("android" or "ios"). */
export function buildPage(platform) {
  const build = 'npm --prefix app run build:mobile';
  console.log(`> ${build}`);
  // npm is a .cmd file on Windows and needs a shell; the command has no user-controlled parts.
  const built = spawnSync(build, {
    cwd: repoRoot,
    env: toolEnv(),
    stdio: 'inherit',
    shell: true,
    windowsHide: isWindows,
    timeout: 600_000,
  });
  if (built.status !== 0) throw new Error('the page for phones could not be built');
  const capacitor = path.join(appDir, 'node_modules', '@capacitor', 'cli', 'bin', 'capacitor');
  step(process.execPath, [capacitor, 'sync', platform], { cwd: appDir, timeout: 600_000 });
}

/** Copies the licences of each engine from the folder it was unpacked into: all but `programs`. */
export function copyLicences(from, into, programs) {
  fs.mkdirSync(into, { recursive: true });
  for (const name of fs.readdirSync(from))
    if (!programs.includes(name)) fs.copyFileSync(path.join(from, name), path.join(into, name));
}
