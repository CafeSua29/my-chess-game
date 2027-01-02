// The collection (roadmap 67): everything a run may bring, and what the player has met so far.
// Like the records it is kept on this computer; the host knows nothing of it.
import type { QuestCodex, QuestEntry, QuestLoot, QuestView } from '../../../../shared/protocol/index';

/** The shelves of the collection, in the order they are shown. */
export const SHELVES = ['relics', 'potions', 'gear', 'marks', 'medals', 'foes'] as const;
export type Shelf = (typeof SHELVES)[number];

/** The ids met so far, by shelf. */
export type Seen = Readonly<Record<Shelf, readonly string[]>>;

const KEY = 'fog-chess.quest-seen';

/** Something for every shelf. */
function byShelf<T>(of: (shelf: Shelf) => T): Record<Shelf, T> {
  return {
    relics: of('relics'),
    potions: of('potions'),
    gear: of('gear'),
    marks: of('marks'),
    medals: of('medals'),
    foes: of('foes'),
  };
}

const NOTHING: Seen = byShelf(() => []);

/** The shelf something to gain stands on; none for a unit, gold and a life. */
const LOOT_SHELF: Readonly<Record<QuestLoot['kind'], Shelf | null>> = {
  unit: null,
  relic: 'relics',
  potion: 'potions',
  gear: 'gear',
  mark: 'marks',
  medal: 'medals',
  gold: null,
  life: null,
};

/** Everything of a shelf, as the codex lists it. */
export function shelfEntries(codex: QuestCodex, shelf: Shelf): QuestEntry[] {
  return shelf === 'foes' ? codex.foes.map((foe) => foe.entry) : codex[shelf];
}

/** What is offered to the run right now. */
function offered(quest: QuestView): QuestLoot[] {
  const stage = quest.stage;
  if (stage.at === 'reward') return stage.groups.flatMap((group) => group.loot);
  return stage.at === 'shop' ? stage.stock.map((ware) => ware.loot) : [];
}

/** What a view of a run shows of each shelf: what the run holds, is offered and stands before. */
export function sightings(quest: QuestView): Record<Shelf, string[]> {
  const worn = (pick: (unit: QuestView['roster'][number]) => string | undefined): string[] =>
    quest.roster.map(pick).filter((id): id is string => id !== undefined);
  const shown: Record<Shelf, string[]> = {
    relics: [...quest.relics],
    potions: [...quest.potions, ...(quest.stage.at === 'battle' ? quest.stage.enemy_potions : [])],
    gear: worn((unit) => unit.gear),
    marks: worn((unit) => unit.mark),
    medals: worn((unit) => unit.medal),
    foes: quest.stage.at === 'battle' ? [quest.stage.foe] : [],
  };
  for (const loot of offered(quest)) {
    const shelf = LOOT_SHELF[loot.kind];
    if (shelf && 'id' in loot) shown[shelf].push(loot.id);
  }
  return shown;
}

/** `seen` with what `quest` shows; unchanged when it shows nothing new. */
export function withSeen(seen: Seen, quest: QuestView): Seen {
  const shown = sightings(quest);
  const fresh = (shelf: Shelf): string[] => [...new Set(shown[shelf])].filter((id) => !seen[shelf].includes(id));
  if (SHELVES.every((shelf) => fresh(shelf).length === 0)) return seen;
  return byShelf((shelf) => [...seen[shelf], ...fresh(shelf)]);
}

/** How many things of a shelf the player has met, among those the codex still lists. */
export function seenCount(codex: QuestCodex, seen: Seen, shelf: Shelf): number {
  return shelfEntries(codex, shelf).filter((entry) => seen[shelf].includes(entry.id)).length;
}

/** Reads what was kept; anything that is not a list of ids is left out. */
export function readSeen(raw: string | null): Seen {
  if (!raw) return NOTHING;
  try {
    const kept: unknown = JSON.parse(raw);
    if (typeof kept !== 'object' || kept === null) return NOTHING;
    const lists = kept as Record<string, unknown>;
    const ids = (value: unknown): string[] =>
      Array.isArray(value) ? value.filter((id): id is string => typeof id === 'string') : [];
    return byShelf((shelf) => ids(lists[shelf]));
  } catch {
    return NOTHING;
  }
}

export function loadSeen(): Seen {
  try {
    return readSeen(localStorage.getItem(KEY));
  } catch {
    return NOTHING;
  }
}

export function saveSeen(seen: Seen): void {
  try {
    localStorage.setItem(KEY, JSON.stringify(seen));
  } catch {
    // A full or closed storage only loses what was met.
  }
}
