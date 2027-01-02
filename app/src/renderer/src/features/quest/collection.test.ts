import { describe, expect, it } from 'vitest';
import type { QuestCodex, QuestStage, QuestView } from '../../../../shared/protocol/index';
import { SHELVES, readSeen, seenCount, shelfEntries, sightings, withSeen } from './collection';

const entry = (id: string) => ({ id, name: id, name_en: id, description: '', description_en: '', icon: '' });

const codex = {
  relics: [entry('lantern'), entry('mint')],
  potions: [entry('lightning'), entry('rock_wall')],
  gear: [entry('spurs')],
  marks: [entry('keen_eyed')],
  medals: [entry('gilded'), entry('veteran')],
  foes: [{ entry: entry('tyrant') }, { entry: entry('bandits') }],
} as unknown as QuestCodex;

/** A run that holds a relic and a potion, with one unit that wears and bears something. */
const run = (stage: unknown): QuestView =>
  ({
    relics: ['lantern'],
    potions: ['lightning'],
    roster: [
      { id: 1, piece: 'king', leader: true },
      { id: 2, piece: 'rook', gear: 'spurs', mark: 'keen_eyed', medal: 'gilded' },
    ],
    stage: stage as QuestStage,
  }) as unknown as QuestView;

describe('the collection (roadmap 67)', () => {
  it('lists every shelf from the codex', () => {
    expect(SHELVES.map((shelf) => shelfEntries(codex, shelf).length)).toEqual([2, 2, 1, 1, 2, 2]);
    expect(shelfEntries(codex, 'foes').map((foe) => foe.id)).toEqual(['tyrant', 'bandits']);
  });

  it('sees what a run holds and what its units wear and bear', () => {
    expect(sightings(run({ at: 'path' }))).toEqual({
      relics: ['lantern'],
      potions: ['lightning'],
      gear: ['spurs'],
      marks: ['keen_eyed'],
      medals: ['gilded'],
      foes: [],
    });
  });

  it('sees the enemy of a battle and what it carries', () => {
    const shown = sightings(run({ at: 'battle', foe: 'tyrant', enemy_potions: ['rock_wall'] }));
    expect(shown.foes).toEqual(['tyrant']);
    expect(shown.potions).toEqual(['lightning', 'rock_wall']);
  });

  it('sees what a reward and a shop offer, whatever is taken', () => {
    const reward = sightings(
      run({
        at: 'reward',
        gold: 0,
        groups: [
          {
            taken: false,
            loot: [
              { kind: 'relic', id: 'mint' },
              { kind: 'unit', piece: 'knight' },
              { kind: 'gold', amount: 30 },
            ],
          },
          { taken: true, loot: [{ kind: 'medal', id: 'veteran' }] },
        ],
      }),
    );
    expect(reward.relics).toEqual(['lantern', 'mint']);
    expect(reward.medals).toEqual(['gilded', 'veteran']);
    const shop = sightings(
      run({
        at: 'shop',
        stock: [
          { loot: { kind: 'potion', id: 'rock_wall' }, price: 30, sold: false },
          { loot: { kind: 'life' }, price: 90, sold: false },
        ],
      }),
    );
    expect(shop.potions).toEqual(['lightning', 'rock_wall']);
  });

  it('keeps what was met once, and is the same list when nothing new shows', () => {
    const first = withSeen(readSeen(null), run({ at: 'path' }));
    expect(first.relics).toEqual(['lantern']);
    expect(withSeen(first, run({ at: 'path' }))).toBe(first);
    const second = withSeen(first, run({ at: 'battle', foe: 'tyrant', enemy_potions: ['lightning', 'rock_wall'] }));
    expect(second.potions).toEqual(['lightning', 'rock_wall']);
    expect(second.foes).toEqual(['tyrant']);
    expect(second.relics).toEqual(['lantern']);
    expect(seenCount(codex, second, 'potions')).toBe(2);
    expect(seenCount(codex, second, 'foes')).toBe(1);
    expect(seenCount(codex, second, 'medals')).toBe(1);
  });

  it('does not count what the codex no longer lists', () => {
    const seen = readSeen('{"relics":["lantern","gone"]}');
    expect(seenCount(codex, seen, 'relics')).toBe(1);
  });

  it('reads back what it wrote and drops what is no list of ids', () => {
    const kept = withSeen(readSeen(null), run({ at: 'path' }));
    expect(readSeen(JSON.stringify(kept))).toEqual(kept);
    const nothing = { relics: [], potions: [], gear: [], marks: [], medals: [], foes: [] };
    expect(readSeen('not json')).toEqual(nothing);
    expect(readSeen('7')).toEqual(nothing);
    expect(readSeen('{"relics":["mint",4,null],"foes":"tyrant"}')).toEqual({ ...nothing, relics: ['mint'] });
  });
});
