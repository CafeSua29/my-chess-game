import fs from 'node:fs';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import { LADDERS, NEW_STANDING, TAIL, canonical, isCard, seasonSpan } from '../../shared/ladder';
import { Book } from './book';
import { exportKey, importKey, newAccount, newMeeting, openFrom, sealFor, sign, tagOf, verify } from './keys';
import { cardHolds, signCard, standingIn } from './proof';
import { box, contractOf, memoryStore, person, play, playFrom, startOf } from './testing';

describe('keys', () => {
  it('signs for one purpose only', () => {
    const account = newAccount();
    const signature = sign(account, 'contract', { a: 1 });
    expect(verify(account.player, 'contract', { a: 1 }, signature)).toBe(true);
    expect(verify(account.player, 'result', { a: 1 }, signature)).toBe(false);
    expect(verify(account.player, 'contract', { a: 2 }, signature)).toBe(false);
    expect(verify(newAccount().player, 'contract', { a: 1 }, signature)).toBe(false);
    expect(verify('nonsense', 'contract', { a: 1 }, signature)).toBe(false);
    expect(importKey(exportKey(account)).player).toBe(account.player);
    expect(tagOf(account.player)).toMatch(/^[2-9A-HJ-NP-Z]{6}$/);
  });

  it('seals a message for one search, from one other', () => {
    const [ann, bob, eve] = [newMeeting(), newMeeting(), newMeeting()];
    const text = sealFor(ann, bob.publicKey, { hello: 'Bob' });
    expect(openFrom(bob, ann.publicKey, text)).toEqual({ hello: 'Bob' });
    expect(openFrom(eve, ann.publicKey, text)).toBeNull();
    expect(openFrom(bob, eve.publicKey, text)).toBeNull();
    // Sent back to where it came from, it does not open either.
    expect(openFrom(ann, bob.publicKey, text)).toBeNull();
    expect(openFrom(bob, ann.publicKey, `${text.slice(0, -4)}AAAA`)).toBeNull();
  });
});

describe('the account', () => {
  it('comes back from its file, and not on another computer', async () => {
    const { book, accounts } = await person('  An\u202e  Nhiên ');
    expect(book.name).toBe('An Nhiên');
    const again = new Book(accounts, memoryStore(), box());
    await again.load();
    expect(again.me?.player).toBe(book.me?.player);
    expect(again.locked).toBe(false);
    const elsewhere = new Book(accounts, memoryStore(), box('B'));
    await elsewhere.load();
    expect(elsewhere.me).toBeNull();
    expect(elsewhere.locked).toBe(true);
    await expect(elsewhere.create('An')).rejects.toThrow('there is an account already');
  });

  it('goes to another computer as a text sealed with a password', async () => {
    const [ann, bob] = [await person('An'), await person('Bình')];
    for (let game = 0; game < 7; game += 1) play(ann.book, bob.book, game % 2 ? 'draw' : 'white');
    await expect(ann.book.backup('12345')).rejects.toThrow('the password is too short');
    const text = await ann.book.backup('mật khẩu');
    expect(text).toMatch(/^FOGCHESS1\.[A-Za-z0-9_-]+$/);

    const elsewhere = new Book(memoryStore(), memoryStore(), box('B'));
    await expect(elsewhere.restore(text, 'mật khẩu sai')).rejects.toThrow('wrong password');
    await expect(elsewhere.restore('FOGCHESS1.AAAA', 'mật khẩu')).rejects.toThrow('not a backup');
    await elsewhere.restore(`  ${text.slice(0, 40)}\n${text.slice(40)}`, 'mật khẩu');
    expect(elsewhere.me?.player).toBe(ann.book.me?.player);
    expect(elsewhere.standing('standard')).toEqual(ann.book.standing('standard'));
    // Enough games come along to prove the rating to others.
    expect(bob.book.judge(elsewhere.card('standard'))).toBe('good');
  });

  it('takes the newer games of a backup into an account that is here already', async () => {
    const [ann, bob] = [await person('An'), await person('Bình')];
    play(ann.book, bob.book, 'white');
    const old = await ann.book.backup('password');
    play(ann.book, bob.book, 'white');
    const newer = await ann.book.backup('password');
    const standing = ann.book.standing('standard');

    const other = new Book(memoryStore(), memoryStore(), box('B'));
    await other.restore(old, 'password');
    await other.restore(newer, 'password');
    expect(other.standing('standard')).toEqual(standing);
    expect(other.pastGames()).toHaveLength(2);
  });

  // On its own: a key is made from the password on purpose slowly, once for each backup and restore.
  it('loses nothing to an older backup, nor to that of somebody else', async () => {
    const [ann, bob] = [await person('An'), await person('Bình')];
    play(ann.book, bob.book, 'white');
    const old = await ann.book.backup('password');
    play(ann.book, bob.book, 'white');
    const standing = ann.book.standing('standard');
    await ann.book.restore(old, 'password');
    expect(ann.book.standing('standard')).toEqual(standing);
    expect(ann.book.pastGames()).toHaveLength(2);
    await expect(bob.book.restore(old, 'password')).rejects.toThrow('there is an account already');
  });

  it('does not believe a file whose rating was written by hand', async () => {
    const [ann, bob] = [await person('An'), await person('Bình')];
    play(ann.book, bob.book, 'white');
    const saved = JSON.parse(JSON.stringify(ann.accounts.value)) as {
      chains: Record<string, { standing: { rating: number } }>;
    };
    saved.chains.standard.standing.rating = 2800;
    const book = new Book(memoryStore(saved), memoryStore(), box());
    await book.load();
    expect(book.standing('standard')).toEqual(NEW_STANDING);
  });
});

