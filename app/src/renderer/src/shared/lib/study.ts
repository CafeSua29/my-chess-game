// Opening books and game records (roadmap 47): trees of moves with notes. The host plays the moves out
// and judges them; here they are kept, changed and written down. Nothing in this file asks the host.
import type {
  Color,
  GameRecord,
  Move,
  OpeningInfo,
  PositionDef,
  RecordTag,
  StudyAt,
  VariantInfo,
  WrittenMove,
} from '../../../../shared/protocol/index';
import { type Naming, moveName } from './logic';

/** The kinds of chess the study room is for, each with its own openings, books and games. */
export const STUDY_VARIANTS = ['xiangqi', 'standard'] as const;
export type StudyVariant = (typeof STUDY_VARIANTS)[number];

/** The game as it is called when it is put together in the menu: from a position, a handicap or an
 * ending. */
const MENU_NAMES: Record<StudyVariant, string> = { xiangqi: 'classic-xiangqi', standard: 'classic-square-8' };

/** The kind of chess of the study room a game is; null when it is none. */
export function studiedAs(variant: string): StudyVariant | null {
  return STUDY_VARIANTS.find((studied) => variant === studied || variant === MENU_NAMES[studied]) ?? null;
}

/** How the sides of a study are named: there is no game on screen to tell. */
export const studyNaming = (variant: string): Naming => (studiedAs(variant) === 'xiangqi' ? 'red' : 'colors');

/** A position set up by hand as a FEN. A king and a rook on the squares they start from may still castle. */
export function fenOfPosition(position: PositionDef, info: Pick<VariantInfo, 'width' | 'height' | 'pieces'>): string {
  const letters = new Map<string, string>();
  for (const { square, color, piece } of position.pieces) {
    const symbol = info.pieces.find((entry) => entry.id === piece)?.symbol ?? '?';
    letters.set(`${square.file},${square.rank}`, color === 'White' ? symbol.toUpperCase() : symbol.toLowerCase());
  }
  const rows = Array.from({ length: info.height }, (_, index) =>
    Array.from({ length: info.width }, (_unused, file) => letters.get(`${file},${info.height - 1 - index}`) ?? ' ')
      .join('')
      .replace(/ +/g, (gap) => String(gap.length)),
  );
  const at = (kind: string, color: Color, file: number, rank: number): boolean =>
    position.pieces.some(
      (placed) =>
        placed.piece === kind && placed.color === color && placed.square.file === file && placed.square.rank === rank,
    );
  const rights = (
    [
      ['K', 'White', 7, 0],
      ['Q', 'White', 0, 0],
      ['k', 'Black', 7, 7],
      ['q', 'Black', 0, 7],
    ] as const
  )
    .filter(([, color, file, rank]) => info.width === 8 && at('king', color, 4, rank) && at('rook', color, file, rank))
    .map(([letter]) => letter)
    .join('');
  return `${rows.join('/')} ${position.to_move === 'White' ? 'w' : 'b'} ${rights || '-'} - 0 1`;
}

/** A move of a tree. Its parent comes before it in the list, and the first child is the main line. */
export interface StudyNode {
  parent?: number;
  mv: WrittenMove;
  comment?: string;
  /** One of `MARKS`. */
  mark?: string;
  /** What the engine thought of the position after it, for White in centipawns. */
  score?: number;
  /** How well the player knows it as the answer to the position before it (roadmap 49). */
  learn?: Learned;
}

/** Right answers in a row, each on the day it was due or later, and when the next one is. Days are
 * counted from 1970 by the clock of the computer. */
export interface Learned {
  step: number;
  due: number;
}

/** A book the player wrote, or a game. */
export interface StudyDoc {
  id: string;
  kind: 'book' | 'game';
  name: string;
  variant: string;
  /** The start, when it is not that of the variant. */
  fen?: string;
  /** What is said before the first move. */
  comment?: string;
  tags: RecordTag[];
  /** The id of its named opening, for a game; empty when it has none (roadmap 49). */
  opening?: string;
  nodes: StudyNode[];
  /** When it was last changed, in milliseconds since 1970. */
  updated: number;
}

