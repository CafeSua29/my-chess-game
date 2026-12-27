// Builds the chess-host binary. Usage: node scripts/build-engine.mjs [--release]
import { spawnSync } from 'node:child_process';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { exeSuffix, repoRoot, toolEnv } from './lib/proc.mjs';

/** Path of the chess-host binary for a cargo profile ("debug" or "release"). */
export function hostBinaryPath(profile = 'debug') {
  return path.join(repoRoot, 'target', profile, `chess-host${exeSuffix}`);
}

/** Runs cargo build for chess-host and returns the path of the binary. Throws when the build fails. */
export function buildEngine({ release = false } = {}) {
  const args = ['build', '-p', 'chess-host'];
  if (release) args.push('--release');
  console.log(`> cargo ${args.join(' ')}`);
  // cargo is a real executable: no shell, arguments as an array.
  const res = spawnSync('cargo', args, { cwd: repoRoot, env: toolEnv(), stdio: 'inherit', windowsHide: true });
  if (res.error) throw new Error(`could not run cargo: ${res.error.message} (try "npm run doctor")`);
  if (res.status !== 0) throw new Error(`cargo build failed with exit code ${res.status}`);
  return hostBinaryPath(release ? 'release' : 'debug');
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  try {
    const binary = buildEngine({ release: process.argv.includes('--release') });
    console.log(`Built ${binary}`);
  } catch (error) {
    console.error(error.message);
    process.exit(1);
  }
}
