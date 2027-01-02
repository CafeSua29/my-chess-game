// Roadmap 28: the boards the games come from, and the characters of their sets.
import { describe, expect, it } from 'vitest';
import type { Square, VariantInfo, ZoneInfo } from '../../../../shared/protocol/index';
import { nativeBoard, pointLines, setGlyph } from './logic';

/** The squares of a block, corner to corner. */
function block(west: number, south: number, east: number, north: number): Square[] {
  const squares: Square[] = [];
  for (let rank = south; rank <= north; rank += 1)
    for (let file = west; file <= east; file += 1) squares.push({ file, rank });
  return squares;
}

const zone = (id: string, white: Square[], black: Square[]): ZoneInfo => ({ id, squares: [white, black] });

function board(patch: Partial<VariantInfo>): VariantInfo {
  return { geometry: 'square', width: 9, height: 10, zones: [], pieces: [], ...patch } as unknown as VariantInfo;
}

const PALACE = zone('palace', block(3, 0, 5, 2), block(3, 7, 5, 9));
const xiangqi = board({ zones: [PALACE, zone('home_side', block(0, 0, 8, 4), block(0, 5, 8, 9))] });
const janggi = board({ zones: [PALACE] });
const shogi = board({
  height: 9,
  zones: [zone('promotion_zone', block(0, 6, 8, 8), block(0, 0, 8, 2))],
  pieces: [
    { id: 'gold', family: 'shogi' },
    { id: 'king', family: 'chess' },
  ] as unknown as VariantInfo['pieces'],
});

describe('the boards the games come from', () => {
  it('are told by their zones', () => {
    expect(nativeBoard(xiangqi)).toBe('points');
    expect(nativeBoard(janggi)).toBe('points');
    expect(nativeBoard(shogi)).toBe('wood');
    expect(nativeBoard(board({}))).toBeNull();
    // Cờ Tam Quốc has a drawing of its own.
    expect(nativeBoard({ ...xiangqi, geometry: 'kingdoms' })).toBeNull();
  });

  it('draw xiangqi through the middles of the squares, with a river the files stop at', () => {
    const drawn = pointLines(xiangqi, 'White');
    // Ten ranks, two whole files at the edges and seven in two halves; four diagonals.
    expect(drawn.lines.filter((line) => line.kind === 'grid')).toHaveLength(10 + 2 + 7 * 2);
    expect(drawn.lines.filter((line) => line.kind === 'palace')).toHaveLength(4);
    // Four cannons and six inner soldiers with four corners, four soldiers on the edge with two; two arms each.
    expect(drawn.lines.filter((line) => line.kind === 'mark')).toHaveLength((10 * 4 + 4 * 2) * 2);
    expect(drawn.aspect).toBeCloseTo(0.9);
    // a10 is the middle of the first square, i1 that of the last one.
    expect(Math.min(...drawn.lines.map((line) => line.x1))).toBeCloseTo(5);
    expect(Math.max(...drawn.lines.map((line) => line.y1))).toBeCloseTo(95);
    expect(drawn.river).toEqual({ x: 5, y: 45, width: 80, height: 10 });
    const crossing = drawn.lines.filter((line) => line.x1 === 45 && line.x2 === 45);
    expect(crossing.every((line) => Math.max(line.y1, line.y2) <= 45 || Math.min(line.y1, line.y2) >= 55)).toBe(true);
    // Seen from the other side the picture is the same: only the letters differ.
    expect(pointLines(xiangqi, 'Black').river).toEqual(drawn.river);
  });

  it('draw janggi without a river', () => {
    const drawn = pointLines(janggi, 'Black');
    expect(drawn.river).toBeNull();
    expect(drawn.lines.filter((line) => line.kind === 'grid')).toHaveLength(10 + 9);
    expect(drawn.lines.some((line) => line.kind === 'mark')).toBe(false);
  });

  it('write the pieces as the sets of the games do', () => {
    expect([setGlyph(xiangqi, 'general', 'White'), setGlyph(xiangqi, 'general', 'Black')]).toEqual(['帥', '將']);
    expect([setGlyph(xiangqi, 'soldier', 'White'), setGlyph(xiangqi, 'soldier', 'Black')]).toEqual(['兵', '卒']);
    // The horses of janggi are written the same on both sides, and a guest keeps its picture.
    expect(setGlyph(janggi, 'horse', 'Black')).toBeUndefined();
    expect(setGlyph(xiangqi, 'queen', 'White')).toBeUndefined();
    expect([setGlyph(shogi, 'king', 'White'), setGlyph(shogi, 'king', 'Black')]).toEqual(['玉', '王']);
    // The king of makruk, which has a promotion zone too, is a figure.
    expect(setGlyph({ ...shogi, pieces: shogi.pieces.slice(1) }, 'king', 'White')).toBeUndefined();
  });
});
