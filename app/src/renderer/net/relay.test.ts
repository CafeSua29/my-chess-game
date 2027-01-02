import { afterEach, describe, expect, it } from 'vitest';
import { type TestBroker, startBroker } from '../../../e2e/broker.mjs';
import { RelayChannel, type RelayKeys, type RelayTiming, relayKeyPair, relayKeys } from './relay';
import { SignalLink, roomKeys, seal, unseal } from './signal';

/** The relay's timers, sped up a hundredfold. */
const FAST: RelayTiming = { tickMs: 10, knockMs: 20, resendMs: 40, pingMs: 50, silenceMs: 300, ackDelayMs: 5 };

const channels: RelayChannel[] = [];
const links: SignalLink[] = [];
const brokers: TestBroker[] = [];

afterEach(async () => {
  for (const channel of channels.splice(0)) {
    channel.onClose = () => {};
    await channel.close();
  }
  for (const link of links.splice(0)) link.close();
  for (const broker of brokers.splice(0)) await broker.close();
});

async function keyPairs(guest = 'guest1'): Promise<{ host: RelayKeys; guest: RelayKeys }> {
  const room = await relayKeyPair();
  const joiner = await relayKeyPair();
  return {
    host: await relayKeys(room.pair, joiner.publicKey, guest, 'host'),
    guest: await relayKeys(joiner.pair, room.publicKey, guest, 'guest'),
  };
}

