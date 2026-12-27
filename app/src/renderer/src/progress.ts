// What the player has done on this computer (roadmap 28): finished games, a rating against the bots
// for each kind of chess, puzzles, records and achievements. It lives in the window's local storage
// and is never sent anywhere.

/** The outcome of a finished game for the player. */
export type GameResult = 'win' | 'loss' | 'draw';

/** Who sat on the other side. Several people at one computer are nobody's result. */
export type OpponentKind = 'bot' | 'online';

export interface GameRecord {
  /** When it ended, in milliseconds since 1970. */
  at: number;
  /** The kind of chess: a card of `games.ts`, or "other". */
  game: string;
  /** What was played, by name, as it was called then. */
  title: string;
  opponent: OpponentKind;
  bot?: string;
  level?: number;
  color: string;
  result: GameResult;
  /** Why it ended: the `WinReason` or `DrawReason` of the host. */
  reason: string;
  turns: number;
  /** The game counted for the rating: no hint, no move taken back. */
  rated: boolean;
  /** The game in PGN, to open it again. */
  pgn?: string;
  /** With pieces the player chose: an army of their own or a position. */
  prepared?: 'army' | 'position';
  /** The game had fog. */
  fog?: boolean;
  /** The rating among people the player had given for themselves by then (roadmap 41). */
  human?: HumanRating;
}

/** Where a rating among people comes from. The sites and the federation count on scales of their own,
 * hundreds of points apart, so results are never put together across them. */
export const SCALES = ['fide', 'chesscom', 'lichess'] as const;
export type Scale = (typeof SCALES)[number];

/** A rating the player has among people. */
export interface HumanRating {
  value: number;
  scale: Scale;
}

export interface Rating {
  value: number;
  games: number;
  /** The last values, the newest at the end. */
  history: number[];
}

export type RushMode = '3' | '5' | 'survival';

export interface PuzzleRecord {
  rating: Rating;
  solved: number;
  failed: number;
  streak: number;
  bestStreak: number;
  /** Ids of the puzzles met lately, so that they do not come back at once. */
  seen: string[];
  /** Most puzzles in one rush. */
  rush: Record<RushMode, number>;
  /** The last day whose puzzle was solved, and how many days in a row. */
  daily: { last: string; streak: number };
}

/** The opening quiz (roadmap 47): how often each opening was asked about and the points in all. */
export interface QuizRecord {
  openings: Record<string, { asked: number; points: number }>;
  /** Answers of `GOOD_ANSWER` points or more in a row. */
  streak: number;
  bestStreak: number;
}

/** The endings by theme (roadmap 47), with a rating of their own. */
export interface EndgameRecord {
  rating: Rating;
  /** By month, "2026-12": how many were played to the end and how many of them were passed. */
  months: Record<string, { played: number; passed: number }>;
  /** The run going on (roadmap 49), and the most endings passed in one. */
  run: EndgameRun | null;
  bestRun: number;
}

/** One ending after another, each harder than the last, for as long as the strength lasts. */
export interface EndgameRun {
  strength: number;
  passed: number;
  /** The endings met in this run. */
  met: string[];
  /** The one that is not finished yet. */
  current: string | null;
}

/** What a run starts with and never has more of; what it costs to fail an ending, to be helped by a hint
 * or a move taken back, and to start one again. An ending passed gives one back. */
export const RUN_STRENGTH = 10;
const FAIL_COST = 4;
const HELP_COST = 1;

export interface Progress {
  games: GameRecord[];
  /** What the player says their rating among people is, for measuring the bots; null: not said. */
  human: HumanRating | null;
  /** Every game ever finished, also those that dropped out of `games`. */
  totals: Record<GameResult, number>;
  ratings: Record<string, Rating>;
  puzzles: PuzzleRecord;
  /** Most squares named in thirty seconds. */
  coordinates: number;
  /** Drills won, by id. */
  drills: string[];
  /** Lessons gone through to the end, by id (roadmap 45). */
  lessons: string[];
  quiz: QuizRecord;
  endgames: EndgameRecord;
  /** When each achievement was earned. */
  achievements: Record<string, number>;
}

