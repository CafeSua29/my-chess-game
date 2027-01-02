// Pure display helpers. The UI never computes rules or vision: it only filters `view.legal_moves`
// and draws `view.cells`, both of which come from the host.
import type {
  BoardInfo,
  BotSeat,
  BrainInfo,
  Color,
  Copying,
  FrameInfo,
  HandPiece,
  ItemDef,
  ModeInfo,
  Move,
  MoveRecord,
  OfferInfo,
  Outcome,
  PartnerCall,
  PieceInfo,
  PlayerInfo,
  PlayerView,
  Preparation,
  PuzzleView,
  SaveInfo,
  RuleInfo,
  Portal,
  SeriesView,
  Snapshot,
  Square,
  TileInfo,
  TurnAnalysis,
  TurnMark,
  Verdict,
  VariantInfo,
  VariantSummary,
  ViewCell,
} from '../../../../shared/protocol/index';
import { baseKind, letterOf } from '../board/pieces';
import { localName, localReason, strings } from '../i18n/strings';

export function sameSquare(a: Square, b: Square): boolean {
  return a.file === b.file && a.rank === b.rank;
}

/** Algebraic name of a square: file 4, rank 3 is "e4". */
export function squareName(square: Square): string {
  return `${String.fromCharCode(97 + square.file)}${square.rank + 1}`;
}

/** Name of the ambush action in `Move.action`; must match `AMBUSH_ACTION` on the Rust side. */
export const AMBUSH = 'ambush';

/** The action that ends a turn in which a piece could move again; must match `STOP_ACTION` in Rust. */
export const STOP = 'stop';
/** The action that gives the turn away (janggi, roadmap 24); must match `PASS_ACTION` in Rust. */
export const PASS = 'pass';
/** The action that lifts two enemy pawns that block each other off the board, before the move itself
 * (Byzantine chess, roadmap 43); must match `LIFT_ACTION` in Rust. It names the first pawn. */
export const LIFT = 'lift';

/** The action that sets some of a side's pieces out before the first move (roadmap 26); must match
 * `ARRANGE_ACTION` in Rust. `Move.promotion` names one of `VariantInfo.lineups`. */
export const ARRANGE = 'arrange';

/** The action that ends a turn of duck chess by putting the duck on `to` (roadmap 45); must match
 * `DUCK_ACTION` in Rust. */
export const DUCK = 'duck';

/** The action that turns up a covered piece, whoever it belongs to (banqi, roadmap 46); must match
 * `FLIP_ACTION` in Rust. */
export const FLIP = 'flip';

/** The action that puts a piece from the hand on the board; must match `DROP_ACTION` in Rust. */
export const DROP = 'drop';

/** The action that uses an item of the satchel on a square (roadmap 51); must match `USE_ACTION` in
 * Rust. `promotion` names the item. */
export const USE = 'use';

/** The action that captures without moving (roadmap 23); must match `FIRE_ACTION` in Rust. The only
 * action whose squares differ: it is played like a move, by picking the piece and its target. */
export const FIRE = 'fire';

/** Text form of a move, matching the Rust side: "e2e4", "e7e8=queen", "d1d1*ambush" or
 * "b4e4@air_force*fire". */
export function moveName(move: Move): string {
  const unit = move.unit ? `@${move.unit}` : '';
  const base = `${squareName(move.from)}${squareName(move.to)}${unit}`;
  const promoted = move.promotion ? `${base}=${move.promotion}` : base;
  return move.action ? `${promoted}*${move.action}` : promoted;
}

/**
 * Board squares in drawing order: rows from the top of the screen down, each row left to right.
 * White sees a8 in the top-left corner; Black sees the board turned around, with h1 there.
 */
export function displayRows(width: number, height: number, perspective: Color): Square[][] {
  const rows: Square[][] = [];
  for (let row = 0; row < height; row += 1) {
    const rank = perspective === 'White' ? height - 1 - row : row;
    const squares: Square[] = [];
    for (let column = 0; column < width; column += 1) {
      const file = perspective === 'White' ? column : width - 1 - column;
      squares.push({ file, rank });
    }
    rows.push(squares);
  }
  return rows;
}

// ---------- the board in a mirror (roadmap 47) ----------

let mirrored = false;

/** Boards of squares for two are drawn with left and right exchanged: only how they look changes. The
 * app sets it from the settings before it draws. */
export function setMirrored(on: boolean): void {
  mirrored = on;
}

const mirrors = (info: Pick<VariantInfo, 'geometry' | 'players'>): boolean =>
  mirrored && info.geometry === 'square' && info.players <= 2;

/** A direction of a file as this board shows it: 1, or -1 in the mirror. */
export function sideways(info: Pick<VariantInfo, 'geometry' | 'players'>): 1 | -1 {
  return mirrors(info) ? -1 : 1;
}

// ---------- players and board shapes (roadmap 15) ----------

/** Every colour, in turn order. */
export const COLORS: readonly Color[] = ['White', 'Black', 'Red', 'Blue', 'Green', 'Yellow'];

export function colorIndex(color: Color): number {
  return COLORS.indexOf(color);
}

/** The colours of a game of `players`, in turn order. */
export function playerColors(players: number): Color[] {
  return COLORS.slice(0, Math.max(2, players));
}

/** The colour to play: the one chosen when it plays in a game of `players`, else one drawn
 * from `random` (any non-negative integer). */
export function chooseColor(choice: string, players: number, random: number): Color {
  const colors = playerColors(players);
  return colors.find((color) => color === choice) ?? colors[random % colors.length] ?? 'White';
}

/** The colour a room is opened with: none (the host draws) unless the one chosen plays. */
export function roomColor(choice: string, players: number): Color | undefined {
  return playerColors(players).find((color) => color === choice);
}

/** The seats of the people at this computer (roadmap 24), in turn order. One person takes `color`
 * (drawn when it is "Random"); several take the seats `chosen`, filled up from the first ones. Nobody
 * plays when only bots do (roadmap 45). */
export function setupPeople(
  color: string,
  count: number,
  chosen: readonly string[],
  players: number,
  random: number,
): Color[] {
  if (count <= 0) return [];
  if (count === 1) return [chooseColor(color, players, random)];
  const colors = playerColors(players);
  const taken = colors.filter((entry) => chosen.includes(entry)).slice(0, count);
  for (const entry of colors) if (taken.length < count && !taken.includes(entry)) taken.push(entry);
  return colors.filter((entry) => taken.includes(entry));
}

/** Gives the seat `color` to a person or takes it back, with at least one person left. */
export function togglePerson(people: readonly Color[], color: Color): Color[] {
  if (!people.includes(color)) return COLORS.filter((entry) => entry === color || people.includes(entry));
  return people.length > 1 ? people.filter((entry) => entry !== color) : [...people];
}

/** The bot of one seat, where it is not the bot of all of them. */
export interface SeatBot {
  bot: string;
  level: number;
}

/** The seats of `NewGame` that have a bot of their own: seats of this game that no person takes, with
 * a bot that is still there and plays the variant. */
export function seatBots(
  chosen: Readonly<Record<string, SeatBot>>,
  people: readonly Color[],
  players: number,
  brains: readonly BrainInfo[],
  variantId: string,
): BotSeat[] {
  return playerColors(players)
    .filter((color) => !people.includes(color))
    .flatMap((color) => {
      const seat = chosen[color];
      const brain = seat && brains.find((entry) => entry.id === seat.bot);
      if (!brain || !brainSupports(brain, variantId)) return [];
      return [{ color, bot: seat.bot, level: requestedLevel(brain, seat.level) }];
    });
}

/** The people of a game on this computer: the seats without a bot. */
export function peopleOf(players: readonly PlayerInfo[]): Color[] {
  return players.filter((player) => !player.bot).map((player) => player.color);
}

/** Something in the game is hidden from the other players: the screen may only show the one whose
 * turn it is. */
export function hidesThings(info: Pick<VariantInfo, 'fog' | 'max_hidden'>): boolean {
  return info.fog || info.max_hidden > 0;
}

/** Whether one player may know something the others are not told: what stands where, or what a piece
 * was that they took face down (roadmap 44). Then the screen changes hands covered. */
export function hasSecrets(info: Pick<VariantInfo, 'fog' | 'max_hidden' | 'facedown' | 'covered'>): boolean {
  // Everybody sees a covered piece of banqi turned up, and nobody takes one before that.
  return hidesThings(info) || (info.facedown && info.covered === undefined);
}

// ---------- pieces that lie face down (roadmap 44, cờ úp) ----------

/** Whether the piece on `square` lies face down: its cell names what it moves like. */
export function liesDown(view: Pick<PlayerView, 'facedown'>, square: Square): boolean {
  return view.facedown?.squares.some((other) => sameSquare(other, square)) ?? false;
}

/** What the piece face down on `square` really is, once the game is over. */
export function reallyIs(view: Pick<PlayerView, 'facedown'>, square: Square): string | undefined {
  const index = view.facedown?.squares.findIndex((other) => sameSquare(other, square)) ?? -1;
  return index < 0 ? undefined : view.facedown?.real[index];
}

/** The pieces of a pool in words, "Xe ×2, Mã". */
export function underNames(info: Pick<VariantInfo, 'pieces'>, pieces: readonly HandPiece[]): string {
  const name = (kind: string): string => {
    const entry = info.pieces.find((piece) => piece.id === kind);
    return entry ? localName(entry) : kind;
  };
  return pieces.map(({ kind, count }) => (count > 1 ? `${name(kind)} ×${count}` : name(kind))).join(', ');
}

/** What may lie under the pieces of `color`, as far as the player knows: the pieces and how many of
 * each. Empty when none of theirs lies face down. A covered piece of banqi may be anybody's: its cell
 * has a colour that does not play, and what may lie under it is what is left of both sides. */
export function mayLieUnder(view: PlayerView, color: Color): readonly HandPiece[] {
  const pools = view.facedown?.pools ?? [];
  const plays = (other: Color): boolean => pools.some((pool) => pool.color === other);
  const down = view.facedown?.squares.some((square) => {
    const cell = cellAt(view, square);
    return cell.type === 'Piece' && (cell.color === color || !plays(cell.color));
  });
  if (!down) return [];
  if (plays(color)) return pools.find((pool) => pool.color === color)?.pieces ?? [];
  const counts = new Map<string, number>();
  for (const { kind, count } of pools.flatMap((pool) => pool.pieces)) counts.set(kind, (counts.get(kind) ?? 0) + count);
  return [...counts].map(([kind, count]) => ({ kind, count }));
}

/** The move that turns up the covered piece on `square`, when the player may do that now. */
export function flipMove(view: Pick<PlayerView, 'legal_moves'>, square: Square): Move | undefined {
  return actionFrom(view.legal_moves, square, FLIP);
}

/** Whether `color` plays with `other`: the same player, or the partner where two teams play
 * (bughouse, roadmap 46). */
export function sameSide(info: Pick<VariantInfo, 'partners'> | undefined, color: Color, other: Color): boolean {
  return color === other || info?.partners?.[colorIndex(color)] === other;
}

/** The two teams of a game that has them, each in turn order. */
export function teamsOf(info: Pick<VariantInfo, 'partners'>): [Color, Color][] {
  const teams: [Color, Color][] = [];
  info.partners?.forEach((partner, index) => {
    const color = COLORS[index];
    if (index < colorIndex(partner)) teams.push([color, partner]);
  });
  return teams;
}

/** The names of the two teams, "White and Red". */
export function teamNames(info: Pick<VariantInfo, 'partners'>): string[] {
  return teamsOf(info).map((team) => strings.joinList(team.map(colorName)));
}

/** The names of whoever wins with `color`: the player, or both of the team. */
function winnersOf(info: Pick<VariantInfo, 'partners'> | undefined, color: Color): string {
  const team = info ? teamsOf(info).find((entry) => entry.includes(color)) : undefined;
  return team ? strings.joinList(team.map(colorName)) : colorName(color);
}

/** The kinds of piece that change hands between partners: what one may ask the other for. */
export function callKinds(info: Pick<VariantInfo, 'pieces'>): PieceInfo[] {
  return info.pieces.filter((piece) => !piece.royal);
}

/** `call` with `kind` put on one of its lists, or taken off it. */
export function toggledCall(call: PartnerCall, list: keyof PartnerCall, kind: string): PartnerCall {
  const asked = call[list];
  return { ...call, [list]: asked.includes(kind) ? asked.filter((entry) => entry !== kind) : [...asked, kind] };
}

/** Who sits where at two tables side by side, from left to right on screen: the far sides above the
 * boards, the near ones below. Null for every other game. */
export function tableSeats(
  info: Pick<VariantInfo, 'partners'>,
  bottom: Color,
): { top: Color[]; bottom: Color[] } | null {
  // White and Red sit on the near side of the two boards, Blue and Black across from them.
  if (teamsOf(info).length === 0) return null;
  return facesUp(bottom)
    ? { top: ['Blue', 'Black'], bottom: ['White', 'Red'] }
    : { top: ['Red', 'White'], bottom: ['Black', 'Blue'] };
}

/** At two tables: whether `color` sits on White's side of the boards. */
function facesUp(color: Color): boolean {
  return color === 'White' || color === 'Red';
}

/** The player after `color` in turn order, without those who are out. */
export function nextPlayer(players: readonly PlayerInfo[], out: readonly Color[], color: Color): Color {
  const colors = players.map((player) => player.color);
  const at = colors.indexOf(color);
  for (let step = 1; step < colors.length; step += 1) {
    const next = colors[(at + step) % colors.length];
    if (next !== undefined && !out.includes(next)) return next;
  }
  return color;
}

/** How the players of the game on screen are named: by colour, by kingdom (Cờ Tam Quốc), or as in the
 * games of discs, where White's are red (xiangqi, roadmap 49). */
export type Naming = 'colors' | 'kingdoms' | 'red';
let naming: Naming = 'colors';

/** Names the players of the game on screen; the App sets it on each render, like the language. */
export function setNaming(next: Naming): void {
  naming = next;
}

/** The families of pieces that are red and black discs. */
const RED_FAMILIES: readonly string[] = ['xiangqi', 'banqi', 'janggi'];

/** The naming of the players of a variant: Cờ Tam Quốc names its three kingdoms, and two players with
 * the discs of xiangqi are red and black. */
export function namingOf(info: Pick<VariantInfo, 'geometry' | 'players' | 'pieces'> | undefined): Naming {
  if (info?.geometry === 'kingdoms') return 'kingdoms';
  const discs =
    info?.players === 2 && info.pieces.length > 0 && info.pieces.every((piece) => RED_FAMILIES.includes(piece.family));
  return discs ? 'red' : 'colors';
}

/** The games two play with the discs of xiangqi and nothing else; `logic.test.ts` holds them against
 * the data. */
const RED_GAMES: readonly string[] = ['banqi', 'janggi', 'xiangqi', 'xiangqi-facedown', 'xiangqi-fog'];

/** The same where only the id of the game is known: in the menu, among the saved games. */
export function gameNaming(id: string): Naming {
  if (id === 'red-cliffs' || id.startsWith('three-kingdoms') || id.endsWith(`-${KINGDOMS_BOARD}`)) return 'kingdoms';
  return RED_GAMES.includes(id) || /^classic(_.+)?-(xiangqi|janggi)$/.test(id) ? 'red' : 'colors';
}

/** The name of a colour in the current language, where the players are named so. */
export function nameIn(how: Naming, color: Color): string {
  const index = colorIndex(color);
  const own =
    how === 'kingdoms'
      ? strings.kingdomNames[index]
      : how === 'red' && color === 'White'
        ? strings.colorNames[colorIndex('Red')]
        : undefined;
  return own ?? strings.colorNames[index] ?? color;
}

/** The name of a colour in the game on screen. */
export function colorName(color: Color): string {
  return nameIn(naming, color);
}

/** The name of a side on a board that is only being set up: no game is open there to name the sides. */
export function sideName(info: Pick<VariantInfo, 'geometry' | 'players' | 'pieces'>, color: Color): string {
  return nameIn(namingOf(info), color);
}

/** A player's own coordinates of a board square: the inverse of `board = m · own + t`. */
export function ownCoordinates(frame: FrameInfo, square: Square): [number, number] {
  const [[a, b], [c, d]] = frame.m;
  const det = a * d - b * c;
  const x = square.file - frame.t[0];
  const y = square.rank - frame.t[1];
  // `+ 0` turns -0 into 0.
  return [(d * x - b * y) * det + 0, (-c * x + a * y) * det + 0];
}

/** The board square of a player's own coordinates. */
export function boardSquare(frame: FrameInfo, file: number, rank: number): Square {
  const [[a, b], [c, d]] = frame.m;
  return { file: a * file + b * rank + frame.t[0], rank: c * file + d * rank + frame.t[1] };
}

/**
 * The board as rows on screen, top row first, seen from `perspective`. Two players: White at the
 * bottom, Black's board turned half a turn as usual. More players on squares: the board is turned
 * so that the player's own side is at the bottom.
 */
export function boardRows(info: VariantInfo, perspective: Color): Square[][] {
  const frame = info.frames[colorIndex(perspective)];
  if (info.players <= 2 || info.geometry !== 'square' || !frame) {
    const rows = displayRows(info.width, info.height, perspective);
    return mirrors(info) ? rows.map((row) => row.reverse()) : rows;
  }
  // Two tables stay side by side: they are only turned round as a whole.
  if (info.partners?.length) return displayRows(info.width, info.height, facesUp(perspective) ? 'White' : 'Black');
  const rows: Square[][] = [];
  for (let row = 0; row < info.height; row += 1) {
    const squares: Square[] = [];
    for (let column = 0; column < info.width; column += 1) {
      squares.push(boardSquare(frame, column, info.height - 1 - row));
    }
    rows.push(squares);
  }
  return rows;
}

/** What is written on the squares at the edge of a board, by square name. */
export interface EdgeLabel {
  /** In the top left corner: names the row on screen. */
  row?: string;
  /** In the bottom right corner: names the column on screen. */
  column?: string;
  /** Where the files are counted: the number of the column for the player at the bottom of the screen. */
  near?: string;
  /** The same for the player at the top, on the highest square of the column. */
  far?: string;
}

/**
 * The coordinates round a board of squares: each row is named on its first square on screen, each
 * column on its lowest. Squares cut from the board (`hole`) are passed over, so that a diamond or a
 * cross names all its rows. A side player of four sees the board turned a quarter: there a row is
 * a file, and is named by its letter. With `counted` (`VariantInfo.counted_files`) each column also
 * has its number from the right hand of either player, as the moves of xiangqi are written.
 */
