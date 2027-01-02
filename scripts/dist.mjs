// Packages the app: an installer (.exe) for Windows, an AppImage and a .deb for Linux, a .dmg (on
// Windows: a .zip for each kind of processor) for macOS, an .apk for Android, an .ipa for iOS.
// Usage: npm run dist                 for the operating system this runs on
//        npm run dist -- --linux      the Linux ones; on Windows the host is compiled for Linux there
//        npm run dist -- --android    on every system with the Android SDK and NDK (lib/apk.mjs)
//        npm run dist -- --ios        on a Mac with Xcode (lib/ios.mjs)
//        npm run dist -- --win --linux --mac --android    all that Windows can build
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
import { buildApk } from './lib/apk.mjs';
import { buildAppImage } from './lib/appimage.mjs';
import { buildLinuxHost, buildMacHost } from './lib/cross.mjs';
import { buildDeb } from './lib/deb.mjs';
import { fsfBinaryName, stageFsf } from './lib/fsf.mjs';
import { buildIpa } from './lib/ios.mjs';
import { buildMacZip } from './lib/mac.mjs';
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

const TARGETS = { '--win': 'win32', '--linux': 'linux', '--mac': 'darwin', '--android': 'android', '--ios': 'ios' };
const PHONES = ['android', 'ios'];
const flags = process.argv.slice(2);
const unknown = flags.find((flag) => !(flag in TARGETS));
if (unknown !== undefined) fail(`unknown option "${unknown}": use ${Object.keys(TARGETS).join(', ')}`);
const targets = flags.length > 0 ? [...new Set(flags.map((flag) => TARGETS[flag]))] : [process.platform];
for (const target of targets) {
  if (!Object.values(TARGETS).includes(target)) fail(`Packaging is not set up for "${target}".`);
  // Windows builds the packages of the other computers as well; the other way round is not set up.
  if (target !== process.platform && !isWindows && !PHONES.includes(target)) {
    fail(`The ${target} package cannot be built on ${process.platform}. Run "npm run dist" on that operating system.`);
  }
}
const computers = targets.filter((target) => !PHONES.includes(target));
if (process.arch !== 'x64' && process.platform !== 'darwin')
  fail(`Packaging is set up for x86-64 only, not for "${process.arch}".`);
if (!fs.existsSync(path.join(appDir, 'node_modules'))) fail('app/node_modules is missing. Run "npm run setup" first.');

/** The kinds of processor `target` is packaged for here. A Mac makes the package for its own kind. */
function archsOf(target) {
  if (target !== 'darwin') return ['x64'];
  return isWindows ? ['arm64', 'x64'] : [process.arch];
}

/** Where the programs for one package wait; electron-builder.yml takes them from there. */
const stageOf = (target, arch) => {
  const os = { win32: 'win', linux: 'linux', darwin: 'mac' }[target];
  return path.join(stageDir, `${os}-${arch}`);
};

/** chess-host for `target`, compiled here. */
async function buildHost(target, arch) {
  if (target === process.platform) return buildEngine({ release: true });
  return target === 'linux' ? await buildLinuxHost() : await buildMacHost(arch);
}

/** Puts the host and the engines for `target` on `arch` where electron-builder.yml takes them from. */
async function stage(target, arch) {
  const host = await buildHost(target, arch);
  const into = stageOf(target, arch);
  fs.rmSync(into, { recursive: true, force: true });
  fs.mkdirSync(path.join(into, 'bin'), { recursive: true });
  fs.copyFileSync(host, path.join(into, 'bin', path.basename(host)));
  // Each engine with its licences and the address of its source code. Stockfish and Pikafish come out
  // of their official releases (downloaded once, SHA-256 checked).
  try {
    await stageFsf(target, arch, path.join(into, 'fairy-stockfish'));
    await stageStockfish(target, arch, path.join(into, 'stockfish'));
    await stagePikafish(target, path.join(into, 'pikafish'));
  } catch (error) {
    throw new Error(`the package needs its three engines: ${error.message}`);
  }
  // The modes travel with the files when a system packages for itself; on Windows our own code sets them.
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
  const res = spawnSync(process.execPath, [test, executable], {
    cwd: repoRoot,
    env: toolEnv(),
    stdio: 'inherit',
    windowsHide: true,
    timeout: 240_000,
  });
  if (res.error) fail(`the packaged app did not finish its test: ${res.error.message}`);
  if (res.status !== 0) fail('the packaged app failed its test', res.status);
}

