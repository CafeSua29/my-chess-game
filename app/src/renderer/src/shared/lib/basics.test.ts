// Roadmap 16: the pure helpers behind sounds, material, PGN, premoves, arrows and animations.
// Since 17/12/2026 premoves queue up and a right click colours a square, as on chess.com.
import { describe, expect, it } from 'vitest';
import type {
  Move,
  MoveRecord,
  PieceInfo,
  PlayerView,
  Snapshot,
  Square,
  VariantInfo,
  ViewCell,
} from '../../../../shared/protocol/index';
import {
  arrowPoints,
  bestPromotion,
  boardGeometry,
  flightsBetween,
  hasSecrets,
  liesDown,
  markFor,
  materialDiff,
  materialVisible,
  mayLieUnder,
  ownTurns,
  pgnResult,
  pgnText,
  pickMove,
  premoveView,
  reallyIs,
  soundFor,
  specialRuleLines,
  toggleArrow,
  toggleHighlight,
  underNames,
} from './logic';
import { strings } from '../i18n/strings';

const sq = (name: string): Square => ({ file: name.charCodeAt(0) - 97, rank: Number(name.slice(1)) - 1 });
const mv = (from: string, to: string, promotion?: string): Move =>
  promotion ? { from: sq(from), to: sq(to), promotion } : { from: sq(from), to: sq(to) };

function piece(id: string, value: number, royal = false): PieceInfo {
  return {
    id,
    name: id,
    name_en: '',
    symbol: id.charAt(0).toUpperCase(),
    value,
    royal,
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
  };
}

/** A 4x4 game of two with kings, queens, rooks and pawns. */
function info(changes: Partial<VariantInfo> = {}): VariantInfo {
  return {
    id: 'small',
    name: 'Small',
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
    win: 'checkmate',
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
    pieces: [piece('king', 0, true), piece('queen', 900), piece('rook', 500), piece('pawn', 100)],
    tiles: [
      {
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
      },
    ],
    portals: [],
    zones: [],
    events: [],
    ...changes,
  };
}

const white = (kind: string): ViewCell => ({ type: 'Piece', color: 'White', kind, hidden: false });
const black = (kind: string): ViewCell => ({ type: 'Piece', color: 'Black', kind, hidden: false });
const empty: ViewCell = { type: 'Empty' };

/** A 4x4 view from rows written top (rank 4) to bottom (rank 1). */
function view(rows: ViewCell[][], changes: Partial<PlayerView> = {}): PlayerView {
  const cells = [...rows].reverse().flat();
  return {
    variant: 'small',
    width: 4,
    height: 4,
    perspective: 'White',
    to_move: 'White',
    ply: 0,
    cells,
    in_check: false,
    legal_moves: [],
    facing: false,
    tiles: cells.map(() => 0),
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
    ...changes,
  };
}

const START = view([
  [black('rook'), black('king'), black('queen'), empty],
  [black('pawn'), black('pawn'), empty, empty],
  [white('pawn'), white('pawn'), empty, empty],
  [white('rook'), white('king'), white('queen'), empty],
]);

function snap(moves: MoveRecord[], changes: Partial<PlayerView> = {}, extra: Partial<Snapshot> = {}): Snapshot {
  return { view: { ...START, ...changes }, moves, players: [], analysis: false, lineups: [], ...extra };
}

