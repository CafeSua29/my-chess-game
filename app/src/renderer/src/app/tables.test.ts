// Roadmap 46: half chess with covered pieces (banqi), two teams at two tables (bughouse), and what one
// player of a room gives the other.
import { afterEach, describe, expect, it, vi } from 'vitest';
import type {
  Color,
  Move,
  PieceInfo,
  PlayerView,
  PuzzleView,
  VariantInfo,
  ViewCell,
} from '../../../shared/protocol/index';
import { usesToken } from '../shared/board/art';
import { ROOM_TIME_PARTS, partOfTime } from '../shared/lib/clocks';
import { chosenRoomOdds } from '../features/setup/HandicapField';
import {
  FLIP,
  boardRows,
  callKinds,
  colorName,
  flipMove,
  handOf,
  hasSecrets,
  kingdomGlyph,
  mayLieUnder,
  outcomeText,
  puzzleStory,
  resultScore,
  sameSide,
  sharedOutcomeText,
  squareName,
  tableSeats,
  teamNames,
  teamsOf,
  toggledCall,
} from '../shared/lib/logic';
import { obstacleText } from '../features/match/obstacle';
import { roomOddsText } from '../features/online/OnlinePanel';
import { DEFAULT_SETTINGS, loadSettings } from '../shared/lib/settings';
import { setLanguage, strings } from '../shared/i18n/strings';

afterEach(() => {
  setLanguage('vi');
  vi.unstubAllGlobals();
});

const sq = (name: string) => ({ file: name.charCodeAt(0) - 97, rank: Number(name.slice(1)) - 1 });

const TEAMS = { benedict: false, players: 4, partners: ['Red', 'Blue', 'White', 'Black'] as Color[] };
const BUGHOUSE = {
  id: 'bughouse',
  width: 18,
  height: 8,
  geometry: 'square',
  frames: Array.from({ length: 4 }, () => ({
    m: [
      [1, 0],
      [0, 1],
    ],
    t: [0, 0],
  })),
  pieces: [],
  drops: {},
  ...TEAMS,
} as unknown as VariantInfo;

const BANQI = {
  id: 'banqi',
  fog: false,
  max_hidden: 0,
  facedown: true,
  covered: 'banqi_covered',
  benedict: false,
  quiet_limit: 80,
  pieces: ['general', 'soldier'].map((id) => ({ id, name: id, name_en: id }) as PieceInfo),
};

/** a1 covered, b1 a red general that was turned up, c1 empty. */
function halfBoard(colors: Color[]): PlayerView {
  const cells: ViewCell[] = [
    { type: 'Piece', color: 'Yellow', kind: 'banqi_covered', hidden: false },
    { type: 'Piece', color: 'White', kind: 'general', hidden: false },
    { type: 'Empty' },
  ];
  const flip: Move = { from: sq('a1'), to: sq('a1'), action: FLIP };
  return {
    width: 3,
    height: 1,
    perspective: 'White',
    cells,
    legal_moves: [flip, { from: sq('b1'), to: sq('c1') }],
    facedown: {
      squares: [sq('a1')],
      real: [],
      pools: colors.map((color) => ({
        color,
        pieces: [{ kind: 'soldier', count: 1 }, ...(color === 'Black' ? [{ kind: 'general', count: 1 }] : [])],
      })),
    },
  } as unknown as PlayerView;
}

