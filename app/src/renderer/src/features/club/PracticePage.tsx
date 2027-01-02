import { useEffect, useRef, useState } from 'react';
import type { Color } from '../../../../shared/protocol/index';
import { DRILLS, type Drill, drillTitle, nextDrill, runDrill, themedDrills } from './drills';
import { nameIn } from '../../shared/lib/logic';
import { PieceImage } from '../../shared/board/PieceIcon';
import { type Progress, RUN_STRENGTH, addCoordinates, dayOf, meetInRun } from '../../shared/lib/progress';
import { rankOf } from './ranks';
import { playSound } from '../../shared/lib/sound';
import { strings } from '../../shared/i18n/strings';
import { ask } from '../../shared/lib/transport';

interface PracticePageProps {
  progress: Progress;
  record: (change: (progress: Progress) => Progress) => void;
  sound: boolean;
  disabled: boolean;
  onDrill: (drill: Drill) => void;
}

/** What to practise (roadmap 28): endings to play out, and the names of the squares. */
export function PracticePage({ progress, record, sound, disabled, onDrill }: PracticePageProps) {
  const done = DRILLS.filter((drill) => progress.drills.includes(drill.id)).length;
  const list = (game: Drill['game']) => (
    <div className="drill-grid">
      {DRILLS.filter((drill) => drill.game === game).map((drill) => {
        const passed = progress.drills.includes(drill.id);
        const own = drill.position.pieces
          .filter((placed) => placed.color === drill.color)
          .map((placed) => placed.piece);
        return (
          <button
            key={drill.id}
            type="button"
            className={`drill-card${passed ? ' done' : ''}`}
            data-drill={drill.id}
            disabled={disabled}
            onClick={() => onDrill(drill)}
          >
            <span className="drill-art" aria-hidden="true">
              {game === 'chess' ? (
                own.slice(0, 3).map((kind, index) => <PieceImage key={index} kind={kind} color={drill.color} />)
              ) : (
                <span className="piece token disc white">
                  <span className="token-text">{XIANGQI_ART[drill.id] ?? '帥'}</span>
                </span>
              )}
            </span>
            <span className="drill-name">{strings.drillName(drill.id)}</span>
            <span className="drill-note">{strings.drillNote(drill.id)}</span>
            <span className="drill-foot">
              <span className="chip">{drill.goal === 'win' ? strings.drillWin : strings.drillDraw}</span>
              {passed && <span className="chip good">✓ {strings.drillDone}</span>}
            </span>
          </button>
        );
      })}
    </div>
  );
  return (
    <div className="club-page practice" data-practice="">
      <h1 className="page-title">{strings.practiceTitle}</h1>
      <CoordinateTrainer
        best={progress.coordinates}
        sound={sound}
        onDone={(score) => record((before) => addCoordinates(before, score, Date.now()))}
      />
      <section className="club-section">
        <header className="club-head">
          <h2>{strings.practiceDrills}</h2>
          <span className="meta">{strings.practiceDone(done, DRILLS.length)}</span>
        </header>
        <p className="hint">{strings.practiceDrillsHint}</p>
        <h3>{strings.gameName('chess')}</h3>
        {list('chess')}
        <h3>{strings.gameName('xiangqi')}</h3>
        {list('xiangqi')}
      </section>
      <Endgames progress={progress} record={record} disabled={disabled} onDrill={onDrill} />
    </div>
  );
}

