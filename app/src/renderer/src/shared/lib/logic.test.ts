import { describe, expect, it } from 'vitest';
import type {
  BoardInfo,
  Color,
  FrameInfo,
  ModeInfo,
  Move,
  MoveRecord,
  Outcome,
  PieceInfo,
  PlayerView,
  RuleInfo,
  SeriesView,
  Square,
  TileInfo,
  VariantInfo,
  VariantSummary,
  ViewCell,
} from '../../../../shared/protocol/index';
import {
  AMBUSH,
  DROP,
  countBadge,
  countsPoints,
  rematchLabel,
  seriesText,
  dropsOf,
  handOf,
  itemMoveText,
  satchelOf,
  usesOf,
  USE,
  promotedFrom,
  LEVEL_COUNT,
  PRESET_MODE,
  STOP,
  UNFAIR_LEVEL,
  isChessForStockfish,
  levelElo,
  modeIsShuffled,
  modeTraits,
  requestedLevel,
  setupVariantId,
  KINGDOMS_MODE,
  analysisBatches,
  boardForPlayers,
  comboBoards,
  comboId,
  comboKnown,
  comboPlayers,
  hidesThings,
  nextPlayer,
  offerState,
  peopleOf,
  seatBots,
  setupPeople,
  sharedOutcomeText,
  toggleArmy,
  togglePerson,
  kingdomGlyph,
  kingdomsComposed,
  kingdomsLayout,
  kingdomsRule,
  looksLikeFen,
  gameNaming,
  moveSound,
  namingOf,
  parseCombo,
  scoreText,
  setNaming,
  sideName,
  setupKind,
  setupPlayers,
  setupRequest,
  fitLevel,
  turnKind,
  verdictMark,
  actionFrom,
  brainSupports,
  cellAt,
  colorIndex,
  checkedSquare,
  figurine,
  formatDateTime,
  directionWords,
  filterPieces,
  guideMaps,
  libraryFamilies,
  moveLines,
  ruleLine,
  shapeWords,
  moveRows,
  promotionPlacement,
  resultScore,
  copyingLines,
  lostLine,
  displayRows,
  driftArrow,
  edgeLabels,
  halfTurn,
  goalAt,
  goalLine,
  groupVariants,
  isOwnPiece,
  moveName,
  movesBetween,
  movesFrom,
  myLastSquares,
  portalUsed,
  outcomeText,
  pieceLabel,
  pieceTraits,
  specialRuleLines,
  pliesToTerrainChange,
  portalExit,
  portalIndexAt,
  portalLandings,
  sameSquare,
  squareName,
  tileAt,
  tileRule,
  upcomingChanges,
  variantTraits,
  zoneEdgeAbove,
  zonesAt,
  boardRows,
  chooseColor,
  colorName,
  hexLayout,
  isHole,
  moveRounds,
  ownCoordinates,
  boardSquare,
  playerColors,
  roomColor,
  checksBadge,
  ruleClash,
  LIFT,
  PASS,
  palaceDiagonals,
  liftsOf,
  passMove,
  portalsNow,
  portalCycleLine,
  ARRANGE,
  arrangements,
  pointsBadge,
  pointsTitle,
  turnsToPoints,
} from './logic';
import { artFor, badgeFor, bodyFor, guessIcon, usesToken } from '../board/art';
import { localName, strings } from '../i18n/strings';

const sq = (name: string): Square => ({ file: name.charCodeAt(0) - 97, rank: Number(name.slice(1)) - 1 });
const mv = (from: string, to: string, promotion?: string): Move =>
  promotion ? { from: sq(from), to: sq(to), promotion } : { from: sq(from), to: sq(to) };

/** A 2x2 view: a1 own rook, b1 empty, a2 enemy pawn, b2 fog. */
function tinyView(): PlayerView {
  const cells: ViewCell[] = [
    { type: 'Piece', color: 'White', kind: 'rook', hidden: false },
    { type: 'Empty' },
    { type: 'Piece', color: 'Black', kind: 'pawn', hidden: false },
    { type: 'Fog' },
  ];
  return {
    variant: 'tiny',
    width: 2,
    height: 2,
    perspective: 'White',
    to_move: 'White',
    ply: 0,
    cells,
    in_check: false,
    facing: false,
    legal_moves: [mv('a1', 'b1'), mv('a1', 'a2')],
    tiles: [0, 0, 0, 0],
    unmoved: [],
    lost: [],
    out: [],
    checks: [],
    points: [],
    hand: [],
    promoted: [],
    carried: [],
    arranging: false,
    passed: false,
  };
}

const PLAIN: TileInfo = {
  id: 'plain',
  name: 'Ô thường',
  name_en: 'Plain',
  symbol: '.',
  enter: 'all',
  enter_tags: [],
  pass: 'all',
  pass_tags: [],
  explodes: 0,
  broken_by: [],
  sight: 0,
  conceals: false,
  sanctuary: false,
  slows: false,
  transforms_to: '',
  switch: false,
  flips_to: '',
  fatal: false,
  trodden_to: '',
  crumbles_to: '',
};
const ROCK: TileInfo = {
  id: 'rock',
  name: 'Đá',
  name_en: 'Rock',
  symbol: '#',
  enter: 'tags',
  enter_tags: ['flying'],
  pass: 'tags',
  pass_tags: ['flying', 'phasing'],
  explodes: 0,
  broken_by: [],
  sight: 0,
  conceals: false,
  sanctuary: false,
  slows: false,
  transforms_to: '',
  switch: false,
  flips_to: '',
  fatal: false,
  trodden_to: '',
  crumbles_to: '',
};

/** A piece kind without abilities, with `changes` on top. */
function piece(id: string, name: string, changes: Partial<PieceInfo> = {}): PieceInfo {
  return {
    id,
    name,
    name_en: '',
    symbol: id.charAt(0).toUpperCase(),
    value: 300,
    royal: false,
    detect: 1,
    glyph: '',
    icon: '',
    moves: [],
    promotes_to: [],
    promotes_in: '',
    castling: false,
    castle_partner: false,
    en_passant: false,
    family: 'chess',
    tags: [],
    becomes: '',
    promotes_on_capture: '',
    only_royal_captures: false,
    infects: false,
    moves_again: false,
    steps: 1,
    sight: 0,
    teleports: false,
    immobile: false,
    spares_royal: false,
    warded: false,
    respawns: false,
    mirrors: false,
    returns: false,
    leaves: '',
    leaves_tile: '',
    kills_captor: false,
    explodes: 0,
    bomb_proof: false,
    grants: '',
    freezes: false,
    shields: 0,
    stealth: false,
    withdraws: false,
    pinches: false,
    paralyzes: false,
    guards: 0,
    converts: false,
    perishes: false,
    approaches: false,
    coordinates: false,
    pushes: false,
    cloaks: false,
    carries: 0,
    carries_tags: [],
    flak: [0, 0],
    airborne: false,
    hero: '',
    ...changes,
  };
}

/** The description of a 4x4 variant with a rock tile, one portal a1 <-> d4 and two zones. */
function tinyInfo(): VariantInfo {
  return {
    id: 'tiny',
    name: 'Tiny',
    name_en: '',
    width: 4,
    height: 4,
    players: 2,
    geometry: 'square',
    frames: [
      {
        m: [
          [1, 0],
          [0, 1],
        ],
        t: [0, 0],
      },
      {
        m: [
          [1, 0],
          [0, -1],
        ],
        t: [0, 3],
      },
    ],
    fog: false,
    win: 'capture_royal',
    max_hidden: 0,
    atomic: 0,
    forced_capture: false,
    chain_captures: false,
    annex: false,
    fischer_castling: false,
    stalemate_loses: false,
    extinction: false,
    moves_per_turn: 1,
    rifle: false,
    andernach: false,
    circe: false,
    moves_by_side: [],
    promotes_on_entry: false,
    pass: false,
    bikjang: false,
    bare_king: false,
    blocked_pair: [],
    facedown: false,
    progressive: 0,
    checks_to_win: 0,
    benedict: false,
    max_capture: false,
    counting: 0,
    repetition: 3,
    lineups: [],
    losses: [],
    pieces: [
      piece('rook', 'Rook', { symbol: 'R', value: 500 }),
      piece('cannon', 'Pháo', { symbol: 'C', value: 450, glyph: '砲', family: 'xiangqi' }),
    ],
    tiles: [PLAIN, ROCK],
    portals: [{ a: sq('a1'), b: sq('d4'), one_way: false }],
    zones: [
      {
        id: 'home_side',
        squares: [
          [sq('a1'), sq('b1'), sq('a2'), sq('b2')],
          [sq('a4'), sq('b4'), sq('a3'), sq('b3')],
        ],
      },
      { id: 'palace', squares: [[sq('c1')], [sq('c4')]] },
    ],
    events: [
      {
        first: 6,
        every: 4,
        set: [
          { square: sq('b2'), tile: 1 },
          { square: sq('c2'), tile: 0 },
        ],
      },
      { first: 8, every: 0, set: [{ square: sq('c3'), tile: 1 }] },
    ],
  };
}

/** A 4x4 view to go with `tinyInfo`: a white rook on b1, everything else empty, a rock on c2. */
function mapView(): PlayerView {
  const cells: ViewCell[] = Array.from({ length: 16 }, (): ViewCell => ({ type: 'Empty' }));
  cells[1] = { type: 'Piece', color: 'White', kind: 'rook', hidden: false };
  const tiles = Array.from({ length: 16 }, () => 0);
  tiles[6] = 1;
  return {
    variant: 'tiny',
    width: 4,
    height: 4,
    perspective: 'White',
    to_move: 'White',
    ply: 3,
    cells,
    in_check: false,
    facing: false,
    legal_moves: [mv('b1', 'a1'), mv('b1', 'b2')],
    tiles,
    next_terrain_change: 6,
    unmoved: [],
    lost: [],
    out: [],
    checks: [],
    points: [],
    hand: [],
    promoted: [],
    carried: [],
    arranging: false,
    passed: false,
  };
}

describe('squareName and moveName', () => {
  it('names squares like the Rust side', () => {
    expect(squareName({ file: 0, rank: 0 })).toBe('a1');
    expect(squareName({ file: 4, rank: 3 })).toBe('e4');
    expect(squareName({ file: 7, rank: 7 })).toBe('h8');
    expect(squareName({ file: 15, rank: 15 })).toBe('p16');
  });

  it('names moves with and without promotion', () => {
    expect(moveName(mv('e2', 'e4'))).toBe('e2e4');
    expect(moveName(mv('a10', 'a12'))).toBe('a10a12');
    expect(moveName(mv('e7', 'e8', 'queen'))).toBe('e7e8=queen');
  });

  it('compares squares by value', () => {
    expect(sameSquare(sq('e4'), { file: 4, rank: 3 })).toBe(true);
    expect(sameSquare(sq('e4'), sq('e5'))).toBe(false);
    expect(sameSquare(sq('e4'), sq('d4'))).toBe(false);
  });
});

describe('displayRows', () => {
  it('puts a8 in the top-left corner for White', () => {
    const rows = displayRows(8, 8, 'White');
    expect(rows).toHaveLength(8);
    expect(rows.every((row) => row.length === 8)).toBe(true);
    expect(squareName(rows[0][0])).toBe('a8');
    expect(squareName(rows[0][7])).toBe('h8');
    expect(squareName(rows[7][0])).toBe('a1');
    expect(squareName(rows[7][7])).toBe('h1');
  });

  it('turns the board around for Black, with h1 in the top-left corner', () => {
    const rows = displayRows(8, 8, 'Black');
    expect(squareName(rows[0][0])).toBe('h1');
    expect(squareName(rows[0][7])).toBe('a1');
    expect(squareName(rows[7][0])).toBe('h8');
    expect(squareName(rows[7][7])).toBe('a8');
  });

  it('handles boards that are not square', () => {
    const rows = displayRows(10, 3, 'White');
    expect(rows).toHaveLength(3);
    expect(rows[0]).toHaveLength(10);
    expect(squareName(rows[0][0])).toBe('a3');
    expect(squareName(rows[2][9])).toBe('j1');
  });

  it('covers every square exactly once', () => {
    for (const perspective of ['White', 'Black'] as const) {
      const names = displayRows(8, 8, perspective).flat().map(squareName);
      expect(new Set(names).size).toBe(64);
    }
  });
});

describe('cells', () => {
  it('reads cells by rank * width + file', () => {
    const view = tinyView();
    expect(cellAt(view, sq('a1'))).toEqual({ type: 'Piece', color: 'White', kind: 'rook', hidden: false });
    expect(cellAt(view, sq('b1'))).toEqual({ type: 'Empty' });
    expect(cellAt(view, sq('a2'))).toEqual({ type: 'Piece', color: 'Black', kind: 'pawn', hidden: false });
    expect(cellAt(view, sq('b2'))).toEqual({ type: 'Fog' });
  });

  it('treats squares outside the board as fog', () => {
    const view = tinyView();
    expect(cellAt(view, sq('c1'))).toEqual({ type: 'Fog' });
    expect(cellAt(view, { file: -1, rank: 0 })).toEqual({ type: 'Fog' });
    expect(cellAt(view, sq('a3'))).toEqual({ type: 'Fog' });
  });

  it('knows which pieces are mine', () => {
    const view = tinyView();
    expect(isOwnPiece(view, sq('a1'))).toBe(true);
    expect(isOwnPiece(view, sq('a2'))).toBe(false);
    expect(isOwnPiece(view, sq('b1'))).toBe(false);
    expect(isOwnPiece(view, sq('b2'))).toBe(false);
    expect(isOwnPiece({ ...view, perspective: 'Black' }, sq('a2'))).toBe(true);
  });
});

