import { useCallback, useEffect, useRef, useState } from 'react';
import type { Move, PuzzleSet, PuzzleView, Request, VariantInfo } from '../../../../shared/protocol/index';
import { type Flight, flightsBetween, moveName, puzzleStory, squareName } from '../../shared/lib/logic';
import { formatClock } from '../../shared/lib/clocks';
import {
  type Progress,
  RUSH_MODES,
  type RushMode,
  addDaily,
  addPuzzle,
  addRetry,
  addRush,
  dayOf,
  daySeed,
  loseHeart,
} from '../../shared/lib/progress';
import { rankOf } from './ranks';
import type { Settings } from '../../shared/lib/settings';
import { playSound } from '../../shared/lib/sound';
import { localName, strings } from '../../shared/i18n/strings';
import { TrialBoard } from '../../shared/board/TrialBoard';
import { ask } from '../../shared/lib/transport';
import { WhyWrong } from './WhyWrong';
import { DailyCalendar } from './DailyCalendar';
import { PuzzleReport } from './PuzzleReport';

const PUZZLE_MODES = ['rated', 'daily', 'rush', 'report'] as const;
type PuzzleMode = (typeof PUZZLE_MODES)[number];
/** Mates, or moves that win something and go on (roadmap 47). */
type PuzzleKind = 'any' | 'mate' | 'gain';
type PuzzleRequest = Extract<Request, { type: 'GetPuzzle' | 'OpenPuzzle' }>;

/** The mistakes that end a rush, the minutes on its clock and the puzzles it may skip. */
const STRIKES: Record<RushMode, number> = { '3': 3, '5': 3, survival: 3, streak: 1 };
const MINUTES: Record<RushMode, number | null> = { '3': 3, '5': 5, survival: null, streak: null };
const SKIPS: Record<RushMode, number> = { '3': 0, '5': 0, survival: 0, streak: 1 };
/** The kinds of chess that have a puzzle of the day. */
const DAILY_GAMES = ['standard', 'xiangqi'];

const MODE_NAMES: Record<PuzzleMode, () => string> = {
  rated: () => strings.puzzlesRated,
  daily: () => strings.puzzlesDaily,
  rush: () => strings.puzzlesRush,
  report: () => strings.puzzlesReport,
};

function rushName(mode: RushMode): string {
  const minutes = MINUTES[mode];
  if (minutes !== null) return strings.rushMinutes(minutes);
  return mode === 'streak' ? strings.rushStreak : strings.rushSurvival;
}
/** How long a rush shows the end of a puzzle before the next one, in milliseconds. */
const RUSH_PAUSE = 450;
const NO_FLIGHTS: Flight[] = [];

interface Current {
  info: VariantInfo;
  puzzle: PuzzleView;
  flights: Flight[];
  /** A wrong move was tried, or the solution was shown: it no longer counts as solved. */
  spoiled: boolean;
  /** The result has been written down. */
  counted: boolean;
  /** The move that was just wrong. */
  wrong?: Move;
}

interface Rush {
  mode: RushMode;
  /** `performance.now()` when the time is up; null without a clock. */
  endsAt: number | null;
  score: number;
  strikes: number;
  over: boolean;
  used: string[];
  /** Puzzles that may still be skipped. */
  skips: number;
}

interface PuzzlePageProps {
  settings: Settings;
  progress: Progress;
  /** Writes down what was done; it is given the progress as it stands. */
  record: (change: (progress: Progress) => Progress) => void;
}

function randomSeed(): number {
  return crypto.getRandomValues(new Uint32Array(1))[0];
}

/** Puzzles to solve (roadmap 28): one after another at the player's rating, one a day, as many as
 * possible before the mistakes end the run, or (roadmap 65) the ones that went wrong once more. */
