import { describe, expect, it } from 'vitest';
import { CLUB_NAMES } from '../../shared/i18n/clubStrings';
import { DRILLS } from './drills';
import { opponentRating, personaIcon } from '../../shared/lib/personas';
import {
  ACHIEVEMENTS,
  type GameRecord,
  type Progress,
  START_RATING,
  addCoordinates,
  DAILY_HEARTS,
  addDaily,
  addDrill,
  addGame,
  addLesson,
  addPuzzle,
  addRetry,
  addRush,
  crownKey,
  crownsFor,
  dailyOpen,
  dailyResult,
  dayOf,
  daySeed,
  NO_FEATS,
  emptyProgress,
  humanRating,
  linePoints,
  measuredLevels,
  newlyEarned,
  performance,
  rate,
  loseHeart,
  readProgress,
  tallies,
  winStreak,
  withQuestFeats,
} from '../../shared/lib/progress';

const DAY = 24 * 60 * 60 * 1000;
const NOON = new Date(2026, 11, 22, 12).getTime();

function game(patch: Partial<GameRecord> = {}): GameRecord {
  return {
    at: NOON,
    game: 'chess',
    title: 'Cờ vua',
    opponent: 'bot',
    bot: 'alphabeta',
    level: 2,
    color: 'White',
    result: 'win',
    reason: 'resignation',
    turns: 60,
    rated: true,
    ...patch,
  };
}

function times(progress: Progress, count: number, change: (progress: Progress, index: number) => Progress): Progress {
  let next = progress;
  for (let index = 0; index < count; index += 1) next = change(next, index);
  return next;
}

describe('ratings', () => {
  it('moves towards the results, faster at first', () => {
    const start = { value: 800, games: 0, history: [] };
    const won = rate(start, 800, 1);
    expect(won).toEqual({ value: 830, games: 1, history: [830] });
    expect(rate(start, 800, 0).value).toBe(770);
    expect(rate(start, 800, 0.5).value).toBe(800);
    // Beating a weak opponent is worth little, and so is losing to a strong one.
    expect(rate(start, 200, 1).value - 800).toBeLessThan(5);
    expect(800 - rate(start, 2400, 0).value).toBeLessThan(5);
    expect(rate({ ...start, games: 40 }, 800, 1).value).toBe(810);
    expect(rate({ value: 100, games: 50, history: [] }, 100, 0).value).toBe(100);
  });

  it('counts only rated games, each kind of chess by itself', () => {
    let progress = addGame(emptyProgress(), game(), 900);
    progress = addGame(progress, game({ rated: false }), 900);
    progress = addGame(progress, game({ game: 'xiangqi', result: 'loss' }), 900);
    progress = addGame(progress, game({ level: 6 }), null);
    expect(progress.ratings.chess.games).toBe(1);
    expect(progress.ratings.chess.value).toBeGreaterThan(START_RATING);
    expect(progress.ratings.xiangqi.value).toBeLessThan(START_RATING);
    expect(progress.totals).toEqual({ win: 3, loss: 1, draw: 0 });
  });

  it('knows how strong the bots are, but for the unfair one', () => {
    expect(opponentRating('alphabeta', 1)).toBe(800);
    expect(opponentRating('fsf', 5)).toBe(2850);
    expect(opponentRating('fsf', 5, true)).toBe(1950);
    expect(opponentRating('alphabeta', 6)).toBeNull();
    expect(opponentRating('random', undefined)).toBeLessThan(opponentRating('greedy', undefined) ?? 0);
    expect(opponentRating('stranger', undefined)).toBeNull();
  });
});