describe('move filters', () => {
  const moves: Move[] = [
    mv('e2', 'e3'),
    mv('e2', 'e4'),
    mv('g1', 'f3'),
    mv('a7', 'a8', 'queen'),
    mv('a7', 'a8', 'rook'),
    mv('a7', 'a8', 'bishop'),
    mv('a7', 'a8', 'knight'),
    mv('a7', 'b8', 'queen'),
  ];

  it('lists the moves of one square', () => {
    expect(movesFrom(moves, sq('e2')).map(moveName)).toEqual(['e2e3', 'e2e4']);
    expect(movesFrom(moves, sq('a7'))).toHaveLength(5);
    expect(movesFrom(moves, sq('d2'))).toEqual([]);
  });

  it('returns a single move for an ordinary step', () => {
    expect(movesBetween(moves, sq('e2'), sq('e4')).map(moveName)).toEqual(['e2e4']);
    expect(movesBetween(moves, sq('e2'), sq('e5'))).toEqual([]);
  });

  it('keeps the stop action apart from the moves of the piece that goes on', () => {
    const stop: Move = { from: sq('d5'), to: sq('d5'), action: STOP };
    const moves = [mv('d5', 'd6'), mv('d5', 'e6'), stop];
    expect(moveName(stop)).toBe('d5d5*stop');
    expect(movesFrom(moves, sq('d5'))).toEqual([mv('d5', 'd6'), mv('d5', 'e6')]);
    expect(movesBetween(moves, sq('d5'), sq('d5'))).toEqual([]);
    expect(actionFrom(moves, sq('d5'), STOP)).toEqual(stop);
    expect(actionFrom(moves, sq('d5'), AMBUSH)).toBeUndefined();
  });

  it('keeps actions apart from displacements', () => {
    const hide: Move = { from: sq('g1'), to: sq('g1'), action: AMBUSH };
    const all = [...moves, hide];
    expect(moveName(hide)).toBe('g1g1*ambush');
    expect(movesFrom(all, sq('g1')).map(moveName)).toEqual(['g1f3']);
    // Clicking the selected piece again must not hide it.
    expect(movesBetween(all, sq('g1'), sq('g1'))).toEqual([]);
    expect(actionFrom(all, sq('g1'), AMBUSH)).toEqual(hide);
    expect(actionFrom(all, sq('e2'), AMBUSH)).toBeUndefined();
    expect(actionFrom(moves, sq('g1'), AMBUSH)).toBeUndefined();
  });

  it('returns every promotion choice', () => {
    const choices = movesBetween(moves, sq('a7'), sq('a8'));
    expect(choices.map((move) => move.promotion)).toEqual(['queen', 'rook', 'bishop', 'knight']);
    expect(movesBetween(moves, sq('a7'), sq('b8'))).toHaveLength(1);
  });
});

describe('highlights', () => {
  it('tints both ends of my last move', () => {
    const view = { ...tinyView(), my_last_move: mv('a1', 'b1') };
    expect(myLastSquares(view).map(squareName)).toEqual(['a1', 'b1']);
    expect(myLastSquares(tinyView())).toEqual([]);
  });

  it('shows where a move cut short by a hidden piece really ended', () => {
    const view: PlayerView = {
      ...tinyView(),
      my_last_move: mv('a1', 'a2'),
      collision: { landed: sq('a1'), blocker: sq('a2') },
    };
    expect(myLastSquares(view).map(squareName)).toEqual(['a1']);
  });

  it('shows a move through a portal: start, portal and where the piece came out', () => {
    const view: PlayerView = { ...mapView(), my_last_move: mv('b1', 'a1'), my_last_landing: sq('d4') };
    expect(myLastSquares(view).map(squareName)).toEqual(['b1', 'a1', 'd4']);
    // An ordinary move reports its target as the landing square.
    expect(portalUsed(view, tinyInfo())).toEqual({ portal: sq('a1'), landing: sq('d4') });
    // Castling as in Chess960 names the rook's square, which is no portal.
    expect(portalUsed(view, { ...tinyInfo(), portals: [], fischer_castling: true })).toBeNull();
    const plain: PlayerView = { ...mapView(), my_last_move: mv('b1', 'b2'), my_last_landing: sq('b2') };
    expect(myLastSquares(plain).map(squareName)).toEqual(['b1', 'b2']);
    // A hidden piece on the portal: the piece stopped there, the exit is not tinted.
    const stopped: PlayerView = {
      ...mapView(),
      my_last_move: mv('b1', 'a1'),
      my_last_landing: sq('b1'),
      collision: { landed: sq('b1'), blocker: sq('a1') },
    };
    expect(myLastSquares(stopped).map(squareName)).toEqual(['b1']);
  });

  it('marks one square for an ambush', () => {
    const view: PlayerView = { ...tinyView(), my_last_move: { from: sq('a1'), to: sq('a1'), action: AMBUSH } };
    expect(myLastSquares(view).map(squareName)).toEqual(['a1']);
  });

  it('finds the checked king of the side to move', () => {
    const cells: ViewCell[] = [
      { type: 'Piece', color: 'White', kind: 'king', hidden: false },
      { type: 'Empty' },
      { type: 'Empty' },
      { type: 'Piece', color: 'Black', kind: 'king', hidden: false },
    ];
    const view: PlayerView = { ...tinyView(), cells, to_move: 'Black', in_check: true };
    expect(checkedSquare(view, ['king'])).toEqual(sq('b2'));
    expect(checkedSquare({ ...view, in_check: false }, ['king'])).toBeNull();
    expect(checkedSquare(view, [])).toBeNull();
  });
});

describe('map', () => {
  it('reads the tile under a square', () => {
    const view = mapView();
    expect(tileAt(view, sq('c2'))).toBe(1);
    expect(tileAt(view, sq('c3'))).toBe(0);
    expect(tileAt(view, sq('e1'))).toBe(0);
    expect(tileAt(view, { file: 0, rank: -1 })).toBe(0);
  });

  it('pairs the two ends of a portal', () => {
    const { portals } = tinyInfo();
    expect(portalIndexAt(portals, sq('a1'))).toBe(0);
    expect(portalIndexAt(portals, sq('d4'))).toBe(0);
    expect(portalIndexAt(portals, sq('b2'))).toBe(-1);
    expect(portalExit(portals, sq('a1'))).toEqual(sq('d4'));
    expect(portalExit(portals, sq('d4'))).toEqual(sq('a1'));
    expect(portalExit(portals, sq('b2'))).toBeNull();
    // The far end of a one-way portal is no entrance.
    const oneWay = [{ ...portals[0], one_way: true }];
    expect(portalExit(oneWay, sq('a1'))).toEqual(sq('d4'));
    expect(portalExit(oneWay, sq('d4'))).toBeNull();
  });

  it('shows where a piece sent into a free portal comes out', () => {
    const view = mapView();
    const { portals } = tinyInfo();
    expect(portalLandings(view, portals, view.legal_moves).map(squareName)).toEqual(['d4']);
    expect(portalLandings(view, portals, [mv('b1', 'b2')])).toEqual([]);
    // A piece on the portal plugs it: the move is an ordinary capture there.
    const cells = [...view.cells];
    cells[0] = { type: 'Piece', color: 'Black', kind: 'rook', hidden: false };
    expect(portalLandings({ ...view, cells }, portals, view.legal_moves)).toEqual([]);
  });

  it('counts the plies left before the map changes', () => {
    expect(pliesToTerrainChange(mapView())).toBe(3);
    expect(pliesToTerrainChange({ ...mapView(), ply: 6 })).toBe(0);
    expect(pliesToTerrainChange(tinyView())).toBeNull();
    expect(pliesToTerrainChange({ ...mapView(), outcome: { type: 'Draw', reason: 'move_limit' } })).toBeNull();
  });

  it('lists the squares the next terrain event changes', () => {
    const info = tinyInfo();
    // At ply 6 the first event turns b2 into rock and c2 back into a plain square.
    expect(upcomingChanges(info, mapView()).map(squareName)).toEqual(['b2', 'c2']);
    // A square that already has the tile is not listed.
    const tiles = [...mapView().tiles];
    tiles[5] = 1;
    expect(upcomingChanges(info, { ...mapView(), tiles }).map(squareName)).toEqual(['c2']);
    // The one-off event at ply 8; the repeating one is not due then, but it is at ply 10.
    expect(upcomingChanges(info, { ...mapView(), ply: 7, next_terrain_change: 8 }).map(squareName)).toEqual(['c3']);
    expect(upcomingChanges(info, { ...mapView(), ply: 9, next_terrain_change: 10 }).map(squareName)).toEqual([
      'b2',
      'c2',
    ]);
    expect(upcomingChanges(info, tinyView())).toEqual([]);
  });

  it('knows the zones of a square and where the river runs', () => {
    const info = tinyInfo();
    expect(zonesAt(info, sq('a1'))).toEqual(['home_side']);
    expect(zonesAt(info, sq('a4'))).toEqual(['home_side']);
    expect(zonesAt(info, sq('c4'))).toEqual(['palace']);
    expect(zonesAt(info, sq('d2'))).toEqual([]);
    expect(zoneEdgeAbove(info, 'home_side', sq('a2'))).toBe(true);
    expect(zoneEdgeAbove(info, 'home_side', sq('a1'))).toBe(false);
    expect(zoneEdgeAbove(info, 'home_side', sq('c2'))).toBe(false);
    expect(zoneEdgeAbove(info, 'nowhere', sq('a2'))).toBe(false);
  });

  it('labels a token with the glyph of the piece, else its letter', () => {
    const info = tinyInfo();
    expect(pieceLabel(info, 'cannon')).toBe('砲');
    expect(pieceLabel(info, 'rook')).toBe('R');
    expect(pieceLabel(info, 'unicorn')).toBe('?');
  });

  it('explains a tile in words', () => {
    expect(tileRule(ROCK, tinyInfo())).toBe('chỉ quân bay đứng được; chỉ quân bay, xuyên vật cản đi xuyên qua được.');
    expect(tileRule({ ...ROCK, enter: 'none', pass: 'all' }, tinyInfo())).toBe(
      'không quân nào đứng được; đi xuyên qua được.',
    );
    expect(tileRule({ ...ROCK, enter: 'all', pass: 'none' }, tinyInfo())).toBe(
      'quân nào cũng đứng được; chặn đường mọi quân.',
    );
    expect(tileRule({ ...ROCK, enter_tags: ['burrowing'] }, tinyInfo())).toContain('chỉ quân burrowing đứng được');
    const bomb: TileInfo = { ...PLAIN, id: 'bomb', name: 'Bom', symbol: '*', explodes: 1 };
    expect(tileRule(bomb, tinyInfo())).toBe(`quân nào cũng đứng được; đi xuyên qua được; ${strings.tileExplodes(1)}.`);
    expect(tileRule({ ...ROCK, broken_by: ['breaker'] }, tinyInfo())).toBe(
      'chỉ quân bay đứng được; chỉ quân bay, xuyên vật cản đi xuyên qua được; quân phá đá đứng lên thì làm vỡ nó, thành ô thường.',
    );
  });

  it('explains the effects of the new tiles in words', () => {
    const info = tinyInfo();
    info.pieces.push(piece('dragon', 'Rồng'));
    const plainRule = 'quân nào cũng đứng được; đi xuyên qua được';
    expect(tileRule({ ...PLAIN, id: 'watchtower', sight: 3 }, info)).toBe(`${plainRule}; ${strings.tileSight(3)}.`);
    expect(tileRule({ ...PLAIN, id: 'forest', conceals: true }, info)).toBe(`${plainRule}; ${strings.tileConceals}.`);
    expect(tileRule({ ...PLAIN, id: 'sanctuary', sanctuary: true }, info)).toBe(
      `${plainRule}; ${strings.tileSanctuary}.`,
    );
    expect(tileRule({ ...PLAIN, id: 'mud', slows: true }, info)).toBe(`${plainRule}; ${strings.tileSlows}.`);
    expect(tileRule({ ...PLAIN, id: 'treasure', transforms_to: 'dragon' }, info)).toBe(
      `${plainRule}; ${strings.tileTransforms('Rồng')}.`,
    );
    const current = tileRule({ ...PLAIN, id: 'current', drift: [0, 1] }, info);
    expect(current).toContain(strings.tileDrift(strings.driftDirection(0, 1)));
    expect(strings.driftDirection(1, -1)).toBe('về phía hàng 1 và về phía cột cuối');
    // A lever names the tiles it flips; a gate names what it turns into.
    const gate: TileInfo = { ...ROCK, id: 'gate', name: 'Cổng gỗ', flips_to: 'gate_open' };
    const open: TileInfo = { ...PLAIN, id: 'gate_open', name: 'Cổng mở', flips_to: 'gate' };
    const lever: TileInfo = { ...PLAIN, id: 'lever', name: 'Cần gạt', switch: true };
    const levers = { ...info, tiles: [PLAIN, gate, open, lever] };
    expect(tileRule(lever, levers)).toContain(strings.tileSwitch('Cổng gỗ, Cổng mở'));
    expect(tileRule(gate, levers)).toContain(strings.tileFlips('Cổng mở'));
  });

  it('points the arrow of a current the way it looks on screen', () => {
    expect(driftArrow([0, 1], 'White')).toBe('↑');
    expect(driftArrow([0, 1], 'Black')).toBe('↓');
    expect(driftArrow([1, 0], 'White')).toBe('→');
    expect(driftArrow([1, 0], 'Black')).toBe('←');
    expect(driftArrow([-1, 1], 'White')).toBe('↖');
  });

  it('turns the currents of the three-kingdoms board with its halves', () => {
    const info = { ...tinyInfo(), geometry: 'kingdoms', width: 9, height: 15 } as VariantInfo;
    // The next kingdom sits to the right, a third of a turn against the clock: 240° clockwise.
    expect(['a5', 'a10', 'a15'].map((square) => halfTurn(info, sq(square), 'White'))).toEqual([0, 240, 120]);
    expect(['a5', 'a10', 'a15'].map((square) => halfTurn(info, sq(square), 'Black'))).toEqual([120, 0, 240]);
    expect(halfTurn({ ...info, geometry: 'square' }, sq('a10'), 'Black')).toBe(0);
    // The way the layout goes from one file to the next is the way the arrow points.
    const layout = kingdomsLayout(info, 'Red');
    const spot = (square: string) =>
      layout.cells.find((cell) => sameSquare(cell.square, sq(square))) ?? { left: 0, top: 0 };
    for (const [from, to] of [
      ['a5', 'b5'],
      ['a10', 'b10'],
      ['a15', 'b15'],
    ]) {
      const [a, b] = [spot(from), spot(to)];
      const angle = (Math.atan2((b.top - a.top) / layout.aspect, b.left - a.left) * 180) / Math.PI;
      expect((angle + 360) % 360).toBeCloseTo(halfTurn(info, sq(from), 'Red'), 3);
    }
    // In words the direction is that of the owner of the half.
    const current: TileInfo = { ...PLAIN, id: 'river_east', drift: [1, 0] };
    expect(tileRule(current, info)).toContain('sang phải (theo mắt của nước giữ nửa bàn đó)');
  });

  it('marks the goal of each side', () => {
    const info: VariantInfo = {
      ...tinyInfo(),
      zones: [
        {
          id: 'finish_line',
          squares: [
            [sq('a4'), sq('b4')],
            [sq('a1'), sq('b1')],
          ],
        },
      ],
      goal: { zone: 'finish_line', pieces: ['rook'] },
    };
    expect(goalAt(info, sq('a4'), 'White')).toBe('mine');
    expect(goalAt(info, sq('a1'), 'White')).toBe('theirs');
    expect(goalAt(info, sq('a1'), 'Black')).toBe('mine');
    expect(goalAt(info, sq('c2'), 'White')).toBeNull();
    expect(goalAt(tinyInfo(), sq('a4'), 'White')).toBeNull();
    expect(goalLine(info)).toBe(strings.goalRule('Rook'));
    expect(goalLine(tinyInfo())).toBeNull();
  });
});

