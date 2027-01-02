// Roadmap 45: pieces given away, moves typed and moves read aloud.
import { afterEach, describe, expect, it } from 'vitest';
import { readRect } from '../../../../shared/ipc';
import type {
  Color,
  ModeInfo,
  Move,
  MoveRecord,
  PieceInfo,
  PlacedPiece,
  PlayerView,
  SaveInfo,
  TurnAnalysis,
  VariantInfo,
  ViewCell,
} from '../../../../shared/protocol/index';
import { handicapSquares, handicapsOf, startsTheSame } from '../setup/handicaps';
import { DRAWING_EDITION, DUCK, duckMove, savedOrigin, squareName } from '../../shared/lib/logic';
import { setLetter } from '../../shared/board/pieceSets';
import { boardView } from '../../shared/lib/prepare';
import { asGood, mistakesOf } from './retry';
import { spokenMove, voiceFor } from './speech';
import { setLanguage } from '../../shared/i18n/strings';
import { sameSquares, typedMove } from './typed';

const sq = (name: string) => ({ file: name.charCodeAt(0) - 97, rank: Number(name.slice(1)) - 1 });
const mv = (from: string, to: string, extra: Partial<Move> = {}): Move => ({ from: sq(from), to: sq(to), ...extra });
const piece = (id: string, symbol: string, name: string, value: number, extra: Partial<PieceInfo> = {}): PieceInfo =>
  ({
    id,
    symbol,
    name,
    name_en: id,
    value,
    royal: false,
    castling: false,
    carries: 0,
    airborne: false,
    hero: '',
    moves: [],
    ...extra,
  }) as unknown as PieceInfo;

const CHESS = [
  piece('king', 'K', 'Vua', 0, { royal: true, castling: true }),
  piece('queen', 'Q', 'Hậu', 900),
  piece('rook', 'R', 'Xe', 500),
  piece('bishop', 'B', 'Tượng', 320),
  piece('knight', 'N', 'Mã', 300),
  piece('pawn', 'P', 'Tốt', 100),
];

function variant(pieces: PieceInfo[], changes: Partial<VariantInfo> = {}): VariantInfo {
  return {
    id: 'test',
    width: 8,
    height: 8,
    players: 2,
    win: 'checkmate',
    facedown: false,
    lineups: [],
    losses: [],
    tiles: [],
    pieces,
    ...changes,
  } as unknown as VariantInfo;
}

const placed = (color: Color, list: string): PlacedPiece[] =>
  list.split(' ').map((entry) => {
    const [kind, square] = entry.split('@');
    return { color, piece: kind, square: sq(square) };
  });

const HOME =
  'rook@a1 knight@b1 bishop@c1 queen@d1 king@e1 bishop@f1 knight@g1 rook@h1 pawn@a2 pawn@b2 pawn@c2 pawn@d2 pawn@e2 pawn@f2 pawn@g2 pawn@h2';
const start = (info: VariantInfo, white: string, black: string): { info: VariantInfo; cells: ViewCell[] } => ({
  info,
  cells: boardView(info, [], [...placed('White', white), ...placed('Black', black)]).cells,
});
const chess = (changes: Partial<VariantInfo> = {}) =>
  start(variant(CHESS, changes), HOME, HOME.replace(/2/g, '7').replace(/1/g, '8'));

afterEach(() => setLanguage('vi'));

