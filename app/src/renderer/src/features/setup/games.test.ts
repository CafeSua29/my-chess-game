import { describe, expect, it } from 'vitest';
import type { BoardInfo, ModeInfo, VariantSummary } from '../../../../shared/protocol/index';
import { GAMES, TWISTS, boardGroups, chooseGame, gameAvailable, gameOf, gameOfVariant } from './games';
import { GAME_NAMES, GAME_NOTES } from '../../shared/i18n/setupStrings';

const BOARDS = [
  'square-8',
  'square-10',
  'xiangqi',
  'shogi',
  'minishogi',
  'chu-shogi',
  'janggi',
  'makruk',
  'shatranj',
  'courier',
  'capablanca',
  'cross-14',
  'hex-11',
];
const board = (id: string): BoardInfo =>
  ({
    id,
    name: id,
    width: 8,
    height: 8,
    players: id === 'cross-14' ? 4 : 2,
    shape: id.startsWith('hex') ? 'hexagon' : id.startsWith('cross') ? 'cross' : 'rectangle',
    ...(/^(square|cross|hex)/.test(id) ? {} : { base: id }),
  }) as unknown as BoardInfo;
const mode = (id: string, layer: 'army' | 'rule', boards = BOARDS): ModeInfo =>
  ({ id, name: id, layer, boards, clashes: [] }) as unknown as ModeInfo;
const boards = BOARDS.map(board);
const modes = [
  mode('classic', 'army'),
  mode('custom', 'army'),
  mode('fog', 'rule'),
  mode('shuffle', 'rule', ['square-8']),
  mode('uneven', 'rule'),
];
const variants = ['checkers', 'three-kingdoms', 'crazyhouse', 'xiangqi'].map(
  (id) => ({ id }) as unknown as VariantSummary,
);
const settings = { mode: 'classic', board: 'square-8', variant: 'fog' };

describe('the kinds of chess', () => {
  it('gives every card a name and a line of its own in both languages', () => {
    const ids = [...GAMES, ...TWISTS].map((game) => game.id);
    expect(new Set(ids).size).toBe(ids.length);
    for (const id of ids) {
      for (const texts of [GAME_NAMES.vi, GAME_NAMES.en, GAME_NOTES.vi, GAME_NOTES.en])
        expect(texts[id], id).toBeTruthy();
    }
  });

  it('offers what the catalog has', () => {
    const offered = [...GAMES, ...TWISTS]
      .filter((game) => gameAvailable(game, modes, boards, variants))
      .map((game) => game.id);
    expect(offered).toEqual([
      'chess',
      'xiangqi',
      'shogi',
      'janggi',
      'makruk',
      'ancient',
      'checkers',
      'kingdoms',
      'fog',
      'shuffle',
      'crazyhouse',
      'random-armies',
      'four-players',
    ]);
  });

  it('sets the rules and the board of the game, or of the kind of it that was picked', () => {
    const shogi = GAMES.find((game) => game.id === 'shogi')!;
    expect(chooseGame(shogi, settings)).toEqual({ mode: 'classic', board: 'shogi', variant: 'fog' });
    expect(chooseGame(shogi, settings, 'minishogi').board).toBe('minishogi');
    expect(chooseGame(shogi, settings, 'xiangqi').board).toBe('shogi');
    const checkers = GAMES.find((game) => game.id === 'checkers')!;
    expect(chooseGame(checkers, settings, 'draughts-10')).toEqual({
      mode: 'preset',
      board: 'square-8',
      variant: 'draughts-10',
    });
    const facedown = GAMES.find((game) => game.id === 'facedown')!;
    expect(chooseGame(facedown, settings).variant).toBe('xiangqi-facedown');
    expect(chooseGame(facedown, settings, 'standard-facedown').variant).toBe('standard-facedown');
  });

  it('knows the game the settings are on, and when it was changed', () => {
    const at = (patch: Partial<typeof settings>) => {
      const found = gameOf({ ...settings, ...patch }, modes);
      return found && [found.game.id, found.plain];
    };
    expect(at({})).toEqual(['chess', true]);
    expect(at({ board: 'xiangqi' })).toEqual(['xiangqi', true]);
    expect(at({ board: 'xiangqi', mode: 'classic+fog' })).toEqual(['xiangqi', false]);
    expect(at({ board: 'minishogi' })).toEqual(['shogi', true]);
    expect(at({ mode: 'classic+fog' })).toEqual(['fog', true]);
    expect(at({ mode: 'custom' })).toEqual(['chess', false]);
    expect(at({ board: 'square-10' })).toBeNull();
    expect(at({ mode: 'preset', variant: 'checkers' })).toEqual(['checkers', true]);
    expect(at({ mode: 'preset', variant: 'xiangqi-facedown' })).toEqual(['facedown', true]);
    expect(at({ mode: 'preset', variant: 'standard-facedown' })).toEqual(['facedown', true]);
    expect(at({ mode: 'preset', variant: 'rocks-fog' })).toBeNull();
    expect(at({ mode: 'kingdoms' })).toEqual(['kingdoms', true]);
    expect(at({ mode: 'kingdoms+fog' })).toEqual(['kingdoms', false]);
  });

  it('tells which game was played from the id of its variant', () => {
    const of = (id: string) => gameOfVariant(id, boards)?.id ?? null;
    expect(['standard', 'classic-square-8'].map(of)).toEqual(['chess', 'chess']);
    expect(['xiangqi', 'classic-xiangqi', 'minishogi', 'courier'].map(of)).toEqual([
      'xiangqi',
      'xiangqi',
      'shogi',
      'ancient',
    ]);
    expect(['draughts-10', 'three-kingdoms', 'three-kingdoms-fog', 'red-cliffs', 'crazyhouse'].map(of)).toEqual([
      'checkers',
      'kingdoms',
      'kingdoms',
      'kingdoms',
      'crazyhouse',
    ]);
    expect(['classic_fog-square-8', 'fog', 'classic-cross-14'].map(of)).toEqual(['fog', 'fog', 'four-players']);
    // Put together by hand: no game of its own.
    expect(['classic_fog-xiangqi', 'custom-square-8', 'classic-square-10', 'rocks-fog'].map(of)).toEqual([
      null,
      null,
      null,
      null,
    ]);
  });

  it('groups the boards: chess, the other games, the other shapes', () => {
    const two = boardGroups(boards, 2);
    expect(two.chess.map((entry) => entry.id)).toEqual(['square-8', 'square-10']);
    expect(two.games).toHaveLength(9);
    expect(two.shapes.map((entry) => entry.id)).toEqual(['hex-11']);
    expect(boardGroups(boards, 4).shapes.map((entry) => entry.id)).toEqual(['cross-14']);
  });
});
