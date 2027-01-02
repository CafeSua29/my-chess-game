import { describe, expect, it } from 'vitest';
import type { QuestCurse, QuestMission, QuestPerk, QuestView } from '../../../../shared/protocol/index';
import {
  HISTORY,
  MISSIONS_A_DAY,
  type QuestMeta,
  type RunEntry,
  dayOf,
  heatOf,
  isClaimed,
  missionDone,
  missionsOf,
  openLevel,
  perksBrought,
  readMeta,
  runsOn,
  weeklyName,
  weeklySeed,
  withClaim,
  withEnded,
  withPerk,
} from './meta';

const NOTHING = readMeta(null);
const DAY = new Date(2027, 0, 4, 15);

const over = (won: boolean, changes: Partial<QuestView> = {}): QuestView =>
  ({
    mode: 'tower',
    warband: 'guard',
    seed: 7,
    endless: false,
    level: 0,
    score: 640,
    shards: 64,
    stats: { battles: 6, elites: 2, bosses: 1, steps: 9, lost: 2, gold: 90 },
    stage: { at: 'over', won, continues: false },
    ...changes,
  }) as unknown as QuestView;

const entry = (id: string) => ({ id, name: id, name_en: id, description: '', description_en: '', icon: '' });
const perk = (id: string, cost: number): QuestPerk => ({ entry: entry(id), cost });
const mission = (id: string, goal: QuestMission['goal'], shards = 20): QuestMission => ({
  entry: entry(id),
  goal,
  shards,
});
const ran = (changes: Partial<RunEntry> = {}): RunEntry => ({
  date: '2027-01-04',
  mode: 'tower',
  warband: 'guard',
  endless: false,
  level: 0,
  won: false,
  score: 100,
  steps: 4,
  battles: 3,
  elites: 1,
  bosses: 0,
  ...changes,
});

describe('the calendar of the runs', () => {
  it('names a day', () => {
    expect(dayOf(DAY)).toBe('2027-01-04');
    expect(dayOf(new Date(2026, 11, 9))).toBe('2026-12-09');
  });

  it('gives a week one seed from Monday to Sunday', () => {
    // 4 January is always in week 1; in 2027 it is a Monday.
    expect(weeklySeed(new Date(2027, 0, 4))).toBe(202701);
    expect(weeklySeed(new Date(2027, 0, 10, 23))).toBe(202701);
    expect(weeklySeed(new Date(2027, 0, 11))).toBe(202702);
    // The first days of January belong to the last week of the year before.
    expect(weeklySeed(new Date(2027, 0, 1))).toBe(202653);
    expect(weeklySeed(new Date(2026, 11, 28))).toBe(202653);
    expect(weeklySeed(new Date(2025, 11, 29))).toBe(202601);
    expect(weeklySeed(new Date(2026, 5, 15))).toBe(202625);
    expect(weeklyName(202701)).toBe('2027-W01');
    expect(weeklyName(7)).toBeNull();
  });
});

