import type { Color } from '../../shared/protocol';

/** The pieces drawn with their own picture; every other kind is a token carrying its glyph or letter. */
export const STANDARD_KINDS = ['king', 'queen', 'rook', 'bishop', 'knight', 'pawn'] as const;

export function isStandardKind(kind: string): boolean {
  return (STANDARD_KINDS as readonly string[]).includes(kind);
}

/** The standard piece a kind is drawn as: itself, or the chess piece a hexagonal piece (`hex_king`…)
 * or the pawn of the horde stands for. Null for every other kind. */
export function standardShape(kind: string): string | null {
  if (isStandardKind(kind)) return kind;
  const base = /^(?:hex|horde)_(.+)$/.exec(kind)?.[1] ?? '';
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
