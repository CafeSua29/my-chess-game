// Checks that this machine can build the project. Prints a table and exits non-zero when a
// required tool is missing. Usage: npm run doctor
import fs from 'node:fs';
import path from 'node:path';
import { FSF_VERSION, fsfBinary, hasFsf } from './lib/fsf.mjs';
import { hasPikafish, pikafishBinary, release } from './lib/pikafish.mjs';
import { hasStockfish, release as stockfishRelease, stockfishBinary } from './lib/stockfish.mjs';
import { cargoBinDir, cargoOnlyInCargoHome, isWindows, repoRoot, run } from './lib/proc.mjs';

const MIN_NODE = [22, 12, 0];
const MIN_RUST = [1, 85, 0];

const OK = 'ok';
const WARN = 'warn';
const FAIL = 'fail';
const MARK = { [OK]: '✓', [WARN]: '⚠', [FAIL]: '✗' };

const rows = [];
function report(status, name, detail, fix) {
  rows.push({ status, name, detail, fix });
}

function parseVersion(text) {
  const match = /(\d+)\.(\d+)(?:\.(\d+))?/.exec(text ?? '');
  return match ? [Number(match[1]), Number(match[2]), Number(match[3] ?? 0)] : null;
}

function atLeast(version, minimum) {
  for (let i = 0; i < 3; i += 1) {
    if (version[i] !== minimum[i]) return version[i] > minimum[i];
  }
  return true;
}

function firstLine(text) {
  return (
    (text ?? '')
      .split(/\r?\n/)
      .find((line) => line.trim() !== '')
      ?.trim() ?? ''
  );
}

/** Last lines of a failed command, indented, for the detail column. */
function tail(text, count = 6) {
  const lines = (text ?? '').split(/\r?\n/).filter((line) => line.trim() !== '');
  return lines.slice(-count).join('\n');
}

const FIX = {
  node: isWindows
    ? 'winget install --id OpenJS.NodeJS.LTS -e   (then open a new terminal)'
    : 'Install Node 22.12+ from https://nodejs.org or with nvm: nvm install 22',
  git: isWindows ? 'winget install --id Git.Git -e   (then open a new terminal)' : 'sudo apt install -y git',
  rust: isWindows
    ? 'winget install --id Rustlang.Rustup -e   (then open a new terminal)'
    : "curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y   (then open a new terminal)",
  rustUpdate: 'rustup update stable',
  linker: isWindows
    ? 'winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--wait --quiet --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"   (needs admin; then open a new terminal)'
    : 'sudo apt install -y build-essential',
};

function checkNode() {
  const version = parseVersion(process.versions.node);
  const wanted = `>= ${MIN_NODE[0]}.${MIN_NODE[1]}`;
  if (atLeast(version, MIN_NODE)) report(OK, 'Node.js', `v${process.versions.node} (${wanted})`);
  else report(FAIL, 'Node.js', `v${process.versions.node}, need ${wanted}`, FIX.node);
}

function checkSimple(name, cmd, args, fix) {
  const res = run(cmd, args);
  if (res.ok) {
    report(OK, name, firstLine(res.stdout));
    return res.stdout;
  }
  report(FAIL, name, res.missing ? 'not found' : firstLine(res.stderr) || 'failed to run', fix);
  return null;
}

function checkRustc() {
  const res = run('rustc', ['--version'], { timeout: 600_000 });
  if (!res.ok) {
    report(FAIL, 'rustc', res.missing ? 'not found' : tail(res.stderr) || 'failed to run', FIX.rust);
    return false;
  }
  const version = parseVersion(res.stdout);
  const wanted = `>= ${MIN_RUST[0]}.${MIN_RUST[1]}`;
  if (version && atLeast(version, MIN_RUST)) {
    report(OK, 'rustc', `${firstLine(res.stdout)} (${wanted})`);
    return true;
  }
  report(FAIL, 'rustc', `${firstLine(res.stdout)}, need ${wanted} (edition 2024)`, FIX.rustUpdate);
  return false;
}

/** Looks for the MSVC C++ tools (Windows) or a C compiler (elsewhere). Only used to word the fix. */
function findNativeToolchain() {
  if (isWindows) {
    const programFiles = process.env['ProgramFiles(x86)'] ?? process.env.ProgramFiles ?? '';
    const vswhere = path.join(programFiles, 'Microsoft Visual Studio', 'Installer', 'vswhere.exe');
    if (!fs.existsSync(vswhere)) return { name: 'MSVC C++ tools', found: null, why: 'vswhere.exe not found' };
    const res = run(vswhere, [
      '-products',
      '*',
      '-requires',
      'Microsoft.VisualStudio.Component.VC.Tools.x86.x64',
      '-property',
      'installationPath',
    ]);
    const found = res.ok ? firstLine(res.stdout) : '';
    return { name: 'MSVC C++ tools', found: found || null, why: 'vswhere found no install with the VC tools' };
  }
  const res = run('cc', ['--version']);
  return { name: 'C compiler (cc)', found: res.ok ? firstLine(res.stdout) : null, why: 'cc not found' };
}

