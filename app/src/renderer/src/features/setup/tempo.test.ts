import { describe, expect, it } from 'vitest';
import type { PlayerView } from '../../../../shared/protocol/index';
import { acrossBoard, HEIGHT, quietMoves, TEMPO_IDS, tempoCount, turnedFen, usualMoves } from './tempo';

const sq = (text: string) => ({ file: text.charCodeAt(0) - 97, rank: Number(text.slice(1)) - 1 });

describe('moves as a handicap', () => {
  it('counts the moves of a handicap', () => {
    expect(TEMPO_IDS.map(tempoCount)).toEqual([1, 2, 3]);
    expect(tempoCount('')).toBe(0);
    expect(tempoCount('chariot*2')).toBe(0);
  });

  it('gives a side the turn, and nothing to take in passing', () => {
    expect(turnedFen('rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1', 'White')).toBe(
      'rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR w KQkq - 0 1',
    );
    expect(turnedFen('4k4/9/9/9/9/9/9/9/9/4K4 w - - 0 1', 'Black')).toBe('4k4/9/9/9/9/9/9/9/9/4K4 b - - 0 1');
  });

  it('keeps the moves of a bot on its own half, for either side', () => {
    for (const variant of ['xiangqi', 'standard'] as const) {
      const half = HEIGHT[variant] / 2;
      for (let seed = 0; seed < 8; seed += 1) {
        for (const count of [1, 2, 3]) {
          const white = usualMoves(variant, 'White', count, seed);
          expect(white).toHaveLength(count);
          expect(white.every((mv) => mv.to.rank < half)).toBe(true);
          const black = usualMoves(variant, 'Black', count, seed);
          expect(black.every((mv) => mv.to.rank >= half)).toBe(true);
          expect(black.map((mv) => acrossBoard(mv, HEIGHT[variant]))).toEqual(white);
        }
      }
    }
  });

  it('leaves out what crosses the middle, takes a piece or becomes one', () => {
    const cells = Array.from({ length: 90 }, () => ({ type: 'Empty' }));
    cells[3 * 9 + 4] = { type: 'Piece' };
    const moves = [
      { from: sq('e1'), to: sq('e3') },
      { from: sq('a5'), to: sq('a6') },
      { from: sq('e1'), to: sq('e4') },
      { from: sq('b1'), to: sq('b2'), promotion: 'soldier' },
    ];
    const view = { perspective: 'White', width: 9, height: 10, cells, legal_moves: moves } as unknown as PlayerView;
    expect(quietMoves(view, { height: 10 })).toEqual([moves[0]]);
    expect(quietMoves({ ...view, perspective: 'Black' }, { height: 10 })).toEqual([moves[1]]);
  });
});
