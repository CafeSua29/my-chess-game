// Compiles Fairy-Stockfish for the systems its makers release no program for: macOS and Android.
// The source is theirs, unchanged, at the commit of the release the other systems use; the networks
// for xiangqi and janggi that go inside come from that release too. The options are those of its
// own Makefile for the same kind of processor with "largeboards=yes nnue=yes".
import { spawn, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { androidClang } from './android.mjs';
import { ensureZig } from './cross.mjs';
import { fetchVerified, intact, sha256Of } from './download.mjs';
import { repoRoot } from './proc.mjs';

const REPOSITORY = 'https://github.com/fairy-stockfish/Fairy-Stockfish';
export const FSF_VERSION = 'fairy_sf_14_0_1_xq';
export const RELEASE_URL = `${REPOSITORY}/releases/download/${FSF_VERSION}`;
/** What the tag of that release stands for. */
export const FSF_COMMIT = '433d4115a31ebcf0d9c0e4238b12915b70a0b7c1';
const NETWORKS = {
  'xiangqi-83f16c17fe26.nnue': '83f16c17fe266f8d0904cb7cd8997777ee6a618a82b5d7fd32d52f570c760a25',
  'janggi-85de3dae670a.nnue': '85de3dae670a7571011052c6a1cc93420b9f42f6c14ff558c6a484fb65cb4be0',
};
const SOURCES = [
  ...['benchmark', 'bitbase', 'bitboard', 'endgame', 'evaluate', 'main', 'material', 'misc', 'movegen', 'movepick'],
  ...['pawns', 'position', 'psqt', 'search', 'thread', 'timeman', 'tt', 'uci', 'ucioption', 'tune'],
  ...['syzygy/tbprobe', 'nnue/evaluate_nnue', 'nnue/features/half_ka_v2', 'nnue/features/half_ka_v2_variants'],
  ...['partner', 'parser', 'piece', 'variant', 'xboard'],
];
const FLAGS = [
  ...['-std=c++17', '-O3', '-DNDEBUG', '-fno-exceptions', '-DIS_64BIT', '-DUSE_PTHREADS', '-DUSE_POPCNT'],
  ...['-DLARGEBOARDS', '-DPRECOMPUTED_MAGICS', '-w'],
];
// Every Mac that runs the macOS Electron asks for has these, and every x86-64 Android ("x86-64-modern").
const SSE41 = ['-DUSE_SSE41', '-msse4.1', '-DUSE_SSSE3', '-mssse3', '-DUSE_SSE2', '-msse2', '-msse3', '-mpopcnt'];

const buildDir = path.join(repoRoot, 'target', 'fairy-stockfish');
const sourceDir = path.join(buildDir, 'source');

/** Where the program compiled for `system` ("darwin-arm64", "darwin-x64", "android-arm64", "android-x64") is put. */
export const compiledFsf = (system) => path.join(buildDir, system, 'fairy-stockfish');

/** The compiler for `system` and the options that name the system and its processor. */
async function compilerFor(system) {
  const [platform, arch] = system.split('-');
  const arm = arch === 'arm64';
  const flags = arm ? ['-DUSE_NEON'] : SSE41;
  if (platform === 'android') return { ...androidClang(arch), flags: [...flags, '-static-libstdc++', '-fPIE'] };
  if (process.platform === 'darwin')
    return { command: 'c++', args: ['-arch', arm ? 'arm64' : 'x86_64', '-mmacosx-version-min=13.0'], flags };
  return { command: await ensureZig(), args: ['c++', '-target', `${arm ? 'aarch64' : 'x86_64'}-macos.13.0`], flags };
}

function git(...args) {
  const res = spawnSync('git', ['-C', sourceDir, ...args], { encoding: 'utf8', windowsHide: true, timeout: 600_000 });
  if (res.error) throw new Error(`could not run git: ${res.error.message}`);
  if (res.status !== 0) throw new Error(`git ${args[0]} failed: ${res.stderr.trim()}`);
  return res.stdout.trim();
}

/** The source at that commit (which names its content, so nothing else has to be checked). */
async function ensureSource() {
  fs.mkdirSync(sourceDir, { recursive: true });
  if (!fs.existsSync(path.join(sourceDir, '.git'))) git('init', '--quiet');
  if (spawnSync('git', ['-C', sourceDir, 'cat-file', '-e', `${FSF_COMMIT}^{commit}`]).status !== 0) {
    console.log(`> git fetch ${REPOSITORY} ${FSF_COMMIT}`);
    git('fetch', '--quiet', '--depth', '1', REPOSITORY, FSF_COMMIT);
  }
  git('-c', 'core.autocrlf=false', '-c', 'advice.detachedHead=false', 'checkout', '--quiet', '--force', FSF_COMMIT);
  for (const [name, sha256] of Object.entries(NETWORKS)) {
    const file = path.join(sourceDir, 'src', name);
    if (intact(file, sha256)) continue;
    console.log(`> download ${name}`);
    await fetchVerified(`${RELEASE_URL}/${name}`, sha256, file, 600_000);
  }
}

function compile(command, args) {
  return new Promise((resolve, reject) => {
    const child = spawn(command, args, {
      cwd: path.join(sourceDir, 'src'),
      stdio: ['ignore', 'inherit', 'inherit'],
      windowsHide: true,
      timeout: 900_000,
    });
    child.on('error', (error) => reject(new Error(`could not run ${command}: ${error.message}`)));
    child.on('close', (code) => (code === 0 ? resolve() : reject(new Error(`${args.at(-1)}: exit code ${code}`))));
  });
}

/** Compiles the program for `system` unless this very build is there, and returns where it is. */
export async function compileFsf(system) {
  const program = compiledFsf(system);
  const { command, args, flags } = await compilerFor(system);
  const recipe = JSON.stringify([FSF_COMMIT, command, args, flags, FLAGS, SOURCES]);
  const stamp = path.join(path.dirname(program), 'build.json');
  try {
    const kept = JSON.parse(fs.readFileSync(stamp, 'utf8'));
    if (kept.recipe === recipe && intact(program, kept.sha256)) return program;
  } catch {
    // Not built yet.
  }
  await ensureSource();
  console.log(`> compile Fairy-Stockfish for ${system}`);
  const objects = path.join(path.dirname(program), 'objects');
  fs.rmSync(path.dirname(program), { recursive: true, force: true });
  fs.mkdirSync(objects, { recursive: true });
  const objectOf = (source) => path.join(objects, `${source.replaceAll('/', '_')}.o`);
  const waiting = [...SOURCES];
  const worker = async () => {
    for (let source = waiting.shift(); source; source = waiting.shift())
      await compile(command, [...args, ...flags, ...FLAGS, '-c', '-o', objectOf(source), `${source}.cpp`]);
  };
  await Promise.all(Array.from({ length: Math.min(os.availableParallelism(), 8) }, worker));
  await compile(command, [...args, ...flags, '-O3', '-s', '-o', program, ...SOURCES.map(objectOf)]);
  fs.rmSync(objects, { recursive: true, force: true });
  fs.writeFileSync(stamp, JSON.stringify({ recipe, sha256: sha256Of(program) }));
  return program;
}