/** Builds an empty crate inside the project: the real test that cargo can compile and link here. */
function checkCargoBuild(cargoUsable) {
  const native = findNativeToolchain();
  if (!cargoUsable) {
    report(FAIL, 'cargo build', 'skipped: cargo or rustc is not usable', FIX.rust);
    if (native.found) report(OK, native.name, native.found);
    else report(FAIL, native.name, native.why, FIX.linker);
    return;
  }

  const dir = path.join(repoRoot, 'target', '.doctor');
  let res;
  try {
    fs.rmSync(dir, { recursive: true, force: true });
    fs.mkdirSync(path.join(dir, 'src'), { recursive: true });
    // The empty [workspace] table keeps this crate out of the repo workspace.
    fs.writeFileSync(
      path.join(dir, 'Cargo.toml'),
      '[package]\nname = "doctor-probe"\nversion = "0.0.0"\nedition = "2024"\npublish = false\n\n[workspace]\n',
    );
    fs.writeFileSync(path.join(dir, 'src', 'main.rs'), 'fn main() {\n    println!("ok");\n}\n');
    res = run('cargo', ['build', '--quiet', '--manifest-path', path.join(dir, 'Cargo.toml')], { timeout: 600_000 });
  } catch (error) {
    report(FAIL, 'cargo build', `could not prepare the probe crate: ${error.message}`);
    return;
  } finally {
    try {
      fs.rmSync(dir, { recursive: true, force: true });
    } catch {
      // A leftover probe directory is harmless: it lives under the ignored target/ folder.
    }
  }

  if (res.ok) {
    report(OK, 'cargo build', 'empty crate compiled and linked inside the project');
    if (native.found) report(OK, native.name, native.found);
    else report(WARN, native.name, `${native.why}, but cargo build works, so the linker is fine`);
    return;
  }

  const output = `${res.stderr}\n${res.stdout}`;
  const linkerProblem = /linker|link\.exe|\bcc\b.*not found/i.test(output);
  const detail = res.timedOut ? 'timed out after 10 minutes' : tail(output);
  report(FAIL, 'cargo build', detail, linkerProblem || !native.found ? FIX.linker : 'See the error above.');
  if (native.found) report(OK, native.name, native.found);
  else report(FAIL, native.name, native.why, FIX.linker);
}

function checkWritable() {
  const probe = path.join(repoRoot, `.doctor-write-${process.pid}.tmp`);
  try {
    fs.writeFileSync(probe, 'ok');
    fs.rmSync(probe, { force: true });
    report(OK, 'Project folder', `writable: ${repoRoot}`);
  } catch (error) {
    report(FAIL, 'Project folder', `not writable: ${error.message}`, 'Move the project to a folder you own.');
  }
}

/** Fairy-Stockfish is optional: without it the fsf bot is not offered, so it is a warning at most. */
function checkFsf() {
  if (hasFsf()) report(OK, 'Fairy-Stockfish', `${FSF_VERSION}: ${path.relative(repoRoot, fsfBinary)}`);
  else
    report(
      WARN,
      'Fairy-Stockfish',
      'not downloaded: the fsf bot is not offered',
      'npm run setup (or npm run check) downloads it.',
    );
}

/** Pikafish is optional too, and only downloaded when asked for: its network is not for commercial use. */
function checkPikafish() {
  if (hasPikafish()) report(OK, 'Pikafish', `${release.version}: ${path.relative(repoRoot, pikafishBinary)}`);
  else report(OK, 'Pikafish', 'not downloaded (optional: npm run setup:pikafish)');
}

/** Stockfish is optional as well: some 100 MB that only its own bot needs. */
function checkStockfish() {
  if (hasStockfish())
    report(OK, 'Stockfish', `${stockfishRelease.version}: ${path.relative(repoRoot, stockfishBinary)}`);
  else report(OK, 'Stockfish', 'not downloaded (optional: npm run setup:stockfish)');
}

function printTable() {
  const width = Math.max(...rows.map((row) => row.name.length));
  for (const row of rows) {
    const [head, ...rest] = row.detail.split('\n');
    console.log(`${MARK[row.status]} ${row.name.padEnd(width)}  ${head}`);
    for (const line of rest) console.log(`  ${' '.repeat(width)}  ${line}`);
    if (row.fix) console.log(`  ${' '.repeat(width)}  fix: ${row.fix}`);
  }
}

console.log(`Fog Chess doctor (${process.platform} ${process.arch})\n`);

checkNode();
checkSimple('npm', 'npm', ['--version'], FIX.node);
checkSimple('git', 'git', ['--version'], FIX.git);
const rustcOk = checkRustc();
const cargoOk = checkSimple('cargo', 'cargo', ['--version'], FIX.rust) !== null;
checkSimple('rustup toolchain', 'rustup', ['show', 'active-toolchain'], FIX.rust);
if (cargoOnlyInCargoHome()) {
  report(WARN, 'PATH', `cargo is not on PATH; using ${cargoBinDir}. Open a new terminal to pick it up.`);
}
checkCargoBuild(rustcOk && cargoOk);
checkWritable();
checkFsf();
checkPikafish();
checkStockfish();

printTable();

const failures = rows.filter((row) => row.status === FAIL).length;
const warnings = rows.filter((row) => row.status === WARN).length;
console.log('');
if (failures > 0) {
  console.log(`${failures} problem(s) found. Apply the fixes above, then run "npm run doctor" again.`);
  process.exit(1);
}
console.log(warnings > 0 ? `Environment is ready (${warnings} warning(s)).` : 'Environment is ready.');
