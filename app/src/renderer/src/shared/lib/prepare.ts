// What is chosen before a game (roadmap 28): an army built within a budget, banned pieces, a
// position set up by hand. The host checks all of it again and has the last word; what is counted
// here only tells the player while they build.
import type {
  ArmyRules,
  ArmySlot,
  ArmySource,
  Color,
  MapChoices,
  PieceInfo,
  PlacedPiece,
  PlayerView,
  PoolPiece,
  PositionDef,
  Preparation,
  Square,
  VariantInfo,
  ViewCell,
} from '../../../../shared/protocol/index';
import { sameSquare } from './logic';
import { cleanMap, isUsualMap } from './mapAmounts';

/** The pieces of the game: those of its mode, an army of the player's own, or a position. */
export type PrepareKind = 'usual' | 'army' | 'position';

export interface SavedArmy {
  name: string;
  mode: string;
  board: string;
  budget: number;
  army: ArmySlot[];
}

export interface SavedPosition {
  name: string;
  mode: string;
  board: string;
  position: PositionDef;
}

export interface Prepare {
  kind: PrepareKind;
  /** The budget of the armies, in percent of the ordinary one. */
  budget: number;
  /** What the other sides play against the army of the player. */
  others: ArmySource;
  /** How many pieces each side bans before the game; 0 for none. */
  bans: number;
  /** How much of each thing the rules lay on the map, for whichever rules are chosen (roadmap 36). */
  map: MapChoices;
  /** The army being built for each game, by `buildKey`. */
  builds: Record<string, ArmySlot[]>;
  /** The position being set up for each game, by `positionKey`. */
  positions: Record<string, PositionDef>;
  /** The ones kept under a name. */
  savedArmies: SavedArmy[];
  savedPositions: SavedPosition[];
}

const KEY = 'fog-chess.prepare';
export const BUDGETS = [70, 100, 130, 170] as const;
/** How many pieces each side may ban. */
export const BAN_COUNTS = [0, 1, 2, 3, 5] as const;
/** Most armies and positions kept under a name. */
const MAX_SAVED = 60;

export function defaultPrepare(): Prepare {
  return {
    kind: 'usual',
    budget: 100,
    others: 'same',
    bans: 0,
    map: {},
    builds: {},
    positions: {},
    savedArmies: [],
    savedPositions: [],
  };
}

const isObject = (value: unknown): value is Record<string, unknown> =>
  typeof value === 'object' && value !== null && !Array.isArray(value);
const isSquare = (value: unknown): value is Square =>
  isObject(value) && Number.isInteger(value.file) && Number.isInteger(value.rank);

function cleanArmy(value: unknown): ArmySlot[] | null {
  if (!Array.isArray(value)) return null;
  const slots = value.filter(
    (slot) => isObject(slot) && isSquare(slot.square) && typeof slot.piece === 'string',
  ) as unknown as ArmySlot[];
  return slots.map(({ square, piece }) => ({ square: { file: square.file, rank: square.rank }, piece }));
}

function cleanPosition(value: unknown): PositionDef | null {
  if (!isObject(value) || !Array.isArray(value.pieces) || typeof value.to_move !== 'string') return null;
  const pieces = value.pieces.filter(
    (placed) =>
      isObject(placed) &&
      isSquare(placed.square) &&
      typeof placed.piece === 'string' &&
      typeof placed.color === 'string',
  ) as unknown as PlacedPiece[];
  const tiles = Array.isArray(value.tiles)
    ? (value.tiles.filter(
        (placed) => isObject(placed) && isSquare(placed.square) && typeof placed.tile === 'string',
      ) as unknown as NonNullable<PositionDef['tiles']>)
    : [];
  return { pieces, to_move: value.to_move as Color, ...(tiles.length > 0 ? { tiles } : {}) };
}

