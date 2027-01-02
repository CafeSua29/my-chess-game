// How much of what the rules lay a game has on its map (roadmap 36): terrain in shares of the usual
// one, objects and portals in numbers for every side. The host checks it again and has the last
// word; what is worked out here only keeps the player from asking for something it refuses.
import type { MapChoices, ModeInfo, TileNeed } from '../../../../shared/protocol/index';
import { parseCombo } from './logic';

/** The shares of a kind of terrain, in percent of the usual one (`TERRAIN_AMOUNTS` in Rust). */
export const TERRAIN_AMOUNTS = [0, 50, 100, 200] as const;
/** Copies of an object, or pairs of portals, for every side (`MOST_OF_A_KIND` in Rust). */
export const OBJECT_COUNTS = [0, 1, 2, 3] as const;
/** How many places the portals that move go round (`PORTAL_STOPS` in Rust, roadmap 40). */
export const PORTAL_STOPS = [2, 3, 4, 6] as const;
/** After how many moves they go on (`PORTAL_EVERY` in Rust). */
export const PORTAL_EVERY = [4, 6, 10, 16, 24] as const;

/** Something on the map there can be more or less of, or the schedule of the portals that move:
 * how many places they go round and after how many moves, and what is usual there. */
export type MapThing =
  | { part: 'terrain' | 'object'; id: string }
  | { part: 'portal' }
  | { part: 'stops'; usual: number }
  | { part: 'every'; usual: number };

/** Why an amount cannot be chosen: a rule would lay nothing, the portals that move would be gone,
 * or there would be levers without gates or the other way round. */
export type MapFault = 'empty' | 'portals' | 'levers';

/** The rules of a combination, which are what lays things on the map. */
export function chosenRules(mode: string, modes: readonly ModeInfo[]): ModeInfo[] {
  const { rules } = parseCombo(mode, modes);
  return modes.filter((entry) => rules.includes(entry.id));
}

/** The things `rule` lays that there can be more or less of; a river is always whole. */
export function mapThings(rule: ModeInfo): MapThing[] {
  const things = rule.tiles.flatMap((tile): MapThing[] =>
    tile.part === 'river' ? [] : [{ part: tile.part, id: tile.id }],
  );
  if (rule.portals > 0) things.push({ part: 'portal' });
  if (rule.portal_stops > 0)
    things.push({ part: 'stops', usual: rule.portal_stops }, { part: 'every', usual: rule.portal_every });
  return things;
}

export function amountsOf(thing: MapThing): readonly number[] {
  if (thing.part === 'stops') return PORTAL_STOPS;
  if (thing.part === 'every') return PORTAL_EVERY;
  return thing.part === 'terrain' ? TERRAIN_AMOUNTS : OBJECT_COUNTS;
}

/** What a game has when nobody says anything: a full share, or one for every side. */
export function usualAmount(thing: MapThing): number {
  if (thing.part === 'stops' || thing.part === 'every') return thing.usual;
  return thing.part === 'terrain' ? 100 : 1;
}

function said(map: MapChoices, thing: MapThing): number | undefined {
  if (thing.part === 'portal') return map.portals;
  if (thing.part === 'stops') return map.portal_stops;
  if (thing.part === 'every') return map.portal_every;
  return (thing.part === 'terrain' ? map.terrain : map.objects)?.[thing.id];
}

export function amountOf(map: MapChoices, thing: MapThing): number {
  return said(map, thing) ?? usualAmount(thing);
}

/** `map` with another amount of one thing; the usual one is not written down. */
export function withAmount(map: MapChoices, thing: MapThing, amount: number): MapChoices {
  const terrain = { ...map.terrain };
  const objects = { ...map.objects };
  let { portals, portal_stops, portal_every } = map;
  const usual = amount === usualAmount(thing);
  if (thing.part === 'portal') {
    portals = usual ? undefined : amount;
  } else if (thing.part === 'stops') {
    portal_stops = usual ? undefined : amount;
  } else if (thing.part === 'every') {
    portal_every = usual ? undefined : amount;
  } else {
    const list = thing.part === 'terrain' ? terrain : objects;
    if (usual) delete list[thing.id];
    else list[thing.id] = amount;
  }
  return {
    ...(Object.keys(terrain).length > 0 ? { terrain } : {}),
    ...(Object.keys(objects).length > 0 ? { objects } : {}),
    ...(portals !== undefined ? { portals } : {}),
    ...(portal_stops !== undefined ? { portal_stops } : {}),
    ...(portal_every !== undefined ? { portal_every } : {}),
  };
}

