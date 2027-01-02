// Two or more apps on one made-up broker (testing-world.ts) find each other, play and count a game.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { LadderCommand } from '../../shared/ladder';
import type { Request } from '../../shared/protocol/index';
import { hash, newMeeting, sign } from './keys';
import { whiteOf } from './matchmaker';
import { ABSENT_MS } from './rated';
import { isLadderCommand } from './service';
import { App, SECOND, World, atPlay, pass, until, won } from './testing-world';

beforeEach(() => {
  vi.useFakeTimers({ now: 1_760_000_000_000 });
});
afterEach(() => {
  vi.useRealTimers();
});

describe('looking for a game', () => {
  it('pairs two who want the same, and nobody else learns their room', async () => {
    const { world, host, guest } = await atPlay();
    expect(host.match).toMatchObject({
      role: 'host',
      ladder: 'standard',
      variant: 'standard',
      tempo: '10+5',
      opponent: { name: guest.name, rating: 1200 },
    });
    expect(guest.match).toMatchObject({ role: 'guest', id: host.match!.id, opponent: { name: host.name } });
    expect(guest.match!.side).not.toBe(host.match!.side);
    const code = [...world.rooms.keys()][0];
    expect(guest.match!.code).toBe(code);
    expect(world.traffic.some(({ text }) => text.includes(code))).toBe(false);
    // Neither shows the other its address unless both said they do not mind.
    expect(guest.hidden).toBe(true);
    // The search is over for both.
    expect(host.service.state().search).toBeNull();
    expect(host.topics).toEqual([]);
  });

  it('connects directly when both do not mind', async () => {
    const world = new World();
    const [ann, bob] = [await new App(world, 'An').create(), await new App(world, 'Bình').create()];
    await ann.search(['standard'], ['10+5'], true);
    await bob.search(['standard'], ['10+5'], true);
    await until(() => ann.playing && bob.playing);
    expect(ann.hidden || bob.hidden).toBe(false);
  });

  it('takes what both look for, and waits when there is nothing', async () => {
    const world = new World();
    const [ann, bob] = [await new App(world, 'An').create(), await new App(world, 'Bình').create()];
    await ann.search(['standard', 'xiangqi'], ['5+3', '10+5']);
    await bob.search(['shogi'], ['5+3']);
    await pass(60 * SECOND);
    expect(ann.match).toBeNull();
    expect(ann.service.state().search).toMatchObject({ others: 1, fitting: 0, brokers: 1 });
    await bob.search(['shogi', 'xiangqi'], ['5+3', '20+10']);
    await until(() => ann.playing && bob.playing);
    expect(ann.match).toMatchObject({
      ladder: 'xiangqi',
      tempo: '5+3',
      clock: { initial_ms: 300_000, increment_ms: 3000 },
    });
  });

  it('works though the brokers lose and repeat messages', async () => {
    for (let round = 0; round < 8; round += 1) {
      const world = new World();
      world.loss = 0.35;
      world.copies = 2;
      const { host, guest } = await atPlay(world);
      host.decide(won(host));
      await pass(SECOND);
      expect(host.counted).toHaveLength(1);
      expect(guest.counted).toHaveLength(1);
    }
  });

  it('pairs a crowd two by two', async () => {
    const world = new World();
    const people: App[] = [];
    for (let index = 0; index < 11; index += 1) {
      const app = await new App(world, `Người ${index}`).create();
      await app.search();
      people.push(app);
      await pass(Math.random() * 900);
    }
    await until(() => people.filter((app) => app.playing).length === 10);
    const matchOf = people.filter((app) => app.playing).map((app) => app.match!.id);
    expect(new Set(matchOf).size).toBe(5);
    const alone = people.find((app) => !app.playing)!;
    expect(alone.service.state().search).not.toBeNull();
    const late = await new App(world, 'Đến sau').create();
    await late.search();
    await until(() => alone.playing && late.playing);
  });

  it('prefers a rating close to its own, and widens the search with time', async () => {
    const world = new World();
    const [ann, bob] = [await new App(world, 'An').create(), await new App(world, 'Bình').create()];
    // Bình lost ten games to a friend first.
    for (let game = 0; game < 10; game += 1) {
      const friend = await new App(new World(), 'Bạn').create();
      const { play } = await import('./testing');
      play(friend.service.book, bob.service.book, 'white');
    }
    const gap = 1200 - bob.rating();
    expect(gap).toBeGreaterThan(300);
    await ann.search();
    await bob.search();
    await pass(8 * SECOND);
    expect(ann.match).toBeNull();
    expect(ann.service.state().search).toMatchObject({ fitting: 1 });
    await until(() => ann.playing, 60 * SECOND);
  });

  it('never pairs a player with their own other computer, nor with somebody they blocked', async () => {
    const world = new World();
    const ann = await new App(world, 'An').create();
    const text = await ann.service.command({ type: 'backup', password: 'password' });
    const other = new App(world, 'An');
    expect(
      await other.service.command({ type: 'restore', text: text.ok ? text.text! : '', password: 'password' }),
    ).toMatchObject({ ok: true });
    await ann.search();
    await other.search();
    await pass(60 * SECOND);
    expect(ann.match ?? other.match).toBeNull();
    expect(ann.service.state().search).toMatchObject({ others: 0 });

    await other.service.command({ type: 'stop' });
    const bob = await new App(world, 'Bình').create();
    const { player } = bob.service.state().account!;
    await ann.service.command({ type: 'block', player, name: 'Bình', blocked: true });
    await bob.search();
    await pass(60 * SECOND);
    expect(ann.match ?? bob.match).toBeNull();
  });

  it('goes on when the other one vanishes before the game', async () => {
    const world = new World();
    const [ann, bob] = [await new App(world, 'An').create(), await new App(world, 'Bình').create()];
    bob.idle = true;
    ann.idle = true;
    await ann.search();
    await bob.search();
    await until(() => ann.match !== null || bob.match !== null);
    const host = ann.match ? ann : bob;
    await until(() => host.unmatched === 1);
    expect(host.service.state().search).not.toBeNull();
    // Somebody else comes: the game is with them.
    const cat = await new App(world, 'Chi').create();
    host.idle = false;
    host.match = null;
    await (host === ann ? bob : ann).service.command({ type: 'stop' });
    await cat.search();
    await until(() => host.playing && cat.playing);
    expect(host.rating()).toBe(1200);
  });

  it('is not stopped by what strangers write', async () => {
    const world = new World();
    const ann = await new App(world, 'An').create();
    const eve = await new App(world, 'Eve').create();
    await ann.search();
    await pass(SECOND);
    const account = eve.service.book.me!;
    const seek = (k: string, more: object = {}): string => {
      const said = {
        t: 'seek',
        k,
        player: account.player,
        protocol: 34,
        wants: ['standard:10+5'],
        ratings: { standard: 1200 },
        direct: false,
        ...more,
      };
      return JSON.stringify({ ...said, sig: sign(account, 'seek', said), since: 100 });
    };
    // Keys that share no secret with anybody: nothing can be sealed for them.
    for (const hex of ['e0eb7a7c3b41b8ae1656e3faf19fc46ada098deb9c32b1fd866205165f49b800', `ec${'ff'.repeat(30)}7f`]) {
      world.publish('fogchess/ladder/v1/seek', seek(Buffer.from(hex, 'hex').toString('base64url')), false);
    }
    await pass(5 * SECOND);
    expect(ann.service.state().search).toMatchObject({ others: 0 });
    // A search that is all right, and then the same one with something bottomless in it.
    const { publicKey } = newMeeting();
    world.publish('fogchess/ladder/v1/seek', seek(publicKey, { wants: ['shogi:5+3'] }), false);
    await pass(SECOND);
    expect(ann.service.state().search).toMatchObject({ others: 1, fitting: 0 });
    const deep = '['.repeat(20_000) + ']'.repeat(20_000);
    const topics = [
      'seek',
      `to/${ann.topics
        .find((topic) => topic.includes('/to/'))!
        .split('/')
        .pop()}`,
      `card/standard/${account.player}`,
    ];
    await ann.service.command({ type: 'board', ladder: 'standard' });
    for (const topic of topics) {
      for (const text of [`${seek(publicKey).slice(0, -1)},"x":${deep}}`, deep, 'null', '1', '{', `{"k":${deep}}`])
        world.publish(`fogchess/ladder/v1/${topic}`, text, false);
    }
    await pass(5 * SECOND);
    const bob = await new App(world, 'Bình').create();
    await bob.search();
    await until(() => ann.playing && bob.playing);
    // The same from the other side of the game.
    const [host, guest] = ann.match!.role === 'host' ? [ann, bob] : [bob, ann];
    const [peer] = host.guests.keys();
    for (const ladder of ['null', '[]', '{"t":"end"}', '{"t":"off","sig":1}', deep]) {
      host.online.onNetMessage({ type: 'peer-line', peer, line: `{"ladder":${ladder}}` });
      guest.online.onNetMessage({ type: 'line', line: `{"ladder":${ladder}}` });
    }
    for (const line of [
      'null',
      '7',
      '{"event":null}',
      '{"id":1,"res":null}',
      '{"event":{"type":"View","game":null}}',
      '{"event":{"type":"View","game":{"view":[]}}}',
    ]) {
      guest.online.onNetMessage({ type: 'line', line });
    }
    expect(host.playing && guest.playing).toBe(true);
  });

  it('gives neither of two the choice of colour', () => {
    const whites = new Set<string>();
    for (let index = 0; index < 40; index += 1) {
      const [a, b] = [hash([index, 'a']), hash([index, 'b'])];
      expect(whiteOf(a, b)).toBe(whiteOf(b, a));
      whites.add(whiteOf(a, b) === a ? 'a' : 'b');
    }
    expect(whites.size).toBe(2);
  });
});