function cleanRecord<T>(value: unknown, clean: (entry: unknown) => T | null): Record<string, T> {
  const result: Record<string, T> = {};
  if (!isObject(value)) return result;
  for (const [key, entry] of Object.entries(value)) {
    const cleaned = clean(entry);
    if (cleaned) result[key] = cleaned;
  }
  return result;
}

/** What was kept in the storage of the window, whatever its state. */
export function readPrepare(raw: string | null): Prepare {
  const start = defaultPrepare();
  if (!raw) return start;
  let saved: unknown;
  try {
    saved = JSON.parse(raw);
  } catch {
    return start;
  }
  if (!isObject(saved)) return start;
  const named = (value: unknown): value is { name: string; mode: string; board: string } =>
    isObject(value) &&
    typeof value.name === 'string' &&
    typeof value.mode === 'string' &&
    typeof value.board === 'string';
  const armies = (Array.isArray(saved.savedArmies) ? saved.savedArmies : []).flatMap((entry: unknown) => {
    const army = isObject(entry) ? cleanArmy(entry.army) : null;
    if (!named(entry) || !army) return [];
    const budget = (entry as unknown as SavedArmy).budget;
    return [
      {
        name: entry.name,
        mode: entry.mode,
        board: entry.board,
        budget: typeof budget === 'number' ? budget : 100,
        army,
      },
    ];
  });
  const positions = (Array.isArray(saved.savedPositions) ? saved.savedPositions : []).flatMap((entry: unknown) => {
    const position = isObject(entry) ? cleanPosition(entry.position) : null;
    return named(entry) && position ? [{ name: entry.name, mode: entry.mode, board: entry.board, position }] : [];
  });
  return {
    kind: saved.kind === 'army' || saved.kind === 'position' ? saved.kind : 'usual',
    budget: (BUDGETS as readonly unknown[]).includes(saved.budget) ? (saved.budget as number) : start.budget,
    others: saved.others === 'random' || saved.others === 'ordinary' ? saved.others : 'same',
    bans: (BAN_COUNTS as readonly unknown[]).includes(saved.bans) ? (saved.bans as number) : 0,
    map: cleanMap(saved.map),
    builds: cleanRecord(saved.builds, cleanArmy),
    positions: cleanRecord(saved.positions, cleanPosition),
    savedArmies: armies.slice(0, MAX_SAVED),
    savedPositions: positions.slice(0, MAX_SAVED),
  };
}

export function loadPrepare(): Prepare {
  try {
    return readPrepare(localStorage.getItem(KEY));
  } catch {
    return defaultPrepare();
  }
}

export function savePrepare(prepare: Prepare): void {
  try {
    localStorage.setItem(KEY, JSON.stringify(prepare));
  } catch {
    // Storage full or disabled: the armies are simply not remembered.
  }
}

/** The army of the `person`-th player at this computer in the games of `mode` on `board`. */
export function buildKey(mode: string, board: string, person = 0): string {
  return `${mode}|${board}${person > 0 ? `|${person}` : ''}`;
}

export function positionKey(mode: string, board: string): string {
  return `${mode}|${board}`;
}

/** Adds `entry` to a list of saved ones, over the one of the same name for the same game. */
export function keepSaved<T extends { name: string; mode: string; board: string }>(list: readonly T[], entry: T): T[] {
  const others = list.filter(
    (other) => !(other.name === entry.name && other.mode === entry.mode && other.board === entry.board),
  );
  return [entry, ...others].slice(0, MAX_SAVED);
}

export function dropSaved<T extends { name: string; mode: string; board: string }>(list: readonly T[], entry: T): T[] {
  return list.filter(
    (other) => !(other.name === entry.name && other.mode === entry.mode && other.board === entry.board),
  );
}

// ---------- armies ----------

export function poolPiece(rules: ArmyRules, id: string): PoolPiece | undefined {
  return rules.pool.find((piece) => piece.id === id);
}

