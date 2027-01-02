import { describe, expect, it } from 'vitest';
import type {
  ArmyRules,
  ArmySlot,
  Color,
  Obstacle,
  PositionDef,
  Square,
  ViewCell,
} from '../../../../shared/protocol/index';
import { obstacleText } from '../match/obstacle';
import {
  armyCost,
  armyFaults,
  banSlots,
  banTurn,
  buildKey,
  defaultPrepare,
  dropSaved,
  keepSaved,
  movePiece,
  movePlaced,
  placeFault,
  placePiece,
  points,
  positionOf,
  preparation,
  readPrepare,
  removePiece,
  setPlaced,
  slotAt,
  swapBanned,
  usableArmy,
} from '../../shared/lib/prepare';

const sq = (name: string): Square => ({ file: name.charCodeAt(0) - 97, rank: Number(name.slice(1)) - 1 });
const slot = (square: string, piece: string): ArmySlot => ({ square: sq(square), piece });

/** A board of four files and two ranks of pieces: a king, two rooks and a knight behind four pawns. */
const HOME = [
  slot('a1', 'rook'),
  slot('b1', 'king'),
  slot('c1', 'knight'),
  slot('d1', 'rook'),
  ...['a2', 'b2', 'c2', 'd2'].map((square) => slot(square, 'pawn')),
];
const RULES: ArmyRules = {
  budget: 1720,
  budgets: [70, 100, 130, 170],
  home: HOME,
  squares: HOME.map((entry) => entry.square),
  royal_squares: ['a1', 'b1', 'c1', 'd1'].map(sq),
  front: ['a2', 'b2', 'c2', 'd2'].map(sq),
  front_cost: 260,
  max_pieces: 8,
  max_bans: 10,
  pool: [
    { id: 'pawn', cost: 100, may_ban: false },
    { id: 'soldier', cost: 120, may_ban: true },
    { id: 'knight', cost: 320, may_ban: true },
    { id: 'bishop', cost: 330, may_ban: true, limit: 1 },
    { id: 'rook', cost: 500, may_ban: true },
    { id: 'queen', cost: 900, may_ban: true },
  ],
  builds: true,
  placeable: ['king', 'pawn', 'rook'],
};

describe('building an army', () => {
  it('counts the points, the king for nothing', () => {
    expect(armyCost(RULES, HOME)).toBe(1720);
    expect(points(1720)).toBe('17.2');
    expect(points(300)).toBe('3');
  });

  it('says why a piece cannot stand on a square', () => {
    const at = (square: string, id: string, bans: string[] = [], army = HOME) =>
      placeFault(RULES, army, bans, sq(square), id)?.kind ?? null;
    expect(at('c1', 'knight')).toBeNull();
    expect(at('c3', 'knight')).toBe('square');
    expect(at('b1', 'rook')).toBe('royal');
    expect(at('c1', 'dragon')).toBe('unknown');
    expect(at('c1', 'bishop', ['bishop'])).toBe('banned');
    expect(at('a2', 'knight')).toBe('front');
    // Ten hundredths over the budget, which taking a pawn away pays for.
    expect(placeFault(RULES, HOME, [], sq('c1'), 'bishop')).toEqual({ kind: 'budget', over: 10 });
    const thinner = removePiece(HOME, sq('a2'));
    expect(at('c1', 'bishop', [], thinner)).toBeNull();
    expect(at('a1', 'bishop', [], placePiece(thinner, sq('c1'), 'bishop'))).toBe('limit');
  });

  it('finds everything wrong with an army', () => {
    expect(armyFaults(RULES, HOME, [])).toEqual([]);
    const dear = placePiece(HOME, sq('c1'), 'queen');
    expect(armyFaults(RULES, dear, ['queen', 'soldier'])).toEqual([
      { kind: 'banned', pieces: ['queen'] },
      { kind: 'budget', over: 580 },
    ]);
    expect(armyFaults(RULES, removePiece(HOME, sq('b1')), []).map((fault) => fault.kind)).toEqual(['royal']);
  });

  it('moves pieces about, changing places, where both may stand', () => {
    const moved = movePiece(RULES, HOME, sq('b1'), sq('c1'))!;
    expect(slotAt(moved, sq('c1'))?.piece).toBe('king');
    expect(slotAt(moved, sq('b1'))?.piece).toBe('knight');
    expect(movePiece(RULES, HOME, sq('b1'), sq('b2')), 'the king stays behind').toBeNull();
    expect(movePiece(RULES, HOME, sq('c1'), sq('c2')), 'too strong for the front').toBeNull();
    expect(movePiece(RULES, HOME, sq('a2'), sq('b2'))).toHaveLength(8);
  });

  it('puts the dearest allowed piece in the place of a banned one', () => {
    const swapped = swapBanned(RULES, HOME, ['rook']);
    expect(swapped).toHaveLength(8);
    expect(armyFaults(RULES, swapped, ['rook'])).toEqual([]);
    expect(slotAt(swapped, sq('a1'))?.piece).toBe('bishop');
    // One bishop is all an army may have.
    expect(slotAt(swapped, sq('d1'))?.piece).toBe('knight');
  });

  it('keeps an army from before when its pieces are still in the game', () => {
    const army = placePiece(HOME, sq('a1'), 'bishop');
    expect(usableArmy(RULES, army)).toEqual(army);
    expect(usableArmy(RULES, placePiece(HOME, sq('a1'), 'dragon'))).toBe(HOME);
    expect(usableArmy(RULES, undefined)).toBe(HOME);
  });
});

