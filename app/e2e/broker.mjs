// A tiny MQTT 3.1.1 broker over WebSocket for the tests: QoS 0, `+` for one level of a topic, retained
// messages when asked for (one of the two public brokers keeps none), no sessions. It stands in for
// the public brokers so that tests never leave the machine.
import { WebSocketServer } from 'ws';

const CONNECT = 1;
const PUBLISH = 3;
const SUBSCRIBE = 8;
const UNSUBSCRIBE = 10;
const PINGREQ = 12;
const DISCONNECT = 14;

function encodeLength(length) {
  const bytes = [];
  let rest = length;
  do {
    let byte = rest % 128;
    rest = Math.floor(rest / 128);
    if (rest > 0) byte |= 0x80;
    bytes.push(byte);
  } while (rest > 0);
  return bytes;
}

function packet(first, body) {
  return Buffer.concat([Buffer.from([first, ...encodeLength(body.length)]), body]);
}

function readString(body, offset) {
  const length = body.readUInt16BE(offset);
  return { text: body.subarray(offset + 2, offset + 2 + length).toString('utf8'), next: offset + 2 + length };
}

/** Whether `topic` is one of those `filter` names. */
function covers(filter, topic) {
  const wanted = filter.split('/');
  const levels = topic.split('/');
  return wanted.length === levels.length && wanted.every((level, index) => level === '+' || level === levels[index]);
}

function publication(topic, payload, retained) {
  const name = Buffer.from(topic, 'utf8');
  return packet(
    retained ? 0x31 : 0x30,
    Buffer.concat([Buffer.from([name.length >> 8, name.length & 0xff]), name, payload]),
  );
}

/**
 * Starts a broker on 127.0.0.1 (a free port unless one is given). `keeps`: it hands the last
 * retained message of a topic to those who subscribe later.
 * Resolves to { url, port, published: number, close(): Promise<void> }.
 */
export function startBroker(port = 0, { keeps = false } = {}) {
  return new Promise((resolve, reject) => {
    const server = new WebSocketServer({
      host: '127.0.0.1',
      port,
      handleProtocols: (protocols) => (protocols.has('mqtt') ? 'mqtt' : false),
    });
    /** topic filter -> set of sockets */
    const subscribers = new Map();
    /** topic -> payload */
    const retained = new Map();
    const stats = { published: 0 };
    server.on('error', reject);
    server.on('connection', (socket) => {
      let buffer = Buffer.alloc(0);
      const topics = new Set();
      socket.on('message', (data) => {
        buffer = Buffer.concat([buffer, Buffer.from(data)]);
        for (;;) {
          if (buffer.length < 2) return;
          let length = 0;
          let multiplier = 1;
          let index = 1;
          let byte;
          do {
            if (index >= buffer.length) return;
            byte = buffer[index];
            length += (byte & 0x7f) * multiplier;
            multiplier *= 128;
            index += 1;
          } while (byte & 0x80);
          if (buffer.length < index + length) return;
          const first = buffer[0];
          const body = buffer.subarray(index, index + length);
          buffer = buffer.subarray(index + length);
          handle(first >> 4, first & 0x0f, body);
        }
      });
      socket.on('close', () => {
        for (const topic of topics) subscribers.get(topic)?.delete(socket);
      });
      function handle(type, flags, body) {
        switch (type) {
          case CONNECT:
            socket.send(packet(0x20, Buffer.from([0, 0])));
            break;
          case SUBSCRIBE: {
            const id = body.readUInt16BE(0);
            let offset = 2;
            const granted = [];
            const added = [];
            while (offset < body.length) {
              const { text, next } = readString(body, offset);
              offset = next + 1;
              topics.add(text);
              added.push(text);
              if (!subscribers.has(text)) subscribers.set(text, new Set());
              subscribers.get(text).add(socket);
              granted.push(0);
            }
            socket.send(packet(0x90, Buffer.from([id >> 8, id & 0xff, ...granted])));
            for (const [topic, payload] of retained)
              if (added.some((filter) => covers(filter, topic))) socket.send(publication(topic, payload, true));
            break;
          }
          case UNSUBSCRIBE: {
            const id = body.readUInt16BE(0);
            for (let offset = 2; offset < body.length;) {
              const { text, next } = readString(body, offset);
              offset = next;
              topics.delete(text);
              subscribers.get(text)?.delete(socket);
            }
            socket.send(packet(0xb0, Buffer.from([id >> 8, id & 0xff])));
            break;
          }
          case PUBLISH: {
            const { text } = readString(body, 0);
            stats.published += 1;
            // Forwarded at QoS 0 whatever was asked.
            const qos = (flags >> 1) & 3;
            const topicEnd = 2 + Buffer.byteLength(text);
            const payload = body.subarray(topicEnd + (qos > 0 ? 2 : 0));
            if (keeps && flags & 1) {
              if (payload.length === 0) retained.delete(text);
              else retained.set(text, Buffer.from(payload));
            }
            const out = publication(text, payload, false);
            const readers = new Set(
              [...subscribers].flatMap(([filter, sockets]) => (covers(filter, text) ? [...sockets] : [])),
            );
            for (const reader of readers) reader.send(out);
            break;
          }
          case PINGREQ:
            socket.send(Buffer.from([0xd0, 0]));
            break;
          case DISCONNECT:
            socket.close();
            break;
          default:
            break;
        }
      }
    });
    server.on('listening', () => {
      const address = server.address();
      resolve({
        url: `ws://127.0.0.1:${address.port}`,
        port: address.port,
        get published() {
          return stats.published;
        },
        close: () =>
          new Promise((done) => {
            for (const client of server.clients) client.terminate();
            server.close(() => done());
          }),
      });
    });
  });
}
