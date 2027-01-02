// A plain line to the public brokers for matchmaking and the leaderboard (roadmap 42): topics to
// listen to and texts to publish. It knows nothing of what it carries; main signs, seals and checks
// everything. Rooms have links of their own (signal.ts) and are not touched by it.
import type { NetMessage } from '../../shared/online';
import { MqttClient } from './mqtt';
import { randomHex } from './signal';

const RETRY_MS = 10_000;
/** Longer texts are nothing of ours. */
const MAX_TEXT = 48 * 1024;
/** Texts handed to main a second, and how many may come at once: a flood stays in this window. */
const RATE = 100;
const BURST = 800;

const encoder = new TextEncoder();
const decoder = new TextDecoder('utf-8', { fatal: true });

export class Bus {
  private urls: readonly string[] = [];
  private topics = new Set<string>();
  private readonly clients = new Map<string, MqttClient>();
  private readonly connecting = new Set<string>();
  private timer: ReturnType<typeof setInterval> | undefined;
  private allowance = BURST;
  private allowedAt = Date.now();

  constructor(private readonly post: (message: NetMessage) => void) {}

  /** Listens to exactly `topics` from now on; none: closes the line. */
  set(urls: readonly string[], topics: readonly string[]): void {
    const wanted = new Set(topics);
    const added = [...wanted].filter((topic) => !this.topics.has(topic));
    const dropped = [...this.topics].filter((topic) => !wanted.has(topic));
    this.topics = wanted;
    this.urls = urls;
    if (wanted.size === 0) {
      this.close();
      return;
    }
    for (const client of this.clients.values()) {
      for (const topic of dropped) client.unsubscribe(topic);
      for (const topic of added) client.subscribe(topic).catch(() => client.close());
    }
    if (this.timer === undefined) this.timer = setInterval(() => this.connectAll(), RETRY_MS);
    this.connectAll();
  }

  publish(topic: string, text: string, retain: boolean): void {
    const payload = encoder.encode(text);
    for (const client of this.clients.values()) client.publish(topic, payload, retain);
  }

  private close(): void {
    clearInterval(this.timer);
    this.timer = undefined;
    const clients = [...this.clients.values()];
    this.clients.clear();
    for (const client of clients) client.close();
    if (clients.length > 0) this.report();
  }

  private connectAll(): void {
    for (const url of this.urls) {
      if (!this.clients.has(url) && !this.connecting.has(url)) void this.connect(url);
    }
  }

  private async connect(url: string): Promise<void> {
    this.connecting.add(url);
    try {
      const client = await MqttClient.connect(url, { clientId: `fogchess-${randomHex(8)}` });
      client.onMessage = (topic, payload) => this.receive(topic, payload);
      client.onClose = () => {
        if (this.clients.get(url) !== client) return;
        this.clients.delete(url);
        this.report();
      };
      const topics = [...this.topics];
      if (topics.length === 0) {
        client.close();
        return;
      }
      await Promise.all(topics.map((topic) => client.subscribe(topic)));
      if (this.topics.size === 0 || !client.isOpen) {
        client.close();
        return;
      }
      // Changed while the subscriptions were on their way.
      for (const topic of this.topics)
        if (!topics.includes(topic)) void client.subscribe(topic).catch(() => client.close());
      for (const topic of topics) if (!this.topics.has(topic)) client.unsubscribe(topic);
      this.clients.set(url, client);
      this.report();
    } catch (error) {
      console.warn(`no line to a broker: ${error instanceof Error ? error.message : String(error)}`);
    } finally {
      this.connecting.delete(url);
    }
  }

  private report(): void {
    this.post({ type: 'bus-state', brokers: this.clients.size });
  }

  private receive(topic: string, payload: Uint8Array): void {
    if (payload.length > MAX_TEXT) return;
    const now = Date.now();
    this.allowance = Math.min(BURST, this.allowance + ((now - this.allowedAt) * RATE) / 1000);
    this.allowedAt = now;
    if (this.allowance < 1) return;
    this.allowance -= 1;
    let text: string;
    try {
      text = decoder.decode(payload);
    } catch {
      return;
    }
    this.post({ type: 'bus-message', topic, text });
  }
}
