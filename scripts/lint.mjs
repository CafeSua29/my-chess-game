// Formatting and lints of the TypeScript, the scripts and the hooks (Rust has cargo fmt and clippy).
// The tools live in app/node_modules and run from the root, so scripts/ is checked with the same rules.
// Usage: npm run lint          checks only
//        npm run format        writes what prettier and eslint can repair
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import fs from 'node:fs';
import { repoRoot, runTogether } from './lib/proc.mjs';

const TARGETS = ['app/src', 'app/e2e', 'app/*.{ts,mts,mjs}', 'scripts', '.claude/hooks'];
const tool = (...parts) => path.join(repoRoot, 'app', 'node_modules', ...parts);

/** The commands, for runTogether: the two tools do not depend on each other when they only read. */
export function lintJobs(fix = false) {
  return [
    [
      'prettier',
      process.execPath,
      [tool('prettier', 'bin', 'prettier.cjs'), fix ? '--write' : '--check', '--log-level', 'warn', ...TARGETS],
    ],
    [
      'eslint',
      process.execPath,
      [tool('eslint', 'bin', 'eslint.js'), '--config', 'app/eslint.config.mjs', ...(fix ? ['--fix'] : []), ...TARGETS],
    ],
  ];
}

if (
  process.argv[1] &&
  fs.realpathSync.native(process.argv[1]) === fs.realpathSync.native(fileURLToPath(import.meta.url))
) {
  const fix = process.argv.includes('--fix');
  // Both write to the same files when they repair, so then one after the other.
  const failed = fix
    ? [...(await runTogether(lintJobs(true).slice(1))), ...(await runTogether(lintJobs(true).slice(0, 1)))]
    : await runTogether(lintJobs());
  if (failed.length > 0) {
    console.error(`lint FAILED: ${failed.join(', ')}. "npm run format" repairs what can be repaired.`);
    process.exitCode = 1;
  }
}
