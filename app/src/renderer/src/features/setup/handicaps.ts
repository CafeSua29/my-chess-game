// Pieces the stronger side starts without (roadmap 45). What can be given away is read from the
// starting board the host shows; the host checks the choice again.
import type { Color, ModeInfo, Square, VariantInfo, ViewCell } from '../../../../shared/protocol/index';
import {
  arrangingRules,
  hasCombinedArms,
  parseCombo,
  piecesDrawn,
  setupKind,
  squareName,
} from '../../shared/lib/logic';
import { localName, strings } from '../../shared/i18n/strings';

/** The board a game starts from, as the host previews it. */
export interface StartBoard {
  info: VariantInfo;
  cells: readonly ViewCell[];
}

export interface Handicap {
  /** What is kept in the settings: the pieces, as "queen", "rook*2" or "shogi_rook+lance". */
  id: string;
  label: string;
  /** Where the pieces of the giver stand that are left out. */
  squares: Square[];
}

type Part = readonly [kind: string, count: number];

/** The handicaps with names of their own in xiangqi, shogi and chess, weakest first. */
const CLASSIC: readonly (readonly Part[])[] = [
  [
    ['shogi_rook', 1],
    ['lance', 1],
  ],
  [
    ['shogi_rook', 1],
    ['shogi_bishop', 1],
  ],
  [
    ['shogi_rook', 1],
    ['shogi_bishop', 1],
    ['lance', 2],
  ],
  [
    ['shogi_rook', 1],
    ['shogi_bishop', 1],
    ['lance', 2],
    ['shogi_knight', 2],
  ],
  [
    ['shogi_rook', 1],
    ['shogi_bishop', 1],
    ['lance', 2],
    ['shogi_knight', 2],
    ['silver', 2],
  ],
  [
    ['chariot', 1],
    ['horse', 1],
  ],
  [
    ['chariot', 1],
    ['cannon', 1],
    ['horse', 1],
  ],
  [
    ['rook', 1],
    ['knight', 1],
  ],
  [
    ['queen', 1],
    ['rook', 1],
  ],
];

/** At most this many of a kind can be given away whole: not the pawns. */
const FEW = 2;

/** What a pawn is worth. Minishogi has one a side, and without it the rook takes the king at once. */
const PAWN = 100;

const idOf = (parts: readonly Part[]): string =>
  parts.map(([kind, count]) => (count > 1 ? `${kind}*${count}` : kind)).join('+');

/** The pawn beside the king of standard chess: the smallest handicap there is. */
const F_PAWN = 'pawn@f';

/** What `giver` can start without in the game that starts from `start`, the least first. */
export function handicapsOf(start: StartBoard, giver: Color): Handicap[] {
  const { info, cells } = start;
  // Fewer pieces are no handicap where they are to be lost, and pieces set out or dealt before the
  // first move cannot be left out.
  if (info.players !== 2 || info.win === 'lose_all' || info.facedown || info.lineups.length > 0) return [];
  // Where every kind of piece counts, or an arm of service must not be lost, none may be missing.
  const allKinds = info.losses.length > 0 || Boolean(info.points) || hasCombinedArms(info);
  const standing = new Map<string, Square[]>();
  cells.forEach((cell, index) => {
    if (cell.type !== 'Piece' || cell.color !== giver) return;
    const square = { file: index % info.width, rank: Math.floor(index / info.width) };
    standing.set(cell.kind, [...(standing.get(cell.kind) ?? []), square]);
  });
  // From the queen's side of chess, from the giver's own left in shogi (it is the lance there).
  const fromRight = info.drops !== undefined && giver === 'Black';
  for (const squares of standing.values())
    squares.sort((a, b) => (fromRight ? b.file - a.file : a.file - b.file) || a.rank - b.rank);
  const piece = (kind: string) => info.pieces.find((entry) => entry.id === kind);
  const value = (kind: string): number => piece(kind)?.value ?? 0;
  const partName = ([kind, count]: Part): string => {
    const entry = piece(kind);
    const name = entry ? localName(entry) : kind;
    return count > 1 ? strings.handicapPair(name) : name;
  };
  const give = (parts: readonly Part[]): Handicap | null => {
    const squares: Square[] = [];
    for (const [kind, count] of parts) {
      const own = standing.get(kind) ?? [];
      if (own.length < count || (allKinds && own.length === count)) return null;
      squares.push(...own.slice(0, count));
    }
    return { id: idOf(parts), label: parts.map(partName).join(' + '), squares };
  };

  const kinds = [...standing.keys()]
    .filter((kind) => !piece(kind)?.royal && value(kind) > PAWN && (standing.get(kind)?.length ?? 0) <= FEW)
    .sort((a, b) => value(a) - value(b) || a.localeCompare(b));
  const single = kinds.map((kind) => give([[kind, 1]]));
  const pairs = kinds.map((kind) => give([[kind, 2]]));
  const classic = CLASSIC.map(give);
  const fPawn = info.width === 8 ? standing.get('pawn')?.find((square) => square.file === 5) : undefined;
  const small: Handicap | null =
    fPawn && !allKinds && info.pieces.some((entry) => entry.id === 'king' && entry.royal)
      ? { id: F_PAWN, label: `${partName(['pawn', 1])} ${squareName(fPawn)}`, squares: [fPawn] }
      : null;
  return [small, ...single, ...pairs, ...classic].filter((entry): entry is Handicap => entry !== null);
}

/** The squares of the handicap `id` for `giver`; none when this game does not have it. */
export function handicapSquares(start: StartBoard, giver: Color, id: string): Square[] {
  return handicapsOf(start, giver).find((entry) => entry.id === id)?.squares ?? [];
}

/** Whether the pieces of the chosen game start on the same squares every time, so that some can be
 * named before the game: nothing is drawn or shuffled, brought along, banned or set out by hand. */
export function startsTheSame(
  mode: string,
  modes: readonly ModeInfo[],
  prepared: { kind: string; bans: number },
): boolean {
  if (setupKind(mode) !== 'mode') return true;
  const { armies, rules } = parseCombo(mode, modes);
  if (armies.length > 1 || piecesDrawn(armies, rules, modes) || arrangingRules(mode, modes).length > 0) return false;
  return prepared.kind === 'usual' && prepared.bans === 0;
}