describe('variant list', () => {
  const summary = (id: string, width: number, height: number, extra: Partial<VariantSummary> = {}): VariantSummary => ({
    id,
    name: id,
    description: '',
    name_en: '',
    description_en: '',
    fog: true,
    width,
    height,
    players: 2,
    geometry: 'square',
    win: 'capture_royal',
    ambush: false,
    map: false,
    points: false,
    facedown: false,
    ...extra,
  });

  it('groups the variants by board size, smallest first', () => {
    const groups = groupVariants([
      summary('mega', 16, 16),
      summary('fog', 8, 8),
      summary('xiangqi', 9, 10),
      summary('capablanca', 10, 8),
      summary('open', 8, 8),
      summary('shogi', 9, 9),
    ]);
    expect(groups.map((group) => group.size)).toEqual(['8x8', '10x8', '9x9', '9x10', '16x16']);
    expect(groups[0].variants.map((variant) => variant.id)).toEqual(['fog', 'open']);
    expect(groupVariants([])).toEqual([]);
  });

  it('sums a variant up in a few words', () => {
    expect(variantTraits(summary('fog', 8, 8))).toBe(strings.fogOn);
    expect(variantTraits(summary('wild', 12, 12, { ambush: true, map: true }))).toBe(
      `${strings.fogOn}, ${strings.traitAmbush}, ${strings.traitMap}`,
    );
    expect(variantTraits(summary('standard', 8, 8, { fog: false, win: 'checkmate' }))).toBe(
      `${strings.fogOff}, ${strings.traitCheckmate}`,
    );
  });
});

describe('lostLine', () => {
  it('says where my pieces were just taken', () => {
    expect(lostLine(tinyView())).toBeNull();
    expect(lostLine({ ...tinyView(), lost: [sq('a1'), sq('b2')] })).toBe('Quân của bạn vừa bị ăn ở a1, b2.');
  });
});

describe('outcomeText', () => {
  it('reports a capture win or loss from my side', () => {
    const whiteWins = { type: 'Win', winner: 'White', reason: 'royal_captured' } as const;
    expect(outcomeText(whiteWins, 'White')).toBe(strings.winByCapture);
    expect(outcomeText(whiteWins, 'Black')).toBe(strings.lossByCapture);
  });

  it('reports a resignation from my side', () => {
    const blackWins = { type: 'Win', winner: 'Black', reason: 'resignation' } as const;
    expect(outcomeText(blackWins, 'Black')).toBe(strings.winByResignation);
    expect(outcomeText(blackWins, 'White')).toBe(strings.lossByResignation);
  });

  it('reports a checkmate from my side', () => {
    const whiteWins = { type: 'Win', winner: 'White', reason: 'checkmate' } as const;
    expect(outcomeText(whiteWins, 'White')).toBe(strings.winByCheckmate);
    expect(outcomeText(whiteWins, 'Black')).toBe(strings.lossByCheckmate);
  });

  it('reports a goal reached from my side', () => {
    const blackWins = { type: 'Win', winner: 'Black', reason: 'goal' } as const;
    expect(outcomeText(blackWins, 'Black')).toBe(strings.winByGoal);
    expect(outcomeText(blackWins, 'White')).toBe(strings.lossByGoal);
  });

  it('reports no move left and extinction from my side', () => {
    const whiteWins = { type: 'Win', winner: 'White', reason: 'stalemate' } as const;
    expect(outcomeText(whiteWins, 'White')).toBe(strings.winByStalemate);
    expect(outcomeText(whiteWins, 'Black')).toBe(strings.lossByStalemate);
    const blackWins = { type: 'Win', winner: 'Black', reason: 'extinction' } as const;
    expect(outcomeText(blackWins, 'Black')).toBe(strings.winByExtinction);
    expect(outcomeText(blackWins, 'White')).toBe(strings.lossByExtinction);
  });

  it('reports draws the same way for both sides', () => {
    for (const perspective of ['White', 'Black'] as const) {
      expect(outcomeText({ type: 'Draw', reason: 'fifty_moves' }, perspective)).toBe(strings.drawByFiftyMoves);
      expect(outcomeText({ type: 'Draw', reason: 'repetition' }, perspective)).toBe(strings.drawByRepetition);
      expect(outcomeText({ type: 'Draw', reason: 'move_limit' }, perspective)).toBe(strings.drawByMoveLimit);
      expect(outcomeText({ type: 'Draw', reason: 'no_moves' }, perspective)).toBe(strings.drawByNoMoves);
    }
  });

  it('says win and loss in words', () => {
    expect(strings.winByCapture).toContain('thắng');
    expect(strings.lossByCapture).toContain('thua');
    expect(strings.drawByMoveLimit).toContain('Hòa');
  });
});

describe('abilities', () => {
  const info = (): VariantInfo => ({
    ...tinyInfo(),
    pieces: [
      piece('king', 'King', { royal: true }),
      piece('queen', 'Queen'),
      piece('knight', 'Knight'),
      piece('squire_errant', 'Squire Errant', { promotes_on_capture: 'queen' }),
      piece('shifter_rook', 'Shifter (Rook)', { becomes: 'shifter_bishop' }),
      piece('undying', 'Undying', { only_royal_captures: true }),
      piece('plaguebearer', 'Plaguebearer', { infects: true }),
      piece('reaver', 'Reaver', { moves_again: true }),
      piece('marauder', 'Marauder', { steps: 3 }),
      piece('marcher', 'Marcher'),
      piece('egg', 'Egg', { immobile: true }),
      piece('undying_new', 'Undying', { only_royal_captures: true, spares_royal: true }),
      piece('amazon', 'Amazon', { warded: true }),
      piece('ember', 'Ember', { respawns: true }),
      piece('mirage', 'Mirage', { mirrors: true }),
      piece('arquebusier', 'Arquebusier', { returns: true }),
      piece('recruiter', 'Recruiter', { becomes: 'marcher', leaves: 'marcher' }),
      piece('lure', 'Lure', { kills_captor: true }),
      piece('zealot', 'Zealot', { explodes: 1, bomb_proof: true }),
      piece('standard_bearer', 'Standard Bearer', { grants: 'queen' }),
      piece('basilisk', 'Basilisk', { freezes: true }),
      piece('heir', 'Heir', { shields: 3 }),
      piece('mimic', 'Mimic', { copies: 'last_enemy_mover' }),
      piece('doppel', 'Doppel', { copies: 'enemy_kinds' }),
      piece('blinker', 'Blinker', { teleports: true, sight: 1 }),
      piece('mason', 'Mason', { leaves_tile: 'rock' }),
      piece('druid', 'Druid', { leaves_tile: 'forest' }),
      piece('mesmer', 'Mesmer', { stealth: true, paralyzes: true }),
      piece('inquisitor', 'Inquisitor', { withdraws: true, converts: true }),
      piece('jailer', 'Jailer', { pinches: true }),
      piece('aegis', 'Aegis', { guards: 2 }),
      piece('duelist', 'Duelist', { perishes: true }),
    ],
  });

  it('describes what each piece can do', () => {
    const variant = info();
    const traits = (id: string): string[] =>
      pieceTraits(
        variant.pieces.find((entry) => entry.id === id)!,
        variant,
      );
    expect(traits('knight')).toEqual([]);
    expect(traits('squire_errant')).toEqual([strings.traitPromotesOnCapture('Queen')]);
    // A target outside the variant keeps its id.
    expect(traits('shifter_rook')).toEqual([strings.traitBecomes('shifter_bishop')]);
    expect(traits('undying')).toEqual([strings.traitOnlyRoyalCaptures]);
    expect(traits('plaguebearer')).toEqual([strings.traitInfects]);
    expect(traits('reaver')).toEqual([strings.traitMovesAgain]);
    expect(traits('marauder')).toEqual([strings.traitSteps(3)]);
    expect(traits('mimic')).toEqual([strings.traitCopiesLastMover]);
    expect(traits('doppel')).toEqual([strings.traitCopiesEnemyKinds]);
    expect(traits('blinker')).toEqual([strings.traitTeleports, strings.traitSight(1)]);
    expect(traits('egg')).toEqual([strings.traitImmobile]);
    expect(traits('undying_new')).toEqual([strings.traitOnlyRoyalCaptures, strings.traitSparesRoyal]);
    expect(traits('amazon')).toEqual([strings.traitWarded]);
    expect(traits('ember')).toEqual([strings.traitRespawns]);
    expect(traits('mirage')).toEqual([strings.traitMirrors]);
    expect(traits('arquebusier')).toEqual([strings.traitReturns]);
    expect(traits('recruiter')).toEqual([strings.traitBecomes('Marcher'), strings.traitLeaves('Marcher')]);
    expect(traits('lure')).toEqual([strings.traitKillsCaptor]);
    expect(traits('zealot')).toEqual([strings.traitExplodes(1), strings.traitBombProof]);
    expect(traits('standard_bearer')).toEqual([strings.traitGrants('Queen')]);
    expect(traits('basilisk')).toEqual([strings.traitFreezes]);
    expect(traits('heir')).toEqual([strings.traitShields(3)]);
    // A tile outside the variant keeps its id.
    expect(traits('mason')).toEqual([strings.traitLeavesTile('Đá')]);
    expect(traits('druid')).toEqual([strings.traitLeavesTile('forest')]);
    // Roadmap 20.
    expect(traits('mesmer')).toEqual([strings.traitStealth, strings.traitParalyzes]);
    expect(traits('inquisitor')).toEqual([strings.traitWithdraws, strings.traitConverts]);
    expect(traits('jailer')).toEqual([strings.traitPinches]);
    expect(traits('aegis')).toEqual([strings.traitGuards(2)]);
    expect(traits('duelist')).toEqual([strings.traitPerishes]);
  });

  it('says what the copying pieces move like', () => {
    const variant = info();
    expect(copyingLines(undefined, variant)).toEqual([]);
    expect(copyingLines({ enemy_kinds: [] }, variant)).toEqual([strings.copyingLastNone, strings.copyingKindsNone]);
    expect(copyingLines({ last_enemy: 'knight', enemy_kinds: ['king', 'knight'] }, variant)).toEqual([
      strings.copyingLast('Knight'),
      strings.copyingKinds('King, Knight'),
    ]);
    // Copying and teleporting pieces are not copied.
    expect(copyingLines({ last_enemy: 'doppel', enemy_kinds: ['blinker', 'mimic', 'queen'] }, variant)).toEqual([
      strings.copyingLastUncopyable('Doppel'),
      strings.copyingKinds('Queen'),
    ]);
    expect(copyingLines({ enemy_kinds: ['blinker'] }, variant)).toEqual([
      strings.copyingLastNone,
      strings.copyingKindsNone,
    ]);
    // Only the kinds of copying the variant has are mentioned.
    const mimicOnly = { ...variant, pieces: variant.pieces.filter((entry) => entry.id !== 'doppel') };
    expect(copyingLines({ last_enemy: 'queen', enemy_kinds: ['queen'] }, mimicOnly)).toEqual([
      strings.copyingLast('Queen'),
    ]);
  });

  it('knows which bots play a variant', () => {
    const everywhere = { id: 'alphabeta', description: '', description_en: '', levels: true };
    const some = { id: 'fsf', description: '', description_en: '', levels: true, variants: ['standard', 'xiangqi'] };
    expect(brainSupports(everywhere, 'fog')).toBe(true);
    expect(brainSupports(some, 'standard')).toBe(true);
    expect(brainSupports(some, 'fog')).toBe(false);
    expect(brainSupports({ ...some, variants: [] }, 'standard')).toBe(false);
  });
});