describe('covered pieces', () => {
  it('are no secret of a player: nobody knows more than the others', () => {
    expect(hasSecrets(BANQI)).toBe(false);
    expect(hasSecrets({ ...BANQI, covered: undefined })).toBe(true);
    expect(hasSecrets({ ...BANQI, fog: true })).toBe(true);
  });

  it('are the pieces of a xiangqi set, once turned up', () => {
    expect(usesToken('banqi')).toBe(true);
    const names = ['general', 'advisor', 'elephant', 'chariot', 'horse', 'cannon', 'soldier'];
    const written = (color: Color) => names.map((name) => kingdomGlyph(`banqi_${name}`, color)).join('');
    expect([written('White'), written('Black')]).toEqual(['帥仕相俥傌炮兵', '將士象車馬砲卒']);
    expect(kingdomGlyph('banqi_covered', 'Yellow')).toBeUndefined();
  });

  it('are turned up by the move of the host, on their own square only', () => {
    const view = halfBoard(['White', 'Black']);
    expect(flipMove(view, sq('a1'))).toMatchObject({ action: FLIP });
    expect(flipMove(view, sq('b1'))).toBeUndefined();
    expect(flipMove({ legal_moves: [] }, sq('a1'))).toBeUndefined();
  });

  it('may be of either side: what is left of both lies under them', () => {
    const view = halfBoard(['White', 'Black']);
    expect(mayLieUnder(view, 'Yellow')).toEqual([
      { kind: 'soldier', count: 2 },
      { kind: 'general', count: 1 },
    ]);
    expect(mayLieUnder(view, 'Black')).toEqual([
      { kind: 'soldier', count: 1 },
      { kind: 'general', count: 1 },
    ]);
    const open = { ...view, facedown: { ...view.facedown!, squares: [] } };
    expect(mayLieUnder(open, 'Yellow')).toEqual([]);
  });

  it('end a game that goes nowhere after forty moves, not fifty', () => {
    const draw = { type: 'Draw', reason: 'fifty_moves' } as const;
    expect(outcomeText(draw, 'White', BANQI)).toBe(strings.drawByQuietLimit(40));
    expect(sharedOutcomeText(draw, BANQI)).toBe(strings.drawByQuietLimit(40));
    expect(outcomeText(draw, 'White', { benedict: false })).toBe(strings.drawByFiftyMoves);
  });

  it('have words of their own for what cannot be done', () => {
    const names = { piece: 'Tướng', target: 'Tốt', by: '' };
    for (const language of ['vi', 'en'] as const) {
      setLanguage(language);
      const texts = (['not_prey', 'covered'] as const).map((kind) =>
        obstacleText({ kind } as Parameters<typeof obstacleText>[0], names),
      );
      expect(new Set(texts).size).toBe(2);
      for (const text of texts) expect(text.length).toBeGreaterThan(10);
    }
  });
});

describe('two teams', () => {
  it('are White and Red against Black and Blue', () => {
    expect(teamsOf(TEAMS)).toEqual([
      ['White', 'Red'],
      ['Black', 'Blue'],
    ]);
    expect(teamNames(TEAMS)).toEqual(
      [
        ['Trắng', 'Đỏ'],
        ['Đen', 'Lam'],
      ].map((names) => strings.joinList(names)),
    );
    expect([
      sameSide(TEAMS, 'White', 'Red'),
      sameSide(TEAMS, 'White', 'Black'),
      sameSide(TEAMS, 'Blue', 'Blue'),
    ]).toEqual([true, false, true]);
    // Without teams everybody plays alone.
    expect(sameSide({}, 'White', 'Red')).toBe(false);
    expect(teamsOf({})).toEqual([]);
  });

  it('sit so that everybody is below the board they play on', () => {
    expect(tableSeats({}, 'White')).toBeNull();
    for (const [near, far] of [
      ['White', 'Blue'],
      ['Red', 'Black'],
      ['Black', 'Red'],
      ['Blue', 'White'],
    ] as const) {
      const seats = tableSeats(TEAMS, near)!;
      expect(seats.top[seats.bottom.indexOf(near)]).toBe(far);
      // The board on screen: the men of the player stand on the lower ranks of that half.
      const rows = boardRows(BUGHOUSE, near);
      expect([rows.length, rows[0].length]).toEqual([8, 18]);
      const corner = squareName(rows[7][seats.bottom.indexOf(near) === 0 ? 0 : 17]);
      expect(corner).toBe({ White: 'a1', Red: 'r1', Black: 'r8', Blue: 'a8' }[near]);
    }
  });

  it('see the hands of all four, and win or lose together', () => {
    const hands = (['White', 'Black', 'Red', 'Blue'] as Color[]).map((color, index) => ({
      color,
      pieces: [{ kind: 'pawn', count: index + 1 }],
    }));
    const view = { perspective: 'White', hand: hands[0].pieces, hands } as unknown as PlayerView;
    expect(handOf(BUGHOUSE, view, 'Blue')).toEqual([{ kind: 'pawn', count: 4 }]);
    const won = { type: 'Win', winner: 'Red', reason: 'royal_captured' } as const;
    const how = strings.winReason('royal_captured');
    expect(outcomeText(won, 'White', TEAMS)).toBe(strings.teamWon(how));
    expect(outcomeText(won, 'Blue', TEAMS)).toBe(strings.teamLost(strings.joinList(['Trắng', 'Đỏ']), how));
    expect(sharedOutcomeText(won, TEAMS)).toContain('Trắng');
    expect(resultScore(won, TEAMS)).toBe(strings.colorWins(strings.joinList(['Trắng', 'Đỏ'])));
  });
});

