import { describe, expect, it } from 'vitest';
import type { Color, TurnAnalysis } from '../../../../shared/protocol/index';
import { accuracy, advantage, keyTurn, moveAccuracy, reviewSides, standings, winChance } from './review';

function turn(number: number, color: Color, verdict: TurnAnalysis['verdict'], before = 0, after = 0): TurnAnalysis {
  return { turn: number, color, before, after, verdict, phase: 'opening' };
}

describe('review', () => {
  it('turns scores into chances to win', () => {
    expect(winChance(0)).toBe(50);
    expect(winChance(100)).toBeGreaterThan(55);
    expect(winChance(100) + winChance(-100)).toBeCloseTo(100);
    // A mate is worth no more than a decisive lead: the curve is flat out there.
    expect(winChance(10_000)).toBe(winChance(1000));
  });

  it('measures how much a move gave away', () => {
    expect(moveAccuracy(50, 50)).toBeCloseTo(100, 1);
    expect(moveAccuracy(50, 80)).toBeCloseTo(100, 1);
    expect(moveAccuracy(0, -100)).toBeLessThan(80);
    expect(moveAccuracy(300, -900)).toBeLessThan(20);
    expect(moveAccuracy(1000, -1000)).toBeGreaterThanOrEqual(0);
  });

  it('lets one blunder show in the accuracy of a side', () => {
    expect(accuracy([])).toBeNull();
    expect(accuracy([100, 100, 100])).toBeCloseTo(100);
    const mean = (100 * 9 + 5) / 10;
    expect(accuracy([...Array<number>(9).fill(100), 5])).toBeLessThan(mean);
  });

  it('counts the moves of each side, the known ones apart', () => {
    const sides = reviewSides(
      [
        turn(5, 'White', 'blunder', 0, -900),
        turn(2, 'Black', 'good'),
        turn(1, 'White', 'inaccuracy'),
        turn(3, 'White', 'mistake'),
        turn(4, 'Black', 'best'),
      ],
      2,
    );
    expect(sides.map((side) => side.color)).toEqual(['White', 'Black']);
    const none = { brilliant: 0, great: 0, book: 0, best: 0, good: 0, inaccuracy: 0, mistake: 0, miss: 0, blunder: 0 };
    expect(sides[0].counts).toEqual({ ...none, book: 1, mistake: 1, blunder: 1 });
    expect(sides[1].counts).toEqual({ ...none, book: 1, best: 1 });
    expect(sides[0].accuracy).toBeLessThan(sides[1].accuracy ?? 0);
    expect(reviewSides([turn(1, 'White', 'best')], 4)[0].accuracy).toBeNull();
  });

  it('counts what stands out under its own name, and each part of the game apart', () => {
    const turns: TurnAnalysis[] = [
      { ...turn(1, 'White', 'best', 0, 0), mark: 'brilliant' },
      { ...turn(3, 'White', 'blunder', 900, 100), mark: 'miss', phase: 'middlegame' },
      { ...turn(5, 'White', 'best'), mark: 'great', phase: 'endgame' },
      { ...turn(7, 'White', 'best'), phase: 'endgame' },
    ];
    const [white] = reviewSides(turns, 0);
    expect(white.counts).toMatchObject({ brilliant: 1, great: 1, miss: 1, best: 1, blunder: 0 });
    expect(white.phases.opening).toBeCloseTo(100, 1);
    expect(white.phases.middlegame).toBeLessThan(60);
    expect(white.phases.endgame).toBeCloseTo(100, 1);
    // A part nobody played in has no number; the moves of a known opening are not judged.
    expect(reviewSides(turns.slice(0, 1), 0)[0].phases.endgame).toBeNull();
    expect(reviewSides(turns, 1)[0].phases.opening).toBeNull();
  });

  it('goes to the turns worth a second look, forward and back', () => {
    const turns: TurnAnalysis[] = [
      turn(1, 'White', 'blunder'),
      turn(2, 'Black', 'good'),
      { ...turn(3, 'White', 'best'), mark: 'great' },
      turn(4, 'Black', 'inaccuracy'),
      turn(5, 'White', 'mistake'),
    ];
    expect(keyTurn(turns, 0, 0, true)).toBe(1);
    expect(keyTurn(turns, 0, 1, true)).toBe(3);
    expect(keyTurn(turns, 0, 5, true)).toBeNull();
    expect(keyTurn(turns, 0, 5, false)).toBe(3);
    // The blunder belongs to a known opening: it is no error.
    expect(keyTurn(turns, 1, 3, false)).toBeNull();
  });

  it('gives each of several players a line of their own', () => {
    const turns = [turn(3, 'Red', 'good', 5, 10), turn(1, 'White', 'best', 20, 30), turn(4, 'White', 'good', 0, -40)];
    expect(standings(turns)).toEqual([
      {
        color: 'White',
        points: [
          { turn: 0, score: 20 },
          { turn: 1, score: 30 },
          { turn: 4, score: -40 },
        ],
      },
      {
        color: 'Red',
        points: [
          { turn: 2, score: 5 },
          { turn: 3, score: 10 },
        ],
      },
    ]);
  });

  it('shows the advantage from the side of White, the start first', () => {
    expect(advantage([turn(2, 'Black', 'good', -30, 40), turn(1, 'White', 'best', 20, 30)])).toEqual([
      { turn: 0, score: 20 },
      { turn: 1, score: 30 },
      { turn: 2, score: -40 },
    ]);
    // Judged from the middle of the game: no start to show.
    expect(advantage([turn(3, 'White', 'good', 5, 10)])).toEqual([{ turn: 3, score: 10 }]);
    expect(advantage([])).toEqual([]);
  });
});