describe('handicaps', () => {
  const names = (game: ReturnType<typeof chess>, giver: Color, id: string): string[] =>
    handicapSquares(game, giver, id).map(squareName);

  it('offers the pieces of chess from the pawn of the king to queen and rook', () => {
    const offered = handicapsOf(chess(), 'White');
    expect(offered.map((entry) => entry.id)).toEqual([
      'pawn@f',
      'knight',
      'bishop',
      'rook',
      'queen',
      'knight*2',
      'bishop*2',
      'rook*2',
      'rook+knight',
      'queen+rook',
    ]);
    expect(offered[0].label).toBe('Tốt f2');
    expect(offered.find((entry) => entry.id === 'rook+knight')?.label).toBe('Xe + Mã');
    expect(names(chess(), 'White', 'rook')).toEqual(['a1']);
    expect(names(chess(), 'Black', 'knight*2')).toEqual(['b8', 'g8']);
    expect(names(chess(), 'Black', 'pawn@f')).toEqual(['f7']);
    expect(names(chess(), 'Black', 'dragon')).toEqual([]);
  });

  it('gives the lance on the own left in shogi', () => {
    const shogi = variant([piece('king', 'K', 'Vương', 0, { royal: true }), piece('lance', 'L', 'Hương xa', 200)], {
      drops: {},
    } as Partial<VariantInfo>);
    const game = start(shogi, 'king@e1 lance@a1 lance@h1', 'king@e8 lance@a8 lance@h8');
    expect(names(game, 'White', 'lance')).toEqual(['a1']);
    expect(names(game, 'Black', 'lance')).toEqual(['h8']);
    // Minishogi has a single pawn, which stands in front of the king.
    const mini = variant([
      piece('king', 'K', 'Vương', 0, { royal: true }),
      piece('gold', 'G', 'Kim', 500),
      piece('shogi_pawn', 'P', 'Tốt', 100),
    ]);
    expect(
      handicapsOf(start(mini, 'king@a1 gold@b1 shogi_pawn@a2', 'king@e5'), 'White').map((entry) => entry.id),
    ).toEqual(['gold']);
  });

  it('has none where it would be no handicap, or not allowed', () => {
    expect(handicapsOf(chess({ win: 'lose_all' }), 'White')).toEqual([]);
    expect(handicapsOf(chess({ facedown: true }), 'White')).toEqual([]);
    expect(handicapsOf(chess({ players: 4 }), 'White')).toEqual([]);
    // Where the last piece of a kind may not be missing, one of two may.
    const counted = handicapsOf(chess({ losses: [['queen']] }), 'White').map((entry) => entry.id);
    expect(counted).toEqual(['knight', 'bishop', 'rook', 'rook+knight']);
  });

  it('is only offered when the pieces start on the same squares every time', () => {
    const modes = [
      { id: 'classic', layer: 'army', custom_pieces: false, arranges: false, front: false },
      { id: 'custom', layer: 'army', custom_pieces: true, arranges: false, front: false },
      { id: 'fog', layer: 'rule', custom_pieces: false, arranges: false, front: false },
      { id: 'shuffle', layer: 'rule', custom_pieces: false, arranges: true, front: false },
    ] as unknown as ModeInfo[];
    const usual = { kind: 'usual', bans: 0 };
    expect(startsTheSame('classic+fog', modes, usual)).toBe(true);
    expect(startsTheSame('preset', modes, { kind: 'army', bans: 3 })).toBe(true);
    expect(startsTheSame('custom', modes, usual)).toBe(false);
    expect(startsTheSame('classic+shuffle', modes, usual)).toBe(false);
    expect(startsTheSame('classic', modes, { kind: 'army', bans: 0 })).toBe(false);
    expect(startsTheSame('classic', modes, { kind: 'usual', bans: 1 })).toBe(false);
  });
});

