import type { Event, Request, Response, ResponseEnvelope } from '../shared/protocol/index';

/** The way to a chess-host that runs: lines of JSON, without their line break. */
export interface HostPipe {
  write(line: string): void;
  close(): void;
}

/** Starts a chess-host: a process of its own (host-process.ts), or what a phone has instead
 * (mobile/host.ts). `onGone` says once or more that it stopped, also when it could not start. */
export type OpenHost = (ends: { onLine(line: string): void; onGone(reason: string): void }) => HostPipe;

export interface HostHandlers {
  /** An event for the local player. */
  onEvent(event: Event): void;
  /** A reply or event for the guest `peer`, as a line without the `peer` field. */
  onPeerLine(peer: number, line: string): void;
  /** The host stopped; whatever it held (a game, a room) is gone. */
  onGone(): void;
}

interface Pending {
  resolve: (response: Response) => void;
  reject: (error: Error) => void;
}

/**
 * Talks to chess-host over JSON lines. The host is started on the first request and again on the
 * first request after it died; the game it was holding is lost in that case, so the UI has to start
 * a new one. Lines carrying a `peer` belong to a guest of an online room and are handed over
 * untouched (minus that field); the local UI never sees them.
 */
export class HostClient {
  private pipe: HostPipe | null = null;
  private readonly pending = new Map<number, Pending>();
  /** Request ids start at 1; the host uses 0 for lines it could not read. */
  private nextId = 1;

  constructor(
    private readonly open: OpenHost,
    private readonly handlers: HostHandlers,
  ) {}

  request(req: Request): Promise<Response> {
    return new Promise<Response>((resolve, reject) => {
      let pipe: HostPipe;
      try {
        pipe = this.ensurePipe();
      } catch (error) {
        reject(error instanceof Error ? error : new Error(String(error)));
        return;
      }
      const id = this.nextId;
      this.nextId += 1;
      this.pending.set(id, { resolve, reject });
      pipe.write(JSON.stringify({ id, req }));
    });
  }

  /** Passes a request of the guest `peer` on; its reply comes back through `onPeerLine`. */
  forward(peer: number, id: number, req: unknown): void {
    this.pipe?.write(JSON.stringify({ id, req, peer }));
  }

  get running(): boolean {
    return this.pipe !== null;
  }

  dispose(): void {
    const pipe = this.pipe;
    this.pipe = null;
    this.rejectAll(new Error('the chess host was shut down'));
    pipe?.close();
  }

  private ensurePipe(): HostPipe {
    if (this.pipe) return this.pipe;
    let gone = false;
    const pipe = this.open({
      onLine: (line) => this.onLine(line),
      onGone: (reason) => {
        if (gone) return;
        gone = true;
        if (this.pipe === pipe) this.pipe = null;
        this.rejectAll(new Error(reason));
        this.handlers.onGone();
      },
    });
    this.pipe = pipe;
    return pipe;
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