/** What the lists show of a document, without its moves. */
export interface StudyHead {
  id: string;
  kind: StudyDoc['kind'];
  name: string;
  variant: string;
  /** Moves of the main line for a game, all moves for a book. */
  moves: number;
  result: string;
  date: string;
  event: string;
  updated: number;
  /** The moves of a book that are being learned: how many are known, and when each is due again. */
  learn?: { known: number; dues: number[] };
  /** Of a game: who played and its opening. Missing where it was kept before roadmap 49. */
  white?: string;
  black?: string;
  opening?: string;
  /** Of a game shipped with the app: the lower of the ratings of its two players, where both are told. */
  elo?: number;
}

/** The signs a move can carry, from the best to the worst. */
export const MARKS = ['!!', '!', '!?', '?!', '?', '??'] as const;

// ---------- the tree ----------

/** The moves that may follow `at` (the start: null), the main one first. */
export function childrenOf(nodes: readonly StudyNode[], at: number | null): number[] {
  const out: number[] = [];
  nodes.forEach((node, index) => {
    if ((node.parent ?? null) === at) out.push(index);
  });
  return out;
}

/** The moves after each move, under its place in the list; those of the start under -1. */
function family(nodes: readonly StudyNode[]): ReadonlyMap<number, readonly number[]> {
  const out = new Map<number, number[]>();
  nodes.forEach(({ parent = -1 }, index) => {
    const siblings = out.get(parent);
    if (siblings) siblings.push(index);
    else out.set(parent, [index]);
  });
  return out;
}

/** The moves from the start to `at`, as places in the list. */
export function pathTo(nodes: readonly StudyNode[], at: number | null): number[] {
  const out: number[] = [];
  for (let index = at; index !== null; index = nodes[index]?.parent ?? null) out.unshift(index);
  return out;
}

/** The whole line through `at`: to it, and on by the main moves. */
export function lineThrough(nodes: readonly StudyNode[], at: number | null): number[] {
  const out = pathTo(nodes, at);
  for (let [next] = childrenOf(nodes, at); next !== undefined; [next] = childrenOf(nodes, next)) out.push(next);
  return out;
}

export function studyAt(doc: Pick<StudyDoc, 'variant' | 'fen' | 'nodes'>, at: number | null): StudyAt {
  const moves = pathTo(doc.nodes, at).map((index) => doc.nodes[index].mv.mv);
  return { variant: doc.variant, ...(doc.fen ? { fen: doc.fen } : {}), ...(moves.length > 0 ? { moves } : {}) };
}

/** The move of `at` that is `mv`, if the tree has it. */
export function childWith(nodes: readonly StudyNode[], at: number | null, mv: Move): number | undefined {
  const name = moveName(mv);
  return childrenOf(nodes, at).find((index) => moveName(nodes[index].mv.mv) === name);
}

/** The tree with `mv` after `at`, and where it is. A move that was there stays as it is. */
export function addMove(
  nodes: readonly StudyNode[],
  at: number | null,
  mv: WrittenMove,
): { nodes: StudyNode[]; at: number } {
  const known = childWith(nodes, at, mv.mv);
  if (known !== undefined) return { nodes: [...nodes], at: known };
  return { nodes: [...nodes, { ...(at === null ? {} : { parent: at }), mv }], at: nodes.length };
}

/** The tree with moves one after another from `at`. */
export function addLine(
  nodes: readonly StudyNode[],
  at: number | null,
  line: readonly WrittenMove[],
): { nodes: StudyNode[]; at: number | null } {
  let now: { nodes: StudyNode[]; at: number | null } = { nodes: [...nodes], at };
  for (const mv of line) now = addMove(now.nodes, now.at, mv);
  return now;
}

/** The nodes in `order` (each after its parent) as a list of their own. */
function reorder(nodes: readonly StudyNode[], order: readonly number[]): StudyNode[] {
  const places = new Map(order.map((index, place) => [index, place]));
  return order.map((index) => {
    const { parent, ...node } = nodes[index];
    return parent === undefined ? node : { parent: places.get(parent) as number, ...node };
  });
}