/** The endings of xiangqi by theme (roadmap 47), from the host: each was checked by an engine. */
function Endgames({
  progress,
  record,
  disabled,
  onDrill,
}: Pick<PracticePageProps, 'progress' | 'record' | 'disabled' | 'onDrill'>) {
  const [drills, setDrills] = useState<Drill[] | null>(null);
  /** The theme shown; empty for all of them. */
  const [theme, setTheme] = useState('');
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    void ask({ type: 'ListEndgames' }).then((res) => {
      if (res.type === 'Endgames') setDrills(themedDrills(res.endgames));
      else setError(res.type === 'Error' ? res.message : strings.errorUnexpectedReply);
    });
  }, []);
  const themes = [...new Set(drills?.map((entry) => entry.theme ?? ''))].sort((a, b) =>
    strings.endgameTheme(a).localeCompare(strings.endgameTheme(b)),
  );
  const shown = (drills ?? []).filter((entry) => theme === '' || entry.theme === theme);
  const passed = (list: readonly Drill[]): number => list.filter((entry) => progress.drills.includes(entry.id)).length;
  const { rating, months, run, bestRun } = progress.endgames;
  const month = months[dayOf(Date.now()).slice(0, 7)] ?? { played: 0, passed: 0 };
  const next = nextDrill(shown, progress.drills, rating.value);
  const nextOfRun = runDrill(drills ?? [], run);
  const goOn = (): void => {
    if (!nextOfRun) return;
    record((before) => meetInRun(before, nextOfRun.id));
    onDrill(nextOfRun);
  };
  return (
    <section className="club-section" data-endgames={drills?.length ?? 0}>
      <header className="club-head">
        <h2>{strings.endgameThemes}</h2>
        <span className="meta">{strings.practiceDone(passed(drills ?? []), drills?.length ?? 0)}</span>
      </header>
      <p className="hint">{strings.endgameThemesHint}</p>
      {error && (
        <p className="error" role="alert">
          {error}
        </p>
      )}
      <div className="endgame-bar">
        <span className="chip" data-endgame-rating={rating.value}>
          {strings.endgameRating}: {rating.value} · {strings.rankNames[rankOf(rating.value).rank]}
        </span>
        <span className="meta">{strings.endgameMonth(month.passed, month.played)}</span>
        <button
          type="button"
          className="primary"
          data-endgame-next=""
          disabled={disabled || next === null}
          onClick={() => next && onDrill(next)}
        >
          {strings.endgameNext}
        </button>
      </div>
      <div className="endgame-bar endgame-run" data-endgame-run={run ? run.strength : 'none'}>
        <strong>{strings.runTitle}</strong>
        {run && (
          <>
            <meter
              min={0}
              max={RUN_STRENGTH}
              low={4}
              optimum={RUN_STRENGTH}
              value={run.strength}
              aria-label={strings.runStrength(run.strength)}
              title={strings.runStrength(run.strength)}
            />
            <span className="meta">{strings.runPassed(run.passed)}</span>
          </>
        )}
        {bestRun > 0 && <span className="meta">{strings.runBest(bestRun)}</span>}
        <button type="button" data-run-next="" disabled={disabled || nextOfRun === null} onClick={goOn}>
          {!run ? strings.runStart : run.current ? strings.runAgain : strings.runNext}
        </button>
      </div>
      <p className="hint">{strings.runHint}</p>
      <div className="endgame-themes" role="radiogroup" aria-label={strings.endgameThemes}>
        {['', ...themes].map((id) => {
          const list = (drills ?? []).filter((entry) => id === '' || entry.theme === id);
          return (
            <button
              key={id}
              type="button"
              role="radio"
              aria-checked={theme === id}
              className={`chip-button${theme === id ? ' active' : ''}`}
              data-endgame-theme={id || 'all'}
              onClick={() => setTheme(id)}
            >
              {id === '' ? strings.endgameAll : strings.endgameTheme(id)} {passed(list)}/{list.length}
            </button>
          );
        })}
      </div>
      <ul className="endgame-list">
        {shown.map((entry) => {
          const done = progress.drills.includes(entry.id);
          return (
            <li key={entry.id}>
              <button
                type="button"
                className={`endgame-card${done ? ' done' : ''}`}
                data-drill={entry.id}
                data-goal={entry.goal}
                disabled={disabled}
                onClick={() => onDrill(entry)}
              >
                <span className="drill-name">
                  {done && '✓ '}
                  {drillTitle(entry)}
                </span>
                <span className="meta">
                  {entry.goal === 'win' ? strings.drillWin : strings.drillDraw} ·{' '}
                  {strings.endgameHard(entry.rating ?? 0)}
                </span>
              </button>
            </li>
          );
        })}
      </ul>
    </section>
  );
}

/** The piece each xiangqi ending is about. */
const XIANGQI_ART: Readonly<Record<string, string>> = { 'xq-soldier': '兵', 'xq-chariot': '俥', 'xq-horse': '傌' };

