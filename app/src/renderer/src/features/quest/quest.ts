// What the pages of a run work out by themselves (roadmap 51): names and pictures of what the host
// lists, where the units stand before a battle, and the records kept on this computer. The run
// itself lives in the host: nothing here decides anything of it.
import type {
  Color,
  Outcome,
  QuestCodex,
  QuestEntry,
  QuestLoot,
  QuestNodeKind,
  QuestPiece,
  QuestRarity,
  QuestTrialGoal,
  QuestUnit,
  QuestUnlock,
  QuestView,
} from '../../../../shared/protocol/index';
import { language, localDescription, localName, strings } from '../../shared/i18n/strings';
import type { SoundKind } from '../../shared/lib/logic';
import { type QuestFeats, TOP_TIER } from '../../shared/lib/progress';

/** The squares an army stands on before a battle: two ranks of eight. */
export const SLOT_FILES = 8;
export const SLOTS = 16;

/** What the run says, in the language of the interface. */
export function noteText(note: { text: string; text_en: string }): string {
  return language() === 'en' && note.text_en ? note.text_en : note.text;
}

/** A seed for a run of the player's own. */
export function freshSeed(): number {
  return crypto.getRandomValues(new Uint32Array(1))[0];
}

/** The seed a player typed for a run (roadmap 64): a whole number of 32 bits, or null for anything else. */
export function typedSeed(text: string): number | null {
  const digits = text.trim();
  if (!/^\d{1,10}$/.test(digits)) return null;
  const seed = Number(digits);
  return seed <= 0xffff_ffff ? seed : null;
}

/** The seed of the daily run: the date on this computer, the same run for everybody that day. */
export function dailySeed(now: Date): number {
  return now.getFullYear() * 10000 + (now.getMonth() + 1) * 100 + now.getDate();
}

/** The date a daily seed stands for, as `2026-12-27`; null for a number that is no date. */
export function dailyDate(seed: number): string | null {
  const year = Math.floor(seed / 10000);
  const month = Math.floor(seed / 100) % 100;
  const day = seed % 100;
  if (year < 2000 || year > 9999 || month < 1 || month > 12 || day < 1 || day > 31) return null;
  return `${year}-${String(month).padStart(2, '0')}-${String(day).padStart(2, '0')}`;
}

/**
 * The slots as the player looks at them: the front rank above, the back rank below, files from
 * the left. A slot is `rank * 8 + file` from the player's side.
 */
export function slotRows(): number[][] {
  const row = (rank: number): number[] => Array.from({ length: SLOT_FILES }, (_, file) => rank * SLOT_FILES + file);
  return [row(1), row(0)];
}

/** The square of a slot, as the board of the battle will name it. */
export function slotSquare(slot: number): string {
  return `${String.fromCharCode(97 + (slot % SLOT_FILES))}${Math.floor(slot / SLOT_FILES) + 1}`;
}

/** The unit on each slot. */
export function unitsBySlot(roster: readonly QuestUnit[]): Map<number, QuestUnit> {
  return new Map(roster.map((unit) => [unit.slot, unit]));
}

const NODE_ICONS: Readonly<Record<QuestNodeKind, string>> = {
  battle: 'sword',
  elite: 'skull',
  boss: 'crown',
  shop: 'shop',
  camp: 'camp',
  event: 'event',
  treasure: 'chest',
  trial: 'target',
  puzzle: 'puzzle',
};

export function nodeIcon(kind: QuestNodeKind): string {
  return NODE_ICONS[kind];
}

/** A step is fought on the board against an enemy. */
export function isFight(kind: QuestNodeKind): boolean {
  return kind === 'battle' || kind === 'elite' || kind === 'boss' || kind === 'trial';
}

export function entryOf<T extends { id: string }>(list: readonly T[], id: string): T | undefined {
  return list.find((entry) => entry.id === id);
}

export function pieceOf(codex: QuestCodex, id: string): QuestPiece | undefined {
  return codex.pieces.find((piece) => piece.id === id);
}