/** The tree without the move at `at` and everything after it. */
export function removeBranch(nodes: readonly StudyNode[], at: number): StudyNode[] {
  const gone = new Set([at]);
  nodes.forEach((node, index) => {
    if (node.parent !== undefined && gone.has(node.parent)) gone.add(index);
  });
  return reorder(
    nodes,
    nodes.map((_, index) => index).filter((index) => !gone.has(index)),
  );
}

/** The tree with the move at `at` before its siblings, and where it is then. */
export function promote(nodes: readonly StudyNode[], at: number): { nodes: StudyNode[]; at: number } {
  const children = family(nodes);
  const order: number[] = [];
  const waiting = [-1];
  for (let index = waiting.pop(); index !== undefined; index = waiting.pop()) {
    if (index >= 0) order.push(index);
    const next = [...(children.get(index) ?? [])];
    if (next.includes(at)) next.unshift(...next.splice(next.indexOf(at), 1));
    waiting.push(...next.reverse());
  }
  return { nodes: reorder(nodes, order), at: order.indexOf(at) };
}

export function changeNode(
  nodes: readonly StudyNode[],
  at: number,
  change: Partial<Omit<StudyNode, 'parent' | 'mv'>>,
): StudyNode[] {
  return nodes.map((node, index) => {
    if (index !== at) return node;
    const next = { ...node, ...change };
    // What is empty is left out, so that a tree is the same however it came about.
    if (!next.comment) delete next.comment;
    if (!next.mark) delete next.mark;
    if (next.score === undefined) delete next.score;
    if (next.learn === undefined) delete next.learn;
    return next;
  });
}

/** The trees of `other` in `nodes` as well; notes that are there already stay. */
export function mergeTrees(nodes: readonly StudyNode[], other: readonly StudyNode[]): StudyNode[] {
  let out = [...nodes];
  const places: number[] = [];
  for (const node of other) {
    const added = addMove(out, node.parent === undefined ? null : places[node.parent], node.mv);
    const { comment, mark, score } = node;
    const known = added.nodes[added.at];
    out = changeNode(added.nodes, added.at, {
      comment: known.comment ?? comment,
      mark: known.mark ?? mark,
      score: known.score ?? score,
    });
    places.push(added.at);
  }
  return out;
}

// ---------- reading and writing ----------

/** A piece of the tree as it is shown: a run of moves, and the variations beside its last one. */
export interface TreeLine {
  nodes: number[];
  variations: TreeLine[];
}

/** The tree in reading order: moves in a row, each run cut where other moves were possible. */
export function treeLines(nodes: readonly StudyNode[]): TreeLine[] {
  const children = family(nodes);
  const from = (first: number, siblings: number[]): TreeLine[] => {
    const out: TreeLine[] = [
      { nodes: [first], variations: siblings.map((index) => ({ nodes: [], variations: from(index, []) })) },
    ];
    let [next, ...others] = children.get(first) ?? [];
    while (next !== undefined) {
      const run = out[out.length - 1];
      if (others.length === 0 && run.variations.length === 0) run.nodes.push(next);
      else out.push({ nodes: [next], variations: others.map((index) => ({ nodes: [], variations: from(index, []) })) });
      [next, ...others] = children.get(next) ?? [];
    }
    return out;
  };
  const [first, ...others] = children.get(-1) ?? [];
  return first === undefined ? [] : from(first, others);
}

/** How a move is written for the player: as in Vietnam when they want that and it can be. */
export function textOf(mv: Pick<WrittenMove, 'notation' | 'traditional'>, traditional: boolean): string {
  return traditional && mv.traditional ? mv.traditional : mv.notation;
}

/** What a header says; empty when it says nothing. Files of xiangqi call the side that begins Red. */
export function tagOf(doc: Pick<StudyDoc, 'tags'>, name: string): string {
  const value = doc.tags.find((tag) => tag.name === name)?.value ?? '';
  if (value !== '*' && !/^[?.]*$/.test(value)) return value;
  return name === 'White' ? tagOf(doc, 'Red') : '';
}

const quoted = (text: string): string =>
  text
    .replace(/[\r\n]+/g, ' ')
    .replaceAll('\\', '\\\\')
    .replaceAll('"', '\\"');