describe('game modes and levels', () => {
  const mode = (patch: Partial<ModeInfo>): ModeInfo => ({
    id: 'classic',
    layer: 'army',
    name: 'Cổ điển',
    name_en: 'Classic',
    description: '',
    description_en: '',
    win: 'checkmate',
    fog: false,
    ambush: false,
    custom_pieces: false,
    terrain: false,
    objects: false,
    uneven: false,
    arranges: false,
    front: false,
    ranks: 0,
    tiles: [],
    portals: 0,
    portal_stops: 0,
    portal_every: 0,
    boards: ['classic-8'],
    clashes: [],
    includes: [],
    ...patch,
  });

  it('lists what a mode adds to chess', () => {
    expect(modeTraits(mode({}))).toEqual([strings.modeTraitCheckmate]);
    const chaos = mode({
      win: 'capture_royal',
      fog: true,
      ambush: true,
      custom_pieces: true,
      terrain: true,
      objects: true,
    });
    expect(modeTraits(chaos)).toEqual([
      strings.modeTraitCapture,
      strings.modeTraitFog,
      strings.modeTraitAmbush,
      strings.modeTraitCustom,
      strings.modeTraitTerrain,
      strings.modeTraitObjects,
    ]);
    expect(modeIsShuffled(mode({}))).toBe(false);
    expect(modeIsShuffled(mode({ fog: true, ambush: true }))).toBe(false);
    expect(modeIsShuffled(mode({ terrain: true }))).toBe(true);
    expect(modeIsShuffled(mode({ custom_pieces: true }))).toBe(true);
  });

  it('names the variant the host will start', () => {
    expect(setupVariantId({ mode: 'fog', board: 'square-10', variant: 'xiangqi' })).toBe('fog-square-10');
    expect(setupVariantId({ mode: PRESET_MODE, board: 'square-10', variant: 'xiangqi' })).toBe('xiangqi');
    // Layers (roadmap 18): an army and its rules, joined by "_" in the variant's id.
    expect(setupVariantId({ mode: 'custom+fog+terrain', board: 'square-10', variant: 'x' })).toBe(
      'custom_fog_terrain-square-10',
    );
    expect(setupVariantId({ mode: KINGDOMS_MODE, board: 'square-8', variant: 'x' })).toBe('three-kingdoms');
    expect(setupVariantId({ mode: 'kingdoms+fog', board: 'square-8', variant: 'x' })).toBe('three-kingdoms-fog');
    // Other rules on the board of Cờ Tam Quốc are a game of a mode (roadmap 33).
    expect(setupVariantId({ mode: 'kingdoms+fog+terrain', board: 'square-8', variant: 'x' })).toBe(
      'classic_fog_terrain-kingdoms',
    );
  });

  it('builds the layered choice of the setup', () => {
    const modes = [
      mode({ id: 'classic' }),
      mode({ id: 'custom', custom_pieces: true, boards: ['square-8', 'square-10'] }),
      mode({ id: 'fog', layer: 'rule', fog: true, boards: ['square-8', 'square-10', 'cross-12'] }),
      mode({ id: 'terrain', layer: 'rule', terrain: true, boards: ['square-10'] }),
    ];
    expect(parseCombo('custom+fog', modes)).toEqual({ armies: ['custom'], rules: ['fog'] });
    expect(parseCombo('classic', modes)).toEqual({ armies: ['classic'], rules: [] });
    expect(parseCombo('classic+custom+fog', modes)).toEqual({ armies: ['classic', 'custom'], rules: ['fog'] });
    expect(parseCombo('kingdoms+fog', modes)).toEqual({ armies: [KINGDOMS_MODE], rules: ['fog'] });
    // Rules come in the host's order, whatever order they were ticked in.
    expect(comboId(['custom'], ['terrain', 'fog'], modes)).toBe('custom+fog+terrain');
    expect(comboId(['classic'], [], modes)).toBe('classic');
    // Several armies too (roadmap 24).
    expect(comboId(['custom', 'classic'], ['fog'], modes)).toBe('classic+custom+fog');
    expect(comboId([PRESET_MODE], ['fog'], modes)).toBe(PRESET_MODE);
    // Cờ Tam Quốc takes the fog, and the rules that go on its board (roadmap 33).
    expect(comboId([KINGDOMS_MODE], ['terrain', 'fog'], modes)).toBe('kingdoms+fog');
    const withGates = [
      ...modes,
      mode({ id: 'gates', layer: 'rule', terrain: true, boards: ['square-10', 'kingdoms'] }),
    ];
    expect(comboId([KINGDOMS_MODE], ['gates', 'terrain', 'fog'], withGates)).toBe('kingdoms+fog+gates');
    expect(comboKnown('kingdoms+gates', withGates)).toBe(true);
    expect(kingdomsRule('gates', withGates)).toBe(true);
    expect(kingdomsRule('terrain', withGates)).toBe(false);
    expect(comboKnown('custom+fog', modes)).toBe(true);
    expect(comboKnown('custom+fog+fog', modes)).toBe(false);
    expect(comboKnown('classic+custom+fog', modes)).toBe(true);
    expect(comboKnown('classic+classic', modes)).toBe(false);
    expect(comboKnown('classic+kingdoms', modes)).toBe(false);
    expect(comboKnown('', modes)).toBe(false);
    expect(comboKnown('fog', modes)).toBe(false);
    expect(comboKnown('gone+fog', modes)).toBe(false);
    expect(comboKnown('kingdoms+fog', modes)).toBe(true);
    expect(comboKnown('kingdoms+terrain', modes)).toBe(false);
    expect(comboKnown(PRESET_MODE, modes)).toBe(true);
    const boards: BoardInfo[] = ['square-8', 'square-10', 'cross-12'].map((id) => ({
      id,
      name: id,
      name_en: '',
      width: 8,
      height: 8,
      shape: id.startsWith('cross') ? 'cross' : 'rectangle',
      players: id.startsWith('cross') ? 4 : 2,
    }));
    expect(comboBoards(parseCombo('custom+fog', modes), modes, boards).map((board) => board.id)).toEqual([
      'square-8',
      'square-10',
    ]);
    expect(comboBoards(parseCombo('custom+fog+terrain', modes), modes, boards).map((board) => board.id)).toEqual([
      'square-10',
    ]);
    expect(comboBoards(parseCombo('nothing', modes), modes, boards)).toEqual([]);
    // The numbers of sides follow from the boards, and a number picks a board (roadmap 24).
    const plain = [mode({ id: 'classic', boards: ['square-8', 'square-10', 'cross-12'] })];
    const combo = parseCombo('classic', plain);
    expect(comboPlayers(combo, plain, boards)).toEqual([2, 4]);
    expect(boardForPlayers(combo, 2, 'square-10', plain, boards)).toBe('square-10');
    expect(boardForPlayers(combo, 4, 'square-10', plain, boards)).toBe('cross-12');
    expect(boardForPlayers(combo, 2, 'cross-12', plain, boards)).toBe('square-8');
    expect(boardForPlayers(combo, 6, 'square-8', plain, boards)).toBe('square-8');
    expect(setupKind('custom+fog')).toBe('mode');
    expect(setupKind('kingdoms+fog')).toBe('kingdoms');
    expect(setupKind(PRESET_MODE)).toBe('preset');
    expect(setupRequest({ mode: 'custom+fog', board: 'square-8', variant: 'x' })).toEqual({
      variant: '',
      mode: 'custom+fog',
      board: 'square-8',
    });
    expect(setupRequest({ mode: 'kingdoms', board: 'square-8', variant: 'x' })).toEqual({ variant: 'three-kingdoms' });
    expect(setupRequest({ mode: 'kingdoms+fog+gates', board: 'square-8', variant: 'x' })).toEqual({
      variant: '',
      mode: 'classic+fog+gates',
      board: 'kingdoms',
    });
    // Roadmap 33: only the fog keeps the ready-made variant; another rule is put together by the host.
    expect(
      [KINGDOMS_MODE, 'kingdoms+fog', 'kingdoms+gates', 'kingdoms+fog+gates', 'classic+gates'].map(kingdomsComposed),
    ).toEqual([false, false, true, true, false]);
    expect(setupRequest({ mode: PRESET_MODE, board: 'square-8', variant: 'xiangqi' })).toEqual({ variant: 'xiangqi' });
    const variants = [{ ...guideVariant(), id: 'four', players: 4 }];
    expect(setupPlayers({ mode: 'classic', board: 'cross-12', variant: 'x' }, boards, variants)).toBe(4);
    expect(setupPlayers({ mode: 'classic', board: 'gone', variant: 'x' }, boards, variants)).toBe(2);
    expect(setupPlayers({ mode: KINGDOMS_MODE, board: 'square-8', variant: 'x' }, boards, variants)).toBe(3);
    expect(setupPlayers({ mode: PRESET_MODE, board: 'square-8', variant: 'four' }, boards, variants)).toBe(4);
  });

  it('ticks armies one by one and never leaves none', () => {
    expect(toggleArmy(['classic'], 'custom')).toEqual(['classic', 'custom']);
    expect(toggleArmy(['classic', 'custom'], 'classic')).toEqual(['custom']);
    expect(toggleArmy(['classic'], 'classic')).toEqual(['classic']);
    // A choice that goes alone gives way to the army ticked.
    expect(toggleArmy([KINGDOMS_MODE], 'custom')).toEqual(['custom']);
    expect(toggleArmy([PRESET_MODE], 'custom')).toEqual(['custom']);
  });

  it('seats the people and the bots', () => {
    // One person plays the colour chosen, or one drawn from the number.
    expect(setupPeople('Red', 1, ['Blue'], 4, 0)).toEqual(['Red']);
    expect(setupPeople('Random', 1, [], 4, 7)).toEqual(['Blue']);
    // Several take the seats chosen, then the first ones; those that do not play are left out.
    expect(setupPeople('Red', 2, ['Blue', 'White'], 4, 0)).toEqual(['White', 'Blue']);
    expect(setupPeople('Red', 3, ['Blue'], 4, 0)).toEqual(['White', 'Black', 'Blue']);
    expect(setupPeople('Red', 2, ['Yellow'], 2, 0)).toEqual(['White', 'Black']);
    expect(togglePerson(['White', 'Blue'], 'Red')).toEqual(['White', 'Red', 'Blue']);
    expect(togglePerson(['White', 'Blue'], 'White')).toEqual(['Blue']);
    expect(togglePerson(['Blue'], 'Blue')).toEqual(['Blue']);

    const brains = [
      { id: 'alphabeta', description: '', description_en: '', levels: true },
      { id: 'greedy', description: '', description_en: '', levels: false },
      { id: 'fsf', description: '', description_en: '', levels: true, variants: ['standard'] },
    ];
    const chosen = {
      White: { bot: 'greedy', level: 3 },
      Black: { bot: 'greedy', level: 6 },
      Red: { bot: 'alphabeta', level: 5 },
      Blue: { bot: 'fsf', level: 2 },
      Green: { bot: 'greedy', level: 1 },
    };
    // White is a person, Blue's bot does not play the variant, Green does not play at all.
    expect(seatBots(chosen, ['White'], 4, brains, 'classic-cross-12')).toEqual([
      { color: 'Black', bot: 'greedy', level: LEVEL_COUNT },
      { color: 'Red', bot: 'alphabeta', level: 5 },
    ]);
    expect(seatBots({ Black: { bot: 'gone', level: 1 } }, ['White'], 2, brains, 'x')).toEqual([]);
  });

  it('knows who sits at this computer and who is next', () => {
    const player = (color: Color, bot?: string) => ({
      color,
      name: '',
      you: color === 'White',
      connected: true,
      ...(bot ? { bot } : {}),
    });
    const players = [player('White'), player('Black', 'greedy'), player('Red'), player('Blue', 'greedy')];
    expect(peopleOf(players)).toEqual(['White', 'Red']);
    expect(nextPlayer(players, [], 'White')).toBe('Black');
    expect(nextPlayer(players, ['Black', 'Red'], 'White')).toBe('Blue');
    expect(nextPlayer(players, [], 'Blue')).toBe('White');
    expect(hidesThings({ fog: true, max_hidden: 0 })).toBe(true);
    expect(hidesThings({ fog: false, max_hidden: 2 })).toBe(true);
    expect(hidesThings({ fog: false, max_hidden: 0 })).toBe(false);
  });

  it('tells several people at one computer who won, not "you"', () => {
    expect(sharedOutcomeText({ type: 'Win', winner: 'Black', reason: 'checkmate' })).toBe('Đen thắng: chiếu hết.');
    expect(sharedOutcomeText({ type: 'Draw', reason: 'agreement' })).toBe(strings.drawByAgreement);
  });

  it('sends the top level only to bots with levels', () => {
    const leveled = { id: 'alphabeta', description: '', description_en: '', levels: true };
    const plain = { id: 'random', description: '', description_en: '', levels: false };
    expect(UNFAIR_LEVEL).toBe(LEVEL_COUNT + 1);
    expect(requestedLevel(leveled, UNFAIR_LEVEL)).toBe(UNFAIR_LEVEL);
    expect(requestedLevel(leveled, 2)).toBe(2);
    expect(requestedLevel(plain, UNFAIR_LEVEL)).toBe(LEVEL_COUNT);
    expect(requestedLevel(undefined, 3)).toBe(3);
  });

  it('offers Stockfish for chess, however the game was chosen, and for nothing else', () => {
    for (const id of ['standard', 'classic-square-8', 'classic_shuffle-square-8'])
      expect(isChessForStockfish(id)).toBe(true);
    for (const id of ['fog', 'xiangqi', 'classic-square-10', 'classic_fog-square-8', 'atomic', ''])
      expect(isChessForStockfish(id)).toBe(false);
  });

  it('gives every level an Elo and keeps the top one a mystery', () => {
    const shown = (bot: string) => Array.from({ length: LEVEL_COUNT }, (_, index) => levelElo(bot, index + 1));
    expect(shown('alphabeta')).toEqual(['≈ 800', '≈ 950', '≈ 1600', '≈ 1850', '≈ 1950']);
    // The two top levels of fsf won every game against the strongest opponent there is.
    expect(shown('fsf')).toEqual(['≈ 1200', '≈ 1800', '≈ 2350', '> 2850', '> 2850']);
    // Stockfish holds its lower levels to a rating itself; at full strength nothing here measures it.
    expect(shown('stockfish')).toEqual(['≈ 1500', '≈ 1950', '≈ 2300', '> 2850', '> 2850']);
    // In the fog it plays as alphabeta does, with the engine's word on every guess.
    expect(levelElo('fsf', 5, true)).toBe('≈ 1950');
    expect(levelElo('alphabeta', 5, true)).toBe('≈ 1950');
    expect(levelElo('alphabeta', UNFAIR_LEVEL)).toBe('???');
    expect(levelElo('fsf', UNFAIR_LEVEL)).toBe('???');
    expect(levelElo('nobody', 1)).toBe('???');
    // The level that fits a player is the one measured nearest to their rating.
    expect([700, 900, 1300, 1940, 3000].map((rating) => fitLevel('alphabeta', rating))).toEqual([1, 2, 3, 5, 5]);
    expect(fitLevel('fsf', 2700)).toBe(4);
    expect(fitLevel('nobody', 1200)).toBeNull();
    expect(strings.levelName(UNFAIR_LEVEL)).toContain(UNFAIR_LEVEL.toString());
    // The card of the top level says nothing about what the bot can see.
    for (const text of [strings.levelName(UNFAIR_LEVEL), strings.levelTip(UNFAIR_LEVEL)]) {
      expect(text.toLowerCase()).not.toMatch(/sương|fog|nhìn|see|sight|thấy/);
    }
  });
});

describe('move list', () => {
  const record = (color: 'White' | 'Black', notation?: string, piece?: string): MoveRecord => ({
    color,
    notation,
    piece,
  });

  it('pairs the turns by move number, White on the left', () => {
    const rows = moveRows([record('White', 'e4', 'pawn'), record('Black'), record('White', 'Nf3', 'knight')]);
    expect(rows).toEqual([
      { number: 1, white: record('White', 'e4', 'pawn'), whiteIndex: 0, black: record('Black'), blackIndex: 1 },
      { number: 2, white: record('White', 'Nf3', 'knight'), whiteIndex: 2 },
    ]);
  });

  it('draws a figurine for the standard piece that moved only', () => {
    expect(figurine('Nf3', 'knight')).toEqual({ kind: 'knight', text: 'f3' });
    expect(figurine('Qxf7#', 'queen')).toEqual({ kind: 'queen', text: 'xf7#' });
    expect(figurine('e4', 'pawn')).toEqual({ kind: null, text: 'e4' });
    // A custom piece written with N is not a knight.
    expect(figurine('Nd4', 'nightrider')).toEqual({ kind: null, text: 'Nd4' });
    expect(figurine('(Nb1)', 'knight')).toEqual({ kind: null, text: '(Nb1)' });
  });

  it('writes results like a score sheet', () => {
    expect(resultScore({ type: 'Win', winner: 'White', reason: 'checkmate' })).toBe('1-0');
    expect(resultScore({ type: 'Win', winner: 'Black', reason: 'timeout' })).toBe('0-1');
    expect(resultScore({ type: 'Draw', reason: 'repetition' })).toBe('½-½');
  });

  it('reports a loss on time', () => {
    expect(outcomeText({ type: 'Win', winner: 'White', reason: 'timeout' }, 'White')).toBe(strings.winByTimeout);
    expect(outcomeText({ type: 'Win', winner: 'White', reason: 'timeout' }, 'Black')).toBe(strings.lossByTimeout);
  });

  it('dates saves in local time', () => {
    expect(formatDateTime(new Date(2026, 11, 15, 9, 5))).toBe('2026-12-15 09:05');
  });
});

describe('promotion chooser', () => {
  it('opens over the target column, from the edge the target is near', () => {
    const view = { ...tinyView(), width: 8, height: 8, perspective: 'White' as const };
    expect(promotionPlacement(view, sq('c8'))).toEqual({ column: 2, fromTop: true });
    expect(promotionPlacement(view, sq('c1'))).toEqual({ column: 2, fromTop: false });
    // Black sees the board turned around.
    expect(promotionPlacement({ ...view, perspective: 'Black' }, sq('c1'))).toEqual({ column: 5, fromTop: true });
  });
});

