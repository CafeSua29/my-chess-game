import { type ChildProcessWithoutNullStreams, spawn } from 'node:child_process';
import readline from 'node:readline';
import type { Event, Request, Response, ResponseEnvelope } from '../shared/protocol';

export interface HostPaths {
  /** The chess-host executable to spawn. */
  binary: string;
  /** Directory passed to the host as --data. */
  dataDir: string;
  /** The Fairy-Stockfish binary passed as --fsf, when it is installed. */
  fsf?: string;
  /** Where Pikafish may be, each passed as --pikafish: the host looks there whenever it is wanted. */
  pikafish: readonly string[];
  /** Where Stockfish may be, each passed as --stockfish. */
  stockfish: readonly string[];
  /** Folder of the saved games, passed as --saves. */
  saves?: string;
}

export interface HostHandlers {
  /** An event for the local player. */
  onEvent(event: Event): void;
  /** A reply or event for the guest `peer`, as a line without the `peer` field. */
  onPeerLine(peer: number, line: string): void;
  /** The host process stopped; whatever it held (a game, a room) is gone. */
  onGone(): void;
}

interface Pending {
  resolve: (response: Response) => void;
  reject: (error: Error) => void;
}

/**
 * Talks to the chess-host process over JSON lines. The host is spawned on the first request and
 * again on the first request after it died; the game it was holding is lost in that case, so the
 * UI has to start a new one. Lines carrying a `peer` belong to a guest of an online room and are
 * handed over untouched (minus that field); the local UI never sees them.
 */
export class HostClient {
  private child: ChildProcessWithoutNullStreams | null = null;
  private readonly pending = new Map<number, Pending>();
  /** Request ids start at 1; the host uses 0 for lines it could not read. */
  private nextId = 1;

  /** `resolvePaths` runs before every spawn, so dev mode can hand out a fresh copy of the binary. */
  constructor(
    private readonly resolvePaths: () => HostPaths,
    private readonly handlers: HostHandlers,
  ) {}

  request(req: Request): Promise<Response> {
    return new Promise<Response>((resolve, reject) => {
      let child: ChildProcessWithoutNullStreams;
      try {
        child = this.ensureChild();
      } catch (error) {
        reject(error instanceof Error ? error : new Error(String(error)));
        return;
      }
      const id = this.nextId;
      this.nextId += 1;
      this.pending.set(id, { resolve, reject });
      child.stdin.write(`${JSON.stringify({ id, req })}\n`);
    });
  }

  /** Passes a request of the guest `peer` on; its reply comes back through `onPeerLine`. */
  forward(peer: number, id: number, req: unknown): void {
    const child = this.child;
    if (!child) return;
    child.stdin.write(`${JSON.stringify({ id, req, peer })}\n`);
  }

  get running(): boolean {
    return this.child !== null;
  }

  /** Stops the host. Closing stdin lets it exit on its own; the kill is a fallback. */
  dispose(): void {
    const child = this.child;
    this.child = null;
    this.rejectAll(new Error('the chess host was shut down'));
    if (child) {
      child.stdin.end();
      child.kill();
    }
  }

  private ensureChild(): ChildProcessWithoutNullStreams {
    if (this.child) return this.child;
    const { binary, dataDir, fsf, pikafish, stockfish, saves } = this.resolvePaths();
    const args = [
      '--data',
      dataDir,
      ...(fsf ? ['--fsf', fsf] : []),
      ...pikafish.flatMap((place) => ['--pikafish', place]),
      ...stockfish.flatMap((place) => ['--stockfish', place]),
      ...(saves ? ['--saves', saves] : []),
    ];
    // The binary is a real executable: spawned without a shell, so paths with spaces stay intact.
    const child = spawn(binary, args, { stdio: ['pipe', 'pipe', 'pipe'], windowsHide: true });
    this.child = child;

    readline.createInterface({ input: child.stdout }).on('line', (line) => this.onLine(line));
    child.stderr.setEncoding('utf8');
    child.stderr.on('data', (chunk: string) => console.error(`[chess-host] ${chunk.trimEnd()}`));
    // Writes to a dead process surface here; the exit/error handlers below do the reporting.
    child.stdin.on('error', () => {});

    let gone = false;
    const onGone = (reason: string): void => {
      if (gone) return;
      gone = true;
      if (this.child === child) this.child = null;
      this.rejectAll(new Error(reason));
      this.handlers.onGone();
    };
    child.on('error', (error) => onGone(`the chess host could not be started (${binary}): ${error.message}`));
    child.on('exit', (code, signal) => onGone(`the chess host stopped (code ${code ?? 'none'}, signal ${signal ?? 'none'})`));
    return child;
  }

  private onLine(line: string): void {
    let envelope: Record<string, unknown>;
    try {
      envelope = JSON.parse(line) as Record<string, unknown>;
    } catch {
      console.error(`[chess-host] unreadable line: ${line}`);
      return;
    }
    if (typeof envelope.peer === 'number') {
      const { peer, ...rest } = envelope;
      this.handlers.onPeerLine(peer, JSON.stringify(rest));
      return;
    }
    if ('event' in envelope) {
      this.handlers.onEvent(envelope.event as Event);
      return;
    }
    const reply = envelope as unknown as ResponseEnvelope;
    const waiting = this.pending.get(reply.id);
    if (!waiting) {
      console.error(`[chess-host] reply to unknown request ${reply.id}`);
      return;
    }
    this.pending.delete(reply.id);
    waiting.resolve(reply.res);
  }

  private rejectAll(error: Error): void {
    const waiting = [...this.pending.values()];
    this.pending.clear();
    for (const entry of waiting) entry.reject(error);
  }
}
