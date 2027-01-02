// Finding games in the library and counting them (roadmap 49). Everything is told from the heads of the
// games, so thousands of them need not be opened.
import type { OpeningInfo } from '../../../../shared/protocol/index';
import { type StudyDoc, type StudyHead, lineThrough, namedOpening } from '../../shared/lib/study';

export type GameResult = '1-0' | '0-1' | '1/2-1/2';

/** What the games shown have in common; what is empty does not matter. */
export interface GameFilter {
  /** Part of a name. */
  player: string;
  /** Which side that player has. */
  side: '' | 'White' | 'Black';
  /** Part of the name of the other one. */
  opponent: string;
  result: '' | GameResult;
  from: string;
  to: string;
  /** Id of a named opening. */
  opening: string;
  /** Part of the name of the event. */
  event: string;
  /** The rating both players have at least. */
  elo: string;
}

export const NO_FILTER: GameFilter = {
  player: '',
  side: '',
  opponent: '',
  result: '',
  from: '',
  to: '',
  opening: '',
  event: '',
  elo: '',
};

/** Wins of the first side, draws and wins of the other; for a player, its own wins and losses. */
export interface Score {
  won: number;
  drawn: number;
  lost: number;
}

const total = ({ won, drawn, lost }: Score): number => won + drawn + lost;

/** The points in percent; null without a finished game. */
export function scorePercent(score: Score): number | null {
  const count = total(score);
  return count === 0 ? null : Math.round((100 * (score.won + score.drawn / 2)) / count);
}

/** The names already compared: a library has tens of thousands of games of a few thousand players. */
const plainNames = new Map<string, string>();

/** A name as it is compared: without marks and capitals. */
export function plainName(value: string): string {
  let plain = plainNames.get(value);
  if (plain === undefined) {
    plain = value
      .normalize('NFD')
      .replace(/\p{M}/gu, '')
      .replaceAll('đ', 'd')
      .replaceAll('Đ', 'D')
      .toLowerCase()
      .replace(/\s+/g, ' ')
      .trim();
    plainNames.set(value, plain);
  }
  return plain;
}

/** The year a game was played in; null when it is not told. */
export function yearOf(head: Pick<StudyHead, 'date'>): number | null {
  const year = /(?:^|\D)(1[5-9]\d\d|20\d\d)(?:\D|$)/.exec(head.date)?.[1];
  return year ? Number(year) : null;
}

/** Whether `name` has every word of `wanted`. */
const isNamed = (name: string | undefined, wanted: string): boolean => {
  const all = plainName(name ?? '');
  return plainName(wanted)
    .split(' ')
    .every((word) => all.includes(word));
};

/** The side the player of `filter` has in a game: null when it is not one of its games. */
function sideOf(head: StudyHead, { player, side, opponent }: GameFilter): 'White' | 'Black' | null {
  const has = (own: string | undefined, other: string | undefined): boolean =>
    isNamed(own, player) && isNamed(other, opponent);
  if (side !== 'Black' && has(head.white, head.black)) return 'White';
  return side !== 'White' && has(head.black, head.white) ? 'Black' : null;
}

/** The games that fit `filter`. */
export function filterGames(heads: readonly StudyHead[], filter: GameFilter): StudyHead[] {
  const [from, to] = [filter.from, filter.to].map((text) => (/^\d{4}$/.test(text.trim()) ? Number(text) : null));
  const elo = /^\d{3,4}$/.test(filter.elo.trim()) ? Number(filter.elo) : null;
  return heads.filter((head) => {
    if (filter.result && head.result !== filter.result) return false;
    if (elo !== null && (head.elo ?? 0) < elo) return false;
    if (filter.opening && head.opening !== filter.opening) return false;
    if (!isNamed(head.event, filter.event)) return false;
    if (from !== null || to !== null) {
      const year = yearOf(head);
      if (year === null || (from !== null && year < from) || (to !== null && year > to)) return false;
    }
    return sideOf(head, filter) !== null;
  });
}

/** How many of `of` a filter asks for. */
export function filterCount(filter: GameFilter): number {
  return Object.values(filter).filter((value: string) => value.trim() !== '').length;
}

function add(score: Score, result: string, second = false): void {
  if (result === '1/2-1/2') score.drawn += 1;
  else if (result === (second ? '0-1' : '1-0')) score.won += 1;
  else if (result === (second ? '1-0' : '0-1')) score.lost += 1;
}

const none = (): Score => ({ won: 0, drawn: 0, lost: 0 });

export interface LibraryStats {
  games: number;
  /** Of the first side against the other, over all of them. */
  sides: Score;
  /** Where the filter names a player: its results, with either side. */
  player: { all: Score; White: Score; Black: Score } | null;
  /** The openings played most; those without a name are not among them. */
  openings: { id: string; games: number; score: Score }[];
  /** Who played most. */
  players: { name: string; games: number; score: Score }[];
  /** The two who met most often, with either side; the results are those of `first`. */
  pairs: { first: string; second: string; games: number; score: Score }[];
}

/** Counts `heads`, which fit `filter`. The results of the openings are those of the named player, or
 * of the first side when there is none. */
export function libraryStats(heads: readonly StudyHead[], filter: GameFilter, most = 10): LibraryStats {
  const sides = none();
  const named = filter.player.trim() !== '';
  const own = { all: none(), White: none(), Black: none() };
  const openings = new Map<string, { id: string; games: number; score: Score }>();
  const players = new Map<string, { name: string; games: number; score: Score }>();
  const pairs = new Map<string, { first: string; second: string; games: number; score: Score }>();
  for (const head of heads) {
    const { result } = head;
    add(sides, result);
    const side = named ? sideOf(head, filter) : 'White';
    if (named && side) for (const score of [own.all, own[side]]) add(score, result, side === 'Black');
    if (head.opening) {
      const entry = openings.get(head.opening) ?? { id: head.opening, games: 0, score: none() };
      openings.set(head.opening, entry);
      entry.games += 1;
      add(entry.score, result, side === 'Black');
    }
    for (const [name, second] of [
      [head.white, false],
      [head.black, true],
    ] as const) {
      if (!name) continue;
      const key = plainName(name);
      const entry = players.get(key) ?? { name, games: 0, score: none() };
      players.set(key, entry);
      entry.games += 1;
      add(entry.score, result, second);
    }
    if (head.white && head.black) {
      const swapped = plainName(head.white) > plainName(head.black);
      const [first, second] = swapped ? [head.black, head.white] : [head.white, head.black];
      const key = `${plainName(first)}|${plainName(second)}`;
      const entry = pairs.get(key) ?? { first, second, games: 0, score: none() };
      pairs.set(key, entry);
      entry.games += 1;
      add(entry.score, result, swapped);
    }
  }
  const top = <T extends { games: number }>(entries: Iterable<T>): T[] =>
    [...entries].sort((a, b) => b.games - a.games).slice(0, most);
  return {
    games: heads.length,
    sides,
    player: named ? own : null,
    openings: top(openings.values()),
    players: top(players.values()),
    pairs: top([...pairs.values()].filter((pair) => pair.games > 1)),
  };
}

/** The game with the id of its opening, empty when it has none with a name. */
export function withOpening(doc: StudyDoc, openings: readonly OpeningInfo[]): StudyDoc {
  if (doc.kind !== 'game') return doc;
  const moves = doc.fen
    ? []
    : lineThrough(doc.nodes, null)
        .slice(0, 40)
        .map((index) => doc.nodes[index].mv);
  return { ...doc, opening: namedOpening(openings, doc.variant, moves, 'vi')?.opening.id ?? '' };
}
