// Moves as a handicap (roadmap 49, "chấp tiên"): the weaker side makes one to three moves of its own
// before the game begins, on its own half, without taking anything or giving check.
import type { Color, Move, PlayerView, PositionDef, VariantInfo } from '../../../../shared/protocol/index';
import { cellAt } from '../../shared/lib/logic';
import { positionOf as placed } from '../../shared/lib/prepare';
import type { StudyVariant } from '../../shared/lib/study';
import { positionOf } from '../study/StudyBoard';

/** What is kept in the settings beside the pieces of `handicaps.ts`. */
export const TEMPO_IDS = ['tempo*1', 'tempo*2', 'tempo*3'] as const;

/** How many moves the handicap `id` is; 0 when it is pieces, or nothing. */
export const tempoCount = (id: string): number => (TEMPO_IDS as readonly string[]).indexOf(id) + 1;

export interface Tempo {
  variant: StudyVariant;
  /** Who makes the moves. */
  receiver: Color;
  moves: readonly Move[];
}

/** The menu's name for the start of each of these games: a position is set out on a board. */
export const TEMPO_BOARD: Record<StudyVariant, string> = { xiangqi: 'xiangqi', standard: 'square-8' };

const move = (text: string): Move => ({
  from: { file: text.charCodeAt(0) - 97, rank: Number(text[1]) - 1 },
  to: { file: text.charCodeAt(2) - 97, rank: Number(text[3]) - 1 },
});

/** What a bot does with its moves: sound ways to begin, for White; each works cut short too. */
const USUAL: Record<StudyVariant, readonly (readonly Move[])[]> = {
  xiangqi: [
    ['h3e3', 'h1g3', 'i1h1'],
    ['b3e3', 'b1c3', 'h1g3'],
    ['c4c5', 'b1c3', 'h3e3'],
    ['g1e3', 'h1g3', 'c4c5'],
  ].map((line) => line.map(move)),
  standard: [
    ['e2e4', 'd2d4', 'g1f3'],
    ['d2d4', 'c2c4', 'b1c3'],
    ['e2e4', 'g1f3', 'b1c3'],
  ].map((line) => line.map(move)),
};

/** The same move for the other side: these boards start as a mirror image across the middle. */
export function acrossBoard(mv: Move, height: number): Move {
  const turn = <Place extends { rank: number }>(square: Place): Place => ({
    ...square,
    rank: height - 1 - square.rank,
  });
  return { ...mv, from: turn(mv.from), to: turn(mv.to) };
}

export const HEIGHT: Record<StudyVariant, number> = { xiangqi: 10, standard: 8 };

export function usualMoves(variant: StudyVariant, receiver: Color, count: number, seed: number): Move[] {
  const line = USUAL[variant][seed % USUAL[variant].length].slice(0, count);
  return receiver === 'White' ? line : line.map((mv) => acrossBoard(mv, HEIGHT[variant]));
}

/** The moves of `view` that may be made before the game: to an empty square of the own half. */
export function quietMoves(view: PlayerView, info: Pick<VariantInfo, 'height'>): Move[] {
  const own = (rank: number): boolean =>
    view.perspective === 'White' ? rank < info.height / 2 : rank >= info.height / 2;
  return view.legal_moves.filter(
    (mv) =>
      mv.promotion === undefined && mv.action === undefined && own(mv.to.rank) && cellAt(view, mv.to).type !== 'Piece',
  );
}

/** The same position with `color` to move. */
export function turnedFen(fen: string, color: Color): string {
  const fields = fen.split(' ');
  fields[1] = color === 'White' ? 'w' : 'b';
  // Nobody may take in passing what moved before the game.
  if (fields.length > 3) fields[3] = '-';
  return fields.join(' ');
}

/** The position after one more move of `receiver` from `fen`, with the same side to move again; 'check'
 * when the move gives check, which it may not. */
export async function oneMore(
  variant: StudyVariant,
  fen: string,
  mv: Move,
  receiver: Color,
): Promise<{ fen: string } | 'check' | { error: string }> {
  const after = await positionOf({ variant, fen, moves: [mv] });
  if (typeof after === 'string') return { error: after };
  if (after.study.view.in_check) return 'check';
  return { fen: turnedFen(after.study.fen, receiver) };
}

export async function firstFen(variant: StudyVariant, receiver: Color): Promise<{ fen: string } | { error: string }> {
  const start = await positionOf({ variant });
  return typeof start === 'string' ? { error: start } : { fen: turnedFen(start.study.fen, receiver) };
}

/** Where a game begins once the moves are made: White moves first, as always. */
export async function tempoStart({ variant, receiver, moves }: Tempo): Promise<PositionDef | { error: string }> {
  let at = await firstFen(variant, receiver);
  for (const mv of moves) {
    if ('error' in at) return at;
    const next = await oneMore(variant, at.fen, mv, receiver);
    if (next === 'check') return { error: 'check' };
    at = next;
  }
  if ('error' in at) return at;
  const last = await positionOf({ variant, fen: at.fen });
  return typeof last === 'string' ? { error: last } : placed(last.study.view.cells, last.info.width, 'White');
}