describe('the bots measured against people', () => {
  const against = (opponent: number, ...scores: number[]) => scores.map((score) => ({ opponent, score }));

  it('finds the rating the results fit best', () => {
    // Half the points: as strong as the opponent. Three quarters: 191 points stronger.
    expect(performance(against(1500, 1, 0, 0.5, 0.5)).elo).toBe(1500);
    expect(performance(against(1500, 1, 1, 1, 0)).elo).toBe(1691);
    // Opponents of all kinds count together.
    const mixed = performance([...against(1200, 1, 1, 0), ...against(1800, 0, 0, 1)]);
    expect(mixed.elo).toBe(1500);
  });

  it('says how far off it may be, less with more games', () => {
    const error = (games: number): number => {
      const { elo, high } = performance(
        Array.from({ length: games }, (_, index) => ({ opponent: 1500, score: index % 2 })),
      );
      return (high ?? NaN) - (elo ?? NaN);
    };
    expect(error(10)).toBeGreaterThan(200);
    expect(error(10)).toBeLessThan(230);
    expect(error(30)).toBeGreaterThan(115);
    expect(error(30)).toBeLessThan(130);
  });

  it('only gives a bound while one side has won everything', () => {
    expect(performance([])).toEqual({ elo: null, low: null, high: null });
    const won = performance(against(1500, 1, 1, 1));
    expect(won).toMatchObject({ elo: null, high: null });
    // Three wins in a row have a chance of one in twenty for somebody 93 points weaker.
    expect(won.low).toBeGreaterThan(1380);
    expect(won.low).toBeLessThan(1430);
    const lost = performance(against(1500, 0, 0, 0));
    expect(lost).toMatchObject({ elo: null, low: null });
    expect((lost.high ?? 0) - 1500).toBe(1500 - (won.low ?? 0));
  });

  it('uses rated games of a person of known rating only, each scale and level by itself', () => {
    const human = { value: 1500, scale: 'chesscom' } as const;
    const measured = measuredLevels([
      game({ level: 3, human, result: 'win' }),
      game({ level: 3, human, result: 'loss' }),
      game({ level: 3, human: { value: 1700, scale: 'lichess' }, result: 'loss' }),
      game({ level: 2, human, result: 'win' }),
      game({ level: 3, result: 'win' }),
      game({ level: 3, human, rated: false, result: 'win' }),
      game({ level: 3, human, opponent: 'online', bot: undefined, result: 'win' }),
    ]);
    expect(measured.map(({ scale, level }) => `${scale} ${level}`)).toEqual(['chesscom 3', 'lichess 3', 'chesscom 2']);
    expect(measured[0]).toMatchObject({ elo: 1500, tally: { win: 1, draw: 0, loss: 1 } });
    // The bot won the only game on lichess, and lost the one of level 2.
    expect(measured[1]).toMatchObject({ elo: null, high: null });
    expect(measured[2]).toMatchObject({ elo: null, low: null });
  });

  it('takes whole ratings on a known scale only', () => {
    expect(humanRating(1480, 'fide')).toEqual({ value: 1480, scale: 'fide' });
    for (const [value, scale] of [
      [1480.5, 'fide'],
      [50, 'fide'],
      [9000, 'fide'],
      [NaN, 'fide'],
      ['1480', 'fide'],
      [1480, 'icc'],
    ]) {
      expect(humanRating(value, scale)).toBeNull();
    }
    const progress = { ...emptyProgress(), human: humanRating(1480, 'fide') };
    expect(readProgress(JSON.stringify(progress)).human).toEqual({ value: 1480, scale: 'fide' });
    expect(readProgress(JSON.stringify({ ...progress, human: { value: 'x', scale: 'fide' } })).human).toBeNull();
  });
});

