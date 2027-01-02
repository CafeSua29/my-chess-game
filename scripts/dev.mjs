// Builds the debug chess-host, then starts the app with hot reload.
// This does not end on its own: it runs until the app window is closed. Usage: npm run dev
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { buildEngine } from './build-engine.mjs';
import { ensureElectronBinary } from './lib/electron.mjs';
import { isWindows, repoRoot, toolEnv } from './lib/proc.mjs';

if (!fs.existsSync(path.join(repoRoot, 'app', 'node_modules'))) {
  console.error('app/node_modules is missing. Run "npm run setup" first.');
  process.exit(1);
}

try {
  ensureElectronBinary();
  buildEngine();
} catch (error) {
  console.error(error.message);
  process.exit(1);
}

const command = 'npm --prefix app run dev';
console.log(`> ${command}`);
// npm is a .cmd file on Windows and needs a shell; the command has no user-controlled parts.
const res = spawnSync(command, {
  cwd: repoRoot,
  env: toolEnv(),
  stdio: 'inherit',
  shell: true,
  windowsHide: isWindows,
});
process.exit(res.status ?? 1);
