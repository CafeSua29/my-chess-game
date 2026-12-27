import { useCallback, useEffect, useRef, useState } from 'react';
import type { Move, PuzzleSet, PuzzleView, Request, VariantInfo } from '../../shared/protocol';
import { type Flight, flightsBetween, moveName, puzzleStory, squareName } from './logic';
import { formatClock } from './clocks';
import { type Progress, type RushMode, addDaily, addPuzzle, addRush, dayOf, daySeed } from './progress';
import { rankOf } from './ranks';
import type { Settings } from './settings';
import { playSound } from './sound';
import { localName, strings } from './strings';
import { TrialBoard } from './TrialBoard';
import { ask } from './transport';
import { WhyWrong } from './WhyWrong';

type PuzzleMode = 'rated' | 'daily' | 'rush';
/** Mates, or moves that win something and go on (roadmap 47). */
type PuzzleKind = 'any' | 'mate' | 'gain';

/** The mistakes that end a rush. */
const STRIKES = 3;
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

/** Puzzles to solve (roadmap 28): one after another at the player's rating, one a day, or as many as
 * possible before three mistakes. */
export function PuzzlePage({ settings, progress, record }: PuzzlePageProps) {
  const [sets, setSets] = useState<PuzzleSet[] | null>(null);
  const [mode, setMode] = useState<PuzzleMode>('rated');
  /** The variant of the puzzles; empty for all of them. */
  const [variant, setVariant] = useState('');
  const [kind, setKind] = useState<PuzzleKind>('any');
  /** What the puzzles are about; empty for anything. */
  const [theme, setTheme] = useState('');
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

  const load = useCallback(async (request: Omit<Extract<Request, { type: 'GetPuzzle' }>, 'type'>): Promise<void> => {
    asked.current += 1;
    const mine = asked.current;
    setBusy(true);
    setHint(null);
    const res = await ask({ type: 'GetPuzzle', ...request });
    if (mine !== asked.current) return;
    setBusy(false);
    if (res.type !== 'Puzzle') {
      setCurrent(null);
      setError(res.type === 'Error' ? res.message : strings.errorUnexpectedReply);
      return;
    }
    setError(null);
    setCurrent({ info: res.info, puzzle: res.puzzle, flights: NO_FLIGHTS, spoiled: false, counted: false });
  }, []);

  const of = { ...(variant ? { variant } : {}), ...(kind === 'any' ? {} : { gain: kind === 'gain' }), ...(theme ? { theme } : {}) };
  const nextRated = (): Promise<void> => load({ ...of, rating, skip: progress.puzzles.seen, seed: randomSeed() });
  const nextRush = (run: Rush): Promise<void> => load({ ...of, rating: 500 + run.score * 70, skip: run.used, seed: randomSeed() });

  const open = (next: PuzzleMode): void => {
    setMode(next);
    setRush(null);
    setHint(null);
    setCurrent(null);
    asked.current += 1;
    if (next === 'rated') void nextRated();
    if (next === 'daily') void load({ variant: 'standard', seed: daySeed(day) });
  };
  const count = sets?.reduce((sum, set) => sum + set.count, 0) ?? 0;
  // The first puzzle, and another one when the kind of chess changes.
  const ready = count > 0;
  useEffect(() => {
    if (!ready || mode !== 'rated') return;
    void nextRated();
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
    const run: Rush = { mode: which, endsAt: which === 'survival' ? null : start + Number(which) * 60_000, score: 0, strikes: 0, over: false, used: [] };
    setNow(start);
    setRush(run);
    void nextRush(run);
  };

  /** One puzzle of the rush is done, well or badly: count it and go on. */
  const stepRush = (run: Rush, puzzle: PuzzleView, solved: boolean): void => {
    const next: Rush = {
      ...run,
      score: run.score + (solved ? 1 : 0),
      strikes: run.strikes + (solved ? 0 : 1),
      used: [...run.used, puzzle.id],
    };
    if (next.strikes >= STRIKES) {
      endRush(next);
      return;
    }
    setRush(next);
    setBusy(true);
    const mine = asked.current;
    setTimeout(() => {
      if (mine === asked.current) void nextRush(next);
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
    if (mode === 'rated' && done) record((before) => addPuzzle(before, puzzle.id, puzzle.rating, solved && !spoiled, Date.now()));
    if (mode === 'daily' && solved) record((before) => addDaily(before, Date.now()));
  };

  /** First the piece, then the whole move. Either way the puzzle no longer counts as solved. */
  const showHint = async (): Promise<void> => {
    if (!current) return;
    if (hint) {
      setHint({ ...hint, whole: true });
      return;
    }
    const res = await ask({ type: 'PuzzleHint' });
    if (res.type !== 'Best' || !res.mv) return;
    setHint({ mv: res.mv, notation: res.notation, whole: false });
    if (current.spoiled) return;
    setCurrent({ ...current, spoiled: true, counted: true });
    if (mode === 'rated' && !current.counted) record((before) => addPuzzle(before, current.puzzle.id, current.puzzle.rating, false, Date.now()));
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
  const puzzle = current?.puzzle ?? null;
  const solving = puzzle !== null && puzzle.state !== 'solved' && !(rush?.over ?? false);
  const left = rush?.endsAt ? Math.max(0, rush.endsAt - now) : null;
  const set = puzzle && sets?.find((entry) => entry.variant === puzzle.variant);
  const story = current ? puzzleStory(current.puzzle, current.info) : '';
  const tone = puzzle?.state === 'solved' ? ' good' : puzzle?.state === 'wrong' ? ' bad' : '';
  return (
    <div className="trial-page puzzles" data-puzzle-mode={mode} data-puzzle={puzzle?.id} data-puzzle-state={puzzle?.state} data-puzzle-themes={puzzle?.themes.join(' ')}>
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
          <p className="hint">{mode === 'rush' ? strings.rushIntro : strings.prepareLoading}</p>
        )}
      </div>
      <aside className="trial-side">
        <h2 className="panel-title">{strings.puzzlesTitle}</h2>
        <div className="segmented three" role="tablist" aria-label={strings.puzzlesTitle}>
          {(
            [
              ['rated', strings.puzzlesRated],
              ['daily', strings.puzzlesDaily],
              ['rush', strings.puzzlesRush],
            ] as [PuzzleMode, string][]
          ).map(([id, label]) => (
            <button key={id} type="button" role="tab" aria-selected={mode === id} className={mode === id ? 'active' : ''} data-puzzle-tab={id} onClick={() => open(id)}>
              {label}
            </button>
          ))}
        </div>
        {mode !== 'daily' && (
          <label className="field">
            <span>{strings.puzzlesGame}</span>
            <select name="puzzle-variant" value={variant} disabled={running} onChange={(event) => pickVariant(event.target.value)}>
              <option value="">{strings.puzzlesAny(count)}</option>
              {sets?.map((entry) => (
                <option key={entry.variant} value={entry.variant}>
                  {localName(entry)} ({entry.count})
                </option>
              ))}
            </select>
          </label>
        )}
        {mode !== 'daily' && themes.length > 0 && (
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
              <select name="puzzle-theme" value={theme} disabled={running} onChange={(event) => setTheme(event.target.value)}>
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
                  {Array.from({ length: STRIKES }, (_, index) => (
                    <span key={index} className={index < rush.strikes ? 'used' : ''}>
                      ✗
                    </span>
                  ))}
                </span>
                {left !== null && <span className="rush-clock">{formatClock(left)}</span>}
              </div>
            )}
            {rush?.over && <p className="notice">{strings.rushOver(rush.score, progress.puzzles.rush[rush.mode])}</p>}
            {!running && (
              <div className="rush-modes">
                {(['3', '5', 'survival'] as RushMode[]).map((id) => (
                  <button key={id} type="button" className="mode-card" data-rush-start={id} onClick={() => startRush(id)}>
                    <span className="mode-name">{id === 'survival' ? strings.rushSurvival : strings.rushMinutes(Number(id))}</span>
                    <span className="mode-description">{strings.rushBest(progress.puzzles.rush[id])}</span>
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
            {hint.whole ? strings.puzzleHintMove(hint.notation ?? squareName(hint.mv.to)) : hint.mv.action === 'drop' ? strings.puzzleHintDrop : strings.puzzleHintPiece(squareName(hint.mv.from))}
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
        {mode !== 'rush' && (
          <div className="builder-tools">
            <button type="button" data-puzzle-hint-button="" disabled={!solving || busy || (hint?.whole ?? false)} onClick={() => void showHint()}>
              {hint ? strings.puzzleShowMove : strings.puzzleHint}
            </button>
            {mode === 'rated' && (
              <button type="button" className={puzzle?.state === 'solved' ? 'primary' : ''} data-puzzle-next="" disabled={busy} onClick={() => void nextRated()}>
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
        {mode === 'daily' && <p className="hint">{strings.dailyStreak(day, progress.puzzles.daily.last === day, progress.puzzles.daily.streak)}</p>}
      </aside>
    </div>
  );
}
