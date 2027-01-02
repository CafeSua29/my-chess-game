// Downloads for the repo scripts: every file is checked against a pinned SHA-256 before it is kept.
import { spawnSync } from 'node:child_process';
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { isWindows } from './proc.mjs';

export function sha256Of(file) {
  return crypto.createHash('sha256').update(fs.readFileSync(file)).digest('hex');
}

/** True when `file` exists and has the hash `expected`. */
export function intact(file, expected) {
  try {
    return sha256Of(file) === expected;
  } catch {
    return false;
  }
}

/** Downloads `url` to `target` when its SHA-256 is `expected`; throws otherwise. */
export async function fetchVerified(url, expected, target, timeoutMs = 120_000) {
  // A stalled connection must not hang a script forever.
  const response = await fetch(url, { redirect: 'follow', signal: AbortSignal.timeout(timeoutMs) });
  if (!response.ok) throw new Error(`download of ${url} failed: HTTP ${response.status}`);
  const bytes = Buffer.from(await response.arrayBuffer());
  const actual = crypto.createHash('sha256').update(bytes).digest('hex');
  if (actual !== expected) throw new Error(`${url} does not have the expected SHA-256 (got ${actual})`);
  // Write next to the target first, so that a failed download never leaves half a file behind.
  fs.mkdirSync(path.dirname(target), { recursive: true });
  const partial = `${target}.partial`;
  fs.writeFileSync(partial, bytes);
  fs.renameSync(partial, target);
}

/**
 * Unpacks a .zip into `into` with the tar of the system (bsdtar, part of Windows 10 and later, reads
 * zip files; Node has no unzip of its own).
 */
export function unzip(archive, into) {
  const tar = isWindows ? path.join(process.env.SystemRoot ?? 'C:\\Windows', 'System32', 'tar.exe') : 'tar';
  fs.mkdirSync(into, { recursive: true });
  const res = spawnSync(tar, ['-xf', archive, '-C', into], {
    stdio: ['ignore', 'inherit', 'inherit'],
    windowsHide: true,
    timeout: 600_000,
  });
  if (res.error) throw new Error(`could not run ${tar}: ${res.error.message}`);
  if (res.status !== 0) throw new Error(`could not unpack ${archive} (tar exit code ${res.status})`);
}
