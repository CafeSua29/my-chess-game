import { describe, expect, it } from 'vitest';
import type { QuestCodex, QuestView } from '../../../../shared/protocol/index';
import {
  battleSound,
  costText,
  dailyDate,
  dailySeed,
  isFight,
  isOpen,
  lootFace,
  nodeIcon,
  questFeats,
  readRecords,
  recordKey,
  recordLine,
  runKey,
  runNews,
  slotRows,
  slotSquare,
  trialGoalText,
  turnNumber,
  typedSeed,
  unlockText,
  withRun,
  withSight,
} from './quest';
import { QUEST_ICONS } from '../../shared/board/QuestIcon';

declare global {
  interface ImportMeta {
    glob(pattern: string, options: { query: '?raw'; import: 'default'; eager: true }): Record<string, string>;
  }
}

/** Every file of the runs, as text. */
const QUEST_FILES = import.meta.glob('../../../../../../data/quest/*.toml', {
  query: '?raw',
  import: 'default',
  eager: true,
});
/** Every race and class (roadmap 52), as text. */
const TRAIT_FILES = import.meta.glob('../../../../../../data/traits/*.toml', {
  query: '?raw',
  import: 'default',
  eager: true,
});

const run = (over: boolean, won = false, score = 120): QuestView =>
  ({
    mode: 'tower',
    warband: 'guard',
    seed: 7,
    endless: false,
    score,
    gold: 50,
    relics: ['lantern'],
    traits: [],
    stats: { battles: 3, elites: 1, bosses: 0, steps: 5, lost: 2, gold: 90 },
    stage: over ? { at: 'over', won } : { at: 'path' },
  }) as unknown as QuestView;

/** `run` after `bosses` bosses and `steps` steps. */
const far = (quest: QuestView, bosses: number, steps: number): QuestView => ({
  ...quest,
  stats: { ...quest.stats, bosses, steps },
});

describe('the pictures of a run', () => {
  it('reads the files of the runs', () => {
    expect(Object.keys(QUEST_FILES).length).toBeGreaterThanOrEqual(8);
    expect(Object.keys(TRAIT_FILES).length).toBe(18);
  });

  it('draws every picture the files name', () => {
    const missing: string[] = [];
    for (const [path, text] of Object.entries({ ...QUEST_FILES, ...TRAIT_FILES })) {
      for (const [, icon] of text.matchAll(/^icon\s*=\s*"([^"]*)"/gm)) {
        if (icon && !(icon in QUEST_ICONS)) missing.push(`${path}: ${icon}`);
      }
    }
    expect(missing).toEqual([]);
  });

  it('draws every kind of step', () => {
    for (const kind of ['battle', 'elite', 'boss', 'shop', 'camp', 'event', 'treasure', 'trial', 'puzzle'] as const) {
      expect(QUEST_ICONS[nodeIcon(kind)], kind).toBeTruthy();
    }
    expect(isFight('elite')).toBe(true);
    expect(isFight('shop')).toBe(false);
    // A trial is fought on the board, a puzzle is solved on a board of its own.
    expect(isFight('trial')).toBe(true);
    expect(isFight('puzzle')).toBe(false);
  });
});

describe('trials and marks (roadmap 63)', () => {
  it('says what a trial asks for', () => {
    expect(trialGoalText({ kind: 'take', count: 3 }, '')).toContain('3');
    expect(trialGoalText({ kind: 'worth', value: 850 }, '')).toContain('8.5');
    expect(trialGoalText({ kind: 'hunt' }, 'Xe')).toContain('Xe');
    expect(trialGoalText({ kind: 'hold', losses: 1 }, '')).toContain('1');
    expect(trialGoalText({ kind: 'hold', losses: 0 }, '')).not.toBe(trialGoalText({ kind: 'hold', losses: 1 }, ''));
    expect(trialGoalText({ kind: 'slay' }, '')).toBeTruthy();
  });

  it('counts the turns of a battle from one', () => {
    expect(turnNumber(0, 2)).toBe(1);
    expect(turnNumber(1, 2)).toBe(1);
    expect(turnNumber(2, 2)).toBe(2);
    expect(turnNumber(7, 3)).toBe(3);
  });

  it('shows a mark by what the host lists of it', () => {
    const codex = {
      marks: [{ id: 'gilded', name: 'Mạ vàng', name_en: 'Gilded', description: '', description_en: '', icon: 'coin' }],
    } as unknown as QuestCodex;
    expect(lootFace(codex, { kind: 'mark', id: 'gilded' })).toMatchObject({
      kind: 'mark',
      icon: 'coin',
      name: 'Mạ vàng',
    });
    expect(lootFace(codex, { kind: 'mark', id: 'lost' }).name).toBe('lost');
  });

  it('shows a medal by what the host lists of it (roadmap 67)', () => {
    const codex = {
      medals: [
        {
          id: 'veteran',
          name: 'Kỳ cựu',
          name_en: 'Veteran',
          description: '',
          description_en: '',
          icon: 'shield',
          rarity: 'rare',
        },
      ],
    } as unknown as QuestCodex;
    expect(lootFace(codex, { kind: 'medal', id: 'veteran' })).toMatchObject({
      kind: 'medal',
      icon: 'shield',
      name: 'Kỳ cựu',
      rarity: 'rare',
    });
    expect(lootFace(codex, { kind: 'medal', id: 'lost' }).name).toBe('lost');
  });
});