/** The document as PGN, variations and notes included. */
export function studyPgn(doc: StudyDoc, options: { traditional?: boolean; blackFirst?: boolean } = {}): string {
  const { nodes } = doc;
  const children = family(nodes);
  // One way of writing for the whole text, or a reader could not tell which it is.
  const traditional = (options.traditional ?? false) && nodes.every((node) => node.mv.traditional);
  const first = options.blackFirst ? 1 : 0;
  const words: string[] = [];
  const say = (comment: string | undefined): boolean => {
    if (!comment) return false;
    words.push(`{${comment.replace(/[{}]/g, '').replace(/\s+/g, ' ').trim()}}`);
    return true;
  };
  const write = (index: number, ply: number, numbered: boolean): boolean => {
    const place = ply + first;
    if (place % 2 === 0) words.push(`${place / 2 + 1}.`);
    else if (numbered) words.push(`${(place - 1) / 2 + 1}...`);
    const node = nodes[index];
    words.push(`${textOf(node.mv, traditional)}${node.mark ?? ''}`);
    return say(node.comment);
  };
  const follow = (at: number | null, ply: number, start: boolean): void => {
    let numbered = start;
    let [main, ...others] = children.get(at ?? -1) ?? [];
    for (let depth = ply; main !== undefined; depth += 1) {
      numbered = write(main, depth, numbered);
      for (const other of others) {
        words.push('(');
        const said = write(other, depth, true);
        follow(other, depth + 1, said);
        words.push(')');
        numbered = true;
      }
      [main, ...others] = children.get(main) ?? [];
    }
  };
  say(doc.comment);
  follow(null, 0, true);
  const own = doc.tags.filter(
    (tag) =>
      !['FEN', 'SetUp', 'Variant', 'VariantId', 'Mode', 'Board', 'Seed', 'Edition', 'Prepare'].includes(tag.name),
  );
  const tags: RecordTag[] = [
    ...(own.some((tag) => tag.name === 'Event') ? [] : [{ name: 'Event', value: doc.name }]),
    ...own,
    { name: 'VariantId', value: doc.variant },
    ...(doc.fen
      ? [
          { name: 'SetUp', value: '1' },
          { name: 'FEN', value: doc.fen },
        ]
      : []),
  ];
  const text = words.join(' ').replaceAll('( ', '(').replaceAll(' )', ')');
  return `${tags.map((tag) => `[${tag.name} "${quoted(tag.value)}"]`).join('\n')}\n\n${[text, tagOf(doc, 'Result') || '*'].filter(Boolean).join(' ')}\n`;
}

const FORMAT = 'fog-chess-study';

/** The documents as JSON, to keep or to give to somebody. */
export function studyJson(docs: readonly StudyDoc[]): string {
  return JSON.stringify({ format: FORMAT, version: 1, docs: docs.map(({ id: _, ...doc }) => doc) }, null, 1);
}

const isObject = (value: unknown): value is Record<string, unknown> =>
  typeof value === 'object' && value !== null && !Array.isArray(value);
const text = (value: unknown, most: number): string | undefined =>
  typeof value === 'string' && value.length > 0 ? value.slice(0, most) : undefined;

function readMove(value: unknown): WrittenMove | null {
  if (!isObject(value) || !isObject(value.mv) || typeof value.notation !== 'string') return null;
  const square = (entry: unknown): boolean =>
    isObject(entry) &&
    Number.isInteger(entry.file) &&
    Number.isInteger(entry.rank) &&
    Number(entry.file) >= 0 &&
    Number(entry.rank) >= 0;
  if (!square(value.mv.from) || !square(value.mv.to)) return null;
  const traditional = text(value.traditional, 40);
  return {
    mv: value.mv as unknown as Move,
    notation: value.notation.slice(0, 80),
    ...(traditional ? { traditional } : {}),
  };
}

function readLearned(value: unknown): { learn?: Learned } {
  if (!isObject(value)) return {};
  const [step, due] = [value.step, value.due].map(Number);
  return Number.isInteger(step) && Number.isInteger(due) && step >= 0 && step < REPEATS.length
    ? { learn: { step, due } }
    : {};
}

