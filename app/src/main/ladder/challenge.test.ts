// One player asks another for a rated game, over the made-up broker of testing-world.ts.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { MAX_OFFERS, REST_MS } from './challenge';
import { newMeeting, sealFor, sign } from './keys';
import { App, SECOND, World, pass, until, won } from './testing-world';

const HERE = 'fogchess/ladder/v1/open/here';

beforeEach(() => {
  vi.useFakeTimers({ now: 1_760_000_000_000 });
});
afterEach(() => {
  vi.useRealTimers();
});

/** Two apps that look at the leaderboard. */
async function twoAtTheBoard(): Promise<{ world: World; ann: App; bob: App }> {
  const world = new World();
  const [ann, bob] = [await new App(world, 'An').create(), await new App(world, 'Bình').create()];
  await ann.watch();
  await bob.watch();
  return { world, ann, bob };
}

/** What `app` was asked for, as its page shows it. */
const asked = (app: App): string[] =>
  app.service.state().offers.map((offer) => `${offer.from.name} ${offer.ladder} ${offer.tempo}`);

describe('a challenge', () => {
  it('that is accepted becomes a rated game like any other', async () => {
    const { world, ann, bob } = await twoAtTheBoard();
    await ann.challenge(bob, 'fog', '5+3');
    expect(ann.service.state().duel).toMatchObject({
      mine: true,
      step: 'sent',
      with: { name: 'Bình' },
      ladder: 'fog',
      tempo: '5+3',
    });
    await until(() => ann.service.state().duel?.step === 'shown');
    expect(bob.service.state().offers).toMatchObject([
      { from: { player: ann.key, name: 'An' }, rating: 1200, rd: 350, ladder: 'fog', tempo: '5+3' },
    ]);
    await bob.answer(true);
    expect(asked(bob)).toEqual([]);
    await until(() => ann.playing && bob.playing);
    // Who accepted opens the room.
    expect(bob.match).toMatchObject({
      role: 'host',
      ladder: 'fog',
      variant: 'fog',
      tempo: '5+3',
      opponent: { name: 'An' },
      hidden: true,
    });
    expect(ann.match).toMatchObject({ role: 'guest', id: bob.match!.id, opponent: { name: 'Bình' } });
    expect(ann.match!.side).not.toBe(bob.match!.side);
    expect(ann.hidden).toBe(true);
    for (const app of [ann, bob]) expect(app.service.state()).toMatchObject({ duel: null, offers: [], search: null });

    bob.decide(won(ann));
    await pass(10 * SECOND);
    expect([ann.rating('fog') > 1200, bob.rating('fog') < 1200]).toEqual([true, true]);
    expect([...ann.ends, ...bob.ends]).toEqual([]);

    // Nobody else could read who asked whom for what, nor the way into the room.
    const code = [...world.rooms.keys()][0];
    expect(world.overheard([code, 'An', 'Bình', '5+3'])).toEqual([]);
  });

  it('connects directly only when both do not mind', async () => {
    for (const [mine, theirs, hidden] of [
      [true, true, false],
      [true, false, true],
      [false, true, true],
    ]) {
      const { ann, bob } = await twoAtTheBoard();
      await ann.challenge(bob, 'standard', '10+5', mine);
      await bob.answer(true, theirs);
      await until(() => ann.playing && bob.playing);
      expect(ann.hidden).toBe(hidden);
    }
  });

  it('works though the brokers lose and repeat messages', async () => {
    const { world, ann, bob } = await twoAtTheBoard();
    world.loss = 0.35;
    world.copies = 2;
    for (let game = 1; game <= 3; game += 1) {
      await ann.challenge(bob);
      await bob.answer(true);
      await until(() => ann.playing && bob.playing);
      bob.decide(won(bob));
      await until(() => ann.counted.length === game && bob.counted.length === game);
      await pass(5 * SECOND);
      bob.outcome = undefined;
      for (const app of [ann, bob]) await app.online.command({ type: 'leave' });
    }
  });

  it('that is declined ends at once, and the next one has to wait', async () => {
    const { ann, bob } = await twoAtTheBoard();
    await ann.challenge(bob);
    await bob.answer(false);
    await until(() => ann.ends.length === 1);
    expect(ann.ends).toEqual(['declined']);
    expect(ann.service.state().duel).toBeNull();
    await ann.challenge(bob);
    await until(() => ann.ends.length === 2);
    expect(ann.ends).toEqual(['declined', 'declined']);
    expect(asked(bob)).toEqual([]);
    await pass(REST_MS);
    await ann.challenge(bob);
    await until(() => asked(bob).length === 1);
    expect([ann.match, bob.match]).toEqual([null, null]);
  });

  it('lapses when nobody answers', async () => {
    const { ann, bob } = await twoAtTheBoard();
    await ann.challenge(bob);
    await until(() => asked(bob).length === 1);
    await pass(55 * SECOND);
    expect(ann.ends).toEqual([]);
    await pass(12 * SECOND);
    expect(ann.ends).toEqual(['silent']);
    expect(asked(bob)).toEqual([]);
  });

  it('can be taken back', async () => {
    const { ann, bob } = await twoAtTheBoard();
    await ann.challenge(bob);
    await until(() => asked(bob).length === 1);
    await ann.service.command({ type: 'withdraw' });
    expect(ann.service.state().duel).toBeNull();
    await pass(SECOND);
    expect(asked(bob)).toEqual([]);
    expect([...ann.ends, ...bob.ends]).toEqual([]);
    // Another one takes its place, also while the first was still open.
    await ann.challenge(bob, 'fog');
    await until(() => asked(bob).length === 1);
    await ann.challenge(bob, 'xiangqi', '20+10');
    await pass(3 * SECOND);
    expect(asked(bob)).toEqual(['An xiangqi 20+10']);
  });

  it('ends when the other app is gone, before and after it was heard', async () => {
    const { ann, bob } = await twoAtTheBoard();
    await until(() => ann.service.state().here.includes(bob.key));
    bob.offline = true;
    await ann.challenge(bob);
    await pass(14 * SECOND);
    expect(ann.ends).toEqual(['away']);

    bob.offline = false;
    await ann.challenge(bob);
    await until(() => asked(bob).length === 1);
    ann.offline = true;
    await bob.answer(true);
    await pass(12 * SECOND);
    expect(bob.ends).toEqual(['away']);
    expect(bob.service.state()).toMatchObject({ duel: null, search: null });
    expect([ann.rating(), bob.rating()]).toEqual([1200, 1200]);
  });

  it('fails without a trace when the room does not come about', async () => {
    const { ann, bob } = await twoAtTheBoard();
    ann.idle = true;
    await ann.challenge(bob);
    await bob.answer(true);
    await until(() => ann.ends.length === 1 && bob.ends.length === 1, 200 * SECOND);
    expect([ann.ends, bob.ends]).toEqual([['failed'], ['failed']]);
    // The window of either is told to leave the room, and nobody goes on searching.
    expect([ann.unmatched, bob.unmatched]).toEqual([1, 1]);
    for (const app of [ann, bob])
      expect(app.service.state()).toMatchObject({ duel: null, search: null, playing: false });
    expect([ann.rating(), bob.rating()]).toEqual([1200, 1200]);
  });

  it('is settled without a word when the two ask each other for the same', async () => {
    const { ann, bob } = await twoAtTheBoard();
    await until(() => ann.service.state().here.includes(bob.key) && bob.service.state().here.includes(ann.key));
    await Promise.all([ann.challenge(bob), bob.challenge(ann)]);
    await until(() => ann.playing && bob.playing);
    expect(ann.match!.id).toBe(bob.match!.id);
    expect([...ann.ends, ...bob.ends]).toEqual([]);

    // One after the other: asking for what one was asked for is to accept.
    const second = await twoAtTheBoard();
    await second.ann.challenge(second.bob);
    await until(() => asked(second.bob).length === 1);
    await second.bob.challenge(second.ann);
    await until(() => second.ann.playing && second.bob.playing);
  });

  it('takes the place of a search, on both sides', async () => {
    const world = new World();
    const [ann, bob] = [await new App(world, 'An').create(), await new App(world, 'Bình').create()];
    await ann.watch();
    // Somebody who looks for a game can be challenged for another.
    await bob.search(['xiangqi']);
    await ann.search(['shogi']);
    await ann.challenge(bob, 'crazyhouse');
    expect(ann.service.state().search).toBeNull();
    await until(() => asked(bob).length === 1);
    expect(bob.service.state().search).not.toBeNull();
    await bob.answer(true);
    await until(() => ann.playing && bob.playing);
    expect(bob.service.state().search).toBeNull();
    expect(bob.match).toMatchObject({ ladder: 'crazyhouse' });
  });
});

