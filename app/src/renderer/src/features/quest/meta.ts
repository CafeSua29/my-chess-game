// What lasts from one run to the next (roadmap 60): the shards runs leave behind, the perks bought
// with them, the levels opened in each mode, the missions of the day and the list of past runs.
// Like the records it is kept on this computer; the host only checks that a level and a perk exist.
import type { QuestCurse, QuestGoal, QuestMission, QuestPerk, QuestView } from '../../../../shared/protocol/index';
import { runKey } from './quest';

/** How many runs the list of past runs keeps. */
export const HISTORY = 30;
/** How many missions a day has. */
export const MISSIONS_A_DAY = 3;

/** A run that ended. */
export interface RunEntry {
  /** The day it ended, as `2027-01-04`. */
  date: string;
  mode: string;
  warband: string;
  endless: boolean;
  level: number;
  won: boolean;
  score: number;
  steps: number;
  battles: number;
  elites: number;
  bosses: number;
}

export interface QuestMeta {
  shards: number;
  /** The perks bought: every one of them goes along. */
  perks: string[];
  /** By mode: the highest level that may be chosen. */
  levels: Record<string, number>;
  /** The runs that ended, the latest first. */
  history: RunEntry[];
  /** The run counted last (`runKey`), so that looking at its end twice counts it once. */
  last: string;
  /** What the run counted last was paid, by `mode/warband/seed`: a run that goes on after its win
   * is paid the difference when it ends again. */
  paid: { run: string; shards: number };
  /** The missions whose shards were taken on `date`. */
  day: { date: string; claimed: string[] };
}

const KEY = 'fog-chess.quest-meta';
const NO_META: QuestMeta = {
  shards: 0,
  perks: [],
  levels: {},
  history: [],
  last: '',
  paid: { run: '', shards: 0 },
  day: { date: '', claimed: [] },
};

/** The day of `now` on this computer, as `2027-01-04`. */
export function dayOf(now: Date): string {
  const two = (value: number): string => String(value).padStart(2, '0');
  return `${now.getFullYear()}-${two(now.getMonth() + 1)}-${two(now.getDate())}`;
}

/** The ISO week of `now` on this computer: the year of its Thursday, and the week in it. */
function isoWeek(now: Date): { year: number; week: number } {
  const day = new Date(now.getFullYear(), now.getMonth(), now.getDate());
  // Monday is 0: the Thursday of the week decides which year the week belongs to.
  const weekday = (day.getDay() + 6) % 7;
  day.setDate(day.getDate() - weekday + 3);
  const year = day.getFullYear();
  const first = new Date(year, 0, 4);
  const firstWeekday = (first.getDay() + 6) % 7;
  first.setDate(first.getDate() - firstWeekday + 3);
  const week = 1 + Math.round((day.getTime() - first.getTime()) / (7 * 24 * 3600 * 1000));
  return { year, week };
}

/** The seed of the weekly run: the same run for everybody from Monday to Sunday. */
export function weeklySeed(now: Date): number {
  const { year, week } = isoWeek(now);
  return year * 100 + week;
}

/** The week a weekly seed stands for, as `2027-W01`; null for a number that is no week. */
export function weeklyName(seed: number): string | null {
  const year = Math.floor(seed / 100);
  const week = seed % 100;
  if (year < 2000 || year > 9999 || week < 1 || week > 53) return null;
  return `${year}-W${String(week).padStart(2, '0')}`;
}

const whole = (value: unknown): number =>
  typeof value === 'number' && Number.isFinite(value) && value >= 0 ? Math.floor(value) : 0;
const text = (value: unknown): string => (typeof value === 'string' ? value : '');
const texts = (value: unknown): string[] =>
  Array.isArray(value) ? value.filter((entry): entry is string => typeof entry === 'string') : [];
const fields = (value: unknown): Record<string, unknown> =>
  typeof value === 'object' && value !== null ? (value as Record<string, unknown>) : {};

/** Reads what was kept; anything that is not what it should be is left out. */
export function readMeta(raw: string | null): QuestMeta {
  if (!raw) return NO_META;
  try {
    const kept = fields(JSON.parse(raw) as unknown);
    const levels: Record<string, number> = {};
    for (const [mode, level] of Object.entries(fields(kept.levels))) levels[mode] = whole(level);
    const history = (Array.isArray(kept.history) ? kept.history : []).slice(0, HISTORY).map((entry): RunEntry => {
      const run = fields(entry);
      return {
        date: text(run.date),
        mode: text(run.mode),
        warband: text(run.warband),
        endless: run.endless === true,
        level: whole(run.level),
        won: run.won === true,
        score: whole(run.score),
        steps: whole(run.steps),
        battles: whole(run.battles),
        elites: whole(run.elites),
        bosses: whole(run.bosses),
      };
    });
    const paid = fields(kept.paid);
    const day = fields(kept.day);
    return {
      shards: whole(kept.shards),
      perks: [...new Set(texts(kept.perks))],
      levels,
      history,
      last: text(kept.last),
      paid: { run: text(paid.run), shards: whole(paid.shards) },
      day: { date: text(day.date), claimed: texts(day.claimed) },
    };
  } catch {
    return NO_META;
  }
}

