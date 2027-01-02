// The clocks as the screen shows them, and the time controls a player can pick. The host keeps the
// time and decides who has run out; here it is only counted down from what the host said last.
import type { ClockView, Color, TimeControl } from '../../../../shared/protocol/index';
import { colorIndex } from './logic';

/** What one side's clock shows. */
export interface ClockFace {
  left: number;
  /** With byoyomi: the periods left after the one it is in, or after the main time. */
  periods: number;
  /** The main time is used up. */
  overtime: boolean;
  /** The clock of a turn has not begun to run yet: this much is left of the delay. */
  delay: number;
}

/** One side's clock, `elapsedMs` after the snapshot was taken. Counts as `Clock::after` in Rust does. */
export function clockFace(clock: ClockView, color: Color, elapsedMs: number): ClockFace {
  const { byoyomi_ms: period = 0, periods: all = 0 } = clock.control;
  const base = clock.left_ms[colorIndex(color)] ?? 0;
  const kept = clock.periods?.[colorIndex(color)] ?? 0;
  const runs = clock.running === color && !clock.paused;
  const waited = runs ? Math.max(0, elapsedMs - (clock.waits_ms ?? 0)) : 0;
  const delay = runs ? Math.max(0, (clock.delay_ms ?? 0) - waited) : 0;
  const left = base - (runs ? Math.max(0, waited - (clock.delay_ms ?? 0)) : 0);
  if (left > 0 || kept === 0 || period === 0)
    return { left: Math.max(0, left), periods: kept, overtime: kept < all, delay };
  const over = -left;
  const gone = Math.floor(over / period);
  if (gone >= kept) return { left: 0, periods: 0, overtime: true, delay };
  return { left: period - (over % period), periods: kept - gone - 1, overtime: true, delay };
}

/** Time left on one side's clock, in the period it is in. */
export function clockLeft(clock: ClockView, color: Color, elapsedMs: number): number {
  return clockFace(clock, color, elapsedMs).left;
}

/** Everything one side has left, the periods of byoyomi included: at zero it has lost on time. */
export function clockTotal(clock: ClockView, color: Color, elapsedMs: number): number {
  const face = clockFace(clock, color, elapsedMs);
  return face.left + face.periods * (clock.control.byoyomi_ms ?? 0);
}

/** The clock of `color` stands still, waiting for the player's connection to come back (roadmap 35). */
export function clockWaits(clock: ClockView, color: Color, elapsedMs: number): boolean {
  return clock.running === color && (clock.waits_ms ?? 0) > elapsedMs;
}