export function PuzzlePage({ settings, progress, record }: PuzzlePageProps) {
  const [sets, setSets] = useState<PuzzleSet[] | null>(null);
  const [mode, setMode] = useState<PuzzleMode>('rated');
  /** The variant of the puzzles; empty for all of them. */
  const [variant, setVariant] = useState('');
  const [kind, setKind] = useState<PuzzleKind>('any');
  /** What the puzzles are about; empty for anything. */
  const [theme, setTheme] = useState('');
  const [dailyGame, setDailyGame] = useState(DAILY_GAMES[0]);
  const [current, setCurrent] = useState<Current | null>(null);
  const [rush, setRush] = useState<Rush | null>(null);
  /** The move of a hint, and whether it is shown whole or only where it starts. */
  const [hint, setHint] = useState<{ mv: Move; notation?: string; whole: boolean } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [now, setNow] = useState(() => performance.now());
  /** Counts the puzzles asked for: the answer to an older question is dropped. */
  const asked = useRef(0);
  const day = dayOf(Date.now());
  const rating = progress.puzzles.rating.value;
  const rank = rankOf(rating);

  useEffect(() => {
    void ask({ type: 'ListPuzzles' }).then((res) => {
      if (res.type === 'Puzzles') setSets(res.sets);
      else setError(res.type === 'Error' ? res.message : strings.errorUnexpectedReply);
    });
  }, []);

  /** Whether the puzzle came; an answer that a later question overtook is neither. */
  const load = useCallback(async (request: PuzzleRequest): Promise<boolean | null> => {
    asked.current += 1;
    const mine = asked.current;
    setBusy(true);
    setHint(null);
    const res = await ask(request);
    if (mine !== asked.current) return null;
    setBusy(false);
    if (res.type !== 'Puzzle') {
      setCurrent(null);
      setError(res.type === 'Error' ? res.message : strings.errorUnexpectedReply);
      return false;
    }
    setError(null);
    setCurrent({ info: res.info, puzzle: res.puzzle, flights: NO_FLIGHTS, spoiled: false, counted: false });
    return true;
  }, []);

  const of = {
    ...(variant ? { variant } : {}),
    ...(kind === 'any' ? {} : { gain: kind === 'gain' }),
    ...(theme ? { theme } : {}),
  };
  const rated = (wanted: typeof of): PuzzleRequest => ({
    type: 'GetPuzzle',
    ...wanted,
    rating,
    skip: progress.puzzles.seen,
    seed: randomSeed(),
  });
  const nextRated = (): void => void load(rated(of));
  const nextRush = (run: Rush): void =>
    void load({ type: 'GetPuzzle', ...of, rating: 500 + run.score * 70, skip: run.used, seed: randomSeed() });
  const loadDaily = (game: string): void => void load({ type: 'GetPuzzle', variant: game, seed: daySeed(day) });

  const open = (next: PuzzleMode): void => {
    setMode(next);
    setRush(null);
    setHint(null);
    setCurrent(null);
    asked.current += 1;
    if (next === 'rated') nextRated();
    if (next === 'daily') loadDaily(dailyGame);
  };
  /** Rated puzzles about one theme, of any kind of chess. */
  const train = (id: string): void => {
    setMode('rated');
    setVariant('');
    setKind('any');
    setTheme(id);
    void load(rated({ theme: id }));
  };
  /** The oldest puzzle that went wrong. One that the game no longer has leaves the list. */
  const retry = async (): Promise<void> => {
    const [id] = progress.puzzles.missed;
    if ((await load({ type: 'OpenPuzzle', id })) === false) record((before) => addRetry(before, id, true));
  };
  const count = sets?.reduce((sum, set) => sum + set.count, 0) ?? 0;
  // The first puzzle, and another one when the kind of chess changes.
  const ready = count > 0;
  useEffect(() => {
    if (!ready || mode !== 'rated') return;
    nextRated();
    // Only then: the rating and the puzzles met change with every puzzle solved.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [ready, variant, kind, theme]);

  const endRush = useCallback(
    (run: Rush): void => {
      asked.current += 1;
      setBusy(false);
      setRush({ ...run, over: true });
      record((before) => addRush(before, run.mode, run.score, Date.now()));
      if (settings.sound) playSound('end');
    },
    [record, settings.sound],
  );

  const running = rush !== null && !rush.over;
  useEffect(() => {
    if (!running || rush.endsAt === null) return undefined;
    const timer = setInterval(() => {
      const at = performance.now();
      setNow(at);
      if (rush.endsAt !== null && at >= rush.endsAt) endRush(rush);
    }, 100);
    return () => clearInterval(timer);
  }, [running, rush, endRush]);

  const startRush = (which: RushMode): void => {
    const start = performance.now();
    const minutes = MINUTES[which];
    const run: Rush = {
      mode: which,
      endsAt: minutes === null ? null : start + minutes * 60_000,
      score: 0,
      strikes: 0,
      over: false,
      used: [],
      skips: SKIPS[which],
    };
    setNow(start);
    setRush(run);
    nextRush(run);
  };

  /** Another puzzle in place of this one, which counts for nothing. */
  const skipRush = (run: Rush, puzzle: PuzzleView): void => {
    const next: Rush = { ...run, skips: run.skips - 1, used: [...run.used, puzzle.id] };
    setRush(next);
    nextRush(next);
  };

  /** One puzzle of the rush is done, well or badly: count it and go on. */
  const stepRush = (run: Rush, puzzle: PuzzleView, solved: boolean): void => {
    const next: Rush = {
      ...run,
      score: run.score + (solved ? 1 : 0),
      strikes: run.strikes + (solved ? 0 : 1),
      used: [...run.used, puzzle.id],
    };
    if (next.strikes >= STRIKES[next.mode]) {
      endRush(next);
      return;
    }
    setRush(next);
    setBusy(true);
    const mine = asked.current;
    setTimeout(() => {
      if (mine === asked.current) nextRush(next);
    }, RUSH_PAUSE);
  };

  const move = async (mv: Move): Promise<void> => {
    if (!current || busy) return;
    const mine = asked.current;
    setBusy(true);
    const res = await ask({ type: 'PuzzleMove', mv });
    if (mine !== asked.current) return;
    setBusy(false);
    if (res.type !== 'PuzzleBoard') {
      setError(res.type === 'Error' ? res.message : strings.errorUnexpectedReply);
      return;
    }
    const puzzle = res.puzzle;
    const wrong = puzzle.state === 'wrong';
    const solved = puzzle.state === 'solved';
    if (settings.sound) playSound(solved ? 'end' : wrong ? 'lowtime' : 'move');
    setHint(null);
    const spoiled = current.spoiled || wrong;
    const done = (wrong || solved) && !current.counted;
    setCurrent({
      ...current,
      puzzle,
      flights: settings.animation && !wrong ? flightsBetween(current.puzzle.board.view, puzzle.board.view) : NO_FLIGHTS,
      spoiled,
      counted: current.counted || done,
      ...(wrong ? { wrong: mv } : { wrong: undefined }),
    });
    if (mode === 'rush') {
      if (rush && !rush.over && (wrong || solved)) stepRush(rush, puzzle, solved);
      return;
    }
    if (mode === 'rated' && done) record((before) => addPuzzle(before, puzzle, solved && !spoiled, Date.now()));
    if (mode === 'report' && done) record((before) => addRetry(before, puzzle.id, solved && !spoiled));
    if (mode === 'daily' && wrong) record((before) => loseHeart(before, Date.now()));
    if (mode === 'daily' && solved) record((before) => addDaily(before, Date.now()));
  };

  /** First the piece, then the whole move. Either way the puzzle no longer counts as solved. */
  const showHint = async (): Promise<void> => {
    if (!current) return;
    // Each look costs a heart of the puzzle of the day.
    if (mode === 'daily') record((before) => loseHeart(before, Date.now()));
    if (hint) {
      setHint({ ...hint, whole: true });
      return;
    }
    const res = await ask({ type: 'PuzzleHint' });
    if (res.type !== 'Best' || !res.mv) return;
    setHint({ mv: res.mv, notation: res.notation, whole: false });
    if (current.spoiled) return;
    setCurrent({ ...current, spoiled: true, counted: true });
    if (current.counted) return;
    if (mode === 'rated') record((before) => addPuzzle(before, current.puzzle, false, Date.now()));
    if (mode === 'report') record((before) => addRetry(before, current.puzzle.id, false));
  };

  const chosenSets = (sets ?? []).filter((entry) => variant === '' || entry.variant === variant);
  const themes = [...new Set(chosenSets.flatMap((entry) => entry.themes))].sort();
  /** Another kind of chess may have neither the kind of puzzle nor the theme that was chosen. */
  const pickVariant = (id: string): void => {
    setVariant(id);
    setKind('any');
    setTheme('');
  };

  if (sets !== null && count === 0) return <p className="hint">{strings.puzzlesNone}</p>;
  /** The kind of chess and the theme are chosen where puzzles are drawn. */
  const filtered = mode === 'rated' || mode === 'rush';
  const puzzle = current?.puzzle ?? null;
  const solving = puzzle !== null && puzzle.state !== 'solved' && !(rush?.over ?? false);
  const left = rush?.endsAt ? Math.max(0, rush.endsAt - now) : null;
  const set = puzzle && sets?.find((entry) => entry.variant === puzzle.variant);
  const story = current ? puzzleStory(current.puzzle, current.info) : '';
  const tone = puzzle?.state === 'solved' ? ' good' : puzzle?.state === 'wrong' ? ' bad' : '';
  return (
    <div
      className="trial-page puzzles"
      data-puzzle-mode={mode}
      data-puzzle={puzzle?.id}
      data-puzzle-state={puzzle?.state}
      data-puzzle-themes={puzzle?.themes.join(' ')}
    >
      <div className="trial-stage">
        {current ? (
          <TrialBoard
            info={current.info}
            view={current.puzzle.board.view}
            orientation={current.puzzle.solver}
            interactive={solving && !busy}
            onMove={(mv) => void move(mv)}
            hint={hint?.whole ? hint.mv : null}
            marked={hint && hint.mv.action !== 'drop' ? hint.mv.from : null}
            autoPromote={settings.autoPromote}
            flights={current.flights}
            coordinates={settings.coordinates}
            showLegal={settings.showLegal}
          />
        ) : (
          <p className="hint">
            {mode === 'rush' ? strings.rushIntro : mode === 'report' ? strings.reportIntro : strings.prepareLoading}
          </p>
        )}
      </div>
      <aside className="trial-side">
        <h2 className="panel-title">{strings.puzzlesTitle}</h2>
        <div className="segmented many" role="tablist" aria-label={strings.puzzlesTitle}>
          {PUZZLE_MODES.map((id) => (
            <button
              key={id}
              type="button"
              role="tab"
              aria-selected={mode === id}
              className={mode === id ? 'active' : ''}
              data-puzzle-tab={id}
              onClick={() => open(id)}
            >
              {MODE_NAMES[id]()}
            </button>
          ))}
        </div>
        {mode === 'daily' && (
          <label className="field">
            <span>{strings.puzzlesGame}</span>
            <select
              name="daily-game"
              value={dailyGame}
              onChange={(event) => {
                setDailyGame(event.target.value);
                loadDaily(event.target.value);
              }}
            >
              {sets
                ?.filter((entry) => DAILY_GAMES.includes(entry.variant))
                .map((entry) => (
                  <option key={entry.variant} value={entry.variant}>
                    {localName(entry)}
                  </option>
                ))}
            </select>
          </label>
        )}
        {filtered && (
          <label className="field">
            <span>{strings.puzzlesGame}</span>
            <select
              name="puzzle-variant"
              value={variant}
              disabled={running}
              onChange={(event) => pickVariant(event.target.value)}
            >
              <option value="">{strings.puzzlesAny(count)}</option>
              {sets?.map((entry) => (
                <option key={entry.variant} value={entry.variant}>
                  {localName(entry)} ({entry.count})
                </option>
              ))}
            </select>
          </label>
        )}
        {filtered && themes.length > 0 && (
          <div className="puzzle-filters">
            {(chosenSets.some((entry) => entry.gains > 0) || kind !== 'any') && (
              <label className="field">
                <span>{strings.puzzlesKind}</span>
                <select
                  name="puzzle-kind"
                  value={kind}
                  disabled={running}
                  onChange={(event) => {
                    setKind(event.target.value as PuzzleKind);
                    setTheme('');
                  }}
                >
                  <option value="any">{strings.puzzlesKindAny}</option>
                  <option value="mate">{strings.puzzlesKindMate}</option>
                  <option value="gain">{strings.puzzlesKindGain}</option>
                </select>
              </label>
            )}
            <label className="field">
              <span>{strings.puzzlesTheme}</span>
              <select
                name="puzzle-theme"
                value={theme}
                disabled={running}
                onChange={(event) => setTheme(event.target.value)}
              >
                <option value="">{strings.puzzlesThemeAny}</option>
                {themes.map((id) => (
                  <option key={id} value={id}>
                    {strings.puzzleTheme(id)}
                  </option>
                ))}
              </select>
            </label>
          </div>
        )}

        {mode === 'rush' && (
          <div className="rush" data-rush={rush ? (rush.over ? 'over' : 'running') : 'idle'}>
            {rush && (
              <div className="rush-score">
                <strong>{rush.score}</strong>
                <span className="rush-strikes" aria-label={strings.rushStrikes(rush.strikes)}>
                  {Array.from({ length: STRIKES[rush.mode] }, (_, index) => (
                    <span key={index} className={index < rush.strikes ? 'used' : ''}>
                      ✗
                    </span>
                  ))}
                </span>
                {left !== null && <span className="rush-clock">{formatClock(left)}</span>}
              </div>
            )}
            {rush?.over && <p className="notice">{strings.rushOver(rush.score, progress.puzzles.rush[rush.mode])}</p>}
            {running && puzzle && rush.skips > 0 && (
              <button type="button" data-rush-skip="" disabled={busy} onClick={() => skipRush(rush, puzzle)}>
                {strings.rushSkip(rush.skips)}
              </button>
            )}
            {!running && (
              <div className="rush-modes">
                {RUSH_MODES.map((id) => (
                  <button
                    key={id}
                    type="button"
                    className="mode-card"
                    data-rush-start={id}
                    onClick={() => startRush(id)}
                  >
                    <span className="mode-name">{rushName(id)}</span>
                    <span className="mode-description">
                      {id === 'streak' && `${strings.rushStreakHint} `}
                      {strings.rushBest(progress.puzzles.rush[id])}
                    </span>
                  </button>
                ))}
              </div>
            )}
          </div>
        )}

        {puzzle && (mode !== 'rush' || running) && (
          <div className={`puzzle-task${tone}`} role="status">
            <p className="puzzle-story">{story}</p>
            <p className="hint">
              {set ? localName(set) : puzzle.variant} · {strings.puzzleRating(puzzle.rating)}
            </p>
            {puzzle.source && (
              <p className="hint" data-puzzle-source="">
                {strings.puzzleSource(puzzle.source)}
              </p>
            )}
            {/* Not before it is solved: it would give the idea away. */}
            {puzzle.state === 'solved' && puzzle.themes.length > 0 && (
              <p className="hint" data-solved-themes={puzzle.themes.join(' ')}>
                {strings.puzzleAbout(puzzle.themes.map(strings.puzzleTheme).join(', '))}
              </p>
            )}
          </div>
        )}
        {error && (
          <p className="error" role="alert">
            {error}
          </p>
        )}
        {hint && (
          <p className="notice" data-puzzle-hint={hint.whole ? 'move' : 'piece'}>
            {hint.whole
              ? strings.puzzleHintMove(hint.notation ?? squareName(hint.mv.to))
              : hint.mv.action === 'drop'
                ? strings.puzzleHintDrop
                : strings.puzzleHintPiece(squareName(hint.mv.from))}
          </p>
        )}
        {mode !== 'rush' && current?.wrong && current.info.players === 2 && (
          <WhyWrong
            key={`${current.puzzle.id}-${current.puzzle.found}-${moveName(current.wrong)}`}
            request={{ type: 'PuzzleTry', mv: current.wrong }}
            color={current.puzzle.solver}
            traditional={settings.traditional}
          />
        )}
        {mode !== 'rush' && (mode !== 'report' || puzzle) && (
          <div className="builder-tools">
            <button
              type="button"
              data-puzzle-hint-button=""
              disabled={!solving || busy || (hint?.whole ?? false)}
              onClick={() => void showHint()}
            >
              {hint ? strings.puzzleShowMove : strings.puzzleHint}
            </button>
            {mode === 'rated' && (
              <button
                type="button"
                className={puzzle?.state === 'solved' ? 'primary' : ''}
                data-puzzle-next=""
                disabled={busy}
                onClick={nextRated}
              >
                {puzzle?.state === 'solved' ? strings.puzzleNext : strings.puzzleSkip}
              </button>
            )}
          </div>
        )}
        {mode === 'rated' && (
          <dl className="facts" data-puzzle-rating={rating}>
            <div>
              <dt>{strings.puzzleYourRating}</dt>
              <dd>{rating}</dd>
            </div>
            <div>
              <dt>{strings.rankLabel}</dt>
              <dd data-puzzle-rank={rank.rank} title={rank.next === null ? undefined : strings.rankNext(rank.next)}>
                {strings.rankNames[rank.rank]}
              </dd>
            </div>
            <div>
              <dt>{strings.puzzleStreak}</dt>
              <dd>{progress.puzzles.streak}</dd>
            </div>
            <div>
              <dt>{strings.puzzleCount}</dt>
              <dd>{progress.puzzles.solved}</dd>
            </div>
          </dl>
        )}
        {mode === 'daily' && (
          <>
            <DailyCalendar progress={progress} day={day} />
            <p className="hint">
              {strings.dailyStreak(day, progress.puzzles.daily.last === day, progress.puzzles.daily.streak)}
            </p>
          </>
        )}
        {mode === 'report' && (
          <PuzzleReport progress={progress} busy={busy} onTrain={train} onRetry={() => void retry()} />
        )}
      </aside>
    </div>
  );
}
