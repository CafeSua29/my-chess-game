// A small TURN server (RFC 5766) for the tests: clients come over TCP, the addresses it lends are
// UDP ports of this machine. Long-term credentials, permissions and channels, nothing else. It
// stands in for a player's own TURN server, so that the tests never leave the machine.
import crypto from 'node:crypto';
import dgram from 'node:dgram';
import net from 'node:net';
import os from 'node:os';

const COOKIE = 0x2112a442;
const REALM = 'fog-chess.test';
const LIFETIME_S = 600;

const METHOD = {
  binding: 0x001,
  allocate: 0x003,
  refresh: 0x004,
  send: 0x006,
  data: 0x007,
  permission: 0x008,
  channel: 0x009,
};
const ATTR = {
  username: 0x0006,
  integrity: 0x0008,
  error: 0x0009,
  channel: 0x000c,
  lifetime: 0x000d,
  peer: 0x0012,
  data: 0x0013,
  realm: 0x0014,
  nonce: 0x0015,
  relayed: 0x0016,
  mapped: 0x0020,
};
const SUCCESS = 0x0100;
const FAILURE = 0x0110;
const INDICATION = 0x0010;

const pad = (length) => (length + 3) & ~3;

function attribute(type, value) {
  const out = Buffer.alloc(4 + pad(value.length));
  out.writeUInt16BE(type, 0);
  out.writeUInt16BE(value.length, 2);
  value.copy(out, 4);
  return out;
}

/** An address the way STUN writes it: mixed with the magic cookie. IPv4 only. */
function xorAddress(address, port) {
  const out = Buffer.alloc(8);
  out.writeUInt8(1, 1);
  out.writeUInt16BE(port ^ (COOKIE >>> 16), 2);
  const ip = address.split('.').reduce((sum, part) => sum * 256 + Number(part), 0);
  out.writeUInt32BE((ip ^ COOKIE) >>> 0, 4);
  return out;
}

function readAddress(value) {
  if (value.length !== 8 || value[1] !== 1) return null;
  const ip = (value.readUInt32BE(4) ^ COOKIE) >>> 0;
  return {
    port: value.readUInt16BE(2) ^ (COOKIE >>> 16),
    address: [24, 16, 8, 0].map((shift) => (ip >>> shift) & 255).join('.'),
  };
}

function message(type, id, attributes, key) {
  const body = Buffer.concat(attributes);
  const head = Buffer.alloc(20);
  head.writeUInt16BE(type, 0);
  head.writeUInt32BE(COOKIE, 4);
  id.copy(head, 8);
  // The length counts the integrity attribute (24 bytes) before its value is known.
  head.writeUInt16BE(body.length + (key ? 24 : 0), 2);
  const text = Buffer.concat([head, body]);
  return key
    ? Buffer.concat([text, attribute(ATTR.integrity, crypto.createHmac('sha1', key).update(text).digest())])
    : text;
}

function parse(text) {
  const attributes = new Map();
  let integrityAt = -1;
  for (let at = 20; at + 4 <= text.length;) {
    const type = text.readUInt16BE(at);
    const length = text.readUInt16BE(at + 2);
    if (type === ATTR.integrity) integrityAt = at;
    // What follows the integrity is not covered by it.
    if (integrityAt < 0 || type === ATTR.integrity)
      attributes.set(type, [...(attributes.get(type) ?? []), text.subarray(at + 4, at + 4 + length)]);
    at += 4 + pad(length);
  }
  const type = text.readUInt16BE(0);
  return { method: type & 0x000f, kind: type & 0x0110, id: text.subarray(8, 20), attributes, integrityAt };
}

/** The address of this machine on its network, where another program on it can send UDP. */
function ownAddress() {
  const found = Object.values(os.networkInterfaces())
    .flat()
    .find((entry) => entry && entry.family === 'IPv4' && !entry.internal);
  return found?.address ?? '127.0.0.1';
}

/**
 * Starts a TURN server for one account. Resolves to
 * { url, username, credential, refused, allocations, relayed, close() }: how many requests had the
 * wrong account, how many addresses it lent, and how many packets went through it.
 */