/** How something to gain is shown: a picture or a piece, a name, a line about it. */
export interface LootFace {
  kind: QuestLoot['kind'];
  /** Key of `QuestIcon`; empty when a piece is drawn instead. */
  icon: string;
  /** Piece id, for a unit. */
  piece?: string;
  name: string;
  note: string;
  rarity?: QuestRarity;
}

function entryFace(kind: QuestLoot['kind'], entry: QuestEntry | undefined, id: string): LootFace {
  return entry
    ? {
        kind,
        icon: entry.icon,
        name: localName(entry),
        note: localDescription(entry),
        ...(entry.rarity ? { rarity: entry.rarity } : {}),
      }
    : { kind, icon: '', name: id, note: '' };
}

export function lootFace(codex: QuestCodex, loot: QuestLoot): LootFace {
  switch (loot.kind) {
    case 'unit': {
      const piece = pieceOf(codex, loot.piece);
      return {
        kind: 'unit',
        icon: '',
        piece: loot.piece,
        name: piece ? localName(piece) : loot.piece,
        note: piece ? strings.questUnitNote(costText(piece.cost), piece.front) : '',
        ...(piece ? { rarity: piece.rarity } : {}),
      };
    }
    case 'relic':
      return entryFace('relic', entryOf(codex.relics, loot.id), loot.id);
    case 'potion':
      return entryFace('potion', entryOf(codex.potions, loot.id), loot.id);
    case 'gear':
      return entryFace('gear', entryOf(codex.gear, loot.id), loot.id);
    case 'mark':
      return entryFace('mark', entryOf(codex.marks, loot.id), loot.id);
    case 'medal':
      return entryFace('medal', entryOf(codex.medals, loot.id), loot.id);
    case 'gold':
      return { kind: 'gold', icon: 'coin', name: strings.questGoldAmount(loot.amount), note: '' };
    case 'life':
      return { kind: 'life', icon: 'heart', name: strings.questLifeLoot, note: strings.questLifeLootNote };
  }
}

/** A cost in hundredths of a pawn, as pawns: `3`, `4.5`. */
export function costText(cost: number): string {
  const tenths = Math.round(cost / 10);
  return tenths % 10 === 0 ? String(tenths / 10) : (tenths / 10).toFixed(1);
}

/** The units that may wear gear: every unit but the leader. */
export function wearers(quest: QuestView): QuestUnit[] {
  return quest.roster.filter((unit) => !unit.leader);
}

// ---------- trials (roadmap 63) ----------

/** What the board says of the trial fought on it. */
export interface TrialBrief {
  /** Its name and what it asks for. */
  text: string;
  /** The turns each side has. */
  turns: number;
}

/** What a trial asks for, in one line; `quarry` names the piece a hunt is after. */
export function trialGoalText(goal: QuestTrialGoal, quarry: string): string {
  switch (goal.kind) {
    case 'take':
      return strings.questTrialGoal.take(goal.count);
    case 'worth':
      return strings.questTrialGoal.worth(costText(goal.value));
    case 'hunt':
      return strings.questTrialGoal.hunt(quarry);
    case 'hold':
      return strings.questTrialGoal.hold(goal.losses);
    case 'slay':
      return strings.questTrialGoal.slay();
  }
}

/** The turn a game of `players` sides is in after `ply` moves, counted from 1. */
export function turnNumber(ply: number, players: number): number {
  return Math.floor(ply / players) + 1;
}

// ---------- what a step of the run brought (roadmap 57) ----------

/** The sound a battle of a run ends with. */
export function battleSound(outcome: Outcome | undefined, me: Color): SoundKind {
  if (outcome?.type !== 'Win') return 'end';
  return outcome.winner === me ? 'victory' : 'defeat';
}

/** What changed between two views of the same run: the relics gained, and the sound of it. */
export function runNews(before: QuestView, after: QuestView): { relics: string[]; sound: SoundKind | null } {
  if (runId(before) !== runId(after)) return { relics: [], sound: null };
  const relics = after.relics.filter((id) => !before.relics.includes(id));
  const bought = before.stage.at === 'shop' && after.stage.at === 'shop' && after.gold < before.gold;
  return { relics, sound: relics.length > 0 ? 'relic' : bought ? 'purchase' : null };
}

