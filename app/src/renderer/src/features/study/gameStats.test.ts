import { describe, expect, it } from 'vitest';
import type { OpeningInfo } from '../../../../shared/protocol/index';
import { NO_FILTER, filterCount, filterGames, libraryStats, scorePercent, withOpening, yearOf } from './gameStats';
import { type StudyDoc, type StudyHead, headOf } from '../../shared/lib/study';

const game = (white: string, black: string, result: string, date = '', opening = '', event = ''): StudyHead => ({
  id: `${white}${black}${result}${date}`,
  kind: 'game',
  name: `${white} – ${black}`,
  variant: 'xiangqi',
  moves: 80,
  result,
  date,
  event,
  updated: 0,
  white,
  black,
  opening,
});
const GAMES = [
  game('Dương Quan Lân', 'Lý Nghĩa Đình', '1-0', '1956.12.17', 'cannon', 'Giải vô địch toàn quốc 1956'),
  game('Lý Nghĩa Đình', 'Dương Quan Lân', '1/2-1/2', '1957-01-02', 'cannon', 'Giải Ngũ Dương 1957'),
  game('Hồ Vinh Hoa', 'Dương Quan Lân', '1-0', '1960', 'elephant'),
  game('Hồ Vinh Hoa', 'Lý Nghĩa Đình', '*', '', ''),
];

describe('the library', () => {
  it('finds games by who played, with what, when and how they ended', () => {
    const found = (change: Partial<typeof NO_FILTER>): number[] =>
      filterGames(GAMES, { ...NO_FILTER, ...change }).map((head) => GAMES.indexOf(head));
    expect(found({})).toEqual([0, 1, 2, 3]);
    expect(found({ player: 'duong lan' })).toEqual([0, 1, 2]);
    expect(found({ player: 'duong', side: 'White' })).toEqual([0]);
    expect(found({ player: 'duong', side: 'Black', opponent: 'ho vinh' })).toEqual([2]);
    expect(found({ opponent: 'hoa' })).toEqual([2, 3]);
    expect(found({ result: '1-0' })).toEqual([0, 2]);
    expect(found({ from: '1957' })).toEqual([1, 2]);
    expect(found({ from: '1956', to: '1956' })).toEqual([0]);
    // Half a year is no year yet.
    expect(found({ from: '19' })).toEqual([0, 1, 2, 3]);
    expect(found({ opening: 'cannon', player: 'nghia' })).toEqual([0, 1]);
    expect(found({ event: 'ngu duong' })).toEqual([1]);
    expect(found({ event: 'giai' })).toEqual([0, 1]);
    expect(filterCount({ ...NO_FILTER, player: 'a', to: ' ' })).toBe(1);
  });

  it('counts them for the sides, or for the player that is asked for', () => {
    const all = libraryStats(GAMES, NO_FILTER);
    expect(all.sides).toEqual({ won: 2, drawn: 1, lost: 0 });
    expect(all.player).toBeNull();
    expect(all.openings).toEqual([
      { id: 'cannon', games: 2, score: { won: 1, drawn: 1, lost: 0 } },
      { id: 'elephant', games: 1, score: { won: 1, drawn: 0, lost: 0 } },
    ]);
    expect(all.players[0]).toEqual({ name: 'Dương Quan Lân', games: 3, score: { won: 1, drawn: 1, lost: 1 } });
    const filter = { ...NO_FILTER, player: 'Dương Quan Lân' };
    const own = libraryStats(filterGames(GAMES, filter), filter);
    expect(own.player).toEqual({
      all: { won: 1, drawn: 1, lost: 1 },
      White: { won: 1, drawn: 0, lost: 0 },
      Black: { won: 0, drawn: 1, lost: 1 },
    });
    expect(own.openings.find((entry) => entry.id === 'elephant')?.score).toEqual({ won: 0, drawn: 0, lost: 1 });
    expect(scorePercent(own.player?.all ?? { won: 0, drawn: 0, lost: 0 })).toBe(50);
    expect(scorePercent({ won: 0, drawn: 0, lost: 0 })).toBeNull();
    expect(libraryStats(GAMES, NO_FILTER, 1).players).toHaveLength(1);
    // Two who met more than once, whoever had the first side; the results are those of the first name.
    expect(all.pairs).toEqual([
      { first: 'Dương Quan Lân', second: 'Lý Nghĩa Đình', games: 2, score: { won: 1, drawn: 1, lost: 0 } },
    ]);
  });

  it('reads the year out of any way of writing a date', () => {
    expect(
      ['1956.12.17', '17/12/1956', '1956年12月', '????.??.??', '', '12345'].map((date) => yearOf({ date })),
    ).toEqual([1956, 1956, 1956, null, null, null]);
  });

  it('knows the opening of a game when it is kept', () => {
    const mv = (traditional: string) => ({
      mv: { from: { file: 0, rank: 0 }, to: { file: 0, rank: 1 } },
      notation: traditional,
      traditional,
    });
    const cannon = {
      id: 'cannon',
      variant: 'xiangqi',
      name: 'Pháo đầu',
      name_en: 'Cannon',
      about: '',
      about_en: '',
      moves: [mv('P2-5')],
      mirrored: [mv('P8-5')],
    } as OpeningInfo;
    const doc: StudyDoc = {
      id: '1',
      kind: 'game',
      name: 'x',
      variant: 'xiangqi',
      tags: [
        { name: 'White', value: 'A' },
        { name: 'Black', value: '?' },
      ],
      nodes: [{ mv: mv('P8-5') }, { parent: 0, mv: mv('M2.3') }],
      updated: 0,
    };
    expect(headOf(withOpening(doc, [cannon]))).toMatchObject({ white: 'A', black: '', opening: 'cannon' });
    expect(withOpening({ ...doc, fen: '9/9 w - - 0 1' }, [cannon]).opening).toBe('');
    expect(withOpening({ ...doc, kind: 'book' }, [cannon])).toEqual({ ...doc, kind: 'book' });
    // One kept by an older version does not know: the page finds it out.
    expect(headOf(doc).opening).toBeUndefined();
    // The first side is Red in the files of xiangqi, and White may be there without a name.
    for (const tags of [
      [{ name: 'Red', value: 'A' }],
      [
        { name: 'White', value: '?' },
        { name: 'Red', value: 'A' },
      ],
    ]) {
      expect(headOf({ ...doc, tags }).white).toBe('A');
    }
  });
});