describe('the army before a battle', () => {
  it('shows the front rank above the back rank', () => {
    const rows = slotRows();
    expect(rows).toHaveLength(2);
    expect(rows[0]).toEqual([8, 9, 10, 11, 12, 13, 14, 15]);
    expect(rows[1]).toEqual([0, 1, 2, 3, 4, 5, 6, 7]);
  });

  it('names a slot as the board will', () => {
    expect(slotSquare(0)).toBe('a1');
    expect(slotSquare(4)).toBe('e1');
    expect(slotSquare(15)).toBe('h2');
  });

  it('writes a cost in pawns', () => {
    expect(costText(100)).toBe('1');
    expect(costText(450)).toBe('4.5');
    expect(costText(3875)).toBe('38.8');
    expect(costText(0)).toBe('0');
  });
});

describe('a seed typed for a run (roadmap 64)', () => {
  it('is a whole number that fits 32 bits', () => {
    expect(typedSeed(' 42 ')).toBe(42);
    expect(typedSeed('0')).toBe(0);
    expect(typedSeed('4294967295')).toBe(4294967295);
    for (const text of ['', '4294967296', '-1', '1.5', '12a', '1e3', '99999999999']) expect(typedSeed(text)).toBeNull();
  });
});

describe('the daily run', () => {
  it('takes its seed from the date', () => {
    const seed = dailySeed(new Date(2026, 11, 27, 23, 59));
    expect(seed).toBe(20261227);
    expect(dailyDate(seed)).toBe('2026-12-27');
    expect(dailySeed(new Date(2027, 0, 3))).toBe(20270103);
  });

  it('knows a seed that is no date', () => {
    expect(dailyDate(7)).toBeNull();
    expect(dailyDate(20261340)).toBeNull();
  });
});

describe('the records of the runs', () => {
  it('counts a run that is over once', () => {
    const empty = readRecords(null);
    const going = withRun(empty, run(false));
    expect(going).toBe(empty);
    const lost = withRun(empty, run(true, false, 120));
    expect(lost.modes.tower).toEqual({ best: 120, runs: 1, wins: 0, far: 5 });
    expect(withRun(lost, run(true, false, 120))).toBe(lost);
    const won = withRun(lost, { ...run(true, true, 480), seed: 8 });
    expect(won.modes.tower).toEqual({ best: 480, runs: 2, wins: 1, far: 5 });
    const worse = withRun(won, { ...run(true, false, 60), seed: 9 });
    expect(worse.modes.tower).toEqual({ best: 480, runs: 3, wins: 1, far: 5 });
    expect(worse.last).toBe(runKey({ ...run(true, false, 60), seed: 9 }));
  });

  it('reads back what it wrote and drops what is not a record', () => {
    // As the page counts a run: what it shows, then its end.
    const kept = withRun(withSight(readRecords(null), run(true, true, 300)), run(true, true, 300));
    expect(readRecords(JSON.stringify(kept))).toEqual(kept);
    const nothing = { feats: { bosses: 0, steps: 0, tier: 0, traits: 0, tops: 0 }, seen: { run: '', bosses: 0 } };
    expect(readRecords('not json')).toEqual({ modes: {}, last: '', ...nothing });
    expect(readRecords('{"modes":{"tower":{"best":-4,"runs":"x"},"odd":7},"last":3,"feats":4}')).toEqual({
      modes: { tower: { best: 0, runs: 0, wins: 0, far: 0 } },
      last: '',
      ...nothing,
    });
    // Records kept before roadmap 57 know how far each mode got.
    const old = readRecords('{"modes":{"tower":{"best":9,"runs":2,"wins":1,"far":23}},"last":""}');
    expect(old.feats).toEqual({ bosses: 0, steps: 23, tier: 0, traits: 0, tops: 0 });
  });

  it('keeps the runs without end apart from the others', () => {
    const lost = run(true, false, 120);
    const endless = { ...lost, endless: true, stats: { ...lost.stats, steps: 40 } };
    // The same army and seed, given up at the same point: still two runs.
    const both = withRun(withRun(readRecords(null), lost), { ...endless, stats: lost.stats });
    expect(both.modes[recordKey('tower', false)]?.runs).toBe(1);
    expect(both.modes[recordKey('tower', true)]?.runs).toBe(1);
    const further = withRun(both, endless);
    expect(further.modes[recordKey('tower', true)]).toEqual({ best: 120, runs: 2, wins: 0, far: 40 });
    expect(further.modes.tower).toEqual({ best: 120, runs: 1, wins: 0, far: 5 });
  });

  it('tells how far a run that cannot be won got, and how often another was won', () => {
    expect(recordLine(undefined, true)).toBeNull();
    expect(recordLine({ best: 0, runs: 0, wins: 0, far: 0 }, false)).toBeNull();
    const record = { best: 900, runs: 3, wins: 1, far: 41 };
    expect(recordLine(record, true)).toContain('41');
    expect(recordLine(record, false)).not.toContain('41');
  });
});

