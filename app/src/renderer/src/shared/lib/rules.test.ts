import { afterEach, describe, expect, it } from 'vitest';
import type { BoardInfo, ModeInfo, PlayerView, Square, TileInfo, VariantInfo } from '../../../../shared/protocol/index';
import {
  DRAWING_EDITION,
  arrangingRules,
  boardFor,
  comboId,
  fittingRules,
  groundNotes,
  mapNotes,
  parseCombo,
  pgnOrigin,
  pgnText,
  repairCombo,
  ruleStanding,
  tileBrief,
  withRule,
} from './logic';
import { setLanguage, strings } from '../i18n/strings';

// Roadmap 34: rules that do not go together, and the things on the board explained.

const TILE_FILES = import.meta.glob('../../../../../../data/tiles/*.toml', {
  query: '?raw',
  import: 'default',
  eager: true,
});

afterEach(() => setLanguage('vi'));

const mode = (id: string, patch: Partial<ModeInfo> = {}): ModeInfo => ({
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
  terrain: false,
  objects: false,
  uneven: false,
  arranges: false,
  front: false,
  ranks: 0,
  tiles: [],
  portals: 0,
  portal_stops: 0,
  portal_every: 0,
  boards: ['square-8', 'square-10', 'cross-12'],
  clashes: [],
  includes: [],
  ...patch,
});
const clash = (id: string) => ({ id, reason: `vì ${id}`, reason_en: `because of ${id}` });
const MODES: ModeInfo[] = [
  mode('classic', { layer: 'army' }),
  mode('custom', { layer: 'army', custom_pieces: true }),
  mode('fog', { fog: true, clashes: [clash('checks')] }),
  mode('forest', { fog: true, includes: ['fog'], clashes: [clash('checks')] }),
  mode('checks', { clashes: [clash('fog'), clash('forest')] }),
  mode('shuffle', { arranges: true, clashes: [clash('uneven')] }),
  mode('uneven', { uneven: true, arranges: true, clashes: [clash('shuffle')] }),
  mode('front', { front: true, arranges: true }),
  mode('river', { boards: ['square-10'] }),
  mode('ranks3', { ranks: 3, clashes: [clash('ranks4')] }),
  mode('ranks4', { ranks: 4, boards: ['square-10'], clashes: [clash('ranks3')] }),
  mode('cross', { boards: ['cross-12'] }),
];
const BOARDS = ['square-8', 'square-10', 'cross-12'].map(
  (id) => ({ id, name: id, players: id === 'cross-12' ? 4 : 2 }) as unknown as BoardInfo,
);
const find = (id: string): ModeInfo => {
  const found = MODES.find((entry) => entry.id === id);
  if (!found) throw new Error(`no mode ${id}`);
  return found;
};
const standing = (rule: string, choice: string) => ruleStanding(find(rule), parseCombo(choice, MODES), MODES, BOARDS);

