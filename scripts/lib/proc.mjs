// Shared process helpers for the repo scripts. Cross-platform: no shell syntax, no string-built paths.
import { spawn, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

export const isWindows = process.platform === 'win32';
export const exeSuffix = isWindows ? '.exe' : '';
// The real spelling of the path: on Windows a shell may hand Node "g:\..." while Vite resolves
// files to "G:\...". Tools started from the two spellings load two copies of the same module
// (Vitest then fails every file with "Cannot read properties of undefined (reading 'config')").
export const repoRoot = fs.realpathSync.native(path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..'));

/** Directory where rustup puts cargo, rustc and rustup. */
export const cargoBinDir = path.join(process.env.CARGO_HOME || path.join(os.homedir(), '.cargo'), 'bin');

function pathKey(env) {
  return Object.keys(env).find((key) => key.toLowerCase() === 'path') ?? 'PATH';
}

/** Finds an executable on PATH. Returns its full path or null. */
export function which(name, env = process.env) {
  const dirs = (env[pathKey(env)] ?? '').split(path.delimiter).filter(Boolean);
  const names = isWindows ? [`${name}.exe`, `${name}.cmd`, `${name}.bat`] : [name];
  for (const dir of dirs) {
    for (const candidate of names) {
      const full = path.join(dir, candidate);
      try {
        if (fs.statSync(full).isFile()) return full;
      } catch {
        // Not in this directory.
      }
    }
  }
  return null;
}

/** True when cargo is only reachable through the rustup directory, not through PATH. */
export function cargoOnlyInCargoHome() {
  return which('cargo') === null && fs.existsSync(path.join(cargoBinDir, `cargo${exeSuffix}`));
}

/**
 * Environment for child processes. A terminal opened before rustup was installed does not have
 * ~/.cargo/bin on PATH yet, so it is added here when cargo is not reachable otherwise.
 */
export function toolEnv(extra = {}) {
  const env = { ...process.env, ...extra };
  if (cargoOnlyInCargoHome()) {
    const key = pathKey(env);
    env[key] = [cargoBinDir, env[key] ?? ''].filter(Boolean).join(path.delimiter);
  }
  return env;
}

/**
 * Runs a command to completion and captures its output.
 * npm and npx are .cmd files on Windows and need a shell; everything else is spawned directly with
 * an argument array so paths containing spaces survive. Arguments for npm/npx must not contain spaces.
 */
export function run(cmd, args = [], options = {}) {
  const { env: extraEnv, ...rest } = options;
  const base = {
    cwd: repoRoot,
    env: toolEnv(extraEnv),
    encoding: 'utf8',
    windowsHide: true,
    timeout: 120_000,
    ...rest,
  };
  const viaShell = isWindows && (cmd === 'npm' || cmd === 'npx');
  const res = viaShell ? spawnSync([cmd, ...args].join(' '), { ...base, shell: true }) : spawnSync(cmd, args, base);
  const timedOut = res.error?.code === 'ETIMEDOUT';
  return {
    ok: !res.error && res.status === 0,
    status: res.status,
    stdout: (res.stdout ?? '').toString().trim(),
    stderr: (res.stderr ?? '').toString().trim(),
    missing: res.error?.code === 'ENOENT',
    timedOut,
    error: res.error,
  };
}

/**
 * Runs several commands at once, none through a shell, and prints the output of each in one piece
 * when it ends. `jobs` are [name, command, args]. Returns the names of those that failed.
 * Only for steps without time limits of their own: tests that watch the clock run alone.
 */
export async function runTogether(jobs, cwd = repoRoot) {
  const run = ([name, command, args]) =>
    new Promise((resolve) => {
      const started = Date.now();
      const child = spawn(command, args, { cwd, env: toolEnv(), windowsHide: true });
      let output = '';
      const keep = (chunk) => (output += chunk);
      child.stdout.on('data', keep);
      child.stderr.on('data', keep);
      const end = (failure) => {
        console.log(`--- ${name}: ${failure ?? 'ok'} (${((Date.now() - started) / 1000).toFixed(1)}s)`);
        if (output.trim()) console.log(output.trimEnd());
        resolve(failure ? name : null);
      };
      child.on('error', (error) => end(`could not run: ${error.message}`));
      child.on('close', (code) => end(code === 0 ? null : `exit code ${code}`));
    });
  return (await Promise.all(jobs.map(run))).filter(Boolean);
}