/** A move rule with the defaults of a piece file. */
function rule(kind: RuleInfo['kind'], vectors: [number, number][], changes: Partial<RuleInfo> = {}): RuleInfo {
  return {
    kind,
    vectors,
    mode: 'both',
    max: 0,
    min: 0,
    only_unmoved: false,
    lame: false,
    royal_only: false,
    same_color: false,
    multi: false,
    targets: [],
    blocked_by: [],
    shuns: [],
    from_zone: '',
    to_zone: '',
    ...changes,
  };
}

const ORTHOGONAL: [number, number][] = [
  [0, 1],
  [0, -1],
  [1, 0],
  [-1, 0],
];
const DIAGONAL: [number, number][] = [
  [1, 1],
  [1, -1],
  [-1, 1],
  [-1, -1],
];
const KNIGHT: [number, number][] = [
  [1, 2],
  [2, 1],
  [2, -1],
  [1, -2],
  [-1, -2],
  [-2, -1],
  [-2, 1],
  [-1, 2],
];

describe('piece library: moves in words', () => {
  it('names groups of directions', () => {
    expect(directionWords([...ORTHOGONAL, ...DIAGONAL])).toBe(strings.dirAll);
    expect(directionWords(ORTHOGONAL)).toBe(strings.dirOrthogonal);
    expect(directionWords(DIAGONAL)).toBe(strings.dirDiagonal);
    expect(directionWords([[0, 1]])).toBe(strings.dirForward);
    // A xiangqi soldier across the river: forward and sideways.
    expect(
      directionWords([
        [0, 1],
        [1, 0],
        [-1, 0],
      ]),
    ).toBe(strings.joinList([strings.dirForward, strings.dirSideways]));
    // A shogi silver general: the diagonals and straight forward.
    expect(directionWords([[0, 1], ...DIAGONAL])).toBe(strings.joinList([strings.dirDiagonal, strings.dirForward]));
    expect(
      directionWords([
        [1, 1],
        [-1, 1],
      ]),
    ).toBe(strings.dirDiagForward);
    // Longer vectors count by their direction.
    expect(
      directionWords([
        [0, 3],
        [0, -3],
        [3, 0],
        [-3, 0],
      ]),
    ).toBe(strings.dirOrthogonal);
  });

  it('names leap shapes, with the directions they keep', () => {
    expect(shapeWords(KNIGHT)).toBe(strings.shapeOblique(1, 2));
    expect(
      shapeWords([
        [0, 2],
        [0, -2],
        [2, 0],
        [-2, 0],
      ]),
    ).toBe(strings.shapeStraight(2));
    expect(
      shapeWords([
        [2, 2],
        [-2, 2],
      ]),
    ).toBe(strings.shapeForward(strings.shapeDiagonal(2)));
    expect(
      shapeWords([
        [1, 2],
        [-1, 2],
      ]),
    ).toBe(strings.shapeForward(strings.shapeOblique(1, 2)));
    expect(
      shapeWords([
        [1, 2],
        [-1, -2],
      ]),
    ).toBe(strings.shapeSome(strings.shapeOblique(1, 2)));
    expect(shapeWords([...KNIGHT, [0, 2], [0, -2], [2, 0], [-2, 0]])).toBe(
      strings.joinList([strings.shapeOblique(1, 2), strings.shapeStraight(2)]),
    );
  });

  it('puts every kind of rule into one sentence', () => {
    expect(ruleLine(rule('slide', ORTHOGONAL))).toBe(`${strings.ruleSlide(strings.dirOrthogonal, 0)}.`);
    expect(ruleLine(rule('slide', DIAGONAL, { max: 2 }))).toBe(`${strings.ruleSlide(strings.dirDiagonal, 2)}.`);
    expect(ruleLine(rule('leap', KNIGHT))).toBe(`${strings.ruleLeap(strings.shapeOblique(1, 2))}.`);
    // A king's step and a knight's leap in one rule.
    expect(ruleLine(rule('leap', [...ORTHOGONAL, ...DIAGONAL, ...KNIGHT]))).toBe(
      `${strings.ruleStep(strings.dirAll)}; ${strings.ruleLeap(strings.shapeOblique(1, 2))}.`,
    );
    expect(ruleLine(rule('leap', KNIGHT, { lame: true }))).toBe(`${strings.ruleLeapLame(strings.shapeOblique(1, 2))}.`);
    expect(ruleLine(rule('slide', KNIGHT))).toBe(`${strings.ruleRider(strings.shapeOblique(1, 2), 0)}.`);
    expect(ruleLine(rule('hop', ORTHOGONAL))).toBe(`${strings.ruleHop(strings.dirOrthogonal, 0)}.`);
    expect(ruleLine(rule('teleport', [], { mode: 'capture', same_color: true }))).toBe(
      `${strings.ruleTeleportCapture(true)}.`,
    );
    expect(ruleLine(rule('jump', DIAGONAL, { max: 1 }))).toBe(`${strings.ruleJump(strings.dirDiagonal, 1)}.`);
    expect(ruleLine(rule('bent', DIAGONAL, { turn: 'orthogonal' }))).toBe(
      `${strings.ruleBent(strings.dirDiagonal, strings.turnOrthogonal, 0)}.`,
    );
  });

  it('adds what limits a rule', () => {
    const pawnPush = rule('slide', [[0, 1]], { mode: 'move', max: 2, only_unmoved: true });
    expect(ruleLine(pawnPush)).toBe(
      `${strings.ruleSlide(strings.dirForward, 2)}${strings.modeMoveOnly}${strings.ruleOnlyUnmoved}.`,
    );
    const pawnTake = rule(
      'leap',
      [
        [1, 1],
        [-1, 1],
      ],
      { mode: 'capture' },
    );
    expect(ruleLine(pawnTake)).toBe(`${strings.ruleStep(strings.dirDiagForward)}${strings.modeCaptureOnly}.`);
    const flyingGeneral = rule('slide', [[0, 1]], { mode: 'capture', royal_only: true });
    expect(ruleLine(flyingGeneral)).toContain(strings.ruleRoyalOnly);
    const advisor = rule('leap', DIAGONAL, { to_zone: 'palace' });
    expect(ruleLine(advisor)).toContain(strings.ruleToZone(strings.zoneShort('palace')));
    const soldier = rule(
      'leap',
      [
        [1, 0],
        [-1, 0],
      ],
      { from_zone: 'far_side' },
    );
    expect(ruleLine(soldier)).toContain(strings.ruleFromZone(strings.zoneShort('far_side')));
  });

  it('lists castling, en passant and promotion after the rules', () => {
    const queen = piece('queen', 'Hậu', { name_en: 'Queen' });
    const pawn = piece('pawn', 'Tốt', {
      moves: [rule('slide', [[0, 1]], { mode: 'move', max: 1 })],
      en_passant: true,
      promotes_to: ['queen', 'ghost'],
    });
    const lines = moveLines(pawn, { pieces: [pawn, queen], tiles: [] });
    expect(lines).toHaveLength(3);
    expect(lines[1]).toBe(`${strings.ruleEnPassant}.`);
    // A promotion the lookup does not know keeps its id.
    expect(lines[2]).toBe(`${strings.rulePromotes(strings.joinList(['Hậu', 'ghost']))}.`);
    const shogiPawn = piece('fu', 'Bộ binh', {
      moves: [rule('leap', [[0, 1]])],
      promotes_to: ['tokin'],
      promotes_in: 'promotion_zone',
    });
    expect(moveLines(shogiPawn, { pieces: [], tiles: [] })).toEqual([
      `${strings.ruleStep(strings.dirForward)}.`,
      `${strings.rulePromotesIn('tokin', strings.zoneShort('promotion_zone'))}.`,
    ]);
    const king = piece('king', 'Vua', { castling: true, moves: [rule('leap', [...ORTHOGONAL, ...DIAGONAL])] });
    expect(moveLines(king, { pieces: [], tiles: [] })[1]).toBe(`${strings.ruleCastling}.`);
    expect(moveLines(king, { pieces: [], tiles: [], fischer_castling: true })[1]).toBe(
      `${strings.ruleFischerCastling}.`,
    );
    expect(moveLines(piece('egg', 'Trứng'), { pieces: [], tiles: [] })).toEqual([strings.ruleNone]);
  });
});

describe('piece library: grid and guide', () => {
  const entries = [
    { info: piece('knight', 'Mã', { name_en: 'Knight' }) },
    { info: piece('dragon', 'Rồng', { name_en: 'Dragon', family: 'original' }) },
    { info: piece('chariot', 'Xe', { family: 'xiangqi' }) },
  ];

  it('filters by family and by name, id or English name', () => {
    expect(filterPieces(entries, '', '')).toHaveLength(3);
    expect(filterPieces(entries, 'xiangqi', '').map((entry) => entry.info.id)).toEqual(['chariot']);
    expect(filterPieces(entries, '', 'DRAG').map((entry) => entry.info.id)).toEqual(['dragon']);
    expect(filterPieces(entries, '', ' mã ').map((entry) => entry.info.id)).toEqual(['knight']);
    expect(filterPieces(entries, '', 'chari').map((entry) => entry.info.id)).toEqual(['chariot']);
    expect(filterPieces(entries, 'chess', 'dragon')).toEqual([]);
  });

  it('orders the families, unknown ones last', () => {
    expect(libraryFamilies(['shogi', 'chess', 'zzz', 'rogue', 'chess', '', 'aaa'])).toEqual([
      'chess',
      'rogue',
      'shogi',
      'aaa',
      'zzz',
    ]);
  });

  it('gives the guide a page for each variant with a map', () => {
    const variant = (id: string, map: boolean): VariantSummary => ({
      id,
      name: id,
      name_en: '',
      description: '',
      description_en: '',
      fog: false,
      width: 8,
      height: 8,
      players: 2,
      geometry: 'square',
      win: 'capture_royal',
      ambush: false,
      map,
      points: false,
      facedown: false,
    });
    expect(guideMaps([variant('open', false), variant('rocks-fog', true)]).map((entry) => entry.id)).toEqual([
      'rocks-fog',
    ]);
  });
});

describe('piece art', () => {
  it('draws xiangqi, janggi and shogi pieces as the tokens of their game', () => {
    expect(usesToken('xiangqi')).toBe(true);
    expect(usesToken('shogi')).toBe(true);
    expect(usesToken('rogue')).toBe(false);
  });

  it('guesses a head from how a piece moves when its file names none', () => {
    expect(guessIcon(piece('x', 'X', { royal: true }))).toBe('crown');
    expect(guessIcon(piece('x', 'X', { immobile: true }))).toBe('wall');
    expect(guessIcon(piece('x', 'X', { moves: [rule('jump', DIAGONAL)] }))).toBe('checker');
    expect(guessIcon(piece('x', 'X', { moves: [rule('hop', ORTHOGONAL)] }))).toBe('cannon');
    expect(guessIcon(piece('x', 'X', { moves: [rule('slide', [...ORTHOGONAL, ...DIAGONAL])] }))).toBe('star');
    expect(guessIcon(piece('x', 'X', { moves: [rule('slide', DIAGONAL)] }))).toBe('mitre');
    expect(guessIcon(piece('x', 'X', { moves: [rule('slide', ORTHOGONAL)] }))).toBe('tower');
    // A short slide is not a rook.
    expect(guessIcon(piece('x', 'X', { moves: [rule('slide', ORTHOGONAL, { max: 2 })] }))).toBe('gem');
    expect(guessIcon(piece('x', 'X', { moves: [rule('leap', KNIGHT)] }))).toBe('horse');
    expect(guessIcon(piece('x', 'X', { value: 100 }))).toBe('helmet');
  });

  it('sizes the body by value and keeps the head the file names', () => {
    expect(bodyFor(piece('x', 'X', { royal: true }), 'crown')).toBe('royal');
    expect(bodyFor(piece('x', 'X', { value: 900 }), 'star')).toBe('major');
    expect(bodyFor(piece('x', 'X', { value: 100 }), 'helmet')).toBe('small');
    expect(bodyFor(piece('x', 'X', { value: 300 }), 'gem')).toBe('minor');
    expect(bodyFor(piece('x', 'X'), 'checker')).toBe('none');
    expect(artFor(piece('x', 'X', { icon: 'bat' }), ['bat', 'gem'])).toEqual({
      icon: 'bat',
      body: 'minor',
      badge: 'X',
    });
    // An icon the library does not draw falls back to a guess.
    expect(artFor(piece('x', 'X', { icon: 'unicorn_x' }), ['bat', 'gem']).icon).toBe('gem');
  });

  it('writes the glyph on the stem when it is Latin letters, else the symbol', () => {
    expect(badgeFor(piece('x', 'X', { glyph: 'Ma' }))).toBe('Ma');
    expect(badgeFor(piece('x', 'X', { glyph: '馬' }))).toBe('X');
    expect(badgeFor(piece('x', 'X'))).toBe('X');
  });
});

