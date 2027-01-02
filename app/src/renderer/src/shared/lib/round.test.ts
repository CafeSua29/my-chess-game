import { describe, expect, it } from 'vitest';
import type { Square, VariantInfo } from '../../../../shared/protocol/index';
import {
  boardGeometry,
  boardPlacement,
  cellShade,
  crossesMiddle,
  halfTurn,
  roundLayout,
  squareName,
  tileRule,
  toldZones,
} from './logic';
import { strings } from '../i18n/strings';

/** As much of a round board as its drawing asks for. */
function round(width: number, height: number, players = 2): VariantInfo {
  return { geometry: 'round', width, height, players, frames: [], tiles: [], pieces: [] } as unknown as VariantInfo;
}

const at = (name: string): Square => ({ file: name.charCodeAt(0) - 97, rank: Number(name.slice(1)) - 1 });

/** Where the middle of a cell is, from the middle of the board: to the right and up. */
function spot(
  info: VariantInfo,
  name: string,
  bottom: 'White' | 'Black' | 'Red' | 'Blue' = 'White',
): { x: number; y: number } {
  const centre = boardGeometry(info, bottom).centers.get(name);
  if (!centre) throw new Error(`no cell ${name}`);
  return { x: centre.x - 50, y: 50 - centre.y };
}

describe('the round board', () => {
  it('has a cell for every sector of every ring, inside the frame', () => {
    const layout = roundLayout(round(18, 4), 'White');
    expect(layout.cells).toHaveLength(72);
    expect(new Set(layout.cells.map((cell) => squareName(cell.square))).size).toBe(72);
    for (const cell of layout.cells) {
      // The outline of the cell, out of its box and onto the board.
      const outline = [...cell.clip.matchAll(/(-?[\d.]+)% (-?[\d.]+)%/g)].map(([, x, y]) => ({
        x: cell.left + (Number(x) / 100) * cell.box - 50,
        y: cell.top + (Number(y) / 100) * cell.box - 50,
      }));
      expect(outline.length).toBeGreaterThanOrEqual(8);
      for (const point of outline) {
        const radius = Math.hypot(point.x, point.y);
        expect(radius).toBeLessThan(layout.rim + 0.01);
        expect(radius).toBeGreaterThan(layout.middle - 0.01);
      }
    }
    // The innermost cells are the narrowest, and still hold a piece.
    const size = (name: string): number => layout.cells.find((cell) => squareName(cell.square) === name)?.size ?? 0;
    expect(size('a4')).toBeLessThan(size('a1'));
    expect(size('a4')).toBeGreaterThan(5);
    expect(layout.middle).toBeGreaterThan(5);
  });

  it('puts the sectors of the viewer at the bottom, their first on the left', () => {
    const info = round(18, 4);
    // The middle one of the nine sectors of White, and of those of Black.
    expect(spot(info, 'e1').x).toBeCloseTo(0, 5);
    expect(spot(info, 'e1').y).toBeLessThan(-35);
    expect(spot(info, 'a1').x).toBeLessThan(spot(info, 'i1').x);
    expect(spot(info, 'n1').y).toBeGreaterThan(35);
    expect(spot(info, 'n1', 'Black').y).toBeLessThan(-35);
    for (const [bottom, middle] of [
      ['White', 'c1'],
      ['Black', 'h1'],
      ['Red', 'm1'],
      ['Blue', 'r1'],
    ] as const) {
      expect(spot(round(20, 6, 4), middle, bottom).x).toBeCloseTo(0, 5);
      expect(spot(round(20, 6, 4), middle, bottom).y).toBeLessThan(-35);
    }
  });

  it('lets the last sector touch the first, and the innermost ring its other side', () => {
    const info = round(18, 4);
    const apart = (a: string, b: string): number =>
      Math.hypot(spot(info, a).x - spot(info, b).x, spot(info, a).y - spot(info, b).y);
    expect(apart('a1', 'r1')).toBeCloseTo(apart('a1', 'b1'), 5);
    // Over the middle: a sector and the one nine further on lie on one line.
    expect(spot(info, 'a4').x).toBeCloseTo(-spot(info, 'j4').x, 5);
    expect(spot(info, 'a4').y).toBeCloseTo(-spot(info, 'j4').y, 5);
  });

  it('names the sectors round the rim and the rings', () => {
    const { letters, numbers, spokes } = roundLayout(round(22, 5), 'Black');
    expect(letters.map((name) => name.text)).toEqual([...'abcdefghijklmnopqrstuv']);
    // The rings are named in the first sector of the viewer.
    expect(numbers.map(({ text, square }) => `${text} ${squareName(square)}`)).toEqual([
      '1 l1',
      '2 l2',
      '3 l3',
      '4 l4',
      '5 l5',
    ]);
    expect(spokes).toHaveLength(11);
  });

  it('turns the arrow of a current with its sector', () => {
    const info = round(18, 4);
    expect(halfTurn(info, at('e1'), 'White')).toBeCloseTo(0, 5);
    // Forward goes from a cell towards the middle, whatever the sector.
    for (const [from, to] of [
      ['a1', 'a2'],
      ['g2', 'g3'],
      ['n1', 'n2'],
      ['r2', 'r3'],
    ]) {
      const [a, b] = [spot(info, from), spot(info, to)];
      const clockwiseFromUp = (Math.atan2(b.x - a.x, b.y - a.y) * 180) / Math.PI;
      expect((clockwiseFromUp - halfTurn(info, at(from), 'White') + 720) % 360).toBeCloseTo(0, 3);
    }
    const current = {
      id: 'river',
      name: '',
      name_en: '',
      enter: 'all',
      pass: 'all',
      enter_tags: [],
      broken_by: [],
      drift: [0, 1],
    };
    expect(tileRule(current as unknown as Parameters<typeof tileRule>[0], info)).toContain(
      strings.driftDirectionRound(0, 1),
    );
  });

  it('knows a ring with a hole from a board whose middle is crossed', () => {
    const pawn = (family: string) => [{ family }] as unknown as VariantInfo['pieces'];
    expect(crossesMiddle({ geometry: 'round', pieces: pawn('chess') })).toBe(true);
    expect(crossesMiddle({ geometry: 'round', pieces: pawn('circular') })).toBe(false);
    expect(crossesMiddle({ geometry: 'square', pieces: pawn('chess') })).toBe(false);
  });
});

