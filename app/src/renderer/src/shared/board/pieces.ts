import type { Color, PieceInfo } from '../../../../shared/protocol/index';

/** The pieces drawn with their own picture; every other kind is a token carrying its glyph or letter. */
export const STANDARD_KINDS = ['king', 'queen', 'rook', 'bishop', 'knight', 'pawn'] as const;

export function isStandardKind(kind: string): boolean {
  return (STANDARD_KINDS as readonly string[]).includes(kind);
}

/** What stands between the id of a piece and what was made of it for one game (`MADE_SEPARATOR` in
 * Rust, roadmaps 51 and 52): `knight__iron_boots`, `knight__s0`. */
const MADE = '__';

/** The piece of the library a piece of a game was made from; the piece itself otherwise. */
export function baseKind(kind: string): string {
  const at = kind.indexOf(MADE);
  return at > 0 ? kind.slice(0, at) : kind;
}

/** The letter players know a piece by: the one its moves are written with. */
export function letterOf(piece: Pick<PieceInfo, 'symbol' | 'letter'>): string {
  return piece.letter ?? piece.symbol;
}

/** The standard piece a kind is drawn as: itself, or the chess piece a hexagonal piece (`hex_king`…)
 * or the pawn of the horde stands for; what was made of one looks like it. Null for every other kind. */
export function standardShape(kind: string): string | null {
  const own = baseKind(kind);
  if (isStandardKind(own)) return own;
  const base = /^(?:hex|horde)_(.+)$/.exec(own)?.[1] ?? '';
  return isStandardKind(base) ? base : null;
}

/** How the token of a piece family looks: a disc (xiangqi, banqi, janggi), a koma (shogi) or a medal. */
export function tokenShape(family: string): 'disc' | 'koma' | 'medal' {
  if (family === 'xiangqi' || family === 'banqi' || family === 'janggi') return 'disc';
  if (family === 'shogi') return 'koma';
  return 'medal';
}

/** Letter shown in the token of a custom piece: uppercase for White, lowercase for the others. */
export function tokenLetter(symbol: string, color: Color): string {
  return color === 'White' ? symbol.toUpperCase() : symbol.toLowerCase();
}

/** The CSS class that colours the pieces of a side. */
export function colorClass(color: Color): string {
  return color.toLowerCase();
}