/** What `id` costs, in hundredths of a pawn; the royal piece costs nothing. */
export function costOf(rules: ArmyRules, id: string): number {
  return poolPiece(rules, id)?.cost ?? 0;
}

export function armyCost(rules: ArmyRules, army: readonly ArmySlot[]): number {
  return army.reduce((sum, slot) => sum + costOf(rules, slot.piece), 0);
}

/** Points as they are written: 100 is a pawn. */
export function points(cost: number): string {
  const whole = cost / 100;
  return Number.isInteger(whole) ? String(whole) : whole.toFixed(1);
}

export function slotAt(army: readonly ArmySlot[], square: Square): ArmySlot | undefined {
  return army.find((slot) => sameSquare(slot.square, square));
}

/** A piece of the ordinary army that is not in the pool: the royal one, which every army has. */
export function isRoyal(rules: ArmyRules, id: string): boolean {
  return poolPiece(rules, id) === undefined && rules.home.some((slot) => slot.piece === id);
}

/** Whether `square` is one where strong pieces may not start: the front rank, a pawn's cell on a hexagon. */
export function inFront(rules: ArmyRules, square: Square): boolean {
  return rules.front.some((other) => sameSquare(other, square));
}

/** What keeps a piece off a square, or makes an army one that cannot be played. */
export type ArmyFault =
  | { kind: 'square' }
  | { kind: 'royal' }
  | { kind: 'royal_square' }
  | { kind: 'banned'; pieces: string[] }
  | { kind: 'unknown'; pieces: string[] }
  | { kind: 'front'; most: number }
  | { kind: 'limit'; piece: string; most: number }
  | { kind: 'budget'; over: number }
  | { kind: 'full'; most: number };

/** Why `id` cannot be put on `square` of `army`; null when it can. */
export function placeFault(
  rules: ArmyRules,
  army: readonly ArmySlot[],
  bans: readonly string[],
  square: Square,
  id: string,
): ArmyFault | null {
  if (!rules.squares.some((other) => sameSquare(other, square))) return { kind: 'square' };
  const there = slotAt(army, square);
  // The royal piece is moved, not covered.
  if (there && isRoyal(rules, there.piece)) return { kind: 'royal' };
  const piece = poolPiece(rules, id);
  if (!piece) return { kind: 'unknown', pieces: [id] };
  if (bans.includes(id)) return { kind: 'banned', pieces: [id] };
  const atHome = rules.home.some((slot) => slot.piece === id && sameSquare(slot.square, square));
  if (!atHome && inFront(rules, square) && piece.cost > rules.front_cost)
    return { kind: 'front', most: rules.front_cost };
  const rest = army.filter((slot) => slot !== there);
  if (piece.limit !== undefined && rest.filter((slot) => slot.piece === id).length >= piece.limit) {
    return { kind: 'limit', piece: id, most: piece.limit };
  }
  if (!there && army.length >= rules.max_pieces) return { kind: 'full', most: rules.max_pieces };
  const over = armyCost(rules, rest) + piece.cost - rules.budget;
  return over > 0 ? { kind: 'budget', over } : null;
}

/** What is wrong with the whole army: empty when it may be brought. */
export function armyFaults(rules: ArmyRules, army: readonly ArmySlot[], bans: readonly string[]): ArmyFault[] {
  const faults: ArmyFault[] = [];
  const kinds = [...new Set(army.map((slot) => slot.piece))];
  const banned = kinds.filter((id) => bans.includes(id));
  if (banned.length > 0) faults.push({ kind: 'banned', pieces: banned });
  const unknown = kinds.filter((id) => !poolPiece(rules, id) && !isRoyal(rules, id));
  if (unknown.length > 0) faults.push({ kind: 'unknown', pieces: unknown });
  if (
    army.filter((slot) => isRoyal(rules, slot.piece)).length !==
    rules.home.filter((slot) => isRoyal(rules, slot.piece)).length
  ) {
    faults.push({ kind: 'royal' });
  }
  for (const id of kinds) {
    const limit = poolPiece(rules, id)?.limit;
    if (limit !== undefined && army.filter((slot) => slot.piece === id).length > limit)
      faults.push({ kind: 'limit', piece: id, most: limit });
  }
  if (army.length > rules.max_pieces) faults.push({ kind: 'full', most: rules.max_pieces });
  const over = armyCost(rules, army) - rules.budget;
  if (over > 0) faults.push({ kind: 'budget', over });
  return faults;
}

