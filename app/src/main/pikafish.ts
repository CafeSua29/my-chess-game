// Knows where an engine, Pikafish (roadmap 47) or Stockfish, is: the copy the package came with,
// or one the player got. Where there is none it downloads the engine when the player asks for it,
// checks that it is the very release the app knows, and has chess-host unpack it into the profile
// folder. The same steps as scripts/lib/pikafish.mjs and scripts/lib/stockfish.mjs do for the repository.
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import type { EngineCommand, EngineProblem, EngineStatus } from '../shared/engine';

export interface Release {
  url: string;
  size: number;
  sha256: string;
  notice: string[];
}

export interface InstallerOptions {
  release: Release;
  /** The folder of the engine; made when needed. */
  folder: string;
  /** File name of the program in it. */
  binary: string;
  /** Other places the program may be in; they are used but never touched. */
  elsewhere: readonly string[];
  /** The one of them that is the copy the app came with, when the package has one. */
  bundled?: string;
  fetch: (url: string, signal: AbortSignal) => Promise<Response>;
  /** Takes the engine out of `archive` into `folder`; fails when it does not run. */
  unpack: (archive: string, folder: string) => Promise<void>;
  onStatus: (status: EngineStatus) => void;
}

/** The status goes out this often while the download runs, in milliseconds. */
const REPORT_EVERY = 200;
/** Files that could not be deleted because they were in use get this name, and go at the next start. */
const LEFTOVER = '.old';

class Failure extends Error {
  constructor(readonly problem: EngineProblem) {
    super(problem);
  }
}

export class EngineInstaller {
  private running: AbortController | null = null;
  private current: EngineStatus;

  constructor(private readonly options: InstallerOptions) {
    this.sweep();
    this.current = this.look();
  }

  /** Where the engine is looked for, installed or not. */
  get places(): string[] {
    return [...this.options.elsewhere, this.target];
  }

  status(): EngineStatus {
    if (!this.running)
      this.current = { ...this.look(), ...(this.current.problem ? { problem: this.current.problem } : {}) };
    return this.current;
  }

  command(command: EngineCommand): EngineStatus {
    if (command.type === 'install') void this.install();
    else if (command.type === 'cancel') this.running?.abort();
    else if (command.type === 'remove') this.remove();
    return command.type === 'install' ? this.current : this.status();
  }

  /** Resolves when it is over, whatever came of it. */
  async install(): Promise<void> {
    if (this.running || this.look().state === 'ready') return;
    const running = new AbortController();
    this.running = running;
    const archive = path.join(this.options.folder, 'release.partial');
    let problem: string | undefined;
    try {
      this.tell({ state: 'downloading', received: 0, size: this.options.release.size });
      fs.mkdirSync(this.options.folder, { recursive: true });
      await this.download(archive, running.signal);
      this.tell({ state: 'unpacking', size: this.options.release.size });
      await this.options.unpack(archive, this.options.folder).catch((error: unknown) => {
        console.error(`[engine] ${error instanceof Error ? error.message : String(error)}`);
        throw new Failure('unpack');
      });
      fs.writeFileSync(path.join(this.options.folder, 'SOURCE.txt'), this.options.release.notice.join('\n'));
    } catch (error) {
      if (running.signal.aborted) problem = 'cancelled' satisfies EngineProblem;
      else problem = error instanceof Failure ? error.problem : error instanceof Error ? error.message : String(error);
    } finally {
      fs.rmSync(archive, { force: true });
      this.running = null;
    }
    this.tell({ ...this.look(), ...(problem ? { problem } : {}) });
  }

  private async download(file: string, signal: AbortSignal): Promise<void> {
    const { url, size, sha256 } = this.options.release;
    let response: Response;
    try {
      response = await this.options.fetch(url, signal);
    } catch {
      throw new Failure('offline');
    }
    if (!response.ok || !response.body) throw new Failure('offline');
    const hash = crypto.createHash('sha256');
    const out = fs.openSync(file, 'w');
    let received = 0;
    let reported = 0;
    try {
      const reader = response.body.getReader();
      for (;;) {
        const part = await reader.read().catch(() => {
          throw new Failure('offline');
        });
        if (part.done) break;
        received += part.value.length;
        // Whatever is longer is something else; it does not get to fill the disk.
        if (received > size) {
          void reader.cancel();
          throw new Failure('wrong-file');
        }
        hash.update(part.value);
        fs.writeSync(out, part.value);
        if (Date.now() - reported >= REPORT_EVERY) {
          reported = Date.now();
          this.tell({ state: 'downloading', received, size });
        }
      }
    } finally {
      fs.closeSync(out);
    }
    if (received !== size || hash.digest('hex') !== sha256) throw new Failure('wrong-file');
  }

  /** Takes the installed engine away. A program that runs cannot be deleted on Windows but it can get
   * another name: it is not found any more, and goes at the next start. */
  private remove(): void {
    if (this.running) return;
    let problem: string | undefined;
    for (const name of this.files()) {
      const file = path.join(this.options.folder, name);
      try {
        fs.rmSync(file, { force: true, recursive: true });
      } catch {
        try {
          fs.renameSync(file, `${file}-${Date.now()}${LEFTOVER}`);
        } catch (error) {
          problem = error instanceof Error ? error.message : String(error);
        }
      }
    }
    this.tell({ ...this.look(), ...(problem ? { problem } : {}) });
  }

  private sweep(): void {
    for (const name of this.files()) {
      if (!name.endsWith(LEFTOVER) && !name.endsWith('.partial')) continue;
      try {
        fs.rmSync(path.join(this.options.folder, name), { force: true });
      } catch {
        // Still running.
      }
    }
  }

  private files(): string[] {
    try {
      return fs.readdirSync(this.options.folder);
    } catch {
      return [];
    }
  }

  private get target(): string {
    return path.join(this.options.folder, this.options.binary);
  }

  private look(): EngineStatus {
    const { size } = this.options.release;
    const { bundled } = this.options;
    // The copy of the package comes first, as it does for the host (`places`): it is the one of this
    // version of the app, and one the player got before may be older.
    if (bundled && this.options.elsewhere.includes(bundled) && fs.existsSync(bundled))
      return { state: 'ready', size, bundled: true };
    if (fs.existsSync(this.target)) return { state: 'ready', size };
    return this.options.elsewhere.some((place) => fs.existsSync(place))
      ? { state: 'ready', size, foreign: true }
      : { state: 'absent', size };
  }

  private tell(status: EngineStatus): void {
    this.current = status;
    this.options.onStatus(status);
  }
}