describe('rules that go together', () => {
  it('says how each rule stands to the ones chosen', () => {
    expect(standing('fog', 'classic')).toEqual({ kind: 'open' });
    expect(standing('fog', 'classic+fog')).toEqual({ kind: 'chosen' });
    expect(standing('fog', 'classic+forest')).toEqual({ kind: 'implied', by: find('forest') });
    expect(standing('checks', 'classic+fog')).toEqual({
      kind: 'clash',
      clash: { other: find('fog'), reason: 'vì fog' },
    });
    // The other rule may be the one that names the clash.
    expect(standing('fog', 'classic+checks')).toMatchObject({
      kind: 'clash',
      clash: { other: { id: 'checks' }, reason: 'vì checks' },
    });
    // Each goes with what is chosen, but no board takes both.
    expect(standing('cross', 'classic+river')).toEqual({ kind: 'no-board' });
    setLanguage('en');
    expect(standing('checks', 'classic+fog')).toMatchObject({ clash: { reason: 'because of fog' } });
  });

  it('has one number of ranks at a time', () => {
    expect(standing('ranks4', 'classic+ranks3')).toEqual({ kind: 'open' });
    expect(withRule(parseCombo('classic+ranks3+fog', MODES), find('ranks4'), MODES)).toEqual({
      armies: ['classic'],
      rules: ['fog', 'ranks4'],
    });
    expect(withRule(parseCombo('classic+fog', MODES), find('fog'), MODES).rules).toEqual(['fog']);
  });

  it('never puts two rules that clash, or an idle one, in one game', () => {
    expect(fittingRules(['classic'], ['fog', 'checks'], MODES)).toEqual(['fog']);
    expect(fittingRules(['classic'], ['checks', 'fog', 'river'], MODES)).toEqual(['checks', 'river']);
    // An army for each side needs pieces that are drawn: by the army, or for the front rank.
    expect(fittingRules(['classic'], ['uneven'], MODES)).toEqual([]);
    expect(fittingRules(['custom'], ['uneven'], MODES)).toEqual(['uneven']);
    expect(fittingRules(['classic'], ['uneven', 'front'], MODES)).toEqual(['uneven', 'front']);
    expect(fittingRules(['custom'], ['shuffle', 'uneven'], MODES)).toEqual(['shuffle']);
    expect(comboId(['custom'], ['uneven', 'shuffle', 'river'], MODES)).toBe('custom+uneven+river');
    // A choice kept from before the rules were told apart.
    expect(repairCombo('classic+fog+checks+uneven', MODES)).toBe('classic+fog');
    expect(repairCombo('custom+fog+river', MODES)).toBe('custom+fog+river');
    expect(repairCombo('preset', MODES)).toBe('preset');
  });

  it('moves to a board that takes the rules, and stays when it can', () => {
    const board = (choice: string, current: string) => boardFor(parseCombo(choice, MODES), current, MODES, BOARDS);
    expect(board('classic+fog', 'square-8')).toBe('square-8');
    expect(board('classic+river', 'square-8')).toBe('square-10');
    expect(board('classic+fog', 'cross-12')).toBe('cross-12');
    expect(board('classic+river', 'cross-12')).toBe('square-10');
    expect(board('classic+river+cross', 'square-8')).toBeNull();
  });

  it('knows the rules that draw the pieces themselves', () => {
    expect(arrangingRules('custom+shuffle+fog', MODES).map((entry) => entry.id)).toEqual(['shuffle']);
    expect(arrangingRules('classic+fog', MODES)).toEqual([]);
  });
});

const tile = (id: string, patch: Partial<TileInfo> = {}): TileInfo => ({
  id,
  name: `tên ${id}`,
  name_en: `name ${id}`,
  symbol: '#',
  enter: 'all',
  enter_tags: [],
  pass: 'all',
  pass_tags: [],
  explodes: 0,
  broken_by: [],
  sight: 0,
  conceals: false,
  sanctuary: false,
  slows: false,
  transforms_to: '',
  switch: false,
  flips_to: '',
  fatal: false,
  trodden_to: '',
  crumbles_to: '',
  ...patch,
});
const at = (name: string): Square => ({ file: name.charCodeAt(0) - 97, rank: Number(name.slice(1)) - 1 });
const INFO = {
  width: 3,
  height: 3,
  geometry: 'square',
  players: 2,
  pieces: [{ id: 'dragon', name: 'Rồng', name_en: 'Dragon' }],
  tiles: [
    tile('plain'),
    tile('rock', { enter: 'none', pass: 'none' }),
    tile('void'),
    tile('treasure', { transforms_to: 'dragon' }),
    tile('current_north', { drift: [0, 1] }),
    tile('lava', { fatal: true }),
  ],
  portals: [
    { a: at('a1'), b: at('c3'), one_way: false },
    { a: at('b1'), b: at('b3'), one_way: true },
  ],
  zones: [],
} as unknown as VariantInfo;
// a1 b1 c1 / a2 b2 c2 / a3 b3 c3
const VIEW = {
  width: 3,
  height: 3,
  perspective: 'White',
  tiles: [0, 0, 1, 2, 3, 4, 0, 0, 0],
  portals: undefined,
} as unknown as PlayerView;

