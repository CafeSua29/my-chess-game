import type { Color, PieceInfo, VariantInfo } from '../../shared/protocol';
import { artFor, usesToken } from './art';
import { kingdomGlyph, setGlyph } from './logic';
import { ICON_KEYS, PieceFigure } from './PieceArt';
import { colorClass, standardShape, tokenLetter, tokenShape } from './pieces';
import { type PieceSet, pieceSet, setLetter } from './pieceSets';

interface PieceIconProps {
  info: VariantInfo;
  kind: string;
  color: Color;
  /** In ambush: drawn faded. */
  hidden?: boolean;
  /** Shogi pieces of the far side point down the board. */
  flip?: boolean;
  /** Face down (roadmap 44): the back of a piece, with a faint picture of what it moves like. */
  down?: boolean;
}

/**
 * The six standard pieces in the game's own SVG drawing (100 × 100). `--fill`, `--stroke` and
 * `--detail` come from the stylesheet, per colour.
 */
function StandardPiece({ kind, set = pieceSet() }: { kind: string; set?: PieceSet }) {
  if (set === 'shapes') return <ShapePiece kind={kind} />;
  switch (kind) {
    case 'pawn':
      return (
        <>
          <path d="M40 51C40 62 34 70 28 78H72C66 70 60 62 60 51Z" />
          <rect x="22" y="77" width="56" height="11" rx="5" />
          <rect x="35" y="44" width="30" height="8" rx="4" />
          <circle cx="50" cy="28" r="13" />
        </>
      );
    case 'rook':
      return (
        <>
          <path d="M33 70L35 38H65L67 70Z" />
          <rect x="27" y="68" width="46" height="10" rx="3" />
          <rect x="20" y="77" width="60" height="11" rx="4" />
          <rect x="28" y="32" width="44" height="9" rx="3" />
          <path d="M28 33V15H38V22H45V15H55V22H62V15H72V33Z" />
          <path className="detail-line" d="M36 52H64" />
        </>
      );
    case 'bishop':
      return (
        <>
          <path d="M34 78C36 72 38 70 41 67H59C62 70 64 72 66 78Z" />
          <rect x="22" y="77" width="56" height="11" rx="5" />
          <path d="M50 17C63 27 70 39 68 50C66 58 61 62 58 64H42C39 62 34 58 32 50C30 39 37 27 50 17Z" />
          <rect x="36" y="62" width="28" height="8" rx="4" />
          <circle cx="50" cy="13" r="5.5" />
          <path className="detail-line" d="M56 31L46 45" />
        </>
      );
    case 'knight':
      return (
        <>
          <path d="M30 78C30 66 36 58 44 52C40 52 34 54 30 58C26 61 21 60 19 56C17 52 17 48 21 44C27 36 32 28 36 22L34 11L42 17C46 15 50 14 54 15C68 18 76 32 76 50C76 62 74 70 72 78Z" />
          <rect x="22" y="77" width="56" height="11" rx="5" />
          <circle className="detail-dot" cx="38" cy="31" r="3.2" />
          <circle className="detail-dot" cx="23.5" cy="50" r="1.8" />
          <path className="detail-line thin" d="M58 22C66 28 70 40 70 54" />
        </>
      );
    case 'queen':
      return (
        <>
          <path d="M27 76L16 33L33 52L35 25L45 49L50 20L55 49L65 25L67 52L84 33L73 76Z" />
          <rect x="20" y="77" width="60" height="11" rx="5" />
          <circle cx="16" cy="30" r="5" />
          <circle cx="35" cy="22" r="5" />
          <circle cx="50" cy="16" r="5.5" />
          <circle cx="65" cy="22" r="5" />
          <circle cx="84" cy="30" r="5" />
          <path className="detail-line" d="M29 66H71" />
        </>
      );
    case 'king':
      return (
        <>
          <path d="M27 76C17 62 18 44 32 41C42 39 47 47 50 54C53 47 58 39 68 41C82 44 83 62 73 76Z" />
          <path d="M50 56C44 50 42 44 44 39C45 36 47 35 50 35C53 35 55 36 56 39C58 44 56 50 50 56Z" />
          <path d="M46 8H54V15H61V23H54V35H46V23H39V15H46Z" />
          <rect x="20" y="77" width="60" height="11" rx="5" />
          <path className="detail-line" d="M29 66H71" />
        </>
      );
    default:
      return null;
  }
}

/** The six chess pieces as plain shapes (roadmap 45): told apart by their outline alone. */
function ShapePiece({ kind }: { kind: string }) {
  switch (kind) {
    case 'pawn':
      return <circle cx="50" cy="56" r="20" />;
    case 'rook':
      return <rect x="21" y="24" width="58" height="58" rx="5" />;
    case 'bishop':
      return <path d="M50 12L82 82H18Z" />;
    case 'knight':
      return <path d="M22 18H78V46H50V84H22Z" />;
    case 'queen':
      return <path d="M50 8L60.6 35.4L89.9 37L67.1 55.6L74.7 84L50 68L25.3 84L32.9 55.6L10.1 37L39.4 35.4Z" />;
    case 'king':
      return <path d="M36 12H64V36H88V64H64V88H36V64H12V36H36Z" />;
    default:
      return null;
  }
}

