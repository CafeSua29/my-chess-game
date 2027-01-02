import { describe, expect, it } from 'vitest';
import type { PieceInfo, Synergy, TraitCount, TraitInfo } from '../../../../shared/protocol/index';
import { baseKind, letterOf, standardShape } from '../board/pieces';
import { setLanguage, strings } from '../i18n/strings';
import { armyTraits, countTraits, isVeteran, laddersOf, liftedBy, traitRows } from './synergy';

const trait = (id: string, axis: 'race' | 'class', counts: number[]): TraitInfo => ({
  id,
  axis,
  name: id,
  name_en: id,
  description: '',
  description_en: '',
  icon: 'crown',
  tiers: counts.map((count) => ({ count, description: `${id} ${count}`, description_en: `${id} ${count}` })),
});

const TRAITS = [trait('human', 'race', [3, 5]), trait('beast', 'race', [2, 4]), trait('rider', 'class', [2])];

const kind = (id: string, ...traits: string[]) => ({ id, traits });

describe('the tiers of every board', () => {
  const hexagon = { ground: 'hexagon' as const, tiers: trait('x', 'race', [2]).tiers };
  const commander = { ground: 'commander' as const, tiers: trait('x', 'race', [4]).tiers };
  const human = { ...trait('human', 'race', [3, 5]), elsewhere: [hexagon, commander] };
  const grounds = (...wanted: Parameters<typeof laddersOf>) => laddersOf(...wanted).map((ladder) => ladder.ground);

  it('tells of all of them where no piece is asked for', () => {
    expect(grounds(human)).toEqual(['square', 'hexagon', 'commander']);
    expect(grounds(TRAITS[0]!)).toEqual(['square']);
  });

  it('tells a piece of the boards it stands on', () => {
    expect(grounds(human, ['square', 'kingdoms', 'commander'])).toEqual(['square', 'commander']);
    expect(grounds(human, ['hexagon'])).toEqual(['hexagon']);
    expect(grounds(human, ['commander'])).toEqual(['commander']);
    // Nothing of its own there: the tiers of an ordinary board count, but never for hexagons.
    expect(grounds(TRAITS[0]!, ['commander'])).toEqual(['square']);
    expect(grounds(TRAITS[0]!, ['hexagon'])).toEqual([]);
  });
});

describe('what an army adds up to', () => {
  it('counts different pieces, whatever was made of them', () => {
    const army = [
      kind('knight', 'human', 'rider'),
      kind('knight', 'human', 'rider'),
      kind('knight__iron_boots', 'human', 'rider'),
      kind('wolf', 'beast', 'rider'),
    ];
    expect(countTraits(TRAITS, army)).toEqual([
      { id: 'rider', pieces: ['knight', 'wolf'], reached: 1 },
      { id: 'human', pieces: ['knight'], reached: 0 },
      { id: 'beast', pieces: ['wolf'], reached: 0 },
    ]);
    expect(countTraits(TRAITS, [kind('tank')])).toEqual([]);
  });

  it('has the highest tiers first, then the most pieces', () => {
    const army = ['a', 'b', 'c', 'd', 'e']
      .map((id) => kind(id, 'human'))
      .concat([kind('f', 'beast'), kind('g', 'beast'), kind('h', 'rider')]);
    expect(countTraits(TRAITS, army).map((count) => [count.id, count.reached])).toEqual([
      ['human', 2],
      ['beast', 1],
      ['rider', 0],
    ]);
  });

  it('says how far the next tier is', () => {
    const counts: TraitCount[] = [
      { id: 'human', pieces: ['a', 'b', 'c'], reached: 1 },
      { id: 'rider', pieces: ['a', 'b', 'c'], reached: 1 },
      { id: 'gone', pieces: ['a'], reached: 0 },
    ];
    const rows = traitRows(TRAITS, counts);
    // What the host does not describe is left out rather than drawn without a name.
    expect(rows.map((row) => [row.info.id, row.count, row.next])).toEqual([
      ['human', 3, 5],
      ['rider', 3, null],
    ]);
  });

  it('knows which piece would reach a tier', () => {
    const counts = countTraits(TRAITS, [kind('knight', 'human', 'rider'), kind('archer', 'human')]);
    const lifts = (id: string, ...traits: string[]): string[] =>
      liftedBy(TRAITS, counts, kind(id, ...traits)).map((entry) => entry.id);
    expect(lifts('lancer', 'human', 'rider')).toEqual(['human', 'rider']);
    expect(lifts('wolf', 'beast')).toEqual([]);
    // Another of what the army has already counts for nothing.
    expect(lifts('knight', 'human', 'rider')).toEqual([]);
    expect(lifts('tank')).toEqual([]);
  });

  it('finds the army of a side', () => {
    const synergy: Synergy = { traits: TRAITS, armies: [[{ id: 'human', pieces: ['a', 'b', 'c'], reached: 1 }], []] };
    expect(armyTraits(synergy, ['White', 'Black'], 'White').map((row) => row.info.id)).toEqual(['human']);
    expect(armyTraits(synergy, ['White', 'Black'], 'Black')).toEqual([]);
    expect(armyTraits(undefined, ['White', 'Black'], 'White')).toEqual([]);
  });
});

describe('a piece that was made for one game', () => {
  it('looks like the piece it was made from', () => {
    expect(baseKind('knight__iron_boots__s0')).toBe('knight');
    expect(baseKind('dragon_king')).toBe('dragon_king');
    expect(standardShape('knight__s1')).toBe('knight');
    expect(standardShape('hex_rook__s1')).toBe('rook');
    expect(standardShape('wolf__s1')).toBeNull();
  });

  it('is written with the letter players know', () => {
    expect(letterOf({ symbol: 'É', letter: 'N' })).toBe('N');
    expect(letterOf({ symbol: 'N' })).toBe('N');
  });

  it('is named after its race or class, and the word said once', () => {
    setLanguage('vi');
    expect(strings.synergyMember('Tộc', 'Vương quốc')).toBe('Tộc Vương quốc');
    expect(strings.synergyMember('Tộc', 'Long tộc')).toBe('Long tộc');
    setLanguage('en');
    expect(strings.synergyMember('Race', 'Dragonkin')).toBe('Race: Dragonkin');
    setLanguage('vi');
  });

  it('has a star once it has taken a piece', () => {
    const piece = (id: string, next = ''): PieceInfo => ({ id, promotes_on_capture: next }) as PieceInfo;
    const pieces = [piece('knight__s0', 'knight__s1'), piece('knight__s1'), piece('squire', 'queen'), piece('queen')];
    const info = { pieces, synergy: { traits: TRAITS, armies: [] } };
    expect(pieces.filter((entry) => isVeteran(info, entry.id)).map((entry) => entry.id)).toEqual(['knight__s1']);
    expect(isVeteran({ pieces }, 'knight__s1')).toBe(false);
  });
});