export function edgeLabels(
  rows: Square[][],
  hole: (square: Square) => boolean,
  counted = false,
): Map<string, EdgeLabel> {
  const labels = new Map<string, EdgeLabel>();
  const first = rows[0]?.[0];
  const next = rows[0]?.[1];
  const turned = first !== undefined && next !== undefined && first.rank !== next.rank;
  const add = (square: Square | undefined, label: (name: { file: string; rank: string }) => EdgeLabel): void => {
    if (!square) return;
    const name = squareName(square);
    labels.set(name, { ...labels.get(name), ...label({ file: name[0] ?? '', rank: String(square.rank + 1) }) });
  };
  for (const row of rows) {
    add(
      row.find((square) => !hole(square)),
      ({ file, rank }) => ({ row: turned ? file : rank }),
    );
  }
  const upwards = [...rows].reverse();
  const width = rows[0]?.length ?? 0;
  // White counts its files from the last one, Black from the first: each from its own right hand.
  const whiteBelow = upwards[0]?.[0]?.rank === 0;
  const count = (square: Square, white: boolean): string => String(white ? width - square.file : square.file + 1);
  for (let column = 0; column < width; column += 1) {
    const nearest = (from: Square[][]): Square | undefined =>
      from.map((row) => row[column]).find((square) => square !== undefined && !hole(square));
    const low = nearest(upwards);
    const high = nearest(rows);
    add(low, ({ file, rank }) => ({ column: turned ? rank : file }));
    if (!counted || !low || !high) continue;
    add(low, () => ({ near: count(low, whiteBelow) }));
    add(high, () => ({ far: count(high, !whiteBelow) }));
  }
  return labels;
}

/** Where one cell of a hexagonal board goes, in percent of the board's width and height. */
export interface HexCell {
  square: Square;
  left: number;
  top: number;
}

export interface HexLayout {
  cells: HexCell[];
  /** Width and height of one cell, in percent of the board. */
  width: number;
  height: number;
  /** Width over height of the whole board. */
  aspect: number;
}

/**
 * Flat-topped hexagons in axial coordinates around the middle cell, turned so that the player's
 * corner is at the bottom: `x = 1.5 q`, `y = √3 (r + q / 2)` (up). Cells outside the hexagon are
 * left out.
 */
export function hexLayout(info: VariantInfo, perspective: Color): HexLayout {
  const c = Math.floor(info.width / 2);
  const frame = info.frames[colorIndex(perspective)] ?? {
    m: [
      [1, 0],
      [0, 1],
    ],
    t: [0, 0],
  };
  const totalWidth = 3 * c + 2;
  const totalHeight = Math.sqrt(3) * (2 * c + 1);
  const cells: HexCell[] = [];
  for (let rank = 0; rank < info.height; rank += 1) {
    for (let file = 0; file < info.width; file += 1) {
      const q0 = file - c;
      const r0 = rank - c;
      if (Math.abs(q0) > c || Math.abs(r0) > c || Math.abs(q0 + r0) > c) continue;
      const square = { file, rank };
      const [ownFile, ownRank] = ownCoordinates(frame, square);
      const q = ownFile - c;
      const r = ownRank - c;
      const x = 1.5 * q;
      const y = -Math.sqrt(3) * (r + q / 2);
      cells.push({
        square,
        left: ((x + 1.5 * c) / totalWidth) * 100,
        top: ((y + Math.sqrt(3) * c) / totalHeight) * 100,
      });
    }
  }
  return { cells, width: (2 / totalWidth) * 100, height: 100 / (2 * c + 1), aspect: totalWidth / totalHeight };
}

/** One cell of a round board: a box centred on the cell and big enough for all of it, in percent of
 * the board, and the outline of the cell inside the box. */
export interface RoundCell extends HexCell {
  /** Width and height of the box. */
  box: number;
  /** How wide the thing in the middle of the cell may be: a piece, a mark. */
  size: number;
  /** CSS `clip-path` of the cell in its box. */
  clip: string;
}

export interface RoundLayout {
  cells: RoundCell[];
  /** The size of a cell at the rim, for arrows and circles. */
  width: number;
  height: number;
  aspect: number;
  /** Radius of the rim and of the middle, which is no cell. */
  rim: number;
  middle: number;
  /** The letters of the sectors, round the rim. */
  letters: { text: string; x: number; y: number }[];
  /** The numbers of the rings, each in the corner of a cell of the viewer's first sector. */
  numbers: { text: string; square: Square; x: number; y: number }[];
  /** The lines that go over the middle, from between two sectors to the other side. */
  spokes: { x1: number; y1: number; x2: number; y2: number }[];
}

/** The radius of the rim of a round board, in percent: the letters go outside it. */
const ROUND_RIM = 46.4;
/** How wide a cell of the innermost ring is for its depth. */
const ROUND_NARROWEST = 0.8;

/** How far round the board the middle of the cell of `square` is from the bottom of the screen, in
 * radians, to the right first, with the sectors of `bottom` at the bottom. */
function roundAngle(info: Pick<VariantInfo, 'width' | 'players'>, file: number, bottom: Color): number {
  const slice = info.width / Math.max(1, info.players);
  return (2 * Math.PI * (file + 0.5 - slice * (colorIndex(bottom) + 0.5))) / info.width;
}

/**
 * A round board (roadmap 41): `file` is the sector and `rank` the ring, 0 at the rim. The sectors of
 * the player go at the bottom, their first one on the left, as the files of a board of squares. The
 * middle, where a move goes over to the other side, is a small disc.
 */
export function roundLayout(info: VariantInfo, perspective: Color): RoundLayout {
  const { width: sectors, height: rings } = info;
  // As deep as the rings can be while the narrowest cells still have ROUND_NARROWEST of their depth.
  const depth = ROUND_RIM / (rings + (ROUND_NARROWEST * sectors) / (2 * Math.PI) - 0.5);
  const middle = ROUND_RIM - rings * depth;
  const half = Math.PI / sectors;
  const at = (radius: number, angle: number): { x: number; y: number } => ({
    x: 50 + radius * Math.sin(angle),
    y: 50 + radius * Math.cos(angle),
  });
  const steps = [-1, -0.5, 0, 0.5, 1];
  const cells: RoundCell[] = [];
  for (let rank = 0; rank < rings; rank += 1) {
    const outer = ROUND_RIM - rank * depth;
    const inner = outer - depth;
    for (let file = 0; file < sectors; file += 1) {
      const angle = roundAngle(info, file, perspective);
      const centre = at((outer + inner) / 2, angle);
      const outline = [
        ...steps.map((step) => at(outer, angle + step * half)),
        ...[...steps].reverse().map((step) => at(inner, angle + step * half)),
      ];
      const reach = Math.max(
        ...outline.map((point) => Math.max(Math.abs(point.x - centre.x), Math.abs(point.y - centre.y))),
      );
      const inBox = (value: number, middleOf: number): string =>
        `${(((value - middleOf) / reach + 1) * 50).toFixed(2)}%`;
      cells.push({
        square: { file, rank },
        left: centre.x - reach,
        top: centre.y - reach,
        box: 2 * reach,
        size: Math.min(depth, (outer + inner) * Math.sin(half)),
        clip: `polygon(${outline.map((point) => `${inBox(point.x, centre.x)} ${inBox(point.y, centre.y)}`).join(', ')})`,
      });
    }
  }
  const letters = [];
  for (let file = 0; file < sectors; file += 1) {
    letters.push({ text: String.fromCharCode(97 + file), ...at(ROUND_RIM + 1.9, roundAngle(info, file, perspective)) });
  }
  const first = (sectors / Math.max(1, info.players)) * colorIndex(perspective);
  const numbers = [];
  for (let rank = 0; rank < rings; rank += 1) {
    const radius = ROUND_RIM - (rank + 0.2) * depth;
    // As far from the edge of the sector as from the outer edge of the ring, or nearly.
    const angle = roundAngle(info, first - 0.5, perspective) + (0.24 * depth) / radius;
    numbers.push({ text: String(rank + 1), square: { file: first, rank }, ...at(radius, angle) });
  }
  const spokes = [];
  for (let file = 0; file < sectors / 2; file += 1) {
    const a = at(middle, roundAngle(info, file, perspective) + half);
    spokes.push({ x1: a.x, y1: a.y, x2: 100 - a.x, y2: 100 - a.y });
  }
  return { cells, width: depth, height: depth, aspect: 1, rim: ROUND_RIM, middle, letters, numbers, spokes };
}

/** The way the cells of a board lie on the screen: a grid of squares, or cells placed one by one. */
export interface Placement {
  /** The class of the board that says its shape. */
  shape: '' | 'hex' | 'kingdoms' | 'round';
  /** CSS of the board. `--files` lets the stylesheet size pieces from the width of one cell. */
  board: Record<string, string | number>;
  /** CSS of each cell by name; null on a grid. */
  cells: Map<string, Record<string, string | number>> | null;
  /** The squares as they are written down, row by row; those placed one by one are one row. */
  rows: Square[][];
}

/** How the board of a variant is drawn with the pieces of `bottom` at the bottom. */
export function boardPlacement(info: VariantInfo, bottom: Color): Placement {
  if (info.geometry === 'round') {
    const layout = roundLayout(info, bottom);
    const cells = layout.cells.map((cell): [string, Record<string, string | number>] => [
      squareName(cell.square),
      {
        left: `${cell.left}%`,
        top: `${cell.top}%`,
        width: `${cell.box}%`,
        height: `${cell.box}%`,
        // What stands on the cell has the room of the widest square in it.
        padding: `${(cell.box - cell.size) / 2}%`,
        clipPath: cell.clip,
        '--files': 100 / cell.size,
      },
    ]);
    return {
      shape: 'round',
      board: { '--files': 100 / layout.width, '--ranks': 100 / layout.height, aspectRatio: '1' },
      cells: new Map(cells),
      rows: [layout.cells.map((cell) => cell.square)],
    };
  }
  if (info.geometry === 'hex' || info.geometry === 'kingdoms') {
    const hex = info.geometry === 'hex';
    const layout = hex ? hexLayout(info, bottom) : kingdomsLayout(info, bottom);
    return {
      shape: info.geometry,
      board: {
        // One hexagon is as wide as a square of a board this many files wide; on the board of the
        // three kingdoms the space between two points is a square.
        '--files': hex ? (3 * Math.floor(info.width / 2) + 2) / Math.sqrt(3) : 100 / layout.width,
        '--ranks': hex ? info.height : 100 / layout.height,
        aspectRatio: `${layout.aspect}`,
      },
      cells: new Map(
        layout.cells.map((cell) => [
          squareName(cell.square),
          { left: `${cell.left}%`, top: `${cell.top}%`, width: `${layout.width}%`, height: `${layout.height}%` },
        ]),
      ),
      rows: [layout.cells.map((cell) => cell.square)],
    };
  }
  return {
    shape: '',
    board: {
      '--files': info.width,
      '--ranks': info.height,
      gridTemplateColumns: `repeat(${info.width}, 1fr)`,
      // Rows of their own share of the height: rows as tall as the squares' own width left
      // a dark line between some of them where the height does not divide evenly (9x10).
      gridTemplateRows: `repeat(${info.height}, 1fr)`,
      aspectRatio: `${info.width} / ${info.height}`,
    },
    cells: null,
    rows: boardRows(info, bottom),
  };
}

/** The colour of a cell. Hexagons come in three, so that no two neighbours share one. */
export function cellShade(info: Pick<VariantInfo, 'geometry'>, square: Square): 'dark' | 'light' | 'mid' {
  if (info.geometry === 'hex') return (['dark', 'light', 'mid'] as const)[(((square.file - square.rank) % 3) + 3) % 3];
  return (square.file + square.rank) % 2 === 0 ? 'dark' : 'light';
}

/** The zones worth a word: not the promotion zone of the ring pawns where they never promote. */
export function toldZones(info: Pick<VariantInfo, 'zones' | 'pieces'>): VariantInfo['zones'] {
  const promotes = info.pieces.some((piece) => piece.promotes_in === 'far_line' && piece.promotes_to.length > 0);
  return info.zones.filter((zone) => zone.id !== 'far_line' || promotes);
}

/** Whether pieces go over the middle of this board (roadmap 41): a round one, unless its pawns are
 * those that go round a ring, whose middle is a hole. */
export function crossesMiddle(info: Pick<VariantInfo, 'geometry' | 'pieces'>): boolean {
  return info.geometry === 'round' && !info.pieces.some((piece) => piece.family === 'circular');
}

/** True on a square that is not part of the board (the `void` tile): the cut corners of a cross
 * or an octagon, the hole in a ring. */
export function isHole(info: VariantInfo, view: PlayerView, square: Square): boolean {
  return info.tiles[tileAt(view, square)]?.id === 'void';
}

/** The cell of a square. Squares outside the view are reported as fog. */
export function cellAt(view: PlayerView, square: Square): ViewCell {
  const inside = square.file >= 0 && square.file < view.width && square.rank >= 0 && square.rank < view.height;
  return (inside ? view.cells[square.rank * view.width + square.file] : undefined) ?? { type: 'Fog' };
}

export function isOwnPiece(view: PlayerView, square: Square): boolean {
  const cell = cellAt(view, square);
  return cell.type === 'Piece' && cell.color === view.perspective;
}

/** True for what is played by picking a piece and a square: displacements and shots. */
function hasTarget(move: Move): boolean {
  return !move.action || move.action === FIRE;
}

/** The legal displacements and shots that start on `from`. Actions such as the ambush are not
 * included. */
export function movesFrom(moves: readonly Move[], from: Square): Move[] {
  return moves.filter((move) => hasTarget(move) && sameSquare(move.from, from));
}

/**
 * The legal displacements and shots from `from` to `to`. More than one means the player has to
 * pick: a promotion, or which of the pieces on the square goes and whether it only fires (roadmap
 * 23). Other actions are left out, so clicking a piece twice never triggers one by accident.
 */
export function movesBetween(moves: readonly Move[], from: Square, to: Square): Move[] {
  return moves.filter((move) => hasTarget(move) && sameSquare(move.from, from) && sameSquare(move.to, to));
}

/** The move that puts the duck on `square`, where the turn has come to that (roadmap 45). */
export function duckMove(view: Pick<PlayerView, 'legal_moves'>, square: Square): Move | undefined {
  return view.legal_moves.find((move) => move.action === DUCK && sameSquare(move.to, square));
}

/** The moves that place the duck. */
export function duckMoves(moves: readonly Move[]): Move[] {
  return moves.filter((move) => move.action === DUCK);
}

/** The move that passes the turn, when the rules offer it. */
export function passMove(moves: readonly Move[]): Move | undefined {
  return moves.find((move) => move.action === PASS);
}

/** Two enemy pawns the player may lift off the board before moving. */
export interface Lift {
  mv: Move;
  /** Where they stand; only the first when the board leaves a doubt about the second. */
  squares: Square[];
}

/** The pairs of enemy pawns the player may lift now. The host names the first pawn of a pair; the
 * other one stands beside it on the same ring. */
export function liftsOf(info: Pick<VariantInfo, 'blocked_pair'>, view: PlayerView, moves: readonly Move[]): Lift[] {
  const kindAt = (square: Square): string | null => {
    const cell = cellAt(view, square);
    return cell.type === 'Piece' && cell.color !== view.perspective ? cell.kind : null;
  };
  return moves
    .filter((move) => move.action === LIFT)
    .map((mv) => {
      const beside = [1, view.width - 1]
        .map((step) => ({ file: (mv.from.file + step) % view.width, rank: mv.from.rank }))
        .filter((square) => kindAt(square) === info.blocked_pair[1]);
      return { mv, squares: beside.length === 1 ? [mv.from, ...beside] : [mv.from] };
    });
}

/** One of the ways the player may set the pieces out before the game (janggi, roadmap 26). */
export interface Arrangement {
  mv: Move;
  id: string;
  name: string;
  /** The pieces, by id, from left to right as the player sees them. */
  pieces: string[];
}

/** The ways the player may set the pieces out now: empty once the game runs, and while somebody
 * else is choosing. */
export function arrangements(info: Pick<VariantInfo, 'lineups'>, moves: readonly Move[]): Arrangement[] {
  return info.lineups.flatMap((lineup) => {
    const mv = moves.find((move) => move.action === ARRANGE && move.promotion === lineup.id);
    return mv ? [{ mv, id: lineup.id, name: localName(lineup), pieces: lineup.pieces }] : [];
  });
}

/** The action `action` of the piece on `from`, when the host offers it. */
export function actionFrom(moves: readonly Move[], from: Square, action: string): Move | undefined {
  return moves.find((move) => move.action === action && sameSquare(move.from, from));
}

/** The legal drops of a piece of `kind` from the player's hand (roadmap 22). */
export function dropsOf(moves: readonly Move[], kind: string): Move[] {
  return moves.filter((move) => move.action === DROP && move.promotion === kind);
}

/** The squares the item `item` of the player's satchel may be used on now (roadmap 51). */
export function usesOf(moves: readonly Move[], item: string): Move[] {
  return moves.filter((move) => move.action === USE && move.promotion === item);
}

/** What the player carries (roadmap 51): each kind of item once, in the order it was got, with how
 * many of it there are. */
export function satchelOf(
  info: Pick<VariantInfo, 'items'>,
  view: Pick<PlayerView, 'items'>,
): { item: ItemDef; count: number }[] {
  const carried: { item: ItemDef; count: number }[] = [];
  for (const id of view.items ?? []) {
    const known = carried.find((entry) => entry.item.id === id);
    const item = known ? undefined : info.items?.find((entry) => entry.id === id);
    if (known) known.count += 1;
    else if (item) carried.push({ item, count: 1 });
  }
  return carried;
}

/** An item in the list of moves (roadmap 51): the host writes `rock_wall@e4`, the list shows its name. */
export function itemMoveText(info: Pick<VariantInfo, 'items'>, notation: string): string {
  const at = notation.indexOf('@');
  const item = at > 0 ? info.items?.find((entry) => entry.id === notation.slice(0, at)) : undefined;
  return item ? `${localName(item)} @${notation.slice(at + 1)}` : notation;
}

/** The pieces `color` holds in hand as the view shows them: null when they are hidden from the
 * player, undefined in a variant without drops. */
export function handOf(info: VariantInfo, view: PlayerView, color: Color): readonly HandPiece[] | null | undefined {
  if (!info.drops) return undefined;
  if (view.hands) return view.hands.find((hand) => hand.color === color)?.pieces ?? null;
  return color === view.perspective ? view.hand : (view.opponent_hand ?? null);
}

/** What the piece on `square` goes back to when it is taken: the id of the piece it promoted
 * from, under a variant with drops. */
export function promotedFrom(view: PlayerView, square: Square): string | undefined {
  return view.promoted.find((entry) => sameSquare(entry.square, square))?.from;
}

// ---------- combined arms (roadmap 23, Cờ Tư Lệnh) ----------

/** The pieces on board of the carrier on `square`, as the view shows them. */
export function carriedAt(view: Pick<PlayerView, 'carried'>, square: Square): string[] {
  return view.carried.find((entry) => sameSquare(entry.square, square))?.pieces ?? [];
}

/** Whether the variant has pieces that carry, shoot without moving, meet anti-air fire or become
 * heroes. Only such a variant asks which piece of a square goes. */