describe('the way boards are set out', () => {
  const plain = (patch: Partial<VariantInfo>): VariantInfo =>
    ({ ...round(8, 8), geometry: 'square', ...patch }) as VariantInfo;

  it('is a grid for squares, and cells placed one by one for the rest', () => {
    const grid = boardPlacement(
      plain({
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
            t: [0, 7],
          },
        ],
      }),
      'White',
    );
    expect(grid.shape).toBe('');
    expect(grid.cells).toBeNull();
    expect(grid.rows).toHaveLength(8);
    expect(grid.board['--files']).toBe(8);
    for (const [info, cells] of [
      [round(18, 4), 72],
      [plain({ geometry: 'hex', width: 11, height: 11 }), 91],
      [plain({ geometry: 'kingdoms', width: 9, height: 15, players: 3 }), 135],
    ] as const) {
      const placed = boardPlacement(info, 'White');
      expect(placed.shape).toBe(info.geometry);
      expect(placed.rows).toHaveLength(1);
      expect(placed.rows[0]).toHaveLength(cells);
      expect(placed.rows[0].every((square) => placed.cells?.has(squareName(square)))).toBe(true);
    }
  });

  it('colours squares in two, hexagons in three', () => {
    expect(['a1', 'b1', 'a2'].map((name) => cellShade({ geometry: 'square' }, at(name)))).toEqual([
      'dark',
      'light',
      'light',
    ]);
    expect(new Set(['a1', 'b1', 'c1'].map((name) => cellShade({ geometry: 'hex' }, at(name))))).toEqual(
      new Set(['dark', 'light', 'mid']),
    );
  });

  it('speaks of the zone of the ring pawns only where they promote', () => {
    const zones = [
      { id: 'far_line', squares: [] },
      { id: 'palace', squares: [] },
    ];
    const pieces = (promotes_to: string[]) =>
      [{ promotes_in: 'far_line', promotes_to }] as unknown as VariantInfo['pieces'];
    expect(toldZones({ zones, pieces: pieces(['queen']) }).map((zone) => zone.id)).toEqual(['far_line', 'palace']);
    expect(toldZones({ zones, pieces: pieces([]) }).map((zone) => zone.id)).toEqual(['palace']);
  });
});