/** "5:00", "1:02:03"; under 20 seconds with tenths, "0:09.3", like a chess clock. */
export function formatClock(ms: number): string {
  const left = Math.max(0, ms);
  if (left < 20_000) {
    const tenths = Math.floor(left / 100);
    return `0:${String(Math.floor(tenths / 10)).padStart(2, '0')}.${tenths % 10}`;
  }
  const seconds = Math.ceil(left / 1000);
  const hours = Math.floor(seconds / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  const rest = String(seconds % 60).padStart(2, '0');
  return hours > 0 ? `${hours}:${String(minutes).padStart(2, '0')}:${rest}` : `${minutes}:${rest}`;
}

// ---------- the time controls to choose from ----------

/** What a clock does besides running down: it gets seconds added, waits, or has periods. */
export type ClockKind = 'increment' | 'delay' | 'byoyomi';

/** A time control as it is written in the settings: "5+3" (seconds added), "5+d3" (a delay) or
 * "10+b30x5" (five periods of 30 seconds). */
export interface ClockChoice {
  kind: ClockKind;
  minutes: number;
  /** Added, waited, or in one period. */
  seconds: number;
  /** Of byoyomi, else 0. */
  periods: number;
}

/** The time controls offered, as on most sites. Any other one can be typed in. */
export const TIME_CONTROLS: readonly string[] = [
  '1+0',
  '1+1',
  '2+1',
  '3+0',
  '3+2',
  '5+0',
  '5+3',
  '10+0',
  '10+5',
  '15+10',
  '30+0',
  '60+30',
];
/** With a delay, as at American tournaments. */
export const DELAY_CONTROLS: readonly string[] = ['5+d3', '10+d5', '25+d5', '60+d10'];
/** With byoyomi, as Go and shogi are played. */
export const BYOYOMI_CONTROLS: readonly string[] = ['0+b30x3', '5+b30x3', '10+b30x5', '15+b60x1', '30+b60x3'];

/** The most the host allows: three hours, a minute a move, ten periods of ten minutes. */
export const MAX_MINUTES = 180;
export const MAX_INCREMENT = 60;
export const MIN_PERIOD = 5;
export const MAX_PERIOD = 600;
export const MAX_PERIODS = 10;

/** What a clock may be set to, by kind: [least, most]. */
export const CLOCK_LIMITS: Readonly<
  Record<ClockKind, { minutes: [number, number]; seconds: [number, number]; periods: [number, number] }>
> = {
  increment: { minutes: [1, MAX_MINUTES], seconds: [0, MAX_INCREMENT], periods: [0, 0] },
  delay: { minutes: [1, MAX_MINUTES], seconds: [1, MAX_INCREMENT], periods: [0, 0] },
  byoyomi: { minutes: [0, MAX_MINUTES], seconds: [MIN_PERIOD, MAX_PERIOD], periods: [1, MAX_PERIODS] },
};

export type ClockGroup = 'bullet' | 'blitz' | 'rapid' | 'classical';

/** Bullet, blitz, rapid or classical, by the time a player has for forty moves. */
export function clockGroup(option: Pick<ClockChoice, 'minutes' | 'seconds'>): ClockGroup {
  const seconds = option.minutes * 60 + option.seconds * 40;
  return seconds < 180 ? 'bullet' : seconds < 600 ? 'blitz' : seconds < 1800 ? 'rapid' : 'classical';
}

/** The id of a choice, as `parseClock` reads it. */
export function clockId(choice: ClockChoice): string {
  const { kind, minutes, seconds, periods } = choice;
  if (kind === 'byoyomi') return `${minutes}+b${seconds}x${periods}`;
  return `${minutes}+${kind === 'delay' ? 'd' : ''}${seconds}`;
}

const within = (value: number, [least, most]: readonly [number, number]): boolean => value >= least && value <= most;

/** The parts of a time control; null for "none" and for what the host would refuse. */
export function parseClock(id: string): ClockChoice | null {
  const match = /^(\d{1,3})\+(d?)(\d{1,2})$/.exec(id);
  const periods = /^(\d{1,3})\+b(\d{1,3})x(\d{1,2})$/.exec(id);
  let choice: ClockChoice;
  if (match)
    choice = {
      kind: match[2] ? 'delay' : 'increment',
      minutes: Number(match[1]),
      seconds: Number(match[3]),
      periods: 0,
    };
  else if (periods)
    choice = { kind: 'byoyomi', minutes: Number(periods[1]), seconds: Number(periods[2]), periods: Number(periods[3]) };
  else return null;
  const limits = CLOCK_LIMITS[choice.kind];
  const fits =
    within(choice.minutes, limits.minutes) &&
    within(choice.seconds, limits.seconds) &&
    within(choice.periods, limits.periods);
  return fits ? choice : null;
}

/** `choice` with one part changed and every part within what its kind allows. */
export function changeClock(choice: ClockChoice, patch: Partial<ClockChoice>): ClockChoice {
  const next = { ...choice, ...patch };
  const limits = CLOCK_LIMITS[next.kind];
  // Another kind starts from seconds that make sense for it.
  if (patch.kind && patch.kind !== choice.kind) {
    next.seconds = { increment: 5, delay: 5, byoyomi: 30 }[patch.kind];
    next.periods = patch.kind === 'byoyomi' ? 3 : 0;
  }
  const clamp = (value: number, [least, most]: readonly [number, number]): number =>
    Math.min(most, Math.max(least, Math.round(value) || least));
  return {
    kind: next.kind,
    minutes: clamp(next.minutes, limits.minutes),
    seconds: clamp(next.seconds, limits.seconds),
    periods: clamp(next.periods, limits.periods),
  };
}

/** The time control of a setting; undefined for "none" or anything that is not one. */
export function timeControl(id: string): TimeControl | undefined {
  const clock = parseClock(id);
  if (!clock) return undefined;
  const seconds = clock.seconds * 1000;
  const control: TimeControl = {
    initial_ms: clock.minutes * 60_000,
    increment_ms: clock.kind === 'increment' ? seconds : 0,
  };
  if (clock.kind === 'delay') control.delay_ms = seconds;
  if (clock.kind === 'byoyomi') return { ...control, byoyomi_ms: seconds, periods: clock.periods };
  return control;
}

// ---------- one side with less time ----------

/** Who starts with less time, and with which part of it: "me-2" is half the time for the player. */
export const TIME_ODDS = ['even', 'me-2', 'me-4', 'them-2', 'them-4'] as const;
export type TimeOddsChoice = (typeof TIME_ODDS)[number];

/** The parts of a choice of odds; null when both have the same time. */
export function parseOdds(odds: string): { side: 'me' | 'them'; part: number } | null {
  const match = /^(me|them)-(\d+)$/.exec(odds);
  return match && (TIME_ODDS as readonly string[]).includes(odds)
    ? { side: match[1] as 'me' | 'them', part: Number(match[2]) }
    : null;
}

/** `control` with less time for one side. Not when there is no main time to take from. */
export function withOdds(control: TimeControl, odds: string, me: Color, them: Color): TimeControl {
  const parts = parseOdds(odds);
  const initial = parts ? partOfTime(control, parts.part) : undefined;
  if (!parts || initial === undefined) return control;
  return { ...control, odds: { color: parts.side === 'me' ? me : them, initial_ms: initial } };
}

/** The parts of the time that who gives time in a room may start with (roadmap 46). */
export const ROOM_TIME_PARTS: readonly number[] = [1, 2, 4];

/** One `part`th of the main time of `control`; undefined when that is all of it, or when there is none. */
export function partOfTime(control: TimeControl, part: number): number | undefined {
  if (part <= 1 || control.initial_ms === 0) return undefined;
  // The host wants ten seconds at least.
  return Math.max(10_000, Math.round(control.initial_ms / part));
}