export function hasCombinedArms(info: Pick<VariantInfo, 'pieces'>): boolean {
  return info.pieces.some(
    (piece) =>
      piece.carries > 0 || piece.airborne || piece.hero !== '' || piece.moves.some((rule) => rule.remote !== undefined),
  );
}

/** The name of a piece with the letter the move list writes for it. Only for the pieces drawn
 * without their letter, the discs of Cờ Tư Lệnh: the other pictures carry it. */
export function pieceTitle(piece: PieceInfo): string {
  return piece.family === 'commander' ? `${localName(piece)} (${letterOf(piece)})` : localName(piece);
}

/** Names of piece kinds in the current language, as a list. */
export function kindNames(info: Pick<VariantInfo, 'pieces'>, kinds: readonly string[]): string {
  return strings.joinList(
    kinds.map((kind) => localName(info.pieces.find((piece) => piece.id === kind) ?? { name: kind, name_en: kind })),
  );
}

/** The piece ids `move.unit` names, the one that carries the other first; none when the whole square
 * moves. */
export function unitKinds(move: Pick<Move, 'unit'>): string[] {
  return move.unit ? move.unit.split('+') : [];
}

/** One of the choices between two squares: who goes, with what on board, and how. */
export interface UnitOption {
  move: Move;
  /** The kind that goes. */
  kind: string;
  /** What goes along on board of it. */
  cargo: string[];
  /** The pieces it leaves behind on the square: empty when everything goes. */
  stays: string[];
  /** It fires at the square and stays where it is. */
  fire: boolean;
}

/** The choices `moves` (all between the same two squares) give the player. */
export function unitOptions(view: PlayerView, moves: readonly Move[]): UnitOption[] {
  return moves.map((move) => {
    const cell = cellAt(view, move.from);
    const all = [cell.type === 'Piece' ? cell.kind : '', ...carriedAt(view, move.from)];
    const [kind = '', ...cargo] = move.unit ? unitKinds(move) : all;
    const stays = [...all];
    for (const gone of [kind, ...cargo]) stays.splice(stays.indexOf(gone), 1);
    return { move, kind, cargo, stays, fire: move.action === FIRE };
  });
}

/** One of those choices in words: who goes, then what it does there when that is not plain. */
export function unitOptionText(info: VariantInfo, view: PlayerView, option: UnitOption): string {
  const piece = info.pieces.find((entry) => entry.id === option.kind);
  const name = kindNames(info, [option.kind]);
  const together = kindNames(info, [option.kind, ...option.cargo]);
  let who = name;
  if (option.cargo.length > 0) who = option.stays.length > 0 ? strings.unitSome(together) : strings.unitAll(together);
  else if (option.stays.length > 0) who = strings.unitOnly(name);
  const target = cellAt(view, option.move.to);
  let how = '';
  if (option.fire) how = piece?.tags.includes('aircraft') ? strings.unitBombs : strings.unitFires;
  else if (target.type === 'Piece') {
    const other = kindNames(info, [target.kind]);
    // A guest that changes places never goes on board of anything (roadmap 40).
    const swaps = piece?.moves.some((rule) => rule.kind === 'swap');
    how =
      target.color !== view.perspective
        ? strings.unitTakes
        : swaps
          ? strings.unitSwaps(other)
          : strings.unitBoards(other);
  }
  return how ? `${who}: ${how}` : who;
}

/** The pieces that may still leave `view.continuation.square` in this turn (roadmap 23), each kind
 * once; empty when the turn is not of that sort. */
export function deployable(view: PlayerView): string[] {
  const going = view.continuation;
  if (!going?.deploy) return [];
  const cell = cellAt(view, going.square);
  const kinds = cell.type === 'Piece' ? [cell.kind, ...carriedAt(view, going.square)] : [];
  for (const spent of going.spent) {
    const index = kinds.indexOf(spent);
    if (index >= 0) kinds.splice(index, 1);
  }
  // A piece may also go along with another one, or with all that is left.
  const able = new Set(
    movesFrom(view.legal_moves, going.square).flatMap((move) => (move.unit ? unitKinds(move) : kinds)),
  );
  return [...new Set(kinds)].filter((kind) => able.has(kind));
}

/** What `color` has scored, as the player bar shows it; null when the variant counts no points
 * (roadmap 25). Where the pieces kept count, Black's start for moving second is included; in the
 * second game of a match (roadmap 27) also what the player has in the whole match. */
export function pointsBadge(
  info: Pick<VariantInfo, 'points'>,
  view: PlayerView,
  color: Color,
  series?: SeriesView,
): string | null {
  const points = view.points[colorIndex(color)];
  if (points === undefined || !info.points) return null;
  const earlier = series && series.game > 1 ? series.earlier[colorIndex(color)] : undefined;
  return (
    strings.pointsShown(points + (color === 'Black' ? info.points.second_tenths / 10 : 0)) +
    (earlier === undefined ? '' : strings.seriesTotal(earlier + points))
  );
}

/** What the points of the player bar stand for, in words. */
export function pointsTitle(info: Pick<VariantInfo, 'points'>): string {
  return info.points?.counts === 'kept' ? strings.pointsKeptTitle(info.points.second_tenths / 10) : strings.pointsTitle;
}

/** Whether the setup `choice` can be played as a match of two games for points (roadmap 27). */
export function countsPoints(choice: { mode: string; variant: string }, variants: readonly VariantSummary[]): boolean {
  return (
    setupKind(choice.mode) === 'preset' && variants.find((variant) => variant.id === choice.variant)?.points === true
  );
}

/** Where a match of two games stands, in words: while a game runs, between the games, and at the
 * end. `name` is what a player is called; `you` is null where several people share the screen. */
export function seriesText(
  series: SeriesView,
  players: readonly Color[],
  over: boolean,
  name: (color: Color) => string,
  you: Color | null,
): string {
  // Your own points first.
  const order = you === null ? players : [...players].sort((a, b) => Number(b === you) - Number(a === you));
  const sides = order.map((color) => strings.seriesSide(name(color), series.total[colorIndex(color)] ?? 0)).join(', ');
  if (!series.decided) return over ? strings.seriesHalf(sides) : strings.seriesStanding(series.game, sides);
  if (series.winner === undefined) return strings.seriesDrawn(sides);
  if (you === null) return strings.seriesWinner(name(series.winner), sides);
  return series.winner === you ? strings.seriesWon(sides) : strings.seriesLost(sides);
}

/** What the button for another game in the room says. */
export function rematchLabel(series: SeriesView | undefined): string {
  if (!series) return strings.rematch;
  return series.decided ? strings.seriesNew : strings.seriesNext;
}

/** Where the pieces kept count, the points mostly come in when the game would be drawn: only the
 * last turns before the limit are worth counting down. */
const KEPT_COUNTDOWN = 25;

/** How many turns the side to move has left before the points decide the game; null when they never
 * do, or when it is over. */
export function turnsToPoints(info: VariantInfo, view: PlayerView): number | null {
  if (!info.points || view.outcome) return null;
  const turns = Math.max(0, Math.ceil((info.points.at_ply - view.ply) / 2));
  return info.points.counts === 'kept' && turns > KEPT_COUNTDOWN ? null : turns;
}

/** The rule of the points in words, with what the pieces are worth, the dearest first. */
function pointsLine(info: VariantInfo): string | null {
  if (!info.points) return null;
  const heroes = new Set(info.pieces.map((piece) => piece.hero).filter(Boolean));
  const worth = new Map<number, string[]>();
  info.pieces.forEach((piece, index) => {
    const value = info.points?.values[index] ?? 0;
    // A hero is worth what it was: name each sort of piece once.
    if (!heroes.has(piece.id)) worth.set(value, [...(worth.get(value) ?? []), localName(piece)]);
  });
  const groups = [...worth].sort(([a], [b]) => b - a).map(([value, names]) => `${strings.joinList(names)} ${value}`);
  const turnsEach = Math.ceil(info.points.at_ply / 2);
  if (info.points.counts === 'kept')
    return strings.pointsKeptRule(turnsEach, groups.join('; '), info.points.second_tenths / 10);
  const lines = [strings.pointsRule(turnsEach, groups.join('; '), info.points.bonus)];
  if (info.losses.length === 0) lines.unshift(strings.onlyRoyalRule);
  if (info.fog) lines.push(strings.pointsRuleFog);
  return lines.join(' ');
}

/** The moves counted towards a draw, on the bar of the side that counts (makruk); else null. */
export function countBadge(view: PlayerView, color: Color): string | null {
  return view.count && view.count.color === color ? strings.countShown(view.count.count, view.count.limit) : null;
}

/** The portal the player's own last move went through, with where the piece came out; null when it
 * went through none. Castling as in Chess960 also names a square the king does not end on. */
export function portalUsed(view: PlayerView, info: VariantInfo): { portal: Square; landing: Square } | null {
  const move = view.my_last_move;
  const landing = view.my_last_landing;
  if (!move || move.action || !landing || view.collision || view.shot_down || sameSquare(move.to, landing)) return null;
  const portals = view.portals ?? info.portals;
  const isEnd = portals.some((portal) => sameSquare(portal.a, move.to) || sameSquare(portal.b, move.to));
  return info.fischer_castling && !isEnd ? null : { portal: move.to, landing };
}

/**
 * The squares to tint for the player's own last move: where it started and where the piece
 * really ended, which the host reports (the other end of a portal, or the square where a hidden
 * piece stopped it). A portal that was used is tinted too. An action only marks its own square.
 */
export function myLastSquares(view: PlayerView): Square[] {
  const move = view.my_last_move;
  if (!move) return [];
  const end = view.collision?.landed ?? view.my_last_landing ?? move.to;
  const squares = [move.from];
  // The piece went through: the square that was clicked is not where it stands.
  if (!view.collision && !sameSquare(move.to, end)) squares.push(move.to);
  squares.push(end);
  return squares.filter((square, index) => squares.findIndex((other) => sameSquare(other, square)) === index);
}

// ---------- map ----------

/** The tile index under a square; 0 (plain) outside the board. */
export function tileAt(view: PlayerView, square: Square): number {
  const inside = square.file >= 0 && square.file < view.width && square.rank >= 0 && square.rank < view.height;
  return (inside ? view.tiles[square.rank * view.width + square.file] : undefined) ?? 0;
}

/** The number of the portal a square belongs to (0 for the first one), or -1. */
export function portalIndexAt(portals: readonly Portal[], square: Square): number {
  return portals.findIndex((portal) => sameSquare(portal.a, square) || sameSquare(portal.b, square));
}

/** The other end of the portal on `square`, if there is one. */
export function portalExit(portals: readonly Portal[], square: Square): Square | null {
  for (const portal of portals) {
    if (sameSquare(portal.a, square)) return portal.b;
    // The far end of a one-way portal is not an entrance.
    if (sameSquare(portal.b, square) && !portal.one_way) return portal.a;
  }
  return null;
}

/**
 * Where the pieces of `targets` would come out: the far end of every free portal square among
 * the targets. This is a hint only; the host decides where a piece lands.
 */
export function portalLandings(view: PlayerView, portals: readonly Portal[], targets: readonly Move[]): Square[] {
  const landings: Square[] = [];
  for (const move of targets) {
    const exit = portalExit(portals, move.to);
    if (!exit || cellAt(view, move.to).type !== 'Empty') continue;
    if (!landings.some((square) => sameSquare(square, exit))) landings.push(exit);
  }
  return landings;
}

/** Where the portals are now: the ones that move are in the view, the others in the variant. */
export function portalsNow(info: Pick<VariantInfo, 'portals'>, view: Pick<PlayerView, 'portals'>): Portal[] {
  return view.portals ?? info.portals;
}

/** "a4 ↔ h5", or "a4 → h5" for a one-way portal. */
export function portalEnds(portal: Portal): string {
  return `${squareName(portal.a)} ${portal.one_way ? '→' : '↔'} ${squareName(portal.b)}`;
}

/** The schedule of portals that move in words, or null when they stay (roadmap 24). */
export function portalCycleLine(info: Pick<VariantInfo, 'portal_cycle'>): string | null {
  if (!info.portal_cycle) return null;
  const stops = info.portal_cycle.stops.map((stop) =>
    stop.length > 0 ? stop.map(portalEnds).join(', ') : strings.portalsClosed,
  );
  return strings.portalCycle(info.portal_cycle.every, stops.join('; '));
}

/** How many plies are left before the map changes, or null when it never does again. */
export function pliesToTerrainChange(view: PlayerView): number | null {
  if (view.next_terrain_change === undefined || view.outcome) return null;
  return Math.max(0, view.next_terrain_change - view.ply);
}

/** The squares whose tile is different after the next scheduled change of the map. */
export function upcomingChanges(info: VariantInfo, view: PlayerView): Square[] {
  const ply = view.next_terrain_change;
  if (ply === undefined || view.outcome) return [];
  const squares: Square[] = [];
  for (const event of info.events) {
    const due = event.every === 0 ? ply === event.first : ply >= event.first && (ply - event.first) % event.every === 0;
    if (!due) continue;
    for (const change of event.set) {
      if (tileAt(view, change.square) === change.tile) continue;
      if (!squares.some((square) => sameSquare(square, change.square))) squares.push(change.square);
    }
  }
  // Where the portals open next, and the ends that close.
  const cycle = info.portal_cycle;
  if (cycle && ply % cycle.every === 0) {
    const next = cycle.stops[(ply / cycle.every) % cycle.stops.length] ?? [];
    const now = portalsNow(info, view);
    for (const [there, other] of [
      [next, now],
      [now, next],
    ]) {
      for (const square of there.flatMap((portal) => [portal.a, portal.b])) {
        if (portalIndexAt(other, square) < 0 && !squares.some((known) => sameSquare(known, square)))
          squares.push(square);
      }
    }
  }
  return squares;
}

function contains(squares: readonly Square[], square: Square): boolean {
  return squares.some((other) => sameSquare(other, square));
}

/** The ids of the zones a square belongs to, for any player. */
export function zonesAt(info: VariantInfo, square: Square): string[] {
  return info.zones.filter((zone) => zone.squares.some((squares) => contains(squares, square))).map((zone) => zone.id);
}

/**
 * True when the border of White's `zone` runs along the far edge of `square`: the square is in
 * the zone and the one above it (one rank up) is not. Used to draw the river of xiangqi.
 */
export function zoneEdgeAbove(info: VariantInfo, zone: string, square: Square): boolean {
  const squares = info.zones.find((entry) => entry.id === zone)?.squares[0];
  if (!squares || square.rank + 1 >= info.height) return false;
  return contains(squares, square) && !contains(squares, { file: square.file, rank: square.rank + 1 });
}

/** Whether the river runs along the far edge of `square` (as White sees it): xiangqi's, or the one
 * of Cờ Tư Lệnh, which ends where the sea begins. */
export function riverAbove(info: VariantInfo, square: Square, tile: string | undefined): boolean {
  return zoneEdgeAbove(info, 'home_side', square) || (tile !== 'sea' && zoneEdgeAbove(info, 'home', square));
}

/** The diagonals drawn in the palaces of janggi (zone `palace_lines`): the steps, as `[file, rank]`,
 * from `square` to the points a line joins it to. */
export function palaceDiagonals(info: Pick<VariantInfo, 'zones'>, square: Square): [number, number][] {
  const points = info.zones.find((zone) => zone.id === 'palace_lines')?.squares[0] ?? [];
  if (!points.some((point) => sameSquare(point, square))) return [];
  return points
    .map((point): [number, number] => [point.file - square.file, point.rank - square.rank])
    .filter(([file, rank]) => Math.abs(file) === 1 && Math.abs(rank) === 1);
}

/** What a piece token shows: the glyph of its file when it has one, else its letter. */
export function pieceLabel(info: VariantInfo, kind: string): string {
  const piece = info.pieces.find((entry) => entry.id === kind);
  if (!piece) return '?';
  return piece.glyph || letterOf(piece);
}

/** One sentence for the legend: who may stand on a tile and who may cross it. */
export function tileRule(tile: TileInfo, info: PieceLookup & Partial<Pick<VariantInfo, 'geometry'>>): string {
  const tags = (list: readonly string[]): string => list.map((tag) => strings.tagName(tag)).join(', ');
  const enter =
    tile.enter === 'all'
      ? strings.tileEnterAll
      : tile.enter === 'none'
        ? strings.tileEnterNone
        : strings.tileEnterTags(tags(tile.enter_tags));
  const pass =
    tile.pass === 'all'
      ? strings.tilePassAll
      : tile.pass === 'none'
        ? strings.tilePassNone
        : strings.tilePassTags(tags(tile.pass_tags));
  const explodes = tile.explodes > 0 ? `; ${strings.tileExplodes(tile.explodes)}` : '';
  const broken = tile.broken_by.length > 0 ? `; ${strings.tileBrokenBy(tags(tile.broken_by))}` : '';
  const pieceName = (id: string): string => {
    const entry = info.pieces.find((piece) => piece.id === id);
    return entry ? localName(entry) : id;
  };
  const tileName = (id: string): string => {
    if (id === 'plain') return strings.plainTile;
    const entry = info.tiles.find((other) => other.id === id);
    return entry ? localName(entry) : id;
  };
  const effects: string[] = [];
  if (tile.sight > 0) effects.push(strings.tileSight(tile.sight));
  if (tile.conceals) effects.push(strings.tileConceals);
  if (tile.sanctuary) effects.push(strings.tileSanctuary);
  if (tile.slows) effects.push(strings.tileSlows);
  if (tile.drift) {
    // On the three-kingdoms board a current runs as the owner of that half sees it.
    const direction =
      info.geometry === 'kingdoms'
        ? strings.driftDirectionAtHome
        : info.geometry === 'round'
          ? strings.driftDirectionRound
          : strings.driftDirection;
    effects.push(strings.tileDrift(direction(tile.drift[0], tile.drift[1])));
  }
  if (tile.transforms_to) effects.push(strings.tileTransforms(pieceName(tile.transforms_to)));
  if (tile.switch) {
    const flipping = info.tiles.filter((other) => other.flips_to).map((other) => localName(other));
    effects.push(strings.tileSwitch(flipping.join(', ')));
  }
  if (tile.flips_to) effects.push(strings.tileFlips(tileName(tile.flips_to)));
  if (tile.fatal) effects.push(strings.tileFatal);
  if (tile.trodden_to) effects.push(strings.tileTrodden(tileName(tile.trodden_to)));
  if (tile.crumbles_to) effects.push(strings.tileCrumbles(tileName(tile.crumbles_to)));
  const extra = effects.map((effect) => `; ${effect}`).join('');
  return `${enter}; ${pass}${explodes}${broken}${extra}.`;
}

/** The tile of a square that is no part of the board. */
export const HOLE_TILE = 'void';

/** What a tile does in a few words, for its card, the tip on the board and the list beside it. */
export function tileBrief(tile: Pick<TileInfo, 'id'> & Partial<TileInfo>, info?: PieceLookup): string {
  // The piece a treasure makes is known once there is a game.
  const becomes = tile.transforms_to ? info?.pieces.find((piece) => piece.id === tile.transforms_to) : undefined;
  if (becomes) return strings.tileBecomes(localName(becomes));
  if (tile.sight) return strings.tileSees(tile.sight);
  return strings.tileBrief(tile.id);
}