describe('what partners ask each other for (roadmap 48)', () => {
  it('is every piece that changes hands, not the king', () => {
    const pieces = ['pawn', 'king', 'knight'].map((id) => ({ id, royal: id === 'king' }) as PieceInfo);
    expect(callKinds({ pieces }).map((piece) => piece.id)).toEqual(['pawn', 'knight']);
  });

  it('is put on a list and taken off it again, without touching the other list', () => {
    const none = { wants: [], keep: ['queen'] };
    const one = toggledCall(none, 'wants', 'knight');
    expect(one).toEqual({ wants: ['knight'], keep: ['queen'] });
    expect(toggledCall(one, 'wants', 'rook').wants).toEqual(['knight', 'rook']);
    expect(toggledCall(one, 'wants', 'knight')).toEqual(none);
    expect(toggledCall(one, 'keep', 'queen')).toEqual({ wants: ['knight'], keep: [] });
    expect(none).toEqual({ wants: [], keep: ['queen'] });
  });
});

describe('what one player of a room gives the other', () => {
  const choice = { mode: 'preset', board: 'classic', variant: 'standard' };
  const clock = { initial_ms: 600_000, increment_ms: 5000 };
  const odds = (patch: object) => ({
    ...DEFAULT_SETTINGS,
    onlineOdds: 'me' as const,
    onlineHandicap: '',
    onlineTimePart: 1,
    ...patch,
  });

  it('is less time for the one of the two', async () => {
    expect(await chosenRoomOdds(odds({ onlineTimePart: 2 }), choice, clock, false)).toEqual({
      creator: true,
      initial_ms: 300_000,
    });
    expect(await chosenRoomOdds(odds({ onlineOdds: 'them', onlineTimePart: 4 }), choice, clock, false)).toEqual({
      creator: false,
      initial_ms: 150_000,
    });
  });

  it('is nothing at all when nothing was chosen', async () => {
    expect(await chosenRoomOdds(odds({ onlineOdds: 'none', onlineTimePart: 4 }), choice, clock, true)).toBeUndefined();
    expect(await chosenRoomOdds(odds({}), choice, clock, false)).toBeUndefined();
    expect(await chosenRoomOdds(odds({ onlineTimePart: 2 }), choice, undefined, false)).toBeUndefined();
  });

  it('is a part of the time that the host takes', () => {
    expect(ROOM_TIME_PARTS.map((part) => partOfTime(clock, part))).toEqual([undefined, 300_000, 150_000]);
    expect(partOfTime({ initial_ms: 20_000, increment_ms: 0 }, 4)).toBe(10_000);
    expect(partOfTime({ initial_ms: 0, increment_ms: 10_000 }, 2)).toBeUndefined();
  });

  it('is told to both of them, by name', () => {
    const person = (color: Color, name: string, you: boolean) => ({ color, name, you, connected: true, ready: true });
    const view = (you: number, given: object) => ({
      role: 'host' as const,
      view: {
        people: [person('White', 'An', you === 0), person('Black', 'Bình', you === 1)],
        watching: false,
        odds: given,
      } as never,
    });
    expect(roomOddsText(view(0, undefined as never))).toBeNull();
    const texts = [0, 1].map((you) =>
      roomOddsText(view(you, { creator: true, initial_ms: 300_000, white: [], black: [] })),
    );
    expect(new Set(texts).size).toBe(2);
    for (const text of texts) expect(text).toContain('5:00');
  });

  it('is kept in the settings, when it is a choice there is', () => {
    const stored = (saved: object): void => {
      vi.stubGlobal('localStorage', { getItem: () => JSON.stringify(saved), setItem: () => undefined });
    };
    stored({ onlineOdds: 'everybody', onlineTimePart: 3, onlineHandicap: 7 });
    const { onlineOdds, onlineTimePart, onlineHandicap } = loadSettings();
    expect({ onlineOdds, onlineTimePart, onlineHandicap }).toEqual({
      onlineOdds: 'none',
      onlineTimePart: 1,
      onlineHandicap: '',
    });
    stored({ onlineOdds: 'them', onlineTimePart: 4, onlineHandicap: 'queen' });
    expect(loadSettings()).toMatchObject({ onlineOdds: 'them', onlineTimePart: 4, onlineHandicap: 'queen' });
  });
});