describe('a position set up by hand', () => {
  const start: PositionDef = { pieces: [{ square: sq('a1'), color: 'White', piece: 'king' }], to_move: 'White' };

  it('puts, moves and takes pieces away', () => {
    const two = setPlaced(start, sq('b2'), { color: 'Black', piece: 'rook' });
    expect(two.pieces).toHaveLength(2);
    const taken = movePlaced(two, sq('a1'), sq('b2'));
    expect(taken.pieces).toEqual([{ square: sq('b2'), color: 'White', piece: 'king' }]);
    expect(setPlaced(taken, sq('b2'), null).pieces).toEqual([]);
    expect(movePlaced(start, sq('c1'), sq('a1'))).toBe(start);
  });

  it('is read off a board', () => {
    const cells: ViewCell[] = [
      { type: 'Empty' },
      { type: 'Piece', color: 'Black', kind: 'rook', hidden: false },
      { type: 'Fog' },
      { type: 'Empty' },
    ];
    expect(positionOf(cells, 2, 'Black')).toEqual({
      pieces: [{ square: { file: 1, rank: 0 }, color: 'Black', piece: 'rook' }],
      to_move: 'Black',
    });
  });
});

describe('what is sent and what is kept', () => {
  it('tells the host only what the player chose', () => {
    const base = defaultPrepare();
    const armies = [{ color: 'White' as Color, army: HOME }];
    expect(preparation(base, { bans: [], armies: [] })).toBeUndefined();
    expect(preparation(base, { bans: ['rook'], armies: [] })).toEqual({ bans: ['rook'] });
    expect(preparation({ ...base, kind: 'army', others: 'random' }, { bans: [], armies })).toEqual({
      budget: 100,
      armies,
      others: 'random',
    });
    const position: PositionDef = { pieces: [], to_move: 'White' };
    expect(preparation({ ...base, kind: 'position' }, { bans: ['rook'], armies, position })).toEqual({ position });
    // The amounts of the map go with any of them (roadmap 36).
    const map = { terrain: { rock: 0 }, portals: 2 };
    expect(preparation(base, { bans: [], armies: [], map })).toEqual({ map });
    expect(preparation(base, { bans: [], armies: [], map: {} })).toBeUndefined();
    expect(preparation({ ...base, kind: 'position' }, { bans: [], armies, position, map })).toEqual({ position, map });
    expect(preparation({ ...base, kind: 'army' }, { bans: ['rook'], armies, map })).toEqual({
      bans: ['rook'],
      budget: 100,
      armies,
      others: 'same',
      map,
    });
  });

  it('reads back what it wrote and forgets what it cannot read', () => {
    const kept = {
      ...defaultPrepare(),
      kind: 'army' as const,
      budget: 130,
      bans: 3,
      map: { objects: { bomb: 2 } },
      builds: { [buildKey('classic', 'square-8', 1)]: HOME },
    };
    expect(readPrepare(JSON.stringify(kept))).toEqual(kept);
    expect(readPrepare('{')).toEqual(defaultPrepare());
    expect(readPrepare(null)).toEqual(defaultPrepare());
    const odd = readPrepare(
      JSON.stringify({
        kind: 'x',
        budget: 7,
        bans: 4,
        builds: { a: [{ piece: 1 }], b: 5 },
        savedArmies: [{ name: 'x' }, 3],
      }),
    );
    expect(odd).toEqual({ ...defaultPrepare(), builds: { a: [] } });
  });

  it('keeps one entry for a name and a game', () => {
    const entry = { name: 'x', mode: 'classic', board: 'square-8' };
    const list = keepSaved(keepSaved(keepSaved([], entry), { ...entry, board: 'square-10' }), entry);
    expect(list).toHaveLength(2);
    expect(dropSaved(list, entry)).toEqual([{ ...entry, board: 'square-10' }]);
  });

  it('lets the sides ban in turns', () => {
    expect([0, 1, 2, 3, 4].map((done) => banTurn(done, 2, 2))).toEqual([0, 1, 0, 1, -1]);
    expect(banTurn(0, 0, 2)).toBe(-1);
  });

  it('puts the bans of a room under the player who made them', () => {
    const colors: Color[] = ['White', 'Black', 'Red'];
    // White, Black, Red, then White again: Black let its turn go.
    const slots = banSlots(['queen', null, 'rook', 'amazon'], colors, 2);
    expect(slots).toEqual([
      ['queen', 'amazon'],
      [null, undefined],
      ['rook', undefined],
    ]);
    expect(banSlots([], colors, 0)).toEqual([[], [], []]);
  });
});

describe('why a piece cannot move', () => {
  it('names the pieces and never leaves a gap', () => {
    const kinds: Obstacle['kind'][] = [
      'frozen',
      'slowed',
      'guarded',
      'shielded',
      'sanctuary',
      'royal_only',
      'spares_royal',
      'check',
      'must_capture',
      'go_on',
      'trade',
      'turn_spares_royals',
      'no_move',
    ];
    const texts = kinds.map((kind) =>
      obstacleText({ kind, by: sq('e6') } as Obstacle, { piece: 'Sói', target: 'Sói địch', by: 'Hộ vệ' }),
    );
    expect(new Set(texts).size).toBe(kinds.length);
    expect(texts[2]).toContain('Hộ vệ');
    for (const text of texts) expect(text).not.toMatch(/undefined|null|\s\s/);
    const unseen = obstacleText({ kind: 'guarded' } as Obstacle, { piece: 'Sói', target: 'Sói', by: '' });
    expect(unseen).not.toMatch(/undefined|\s\s|\s[,.]/);
  });
});