/** A tile or the end of a portal, in words (roadmap 34): what a player needs to know of what lies on
 * the board besides the pieces. */
export interface GroundNote {
  /** The id of the tile, or `portal`. */
  id: string;
  name: string;
  /** In a few words; then in full, and the exact rule. */
  brief: string;
  tip: string;
  rule: string;
  /** What is drawn next to it: the symbol of the tile (an arrow for a current), or the portal. */
  symbol: string;
  /** The portals it is about, counted from 0. */
  portals: number[];
}

/** `square`: where it lies, when the note is about one square: a current of the three-kingdoms board
 * points another way in each half. */
function tileNote(tile: TileInfo, info: VariantInfo, bottom: Color, square?: Square): GroundNote {
  const rule = tileRule(tile, info);
  return {
    id: tile.id,
    name: localName(tile),
    brief: tileBrief(tile, info) || rule,
    tip: strings.tileTip(tile.id) || rule,
    rule,
    symbol: tile.drift ? currentArrow(info, tile.drift, bottom, square) : tile.symbol,
    portals: [],
  };
}

/** What lies on `square` besides a piece: its tile and the portal it is an end of. Empty for an
 * ordinary square. Maps are public, so the fog hides none of it. */
export function groundNotes(
  info: VariantInfo,
  view: PlayerView,
  square: Square,
  bottom: Color = view.perspective,
): GroundNote[] {
  const notes: GroundNote[] = [];
  const index = tileAt(view, square);
  const tile = info.tiles[index];
  if (tile && index !== 0 && tile.id !== HOLE_TILE) notes.push(tileNote(tile, info, bottom, square));
  const portals = portalsNow(info, view);
  const number = portalIndexAt(portals, square);
  if (number >= 0) {
    const portal = portals[number];
    const exit = sameSquare(portal.a, square) ? portal.b : portal.a;
    const closed = portal.one_way && sameSquare(portal.b, square);
    notes.push({
      id: 'portal',
      name: strings.portalName(number + 1),
      brief: closed ? strings.portalOutBrief(squareName(exit)) : strings.portalTo(squareName(exit)),
      tip: strings.portalTip,
      rule: info.portal_cycle ? strings.portalMoves(info.portal_cycle.every) : '',
      symbol: String(number + 1),
      portals: [number],
    });
  }
  return notes;
}

/** Tiles that are the plain ground of a board of their own and need no word beside it. */
const PLAIN_GROUND = [HOLE_TILE, 'ground'];

/** What lies on the board now, each sort once: for the list beside the board. */
export function mapNotes(info: VariantInfo, view: PlayerView, bottom: Color = view.perspective): GroundNote[] {
  const present = new Set(view.tiles);
  const notes = info.tiles
    .filter((tile, index) => index !== 0 && present.has(index) && !PLAIN_GROUND.includes(tile.id))
    .map((tile) => tileNote(tile, info, bottom));
  const portals = portalsNow(info, view);
  if (portals.length > 0 || info.portal_cycle) {
    notes.push({
      id: 'portal',
      name: strings.portals,
      brief: info.portal_cycle
        ? `${strings.portalBrief}; ${strings.portalMoves(info.portal_cycle.every)}`
        : strings.portalBrief,
      tip: strings.portalTip,
      rule: portals.map(portalEnds).join(', '),
      symbol: '1',
      portals: portals.map((_, index) => index),
    });
  }
  return notes;
}

/** How far the half of the three-kingdoms board that `square` lies on, or its sector of a round board,
 * is turned on the screen, in degrees clockwise, with the half or the sectors of `bottom` at the
 * bottom; 0 on every other board. */
export function halfTurn(
  info: Pick<VariantInfo, 'geometry' | 'width' | 'height' | 'players'>,
  square: Square,
  bottom: Color,
): number {
  if (info.geometry === 'round') return (-roundAngle(info, square.file, bottom) * 180) / Math.PI;
  if (info.geometry !== 'kingdoms') return 0;
  const kingdom = Math.floor(square.rank / Math.max(1, Math.floor(info.height / 3)));
  return ((((bottomKingdom(bottom) - kingdom) % 3) + 3) % 3) * 120;
}

/** The half of the three-kingdoms board that is drawn at the bottom for `bottom`. */
function bottomKingdom(bottom: Color): number {
  return Math.min(2, Math.max(0, colorIndex(bottom)));
}

/** The arrow of a current in words and lists, where it cannot be turned: the one of the eight that is
 * closest to how it points on the screen. Without a `square`, as the owner of the half sees it. */
function currentArrow(info: VariantInfo, drift: readonly [number, number], bottom: Color, square?: Square): string {
  if (info.geometry !== 'kingdoms' && info.geometry !== 'round')
    return driftArrow([drift[0] * sideways(info), drift[1]], bottom);
  const turn = square ? halfTurn(info, square, bottom) : 0;
  const angle = Math.atan2(drift[1], drift[0]) - (turn * Math.PI) / 180;
  return driftArrow([Math.round(Math.cos(angle)), Math.round(Math.sin(angle))], 'White');
}

/** An arrow for the drift of a current, as it points on screen from `perspective`'s side. */
export function driftArrow(drift: readonly [number, number], perspective: Color): string {
  // Black looks at the board turned around: both directions flip.
  const sign = perspective === 'White' ? 1 : -1;
  const dx = Math.sign(drift[0]) * sign;
  const dy = Math.sign(drift[1]) * sign;
  const arrows: Record<string, string> = {
    '0,1': '↑',
    '0,-1': '↓',
    '1,0': '→',
    '-1,0': '←',
    '1,1': '↗',
    '1,-1': '↘',
    '-1,-1': '↙',
    '-1,1': '↖',
  };
  return arrows[`${dx},${dy}`] ?? '';
}

/**
 * Whose goal `square` is in: the player's own goal ('mine') wins over the opponent's when the
 * zone is shared, as on a hill. Null when the variant has no goal or the square is outside it.
 */
export function goalAt(info: VariantInfo, square: Square, perspective: Color): 'mine' | 'theirs' | null {
  if (!info.goal) return null;
  const zone = info.zones.find((entry) => entry.id === info.goal?.zone);
  if (!zone) return null;
  const own = colorIndex(perspective);
  if (contains(zone.squares[own] ?? [], square)) return 'mine';
  if (zone.squares.some((squares, index) => index !== own && contains(squares, square))) return 'theirs';
  return null;
}

/** The drop rule of the variant in words, with what may not be dropped where. */
function dropLines(info: VariantInfo): string[] {
  if (!info.drops) return [];
  const names = (ids: readonly string[]): string =>
    ids.map((id) => localName(info.pieces.find((piece) => piece.id === id) ?? { name: id, name_en: id })).join(', ');
  const lines = [info.partners?.length ? strings.dropsRuleTeams : info.fog ? strings.dropsRuleFog : strings.dropsRule];
  if (info.drops.not_first_rank.length > 0) lines.push(strings.dropsNotFirstRank(names(info.drops.not_first_rank)));
  if (info.drops.one_per_file.length > 0) lines.push(strings.dropsOnePerFile(names(info.drops.one_per_file)));
  if (info.drops.no_mate.length > 0) lines.push(strings.dropsNoMate(names(info.drops.no_mate)));
  return lines;
}

/** The rules of combined arms that the variant's pieces bring, and the groups whose loss loses. */
function combinedArmsLines(info: VariantInfo): string[] {
  const lines: string[] = [];
  const has = (test: (piece: PieceInfo) => boolean): boolean => info.pieces.some(test);
  if (has((piece) => piece.carries > 0)) lines.push(strings.carryRule);
  if (has((piece) => piece.moves.some((rule) => rule.remote !== undefined))) lines.push(strings.remoteRule);
  if (has((piece) => piece.airborne) && has((piece) => piece.flak.some((reach) => reach > 0))) {
    lines.push(info.fog ? strings.flakRuleFog : strings.flakRule);
  }
  if (has((piece) => piece.hero !== '')) lines.push(strings.heroRule);
  if (info.losses.length > 0) {
    // A hero still counts for what it was: name each sort of piece once.
    const heroes = new Set(info.pieces.map((piece) => piece.hero).filter(Boolean));
    const groups = info.losses.map((group) =>
      strings.joinList(
        group
          .filter((id) => !heroes.has(id))
          .map((id) => localName(info.pieces.find((piece) => piece.id === id) ?? { name: id, name_en: id })),
      ),
    );
    lines.push(strings.lossesRule(groups));
  }
  const points = pointsLine(info);
  if (points) lines.push(points);
  if (hasCombinedArms(info)) lines.push(strings.armsNotation);
  return lines;
}

/** The turn and win rules of roadmaps 20 to 25 that the variant turns on, in words. */
export function specialRuleLines(info: VariantInfo): string[] {
  const lines: string[] = [];
  const [first, second] = [sideName(info, 'White'), sideName(info, 'Black')];
  if (info.duck) lines.push(strings.duckRule);
  if (info.partners?.length) lines.push(strings.teamsRule(teamNames(info)));
  if (info.covered) lines.push(strings.coveredRule);
  if (info.win === 'capture_all') lines.push(strings.captureAllRule);
  if (info.win === 'lose_all') lines.push(strings.giveawayRule);
  if (info.max_capture) lines.push(strings.maxCaptureRule);
  lines.push(...dropLines(info));
  if (info.benedict) lines.push(strings.benedictRule);
  if (info.moves_per_turn > 1) lines.push(strings.movesPerTurnRule(info.moves_per_turn, first));
  const [white, black] = info.moves_by_side;
  if (white !== undefined && black !== undefined) lines.push(strings.movesBySideRule(white, black, first, second));
  if (info.progressive > 1) lines.push(strings.progressiveRule(info.progressive, first, second));
  if (info.rifle) lines.push(strings.rifleRule);
  if (info.andernach) lines.push(strings.andernachRule);
  if (info.circe) lines.push(strings.circeRule);
  if (info.facedown && !info.covered) {
    lines.push(strings.facedownRule, strings.facedownTakenRule);
    const free = info.pieces.filter(
      (piece) => !piece.royal && piece.moves.length > 0 && piece.moves.every((rule) => rule.to_zone),
    );
    if (free.length > 0) lines.push(strings.facedownZoneRule(strings.joinList(free.map(localName))));
  }
  if (info.extinction) lines.push(strings.extinctionRule);
  if (info.checks_to_win > 0) lines.push(strings.checksRule(info.checks_to_win));
  if (info.fischer_castling) lines.push(strings.fischerCastlingRule);
  if (info.stalemate_loses) lines.push(strings.stalemateLosesRule);
  if (info.quiet_limit) lines.push(strings.quietLimitRule(Math.floor(info.quiet_limit / 2)));
  // Duck chess says it in the rule of the duck.
  if (info.stalemate_wins && !info.duck) lines.push(strings.stalemateWinsRule);
  if (info.no_checks) lines.push(strings.noChecksRule);
  if (info.goal?.reply) lines.push(strings.goalReplyRule);
  const kingless = info.kingless;
  if (kingless) lines.push(strings.kinglessRule(sideName(info, kingless)));
  if (info.bare_king) lines.push(strings.bareKingRule);
  if (info.blocked_pair.length > 0) lines.push(strings.blockedPairRule);
  if (info.counting > 0) lines.push(strings.countingRule(info.counting));
  // Three times without exceptions is the rule of chess: it goes without saying.
  const onPoints = info.points !== undefined && info.points !== null;
  if (info.perpetual) {
    const { times, chase, by_sight: bySight } = info.perpetual;
    const many = info.players > 2;
    lines.push(
      bySight ? strings.perpetualSightRule(times, chase, many) : strings.perpetualRule(times, chase, onPoints, many),
    );
  } else if (info.repetition > 3) lines.push(strings.repetitionRule(info.repetition));
  const kindName = (id: string): string => {
    const entry = info.pieces.find((piece) => piece.id === id);
    return entry ? localName(entry) : id;
  };
  if (info.trade)
    lines.push(strings.tradeRule(kindName(info.trade.piece), strings.joinList(info.trade.small.map(kindName))));
  if (info.trade && hidesThings(info)) lines.push(strings.tradeRuleFog);
  if (info.promotes_on_entry)
    lines.push(hidesThings(info) ? strings.promotesOnEntryRuleFog : strings.promotesOnEntryRule);
  if (info.lineups.length > 0) lines.push(strings.lineupRule(info.lineups.map(localName).join('; ')));
  if (info.pass) lines.push(strings.passRule(onPoints));
  if (info.bikjang) lines.push(strings.bikjangRule(onPoints));
  const cycle = portalCycleLine(info);
  if (cycle) lines.push(cycle);
  lines.push(...combinedArmsLines(info));
  return lines;
}

/**
 * The checks `color` has given out of those that win, as the player bar shows them; null when
 * the variant does not count checks (roadmap 21).
 */
export function checksBadge(info: VariantInfo, view: PlayerView, color: Color): string | null {
  if (info.checks_to_win === 0) return null;
  const given = view.checks[colorIndex(color)];
  return given === undefined ? null : strings.checksGiven(given, info.checks_to_win);
}

/** Another mode that one is not offered together with, and why. */
export interface RuleClash {
  other: ModeInfo;
  reason: string;
}

/** The first of `chosen` that `mode` does not go with (roadmaps 21 and 34), or undefined. */
export function ruleClash(mode: ModeInfo, chosen: readonly ModeInfo[]): RuleClash | undefined {
  for (const other of chosen) {
    if (other.id === mode.id) continue;
    const clash =
      mode.clashes.find((entry) => entry.id === other.id) ?? other.clashes.find((entry) => entry.id === mode.id);
    if (clash) return { other, reason: localReason(clash) };
  }
  return undefined;
}

/** How a rule stands to what is chosen already (roadmap 34): it may be ticked or is, another rule
 * brings it along, it does not go with something chosen, or no board takes them all. */
export type RuleStanding =
  { kind: 'open' | 'chosen' | 'no-board' } | { kind: 'implied'; by: ModeInfo } | { kind: 'clash'; clash: RuleClash };

export function ruleStanding(
  mode: ModeInfo,
  combo: Combo,
  modes: readonly ModeInfo[],
  boards: readonly BoardInfo[],
): RuleStanding {
  const chosen = modes.filter((entry) => combo.armies.includes(entry.id) || combo.rules.includes(entry.id));
  const by = chosen.find((entry) => entry.id !== mode.id && entry.includes.includes(mode.id));
  if (by) return { kind: 'implied', by };
  if (combo.rules.includes(mode.id)) return { kind: 'chosen' };
  // Another number of ranks takes the place of the one chosen.
  const rivals = mode.ranks > 0 ? chosen.filter((entry) => entry.ranks === 0) : chosen;
  const clash = ruleClash(mode, rivals);
  if (clash) return { kind: 'clash', clash };
  if (combo.armies[0] === KINGDOMS_MODE) return { kind: 'open' };
  return comboBoards(withRule(combo, mode, modes), modes, boards).length > 0 ? { kind: 'open' } : { kind: 'no-board' };
}

/** `combo` with `mode` ticked; a number of ranks replaces the one there was. */
export function withRule(combo: Combo, mode: ModeInfo, modes: readonly ModeInfo[]): Combo {
  const ranks = (id: string): boolean => modes.some((entry) => entry.id === id && entry.ranks > 0);
  const rules = combo.rules.filter((rule) => rule !== mode.id && !(mode.ranks > 0 && ranks(rule)));
  return { armies: combo.armies, rules: [...rules, mode.id] };
}

/** The rules among `rules` that can be one game with `armies` (roadmap 34): of two that clash the one
 * chosen first stays, and a rule that has nothing left to do goes. */
export function fittingRules(
  armies: readonly string[],
  rules: readonly string[],
  modes: readonly ModeInfo[],
): string[] {
  const kept = modes.filter((mode) => armies.includes(mode.id));
  const fitting: ModeInfo[] = [];
  for (const id of rules) {
    const mode = modes.find((entry) => entry.id === id && entry.layer === 'rule');
    if (!mode || fitting.includes(mode) || ruleClash(mode, kept)) continue;
    kept.push(mode);
    fitting.push(mode);
  }
  // An army for each side: only where one is drawn.
  const drawn = piecesDrawn(armies, rules, modes);
  return fitting.filter((mode) => drawn || !mode.uneven).map((mode) => mode.id);
}

/** Some pieces of the game are drawn from the seed: by an army, or for the front rank. */
export function piecesDrawn(armies: readonly string[], rules: readonly string[], modes: readonly ModeInfo[]): boolean {
  return modes.some(
    (mode) => (armies.includes(mode.id) && mode.custom_pieces) || (rules.includes(mode.id) && mode.front),
  );
}

/** The rules of a combination that draw or shuffle the pieces themselves: with one of them nobody
 * brings an army or sets out a position. */
export function arrangingRules(mode: string, modes: readonly ModeInfo[]): ModeInfo[] {
  const parts = mode.split(COMBINE);
  return modes.filter((entry) => entry.arranges && parts.includes(entry.id));
}

/** The goal rule of the variant in words, or null when it has none. */
export function goalLine(info: VariantInfo): string | null {
  if (!info.goal) return null;
  const names = info.goal.pieces.map((id) => {
    const entry = info.pieces.find((piece) => piece.id === id);
    return entry ? localName(entry) : id;
  });
  return strings.goalRule(names.join(', '));
}

/** The abilities of a piece kind in a few words each, for the legend. */
/** What names in a piece description are looked up in: a variant, or a library card. */
export type PieceLookup = Pick<VariantInfo, 'pieces' | 'tiles'> & { fischer_castling?: boolean };

