import { afterEach, describe, expect, it } from 'vitest';
import { type TestBroker, startBroker } from '../../../e2e/broker.mjs';
import { type Signal, SignalLink, roomKeys, seal, unseal } from './signal';

const brokers: TestBroker[] = [];
const links: SignalLink[] = [];

afterEach(async () => {
  for (const link of links.splice(0)) link.close();
  for (const broker of brokers.splice(0)) await broker.close();
});

describe('room keys', () => {
  it('derives the same topic from the same code, another from another code', async () => {
    const first = await roomKeys('K7P2QX');
    const again = await roomKeys('K7P2QX');
    const other = await roomKeys('K7P2QY');
    expect(first.base).toBe(again.base);
    expect(first.base).not.toBe(other.base);
    // The broker sees a hash, never the code.
    expect(first.base).toMatch(/^fogchess\/v1\/[0-9a-f]{32}$/);
    expect(first.base).not.toContain('K7P2QX');
  });

  it('opens what was sealed with the same code only', async () => {
    const { key } = await roomKeys('K7P2QX');
    const { key: wrong } = await roomKeys('ABCDEF');
    const sealed = await seal(key, { t: 'offer', sdp: 'v=0' });
    expect(await unseal(key, sealed)).toEqual({ t: 'offer', sdp: 'v=0' });
    expect(await unseal(wrong, sealed)).toBeNull();
    const tampered = sealed.slice();
    tampered[tampered.length - 1] ^= 1;
    expect(await unseal(key, tampered)).toBeNull();
    expect(await unseal(key, new Uint8Array(4))).toBeNull();
  });
});

describe('SignalLink', () => {
  const offer = (n: string): Signal => ({ t: 'offer', g: 'guest1', n, sdp: 'v=0 offer' });

  it('carries a sealed offer to the room, once even over two brokers', async () => {
    const a = await startBroker();
    const b = await startBroker();
    brokers.push(a, b);
    const keys = await roomKeys('K7P2QX');
    const host = await SignalLink.open([a.url, b.url], keys, 'h', false);
    const guest = await SignalLink.open([a.url, b.url], keys, 'g/guest1', false);
    links.push(host, guest);
    const received: Signal[] = [];
    const first = new Promise<void>((resolve) => {
      host.onSignal = (signal) => {
        received.push(signal);
        resolve();
      };
    });
    await guest.send('h', offer('n1'));
    await first;
    // Give the second copy time to arrive, and be dropped.
    await new Promise((resolve) => setTimeout(resolve, 200));
    expect(received).toEqual([offer('n1')]);
    expect(a.published + b.published).toBe(2);
  });

  it('ignores messages of another room on the same broker', async () => {
    const broker = await startBroker();
    brokers.push(broker);
    const keys = await roomKeys('K7P2QX');
    const host = await SignalLink.open([broker.url], keys, 'h', false);
    links.push(host);
    // Someone who knows the topic but not the code.
    const intruderKeys = { ...(await roomKeys('ZZZZZZ')), base: keys.base };
    const intruder = await SignalLink.open([broker.url], intruderKeys, 'g/x', false);
    links.push(intruder);
    let heard = false;
    host.onSignal = () => {
      heard = true;
    };
    await intruder.send('h', offer('n2'));
    await new Promise((resolve) => setTimeout(resolve, 300));
    expect(heard).toBe(false);
  });

  it('carries the relay key with the offer and keeps the relay topics apart', async () => {
    const broker = await startBroker();
    brokers.push(broker);
    const keys = await roomKeys('K7P2QX');
    const host = await SignalLink.open([broker.url], keys, 'h', false);
    const guest = await SignalLink.open([broker.url], keys, 'g/guest1', false);
    links.push(host, guest);
    const signals: Signal[] = [];
    const raw: number[][] = [];
    host.onSignal = (signal) => signals.push(signal);
    await host.listen('r/guest1/h', (payload) => raw.push([...payload]));
    const keyed: Signal = { ...offer('n3'), k: '04ab' };
    await guest.send('h', keyed);
    guest.publish('r/guest1/h', Uint8Array.from([1, 2, 3]));
    // A relay message is not a signal, even sealed with the room key; nor is an offer with a bad key.
    guest.publish('h', Uint8Array.from([1, 2, 3]));
    await guest.send('h', { ...offer('n4'), k: 7 } as unknown as Signal);
    await new Promise((resolve) => setTimeout(resolve, 300));
    expect(signals).toEqual([keyed]);
    expect(raw).toEqual([[1, 2, 3]]);
  });

  it('works when one broker is down and fails when all are', async () => {
    const up = await startBroker();
    const down = await startBroker();
    brokers.push(up);
    const downUrl = down.url;
    await down.close();
    const keys = await roomKeys('K7P2QX');
    const link = await SignalLink.open([downUrl, up.url], keys, 'h', false);
    links.push(link);
    await expect(SignalLink.open([downUrl], keys, 'h', false)).rejects.toThrow('no signalling server answered');
  });
});
