// What a rating at puzzles or endings is called (roadmap 49): a name says more than a number.

/** Where each rank begins, the lowest first; the names are `strings.rankNames`. */
export const RANKS = [
  ['beginner', 0],
  ['pupil', 900],
  ['club', 1100],
  ['strong', 1300],
  ['expert', 1500],
  ['candidate', 1700],
  ['master', 1900],
  ['grandmaster', 2150],
] as const;
export type Rank = (typeof RANKS)[number][0];

/** The rank of `rating`, and the rating the next one begins at; null at the top. */
export function rankOf(rating: number): { rank: Rank; next: number | null } {
  const above = RANKS.findIndex(([, from]) => from > rating);
  if (above < 0) return { rank: RANKS[RANKS.length - 1][0], next: null };
  return { rank: RANKS[Math.max(0, above - 1)][0], next: RANKS[above][1] };
}
