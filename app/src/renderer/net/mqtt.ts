// A minimal MQTT 3.1.1 client over WebSocket, enough for signalling: connect, subscribe and
// publish at QoS 0, keep-alive pings. Runs in the network window (and in Node for the tests).
// Packet layout: https://docs.oasis-open.org/mqtt/mqtt/v3.1.1/mqtt-v3.1.1.html

const CONNECT = 1;
const CONNACK = 2;
const PUBLISH = 3;
const SUBSCRIBE = 8;
const SUBACK = 9;
const UNSUBSCRIBE = 10;
const PINGREQ = 12;
const PINGRESP = 13;
const DISCONNECT = 14;

/** Brokers refuse bigger packets anyway; this bounds what a broken stream can make us buffer. */
const MAX_PACKET = 256 * 1024;

const encoder = new TextEncoder();
const decoder = new TextDecoder();

export interface Packet {
  type: number;
  flags: number;
  body: Uint8Array;
}

function concat(parts: readonly Uint8Array[]): Uint8Array {
  const total = parts.reduce((sum, part) => sum + part.length, 0);
  const out = new Uint8Array(total);
  let offset = 0;
  for (const part of parts) {
    out.set(part, offset);
    offset += part.length;
  }
  return out;
}

/** The "remaining length" of a fixed header: 7 bits per byte, high bit set while more follow. */
export function encodeLength(length: number): Uint8Array {
  const bytes: number[] = [];
  let rest = length;
  do {
    let byte = rest % 128;
    rest = Math.floor(rest / 128);
    if (rest > 0) byte |= 0x80;
    bytes.push(byte);
  } while (rest > 0);
  return Uint8Array.from(bytes);
}

function utf8(text: string): Uint8Array {
  const bytes = encoder.encode(text);
  return concat([Uint8Array.from([bytes.length >> 8, bytes.length & 0xff]), bytes]);
}

function packet(type: number, flags: number, body: Uint8Array): Uint8Array {
  return concat([Uint8Array.from([(type << 4) | flags]), encodeLength(body.length), body]);
}

export function encodeConnect(clientId: string, keepAliveSeconds: number): Uint8Array {
  const header = concat([utf8('MQTT'), Uint8Array.from([4, 0x02, keepAliveSeconds >> 8, keepAliveSeconds & 0xff])]);
  return packet(CONNECT, 0, concat([header, utf8(clientId)]));
}

export function encodeSubscribe(packetId: number, topic: string): Uint8Array {
  return packet(
    SUBSCRIBE,
    0x2,
    concat([Uint8Array.from([packetId >> 8, packetId & 0xff]), utf8(topic), Uint8Array.from([0])]),
  );
}

export function encodeUnsubscribe(packetId: number, topic: string): Uint8Array {
  return packet(UNSUBSCRIBE, 0x2, concat([Uint8Array.from([packetId >> 8, packetId & 0xff]), utf8(topic)]));
}

/** `retain`: the broker keeps it for whoever subscribes later (not every broker does). */
export function encodePublish(topic: string, payload: Uint8Array, retain = false): Uint8Array {
  return packet(PUBLISH, retain ? 0x1 : 0, concat([utf8(topic), payload]));
}

export function encodePing(): Uint8Array {
  return packet(PINGREQ, 0, new Uint8Array(0));
}

export function encodeDisconnect(): Uint8Array {
  return packet(DISCONNECT, 0, new Uint8Array(0));
}

/** Topic and payload of a PUBLISH body; QoS 1 and 2 carry a packet id after the topic. */
export function decodePublish(flags: number, body: Uint8Array): { topic: string; payload: Uint8Array } {
  if (body.length < 2) throw new Error('PUBLISH packet too short');
  const topicLength = (body[0] << 8) | body[1];
  let offset = 2 + topicLength;
  if (offset > body.length) throw new Error('PUBLISH topic runs past the packet');
  const topic = decoder.decode(body.subarray(2, offset));
  const qos = (flags >> 1) & 0x3;
  if (qos > 0) offset += 2;
  return { topic, payload: body.slice(offset) };
}

/** Cuts a byte stream into packets; a WebSocket frame may hold several or part of one. */
export class PacketReader {
  private buffer: Uint8Array = new Uint8Array(0);

  push(chunk: Uint8Array): Packet[] {
    this.buffer = concat([this.buffer, chunk]);
    const packets: Packet[] = [];
    for (;;) {
      if (this.buffer.length < 2) break;
      let length = 0;
      let multiplier = 1;
      let index = 1;
      let complete = false;
      while (index < this.buffer.length && index <= 4) {
        const byte = this.buffer[index];
        length += (byte & 0x7f) * multiplier;
        multiplier *= 128;
        index += 1;
        if ((byte & 0x80) === 0) {
          complete = true;
          break;
        }
      }
      if (!complete) {
        if (index > 4) throw new Error('malformed MQTT packet length');
        break;
      }
      if (length > MAX_PACKET) throw new Error(`MQTT packet too large (${length} bytes)`);
      if (this.buffer.length < index + length) break;
      const first = this.buffer[0];
      packets.push({ type: first >> 4, flags: first & 0x0f, body: this.buffer.slice(index, index + length) });
      this.buffer = this.buffer.slice(index + length);
    }
    return packets;
  }
}