describe('games of more than two players', () => {
  // Four players around a 14x14 board: White at the bottom, Black on the left, Red on top, Blue
  // on the right, each frame a quarter turn from the one before (as `crates/core/src/players.rs`).
  const FOUR: FrameInfo[] = [
    {
      m: [
        [1, 0],
        [0, 1],
      ],
      t: [0, 0],
    },
    {
      m: [
        [0, 1],
        [-1, 0],
      ],
      t: [0, 13],
    },
    {
      m: [
        [-1, 0],
        [0, -1],
      ],
      t: [13, 13],
    },
    {
      m: [
        [0, -1],
        [1, 0],
      ],
      t: [13, 0],
    },
  ];
  const cross = (): VariantInfo => ({ ...tinyInfo(), width: 14, height: 14, players: 4, frames: FOUR });

  it('names the colours in turn order', () => {
    expect(playerColors(2)).toEqual(['White', 'Black']);
    expect(playerColors(4)).toEqual(['White', 'Black', 'Red', 'Blue']);
    expect(playerColors(6)).toHaveLength(6);
    expect(colorName('Red')).toBe(strings.colorNames[2]);
    expect(colorName('Yellow')).toBe(strings.colorNames[5]);
  });

  it('maps own coordinates to the board and back', () => {
    for (const frame of FOUR) {
      for (const [file, rank] of [
        [0, 0],
        [7, 0],
        [3, 11],
        [13, 13],
      ] as const) {
        const square = boardSquare(frame, file, rank);
        expect(ownCoordinates(frame, square)).toEqual([file, rank]);
      }
    }
    // Black's king, on its own h1, stands on a7 of the board.
    expect(squareName(boardSquare(FOUR[1]!, 7, 0))).toBe('a7');
  });

  it('turns the board so that each player sits at the bottom', () => {
    const white = boardRows(cross(), 'White');
    expect(squareName(white[13]![0]!)).toBe('a1');
    expect(squareName(white[0]![13]!)).toBe('n14');
    const black = boardRows(cross(), 'Black');
    expect(black.map((row) => row.map(squareName)).flat()).toHaveLength(196);
    expect(squareName(black[13]![0]!)).toBe('a14');
    expect(squareName(black[13]![13]!)).toBe('a1');
    expect(squareName(black[0]![0]!)).toBe('n14');
    const red = boardRows(cross(), 'Red');
    expect(squareName(red[13]![0]!)).toBe('n14');
    // Two players keep the usual picture.
    expect(boardRows(tinyInfo(), 'Black')).toEqual(displayRows(4, 4, 'Black'));
  });

  it('names every row and column at the edge of the board', () => {
    const none = () => false;
    const row = (labels: ReturnType<typeof edgeLabels>, name: string) => labels.get(name)?.row;
    const column = (labels: ReturnType<typeof edgeLabels>, name: string) => labels.get(name)?.column;
    // The usual board: ranks down the left side, files along the bottom.
    const white = edgeLabels(boardRows(tinyInfo(), 'White'), none);
    expect(['a1', 'a2', 'a3', 'a4'].map((name) => row(white, name))).toEqual(['1', '2', '3', '4']);
    expect(['a1', 'b1', 'c1', 'd1'].map((name) => column(white, name))).toEqual(['a', 'b', 'c', 'd']);
    expect(white.size).toBe(7);
    const black = edgeLabels(boardRows(tinyInfo(), 'Black'), none);
    expect(row(black, 'd4')).toBe('4');
    expect(column(black, 'd4')).toBe('d');
    // Corners cut (roadmap 40): the label goes to the first square that is there.
    const cut = ['a1', 'a4', 'd1', 'd4'];
    const diamond = edgeLabels(boardRows(tinyInfo(), 'White'), (square) => cut.includes(squareName(square)));
    expect(
      [...diamond.values()]
        .map((label) => label.row)
        .filter(Boolean)
        .sort(),
    ).toEqual(['1', '2', '3', '4']);
    expect(
      [...diamond.values()]
        .map((label) => label.column)
        .filter(Boolean)
        .sort(),
    ).toEqual(['a', 'b', 'c', 'd']);
    expect(row(diamond, 'b1')).toBe('1');
    expect(column(diamond, 'a2')).toBe('a');
    expect(cut.some((name) => diamond.has(name))).toBe(false);
    // A side player of four sees the files as rows and the ranks as columns.
    const side = edgeLabels(boardRows(cross(), 'Black'), none);
    expect(row(side, 'a14')).toBe('a');
    expect(row(side, 'n14')).toBe('n');
    expect(column(side, 'a14')).toBe('14');
    expect(column(side, 'a1')).toBe('1');
    // Every label tells the truth about its square, whoever looks.
    for (const color of ['White', 'Black', 'Red', 'Blue'] as const) {
      const labels = edgeLabels(boardRows(cross(), color), none);
      expect(labels.size).toBe(27);
      for (const [name, label] of labels) {
        for (const text of [label.row, label.column])
          if (text !== undefined) expect([name[0], name.slice(1)]).toContain(text);
      }
    }
  });

  it('counts the files from the right hand of each player, whoever sits at the bottom', () => {
    const xiangqi = { ...tinyInfo(), width: 9, height: 10 };
    const along = (labels: ReturnType<typeof edgeLabels>, rank: string, edge: 'near' | 'far') =>
      [...'abcdefghi'].map((file) => labels.get(`${file}${rank}`)?.[edge]).join('');
    const red = edgeLabels(boardRows(xiangqi, 'White'), () => false, true);
    expect(along(red, '1', 'near')).toBe('987654321');
    expect(along(red, '10', 'far')).toBe('123456789');
    // The board turned: the same numbers on screen, so other ones on each file.
    const black = edgeLabels(boardRows(xiangqi, 'Black'), () => false, true);
    expect(along(black, '10', 'near')).toBe('123456789');
    expect(along(black, '1', 'far')).toBe('987654321');
    // In the mirror a file keeps its number.
    const mirror = edgeLabels(
      boardRows(xiangqi, 'White').map((row) => [...row].reverse()),
      () => false,
      true,
    );
    expect(along(mirror, '1', 'near')).toBe('987654321');
    expect(along(mirror, '10', 'far')).toBe('123456789');
    // The letters stay beside them, and nothing is counted unless asked.
    expect(red.get('a1')).toEqual({ row: '1', column: 'a', near: '9' });
    expect(edgeLabels(boardRows(xiangqi, 'White'), () => false).get('a1')).toEqual({ row: '1', column: 'a' });
  });

  it('lays a hexagon out with each player at the bottom', () => {
    const half: FrameInfo = {
      m: [
        [-1, 0],
        [0, -1],
      ],
      t: [10, 10],
    };
    const hex: VariantInfo = { ...tinyInfo(), width: 11, height: 11, geometry: 'hex', frames: [FOUR[0]!, half] };
    const white = hexLayout(hex, 'White');
    expect(white.cells).toHaveLength(91);
    const at = (layout: ReturnType<typeof hexLayout>, name: string) =>
      layout.cells.find((cell) => squareName(cell.square) === name)!;
    // The centre cell sits in the middle.
    expect(at(white, 'f6').left + white.width / 2).toBeCloseTo(50);
    expect(at(white, 'f6').top + white.height / 2).toBeCloseTo(50);
    // White's king near the bottom; Black sees its own king (e11) in the same place.
    const black = hexLayout(hex, 'Black');
    expect(at(white, 'g1').top).toBeCloseTo((9.5 / 11) * 100);
    expect(at(black, 'e11').top).toBeCloseTo(at(white, 'g1').top);
    expect(at(black, 'e11').left).toBeCloseTo(at(white, 'g1').left);
    // Corners of the 11x11 grid are not cells.
    expect(white.cells.some((cell) => squareName(cell.square) === 'a1')).toBe(false);
    expect(white.cells.some((cell) => squareName(cell.square) === 'k11')).toBe(false);
    expect(white.cells.some((cell) => squareName(cell.square) === 'a11')).toBe(true);
    expect(white.aspect).toBeCloseTo(17 / (Math.sqrt(3) * 11));
  });

  it('knows the holes of a board', () => {
    const info: VariantInfo = { ...tinyInfo(), tiles: [PLAIN, { ...ROCK, id: 'void' }] };
    const view = mapView();
    expect(isHole(info, view, sq('c2'))).toBe(true);
    expect(isHole(info, view, sq('b1'))).toBe(false);
  });

  it('puts the moves of a game of more in rounds', () => {
    const record = (color: Color, notation: string): MoveRecord => ({ color, notation });
    const colors = (rounds: ReturnType<typeof moveRounds>) =>
      rounds.map((round) => round.entries.map((entry) => entry.record.color));
    const game = [
      record('White', 'e4'),
      record('Black', 'b5'),
      record('Red', 'e11'),
      record('Blue', 'm5'),
      record('White', 'd4'),
    ];
    expect(colors(moveRounds(game))).toEqual([['White', 'Black', 'Red', 'Blue'], ['White']]);
    expect(moveRounds(game).map((round) => round.number)).toEqual([1, 2]);
    expect(moveRounds(game)[1]!.entries[0]!.index).toBe(4);
    // Black and Blue are out: White and Red take turns.
    const two = [record('White', 'a'), record('Red', 'b'), record('White', 'c'), record('Red', 'd')];
    expect(colors(moveRounds(two))).toEqual([
      ['White', 'Red'],
      ['White', 'Red'],
    ]);
    // A turn of several moves stays in its round.
    expect(
      colors(moveRounds([record('White', 'a'), record('Black', 'b'), record('Black', 'c'), record('Red', 'd')])),
    ).toEqual([['White', 'Black', 'Black', 'Red']]);
    expect(moveRounds([])).toEqual([]);
  });

  it('says who won', () => {
    const redWins = { type: 'Win', winner: 'Red', reason: 'royal_captured' } as const;
    expect(resultScore(redWins, { players: 4 })).toBe(strings.colorWins(strings.colorNames[2]!));
    expect(resultScore({ type: 'Win', winner: 'White', reason: 'royal_captured' }, { players: 2 })).toBe('1-0');
    const judged = { type: 'Win', winner: 'Blue', reason: 'adjudicated' } as const;
    expect(outcomeText(judged, 'Blue')).toBe(strings.winByAdjudication);
    expect(outcomeText(judged, 'White')).toBe(strings.lossByAdjudication(colorName('Blue')));
  });

  it('picks the colours of the setup', () => {
    expect(chooseColor('Red', 4, 0)).toBe('Red');
    expect(chooseColor('Red', 2, 3)).toBe('Black');
    expect(chooseColor('Random', 6, 7)).toBe('Black');
    expect(chooseColor('White', 6, 7)).toBe('White');
    expect(roomColor('Blue', 4)).toBe('Blue');
    expect(roomColor('Green', 4)).toBeUndefined();
    expect(roomColor('Random', 4)).toBeUndefined();
  });
});

function guideVariant(): VariantSummary {
  return {
    id: 'v',
    name: 'v',
    name_en: '',
    description: '',
    description_en: '',
    fog: false,
    width: 8,
    height: 8,
    players: 2,
    geometry: 'square',
    win: 'capture_royal',
    ambush: false,
    map: false,
    points: false,
    facedown: false,
  };
}

describe('Cờ Tam Quốc (roadmap 19)', () => {
  const kingdoms = (): VariantInfo => ({
    ...tinyInfo(),
    id: 'three-kingdoms',
    width: 9,
    height: 15,
    players: 3,
    geometry: 'kingdoms',
    annex: true,
    tiles: [PLAIN],
    portals: [],
    zones: [],
    events: [],
  });

  it("draws the three halves round the middle, the viewer's at the bottom", () => {
    const layout = kingdomsLayout(kingdoms(), 'White');
    expect(layout.cells).toHaveLength(9 * 15);
    const cell = (file: number, rank: number) =>
      layout.cells.find((entry) => entry.square.file === file && entry.square.rank === rank);
    // White's back rank is the lowest row; its middle point is in the middle.
    const lord = cell(4, 0);
    const bank = cell(4, 4);
    expect(lord && bank && lord.top > bank.top).toBe(true);
    expect(lord && Math.abs(lord.left + layout.width / 2 - 50)).toBeLessThan(0.01);
    // Black's back rank and Red's are higher up, on either side.
    const black = cell(4, 5);
    const red = cell(4, 10);
    expect(black && red && lord && black.top < lord.top && red.top < lord.top).toBe(true);
    // The right neighbour (Black, who moves next) is on the right.
    expect(black && red && black.left > red.left).toBe(true);
    // Seen by Red, Red is at the bottom.
    const fromRed = kingdomsLayout(kingdoms(), 'Red');
    const redLord = fromRed.cells.find((entry) => entry.square.file === 4 && entry.square.rank === 10);
    expect(redLord && Math.max(...fromRed.cells.map((entry) => entry.top)) - redLord.top).toBeLessThan(0.01);
    // The grid of each half, the palace diagonals, the crossings and the middle.
    expect(layout.lines.filter((line) => line.kind === 'palace')).toHaveLength(6);
    expect(layout.lines.filter((line) => line.kind === 'centre')).toHaveLength(3);
    expect(layout.lines.filter((line) => line.kind === 'cross')).toHaveLength(12);
    expect(layout.river.split(' ')).toHaveLength(6);
  });

  it('names the kingdoms, and the Lords and banners carry their characters', () => {
    expect(namingOf(kingdoms())).toBe('kingdoms');
    expect(namingOf(tinyInfo())).toBe('colors');
    setNaming('kingdoms');
    expect(colorName('Red')).toBe(strings.kingdomNames[2]);
    setNaming('colors');
    expect(colorName('Red')).toBe(strings.colorNames[2]);
    // The discs of xiangqi are red and black, but not when other pieces stand among them.
    const disc = (family: string) => ({ ...tinyInfo().pieces[0], family });
    const xiangqi = { ...tinyInfo(), pieces: [disc('xiangqi'), disc('janggi')] };
    expect(namingOf(xiangqi)).toBe('red');
    expect(sideName(xiangqi, 'White')).toBe(strings.colorNames[2]);
    expect(sideName(xiangqi, 'Black')).toBe(strings.colorNames[1]);
    expect(namingOf({ ...xiangqi, pieces: [disc('xiangqi'), disc('chess')] })).toBe('colors');
    expect(namingOf({ ...xiangqi, players: 3 })).toBe('colors');
    expect(specialRuleLines({ ...xiangqi, progressive: 5 })[0]).toContain('Đỏ 1, Đen 2, Đỏ 3');
    // A board being set up names its sides without a game open.
    expect(sideName(kingdoms(), 'Red')).toBe(strings.kingdomNames[2]);
    expect(sideName(tinyInfo(), 'Red')).toBe(strings.colorNames[2]);
    expect(kingdomGlyph('kingdom_general', 'Black')).toBe('魏');
    expect(kingdomGlyph('kingdom_banner', 'Red')).toBe('風');
    expect(kingdomGlyph('horse', 'Red')).toBeUndefined();
    expect(kingdomGlyph('palace_general', 'Black')).toBe('漢');
  });
});

describe('draw offers, analysis and import (roadmap 17)', () => {
  it('tells the player where a draw offer stands', () => {
    expect(offerState(undefined, 'White')).toBeNull();
    expect(offerState({ by: 'White', agreed: [] }, 'White')).toEqual({
      by: 'White',
      mine: true,
      waitingForMe: false,
      agreed: [],
    });
    expect(offerState({ by: 'Black', agreed: [] }, 'White')?.waitingForMe).toBe(true);
    expect(offerState({ by: 'Black', agreed: ['White'] }, 'White')?.waitingForMe).toBe(false);
  });

  it('marks the verdicts', () => {
    expect(verdictMark('best')).toBe('★');
    expect([verdictMark('brilliant'), verdictMark('great'), verdictMark('miss')]).toEqual(['!!', '!', '×']);
    const judged = { turn: 1, color: 'White', before: 0, after: 0, verdict: 'best', phase: 'opening' } as const;
    expect([turnKind(judged), turnKind({ ...judged, mark: 'great' })]).toEqual(['best', 'great']);
    expect(verdictMark('good')).toBe('');
    expect(verdictMark('inaccuracy')).toBe('?!');
    expect(verdictMark('mistake')).toBe('?');
    expect(verdictMark('blunder')).toBe('??');
  });

  it('writes scores in pawns', () => {
    expect(scoreText(130)).toBe('+1.3');
    expect(scoreText(-50)).toBe('-0.5');
    expect(scoreText(0)).toBe('0.0');
    expect(scoreText(-4)).toBe('0.0');
    expect(scoreText(-24)).toBe('-0.2');
    expect(scoreText(10_000)).toBe('+#');
    expect(scoreText(-10_200)).toBe('-#');
  });

  it('splits the analysis in batches', () => {
    expect(analysisBatches(10, 4, 4)).toEqual([
      [5, 4],
      [9, 2],
    ]);
    expect(analysisBatches(3, 3, 4)).toEqual([]);
    expect(analysisBatches(0, 0, 4)).toEqual([]);
  });

  it('tells a FEN from a PGN', () => {
    expect(looksLikeFen('rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1')).toBe(true);
    expect(looksLikeFen('  4k3/8/8/8/8/8/8/4K3 b - - 0 1  ')).toBe(true);
    expect(looksLikeFen('[Event "x"]\n1. e4 e5')).toBe(false);
    expect(looksLikeFen('1. e4 e5 2. Nf3')).toBe(false);
  });
});