describe('cards', () => {
  it('prove a rating by the games that led to it', async () => {
    const [ann, bob, cat] = [await person('An'), await person('Bình'), await person('Chi')];
    expect(cat.book.judge(ann.book.card('standard'))).toBe('good');
    for (let game = 0; game < TAIL + 3; game += 1) {
      play(game % 2 ? ann.book : bob.book, game % 2 ? bob.book : ann.book, game % 3 ? 'white' : 'draw');
      const card = JSON.parse(JSON.stringify(ann.book.card('standard'))) as unknown;
      expect(isCard(card)).toBe(true);
      expect(cat.book.judge(card)).toBe('good');
    }
    expect(ann.book.card('standard').tail).toHaveLength(TAIL);
    // Each ladder has a rating of its own.
    expect(ann.book.standing('fog')).toEqual(NEW_STANDING);
  });

  it('cannot be made better than they are', async () => {
    const [ann, bob, cat] = [await person('An'), await person('Bình'), await person('Chi')];
    for (let game = 0; game < 3; game += 1) play(ann.book, bob.book, 'black');
    const { sig: _sig, ...honest } = ann.book.card('standard');
    const account = ann.book.me!;
    const forged = [
      { ...honest, standing: { ...honest.standing, rating: honest.standing.rating + 300 } },
      // The lost games left out.
      { ...honest, standing: NEW_STANDING, tail: [honest.tail[0]] },
      { ...honest, standing: { ...honest.standing, games: 2 }, tail: honest.tail.slice(0, 2) },
      // A result turned round, which the other player never signed.
      { ...honest, tail: honest.tail.map((game) => ({ ...game, result: 'white' as const })) },
      // Two games in the wrong order.
      { ...honest, tail: [honest.tail[1], honest.tail[0], honest.tail[2]] },
    ];
    for (const card of forged) expect(cardHolds(signCard(account, card))).toBe(false);
    expect(cardHolds(signCard(bob.book.me!, honest))).toBe(false);
    expect(cat.book.judge({ ...ann.book.card('standard'), name: 'Khác' })).toBe('invalid');
    expect(cat.book.judge(null)).toBe('invalid');
  });

  it('that leave out games somebody saw are refused', async () => {
    const [ann, bob, cat] = [await person('An'), await person('Bình'), await person('Chi')];
    play(ann.book, bob.book, 'white');
    // The files of the profile are copied and put back after a loss.
    const copy = JSON.parse(JSON.stringify(ann.accounts.value)) as unknown;
    const before = ann.book.card('standard');
    play(ann.book, bob.book, 'black');
    expect(cat.book.judge(ann.book.card('standard'))).toBe('good');
    expect(cat.book.judge(before)).toBe('old');
    const back = new Book(memoryStore(copy), memoryStore(), box());
    await back.load();
    play(back, bob.book, 'white');
    // As many games as before, but not the same ones; and then one more.
    expect(cat.book.judge(back.card('standard'))).toBe('old');
    play(back, bob.book, 'white');
    expect(cat.book.judge(back.card('standard'))).toBe('old');
    // It is still known after a restart.
    cat.book.savePlayers();
    const later = new Book(cat.accounts, cat.players, box());
    await later.load();
    expect(later.judge(before)).toBe('old');
    expect(later.judge(ann.book.card('standard'))).toBe('good');
  });

  it('bring back games an old backup does not know', async () => {
    const [ann, bob] = [await person('An'), await person('Bình')];
    play(ann.book, bob.book, 'white');
    const old = await ann.book.backup('password');
    play(ann.book, bob.book, 'black');
    const other = new Book(memoryStore(), memoryStore(), box('B'));
    await other.restore(old, 'password');
    expect(other.adopt(bob.book.card('standard'))).toBe(false);
    expect(other.adopt(ann.book.card('standard'))).toBe(true);
    expect(other.standing('standard')).toEqual(ann.book.standing('standard'));
    expect(other.adopt(ann.book.card('standard'))).toBe(false);
  });
});

