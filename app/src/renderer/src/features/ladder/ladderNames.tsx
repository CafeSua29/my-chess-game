// How players, ratings, kinds of chess and seasons are written on the page of ratings.
import { type PlayerRef, type Standing, PROVISIONAL_RD, TEMPOS, seasonSpan } from '../../../../shared/ladder';
import { strings } from '../../shared/i18n/strings';

/** "1234", or "1234?" while it is unsure. */
export function ratingText({ rating, rd }: Pick<Standing, 'rating' | 'rd'>): string {
  return `${rating}${rd > PROVISIONAL_RD ? '?' : ''}`;
}

/** The kind of chess of a ladder, in words. */
export const ladderName = (id: string): string => strings.ladderNames[id] ?? id;

export function tempoName(id: string): string {
  const clock = TEMPOS.find((entry) => entry.id === id)?.clock;
  return clock ? strings.ladderTempo(clock.initial_ms / 60_000, clock.increment_ms / 1000) : id;
}

/** "Mùa 4/2026" for "2026-4". */
export function seasonName(season: string): string {
  const [year, quarter] = season.split('-');
  return strings.seasonName(Number(quarter), Number(year));
}

/** Days until `season` ends, the one that has begun counted: 1 on its last day. */
export function seasonDaysLeft(season: string, now: number): number {
  const span = seasonSpan(season);
  return span ? Math.max(0, Math.ceil((span.end - now) / (24 * 3600 * 1000))) : 0;
}

export function PlayerName({ player }: { player: PlayerRef }) {
  return (
    <span className="player-ref">
      {player.name}
      <small>#{player.tag}</small>
    </span>
  );
}
