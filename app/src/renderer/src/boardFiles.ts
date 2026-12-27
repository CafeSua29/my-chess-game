// Reading the game files of the Chinese xiangqi programs (roadmap 49): XQF of XQStudio, CBR and CBL
// of CCBridge. Each becomes PGN text with its moves as squares, which the host then reads and checks
// like any other text: nothing here knows the rules.

/** A move of a file: squares of our board, what is said about it, and the moves that may follow. */
interface FileMove {
  text: string;
  comment: string;
  next: FileMove[];
}

/** The piece letters by square name. */
type Placement = Map<string, string>;

/** A file that says it is one of these but cannot be read. */
export class BoardFileError extends Error {}

/** Most moves read from one game: a file that claims more is damaged. */
const MAX_MOVES = 200_000;

const RESULTS = ['*', '1-0', '0-1', '1/2-1/2'];

/** The PGN text of a game file, or null when `bytes` is none of the formats. */
export function readBoardFile(bytes: Uint8Array): string | null {
  const starts = (text: string): boolean => [...text].every((ch, index) => bytes[index] === ch.charCodeAt(0));
  if (starts('CCBridge Record\0')) return ccbridgeGame(bytes, 0);
  if (starts('CCBridgeLibrary\0')) return ccbridgeLibrary(bytes);
  // "XQ" alone could begin a text: the version that follows never could.
  if (starts('XQ') && bytes.length >= XQF_MOVES && bytes[2] < 0x20) return xqfGame(bytes);
  return null;
}

/** Reads a file front to back; past its end it says the file is damaged. */
class Reader {
  private readonly bytes: Uint8Array;
  private at: number;

  constructor(bytes: Uint8Array, at: number) {
    this.bytes = bytes;
    this.at = at;
  }

  get done(): boolean {
    return this.at >= this.bytes.length;
  }

  take(count: number): Uint8Array {
    if (count < 0 || this.at + count > this.bytes.length) throw new BoardFileError('the file ends too early');
    this.at += count;
    return this.bytes.subarray(this.at - count, this.at);
  }

  int(): number {
    const [a, b, c, d] = this.take(4);
    return a + b * 0x100 + c * 0x1_0000 + d * 0x100_0000;
  }
}

/** One step of a file: the move, and whether one follows it and another could stand in its place. */
interface Step {
  from: string;
  to: string;
  comment: string;
  follows: boolean;
  instead: boolean;
}

/**
 * The tree of moves, as all these formats write it: after a move its continuation to the end, then
 * the move that could be played instead of it.
 */
function moveTree(step: () => Step | null): { moves: FileMove[]; first: string | null } {
  const moves: FileMove[] = [];
  const waiting: FileMove[][] = [];
  let siblings: FileMove[] | undefined = moves;
  let first: string | null = null;
  for (let count = 0; siblings; count += 1) {
    if (count > MAX_MOVES) throw new BoardFileError('the game has no end');
    const read = step();
    if (!read) break;
    first ??= read.from;
    const move: FileMove = { text: read.from + read.to, comment: read.comment, next: [] };
    siblings.push(move);
    if (read.instead) waiting.push(siblings);
    siblings = read.follows ? move.next : waiting.pop();
  }
  return { moves, first };
}

const square = (file: number, rank: number): string => `${String.fromCharCode(97 + file)}${rank + 1}`;

/* XQF: https://… "XqfFormat.txt", version 1.0 in the open; later versions hide the numbers with sums. */

const XQF_MOVES = 0x400;
const XQF_PIECES = 'RNBAKABNRCCPPPPP';
const XQF_SEAL = '[(C) Copyright Mr. Dong Shiwei.]';

const byte = (value: number): number => value & 0xff;