export function pieceTraits(piece: PieceInfo, info: PieceLookup): string[] {
  const name = (id: string): string => {
    const entry = info.pieces.find((other) => other.id === id);
    return entry ? localName(entry) : id;
  };
  const tags = (list: readonly string[]): string => list.map((tag) => strings.tagName(tag)).join(', ');
  const traits: string[] = [];
  if (piece.carries > 0) traits.push(strings.traitCarries(piece.carries, tags(piece.carries_tags)));
  if (piece.airborne) traits.push(strings.traitAirborne);
  if (piece.flak[0] > 0 || piece.flak[1] > 0) traits.push(strings.traitFlak(piece.flak[0], piece.flak[1]));
  if (piece.hero) traits.push(strings.traitHero(name(piece.hero)));
  if (piece.becomes) traits.push(strings.traitBecomes(name(piece.becomes)));
  if (piece.promotes_on_capture) traits.push(strings.traitPromotesOnCapture(name(piece.promotes_on_capture)));
  if (piece.only_royal_captures) traits.push(strings.traitOnlyRoyalCaptures);
  if (piece.infects) traits.push(strings.traitInfects);
  if (piece.moves_again) traits.push(strings.traitMovesAgain);
  if (piece.steps > 1) traits.push(strings.traitSteps(piece.steps));
  if (piece.copies === 'last_enemy_mover') traits.push(strings.traitCopiesLastMover);
  if (piece.copies === 'enemy_kinds') traits.push(strings.traitCopiesEnemyKinds);
  if (piece.copies === 'victims') traits.push(strings.traitCopiesVictims);
  if (piece.teleports) traits.push(strings.traitTeleports);
  if (piece.immobile) traits.push(strings.traitImmobile);
  if (piece.spares_royal) traits.push(strings.traitSparesRoyal);
  if (piece.prey?.length) traits.push(strings.traitPrey(piece.prey.map(name).join(', ')));
  if (piece.warded) traits.push(strings.traitWarded);
  if (piece.respawns) traits.push(strings.traitRespawns);
  if (piece.revives_as) traits.push(strings.traitRevivesAs(name(piece.revives_as)));
  if (piece.mirrors) traits.push(strings.traitMirrors);
  if (piece.returns) traits.push(strings.traitReturns);
  if (piece.leaves) traits.push(strings.traitLeaves(name(piece.leaves)));
  if (piece.kills_captor) traits.push(strings.traitKillsCaptor);
  if (piece.explodes > 0) traits.push(strings.traitExplodes(piece.explodes));
  if (piece.bomb_proof) traits.push(strings.traitBombProof);
  if (piece.grants) traits.push(strings.traitGrants(name(piece.grants)));
  if (piece.freezes) traits.push(strings.traitFreezes);
  if (piece.shields > 0) traits.push(strings.traitShields(piece.shields));
  if (piece.stealth) traits.push(strings.traitStealth);
  if (piece.withdraws) traits.push(strings.traitWithdraws);
  if (piece.pinches) traits.push(strings.traitPinches);
  if (piece.paralyzes) traits.push(strings.traitParalyzes);
  if (piece.guards > 0) traits.push(strings.traitGuards(piece.guards));
  if (piece.converts) traits.push(strings.traitConverts);
  if (piece.perishes) traits.push(strings.traitPerishes);
  if (piece.approaches) traits.push(strings.traitApproaches);
  if (piece.coordinates) traits.push(strings.traitCoordinates);
  if (piece.pushes) traits.push(strings.traitPushes);
  if (piece.cloaks) traits.push(strings.traitCloaks);
  if (piece.sight > 0) traits.push(strings.traitSight(piece.sight));
  if (piece.leaves_tile) {
    const tile = info.tiles.find((entry) => entry.id === piece.leaves_tile);
    traits.push(strings.traitLeavesTile(tile ? localName(tile) : piece.leaves_tile));
  }
  return traits;
}

/** Where the enemy took pieces of the player since their last turn, in words (under `benedict` they
 * changed sides instead); null when nowhere. */
export function lostLine(view: PlayerView, info?: Pick<VariantInfo, 'benedict'>): string | null {
  if (view.lost.length === 0) return null;
  const squares = view.lost.map(squareName).join(', ');
  return info?.benedict ? strings.turnedPieces(squares) : strings.lostPieces(squares);
}

/**
 * What the copying pieces of the player move like right now, one line per kind of copying that
 * the variant has. Empty when it has none. Pieces that copy or teleport themselves are never
 * copied (the Rust side decides the same way): the copying piece keeps its own moves.
 */
export function copyingLines(copying: Copying | undefined, info: VariantInfo): string[] {
  if (!copying) return [];
  const kind = (id: string): PieceInfo | undefined => info.pieces.find((entry) => entry.id === id);
  const name = (id: string): string => {
    const entry = kind(id);
    return entry ? localName(entry) : id;
  };
  const copyable = (id: string): boolean => {
    const piece = kind(id);
    return !piece || (!piece.copies && !piece.teleports);
  };
  const lines: string[] = [];
  if (info.pieces.some((piece) => piece.copies === 'last_enemy_mover')) {
    const last = copying.last_enemy;
    if (!last) lines.push(strings.copyingLastNone);
    else lines.push(copyable(last) ? strings.copyingLast(name(last)) : strings.copyingLastUncopyable(name(last)));
  }
  if (info.pieces.some((piece) => piece.copies === 'enemy_kinds')) {
    const kinds = copying.enemy_kinds.filter(copyable);
    lines.push(kinds.length > 0 ? strings.copyingKinds(kinds.map(name).join(', ')) : strings.copyingKindsNone);
  }
  if (info.pieces.some((piece) => piece.copies === 'victims')) {
    const kinds = copying.enemy_kinds.filter(copyable);
    lines.push(kinds.length > 0 ? strings.copyingVictims(kinds.map(name).join(', ')) : strings.copyingVictimsNone);
  }
  return lines;
}

export interface VariantGroup {
  /** Board size, like "8x8". */
  size: string;
  variants: VariantSummary[];
}

/** The variants grouped by board size, smallest board first; the order inside a group is kept. */
export function groupVariants(variants: readonly VariantSummary[]): VariantGroup[] {
  const groups: (VariantGroup & { area: number; width: number })[] = [];
  for (const variant of variants) {
    const size = `${variant.width}x${variant.height}`;
    let group = groups.find((entry) => entry.size === size);
    if (!group) {
      group = { size, variants: [], area: variant.width * variant.height, width: variant.width };
      groups.push(group);
    }
    group.variants.push(variant);
  }
  groups.sort((a, b) => a.area - b.area || a.width - b.width);
  return groups.map(({ size, variants: list }) => ({ size, variants: list }));
}

/** True when `brain` plays the variant `variantId`. A bot without a list plays every variant. */
export function brainSupports(brain: BrainInfo, variantId: string): boolean {
  return !brain.variants || brain.variants.includes(variantId);
}

/** The traits of a variant in a few words, for the selection list. */
export function variantTraits(variant: VariantSummary): string {
  const traits: string[] = [variant.fog ? strings.fogOn : strings.fogOff];
  if (variant.ambush) traits.push(strings.traitAmbush);
  if (variant.facedown) traits.push(strings.traitFacedown);
  if (variant.map) traits.push(strings.traitMap);
  if (variant.win === 'checkmate') traits.push(strings.traitCheckmate);
  if (variant.win === 'capture_all') traits.push(strings.traitCaptureAll);
  if (variant.win === 'lose_all') traits.push(strings.traitGiveaway);
  return traits.join(', ');
}

/** What a game mode adds to plain chess, as chips on its card. */
export function modeTraits(mode: ModeInfo): string[] {
  const traits = [
    mode.win === 'checkmate'
      ? strings.modeTraitCheckmate
      : mode.win === 'lose_all'
        ? strings.modeTraitGiveaway
        : strings.modeTraitCapture,
  ];
  if (mode.fog) traits.push(strings.modeTraitFog);
  if (mode.ambush) traits.push(strings.modeTraitAmbush);
  if (mode.custom_pieces) traits.push(strings.modeTraitCustom);
  if (mode.terrain) traits.push(strings.modeTraitTerrain);
  if (mode.objects) traits.push(strings.modeTraitObjects);
  return traits;
}

/** The host lays out the pieces or the map of this mode from the seed: each game differs. */
export function modeIsShuffled(mode: ModeInfo): boolean {
  return mode.custom_pieces || mode.terrain || mode.objects;
}

/** The setup choice that plays a ready-made variant instead of a mode. */
export const PRESET_MODE = 'preset';

/** The setup choice that plays Cờ Tam Quốc (roadmap 19), with the rules that go on its board
 * (roadmap 33). */
export const KINGDOMS_MODE = 'kingdoms';
/** The board of Cờ Tam Quốc in the mode picker (roadmap 33). */
export const KINGDOMS_BOARD = 'kingdoms';
/** The rule mode that adds fog: with it alone Cờ Tam Quốc is the variant `three-kingdoms-fog`. */
export const FOG_RULE = 'fog';

/** Whether the rule `id` goes on the board of Cờ Tam Quốc. */
export function kingdomsRule(id: string, modes: readonly ModeInfo[]): boolean {
  return modes.some(
    (mode) => mode.id === id && mode.layer === 'rule' && (id === FOG_RULE || mode.boards.includes(KINGDOMS_BOARD)),
  );
}
/** Joins an army and its rules into one mode id, as the host reads it (`COMBINE` in Rust). */
export const COMBINE = '+';

/** Whether Cờ Tam Quốc with the rules of `mode` is a game the host puts together on the board
 * `kingdoms` (roadmap 33): some rule other than the fog. Otherwise it is a ready-made variant. */
export function kingdomsComposed(mode: string): boolean {
  return (
    setupKind(mode) === 'kingdoms' &&
    mode
      .split(COMBINE)
      .slice(1)
      .some((rule) => rule !== FOG_RULE)
  );
}

/** The setup choice in layers (roadmap 18): the armies, mixed when there are several (roadmap 24), or
 * alone "preset" or "kingdoms"; and the rules. */
export interface Combo {
  armies: string[];
  rules: string[];
}

export function parseCombo(mode: string, modes: readonly ModeInfo[]): Combo {
  const parts = mode.split(COMBINE).filter((part) => part !== '');
  const isRule = (id: string, index: number): boolean =>
    index > 0 && modes.some((entry) => entry.id === id && entry.layer === 'rule');
  return { armies: parts.filter((id, index) => !isRule(id, index)), rules: parts.filter(isRule) };
}

/** The mode id of `armies` with `rules`, both in the order the host lists them; rules that do not go
 * together are left out (`fittingRules`). */
export function comboId(armies: readonly string[], rules: readonly string[], modes: readonly ModeInfo[]): string {
  const ordered = (layer: ModeInfo['layer'], ids: readonly string[]): string[] =>
    modes.filter((mode) => mode.layer === layer && ids.includes(mode.id)).map((mode) => mode.id);
  const fitting = fittingRules(armies, rules, modes);
  if (armies[0] === PRESET_MODE) return PRESET_MODE;
  if (armies[0] === KINGDOMS_MODE)
    return [KINGDOMS_MODE, ...ordered('rule', fitting).filter((rule) => kingdomsRule(rule, modes))].join(COMBINE);
  return [...ordered('army', armies), ...ordered('rule', fitting)].join(COMBINE);
}

/** A choice kept in the settings, without the rules that are no longer offered together. */
export function repairCombo(mode: string, modes: readonly ModeInfo[]): string {
  const { armies, rules } = parseCombo(mode, modes);
  return comboId(armies, rules, modes);
}

/** The armies after a tick on the box of `army`: one more, or one less while another is left. Coming
 * from Cờ Tam Quốc or the ready-made variants it is the only one. */
export function toggleArmy(armies: readonly string[], army: string): string[] {
  if (armies[0] === PRESET_MODE || armies[0] === KINGDOMS_MODE) return [army];
  if (!armies.includes(army)) return [...armies, army];
  return armies.length > 1 ? armies.filter((entry) => entry !== army) : [...armies];
}

/** Whether `mode` is a choice the setup can still offer with `modes` (after an update, a mode may
 * be gone). */
export function comboKnown(mode: string, modes: readonly ModeInfo[]): boolean {
  const { armies, rules } = parseCombo(mode, modes);
  if (armies[0] === PRESET_MODE) return armies.length === 1 && rules.length === 0;
  if (armies[0] === KINGDOMS_MODE) return armies.length === 1 && rules.every((rule) => kingdomsRule(rule, modes));
  const isArmy = (id: string): boolean => modes.some((entry) => entry.id === id && entry.layer === 'army');
  const parts = [...armies, ...rules];
  return armies.length > 0 && armies.every(isArmy) && new Set(parts).size === parts.length;
}

/** The boards a combination can be played on: the ones every part of it fits. */
export function comboBoards(combo: Combo, modes: readonly ModeInfo[], boards: readonly BoardInfo[]): BoardInfo[] {
  const parts = [...combo.armies, ...combo.rules].map((id) => modes.find((mode) => mode.id === id));
  if (parts.some((part) => part === undefined)) return [];
  return boards.filter((board) => parts.every((part) => part?.boards.includes(board.id)));
}

/** How many players the boards of a combination seat, fewest first (roadmap 24). */
export function comboPlayers(combo: Combo, modes: readonly ModeInfo[], boards: readonly BoardInfo[]): number[] {
  return [...new Set(comboBoards(combo, modes, boards).map((board) => board.players))].sort((a, b) => a - b);
}

/** The board to play a combination on with `players` players: `current` if it seats them, else the
 * first that does. */
export function boardForPlayers(
  combo: Combo,
  players: number,
  current: string,
  modes: readonly ModeInfo[],
  boards: readonly BoardInfo[],
): string {
  const fitting = comboBoards(combo, modes, boards).filter((board) => board.players === players);
  return (fitting.find((board) => board.id === current) ?? fitting[0])?.id ?? current;
}

/** The board a combination is played on when `current` is the one chosen: that one if it takes the
 * rules, else one for as many players, else the first there is; null when there is none. */
export function boardFor(
  combo: Combo,
  current: string,
  modes: readonly ModeInfo[],
  boards: readonly BoardInfo[],
): string | null {
  const playable = comboBoards(combo, modes, boards);
  const players = boards.find((board) => board.id === current)?.players ?? 2;
  const seated = boardForPlayers(combo, players, current, modes, boards);
  return (playable.find((board) => board.id === seated) ?? playable[0])?.id ?? null;
}

/** What the setup starts: a ready-made variant, Cờ Tam Quốc, or a mode on a board. */
export type SetupKind = 'preset' | 'kingdoms' | 'mode';

export function setupKind(mode: string): SetupKind {
  const first = mode.split(COMBINE)[0];
  return first === PRESET_MODE ? 'preset' : first === KINGDOMS_MODE ? 'kingdoms' : 'mode';
}

/** Id of the variant the setup will start; the host names a game of a mode `<mode>-<board>`, the
 * parts of the mode joined by `_`. */
export function setupVariantId(
  choice: { mode: string; board: string; variant: string },
  boards: readonly BoardInfo[] = [],
): string {
  // The board of another game, played with nothing but its own pieces, is that game (roadmap 28).
  const base = choice.mode === 'classic' ? boards.find((board) => board.id === choice.board)?.base : undefined;
  if (base) return base;
  switch (setupKind(choice.mode)) {
    case 'preset':
      return choice.variant;
    case 'kingdoms': {
      const rules = choice.mode.split(COMBINE).slice(1);
      // Other rules than the fog: a game of the classic army on the board of Cờ Tam Quốc (roadmap 33).
      if (kingdomsComposed(choice.mode)) return `${['classic', ...rules].join('_')}-${KINGDOMS_BOARD}`;
      return rules.includes(FOG_RULE) ? 'three-kingdoms-fog' : 'three-kingdoms';
    }
    case 'mode':
      return `${choice.mode.split(COMBINE).join('_')}-${choice.board}`;
  }
}

/** The fields of `NewGame` or `OpenRoom` that say what to play. */
export function setupRequest(choice: { mode: string; board: string; variant: string }): {
  variant: string;
  mode?: string;
  board?: string;
} {
  const kind = setupKind(choice.mode);
  if (kingdomsComposed(choice.mode)) {
    const rules = choice.mode.split(COMBINE).slice(1);
    return { variant: '', mode: ['classic', ...rules].join(COMBINE), board: KINGDOMS_BOARD };
  }
  return kind === 'mode'
    ? { variant: '', mode: choice.mode, board: choice.board }
    : { variant: setupVariantId(choice) };
}

/** How many players the chosen setup seats. */
export function setupPlayers(
  choice: { mode: string; board: string; variant: string },
  boards: readonly BoardInfo[],
  variants: readonly VariantSummary[],
): number {
  switch (setupKind(choice.mode)) {
    case 'preset':
      return variants.find((variant) => variant.id === choice.variant)?.players ?? 2;
    case 'kingdoms':
      return 3;
    case 'mode':
      return boards.find((board) => board.id === choice.board)?.players ?? 2;
  }
}

/** The ordinary levels, and the level above them that replaces the chosen bot. */
export const LEVEL_COUNT = 5;
export const UNFAIR_LEVEL = 6;
/** Every level a bot can be asked for, the easiest first. */
export const LEVELS = Array.from({ length: UNFAIR_LEVEL }, (_, index) => index + 1);

/** The level to send with a new game: a bot without levels never asks for "Unfair". */
export function requestedLevel(bot: BrainInfo | undefined, level: number): number {
  return bot?.levels ? level : Math.min(level, LEVEL_COUNT);
}

/** The Elo of each level, measured with `chess-cli elo` on standard chess against Fairy-Stockfish
 * held to a rating, and rounded to 50: `docs/rules/bots.md`, "Elo của các mức". Not a rating among
 * people. */
const LEVEL_ELO: Readonly<Record<string, readonly number[]>> = {
  alphabeta: [800, 950, 1600, 1850, 1950],
  fsf: [1200, 1800, 2350, Infinity, Infinity],
  // Pikafish only plays xiangqi: placed on the same scale by its games there against the two others.
  pikafish: [900, 1450, 2500, Infinity, Infinity],
  // Stockfish only plays chess; its three lower levels are held to a rating by the engine itself
  // (UCI_Elo 1320, 1700, 2200), and measured here on the scale of the other bots.
  stockfish: [1500, 1950, 2300, Infinity, Infinity],
};

/** The games Stockfish plays once it is installed: chess, by its own name or as the menu composes it,
 * and Chess960. The host says so itself when the engine is there (`BrainInfo.variants`); this is for
 * offering the engine to who does not have it yet. */
const STOCKFISH_GAMES: readonly string[] = ['standard', 'classic-square-8', 'classic_shuffle-square-8'];

export function isChessForStockfish(variantId: string): boolean {
  return STOCKFISH_GAMES.includes(variantId);
}

/** The measured Elo of the levels of a bot. In the fog `fsf` is `alphabeta` with the engine judging its
 * guesses (roadmap 41), a little stronger than that bot and nowhere near its own strength in chess. */
const levelElos = (bot: string, fog: boolean): readonly number[] | undefined =>
  LEVEL_ELO[fog && bot === 'fsf' ? 'alphabeta' : bot];

/** The highest rating there was an opponent for; a level that never lost to it is only "above". */
const TOP_MEASURED_ELO = 2850;

/** The measured Elo of a level as a number, for the statistics; null when there is none. */
export function levelRating(bot: string, level: number, fog = false): number | null {
  const elo = levelElos(bot, fog)?.[level - 1];
  return elo === undefined ? null : Math.min(elo, TOP_MEASURED_ELO);
}

/** The level of `bot` whose measured Elo is the nearest to `rating` (roadmap 65); null for a bot whose
 * levels were not measured. */
export function fitLevel(bot: string, rating: number, fog = false): number | null {
  const elos = levelElos(bot, fog);
  if (!elos) return null;
  const apart = (elo: number): number => Math.abs(Math.min(elo, TOP_MEASURED_ELO) - rating);
  return elos.reduce((best, elo, index) => (apart(elo) < apart(elos[best]) ? index : best), 0) + 1;
}

