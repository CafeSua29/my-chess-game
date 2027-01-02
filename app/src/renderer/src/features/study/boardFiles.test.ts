import { describe, expect, it } from 'vitest';
import { BoardFileError, readBoardFile } from './boardFiles';

// The files are written here, byte by byte: the formats are those of XQStudio and CCBridge.

const latin = (text: string): number[] => [...text].map((ch) => ch.charCodeAt(0));
const int = (value: number): number[] => [value & 255, (value >> 8) & 255, (value >> 16) & 255, (value >> 24) & 255];
const spot = (square: string): [number, number] => [square.charCodeAt(0) - 97, Number(square.slice(1)) - 1];

/** A step: from, to, what is said, whether one follows it and whether another could be in its place. */
type Step = [from: string, to: string, comment: string, follows: boolean, instead: boolean];

/** The usual start of XQF: the pieces of Red from chariot to soldiers, then those of Black. */
const START =
  'a1 b1 c1 d1 e1 f1 g1 h1 i1 b3 h3 a4 c4 e4 g4 i4 a10 b10 c10 d10 e10 f10 g10 h10 i10 b8 h8 a7 c7 e7 g7 i7'.split(' ');

function xqf(steps: readonly Step[], places: readonly (string | null)[] = START, turn = 0): Uint8Array {
  const head = new Uint8Array(0x400);
  const put = (at: number, bytes: readonly number[]): void => head.set(bytes, at);
  const field = (at: number, text: string): void => put(at, [text.length, ...latin(text)]);
  put(0, [...latin('XQ'), 10]);
  put(
    0x10,
    places.map((square) => {
      if (square === null) return 255;
      const [file, rank] = spot(square);
      return file * 10 + rank;
    }),
  );
  head[0x32] = turn;
  head[0x33] = 1;
  field(0x50, 'Final "1"');
  field(0x110, '1956-12-17');
  field(0x130, 'Duong Quan Lan');
  const body = steps.flatMap(([from, to, comment, follows, instead]) => {
    const [a, b] = spot(from);
    const [c, d] = spot(to);
    return [
      a * 10 + b + 0x18,
      c * 10 + d + 0x20,
      (follows ? 0xf0 : 0) | (instead ? 0x0f : 0),
      0,
      ...int(comment.length),
      ...latin(comment),
    ];
  });
  return Uint8Array.from([...head, ...body]);
}

const wide = (text: string): number[] => [...text].flatMap((ch) => [ch.charCodeAt(0) & 255, ch.charCodeAt(0) >> 8]);

function cbr(steps: readonly Step[], pieces: Record<string, number>): number[] {
  const point = (square: string): number => {
    const [file, rank] = spot(square);
    return (9 - rank) * 9 + file;
  };
  const head = new Uint8Array(2214);
  head.set(latin('CCBridge Record\0'));
  head.set(wide('Trận 1\0'), 180);
  head.set(wide('1956年12月17日\0'), 884);
  head.set(wide('楊官璘\0'), 1076);
  head[2076] = 3;
  for (const [square, value] of Object.entries(pieces)) head[2120 + point(square)] = value;
  const body = steps.flatMap(([from, to, comment, follows, instead]) => [
    (follows ? 0 : 1) | (instead ? 2 : 0) | (comment ? 4 : 0),
    0,
    point(from),
    point(to),
    ...(comment ? [...int(comment.length * 2), ...wide(comment)] : []),
  ]);
  return [...head, ...int(0), ...body];
}

const GAME: Step[] = [
  ['a1', 'a1', 'About the start', true, false],
  ['h3', 'e3', 'The {central} cannon', true, true],
  ['h10', 'g8', '', false, true],
  ['b10', 'c8', '', false, false],
  ['c4', 'c5', '', false, false],
];

