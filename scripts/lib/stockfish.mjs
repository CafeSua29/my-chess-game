// Stockfish: the engine behind the "stockfish" bot, for chess. It is GPL-3 software of some 100 MB
// with its network inside. Since 27/12/2026 (the user's decision) it goes into the package with its
// licence; where it is missing the app still downloads it when the player asks for it. This module
// puts it into engines/stockfish/ for the repository (ignored by git) and into the stage of a
// package. The release is a zip (Windows) or a gzipped tar (Linux), which chess-host unpacks.
import { spawnSync } from 'node:child_process';
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { fetchVerified, intact } from './download.mjs';
import { isWindows, repoRoot, toolEnv } from './proc.mjs';

/** The release, shared with the app. */
export const release = JSON.parse(
  fs.readFileSync(path.join(repoRoot, 'app', 'src', 'shared', 'stockfish.json'), 'utf8'),
);

/** The archive of the release for this computer; undefined where there is no official build we know. */
export const build = release.builds[`${process.platform}-${process.arch}`];

export const stockfishDir = path.join(repoRoot, 'engines', 'stockfish');
export const stockfishBinary = path.join(stockfishDir, `stockfish${isWindows ? '.exe' : ''}`);
const noticeFile = path.join(stockfishDir, 'SOURCE.txt');

/** True when this very release is in place. */
export function hasStockfish() {
  try {
    return fs.statSync(stockfishBinary).isFile() && fs.readFileSync(noticeFile, 'utf8') === release.notice.join('\n');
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

/** The files of Stockfish in a package of `target` ("win32", "linux", "darwin" or "android"). */
export function stockfishFiles(target) {
  return [`stockfish${target === 'win32' ? '.exe' : ''}`, 'Copying.txt', 'AUTHORS', 'SOURCE.txt'];
}

/** Puts Stockfish for a package of `target` on `arch` into the empty folder `into`: program and licence.
 * The archive of that system is downloaded once into target/downloads/ and checked each time. */
export async function stageStockfish(target, arch, into) {
  const wanted = release.builds[`${target}-${arch}`];
  if (!wanted) throw new Error(`there is no official build of ${release.name} for ${target}-${arch} the app knows`);
  const archive = path.join(repoRoot, 'target', 'downloads', path.basename(new URL(wanted.url).pathname));
  if (!intact(archive, wanted.sha256)) {
    console.log(`> download ${release.name} for ${target} (${Math.round(wanted.size / 1e6)} MB)`);
    await fetchVerified(wanted.url, wanted.sha256, archive, 900_000);
  }
  fs.mkdirSync(into, { recursive: true });
  unpackFor('--install-stockfish', archive, into, target);
  fs.writeFileSync(path.join(into, 'SOURCE.txt'), release.notice.join('\n'));
  for (const name of stockfishFiles(target)) {
    if (!fs.existsSync(path.join(into, name))) throw new Error(`Stockfish for ${target} has no ${name}`);
  }
}

function sha256(bytes) {
  return crypto.createHash('sha256').update(bytes).digest('hex');
}

/** Puts Stockfish in place, from `archive` when it was downloaded before. Throws when that fails. */
export async function installStockfish(archive) {
  if (!build)
    throw new Error(
      `there is no official build of ${release.name} for ${process.platform}/${process.arch} that the app knows`,
    );
  fs.mkdirSync(stockfishDir, { recursive: true });
  let file = archive;
  if (!file) {
    console.log(`> download ${release.name} (${Math.round(build.size / 1e6)} MB)`);
    const response = await fetch(build.url, { redirect: 'follow', signal: AbortSignal.timeout(900_000) });
    if (!response.ok) throw new Error(`download of ${build.url} failed: HTTP ${response.status}`);
    file = path.join(stockfishDir, 'release.partial');
    fs.writeFileSync(file, Buffer.from(await response.arrayBuffer()));
  }
  try {
    const actual = sha256(fs.readFileSync(file));
    if (actual !== build.sha256) throw new Error(`${file} does not have the expected SHA-256 (got ${actual})`);
    const args = [
      'run',
      '--release',
      '--quiet',
      '-p',
      'chess-host',
      '--',
      '--install-stockfish',
      file,
      '--into',
      stockfishDir,
    ];
    const res = spawnSync('cargo', args, { cwd: repoRoot, env: toolEnv(), stdio: 'inherit', windowsHide: true });
    if (res.error) throw new Error(`could not run cargo: ${res.error.message}`);
    if (res.status !== 0) throw new Error('the archive could not be unpacked');
    fs.writeFileSync(noticeFile, release.notice.join('\n'));
  } finally {
    if (!archive) fs.rmSync(file, { force: true });
  }
}
