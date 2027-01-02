import { describe, expect, it } from 'vitest';
import type { OpeningInfo, VariantInfo, WrittenMove } from '../../../../shared/protocol/index';
import {
  type StudyDoc,
  type StudyNode,
  addLine,
  addMove,
  answerCard,
  bookOfOpenings,
  bookReply,
  changeNode,
  childrenOf,
  dayNumber,
  docOfRecord,
  dueCards,
  fenOfPosition,
  gameName,
  guessScore,
  headOf,
  learnedBy,
  lineThrough,
  mergeTrees,
  namedOpening,
  newBranches,
  openingPgn,
  pathTo,
  promote,
  quizQuestion,
  readDoc,
  readStudyJson,
  recordBatches,
  removeBranch,
  searchHeads,
  sideAfter,
  studyAt,
  studyJson,
  studyPgn,
  trainMove,
  treeLines,
} from './study';

const square = (name: string) => ({ file: name.charCodeAt(0) - 97, rank: Number(name.slice(1)) - 1 });
const mv = (text: string, traditional?: string): WrittenMove => {
  const [, from, to] = /^([a-i]\d+)([a-i]\d+)$/.exec(text) as RegExpExecArray;
  return { mv: { from: square(from), to: square(to) }, notation: text, ...(traditional ? { traditional } : {}) };
};
const tree = (...lines: string[]): StudyNode[] =>
  lines.reduce<StudyNode[]>(
    (nodes, line) =>
      addLine(
        nodes,
        null,
        line.split(' ').map((entry) => mv(entry)),
      ).nodes,
    [],
  );
const names = (nodes: readonly StudyNode[], at: readonly number[]): string =>
  at.map((index) => nodes[index].mv.notation).join(' ');
const doc = (nodes: StudyNode[], more: Partial<StudyDoc> = {}): StudyDoc => ({
  id: '1',
  kind: 'book',
  name: 'Sách',
  variant: 'xiangqi',
  tags: [],
  nodes,
  updated: 5,
  ...more,
});

describe('a tree of moves', () => {
  const nodes = tree('h3e3 h10g8 h1g3', 'h3e3 b10c8 h1g3', 'c4c5');
  it('keeps every line once', () => {
    expect(nodes).toHaveLength(6);
    expect(childrenOf(nodes, null).map((index) => nodes[index].mv.notation)).toEqual(['h3e3', 'c4c5']);
    expect(names(nodes, lineThrough(nodes, null))).toBe('h3e3 h10g8 h1g3');
    const other = childrenOf(nodes, 0)[1];
    expect(names(nodes, lineThrough(nodes, other))).toBe('h3e3 b10c8 h1g3');
    expect(names(nodes, pathTo(nodes, other))).toBe('h3e3 b10c8');
    expect(addMove(nodes, null, mv('c4c5')).nodes).toHaveLength(6);
    expect(studyAt(doc(nodes), other).moves).toHaveLength(2);
    expect(studyAt(doc(nodes, { fen: 'x w' }), null)).toEqual({ variant: 'xiangqi', fen: 'x w' });
  });

  it('loses a branch with everything after it', () => {
    const left = removeBranch(nodes, 0);
    expect(left).toEqual([{ mv: mv('c4c5') }]);
    const without = removeBranch(nodes, childrenOf(nodes, 0)[0]);
    expect(names(without, lineThrough(without, null))).toBe('h3e3 b10c8 h1g3');
    expect(without.every((node, index) => node.parent === undefined || node.parent < index)).toBe(true);
  });

  it('makes another move the main one', () => {
    const other = childrenOf(nodes, 0)[1];
    const next = promote(nodes, other);
    expect(names(next.nodes, lineThrough(next.nodes, null))).toBe('h3e3 b10c8 h1g3');
    expect(next.nodes[next.at].mv.notation).toBe('b10c8');
    expect(next.nodes).toHaveLength(6);
    expect(next.nodes.every((node, index) => node.parent === undefined || node.parent < index)).toBe(true);
  });

  it('puts two trees together and keeps the notes that are there', () => {
    const mine = changeNode(tree('h3e3 h10g8'), 0, { comment: 'của tôi', mark: '!' });
    const theirs = changeNode(changeNode(tree('h3e3 b10c8'), 0, { comment: 'của họ' }), 1, { mark: '?' });
    const both = mergeTrees(mine, theirs);
    expect(both).toHaveLength(3);
    expect(both[0]).toMatchObject({ comment: 'của tôi', mark: '!' });
    expect(both[2]).toMatchObject({ parent: 0, mark: '?' });
    expect(changeNode(mine, 0, { comment: '', mark: undefined })[0]).toEqual({ mv: mv('h3e3') });
  });

  it('is laid out as runs of moves with the variations beside them', () => {
    const lines = treeLines(nodes);
    expect(lines.map((line) => names(nodes, line.nodes))).toEqual(['h3e3', 'h10g8', 'h1g3']);
    expect(lines[0].variations[0].variations.map((line) => names(nodes, line.nodes))).toEqual(['c4c5']);
    expect(lines[1].variations[0].variations.map((line) => names(nodes, line.nodes))).toEqual(['b10c8 h1g3']);
    expect(treeLines([])).toEqual([]);
    // Every move is in the layout once.
    const all = (entries: ReturnType<typeof treeLines>): number[] =>
      entries.flatMap((line) => [...line.nodes, ...line.variations.flatMap((variation) => all(variation.variations))]);
    expect(all(lines).sort()).toEqual(nodes.map((_, index) => index));
  });
});

