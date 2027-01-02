import crypto from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import {
  type EngineStatus,
  PIKAFISH,
  STOCKFISH,
  engineStanding,
  isEngineCommand,
  stockfishBuild,
} from '../shared/engine';
import { EngineInstaller, type InstallerOptions } from './pikafish';

const ARCHIVE = Buffer.from('the release, as its makers packed it');
const size = ARCHIVE.length;

let folder: string;
beforeEach(() => {
  folder = path.join(fs.mkdtempSync(path.join(os.tmpdir(), 'fog-chess-engine-')), 'pikafish');
});
afterEach(() => {
  fs.rmSync(path.dirname(folder), { recursive: true, force: true });
});

function installer(over: Partial<InstallerOptions> = {}): { engine: EngineInstaller; told: EngineStatus[] } {
  const told: EngineStatus[] = [];
  const engine = new EngineInstaller({
    release: {
      url: 'https://example.test/p.7z',
      size: ARCHIVE.length,
      sha256: crypto.createHash('sha256').update(ARCHIVE).digest('hex'),
      notice: ['Where it is from', ''],
    },
    folder,
    binary: 'pikafish.exe',
    elsewhere: [],
    fetch: () => Promise.resolve(new Response(new Uint8Array(ARCHIVE))),
    unpack: async (archive, into) => {
      expect(fs.readFileSync(archive)).toEqual(ARCHIVE);
      fs.writeFileSync(path.join(into, 'pikafish.exe'), 'engine');
    },
    onStatus: (status) => told.push(status),
    ...over,
  });
  return { engine, told };
}