describe('the task of a puzzle', () => {
  const puzzle = (patch: object): PuzzleView =>
    ({ state: 'solving', found: 0, mate: 2, solver: 'White', board: { view: {} }, ...patch }) as unknown as PuzzleView;
  const chess = { win: 'checkmate', geometry: 'square', players: 2, pieces: [] as VariantInfo['pieces'] } as const;

  it('is to mate, to win a race, or to take the king', () => {
    expect(puzzleStory(puzzle({}), chess)).toBe(strings.puzzleTask('Trắng', 2));
    expect(puzzleStory(puzzle({}), { ...chess, kingless: 'White' })).toBe(strings.puzzleTaskWin('Trắng', 2));
    expect(puzzleStory(puzzle({}), { ...chess, win: 'capture_royal', duck: true })).toBe(
      strings.puzzleTaskTake('Trắng', 2),
    );
    expect(strings.puzzleTaskTake('Trắng', 1)).not.toContain('1');
  });

  it('is to take everything in banqi, and to mate as a team in bughouse', () => {
    expect(puzzleStory(puzzle({}), { ...chess, win: 'capture_all' })).toBe(strings.puzzleTaskWin('Trắng', 2));
    const teams = { ...chess, win: 'capture_royal' as const, players: 4, partners: TEAMS.partners };
    for (const language of ['vi', 'en'] as const) {
      setLanguage(language);
      const [white, red] = [colorName('White'), colorName('Red')];
      const team = strings.joinList([white, red]);
      expect(puzzleStory(puzzle({}), teams)).toBe(strings.puzzleTaskTeam(team, white, 2));
      expect(puzzleStory(puzzle({ solver: 'Red', mate: 1 }), teams)).toBe(strings.puzzleTaskTeam(team, red, 1));
      expect(strings.puzzleTaskTeam(team, red, 1)).not.toContain('1');
      // The partner moves next.
      expect(puzzleStory(puzzle({ found: 1, board: { view: { to_move: 'Red' } } }), teams)).toBe(
        strings.puzzleGoOnTeam(red, 1),
      );
      expect(puzzleStory(puzzle({ found: 2, state: 'solved' }), teams)).toBe(strings.puzzleSolvedTeam);
    }
  });

  it('goes on with the duck in the middle of a turn', () => {
    const placing = { view: { continuation: { duck: true } } };
    expect(puzzleStory(puzzle({ board: placing }), { ...chess, win: 'capture_royal', duck: true })).toBe(
      strings.puzzleDuck,
    );
    expect(
      puzzleStory(puzzle({ board: placing, state: 'wrong' }), { ...chess, win: 'capture_royal', duck: true }),
    ).toBe(strings.puzzleWrong);
    expect(puzzleStory(puzzle({ found: 1 }), chess)).toBe(strings.puzzleGoOn(1));
    expect(puzzleStory(puzzle({ found: 2, state: 'solved' }), chess)).toBe(strings.puzzleSolved);
  });
});
