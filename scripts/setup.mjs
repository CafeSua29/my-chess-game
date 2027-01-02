// Installs the app's npm dependencies: "npm ci" when a lockfile exists, "npm install" otherwise.
// Then makes sure the Electron binary and Fairy-Stockfish (roadmap 05) are there. Usage: npm run setup
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { ensureElectronBinary } from './lib/electron.mjs';
import { ensureFsf } from './lib/fsf.mjs';
import { isWindows, repoRoot, toolEnv } from './lib/proc.mjs';

const hasLockfile = fs.existsSync(path.join(repoRoot, 'app', 'package-lock.json'));
const command = `npm --prefix app ${hasLockfile ? 'ci' : 'install'}`;
console.log(`> ${command}`);
// npm is a .cmd file on Windows and needs a shell; the command has no user-controlled parts.
const res = spawnSync(command, {
  cwd: repoRoot,
  env: toolEnv(),
  stdio: 'inherit',
  shell: true,
  windowsHide: isWindows,
});
if (res.error) {
  console.error(`could not run npm: ${res.error.message}`);
  process.exit(1);
}
if (res.status !== 0) process.exit(res.status ?? 1);

try {
  ensureElectronBinary();
} catch (error) {
  // Typecheck, tests and packaging work without the binary; only "dev" and "e2e" need it.
  console.error(`warning: ${error.message}`);
}

try {
  await ensureFsf();
} catch (error) {
  // Only the fsf bot needs it: the app offers the bot when the binary is there.
  console.error(`warning: ${error.message}`);
}