describe('what the player did', () => {
  it('keeps the latest games, and the text of the latest hundred', () => {
    const progress = times(emptyProgress(), 320, (before, index) =>
      addGame(before, game({ at: NOON + index, pgn: '1. e4 *' }), 900),
    );
    expect(progress.games).toHaveLength(300);
    expect(progress.games[0].at).toBe(NOON + 319);
    expect(progress.games.filter((entry) => entry.pgn !== undefined)).toHaveLength(100);
    expect(progress.totals.win).toBe(320);
    expect(progress.ratings.chess.history).toHaveLength(200);
  });

  it('counts puzzles, streaks and the best of a rush', () => {
    const puzzle = (id: string, themes: string[] = []) => ({ id, rating: 800, themes });
    let progress = times(emptyProgress(), 3, (before, index) => addPuzzle(before, puzzle(`p${index}`), true, NOON));
    progress = addPuzzle(progress, puzzle('p0'), false, NOON);
    expect(progress.puzzles).toMatchObject({
      solved: 3,
      failed: 1,
      streak: 0,
      bestStreak: 3,
      seen: ['p1', 'p2', 'p0'],
    });
    progress = addRush(addRush(progress, '3', 9, NOON), '3', 4, NOON);
    progress = addRush(progress, 'streak', 7, NOON);
    expect(progress.puzzles.rush).toEqual({ '3': 9, '5': 0, survival: 0, streak: 7 });
    expect(progress.puzzles.solved).toBe(23);
  });

  it('keeps the themes of the rated puzzles and the ones that went wrong', () => {
    const puzzle = (id: string, themes: string[]) => ({ id, rating: 800, themes });
    let progress = addPuzzle(emptyProgress(), puzzle('a', ['fork', 'pin']), true, NOON);
    progress = addPuzzle(progress, puzzle('b', ['fork']), false, NOON);
    progress = addPuzzle(progress, puzzle('c', []), false, NOON);
    expect(progress.puzzles.themes).toEqual({ fork: { solved: 1, failed: 1 }, pin: { solved: 1, failed: 0 } });
    expect(progress.puzzles.missed).toEqual(['b', 'c']);
    // Tried again and wrong again, it waits behind the others; solved, it is gone. Neither is rated.
    const again = addRetry(progress, 'b', false);
    expect(again.puzzles.missed).toEqual(['c', 'b']);
    expect(addRetry(again, 'c', true).puzzles.missed).toEqual(['b']);
    expect(again.puzzles.rating).toBe(progress.puzzles.rating);
    // Met again among the rated ones and solved, it is gone as well.
    expect(addPuzzle(progress, puzzle('b', ['fork']), true, NOON).puzzles.missed).toEqual(['c']);
    const many = times(emptyProgress(), 60, (before, index) => addPuzzle(before, puzzle(`m${index}`, []), false, NOON));
    expect(many.puzzles.missed).toHaveLength(50);
    expect(readProgress(JSON.stringify(progress)).puzzles).toEqual(progress.puzzles);
  });

  it('follows the puzzle of the day from day to day', () => {
    expect(dayOf(NOON)).toBe('2026-12-22');
    expect(daySeed('2026-12-22')).toBe(20261222);
    let progress = addDaily(emptyProgress(), NOON);
    expect(addDaily(progress, NOON + 1000)).toBe(progress);
    progress = addDaily(progress, NOON + DAY);
    expect(progress.puzzles.daily).toMatchObject({ last: '2026-12-23', streak: 2 });
    progress = addDaily(progress, NOON + 3 * DAY);
    expect(progress.puzzles.daily.streak).toBe(1);
    // Over the end of the year as well.
    const year = addDaily(
      addDaily(emptyProgress(), new Date(2026, 11, 31, 23).getTime()),
      new Date(2027, 0, 1, 1).getTime(),
    );
    expect(year.puzzles.daily.streak).toBe(2);
  });

  it('takes a heart for each mistake in the puzzle of the day', () => {
    const day = dayOf(NOON);
    expect(dailyResult(emptyProgress(), day)).toEqual({ hearts: DAILY_HEARTS, solved: false });
    let progress = loseHeart(loseHeart(emptyProgress(), NOON), NOON);
    progress = addDaily(progress, NOON);
    expect(dailyResult(progress, day)).toEqual({ hearts: 3, solved: true });
    expect(loseHeart(progress, NOON)).toBe(progress);
    // Without hearts the day is lost: solving it then counts for nothing, and the streak ends there.
    let lost = times(progress, DAILY_HEARTS, (before) => loseHeart(before, NOON + DAY));
    expect(dailyResult(lost, dayOf(NOON + DAY))).toEqual({ hearts: 0, solved: false });
    expect(dailyOpen(lost, dayOf(NOON + DAY))).toBe(false);
    expect(addDaily(lost, NOON + DAY)).toBe(lost);
    lost = addDaily(lost, NOON + 2 * DAY);
    expect(lost.puzzles.daily).toMatchObject({ last: dayOf(NOON + 2 * DAY), streak: 1 });
    expect(readProgress(JSON.stringify(lost)).puzzles.daily).toEqual(lost.puzzles.daily);
    // What was saved before the hearts only knew the last day solved.
    const old = { puzzles: { daily: { last: day, streak: 4 } } };
    expect(readProgress(JSON.stringify(old)).puzzles.daily).toEqual({
      last: day,
      streak: 4,
      days: { [day]: { hearts: DAILY_HEARTS, solved: true } },
    });
  });

  it('crowns a level of a bot for a win, the more the less help it took', () => {
    expect(crownsFor(game())).toBe(3);
    expect(crownsFor(game({ rated: false, helps: 3 }))).toBe(2);
    expect(crownsFor(game({ rated: false, helps: 4 }))).toBe(1);
    // Not rated for another reason: odds, an army of the player's own.
    expect(crownsFor(game({ rated: false }))).toBe(1);
    expect(crownsFor(game({ result: 'draw' }))).toBe(0);
    let progress = addGame(emptyProgress(), game({ rated: false, helps: 1 }), 900);
    progress = addGame(progress, game({ result: 'loss' }), 900);
    progress = addGame(progress, game({ level: 4 }), 1800);
    expect(progress.crowns).toEqual({ [crownKey('alphabeta', 2)]: 2, [crownKey('alphabeta', 4)]: 3 });
    // A lesser win later takes nothing away, and a game online has no level to crown.
    progress = addGame(progress, game({ level: 4, rated: false }), 1800);
    progress = addGame(progress, game({ opponent: 'online', bot: undefined, level: undefined }), null);
    expect(progress.crowns[crownKey('alphabeta', 4)]).toBe(3);
    expect(Object.keys(progress.crowns)).toHaveLength(2);
    expect(readProgress(JSON.stringify(progress)).crowns).toEqual(progress.crowns);
    // What was saved before the crowns gets them from the games it still has.
    const old = JSON.stringify({ ...progress, crowns: undefined });
    expect(readProgress(old).crowns).toEqual(progress.crowns);
  });

  it('gives an achievement once, and keeps it', () => {
    const before = emptyProgress();
    const after = addGame(before, game(), 900);
    expect(newlyEarned(before, after)).toEqual(['first-win']);
    const lost = addGame(after, game({ result: 'loss' }), 900);
    expect(newlyEarned(after, lost)).toEqual([]);
    expect(lost.achievements['first-win']).toBe(NOON);
    const strong = addGame(lost, game({ level: 4 }), 1750);
    expect(newlyEarned(lost, strong)).toEqual(['beat-strong']);
    expect(newlyEarned(strong, addGame(strong, game({ level: 5, rated: false }), 1900))).toEqual([]);
    expect(
      newlyEarned(
        before,
        times(before, 6, (progress, index) => addDrill(progress, `d${index}`, NOON)),
      ),
    ).toEqual(['drills']);
    expect(
      newlyEarned(
        before,
        times(before, 9, (progress, index) => addLesson(progress, `l${index}`, NOON)),
      ),
    ).toEqual([]);
    expect(
      newlyEarned(
        before,
        times(before, 10, (progress, index) => addLesson(progress, `l${index}`, NOON)),
      ),
    ).toEqual(['lessons']);
    expect(addLesson(addLesson(before, 'rook', NOON), 'rook', NOON).lessons).toEqual(['rook']);
    expect(newlyEarned(before, addCoordinates(before, 20, NOON))).toEqual(['coordinates']);
    expect(newlyEarned(before, addGame(before, game({ result: 'loss', opponent: 'online', fog: true }), null))).toEqual(
      ['online'],
    );
  });

  it('breaks a streak at anything but a win against a bot', () => {
    const results: GameRecord['result'][] = ['win', 'loss', 'win', 'win'];
    let progress = results.reduce((before, result) => addGame(before, game({ result }), 900), emptyProgress());
    expect(winStreak(progress)).toBe(2);
    progress = addGame(progress, game({ opponent: 'online', result: 'loss' }), null);
    expect(winStreak(progress)).toBe(2);
    expect(winStreak(addGame(progress, game({ result: 'draw' }), 900))).toBe(0);
  });
});

