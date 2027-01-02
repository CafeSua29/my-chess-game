// Pikafish (roadmap 47): the engine behind the "pikafish" bot, for xiangqi. It is GPL-3 software
// with a network that may not be used commercially without permission. Since 27/12/2026 (the user's
// decision) it goes into the package with its licences, as Fog Chess is given away; where it is
// missing the app still downloads it when the player asks for it. This module puts it into
// engines/pikafish/ for the repository (ignored by git) and into the stage of a package. The
// release is one 7z archive with the programs of every system, which chess-host unpacks.
import { spawnSync } from 'node:child_process';
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { fetchVerified, intact } from './download.mjs';
import { isWindows, repoRoot, toolEnv } from './proc.mjs';

/** The release, shared with the app. */
export const release = JSON.parse(
  fs.readFileSync(path.join(repoRoot, 'app', 'src', 'shared', 'pikafish.json'), 'utf8'),
);

export const pikafishDir = path.join(repoRoot, 'engines', 'pikafish');
export const pikafishBinary = path.join(pikafishDir, `pikafish${isWindows ? '.exe' : ''}`);
const noticeFile = path.join(pikafishDir, 'SOURCE.txt');

/** True when this very release is in place. */
export function hasPikafish() {
  try {
    return (
      fs.statSync(pikafishBinary).isFile() &&
      fs.statSync(path.join(pikafishDir, 'pikafish.nnue')).isFile() &&
      fs.readFileSync(noticeFile, 'utf8') === release.notice.join('\n')
    );
  } catch {
    return false;
  }
}

/** Runs chess-host to take the engine of `target` out of `archive` into `into`. */
function unpackFor(flag, archive, into, target) {
  const args = [
    'run',
    '--release',
    '--quiet',
    '-p',
    'chess-host',
    '--',
    flag,
    archive,
    '--into',
    into,
    '--for',
    target,
  ];
  const res = spawnSync('cargo', args, { cwd: repoRoot, env: toolEnv(), stdio: 'inherit', windowsHide: true });
  if (res.error) throw new Error(`could not run cargo: ${res.error.message}`);
  if (res.status !== 0) throw new Error(`${archive} could not be unpacked`);
}

/** The release archive, downloaded once into target/downloads/ and checked each time it is used. */
async function cachedArchive() {
  const file = path.join(repoRoot, 'target', 'downloads', path.basename(new URL(release.url).pathname));
  if (!intact(file, release.sha256)) {
    console.log(`> download ${release.version} (${Math.round(release.size / 1e6)} MB)`);
    await fetchVerified(release.url, release.sha256, file, 600_000);
  }
  return file;
}

/** The files of Pikafish in a package of `target` ("win32", "linux", "darwin" or "android"). */
export function pikafishFiles(target) {
  return [
    `pikafish${target === 'win32' ? '.exe' : ''}`,
    'pikafish.nnue',
    'Copying.txt',
    'NNUE-License.md',
    'AUTHORS',
    'SOURCE.txt',
  ];
}

/** Puts Pikafish for a package of `target` into the empty folder `into`: program, network, licences. */
export async function stagePikafish(target, into) {
  fs.mkdirSync(into, { recursive: true });
  unpackFor('--install-pikafish', await cachedArchive(), into, target);
  fs.writeFileSync(path.join(into, 'SOURCE.txt'), release.notice.join('\n'));
  for (const name of pikafishFiles(target)) {
    if (!fs.existsSync(path.join(into, name))) throw new Error(`Pikafish for ${target} has no ${name}`);
  }
}

function sha256(bytes) {
  return crypto.createHash('sha256').update(bytes).digest('hex');
}

/** Puts Pikafish in place, from `archive` when it was downloaded before. Throws when that fails. */
export async function installPikafish(archive) {
  fs.mkdirSync(pikafishDir, { recursive: true });
  let file = archive;
  if (!file) {
    console.log(`> download ${release.version} (${Math.round(release.size / 1e6)} MB)`);
    const response = await fetch(release.url, { redirect: 'follow', signal: AbortSignal.timeout(600_000) });
    if (!response.ok) throw new Error(`download of ${release.url} failed: HTTP ${response.status}`);
    file = path.join(pikafishDir, 'release.7z.partial');
    fs.writeFileSync(file, Buffer.from(await response.arrayBuffer()));
  }
  try {
    const actual = sha256(fs.readFileSync(file));
    if (actual !== release.sha256) throw new Error(`${file} does not have the expected SHA-256 (got ${actual})`);
    const args = [
      'run',
      '--release',
      '--quiet',
      '-p',
      'chess-host',
      '--',
      '--install-pikafish',
      file,
      '--into',
      pikafishDir,
    ];
    const res = spawnSync('cargo', args, { cwd: repoRoot, env: toolEnv(), stdio: 'inherit', windowsHide: true });
    if (res.error) throw new Error(`could not run cargo: ${res.error.message}`);
    if (res.status !== 0) throw new Error('the archive could not be unpacked');
    fs.writeFileSync(noticeFile, release.notice.join('\n'));
  } finally {
    if (!archive) fs.rmSync(file, { force: true });
  }
}
