import { describe, expect, it } from 'vitest';
import { themeScores, weakestTheme } from './themeScores';

describe('the puzzle report', () => {
  const scores = themeScores({
    fork: { solved: 9, failed: 1 },
    pin: { solved: 1, failed: 3 },
    'back-rank': { solved: 0, failed: 1 },
    skewer: { solved: 2, failed: 6 },
    never: { solved: 0, failed: 0 },
  });

  it('lists the themes met, the weakest first', () => {
    expect(scores.map((score) => [score.theme, score.rate, score.tried])).toEqual([
      ['back-rank', 0, 1],
      ['skewer', 25, 8],
      ['pin', 25, 4],
      ['fork', 90, 10],
    ]);
  });

  it('trains the weakest theme that was met often enough', () => {
    expect(weakestTheme(scores)).toBe('skewer');
    expect(weakestTheme(themeScores({ fork: { solved: 5, failed: 0 }, pin: { solved: 0, failed: 2 } }))).toBeNull();
  });
});
