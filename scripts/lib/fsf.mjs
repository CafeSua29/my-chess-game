// Fairy-Stockfish (roadmap 05): the optional engine behind the "fsf" bot. It is GPL-3 software and
// runs as a separate program next to chess-host. This module downloads the official release build
// for an OS (the running one, or Linux when its package is built on Windows), checks it against
// pinned hashes, and keeps its licence and the address of its source code next to it, in
// engines/fairy-stockfish/ (ignored by git). macOS and Android have no official build: theirs is
// compiled from the same source (fsf-build.mjs).
import fs from 'node:fs';
import path from 'node:path';
import { fetchVerified, intact } from './download.mjs';
import { compileFsf, FSF_COMMIT, FSF_VERSION, RELEASE_URL } from './fsf-build.mjs';
import { repoRoot } from './proc.mjs';

export { FSF_VERSION };
const SOURCE_URL = `https://github.com/fairy-stockfish/Fairy-Stockfish/tree/${FSF_VERSION}`;
const LICENCE_URL = `https://raw.githubusercontent.com/fairy-stockfish/Fairy-Stockfish/${FSF_VERSION}/Copying.txt`;
const LICENCE_SHA256 = '0b383d5a63da644f628d99c33976ea6487ed89aaa59f0b3257992deac1171e6b';

/**
 * The "largeboard" builds: boards up to 12 files and 10 ranks. Plain x86-64, no newer CPU features.
 * This release has the networks for xiangqi and janggi inside the program (about 24 MB each build).
 */
const ASSETS = {
  win32: {
    name: 'fairy-stockfish-largeboard_x86-64.exe',
    sha256: '38c173576c13407b610a03da8c31144bbdee9f49d9d789c4e7b681cc18d36221',
  },
  linux: {
    name: 'fairy-stockfish-largeboard_x86-64',
    sha256: '7584bbf366f4be1c88ed37ded80c496dd561ddf0c5b4f5a710702500aa49dc56',
  },
};

export const fsfDir = path.join(repoRoot, 'engines', 'fairy-stockfish');
/** File name of the engine for `platform`: both builds can lie in the folder side by side. */
export const fsfBinaryName = (platform = process.platform) => `fairy-stockfish${platform === 'win32' ? '.exe' : ''}`;
export const fsfBinaryFor = (platform = process.platform) => path.join(fsfDir, fsfBinaryName(platform));
export const fsfBinary = fsfBinaryFor();
export const fsfLicenceFile = path.join(fsfDir, 'Copying.txt');
export const fsfSourceFile = path.join(fsfDir, 'SOURCE.txt');

/** What SOURCE.txt says. It names every build, so the same file goes into the package of any OS. */
const SOURCE_TEXT = [
  'Fairy-Stockfish 14.0.1 XQ (largeboard build), by Fabian Fichter and contributors.',
  'Licence: GNU General Public License, version 3 (Copying.txt in this folder).',
  'Fog Chess runs it as a separate program; it is not built into Fog Chess.',
  `Source code of this exact version: ${SOURCE_URL}`,
  'For Windows and Linux the program is the official build of that version, unchanged:',
  `  Windows: ${RELEASE_URL}/${ASSETS.win32.name}`,
  `           SHA-256 ${ASSETS.win32.sha256}`,
  `  Linux:   ${RELEASE_URL}/${ASSETS.linux.name}`,
  `           SHA-256 ${ASSETS.linux.sha256}`,
  'For macOS and Android there is no official build: Fog Chess compiled the program from that source,',
  `unchanged (commit ${FSF_COMMIT}), with the two networks of the same release and`,
  'the options of its Makefile (largeboards=yes nnue=yes). The script is scripts/lib/fsf-build.mjs.',
  '',
].join('\n');

function asset(platform) {
  const found = ASSETS[platform];
  // Every official build is for x86-64; the Linux package built on Windows is for x86-64 too.
  if (!found || (platform === process.platform && process.arch !== 'x64')) {
    throw new Error(`there is no official Fairy-Stockfish build for ${platform}/${process.arch}`);
  }
  return found;
}

function sourceIsCurrent() {
  try {
    return fs.readFileSync(fsfSourceFile, 'utf8') === SOURCE_TEXT;
  } catch {
    return false;
  }
}

/** True when the binary for `platform` and its licence are in place and unaltered. */
export function hasFsf(platform = process.platform) {
  try {
    // On a Mac it was compiled here: there is no hash to know it by.
    const there =
      platform === 'darwin' ? fs.existsSync(fsfBinary) : intact(fsfBinaryFor(platform), asset(platform).sha256);
    return there && intact(fsfLicenceFile, LICENCE_SHA256) && sourceIsCurrent();
  } catch {
    return false;
  }
}

async function ensureOfficial(platform) {
  const { name, sha256: expected } = asset(platform);
  const binary = fsfBinaryFor(platform);
  if (intact(binary, expected)) return;
  console.log(`> download Fairy-Stockfish ${FSF_VERSION} (${name})`);
  await fetchVerified(`${RELEASE_URL}/${name}`, expected, binary);
  // Does nothing on Windows; whoever packages the Linux build there sets the mode in the package.
  if (platform !== 'win32') fs.chmodSync(binary, 0o755);
}

async function ensureAbout() {
  if (!intact(fsfLicenceFile, LICENCE_SHA256)) await fetchVerified(LICENCE_URL, LICENCE_SHA256, fsfLicenceFile);
  if (!sourceIsCurrent()) fs.writeFileSync(fsfSourceFile, SOURCE_TEXT);
}

/**
 * Gets whatever of Fairy-Stockfish for `platform` is missing or altered: downloaded, and on a Mac
 * compiled. Throws when that fails (no network, or an OS without a build).
 */
export async function ensureFsf(platform = process.platform) {
  if (hasFsf(platform)) return;
  fs.mkdirSync(fsfDir, { recursive: true });
  if (platform === 'darwin') fs.copyFileSync(await compileFsf(`darwin-${process.arch}`), fsfBinary);
  else await ensureOfficial(platform);
  await ensureAbout();
}

/** Puts Fairy-Stockfish for a package of `target` on `arch` into the folder `into`: program and licence. */
export async function stageFsf(target, arch, into) {
  let binary = fsfBinaryFor(target);
  if (target === 'win32' || target === 'linux') await ensureFsf(target);
  else {
    binary = await compileFsf(`${target}-${arch}`);
    fs.mkdirSync(fsfDir, { recursive: true });
    await ensureAbout();
  }
  fs.mkdirSync(into, { recursive: true });
  for (const file of [binary, fsfLicenceFile, fsfSourceFile]) {
    fs.copyFileSync(file, path.join(into, path.basename(file)));
  }
}
