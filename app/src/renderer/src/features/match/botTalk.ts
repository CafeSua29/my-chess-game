// What a bot says during a game (roadmap 65). It talks about what the player was told and nothing
// else: a move the fog hides has no notation, and the bot keeps quiet about it.
import type { Color, MoveRecord, Outcome } from '../../../../shared/protocol/index';

export type BotEvent = 'greet' | 'check' | 'checked' | 'take' | 'taken' | 'won' | 'lost' | 'drawn';

const takes = (record: MoveRecord | undefined): boolean => record?.notation?.includes('x') ?? false;

/** What has just happened that `bot` has a word for; null for the rest of the game. */
export function botEvent(moves: readonly MoveRecord[], outcome: Outcome | undefined, bot: Color): BotEvent | null {
  if (outcome) {
    if (outcome.type === 'Draw') return 'drawn';
    return outcome.winner === bot ? 'won' : 'lost';
  }
  const last = moves.at(-1);
  if (!last) return 'greet';
  if (!last.notation) return null;
  const own = last.color === bot;
  if (last.notation.endsWith('+')) return own ? 'check' : 'checked';
  // Captures come in runs: only the first of an exchange is remarked on.
  if (takes(last) && !takes(moves.at(-2))) return own ? 'take' : 'taken';
  return null;
}

/** One of `lines`, another as the game goes on, so that the bot does not say the same thing twice running. */
export function pickLine(lines: readonly string[], turn: number): string {
  return lines[turn % lines.length];
}