describe('what lasts from run to run', () => {
  it('reads nothing as nothing, and leaves out what is not right', () => {
    expect(readMeta('not json')).toEqual(NOTHING);
    expect(readMeta('7')).toEqual(NOTHING);
    const read = readMeta(
      JSON.stringify({
        shards: 12.7,
        perks: ['nest_egg', 3, 'nest_egg'],
        levels: { tower: 2, sprint: 'x' },
        history: [{ mode: 'tower', won: true, score: 50 }, 'junk'],
        last: 5,
        day: { date: '2027-01-04', claimed: ['a', null] },
      }),
    );
    expect(read.shards).toBe(12);
    expect(read.perks).toEqual(['nest_egg']);
    expect(read.levels).toEqual({ tower: 2, sprint: 0 });
    expect(read.history).toHaveLength(2);
    expect(read.history[0]).toMatchObject({ mode: 'tower', won: true, score: 50, battles: 0 });
    expect(read.last).toBe('');
    expect(read.paid).toEqual({ run: '', shards: 0 });
    expect(read.day).toEqual({ date: '2027-01-04', claimed: ['a'] });
    expect(readMeta(JSON.stringify(read))).toEqual(read);
  });

  it('counts a run that ended once', () => {
    expect(withEnded(NOTHING, over(false, { stage: { at: 'path' } } as Partial<QuestView>), 10, DAY)).toBe(NOTHING);
    const lost = withEnded(NOTHING, over(false), 10, DAY);
    expect(lost.shards).toBe(64);
    expect(lost.history).toHaveLength(1);
    expect(lost.history[0]).toMatchObject({ date: '2027-01-04', mode: 'tower', won: false, score: 640, bosses: 1 });
    expect(openLevel(lost, 'tower')).toBe(0);
    expect(withEnded(lost, over(false), 10, DAY)).toBe(lost);
  });

  it('opens the next level of the mode that was won, up to the highest', () => {
    const first = withEnded(NOTHING, over(true), 10, DAY);
    expect(openLevel(first, 'tower')).toBe(1);
    expect(openLevel(first, 'sprint')).toBe(0);
    // Winning a lower level again opens nothing more.
    const again = withEnded(first, over(true, { seed: 8 }), 10, DAY);
    expect(openLevel(again, 'tower')).toBe(1);
    const second = withEnded(again, over(true, { seed: 9, level: 1 }), 10, DAY);
    expect(openLevel(second, 'tower')).toBe(2);
    expect(openLevel(withEnded(NOTHING, over(true, { level: 10 }), 10, DAY), 'tower')).toBe(10);
    // A mode of the calendar has no levels.
    expect(openLevel(withEnded(NOTHING, over(true, { mode: 'daily' }), 0, DAY), 'daily')).toBe(0);
  });

  it('pays a run that goes on after its win the difference', () => {
    const won = withEnded(NOTHING, over(true), 10, DAY);
    const on = over(false, { endless: true, score: 900, shards: 90 });
    const ended = withEnded(won, on, 10, DAY);
    expect(ended.shards).toBe(90);
    expect(ended.history).toHaveLength(2);
    // Another run is paid in full.
    expect(withEnded(ended, over(false, { seed: 8, score: 100, shards: 10 }), 10, DAY).shards).toBe(100);
  });

  it('keeps the latest runs only', () => {
    let meta = NOTHING;
    for (let seed = 0; seed < HISTORY + 5; seed += 1) meta = withEnded(meta, over(false, { seed }), 10, DAY);
    expect(meta.history).toHaveLength(HISTORY);
    expect(meta.shards).toBe(64 * (HISTORY + 5));
  });

  it('buys a perk once, when there are shards for it', () => {
    const rich = { ...NOTHING, shards: 100 };
    const bought = withPerk(rich, perk('nest_egg', 40));
    expect(bought).toMatchObject({ shards: 60, perks: ['nest_egg'] });
    expect(withPerk(bought, perk('nest_egg', 40))).toBe(bought);
    expect(withPerk(bought, perk('iron_will', 200))).toBe(bought);
    // What the game no longer has is not brought; the order is the game's.
    const owned: QuestMeta = { ...NOTHING, perks: ['gone', 'b', 'a'] };
    expect(perksBrought(owned, [perk('a', 1), perk('b', 1), perk('c', 1)])).toEqual(['a', 'b']);
  });

  it('adds up the heat of a level', () => {
    const curses = [10, 5, 10].map((heat, at): QuestCurse => ({ entry: entry(`c${at}`), heat }));
    expect(heatOf(curses, 0)).toBe(0);
    expect(heatOf(curses, 2)).toBe(15);
    expect(heatOf(curses, 9)).toBe(25);
  });
});

describe('the missions of the day', () => {
  const all = ['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h'].map((id) => mission(id, { kind: 'battles', count: 5 }));

  it('are the same all day and change with it', () => {
    const today = missionsOf(all, '2027-01-04');
    expect(today).toHaveLength(MISSIONS_A_DAY);
    expect(missionsOf([...all].reverse(), '2027-01-04')).toEqual(today);
    const days = new Set(
      Array.from({ length: 20 }, (_, day) =>
        missionsOf(all, `2027-02-${day + 1}`)
          .map((entry) => entry.entry.id)
          .join(),
      ),
    );
    expect(days.size).toBeGreaterThan(5);
    expect(missionsOf(all.slice(0, 2), '2027-01-04')).toHaveLength(2);
  });

  it('count the runs of the day', () => {
    const runs = [ran(), ran({ won: true, score: 450, bosses: 2, battles: 4 })];
    expect(missionDone({ kind: 'battles', count: 5 }, runs)).toBe(5);
    expect(missionDone({ kind: 'battles', count: 10 }, runs)).toBe(7);
    expect(missionDone({ kind: 'elites', count: 3 }, runs)).toBe(2);
    expect(missionDone({ kind: 'bosses', count: 1 }, runs)).toBe(1);
    expect(missionDone({ kind: 'steps', count: 15 }, runs)).toBe(8);
    expect(missionDone({ kind: 'runs', count: 2 }, runs)).toBe(2);
    expect(missionDone({ kind: 'wins', count: 2 }, runs)).toBe(1);
    expect(missionDone({ kind: 'score', count: 400 }, runs)).toBe(400);
    expect(missionDone({ kind: 'score', count: 400 }, [])).toBe(0);
    const meta: QuestMeta = { ...NOTHING, history: [...runs, ran({ date: '2027-01-03' })] };
    expect(runsOn(meta, '2027-01-04')).toHaveLength(2);
  });

  it('give their shards once a day, when they are done', () => {
    const fights = mission('fights', { kind: 'battles', count: 3 }, 15);
    const hard = mission('hard', { kind: 'wins', count: 1 }, 40);
    const meta: QuestMeta = { ...NOTHING, history: [ran()], day: { date: '2027-01-03', claimed: ['fights'] } };
    expect(withClaim(meta, hard, '2027-01-04')).toBe(meta);
    expect(isClaimed(meta, fights, '2027-01-04')).toBe(false);
    const taken = withClaim(meta, fights, '2027-01-04');
    expect(taken.shards).toBe(15);
    expect(taken.day).toEqual({ date: '2027-01-04', claimed: ['fights'] });
    expect(isClaimed(taken, fights, '2027-01-04')).toBe(true);
    expect(withClaim(taken, fights, '2027-01-04')).toBe(taken);
  });
});
