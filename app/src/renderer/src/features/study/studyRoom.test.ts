import { afterEach, describe, expect, it } from 'vitest';
import type { EndgameInfo, PuzzleView, VariantInfo } from '../../../../shared/protocol/index';
import { drillTitle, nextDrill, themedDrills } from '../club/drills';
import { fileName } from '../../shared/lib/files';
import {
  boardRows,
  displayRows,
  pointLines,
  puzzleStory,
  recordText,
  setMirrored,
  sideways,
} from '../../shared/lib/logic';
import { type Drill, runDrill } from '../club/drills';
import {
  GOOD_ANSWER,
  RUN_STRENGTH,
  START_RATING,
  addEndgame,
  addQuiz,
  emptyProgress,
  helpInRun,
  meetInRun,
  newlyEarned,
  readProgress,
} from '../../shared/lib/progress';
import { setLanguage, strings } from '../../shared/i18n/strings';
import { studiedAs, studyNaming } from '../../shared/lib/study';
import { decode } from './StudyImport';

// Roadmap 47: the mirror, moves written as in Vietnam, endings by theme, the opening quiz.

const ENDGAMES = Object.values(
  import.meta.glob('../../../../../../data/endgames/*.toml', { query: '?raw', import: 'default', eager: true }),
) as string[];
const PUZZLES = Object.values(
  import.meta.glob('../../../../../../data/puzzles/*.toml', { query: '?raw', import: 'default', eager: true }),
) as string[];

const AT = new Date(2026, 11, 26, 12).getTime();

afterEach(() => {
  setLanguage('vi');
  setMirrored(false);
});

const info = (patch: Partial<VariantInfo> = {}): VariantInfo =>
  ({ geometry: 'square', players: 2, width: 9, height: 10, frames: [], zones: [], ...patch }) as unknown as VariantInfo;

describe('the mirror', () => {
  it('exchanges left and right, and nothing else', () => {
    const plain = boardRows(info(), 'White');
    setMirrored(true);
    const turned = boardRows(info(), 'White');
    expect(turned.map((row) => [...row].reverse())).toEqual(plain);
    expect(turned[0][0]).toEqual({ file: 8, rank: 9 });
    expect(boardRows(info(), 'Black')[0][0]).toEqual({ file: 0, rank: 0 });
    // The squares themselves are listed as ever for whoever asks without a board.
    expect(displayRows(9, 10, 'White')).toEqual(plain);
  });

  it('moves the lines with the squares', () => {
    const board = info({ zones: [] });
    const plain = pointLines(board, 'White');
    setMirrored(true);
    const turned = pointLines(board, 'White');
    const width = (100 / 10) * 9;
    const key = (line: { kind: string; x1: number; y1: number; x2: number; y2: number }, flip: boolean): string => {
      const ends = [
        [flip ? width - line.x1 : line.x1, line.y1],
        [flip ? width - line.x2 : line.x2, line.y2],
      ].map(([x, y]) => `${x.toFixed(3)},${y.toFixed(3)}`);
      return `${line.kind} ${ends.sort().join(' ')}`;
    };
    expect(turned.lines.map((line) => key(line, true)).sort()).toEqual(
      plain.lines.map((line) => key(line, false)).sort(),
    );
    expect(sideways(info())).toBe(-1);
  });

  it('leaves boards of other shapes and of more players as they are', () => {
    setMirrored(true);
    for (const patch of [{ geometry: 'hex' }, { geometry: 'round' }, { players: 4 }] as Partial<VariantInfo>[])
      expect(sideways(info(patch))).toBe(1);
  });
});

