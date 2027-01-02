// Trying one's own mistakes again (roadmap 45), after the analysis of a game: which turns they are,
// and whether another move is good enough.
import type { Color, Move, MoveRecord, TurnAnalysis } from '../../../../shared/protocol/index';
import { recordText } from '../../shared/lib/logic';

export interface Mistake {
  /** Its place in the move list, 1 for the first turn: it is tried from the position before it. */
  turn: number;
  color: Color;
  /** What was played, and what the engine prefers. */
  played: string;
  best: Move;
  bestText: string;
  /** What the position was worth to that side, in centipawns. */
  before: number;
}

/** The mistakes and blunders of `side` (of everybody for null) with something better to find. */
export function mistakesOf(
  turns: readonly TurnAnalysis[],
  moves: readonly MoveRecord[],
  side: Color | null,
  traditional = false,
): Mistake[] {
  return [...turns]
    .sort((a, b) => a.turn - b.turn)
    .flatMap((turn): Mistake[] => {
      const wrong = turn.verdict === 'mistake' || turn.verdict === 'blunder';
      if (!wrong || !turn.best_move || !turn.best || (side !== null && turn.color !== side)) return [];
      return [
        {
          turn: turn.turn,
          color: turn.color,
          played: recordText(moves[turn.turn - 1], traditional),
          best: turn.best_move,
          bestText: recordText({ notation: turn.best, traditional: turn.best_traditional }, traditional),
          before: turn.before,
        },
      ];
    });
}

/** What a move may cost and still be called good, in centipawns. */
const CLOSE = 60;

/** Whether a move that leaves `after` is about as good as the best one there was. */
export function asGood(before: number, after: number): boolean {
  return after >= before - CLOSE;
}

export type RetryState = 'find' | 'checking' | 'best' | 'good' | 'wrong' | 'shown';