const KEY = 'fog-chess.progress';
export const START_RATING = 800;
const MAX_GAMES = 300;
const MAX_HISTORY = 200;
const MAX_SEEN = 80;
/** Months of the endings kept. */
const MAX_MONTHS = 24;
/** Points from which an answer of the quiz is a good one. */
export const GOOD_ANSWER = 80;
/** PGN texts are kept for this many of the latest games only: they are most of what is stored. */
const MAX_PGN = 100;

function startRating(): Rating {
  return { value: START_RATING, games: 0, history: [] };
}

export function emptyProgress(): Progress {
  return {
    games: [],
    human: null,
    totals: { win: 0, loss: 0, draw: 0 },
    ratings: {},
    puzzles: {
      rating: startRating(),
      solved: 0,
      failed: 0,
      streak: 0,
      bestStreak: 0,
      seen: [],
      rush: { '3': 0, '5': 0, survival: 0 },
      daily: { last: '', streak: 0 },
    },
    coordinates: 0,
    drills: [],
    lessons: [],
    quiz: { openings: {}, streak: 0, bestStreak: 0 },
    endgames: { rating: startRating(), months: {}, run: null, bestRun: 0 },
    achievements: {},
  };
}

const isObject = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null && !Array.isArray(value);
const count = (value: unknown): number => (typeof value === 'number' && Number.isFinite(value) && value >= 0 ? value : 0);
const strings = (value: unknown): string[] => (Array.isArray(value) ? value.filter((entry): entry is string => typeof entry === 'string') : []);

function readRating(value: unknown): Rating {
  if (!isObject(value) || typeof value.value !== 'number' || !Number.isFinite(value.value)) return startRating();
  const history = Array.isArray(value.history) ? value.history.filter((entry): entry is number => typeof entry === 'number' && Number.isFinite(entry)) : [];
  return { value: value.value, games: count(value.games), history: history.slice(-MAX_HISTORY) };
}

export const HUMAN_RATINGS = { min: 100, max: 3500 };

/** A rating among people as typed or stored; null for anything that is none. */
export function humanRating(value: unknown, scale: unknown): HumanRating | null {
  const known = SCALES.find((entry) => entry === scale);
  if (!known || typeof value !== 'number' || !Number.isInteger(value) || value < HUMAN_RATINGS.min || value > HUMAN_RATINGS.max) return null;
  return { value, scale: known };
}

function isGame(value: unknown): value is GameRecord {
  return (
    isObject(value) &&
    typeof value.at === 'number' &&
    typeof value.game === 'string' &&
    typeof value.title === 'string' &&
    (value.result === 'win' || value.result === 'loss' || value.result === 'draw') &&
    (value.opponent === 'bot' || value.opponent === 'online')
  );
}

/** Pairs of counts by name, the last `most` of them. */
function readCounts<Key extends string>(value: unknown, keys: readonly Key[], most: number): Record<string, Record<Key, number>> {
  const entries = Object.entries(isObject(value) ? value : {}).filter((entry): entry is [string, Record<string, unknown>] => isObject(entry[1]));
  return Object.fromEntries(entries.slice(-most).map(([name, counts]) => [name, Object.fromEntries(keys.map((key) => [key, count(counts[key])])) as Record<Key, number>]));
}

/** What was kept in the storage of the window, whatever its state. */
function readRun(value: unknown): EndgameRun | null {
  if (!isObject(value)) return null;
  const strength = Math.min(RUN_STRENGTH, count(value.strength));
  if (strength === 0) return null;
  return { strength, passed: count(value.passed), met: strings(value.met), current: typeof value.current === 'string' ? value.current : null };
}