describe('writing and reading', () => {
  it('writes a PGN with variations, notes and marks', () => {
    let nodes = tree('h3e3 h10g8 h1g3', 'h3e3 b10c8 h1g3', 'c4c5');
    nodes = changeNode(nodes, 0, { comment: 'nước {tiên} phổ biến', mark: '!' });
    nodes = changeNode(nodes, childrenOf(nodes, 0)[1], { mark: '?!' });
    const text = studyPgn(
      doc(nodes, {
        comment: 'Mở đầu',
        tags: [
          { name: 'White', value: 'A "B"' },
          { name: 'Result', value: '1-0' },
        ],
      }),
    );
    expect(text).toBe(
      '[Event "Sách"]\n[White "A \\"B\\""]\n[Result "1-0"]\n[VariantId "xiangqi"]\n\n' +
        '{Mở đầu} 1. h3e3! {nước tiên phổ biến} (1. c4c5) 1... h10g8 (1... b10c8?! 2. h1g3) 2. h1g3 1-0\n',
    );
    expect(studyPgn(doc(tree('h10g8 h1g3'), { fen: 'f b' }), { blackFirst: true })).toContain(
      '[SetUp "1"]\n[FEN "f b"]\n\n1... h10g8 2. h1g3 *',
    );
  });

  it('writes the moves as in Vietnam only when all of them can be', () => {
    const nodes = addLine([], null, [mv('h3e3', 'P2-5'), mv('h10g8', 'M8.7')]).nodes;
    expect(studyPgn(doc(nodes), { traditional: true })).toContain('1. P2-5 M8.7 *');
    expect(studyPgn(doc([...nodes, { parent: 1, mv: mv('h1g3') }]), { traditional: true })).toContain(
      '1. h3e3 h10g8 2. h1g3 *',
    );
  });

  it('keeps documents as JSON and refuses what is none', () => {
    const own = doc(changeNode(tree('h3e3 h10g8'), 1, { comment: 'ghi chú', score: 35 }));
    const { id: _, ...rest } = own;
    expect(readStudyJson(studyJson([own]))).toEqual([rest]);
    for (const wrong of [
      '',
      '[]',
      '{"docs":[]}',
      '{"format":"fog-chess-study","docs":[{"kind":"book","variant":"xiangqi","nodes":[{"parent":3,"mv":{}}]}]}',
    ]) {
      expect(readStudyJson(wrong)).toBeNull();
    }
    // A parent that does not come before its move would make the tree a circle.
    const circle = JSON.parse(studyJson([own])) as { docs: { nodes: { parent?: number }[] }[] };
    circle.docs[0].nodes[0].parent = 1;
    expect(readStudyJson(JSON.stringify(circle))).toBeNull();
  });

  it('cuts a file of many games between the games', () => {
    const game = (index: number): string => `[Event "${index}"]\n[White "A"]\n\n1. h3e3 {[%x "y"]} h10g8 *\n\n`;
    const many = Array.from({ length: 250 }, (_, index) => game(index)).join('');
    const parts = recordBatches(many);
    expect(parts).toHaveLength(3);
    expect(parts.join('')).toBe(many);
    expect(parts.map((part) => part.split('[Event').length - 1)).toEqual([100, 100, 50]);
    expect(recordBatches('1. h3e3 h10g8 *')).toEqual(['1. h3e3 h10g8 *']);
    expect(recordBatches(`1. h3e3 *\n\n${game(1)}`)).toHaveLength(1);
    expect(recordBatches(' \n ')).toEqual([]);
  });

  it('names games and finds them again', () => {
    expect(
      gameName(
        [
          { name: 'White', value: 'Lại Lý Huynh' },
          { name: 'Black', value: '?' },
        ],
        'x',
      ),
    ).toBe('Lại Lý Huynh – ?');
    expect(gameName([{ name: 'Event', value: '????' }], 'Không tên')).toBe('Không tên');
    const record = {
      tags: [
        { name: 'White', value: 'Lại Lý Huynh' },
        { name: 'Black', value: 'Đặng Hữu Trang' },
        { name: 'Result', value: '1-0' },
      ],
      variant: 'xiangqi',
      nodes: tree('h3e3 h10g8', 'c4c5'),
    };
    const head = headOf(docOfRecord(record, 'game', 'x', '7', 9));
    expect(head).toMatchObject({ id: '7', moves: 2, result: '1-0', name: 'Lại Lý Huynh – Đặng Hữu Trang' });
    expect(searchHeads([head], 'dang huynh')).toEqual([head]);
    expect(searchHeads([head], 'ho vinh hoa')).toEqual([]);
  });
});

