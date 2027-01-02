// Builds the app for the iOS simulator of this Mac and starts it there: it has to stay up, and chess-host,
// which runs on a thread of the app, has to have been opened. The picture in app/e2e/out/ios shows how
// far it came: the main menu is there only once the host has answered.
// Usage: npm run e2e:ios   (on a Mac with Xcode)
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { setTimeout as wait } from 'node:timers/promises';
import { buildForSimulator } from './lib/ios.mjs';
import { repoRoot } from './lib/proc.mjs';

const APP = 'com.fogchess.app';
const outDir = path.join(repoRoot, 'app', 'e2e', 'out', 'ios');
const simctl = (...args) => execFileSync('xcrun', ['simctl', ...args], { encoding: 'utf8', timeout: 600_000 }).trim();

/** Starts the newest iPhone of the simulator, unless one is on already, and returns its id. */
function phone() {
  const runtimes = JSON.parse(simctl('list', 'devices', 'available', '--json')).devices;
  const phones = Object.values(runtimes)
    .flat()
    .filter((device) => device.name.startsWith('iPhone'));
  const found = phones.find((device) => device.state === 'Booted') ?? phones.at(-1);
  if (!found) throw new Error('Xcode has no simulator of an iPhone');
  console.log(`${found.name} (${found.udid})`);
  simctl('bootstatus', found.udid, '-b');
  return found.udid;
}

try {
  const { version } = JSON.parse(fs.readFileSync(path.join(repoRoot, 'app', 'package.json'), 'utf8'));
  const app = buildForSimulator(version);
  const device = phone();
  simctl('install', device, app);
  const pid = Number(simctl('launch', '--terminate-running-process', device, APP).split(':').at(-1));
  await wait(30_000);
  fs.mkdirSync(outDir, { recursive: true });
  const picture = path.join(outDir, 'started.png');
  simctl('io', device, 'screenshot', picture);
  // An app in the simulator is a process of the Mac.
  process.kill(pid, 0);
  const saves = path.join(simctl('get_app_container', device, APP, 'data'), 'Library', 'Application Support', 'saves');
  if (!fs.existsSync(saves)) throw new Error('chess-host was not opened');
  console.log(`OK: the app runs in the simulator; look at ${path.relative(repoRoot, picture)}`);
} catch (error) {
  console.error(`FAILED: ${error.message}`);
  process.exitCode = 1;
}