export function readProgress(raw: string | null): Progress {
  const empty = emptyProgress();
  if (!raw) return empty;
  let saved: unknown;
  try {
    saved = JSON.parse(raw);
  } catch {
    return empty;
  }
  if (!isObject(saved)) return empty;
  const totals = isObject(saved.totals) ? saved.totals : {};
  const puzzles = isObject(saved.puzzles) ? saved.puzzles : {};
  const rush = isObject(puzzles.rush) ? puzzles.rush : {};
  const daily = isObject(puzzles.daily) ? puzzles.daily : {};
  const quiz = isObject(saved.quiz) ? saved.quiz : {};
  const endgames = isObject(saved.endgames) ? saved.endgames : {};
  return {
    games: (Array.isArray(saved.games) ? saved.games : []).filter(isGame).slice(0, MAX_GAMES),
    human: isObject(saved.human) ? humanRating(saved.human.value, saved.human.scale) : null,
    totals: { win: count(totals.win), loss: count(totals.loss), draw: count(totals.draw) },
    ratings: Object.fromEntries(Object.entries(isObject(saved.ratings) ? saved.ratings : {}).map(([id, value]) => [id, readRating(value)])),
    puzzles: {
      rating: readRating(puzzles.rating),
      solved: count(puzzles.solved),
      failed: count(puzzles.failed),
      streak: count(puzzles.streak),
      bestStreak: count(puzzles.bestStreak),
      seen: strings(puzzles.seen).slice(-MAX_SEEN),
      rush: { '3': count(rush['3']), '5': count(rush['5']), survival: count(rush.survival) },
      daily: { last: typeof daily.last === 'string' ? daily.last : '', streak: count(daily.streak) },
    },
    coordinates: count(saved.coordinates),
    drills: strings(saved.drills),
    lessons: [...new Set(strings(saved.lessons))],
    quiz: { openings: readCounts(quiz.openings, ['asked', 'points'], 500), streak: count(quiz.streak), bestStreak: count(quiz.bestStreak) },
    endgames: {
      rating: readRating(endgames.rating),
      months: readCounts(endgames.months, ['played', 'passed'], MAX_MONTHS),
      run: readRun(endgames.run),
      bestRun: count(endgames.bestRun),
    },
    achievements: Object.fromEntries(
      Object.entries(isObject(saved.achievements) ? saved.achievements : {}).filter((entry): entry is [string, number] => typeof entry[1] === 'number'),
    ),
  };
}

export function loadProgress(): Progress {
  try {
    return readProgress(localStorage.getItem(KEY));
  } catch {
    return emptyProgress();
  }
}

export function saveProgress(progress: Progress): void {
  try {
    localStorage.setItem(KEY, JSON.stringify(progress));
  } catch {
    // Storage full or disabled: what was done is simply not remembered.
  }
}

// ---------- ratings ----------

/** A rating after a game against `opponent` with `score` 1, 0.5 or 0: the usual Elo formula, moving
 * faster in the first games. */
export function rate(rating: Rating, opponent: number, score: number): Rating {
  const expected = 1 / (1 + 10 ** ((opponent - rating.value) / 400));
  const step = rating.games < 10 ? 60 : rating.games < 30 ? 32 : 20;
  const value = Math.max(100, Math.round(rating.value + step * (score - expected)));
  return { value, games: rating.games + 1, history: [...rating.history, value].slice(-MAX_HISTORY) };
}

export function scoreOf(result: GameResult): number {
  return result === 'win' ? 1 : result === 'draw' ? 0.5 : 0;
}

// ---------- what happens ----------

