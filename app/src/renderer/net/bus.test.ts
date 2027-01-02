// The line to the brokers over real sockets, against the tests' own broker.
import { afterEach, describe, expect, it } from 'vitest';
import { type TestBroker, startBroker } from '../../../e2e/broker.mjs';
import type { NetMessage } from '../../shared/online';
import { Bus } from './bus';

const open: { bus: Bus[]; brokers: TestBroker[] } = { bus: [], brokers: [] };

afterEach(async () => {
  for (const bus of open.bus.splice(0)) bus.set([], []);
  for (const broker of open.brokers.splice(0)) await broker.close();
});

async function broker(options?: { keeps?: boolean }): Promise<TestBroker> {
  const started = await startBroker(0, options);
  open.brokers.push(started);
  return started;
}

function line() {
  const messages: NetMessage[] = [];
  const bus = new Bus((message) => messages.push(message));
  open.bus.push(bus);
  const texts = (): string[] =>
    messages.flatMap((message) => (message.type === 'bus-message' ? [`${message.topic} ${message.text}`] : []));
  const brokers = (): number =>
    messages.reduce((last, message) => (message.type === 'bus-state' ? message.brokers : last), 0);
  return { bus, texts, brokers };
}

async function until(what: () => boolean): Promise<void> {
  for (let tries = 0; !what(); tries += 1) {
    if (tries > 200) throw new Error('it did not happen');
    await new Promise((resolve) => setTimeout(resolve, 20));
  }
}

const quiet = (): Promise<void> => new Promise((resolve) => setTimeout(resolve, 150));

describe('the line to the brokers', () => {
  it('hears the topics it was told to, over every broker', async () => {
    const [first, second] = [await broker(), await broker()];
    const [ann, bob] = [line(), line()];
    ann.bus.set([first.url, second.url], ['a/seek', 'a/card/+']);
    bob.bus.set([first.url, second.url], ['a/seek']);
    await until(() => ann.brokers() === 2 && bob.brokers() === 2);
    bob.bus.publish('a/card/1', 'thẻ', false);
    bob.bus.publish('a/card/1/2', 'too deep', false);
    bob.bus.publish('a/other', 'not asked for', false);
    await until(() => ann.texts().length === 2);
    await quiet();
    expect(ann.texts()).toEqual(['a/card/1 thẻ', 'a/card/1 thẻ']);
    expect(bob.texts()).toEqual([]);
  });

  it('changes its topics without connecting again, and closes when there are none', async () => {
    const only = await broker();
    const [ann, bob] = [line(), line()];
    ann.bus.set([only.url], ['a']);
    bob.bus.set([only.url], ['x']);
    await until(() => ann.brokers() === 1 && bob.brokers() === 1);
    ann.bus.set([only.url], ['b']);
    await quiet();
    bob.bus.publish('a', '1', false);
    bob.bus.publish('b', '2', false);
    await until(() => ann.texts().length > 0);
    await quiet();
    expect(ann.texts()).toEqual(['b 2']);
    ann.bus.set([only.url], []);
    await until(() => ann.brokers() === 0);
    bob.bus.publish('b', '3', false);
    await quiet();
    expect(ann.texts()).toEqual(['b 2']);
  });

  it('finds what was left on a broker that keeps it, until it is taken away', async () => {
    const keeper = await broker({ keeps: true });
    const [ann, bob] = [line(), line()];
    ann.bus.set([keeper.url], ['x']);
    await until(() => ann.brokers() === 1);
    ann.bus.publish('card/1', 'kept', true);
    ann.bus.publish('card/2', 'not kept', false);
    await quiet();
    bob.bus.set([keeper.url], ['card/+']);
    await until(() => bob.texts().length > 0);
    expect(bob.texts()).toEqual(['card/1 kept']);
    ann.bus.publish('card/1', '', true);
    await quiet();
    const cat = line();
    cat.bus.set([keeper.url], ['card/+']);
    await until(() => cat.brokers() === 1);
    await quiet();
    expect(cat.texts()).toEqual([]);
  });

  it('does without a broker that does not answer', async () => {
    const works = await broker();
    const ann = line();
    ann.bus.set(['ws://127.0.0.1:9', works.url], ['a']);
    await until(() => ann.brokers() === 1);
    await works.close();
    await until(() => ann.brokers() === 0);
  });

  it('drops what is too long or comes in floods', async () => {
    const only = await broker();
    const [ann, bob] = [line(), line()];
    ann.bus.set([only.url], ['a']);
    bob.bus.set([only.url], ['x']);
    await until(() => ann.brokers() === 1 && bob.brokers() === 1);
    bob.bus.publish('a', 'x'.repeat(60_000), false);
    for (let index = 0; index < 1500; index += 1) bob.bus.publish('a', String(index), false);
    await until(() => ann.texts().length >= 800);
    await quiet();
    expect(ann.texts().length).toBeLessThan(1000);
    expect(ann.texts()[0]).toBe('a 0');
  });
});
