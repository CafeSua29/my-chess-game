// The games of the first setup step (roadmap 28): one card per kind of chess, played at once with
// its own board, pieces and rules, or changed in the steps that follow.
import type { BoardInfo, ModeInfo, VariantSummary } from '../../../../shared/protocol/index';
import { COMBINE, KINGDOMS_MODE, PRESET_MODE, parseCombo, setupVariantId } from '../../shared/lib/logic';

/** The army mode that plays a board with the pieces that belong to it. */
export const OWN_PIECES = 'classic';

export interface GameChoice {
  id: string;
  /** What the card shows: a chess piece, the character of a token, an emblem or a tile. */
  art: { kind: string } | { token: string; shape: 'disc' | 'koma' } | { icon: string } | { tile: string };
  /** What a click on the card plays. */
  mode: string;
  board?: string;
  variant?: string;
  /** The other sizes and ready-made kinds of the same game, chosen on the card. */
  boards?: readonly string[];
  variants?: readonly string[];
}

/** The kinds of chess, the best known first. */
export const GAMES: readonly GameChoice[] = [
  { id: 'chess', art: { kind: 'knight' }, mode: OWN_PIECES, board: 'square-8' },
  { id: 'xiangqi', art: { token: '帥', shape: 'disc' }, mode: OWN_PIECES, board: 'xiangqi' },
  {
    id: 'facedown',
    art: { token: '？', shape: 'disc' },
    mode: PRESET_MODE,
    variant: 'xiangqi-facedown',
    variants: ['xiangqi-facedown', 'standard-facedown', 'banqi'],
  },
  {
    id: 'shogi',
    art: { token: '玉', shape: 'koma' },
    mode: OWN_PIECES,
    board: 'shogi',
    boards: ['shogi', 'minishogi', 'chu-shogi'],
  },
  { id: 'janggi', art: { token: '楚', shape: 'disc' }, mode: OWN_PIECES, board: 'janggi' },
  { id: 'makruk', art: { icon: 'elephant' }, mode: OWN_PIECES, board: 'makruk' },
  {
    id: 'ancient',
    art: { icon: 'crown' },
    mode: OWN_PIECES,
    board: 'shatranj',
    boards: ['shatranj', 'courier', 'capablanca'],
  },
  {
    id: 'checkers',
    art: { icon: 'checker' },
    mode: PRESET_MODE,
    variant: 'checkers',
    variants: ['checkers', 'checkers-10', 'draughts-10'],
  },
  {
    id: 'commander',
    art: { icon: 'star' },
    mode: PRESET_MODE,
    variant: 'commander-chess',
    variants: ['commander-chess', 'commander-total', 'commander-fog', 'commander-total-fog'],
  },
  { id: 'kingdoms', art: { token: '魏', shape: 'disc' }, mode: KINGDOMS_MODE },
];

/** Chess with one twist, played at once: the variants a chess player asks for first. */
export const TWISTS: readonly GameChoice[] = [
  { id: 'fog', art: { icon: 'blink' }, mode: 'classic+fog', board: 'square-8' },
  { id: 'shuffle', art: { icon: 'gem' }, mode: 'classic+shuffle', board: 'square-8' },
  { id: 'crazyhouse', art: { icon: 'helmet' }, mode: PRESET_MODE, variant: 'crazyhouse' },
  { id: 'hill', art: { icon: 'crown' }, mode: PRESET_MODE, variant: 'hill' },
  { id: 'three-check', art: { icon: 'star' }, mode: PRESET_MODE, variant: 'three-check' },
  { id: 'atomic', art: { icon: 'bomb' }, mode: PRESET_MODE, variant: 'atomic' },
  { id: 'duck', art: { tile: 'duck' }, mode: PRESET_MODE, variant: 'duck' },
  { id: 'horde', art: { kind: 'pawn' }, mode: PRESET_MODE, variant: 'horde' },
  { id: 'racing-kings', art: { icon: 'flag' }, mode: PRESET_MODE, variant: 'racing-kings' },
  { id: 'random-armies', art: { icon: 'wizard' }, mode: 'custom+uneven', board: 'square-8' },
  { id: 'bughouse', art: { kind: 'king' }, mode: PRESET_MODE, variant: 'bughouse' },
  { id: 'four-players', art: { kind: 'queen' }, mode: OWN_PIECES, board: 'cross-14' },
];