describe('getting an engine', () => {
  it('downloads, checks and unpacks it, and takes it away again', async () => {
    const { engine, told } = installer();
    expect(engine.status()).toEqual({ state: 'absent', size });
    await engine.install();
    expect(told.map((status) => status.state)).toEqual(['downloading', 'downloading', 'unpacking', 'ready']);
    // The window is told how much there is to get, whichever engine it is.
    expect(told.every((status) => status.size === size)).toBe(true);
    expect(fs.readdirSync(folder).sort()).toEqual(['SOURCE.txt', 'pikafish.exe']);
    expect(engine.places).toEqual([path.join(folder, 'pikafish.exe')]);
    expect(engine.command({ type: 'remove' })).toEqual({ state: 'absent', size });
    expect(fs.readdirSync(folder)).toEqual([]);
  });

  it('never unpacks a file that is not the release', async () => {
    let unpacked = false;
    const unpack = async (): Promise<void> => {
      unpacked = true;
    };
    const other = Buffer.from(ARCHIVE);
    other[0] ^= 1;
    for (const body of [other, ARCHIVE.subarray(1), Buffer.concat([ARCHIVE, ARCHIVE])]) {
      const { engine } = installer({ unpack, fetch: () => Promise.resolve(new Response(new Uint8Array(body))) });
      await engine.install();
      expect(engine.status()).toEqual({ state: 'absent', size, problem: 'wrong-file' });
      expect(fs.readdirSync(folder)).toEqual([]);
    }
    expect(unpacked).toBe(false);
  });

  it('says what went wrong and can be asked again', async () => {
    const offline = installer({ fetch: () => Promise.reject(new Error('no network')) });
    await offline.engine.install();
    expect(offline.engine.status()).toEqual({ state: 'absent', size, problem: 'offline' });
    const missing = installer({ fetch: () => Promise.resolve(new Response('gone', { status: 404 })) });
    await missing.engine.install();
    expect(missing.engine.status().problem).toBe('offline');
    let tries = 0;
    const once = installer({
      unpack: async (_archive, into) => {
        tries += 1;
        if (tries === 1) throw new Error('it does not run here');
        fs.writeFileSync(path.join(into, 'pikafish.exe'), 'engine');
      },
    });
    await once.engine.install();
    expect(once.engine.status()).toEqual({ state: 'absent', size, problem: 'unpack' });
    await once.engine.install();
    expect(once.engine.status()).toEqual({ state: 'ready', size });
  });

  it('stops when the player has thought better of it', async () => {
    const { engine } = installer({
      fetch: (_url, signal) =>
        Promise.resolve(
          new Response(
            new ReadableStream({
              start(controller) {
                controller.enqueue(new Uint8Array(ARCHIVE.subarray(0, 4)));
                signal.addEventListener('abort', () => controller.error(new Error('aborted')));
              },
            }),
          ),
        ),
    });
    const running = engine.install();
    // A second press does not start a second download.
    engine.command({ type: 'install' });
    await new Promise((resolve) => setTimeout(resolve, 10));
    engine.command({ type: 'cancel' });
    await running;
    expect(engine.status()).toEqual({ state: 'absent', size, problem: 'cancelled' });
    expect(fs.readdirSync(folder)).toEqual([]);
  });

  it('uses a copy that is elsewhere, and leaves it alone', () => {
    const own = path.join(path.dirname(folder), 'mine.exe');
    fs.writeFileSync(own, 'engine');
    const { engine } = installer({ elsewhere: [own] });
    expect(engine.status()).toEqual({ state: 'ready', size, foreign: true });
    expect(engine.places[0]).toBe(own);
    engine.command({ type: 'remove' });
    expect(fs.existsSync(own)).toBe(true);
  });

  it('knows the copy the app came with, and neither gets another nor removes it', async () => {
    const shipped = path.join(path.dirname(folder), 'resources', 'pikafish.exe');
    fs.mkdirSync(path.dirname(shipped), { recursive: true });
    fs.writeFileSync(shipped, 'engine');
    let fetched = false;
    const fetch = (): Promise<Response> => {
      fetched = true;
      return Promise.resolve(new Response(new Uint8Array(ARCHIVE)));
    };
    const { engine } = installer({ elsewhere: [shipped], bundled: shipped, fetch });
    expect(engine.status()).toEqual({ state: 'ready', size, bundled: true });
    // The card says so, unless the host does not offer the bot: then the program did not start here.
    expect(engineStanding(engine.status())).toBe('bundled');
    expect(engineStanding(engine.status(), true)).toBe('bundled');
    expect(engineStanding(engine.status(), false)).toBe('idle');
    expect(engineStanding({ state: 'ready', foreign: true }, false)).toBe('foreign');
    expect(engineStanding({ state: 'ready' }, false)).toBe('own');
    // The host is told of it before any copy the player got themselves.
    expect(engine.places).toEqual([shipped, path.join(folder, 'pikafish.exe')]);
    await engine.install();
    expect(fetched).toBe(false);
    engine.command({ type: 'remove' });
    expect(fs.existsSync(shipped)).toBe(true);
    expect(engine.status().bundled).toBe(true);
    // A copy got with an older version of the app does not hide it.
    fs.mkdirSync(folder, { recursive: true });
    fs.writeFileSync(path.join(folder, 'pikafish.exe'), 'an older engine');
    expect(engine.status()).toEqual({ state: 'ready', size, bundled: true });
    // A package without the engine: the path is known, nothing is there, and it can be got.
    fs.rmSync(folder, { recursive: true, force: true });
    const without = installer({
      elsewhere: [path.join(path.dirname(folder), 'nowhere.exe')],
      bundled: path.join(path.dirname(folder), 'nowhere.exe'),
    });
    expect(without.engine.status()).toEqual({ state: 'absent', size });
    await without.engine.install();
    expect(without.engine.status()).toEqual({ state: 'ready', size });
  });

  it('clears away at the start what could not be deleted before', () => {
    fs.mkdirSync(folder, { recursive: true });
    fs.writeFileSync(path.join(folder, 'pikafish.exe-1.old'), '');
    // Under both names: the one of today, and the one of the app before Stockfish.
    fs.writeFileSync(path.join(folder, 'release.partial'), '');
    fs.writeFileSync(path.join(folder, 'release.7z.partial'), '');
    installer();
    expect(fs.readdirSync(folder)).toEqual([]);
  });

  it('knows one release, from its makers', () => {
    expect(PIKAFISH.url).toMatch(/^https:\/\/github\.com\/official-pikafish\/Pikafish\/releases\/download\//);
    expect(PIKAFISH.url).toContain(PIKAFISH.version);
    expect(PIKAFISH.sha256).toMatch(/^[0-9a-f]{64}$/);
    expect(PIKAFISH.notice.join(' ')).toContain('no commercial use');
  });

  it('knows one release of Stockfish for each kind of computer, from its makers', () => {
    const builds = Object.entries(STOCKFISH.builds);
    expect(builds.map(([computer]) => computer).sort()).toEqual([
      'android-arm64',
      'darwin-arm64',
      'darwin-x64',
      'linux-x64',
      'win32-x64',
    ]);
    const names: Record<string, string> = {
      'android-arm64': 'android-arm64-universal',
      'darwin-arm64': 'macos-universal',
      'darwin-x64': 'macos-universal',
      'linux-x64': 'linux-x86-64-universal',
      'win32-x64': 'windows-x86-64-universal',
    };
    for (const [computer, build] of builds) {
      expect(build.url).toMatch(/^https:\/\/github\.com\/official-stockfish\/Stockfish\/releases\/download\//);
      expect(build.url).toContain(`/${STOCKFISH.version}/`);
      // The build that runs on every processor of the kind: the app does not ask which one it is on.
      expect(build.url).toContain(names[computer]);
      expect(build.sha256).toMatch(/^[0-9a-f]{64}$/);
      expect(build.size).toBeGreaterThan(50_000_000);
      const [platform, arch] = computer.split('-');
      expect(stockfishBuild(platform, arch)).toEqual(build);
    }
    // One archive for each system: the program for macOS holds both kinds of Mac.
    expect(STOCKFISH.builds['darwin-arm64']).toEqual(STOCKFISH.builds['darwin-x64']);
    expect(new Set(builds.map(([, build]) => build.sha256)).size).toBe(builds.length - 1);
    // Where there is no official build the app offers nothing, and does not guess one.
    expect(stockfishBuild('win32', 'arm64')).toBeUndefined();
    expect(STOCKFISH.notice.join(' ')).toContain('General Public License, version 3');
  });

  it('reads commands of the window with care', () => {
    expect(isEngineCommand({ type: 'install' })).toBe(true);
    expect(isEngineCommand({ type: 'install', engine: 'stockfish' })).toBe(true);
    expect(isEngineCommand({ type: 'status', engine: 'pikafish' })).toBe(true);
    for (const value of [
      null,
      'install',
      { type: 'run' },
      {},
      { type: 'install', engine: 'other' },
      { type: 'remove', engine: 7 },
    ])
      expect(isEngineCommand(value)).toBe(false);
  });
});