/** Adds a finished game. `opponent` is the rating of the bot, when it has one. */
export function addGame(progress: Progress, record: GameRecord, opponent: number | null): Progress {
  const games = [record, ...progress.games].slice(0, MAX_GAMES).map((entry, index) => (index < MAX_PGN || entry.pgn === undefined ? entry : { ...entry, pgn: undefined }));
  const next: Progress = {
    ...progress,
    games,
    totals: { ...progress.totals, [record.result]: progress.totals[record.result] + 1 },
  };
  if (record.rated && opponent !== null) {
    const before = progress.ratings[record.game] ?? startRating();
    next.ratings = { ...progress.ratings, [record.game]: rate(before, opponent, scoreOf(record.result)) };
  }
  return earn(next, record.at);
}

/** A rated puzzle was solved at the first try, or not. */
export function addPuzzle(progress: Progress, id: string, difficulty: number, solved: boolean, at: number): Progress {
  const { puzzles } = progress;
  const streak = solved ? puzzles.streak + 1 : 0;
  return earn(
    {
      ...progress,
      puzzles: {
        ...puzzles,
        rating: rate(puzzles.rating, difficulty, solved ? 1 : 0),
        solved: puzzles.solved + (solved ? 1 : 0),
        failed: puzzles.failed + (solved ? 0 : 1),
        streak,
        bestStreak: Math.max(puzzles.bestStreak, streak),
        seen: [...puzzles.seen.filter((entry) => entry !== id), id].slice(-MAX_SEEN),
      },
    },
    at,
  );
}

/** A rush ended with `score` puzzles solved. */
export function addRush(progress: Progress, mode: RushMode, score: number, at: number): Progress {
  const { puzzles } = progress;
  return earn(
    { ...progress, puzzles: { ...puzzles, solved: puzzles.solved + score, rush: { ...puzzles.rush, [mode]: Math.max(puzzles.rush[mode], score) } } },
    at,
  );
}

/** The day of `at` on the player's calendar, "2026-12-22". */
export function dayOf(at: number): string {
  const date = new Date(at);
  const two = (value: number): string => String(value).padStart(2, '0');
  return `${date.getFullYear()}-${two(date.getMonth() + 1)}-${two(date.getDate())}`;
}

/** A number for a day, the same all day long: the seed of its puzzle. */
export function daySeed(day: string): number {
  return Number(day.replaceAll('-', ''));
}

/** The puzzle of the day of `at` was solved. */
export function addDaily(progress: Progress, at: number): Progress {
  const today = dayOf(at);
  const { daily } = progress.puzzles;
  if (daily.last === today) return progress;
  const yesterday = new Date(at);
  yesterday.setDate(yesterday.getDate() - 1);
  const streak = daily.last === dayOf(yesterday.getTime()) ? daily.streak + 1 : 1;
  return earn({ ...progress, puzzles: { ...progress.puzzles, solved: progress.puzzles.solved + 1, daily: { last: today, streak } } }, at);
}

export function addCoordinates(progress: Progress, score: number, at: number): Progress {
  return earn({ ...progress, coordinates: Math.max(progress.coordinates, score) }, at);
}

export function addDrill(progress: Progress, id: string, at: number): Progress {
  if (progress.drills.includes(id)) return progress;
  return earn({ ...progress, drills: [...progress.drills, id] }, at);
}

/** An answer of the opening quiz was judged. */
export function addQuiz(progress: Progress, opening: string, points: number, at: number): Progress {
  const { quiz } = progress;
  const before = quiz.openings[opening] ?? { asked: 0, points: 0 };
  const streak = points >= GOOD_ANSWER ? quiz.streak + 1 : 0;
  return earn(
    {
      ...progress,
      quiz: {
        openings: { ...quiz.openings, [opening]: { asked: before.asked + 1, points: before.points + points } },
        streak,
        bestStreak: Math.max(quiz.bestStreak, streak),
      },
    },
    at,
  );
}

/** A run of endings begins, or goes on with the ending `id`: starting the same one again costs a little. */
export function meetInRun(progress: Progress, id: string): Progress {
  const run = progress.endgames.run ?? { strength: RUN_STRENGTH, passed: 0, met: [], current: null };
  if (run.current === id) return tire(progress, HELP_COST);
  return { ...progress, endgames: { ...progress.endgames, run: { ...run, met: [...run.met, id], current: id } } };
}

