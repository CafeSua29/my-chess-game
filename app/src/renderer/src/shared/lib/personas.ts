// The bots as characters (roadmap 28): each level of a bot has a picture and, in `clubStrings.ts`,
// a name. What a bot is and how strong it plays is still said beside them.
import { LEVEL_COUNT, levelRating } from './logic';

/** Emblems of `PieceArt.tsx`, by bot and level. */
const FACES: Readonly<Record<string, readonly string[]>> = {
  alphabeta: ['frog', 'squirrel', 'cat', 'helmet_plume', 'wizard', 'dragon'],
  fsf: ['crab', 'bat', 'lion', 'golem', 'kraken', 'hydra'],
  pikafish: ['bird', 'snake', 'bull', 'griffon', 'totem', 'pegasus'],
  stockfish: ['shell', 'horse_moon', 'zebra', 'unicorn', 'winged_helm', 'crown'],
  greedy: ['pirate'],
  random: ['jester'],
};

/** The emblem of a bot; a bot without a character of its own has none. */
export function personaIcon(bot: string, level: number | undefined): string | null {
  const faces = FACES[bot];
  if (!faces) return null;
  return faces.length === 1 ? faces[0] : (faces[(level ?? 1) - 1] ?? null);
}

/** Bots without levels, guessed from their games against the lowest level (`docs/rules/bots.md`). */
const PLAIN_RATING: Readonly<Record<string, number>> = { random: 200, greedy: 600 };

/** The rating of an opponent for the statistics; null for the level above all levels, which is
 * nobody's equal, and for a bot nothing is known about. */
export function opponentRating(bot: string, level: number | undefined, fog = false): number | null {
  if (level !== undefined && level > LEVEL_COUNT) return null;
  return PLAIN_RATING[bot] ?? (level === undefined ? null : levelRating(bot, level, fog));
}
