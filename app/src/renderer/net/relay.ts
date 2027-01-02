// The relay: when the two computers cannot connect directly, the lines of the game go through the
// MQTT brokers that carried the signalling. Each guest gets its own keys from an ECDH exchange made
// in the offer and the answer, so someone who knows only the room code can neither read nor forge
// them; each direction has its own key, so a message cannot be bounced back to where it came from.
// Brokers may drop a message (QoS 0, rate limits) and every message comes once per broker: frames
// are numbered, put back in order, acknowledged, and sent again until acknowledged.
import { FrameJoiner, type PeerChannel, toFrames } from './peer';
import { hex, seal, unseal } from './signal';

const encoder = new TextEncoder();
const CURVE = { name: 'ECDH', namedCurve: 'P-256' } as const;
/** An uncompressed P-256 point: 0x04, then x and y. */
const PUBLIC_KEY_BYTES = 65;
/** Smaller than a data channel frame: public brokers are slower and may cap message sizes. */
const FRAME_CHARS = 16_000;
/** Frames received past a missing one, kept until it comes; a peer sending more is broken. */
const MAX_AHEAD = 1024;

/** The key that seals what this side sends and the key that opens what it receives. */
export interface RelayKeys {
  send: CryptoKey;
  receive: CryptoKey;
}

export interface RelayKeyPair {
  pair: CryptoKeyPair;
  /** The public key as hex, for the `k` of an offer or an answer. */
  publicKey: string;
}

export async function relayKeyPair(): Promise<RelayKeyPair> {
  const pair = await crypto.subtle.generateKey(CURVE, false, ['deriveBits']);
  const raw = new Uint8Array(await crypto.subtle.exportKey('raw', pair.publicKey));
  return { pair, publicKey: hex(raw) };
}

function fromHex(text: string): Uint8Array<ArrayBuffer> {
  if (!/^(?:[0-9a-f]{2})+$/.test(text)) throw new Error('a relay key is not hex');
  return Uint8Array.from(text.match(/../g) ?? [], (pair) => parseInt(pair, 16));
}

/**
 * The keys of the relay between the room and the guest `guest`, from this side's pair and the
 * other side's public key. Both sides get the same two keys, swapped.
 */
export async function relayKeys(
  own: CryptoKeyPair,
  theirPublicKey: string,
  guest: string,
  side: 'host' | 'guest',
): Promise<RelayKeys> {
  const raw = fromHex(theirPublicKey);
  if (raw.length !== PUBLIC_KEY_BYTES) throw new Error('a relay key has the wrong size');
  const theirs = await crypto.subtle.importKey('raw', raw, CURVE, false, []);
  const shared = await crypto.subtle.deriveBits({ name: 'ECDH', public: theirs }, own.privateKey, 256);
  const base = await crypto.subtle.importKey('raw', shared, 'HKDF', false, ['deriveKey']);
  const derive = (direction: 'up' | 'down'): Promise<CryptoKey> =>
    crypto.subtle.deriveKey(
      {
        name: 'HKDF',
        hash: 'SHA-256',
        salt: encoder.encode('fog-chess relay v1'),
        info: encoder.encode(`${guest}/${direction}`),
      },
      base,
      { name: 'AES-GCM', length: 256 },
      false,
      ['encrypt', 'decrypt'],
    );
  // "up" goes from the guest to the room, "down" from the room to the guest.
  const [up, down] = await Promise.all([derive('up'), derive('down')]);
  return side === 'guest' ? { send: up, receive: down } : { send: down, receive: up };
}

/**
 * One relay message. `a`: every frame up to this number arrived. `s` and `f`: frame number `s`
 * (counted from 1) is `f`, a frame as cut by `toFrames`. `x`: the sender closed the relay.
 * A message with `a` only acknowledges, keeps the relay alive, or knocks to open it.
 */
interface RelayMessage {
  a: number;
  s?: number;
  f?: string;
  x?: true;
}

function isRelayMessage(value: unknown): value is RelayMessage {
  if (typeof value !== 'object' || value === null) return false;
  const { a, s, f, x } = value as Record<string, unknown>;
  const count = (n: unknown): boolean => typeof n === 'number' && Number.isInteger(n) && n >= 0;
  if (!count(a)) return false;
  if (x !== undefined && x !== true) return false;
  if (s === undefined && f === undefined) return true;
  return count(s) && (s as number) > 0 && typeof f === 'string' && f.length <= FRAME_CHARS + 1;
}

export interface RelayTiming {
  /** How often the timers look at the relay. */
  tickMs: number;
  /** Not opened yet: how often to knock. */
  knockMs: number;
  /** A frame not acknowledged after this long is sent again. */
  resendMs: number;
  /** Nothing sent for this long: a message keeps the relay alive. */
  pingMs: number;
  /** Nothing heard for this long: the other side is gone. */
  silenceMs: number;
  /** A received frame is acknowledged after this long unless a frame going back carries it. */
  ackDelayMs: number;
}

/** A tick this many times later than planned means that this app stood still. */
const STALL_TICKS = 4;

export const RELAY_TIMING: RelayTiming = {
  tickMs: 500,
  knockMs: 1000,
  resendMs: 2500,
  pingMs: 4000,
  silenceMs: 20_000,
  ackDelayMs: 150,
};

/**
 * Lines over the relay. The guest creates one and calls `start` to knock; the room creates one when
 * it answers, and it opens with the first message that comes sealed with the right key.
 */