describe('soundFor', () => {
  const e4: MoveRecord = { color: 'White', notation: 'e4', piece: 'pawn' };
  it('plays the move just made, by kind', () => {
    const before = snap([]);
    expect(soundFor(before, snap([e4]))).toBe('move');
    expect(soundFor(before, snap([{ color: 'White', notation: 'exd5' }]))).toBe('capture');
    expect(soundFor(before, snap([{ color: 'White', notation: 'O-O-O' }]))).toBe('castle');
    expect(soundFor(before, snap([{ color: 'White', notation: 'Qh5+' }], { in_check: true }))).toBe('check');
  });
  it('hears a capture in the fog through the pieces lost', () => {
    const before = snap([e4]);
    expect(soundFor(before, snap([e4, { color: 'Black' }]))).toBe('move');
    expect(soundFor(before, snap([e4, { color: 'Black' }], { lost: [sq('b2')] }))).toBe('capture');
  });
  it('rings at the end, once, and stays quiet when nothing happened', () => {
    const before = snap([e4]);
    const over = snap([e4], { outcome: { type: 'Win', winner: 'White', reason: 'resignation' } });
    expect(soundFor(before, over)).toBe('end');
    expect(soundFor(over, over)).toBeNull();
    expect(soundFor(before, snap([e4]))).toBeNull();
  });
  it('does not hear the same turn again when another person sits down at the screen', () => {
    const before = snap([e4, { color: 'Black' }]);
    const seated = snap([{ color: 'White' }, { color: 'Black', notation: 'e5' }], { perspective: 'Black' });
    expect(soundFor(before, seated)).toBeNull();
    // In an open game the move and the change of seats come together.
    expect(soundFor(snap([e4]), snap([e4, { color: 'Black', notation: 'dxe4' }], { perspective: 'Black' }))).toBe(
      'capture',
    );
  });
  it('notices a step added to a turn, a takeback and a draw offer', () => {
    const one: MoveRecord = { color: 'White', notation: 'Nf3' };
    const two: MoveRecord = { color: 'White', notation: 'Nf3 → Ng5' };
    expect(soundFor(snap([one]), snap([two]))).toBe('move');
    expect(soundFor(snap([e4, one]), snap([e4]))).toBe('move');
    expect(soundFor(snap([e4]), snap([e4], {}, { draw_offer: { by: 'Black', agreed: [] } }))).toBe('notify');
    expect(soundFor(snap([e4]), snap([e4], {}, { draw_offer: { by: 'White', agreed: [] } }))).toBeNull();
    // Somebody agreeing to the same offer is not a new offer.
    const offered = snap([e4], {}, { draw_offer: { by: 'Black', agreed: [] } });
    expect(soundFor(offered, snap([e4], {}, { draw_offer: { by: 'Black', agreed: ['Red'] } }))).toBeNull();
    // A request to take back, from the other player only.
    expect(soundFor(snap([e4]), snap([e4], {}, { takeback_offer: { by: 'Black', agreed: [] } }))).toBe('notify');
    expect(soundFor(snap([e4]), snap([e4], {}, { takeback_offer: { by: 'White', agreed: [] } }))).toBeNull();
  });
});

describe('materialDiff', () => {
  it('is even at the start and shows what one side has more of', () => {
    const start = materialDiff(info(), START);
    expect(start?.get('White')).toEqual({ pieces: [], lead: 0 });
    expect(start?.get('Black')).toEqual({ pieces: [], lead: 0 });
    // White took the black queen and lost a pawn: +8.
    const later = view([
      [black('rook'), black('king'), empty, empty],
      [black('pawn'), black('pawn'), empty, empty],
      [white('pawn'), empty, empty, empty],
      [white('rook'), white('king'), white('queen'), empty],
    ]);
    const diff = materialDiff(info(), later);
    expect(diff?.get('White')).toEqual({ pieces: ['queen'], lead: 8 });
    expect(diff?.get('Black')).toEqual({ pieces: ['pawn'], lead: 0 });
  });
  it('counts a promoted piece', () => {
    const promoted = view([
      [white('queen'), black('king'), black('queen'), empty],
      [black('pawn'), black('pawn'), empty, empty],
      [white('pawn'), empty, empty, empty],
      [white('rook'), white('king'), white('queen'), empty],
    ]);
    // A pawn took the black rook and became a queen. White: rook, two queens, a pawn (24);
    // Black: queen, two pawns (11).
    const diff = materialDiff(info(), promoted);
    expect(diff?.get('White')).toEqual({ pieces: ['rook', 'queen'], lead: 13 });
    expect(diff?.get('Black')).toEqual({ pieces: ['pawn'], lead: 0 });
  });
  it('is not shown while anything may be hidden', () => {
    const fogged = view([
      [{ type: 'Fog' }, empty, empty, empty],
      [empty, empty, empty, empty],
      [empty, empty, empty, empty],
      [white('king'), empty, empty, empty],
    ]);
    expect(materialDiff(info(), fogged)).toBeNull();
    expect(materialVisible(info({ fog: true }), START)).toBe(false);
    expect(materialVisible(info({ max_hidden: 1 }), START)).toBe(false);
    expect(materialVisible(info({ max_hidden: 1 }), { ...START, outcome: { type: 'Draw', reason: 'agreement' } })).toBe(
      true,
    );
    expect(materialVisible(info({ players: 3 }), START)).toBe(false);
  });
});

