import { describe, expect, it } from 'vitest';
import type { Color, Move, PlayerView, VariantInfo, ViewCell } from '../../../../shared/protocol/index';
import { GHOST_TURNS, type Memory, ghostAge, remember, sightings } from './fogAids';

const info = { players: 2 } as VariantInfo;

const KINDS: Record<string, string> = { n: 'knight', r: 'rook', k: 'king', p: 'pawn' };

/** One cell from a letter: `?` fog, `.` empty, a capital a white piece, a small letter a black one. */
function cell(letter: string): ViewCell {
  if (letter === '?') return { type: 'Fog' };
  if (letter === '.') return { type: 'Empty' };
  const color: Color = letter === letter.toUpperCase() ? 'White' : 'Black';
  return { type: 'Piece', color, kind: KINDS[letter.toLowerCase()], hidden: false };
}

/** White's view of a board three files wide, rows written from the far rank to rank 1. */
function view(rows: string[], ply: number, changes: Partial<PlayerView> = {}): PlayerView {
  return {
    width: 3,
    height: rows.length,
    perspective: 'White',
    to_move: ply % 2 === 0 ? 'White' : 'Black',
    ply,
    cells: [...rows].reverse().flatMap((row) => [...row].map(cell)),
    ...changes,
  } as PlayerView;
}

const at = (file: number, rank: number) => ({ file, rank });
const squares = (list: readonly { square: { file: number; rank: number } }[]): string[] =>
  list.map(({ square }) => `${String.fromCharCode(97 + square.file)}${square.rank + 1}`);

/** The memory after the views given, one after the other. */
function after(...views: PlayerView[]): Memory {
  return views.reduce<Memory | null>((memory, next) => remember(info, memory, next), null) as Memory;
}

describe('what is seen and lost sight of between two views (roadmap 64)', () => {
  it('tells of a piece that came out of the fog and of one the fog took back', () => {
    const before = view(['?n?', '...', 'K..'], 2);
    const next = view(['???', '..r', 'K..'], 4);
    const news = sightings(info, before, next);
    expect(news.appeared).toEqual([{ square: at(2, 1), kind: 'rook', color: 'Black', seen: 4 }]);
    expect(news.vanished).toEqual([{ square: at(1, 2), kind: 'knight', color: 'Black', seen: 2 }]);
  });

  it('has no news of a move the enemy played in sight', () => {
    const before = view(['.n.', '...', 'K..'], 2);
    const shown = { from: at(1, 2), to: at(2, 0) } as Move;
    // The square it left is in the fog now, but the knight was seen going.
    const next = view(['???', '...', 'K.n'], 4, { opponent_last_move: shown });
    expect(sightings(info, before, next)).toEqual({ appeared: [], vanished: [] });
    // A piece that comes out of the fog onto a square in sight is news, move shown or not.
    const fromFog = { from: at(1, 2), to: at(2, 0) } as Move;
    const hidden = view(['???', '...', 'K..'], 2);
    expect(
      squares(sightings(info, hidden, view(['???', '...', 'K.n'], 4, { opponent_last_move: fromFog })).appeared),
    ).toEqual(['c1']);
  });

  it('counts neither the pieces of the player nor those of a partner', () => {
    const teams = { players: 4, partners: ['Black', 'White', 'Yellow', 'Red'] } as unknown as VariantInfo;
    const before = view(['.n.', '...', 'KN.'], 2);
    const next = view(['???', '...', 'K??'], 4);
    expect(squares(sightings(info, before, next).vanished)).toEqual(['b3']);
    expect(sightings(teams, before, next).vanished).toEqual([]);
  });
});

describe('the enemy pieces kept in mind (roadmap 64)', () => {
  it('keeps a piece where it was last seen until its square is in sight again', () => {
    const seen = view(['.n.', '...', 'K..'], 2);
    const lost = view(['???', '...', 'K..'], 3);
    const memory = after(seen, lost, view(['???', '...', '.K.'], 5));
    expect(memory.ghosts).toEqual([{ square: at(1, 2), kind: 'knight', color: 'Black', seen: 2 }]);
    expect(ghostAge(memory.ghosts[0], memory.view, 2)).toBe(1);
    // The square is seen again and stands empty: nothing is left to remember there.
    expect(remember(info, memory, view(['...', '...', '.K.'], 6)).ghosts).toEqual([]);
  });

  it('keeps a ghost when a piece of its kind shows up elsewhere: it may be another one', () => {
    const memory = after(
      view(['n.?', '...', 'K..'], 2),
      view(['??n', '...', 'K..'], 3),
      view(['???', '...', 'K..'], 4),
    );
    expect(squares(memory.ghosts)).toEqual(['a3', 'c3']);
    expect(squares(remember(info, memory, view(['???', '.n.', 'K..'], 6)).ghosts)).toEqual(['a3', 'c3']);
    // Found where it was left: that ghost goes with the fog of its square, the other stays.
    expect(squares(remember(info, memory, view(['??n', '...', 'K..'], 6)).ghosts)).toEqual(['a3']);
  });

  it('lets go of a ghost that has grown too old', () => {
    const memory = after(view(['.n.', '...', 'K..'], 2), view(['???', '...', 'K..'], 3));
    const last = 2 + GHOST_TURNS * 2 - 1;
    expect(remember(info, memory, view(['???', '...', 'K..'], last)).ghosts).toHaveLength(1);
    expect(remember(info, memory, view(['???', '...', 'K..'], last + 1)).ghosts).toEqual([]);
  });

  it('starts anew for another player and after a move taken back', () => {
    const memory = after(view(['.n.', '...', 'K..'], 2), view(['???', '...', 'K..'], 3));
    expect(memory.ghosts).toHaveLength(1);
    expect(remember(info, memory, view(['???', '...', 'K..'], 1)).ghosts).toEqual([]);
    expect(remember(info, memory, view(['???', '...', 'K..'], 4, { perspective: 'Black' })).ghosts).toEqual([]);
  });

  it('gathers the news from the move of the player to their next one', () => {
    // White moves (ply 3) and sees a rook; Black answers (ply 4) and a knight steps out of the fog.
    const memory = after(
      view(['???', '...', 'K..'], 2),
      view(['??r', '...', '.K.'], 3),
      view(['??r', '.n.', '.K.'], 4),
    );
    expect(squares(memory.news.appeared)).toEqual(['c3', 'b2']);
    // The same position sent again (a clock that is asked about) keeps them.
    expect(squares(remember(info, memory, view(['??r', '.n.', '.K.'], 4)).news.appeared)).toEqual(['c3', 'b2']);
    // White's next move starts the news again, and a piece gone by then is no news any more.
    const moved = remember(info, memory, view(['???', '.n.', 'K..'], 5));
    expect(moved.news.appeared).toEqual([]);
    expect(squares(moved.news.vanished)).toEqual(['c3']);
  });
});
