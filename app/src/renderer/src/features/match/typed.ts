// Moves typed on the keyboard (roadmap 45). The text is only matched against the legal moves the
// host sent: nothing here knows how a piece moves.
import type { Move, PlayerView, Square, VariantInfo } from '../../../../shared/protocol/index';
import { AMBUSH, DROP, DUCK, FIRE, cellAt, isOwnPiece, passMove, sameSquare } from '../../shared/lib/logic';
import { letterOf } from '../../shared/board/pieces';

export type TypedMove = { type: 'none' } | { type: 'move'; move: Move } | { type: 'several'; moves: Move[] };

type Pieces = Pick<VariantInfo, 'pieces'>;

/** The letter that is left out in front of a move, as the host writes them. */
const PAWN = 'P';

function squareOf(text: string): Square {
  return { file: text.charCodeAt(0) - 97, rank: Number(text.slice(1)) - 1 };
}

/** The move castles: the king goes more than one file, or onto its own rook as in Chess960. */
function castles(info: Pieces, view: PlayerView, move: Move): boolean {
  if (move.action || move.from.rank !== move.to.rank) return false;
  const cell = cellAt(view, move.from);
  const castling = cell.type === 'Piece' && info.pieces.some((piece) => piece.id === cell.kind && piece.castling);
  if (!castling) return false;
  return (
    isOwnPiece(view, move.to) ||
    (Math.abs(move.to.file - move.from.file) >= 2 && cellAt(view, move.to).type !== 'Piece')
  );
}

/** The legal moves `text` may stand for. */
function matching(text: string, info: Pieces, view: PlayerView): Move[] {
  const symbolOf = (kind: string | undefined): string => {
    const piece = info.pieces.find((entry) => entry.id === kind);
    return piece ? letterOf(piece) : '';
  };
  const mover = (move: Move): string => {
    const cell = cellAt(view, move.from);
    return cell.type === 'Piece' ? symbolOf(cell.kind) : '';
  };
  const promotes = (move: Move, letter: string | undefined): boolean =>
    letter === undefined || symbolOf(move.promotion).toLowerCase() === letter.toLowerCase();
  const moves = view.legal_moves;

  if (text === '--') return moves.filter((move) => move === passMove(moves));
  const castled = /^[O0o]-[O0o](-[O0o])?$/.exec(text);
  if (castled)
    return moves.filter(
      (move) => castles(info, view, move) && move.to.file > move.from.file === (castled[1] === undefined),
    );
  const duck = /^&?([a-v]\d{1,2})$/.exec(text);
  if (duck && view.continuation?.duck)
    return moves.filter((move) => move.action === DUCK && sameSquare(move.to, squareOf(duck[1])));
  const drop = /^(\p{L})?[@*]([a-v]\d{1,2})$/u.exec(text);
  if (drop) {
    const [, letter, to] = drop;
    return moves.filter((move) => move.action === DROP && sameSquare(move.to, squareOf(to)) && promotes(move, letter));
  }
  const ambush = /^\(\p{L}?([a-v]\d{1,2})\)$/u.exec(text);
  if (ambush) return moves.filter((move) => move.action === AMBUSH && sameSquare(move.from, squareOf(ambush[1])));

  const played = moves.filter((move) => !move.action || move.action === FIRE);
  const squares = /^([a-v]\d{1,2})[-x_]?([a-v]\d{1,2})=?(\p{L})?$/u.exec(text);
  if (squares) {
    const [, from, to, letter] = squares;
    return played.filter(
      (move) => sameSquare(move.from, squareOf(from)) && sameSquare(move.to, squareOf(to)) && promotes(move, letter),
    );
  }
  const written = /^(\p{Lu})?([a-v])?(\d{1,2})?([x_])?([a-v]\d{1,2})=?(\p{L})?$/u.exec(text);
  if (!written) return [];
  const [, letter = PAWN, file, rank, , to, promotion] = written;
  return played.filter(
    (move) =>
      sameSquare(move.to, squareOf(to)) &&
      mover(move) === letter &&
      (file === undefined || move.from.file === file.charCodeAt(0) - 97) &&
      (rank === undefined || move.from.rank === Number(rank) - 1) &&
      promotes(move, promotion) &&
      !castles(info, view, move),
  );
}

/** The move `typed` stands for: written as in the move list ("Nf3", "exd5", "e8=Q", "O-O", "P@e4",
 * "&e5") or as two squares ("e2e4", "e7e8q"). */
export function typedMove(typed: string, info: Pieces, view: PlayerView): TypedMove {
  const text = typed
    .trim()
    .replace(/\s+/g, '')
    .replace(/\(\p{L}\)/gu, '')
    .replace(/[+#!?^†]+$/u, '');
  if (text === '') return { type: 'none' };
  let moves = matching(text, info, view);
  // "nf3" for "Nf3": only when it is not the name of a file as well.
  if (moves.length === 0 && /^\p{Ll}/u.test(text)) moves = matching(text[0].toUpperCase() + text.slice(1), info, view);
  if (moves.length === 0) return { type: 'none' };
  return moves.length === 1 ? { type: 'move', move: moves[0] } : { type: 'several', moves };
}

/** The moves differ only in what becomes of the piece, or which piece of a stack goes: the board
 * asks for that. */
export function sameSquares(moves: readonly Move[]): boolean {
  return moves.every((move) => sameSquare(move.from, moves[0].from) && sameSquare(move.to, moves[0].to));
}