/** Whether every amount is the usual one. */
export function isUsualMap(map: MapChoices): boolean {
  return Object.keys(map).length === 0;
}

/** What the tile needs to be laid is there: a watchtower is for looking through the fog. */
export function hasItsFog(need: TileNeed, rules: readonly ModeInfo[]): boolean {
  return need !== 'fog' || rules.some((rule) => rule.fog);
}

/** What is wrong with `map` in a game of `rules`, and with which of them (`MapChoices::check`). */
export function mapFault(map: MapChoices, rules: readonly ModeInfo[]): { fault: MapFault; rule: ModeInfo } | null {
  const laid = (rule: ModeInfo, id: string): boolean => {
    const tile = rule.tiles.find((entry) => entry.id === id);
    if (!tile) return false;
    if (tile.part === 'river') return true;
    return hasItsFog(tile.needs, rules) && amountOf(map, { part: tile.part, id }) > 0;
  };
  for (const rule of rules) {
    if (rule.portal_stops > 0 && map.portals === 0) return { fault: 'portals', rule };
    const things = mapThings(rule);
    const left =
      rule.tiles.some((tile) => laid(rule, tile.id)) || (rule.portals > 0 && amountOf(map, { part: 'portal' }) > 0);
    if (things.length > 0 && !left) return { fault: 'empty', rule };
    const works = (need: TileNeed): boolean => rule.tiles.some((tile) => tile.needs === need && laid(rule, tile.id));
    if (works('flipped') !== works('lever')) return { fault: 'levers', rule };
  }
  return null;
}

/** What of the amounts chosen before counts in a game of `rules`: those of the things they lay. What
 * no longer goes together (no portals, then the portals that move) is as usual again. */
export function usableMap(map: MapChoices, rules: readonly ModeInfo[]): MapChoices {
  let used: MapChoices = {};
  for (const thing of rules.flatMap(mapThings)) used = withAmount(used, thing, amountOf(map, thing));
  for (let wrong = mapFault(used, rules); wrong; wrong = mapFault(used, rules)) {
    const reset = wrong.fault === 'portals' ? [{ part: 'portal' } as const] : mapThings(wrong.rule);
    for (const thing of reset) used = withAmount(used, thing, usualAmount(thing));
  }
  return used;
}

/** The amounts to keep after a choice in a game of `rules`: what is on the screen with the change;
 * what was chosen for other rules stays. */
export function changeMap(
  kept: MapChoices,
  rules: readonly ModeInfo[],
  changes: readonly { thing: MapThing; amount: number }[],
): MapChoices {
  const shown = usableMap(kept, rules);
  let next = kept;
  for (const thing of rules.flatMap(mapThings)) next = withAmount(next, thing, amountOf(shown, thing));
  for (const { thing, amount } of changes) next = withAmount(next, thing, amount);
  return next;
}

/** The amounts read back from the storage of the window, whatever its state. */
export function cleanMap(value: unknown): MapChoices {
  if (typeof value !== 'object' || value === null) return {};
  const { terrain, objects, portals, portal_stops, portal_every } = value as Record<string, unknown>;
  let map: MapChoices = {};
  const take = (thing: MapThing, amount: unknown): void => {
    if (amountsOf(thing).some((entry) => entry === amount)) map = withAmount(map, thing, amount as number);
  };
  for (const [part, list] of [
    ['terrain', terrain],
    ['object', objects],
  ] as const) {
    if (typeof list !== 'object' || list === null) continue;
    for (const [id, amount] of Object.entries(list)) take({ part, id }, amount);
  }
  take({ part: 'portal' }, portals);
  // What is usual is not known here; `usableMap` leaves it out.
  take({ part: 'stops', usual: 0 }, portal_stops);
  take({ part: 'every', usual: 0 }, portal_every);
  return map;
}
