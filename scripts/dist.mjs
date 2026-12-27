// Packages the app: an installer (.exe) for Windows, an AppImage for Linux.
// Usage: npm run dist                 for the operating system this runs on
//        npm run dist -- --linux      the AppImage; on Windows the host is compiled for Linux there
//        npm run dist -- --win --linux    both, on Windows
//
// The package carries Fairy-Stockfish (roadmap 05) as a separate program, with its GPL-3 licence
// and the address of its source code (engines/fairy-stockfish/Copying.txt and SOURCE.txt), and
// since 27/12/2026 Stockfish and Pikafish likewise (the user's decision; the network of Pikafish
// is not for commercial use, and its licence goes with it). When
// the package is one this machine can run, it is opened and tried before the script says it is done
// (app/e2e/packaged.mjs).
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import { createRequire } from 'node:module';
import path from 'node:path';
import { buildEngine } from './build-engine.mjs';
import { buildAppImage } from './lib/appimage.mjs';
import { buildLinuxHost } from './lib/cross.mjs';
import { ensureFsf, fsfBinaryFor, fsfBinaryName, fsfLicenceFile, fsfSourceFile } from './lib/fsf.mjs';
import { pikafishFiles, stagePikafish } from './lib/pikafish.mjs';
import { isWindows, repoRoot, toolEnv } from './lib/proc.mjs';
import { stageStockfish, stockfishFiles } from './lib/stockfish.mjs';

const appDir = path.join(repoRoot, 'app');
const distDir = path.join(appDir, 'dist');
const stageDir = path.join(repoRoot, 'target', 'dist-stage');

function fail(message, status = 1) {
  console.error(message);
  process.exit(status || 1);
}

const TARGETS = { '--win': 'win32', '--linux': 'linux' };
const flags = process.argv.slice(2);
const unknown = flags.find((flag) => !(flag in TARGETS));
if (unknown !== undefined) fail(`unknown option "${unknown}": use ${Object.keys(TARGETS).join(', ')}`);
const targets = flags.length > 0 ? [...new Set(flags.map((flag) => TARGETS[flag]))] : [process.platform];
for (const target of targets) {
  if (!Object.values(TARGETS).includes(target)) fail(`Packaging is set up for Windows and Linux only, not for "${target}".`);
  // The Linux host can be compiled on Windows; the other way round is not set up.
  if (target !== process.platform && !(target === 'linux' && isWindows)) {
    fail(`The ${target} package cannot be built on ${process.platform}. Run "npm run dist" on that operating system.`);
  }
  if (process.arch !== 'x64') fail(`Packaging is set up for x86-64 only, not for "${process.arch}".`);
}
if (!fs.existsSync(path.join(appDir, 'node_modules'))) fail('app/node_modules is missing. Run "npm run setup" first.');

/** Puts the host and the engines of `target` where electron-builder.yml takes them from. */
async function stage(target) {
  const cross = target !== process.platform;
  const host = cross ? await buildLinuxHost() : buildEngine({ release: true });
  try {
    await ensureFsf(target);
  } catch (error) {
    throw new Error(`Fairy-Stockfish is needed in the package: ${error.message}`);
  }
  const into = path.join(stageDir, target === 'win32' ? 'win' : 'linux');
  fs.rmSync(into, { recursive: true, force: true });
  fs.mkdirSync(path.join(into, 'bin'), { recursive: true });
  fs.mkdirSync(path.join(into, 'fairy-stockfish'), { recursive: true });
  fs.copyFileSync(host, path.join(into, 'bin', path.basename(host)));
  for (const file of [fsfBinaryFor(target), fsfLicenceFile, fsfSourceFile]) {
    fs.copyFileSync(file, path.join(into, 'fairy-stockfish', path.basename(file)));
  }
  // Stockfish and Pikafish: out of their official releases (downloaded once, SHA-256 checked), the
  // program of the target system with its licences.
  try {
    await stageStockfish(target, path.join(into, 'stockfish'));
    await stagePikafish(target, path.join(into, 'pikafish'));
  } catch (error) {
    throw new Error(`Stockfish and Pikafish are needed in the package: ${error.message}`);
  }
  // The modes travel with the files when Linux packages for itself; on Windows appimage.mjs sets them.
  if (!isWindows) {
    fs.chmodSync(path.join(into, 'bin', path.basename(host)), 0o755);
    fs.chmodSync(path.join(into, 'fairy-stockfish', fsfBinaryName(target)), 0o755);
    fs.chmodSync(path.join(into, 'stockfish', stockfishFiles(target)[0]), 0o755);
    fs.chmodSync(path.join(into, 'pikafish', pikafishFiles(target)[0]), 0o755);
  }
}

