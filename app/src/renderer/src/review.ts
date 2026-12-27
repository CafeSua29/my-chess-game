// The review of a game (roadmap 28), worked out from what the host says of each turn
// (`AnalyzeGame`): how accurate each side was, and who was ahead when.
import type { Color, TurnAnalysis } from '../../shared/protocol';

/** The chance to win, in percent, of a side that is `score` centipawns ahead; the curve the chess
 * sites use. */
export function winChance(score: number): number {
  return 50 + 50 * (2 / (1 + Math.exp(-0.00368208 * Math.max(-1000, Math.min(1000, score)))) - 1);
}

/** How good one move was, from 0 to 100: what it left of the chance to win there was before it. */
export function moveAccuracy(before: number, after: number): number {
  const lost = Math.max(0, winChance(before) - winChance(after));
  return Math.max(0, Math.min(100, 103.1668 * Math.exp(-0.04354 * lost) - 3.1669));
}

/** One number for a side: between the plain mean of its moves and the harmonic one, so that a
 * single blunder shows. */
export function accuracy(moves: readonly number[]): number | null {
  if (moves.length === 0) return null;
  const mean = moves.reduce((sum, value) => sum + value, 0) / moves.length;
  const harmonic = moves.length / moves.reduce((sum, value) => sum + 1 / Math.max(1, value), 0);
  return (mean + harmonic) / 2;
}

/** The kinds of moves counted in the review, the best first. */
export const REVIEW_KINDS = ['book', 'best', 'good', 'inaccuracy', 'mistake', 'blunder'] as const;
export type ReviewKind = (typeof REVIEW_KINDS)[number];

export interface SideReview {
  color: Color;
  /** In percent; null while none of its moves has been judged. */
  accuracy: number | null;
  counts: Record<ReviewKind, number>;
}

/** What the analysis found for each side, in the order they first move. `book` turns opened the
 * game as a known opening does: they are not judged. */
export function reviewSides(turns: readonly TurnAnalysis[], book: number): SideReview[] {
  const sides = new Map<Color, { counts: SideReview['counts']; moves: number[] }>();
  for (const turn of [...turns].sort((a, b) => a.turn - b.turn)) {
    const side = sides.get(turn.color) ?? { counts: { book: 0, best: 0, good: 0, inaccuracy: 0, mistake: 0, blunder: 0 }, moves: [] };
    if (turn.turn <= book) side.counts.book += 1;
    else {
      side.counts[turn.verdict] += 1;
      side.moves.push(moveAccuracy(turn.before, turn.after));
    }
    sides.set(turn.color, side);
  }
  return [...sides].map(([color, side]) => ({ color, accuracy: accuracy(side.moves), counts: side.counts }));
}

/** With more than two players: the score of each after their own turns, in the order they first move
 * (roadmap 32). Nobody's score says what another one's is, so each has a line of their own. */
export function standings(turns: readonly TurnAnalysis[]): { color: Color; points: { turn: number; score: number }[] }[] {
  const lines = new Map<Color, { turn: number; score: number }[]>();
  for (const turn of [...turns].sort((a, b) => a.turn - b.turn)) {
    const line = lines.get(turn.color) ?? [{ turn: turn.turn - 1, score: turn.before }];
    line.push({ turn: turn.turn, score: turn.after });
    lines.set(turn.color, line);
  }
  return [...lines].map(([color, points]) => ({ color, points }));
}

/** The score after each judged turn, seen by White; the start of the game comes first. */
export function advantage(turns: readonly TurnAnalysis[]): { turn: number; score: number }[] {
  const sorted = [...turns].sort((a, b) => a.turn - b.turn);
  const white = (color: Color, score: number): number => (color === 'White' ? score : -score);
  const first = sorted[0];
  return [
    ...(first?.turn === 1 ? [{ turn: 0, score: white(first.color, first.before) }] : []),
    ...sorted.map((turn) => ({ turn: turn.turn, score: white(turn.color, turn.after) })),
  ];
}