describe('moves and puzzles in words', () => {
  it('writes a move as in Vietnam where it can be', () => {
    expect(recordText({ notation: 'Che3', traditional: 'P2-5' }, true)).toBe('P2-5');
    expect(recordText({ notation: 'Che3', traditional: 'P2-5' }, false)).toBe('Che3');
    expect(recordText({ notation: 'e4' }, true)).toBe('e4');
    expect(recordText({}, true)).toBe('?');
    expect(recordText(undefined, true)).toBe('?');
  });

  it('asks for an advantage without promising a mate', () => {
    const puzzle = {
      state: 'playing',
      found: 0,
      mate: 3,
      gain: true,
      solver: 'White',
      board: { view: {} },
    } as unknown as PuzzleView;
    const rules = { win: 'checkmate', geometry: 'square', players: 2, pieces: [] } as unknown as VariantInfo;
    const xiangqi = { ...rules, pieces: [{ family: 'xiangqi' }] } as VariantInfo;
    expect(puzzleStory(puzzle, rules)).toContain('ưu thế');
    expect(puzzleStory(puzzle, xiangqi)).toBe(strings.puzzleTaskGain('Đỏ'));
    expect(puzzleStory({ ...puzzle, found: 1 }, rules)).toBe(strings.puzzleGoOnGain);
    expect(puzzleStory({ ...puzzle, gain: undefined } as PuzzleView, rules)).not.toContain('ưu thế');
  });

  it('has a name for every theme of the data, in both languages', () => {
    const endings = new Set(
      ENDGAMES.flatMap((text) => [...text.matchAll(/^theme = "(.+)"/gm)].map((match) => match[1])),
    );
    const puzzles = new Set(
      PUZZLES.flatMap((text) =>
        [...text.matchAll(/^themes = \[(.+)\]/gm)].flatMap((match) =>
          [...match[1].matchAll(/"(.+?)"/g)].map((word) => word[1]),
        ),
      ),
    );
    expect(endings.size).toBeGreaterThanOrEqual(12);
    expect(puzzles.size).toBeGreaterThanOrEqual(4);
    for (const language of ['vi', 'en'] as const) {
      setLanguage(language);
      for (const theme of endings) expect(strings.endgameTheme(theme), theme).not.toBe(theme);
      for (const theme of puzzles) expect(strings.puzzleTheme(theme), theme).not.toBe(theme);
    }
  });
});

const ending = (id: string, theme: string, rating: number): EndgameInfo =>
  ({
    id,
    variant: 'xiangqi',
    theme,
    goal: 'win',
    color: 'White',
    rating,
    position: { pieces: [], to_move: 'White' },
  }) as EndgameInfo;

describe('endings by theme', () => {
  const drills = themedDrills([ending('c', 'horse', 1500), ending('a', 'horse', 900), ending('b', 'cannon', 1100)]);

  it('numbers them within their theme, the easiest first', () => {
    expect(drills.map((entry) => entry.id)).toEqual(['a', 'b', 'c']);
    expect(drills.map(drillTitle)).toEqual(['Đơn Mã 1', 'Đơn Pháo 1', 'Đơn Mã 2']);
    expect(drills.every((entry) => entry.board === 'xiangqi' && entry.game === 'xiangqi')).toBe(true);
  });

  it('gives the one closest to the strength of the player that is not done', () => {
    expect(nextDrill(drills, [], 1150)?.id).toBe('b');
    expect(nextDrill(drills, ['b'], 1150)?.id).toBe('a');
    expect(nextDrill(drills, ['a', 'b', 'c'], 1450)?.id).toBe('c');
    expect(nextDrill([], [], 1000)).toBeNull();
  });
});

describe('what was practised', () => {
  it('keeps the points of the quiz by opening, and a streak of good answers', () => {
    let progress = emptyProgress();
    for (const points of [100, GOOD_ANSWER, 40, 90]) progress = addQuiz(progress, 'same-cannons', points, AT);
    expect(progress.quiz.openings).toEqual({ 'same-cannons': { asked: 4, points: 230 + GOOD_ANSWER } });
    expect([progress.quiz.streak, progress.quiz.bestStreak]).toEqual([1, 2]);
    expect(readProgress(JSON.stringify(progress))).toEqual(progress);
    for (let index = 0; index < 8; index += 1) progress = addQuiz(progress, 'same-cannons', 100, AT);
    const before = progress;
    progress = addQuiz(progress, 'same-cannons', 100, AT);
    expect(newlyEarned(before, progress)).toContain('opening-streak');
  });

  it('rates an ending once, and counts every try of the month', () => {
    const passed = addEndgame(emptyProgress(), 'one', 1200, true, AT);
    expect(passed.endgames.rating.value).toBeGreaterThan(START_RATING);
    expect(passed.drills).toContain('one');
    const again = addEndgame(passed, 'one', 1200, false, AT);
    expect(again.endgames.rating).toEqual(passed.endgames.rating);
    expect(again.endgames.months).toEqual({ '2026-12': { played: 2, passed: 1 } });
    expect(readProgress(JSON.stringify(again))).toEqual(again);
  });

  it('survives counts that make no sense', () => {
    const broken = readProgress(
      '{"quiz":{"openings":{"a":{"asked":-3,"points":"x"},"b":7},"streak":"no"},"endgames":{"months":[1],"rating":4}}',
    );
    expect(broken.quiz.streak).toBe(0);
    expect(Object.values(broken.quiz.openings).every((entry) => entry.asked >= 0 && entry.points >= 0)).toBe(true);
    expect(broken.endgames.rating.value).toBe(START_RATING);
  });
});