describe('games', () => {
  it('count for both the same way, and are listed', async () => {
    const [ann, bob] = [await person('An'), await person('Bình')];
    play(ann.book, bob.book, 'white', 'fog');
    const [mine] = ann.book.pastGames();
    const [theirs] = bob.book.pastGames();
    expect(mine).toMatchObject({
      ladder: 'fog',
      side: 'white',
      result: 'win',
      before: 1200,
      opponentRating: 1200,
      opponent: { name: 'Bình' },
    });
    expect(theirs).toMatchObject({ side: 'black', result: 'loss', before: 1200 });
    expect(mine.after - 1200).toBe(1200 - theirs.after);
    expect(ann.book.standing('fog').last).toBe(bob.book.standing('fog').last);
  });

  it('left open are lost when the app starts again', async () => {
    const [ann, bob] = [await person('An'), await person('Bình')];
    const contract = contractOf(ann.book, bob.book);
    ann.book.begin({ contract, start: startOf(contract, ann.book.me!, bob.book.me!) });
    const again = new Book(ann.accounts, ann.players, box());
    await again.load();
    expect(again.settleOpen()).toMatchObject({ result: 'loss', reason: 'abandoned' });
    expect(again.settleOpen()).toBeNull();
    // The other one stayed: that is a win without the signature of who left.
    bob.book.begin({ contract, start: startOf(contract, ann.book.me!, bob.book.me!) });
    bob.book.finish('black', 'abandoned');
    expect(again.judge(bob.book.card('standard'))).toBe('good');
    // The signature may still come, and must be under the same result.
    const before = canonical(bob.book.card('standard').tail);
    bob.book.countersign(contract, again.card('standard').tail[0].end.white!);
    expect(canonical(bob.book.card('standard').tail)).not.toBe(before);
    expect(again.judge(bob.book.card('standard'))).toBe('good');
  });

  it('do not begin on a rating that is no longer true', async () => {
    const [ann, bob] = [await person('An'), await person('Bình')];
    const contract = contractOf(ann.book, bob.book);
    play(ann.book, bob.book, 'white');
    expect(() => ann.book.begin({ contract, start: startOf(contract, ann.book.me!, bob.book.me!) })).toThrow(
      'as it stands',
    );
  });

  it('knows whom the player does not want to meet', async () => {
    const [ann, bob] = [await person('An'), await person('Bình')];
    const { player } = bob.book.me!;
    ann.book.block(player, 'Bình', true);
    ann.book.block(player, 'Bình', true);
    expect(ann.book.blocked).toEqual([{ player, name: 'Bình', tag: tagOf(player) }]);
    expect(ann.book.isBlocked(player)).toBe(true);
    ann.book.block(player, '', false);
    expect(ann.book.blocked).toEqual([]);
  });
});