// ---------- records ----------

export interface QuestRecord {
  best: number;
  runs: number;
  wins: number;
  /** Most steps taken in a run. */
  far: number;
}

/** What is counted over all runs, as it happens (roadmap 57). */
type Feats = Pick<QuestFeats, 'bosses' | 'steps' | 'tier' | 'traits' | 'tops'>;

export interface QuestRecords {
  /** By `recordKey`. */
  modes: Record<string, QuestRecord>;
  /** The run counted last, so that looking at its end twice counts it once. */
  last: string;
  feats: Feats;
  /** The run whose bosses were counted last (`runId`), and how many of them are counted. */
  seen: { run: string; bosses: number };
}

const KEY = 'fog-chess.quest';
const NO_RECORDS: QuestRecords = {
  modes: {},
  last: '',
  feats: { bosses: 0, steps: 0, tier: 0, traits: 0, tops: 0 },
  seen: { run: '', bosses: 0 },
};
const NO_RUNS: QuestRecord = { best: 0, runs: 0, wins: 0, far: 0 };

/** What the records of a mode are kept under: its runs without end have their own (roadmap 55). */
export function recordKey(mode: string, endless: boolean): string {
  return endless ? `${mode}/endless` : mode;
}

/** A record in one line; null before the first run. Runs that cannot be won tell how far they got. */
export function recordLine(record: QuestRecord | undefined, unending: boolean): string | null {
  if (!record || record.runs === 0) return null;
  return unending
    ? strings.questRecordFar(record.best, record.far, record.runs)
    : strings.questRecord(record.best, record.wins, record.runs);
}

const whole = (value: unknown): number =>
  typeof value === 'number' && Number.isFinite(value) && value >= 0 ? Math.floor(value) : 0;

/** Reads what was kept; anything that is not a record is left out. */
export function readRecords(raw: string | null): QuestRecords {
  if (!raw) return NO_RECORDS;
  try {
    const kept: unknown = JSON.parse(raw);
    if (typeof kept !== 'object' || kept === null) return NO_RECORDS;
    const { modes, last, feats, seen } = kept as Record<string, unknown>;
    const out: Record<string, QuestRecord> = {};
    if (typeof modes === 'object' && modes !== null) {
      for (const [mode, record] of Object.entries(modes as Record<string, unknown>)) {
        if (typeof record !== 'object' || record === null) continue;
        const { best, runs, wins, far } = record as Record<string, unknown>;
        out[mode] = { best: whole(best), runs: whole(runs), wins: whole(wins), far: whole(far) };
      }
    }
    const { bosses, steps, tier, traits, tops } = (typeof feats === 'object' && feats !== null ? feats : {}) as Record<
      string,
      unknown
    >;
    const { run, bosses: counted } = (typeof seen === 'object' && seen !== null ? seen : {}) as Record<string, unknown>;
    return {
      modes: out,
      last: typeof last === 'string' ? last : '',
      feats: {
        bosses: whole(bosses),
        // Records kept before the steps were counted on their own know how far each mode got.
        steps: Math.max(whole(steps), ...Object.values(out).map((record) => record.far)),
        tier: whole(tier),
        traits: whole(traits),
        tops: whole(tops),
      },
      seen: { run: typeof run === 'string' ? run : '', bosses: whole(counted) },
    };
  } catch {
    return NO_RECORDS;
  }
}

/** What tells one run from another. */
function runId(quest: QuestView): string {
  return `${quest.mode}/${quest.warband}/${quest.seed}`;
}

/**
 * The records with what `quest` shows now: bosses are counted as they fall, so that a run given up
 * or going on after its win counts each of them once; the steps and the tiers of the army are the
 * most ever seen. Unchanged when the view brings nothing new.
 */
