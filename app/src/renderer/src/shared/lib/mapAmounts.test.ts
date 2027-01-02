import { describe, expect, it } from 'vitest';
import type { MapPart, ModeInfo, TileNeed } from '../../../../shared/protocol/index';
import {
  amountOf,
  chosenRules,
  changeMap,
  cleanMap,
  isUsualMap,
  mapFault,
  mapThings,
  type MapThing,
  usableMap,
  withAmount,
} from './mapAmounts';

const tile = (id: string, part: MapPart, needs: TileNeed = 'nothing') => ({
  id,
  part,
  needs,
  name: id,
  name_en: id,
  symbol: '?',
});

const mode = (id: string, more: Partial<ModeInfo> = {}): ModeInfo => ({
  id,
  layer: 'rule',
  name: id,
  name_en: id,
  description: '',
  description_en: '',
  win: 'checkmate',
  fog: false,
  ambush: false,
  custom_pieces: false,
  uneven: false,
  terrain: false,
  objects: false,
  arranges: false,
  front: false,
  ranks: 0,
  tiles: [],
  portals: 0,
  portal_stops: 0,
  portal_every: 0,
  boards: ['square-8'],
  clashes: [],
  includes: [],
  ...more,
});

const MODES = [
  mode('classic', { layer: 'army' }),
  mode('fog', { fog: true }),
  mode('terrain', { tiles: [tile('rock', 'terrain'), tile('water', 'terrain')] }),
  mode('forest', { fog: true, tiles: [tile('forest', 'terrain')] }),
  mode('objects', { tiles: [tile('bomb', 'object'), tile('watchtower', 'object', 'fog')], portals: 1 }),
  mode('gates', {
    tiles: [tile('lever', 'object', 'flipped'), tile('gate_open', 'object', 'lever'), tile('gate', 'terrain', 'lever')],
  }),
  mode('wander', { portals: 1, portal_stops: 4, portal_every: 10 }),
  mode('river', { tiles: [tile('river', 'river')] }),
];
const rules = (names: string): ModeInfo[] => chosenRules(`classic+${names}`, MODES);
const ROCK: MapThing = { part: 'terrain', id: 'rock' };
const WATER: MapThing = { part: 'terrain', id: 'water' };
const BOMB: MapThing = { part: 'object', id: 'bomb' };
const PORTAL: MapThing = { part: 'portal' };
const STOPS: MapThing = { part: 'stops', usual: 4 };
const EVERY: MapThing = { part: 'every', usual: 10 };