function readNodes(value: unknown): StudyNode[] | null {
  if (!Array.isArray(value) || value.length > 20_000) return null;
  const nodes: StudyNode[] = [];
  for (const entry of value as unknown[]) {
    if (!isObject(entry)) return null;
    const mv = readMove(entry.mv);
    const parent = entry.parent;
    if (
      !mv ||
      (parent !== undefined && !(Number.isInteger(parent) && Number(parent) >= 0 && Number(parent) < nodes.length))
    )
      return null;
    const comment = text(entry.comment, 5_000);
    const mark = MARKS.find((known) => known === entry.mark);
    const score = typeof entry.score === 'number' && Number.isFinite(entry.score) ? Math.round(entry.score) : undefined;
    nodes.push({
      ...(parent === undefined ? {} : { parent: Number(parent) }),
      mv,
      ...(comment ? { comment } : {}),
      ...(mark ? { mark } : {}),
      ...(score === undefined ? {} : { score }),
      ...readLearned(entry.learn),
    });
  }
  return nodes;
}

/** A document as it was kept or sent; null for anything that is none. The moves are checked again by
 * the host when they are shown. */
export function readDoc(value: unknown): Omit<StudyDoc, 'id'> | null {
  if (!isObject(value) || (value.kind !== 'book' && value.kind !== 'game')) return null;
  const nodes = readNodes(value.nodes);
  const variant = text(value.variant, 80);
  if (!nodes || !variant) return null;
  const fen = text(value.fen, 400);
  const comment = text(value.comment, 5_000);
  const tags = (Array.isArray(value.tags) ? (value.tags as unknown[]) : [])
    .filter((tag): tag is RecordTag => isObject(tag) && typeof tag.name === 'string' && typeof tag.value === 'string')
    .slice(0, 60)
    .map((tag) => ({ name: tag.name.slice(0, 60), value: tag.value.slice(0, 500) }));
  return {
    kind: value.kind,
    name: text(value.name, 200) ?? '',
    variant,
    ...(fen ? { fen } : {}),
    ...(comment ? { comment } : {}),
    tags,
    ...(typeof value.opening === 'string' ? { opening: value.opening.slice(0, 80) } : {}),
    nodes,
    updated: typeof value.updated === 'number' ? value.updated : 0,
  };
}

/** The documents in a JSON text of ours; null when it is none. */
export function readStudyJson(raw: string): Omit<StudyDoc, 'id'>[] | null {
  let value: unknown;
  try {
    value = JSON.parse(raw);
  } catch {
    return null;
  }
  if (!isObject(value) || value.format !== FORMAT || !Array.isArray(value.docs)) return null;
  const docs = (value.docs as unknown[]).map(readDoc);
  return docs.every((doc) => doc !== null) ? docs : null;
}

/** Most games the host reads at a time (`MAX_GAMES` in crates/host/src/records.rs), and about how much
 * text it is given at once. */
const BATCH_GAMES = 100;
const BATCH_TEXT = 400_000;