export function startTurn({ username = 'fog', credential = 'chess' } = {}) {
  const key = crypto.createHash('md5').update(`${username}:${REALM}:${credential}`).digest();
  const nonce = crypto.randomBytes(8).toString('hex');
  const host = ownAddress();
  const stats = { refused: 0, allocations: 0, relayed: 0 };
  const sockets = new Set();
  const relays = new Set();

  const serve = (client) => {
    sockets.add(client);
    let relay = null;
    /** Addresses allowed to send to this client, and its channels by number. */
    const allowed = new Set();
    const channels = new Map();
    let buffer = Buffer.alloc(0);
    const reply = (bytes) => client.writable && client.write(bytes);
    const fromPeer = (data, peer) => {
      if (!allowed.has(peer.address)) return;
      stats.relayed += 1;
      const channel = [...channels].find(([, to]) => to.address === peer.address && to.port === peer.port)?.[0];
      if (channel === undefined) {
        const parts = [attribute(ATTR.peer, xorAddress(peer.address, peer.port)), attribute(ATTR.data, data)];
        reply(message(METHOD.data | INDICATION, crypto.randomBytes(12), parts));
        return;
      }
      const out = Buffer.alloc(4 + pad(data.length));
      out.writeUInt16BE(channel, 0);
      out.writeUInt16BE(data.length, 2);
      data.copy(out, 4);
      reply(out);
    };
    const toPeer = (data, peer) => {
      if (!relay || !peer || !allowed.has(peer.address)) return;
      stats.relayed += 1;
      relay.send(data, peer.port, peer.address, () => {});
    };
    const fail = (request, code, reason, extra = []) => {
      const value = Buffer.concat([Buffer.from([0, 0, Math.floor(code / 100), code % 100]), Buffer.from(reason)]);
      reply(message(request.method | FAILURE, request.id, [attribute(ATTR.error, value), ...extra]));
    };
    const challenge = (request) =>
      fail(request, 401, 'Unauthorized', [
        attribute(ATTR.realm, Buffer.from(REALM)),
        attribute(ATTR.nonce, Buffer.from(nonce)),
      ]);
    const known = (request, text) => {
      const given = request.attributes.get(ATTR.integrity)?.[0];
      if (!given || request.attributes.get(ATTR.username)?.[0]?.toString() !== username) return false;
      const covered = Buffer.from(text.subarray(0, request.integrityAt));
      covered.writeUInt16BE(request.integrityAt - 20 + 24, 2);
      return crypto.createHmac('sha1', key).update(covered).digest().equals(given);
    };

    const onStun = (text) => {
      const request = parse(text);
      if (request.kind === INDICATION) {
        const peer = request.attributes.get(ATTR.peer)?.[0];
        const data = request.attributes.get(ATTR.data)?.[0];
        if (request.method === METHOD.send && peer && data) toPeer(data, readAddress(peer));
        return;
      }
      if (request.kind !== 0) return;
      const done = (attributes) => reply(message(request.method | SUCCESS, request.id, attributes, key));
      const seen = attribute(
        ATTR.mapped,
        xorAddress((client.remoteAddress ?? '127.0.0.1').replace('::ffff:', ''), client.remotePort ?? 1),
      );
      if (request.method === METHOD.binding) {
        reply(message(METHOD.binding | SUCCESS, request.id, [seen]));
        return;
      }
      if (!request.attributes.has(ATTR.integrity)) {
        challenge(request);
        return;
      }
      if (!known(request, text)) {
        stats.refused += 1;
        challenge(request);
        return;
      }
      const lifetime = (seconds) => {
        const value = Buffer.alloc(4);
        value.writeUInt32BE(seconds, 0);
        return attribute(ATTR.lifetime, value);
      };
      const peers = (request.attributes.get(ATTR.peer) ?? []).map(readAddress);
      switch (request.method) {
        case METHOD.allocate: {
          if (relay) {
            fail(request, 437, 'Allocation Mismatch');
            return;
          }
          const socket = dgram.createSocket('udp4');
          relay = socket;
          relays.add(socket);
          socket.on('error', () => {});
          socket.on('message', fromPeer);
          socket.bind(0, host, () => {
            stats.allocations += 1;
            done([attribute(ATTR.relayed, xorAddress(host, socket.address().port)), lifetime(LIFETIME_S), seen]);
          });
          return;
        }
        case METHOD.refresh: {
          const wanted = request.attributes.get(ATTR.lifetime)?.[0]?.readUInt32BE(0) ?? LIFETIME_S;
          done([lifetime(Math.min(wanted, LIFETIME_S))]);
          return;
        }
        case METHOD.permission:
          for (const peer of peers) if (peer) allowed.add(peer.address);
          done([]);
          return;
        case METHOD.channel: {
          const number = request.attributes.get(ATTR.channel)?.[0]?.readUInt16BE(0);
          if (number === undefined || !peers[0]) {
            fail(request, 400, 'Bad Request');
            return;
          }
          allowed.add(peers[0].address);
          channels.set(number, peers[0]);
          done([]);
          return;
        }
        default:
          fail(request, 400, 'Bad Request');
      }
    };

    client.on('data', (chunk) => {
      buffer = Buffer.concat([buffer, chunk]);
      while (buffer.length >= 4) {
        const first = buffer.readUInt16BE(0);
        const length = buffer.readUInt16BE(2);
        const framed = first >= 0x4000 && first < 0x8000;
        const size = framed ? 4 + pad(length) : 20 + length;
        if (buffer.length < size) return;
        const text = buffer.subarray(0, size);
        buffer = buffer.subarray(size);
        if (framed) toPeer(text.subarray(4, 4 + length), channels.get(first));
        else onStun(text);
      }
    });
    const gone = () => {
      sockets.delete(client);
      if (relay && relays.delete(relay)) relay.close();
    };
    client.on('error', gone);
    client.on('close', gone);
  };

  return new Promise((resolve, reject) => {
    const server = net.createServer(serve);
    server.on('error', reject);
    server.listen(0, '127.0.0.1', () => {
      resolve({
        url: `turn:127.0.0.1:${server.address().port}?transport=tcp`,
        username,
        credential,
        get refused() {
          return stats.refused;
        },
        get allocations() {
          return stats.allocations;
        },
        get relayed() {
          return stats.relayed;
        },
        close: () =>
          new Promise((closed) => {
            for (const socket of sockets) socket.destroy();
            for (const relay of relays) relay.close();
            relays.clear();
            server.close(() => closed());
          }),
      });
    });
  });
}