describe('what is counted over all runs (roadmap 57)', () => {
  it('counts each boss once, in a run given up and in one that goes on after its win', () => {
    const empty = readRecords(null);
    const first = withSight(empty, far(run(false), 1, 9));
    expect(first.feats).toMatchObject({ bosses: 1, steps: 9 });
    expect(withSight(first, far(run(false), 1, 9))).toBe(first);
    // Won, counted, and then gone on with as a run without end.
    const won = withRun(withSight(first, far(run(true, true), 2, 20)), far(run(true, true), 2, 20));
    const on = withSight(won, { ...far(run(false), 3, 31), endless: true });
    expect(on.feats).toMatchObject({ bosses: 3, steps: 31 });
    // Another run starts from nothing; so does the same one begun again.
    const other = withSight(on, { ...far(run(false), 1, 4), seed: 8 });
    expect(other.feats).toMatchObject({ bosses: 4, steps: 31 });
    const again = withSight(other, { ...far(run(false), 0, 0), seed: 8 });
    expect(withSight(again, { ...far(run(false), 1, 6), seed: 8 }).feats.bosses).toBe(5);
  });

  it('remembers the highest tier and the most races and classes at a tier', () => {
    const traits = [
      { id: 'beast', pieces: ['a', 'b', 'c', 'd'], reached: 3 },
      { id: 'holy', pieces: ['e', 'f'], reached: 1 },
      { id: 'undead', pieces: ['g'], reached: 0 },
    ];
    const seen = withSight(readRecords(null), { ...run(false), traits });
    expect(seen.feats).toMatchObject({ tier: 3, traits: 2, tops: 1 });
    expect(withSight(seen, run(false)).feats).toMatchObject({ tier: 3, traits: 2, tops: 1 });
  });

  it('adds the wins up for the achievements', () => {
    let records = withRun(readRecords(null), run(true, true));
    records = withRun(records, { ...run(true, true), mode: 'sprint' });
    records = withRun(records, { ...run(true, true), seed: 8 });
    records = withRun(records, { ...run(true, false), mode: 'siege' });
    expect(questFeats(records)).toMatchObject({ wins: 3, modes: 2 });
  });

  it('opens what the player has earned', () => {
    const codex = {
      modes: [{ entry: { id: 'tower', name: 'Leo tháp', name_en: 'The Tower' } }],
    } as unknown as QuestCodex;
    const empty = readRecords(null);
    expect(isOpen(undefined, empty)).toBe(true);
    const tower = { kind: 'wins', mode: 'tower', count: 1 } as const;
    expect(isOpen(tower, empty)).toBe(false);
    expect(unlockText(tower, empty, codex)).toContain('Leo tháp');
    expect(unlockText(tower, empty, codex)).toContain('(0/1)');
    // A win of another mode, or of the tower without end, does not open it.
    const sprint = withRun(empty, { ...run(true, true), mode: 'sprint' });
    expect(isOpen(tower, sprint)).toBe(false);
    expect(isOpen({ kind: 'wins', count: 1 }, sprint)).toBe(true);
    expect(isOpen(tower, withRun(sprint, run(true, true)))).toBe(true);

    const steps = { kind: 'steps', count: 10 } as const;
    const bosses = { kind: 'bosses', count: 2 } as const;
    const walked = withSight(empty, far(run(false), 1, 10));
    expect([isOpen(steps, walked), isOpen(bosses, walked)]).toEqual([true, false]);
    expect(unlockText(bosses, walked, codex)).toContain('(1/2)');
    expect(isOpen(bosses, withSight(walked, far(run(false), 2, 20)))).toBe(true);
  });

  it('tells a relic gained and a purchase by their sounds', () => {
    const before = run(false);
    expect(runNews(before, before)).toEqual({ relics: [], sound: null });
    expect(runNews(before, { ...before, relics: ['lantern', 'crown'] })).toEqual({ relics: ['crown'], sound: 'relic' });
    const shop = { ...before, stage: { at: 'shop', stock: [], restock: 15, sells: [] } } as QuestView;
    expect(runNews(shop, { ...shop, gold: 20 }).sound).toBe('purchase');
    // Gold paid at an event is no purchase, and another run is no news of this one.
    expect(runNews(before, { ...before, gold: 20 }).sound).toBeNull();
    expect(runNews(before, { ...before, seed: 8, relics: ['crown'] })).toEqual({ relics: [], sound: null });
  });

  it('ends a battle with the sound of how it went', () => {
    const win = { type: 'Win', winner: 'White', reason: 'royal_captured' } as const;
    expect(battleSound(win, 'White')).toBe('victory');
    expect(battleSound(win, 'Black')).toBe('defeat');
    expect(battleSound({ type: 'Draw', reason: 'no_moves' }, 'White')).toBe('end');
  });
});