const RUN_MS = 30_000;
const FILES = 'abcdefgh';

interface Run {
  /** `performance.now()` when the time is up. */
  endsAt: number;
  color: Color;
  target: string;
  score: number;
  /** The square just pressed, shown for a moment. */
  last: { name: string; right: boolean } | null;
}

function pickSquare(before: string | null): string {
  for (;;) {
    const name = `${FILES[Math.floor(Math.random() * 8)]}${1 + Math.floor(Math.random() * 8)}`;
    if (name !== before) return name;
  }
}

/** Thirty seconds of finding squares by name, seen from either side of the board. */
function CoordinateTrainer({ best, sound, onDone }: { best: number; sound: boolean; onDone: (score: number) => void }) {
  const [run, setRun] = useState<Run | null>(null);
  const [score, setScore] = useState<number | null>(null);
  const [left, setLeft] = useState(RUN_MS);
  const running = run !== null;
  const latest = useRef(run);
  latest.current = run;
  const finish = useRef(onDone);
  finish.current = onDone;
  useEffect(() => {
    if (!running) return undefined;
    const timer = setInterval(() => {
      const current = latest.current;
      if (!current) return;
      const rest = current.endsAt - performance.now();
      setLeft(Math.max(0, rest));
      if (rest > 0) return;
      setRun(null);
      setScore(current.score);
      if (sound) playSound('end');
      finish.current(current.score);
    }, 100);
    return () => clearInterval(timer);
  }, [running, sound]);

  const start = (): void => {
    setScore(null);
    setLeft(RUN_MS);
    setRun({
      endsAt: performance.now() + RUN_MS,
      color: Math.random() < 0.5 ? 'White' : 'Black',
      target: pickSquare(null),
      score: 0,
      last: null,
    });
  };
  const press = (name: string): void => {
    if (!run) return;
    const right = name === run.target;
    setRun({
      ...run,
      score: run.score + (right ? 1 : 0),
      last: { name, right },
      target: right ? pickSquare(run.target) : run.target,
    });
    if (sound) playSound(right ? 'move' : 'lowtime');
  };
  const color = run?.color ?? 'White';
  const ranks = color === 'White' ? [8, 7, 6, 5, 4, 3, 2, 1] : [1, 2, 3, 4, 5, 6, 7, 8];
  const files = color === 'White' ? [...FILES] : [...FILES].reverse();
  return (
    <section className="club-section trainer" data-trainer={running ? 'running' : 'idle'}>
      <div className="trainer-board" aria-label={strings.coordinatesTitle}>
        {ranks.flatMap((rank) =>
          files.map((file) => {
            const name = `${file}${rank}`;
            const dark = (FILES.indexOf(file) + rank) % 2 === 1;
            const mark = run?.last?.name === name ? (run.last.right ? ' right' : ' wrong') : '';
            return (
              <button
                key={name}
                type="button"
                // The names are what is being trained: they are not given away on the squares.
                aria-label={strings.coordinatesTitle}
                className={`trainer-square ${dark ? 'dark' : 'light'}${mark}`}
                data-trainer-square={name}
                disabled={!running}
                onClick={() => press(name)}
              />
            );
          }),
        )}
      </div>
      <div className="trainer-side">
        <h2>{strings.coordinatesTitle}</h2>
        <p className="hint">{strings.coordinatesHint}</p>
        {run ? (
          <>
            <p className="trainer-target" role="status" data-trainer-target={run.target}>
              {strings.coordinatesFind(run.target)}
            </p>
            <p className="meta">
              {nameIn('colors', run.color)} · {strings.coordinatesLeft((left / 1000).toFixed(1))} ·{' '}
              {strings.coordinatesScore(run.score)}
            </p>
          </>
        ) : (
          <>
            {score !== null && (
              <p className="notice" data-trainer-score={score}>
                {strings.coordinatesScore(score)}
              </p>
            )}
            <button type="button" className="primary" data-trainer-start="" onClick={start}>
              {score === null ? strings.coordinatesStart : strings.coordinatesAgain}
            </button>
          </>
        )}
        <p className="meta">{strings.coordinatesBest(best)}</p>
      </div>
    </section>
  );
}
