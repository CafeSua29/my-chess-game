// The list of friends (roadmap 46): whole apps on the made-up broker of testing-world.ts.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { friendCode, readFriendCode } from '../../shared/ladder';
import { HEARD_WITHIN_MS, INVITE_MS, MAX_GREETINGS } from './friends';
import { newMeeting, sealFor, sign } from './keys';
import { newMatchId } from './matchmaker';
import { App, SECOND, World, pass, until } from './testing-world';

const HERE = 'fogchess/ladder/v1/open/here';
const ROOM = 'ABC234';

beforeEach(() => {
  vi.useFakeTimers({ now: 1_760_000_000_000 });
});
afterEach(() => {
  vi.useRealTimers();
});

const say = async (app: App, command: Parameters<App['service']['command']>[0]) => {
  const reply = await app.service.command(command);
  return reply.ok ? 'ok' : reply.message;
};
const befriend = (app: App, other: App, friend = true) =>
  say(app, { type: 'friend', player: other.key, name: other.name, friend });
const invite = (app: App, other: App, code = ROOM, variant = 'duck') =>
  say(app, { type: 'invite', player: other.key, name: other.name, code, variant });
const step = (app: App): string | undefined => app.service.state().invited[0]?.step;
const names = (list: { name: string }[]): string[] => list.map((entry) => entry.name);

/** Two apps on the page of rooms, each with the other on its list unless `mutual` is false. */
async function twoFriends(mutual = true): Promise<{ world: World; ann: App; bob: App }> {
  const world = new World();
  const [ann, bob] = [await new App(world, 'An').create(), await new App(world, 'Bình').create()];
  await befriend(ann, bob);
  if (mutual) await befriend(bob, ann);
  for (const app of [ann, bob]) await app.service.command({ type: 'watch', on: true });
  if (!mutual) await bob.watch();
  await until(() => ann.service.state().here.includes(bob.key));
  return { world, ann, bob };
}

describe('the code of a friend', () => {
  it('names a player and is read back', async () => {
    const ann = await new App(new World(), 'An @ nhà').create();
    const code = friendCode(ann.service.state().account!);
    expect(readFriendCode(`  ${code}\n`)).toEqual({ player: ann.key, name: 'An @ nhà' });
    for (const wrong of ['', 'An', '@', `An@${ann.key.slice(1)}`, `An@${ann.key}x`, ann.key])
      expect(readFriendCode(wrong)).toBeNull();
  });
});

describe('the list of friends', () => {
  it('is kept with the account, and in its backup', async () => {
    const world = new World();
    const [ann, bob] = [await new App(world, 'An').create(), await new App(world, 'Bình').create()];
    expect(await befriend(ann, ann)).toBe('that is your own code');
    expect(await say(ann, { type: 'friend', player: 'nobody', name: 'x', friend: true })).toBe('not a friend code');
    expect(await befriend(ann, bob)).toBe('ok');
    expect(ann.service.state().friends).toMatchObject([{ player: bob.key, name: 'Bình' }]);
    const saved = await ann.service.command({ type: 'backup', password: 'sesame' });
    ann.boot();
    await ann.service.command({ type: 'state' });
    expect(names(ann.service.state().friends)).toEqual(['Bình']);
    expect(await befriend(ann, bob, false)).toBe('ok');
    expect(ann.service.state().friends).toEqual([]);

    const elsewhere = new App(world, 'An');
    expect(await say(elsewhere, { type: 'restore', text: saved.ok ? saved.text! : '', password: 'sesame' })).toBe('ok');
    expect(names(elsewhere.service.state().friends)).toEqual(['Bình']);
  });

  it('loses who is blocked', async () => {
    const { ann, bob } = await twoFriends();
    await invite(bob, ann);
    await until(() => ann.service.state().invites.length > 0);
    await say(ann, { type: 'block', player: bob.key, name: 'Bình', blocked: true });
    expect(ann.service.state()).toMatchObject({ friends: [], invites: [], blocked: [{ name: 'Bình' }] });
  });

  it('is told to the other player, who may do the same', async () => {
    const world = new World();
    const [ann, bob] = [await new App(world, 'An').create(), await new App(world, 'Bình').create()];
    await ann.watch();
    await bob.watch();
    await until(() => ann.service.state().here.includes(bob.key));
    await befriend(ann, bob);
    await until(() => bob.service.state().greetings.length > 0);
    expect(bob.service.state()).toMatchObject({ greetings: [{ player: ann.key, name: 'An' }], friends: [] });
    await befriend(bob, ann);
    await pass(5 * SECOND);
    expect(bob.service.state()).toMatchObject({ greetings: [], friends: [{ name: 'An' }] });
    // Ann has Bình already: nothing to say.
    expect(ann.service.state().greetings).toEqual([]);
  });

  it('shows no more greetings than fit, and none that was put away', async () => {
    const world = new World();
    const bob = await new App(world, 'Bình').create();
    await bob.watch();
    for (let index = 0; index < MAX_GREETINGS + 2; index += 1) {
      const fan = await new App(world, `Fan ${index}`).create();
      await fan.watch();
      await until(() => fan.service.state().here.includes(bob.key));
      await befriend(fan, bob);
      await pass(SECOND);
    }
    const { greetings } = bob.service.state();
    expect(greetings.length).toBe(MAX_GREETINGS);
    await say(bob, { type: 'dismiss', player: greetings[0].player });
    expect(names(bob.service.state().greetings)).not.toContain(greetings[0].name);
  });
});