/** The Elo shown on a level card of a bot. "Unfair" has none. */
export function levelElo(bot: string, level: number, fog = false): string {
  const elo = levelElos(bot, fog)?.[level - 1];
  if (elo === undefined) return '???';
  return elo > TOP_MEASURED_ELO ? `> ${TOP_MEASURED_ELO}` : `≈ ${elo}`;
}

/** The square of the royal piece of the side to move while it is in check. */
export function checkedSquare(view: PlayerView, royalKinds: readonly string[]): Square | null {
  if (!view.in_check) return null;
  const index = view.cells.findIndex(
    (cell) => cell.type === 'Piece' && cell.color === view.to_move && royalKinds.includes(cell.kind),
  );
  return index < 0 ? null : { file: index % view.width, rank: Math.floor(index / view.width) };
}

/** What the page of puzzles says over the board: what to do, whether it was right, what is left.
 * `side` is what the solver is called where it is not by the colour (red in xiangqi). */
export function puzzleStory(
  puzzle: Pick<PuzzleView, 'state' | 'found' | 'mate' | 'gain' | 'solver' | 'board'>,
  info: Pick<VariantInfo, 'win' | 'duck' | 'kingless' | 'goal' | 'partners' | 'geometry' | 'players' | 'pieces'>,
): string {
  // Where two teams play the player moves for both partners, until a king is lost (roadmap 48).
  const team = teamsOf(info).find((colors) => colors.includes(puzzle.solver));
  if (puzzle.state === 'solved') return team ? strings.puzzleSolvedTeam : strings.puzzleSolved;
  if (puzzle.state === 'wrong') return strings.puzzleWrong;
  if (puzzle.board.view.continuation?.duck) return strings.puzzleDuck;
  // Not the game on screen: the names are those of the puzzle's own game.
  const color = sideName(info, puzzle.solver);
  // Nobody is mated at the end of these (roadmap 47), so how many moves are left is not told.
  if (puzzle.gain) return puzzle.found > 0 ? strings.puzzleGoOnGain : strings.puzzleTaskGain(color);
  if (team) {
    if (puzzle.found > 0)
      return strings.puzzleGoOnTeam(sideName(info, puzzle.board.view.to_move), puzzle.mate - puzzle.found);
    return strings.puzzleTaskTeam(strings.joinList(team.map((member) => sideName(info, member))), color, puzzle.mate);
  }
  if (puzzle.found > 0) return strings.puzzleGoOn(puzzle.mate - puzzle.found);
  if (info.duck || info.win === 'capture_royal') return strings.puzzleTaskTake(color, puzzle.mate);
  // Not every win is a mate there: a race, an army without a king, or nothing but pieces to take.
  return info.goal || info.kingless || info.win === 'capture_all'
    ? strings.puzzleTaskWin(color, puzzle.mate)
    : strings.puzzleTask(color, puzzle.mate);
}

/** The result of the game in words, from the point of view of `perspective`. Under `benedict` a
 * king is not captured: it changes sides. Where two teams play, both of a team win. */
export function outcomeText(
  outcome: Outcome,
  perspective: Color,
  info?: Pick<VariantInfo, 'benedict' | 'partners' | 'quiet_limit'>,
): string {
  if (outcome.type === 'Draw') {
    switch (outcome.reason) {
      case 'move_limit':
        return strings.drawByMoveLimit;
      case 'fifty_moves':
        return info?.quiet_limit
          ? strings.drawByQuietLimit(Math.floor(info.quiet_limit / 2))
          : strings.drawByFiftyMoves;
      case 'repetition':
        return strings.drawByRepetition;
      case 'no_moves':
        return strings.drawByNoMoves;
      case 'agreement':
        return strings.drawByAgreement;
      case 'counting':
        return strings.drawByCounting;
      case 'bikjang':
        return strings.drawByBikjang;
      case 'passes':
        return strings.drawByPasses;
      case 'material':
        return strings.drawByMaterial;
      case 'bare_kings':
        return strings.drawByBareKings;
      case 'both_goals':
        return strings.drawByBothGoals;
    }
  }
  const won = outcome.winner === perspective;
  if (info?.partners?.length) {
    const how = strings.winReason(outcome.reason);
    return sameSide(info, outcome.winner, perspective)
      ? strings.teamWon(how)
      : strings.teamLost(winnersOf(info, outcome.winner), how);
  }
  switch (outcome.reason) {
    case 'resignation':
      return won ? strings.winByResignation : strings.lossByResignation;
    case 'checkmate':
      return won ? strings.winByCheckmate : strings.lossByCheckmate;
    case 'royal_captured':
      if (info?.benedict) return won ? strings.winByTurning : strings.lossByTurning;
      return won ? strings.winByCapture : strings.lossByCapture;
    case 'timeout':
      return won ? strings.winByTimeout : strings.lossByTimeout;
    case 'goal':
      return won ? strings.winByGoal : strings.lossByGoal;
    case 'stalemate':
      return won ? strings.winByStalemate : strings.lossByStalemate;
    case 'extinction':
      return won ? strings.winByExtinction : strings.lossByExtinction;
    case 'checks':
      return won ? strings.winByChecks : strings.lossByChecks;
    case 'all_captured':
      return won ? strings.winByCaptureAll : strings.lossByCaptureAll;
    case 'gave_away':
      return won ? strings.winByGiveaway : strings.lossByGiveaway;
    case 'group_lost':
      return won ? strings.winByGroupLost : strings.lossByGroupLost;
    case 'points':
      return won ? strings.winByPoints : strings.lossByPoints;
    case 'perpetual_check':
      return won ? strings.winByPerpetualCheck : strings.lossByPerpetualCheck;
    case 'perpetual_chase':
      return won ? strings.winByPerpetualChase : strings.lossByPerpetualChase;
    case 'bare_king':
      return won ? strings.winByBareKing : strings.lossByBareKing;
    case 'adjudicated':
      return won ? strings.winByAdjudication : strings.lossByAdjudication(colorName(outcome.winner));
  }
}

/** The result for several people at one computer (roadmap 24): who won and how, not "you". */
export function sharedOutcomeText(outcome: Outcome, info?: Pick<VariantInfo, 'partners' | 'quiet_limit'>): string {
  if (outcome.type === 'Draw') return outcomeText(outcome, 'White', info ? { ...info, benedict: false } : undefined);
  return strings.winnerIs(winnersOf(info, outcome.winner), strings.winReason(outcome.reason));
}

/** "1-0", "0-1" or "½-½"; with more than two players, who won. */
export function resultScore(outcome: Outcome, info?: Pick<VariantInfo, 'players' | 'partners'>): string {
  if (outcome.type === 'Draw') return '½-½';
  if (info && info.players > 2) return strings.colorWins(winnersOf(info, outcome.winner));
  return outcome.winner === 'White' ? '1-0' : '0-1';
}

// ---------- move list ----------

export interface MoveRow {
  /** Move number, from 1. */
  number: number;
  white?: MoveRecord;
  black?: MoveRecord;
  /** Index in the record list, to mark the last move. */
  whiteIndex?: number;
  blackIndex?: number;
}

/** One round of a game of more than two: the turns of the players in order. */
export interface MoveRound {
  number: number;
  entries: { record: MoveRecord; index: number }[];
}

/** The records of a game of more than two, one row per round: a round starts again at White or
 * when a player comes before the last one in turn order (the others were out). A turn of
 * several moves stays in its round. */
export function moveRounds(records: readonly MoveRecord[]): MoveRound[] {
  const rounds: MoveRound[] = [];
  records.forEach((record, index) => {
    const last = rounds[rounds.length - 1];
    const previous = last?.entries[last.entries.length - 1];
    if (!last || !previous || colorIndex(record.color) < colorIndex(previous.record.color)) {
      rounds.push({ number: rounds.length + 1, entries: [{ record, index }] });
    } else {
      last.entries.push({ record, index });
    }
  });
  return rounds;
}

/** The records two by two: one row per move number, White's turn on the left. */
export function moveRows(records: readonly MoveRecord[]): MoveRow[] {
  const rows: MoveRow[] = [];
  records.forEach((record, index) => {
    let row = rows[rows.length - 1];
    if (record.color === 'White' || !row || row.black) {
      row = { number: rows.length + 1 };
      rows.push(row);
    }
    if (record.color === 'White') {
      row.white = record;
      row.whiteIndex = index;
    } else {
      row.black = record;
      row.blackIndex = index;
    }
  });
  return rows;
}

const FIGURINE_LETTERS: Record<string, string> = { K: 'king', Q: 'queen', R: 'rook', B: 'bishop', N: 'knight' };

/**
 * A notation split for a figurine: the standard piece whose letter starts it, and the rest. Other
 * pieces keep their letter. Only the piece the host says moved gets a figurine, so a custom piece
 * that happens to use "N" is never drawn as a knight.
 */
export function figurine(notation: string, piece: string | undefined): { kind: string | null; text: string } {
  const kind = FIGURINE_LETTERS[notation[0]];
  if (kind && kind === piece) return { kind, text: notation.slice(1) };
  return { kind: null, text: notation };
}

/** How a move of the list is written: with `traditional` as players of xiangqi do in Vietnam, where the
 * host says how (roadmap 47). "?" for one the player may not know. */
export function recordText(
  record: Pick<MoveRecord, 'notation' | 'traditional'> | undefined,
  traditional: boolean,
): string {
  return (traditional ? record?.traditional : undefined) ?? record?.notation ?? '?';
}

// ---------- promotion ----------

/**
 * Where the promotion chooser opens: over the column of the target square, growing down from the
 * top edge when the square is in the upper half of the board, up from the bottom edge otherwise.
 */
export function promotionPlacement(
  view: PlayerView,
  target: Square,
  rows: Square[][] = displayRows(view.width, view.height, view.perspective),
): { column: number; fromTop: boolean } {
  for (let row = 0; row < rows.length; row += 1) {
    const column = rows[row].findIndex((square) => sameSquare(square, target));
    if (column >= 0) return { column, fromTop: row < view.height / 2 };
  }
  return { column: 0, fromTop: true };
}

// ---------- saves ----------