describe('typed moves', () => {
  const info = variant(CHESS);
  const view = (white: string, black: string, moves: Move[], changes: Partial<PlayerView> = {}): PlayerView => ({
    ...boardView(info, [], [...placed('White', white), ...placed('Black', black)]),
    legal_moves: moves,
    ...changes,
  });
  const read = (text: string, position: PlayerView): string => {
    const typed = typedMove(text, info, position);
    if (typed.type !== 'move') return typed.type;
    const { from, to, promotion, action } = typed.move;
    return `${squareName(from)}${squareName(to)}${promotion ?? ''}${action ? `*${action}` : ''}`;
  };

  it('reads squares and the notation of the move list', () => {
    const position = view('king@e1 knight@b1 knight@f3 pawn@e2 pawn@b4 bishop@f1', 'king@e8 pawn@c5', [
      mv('b1', 'd2'),
      mv('f3', 'd2'),
      mv('b1', 'c3'),
      mv('e2', 'e3'),
      mv('e2', 'e4'),
      mv('b4', 'c5'),
      mv('b4', 'b5'),
      mv('f1', 'b5'),
    ]);
    expect(read('e2e4', position)).toBe('e2e4');
    expect(read(' e2-e4 ', position)).toBe('e2e4');
    expect(read('e4', position)).toBe('e2e4');
    expect(read('Nc3+', position)).toBe('b1c3');
    expect(read('nc3', position)).toBe('b1c3');
    expect(read('Nd2', position)).toBe('several');
    expect(read('Nbd2', position)).toBe('b1d2');
    expect(read('N3d2', position)).toBe('f3d2');
    expect(read('bxc5', position)).toBe('b4c5');
    // "b5" is the pawn; the bishop needs its letter.
    expect(read('b5', position)).toBe('b4b5');
    expect(read('Bb5', position)).toBe('f1b5');
    for (const text of ['', 'e5', 'Qd4', 'hello', 'O-O', '--', '&e4']) expect(read(text, position)).toBe('none');
  });

  it('asks which piece a pawn becomes only when it was not typed', () => {
    const position = view('king@e1 pawn@e7', 'king@a8', [
      mv('e7', 'e8', { promotion: 'queen' }),
      mv('e7', 'e8', { promotion: 'knight' }),
    ]);
    expect(read('e8=N', position)).toBe('e7e8knight');
    expect(read('e7e8q', position)).toBe('e7e8queen');
    const typed = typedMove('e8', info, position);
    expect(typed.type === 'several' && sameSquares(typed.moves)).toBe(true);
  });

  it('castles, drops, passes, lies in ambush and moves the duck', () => {
    const position = view('king@e1 rook@a1 rook@h1', 'king@e8', [
      mv('e1', 'g1'),
      mv('e1', 'c1'),
      mv('e1', 'f1'),
      mv('h1', 'f1'),
      mv('a4', 'a4', { action: 'drop', promotion: 'knight' }),
      mv('e1', 'e1', { action: 'pass' }),
      mv('h1', 'h1', { action: 'ambush' }),
    ]);
    expect(read('O-O', position)).toBe('e1g1');
    expect(read('0-0-0', position)).toBe('e1c1');
    expect(read('Kf1', position)).toBe('e1f1');
    expect(read('N@a4', position)).toBe('a4a4knight*drop');
    expect(read('--', position)).toBe('e1e1*pass');
    expect(read('(Rh1)', position)).toBe('h1h1*ambush');
    const duck = view('king@e1', 'king@e8', [mv('d4', 'd4', { action: 'duck' }), mv('d5', 'd5', { action: 'duck' })], {
      continuation: {
        square: sq('e1'),
        moves_left: 1,
        may_stop: false,
        chain: false,
        any_piece: false,
        struck: [],
        deploy: false,
        spent: [],
        duck: true,
      },
    });
    expect(read('&d5', duck)).toBe('d5d5*duck');
    expect(read('d4', duck)).toBe('d4d4*duck');
  });

  it('castles onto the own rook as in Chess960', () => {
    const position = view('king@b1 rook@a1 rook@g1', 'king@b8', [mv('b1', 'a1'), mv('b1', 'g1'), mv('b1', 'c1')]);
    expect(read('O-O', position)).toBe('b1g1');
    expect(read('O-O-O', position)).toBe('b1a1');
  });
});

describe('the duck', () => {
  it('goes where the host says it may, and only by its own move', () => {
    const to = (square: string): Move => ({ from: sq('a1'), to: sq(square), action: DUCK });
    const view = { legal_moves: [to('d4'), to('e5'), mv('b1', 'c3')] } as unknown as PlayerView;
    expect(duckMove(view, sq('e5'))).toEqual(to('e5'));
    expect(duckMove(view, sq('c3'))).toBeUndefined();
  });
});

describe('a game taken up again', () => {
  const save = (origin?: SaveInfo['origin']): SaveInfo => ({ file: 'a.json', origin }) as SaveInfo;

  it('knows what its PGN has to say', () => {
    expect(savedOrigin(save({ seed: 7 }))).toEqual({ seed: 7, edition: DRAWING_EDITION });
    expect(savedOrigin(save({ seed: 7, handicap: [sq('d8')] }))).toEqual({
      seed: 7,
      edition: DRAWING_EDITION,
      setup: { prepare: { handicap: [sq('d8')] } },
    });
    expect(savedOrigin(save({ seed: 7, mode: 'classic+fog', board: 'square-8' })).setup).toEqual({
      mode: 'classic+fog',
      board: 'square-8',
    });
  });

  it('says nothing where the host does not', () => {
    expect(savedOrigin(save())).toEqual({});
    expect(savedOrigin(undefined)).toEqual({});
  });
});