describe('a rated game', () => {
  it('moves both ratings by the same rule, signed by both', async () => {
    const { host, guest } = await atPlay();
    host.decide(won(guest));
    await pass(SECOND);
    expect(guest.counted[0]).toMatchObject({ result: 'win', reason: 'checkmate', before: 1200 });
    expect(host.counted[0]).toMatchObject({ result: 'loss', before: 1200, after: host.rating() });
    expect(guest.rating() - 1200).toBe(1200 - host.rating());
    for (const app of [host, guest]) {
      const [game] = app.service.book.card('standard').tail;
      expect(game.end.white && game.end.black).toBeTruthy();
    }
    expect(host.playing || guest.playing).toBe(false);
  });

  it('is only for the one who signed, and by its own rules', async () => {
    const { world, host, guest } = await atPlay();
    host.asked.length = 0;
    for (const type of ['Takeback', 'DeclineTakeback', 'Rematch', 'WatchRoom']) {
      expect(await guest.online.remoteRequest({ type } as Request)).toMatchObject({ type: 'Error' });
    }
    expect(host.asked).toEqual([]);
    expect(await guest.online.remoteRequest({ type: 'Resign' } as Request)).toEqual({ type: 'Done' });
    // Somebody who got hold of the code, but cannot sign the contract.
    const eve = await new App(world, 'Eve').create();
    const reply = eve.online.command({ type: 'join', code: guest.match!.code! });
    await pass(SECOND);
    expect(await reply).toMatchObject({ ok: true });
    host.asked.length = 0;
    expect(await eve.online.remoteRequest({ type: 'JoinRoom', name: 'Eve' } as Request)).toEqual({
      type: 'Error',
      message: 'not in a rated game',
    });
    expect(await eve.online.remoteRequest({ type: 'Hello' })).toEqual({ type: 'Done' });
    expect(host.asked).toEqual(['Hello']);
  });

  it('does not begin in a room that is not what was agreed on', async () => {
    const agreed = { initial_ms: 600_000, increment_ms: 5000 };
    const clocks = [
      { delay_ms: 5000 },
      { byoyomi_ms: 30_000, periods: 5 },
      { odds: { color: 'Black', initial_ms: 60_000 } },
    ].map((more) => ({ clock: { ...agreed, ...more } }));
    for (const lie of [
      ...clocks,
      { variant: { id: 'fog' } },
      { clock: undefined },
      { series: true },
      { people: [{}] },
      { people: null },
      { variant: null },
      { watching: true },
      { prepare: {} },
      { odds: { creator: true } },
      { color: 'Red' },
    ]) {
      const world = new World();
      const [ann, bob] = [await new App(world, 'An').create(), await new App(world, 'Bình').create()];
      ann.lie = lie;
      bob.lie = lie;
      await ann.search();
      await bob.search();
      const guest = (): App | undefined => [ann, bob].find((app) => app.match?.role === 'guest');
      await until(() => (guest()?.unmatched ?? 0) > 0);
      expect(guest()!.playing).toBe(false);
      expect(guest()!.counted).toEqual([]);
    }
  });

  it('is lost by who leaves it, at once', async () => {
    for (const leaver of ['host', 'guest'] as const) {
      const both = await atPlay();
      const [gone, stays] = leaver === 'host' ? [both.host, both.guest] : [both.guest, both.host];
      await gone.online.command({ type: 'leave' });
      await pass(SECOND);
      expect(gone.counted[0]).toMatchObject({ result: 'loss', reason: 'abandoned' });
      expect(stays.counted[0]).toMatchObject({ result: 'win', reason: 'abandoned' });
      // Whoever left signed that they lost.
      const [game] = stays.service.book.card('standard').tail;
      expect(game.end.white && game.end.black).toBeTruthy();
    }
  });

  it('goes on after a short break of the connection', async () => {
    const { host, guest } = await atPlay();
    guest.cut();
    await pass(20 * SECOND);
    expect(guest.events).toContainEqual({ type: 'disconnected' });
    expect(host.playing && guest.playing).toBe(true);
    const again = guest.join('Reconnect');
    await pass(SECOND);
    expect(await again).toMatchObject({ type: 'Joined' });
    await pass(ABSENT_MS + SECOND);
    expect(host.playing && guest.playing).toBe(true);
    host.decide({ type: 'Draw', reason: 'agreement' });
    await pass(SECOND);
    expect([host.counted[0].result, guest.counted[0].result]).toEqual(['draw', 'draw']);
  });

  it('is won when the guest stays away, and the guest owns up when it is back', async () => {
    const { host, guest } = await atPlay();
    guest.cut();
    await pass(ABSENT_MS - SECOND);
    expect(host.playing).toBe(true);
    await pass(2 * SECOND);
    expect(host.counted[0]).toMatchObject({ result: 'win', reason: 'abandoned' });
    const again = guest.join('Reconnect');
    await pass(SECOND);
    await again;
    expect(guest.counted[0]).toMatchObject({ result: 'loss', reason: 'abandoned' });
    expect(guest.rating() + host.rating()).toBe(2400);
  });

  it('is won when the host is gone though the brokers answer', async () => {
    const { host, guest } = await atPlay();
    host.cut();
    host.offline = true;
    for (let attempt = 0; attempt < 3; attempt += 1) {
      const again = guest.join('Reconnect');
      await pass(20 * SECOND);
      expect(await again).toBeNull();
    }
    expect(guest.playing).toBe(true);
    const last = guest.join('Reconnect');
    await pass(20 * SECOND);
    await last;
    expect(guest.counted[0]).toMatchObject({ result: 'win', reason: 'abandoned' });
    // The host's app was closed meanwhile, and says so when it starts again.
    host.offline = false;
    host.boot();
    expect(await host.service.command({ type: 'state' })).toMatchObject({
      ok: true,
      state: { left: { result: 'loss', reason: 'abandoned' } },
    });
    expect(guest.rating() + host.rating()).toBe(2400);
  });

  it('counts for nobody when it was this computer that went offline', async () => {
    const { host, guest } = await atPlay();
    host.cut();
    host.offline = true;
    // The clock of the guest runs out in the room it cannot reach.
    await pass(5 * SECOND);
    host.decide(won(host));
    await pass(5 * SECOND);
    expect(host.counted).toEqual([]);
    host.online.onNetMessage({ type: 'failed', message: 'no signalling server answers any more' });
    await pass(60 * SECOND);
    expect(host.counted).toEqual([]);
    expect(host.playing).toBe(false);
    expect(host.off).toEqual(['offline']);
    expect(host.rating()).toBe(1200);
    expect(guest.playing).toBe(true);
    // It stays that way, whatever the room says later.
    host.decide(won(guest));
    await pass(60 * SECOND);
    expect(host.playing).toBe(false);
    expect(host.counted).toEqual([]);
    expect(host.service.book.open).toBeUndefined();
  });

  it('is won on time against a guest that went away', async () => {
    const { host, guest } = await atPlay();
    guest.cut();
    await pass(5 * SECOND);
    host.decide({ ...won(host), reason: 'time_out' });
    expect(host.counted).toEqual([]);
    await pass(45 * SECOND);
    expect(host.counted[0]).toMatchObject({ result: 'win', reason: 'time_out' });
    const again = guest.join('Reconnect');
    await pass(SECOND);
    await again;
    expect(guest.counted[0]).toMatchObject({ result: 'loss', reason: 'time_out' });
  });

  it('lets a player leave at once after winning against somebody who went away', async () => {
    const { host, guest } = await atPlay();
    guest.cut();
    await pass(5 * SECOND);
    host.decide({ ...won(host), reason: 'time_out' });
    await host.online.command({ type: 'leave' });
    expect(host.counted[0]).toMatchObject({ result: 'win', reason: 'time_out' });
  });

  it('can be called off when the opponent makes no first move', async () => {
    for (const idle of ['white', 'black'] as const) {
      const both = await atPlay();
      const [sleeps, waits] = idle === 'white' ? [both.white, both.black] : [both.black, both.white];
      if (idle === 'black') both.host.moved();
      await pass(30 * SECOND);
      expect(await waits.online.command({ type: 'call-off' })).toMatchObject({ ok: false });
      await pass(31 * SECOND);
      // Whoever is to move cannot get out of it this way.
      expect(await sleeps.online.command({ type: 'call-off' })).toMatchObject({ ok: false });
      expect(await waits.online.command({ type: 'call-off' })).toMatchObject({ ok: true });
      await pass(SECOND);
      expect([waits.off, sleeps.off]).toEqual([['me'], ['other']]);
      for (const app of [waits, sleeps]) {
        expect(app.playing).toBe(false);
        expect(app.service.book.open).toBeUndefined();
        // The room closes, and what still comes from it changes nothing.
        await app.online.command({ type: 'leave' });
        expect(app.counted).toEqual([]);
        expect(app.rating()).toBe(1200);
      }
    }
  });

  it('is not called off once the opponent moved', async () => {
    const { host, white, black } = await atPlay();
    await pass(70 * SECOND);
    host.moved();
    expect(await black.online.command({ type: 'call-off' })).toMatchObject({ ok: false });
    await pass(70 * SECOND);
    host.moved();
    for (const app of [white, black]) {
      await pass(70 * SECOND);
      expect(await app.online.command({ type: 'call-off' })).toMatchObject({ ok: false });
      expect(app.playing).toBe(true);
    }
  });

  it('is not called off by an app that does not wait, nor by a stranger', async () => {
    const { host, guest } = await atPlay();
    if (host.match!.side === 'black') host.moved();
    // The host is to move, and the app of the guest is not the one it should be.
    const { signOff } = await import('./proof');
    const contract = guest.service.book.open!.contract;
    const say = (sig: string): void => {
      const [peer] = host.guests.keys();
      host.online.onNetMessage({ type: 'peer-line', peer, line: JSON.stringify({ ladder: { t: 'off', sig } }) });
    };
    await pass(10 * SECOND);
    say(signOff(guest.service.book.me!, contract));
    expect(host.playing).toBe(true);
    await pass(70 * SECOND);
    const eve = await new App(new World(), 'Eve').create();
    say(signOff(eve.service.book.me!, contract));
    expect(host.playing).toBe(true);
    say(signOff(guest.service.book.me!, contract));
    expect(host.off).toEqual(['other']);
  });

  it('keeps the account in place while it goes on', async () => {
    const { host } = await atPlay();
    const commands: LadderCommand[] = [
      { type: 'forget' },
      { type: 'search', ladders: ['fog'], tempos: ['5+3'], direct: false },
    ];
    for (const command of commands) {
      expect(await host.service.command(command)).toEqual({ ok: false, message: 'a rated game is going on' });
    }
  });

  it('is followed by the next one', async () => {
    const { host, guest } = await atPlay();
    host.decide(won(host));
    await pass(SECOND);
    for (const app of [host, guest]) await app.online.command({ type: 'leave' });
    host.outcome = undefined;
    guest.outcome = undefined;
    await host.search();
    await guest.search();
    await until(() => host.playing && guest.playing);
    const holder = [host, guest].find((app) => app.match!.role === 'host')!;
    expect(holder.match!.opponent.rating).not.toBe(1200);
    holder.decide({ type: 'Draw', reason: 'stalemate' });
    await pass(SECOND);
    expect(host.counted).toHaveLength(2);
    expect(guest.service.state().standings.standard.games).toBe(2);
  });
});