describe('moveSound', () => {
  it('is told by how the move is written', () => {
    const heard = ['Nf3', 'Nxe5', 'O-O', 'Bb5+', 'Qxf7#', 'P2-5'].map((notation) => moveSound(notation, false));
    expect(heard).toEqual(['move', 'capture', 'castle', 'check', 'end', 'move']);
    expect(moveSound('Nf3', true)).toBe('end');
  });
});

describe('gameNaming', () => {
  const texts = import.meta.glob('../../../../../../data/variants/*.toml', {
    query: '?raw',
    import: 'default',
    eager: true,
  }) as Record<string, string>;
  const pieces = Object.values(
    import.meta.glob('../../../../../../data/pieces/**/*.toml', { query: '?raw', import: 'default', eager: true }),
  ) as string[];
  const familyOf = new Map(
    pieces.map((text) => [/^id = "(.+)"/m.exec(text)?.[1], /^family = "(.+)"/m.exec(text)?.[1] ?? '']),
  );

  it('names the sides of every variant as its board does', () => {
    expect(Object.keys(texts).length).toBeGreaterThan(80);
    for (const text of Object.values(texts)) {
      const field = (name: string): string | undefined => new RegExp(`^${name} = "?([^"\\n]+)"?`, 'm').exec(text)?.[1];
      const kinds = [...(/^pieces = \[([^\]]*)\]/m.exec(text)?.[1] ?? '').matchAll(/"([^"]+)"/g)].map(
        (match) => match[1],
      );
      const info = {
        geometry: field('geometry') ?? 'square',
        players: Number(field('players') ?? 2),
        pieces: kinds.map((id) => ({ id, family: familyOf.get(id) })),
      } as unknown as VariantInfo;
      expect(gameNaming(field('id') ?? ''), field('id')).toBe(namingOf(info));
    }
  });

  it('knows the games put together in the menu', () => {
    expect(['classic-xiangqi', 'classic_fog-xiangqi', 'classic-janggi'].map(gameNaming)).toEqual(['red', 'red', 'red']);
    expect(['classic-square-8', 'custom-xiangqi', 'classic_drops-shogi'].map(gameNaming)).toEqual([
      'colors',
      'colors',
      'colors',
    ]);
    expect(gameNaming('classic_atomic-kingdoms')).toBe('kingdoms');
  });
});

describe('specialRuleLines', () => {
  it('lists the turn and win rules a variant turns on', () => {
    expect(specialRuleLines(tinyInfo())).toEqual([]);
    const info = { ...tinyInfo(), moves_per_turn: 2, rifle: true, extinction: true, stalemate_loses: true };
    expect(specialRuleLines(info)).toEqual([
      strings.movesPerTurnRule(2, 'Trắng'),
      strings.rifleRule,
      strings.extinctionRule,
      strings.stalemateLosesRule,
    ]);
    // Roadmap 21.
    const more = { ...tinyInfo(), moves_by_side: [2, 1], andernach: true, circe: true, checks_to_win: 3 };
    expect(specialRuleLines(more)).toEqual([
      strings.movesBySideRule(2, 1, 'Trắng', 'Đen'),
      strings.andernachRule,
      strings.circeRule,
      strings.checksRule(3),
    ]);
    expect(specialRuleLines({ ...tinyInfo(), fischer_castling: true })).toEqual([strings.fischerCastlingRule]);
    expect(specialRuleLines({ ...tinyInfo(), progressive: 5 })).toEqual([strings.progressiveRule(5, 'Trắng', 'Đen')]);
  });
});

describe('roadmap 21', () => {
  it('shows the checks given only where they are counted', () => {
    const info = { ...tinyInfo(), checks_to_win: 3 };
    const counted = { ...tinyView(), checks: [2, 0] };
    expect(checksBadge(info, counted, 'White')).toBe(strings.checksGiven(2, 3));
    expect(checksBadge(info, counted, 'Black')).toBe(strings.checksGiven(0, 3));
    expect(checksBadge(tinyInfo(), tinyView(), 'White')).toBeNull();
  });

  it('names the rule a mode cannot be played with', () => {
    const mode = (id: string, clashes: string[]): ModeInfo => ({
      id,
      layer: 'rule',
      name: id,
      name_en: id,
      description: '',
      description_en: '',
      win: 'capture_royal',
      fog: false,
      ambush: false,
      custom_pieces: false,
      terrain: false,
      objects: false,
      uneven: false,
      arranges: false,
      front: false,
      ranks: 0,
      tiles: [],
      portals: 0,
      portal_stops: 0,
      portal_every: 0,
      boards: [],
      clashes: clashes.map((other) => ({ id: other, reason: `vì ${other}`, reason_en: `because of ${other}` })),
      includes: [],
    });
    const fog = mode('fog', ['checks']);
    const checks = mode('checks', ['fog', 'ambush']);
    const circe = mode('circe', []);
    expect(ruleClash(checks, [fog, circe])).toEqual({ other: fog, reason: 'vì fog' });
    expect(ruleClash(fog, [checks])?.other.id).toBe('checks');
    expect(ruleClash(circe, [fog, checks])).toBeUndefined();
    expect(ruleClash(checks, [checks])).toBeUndefined();
  });

  it('describes the new skills, the chameleon and the long leap', () => {
    const info = tinyInfo();
    const base = info.pieces[0];
    if (!base) throw new Error('no piece');
    const skilled = {
      ...base,
      approaches: true,
      coordinates: true,
      pushes: true,
      cloaks: true,
      copies: 'victims' as const,
    };
    expect(pieceTraits(skilled, info)).toEqual([
      strings.traitCopiesVictims,
      strings.traitApproaches,
      strings.traitCoordinates,
      strings.traitPushes,
      strings.traitCloaks,
    ]);
    const chameleonInfo = {
      ...info,
      pieces: [...info.pieces, { ...base, id: 'chameleon', copies: 'victims' as const }],
    };
    expect(copyingLines({ enemy_kinds: [] }, chameleonInfo)).toEqual([strings.copyingVictimsNone]);
    expect(copyingLines({ enemy_kinds: [base.id] }, chameleonInfo)).toEqual([strings.copyingVictims(localName(base))]);
    const leap = rule('jump', [[0, 1]], { mode: 'capture', multi: true });
    expect(ruleLine(leap)).toBe(`${strings.ruleLongLeap(directionWords([[0, 1]]))}.`);
    expect(outcomeText({ type: 'Win', winner: 'White', reason: 'checks' }, 'White')).toBe(strings.winByChecks);
    expect(outcomeText({ type: 'Win', winner: 'White', reason: 'checks' }, 'Black')).toBe(strings.lossByChecks);
    expect(libraryFamilies(['legion', 'chess', 'arcane'])).toEqual(['chess', 'arcane', 'legion']);
  });
});

describe('roadmap 22', () => {
  const drops = { one_per_file: [], no_mate: [], not_first_rank: [] };
  const drop = (square: string, kind: string): Move => ({
    from: sq(square),
    to: sq(square),
    promotion: kind,
    action: DROP,
  });

  it('keeps drops apart from the moves and actions of the pieces on the board', () => {
    const moves = [mv('a1', 'b1'), drop('b1', 'rook'), drop('b2', 'rook'), drop('b1', 'cannon')];
    expect(dropsOf(moves, 'rook')).toEqual([drop('b1', 'rook'), drop('b2', 'rook')]);
    expect(dropsOf(moves, 'pawn')).toEqual([]);
    expect(movesFrom(moves, sq('b1'))).toEqual([]);
    expect(movesBetween(moves, sq('b1'), sq('b1'))).toEqual([]);
  });

  it('keeps the uses of an item apart from moves and drops, each item with its own squares', () => {
    const use = (square: string, item: string): Move => ({
      from: sq(square),
      to: sq(square),
      promotion: item,
      action: USE,
    });
    const moves = [
      mv('a1', 'b1'),
      drop('b1', 'rook'),
      use('b1', 'rock_wall'),
      use('c3', 'rock_wall'),
      use('d4', 'lightning'),
    ];
    expect(usesOf(moves, 'rock_wall')).toEqual([use('b1', 'rock_wall'), use('c3', 'rock_wall')]);
    expect(usesOf(moves, 'lightning')).toEqual([use('d4', 'lightning')]);
    expect(usesOf(moves, 'rook')).toEqual([]);
    expect(dropsOf(moves, 'rock_wall')).toEqual([]);
    expect(movesFrom(moves, sq('b1'))).toEqual([]);
    expect(movesBetween(moves, sq('c3'), sq('c3'))).toEqual([]);
  });

  it('shows the satchel as the view has it: each kind of item once, with how many', () => {
    const item = (id: string) => ({
      id,
      name: id,
      name_en: '',
      description: '',
      description_en: '',
      icon: 'flask',
      effect: { kind: 'strike' as const, max_value: 500 },
    });
    const info = { items: [item('lightning'), item('rock_wall')] };
    expect(satchelOf(info, { items: ['rock_wall', 'lightning', 'rock_wall'] })).toEqual([
      { item: item('rock_wall'), count: 2 },
      { item: item('lightning'), count: 1 },
    ]);
    // No satchel in the view, or an item the game does not know: nothing is shown for it.
    expect(satchelOf(info, {})).toEqual([]);
    expect(satchelOf({}, { items: ['lightning'] })).toEqual([]);
    expect(satchelOf(info, { items: ['unknown', 'lightning'] })).toEqual([{ item: item('lightning'), count: 1 }]);
    // In the list of moves an item goes by its name; a drop ("N@e4") and a move stay as they are.
    const named = { items: [{ ...item('rock_wall'), name: 'Tường đá' }] };
    expect(itemMoveText(named, 'rock_wall@e4')).toBe('Tường đá @e4');
    expect(itemMoveText(named, 'N@e4')).toBe('N@e4');
    expect(itemMoveText({}, 'rock_wall@e4')).toBe('rock_wall@e4');
    expect(itemMoveText(named, 'Nf3')).toBe('Nf3');
  });

  it('shows a hand only where there are drops, and hides the enemy hand when the host does', () => {
    const info = { ...tinyInfo(), drops };
    const view: PlayerView = { ...tinyView(), hand: [{ kind: 'rook', count: 2 }] };
    expect(handOf(tinyInfo(), view, 'White')).toBeUndefined();
    expect(handOf(info, view, 'White')).toEqual([{ kind: 'rook', count: 2 }]);
    expect(handOf(info, view, 'Black')).toBeNull();
    expect(handOf(info, { ...view, opponent_hand: [] }, 'Black')).toEqual([]);
  });

  it('knows what a promoted piece goes back to', () => {
    const view: PlayerView = { ...tinyView(), promoted: [{ square: sq('a1'), from: 'pawn' }] };
    expect(promotedFrom(view, sq('a1'))).toBe('pawn');
    expect(promotedFrom(view, sq('b1'))).toBeUndefined();
  });

  it('shows the count on the bar of the side that counts', () => {
    const view: PlayerView = { ...tinyView(), count: { color: 'Black', count: 12, limit: 64, bare: false } };
    expect(countBadge(view, 'Black')).toBe(strings.countShown(12, 64));
    expect(countBadge(view, 'White')).toBeNull();
    expect(countBadge(tinyView(), 'Black')).toBeNull();
  });

  it('puts the rules of drops, draughts, Benedict and counting into words', () => {
    const rook = localName(tinyInfo().pieces[0]!);
    const strict = {
      ...tinyInfo(),
      drops: { one_per_file: ['rook'], no_mate: ['rook'], not_first_rank: ['rook', 'cannon'] },
    };
    expect(specialRuleLines(strict)).toEqual([
      strings.dropsRule,
      strings.dropsNotFirstRank(`${rook}, Pháo`),
      strings.dropsOnePerFile(rook),
      strings.dropsNoMate(rook),
    ]);
    expect(specialRuleLines({ ...tinyInfo(), fog: true, drops })).toEqual([strings.dropsRuleFog]);
    expect(
      specialRuleLines({ ...tinyInfo(), win: 'capture_all', max_capture: true, benedict: true, counting: 64 }),
    ).toEqual([strings.captureAllRule, strings.maxCaptureRule, strings.benedictRule, strings.countingRule(64)]);
  });

  it('says how those games end, and that pieces turn under Benedict', () => {
    expect(outcomeText({ type: 'Win', winner: 'White', reason: 'all_captured' }, 'White')).toBe(
      strings.winByCaptureAll,
    );
    expect(outcomeText({ type: 'Win', winner: 'White', reason: 'all_captured' }, 'Black')).toBe(
      strings.lossByCaptureAll,
    );
    // Losing chess (roadmap 29): the winner is the side that gave everything away.
    expect(outcomeText({ type: 'Win', winner: 'White', reason: 'gave_away' }, 'White')).toBe(strings.winByGiveaway);
    expect(outcomeText({ type: 'Win', winner: 'White', reason: 'gave_away' }, 'Black')).toBe(strings.lossByGiveaway);
    expect(specialRuleLines({ ...tinyInfo(), win: 'lose_all' })).toEqual([strings.giveawayRule]);
    expect(outcomeText({ type: 'Draw', reason: 'counting' }, 'White')).toBe(strings.drawByCounting);
    const turned = { type: 'Win', winner: 'White', reason: 'royal_captured' } as const;
    expect(outcomeText(turned, 'White', { benedict: true })).toBe(strings.winByTurning);
    expect(outcomeText(turned, 'Black', { benedict: true })).toBe(strings.lossByTurning);
    expect(outcomeText(turned, 'White', { benedict: false })).toBe(strings.winByCapture);
    const view: PlayerView = { ...tinyView(), lost: [sq('a2')] };
    expect(lostLine(view)).toBe(strings.lostPieces('a2'));
    expect(lostLine(view, { benedict: true })).toBe(strings.turnedPieces('a2'));
  });
});