/** "2026-12-15 14:05" in local time, for save names and the save list. */
export function formatDateTime(date: Date): string {
  const pad = (value: number): string => String(value).padStart(2, '0');
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())} ${pad(date.getHours())}:${pad(date.getMinutes())}`;
}

// ---------- the piece library: moves in words ----------

const UNIT_DIRECTIONS: [number, number, keyof typeof strings & `dir${string}`][] = [
  [0, 1, 'dirForward'],
  [0, -1, 'dirBack'],
  [-1, 0, 'dirLeft'],
  [1, 0, 'dirRight'],
  [-1, 1, 'dirForwardLeft'],
  [1, 1, 'dirForwardRight'],
  [-1, -1, 'dirBackLeft'],
  [1, -1, 'dirBackRight'],
];

/** Words for a set of one-square directions (as White sees them). */
export function directionWords(vectors: readonly (readonly [number, number])[]): string {
  const has = (f: number, r: number): boolean => vectors.some(([vf, vr]) => Math.sign(vf) === f && Math.sign(vr) === r);
  const present = UNIT_DIRECTIONS.filter(([f, r]) => has(f, r));
  const orthogonal = present.filter(([f, r]) => f === 0 || r === 0).length === 4;
  const diagonal = present.filter(([f, r]) => f !== 0 && r !== 0).length === 4;
  if (orthogonal && diagonal) return strings.dirAll;
  const words: string[] = [];
  if (orthogonal) words.push(strings.dirOrthogonal);
  if (diagonal) words.push(strings.dirDiagonal);
  if (!orthogonal) {
    if (has(0, 1)) words.push(strings.dirForward);
    if (has(0, -1)) words.push(strings.dirBack);
    if (has(-1, 0) && has(1, 0)) words.push(strings.dirSideways);
    else if (has(-1, 0)) words.push(strings.dirLeft);
    else if (has(1, 0)) words.push(strings.dirRight);
  }
  if (!diagonal) {
    if (has(-1, 1) && has(1, 1)) words.push(strings.dirDiagForward);
    else if (has(-1, 1)) words.push(strings.dirForwardLeft);
    else if (has(1, 1)) words.push(strings.dirForwardRight);
    if (has(-1, -1) && has(1, -1)) words.push(strings.dirDiagBack);
    else if (has(-1, -1)) words.push(strings.dirBackLeft);
    else if (has(1, -1)) words.push(strings.dirBackRight);
  }
  return strings.joinList(words);
}

/** Words for leaps of other lengths: grouped by shape, with the directions they keep. */
export function shapeWords(vectors: readonly (readonly [number, number])[]): string {
  const shapes = new Map<string, (readonly [number, number])[]>();
  for (const vector of vectors) {
    const a = Math.min(Math.abs(vector[0]), Math.abs(vector[1]));
    const b = Math.max(Math.abs(vector[0]), Math.abs(vector[1]));
    const key = `${a},${b}`;
    shapes.set(key, [...(shapes.get(key) ?? []), vector]);
  }
  const words: string[] = [];
  for (const [key, members] of shapes) {
    const [a, b] = key.split(',').map(Number);
    let word = a === 0 ? strings.shapeStraight(b) : a === b ? strings.shapeDiagonal(a) : strings.shapeOblique(a, b);
    // A shape has 4 orientations when it is straight or diagonal, 8 otherwise.
    const full = a === 0 || a === b ? 4 : 8;
    if (members.length < full) {
      if (members.every(([, r]) => r > 0)) word = strings.shapeForward(word);
      else if (members.every(([, r]) => r < 0)) word = strings.shapeBack(word);
      else word = strings.shapeSome(word);
    }
    words.push(word);
  }
  return strings.joinList(words);
}

/**
 * How far a leaper reaches when it lands on every square up to a distance, along files and ranks
 * and along diagonals: `[4, 4]` for the Air Force, which is a slide over everything, not "leaps 2
 * squares, 3 squares, 4 squares". Null when the leaps are not such a set, or only one square long.
 */
export function leapReach(vectors: readonly (readonly [number, number])[]): [number, number] | null {
  const count = [new Map<number, number>(), new Map<number, number>()];
  for (const [f, r] of vectors) {
    const [a, b] = [Math.abs(f), Math.abs(r)];
    if (a !== 0 && b !== 0 && a !== b) return null;
    const line = count[a !== 0 && b !== 0 ? 1 : 0];
    line.set(Math.max(a, b), (line.get(Math.max(a, b)) ?? 0) + 1);
  }
  const reach = count.map((line) =>
    Array.from({ length: line.size }, (_, index) => line.get(index + 1)).every((found) => found === 4) ? line.size : -1,
  );
  return reach.includes(-1) || Math.max(...reach) < 2 ? null : [reach[0], reach[1]];
}

const isUnit = ([f, r]: readonly [number, number]): boolean => Math.abs(f) <= 1 && Math.abs(r) <= 1;

/** One move rule in words; `within` names the zones it stays inside of (`groupRules`). */
export function ruleLine(rule: RuleInfo, within: readonly string[] = []): string {
  const units = rule.vectors.filter(isUnit);
  const longer = rule.vectors.filter((vector) => !isUnit(vector));
  const dirs = directionWords(rule.vectors);
  let text: string;
  switch (rule.kind) {
    case 'leap': {
      const reach = rule.lame ? null : leapReach(rule.vectors);
      if (reach) {
        const [straight, diagonal] = reach;
        const ways: string[] = [];
        if (straight === diagonal) ways.push(strings.reachWithin(straight, strings.dirAll));
        else {
          if (straight > 0) ways.push(strings.reachWithin(straight, strings.dirOrthogonal));
          if (diagonal > 0) ways.push(strings.reachWithin(diagonal, strings.dirDiagonal));
        }
        text = strings.ruleReach(strings.joinList(ways));
        break;
      }
      const parts: string[] = [];
      if (units.length > 0) parts.push(strings.ruleStep(directionWords(units)));
      // A lame leap is not a leap over anything: say how it is blocked instead.
      if (longer.length > 0) parts.push((rule.lame ? strings.ruleLeapLame : strings.ruleLeap)(shapeWords(longer)));
      text = parts.join('; ');
      break;
    }
    case 'slide': {
      const parts: string[] = [];
      if (units.length > 0) parts.push(strings.ruleSlide(directionWords(units), rule.max));
      if (longer.length > 0) parts.push(strings.ruleRider(shapeWords(longer), rule.max));
      text = parts.join('; ') + (rule.min > 1 ? strings.ruleMin(rule.min) : '');
      break;
    }
    case 'hop':
      text = strings.ruleHop(longer.length > 0 && units.length === 0 ? shapeWords(longer) : dirs, rule.max);
      break;
    case 'bent':
      text = strings.ruleBent(dirs, rule.turn === 'diagonal' ? strings.turnDiagonal : strings.turnOrthogonal, rule.max);
      if (rule.min > 1) text += strings.ruleMin(rule.min);
      break;
    case 'teleport':
      text = rule.mode === 'capture' ? strings.ruleTeleportCapture(rule.same_color) : strings.ruleTeleportMove;
      break;
    case 'path':
      text = strings.rulePath(dirs, rule.max, rule.turn === 'fan');
      break;
    case 'edge':
      text = strings.ruleEdge;
      break;
    case 'swap':
      text = strings.ruleSwap;
      break;
    case 'jump':
      text = rule.multi ? strings.ruleLongLeap(dirs) : strings.ruleJump(dirs, rule.max);
      break;
  }
  // Teleports, swaps and jumps say in their own words what they may do.
  const modeSaid = rule.kind === 'teleport' || rule.kind === 'swap' || rule.kind === 'jump';
  if (!modeSaid && rule.mode === 'move') text += strings.modeMoveOnly;
  if (!modeSaid && rule.mode === 'capture') text += strings.modeCaptureOnly;
  if (rule.only_unmoved) text += strings.ruleOnlyUnmoved;
  if (rule.royal_only) text += strings.ruleRoyalOnly;
  if (rule.again) text += rule.again === 'any' ? strings.ruleAgainAny : strings.ruleAgainLine;
  if (rule.shuns.length > 0) text += strings.ruleShuns(strings.joinList(rule.shuns.map((tag) => strings.tagName(tag))));
  if (rule.targets.length > 0)
    text += strings.ruleTargets(strings.joinList(rule.targets.map((tag) => strings.tagName(tag))));
  if (rule.blocked_by.length > 0)
    text += strings.ruleBlockedBy(strings.joinList(rule.blocked_by.map((tag) => strings.tagName(tag))));
  if (rule.remote === 'optional') text += strings.ruleRemoteOptional;
  if (rule.remote === 'when_barred') text += strings.ruleRemoteBarred;
  if (within.length > 0) {
    text += strings.ruleWithin(within.map((zone) => strings.zoneShort(zone)));
  } else {
    if (rule.from_zone) text += strings.ruleFromZone(strings.zoneShort(rule.from_zone));
    if (rule.to_zone) text += strings.ruleToZone(strings.zoneShort(rule.to_zone));
  }
  return `${text}.`;
}

/**
 * The rules of a piece with the ones that only differ by the zone they stay inside of put
 * together: "on this side of the river or on the other one" is one rule, not two.
 */
export function groupRules(rules: readonly RuleInfo[]): { rule: RuleInfo; within: string[] }[] {
  const groups: { rule: RuleInfo; within: string[]; key: string }[] = [];
  for (const rule of rules) {
    const inside = rule.from_zone !== '' && rule.from_zone === rule.to_zone;
    const key = inside ? JSON.stringify({ ...rule, from_zone: '', to_zone: '' }) : '';
    const same = inside ? groups.find((group) => group.key === key) : undefined;
    if (same) same.within.push(rule.from_zone);
    else groups.push({ rule, within: inside ? [rule.from_zone] : [], key });
  }
  return groups.map(({ rule, within }) => ({ rule, within }));
}

/** Every way a piece moves, in words: its rules, then castling, en passant and promotion. */
export function moveLines(piece: PieceInfo, lookup: PieceLookup): string[] {
  const lines = groupRules(piece.moves).map(({ rule, within }) => ruleLine(rule, within));
  if (piece.castling) lines.push(`${lookup.fischer_castling ? strings.ruleFischerCastling : strings.ruleCastling}.`);
  if (piece.en_passant) lines.push(`${strings.ruleEnPassant}.`);
  if (piece.promotes_to.length > 0) {
    const names = strings.joinList(
      piece.promotes_to.map((id) => {
        const entry = lookup.pieces.find((other) => other.id === id);
        return entry ? localName(entry) : id;
      }),
    );
    lines.push(
      `${piece.promotes_in ? strings.rulePromotesIn(names, strings.zoneShort(piece.promotes_in)) : strings.rulePromotes(names)}.`,
    );
  }
  if (lines.length === 0) lines.push(strings.ruleNone);
  return lines;
}

/** Library entries that match a family filter ('' for all) and a search text, by name or id. */
export function filterPieces<T extends { info: PieceInfo }>(
  entries: readonly T[],
  family: string,
  search: string,
): T[] {
  const needle = search.trim().toLowerCase();
  return entries.filter(({ info }) => {
    if (family && info.family !== family) return false;
    if (!needle) return true;
    return [info.id, info.name, info.name_en].some((text) => text.toLowerCase().includes(needle));
  });
}

/** The families present in the library, in a fixed order (unknown ones last). */
export function libraryFamilies(families: readonly string[]): string[] {
  const order = [
    'chess',
    'original',
    'arcane',
    'legion',
    'rogue',
    'fairy',
    'historic',
    'draughts',
    'makruk',
    'commander',
    'xiangqi',
    'banqi',
    'janggi',
    'shogi',
  ];
  const present = [...new Set(families.filter(Boolean))];
  return present.sort((a, b) => {
    const ia = order.indexOf(a);
    const ib = order.indexOf(b);
    return (ia < 0 ? order.length : ia) - (ib < 0 ? order.length : ib) || a.localeCompare(b);
  });
}

/** The variants the guide shows a map page for: those with tiles, portals or terrain events. */
export function guideMaps(variants: readonly VariantSummary[]): VariantSummary[] {
  return variants.filter((variant) => variant.map);
}

// ---------- roadmap 16: what every chess game has ----------

/** The sounds of the game, played by `sound.ts`. */
export type SoundKind =
  | 'move'
  | 'capture'
  | 'castle'
  | 'check'
  | 'end'
  | 'start'
  | 'notify'
  | 'lowtime'
  // Roadmap 57: an item used, by what it does, and what happens in a run.
  | 'summon'
  | 'strike'
  | 'tile'
  | 'transform'
  | 'charm'
  // Roadmap 63: a turn made longer, and a blast.
  | 'haste'
  | 'blast'
  | 'relic'
  | 'purchase'
  | 'victory'
  | 'defeat';

/** The sound of a move as it is written; `over` when it ended the game. */
export function moveSound(notation: string, over: boolean): SoundKind {
  if (over || notation.endsWith('#')) return 'end';
  if (notation.endsWith('+')) return 'check';
  // "_" is a shot at a square (roadmap 23): it takes what stands there too.
  if (notation.includes('x') || notation.includes('_')) return 'capture';
  return notation.startsWith('O-O') ? 'castle' : 'move';
}

/**
 * The sound for a new snapshot of the same game: the move that was just played (a capture when
 * the notation says so, or when one of the player's pieces was just taken), a check, the end of
 * the game, an opponent's draw offer. Null when nothing new happened.
 */
export function soundFor(previous: Snapshot, next: Snapshot): SoundKind | null {
  if (next.view.outcome) return previous.view.outcome ? null : 'end';
  const before = previous.moves;
  const after = next.moves;
  // A takeback.
  if (after.length < before.length) return 'move';
  const last = after[after.length - 1];
  // Another person who sits down at the screen reads the same turns in other words.
  const samePlayer = previous.view.perspective === next.view.perspective;
  const played =
    last !== undefined &&
    (after.length > before.length || (samePlayer && before[before.length - 1]?.notation !== last.notation));
  if (!played) {
    const offered =
      next.draw_offer !== undefined &&
      next.draw_offer.by !== next.view.perspective &&
      next.draw_offer.by !== previous.draw_offer?.by;
    const takeback =
      next.takeback_offer !== undefined &&
      next.takeback_offer.by !== next.view.perspective &&
      previous.takeback_offer === undefined;
    return offered || takeback ? 'notify' : null;
  }
  if (next.view.in_check) return 'check';
  const notation = last.notation ?? '';
  if (last.color !== next.view.perspective && next.view.lost.length > 0) return 'capture';
  // What the player could not see giving check is a move like any other.
  return moveSound(notation.replace(/[+#]+$/, ''), false);
}

/** What one player is ahead by: the pieces it has more of than the other player, and the lead in
 * pawns (100 centipawns). */
export interface Material {
  pieces: string[];
  lead: number;
}

/**
 * Whether the material can be counted from the view: every piece of both players is in it.
 * Without fog, ambush and cover, or once the game is over.
 */
export function materialVisible(info: VariantInfo, view: PlayerView): boolean {
  if (info.players !== 2 || view.cells.some((cell) => cell.type === 'Fog')) return false;
  return (
    view.outcome !== undefined || (!info.fog && info.max_hidden === 0 && !info.tiles.some((tile) => tile.conceals))
  );
}

/**
 * The material difference of a game of two, as most chess sites show it: for each player, the
 * pieces it has more of than the other player (cheapest first) and its lead in pawns. Royal pieces
 * are not counted. Null when the view does not show every piece (`materialVisible`).
 */
export function materialDiff(info: VariantInfo, view: PlayerView): Map<Color, Material> | null {
  // Under drops the pieces taken are shown in the hands instead.
  if (info.drops || !materialVisible(info, view)) return null;
  // What lies face down is worth what nobody knows (roadmap 44).
  if (view.facedown && view.facedown.squares.length > 0) return null;
  const [first, second] = playerColors(2);
  const counts = new Map<string, number>();
  const totals = new Map<Color, number>([
    [first, 0],
    [second, 0],
  ]);
  const add = (kind: string, color: Color): void => {
    const piece = info.pieces.find((entry) => entry.id === kind);
    if (!piece || piece.royal) return;
    counts.set(kind, (counts.get(kind) ?? 0) + (color === first ? 1 : -1));
    totals.set(color, (totals.get(color) ?? 0) + piece.value);
  };
  for (const cell of view.cells) if (cell.type === 'Piece') add(cell.kind, cell.color);
  for (const { square, pieces } of view.carried) {
    const carrier = cellAt(view, square);
    if (carrier.type === 'Piece') for (const kind of pieces) add(kind, carrier.color);
  }
  const value = (kind: string): number => info.pieces.find((entry) => entry.id === kind)?.value ?? 0;
  const kinds = [...counts.keys()].sort((a, b) => value(a) - value(b) || a.localeCompare(b));
  const side = (color: Color, sign: number): Material => {
    const pieces: string[] = [];
    for (const kind of kinds) {
      const extra = (counts.get(kind) ?? 0) * sign;
      for (let index = 0; index < extra; index += 1) pieces.push(kind);
    }
    const difference = ((totals.get(color) ?? 0) - (totals.get(color === first ? second : first) ?? 0)) / 100;
    return { pieces, lead: Math.max(0, Math.round(difference)) };
  };
  return new Map([
    [first, side(first, 1)],
    [second, side(second, -1)],
  ]);
}

/** The PGN result of a game of two: "1-0", "0-1", "1/2-1/2", or "*" while it runs. */
export function pgnResult(outcome: Outcome | undefined): string {
  if (!outcome) return '*';
  if (outcome.type === 'Draw') return '1/2-1/2';
  return outcome.winner === 'White' ? '1-0' : '0-1';
}

export interface PgnGame {
  event: string;
  date: Date;
  white: string;
  black: string;
  variant: string;
  moves: readonly MoveRecord[];
  outcome?: Outcome;
  /** What `ImportGame` needs to open the same game again (roadmap 17): the variant's id, and for a
   * game of a mode the mode, the board and the seed that laid it out. */
  variantId?: string;
  mode?: string;
  board?: string;
  seed?: number;
  /** The way the game was drawn from its seed (`DRAWING_EDITION`); absent for one imported from a text
   * without it, which may be older. */
  edition?: number;
  /** The armies, bans or position that game was started with (roadmap 28). */
  prepare?: Preparation;
  /** How the sides set their pieces out (`Snapshot.lineups`), Black's before White's. */
  lineups?: readonly string[];
  /** The position the game started from, when it was imported from one (roadmap 32). */
  fen?: string;
}

/** The way games are drawn from their seed and end, for the `Edition` header; must match `EDITION` in
 * `crates/host/src/import.rs`. */
export const DRAWING_EDITION = 50;

/** What the PGN of a saved game has to say once it is loaded; nothing where the host says it cannot. */
export function savedOrigin(save: SaveInfo | undefined): {
  seed?: number;
  edition?: number;
  setup?: { mode?: string; board?: string; prepare?: Preparation };
} {
  if (!save?.origin) return {};
  const { seed, mode, board, handicap } = save.origin;
  const prepare = handicap ? { prepare: { handicap } } : {};
  const setup =
    mode !== undefined && board !== undefined ? { mode, board, ...prepare } : handicap ? prepare : undefined;
  return { seed, edition: DRAWING_EDITION, ...(setup ? { setup } : {}) };
}

/**
 * The game as PGN text, for copying. The moves are the player's own move list: a move hidden in
 * the fog is "?", the steps of a turn of several moves are joined by "→" (so this is PGN for
 * people, not for every chess program).
 */
export function pgnText(game: PgnGame): string {
  const quote = (text: string): string => text.replace(/\\/g, '\\\\').replace(/"/g, '\\"');
  const pad = (value: number): string => String(value).padStart(2, '0');
  const date = `${game.date.getFullYear()}.${pad(game.date.getMonth() + 1)}.${pad(game.date.getDate())}`;
  const result = pgnResult(game.outcome);
  const headers = [
    ['Event', game.event],
    ['Site', 'Fog Chess'],
    ['Date', date],
    ['Round', '-'],
    ['White', game.white],
    ['Black', game.black],
    ['Result', result],
    ['Variant', game.variant],
    ...(game.variantId ? [['VariantId', game.variantId]] : []),
    ...(game.mode && game.board
      ? [
          ['Mode', game.mode],
          ['Board', game.board],
        ]
      : []),
    ...(game.seed !== undefined ? [['Seed', String(game.seed)]] : []),
    ...(game.seed !== undefined && game.edition !== undefined ? [['Edition', String(game.edition)]] : []),
    ...(game.fen
      ? [
          ['SetUp', '1'],
          ['FEN', game.fen],
        ]
      : []),
    ...(game.prepare ? [['Prepare', JSON.stringify(game.prepare)]] : []),
    ...(game.lineups && game.lineups.length > 0 ? [['Lineups', game.lineups.join(' ')]] : []),
  ].map(([key, value]) => `[${key} "${quote(value)}"]`);
  const tokens: string[] = [];
  for (const row of moveRows(game.moves)) {
    const text = (record: MoveRecord | undefined): string => (record?.notation ?? '?').replace(/ → /g, '→');
    tokens.push(`${row.number}.`);
    tokens.push(row.white ? text(row.white) : '..');
    if (row.black) tokens.push(text(row.black));
  }
  tokens.push(result);
  const lines: string[] = [];
  let line = '';
  for (const token of tokens) {
    if (line && line.length + 1 + token.length > 80) {
      lines.push(line);
      line = token;
    } else {
      line = line ? `${line} ${token}` : token;
    }
  }
  if (line) lines.push(line);
  return `${headers.join('\n')}\n\n${lines.join('\n')}\n`;
}

/** What the headers of a text say the game was laid out from, so that an imported game can be copied
 * again: its seed and edition, and the mode, board and preparation. */
export function pgnOrigin(
  text: string,
): Pick<PgnGame, 'seed' | 'edition'> & { setup?: { mode?: string; board?: string; prepare?: Preparation } } {
  const headers = new Map<string, string>();
  for (const [, key, value] of text.matchAll(/^\s*\[(\w+)\s+"((?:[^"\\]|\\.)*)"\]\s*$/gm))
    headers.set(key, value.replace(/\\(.)/g, '$1'));
  const number = (key: string): number | undefined => {
    const value = headers.get(key);
    return value !== undefined && /^\d+$/.test(value) ? Number(value) : undefined;
  };
  const [seed, edition, mode, board] = [number('Seed'), number('Edition'), headers.get('Mode'), headers.get('Board')];
  let prepare: Preparation | undefined;
  try {
    prepare = headers.has('Prepare') ? (JSON.parse(headers.get('Prepare') ?? '') as Preparation) : undefined;
  } catch {
    // The host read the text already: it says so when a header is no good.
  }
  return {
    ...(seed !== undefined ? { seed } : {}),
    ...(edition !== undefined ? { edition } : {}),
    // Pieces may be left out of a ready-made variant too (roadmap 45).
    ...(mode && board
      ? { setup: { mode, board, ...(prepare ? { prepare } : {}) } }
      : prepare
        ? { setup: { prepare } }
        : {}),
  };
}

/** Of several legal moves between the same two squares, the promotion to the most valuable piece
 * (a move that does not promote counts least). Where no piece promotes, the whole square goes
 * (roadmap 23) rather than some of its pieces, and it goes there rather than firing from afar. */
export function bestPromotion(choices: readonly Move[], info: Pick<VariantInfo, 'pieces'>): Move | undefined {
  const worth = (move: Move): number =>
    move.promotion
      ? (info.pieces.find((piece) => piece.id === move.promotion)?.value ?? 0)
      : -1 - (move.unit ? 4 - unitKinds(move).length : 0) - (move.action ? 1 : 0);
  return choices.reduce<Move | undefined>(
    (best, move) => (best === undefined || worth(move) > worth(best) ? move : best),
    undefined,
  );
}

/**
 * The legal move a move planned ahead (premove) or a promotion made automatically stands for:
 * the only legal move between the two squares, or the best promotion. Null when there is none.
 */
export function pickMove(
  moves: readonly Move[],
  from: Square,
  to: Square,
  info: Pick<VariantInfo, 'pieces'>,
): Move | null {
  const choices = movesBetween(moves, from, to);
  if (choices.length <= 1) return choices[0] ?? null;
  return bestPromotion(choices, info) ?? null;
}

/** A move set up during the opponent's turn, played when the turn comes if it is legal then. */
export interface Premove {
  from: Square;
  to: Square;
}

/**
 * The board as the player will see it once the premoves are played: each moves the piece on its
 * `from` square to its `to` square, over whatever stood there. Only for drawing the board and
 * picking up pieces: no rule is applied (the host judges each premove when it is played). A premove
 * whose square no longer holds one of the player's pieces (taken meanwhile) moves nothing.
 */
export function premoveView(view: PlayerView, premoves: readonly Premove[]): PlayerView {
  if (premoves.length === 0) return view;
  const cells = [...view.cells];
  let promoted = view.promoted;
  let carried = view.carried;
  let down = view.facedown?.squares ?? [];
  const inside = (square: Square): boolean =>
    square.file >= 0 && square.file < view.width && square.rank >= 0 && square.rank < view.height;
  const index = (square: Square): number => square.rank * view.width + square.file;
  for (const premove of premoves) {
    if (!inside(premove.from) || !inside(premove.to) || sameSquare(premove.from, premove.to)) continue;
    const piece = cells[index(premove.from)];
    if (piece?.type !== 'Piece' || piece.color !== view.perspective) continue;
    cells[index(premove.to)] = piece;
    cells[index(premove.from)] = { type: 'Empty' };
    promoted = promoted
      .filter((entry) => !sameSquare(entry.square, premove.to))
      .map((entry) => (sameSquare(entry.square, premove.from) ? { ...entry, square: premove.to } : entry));
    carried = carried
      .filter((entry) => !sameSquare(entry.square, premove.to))
      .map((entry) => (sameSquare(entry.square, premove.from) ? { ...entry, square: premove.to } : entry));
    // What a piece turns up as is not known before it has moved: until then it is drawn face down.
    down = down
      .filter((square) => !sameSquare(square, premove.to))
      .map((square) => (sameSquare(square, premove.from) ? premove.to : square));
  }
  return {
    ...view,
    cells,
    promoted,
    carried,
    ...(view.facedown ? { facedown: { ...view.facedown, squares: down } } : {}),
  };
}

/** Colours of the arrows and square highlights drawn with the right mouse button. */
export type Mark = 'green' | 'red' | 'blue' | 'yellow' | 'hint';

export interface Arrow {
  from: Square;
  to: Square;
  mark: Mark;
}

/** A square coloured with the right mouse button. */
export interface Highlight {
  square: Square;
  mark: Mark;
}

/**
 * The colour of a mark from the keys held, as on chess.com: a square is red, an arrow orange
 * (`yellow`); Ctrl swaps the two, Shift makes either green, Alt blue.
 */
export function markFor(
  keys: { shiftKey: boolean; altKey: boolean; ctrlKey: boolean },
  shape: 'square' | 'arrow',
): Mark {
  if (keys.shiftKey) return 'green';
  if (keys.altKey) return 'blue';
  const plain: Mark = shape === 'square' ? 'red' : 'yellow';
  if (keys.ctrlKey) return plain === 'red' ? 'yellow' : 'red';
  return plain;
}

/** Draws an arrow, or rubs it out when the same one is there; another colour replaces it. */
export function toggleArrow(arrows: readonly Arrow[], arrow: Arrow): Arrow[] {
  const same = (other: Arrow): boolean => sameSquare(other.from, arrow.from) && sameSquare(other.to, arrow.to);
  const existing = arrows.find(same);
  const rest = arrows.filter((other) => !same(other));
  return existing?.mark === arrow.mark ? rest : [...rest, arrow];
}

/** Colours a square, or rubs it out when the same colour is there; another colour replaces it. */
export function toggleHighlight(highlights: readonly Highlight[], highlight: Highlight): Highlight[] {
  const existing = highlights.find((other) => sameSquare(other.square, highlight.square));
  const rest = highlights.filter((other) => !sameSquare(other.square, highlight.square));
  return existing?.mark === highlight.mark ? rest : [...rest, highlight];
}

/** Where the squares are drawn: centres in percent of the board's width and height, the size of a
 * cell in the same units, and the board's width over its height. */
export interface BoardGeometry {
  centers: Map<string, { x: number; y: number }>;
  cellWidth: number;
  cellHeight: number;
  aspect: number;
}

/** The geometry of the board as drawn for `orientation` (the player sitting at the bottom). */
export function boardGeometry(info: VariantInfo, orientation: Color): BoardGeometry {
  const centers = new Map<string, { x: number; y: number }>();
  if (info.geometry === 'round') {
    const layout = roundLayout(info, orientation);
    for (const cell of layout.cells) {
      centers.set(squareName(cell.square), { x: cell.left + cell.box / 2, y: cell.top + cell.box / 2 });
    }
    return { centers, cellWidth: layout.width, cellHeight: layout.height, aspect: layout.aspect };
  }
  if (info.geometry === 'hex' || info.geometry === 'kingdoms') {
    const layout = info.geometry === 'hex' ? hexLayout(info, orientation) : kingdomsLayout(info, orientation);
    for (const cell of layout.cells) {
      centers.set(squareName(cell.square), { x: cell.left + layout.width / 2, y: cell.top + layout.height / 2 });
    }
    return { centers, cellWidth: layout.width, cellHeight: layout.height, aspect: layout.aspect };
  }
  boardRows(info, orientation).forEach((row, rowIndex) => {
    row.forEach((square, column) => {
      centers.set(squareName(square), {
        x: ((column + 0.5) * 100) / info.width,
        y: ((rowIndex + 0.5) * 100) / info.height,
      });
    });
  });
  return { centers, cellWidth: 100 / info.width, cellHeight: 100 / info.height, aspect: info.width / info.height };
}

/**
 * The outline of an arrow from the centre of `from` to the centre of `to`, as SVG polygon points
 * in a box `aspect × 100` wide and 100 high (so that it is not stretched). Empty for one square.
 */
export function arrowPoints(geometry: BoardGeometry, from: Square, to: Square): string {
  const a = geometry.centers.get(squareName(from));
  const b = geometry.centers.get(squareName(to));
  if (!a || !b) return '';
  const size = geometry.cellHeight;
  const ax = a.x * geometry.aspect;
  const bx = b.x * geometry.aspect;
  const length = Math.hypot(bx - ax, b.y - a.y);
  const headLength = 0.38 * size;
  if (length <= headLength) return '';
  const dx = (bx - ax) / length;
  const dy = (b.y - a.y) / length;
  const shaft = 0.09 * size;
  const head = 0.24 * size;
  // Leave a little of the target square free, as most chess sites do.
  const tipX = bx - dx * 0.12 * size;
  const tipY = b.y - dy * 0.12 * size;
  const baseX = tipX - dx * headLength;
  const baseY = tipY - dy * headLength;
  const startX = ax + dx * 0.2 * size;
  const startY = a.y + dy * 0.2 * size;
  const point = (x: number, y: number): string => `${Math.round(x * 100) / 100},${Math.round(y * 100) / 100}`;
  return [
    point(startX - dy * shaft, startY + dx * shaft),
    point(baseX - dy * shaft, baseY + dx * shaft),
    point(baseX - dy * head, baseY + dx * head),
    point(tipX, tipY),
    point(baseX + dy * head, baseY - dx * head),
    point(baseX + dy * shaft, baseY - dx * shaft),
    point(startX + dy * shaft, startY - dx * shaft),
  ].join(' ');
}

/** A piece to slide across the board: it now stands on `to`. */
export interface Flight {
  from: Square;
  to: Square;
}

function sameMove(a: Move | undefined, b: Move | undefined): boolean {
  if (!a || !b) return a === b;
  return moveName(a) === moveName(b);
}

/**
 * The moves to slide when `next` follows `previous` in the same game: the player's own last move
 * (to where the piece really landed) and the opponent's when the view shows it. Nothing when the
 * game went back (a takeback), and only where a piece now stands. A piece that boarded another one
 * does not slide: what stands there now is the piece that carries it. When another person sat down
 * at the screen, only the move that brought the turn to them is new.
 */
export function flightsBetween(previous: PlayerView, next: PlayerView): Flight[] {
  if (next.ply < previous.ply) return [];
  const samePlayer = previous.perspective === next.perspective;
  if (!samePlayer && next.ply === previous.ply) return [];
  const flights: Flight[] = [];
  const mine = next.my_last_move;
  if (samePlayer && mine && !mine.action && !sameMove(previous.my_last_move, mine)) {
    const end = next.collision?.landed ?? next.my_last_landing ?? mine.to;
    if (!sameSquare(mine.from, end)) flights.push({ from: mine.from, to: end });
  }
  const theirs = next.opponent_last_move;
  if (theirs && !theirs.action && !(samePlayer && sameMove(previous.opponent_last_move, theirs))) {
    flights.push({ from: theirs.from, to: theirs.to });
  }
  const boarded = ({ to }: Flight): boolean => {
    const before = cellAt(previous, to);
    const now = cellAt(next, to);
    return (
      before.type === 'Piece' && now.type === 'Piece' && before.color === now.color && carriedAt(next, to).length > 0
    );
  };
  return flights.filter((flight) => cellAt(next, flight.to).type === 'Piece' && !boarded(flight));
}

/** How many turns of the move list are the player's own. */
export function ownTurns(moves: readonly MoveRecord[], color: Color): number {
  return moves.filter((record) => record.color === color).length;
}

// ---------- Cờ Tam Quốc (roadmap 19) ----------

/** A line of the drawing of the three-kingdoms board, in the units of `board-marks`
 * (`aspect × 100` wide, 100 high). */
export interface BoardLine {
  kind: 'grid' | 'palace' | 'cross' | 'centre' | 'mark';
  x1: number;
  y1: number;
  x2: number;
  y2: number;
}

export interface KingdomsLayout extends HexLayout {
  lines: BoardLine[];
  /** The river between the three halves, as SVG polygon points. */
  river: string;
}

/** How far the river bank of each half is from the middle of the board, in point spacings. */
const KINGDOM_RIVER = 3.2;

/**
 * The three-kingdoms board (`geometry = "kingdoms"`): three halves of a xiangqi board, stored as
 * thirds of the grid, drawn round the middle 120° apart with the viewer's half at the bottom. The
 * pieces stand on the points; the lines are those of xiangqi, plus the ones that cross the river
 * to the neighbours and the three-way crossing of the middle files.
 */
export function kingdomsLayout(info: VariantInfo, perspective: Color): KingdomsLayout {
  const half = Math.max(1, Math.floor(info.height / 3));
  const mid = (info.width - 1) / 2;
  const own = bottomKingdom(perspective);
  const spot = (file: number, rank: number): { x: number; y: number } => {
    const kingdom = Math.floor(rank / half);
    const local = rank % half;
    // Up is +y here; the screen's y goes down.
    const x = file - mid;
    const y = -(KINGDOM_RIVER + (half - 1 - local));
    const turn = (((kingdom - own + 3) % 3) * 2 * Math.PI) / 3;
    const cos = Math.cos(turn);
    const sin = Math.sin(turn);
    return { x: x * cos - y * sin + 0, y: -(x * sin + y * cos) + 0 };
  };
  const points: { square: Square; x: number; y: number }[] = [];
  for (let rank = 0; rank < 3 * half; rank += 1) {
    for (let file = 0; file < info.width; file += 1) points.push({ square: { file, rank }, ...spot(file, rank) });
  }
  const pad = 0.6;
  const minX = Math.min(...points.map((point) => point.x)) - pad;
  const maxX = Math.max(...points.map((point) => point.x)) + pad;
  const minY = Math.min(...points.map((point) => point.y)) - pad;
  const maxY = Math.max(...points.map((point) => point.y)) + pad;
  const totalWidth = maxX - minX;
  const totalHeight = maxY - minY;
  const cells = points.map((point) => ({
    square: point.square,
    left: ((point.x - 0.5 - minX) / totalWidth) * 100,
    top: ((point.y - 0.5 - minY) / totalHeight) * 100,
  }));
  // In the units of the marks: x scaled like y.
  const at = (point: { x: number; y: number }): { x: number; y: number } => ({
    x: ((point.x - minX) / totalHeight) * 100,
    y: ((point.y - minY) / totalHeight) * 100,
  });
  const lines: BoardLine[] = [];
  const line = (kind: BoardLine['kind'], a: { x: number; y: number }, b: { x: number; y: number }): void => {
    const p = at(a);
    const q = at(b);
    lines.push({ kind, x1: p.x, y1: p.y, x2: q.x, y2: q.y });
  };
  const bank = half - 1;
  const last = info.width - 1;
  for (let kingdom = 0; kingdom < 3; kingdom += 1) {
    const base = kingdom * half;
    for (let local = 0; local < half; local += 1) line('grid', spot(0, base + local), spot(last, base + local));
    for (let file = 0; file <= last; file += 1) line('grid', spot(file, base), spot(file, base + bank));
    if (info.width >= 3 && half >= 3) {
      line('palace', spot(mid - 1, base), spot(mid + 1, base + 2));
      line('palace', spot(mid + 1, base), spot(mid - 1, base + 2));
    }
    // Over the river: the files left of the middle meet the left neighbour's, mirrored.
    const left = ((kingdom + 2) % 3) * half;
    for (let file = 0; file < mid; file += 1) line('cross', spot(file, base + bank), spot(last - file, left + bank));
    line('centre', spot(mid, base + bank), { x: 0, y: 0 });
  }
  const river: string[] = [];
  for (let step = 0; step < 3; step += 1) {
    const base = ((own + step) % 3) * half + bank;
    for (const file of [0, last]) {
      const point = at(spot(file, base));
      river.push(`${point.x.toFixed(2)},${point.y.toFixed(2)}`);
    }
  }
  return {
    cells,
    width: 100 / totalWidth,
    height: 100 / totalHeight,
    aspect: totalWidth / totalHeight,
    lines,
    river: river.join(' '),
  };
}

// ---------- the boards the games come from (roadmap 28) ----------

/**
 * How the board of a game looks at home, for games that are not played on a chequered one: pieces
 * on the crossings of lines (xiangqi, janggi: they have a palace), or plain wood with a grid (the
 * shogi family and makruk: they have a promotion zone). Null for a chequered board.
 */
export function nativeBoard(info: Pick<VariantInfo, 'geometry' | 'zones'>): 'points' | 'wood' | null {
  if (info.geometry !== 'square') return null;
  if (info.zones.some((zone) => zone.id === 'palace')) return 'points';
  return info.zones.some((zone) => zone.id === 'promotion_zone') ? 'wood' : null;
}

export interface PointLines {
  aspect: number;
  lines: BoardLine[];
  /** The band between the two banks, where the game has a river. */
  river: { x: number; y: number; width: number; height: number } | null;
}

/** The size of the classic xiangqi board, and the points its wood marks with four small corners: where
 * the cannons and the soldiers of the near side start (file, rank); the far side mirrors them. */
const XIANGQI_BOARD = { width: 9, height: 10 };
const XIANGQI_MARKS: readonly (readonly [number, number])[] = [
  ...[1, 7].map((file) => [file, 2] as const),
  ...[0, 2, 4, 6, 8].map((file) => [file, 3] as const),
];
/** How far a corner of a mark stands from its point, and how long its arms are, in squares. */
const MARK_GAP = 0.1;
const MARK_ARM = 0.17;

/** The lines of a board played on points, in the units of `board-marks`: they run through the
 * middles of the squares, the files stop at the river, and the palaces have their diagonals. */
export function pointLines(info: VariantInfo, bottom: Color): PointLines {
  const step = 100 / info.height;
  const last = info.width - 1;
  const top = info.height - 1;
  const at = (file: number, rank: number): { x: number; y: number } => ({
    x: ((bottom === 'White') === !mirrors(info) ? file : last - file) * step + step / 2,
    y: (bottom === 'White' ? top - rank : rank) * step + step / 2,
  });
  const lines: BoardLine[] = [];
  const line = (kind: BoardLine['kind'], from: [number, number], to: [number, number]): void => {
    const a = at(...from);
    const b = at(...to);
    lines.push({ kind, x1: a.x, y1: a.y, x2: b.x, y2: b.y });
  };
  const banks = Array.from({ length: top }, (_, rank) => rank).filter((rank) =>
    zoneEdgeAbove(info, 'home_side', { file: 0, rank }),
  );
  const bank = banks.length === 1 ? banks[0] : null;
  for (let rank = 0; rank <= top; rank += 1) line('grid', [0, rank], [last, rank]);
  for (let file = 0; file <= last; file += 1) {
    if (bank === null || file === 0 || file === last) {
      line('grid', [file, 0], [file, top]);
    } else {
      line('grid', [file, 0], [file, bank]);
      line('grid', [file, bank + 1], [file, top]);
    }
  }
  for (const palace of info.zones.find((zone) => zone.id === 'palace')?.squares ?? []) {
    if (palace.length === 0) continue;
    const files = palace.map((square) => square.file);
    const ranks = palace.map((square) => square.rank);
    const [west, east, south, north] = [Math.min(...files), Math.max(...files), Math.min(...ranks), Math.max(...ranks)];
    line('palace', [west, south], [east, north]);
    line('palace', [west, north], [east, south]);
  }
  if (bank !== null && info.width === XIANGQI_BOARD.width && info.height === XIANGQI_BOARD.height) {
    for (const [file, low] of XIANGQI_MARKS) {
      for (const rank of [low, top - low]) {
        const { x, y } = at(file, rank);
        // A point on the edge has its corners on the inner side only.
        for (const dx of [-1, 1].filter((side) => x + side * step > 0 && x + side * step < info.width * step)) {
          for (const dy of [-1, 1]) {
            const [cx, cy] = [x + dx * MARK_GAP * step, y + dy * MARK_GAP * step];
            lines.push({ kind: 'mark', x1: cx, y1: cy, x2: cx + dx * MARK_ARM * step, y2: cy });
            lines.push({ kind: 'mark', x1: cx, y1: cy, x2: cx, y2: cy + dy * MARK_ARM * step });
          }
        }
      }
    }
  }
  const near = bank === null ? null : [at(0, bank), at(last, bank + 1)];
  return {
    aspect: info.width / info.height,
    lines,
    river: near
      ? {
          x: Math.min(near[0].x, near[1].x),
          y: Math.min(near[0].y, near[1].y),
          width: Math.abs(near[0].x - near[1].x),
          height: Math.abs(near[0].y - near[1].y),
        }
      : null,
  };
}

/** The characters of the Lords and the banners of Cờ Tam Quốc, by kingdom (Shu, Wei, Wu), and those
 * the two sides of janggi (Cho, Han) write differently. */
const KINGDOM_GLYPHS: Record<string, readonly string[]> = {
  kingdom_general: ['蜀', '魏', '吳'],
  kingdom_banner: ['火', '旗', '風'],
  palace_general: ['楚', '漢'],
  palace_soldier: ['卒', '兵'],
};

/** The characters of a xiangqi set: Red's and Black's (roadmap 28). */
const XIANGQI_GLYPHS: Record<string, readonly [string, string]> = {
  general: ['帥', '將'],
  advisor: ['仕', '士'],
  elephant: ['相', '象'],
  horse: ['傌', '馬'],
  chariot: ['俥', '車'],
  cannon: ['炮', '砲'],
  soldier: ['兵', '卒'],
};

/** The character a piece carries for its side, if it has its own there. Banqi is played with a xiangqi set. */
export function kingdomGlyph(kind: string, color: Color): string | undefined {
  const own = kind.startsWith('banqi_') ? XIANGQI_GLYPHS[kind.slice('banqi_'.length)] : KINGDOM_GLYPHS[kind];
  return own?.[colorIndex(color)];
}

/** The character of a piece in this game, where the set of the game writes it differently from the
 * piece library: the two sides of xiangqi, and the king among shogi pieces. */
export function setGlyph(
  info: Pick<VariantInfo, 'geometry' | 'zones' | 'pieces'>,
  kind: string,
  color: Color,
): string | undefined {
  const side = color === 'White' ? 0 : 1;
  const native = nativeBoard(info);
  // The river tells xiangqi from janggi, whose sides write the same characters.
  if (native === 'points' && info.zones.some((zone) => zone.id === 'home_side'))
    return XIANGQI_GLYPHS[baseKind(kind)]?.[side];
  if (native === 'wood' && kind === 'king' && info.pieces.some((piece) => piece.family === 'shogi'))
    return ['玉', '王'][side];
  return undefined;
}

// ---------- the draw offer, takeback and analysis (roadmap 17) ----------

/** A draw offer, or a request to take back, as the player sees it: who made it, whether the player
 * still has to answer, and who already agreed. */
export function offerState(
  offer: OfferInfo | undefined,
  perspective: Color,
): { by: Color; mine: boolean; waitingForMe: boolean; agreed: Color[] } | null {
  if (!offer) return null;
  const mine = offer.by === perspective;
  return { by: offer.by, mine, waitingForMe: !mine && !offer.agreed.includes(perspective), agreed: offer.agreed };
}

/** What a judged turn is called: what stands out about it (roadmap 65), or else its verdict. */
export type TurnKind = Verdict | TurnMark;

export function turnKind(turn: TurnAnalysis): TurnKind {
  return turn.mark ?? turn.verdict;
}

/** The sign of a judged turn after its move, as chess sites write them. */
export function verdictMark(kind: TurnKind): string {
  switch (kind) {
    case 'brilliant':
      return '!!';
    case 'great':
      return '!';
    case 'best':
      return '★';
    case 'good':
      return '';
    case 'inaccuracy':
      return '?!';
    case 'miss':
      return '×';
    case 'mistake':
      return '?';
    case 'blunder':
      return '??';
  }
}

/** A score in centipawns for the side to move, as a pawn count for White ("+1.3", "-0.5"), or a
 * mate-like score as "#". */
export function scoreText(score: number): string {
  if (Math.abs(score) >= 10_000) return score > 0 ? '+#' : '-#';
  // Rounded first, so that a few centipawns either way read "0.0", not "-0.0".
  const tenths = Math.round(score / 10);
  return `${tenths > 0 ? '+' : tenths < 0 ? '-' : ''}${(Math.abs(tenths) / 10).toFixed(1)}`;
}

/** The turns the analysis still has to judge, in batches of `size`: `[from, count]`. */
export function analysisBatches(total: number, done: number, size: number): [number, number][] {
  const out: [number, number][] = [];
  for (let from = done + 1; from <= total; from += size) out.push([from, Math.min(size, total - from + 1)]);
  return out;
}

/** What the importer is given: a FEN when the first word has a "/" and there is no header. */
export function looksLikeFen(text: string): boolean {
  const trimmed = text.trim();
  return !trimmed.startsWith('[') && (trimmed.split(/\s+/)[0] ?? '').includes('/');
}