describe('who can be challenged', () => {
  it('is up to the player', async () => {
    const { ann, bob } = await twoAtTheBoard();
    const canBob = (): boolean => ann.service.state().here.includes(bob.key);
    await until(canBob);
    // The page is closed: Bob is not there any more.
    await bob.watch(null);
    await pass(SECOND);
    expect(canBob()).toBe(false);
    expect(bob.topics).toEqual([]);
    // As long as the app runs, and after it starts again.
    await bob.service.command({ type: 'reach', reach: 'always' });
    await until(canBob);
    bob.boot();
    bob.topics = [];
    await pass(60 * SECOND);
    expect(canBob()).toBe(false);
    await bob.service.command({ type: 'state' });
    await until(canBob);
    expect(bob.service.state().account).toMatchObject({ reach: 'always' });
    // Nobody who is not on the leaderboard, and nobody who does not want it.
    await bob.service.command({ type: 'list', listed: false });
    await pass(SECOND);
    expect(canBob()).toBe(false);
    await bob.service.command({ type: 'list', listed: true });
    await until(canBob);
    await bob.watch();
    await bob.service.command({ type: 'reach', reach: 'off' });
    await pass(30 * SECOND);
    expect(canBob()).toBe(false);
    expect(
      await ann.service.command({
        type: 'challenge',
        player: bob.key,
        name: 'Bình',
        ladder: 'fog',
        tempo: '5+3',
        direct: false,
      }),
    ).toEqual({
      ok: false,
      message: 'the player is not there',
    });
  });

  it('is not somebody in the middle of a rated game', async () => {
    const { world, ann, bob } = await twoAtTheBoard();
    const cat = await new App(world, 'Chi').create();
    await cat.watch();
    for (const app of [ann, bob]) await app.service.command({ type: 'reach', reach: 'always' });
    await ann.challenge(bob);
    await cat.challenge(bob, 'fog');
    await until(() => asked(bob).length === 2);
    // The one not chosen is told.
    const id = bob.service.state().offers.find((offer) => offer.from.name === 'An')!.id;
    await bob.service.command({ type: 'answer', id, accept: true, direct: false });
    await until(() => ann.playing && bob.playing);
    expect(cat.ends).toEqual(['busy']);
    await pass(30 * SECOND);
    expect(cat.service.state().here).toEqual([]);
    expect(
      await bob.service.command({
        type: 'challenge',
        player: cat.key,
        name: 'Chi',
        ladder: 'fog',
        tempo: '5+3',
        direct: false,
      }),
    ).toEqual({
      ok: false,
      message: 'a rated game is going on',
    });
    bob.decide(won(bob));
    await until(() => cat.service.state().here.length === 2);
  });

  it('is nobody who blocked the other, who learns no more than that', async () => {
    const { ann, bob } = await twoAtTheBoard();
    await bob.service.command({ type: 'block', player: ann.key, name: 'An', blocked: true });
    await ann.challenge(bob);
    await pass(14 * SECOND);
    expect(ann.ends).toEqual(['away']);
    expect(asked(bob)).toEqual([]);
    await pass(30 * SECOND);
    expect(bob.service.state().here).toEqual([]);
    // Blocked while the challenge waits: it is gone.
    await bob.service.command({ type: 'block', player: ann.key, name: 'An', blocked: false });
    await ann.challenge(bob);
    await until(() => asked(bob).length === 1);
    await bob.service.command({ type: 'block', player: ann.key, name: 'An', blocked: true });
    expect(asked(bob)).toEqual([]);
  });

  it('is no more than a few at a time', async () => {
    const world = new World();
    const bob = await new App(world, 'Bình').create();
    await bob.watch();
    const crowd = Array.from({ length: MAX_OFFERS + 1 }, (_, index) => new App(world, `Khách ${index}`));
    for (const app of crowd) await (await app.create()).watch();
    // Whoever opens the page hears of Bob soon, though he just answered another.
    await pass(13 * SECOND);
    expect(crowd.every((app) => app.service.state().here.includes(bob.key))).toBe(true);
    for (const app of crowd) await app.challenge(bob);
    await pass(3 * SECOND);
    expect(asked(bob)).toHaveLength(MAX_OFFERS);
    expect(crowd.flatMap((app) => app.ends)).toEqual(['busy']);
  });
});