/** The part of the settings a game card sets. */
export interface GameSettings {
  mode: string;
  board: string;
  variant: string;
}

/** Whether every part of the choice is in the catalog. */
export function gameAvailable(
  game: GameChoice,
  modes: readonly ModeInfo[],
  boards: readonly BoardInfo[],
  variants: readonly VariantSummary[],
): boolean {
  if (game.mode === PRESET_MODE) return variants.some((variant) => variant.id === game.variant);
  if (game.mode === KINGDOMS_MODE) return variants.some((variant) => variant.id === 'three-kingdoms');
  const parts = game.mode.split(COMBINE);
  return (
    parts.every((part) => modes.some((mode) => mode.id === part && mode.boards.includes(game.board ?? ''))) &&
    boards.some((board) => board.id === game.board)
  );
}

/** What a click on `game` makes of the settings: its own rules and board, or the size or kind of
 * it that was chosen before. */
export function chooseGame(game: GameChoice, current: GameSettings, pick?: string): GameSettings {
  const variant = pick !== undefined && game.variants?.includes(pick) ? pick : game.variant;
  const board = pick !== undefined && game.boards?.includes(pick) ? pick : game.board;
  return { mode: game.mode, board: board ?? current.board, variant: variant ?? current.variant };
}

/** The card the settings are on: the game itself, untouched, or the game its board belongs to. */
export function gameOf(
  settings: GameSettings,
  modes: readonly ModeInfo[],
): { game: GameChoice; plain: boolean } | null {
  for (const game of [...TWISTS, ...GAMES]) {
    if (game.mode !== settings.mode) continue;
    if (game.mode === KINGDOMS_MODE) return { game, plain: true };
    if (game.mode === PRESET_MODE) {
      if ((game.variants ?? [game.variant]).includes(settings.variant)) return { game, plain: true };
    } else if ((game.boards ?? [game.board]).includes(settings.board)) return { game, plain: true };
  }
  if (settings.mode === PRESET_MODE) return null;
  const { armies } = parseCombo(settings.mode, modes);
  if (armies[0] === KINGDOMS_MODE) return { game: GAMES[GAMES.length - 1], plain: false };
  const home = GAMES.find((game) => game.mode === OWN_PIECES && (game.boards ?? [game.board]).includes(settings.board));
  return home ? { game: home, plain: false } : null;
}

/** The ready-made variants that are one of the games under their own id. */
const SAME_GAME: Readonly<Record<string, string>> = {
  standard: 'chess',
  fog: 'fog',
  'three-kingdoms-fog': 'kingdoms',
  'red-cliffs': 'kingdoms',
};

/** The game a finished game belongs to, by the id of the variant that was played; null for chess
 * put together by hand. */
export function gameOfVariant(id: string, boards: readonly BoardInfo[]): GameChoice | null {
  const all = [...GAMES, ...TWISTS];
  const same = SAME_GAME[id];
  if (same) return all.find((game) => game.id === same) ?? null;
  return (
    all.find((game) => {
      if (game.mode === PRESET_MODE) return (game.variants ?? [game.variant]).includes(id);
      if (game.mode === KINGDOMS_MODE) return id === 'three-kingdoms';
      // A board of another game answers to the id of that game as well as to that of the setup.
      return (game.boards ?? [game.board ?? '']).some((board) =>
        [
          setupVariantId({ mode: game.mode, board, variant: '' }, boards),
          setupVariantId({ mode: game.mode, board, variant: '' }),
        ].includes(id),
      );
    }) ?? null
  );
}

/** The boards of the board step in groups: those of chess by size, those of the other games, and
 * those of another shape. */
export function boardGroups(
  boards: readonly BoardInfo[],
  players: number,
): { chess: BoardInfo[]; games: BoardInfo[]; shapes: BoardInfo[] } {
  const seated = boards.filter((board) => board.players === players);
  const chess = seated.filter((board) => !board.base && board.shape === 'rectangle' && players === 2);
  const games = seated.filter((board) => board.base);
  return { chess, games, shapes: seated.filter((board) => !chess.includes(board) && !games.includes(board)) };
}
