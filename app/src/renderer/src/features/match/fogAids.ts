// What a player may keep in mind of a game in the fog (roadmap 64): where the enemy pieces were last
// seen, and what came into sight or left it since the player's own move. Everything here is read
// from the views that player was sent, one after the other; nothing is asked of the host.

import type { Color, PlayerView, Square, VariantInfo } from '../../../../shared/protocol/index';
import { cellAt, liesDown, sameSide, sameSquare } from '../../shared/lib/logic';

type Sides = Pick<VariantInfo, 'partners' | 'players'>;

/** A ghost older than this many turns tells too little to be worth a square: it goes. */
export const GHOST_TURNS = 10;

/** An enemy piece on a square, as one view showed it. */
export interface Sighting {
  square: Square;
  kind: string;
  color: Color;
  /** `ply` of the view that showed it there. */
  seen: number;
}

/** Enemy pieces that came into sight, and squares with one that the fog took back. */
export interface Sightings {
  appeared: Sighting[];
  vanished: Sighting[];
}

/** What one player remembers: the view last shown, the pieces the fog took back (each where it was
 * last seen, for `GHOST_TURNS` turns at most) and the news since the player's own move. */
export interface Memory {
  view: PlayerView;
  ghosts: Sighting[];
  news: Sightings;
}

const NOTHING: Sightings = { appeared: [], vanished: [] };

/** The enemy piece `view` shows on `square`. A piece that lies face down has no kind to remember. */
function enemyAt(info: Sides, view: PlayerView, square: Square): { kind: string; color: Color } | null {
  const cell = cellAt(view, square);
  if (cell.type !== 'Piece' || sameSide(info, cell.color, view.perspective) || liesDown(view, square)) return null;
  return { kind: cell.kind, color: cell.color };
}

function isFogged(view: PlayerView, square: Square): boolean {
  return cellAt(view, square).type === 'Fog';
}

function sameKind(a: Pick<Sighting, 'kind' | 'color'>, b: Pick<Sighting, 'kind' | 'color'>): boolean {
  return a.kind === b.kind && a.color === b.color;
}

/** What changed between two views of the same player, one after the other. A move of the enemy
 * played in sight is no news: the board shows it already. */
export function sightings(info: Sides, before: PlayerView, next: PlayerView): Sightings {
  const shown = next.opponent_last_move;
  const slidInSight = shown !== undefined && enemyAt(info, before, shown.from) !== null;
  const appeared: Sighting[] = [];
  const vanished: Sighting[] = [];
  for (let rank = 0; rank < next.height; rank += 1) {
    for (let file = 0; file < next.width; file += 1) {
      const square = { file, rank };
      const was = enemyAt(info, before, square);
      const is = enemyAt(info, next, square);
      const arrived = slidInSight && sameSquare(shown.to, square);
      const left = shown !== undefined && sameSquare(shown.from, square);
      if (is && !(was && sameKind(was, is)) && !arrived) appeared.push({ square, ...is, seen: next.ply });
      if (was && isFogged(next, square) && !left) vanished.push({ square, ...was, seen: before.ply });
    }
  }
  return { appeared, vanished };
}

/** The memory after `next` arrived. The view of another player, or of a game that went back (a move
 * taken back), starts it anew. */
export function remember(info: Sides, memory: Memory | null, next: PlayerView): Memory {
  if (!memory || memory.view.perspective !== next.perspective || next.ply < memory.view.ply)
    return { view: next, ghosts: [], news: NOTHING };
  const { appeared, vanished } = sightings(info, memory.view, next);
  // A ghost says where a piece was last seen, not where it is: it stays until its square is in sight
  // again (a piece of its kind seen elsewhere may be another one), or until it is too old.
  const ghosts = [...memory.ghosts, ...vanished].filter(
    (ghost) => isFogged(next, ghost.square) && ghostAge(ghost, next, info.players) < GHOST_TURNS,
  );
  // The news run from the player's own move to their next one.
  const moved = next.ply !== memory.view.ply && memory.view.to_move === memory.view.perspective;
  const old = moved ? NOTHING : memory.news;
  const stillThere = (piece: Sighting): boolean => {
    const now = enemyAt(info, next, piece.square);
    return now !== null && sameKind(now, piece);
  };
  return {
    view: next,
    ghosts,
    news: {
      appeared: [...old.appeared.filter(stillThere), ...appeared],
      vanished: [...old.vanished.filter((piece) => isFogged(next, piece.square)), ...vanished],
    },
  };
}

/** How many turns of the player ago `ghost` was last seen, for the number drawn on it. */
export function ghostAge(ghost: Sighting, view: Pick<PlayerView, 'ply'>, players: number): number {
  return Math.floor((view.ply - ghost.seen) / players);
}