describe('PGN', () => {
  it('writes the headers, the moves and the result', () => {
    const text = pgnText({
      event: 'Fog Chess',
      date: new Date(2026, 11, 17),
      white: 'Ann',
      black: 'Bot "alphabeta"',
      variant: 'Fog of War',
      moves: [{ color: 'White', notation: 'e4' }, { color: 'Black' }, { color: 'White', notation: 'Nf3 → Ng5' }],
      outcome: { type: 'Win', winner: 'Black', reason: 'resignation' },
    });
    expect(text).toBe(
      [
        '[Event "Fog Chess"]',
        '[Site "Fog Chess"]',
        '[Date "2026.12.17"]',
        '[Round "-"]',
        '[White "Ann"]',
        '[Black "Bot \\"alphabeta\\""]',
        '[Result "0-1"]',
        '[Variant "Fog of War"]',
        '',
        '1. e4 ? 2. Nf3→Ng5 0-1',
        '',
      ].join('\n'),
    );
    expect(pgnResult(undefined)).toBe('*');
    expect(pgnResult({ type: 'Draw', reason: 'agreement' })).toBe('1/2-1/2');
  });
  it('wraps long games at 80 characters', () => {
    const moves: MoveRecord[] = Array.from({ length: 60 }, (_, index) => ({
      color: index % 2 === 0 ? 'White' : 'Black',
      notation: 'Nf3',
    }));
    const text = pgnText({ event: 'x', date: new Date(2026, 0, 1), white: 'a', black: 'b', variant: 'v', moves });
    const body = text.split('\n\n')[1].trim().split('\n');
    expect(body.length).toBeGreaterThan(1);
    expect(body.every((line) => line.length <= 80)).toBe(true);
    expect(body[body.length - 1].endsWith('*')).toBe(true);
  });
  it('writes what the importer needs to open the same game again', () => {
    const base = { event: 'x', date: new Date(2026, 0, 1), white: 'a', black: 'b', variant: 'v', moves: [] };
    const text = pgnText({
      ...base,
      variantId: 'custom_fog-square-8',
      mode: 'custom+fog',
      board: 'square-8',
      seed: 42,
    });
    expect(text).toContain('[VariantId "custom_fog-square-8"]\n[Mode "custom+fog"]\n[Board "square-8"]\n[Seed "42"]');
    const plain = pgnText({ ...base, variantId: 'standard' });
    expect(plain).toContain('[VariantId "standard"]');
    expect(plain).not.toContain('[Mode');
    expect(plain).not.toContain('[Seed');
  });
});