/** Puts `id` on `square`, in place of what stands there. */
export function placePiece(army: readonly ArmySlot[], square: Square, id: string): ArmySlot[] {
  return [...army.filter((slot) => !sameSquare(slot.square, square)), { square: { ...square }, piece: id }];
}

export function removePiece(army: readonly ArmySlot[], square: Square): ArmySlot[] {
  return army.filter((slot) => !sameSquare(slot.square, square));
}

/** Moves the piece on `from` to `to`, changing places with the piece there. Null when one of them
 * may not stand where it would go. */
export function movePiece(rules: ArmyRules, army: readonly ArmySlot[], from: Square, to: Square): ArmySlot[] | null {
  const moving = slotAt(army, from);
  if (!moving || !rules.squares.some((square) => sameSquare(square, to))) return null;
  const other = slotAt(army, to);
  const fits = (id: string, square: Square): boolean => {
    if (isRoyal(rules, id)) return rules.royal_squares.some((own) => sameSquare(own, square));
    const atHome = rules.home.some((slot) => slot.piece === id && sameSquare(slot.square, square));
    return atHome || !inFront(rules, square) || costOf(rules, id) <= rules.front_cost;
  };
  if (!fits(moving.piece, to) || (other && !fits(other.piece, from))) return null;
  return army.map((slot) =>
    slot === moving
      ? { square: { ...to }, piece: slot.piece }
      : slot === other
        ? { square: { ...from }, piece: slot.piece }
        : slot,
  );
}

/** Swaps every banned piece of `army` for the dearest allowed piece that costs no more. */
export function swapBanned(rules: ArmyRules, army: readonly ArmySlot[], bans: readonly string[]): ArmySlot[] {
  let next = [...army];
  for (const slot of army) {
    if (!bans.includes(slot.piece)) continue;
    const cost = costOf(rules, slot.piece);
    const without = removePiece(next, slot.square);
    const choice = rules.pool
      .filter((piece) => piece.cost <= cost && placeFault(rules, without, bans, slot.square, piece.id) === null)
      .sort((a, b) => b.cost - a.cost || a.id.localeCompare(b.id))[0];
    next = choice ? placePiece(without, slot.square, choice.id) : without;
  }
  return next;
}

/** An army kept from before, as far as it still fits the rules of the game. */
export function usableArmy(rules: ArmyRules, army: readonly ArmySlot[] | undefined): ArmySlot[] {
  if (!army) return rules.home;
  const known = army.every(
    (slot) =>
      (poolPiece(rules, slot.piece) || isRoyal(rules, slot.piece)) &&
      rules.squares.some((square) => sameSquare(square, slot.square)),
  );
  return known && army.some((slot) => isRoyal(rules, slot.piece)) ? [...army] : rules.home;
}

// ---------- positions ----------

export function samePlace(a: PlacedPiece, square: Square): boolean {
  return sameSquare(a.square, square);
}

/** The position with `piece` of `color` on `square`, or with nothing there. */
export function setPlaced(
  position: PositionDef,
  square: Square,
  piece: { color: Color; piece: string } | null,
): PositionDef {
  const pieces = position.pieces.filter((placed) => !samePlace(placed, square));
  return { ...position, pieces: piece ? [...pieces, { square: { ...square }, ...piece }] : pieces };
}

