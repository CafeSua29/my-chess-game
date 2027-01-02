import { describe, expect, it } from 'vitest';
import type { LibraryHead, OpeningInfo } from '../../../../shared/protocol/index';
import { filterGames, NO_FILTER } from './gameStats';
import { shelfHeads, shelfIndex } from './shelf';

const mv = (traditional: string) => ({
  mv: { from: { file: 0, rank: 0 }, to: { file: 0, rank: 1 } },
  notation: traditional,
  traditional,
});
const CANNON = {
  id: 'cannon',
  variant: 'xiangqi',
  name: 'Pháo đầu',
  name_en: 'Cannon',
  about: '',
  about_en: '',
  moves: [mv('P2-5')],
  mirrored: [mv('P8-5')],
} as OpeningInfo;

const shipped = (change: Partial<LibraryHead>): LibraryHead => ({
  white: 'Hồ Vinh Hoa (Hu Ronghua)',
  black: 'Lữ Khâm (Lv Qin)',
  event: 'Chinese National Champion 1985',
  date: '1985.??.??',
  result: '1-0',
  moves: 61,
  start: 'P8-5 M8.7 M2.3',
  ...change,
});

describe('the games shipped with the app', () => {
  it('are shown as the games of the player are, and found the same way', () => {
    const heads = shelfHeads(
      [shipped({}), shipped({ white: '', black: '', result: '*', date: '', start: 'T3.5 P8-5' })],
      'xiangqi',
      [CANNON],
      'Ván không tên',
    );
    expect(heads[0]).toMatchObject({
      kind: 'game',
      name: 'Hồ Vinh Hoa (Hu Ronghua) – Lữ Khâm (Lv Qin)',
      result: '1-0',
      date: '1985',
      moves: 61,
      opening: 'cannon',
    });
    // Without players the event names the game; an unfinished game has no result, and its opening no name.
    expect(heads[1]).toMatchObject({ name: 'Chinese National Champion 1985', result: '', date: '', opening: '' });
    const found = filterGames(heads, { ...NO_FILTER, player: 'hu ronghua', opponent: 'lu kham', from: '1985' });
    expect(found).toEqual([heads[0]]);
  });

  it('are found by the rating of their players where the records tell it', () => {
    const chess = { white: 'Carlsen, Magnus', black: 'Le, Quang Liem', start: 'e4 e5' };
    const heads = shelfHeads(
      [
        shipped({ ...chess, white_elo: 2840, black_elo: 2740 }),
        shipped({ ...chess, white_elo: 2840 }),
        shipped({ ...chess, white_elo: 2650, black_elo: 2700 }),
      ],
      'standard',
      [],
      '',
    );
    // Both players count: the lower rating is that of the game, and a game with one rating has none.
    expect(heads.map((head) => head.elo)).toEqual([2740, undefined, 2650]);
    expect(filterGames(heads, { ...NO_FILTER, elo: '2700' })).toEqual([heads[0]]);
    expect(filterGames(heads, { ...NO_FILTER, elo: '26' })).toEqual(heads);
  });

  it('are told from the games of the player by their id', () => {
    const [head] = shelfHeads([shipped({})], 'xiangqi', [], '');
    expect(shelfIndex(head.id)).toBe(0);
    expect(shelfIndex(crypto.randomUUID())).toBeNull();
  });
});