const opening = (id: string, moves: WrittenMove[], mirrored: WrittenMove[]): OpeningInfo => ({
  id,
  variant: 'xiangqi',
  name: `vi ${id}`,
  name_en: `en ${id}`,
  about: '',
  about_en: '',
  moves,
  mirrored,
});
const CANNON = opening('cannon', [mv('h3e3', 'P2-5')], [mv('b3e3', 'P8-5')]);
const SCREEN = opening(
  'screen',
  [mv('h3e3', 'P2-5'), mv('h10g8', 'M8.7'), mv('h1g3', 'M2.3'), mv('b10c8', 'M2.3')],
  [mv('b3e3', 'P8-5'), mv('b10c8', 'M2.3'), mv('b1c3', 'M8.7'), mv('h10g8', 'M8.7')],
);

describe('named openings', () => {
  const played = (...moves: string[]) => moves.map((traditional) => ({ traditional }));
  it('are known in any order and on both wings', () => {
    const name = (...moves: string[]) => {
      const found = namedOpening([CANNON, SCREEN], 'xiangqi', played(...moves), 'vi');
      return found && [found.name, found.turns];
    };
    expect(name('P2-5')).toEqual(['vi cannon', 1]);
    expect(name('P2-5', 'M8.7', 'M2.3', 'M2.3')).toEqual(['vi screen', 4]);
    expect(name('M2.3', 'M2.3', 'P2-5', 'M8.7')).toEqual(['vi screen', 4]);
    expect(name('P8-5', 'M2.3', 'M8.7', 'M8.7', 'B1.1')).toEqual(['vi screen', 4]);
    // One other move in between is no matter, two are another opening.
    expect(name('P2-5', 'M8.7', 'B1.1', 'M2.3', 'M2.3')).toEqual(['vi screen', 5]);
    expect(name('B3.1', 'B3.1')).toBeNull();
    expect(namedOpening([CANNON], 'standard', played('P2-5'), 'vi')).toBeNull();
    // A game with moves that have no such name.
    expect(namedOpening([CANNON], 'xiangqi', [{}, {}], 'en')).toBeNull();
  });

  it('are one exact line in chess, whatever the order', () => {
    const chess = (id: string, ...moves: string[]): OpeningInfo => ({
      ...opening(
        id,
        moves.map((notation) => ({ mv: mv('a1a1').mv, notation })),
        [],
      ),
      variant: 'standard',
    });
    const lines = [
      chess('queen pawn', 'd4', 'd5'),
      chess('gambit', 'd4', 'd5', 'c4'),
      chess('english', 'c4', 'd5', 'd4'),
      chess('check', 'd4', 'Bb4'),
    ];
    const name = (...moves: string[]) => {
      const found = namedOpening(
        lines,
        'classic-square-8',
        moves.map((notation) => ({ notation })),
        'vi',
      );
      return found && [found.name, found.turns];
    };
    expect(name('d4', 'd5')).toEqual(['vi queen pawn', 2]);
    // Two lines come to the same position: the one played in its own order gives the name.
    expect(name('d4', 'd5', 'c4')).toEqual(['vi gambit', 3]);
    expect(name('c4', 'd5', 'd4')).toEqual(['vi english', 3]);
    // Another move in between is another opening, and a check is written behind the move.
    expect(name('e4', 'd5', 'd4')).toBeNull();
    expect(name('d4', 'Bb4+')).toEqual(['vi check', 2]);
  });

  it('of the data are told by their own names', () => {
    const texts = import.meta.glob('../../../../../../data/openings/*.toml', {
      query: '?raw',
      import: 'default',
      eager: true,
    }) as Record<string, string>;
    const text = Object.entries(texts).find(([path]) => path.endsWith('standard.toml'))?.[1] ?? '';
    const field = (part: string, name: string): string => new RegExp(`^${name} = "(.+)"`, 'm').exec(part)?.[1] ?? '';
    const all = text
      .split('[[openings]]')
      .slice(1)
      .map((part): OpeningInfo => ({
        ...opening(
          field(part, 'id'),
          field(part, 'moves')
            .split(' ')
            .map((entry) => mv(entry)),
          [],
        ),
        variant: 'standard',
        name: field(part, 'name'),
        name_en: field(part, 'name_en'),
      }));
    expect(all.length).toBeGreaterThanOrEqual(120);
    for (const names of [
      all.map((entry) => entry.id),
      all.map((entry) => entry.name),
      all.map((entry) => entry.name_en),
    ])
      expect(new Set(names).size).toBe(all.length);
    for (const entry of all)
      expect(namedOpening(all, 'standard', entry.moves, 'vi'), entry.id).toMatchObject({
        name: entry.name,
        turns: entry.moves.length,
      });
  });

  it('make a book, a game to play on and questions', () => {
    const nodes = bookOfOpenings([CANNON, SCREEN], 'en');
    expect(childrenOf(nodes, null)).toHaveLength(2);
    expect(nodes[0].comment).toBe('en cannon');
    expect(nodes).toHaveLength(8);
    expect(openingPgn('xiangqi', SCREEN.moves)).toBe('[VariantId "xiangqi"]\n\n1. h3e3 h10g8 2. h1g3 b10c8 *\n');
    expect(quizQuestion([], [0, 0, 0])).toBeNull();
    expect(quizQuestion([SCREEN], [0.99, 0, 0])?.moves).toHaveLength(2);
    expect(quizQuestion([CANNON, SCREEN], [0.99, 0.9, 0.999])?.moves).toEqual(SCREEN.mirrored);
    expect(quizQuestion([CANNON, SCREEN], [0, 0, 0.5])?.moves).toEqual(CANNON.moves);
    // Chess has no other wing.
    expect(quizQuestion([{ ...SCREEN, mirrored: [] }], [0, 0.9, 0.999])?.moves).toEqual(SCREEN.moves);
  });
});