describe('storage', () => {
  it('reads back what it wrote', () => {
    const progress = addLesson(
      addDaily(
        addPuzzle(
          addGame(emptyProgress(), game({ pgn: '1. e4 *' }), 900),
          { id: 'p', rating: 700, themes: [] },
          true,
          NOON,
        ),
        NOON,
      ),
      'rook',
      NOON,
    );
    expect(readProgress(JSON.stringify(progress))).toEqual(progress);
  });

  it('survives anything else', () => {
    expect(readProgress('{"lessons":["rook",3,"rook",null]}').lessons).toEqual(['rook']);
    expect(readProgress('{"lessons":"rook"}').lessons).toEqual([]);
    for (const raw of [
      null,
      '',
      'nonsense',
      '[]',
      '3',
      'null',
      '{"games":3,"puzzles":[],"ratings":{"chess":7},"totals":{"win":-4}}',
    ]) {
      const progress = readProgress(raw);
      expect(progress.games).toEqual([]);
      expect(progress.totals).toEqual({ win: 0, loss: 0, draw: 0 });
      expect(progress.puzzles.rating.value).toBe(START_RATING);
    }
    expect(
      readProgress('{"games":[{"at":1},{"at":2,"game":"chess","title":"x","result":"win","opponent":"people"}]}').games,
    ).toEqual([]);
  });
});