/** A piece as a letter on a disc, for whoever would rather read the board (roadmap 45). */
function LetterPiece({ letter }: { letter: string }) {
  return (
    <>
      <circle cx="50" cy="50" r="40" />
      <text className="set-letter" x="50" y="53" textAnchor="middle" dominantBaseline="middle" fontSize={[...letter].length > 1 ? 38 : 54}>
        {letter}
      </text>
    </>
  );
}

/** A piece of a running game, looked up in its variant. */
export function PieceIcon({ info, kind, color, hidden = false, flip = false, down = false }: PieceIconProps) {
  const piece = info.pieces.find((entry) => entry.id === kind);
  // Whose a covered piece of banqi is nobody knows.
  if (down) return <PieceBack piece={piece} kind={kind} side={info.covered ? 'nobody' : colorClass(color)} color={color} hidden={hidden} glyph={setGlyph(info, kind, color)} />;
  return <PieceImage piece={piece} kind={kind} color={color} hidden={hidden} flip={flip} glyph={setGlyph(info, kind, color)} />;
}

/** The back of a piece: a disc in the colour of its side, the same for every piece but for what it
 * moves like as long as it lies face down. */
function PieceBack({ piece, kind, side, color, hidden, glyph }: { piece?: PieceInfo; kind: string; side: string; color: Color; hidden: boolean; glyph?: string }) {
  const letters = pieceSet() === 'letters';
  const standard = glyph || letters ? undefined : standardShape(kind);
  const art = !letters && !standard && !glyph && piece && !usesToken(piece.family) ? artFor(piece, ICON_KEYS) : undefined;
  const label = glyph ?? kingdomGlyph(kind, color) ?? (piece?.glyph || piece?.symbol || '?');
  const text = /^[A-Za-z]+$/.test(label) ? tokenLetter(label, color) : label;
  return (
    <svg
      className={`piece svg back ${side}${art ? ' figure' : ''}${hidden ? ' ambush' : ''}`}
      viewBox="0 0 100 100"
      aria-hidden="true"
      data-kind={kind}
      data-facedown=""
    >
      <circle className="back-disc" cx="50" cy="50" r="45" />
      <circle className="back-ring" cx="50" cy="50" r="37" />
      <g className="back-cover" transform="translate(23 22) scale(0.54)">
        {standard ? (
          <StandardPiece kind={standard} />
        ) : art ? (
          <PieceFigure icon={art.icon} body={art.body} badge={art.badge} />
        ) : side === 'nobody' ? null : (
          <text className="back-text" x="50" y="54" textAnchor="middle" dominantBaseline="middle" fontSize={[...text].length > 1 ? 52 : 74}>
            {text}
          </text>
        )}
      </g>
    </svg>
  );
}

interface PieceImageProps {
  /** Absent when the kind is unknown: drawn as a medal with a question mark. */
  piece?: PieceInfo;
  kind: string;
  color: Color;
  hidden?: boolean;
  flip?: boolean;
  /** The character the set of this game writes on the piece: a token, whatever the piece is. */
  glyph?: string;
  /** The look of the chess pieces, when it is not the one of the settings. */
  set?: PieceSet;
}

/**
 * The picture of a piece: the six chess pieces in their own drawing; xiangqi, janggi and shogi
 * pieces as the tokens of their games (a disc, a koma) carrying their character; every other
 * piece as a figure in the same style as the chess pieces (`PieceArt.tsx`).
 */
export function PieceImage({ piece, kind, color, hidden = false, flip = false, glyph, set = pieceSet() }: PieceImageProps) {
  const side = `${colorClass(color)}${hidden ? ' ambush' : ''}`;
  const standard = standardShape(kind);
  if (set === 'letters' && !glyph && (standard || (piece && !usesToken(piece.family)))) {
    return (
      <svg className={`piece svg lettered ${side}`} viewBox="0 0 100 100" aria-hidden="true" data-kind={kind}>
        <LetterPiece letter={setLetter(standard, piece?.symbol)} />
      </svg>
    );
  }
  if (standard && !glyph) {
    return (
      <svg className={`piece svg ${side}`} viewBox="0 0 100 100" aria-hidden="true" data-kind={kind}>
        <StandardPiece kind={standard} set={set} />
      </svg>
    );
  }
  if (piece && !glyph && !usesToken(piece.family)) {
    const art = artFor(piece, ICON_KEYS);
    return (
      <svg className={`piece svg figure ${side}`} viewBox="0 0 100 100" aria-hidden="true" data-kind={kind} data-icon={art.icon}>
        <PieceFigure icon={art.icon} body={art.body} badge={art.badge} />
      </svg>
    );
  }
  // Only the king of shogi is a chess piece with a character of its own.
  const shape = standard ? 'koma' : tokenShape(piece?.family ?? '');
  // Characters are mostly the same for both sides; letters show the side by their case.
  // The Lords and banners of Cờ Tam Quốc carry the character of their kingdom.
  const label = piece ? (glyph ?? kingdomGlyph(kind, color) ?? (piece.glyph || piece.symbol)) : '?';
  const text = /^[A-Za-z]+$/.test(label) ? tokenLetter(label, color) : label;
  const wide = [...text].length > 1;
  return (
    <span className={`piece token ${shape} ${side}${wide ? ' wide' : ''}${flip ? ' flip' : ''}`} data-kind={kind}>
      <span className="token-text">{text}</span>
    </span>
  );
}
