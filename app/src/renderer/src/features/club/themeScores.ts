// The puzzle report (roadmap 65): what the rated puzzles met so far say about each theme.
import type { PuzzleRecord } from '../../shared/lib/progress';

/** A theme says something about the player once it was met this often. */
export const TELLING_TRIES = 3;

export interface ThemeScore {
  theme: string;
  solved: number;
  tried: number;
  /** Solved at the first try, in percent. */
  rate: number;
}

/** Every theme met, the weakest first; of two as weak the one met more often. */
export function themeScores(themes: PuzzleRecord['themes']): ThemeScore[] {
  return Object.entries(themes)
    .map(([theme, { solved, failed }]) => ({ theme, solved, tried: solved + failed }))
    .filter((score) => score.tried > 0)
    .map((score) => ({ ...score, rate: Math.round((score.solved / score.tried) * 100) }))
    .sort((a, b) => a.rate - b.rate || b.tried - a.tried || a.theme.localeCompare(b.theme));
}

/** The theme to train: the weakest one that was met often enough and still goes wrong. */
export function weakestTheme(scores: readonly ThemeScore[]): string | null {
  return scores.find((score) => score.tried >= TELLING_TRIES && score.rate < 100)?.theme ?? null;
}