describe('premoves and automatic promotion', () => {
  const moves = [
    mv('a3', 'a4', 'rook'),
    mv('a3', 'a4', 'queen'),
    mv('a3', 'a4', 'pawn'),
    mv('b1', 'b2'),
    { ...mv('c1', 'c1'), action: 'ambush' },
  ];
  it('pick the only move, or the best promotion', () => {
    expect(pickMove(moves, sq('b1'), sq('b2'), info())).toEqual(mv('b1', 'b2'));
    expect(pickMove(moves, sq('a3'), sq('a4'), info())).toEqual(mv('a3', 'a4', 'queen'));
    expect(pickMove(moves, sq('b1'), sq('b3'), info())).toBeNull();
    expect(pickMove(moves, sq('c1'), sq('c1'), info())).toBeNull();
  });
  it('prefer promoting to keeping the piece', () => {
    expect(bestPromotion([mv('a3', 'a4'), mv('a3', 'a4', 'pawn')], info())).toEqual(mv('a3', 'a4', 'pawn'));
  });
});

describe('drops (roadmap 22)', () => {
  it('leave the taken pieces to the hands, not to the material line', () => {
    const lopsided = view([
      [black('king'), empty, empty, empty],
      [empty, empty, empty, empty],
      [empty, empty, empty, empty],
      [white('king'), white('queen'), empty, empty],
    ]);
    expect(materialDiff(info(), lopsided)?.get('White')?.lead).toBe(9);
    expect(materialDiff(info({ drops: { one_per_file: [], no_mate: [], not_first_rank: [] } }), lopsided)).toBeNull();
  });
  it('keep the mark of a promoted piece on it while it premoves', () => {
    const marked = {
      ...START,
      promoted: [
        { square: sq('c1'), from: 'pawn' },
        { square: sq('b4'), from: 'pawn' },
      ],
    };
    const shown = premoveView(marked, [{ from: sq('c1'), to: sq('b4') }]);
    expect(shown.promoted).toEqual([{ square: sq('b4'), from: 'pawn' }]);
    expect(marked.promoted).toHaveLength(2);
  });
});

describe('a queue of premoves', () => {
  const at = (shown: PlayerView, name: string): ViewCell => shown.cells[sq(name).rank * shown.width + sq(name).file];
  it('shows the pieces where the premoves put them, one after the other', () => {
    const shown = premoveView(START, [
      { from: sq('a2'), to: sq('a3') },
      { from: sq('a3'), to: sq('b3') },
      { from: sq('c1'), to: sq('b4') },
    ]);
    expect(at(shown, 'a2')).toEqual(empty);
    expect(at(shown, 'a3')).toEqual(empty);
    expect(at(shown, 'b3')).toEqual(white('pawn'));
    // Onto an enemy piece: only the player's own piece is drawn there.
    expect(at(shown, 'b4')).toEqual(white('queen'));
    expect(at(shown, 'c1')).toEqual(empty);
    // The view itself is not changed.
    expect(at(START, 'a2')).toEqual(white('pawn'));
  });
  it('moves nothing from a square that holds no piece of the player any more', () => {
    expect(premoveView(START, [])).toBe(START);
    const shown = premoveView(START, [
      { from: sq('d1'), to: sq('d2') },
      { from: sq('a4'), to: sq('a3') },
      { from: sq('a1'), to: sq('e1') },
    ]);
    expect(shown.cells).toEqual(START.cells);
  });
});