/** The position with the piece of `from` on `to`; what stood there is gone. */
export function movePlaced(position: PositionDef, from: Square, to: Square): PositionDef {
  const moving = position.pieces.find((placed) => samePlace(placed, from));
  if (!moving || sameSquare(from, to)) return position;
  return setPlaced(setPlaced(position, from, null), to, { color: moving.color, piece: moving.piece });
}

/** A board of `width` squares a rank, as the cells of a view or a preview, as a position. */
export function positionOf(cells: readonly ViewCell[], width: number, toMove: Color): PositionDef {
  return {
    pieces: cells.flatMap((cell, index) =>
      cell.type === 'Piece'
        ? [{ square: { file: index % width, rank: Math.floor(index / width) }, color: cell.color, piece: cell.kind }]
        : [],
    ),
    to_move: toMove,
  };
}

/** The view that draws `pieces` on the board of `info`: nothing hidden, nothing to move. */
export function boardView(info: VariantInfo, tiles: readonly number[], pieces: readonly PlacedPiece[]): PlayerView {
  const cells: ViewCell[] = Array.from({ length: info.width * info.height }, () => ({ type: 'Empty' }));
  for (const placed of pieces) {
    const index = placed.square.rank * info.width + placed.square.file;
    if (index >= 0 && index < cells.length)
      cells[index] = { type: 'Piece', color: placed.color, kind: placed.piece, hidden: false };
  }
  return {
    variant: info.id,
    width: info.width,
    height: info.height,
    perspective: 'White',
    to_move: 'White',
    ply: 0,
    cells,
    in_check: false,
    legal_moves: [],
    tiles: [...tiles],
    facing: false,
    unmoved: [],
    lost: [],
    out: [],
    checks: [],
    hand: [],
    promoted: [],
    carried: [],
    points: [],
    arranging: false,
    passed: false,
  };
}

/** The variant with the pieces of the library it lacks, so that any of them can be drawn. */
export function withPieces(info: VariantInfo, library: readonly PieceInfo[], ids: readonly string[]): VariantInfo {
  const known = new Set(info.pieces.map((piece) => piece.id));
  const missing = library.filter((piece) => ids.includes(piece.id) && !known.has(piece.id));
  return missing.length === 0 ? info : { ...info, pieces: [...info.pieces, ...missing] };
}

// ---------- the request ----------

/** What `NewGame` is told: nothing when the game is played with the pieces and the map of its mode. */
export function preparation(
  prepare: Pick<Prepare, 'kind' | 'budget' | 'others'>,
  choice: {
    bans: readonly string[];
    armies: readonly { color: Color; army: ArmySlot[] }[];
    position?: PositionDef;
    map?: MapChoices;
  },
): Preparation | undefined {
  const map = choice.map && !isUsualMap(choice.map) ? { map: choice.map } : {};
  const bans = choice.bans.length > 0 ? { bans: [...choice.bans] } : {};
  const chosen: Preparation =
    prepare.kind === 'position'
      ? { ...(choice.position ? { position: choice.position } : {}), ...map }
      : prepare.kind === 'army'
        ? { ...bans, budget: prepare.budget, armies: [...choice.armies], others: prepare.others, ...map }
        : { ...bans, ...map };
  return Object.keys(chosen).length > 0 ? chosen : undefined;
}

/**
 * The bans of a room's draft (roadmap 31) by player, in the order of `colors`, who ban in that
 * order: for each of their `each` turns the piece banned, null for a turn let go, undefined for one
 * still to come.
 */
export function banSlots(
  bans: readonly (string | null)[],
  colors: readonly Color[],
  each: number,
): (string | null | undefined)[][] {
  return colors.map((_, index) => Array.from({ length: each }, (_, slot) => bans[index + slot * colors.length]));
}

/** Whose ban it is after `done` bans, when the players take turns; -1 when all are made. */
export function banTurn(done: number, each: number, sides: number): number {
  return done >= each * sides ? -1 : done % sides;
}
