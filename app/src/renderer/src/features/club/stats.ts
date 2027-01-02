// What the statistics page works out from the games kept (roadmap 65): the games that pass a filter,
// the streaks, the best win.
import { type GameRecord, type GameResult, type OpponentKind, dayOf } from '../../shared/lib/progress';
import { opponentRating } from '../../shared/lib/personas';

/** Which games are listed; an empty field lets every game through. */
export interface GameFilter {
  game: string;
  result: GameResult | '';
  seat: Seat | '';
  opponent: OpponentKind | '';
}

export const NO_FILTER: GameFilter = { game: '', result: '', seat: '', opponent: '' };

/** Where the player sat: the side that moves first, the one that answers, or a third or fourth seat. */
export const SEATS = ['first', 'second', 'other'] as const;
export type Seat = (typeof SEATS)[number];

export function seatOf(game: GameRecord): Seat {
  return game.color === 'White' ? 'first' : game.color === 'Black' ? 'second' : 'other';
}

export function filterGames(games: readonly GameRecord[], filter: GameFilter): GameRecord[] {
  return games.filter(
    (game) =>
      (filter.game === '' || game.game === filter.game) &&
      (filter.result === '' || game.result === filter.result) &&
      (filter.seat === '' || seatOf(game) === filter.seat) &&
      (filter.opponent === '' || game.opponent === filter.opponent),
  );
}

/** Most wins in a row against bots among `games`, the latest first. */
export function longestWinStreak(games: readonly GameRecord[]): number {
  let best = 0;
  let run = 0;
  for (const game of games) {
    if (game.opponent !== 'bot') continue;
    run = game.result === 'win' ? run + 1 : 0;
    best = Math.max(best, run);
  }
  return best;
}

/** The win over the strongest level that has a measured rating, with that rating. */
export function strongestWin(games: readonly GameRecord[]): { game: GameRecord; rating: number } | null {
  let best: { game: GameRecord; rating: number } | null = null;
  for (const game of games) {
    if (game.result !== 'win' || game.bot === undefined) continue;
    const rating = opponentRating(game.bot, game.level, game.fog);
    if (rating !== null && rating > (best?.rating ?? 0)) best = { game, rating };
  }
  return best;
}

/** Days in a row with a finished game, up to the day of `at`; a day without one yet does not end it. */
export function dayStreak(games: readonly GameRecord[], at: number): number {
  const played = new Set(games.map((game) => dayOf(game.at)));
  const day = new Date(at);
  if (!played.has(dayOf(day.getTime()))) day.setDate(day.getDate() - 1);
  let streak = 0;
  while (played.has(dayOf(day.getTime()))) {
    streak += 1;
    day.setDate(day.getDate() - 1);
  }
  return streak;
}