describe('the leaderboard', () => {
  it('shows who played, also when the brokers keep nothing', async () => {
    const { world, host, guest } = await atPlay();
    host.decide(won(host));
    await pass(10 * SECOND);
    expect(world.retained.size).toBe(2);
    const cat = await new App(world, 'Chi').create();
    await cat.service.command({ type: 'board', ladder: 'standard' });
    await pass(3 * SECOND);
    const { board } = cat.service.state();
    expect(
      board?.entries.map((entry) => [entry.name, entry.standing.rating > 1200, entry.opponents, entry.you]),
    ).toEqual([
      [host.name, true, 1, false],
      [guest.name, false, 1, false],
    ]);
    // Another ladder is another board.
    await cat.service.command({ type: 'board', ladder: 'fog' });
    await pass(3 * SECOND);
    expect(cat.service.state().board).toMatchObject({ ladder: 'fog', entries: [] });

    // Brokers that forget everything: an app that is connected answers.
    world.retained.clear();
    await host.service.command({ type: 'board', ladder: 'fog' });
    const dan = await new App(world, 'Dan').create();
    await dan.service.command({ type: 'board', ladder: 'standard' });
    await pass(5 * SECOND);
    expect(dan.service.state().board?.entries.map((entry) => entry.name)).toEqual([host.name]);
    await dan.service.command({ type: 'board' });
    expect(dan.topics).toEqual([]);
  });

  it('is left by who does not want to be on it', async () => {
    const { world, host, guest } = await atPlay();
    host.decide(won(host));
    await pass(10 * SECOND);
    const cat = await new App(world, 'Chi').create();
    await cat.service.command({ type: 'board', ladder: 'standard' });
    await pass(3 * SECOND);
    expect(cat.service.state().board?.entries).toHaveLength(2);
    await host.service.command({ type: 'list', listed: false });
    await pass(3 * SECOND);
    expect(world.retained.size).toBe(1);
    expect(cat.service.state().board?.entries.map((entry) => entry.name)).toEqual([guest.name]);
    // It still sees where it would stand.
    await host.service.command({ type: 'board', ladder: 'standard' });
    await pass(3 * SECOND);
    expect(host.service.state().board?.entries.map((entry) => entry.you)).toEqual([true, false]);
    // Nobody else can take a card off, or put a made-up one on.
    const topic = [...world.retained.keys()][0];
    const card = JSON.parse(world.retained.get(topic)!) as { standing: { rating: number }; player: string };
    world.publish(
      topic,
      JSON.stringify({ t: 'gone', player: card.player, ladder: 'standard', at: Date.now(), sig: 'A'.repeat(86) }),
      false,
    );
    world.publish(topic, '', false);
    world.publish(topic, JSON.stringify({ ...card, standing: { ...card.standing, rating: 3900 } }), false);
    world.publish(topic, 'nonsense', false);
    await pass(3 * SECOND);
    expect(cat.service.state().board?.entries.map((entry) => entry.standing.rating)).toEqual([guest.rating()]);
  });

  it('begins anew with every season, and keeps the last one', async () => {
    const { world, host, guest } = await atPlay();
    host.decide(won(host));
    await pass(10 * SECOND);
    const [first, second] = [host.rating(), guest.rating()];
    const cat = await new App(world, 'Chi').create();
    const rows = (app: App): unknown[] =>
      app.service.state().board!.entries.map((entry) => [entry.name, entry.standing.rating, entry.games, entry.more]);
    await cat.watch('standard', 'now');
    await pass(3 * SECOND);
    expect(rows(cat)).toEqual([
      [host.name, first, 1, false],
      [guest.name, second, 1, false],
    ]);
    await cat.watch('standard', 'last');
    expect(cat.service.state().board).toMatchObject({ span: 'last', entries: [] });

    // New Year: 2025-4 is over.
    vi.setSystemTime(Date.UTC(2026, 0, 1, 8));
    await cat.watch('standard', 'now');
    expect(rows(cat)).toEqual([]);
    host.outcome = undefined;
    for (const app of [host, guest]) await app.online.command({ type: 'leave' });
    await host.search();
    await guest.search();
    await until(() => host.playing && guest.playing);
    const [holder] = [host, guest].filter((app) => app.match!.role === 'host');
    holder.outcome = undefined;
    holder.decide(won(guest));
    await pass(10 * SECOND);
    expect(rows(cat)).toEqual(
      expect.arrayContaining([
        [host.name, host.rating(), 1, false],
        [guest.name, guest.rating(), 1, false],
      ]),
    );
    await cat.watch('standard', 'last');
    expect(rows(cat)).toEqual([
      [host.name, first, 1, false],
      [guest.name, second, 1, false],
    ]);
    // Everybody goes on from where they were.
    expect(host.rating()).toBeLessThan(first);
    expect(host.service.state().seasons).toMatchObject([
      { season: '2026-1', ladder: 'standard', games: 1, losses: 1, from: first, to: host.rating() },
      { season: '2025-4', ladder: 'standard', games: 1, wins: 1, from: 1200, to: first },
    ]);
    // The player's own row on it is right too.
    await host.watch('standard', 'last');
    await pass(3 * SECOND);
    expect(host.service.state().board!.entries.find((entry) => entry.you)).toMatchObject({
      standing: { rating: first },
      games: 1,
    });
    await cat.watch('standard', 'all');
    expect(rows(cat)).toEqual(
      expect.arrayContaining([
        [host.name, host.rating(), 2, false],
        [guest.name, guest.rating(), 2, false],
      ]),
    );
  });

  it('stays quick under a flood of cards', async () => {
    const world = new World();
    const cat = await new App(world, 'Chi').create();
    await cat.service.command({ type: 'board', ladder: 'standard' });
    await pass(SECOND);
    const { player } = cat.service.state().account!;
    for (let index = 0; index < 5000; index += 1) {
      const name = `${player.slice(0, 38)}${String(index).padStart(5, '0')}`;
      cat.service.onBusMessage(`fogchess/ladder/v1/card/standard/${name}`, '{"v":1}');
    }
    await pass(10 * SECOND);
    expect(cat.service.state().board?.entries).toEqual([]);
  });
});