export function withSight(records: QuestRecords, quest: QuestView): QuestRecords {
  const run = runId(quest);
  const bosses = quest.stats.bosses;
  // Fewer bosses than were counted: the same run was begun again.
  const counted = records.seen.run === run && bosses >= records.seen.bosses ? records.seen.bosses : 0;
  const reached = quest.traits.filter((count) => count.reached > 0);
  const feats: Feats = {
    bosses: records.feats.bosses + bosses - counted,
    steps: Math.max(records.feats.steps, quest.stats.steps),
    tier: Math.max(records.feats.tier, ...reached.map((count) => count.reached)),
    traits: Math.max(records.feats.traits, reached.length),
    tops: Math.max(records.feats.tops, reached.filter((count) => count.reached >= TOP_TIER).length),
  };
  const same =
    records.seen.run === run &&
    records.seen.bosses === bosses &&
    (Object.keys(feats) as (keyof Feats)[]).every((key) => feats[key] === records.feats[key]);
  return same ? records : { ...records, feats, seen: { run, bosses } };
}

/** What the records add up to, for the achievements. */
export function questFeats(records: QuestRecords): QuestFeats {
  const won = Object.values(records.modes).filter((record) => record.wins > 0);
  return { ...records.feats, wins: won.reduce((sum, record) => sum + record.wins, 0), modes: won.length };
}

/** How far the player is towards what `unlock` asks for. */
function unlockDone(unlock: QuestUnlock, records: QuestRecords): number {
  switch (unlock.kind) {
    case 'wins':
      return unlock.mode ? (records.modes[recordKey(unlock.mode, false)]?.wins ?? 0) : questFeats(records).wins;
    case 'bosses':
      return records.feats.bosses;
    case 'steps':
      return records.feats.steps;
  }
}

/** A mode or an army is offered: it asks for nothing, or the player has done it. */
export function isOpen(unlock: QuestUnlock | undefined, records: QuestRecords): boolean {
  return unlock === undefined || unlockDone(unlock, records) >= unlock.count;
}

/** What a locked mode or army asks for, with how far the player is. */
export function unlockText(unlock: QuestUnlock, records: QuestRecords, codex: QuestCodex): string {
  const asks = (): string => {
    switch (unlock.kind) {
      case 'wins': {
        const mode = codex.modes.find((entry) => entry.entry.id === unlock.mode);
        return strings.questUnlockWins(unlock.count, mode ? localName(mode.entry) : (unlock.mode ?? ''));
      }
      case 'bosses':
        return strings.questUnlockBosses(unlock.count);
      case 'steps':
        return strings.questUnlockSteps(unlock.count);
    }
  };
  return `${asks()} ${strings.questUnlockSoFar(Math.min(unlockDone(unlock, records), unlock.count), unlock.count)}`;
}

/** The name a finished run is counted under. */
export function runKey(quest: QuestView): string {
  return `${recordKey(quest.mode, quest.endless)}/${quest.warband}/${quest.seed}/${quest.score}/${quest.stats.steps}`;
}

/** The records with a finished run counted; unchanged when it was counted already or is not over. */
export function withRun(records: QuestRecords, quest: QuestView): QuestRecords {
  if (quest.stage.at !== 'over') return records;
  const key = runKey(quest);
  if (records.last === key) return records;
  const kept = recordKey(quest.mode, quest.endless);
  const before = records.modes[kept] ?? NO_RUNS;
  return {
    ...records,
    modes: {
      ...records.modes,
      [kept]: {
        best: Math.max(before.best, quest.score),
        runs: before.runs + 1,
        wins: before.wins + (quest.stage.won ? 1 : 0),
        far: Math.max(before.far, quest.stats.steps),
      },
    },
    last: key,
  };
}

export function loadRecords(): QuestRecords {
  try {
    return readRecords(localStorage.getItem(KEY));
  } catch {
    return NO_RECORDS;
  }
}

export function saveRecords(records: QuestRecords): void {
  try {
    localStorage.setItem(KEY, JSON.stringify(records));
  } catch {
    // A full or closed storage only loses the records.
  }
}