/** A text of many games in parts of whole games, each small enough for one request. */
export function recordBatches(raw: string): string[] {
  // A header line that does not follow another one begins a game.
  const starts: number[] = [];
  let header = false;
  let at = 0;
  for (const line of raw.split('\n')) {
    const now = /^\s*\[\s*[A-Za-z0-9_]+\s+"/.test(line);
    if (now && !header) starts.push(at);
    if (line.trim()) header = now;
    at += line.length + 1;
  }
  if (starts.length === 0) return raw.trim() ? [raw] : [];
  // Moves without headers may stand before the first game that has some.
  if (raw.slice(0, starts[0]).trim()) starts.unshift(0);
  const out: string[] = [];
  let begin = 0;
  for (let index = 1; index <= starts.length; index += 1) {
    const end = index < starts.length ? starts[index] : raw.length;
    if (index === starts.length || index - begin >= BATCH_GAMES || end - starts[begin] >= BATCH_TEXT) {
      out.push(raw.slice(starts[begin], end));
      begin = index;
    }
  }
  return out;
}

/** The name of a game: who played, or the event. */
export function gameName(tags: readonly RecordTag[], unnamed: string): string {
  const [white, black, event] = ['White', 'Black', 'Event'].map((name) => tagOf({ tags: [...tags] }, name));
  if (white || black) return `${white || '?'} – ${black || '?'}`;
  return event || unnamed;
}

export function docOfRecord(
  record: GameRecord,
  kind: StudyDoc['kind'],
  unnamed: string,
  id: string,
  now: number,
): StudyDoc {
  return {
    id,
    kind,
    name: gameName(record.tags, unnamed),
    variant: record.variant,
    ...(record.fen ? { fen: record.fen } : {}),
    ...(record.comment ? { comment: record.comment } : {}),
    tags: record.tags,
    nodes: record.nodes.map((node) => ({ ...node })),
    updated: now,
  };
}

export function headOf(doc: StudyDoc): StudyHead {
  return {
    id: doc.id,
    kind: doc.kind,
    name: doc.name,
    variant: doc.variant,
    moves: doc.kind === 'game' ? lineThrough(doc.nodes, null).length : doc.nodes.length,
    result: tagOf(doc, 'Result'),
    date: tagOf(doc, 'Date'),
    event: tagOf(doc, 'Event'),
    updated: doc.updated,
    ...(doc.kind === 'book' && doc.nodes.some((node) => node.learn) ? { learn: learnedOf(doc.nodes) } : {}),
    ...(doc.kind === 'game' ? { white: tagOf(doc, 'White'), black: tagOf(doc, 'Black') } : {}),
    ...(doc.opening === undefined ? {} : { opening: doc.opening }),
  };
}

const plain = (value: string): string =>
  value.normalize('NFD').replace(/\p{M}/gu, '').replaceAll('đ', 'd').replaceAll('Đ', 'D').toLowerCase();

/** Those of `list` a search is about: every word is somewhere in what `textOf` says of them. */
function search<Item>(list: readonly Item[], query: string, textOf: (item: Item) => string): Item[] {
  const words = plain(query).split(/\s+/).filter(Boolean);
  return list.filter((item) => {
    const all = plain(textOf(item));
    return words.every((word) => all.includes(word));
  });
}

export const searchHeads = (heads: readonly StudyHead[], query: string): StudyHead[] =>
  search(heads, query, (head) => `${head.name} ${head.event} ${head.date} ${head.result}`);

/** Openings by either name, or by moves of theirs. */
export const searchOpenings = (openings: readonly OpeningInfo[], query: string): OpeningInfo[] =>
  search(
    openings,
    query,
    (opening) =>
      `${opening.name} ${opening.name_en} ${opening.moves.map((mv) => `${mv.notation} ${mv.traditional ?? ''}`).join(' ')}`,
  );

// ---------- named openings ----------

const nameOf = (opening: OpeningInfo, language: 'vi' | 'en'): string =>
  language === 'en' ? opening.name_en : opening.name;

/** A move without what only comments on it. */
const bare = (mv: { notation?: string; traditional?: string }): string | undefined =>
  mv.traditional ?? mv.notation?.replace(/[+#!?]+$/, '');

/** Other moves a side may play among those of an opening. In xiangqi the lines say where the pieces go,
 * and one move in between is no matter; in chess it makes another opening. */
const LOOSE: Record<StudyVariant, number> = { xiangqi: 1, standard: 0 };

/** The named opening the first moves of a game make, and how many of them it takes. The same opening
 * comes about in more than one order, so each side's moves are compared as a set; between two lines of
 * one length the one played in its own order gives the name. */
export function namedOpening(
  openings: readonly OpeningInfo[],
  variant: string,
  moves: readonly { notation?: string; traditional?: string }[],
  language: 'vi' | 'en',
): { opening: OpeningInfo; name: string; turns: number } | null {
  const studied = studiedAs(variant);
  if (!studied) return null;
  const texts = moves.map(bare);
  type Found = { opening: OpeningInfo; turns: number; size: number; exact: boolean };
  let found = null as Found | null;
  for (const opening of openings) {
    if (opening.variant !== studied) continue;
    for (const line of [opening.moves, opening.mirrored]) {
      if (line.length === 0 || line.length > moves.length || (found && found.size > line.length)) continue;
      const exact = line.every((mv, index) => bare(mv) === texts[index]);
      if (found?.size === line.length && !(exact && !found.exact)) continue;
      const places: number[] = [];
      for (const side of [0, 1]) {
        const wanted = line.filter((_, index) => index % 2 === side).map(bare);
        const played = texts
          .map((mv, index) => ({ mv, index }))
          .filter(({ index }) => index % 2 === side)
          .slice(0, wanted.length + LOOSE[studied]);
        for (const mv of wanted) {
          const place = played.findIndex((entry) => entry.mv !== undefined && entry.mv === mv);
          places.push(place < 0 ? Infinity : played.splice(place, 1)[0].index);
        }
      }
      const last = Math.max(...places);
      if (Number.isFinite(last)) found = { opening, turns: last + 1, size: line.length, exact };
    }
  }
  return found && { opening: found.opening, name: nameOf(found.opening, language), turns: found.turns };
}

/** A book of every named opening, on both wings; the last move of each says its name. */
export function bookOfOpenings(openings: readonly OpeningInfo[], language: 'vi' | 'en'): StudyNode[] {
  let nodes: StudyNode[] = [];
  for (const line of ['moves', 'mirrored'] as const) {
    for (const opening of openings) {
      const added = addLine(nodes, null, opening[line]);
      nodes = added.nodes;
      if (added.at !== null && !nodes[added.at].comment)
        nodes = changeNode(nodes, added.at, { comment: nameOf(opening, language) });
    }
  }
  return nodes;
}

/** A game that starts with `line`, from `fen` where it has a start of its own, as the host imports it. */
export function openingPgn(variant: string, line: readonly WrittenMove[], fen?: string): string {
  const moves = line.map((written, index) => `${index % 2 === 0 ? `${index / 2 + 1}. ` : ''}${moveName(written.mv)}`);
  return `[VariantId "${variant}"]\n${fen ? `[SetUp "1"]\n[FEN "${quoted(fen)}"]\n` : ''}\n${moves.join(' ')} *\n`;
}

// ---------- training ----------

/** What the trainer thinks of a move: in the book, or not and what the book has. */
export type Trained = { inBook: true; at: number } | { inBook: false; wanted: number[] };

export function trainMove(nodes: readonly StudyNode[], at: number | null, mv: Move): Trained {
  const index = childWith(nodes, at, mv);
  return index === undefined ? { inBook: false, wanted: childrenOf(nodes, at) } : { inBook: true, at: index };
}

/** The reply of the book at `at`: any of its moves, or those the player marked as bad left out while
 * there are others, and those with nothing left to learn while there are some of `open`. `roll` lies
 * between 0 and 1. */
export function bookReply(
  nodes: readonly StudyNode[],
  at: number | null,
  roll: number,
  open: ReadonlySet<number> = new Set(),
): number | null {
  const all = childrenOf(nodes, at);
  const sound = all.filter((index) => nodes[index].mark !== '?' && nodes[index].mark !== '??');
  const playable = sound.length > 0 ? sound : all;
  const unlearned = playable.filter((index) => open.has(index));
  const from = unlearned.length > 0 ? unlearned : playable;
  return from.length === 0 ? null : from[Math.min(from.length - 1, Math.floor(roll * from.length))];
}

// Learning a book by heart: a position answered right comes back after longer and longer, one answered
// wrong the same day.

/** Days until a position comes back after so many right answers. */
const REPEATS = [0, 1, 3, 7, 16, 35, 90];
/** Right answers on so many days make a move known. */
export const KNOWN = 3;

/** The day of a moment, counted from 1970, by the clock of this computer. */
export function dayNumber(now: number): number {
  const date = new Date(now);
  return Math.round(Date.UTC(date.getFullYear(), date.getMonth(), date.getDate()) / 86_400_000);
}

/** The tree after the position behind `at` was answered: with the move `right`, or wrong when it is
 * null. A position has one state, kept at the move it was answered with. */
export function answerCard(
  nodes: readonly StudyNode[],
  at: number | null,
  right: number | null,
  today: number,
): StudyNode[] {
  const answers = childrenOf(nodes, at);
  const before = answers.map((index) => nodes[index].learn).find((learn) => learn !== undefined);
  let learn: Learned = { step: 0, due: today };
  if (right !== null) {
    const step = Math.min((before?.step ?? 0) + 1, REPEATS.length - 1);
    // Practised before its day: that is no proof of remembering it.
    learn = before && before.step > 0 && before.due > today ? before : { step, due: today + REPEATS[step] };
  }
  const place = right ?? answers[0];
  let out = [...nodes];
  for (const index of answers)
    if (index === place || nodes[index].learn)
      out = changeNode(out, index, { learn: index === place ? learn : undefined });
  return out;
}

/** The positions to answer today, as the moves before them. */
export function dueCards(nodes: readonly StudyNode[], today: number): (number | null)[] {
  return nodes.flatMap(({ parent, learn }) => (learn && learn.due <= today ? [parent ?? null] : []));
}

/** The moves behind which something is left to learn for the player, who has the first move or not. */
export function newBranches(nodes: readonly StudyNode[], first: boolean): Set<number> {
  const plies: number[] = [];
  nodes.forEach(({ parent }) => plies.push(parent === undefined ? 0 : plies[parent] + 1));
  const answered = new Set(nodes.flatMap(({ parent = -1, learn }) => (learn && learn.step >= KNOWN ? [parent] : [])));
  const out = new Set<number>();
  // A move comes after the one before it in the list, so the last ones first.
  for (let index = nodes.length - 1; index >= 0; index -= 1) {
    const { parent = -1 } = nodes[index];
    const own = (plies[index] % 2 === 0) === first;
    if (out.has(index) || (own && !answered.has(parent))) out.add(parent);
  }
  return out;
}

function learnedOf(nodes: readonly StudyNode[]): { known: number; dues: number[] } {
  const all = nodes.flatMap(({ learn }) => (learn ? [learn] : []));
  return { known: all.filter(({ step }) => step >= KNOWN).length, dues: all.map(({ due }) => due) };
}

/** How many moves of a book are known, are being learned and are due by `today`. */
export function learnedBy(
  head: Pick<StudyHead, 'learn'>,
  today: number,
): { known: number; learning: number; due: number } {
  const { known, dues } = head.learn ?? { known: 0, dues: [] };
  return { known, learning: dues.length - known, due: dues.filter((due) => due <= today).length };
}

/** Whose turn it is behind `at`. */
export function sideAfter(doc: Pick<StudyDoc, 'fen' | 'nodes'>, at: number | null): Color {
  return sideAt((doc.fen?.split(/\s+/)[1] ?? 'w') === 'b' ? 'Black' : 'White', pathTo(doc.nodes, at).length);
}

/** A question of the opening quiz: the moves up to it, for the side to move to go on. */
export interface QuizQuestion {
  opening: OpeningInfo;
  moves: WrittenMove[];
}

/** An opening of `among` and how far it is played: at least its first two moves, unless it is
 * shorter. The two rolls lie between 0 and 1. */
export function quizQuestion(
  among: readonly OpeningInfo[],
  rolls: readonly [number, number, number],
): QuizQuestion | null {
  if (among.length === 0) return null;
  const opening = among[Math.min(among.length - 1, Math.floor(rolls[0] * among.length))];
  const line = rolls[1] < 0.5 || opening.mirrored.length === 0 ? opening.moves : opening.mirrored;
  const least = Math.min(2, line.length);
  const count = least + Math.min(line.length - least, Math.floor(rolls[2] * (line.length - least + 1)));
  return { opening, moves: line.slice(0, count) };
}

// ---------- guessing the moves of a game ----------

export interface Guess {
  /** The place of the move in the game. */
  at: number;
  points: number;
  /** The very move of the game. */
  same: boolean;
}

/** The average points of the guesses, 0 to 100; null without any. */
export function guessScore(guesses: readonly Guess[]): number | null {
  return guesses.length === 0
    ? null
    : Math.round(guesses.reduce((sum, guess) => sum + guess.points, 0) / guesses.length);
}

/** Whose turn it is after `ply` moves from a start where `first` moves. */
export function sideAt(first: Color, ply: number): Color {
  const other: Color = first === 'White' ? 'Black' : 'White';
  return ply % 2 === 0 ? first : other;
}
