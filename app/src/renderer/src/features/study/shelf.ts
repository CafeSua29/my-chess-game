// The games shipped with the app (roadmap 61): the host tells who played each, and the lists of the
// player's own games show them. A game is only played through when it is opened.
import type { LibraryHead, OpeningInfo } from '../../../../shared/protocol/index';
import { type StudyHead, type StudyVariant, gameName, namedOpening } from '../../shared/lib/study';
import { ask } from '../../shared/lib/transport';

/** What the id of a shipped game begins with; its place in the list of the host follows. */
const SHELF = 'shelf:';

/** The place of a shipped game in the list of the host; null for a game of the player's own. */
export function shelfIndex(id: string): number | null {
  return id.startsWith(SHELF) ? Number(id.slice(SHELF.length)) : null;
}

/** The shipped games as the lists show them, in the order of the host. */
export function shelfHeads(
  games: readonly LibraryHead[],
  variant: StudyVariant,
  openings: readonly OpeningInfo[],
  unnamed: string,
): StudyHead[] {
  return games.map((game, index) => {
    const tags = [
      { name: 'White', value: game.white },
      { name: 'Black', value: game.black },
      { name: 'Event', value: game.event },
    ];
    const start = game.start.split(' ').map((notation) => ({ notation }));
    return {
      id: `${SHELF}${index}`,
      kind: 'game',
      name: gameName(tags, unnamed),
      variant,
      moves: game.moves,
      result: game.result === '*' ? '' : game.result,
      date: game.date.replace(/(\.\?\?)+$/, ''),
      event: game.event,
      updated: 0,
      white: game.white,
      black: game.black,
      opening: namedOpening(openings, variant, start, 'vi')?.opening.id ?? '',
      ...(game.white_elo && game.black_elo ? { elo: Math.min(game.white_elo, game.black_elo) } : {}),
    };
  });
}

const asked = new Map<StudyVariant, Promise<LibraryHead[]>>();

/** The shipped games of a kind of chess; asked for once, as there are tens of thousands. */
export function shippedGames(variant: StudyVariant): Promise<LibraryHead[]> {
  let games = asked.get(variant);
  if (!games) {
    games = ask({ type: 'Library', variant }).then((res) => {
      if (res.type === 'Library') return res.games;
      asked.delete(variant);
      throw new Error(res.type === 'Error' ? res.message : res.type);
    });
    asked.set(variant, games);
  }
  return games;
}