describe('a match of two games (roadmap 27)', () => {
  const view = (points: number[]): PlayerView => ({ ...tinyView(), points });
  const total: Pick<VariantInfo, 'points'> = {
    points: { values: [], bonus: 100, at_ply: 180, counts: 'taken', second_tenths: 0 },
  };
  const name = (color: Color): string => strings.colorNames[colorIndex(color)] ?? '';
  /** The first game over with 30 : 20, colours swapped, and `now` scored in the second. */
  const second = (now: [number, number], over: boolean): SeriesView => {
    const total: [number, number] = [20 + now[0], 30 + now[1]];
    const winner: Color | undefined = total[0] === total[1] ? undefined : total[0] > total[1] ? 'White' : 'Black';
    return { game: 2, games: 2, earlier: [20, 30], total, decided: over, ...(over && winner ? { winner } : {}) };
  };

  it('is offered for the variants that count points only', () => {
    const summary = (id: string, points: boolean): VariantSummary => ({ ...guideVariant(), id, points });
    const variants = [summary('open', false), summary('commander-total', true)];
    expect(countsPoints({ mode: PRESET_MODE, variant: 'commander-total' }, variants)).toBe(true);
    expect(countsPoints({ mode: PRESET_MODE, variant: 'open' }, variants)).toBe(false);
    expect(countsPoints({ mode: PRESET_MODE, variant: 'gone' }, variants)).toBe(false);
    expect(countsPoints({ mode: 'classic', variant: 'commander-total' }, variants)).toBe(false);
  });

  it('shows the points of this game, and of the match from the second game on', () => {
    expect(pointsBadge(total, view([]), 'White')).toBeNull();
    expect(pointsBadge(total, view([10, 0]), 'White')).toBe(strings.pointsShown(10));
    const opening: SeriesView = { game: 1, games: 2, earlier: [0, 0], total: [10, 0], decided: false };
    expect(pointsBadge(total, view([10, 0]), 'White', opening)).toBe(strings.pointsShown(10));
    expect(pointsBadge(total, view([10, 0]), 'White', second([10, 0], false))).toBe(
      strings.pointsShown(10) + strings.seriesTotal(30),
    );
    expect(pointsBadge(total, view([10, 0]), 'Black', second([10, 0], false))).toBe(
      strings.pointsShown(0) + strings.seriesTotal(30),
    );
  });

  it('says where the match stands, your side first', () => {
    const sides = (a: Color, x: number, b: Color, y: number): string =>
      `${strings.seriesSide(name(a), x)}, ${strings.seriesSide(name(b), y)}`;
    const both: Color[] = ['White', 'Black'];
    expect(seriesText(second([5, 0], false), both, false, name, 'Black')).toBe(
      strings.seriesStanding(2, sides('Black', 30, 'White', 25)),
    );
    const half: SeriesView = { game: 1, games: 2, earlier: [0, 0], total: [30, 20], decided: false };
    expect(seriesText(half, both, true, name, 'White')).toBe(strings.seriesHalf(sides('White', 30, 'Black', 20)));
    expect(seriesText(second([200, 0], true), both, true, name, 'White')).toBe(
      strings.seriesWon(sides('White', 220, 'Black', 30)),
    );
    expect(seriesText(second([200, 0], true), both, true, name, 'Black')).toBe(
      strings.seriesLost(sides('Black', 30, 'White', 220)),
    );
    expect(seriesText(second([10, 0], true), both, true, name, 'White')).toBe(
      strings.seriesDrawn(sides('White', 30, 'Black', 30)),
    );
    // Two people at one screen: nobody is "you".
    expect(seriesText(second([0, 40], true), both, true, name, null)).toBe(
      strings.seriesWinner(name('Black'), sides('White', 20, 'Black', 70)),
    );
  });

  it('names what comes next', () => {
    expect(rematchLabel(undefined)).toBe(strings.rematch);
    expect(rematchLabel({ game: 1, games: 2, earlier: [0, 0], total: [30, 20], decided: false })).toBe(
      strings.seriesNext,
    );
    expect(rematchLabel(second([0, 0], true))).toBe(strings.seriesNew);
  });
});

describe('roadmap 24', () => {
  const first = [{ a: sq('a1'), b: sq('d4'), one_way: false }];
  const second = [{ a: sq('b1'), b: sq('d4'), one_way: true }];
  const wandering = (): VariantInfo => ({
    ...tinyInfo(),
    events: [],
    portals: first,
    portal_cycle: { every: 10, stops: [first, second, []] },
  });

  it('finds the pass among the moves, apart from the moves of the piece it is written with', () => {
    const pass: Move = { from: sq('a1'), to: sq('a1'), action: PASS };
    expect(passMove([mv('a1', 'b1'), pass])).toEqual(pass);
    expect(passMove([mv('a1', 'b1')])).toBeUndefined();
    expect(movesFrom([pass], sq('a1'))).toEqual([]);
  });

  it('reads the portals of the view when they move', () => {
    const info = wandering();
    expect(portalsNow(info, tinyView())).toEqual(first);
    expect(portalsNow(info, { portals: second })).toEqual(second);
    expect(portalsNow(info, { portals: [] })).toEqual([]);
  });

  it('marks the ends of portals about to open or close', () => {
    const info = wandering();
    const at = (ply: number, portals: typeof first): PlayerView => ({
      ...mapView(),
      ply,
      portals,
      next_terrain_change: (Math.floor(ply / 10) + 1) * 10,
    });
    expect(upcomingChanges(info, at(9, first)).map(squareName)).toEqual(['b1', 'a1']);
    expect(upcomingChanges(info, at(19, second)).map(squareName)).toEqual(['b1', 'd4']);
    expect(upcomingChanges(info, at(29, [])).map(squareName)).toEqual(['a1', 'd4']);
  });

  it('puts the schedule of the portals into words', () => {
    expect(portalCycleLine(tinyInfo())).toBeNull();
    const line = strings.portalCycle(10, `a1 ↔ d4; b1 → d4; ${strings.portalsClosed}`);
    expect(portalCycleLine(wandering())).toBe(line);
    expect(specialRuleLines(wandering())).toContain(line);
  });

  it('says what a tile does to the piece that steps on it or leaves it', () => {
    const info = tinyInfo();
    expect(tileRule({ ...PLAIN, id: 'trap', fatal: true }, info)).toContain(strings.tileFatal);
    expect(tileRule({ ...PLAIN, id: 'soft', trodden_to: 'rock' }, info)).toContain(
      strings.tileTrodden(localName(ROCK)),
    );
    expect(tileRule({ ...PLAIN, id: 'ice', crumbles_to: 'plain' }, info)).toContain(
      strings.tileCrumbles(strings.plainTile),
    );
  });

  it('puts the rules of the old games into words', () => {
    const rook = localName(tinyInfo().pieces[0]!);
    const old = {
      ...tinyInfo(),
      trade: { piece: 'rook', small: ['cannon'] },
      promotes_on_entry: true,
      pass: true,
      bikjang: true,
    };
    expect(specialRuleLines(old)).toEqual([
      strings.tradeRule(rook, 'Pháo'),
      strings.promotesOnEntryRule,
      strings.passRule(false),
      strings.bikjangRule(false),
    ]);
    // In the fog the same rules go by what the player sees.
    const hidden = specialRuleLines({ ...old, fog: true });
    expect(hidden).toContain(strings.tradeRuleFog);
    expect(hidden).toContain(strings.promotesOnEntryRuleFog);
    expect(hidden).not.toContain(strings.promotesOnEntryRule);
    const lion = rule('leap', [[1, 0]], { again: 'any' });
    expect(ruleLine(lion)).toContain(strings.ruleAgainAny);
    expect(ruleLine({ ...lion, again: 'line' })).toContain(strings.ruleAgainLine);
    expect(ruleLine(rule('hop', [[1, 0]], { shuns: ['cannon'] }))).toContain(
      strings.ruleShuns(strings.tagName('cannon')),
    );
  });

  it('puts the rules about repeating into words', () => {
    const perpetual = { chase: true, free: [], times: 3, by_sight: false };
    const lines = (changes: Partial<VariantInfo>): string[] => specialRuleLines({ ...tinyInfo(), ...changes });
    expect(lines({ perpetual })).toEqual([strings.perpetualRule(3, true, false, false)]);
    // With more than two players the guilty one is out.
    expect(lines({ perpetual, players: 3 })).toContain(strings.perpetualRule(3, true, false, true));
    // In the fog a player is judged by what it sees, and nothing is said about a draw.
    expect(lines({ perpetual: { ...perpetual, by_sight: true }, fog: true })).toContain(
      strings.perpetualSightRule(3, true, false),
    );
  });

  const lined = (): VariantInfo => ({
    ...tinyInfo(),
    pass: true,
    bikjang: true,
    points: { values: [13, 7], bonus: 0, at_ply: 400, counts: 'kept', second_tenths: 15 },
    lineups: [
      { id: 'inner', name: 'Trong', name_en: 'Inside', pieces: ['rook', 'cannon'] },
      { id: 'outer', name: 'Ngoài', name_en: 'Outside', pieces: ['cannon', 'rook'] },
    ],
  });

  it('offers the ways to set the pieces out that the host offers', () => {
    const info = lined();
    const arrange = (id: string): Move => ({ from: sq('a1'), to: sq('a1'), action: ARRANGE, promotion: id });
    const moves = [arrange('inner'), arrange('outer')];
    expect(arrangements(info, moves)).toEqual([
      { mv: moves[0], id: 'inner', name: localName(info.lineups[0]!), pieces: ['rook', 'cannon'] },
      { mv: moves[1], id: 'outer', name: localName(info.lineups[1]!), pieces: ['cannon', 'rook'] },
    ]);
    // Once the game runs there is nothing to choose, and choosing is no move of a piece.
    expect(arrangements(info, [mv('a1', 'b1')])).toEqual([]);
    expect(movesFrom(moves, sq('a1'))).toEqual([]);
    expect(movesBetween(moves, sq('a1'), sq('a1'))).toEqual([]);
  });

  it('counts the pieces left where those decide a drawn game', () => {
    const info = lined();
    const lines = specialRuleLines(info);
    const points = lines.find((line) => line.includes(`${localName(info.pieces[0]!)} 13; Pháo 7`));
    expect(points).toContain('200');
    expect(points).toContain('1,5');
    expect(lines).toContain(strings.passRule(true));
    expect(lines).toContain(strings.bikjangRule(true));
    expect(lines.some((line) => line.includes(localName(info.lineups[1]!)))).toBe(true);

    const view = { ...mapView(), points: [72, 70], ply: 0 };
    expect(pointsBadge(info, view, 'White')).toBe('72 điểm');
    // Black moves second: a point and a half more.
    expect(pointsBadge(info, view, 'Black')).toBe('71,5 điểm');
    expect(pointsTitle(info)).toContain('1,5');
    // Only the last turns before the limit are counted down.
    expect(turnsToPoints(info, view)).toBeNull();
    expect(turnsToPoints(info, { ...view, ply: 390 })).toBe(5);
  });

  it('draws the diagonals of a palace from point to point', () => {
    const points = ['a1', 'c1', 'b2', 'a3', 'c3'].map(sq);
    const info = { zones: [{ id: 'palace_lines', squares: [points, points] }] };
    expect(palaceDiagonals(info, sq('a1'))).toEqual([[1, 1]]);
    expect(palaceDiagonals(info, sq('b2'))).toEqual([
      [-1, -1],
      [1, -1],
      [-1, 1],
      [1, 1],
    ]);
    expect(palaceDiagonals(info, sq('b1'))).toEqual([]);
    expect(palaceDiagonals(tinyInfo(), sq('a1'))).toEqual([]);
  });

  it('tells how the new draws came about', () => {
    expect(outcomeText({ type: 'Draw', reason: 'bikjang' }, 'White')).toContain(strings.drawByBikjang);
    expect(outcomeText({ type: 'Draw', reason: 'passes' }, 'White')).toContain(strings.drawByPasses);
  });
});

describe('roadmap 43: Byzantine chess', () => {
  const pawn = (color: Color, kind: string): PlayerView['cells'][number] => ({
    type: 'Piece',
    color,
    kind,
    hidden: false,
  });
  const info = { blocked_pair: ['circular_pawn_right', 'circular_pawn_left'] };
  /** A ring of six sectors, with these pieces on its second ring. */
  const ring = (pieces: Record<string, PlayerView['cells'][number]>): PlayerView => {
    const cells: PlayerView['cells'] = Array.from({ length: 12 }, () => ({ type: 'Empty' }));
    for (const [name, cell] of Object.entries(pieces)) cells[sq(name).rank * 6 + sq(name).file] = cell;
    return { ...tinyView(), width: 6, height: 2, cells };
  };
  const lift = (from: string): Move => ({ from: sq(from), to: sq(from), action: LIFT });

  it('names both pawns that may be lifted, over the last sector too', () => {
    const view = ring({ f2: pawn('Black', 'circular_pawn_right'), a2: pawn('Black', 'circular_pawn_left') });
    const [found, ...more] = liftsOf(info, view, [mv('b1', 'b2'), lift('f2')]);
    expect(more).toEqual([]);
    expect(found?.squares.map(squareName)).toEqual(['f2', 'a2']);
    expect(strings.liftPawns(['f2', 'a2'])).toContain('f2, a2');
    // It is no move of a piece: picking the pawn up offers nothing.
    expect(movesFrom([lift('f2')], sq('f2'))).toEqual([]);
    expect(liftsOf(info, view, [mv('b1', 'b2')])).toEqual([]);
  });

  it('names only the first pawn when either neighbour could be the other', () => {
    const left = pawn('Black', 'circular_pawn_left');
    const between = ring({ b2: left, c2: pawn('Black', 'circular_pawn_right'), d2: left });
    expect(liftsOf(info, between, [lift('c2')])[0]?.squares.map(squareName)).toEqual(['c2']);
    // A pawn of one's own beside it is never taken for the second one.
    const own = ring({ b2: pawn('White', 'circular_pawn_left'), c2: pawn('Black', 'circular_pawn_right'), d2: left });
    expect(liftsOf(info, own, [lift('c2')])[0]?.squares.map(squareName)).toEqual(['c2', 'd2']);
  });

  it('puts the two rules and the new results into words', () => {
    const lines = specialRuleLines({ ...tinyInfo(), bare_king: true, ...info });
    expect(lines).toEqual([strings.bareKingRule, strings.blockedPairRule]);
    expect(specialRuleLines(tinyInfo())).toEqual([]);
    expect(outcomeText({ type: 'Draw', reason: 'bare_kings' }, 'White')).toBe(strings.drawByBareKings);
    const won: Outcome = { type: 'Win', winner: 'White', reason: 'bare_king' };
    expect(outcomeText(won, 'White')).toBe(strings.winByBareKing);
    expect(outcomeText(won, 'Black')).toBe(strings.lossByBareKing);
    expect(sharedOutcomeText(won)).not.toContain('bare_king');
  });
});