/** The player was helped in the ending `id`: that costs strength where it is the one of the run. */
export function helpInRun(progress: Progress, id: string): Progress {
  return progress.endgames.run?.current === id ? tire(progress, HELP_COST) : progress;
}

/** The run goes on with less strength, or is over. */
function tire(progress: Progress, cost: number): Progress {
  const { run } = progress.endgames;
  if (!run) return progress;
  const strength = run.strength - cost;
  return {
    ...progress,
    endgames: { ...progress.endgames, run: strength > 0 ? { ...run, strength } : null, bestRun: Math.max(progress.endgames.bestRun, run.passed) },
  };
}

/** The ending `id` of the run is over. */
function endInRun(progress: Progress, id: string, passed: boolean): Progress {
  const { run, bestRun } = progress.endgames;
  if (run?.current !== id) return progress;
  if (!passed) return tire({ ...progress, endgames: { ...progress.endgames, run: { ...run, current: null } } }, FAIL_COST);
  const next = { ...run, strength: Math.min(RUN_STRENGTH, run.strength + 1), passed: run.passed + 1, current: null };
  return { ...progress, endgames: { ...progress.endgames, run: next, bestRun: Math.max(bestRun, next.passed) } };
}

/** An ending of the themes was played to its end. Only the first time counts for the rating: whoever
 * knows the way is not measured by it, nor is one that was `helped`. */
export function addEndgame(progress: Progress, id: string, difficulty: number, passed: boolean, at: number, helped = false): Progress {
  const { endgames } = progress;
  const month = dayOf(at).slice(0, 7);
  const tally = endgames.months[month] ?? { played: 0, passed: 0 };
  const months = { ...endgames.months, [month]: { played: tally.played + 1, passed: tally.passed + (passed ? 1 : 0) } };
  const known = progress.drills.includes(id) || helped;
  const ran = endInRun(progress, id, passed);
  const next: Progress = {
    ...ran,
    endgames: {
      ...ran.endgames,
      rating: known ? endgames.rating : rate(endgames.rating, difficulty, passed ? 1 : 0),
      months: Object.fromEntries(Object.entries(months).sort(([a], [b]) => a.localeCompare(b)).slice(-MAX_MONTHS)),
    },
  };
  return passed ? addDrill(next, id, at) : earn(next, at);
}

/** A lesson gone through to its last step. */
export function addLesson(progress: Progress, id: string, at: number): Progress {
  if (progress.lessons.includes(id)) return progress;
  return earn({ ...progress, lessons: [...progress.lessons, id] }, at);
}

// ---------- achievements ----------

const wins = (progress: Progress): GameRecord[] => progress.games.filter((game) => game.result === 'win');
const played = (progress: Progress): number => progress.totals.win + progress.totals.loss + progress.totals.draw;

/** Wins against bots, the newest first, without a loss or a draw in between. */
export function winStreak(progress: Progress): number {
  const bots = progress.games.filter((game) => game.opponent === 'bot');
  const end = bots.findIndex((game) => game.result !== 'win');
  return end < 0 ? bots.length : end;
}