describe('the files of other xiangqi programs', () => {
  it('are left alone when they are something else', () => {
    for (const text of ['', 'XQ', '[Event "x"]\n1. h3e3 *', 'XQ is how a text may begin'.padEnd(2000)])
      expect(readBoardFile(Uint8Array.from(latin(text)))).toBeNull();
  });

  it('reads XQF: names, comments and variations', () => {
    const text = readBoardFile(xqf(GAME)) ?? '';
    expect(text).toContain('[Title "Final \\"1\\""]');
    expect(text).toContain('[Date "1956.12.17"]');
    expect(text).toContain('[Red "Duong Quan Lan"]');
    expect(text).toContain('[Result "1-0"]');
    expect(text).toContain('[FEN "rnbakabnr/9/1c5c1/p1p1p1p1p/9/9/P1P1P1P1P/1C5C1/9/RNBAKABNR w - - 0 1"]');
    expect(text.trim().split('\n').at(-1)).toBe(
      '{About the start} h3e3 {The (central) cannon} ( c4c5 ) h10g8 ( b10c8 ) 1-0',
    );
  });

  it('gives the move to whoever makes the first one', () => {
    const places = START.map(() => null) as (string | null)[];
    [places[4], places[20], places[16]] = ['e1', 'd10', 'a10'];
    const text = readBoardFile(xqf([GAME[0], ['a10', 'a1', '', false, false]], places)) ?? '';
    expect(text).toContain('[FEN "r2k5/9/9/9/9/9/9/9/9/4K4 b - - 0 1"]');
    // Without a move the file says it.
    expect(readBoardFile(xqf([], places, 1))).toContain(' b - - 0 1"]');
  });

  it('reads the later XQF, whose numbers are hidden', () => {
    // The same bytes as an open file, hidden with keys that are all zero but for the version.
    const open = xqf([GAME[0], ['h3', 'e3', '', false, false]]);
    const file = Uint8Array.from(open);
    file[2] = 0x0b;
    // Every key zero: only the size of a comment is moved, and the flags are other bits.
    const steps = [
      [0x18, 0x20, 0x80, 0],
      [0x18 + 72, 0x20 + 42, 0x20, 0, ...int(767 + 2), ...latin('ok')],
    ].flat();
    const text = readBoardFile(Uint8Array.from([...file.subarray(0, 0x400), ...steps])) ?? '';
    expect(text.trim().split('\n').at(-1)).toBe('h3e3 {ok} 1-0');
    // With keys the bytes on the disk are others, and the game is the same.
    expect(readBoardFile(hide(open, 0x12))?.trim().split('\n').at(-1)).toBe('h3e3 1-0');
    expect(readBoardFile(hide(open, 0x12))).toContain(
      '[FEN "rnbakabnr/9/1c5c1/p1p1p1p1p/9/9/P1P1P1P1P/1C5C1/9/RNBAKABNR w - - 0 1"]',
    );
  });

  it('reads CBR, and the games of a CBL library', () => {
    const kings = { e1: 0x15, d10: 0x25, a1: 0x11 };
    const one = cbr(
      [
        ['a1', 'a10', 'Chiếu', true, false],
        ['d10', 'd9', '', false, false],
      ],
      kings,
    );
    const text = readBoardFile(Uint8Array.from(one)) ?? '';
    expect(text).toContain('[Title "Trận 1"]');
    expect(text).toContain('[Date "1956.12.17"]');
    expect(text).toContain('[Red "楊官璘"]');
    expect(text).toContain('[FEN "3k5/9/9/9/9/9/9/9/9/R3K4 w - - 0 1"]');
    expect(text.trim().split('\n').at(-1)).toBe('a1a10 {Chiếu} d10d9 1/2-1/2');
    const block = [...one, ...new Array<number>(4096 - one.length).fill(0)];
    const library = Uint8Array.from([
      ...latin('CCBridgeLibrary\0'),
      ...new Array<number>(500).fill(0),
      ...block,
      ...one,
    ]);
    expect(readBoardFile(library)?.match(/\[Game /g)).toHaveLength(2);
  });

  it('says when a file is damaged', () => {
    const whole = xqf(GAME);
    expect(() => readBoardFile(whole.subarray(0, whole.length - 3))).toThrow(BoardFileError);
    expect(() => readBoardFile(Uint8Array.from(latin('CCBridge Record\0')))).toThrow(BoardFileError);
    expect(() => readBoardFile(Uint8Array.from(latin('CCBridgeLibrary\0')))).toThrow(BoardFileError);
  });
});

/** An open XQF file as a later version writes it: the numbers of the pieces and of the moves moved by
 * sums of the keys, the rest of the file mixed with the words of its author. */
function hide(open: Uint8Array, version: number): Uint8Array {
  const file = Uint8Array.from(open);
  const byte = (value: number): number => value & 255;
  const spread = (key: number): number => (((key * key * 3 + 9) * 3 + 8) * 2 + 1) * 3 + 8;
  const [sum, xy, from, to] = [7, 11, 13, 225];
  const [mask, ...ors] = [0x5a, 1, 2, 4, 8];
  file.set([version, mask, 0, 0, 0, 0, ...ors, sum, xy, from, to].slice(0, 14), 2);
  const keyXy = byte(spread(xy) * xy);
  const keyFrom = byte(spread(from) * keyXy);
  const keyTo = byte(spread(to) * keyFrom);
  const places = open.slice(0x10, 0x30);
  places.forEach((place, piece) => {
    const at = (piece - keyXy - 1 + 32 * 9) % 32;
    file[0x10 + at] = byte(place + keyXy);
  });
  const steps = [
    [byte(0x18 + keyFrom), byte(0x20 + keyTo), 0x80, 0],
    [byte(0x18 + 72 + keyFrom), byte(0x20 + 42 + keyTo), 0, 0],
  ].flat();
  const seal = '[(C) Copyright Mr. Dong Shiwei.]';
  const keys = [sum, xy, from, to].map((key, index) => (key & mask) | ors[index]);
  const body = steps.map((value, index) => byte(value + (seal.charCodeAt(index % 32) & keys[index % 4])));
  return Uint8Array.from([...file.subarray(0, 0x400), ...body]);
}