describe('commands', () => {
  it('are checked before anything else', () => {
    expect(isLadderCommand({ type: 'state' })).toBe(true);
    expect(isLadderCommand({ type: 'create', name: 'An' })).toBe(true);
    expect(isLadderCommand({ type: 'create' })).toBe(false);
    expect(isLadderCommand({ type: 'search', ladders: ['fog'], tempos: ['5+3'], direct: true })).toBe(true);
    expect(isLadderCommand({ type: 'search', ladders: 'fog', tempos: [], direct: true })).toBe(false);
    expect(isLadderCommand({ type: 'block', player: 'x', name: 'y' })).toBe(false);
    expect(isLadderCommand({ type: 'board', ladder: 'fog', span: 'last' })).toBe(true);
    expect(isLadderCommand({ type: 'board', ladder: 'fog', span: 'never' })).toBe(false);
    expect(isLadderCommand({ type: 'reach', reach: 'always' })).toBe(true);
    expect(isLadderCommand({ type: 'reach', reach: 'nobody' })).toBe(false);
    expect(
      isLadderCommand({ type: 'challenge', player: 'x', name: 'y', ladder: 'fog', tempo: '5+3', direct: false }),
    ).toBe(true);
    expect(isLadderCommand({ type: 'challenge', player: 'x', name: 'y', ladder: 'fog', tempo: 5, direct: false })).toBe(
      false,
    );
    expect(isLadderCommand({ type: 'answer', id: 'x', accept: true, direct: false })).toBe(true);
    expect(isLadderCommand({ type: 'answer', id: 'x', accept: 1, direct: false })).toBe(false);
    expect(isLadderCommand({ type: 'nothing' })).toBe(false);
    expect(isLadderCommand(null)).toBe(false);
  });

  it('say why they were refused', async () => {
    const app = new App(new World(), 'An');
    expect(await app.service.command({ type: 'search', ladders: ['fog'], tempos: ['5+3'], direct: false })).toEqual({
      ok: false,
      message: 'there is no account',
    });
    expect(await app.service.command({ type: 'create', name: '  ' })).toEqual({
      ok: false,
      message: 'a name is needed',
    });
    await app.create();
    expect(await app.service.command({ type: 'search', ladders: [], tempos: ['5+3'], direct: false })).toEqual({
      ok: false,
      message: 'nothing to look for',
    });
    expect(await app.service.command({ type: 'backup', password: 'abc' })).toEqual({
      ok: false,
      message: 'the password is too short',
    });
    expect(await app.service.command({ type: 'forget' })).toMatchObject({ ok: true, state: { account: null } });
  });
});
