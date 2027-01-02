// Builds the app for Android as a test build and plays it on the device that is connected: a phone with
// USB debugging or an emulator (app/e2e/android.mjs). What the app had stored there is lost.
// Usage: npm run e2e:android
import { spawnSync } from 'node:child_process';
import path from 'node:path';
import { buildApk } from './lib/apk.mjs';
import { ensureElectronBinary } from './lib/electron.mjs';
import { repoRoot, toolEnv } from './lib/proc.mjs';

const appDir = path.join(repoRoot, 'app');
try {
  const apk = await buildApk('debug');
  ensureElectronBinary();
  console.log('> node app/e2e/android.mjs');
  const res = spawnSync(process.execPath, [path.join(appDir, 'e2e', 'android.mjs'), apk], {
    cwd: repoRoot,
    env: { ...toolEnv(), CHESS_HOST_PROFILE: 'debug' },
    stdio: 'inherit',
    windowsHide: true,
    timeout: 450_000,
  });
  if (res.error) throw new Error(`android.mjs did not finish: ${res.error.message}`);
  process.exitCode = res.status ?? 1;
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