describe('the statistics page', () => {
  it('adds up results by any key', () => {
    const progress = [game(), game({ result: 'draw' }), game({ game: 'xiangqi', result: 'loss' })].reduce(
      (before, entry) => addGame(before, entry, 900),
      emptyProgress(),
    );
    expect(Object.fromEntries(tallies(progress.games, (entry) => entry.game))).toEqual({
      chess: { win: 1, loss: 0, draw: 1 },
      xiangqi: { win: 0, loss: 1, draw: 0 },
    });
  });

  it('draws small changes small', () => {
    expect(linePoints([], 100, 50)).toEqual([]);
    expect(linePoints([800], 100, 50)).toEqual([{ x: 50, y: 25 }]);
    const points = linePoints([800, 810], 100, 50);
    expect(points[0].x).toBe(0);
    expect(points[1].x).toBe(100);
    expect(points[0].y - points[1].y).toBeCloseTo(5);
    const wide = linePoints([800, 1200], 100, 50);
    expect([wide[0].y, wide[1].y]).toEqual([50, 0]);
  });

  it('has a name for everything it shows, in both languages', () => {
    for (const names of [CLUB_NAMES.achievements.vi, CLUB_NAMES.achievements.en]) {
      expect(Object.keys(names).sort()).toEqual(ACHIEVEMENTS.map((entry) => entry.id).sort());
    }
    for (const names of [CLUB_NAMES.drills.vi, CLUB_NAMES.drills.en]) {
      expect(Object.keys(names).sort()).toEqual(DRILLS.map((drill) => drill.id).sort());
    }
    for (const bots of [CLUB_NAMES.personas.vi, CLUB_NAMES.personas.en]) {
      for (const [bot, names] of Object.entries(bots)) {
        names.forEach((_, index) => expect(personaIcon(bot, index + 1), `${bot} ${index + 1}`).not.toBeNull());
        // The level above the others says nothing of what it knows (roadmap 14).
        expect(names.join(' ')).not.toMatch(/sương|nhìn|fog|see/i);
      }
    }
  });
});

describe('the achievements of the Adventure (roadmap 57)', () => {
  it('earns them from what the runs add up to', () => {
    const before = emptyProgress();
    expect(withQuestFeats(before, NO_FEATS, NOON)).toBe(before);
    const won = withQuestFeats(before, { ...NO_FEATS, wins: 1, modes: 1, bosses: 3, steps: 30 }, NOON);
    expect(newlyEarned(before, won).sort()).toEqual(['quest-far', 'quest-win']);
    expect(withQuestFeats(won, won.quest, NOON + 1)).toBe(won);
    const clans = withQuestFeats(
      won,
      { ...won.quest, tier: 3, traits: 6, tops: 2, bosses: 10, modes: 3, steps: 60 },
      NOON,
    );
    expect(newlyEarned(won, clans).sort()).toEqual([
      'clan-many',
      'clan-tier',
      'clan-top',
      'quest-bosses',
      'quest-deep',
      'quest-modes',
    ]);
    // What was kept before the Adventure counted anything reads as nothing done.
    const older: Partial<Progress> = { ...clans };
    delete older.quest;
    expect(readProgress(JSON.stringify(older)).quest).toEqual(NO_FEATS);
    expect(readProgress(JSON.stringify(clans)).quest).toEqual(clans.quest);
  });
});
