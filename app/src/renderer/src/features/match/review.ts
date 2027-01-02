// The review of a game (roadmap 28), worked out from what the host says of each turn
// (`AnalyzeGame`): how accurate each side was, and who was ahead when.
import type { Color, Phase, TurnAnalysis } from '../../../../shared/protocol/index';
import { turnKind } from '../../shared/lib/logic';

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
export const REVIEW_KINDS = [
  'brilliant',
  'great',
  'book',
  'best',
  'good',
  'inaccuracy',
  'mistake',
  'miss',
  'blunder',
] as const;
export type ReviewKind = (typeof REVIEW_KINDS)[number];

/** The kinds that are only listed when a side has one (roadmap 65). */
export const RARE_KINDS: ReadonlySet<ReviewKind> = new Set(['brilliant', 'great', 'miss']);

/** The parts of a game, in the order they come. */
export const PHASES = ['opening', 'middlegame', 'endgame'] as const satisfies readonly Phase[];

export interface SideReview {
  color: Color;
  /** In percent; null while none of its moves has been judged. */
  accuracy: number | null;
  /** The same for each part of the game. */
  phases: Record<Phase, number | null>;
  counts: Record<ReviewKind, number>;
}

/** What the review calls a turn; the first `book` turns followed a known opening. */
export function reviewKind(turn: TurnAnalysis, book: number): ReviewKind {
  return turn.turn <= book ? 'book' : turnKind(turn);
}

/** What the analysis found for each side, in the order they first move. `book` turns opened the
 * game as a known opening does: they are not judged. */
export function reviewSides(turns: readonly TurnAnalysis[], book: number): SideReview[] {
  const sides = new Map<Color, { counts: SideReview['counts']; moves: Record<Phase, number[]> }>();
  for (const turn of [...turns].sort((a, b) => a.turn - b.turn)) {
    const side = sides.get(turn.color) ?? {
      counts: {
        brilliant: 0,
        great: 0,
        book: 0,
        best: 0,
        good: 0,
        inaccuracy: 0,
        mistake: 0,
        miss: 0,
        blunder: 0,
      },
      moves: { opening: [], middlegame: [], endgame: [] },
    };
    const kind = reviewKind(turn, book);
    side.counts[kind] += 1;
    if (kind !== 'book') side.moves[turn.phase].push(moveAccuracy(turn.before, turn.after));
    sides.set(turn.color, side);
  }
  return [...sides].map(([color, { counts, moves }]) => ({
    color,
    accuracy: accuracy(PHASES.flatMap((phase) => moves[phase])),
    phases: {
      opening: accuracy(moves.opening),
      middlegame: accuracy(moves.middlegame),
      endgame: accuracy(moves.endgame),
    },
    counts,
  }));
}

/** The kinds of turns worth going back to (roadmap 65). */
const KEY_KINDS: ReadonlySet<ReviewKind> = new Set(['brilliant', 'great', 'miss', 'mistake', 'blunder']);

/** The nearest turn worth going back to after turn `from`, or before it; null when there is none. */
export function keyTurn(turns: readonly TurnAnalysis[], book: number, from: number, forward: boolean): number | null {
  const keys = turns
    .filter((turn) => KEY_KINDS.has(reviewKind(turn, book)))
    .map((turn) => turn.turn)
    .filter((turn) => (forward ? turn > from : turn < from));
  if (keys.length === 0) return null;
  return forward ? Math.min(...keys) : Math.max(...keys);
}

/** With more than two players: the score of each after their own turns, in the order they first move
 * (roadmap 32). Nobody's score says what another one's is, so each has a line of their own. */
export function standings(
  turns: readonly TurnAnalysis[],
): { color: Color; points: { turn: number; score: number }[] }[] {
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