describe('strangers', () => {
  it('can neither pretend that somebody is there nor bring them back', async () => {
    const { world, ann, bob } = await twoAtTheBoard();
    await until(() => ann.service.state().here.includes(bob.key));
    const said = world.traffic
      .filter(({ topic, text }) => topic === HERE && text.includes(bob.key))
      .map(({ text }) => text);
    await bob.watch(null);
    await pass(SECOND);
    expect(ann.service.state().here).toEqual([]);
    // What Bob said before, once more; the same with another date; and nonsense.
    const last = JSON.parse(said.at(-1)!) as Record<string, unknown>;
    for (const text of [
      ...said,
      JSON.stringify({ ...last, at: Date.now() + 1000 }),
      '{"t":"here"}',
      'x',
      '[]',
      `{"t":"here","player":"${bob.key}"}`,
    ]) {
      world.publish(HERE, text, false);
    }
    await pass(3 * SECOND);
    expect(ann.service.state().here).toEqual([]);
  });

  it('cannot speak for others at the door, nor stop the app', async () => {
    const { world, ann, bob } = await twoAtTheBoard();
    const eve = await new App(world, 'Eve').create();
    await until(() => ann.service.state().here.includes(bob.key));
    const door = (
      JSON.parse(world.traffic.findLast(({ topic, text }) => topic === HERE && text.includes(bob.key))!.text) as {
        k: string;
      }
    ).k;
    const [annBook, eveBook] = [ann.service.book, eve.service.book];
    const knock = (change: (dare: Record<string, unknown>, k: string) => void): void => {
      const meeting = newMeeting();
      const seek = {
        t: 'seek',
        k: meeting.publicKey,
        player: eve.key,
        protocol: 34,
        wants: ['standard:10+5'],
        ratings: { standard: 1200 },
        direct: false,
      };
      const dare: Record<string, unknown> = {
        t: 'dare',
        m: 'ab'.repeat(16),
        want: 'standard:10+5',
        seek,
        sig: sign(eveBook.me!, 'seek', seek),
        card: eveBook.card('standard'),
      };
      change(dare, meeting.publicKey);
      world.publish(
        `fogchess/ladder/v1/to/${door}`,
        JSON.stringify({ f: meeting.publicKey, b: sealFor(meeting, door, dare) }),
        false,
      );
    };
    const resigned = (seek: object): { seek: object; sig: string } => ({ seek, sig: sign(eveBook.me!, 'seek', seek) });
    knock((dare) => Object.assign(dare, { card: annBook.card('standard') }));
    knock((dare) => Object.assign(dare, { card: eveBook.card('fog') }));
    knock((dare) => Object.assign(dare, { card: null }));
    knock((dare) => Object.assign(dare, { seek: { ...(dare.seek as object), player: ann.key } }));
    knock((dare) => Object.assign(dare, resigned({ ...(dare.seek as object), protocol: 35 })));
    knock((dare) => Object.assign(dare, resigned({ ...(dare.seek as object), k: newMeeting().publicKey })));
    knock((dare) => Object.assign(dare, { want: 'fog:10+5' }));
    knock((dare) => Object.assign(dare, { want: 'nothing', m: 'x' }));
    knock((dare) => Object.assign(dare, { sig: 5 }));
    for (const text of ['x', '{}', '{"f":1,"b":2}', JSON.stringify({ f: door, b: 'AAAA' })])
      world.publish(`fogchess/ladder/v1/to/${door}`, text, false);
    await pass(2 * SECOND);
    expect(asked(bob)).toEqual([]);
    // The same without a change is one.
    knock(() => undefined);
    await pass(2 * SECOND);
    expect(asked(bob)).toEqual(['Eve standard 10+5']);
    // Checking takes time: a flood is cut off, and those who are honest come through later.
    for (let index = 0; index < 200; index += 1)
      knock((dare) => Object.assign(dare, { m: index.toString(16).padStart(32, '0'), card: annBook.card('standard') }));
    await pass(2 * SECOND);
    await pass(10 * SECOND);
    await ann.challenge(bob);
    await until(() => asked(bob).length === 2);
  });
});
