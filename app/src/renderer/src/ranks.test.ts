import { describe, expect, it } from 'vitest';
import { RANKS, rankOf } from './ranks';

describe('ranks', () => {
  it('begin where they say, and the last has no next', () => {
    for (const [index, [rank, from]] of RANKS.entries()) {
      expect(rankOf(from)).toEqual({ rank, next: RANKS[index + 1]?.[1] ?? null });
      if (index > 0) expect(rankOf(from - 1).rank).toBe(RANKS[index - 1][0]);
    }
    expect(rankOf(-5).rank).toBe('beginner');
    expect(rankOf(9000)).toEqual({ rank: 'grandmaster', next: null });
  });
});