/** The achievements, in the order they are shown, and when each is earned. */
export const ACHIEVEMENTS: readonly { id: string; icon: string; earned: (progress: Progress) => boolean }[] = [
  { id: 'first-win', icon: '♟', earned: (progress) => progress.totals.win > 0 },
  { id: 'ten-games', icon: '♞', earned: (progress) => played(progress) >= 10 },
  { id: 'hundred-games', icon: '♜', earned: (progress) => played(progress) >= 100 },
  { id: 'streak-five', icon: '⚡', earned: (progress) => winStreak(progress) >= 5 },
  { id: 'quick-mate', icon: '⏱', earned: (progress) => wins(progress).some((game) => game.reason === 'checkmate' && game.turns <= 40) },
  { id: 'beat-strong', icon: '♛', earned: (progress) => wins(progress).some((game) => game.opponent === 'bot' && (game.level ?? 0) >= 4 && game.rated) },
  { id: 'beat-unfair', icon: '♚', earned: (progress) => wins(progress).some((game) => game.opponent === 'bot' && (game.level ?? 0) >= 6) },
  { id: 'world-tour', icon: '🌏', earned: (progress) => new Set(progress.games.map((game) => game.game).filter((game) => game !== 'other')).size >= 5 },
  { id: 'general', icon: '帥', earned: (progress) => wins(progress).some((game) => game.game === 'xiangqi') },
  { id: 'own-army', icon: '⚒', earned: (progress) => wins(progress).some((game) => game.prepared === 'army') },
  { id: 'fog-win', icon: '☁', earned: (progress) => wins(progress).some((game) => game.fog) },
  { id: 'online', icon: '🤝', earned: (progress) => progress.games.some((game) => game.opponent === 'online') },
  { id: 'puzzles-ten', icon: '🧩', earned: (progress) => progress.puzzles.solved >= 10 },
  { id: 'puzzles-hundred', icon: '💎', earned: (progress) => progress.puzzles.solved >= 100 },
  { id: 'puzzle-streak', icon: '🔥', earned: (progress) => progress.puzzles.bestStreak >= 10 },
  { id: 'daily-week', icon: '📅', earned: (progress) => progress.puzzles.daily.streak >= 7 },
  { id: 'rush-fifteen', icon: '🚀', earned: (progress) => Math.max(...Object.values(progress.puzzles.rush)) >= 15 },
  { id: 'coordinates', icon: '🎯', earned: (progress) => progress.coordinates >= 20 },
  { id: 'drills', icon: '🎓', earned: (progress) => progress.drills.length >= 6 },
  { id: 'drills-fifty', icon: '🏯', earned: (progress) => progress.drills.length >= 50 },
  { id: 'opening-streak', icon: '📜', earned: (progress) => progress.quiz.bestStreak >= 10 },
  { id: 'lessons', icon: '📖', earned: (progress) => progress.lessons.length >= 10 },
];

/** Notes the achievements reached since the last time. One earned stays earned. */
function earn(progress: Progress, at: number): Progress {
  const fresh = ACHIEVEMENTS.filter((entry) => progress.achievements[entry.id] === undefined && entry.earned(progress));
  if (fresh.length === 0) return progress;
  return { ...progress, achievements: { ...progress.achievements, ...Object.fromEntries(fresh.map((entry) => [entry.id, at])) } };
}

/** The achievements `after` has and `before` had not. */
export function newlyEarned(before: Progress, after: Progress): string[] {
  return ACHIEVEMENTS.map((entry) => entry.id).filter((id) => before.achievements[id] === undefined && after.achievements[id] !== undefined);
}

// ---------- how strong the bots are for people (roadmap 41) ----------

/** The rating of one level of a bot among people, from the games of people whose rating is known. */
export interface Measured {
  scale: Scale;
  game: string;
  bot: string;
  level: number;
  /** Results of the person. */
  tally: Tally;
  /** The most likely rating; null while the bot has only won or only lost. */
  elo: number | null;
  /** Where the rating lies with 95% certainty; null: nothing is known on that side yet. */
  low: number | null;
  high: number | null;
}

/** Points of a rating for one unit of the logistic curve. */
const SPREAD = 400 / Math.log(10);
const LOWEST = -1000;
const HIGHEST = 5000;