describe('arrows and coloured squares', () => {
  it('take their colour from the keys held, as on chess.com', () => {
    const keys = (shiftKey: boolean, altKey: boolean, ctrlKey: boolean) => ({ shiftKey, altKey, ctrlKey });
    expect(markFor(keys(false, false, false), 'square')).toBe('red');
    expect(markFor(keys(false, false, false), 'arrow')).toBe('yellow');
    expect(markFor(keys(false, false, true), 'square')).toBe('yellow');
    expect(markFor(keys(false, false, true), 'arrow')).toBe('red');
    expect(markFor(keys(true, false, false), 'square')).toBe('green');
    expect(markFor(keys(true, false, false), 'arrow')).toBe('green');
    expect(markFor(keys(false, true, false), 'square')).toBe('blue');
    expect(markFor(keys(false, true, false), 'arrow')).toBe('blue');
  });
  it('are drawn, recoloured and rubbed out', () => {
    const green = { from: sq('a1'), to: sq('a3'), mark: 'green' as const };
    const red = { ...green, mark: 'red' as const };
    expect(toggleArrow([], green)).toEqual([green]);
    expect(toggleArrow([green], green)).toEqual([]);
    expect(toggleArrow([green], red)).toEqual([red]);
    const square = { square: sq('b2'), mark: 'red' as const };
    expect(toggleHighlight([square], square)).toEqual([]);
    expect(toggleHighlight([], square)).toEqual([square]);
    expect(toggleHighlight([square], { ...square, mark: 'green' })).toEqual([{ ...square, mark: 'green' }]);
  });
  it('follow the board as it is turned', () => {
    const geometry = boardGeometry(info(), 'White');
    expect(geometry.centers.get('a1')).toEqual({ x: 12.5, y: 87.5 });
    expect(geometry.centers.get('d4')).toEqual({ x: 87.5, y: 12.5 });
    const turned = boardGeometry(info(), 'Black');
    expect(turned.centers.get('a1')).toEqual({ x: 87.5, y: 12.5 });
    expect(geometry.aspect).toBe(1);
  });
  it('have an outline of seven points along the move, none on one square', () => {
    const geometry = boardGeometry(info(), 'White');
    const points = arrowPoints(geometry, sq('a1'), sq('a4'))
      .split(' ')
      .map((point) => point.split(',').map(Number));
    expect(points).toHaveLength(7);
    // Straight up the a-file: every point near x = 12.5, the tip highest.
    expect(points.every(([x]) => Math.abs(x - 12.5) < 7)).toBe(true);
    expect(Math.min(...points.map(([, y]) => y))).toBe(points[3][1]);
    expect(arrowPoints(geometry, sq('a1'), sq('a1'))).toBe('');
  });
});

describe('flightsBetween', () => {
  const before = view(
    [
      [empty, empty, empty, empty],
      [empty, empty, empty, empty],
      [white('pawn'), empty, empty, empty],
      [empty, empty, empty, empty],
    ],
    {
      ply: 2,
    },
  );
  const after = view(
    [
      [black('rook'), empty, empty, empty],
      [white('pawn'), empty, empty, empty],
      [empty, empty, empty, empty],
      [empty, empty, empty, empty],
    ],
    {
      ply: 4,
      my_last_move: mv('a2', 'a3'),
      my_last_landing: sq('a3'),
      opponent_last_move: mv('b4', 'a4'),
    },
  );
  it("slides the player's move and the opponent's", () => {
    expect(flightsBetween(before, after)).toEqual([
      { from: sq('a2'), to: sq('a3') },
      { from: sq('b4'), to: sq('a4') },
    ]);
  });
  it('slides nothing twice, nothing after a takeback, nothing onto an empty square', () => {
    expect(flightsBetween(after, { ...after, ply: 5 })).toEqual([]);
    expect(flightsBetween(after, before)).toEqual([]);
    // Another person sits down at the screen: only the move that brought the turn to them slides,
    // and nothing when they merely look.
    const theirs = { ...after, perspective: 'Black' as const };
    expect(flightsBetween(before, theirs)).toEqual(
      after.opponent_last_move ? [{ from: after.opponent_last_move.from, to: after.opponent_last_move.to }] : [],
    );
    expect(flightsBetween(after, theirs)).toEqual([]);
    const gone = {
      ...after,
      cells: after.cells.map((cell) => (cell.type === 'Piece' && cell.color === 'Black' ? empty : cell)),
    };
    expect(flightsBetween(before, gone)).toEqual([{ from: sq('a2'), to: sq('a3') }]);
  });
});