describe('an invitation into a room', () => {
  it('reaches a friend, who gets the way into the room', async () => {
    const { world, ann, bob } = await twoFriends();
    expect(await invite(ann, bob)).toBe('ok');
    expect(step(ann)).toBe('sent');
    await until(() => step(ann) === 'shown');
    const [asked] = bob.service.state().invites;
    expect(asked).toMatchObject({ from: { player: ann.key, name: 'An' }, code: ROOM, variant: 'duck' });
    expect(await bob.service.command({ type: 'invite-answer', id: asked.id, accept: true })).toMatchObject({
      ok: true,
      text: ROOM,
    });
    expect(bob.service.state().invites).toEqual([]);
    await until(() => step(ann) === 'coming');
    // Nobody at the brokers can read the way into the room, nor who asked whom.
    expect(world.overheard([ROOM, 'An', 'Bình', 'duck'])).toEqual([]);
  });

  it('works though the brokers lose and repeat messages', async () => {
    const { world, ann, bob } = await twoFriends();
    world.loss = 0.35;
    world.copies = 2;
    await invite(ann, bob);
    await until(() => step(ann) === 'shown');
    expect(bob.service.state().invites.length).toBe(1);
  });

  it('may be declined, taken back, or left to lapse', async () => {
    const { ann, bob } = await twoFriends();
    await invite(ann, bob);
    await until(() => step(ann) === 'shown');
    const [asked] = bob.service.state().invites;
    expect(await bob.service.command({ type: 'invite-answer', id: asked.id, accept: false })).toMatchObject({
      ok: true,
    });
    await until(() => step(ann) === 'declined');

    await invite(ann, bob);
    await until(() => step(ann) === 'shown');
    await say(ann, { type: 'uninvite' });
    await until(() => bob.service.state().invites.length === 0);
    expect(ann.service.state().invited).toEqual([]);

    await invite(ann, bob);
    await until(() => step(ann) === 'shown');
    await pass(INVITE_MS + SECOND);
    expect(bob.service.state().invites).toEqual([]);
    expect(step(ann)).toBe('away');
    expect(await say(bob, { type: 'invite-answer', id: asked.id, accept: true })).toBe('the invitation is over');
  });

  it('shows once for one friend: a later one takes the place of the first', async () => {
    const { ann, bob } = await twoFriends();
    await invite(ann, bob);
    await until(() => step(ann) === 'shown');
    await invite(ann, bob, 'WXYZ67', '');
    await until(() => step(ann) === 'shown');
    expect(bob.service.state().invites).toMatchObject([{ code: 'WXYZ67', variant: '' }]);
    expect(ann.service.state().invited.length).toBe(1);
  });

  it('is not shown when it comes from a stranger', async () => {
    const { ann, bob } = await twoFriends(false);
    await invite(ann, bob);
    await until(() => step(ann) === 'stranger');
    expect(bob.service.state().invites).toEqual([]);
  });

  it('goes only to a friend who is there, and into a room that can be', async () => {
    const { ann, bob } = await twoFriends();
    expect(await invite(ann, bob, 'nothing')).toBe('no such room');
    expect(await invite(ann, bob, ROOM, 'Not a variant!')).toBe('no such room');
    bob.offline = true;
    await invite(ann, bob);
    await pass(HEARD_WITHIN_MS + SECOND);
    expect(step(ann)).toBe('away');
    await befriend(ann, bob, false);
    expect(await invite(ann, bob)).toBe('not a friend');
  });

  it('cannot be made up, nor passed on by whoever it was sent to', async () => {
    const { world, ann, bob } = await twoFriends();
    const eve = await new App(world, 'Eve').create();
    // Bob knows Eve too: she may ask him in, but not in the name of Ann.
    await befriend(bob, eve);
    const door = (app: App): string =>
      (
        JSON.parse(world.traffic.findLast(({ topic, text }) => topic === HERE && text.includes(app.key))!.text) as {
          k: string;
        }
      ).k;
    const to = door(bob);
    const knock = (change: Record<string, unknown>, signer = eve, extra: Record<string, unknown> = {}): void => {
      const meeting = newMeeting();
      const note = {
        t: 'invite',
        player: eve.key,
        m: newMatchId(),
        code: ROOM,
        variant: '',
        name: 'Eve',
        to,
        ...change,
      };
      const sealed = sealFor(meeting, to, { ...note, sig: sign(signer.service.book.me!, 'invite', note), ...extra });
      world.publish(`fogchess/ladder/v1/to/${to}`, JSON.stringify({ f: meeting.publicKey, b: sealed }), false);
    };
    knock({ player: ann.key, name: 'An' });
    // Signed by Ann, for another door.
    knock({ player: ann.key, name: 'An', to: door(ann) }, ann);
    knock({}, eve, { code: 'ZZZ999' });
    knock({ code: 'nothing' });
    knock({ variant: '<b>' });
    knock({ name: ' Eve\n' });
    knock({ name: 5 });
    knock({ m: 'x' });
    knock({}, eve, { sig: null });
    await pass(3 * SECOND);
    expect(bob.service.state().invites).toEqual([]);
    knock({});
    await pass(3 * SECOND);
    expect(bob.service.state().invites).toMatchObject([{ from: { name: 'Eve' }, code: ROOM }]);
  });
});