try {
  for (const target of computers) for (const arch of archsOf(target)) await stage(target, arch);
} catch (error) {
  fail(error.message);
}

const build = 'npm --prefix app run build';
console.log(`> ${build}`);
// npm is a .cmd file on Windows and needs a shell; the command has no user-controlled parts.
const built = spawnSync(build, {
  cwd: repoRoot,
  env: toolEnv(),
  stdio: 'inherit',
  shell: true,
  windowsHide: isWindows,
});
if (built.status !== 0) fail('app build failed', built.status);

// Dev copies of the host binary live under out/ and must not end up in the package.
fs.rmSync(path.join(appDir, 'out', '.host'), { recursive: true, force: true });
// Start from an empty output folder so that old artifacts cannot be mistaken for new ones.
fs.rmSync(distDir, { recursive: true, force: true });
fs.mkdirSync(distDir, { recursive: true });

// What electron-builder.yml and app/package.json say, read with electron-builder's own YAML reader.
const fromApp = createRequire(path.join(appDir, 'package.json'));
const config = fromApp('js-yaml').load(fs.readFileSync(path.join(appDir, 'electron-builder.yml'), 'utf8'));
const meta = JSON.parse(fs.readFileSync(path.join(appDir, 'package.json'), 'utf8'));

/** The .deb is written by our own code on both systems (lib/deb.mjs), from the app as it was laid out. */
async function packDeb() {
  const output = path.join(distDir, `FogChess-${meta.version}-amd64.deb`);
  try {
    const { entries } = await buildDeb({ unpacked: path.join(distDir, 'linux-unpacked'), output, config, meta });
    console.log(`  ${path.relative(repoRoot, output)}: ${entries} entries (not installed here)`);
  } catch (error) {
    fail(`could not build the .deb: ${error.message}`);
  }
}

/** The .zip for each kind of Mac, on Windows (lib/mac.mjs). */
async function packMac() {
  for (const arch of archsOf('darwin')) {
    const output = path.join(distDir, `FogChess-${meta.version}-mac-${arch}.zip`);
    try {
      const files = await buildMacZip({ arch, stage: stageOf('darwin', arch), output, config, meta });
      console.log(`  ${path.relative(repoRoot, output)}: ${files} files (not started here: Windows cannot run it)`);
    } catch (error) {
      fail(`could not build the app for macOS on ${arch}: ${error.message}`);
    }
  }
}

async function packPhone(target) {
  try {
    if (target === 'ios')
      buildIpa({ output: path.join(distDir, `FogChess-${meta.version}-ios.ipa`), version: meta.version });
    else fs.copyFileSync(await buildApk('release'), path.join(distDir, `FogChess-${meta.version}-android.apk`));
  } catch (error) {
    fail(`could not build the app for ${target}: ${error.message}`);
  }
}

for (const target of targets) {
  if (PHONES.includes(target)) await packPhone(target);
  else if (target === 'darwin' && isWindows) await packMac();
  else if (target === 'darwin') {
    electronBuilder(['--mac']);
    const app = path.join(distDir, process.arch === 'arm64' ? 'mac-arm64' : 'mac', `${config.productName}.app`);
    tryPackage(path.join(app, 'Contents', 'MacOS', config.productName));
  } else if (target === 'win32') {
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
    await packDeb();
  } else {
    electronBuilder(['--linux']);
    tryPackage(path.join(distDir, 'linux-unpacked', config.linux.executableName));
    await packDeb();
  }
}

console.log('\nArtifacts:');
for (const name of fs.readdirSync(distDir).sort()) {
  const full = path.join(distDir, name);
  const stat = fs.statSync(full);
  if (stat.isFile() && /\.(exe|AppImage|deb|dmg|zip|apk|ipa)$/.test(name)) {
    console.log(`  ${path.relative(repoRoot, full)}  ${(stat.size / 1024 / 1024).toFixed(1)} MB`);
  }
}
