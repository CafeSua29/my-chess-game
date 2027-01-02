import { describe, expect, it } from 'vitest';
import type { GameRecord } from '../../shared/lib/progress';
import { NO_FILTER, dayStreak, filterGames, longestWinStreak, seatOf, strongestWin } from './stats';

const NOON = new Date(2027, 0, 2, 12).getTime();
const DAY = 24 * 60 * 60 * 1000;

function game(patch: Partial<GameRecord> = {}): GameRecord {
  return {
    at: NOON,
    game: 'chess',
    title: 'Cờ vua',
    opponent: 'bot',
    bot: 'alphabeta',
    level: 2,
    color: 'White',
    result: 'win',
    reason: 'checkmate',
    turns: 60,
    rated: true,
    ...patch,
  };
}

describe('the statistics of the games kept', () => {
  it('lists the games that pass every part of the filter', () => {
    const games = [
      game(),
      game({ game: 'xiangqi', color: 'Black', result: 'loss' }),
      game({ opponent: 'online', bot: undefined, level: undefined, color: 'Red', result: 'draw' }),
    ];
    expect(filterGames(games, NO_FILTER)).toHaveLength(3);
    expect(filterGames(games, { ...NO_FILTER, game: 'xiangqi' })).toEqual([games[1]]);
    expect(filterGames(games, { ...NO_FILTER, result: 'win', seat: 'first' })).toEqual([games[0]]);
    expect(filterGames(games, { ...NO_FILTER, opponent: 'online' })).toEqual([games[2]]);
    expect(filterGames(games, { ...NO_FILTER, seat: 'second', result: 'win' })).toEqual([]);
    expect(games.map(seatOf)).toEqual(['first', 'second', 'other']);
  });

  it('finds the longest run of wins against bots', () => {
    const results = ['win', 'loss', 'win', 'win', 'win', 'draw', 'win'] as const;
    const games = results.map((result) => game({ result }));
    expect(longestWinStreak(games)).toBe(3);
    // A game online neither adds to the run nor ends it.
    games.splice(3, 0, game({ opponent: 'online', result: 'loss' }));
    expect(longestWinStreak(games)).toBe(3);
    expect(longestWinStreak([])).toBe(0);
  });

  it('names the win over the strongest level', () => {
    const games = [
      game({ level: 1 }),
      game({ level: 5, result: 'loss' }),
      game({ level: 3 }),
      game({ bot: 'nobody', level: 4 }),
    ];
    expect(strongestWin(games)).toEqual({ game: games[2], rating: 1600 });
    expect(strongestWin([game({ result: 'draw' })])).toBeNull();
  });

  it('counts the days played in a row', () => {
    const games = [game({ at: NOON - DAY }), game({ at: NOON - 2 * DAY }), game({ at: NOON - 4 * DAY })];
    // Nothing yet today: the run still stands.
    expect(dayStreak(games, NOON)).toBe(2);
    expect(dayStreak([game(), ...games], NOON)).toBe(3);
    expect(dayStreak(games, NOON + DAY)).toBe(0);
    expect(dayStreak([], NOON)).toBe(0);
  });
});