/** A repeatable stream of numbers in [0, 1). */
function numbers(seed: number): () => number {
  let state = seed;
  return () => {
    state = (state + 0x6d2b79f5) | 0;
    let t = Math.imul(state ^ (state >>> 15), 1 | state);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/**
 * Two relay channels joined like two brokers would: every message goes `copies` times, each copy
 * may be lost and comes after a random delay, so copies overtake each other.
 */
function connect(keys: { host: RelayKeys; guest: RelayKeys }, wire: { copies: number; drop: number; seed: number }) {
  const random = numbers(wire.seed);
  const state = { cut: false };
  const ends: { host?: RelayChannel; guest?: RelayChannel } = {};
  const carry = (to: () => RelayChannel | undefined) => (payload: Uint8Array) => {
    for (let copy = 0; copy < wire.copies; copy += 1) {
      if (state.cut || random() < wire.drop) continue;
      setTimeout(() => void to()?.receive(payload), Math.floor(random() * 15));
    }
  };
  ends.host = new RelayChannel(
    keys.host,
    carry(() => ends.guest),
    FAST,
  );
  ends.guest = new RelayChannel(
    keys.guest,
    carry(() => ends.host),
    FAST,
  );
  channels.push(ends.host, ends.guest);
  return { host: ends.host, guest: ends.guest, state };
}

async function until(condition: () => boolean, timeoutMs = 5000): Promise<void> {
  const start = Date.now();
  while (!condition()) {
    if (Date.now() - start > timeoutMs) throw new Error('timed out waiting');
    await new Promise((resolve) => setTimeout(resolve, 5));
  }
}

describe('relay keys', () => {
  it('gives both sides the same keys, one per direction', async () => {
    const keys = await keyPairs();
    const up = await seal(keys.guest.send, { a: 0 });
    expect(await unseal(keys.host.receive, up)).toEqual({ a: 0 });
    // Bounced back to the guest, or read with the other direction's key: nothing.
    expect(await unseal(keys.guest.receive, up)).toBeNull();
    const down = await seal(keys.host.send, { a: 1 });
    expect(await unseal(keys.guest.receive, down)).toEqual({ a: 1 });
    expect(await unseal(keys.host.receive, down)).toBeNull();
  });

  it('cannot be found by someone who saw both public keys', async () => {
    const room = await relayKeyPair();
    const joiner = await relayKeyPair();
    const onlooker = await relayKeyPair();
    const guest = await relayKeys(joiner.pair, room.publicKey, 'guest1', 'guest');
    // Someone who knows the room code reads the offer and the answer, but has neither private key.
    const guess = await relayKeys(onlooker.pair, room.publicKey, 'guest1', 'host');
    expect(await unseal(guess.receive, await seal(guest.send, { a: 0 }))).toBeNull();
    // Each guest has its own keys: another guest's relay does not open.
    const other = await relayKeys(joiner.pair, room.publicKey, 'guest2', 'host');
    expect(await unseal(other.receive, await seal(guest.send, { a: 0 }))).toBeNull();
  });

  it('refuses a public key that is not one', async () => {
    const own = await relayKeyPair();
    await expect(relayKeys(own.pair, 'zz', 'g', 'host')).rejects.toThrow('not hex');
    await expect(relayKeys(own.pair, 'ab'.repeat(10), 'g', 'host')).rejects.toThrow('wrong size');
    expect(own.publicKey).toMatch(/^04[0-9a-f]{128}$/);
  });
});

describe('RelayChannel', () => {
  it('opens when the guest knocks, then carries lines both ways in order, each once', async () => {
    const { host, guest } = connect(await keyPairs(), { copies: 2, drop: 0.3, seed: 7 });
    const opened: string[] = [];
    host.onOpen = () => opened.push('host');
    guest.onOpen = () => opened.push('guest');
    guest.start();
    await Promise.all([host.opened, guest.opened]);
    expect(opened.sort()).toEqual(['guest', 'host']);

    const fromGuest: string[] = [];
    const fromHost: string[] = [];
    host.onLine = (line) => fromGuest.push(line);
    guest.onLine = (line) => fromHost.push(line);
    // A line longer than a frame is cut and put back together.
    const long = `{"cells":"${'x'.repeat(40_000)}"}`;
    const up = Array.from({ length: 20 }, (_, index) => (index === 7 ? long : `{"id":${index + 1}}`));
    const down = Array.from({ length: 20 }, (_, index) => `{"event":${index}}`);
    for (let index = 0; index < 20; index += 1) {
      guest.send(up[index]);
      host.send(down[index]);
    }
    await until(() => fromGuest.length >= 20 && fromHost.length >= 20);
    // Copies still on the way must not come out as lines again.
    await new Promise((resolve) => setTimeout(resolve, 100));
    expect(fromGuest).toEqual(up);
    expect(fromHost).toEqual(down);
  });

  it('closes the other side at once when one side leaves', async () => {
    const { host, guest } = connect(await keyPairs(), { copies: 2, drop: 0, seed: 1 });
    guest.start();
    await host.opened;
    let hostClosed = false;
    host.onClose = () => {
      hostClosed = true;
    };
    const start = Date.now();
    await guest.close();
    await until(() => hostClosed);
    // Well before the silence limit.
    expect(Date.now() - start).toBeLessThan(FAST.silenceMs);
    // A closed relay sends nothing more.
    host.send('{"id":1}');
  });

  it('gives up when the other side goes silent, and when nobody answers the knock', async () => {
    const { host, guest, state } = connect(await keyPairs(), { copies: 1, drop: 0, seed: 1 });
    guest.start();
    await host.opened;
    let guestClosed = false;
    guest.onClose = () => {
      guestClosed = true;
    };
    state.cut = true;
    await until(() => guestClosed, 2000);

    const lonely = new RelayChannel((await keyPairs()).guest, () => {}, FAST);
    channels.push(lonely);
    lonely.start();
    await expect(lonely.opened).rejects.toThrow('the relay closed');
  });

  it('does not take its own standstill for silence of the other side', async () => {
    const { host, guest } = connect(await keyPairs(), { copies: 1, drop: 0, seed: 1 });
    let closed = false;
    host.onClose = guest.onClose = () => {
      closed = true;
    };
    guest.start();
    await Promise.all([host.opened, guest.opened]);
    // The whole app stands still for longer than the silence limit, as when the computer sleeps.
    const wake = Date.now() + 2 * FAST.silenceMs;
    while (Date.now() < wake);
    const lines: string[] = [];
    host.onLine = (line) => lines.push(line);
    guest.send('{"id":1}');
    await until(() => lines.length === 1);
    expect(closed).toBe(false);
  });

  it('stays shut to messages sealed with other keys', async () => {
    const keys = await keyPairs();
    const stranger = await keyPairs();
    const host = new RelayChannel(keys.host, () => {}, FAST);
    channels.push(host);
    let opened = false;
    host.onOpen = () => {
      opened = true;
    };
    await host.receive(await seal(stranger.guest.send, { a: 0, s: 1, f: 'M{"id":1}' }));
    // Sealed with the right key but not a relay message.
    await host.receive(await seal(keys.guest.send, { t: 'offer' }));
    await host.receive(new Uint8Array(40));
    expect(opened).toBe(false);
  });
});

describe('relay through brokers', () => {
  it('carries the game over two brokers, and goes on when one of them goes away', async () => {
    const a = await startBroker();
    const b = await startBroker();
    brokers.push(a, b);
    const room = await roomKeys('K7P2QX');
    const hostLink = await SignalLink.open([a.url, b.url], room, 'h', true);
    const guestLink = await SignalLink.open([a.url, b.url], room, 'g/guest1', false);
    links.push(hostLink, guestLink);
    guestLink.stayConnected();
    const keys = await keyPairs();
    const host = new RelayChannel(keys.host, (payload) => hostLink.publish('r/guest1/g', payload), FAST);
    const guest = new RelayChannel(keys.guest, (payload) => guestLink.publish('r/guest1/h', payload), FAST);
    channels.push(host, guest);
    await hostLink.listen('r/guest1/h', (payload) => void host.receive(payload));
    await guestLink.listen('r/guest1/g', (payload) => void guest.receive(payload));
    const requests: string[] = [];
    const events: string[] = [];
    host.onLine = (line) => requests.push(line);
    guest.onLine = (line) => events.push(line);
    guest.start();
    await Promise.all([host.opened, guest.opened]);

    guest.send('{"id":1,"req":{"type":"Hello"}}');
    host.send('{"event":1}');
    await until(() => requests.length === 1 && events.length === 1);
    expect(a.published).toBeGreaterThan(0);
    expect(b.published).toBeGreaterThan(0);

    await a.close();
    brokers.splice(brokers.indexOf(a), 1);
    host.send('{"event":2}');
    guest.send('{"id":2,"req":{"type":"GetView"}}');
    host.send('{"event":3}');
    await until(() => requests.length === 2 && events.length === 3);
    expect(requests).toEqual(['{"id":1,"req":{"type":"Hello"}}', '{"id":2,"req":{"type":"GetView"}}']);
    expect(events).toEqual(['{"event":1}', '{"event":2}', '{"event":3}']);
  });
});