describe('how much of each thing is on the map', () => {
  it('is asked for what the rules lay, a river apart', () => {
    expect(rules('terrain+objects').flatMap(mapThings)).toEqual([
      ROCK,
      WATER,
      BOMB,
      { part: 'object', id: 'watchtower' },
      PORTAL,
    ]);
    expect(rules('river+fog').flatMap(mapThings)).toEqual([]);
  });

  it('says nothing about the usual amounts', () => {
    const more = withAmount(withAmount(withAmount({}, ROCK, 200), BOMB, 3), PORTAL, 0);
    expect(more).toEqual({ terrain: { rock: 200 }, objects: { bomb: 3 }, portals: 0 });
    expect([ROCK, WATER, BOMB, PORTAL].map((thing) => amountOf(more, thing))).toEqual([200, 100, 3, 0]);
    const back = withAmount(withAmount(withAmount(more, ROCK, 100), BOMB, 1), PORTAL, 1);
    expect(back).toEqual({});
    expect(isUsualMap(back)).toBe(true);
    expect(isUsualMap(more)).toBe(false);
  });

  it('leaves every rule something to lay', () => {
    const fault = (names: string, map: Parameters<typeof mapFault>[0]) => {
      const wrong = mapFault(map, rules(names));
      return wrong && `${wrong.rule.id}: ${wrong.fault}`;
    };
    expect(fault('terrain', { terrain: { rock: 0 } })).toBeNull();
    expect(fault('terrain', { terrain: { rock: 0, water: 0 } })).toBe('terrain: empty');
    expect(fault('forest', { terrain: { forest: 0 } })).toBe('forest: empty');
    // A watchtower alone is something only where there is fog to look through.
    const tower = { objects: { bomb: 0 }, portals: 0 };
    expect(fault('objects', tower)).toBe('objects: empty');
    expect(fault('objects+fog', tower)).toBeNull();
    expect(fault('objects', { portals: 0 })).toBeNull();
    expect(fault('objects+wander', { portals: 0 })).toBe('wander: portals');
    expect(fault('river+fog', {})).toBeNull();
    expect(fault('gates', { objects: { lever: 0 } })).toBe('gates: levers');
    expect(fault('gates', { objects: { gate_open: 0 }, terrain: { gate: 0 } })).toBe('gates: levers');
    expect(fault('gates', { objects: { gate_open: 0 }, terrain: { gate: 50 } })).toBeNull();
    expect(fault('gates', { objects: { lever: 0, gate_open: 0 }, terrain: { gate: 0 } })).toBe('gates: empty');
  });

  it('sends what the rules of the game lay and nothing else', () => {
    const kept = { terrain: { rock: 0, forest: 200 }, objects: { bomb: 2 }, portals: 0 };
    expect(usableMap(kept, rules('terrain'))).toEqual({ terrain: { rock: 0 } });
    expect(usableMap(kept, rules('objects+forest'))).toEqual({
      terrain: { forest: 200 },
      objects: { bomb: 2 },
      portals: 0,
    });
    expect(usableMap(kept, rules('fog'))).toEqual({});
    expect(usableMap(kept, [])).toEqual({});
  });

  it('goes back to the usual where the choice no longer fits', () => {
    expect(usableMap({ objects: { bomb: 2 }, portals: 0 }, rules('objects+wander'))).toEqual({ objects: { bomb: 2 } });
    const tower = { terrain: { rock: 50 }, objects: { bomb: 0 }, portals: 0 };
    expect(usableMap(tower, rules('terrain+objects'))).toEqual({ terrain: { rock: 50 } });
    expect(usableMap(tower, rules('terrain+objects+fog'))).toEqual(tower);
  });

  it('has a schedule only where the portals move', () => {
    expect(rules('objects').flatMap(mapThings)).not.toContainEqual(STOPS);
    expect(rules('wander').flatMap(mapThings)).toEqual([PORTAL, STOPS, EVERY]);
    const late = withAmount(withAmount({}, STOPS, 2), EVERY, 24);
    expect(late).toEqual({ portal_stops: 2, portal_every: 24 });
    expect([amountOf(late, STOPS), amountOf(late, EVERY), amountOf({}, EVERY)]).toEqual([2, 24, 10]);
    expect(isUsualMap(late)).toBe(false);
    expect(withAmount(withAmount(late, STOPS, 4), EVERY, 10)).toEqual({});
    expect(usableMap(late, rules('objects'))).toEqual({});
    expect(usableMap(late, rules('objects+wander'))).toEqual(late);
    // The storage does not know what is usual; the form does.
    const stored = cleanMap({ portal_stops: 4, portal_every: 24 });
    expect(stored).toEqual({ portal_stops: 4, portal_every: 24 });
    expect(usableMap(stored, rules('wander'))).toEqual({ portal_every: 24 });
    expect(cleanMap({ portal_stops: 5, portal_every: '4' })).toEqual({});
  });

  it('keeps what was chosen for other rules', () => {
    const kept = { terrain: { rock: 0, forest: 200 }, portals: 0 };
    expect(changeMap(kept, rules('terrain'), [{ thing: WATER, amount: 200 }])).toEqual({
      terrain: { rock: 0, forest: 200, water: 200 },
      portals: 0,
    });
    // The amount on the screen is the one that counts from now on.
    expect(changeMap(kept, rules('objects+wander'), [{ thing: BOMB, amount: 3 }])).toEqual({
      terrain: { rock: 0, forest: 200 },
      objects: { bomb: 3 },
    });
  });

  it('is read back from the storage as far as it makes sense', () => {
    const kept = { terrain: { rock: 0 }, objects: { bomb: 3 }, portals: 2 };
    expect(cleanMap(JSON.parse(JSON.stringify(kept)))).toEqual(kept);
    expect(cleanMap({ terrain: { rock: 70, water: '50', mud: 50 }, objects: 3, portals: 9 })).toEqual({
      terrain: { mud: 50 },
    });
    for (const odd of [undefined, null, 4, 'x', []]) expect(cleanMap(odd)).toEqual({});
  });
});
