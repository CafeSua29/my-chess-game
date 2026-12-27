// The "done" gate: formatting, lints, Rust tests, protocol types in sync, TypeScript, UI tests.
// Stops at the first failing step and names it. Usage: npm run check
//
// Fairy-Stockfish (roadmap 05) is downloaded first when missing. Once it is there, the Rust tests
// run with FOG_CHESS_FSF_REQUIRED=1, so its tests cannot skip themselves. Offline, they skip with a
// message and the check says so. Pikafish (roadmap 47) and Stockfish are never downloaded here;
// their tests are required once "npm run setup:pikafish", "npm run setup:stockfish" have put them
// in place.
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { genTypes, readProtocolFiles } from './gen-types.mjs';
import { ensureFsf } from './lib/fsf.mjs';
import { hasPikafish } from './lib/pikafish.mjs';
import { hasStockfish } from './lib/stockfish.mjs';
import { repoRoot, toolEnv } from './lib/proc.mjs';

const appDir = path.join(repoRoot, 'app');

/** Runs a real executable (never npm) without a shell, with its output shown live. */
function exec(command, args, cwd = repoRoot, extraEnv = {}) {
  console.log(`> ${command === process.execPath ? 'node' : command} ${args.join(' ')}`);
  const res = spawnSync(command, args, { cwd, env: toolEnv(extraEnv), stdio: 'inherit', windowsHide: true });
  if (res.error) throw new Error(`could not run ${command}: ${res.error.message}`);
  if (res.status !== 0) throw new Error(`exit code ${res.status}`);
}

/** Runs a JavaScript entry point of an app dependency with the current Node. */
function nodeTool(relativeScript, args) {
  exec(process.execPath, [path.join(appDir, 'node_modules', ...relativeScript), ...args], appDir);
}

function checkTypesInSync() {
  const before = readProtocolFiles();
  genTypes();
  const after = readProtocolFiles();
  const changed = [...new Set([...before.keys(), ...after.keys()])].filter((name) => before.get(name) !== after.get(name));
  if (changed.length > 0) {
    throw new Error(
      `the generated protocol types were out of date: ${changed.sort().join(', ')}.\n` +
        'They have been regenerated just now. Update the TypeScript code that uses them, then run the check again.',
    );
  }
  console.log(`${after.size} generated files are up to date.`);
}

/** The engines that are there have to be tested. */
function required() {
  return {
    ...(fsfReady ? { FOG_CHESS_FSF_REQUIRED: '1' } : {}),
    ...(hasPikafish() ? { FOG_CHESS_PIKAFISH_REQUIRED: '1' } : {}),
    ...(hasStockfish() ? { FOG_CHESS_STOCKFISH_REQUIRED: '1' } : {}),
  };
}

const steps = [
  ['cargo fmt', () => exec('cargo', ['fmt', '--all', '--check'])],
  ['cargo clippy', () => exec('cargo', ['clippy', '--workspace', '--all-targets', '--', '-D', 'warnings'])],
  ['cargo test', () => exec('cargo', ['test', '--workspace'], repoRoot, required())],
  ['protocol types in sync', checkTypesInSync],
  ['tsc (main, preload)', () => nodeTool(['typescript', 'bin', 'tsc'], ['--noEmit', '-p', 'tsconfig.node.json'])],
  ['tsc (renderer)', () => nodeTool(['typescript', 'bin', 'tsc'], ['--noEmit', '-p', 'tsconfig.web.json'])],
  ['vitest', () => nodeTool(['vitest', 'vitest.mjs'], ['run'])],
];

if (!fs.existsSync(path.join(appDir, 'node_modules'))) {
  console.error('app/node_modules is missing. Run "npm run setup" first.');
  process.exit(1);
}

let fsfReady = false;
try {
  await ensureFsf();
  fsfReady = true;
} catch (error) {
  console.warn(`warning: Fairy-Stockfish is missing and could not be downloaded (${error.message}). Its tests will be skipped.`);
}

const started = Date.now();
for (const [index, [name, run]] of steps.entries()) {
  console.log(`\n=== [${index + 1}/${steps.length}] ${name} ===`);
  try {
    run();
  } catch (error) {
    console.error(`\ncheck FAILED at step "${name}": ${error.message}`);
    process.exit(1);
  }
}
console.log(`\ncheck passed: ${steps.length} steps in ${((Date.now() - started) / 1000).toFixed(1)}s`);
if (!hasPikafish()) console.log('note: Pikafish is not installed (npm run setup:pikafish), so its tests were skipped.');
if (!hasStockfish()) console.log('note: Stockfish is not installed (npm run setup:stockfish), so its tests were skipped.');
if (!fsfReady) console.warn('warning: the Fairy-Stockfish tests were skipped (binary missing).');