/** Runs electron-builder (a JavaScript file: with node, without a shell). */
function electronBuilder(args) {
  const cli = path.join(appDir, 'node_modules', 'electron-builder', 'cli.js');
  console.log(`> node ${path.relative(repoRoot, cli)} ${args.join(' ')}`);
  const packed = spawnSync(process.execPath, [cli, ...args, '--config', 'electron-builder.yml', '--publish', 'never'], {
    cwd: appDir,
    env: toolEnv(),
    stdio: 'inherit',
    windowsHide: true,
  });
  if (packed.error) fail(`could not run electron-builder: ${packed.error.message}`);
  if (packed.status !== 0) fail('electron-builder failed', packed.status);
}

/** Opens the unpacked package and plays a move against each kind of bot; the process must end. */
function tryPackage(executable) {
  const test = path.join(appDir, 'e2e', 'packaged.mjs');
  console.log(`> node ${path.relative(repoRoot, test)} ${path.relative(repoRoot, executable)}`);
  const res = spawnSync(process.execPath, [test, executable], { cwd: repoRoot, env: toolEnv(), stdio: 'inherit', windowsHide: true, timeout: 240_000 });
  if (res.error) fail(`the packaged app did not finish its test: ${res.error.message}`);
  if (res.status !== 0) fail('the packaged app failed its test', res.status);
}

try {
  for (const target of targets) await stage(target);
} catch (error) {
  fail(error.message);
}

const build = 'npm --prefix app run build';
console.log(`> ${build}`);
// npm is a .cmd file on Windows and needs a shell; the command has no user-controlled parts.
const built = spawnSync(build, { cwd: repoRoot, env: toolEnv(), stdio: 'inherit', shell: true, windowsHide: isWindows });
if (built.status !== 0) fail('app build failed', built.status);

// Dev copies of the host binary live under out/ and must not end up in the package.
fs.rmSync(path.join(appDir, 'out', '.host'), { recursive: true, force: true });
// Start from an empty output folder so that old artifacts cannot be mistaken for new ones.
fs.rmSync(distDir, { recursive: true, force: true });

// What electron-builder.yml and app/package.json say, read with electron-builder's own YAML reader.
const fromApp = createRequire(path.join(appDir, 'package.json'));
const config = fromApp('js-yaml').load(fs.readFileSync(path.join(appDir, 'electron-builder.yml'), 'utf8'));
const meta = JSON.parse(fs.readFileSync(path.join(appDir, 'package.json'), 'utf8'));

for (const target of targets) {
  if (target === 'win32') {
    electronBuilder(['--win']);
    tryPackage(path.join(distDir, 'win-unpacked', `${config.productName}.exe`));
  } else if (isWindows) {
    // electron-builder lays the app out; its AppImage step needs a Linux program, so ours does that.
    electronBuilder(['--linux', 'dir']);
    const output = path.join(distDir, `FogChess-${meta.version}.AppImage`);
    try {
      const { entries } = await buildAppImage({ unpacked: path.join(distDir, 'linux-unpacked'), output, config, meta });
      console.log(`  ${path.relative(repoRoot, output)}: ${entries} entries (not started here: Windows cannot run it)`);
    } catch (error) {
      fail(`could not build the AppImage: ${error.message}`);
    }
  } else {
    electronBuilder(['--linux']);
    tryPackage(path.join(distDir, 'linux-unpacked', config.linux.executableName));
  }
}

console.log('\nArtifacts:');
for (const name of fs.readdirSync(distDir).sort()) {
  const full = path.join(distDir, name);
  const stat = fs.statSync(full);
  if (stat.isFile() && /\.(exe|AppImage)$/.test(name)) {
    console.log(`  ${path.relative(repoRoot, full)}  ${(stat.size / 1024 / 1024).toFixed(1)} MB`);
  }
}
