// Signalling over public MQTT brokers. Both players derive from the room code a topic and an
// AES-GCM key: the broker sees only a hash of the code and sealed messages, and a message that
// does not open with the key (someone without the code) is dropped. When the two computers cannot
// connect directly, the same link also carries the game itself (see relay.ts).
import { MqttClient } from './mqtt';

const encoder = new TextEncoder();
const decoder = new TextDecoder();

/** Slows down guessing a code from its topic; a room lives minutes, a code is 30 bits. */
const KEY_ITERATIONS = 100_000;
const IV_BYTES = 12;

export interface RoomKeys {
  /** Topic prefix of the room, e.g. "fogchess/v1/3fa9…". */
  base: string;
  key: CryptoKey;
}

export function hex(bytes: Uint8Array): string {
  return [...bytes].map((byte) => byte.toString(16).padStart(2, '0')).join('');
}

export function randomHex(bytes: number): string {
  return hex(crypto.getRandomValues(new Uint8Array(bytes)));
}

export async function roomKeys(code: string): Promise<RoomKeys> {
  const material = await crypto.subtle.importKey('raw', encoder.encode(code), 'PBKDF2', false, ['deriveBits']);
  const bits = new Uint8Array(
    await crypto.subtle.deriveBits(
      { name: 'PBKDF2', hash: 'SHA-256', salt: encoder.encode('fog-chess room v1'), iterations: KEY_ITERATIONS },
      material,
      384,
    ),
  );
  const key = await crypto.subtle.importKey('raw', bits.slice(16), 'AES-GCM', false, ['encrypt', 'decrypt']);
  return { base: `fogchess/v1/${hex(bits.slice(0, 16))}`, key };
}

/** IV followed by the AES-GCM ciphertext of the JSON text of `message`. */
export async function seal(key: CryptoKey, message: unknown): Promise<Uint8Array> {
  const iv = crypto.getRandomValues(new Uint8Array(IV_BYTES));
  const data = new Uint8Array(
    await crypto.subtle.encrypt({ name: 'AES-GCM', iv }, key, encoder.encode(JSON.stringify(message))),
  );
  const out = new Uint8Array(IV_BYTES + data.length);
  out.set(iv);
  out.set(data, IV_BYTES);
  return out;
}

/** The message sealed in `bytes`, or null when it was not sealed with `key` or was altered. */
export async function unseal(key: CryptoKey, bytes: Uint8Array): Promise<unknown> {
  if (bytes.length <= IV_BYTES) return null;
  try {
    const plain = await crypto.subtle.decrypt(
      { name: 'AES-GCM', iv: bytes.slice(0, IV_BYTES) },
      key,
      bytes.slice(IV_BYTES),
    );
    return JSON.parse(decoder.decode(plain)) as unknown;
  } catch {
    return null;
  }
}

/**
 * What the two sides tell each other. `n` is a nonce: the same message may come from several
 * brokers. `k` is the sender's public key for the relay (relay.ts); apps made before the relay
 * leave it out, and then only a direct connection is tried.
 */
export type Signal = { t: 'offer' | 'answer'; g: string; n: string; sdp: string; k?: string };

function isSignal(value: unknown): value is Signal {
  if (typeof value !== 'object' || value === null) return false;
  const entry = value as Record<string, unknown>;
  return (
    (entry.t === 'offer' || entry.t === 'answer') &&
    typeof entry.g === 'string' &&
    typeof entry.n === 'string' &&
    typeof entry.sdp === 'string' &&
    (entry.k === undefined || typeof entry.k === 'string')
  );
}

/**
 * The room's channel on every broker that answers. Messages are published on all of them and
 * deduplicated on arrival. Hosting keeps the link while the room is open and reconnects lost
 * brokers; so does a guest playing through the relay (`stayConnected`).
 */
export class SignalLink {
  onSignal: (signal: Signal) => void = () => {};
  /** Every broker is gone and none came back. */
  onDown: () => void = () => {};

  private readonly clients = new Map<string, MqttClient>();
  /** Full topic name → what to do with a message on it; every broker subscribes to all of them. */
  private readonly topics = new Map<string, (payload: Uint8Array) => void>();
  private readonly seen = new Set<string>();
  private closed = false;
  private retryTimer: ReturnType<typeof setTimeout> | undefined;