describe('seasons', () => {
  const at = (season: string): number => seasonSpan(season)!.start;

  it('are counted one by one, and the rating goes on', async () => {
    const [ann, bob] = [await person('An'), await person('Bình')];
    playFrom(at('2025-3'));
    for (const result of ['white', 'white', 'black'] as const) play(ann.book, bob.book, result);
    const then = ann.book.standing('standard').rating;
    playFrom(at('2025-4'));
    for (const result of ['draw', 'white'] as const) play(ann.book, bob.book, result);
    play(ann.book, bob.book, 'white', 'fog');
    const [now, last, ...rest] = ann.book.seasons().filter((record) => record.ladder === 'standard');
    expect(rest).toEqual([]);
    expect(last).toMatchObject({ season: '2025-3', games: 3, wins: 2, draws: 0, losses: 1, from: 1200, to: then });
    expect(last.best).toBeGreaterThan(last.to);
    expect(now).toMatchObject({
      season: '2025-4',
      games: 2,
      wins: 1,
      draws: 1,
      losses: 0,
      from: then,
      to: ann.book.standing('standard').rating,
    });
    // The newest first, and in it the kind played most.
    expect(ann.book.seasons().map((record) => `${record.season} ${record.ladder}`)).toEqual([
      '2025-4 standard',
      '2025-4 fog',
      '2025-3 standard',
    ]);
    expect(bob.book.seasons().at(-1)).toMatchObject({ season: '2025-3', wins: 1, losses: 2 });

    // They come back from the file; one from before there were seasons is worked out from its games.
    const again = new Book(ann.accounts, memoryStore(), box());
    await again.load();
    expect(again.seasons()).toEqual(ann.book.seasons());
    const saved = ann.accounts.value as { chains: Record<string, { seasons?: unknown }> };
    for (const chain of Object.values(saved.chains)) delete chain.seasons;
    const older = new Book(ann.accounts, memoryStore(), box());
    await older.load();
    expect(older.seasons()).toEqual(ann.book.seasons());
    // A backup brings them along, though it carries the last few games only.
    const elsewhere = new Book(memoryStore(), memoryStore(), box('B'));
    playFrom(at('2026-1'));
    for (let game = 0; game < 7; game += 1) play(ann.book, bob.book, 'white');
    await elsewhere.restore(await ann.book.backup('mật khẩu'), 'mật khẩu');
    expect(elsewhere.seasons()).toEqual(ann.book.seasons());
    expect(elsewhere.seasons()[0]).toMatchObject({ season: '2026-1', games: 7, wins: 7 });
  });

  it('are told by the last games of a card, as long as it reaches back', async () => {
    const [ann, bob] = [await person('An', () => at('2025-4') + 1000), await person('Bình')];
    const { player } = ann.book.me!;
    playFrom(at('2025-3'));
    play(ann.book, bob.book, 'white');
    const end = ann.book.standing('standard');
    const told = (season: string) => {
      const card = ann.book.card('standard');
      return standingIn(player, card.tail, card.standing, season);
    };
    expect(told('2025-3')).toMatchObject({ standing: end, games: [{}] });
    expect(told('2025-4')).toBeNull();
    playFrom(at('2025-4'));
    for (let game = 1; game < TAIL; game += 1) play(ann.book, bob.book, 'black');
    expect(told('2025-3')!.standing).toEqual(end);
    expect(told('2025-4')!.games).toHaveLength(TAIL - 1);
    expect(told('2025-4')!.standing).toEqual(ann.book.standing('standard'));

    // Somebody who saw a card of then still knows it, though the new one has left it behind.
    const eve = await person('Eve', () => at('2025-4') + 1000);
    const before = ann.book.card('standard');
    eve.book.keepCard(before);
    play(ann.book, bob.book, 'black');
    expect(told('2025-3')).toBeNull();
    eve.book.keepCard(ann.book.card('standard'));
    expect(eve.book.cardsOf('standard').map((card) => card.standing.games)).toEqual([TAIL + 1]);
    expect(eve.book.finalsOf('standard')).toEqual([before]);
    eve.book.savePlayers();
    const again = new Book(memoryStore(), eve.players, box(), () => at('2025-4') + 1000);
    await again.load();
    expect(again.finalsOf('standard')).toEqual([before]);
    // Two seasons on it is of no use any more.
    const later = new Book(memoryStore(), eve.players, box(), () => at('2026-1') + 1000);
    await later.load();
    expect(later.finalsOf('standard').map((card) => card.standing.games)).toEqual([TAIL + 1]);
  });
});

describe('the ladders', () => {
  it('are variants of the catalog that draw nothing from a seed', () => {
    // The app that opens the room knows the seed, and with it whatever was drawn.
    const folder = path.resolve(__dirname, '../../../../data/variants');
    for (const { variant } of LADDERS) {
      expect(fs.readFileSync(path.join(folder, `${variant}.toml`), 'utf8')).not.toMatch(/^\[+(scatter|draw|random)/m);
    }
  });
});
