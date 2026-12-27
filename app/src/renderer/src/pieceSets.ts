// The looks of the pieces of chess (roadmap 45). The pieces of xiangqi, shogi and the troops keep the
// one they have: their letters are the piece.

/** Drawn with shades, flat, in the colours of wood, as plain shapes, or as the letters of the move list.
 * The stylesheet has a `[data-pieces]` rule for each but the first. */
export const PIECE_SETS = ['classic', 'flat', 'wood', 'shapes', 'letters'] as const;
export type PieceSet = (typeof PIECE_SETS)[number];

let current: PieceSet = 'classic';

/** Changes what `PieceIcon` draws from the next render on, like `setLanguage` does for the strings. */
export function setPieceSet(set: PieceSet): void {
  current = set;
}

export function pieceSet(): PieceSet {
  return current;
}

const CHESS_LETTERS: Record<string, string> = { king: 'K', queen: 'Q', rook: 'R', bishop: 'B', knight: 'N', pawn: 'P' };

/** The letter of a piece in the set of letters: the one its game gives it, so no two are alike. */
export function setLetter(standard: string | null, symbol: string | undefined): string {
  return (symbol ?? (standard ? CHESS_LETTERS[standard] : undefined) ?? '?').toUpperCase();
}