describe('training', () => {
  const nodes = changeNode(tree('h3e3 h10g8 h1g3', 'h3e3 b10c8', 'h3e3 g10e8'), 1, { mark: '??' });
  it('knows the moves of the book', () => {
    expect(trainMove(nodes, null, mv('h3e3').mv)).toEqual({ inBook: true, at: 0 });
    expect(trainMove(nodes, null, mv('c4c5').mv)).toEqual({ inBook: false, wanted: [0] });
  });

  it('answers with any move of the book but the bad ones', () => {
    const replies = [0, 0.3, 0.6, 0.999].map((roll) => nodes[bookReply(nodes, 0, roll) as number].mv.notation);
    expect(new Set(replies)).toEqual(new Set(['b10c8', 'g10e8']));
    expect(bookReply(nodes, nodes.length - 1, 0.5)).toBeNull();
    expect(bookReply(changeNode(tree('h3e3'), 0, { mark: '?' }), null, 0.5)).toBe(0);
  });

  it('prefers the lines with something left to learn', () => {
    const today = 100;
    let known = tree('h3e3 h10g8 h1g3', 'h3e3 b10c8 b1c3');
    // The first move and the answer behind h10g8 are known, the one behind b10c8 is not.
    for (const day of [0, 1, 4])
      for (const [at, right] of [
        [null, 0],
        [1, 2],
      ] as const)
        known = answerCard(known, at, right, today + day);
    expect([...newBranches(known, true)].sort()).toEqual([-1, 0, 3]);
    for (const roll of [0, 0.5, 0.999]) expect(bookReply(known, 0, roll, newBranches(known, true))).toBe(3);
    // The other side has not learned anything.
    expect([...newBranches(known, false)].sort()).toEqual([-1, 0]);
  });

  it('brings a position back after longer and longer', () => {
    const start = tree('h3e3 h10g8 h1g3', 'h3e3 h10g8 b1c3');
    const learn = (nodes: StudyNode[]) => nodes.map((node) => node.learn);
    let now = answerCard(start, 1, 2, 10);
    expect(learn(now)[2]).toEqual({ step: 1, due: 11 });
    expect(dueCards(now, 10)).toEqual([]);
    expect(dueCards(now, 11)).toEqual([1]);
    // The same day again proves nothing, the day it is due does.
    expect(answerCard(now, 1, 2, 10)).toEqual(now);
    now = answerCard(now, 1, 2, 11);
    expect(learn(now)[2]).toEqual({ step: 2, due: 14 });
    // Another move of the book takes the state of the position over.
    now = answerCard(now, 1, 3, 15);
    expect(learn(now)).toEqual([undefined, undefined, undefined, { step: 3, due: 22 }]);
    const head = headOf({ id: 'x', kind: 'book', name: '', variant: 'xiangqi', tags: [], nodes: now, updated: 0 });
    expect(learnedBy(head, 21)).toEqual({ known: 1, learning: 0, due: 0 });
    expect(learnedBy(head, 22)).toEqual({ known: 1, learning: 0, due: 1 });
    // Wrong: from the beginning, and the same day.
    now = answerCard(now, 1, null, 22);
    expect(learn(now)).toEqual([undefined, undefined, { step: 0, due: 22 }, undefined]);
    expect(dueCards(now, 22)).toEqual([1]);
    expect(
      learnedBy(
        headOf({ id: 'x', kind: 'book', name: '', variant: 'xiangqi', tags: [], nodes: start, updated: 0 }),
        22,
      ),
    ).toEqual({ known: 0, learning: 0, due: 0 });
    // It is kept with the book, and what makes no sense is left out.
    const doc = { id: 'x', kind: 'book' as const, name: 'b', variant: 'xiangqi', tags: [], nodes: now, updated: 0 };
    expect(readDoc(JSON.parse(JSON.stringify(doc)))?.nodes).toEqual(now);
    const odd = JSON.parse(JSON.stringify(doc)) as { nodes: { learn?: unknown }[] };
    odd.nodes[2].learn = { step: 99, due: 1 };
    expect(readDoc(odd)?.nodes[2].learn).toBeUndefined();
  });

  it('counts days by the clock of the computer', () => {
    const day = dayNumber(new Date(2026, 11, 26, 0, 1).getTime());
    expect(dayNumber(new Date(2026, 11, 26, 23, 59).getTime())).toBe(day);
    expect(dayNumber(new Date(2026, 11, 27, 0, 1).getTime())).toBe(day + 1);
    expect(sideAfter({ nodes: tree('h3e3 h10g8') }, 0)).toBe('Black');
    expect(sideAfter({ fen: '9/9 b - - 0 1', nodes: [] }, null)).toBe('Black');
  });

  it('counts guesses', () => {
    expect(guessScore([])).toBeNull();
    expect(
      guessScore([
        { at: 0, points: 100, same: true },
        { at: 2, points: 51, same: false },
      ]),
    ).toBe(76);
  });
});

