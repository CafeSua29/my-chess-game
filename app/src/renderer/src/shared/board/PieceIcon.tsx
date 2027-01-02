import type { Color, PieceInfo, VariantInfo } from '../../../../shared/protocol/index';
import { artFor, usesToken } from './art';
import { kingdomGlyph, setGlyph } from '../lib/logic';
import { CHESS_GLYPHS } from './glyphs';
import { GlyphArt, ICON_KEYS, PieceFigure } from './PieceArt';
import { colorClass, letterOf, standardShape, tokenLetter, tokenShape } from './pieces';
import { type PieceSet, pieceSet, setLetter } from './pieceSets';
import { isVeteran } from '../lib/synergy';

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
 * The six standard pieces, from the drawings of `glyphs.ts` (100 × 100). `--fill`, `--stroke` and
 * `--detail` come from the stylesheet, per colour.
 */
function StandardPiece({ kind, set = pieceSet() }: { kind: string; set?: PieceSet }) {
  if (set === 'shapes') return <ShapePiece kind={kind} />;
  const glyph = CHESS_GLYPHS[kind];
  return (
    <>
      <path className="halo" d={glyph.shape} />
      <GlyphArt glyph={glyph} />
    </>
  );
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
      <text
        className="set-letter"
        x="50"
        y="53"
        textAnchor="middle"
        dominantBaseline="middle"
        fontSize={[...letter].length > 1 ? 38 : 54}
      >
        {letter}
      </text>
    </>
  );
}

/** A piece of a running game, looked up in its variant. */
export function PieceIcon({ info, kind, color, hidden = false, flip = false, down = false }: PieceIconProps) {
  const piece = info.pieces.find((entry) => entry.id === kind);
  // Whose a covered piece of banqi is nobody knows.
  if (down)
    return (
      <PieceBack
        piece={piece}
        kind={kind}
        side={info.covered ? 'nobody' : colorClass(color)}
        color={color}
        hidden={hidden}
        glyph={setGlyph(info, kind, color)}
      />
    );
  const image = (
    <PieceImage
      piece={piece}
      kind={kind}
      color={color}
      hidden={hidden}
      flip={flip}
      glyph={setGlyph(info, kind, color)}
    />
  );
  if (!isVeteran(info, kind)) return image;
  // It looks like the others of its kind but for a star: it has taken a piece, and its army makes it stronger.
  return (
    <>
      {image}
      <svg className="veteran-mark" viewBox="0 0 24 24" aria-hidden="true" data-veteran="">
        <path d="M12 2l3 6.5l7 .8l-5.2 4.7l1.5 7L12 17.4L5.7 21l1.5-7L2 9.3l7-.8z" />
      </svg>
    </>
  );
}

/** The back of a piece: a disc in the colour of its side, the same for every piece but for what it
 * moves like as long as it lies face down. */
function PieceBack({
  piece,
  kind,
  side,
  color,
  hidden,
  glyph,
}: {
  piece?: PieceInfo;
  kind: string;
  side: string;
  color: Color;
  hidden: boolean;
  glyph?: string;
}) {
  const letters = pieceSet() === 'letters';
  const standard = glyph || letters ? undefined : standardShape(kind);
  const art =
    !letters && !standard && !glyph && piece && !usesToken(piece.family) ? artFor(piece, ICON_KEYS) : undefined;
  const label = glyph ?? kingdomGlyph(kind, color) ?? (piece ? piece.glyph || letterOf(piece) : '?');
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
          <text
            className="back-text"
            x="50"
            y="54"
            textAnchor="middle"
            dominantBaseline="middle"
            fontSize={[...text].length > 1 ? 52 : 74}
          >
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
export function PieceImage({
  piece,
  kind,
  color,
  hidden = false,
  flip = false,
  glyph,
  set = pieceSet(),
}: PieceImageProps) {
  const side = `${colorClass(color)}${hidden ? ' ambush' : ''}`;
  const standard = standardShape(kind);
  if (set === 'letters' && !glyph && (standard || (piece && !usesToken(piece.family)))) {
    return (
      <svg className={`piece svg lettered ${side}`} viewBox="0 0 100 100" aria-hidden="true" data-kind={kind}>
        <LetterPiece letter={setLetter(standard, piece ? letterOf(piece) : undefined)} />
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
      <svg
        className={`piece svg figure ${side}`}
        viewBox="0 0 100 100"
        aria-hidden="true"
        data-kind={kind}
        data-icon={art.icon}
      >
        <PieceFigure icon={art.icon} body={art.body} badge={art.badge} />
      </svg>
    );
  }
  // Only the king of shogi is a chess piece with a character of its own.
  const shape = standard ? 'koma' : tokenShape(piece?.family ?? '');
  // Characters are mostly the same for both sides; letters show the side by their case.
  // The Lords and banners of Cờ Tam Quốc carry the character of their kingdom.
  const label = piece ? (glyph ?? kingdomGlyph(kind, color) ?? (piece.glyph || letterOf(piece))) : '?';
  const text = /^[A-Za-z]+$/.test(label) ? tokenLetter(label, color) : label;
  const wide = [...text].length > 1;
  return (
    <span className={`piece token ${shape} ${side}${wide ? ' wide' : ''}${flip ? ' flip' : ''}`} data-kind={kind}>
      <span className="token-text">{text}</span>
    </span>
  );
}