  private constructor(
    private readonly urls: readonly string[],
    private readonly keys: RoomKeys,
    private reconnect: boolean,
  ) {}

  /** Connects to the brokers and subscribes to `topic` under the room; fails when no broker works. */
  static async open(urls: readonly string[], keys: RoomKeys, topic: string, reconnect: boolean): Promise<SignalLink> {
    const link = new SignalLink(urls, keys, reconnect);
    link.topics.set(link.full(topic), (payload) => void link.receive(payload));
    const results = await Promise.allSettled(urls.map((url) => link.connect(url)));
    if (link.clients.size === 0) {
      link.close();
      const reasons = results.flatMap((result) =>
        result.status === 'rejected' ? [String(result.reason?.message ?? result.reason)] : [],
      );
      throw new Error(`no signalling server answered (${reasons.join('; ')})`);
    }
    if (reconnect) link.scheduleRetry();
    return link;
  }

  async send(topic: string, signal: Signal): Promise<void> {
    this.publish(topic, await seal(this.keys.key, signal));
  }

  /** Publishes `payload` as it is on `topic` under the room, on every connected broker. */
  publish(topic: string, payload: Uint8Array): void {
    if (this.closed) return;
    for (const client of this.clients.values()) client.publish(this.full(topic), payload);
  }

  /**
   * Hands every message on `topic` under the room to `handler`, as it came (one copy per broker),
   * also from brokers that connect later. Resolves once a connected broker confirmed it.
   */
  async listen(topic: string, handler: (payload: Uint8Array) => void): Promise<void> {
    const full = this.full(topic);
    this.topics.set(full, handler);
    const results = await Promise.allSettled([...this.clients.values()].map((client) => client.subscribe(full)));
    if (!results.some((result) => result.status === 'fulfilled'))
      throw new Error('no signalling server confirmed the subscription');
  }

  /** From now on, lost brokers are tried again (a guest playing through the relay needs them). */
  stayConnected(): void {
    if (this.reconnect || this.closed) return;
    this.reconnect = true;
    this.scheduleRetry();
  }

  close(): void {
    this.closed = true;
    clearTimeout(this.retryTimer);
    for (const client of this.clients.values()) client.close();
    this.clients.clear();
  }

  private async connect(url: string): Promise<void> {
    const client = await MqttClient.connect(url, { clientId: `fogchess-${randomHex(8)}` });
    if (this.closed) {
      client.close();
      return;
    }
    client.onMessage = (topic, payload) => this.topics.get(topic)?.(payload);
    client.onClose = () => {
      if (this.clients.get(url) !== client) return;
      this.clients.delete(url);
      if (this.closed) return;
      if (this.clients.size === 0 && !this.reconnect) this.onDown();
      if (this.reconnect) this.scheduleRetry();
    };
    this.clients.set(url, client);
    try {
      await Promise.all([...this.topics.keys()].map((topic) => client.subscribe(topic)));
    } catch (error) {
      this.clients.delete(url);
      client.close();
      throw error;
    }
  }

  /** Hosting: every 10 s, brokers that are not connected are tried again; all down for 30 s reports it. */
  private scheduleRetry(): void {
    clearTimeout(this.retryTimer);
    let downSince = this.clients.size === 0 ? Date.now() : 0;
    const tick = async (): Promise<void> => {
      if (this.closed) return;
      const missing = this.urls.filter((url) => !this.clients.has(url));
      await Promise.allSettled(missing.map((url) => this.connect(url)));
      if (this.closed) return;
      if (this.clients.size === 0) {
        if (downSince === 0) downSince = Date.now();
        else if (Date.now() - downSince >= 30_000) {
          downSince = Date.now();
          this.onDown();
        }
      } else {
        downSince = 0;
      }
      this.retryTimer = setTimeout(() => void tick(), 10_000);
    };
    this.retryTimer = setTimeout(() => void tick(), 10_000);
  }

  private full(topic: string): string {
    return `${this.keys.base}/${topic}`;
  }

  private async receive(payload: Uint8Array): Promise<void> {
    const message = await unseal(this.keys.key, payload);
    if (!isSignal(message) || this.seen.has(message.n) || this.closed) return;
    this.seen.add(message.n);
    this.onSignal(message);
  }
}
