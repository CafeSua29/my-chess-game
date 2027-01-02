import { describe, expect, it } from 'vitest';
import {
  LADDERS,
  NEW_STANDING,
  TEMPOS,
  canonical,
  cleanName,
  expected,
  isStanding,
  parseWant,
  rated,
  readJson,
  wantId,
  isSeasonRecord,
  seasonBefore,
  seasonOf,
  seasonSpan,
} from './ladder';

const player = (rating: number, rd: number) => ({ ...NEW_STANDING, rating, rd });

describe('ratings', () => {
  it('follows Glicko, one game at a time', () => {
    // The first game of Glickman's own example: 1500 (RD 200) beats 1400 (RD 30).
    expect(expected(player(1500, 200), player(1400, 30))).toBeCloseTo(0.639, 3);
    // By hand: q²g²E(1−E) = 7.571e-6, so RD = 1/√(1/200² + that) = 175.2 and the rating rises by 63.4.
    expect(rated(player(1500, 200), player(1400, 30), 1)).toEqual({ rating: 1563, rd: 175 });
  });

  it('moves a new player far and a settled one little, and never past the limits', () => {
    const won = rated(NEW_STANDING, NEW_STANDING, 1);
    const lost = rated(NEW_STANDING, NEW_STANDING, 0);
    expect(won.rating - 1200).toBe(1200 - lost.rating);
    expect(won.rating).toBeGreaterThan(1330);
    expect(won.rd).toBeLessThan(350);
    expect(rated(NEW_STANDING, NEW_STANDING, 0.5).rating).toBe(1200);
    const settled = rated(player(1800, 60), player(1800, 60), 1);
    expect(settled.rating - 1800).toBeLessThan(15);
    expect(settled.rd).toBe(60);
    expect(rated(player(100, 350), player(4000, 60), 0).rating).toBe(100);
  });

  it('gives standings that pass its own check', () => {
    let standing = NEW_STANDING;
    for (let game = 0; game < 200; game += 1) {
      standing = {
        ...rated(standing, player(1200 + (game % 7) * 90, 60 + (game % 5) * 50), game % 3 === 0 ? 0 : 1),
        games: game + 1,
        last: 'a'.repeat(64),
      };
      expect(isStanding(standing)).toBe(true);
    }
    expect(isStanding({ ...standing, rating: 1500.5 })).toBe(false);
    expect(isStanding({ ...NEW_STANDING, last: 'a'.repeat(64) })).toBe(false);
  });
});

describe('what is looked for', () => {
  it('names a ladder and a tempo, and nothing else', () => {
    for (const ladder of LADDERS)
      for (const tempo of TEMPOS) expect(parseWant(wantId(ladder.id, tempo.id))).toEqual({ ladder, tempo });
    for (const want of ['', 'fog', 'fog:', 'fog:1+0', 'chess:10+5', 'fog:10+5:x']) expect(parseWant(want)).toBeNull();
  });
});

describe('texts of strangers', () => {
  it('are read only when they nest no deeper than ours', () => {
    expect(readJson('{"a":[1,"]]\\"[["]}')).toEqual({ a: [1, ']]"[['] });
    expect(readJson('{')).toBeUndefined();
    expect(readJson('['.repeat(16) + ']'.repeat(16))).toBeDefined();
    expect(readJson('['.repeat(17) + ']'.repeat(17))).toBeUndefined();
    expect(readJson('['.repeat(100_000))).toBeUndefined();
  });

  it('writes the same text for the same value', () => {
    expect(canonical({ b: 1, a: [1, { d: 'x', c: null }], e: undefined })).toBe('{"a":[1,{"c":null,"d":"x"}],"b":1}');
    expect(canonical({ a: 1, b: 2 })).toBe(canonical({ b: 2, a: 1 }));
  });

  it('shows a name on one line without marks that turn or hide text', () => {
    expect(cleanName('  Bảo   Phan\n')).toBe('Bảo Phan');
    expect(cleanName('a\u202eb\u200bc\u0000')).toBe('abc');
    expect(cleanName('x'.repeat(100))).toHaveLength(24);
    expect([...cleanName('♟'.repeat(40))]).toHaveLength(24);
    expect(cleanName('\u200b \n')).toBe('');
  });
});

describe('seasons', () => {
  it('are the quarters of the year, by the clock of Greenwich', () => {
    expect(seasonOf(Date.UTC(2026, 0, 1))).toBe('2026-1');
    expect(seasonOf(Date.UTC(2026, 2, 31, 23, 59, 59, 999))).toBe('2026-1');
    expect(seasonOf(Date.UTC(2026, 3, 1))).toBe('2026-2');
    expect(seasonOf(Date.UTC(2026, 11, 24))).toBe('2026-4');
    expect(seasonSpan('2026-4')).toEqual({ start: Date.UTC(2026, 9, 1), end: Date.UTC(2027, 0, 1) });
    expect(seasonBefore('2026-1')).toBe('2025-4');
    expect(seasonBefore('2026-4')).toBe('2026-3');
    for (const wrong of ['', '2026', '2026-0', '2026-5', '2026-10', 'x2026-1']) expect(seasonSpan(wrong)).toBeNull();
    // They follow one another without a gap.
    let season = '2024-1';
    for (let index = 0; index < 12; index += 1) {
      const next = seasonOf(seasonSpan(season)!.end);
      expect(seasonBefore(next)).toBe(season);
      expect(next > season).toBe(true);
      season = next;
    }
  });

  it('are read only when the numbers agree', () => {
    const record = { season: '2026-4', games: 3, wins: 1, draws: 1, losses: 1, from: 1200, to: 1210, best: 1290 };
    expect(isSeasonRecord(record)).toBe(true);
    for (const change of [
      { season: '2026-9' },
      { games: 4 },
      { games: 0, wins: 0, draws: 0, losses: 0 },
      { wins: -1, losses: 3 },
      { best: 9999 },
      { to: 1210.5 },
      { from: '1200' },
    ]) {
      expect(isSeasonRecord({ ...record, ...change })).toBe(false);
    }
    expect(isSeasonRecord(null)).toBe(false);
  });
});