describe('ownTurns', () => {
  it('counts the turns of one colour', () => {
    expect(ownTurns([{ color: 'White' }, { color: 'Black' }, { color: 'White' }], 'White')).toBe(2);
  });
});

// Roadmap 44: pieces that lie face down.
describe('pieces that lie face down', () => {
  const pool = (kind: string, count = 1) => ({ kind, count });
  const facedown = {
    squares: [sq('a1'), sq('b2'), sq('c4')],
    real: [],
    pools: [
      { color: 'White' as const, pieces: [pool('queen'), pool('rook', 2)] },
      { color: 'Black' as const, pieces: [pool('pawn', 3)] },
    ],
    taken: [],
  };
  const down: PlayerView = { ...START, facedown };

  it('is a secret, though no square is', () => {
    expect(hasSecrets(info())).toBe(false);
    expect(hasSecrets(info({ facedown: true }))).toBe(true);
    expect(hasSecrets(info({ fog: true }))).toBe(true);
  });

  it('knows which pieces lie down and what may lie under those of a side', () => {
    expect(liesDown(down, sq('a1'))).toBe(true);
    expect(liesDown(down, sq('b1'))).toBe(false);
    expect(liesDown(START, sq('a1'))).toBe(false);
    expect(mayLieUnder(down, 'White')).toEqual([pool('queen'), pool('rook', 2)]);
    expect(underNames(info(), mayLieUnder(down, 'White'))).toBe('queen, rook ×2');
    // Once none of theirs lies down, there is nothing left to guess.
    expect(mayLieUnder({ ...down, facedown: { ...facedown, squares: [sq('a1')] } }, 'Black')).toEqual([]);
    expect(mayLieUnder(START, 'White')).toEqual([]);
  });

  it('says what a piece was only once the game is over', () => {
    expect(reallyIs(down, sq('b2'))).toBeUndefined();
    const over = { facedown: { ...facedown, real: ['rook', 'queen', 'pawn'] } };
    expect(reallyIs(over, sq('b2'))).toBe('queen');
    expect(reallyIs(over, sq('b1'))).toBeUndefined();
    expect(reallyIs(START, sq('b2'))).toBeUndefined();
  });

  it('counts no material while something lies face down', () => {
    expect(materialDiff(info(), START)).not.toBeNull();
    expect(materialDiff(info(), down)).toBeNull();
    expect(materialDiff(info(), { ...START, facedown: { ...facedown, squares: [] } })).not.toBeNull();
  });

  it('keeps a piece face down while it is only planned to move', () => {
    const shown = premoveView(down, [{ from: sq('a1'), to: sq('d2') }]);
    expect(liesDown(shown, sq('d2'))).toBe(true);
    expect(liesDown(shown, sq('a1'))).toBe(false);
    expect(liesDown(shown, sq('b2'))).toBe(true);
    // A piece that lies up is still up on a square where one lay down.
    const onto = premoveView(down, [{ from: sq('b1'), to: sq('c4') }]);
    expect(liesDown(onto, sq('c4'))).toBe(false);
    expect(premoveView(START, [{ from: sq('a1'), to: sq('d2') }])).not.toHaveProperty('facedown');
  });

  it('explains the rule, and which pieces leave their zone once turned up', () => {
    expect(specialRuleLines(info())).toEqual([]);
    expect(specialRuleLines(info({ facedown: true }))).toEqual([strings.facedownRule, strings.facedownTakenRule]);
    const rule = { move: 'leap', mode: 'both', to_zone: 'palace' };
    const guard = { ...piece('guard', 200), moves: [rule] } as unknown as PieceInfo;
    const general = { ...piece('general', 0, true), moves: [rule] } as unknown as PieceInfo;
    expect(specialRuleLines(info({ facedown: true, pieces: [general, guard, piece('rook', 500)] }))).toEqual([
      strings.facedownRule,
      strings.facedownTakenRule,
      strings.facedownZoneRule('guard'),
    ]);
  });
});