describe('the things on the board, explained', () => {
  it('has a word and a sentence for every tile of the catalog, in both languages', () => {
    const ids = Object.keys(TILE_FILES)
      .map((path) => path.replace(/^.*\/|\.toml$/g, ''))
      .filter((id) => id !== 'plain');
    expect(ids.length).toBeGreaterThan(20);
    for (const language of ['vi', 'en'] as const) {
      setLanguage(language);
      for (const id of ids) {
        expect(strings.tileBrief(id), `${language}: ${id}`).toBeTruthy();
        expect(strings.tileTip(id), `${language}: ${id}`).toBeTruthy();
      }
    }
  });

  it('tells what lies on a square, and nothing of an ordinary one', () => {
    expect(groundNotes(INFO, VIEW, at('b2'))).toMatchObject([
      { id: 'treasure', name: 'tên treasure', brief: strings.tileBecomes('Rồng') },
    ]);
    expect(groundNotes(INFO, VIEW, at('c1'))).toMatchObject([
      { id: 'rock', brief: strings.tileBrief('rock'), tip: strings.tileTip('rock') },
    ]);
    expect(groundNotes(INFO, VIEW, at('a3'))).toEqual([]);
    // A square that is no part of the board says nothing.
    expect(groundNotes(INFO, VIEW, at('a2'))).toEqual([]);
    // The arrow of a current is drawn as it points on the screen.
    expect(groundNotes(INFO, VIEW, at('c2'), 'White')[0]?.symbol).toBe('↑');
    expect(groundNotes(INFO, VIEW, at('c2'), 'Black')[0]?.symbol).toBe('↓');
    // A tile nobody has written about still says its rule.
    const lava = { ...VIEW, tiles: [0, 0, 5, 0, 0, 0, 0, 0, 0] } as PlayerView;
    const [note] = groundNotes(INFO, lava, at('c1'));
    expect(note?.brief).toBe(note?.rule);
    expect(note?.tip).toBe(note?.rule);
  });

  it('tells where a portal leads from each of its ends', () => {
    expect(groundNotes(INFO, VIEW, at('a1'))).toMatchObject([
      { id: 'portal', name: strings.portalName(1), brief: strings.portalTo('c3'), portals: [0] },
    ]);
    expect(groundNotes(INFO, VIEW, at('c3'))).toMatchObject([{ brief: strings.portalTo('a1') }]);
    // Nobody goes in at the far end of a one-way portal.
    expect(groundNotes(INFO, VIEW, at('b1'))).toMatchObject([{ brief: strings.portalTo('b3') }]);
    expect(groundNotes(INFO, VIEW, at('b3'))).toMatchObject([{ brief: strings.portalOutBrief('b1') }]);
  });

  it('lists each sort of thing on the board once', () => {
    expect(mapNotes(INFO, VIEW).map((note) => note.id)).toEqual(['rock', 'treasure', 'current_north', 'portal']);
    const bare = { ...INFO, portals: [] } as unknown as VariantInfo;
    expect(mapNotes(bare, { ...VIEW, tiles: Array(9).fill(0) as number[] })).toEqual([]);
    expect(tileBrief({ id: 'watchtower', sight: 3 })).toBe(strings.tileSees(3));
  });
});

describe('the way a game was drawn', () => {
  const game = {
    event: 'x',
    date: new Date(2026, 11, 22),
    white: 'a',
    black: 'b',
    variant: 'v',
    moves: [],
    outcome: undefined,
    mode: 'classic+terrain',
    board: 'square-10',
    seed: 7,
  };

  it('is written down with the game, and read back with it', () => {
    const text = pgnText({ ...game, edition: DRAWING_EDITION });
    expect(text).toContain(`[Edition "${DRAWING_EDITION}"]`);
    expect(pgnOrigin(text)).toEqual({
      seed: 7,
      edition: DRAWING_EDITION,
      setup: { mode: 'classic+terrain', board: 'square-10' },
    });
  });

  it('is not made up for a game copied before roadmap 34', () => {
    const text = pgnText(game);
    expect(text).not.toContain('Edition');
    expect(pgnOrigin(text)).toEqual({ seed: 7, setup: { mode: 'classic+terrain', board: 'square-10' } });
    expect(pgnOrigin('rnbqkbnr/8/8/8/8/8/8/RNBQKBNR w - - 0 1')).toEqual({});
  });
});