export class RelayChannel implements PeerChannel {
  onLine: (line: string) => void = () => {};
  /** Called once, whichever side closed, and also when it closes before it opened. */
  onClose: () => void = () => {};
  /** Called before the first line, when the other side was first heard. */
  onOpen: () => void = () => {};
  /** Resolves when the other side was first heard; rejects when the relay closed before. */
  readonly opened: Promise<void>;

  private resolveOpened: () => void = () => {};
  private rejectOpened: (error: Error) => void = () => {};
  private heard = false;
  private closed = false;
  private timer: ReturnType<typeof setInterval> | undefined;
  private ackTimer: ReturnType<typeof setTimeout> | undefined;
  private lastHeard = 0;
  private lastTick = 0;
  private lastSent = 0;
  private nextFrame = 1;
  private readonly unacked = new Map<number, { frame: string; sentAt: number }>();
  /** Every frame up to this one was handed on, in order. */
  private delivered = 0;
  private readonly ahead = new Map<number, string>();
  private readonly joiner = new FrameJoiner();
  /** Sealing is asynchronous; messages leave in the order they were made. */
  private sending: Promise<void> = Promise.resolve();

  constructor(
    private readonly keys: RelayKeys,
    private readonly publish: (payload: Uint8Array) => void,
    private readonly timing: RelayTiming = RELAY_TIMING,
  ) {
    this.opened = new Promise((resolve, reject) => {
      this.resolveOpened = resolve;
      this.rejectOpened = reject;
    });
    // Nobody may be waiting (the room's side): a relay that never opens is not an error.
    this.opened.catch(() => {});
  }

  /** Starts the timers and knocks until the other side answers. */
  start(): void {
    if (this.timer !== undefined || this.closed) return;
    this.lastHeard = Date.now();
    this.lastTick = this.lastHeard;
    this.timer = setInterval(() => this.tick(), this.timing.tickMs);
    this.post({ a: this.delivered });
  }

  send(line: string): void {
    if (this.closed) return;
    for (const frame of toFrames(line, FRAME_CHARS)) {
      const s = this.nextFrame;
      this.nextFrame += 1;
      this.unacked.set(s, { frame, sentAt: Date.now() });
      this.post({ a: this.delivered, s, f: frame });
    }
  }

  /**
   * Tells the other side, if it ever talked to it, and stops; resolves once that last message was
   * handed to the brokers.
   */
  close(): Promise<void> {
    if (this.closed) return this.sending;
    if (this.timer !== undefined) this.post({ a: this.delivered, x: true });
    this.stop();
    return this.sending;
  }

  /** A message from the brokers (one copy per broker). */
  async receive(payload: Uint8Array): Promise<void> {
    if (this.closed) return;
    const message = await unseal(this.keys.receive, payload);
    if (this.closed || !isRelayMessage(message)) return;
    this.lastHeard = Date.now();
    if (!this.heard) {
      this.heard = true;
      this.start();
      this.resolveOpened();
      this.onOpen();
      // Let a knocking guest know at once that the room is there.
      this.ackSoon();
    }
    if (message.x) {
      this.stop();
      return;
    }
    for (const s of this.unacked.keys()) if (s <= message.a) this.unacked.delete(s);
    if (message.s === undefined || message.f === undefined) return;
    if (message.s > this.delivered) {
      if (message.s - this.delivered > MAX_AHEAD) {
        void this.close();
        return;
      }
      this.ahead.set(message.s, message.f);
      while (this.ahead.has(this.delivered + 1)) {
        const frame = this.ahead.get(this.delivered + 1) as string;
        this.ahead.delete(this.delivered + 1);
        this.delivered += 1;
        let line: string | null;
        try {
          line = this.joiner.push(frame);
        } catch {
          void this.close();
          return;
        }
        if (line !== null) this.onLine(line);
        if (this.closed) return;
      }
    }
    // Also for a frame that came again: the acknowledgement it waits for was lost.
    this.ackSoon();
  }

  private tick(): void {
    const now = Date.now();
    // Time this app stood still itself (the computer slept or was too busy to run the timers) is
    // no silence of the other side: what came meanwhile is still waiting to be read.
    const stall = now - this.lastTick - STALL_TICKS * this.timing.tickMs;
    this.lastTick = now;
    if (stall > 0) this.lastHeard = Math.min(now, this.lastHeard + stall);
    if (now - this.lastHeard > this.timing.silenceMs) {
      this.stop();
      return;
    }
    for (const [s, entry] of this.unacked) {
      if (now - entry.sentAt < this.timing.resendMs) continue;
      entry.sentAt = now;
      this.post({ a: this.delivered, s, f: entry.frame });
    }
    if (now - this.lastSent >= (this.heard ? this.timing.pingMs : this.timing.knockMs))
      this.post({ a: this.delivered });
  }

  private ackSoon(): void {
    if (this.ackTimer !== undefined) return;
    this.ackTimer = setTimeout(() => {
      this.ackTimer = undefined;
      if (!this.closed) this.post({ a: this.delivered });
    }, this.timing.ackDelayMs);
  }

  private post(message: RelayMessage): void {
    this.lastSent = Date.now();
    this.sending = this.sending.then(async () => this.publish(await seal(this.keys.send, message))).catch(() => {});
  }

  private stop(): void {
    if (this.closed) return;
    this.closed = true;
    clearInterval(this.timer);
    clearTimeout(this.ackTimer);
    this.unacked.clear();
    this.ahead.clear();
    this.rejectOpened(new Error('the relay closed'));
    this.onClose();
  }
}