function xqfGame(bytes: Uint8Array): string {
  const version = bytes[2];
  const hidden = version > 0x0a;
  const [mask, , , , , orA, orB, orC, orD, sum, xy, from, to] = bytes.subarray(3, 16);
  const spread = (key: number): number => (((key * key * 3 + 9) * 3 + 8) * 2 + 1) * 3 + 8;
  const keyXy = hidden ? byte(spread(xy) * xy) : 0;
  const keyFrom = hidden ? byte(spread(from) * keyXy) : 0;
  const keyTo = hidden ? byte(spread(to) * keyFrom) : 0;
  const keySize = hidden ? ((sum * 256 + xy) % 32_000) + 767 : 0;

  const placement: Placement = new Map();
  for (let index = 0; index < 32; index += 1) {
    const slot = version >= 12 ? (keyXy + index + 1) % 32 : index;
    const spot = byte(bytes[0x10 + index] - keyXy);
    if (spot >= 90) continue;
    const letter = XQF_PIECES[slot % 16];
    placement.set(square(Math.floor(spot / 10), spot % 10), slot < 16 ? letter : letter.toLowerCase());
  }

  const body = bytes.slice(XQF_MOVES);
  if (hidden) {
    const keys = [
      [sum, orA],
      [xy, orB],
      [from, orC],
      [to, orD],
    ].map(([key, or]) => (key & mask) | or);
    body.forEach((value, index) => {
      body[index] = byte(value - (XQF_SEAL.charCodeAt(index % 32) & keys[index % 4]));
    });
  }
  const reader = new Reader(body, 0);
  const said = (length: number): string => (length > 0 ? gb(reader.take(length)) : '');
  const step = (): Step | null => {
    if (reader.done) return null;
    const [start, end, flags] = reader.take(4);
    const comment = hidden ? (flags & 0x20 ? said(reader.int() - keySize) : '') : said(reader.int());
    const a = byte(start - 0x18 - keyFrom);
    const b = byte(end - 0x20 - keyTo);
    return {
      from: square(Math.floor(a / 10), a % 10),
      to: square(Math.floor(b / 10), b % 10),
      comment,
      follows: (flags & (hidden ? 0x80 : 0xf0)) !== 0,
      instead: (flags & (hidden ? 0x40 : 0x0f)) !== 0,
    };
  };
  // The first step is no move: it carries what is said about the start.
  const opening = step();
  const { moves, first } = opening?.follows ? moveTree(step) : { moves: [], first: null };
  const field = (at: number, room: number): string => gb(bytes.subarray(at + 1, at + 1 + Math.min(bytes[at], room)));
  return gameText({
    tags: {
      Event: field(0xd0, 63) || field(0x50, 63),
      Title: field(0x50, 63),
      Site: field(0x120, 15),
      Date: dateOf(field(0x110, 15)),
      Red: field(0x130, 15),
      Black: field(0x140, 15),
      Annotator: field(0x1d0, 15),
    },
    result: RESULTS[bytes[0x33]] ?? '*',
    placement,
    blackStarts: first === null ? bytes[0x32] === 1 : isBlack(placement.get(first)),
    comment: opening?.comment ?? '',
    moves,
  });
}

function gb(bytes: Uint8Array): string {
  return new TextDecoder('gb18030').decode(bytes);
}

/* CBR and CBL of CCBridge: text in UTF-16, one byte for each point of the board. */

const CBR_MOVES = 2214;
const CBR_PIECES = 'RNBAKCP';
/** The games of a library begin at multiples of this from the first one. */
const CBL_BLOCK = 4096;

function ccbridgeLibrary(bytes: Uint8Array): string {
  const magic = [...'CCBridge Record\0'].map((ch) => ch.charCodeAt(0));
  const isGame = (at: number): boolean => magic.every((value, index) => bytes[at + index] === value);
  let at = 0;
  while (at < bytes.length && !isGame(at)) at += 1;
  const games: string[] = [];
  for (; at + CBR_MOVES <= bytes.length; at += CBL_BLOCK) {
    // A long game fills several blocks; only the first one begins with its name.
    if (isGame(at)) games.push(ccbridgeGame(bytes, at));
  }
  if (games.length === 0) throw new BoardFileError('the library has no games');
  return games.join('\n');
}