describe('a position set up by hand', () => {
  const at = (color: 'White' | 'Black', piece: string, square: string) => ({
    color,
    piece,
    square: { file: square.charCodeAt(0) - 97, rank: Number(square.slice(1)) - 1 },
  });

  it('is written as a FEN, with castling where king and rook are at home', () => {
    const pieces = [
      ['king', 'K'],
      ['rook', 'R'],
      ['pawn', 'P'],
    ].map(([id, symbol]) => ({ id, symbol })) as VariantInfo['pieces'];
    const chess = { width: 8, height: 8, pieces };
    const position = {
      to_move: 'Black' as const,
      pieces: [
        at('White', 'king', 'e1'),
        at('White', 'rook', 'h1'),
        at('Black', 'king', 'e8'),
        at('Black', 'rook', 'a8'),
        at('Black', 'pawn', 'h7'),
      ],
    };
    expect(fenOfPosition(position, chess)).toBe('r3k3/7p/8/8/8/8/8/4K2R b Kq - 0 1');
    expect(
      fenOfPosition(
        { to_move: 'White', pieces: [at('White', 'king', 'd1'), at('White', 'rook', 'h1'), at('Black', 'king', 'e8')] },
        chess,
      ),
    ).toBe('4k3/8/8/8/8/8/8/3K3R w - - 0 1');
  });

  it('has ten rows in xiangqi, and no castling', () => {
    const pieces = [
      ['general', 'G'],
      ['chariot', 'R'],
    ].map(([id, symbol]) => ({ id, symbol })) as VariantInfo['pieces'];
    const position = {
      to_move: 'White' as const,
      pieces: [at('White', 'general', 'e1'), at('White', 'chariot', 'i10'), at('Black', 'general', 'd9')],
    };
    expect(fenOfPosition(position, { width: 9, height: 10, pieces })).toBe('8R/3g5/9/9/9/9/9/9/9/4G4 w - - 0 1');
  });
});