describe('mistakes to try again', () => {
  const turn = (
    number: number,
    color: Color,
    verdict: TurnAnalysis['verdict'],
    extra: Partial<TurnAnalysis> = {},
  ): TurnAnalysis =>
    ({
      turn: number,
      color,
      verdict,
      before: 40,
      after: -200,
      best: 'Nf3',
      best_move: mv('g1', 'f3'),
      ...extra,
    }) as TurnAnalysis;
  const moves = ['e4', 'e5', 'Qh5', 'g6', 'Qxg6'].map((notation) => ({ notation }) as MoveRecord);

  it('lists those of one side, or of both, in the order of the game', () => {
    const turns = [
      turn(5, 'White', 'blunder'),
      turn(4, 'Black', 'mistake'),
      turn(3, 'White', 'inaccuracy'),
      turn(1, 'White', 'best'),
    ];
    expect(mistakesOf(turns, moves, 'White').map((entry) => [entry.turn, entry.played])).toEqual([[5, 'Qxg6']]);
    expect(mistakesOf(turns, moves, null).map((entry) => entry.turn)).toEqual([4, 5]);
  });

  it('leaves out a turn with nothing better to find', () => {
    expect(mistakesOf([turn(1, 'White', 'blunder', { best_move: undefined })], moves, null)).toEqual([]);
  });

  it('takes a move about as good as the best', () => {
    expect(asGood(120, 80)).toBe(true);
    expect(asGood(120, 300)).toBe(true);
    expect(asGood(120, 20)).toBe(false);
  });
});

describe('the picture of the board', () => {
  const size = { width: 1000, height: 700 };

  it('is a part of the window in whole pixels', () => {
    expect(readRect({ x: 10.4, y: 20.6, width: 100.2, height: 50 }, size)).toEqual({
      x: 10,
      y: 20,
      width: 101,
      height: 51,
    });
    expect(readRect({ x: -30, y: 600, width: 4000, height: 400 }, size)).toEqual({
      x: 0,
      y: 600,
      width: 1000,
      height: 100,
    });
  });

  it('is nothing else', () => {
    for (const value of [
      null,
      'all',
      {},
      { x: 0, y: 0, width: Number.NaN, height: 5 },
      { x: 0, y: 0, width: 0, height: 9 },
      { x: 2000, y: 0, width: 50, height: 50 },
    ]) {
      expect(readRect(value, size)).toBeNull();
    }
  });

  it('writes the letter of the game on a piece of the letter set', () => {
    expect(setLetter('knight', undefined)).toBe('N');
    expect(setLetter('knight', 'm')).toBe('M');
    expect(setLetter(null, undefined)).toBe('?');
  });
});

describe('moves read aloud', () => {
  const info = variant(CHESS);
  const say = (notation?: string): string => spokenMove({ color: 'White', notation }, info);

  it('says the moves of the list in words', () => {
    expect(say('Nf3')).toBe('Mã f 3');
    expect(say('Nbxd7+')).toBe('Mã ăn d 7, chiếu');
    expect(say('e4')).toBe('e 4');
    expect(say('exd8=Q#')).toBe('e ăn d 8, phong Hậu, chiếu hết');
    expect(say('O-O')).toBe('nhập thành ngắn');
    expect(say('N@f3')).toBe('Mã thả f 3');
    expect(say('e4 → &e5')).toBe('e 4, vịt e 5');
    expect(say('(Nb1)')).toBe('mai phục');
    setLanguage('en');
    expect(say('Rxa1')).toBe('rook takes a 1');
  });

  it('says nothing of a move the player is not told', () => {
    expect(say(undefined)).toBe('');
  });

  it('takes a voice of the language', () => {
    const voices = [{ lang: 'en-GB' }, { lang: 'en_US' }, { lang: 'vi-VN' }];
    expect(voiceFor(voices, 'en')).toBe(voices[1]);
    expect(voiceFor(voices, 'vi')).toBe(voices[2]);
    expect(voiceFor([{ lang: 'en-GB' }], 'en')?.lang).toBe('en-GB');
    expect(voiceFor([{ lang: 'en-GB' }], 'vi')).toBeUndefined();
  });
});
