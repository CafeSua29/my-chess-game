// Makes sure the Electron binary of app/node_modules has been downloaded.
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { repoRoot } from './proc.mjs';

const electronDir = path.join(repoRoot, 'app', 'node_modules', 'electron');

/** True when the electron package knows where its binary is and the binary exists. */
export function hasElectronBinary() {
  try {
    const relative = fs.readFileSync(path.join(electronDir, 'path.txt'), 'utf8').trim();
    return relative !== '' && fs.existsSync(path.join(electronDir, 'dist', relative));
  } catch {
    return false;
  }
}

/**
 * Downloads the Electron binary when it is missing. npm does not always run the package's own
 * download step, so the scripts that start Electron call this first. Throws when it fails.
 */
export function ensureElectronBinary() {
  if (hasElectronBinary()) return;
  const installer = path.join(electronDir, 'install.js');
  if (!fs.existsSync(installer)) throw new Error('the electron package is not installed. Run "npm run setup" first.');
  console.log('> node app/node_modules/electron/install.js');
  // install.js is plain JavaScript: run it with node, without a shell.
  const res = spawnSync(process.execPath, [installer], { cwd: repoRoot, stdio: 'inherit', windowsHide: true });
  if (res.error || res.status !== 0 || !hasElectronBinary()) {
    throw new Error('could not download the Electron binary (check the network connection, then run "npm run setup")');
  }
}