function ccbridgeGame(bytes: Uint8Array, start: number): string {
  if (start + CBR_MOVES > bytes.length) throw new BoardFileError('the file ends too early');
  const field = (at: number, room: number): string => wide(bytes.subarray(start + at, start + at + room));
  const placement: Placement = new Map();
  for (let point = 0; point < 90; point += 1) {
    const value = bytes[start + 2120 + point];
    const letter = CBR_PIECES[(value & 0x0f) - 1];
    if (!letter || (value >> 4 !== 1 && value >> 4 !== 2)) continue;
    placement.set(cbrSquare(point), value >> 4 === 1 ? letter : letter.toLowerCase());
  }
  const reader = new Reader(bytes, start + CBR_MOVES);
  const comment = reader.done || reader.int() === 0 ? '' : wide(reader.take(reader.int()));
  const { moves, first } = moveTree(() => {
    if (reader.done) return null;
    const [flags, , from, to] = reader.take(4);
    if (from === to) return null;
    return {
      from: cbrSquare(from),
      to: cbrSquare(to),
      comment: flags & 4 ? wide(reader.take(reader.int())) : '',
      follows: (flags & 1) === 0,
      instead: (flags & 2) !== 0,
    };
  });
  return gameText({
    tags: {
      Event: field(692, 128) || field(180, 128),
      Title: field(180, 128),
      Site: field(948, 64),
      Date: dateOf(field(884, 64)),
      Red: field(1076, 64),
      Black: field(1300, 64),
      Annotator: field(1676, 64),
    },
    result: RESULTS[bytes[start + 2076]] ?? '*',
    placement,
    blackStarts: first === null ? bytes[start + 2116] === 2 : isBlack(placement.get(first)),
    comment,
    moves,
  });
}

const cbrSquare = (point: number): string => square(point % 9, 9 - Math.floor(point / 9));

/** UTF-16 text up to its first zero. */
function wide(bytes: Uint8Array): string {
  const text = new TextDecoder('utf-16le').decode(bytes.subarray(0, bytes.length - (bytes.length % 2)));
  const end = text.indexOf('\0');
  return end < 0 ? text : text.slice(0, end);
}

/* The PGN text. */

interface FileGame {
  tags: Record<string, string>;
  result: string;
  placement: Placement;
  blackStarts: boolean;
  comment: string;
  moves: FileMove[];
}

const isBlack = (letter: string | undefined): boolean => letter !== undefined && letter === letter.toLowerCase();

function fenOf(placement: Placement, blackStarts: boolean): string {
  const rows: string[] = [];
  for (let rank = 9; rank >= 0; rank -= 1) {
    const row = Array.from({ length: 9 }, (_, file) => placement.get(square(file, rank)) ?? ' ').join('');
    rows.push(row.replace(/ +/g, (gap) => String(gap.length)));
  }
  return `${rows.join('/')} ${blackStarts ? 'b' : 'w'} - - 0 1`;
}

function gameText(game: FileGame): string {
  const tag = (name: string, value: string): string => `[${name} "${plain(value).replace(/\\/g, '\\\\').replace(/"/g, '\\"')}"]`;
  const lines = ['[Game "Chinese Chess"]'];
  for (const [name, value] of Object.entries(game.tags)) if (plain(value) !== '') lines.push(tag(name, value));
  lines.push(tag('Result', game.result));
  // The host leaves it out when it is the usual start.
  lines.push(tag('FEN', fenOf(game.placement, game.blackStarts)));
  const words: string[] = [];
  const say = (text: string): void => {
    const said = plain(text).replace(/\}/g, ')').replace(/\{/g, '(');
    if (said !== '') words.push(`{${said}}`);
  };
  say(game.comment);
  // A stack instead of recursion: a book can be thousands of moves deep.
  type Job = { play: FileMove[] } | { word: string } | { alone: FileMove };
  const jobs: Job[] = [{ play: game.moves }];
  for (let job = jobs.pop(); job; job = jobs.pop()) {
    if ('word' in job) words.push(job.word);
    else if ('alone' in job) {
      words.push(job.alone.text);
      say(job.alone.comment);
      jobs.push({ play: job.alone.next });
    } else if (job.play.length > 0) {
      const [main, ...others] = job.play;
      words.push(main.text);
      say(main.comment);
      jobs.push({ play: main.next });
      for (const other of others.reverse()) jobs.push({ word: ')' }, { alone: other }, { word: '(' });
    }
  }
  return `${lines.join('\n')}\n\n${words.join(' ')} ${game.result}\n`;
}

/** A date as PGN writes it: `1956年12月17日` is `1956.12.17`. */
function dateOf(text: string): string {
  const [, year, month, day] = /(\d{4})\D+(\d{1,2})(?:\D+(\d{1,2}))?/.exec(text) ?? [];
  return year ? [year, month.padStart(2, '0'), (day ?? '??').padStart(2, '0')].join('.') : text;
}

/** Text on one line, without what is no text. */
function plain(text: string): string {
  // eslint-disable-next-line no-control-regex
  return text.replace(/[\u0000-\u001f\u007f\ufffd-\uffff]+/g, ' ').replace(/\s+/g, ' ').trim();
}