export function loadMeta(): QuestMeta {
  try {
    return readMeta(localStorage.getItem(KEY));
  } catch {
    return NO_META;
  }
}

export function saveMeta(meta: QuestMeta): void {
  try {
    localStorage.setItem(KEY, JSON.stringify(meta));
  } catch {
    // A full or closed storage only loses what was gained.
  }
}

/**
 * `meta` with a finished run counted: its shards, its line in the list, and, when it was won in a
 * mode with levels (`highest` of them), the next level of that mode. Unchanged when the run was
 * counted already or is not over.
 */
export function withEnded(meta: QuestMeta, quest: QuestView, highest: number, now: Date): QuestMeta {
  if (quest.stage.at !== 'over') return meta;
  const key = runKey(quest);
  if (meta.last === key) return meta;
  const run = `${quest.mode}/${quest.warband}/${quest.seed}`;
  const before = meta.paid.run === run ? meta.paid.shards : 0;
  const entry: RunEntry = {
    date: dayOf(now),
    mode: quest.mode,
    warband: quest.warband,
    endless: quest.endless,
    level: quest.level,
    won: quest.stage.won,
    score: quest.score,
    steps: quest.stats.steps,
    battles: quest.stats.battles,
    elites: quest.stats.elites,
    bosses: quest.stats.bosses,
  };
  const opened = quest.stage.won ? Math.min(quest.level + 1, highest) : 0;
  return {
    ...meta,
    shards: meta.shards + Math.max(0, quest.shards - before),
    levels: { ...meta.levels, [quest.mode]: Math.max(meta.levels[quest.mode] ?? 0, opened) },
    history: [entry, ...meta.history].slice(0, HISTORY),
    last: key,
    paid: { run, shards: Math.max(before, quest.shards) },
  };
}

/** The highest level of `mode` that may be chosen. */
export function openLevel(meta: QuestMeta, mode: string): number {
  return meta.levels[mode] ?? 0;
}

/** The percent the first `level` curses add to the score. */
export function heatOf(curses: readonly QuestCurse[], level: number): number {
  return curses.slice(0, level).reduce((sum, curse) => sum + curse.heat, 0);
}

/** `meta` with `perk` bought; unchanged when it is owned or costs more than there is. */
export function withPerk(meta: QuestMeta, perk: QuestPerk): QuestMeta {
  if (meta.perks.includes(perk.entry.id) || meta.shards < perk.cost) return meta;
  return { ...meta, shards: meta.shards - perk.cost, perks: [...meta.perks, perk.entry.id] };
}

/** The perks of `meta` the game still has: what a run is begun with. */
export function perksBrought(meta: QuestMeta, perks: readonly QuestPerk[]): string[] {
  return perks.map((perk) => perk.entry.id).filter((id) => meta.perks.includes(id));
}

/** A number out of a text, the same on every computer. */
function hash(value: string): number {
  let sum = 2166136261;
  for (let at = 0; at < value.length; at += 1) {
    sum ^= value.charCodeAt(at);
    sum = Math.imul(sum, 16777619);
  }
  return sum >>> 0;
}

/** The missions of `date`: the same ones all day, others the day after. */
export function missionsOf(missions: readonly QuestMission[], date: string): QuestMission[] {
  return [...missions]
    .sort((a, b) => hash(`${date}/${a.entry.id}`) - hash(`${date}/${b.entry.id}`))
    .slice(0, MISSIONS_A_DAY);
}

/** How far `runs` are towards `goal`, at most what it asks. */
export function missionDone(goal: QuestGoal, runs: readonly RunEntry[]): number {
  const sum = (of: (run: RunEntry) => number): number => runs.reduce((total, run) => total + of(run), 0);
  const done = ((): number => {
    switch (goal.kind) {
      case 'battles':
        return sum((run) => run.battles);
      case 'elites':
        return sum((run) => run.elites);
      case 'bosses':
        return sum((run) => run.bosses);
      case 'steps':
        return sum((run) => run.steps);
      case 'runs':
        return runs.length;
      case 'wins':
        return runs.filter((run) => run.won).length;
      case 'score':
        return Math.max(0, ...runs.map((run) => run.score));
    }
  })();
  return Math.min(done, goal.count);
}

/** The runs that ended on `date`. */
export function runsOn(meta: QuestMeta, date: string): RunEntry[] {
  return meta.history.filter((run) => run.date === date);
}

/** The shards of `mission` were taken on `date`. */
export function isClaimed(meta: QuestMeta, mission: QuestMission, date: string): boolean {
  return meta.day.date === date && meta.day.claimed.includes(mission.entry.id);
}

/** `meta` with the shards of `mission` taken; unchanged when it is not done or was taken already. */
export function withClaim(meta: QuestMeta, mission: QuestMission, date: string): QuestMeta {
  if (isClaimed(meta, mission, date) || missionDone(mission.goal, runsOn(meta, date)) < mission.goal.count) {
    return meta;
  }
  const claimed = meta.day.date === date ? meta.day.claimed : [];
  return {
    ...meta,
    shards: meta.shards + mission.shards,
    day: { date, claimed: [...claimed, mission.entry.id] },
  };
}
