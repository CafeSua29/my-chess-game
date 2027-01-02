import fs from 'node:fs';
import path from 'node:path';
import { app } from 'electron';
import type { HostPaths } from './host-process';

const EXE_SUFFIX = process.platform === 'win32' ? '.exe' : '';
const HOST_NAME = `chess-host${EXE_SUFFIX}`;
const FSF_NAME = `fairy-stockfish${EXE_SUFFIX}`;
export const PIKAFISH_NAME = `pikafish${EXE_SUFFIX}`;
export const STOCKFISH_NAME = `stockfish${EXE_SUFFIX}`;

/** The Fairy-Stockfish binary (roadmap 05) when it exists: the `fsf` bot is offered only then. */
function existing(file: string): string | undefined {
  return fs.existsSync(file) ? file : undefined;
}

/** Folder holding the dev copies of the host binary. Lives under out/, which is ignored by git. */
function devCopyDir(): string {
  return path.join(app.getAppPath(), 'out', '.host');
}

/** True while the process `pid` exists. */
function isAlive(pid: number): boolean {
  try {
    process.kill(pid, 0);
    return true;
  } catch (error) {
    // EPERM: it exists but belongs to someone else.
    return (error as NodeJS.ErrnoException).code === 'EPERM';
  }
}

/**
 * Removes host copies left by earlier dev sessions. Copies are named after the app process that
 * made them: those of another app still running (two dev windows, or the online UI test) are left
 * alone, since deleting one between its copy and its start would break that app's host.
 */
export function cleanDevHostCopies(): void {
  if (app.isPackaged) return;
  let names: string[];
  try {
    names = fs.readdirSync(devCopyDir());
  } catch {
    return;
  }
  for (const name of names) {
    const owner = /^chess-host-(\d+)-/.exec(name);
    if (owner && Number(owner[1]) !== process.pid && isAlive(Number(owner[1]))) continue;
    try {
      fs.rmSync(path.join(devCopyDir(), name), { force: true });
    } catch {
      // Still running (Windows locks it).
    }
  }
}

/**
 * Windows locks a running .exe, so `cargo build` could not replace the host while the dev app is
 * open. Dev mode therefore runs a private copy and leaves the build output free.
 */
function copyForDev(source: string): string {
  if (!fs.existsSync(source)) {
    throw new Error(
      `chess-host was not found at ${source}. Build it with "npm run build:engine" (or start with "npm run dev").`,
    );
  }
  const dir = devCopyDir();
  fs.mkdirSync(dir, { recursive: true });
  // The process id keeps two apps started in the same millisecond apart.
  const copy = path.join(dir, `chess-host-${process.pid}-${Date.now()}${EXE_SUFFIX}`);
  fs.copyFileSync(source, copy);
  if (process.platform !== 'win32') fs.chmodSync(copy, 0o755);
  return copy;
}

/** Saved games live in the profile folder; tests point them elsewhere. */
function savesDir(): string {
  return process.env.FOG_CHESS_SAVES_DIR
    ? path.resolve(process.env.FOG_CHESS_SAVES_DIR)
    : path.join(app.getPath('userData'), 'saves');
}

/** The folder the app puts Pikafish in when the player downloads it (roadmap 47); tests point it
 * elsewhere. */
export function pikafishFolder(): string {
  return process.env.FOG_CHESS_PIKAFISH_DIR
    ? path.resolve(process.env.FOG_CHESS_PIKAFISH_DIR)
    : path.join(app.getPath('userData'), 'engines', 'pikafish');
}

/** Where the engine `folder` is when it came with the app: in the package, or in dev in the
 * repository. */
function shipped(folder: string, binary: string): string {
  const root = app.isPackaged ? process.resourcesPath : path.resolve(app.getAppPath(), '..');
  return path.join(root, 'engines', folder, binary);
}

/** The copy of Pikafish that came in the package (since 27/12/2026 the package has one). */
export function bundledPikafish(): string | undefined {
  return app.isPackaged ? shipped('pikafish', PIKAFISH_NAME) : undefined;
}

/** Copies of Pikafish the app did not install: one the environment names, the one of the package,
 * and in dev the one of the repository, unless a test says where to look. */
export function otherPikafish(): string[] {
  const named = process.env.FOG_CHESS_PIKAFISH;
  if (named) return [path.resolve(named)];
  if (process.env.FOG_CHESS_PIKAFISH_DIR) return [];
  return [shipped('pikafish', PIKAFISH_NAME)];
}

/** The folder the app puts Stockfish in when the player downloads it; tests point it elsewhere. */
export function stockfishFolder(): string {
  return process.env.FOG_CHESS_STOCKFISH_DIR
    ? path.resolve(process.env.FOG_CHESS_STOCKFISH_DIR)
    : path.join(app.getPath('userData'), 'engines', 'stockfish');
}

/** The copy of Stockfish that came in the package (since 27/12/2026 the package has one). */
export function bundledStockfish(): string | undefined {
  return app.isPackaged ? shipped('stockfish', STOCKFISH_NAME) : undefined;
}

/** Copies of Stockfish the app did not install: one the environment names, the one of the package,
 * and in dev the one of the repository, unless a test says where to look. */
export function otherStockfish(): string[] {
  const named = process.env.FOG_CHESS_STOCKFISH;
  if (named) return [path.resolve(named)];
  if (process.env.FOG_CHESS_STOCKFISH_DIR) return [];
  return [shipped('stockfish', STOCKFISH_NAME)];
}

/** Where the host binary, the data directory, Fairy-Stockfish and the saves are, packaged and in dev. */
export function resolveHostPaths(): Omit<HostPaths, 'pikafish' | 'stockfish'> {
  if (app.isPackaged) {
    return {
      binary: path.join(process.resourcesPath, 'bin', HOST_NAME),
      dataDir: path.join(process.resourcesPath, 'data'),
      fsf: existing(path.join(process.resourcesPath, 'engines', 'fairy-stockfish', FSF_NAME)),
      saves: savesDir(),
    };
  }
  const repoRoot = path.resolve(app.getAppPath(), '..');
  const profile = process.env.CHESS_HOST_PROFILE === 'release' ? 'release' : 'debug';
  const source = process.env.CHESS_HOST_BIN || path.join(repoRoot, 'target', profile, HOST_NAME);
  const dataDir = process.env.CHESS_DATA_DIR || path.join(repoRoot, 'data');
  const fsf = existing(process.env.FOG_CHESS_FSF || path.join(repoRoot, 'engines', 'fairy-stockfish', FSF_NAME));
  return { binary: copyForDev(source), dataDir, fsf, saves: savesDir() };
}