export interface MqttOptions {
  clientId: string;
  keepAliveSeconds?: number;
  /** How long to wait for the broker to accept the connection. */
  timeoutMs?: number;
}

/** One connection to one broker. */
export class MqttClient {
  /** Called for every message on a subscribed topic. */
  onMessage: (topic: string, payload: Uint8Array) => void = () => {};
  /** Called once when the connection is gone, whoever closed it. */
  onClose: () => void = () => {};

  private readonly reader = new PacketReader();
  private readonly waitingSubacks = new Map<number, () => void>();
  private nextPacketId = 1;
  private pingTimer: ReturnType<typeof setInterval> | undefined;
  private closed = false;

  private constructor(
    private readonly socket: WebSocket,
    readonly url: string,
  ) {}

  static connect(url: string, options: MqttOptions): Promise<MqttClient> {
    const keepAlive = options.keepAliveSeconds ?? 30;
    return new Promise((resolve, reject) => {
      let socket: WebSocket;
      try {
        socket = new WebSocket(url, 'mqtt');
      } catch (error) {
        reject(error instanceof Error ? error : new Error(String(error)));
        return;
      }
      socket.binaryType = 'arraybuffer';
      const client = new MqttClient(socket, url);
      let settled = false;
      const fail = (message: string): void => {
        if (settled) return;
        settled = true;
        clearTimeout(timer);
        client.close();
        reject(new Error(`${url}: ${message}`));
      };
      const timer = setTimeout(() => fail('no answer'), options.timeoutMs ?? 8000);
      socket.onopen = () => socket.send(encodeConnect(options.clientId, keepAlive));
      socket.onerror = () => fail('connection failed');
      socket.onclose = () => {
        fail('connection closed');
        client.shutDown();
      };
      socket.onmessage = (message) => {
        let packets: Packet[];
        try {
          packets = client.reader.push(new Uint8Array(message.data as ArrayBuffer));
        } catch (error) {
          fail(error instanceof Error ? error.message : String(error));
          client.close();
          return;
        }
        for (const entry of packets) {
          if (!settled && entry.type === CONNACK) {
            settled = true;
            clearTimeout(timer);
            if (entry.body[1] !== 0) {
              client.close();
              reject(new Error(`${url}: the broker refused the connection (code ${entry.body[1]})`));
              return;
            }
            client.pingTimer = setInterval(() => client.send(encodePing()), (keepAlive * 1000) / 2);
            resolve(client);
            continue;
          }
          client.handle(entry);
        }
      };
    });
  }

  subscribe(topic: string, timeoutMs = 8000): Promise<void> {
    const id = this.packetId();
    return new Promise((resolve, reject) => {
      const timer = setTimeout(() => {
        this.waitingSubacks.delete(id);
        reject(new Error(`${this.url}: the subscription was not confirmed`));
      }, timeoutMs);
      this.waitingSubacks.set(id, () => {
        clearTimeout(timer);
        resolve();
      });
      this.send(encodeSubscribe(id, topic));
    });
  }

  unsubscribe(topic: string): void {
    this.send(encodeUnsubscribe(this.packetId(), topic));
  }

  publish(topic: string, payload: Uint8Array, retain = false): void {
    this.send(encodePublish(topic, payload, retain));
  }

  close(): void {
    if (!this.closed && this.socket.readyState === WebSocket.OPEN) this.socket.send(encodeDisconnect());
    this.socket.close();
    this.shutDown();
  }

  get isOpen(): boolean {
    return !this.closed;
  }

  private packetId(): number {
    const id = this.nextPacketId;
    this.nextPacketId = (id % 0xffff) + 1;
    return id;
  }

  private send(bytes: Uint8Array): void {
    if (this.socket.readyState === WebSocket.OPEN) this.socket.send(bytes);
  }

  private handle(entry: Packet): void {
    switch (entry.type) {
      case PUBLISH: {
        const { topic, payload } = decodePublish(entry.flags, entry.body);
        this.onMessage(topic, payload);
        break;
      }
      case SUBACK: {
        const id = (entry.body[0] << 8) | entry.body[1];
        this.waitingSubacks.get(id)?.();
        this.waitingSubacks.delete(id);
        break;
      }
      case PINGRESP:
        break;
      default:
        break;
    }
  }

  private shutDown(): void {
    if (this.closed) return;
    this.closed = true;
    clearInterval(this.pingTimer);
    this.onClose();
  }
}