/** The rating where `rising`, which grows with it, reaches `goal`. */
function solve(rising: (elo: number) => number, goal: number): number {
  let [low, high] = [LOWEST, HIGHEST];
  for (let step = 0; step < 40; step += 1) {
    const middle = (low + high) / 2;
    if (rising(middle) < goal) low = middle;
    else high = middle;
  }
  return Math.round((low + high) / 2);
}

/** The rating of a player who scored `results` (1, 0.5 or 0 each) against `opponent`: the one that
 * makes them most likely, and how far off it may be. */
export function performance(results: readonly { opponent: number; score: number }[]): Pick<Measured, 'elo' | 'low' | 'high'> {
  const chance = (elo: number, opponent: number): number => 1 / (1 + Math.exp((opponent - elo) / SPREAD));
  const total = results.reduce((sum, result) => sum + result.score, 0);
  if (results.length === 0) return { elo: null, low: null, high: null };
  const same = (elo: number): number => results.reduce((product, { opponent }) => product * chance(elo, opponent), 1);
  // Only won, or only lost: a bound on one side, where such a row has a chance of one in twenty.
  if (total === results.length) return { elo: null, low: solve(same, 0.05), high: null };
  if (total === 0) return { elo: null, low: null, high: solve((elo) => -results.reduce((product, { opponent }) => product * (1 - chance(elo, opponent)), 1), -0.05) };
  const elo = solve((at) => results.reduce((sum, { opponent }) => sum + chance(at, opponent), 0), total);
  const known = results.reduce((sum, { opponent }) => sum + chance(elo, opponent) * (1 - chance(elo, opponent)), 0);
  const error = Math.round((1.96 * SPREAD) / Math.sqrt(known));
  return { elo, low: elo - error, high: elo + error };
}

/** Every level a person of known rating has played rated games against, the most games first. */
export function measuredLevels(games: readonly GameRecord[]): Measured[] {
  const groups = new Map<string, GameRecord[]>();
  for (const game of games) {
    if (!game.human || !game.rated || game.opponent !== 'bot' || !game.bot || game.level === undefined) continue;
    const id = [game.human.scale, game.game, game.bot, game.level].join(' ');
    groups.set(id, [...(groups.get(id) ?? []), game]);
  }
  return [...groups.values()]
    .map((group) => {
      const [{ human, game, bot, level }] = group;
      return {
        scale: human?.scale ?? SCALES[0],
        game,
        bot: bot ?? '',
        level: level ?? 1,
        tally: tallies(group, () => '').get('') ?? { win: 0, draw: 0, loss: 0 },
        // The result of the bot is the other half of that of the person.
        ...performance(group.map((entry) => ({ opponent: entry.human?.value ?? 0, score: 1 - scoreOf(entry.result) }))),
        count: group.length,
      };
    })
    .sort((a, b) => b.count - a.count)
    .map(({ count: _, ...measured }) => measured);
}

// ---------- the numbers of the statistics page ----------

export interface Tally {
  win: number;
  loss: number;
  draw: number;
}

/** Wins, losses and draws of the games kept, by a key of each game. */
export function tallies(games: readonly GameRecord[], key: (game: GameRecord) => string): Map<string, Tally> {
  const out = new Map<string, Tally>();
  for (const game of games) {
    const id = key(game);
    const entry = out.get(id) ?? { win: 0, loss: 0, draw: 0 };
    entry[game.result] += 1;
    out.set(id, entry);
  }
  return out;
}

/** The points of a line over `width` × `height`, with room for at least `spread` units of rating. */
export function linePoints(values: readonly number[], width: number, height: number, spread = 100): { x: number; y: number }[] {
  if (values.length === 0) return [];
  const low = Math.min(...values);
  const high = Math.max(...values);
  const extra = Math.max(0, spread - (high - low)) / 2;
  const [bottom, top] = [low - extra, high + extra];
  return values.map((value, index) => ({
    x: values.length === 1 ? width / 2 : (index / (values.length - 1)) * width,
    y: height - ((value - bottom) / (top - bottom)) * height,
  }));
}