describe('files', () => {
  it('names a file so that every system takes it', () => {
    expect(fileName('Nguyễn Văn Đỏ – Trần Đen')).toBe('Nguyễn Văn Đỏ – Trần Đen');
    expect(fileName('a/b\\c:d*e?"f"<g>|h.')).not.toMatch(/[<>:"/\\|?*]/);
    expect(fileName('../../a')).not.toMatch(/^\.|[/\\]/);
    expect(fileName(' ... ')).toBe('fog-chess');
    expect(fileName('x'.repeat(500)).length).toBeLessThanOrEqual(120);
  });

  it('reads old Chinese files as well as new ones', () => {
    expect(decode(new TextEncoder().encode('炮二平五 – Đỏ').buffer as ArrayBuffer)).toBe('炮二平五 – Đỏ');
    // The same in GB 18030.
    expect(decode(new Uint8Array([0xc5, 0xda, 0xb6, 0xfe, 0xc6, 0xbd, 0xce, 0xe5]).buffer)).toBe('炮二平五');
  });
});

it('the games of the study room are xiangqi and chess without the fog', () => {
  expect(['xiangqi', 'classic-xiangqi', 'xiangqi-fog', 'fog-xiangqi', 'classic-janggi'].map(studiedAs)).toEqual([
    'xiangqi',
    'xiangqi',
    null,
    null,
    null,
  ]);
  expect(['standard', 'classic-square-8', 'fog', 'classic-square-10', 'classic_fog-square-8'].map(studiedAs)).toEqual([
    'standard',
    'standard',
    null,
    null,
    null,
  ]);
  expect(['classic-xiangqi', 'standard'].map(studyNaming)).toEqual(['red', 'colors']);
});

describe('a run of endings', () => {
  const drills = Array.from({ length: 30 }, (_, index) => ({ id: `e${index}`, rating: 700 + index * 40 }) as Drill);
  const play = (progress: ReturnType<typeof emptyProgress>, passed: boolean) => {
    const next = runDrill(drills, progress.endgames.run);
    if (!next) throw new Error('an ending is left');
    return { next, after: addEndgame(meetInRun(progress, next.id), next.id, next.rating ?? 0, passed, AT) };
  };

  it('gets harder, and every ending comes once', () => {
    let progress = emptyProgress();
    const met: number[] = [];
    for (let turn = 0; turn < 12; turn += 1) {
      const { next, after } = play(progress, true);
      met.push(next.rating ?? 0);
      progress = after;
    }
    expect(new Set(met).size).toBe(12);
    expect(met.at(-1)).toBeGreaterThan(met[0] + 300);
    expect(progress.endgames.run).toMatchObject({ strength: RUN_STRENGTH, passed: 12, current: null });
    expect(progress.endgames.bestRun).toBe(12);
  });

  it('is over when the strength is used up, and the record stays', () => {
    let progress = play(emptyProgress(), true).after;
    for (const left of [6, 2]) {
      progress = play(progress, false).after;
      expect(progress.endgames.run?.strength).toBe(left);
    }
    progress = play(progress, false).after;
    expect(progress.endgames.run).toBeNull();
    expect(progress.endgames.bestRun).toBe(1);
    // The next one starts afresh, and the record is still the old one.
    expect(play(progress, false).after.endgames).toMatchObject({ bestRun: 1, run: { strength: 6, passed: 0 } });
  });

  it('charges for help and for starting an ending again, only for the one that is on', () => {
    const begun = meetInRun(emptyProgress(), 'e3');
    expect(runDrill(drills, begun.endgames.run)?.id).toBe('e3');
    expect(helpInRun(begun, 'e4')).toBe(begun);
    expect(helpInRun(begun, 'e3').endgames.run?.strength).toBe(RUN_STRENGTH - 1);
    const again = meetInRun(begun, 'e3');
    expect(again.endgames.run).toMatchObject({ strength: RUN_STRENGTH - 1, met: ['e3'], current: 'e3' });
    // An ending outside the run leaves it as it is.
    expect(addEndgame(begun, 'e9', 1000, false, AT).endgames.run).toEqual(begun.endgames.run);
    // It is kept with the rest, and what makes no sense is no run.
    expect(readProgress(JSON.stringify(again)).endgames).toEqual(again.endgames);
    for (const run of [{ strength: 0 }, 'on', { strength: -4, met: 7 }]) {
      expect(readProgress(JSON.stringify({ ...again, endgames: { ...again.endgames, run } })).endgames.run).toBeNull();
    }
  });

  it('measures nobody by an ending they were helped in', () => {
    const helped = addEndgame(emptyProgress(), 'one', 1600, true, AT, true);
    expect(helped.endgames.rating.value).toBe(START_RATING);
    expect(helped.drills).toContain('one');
  });
});
