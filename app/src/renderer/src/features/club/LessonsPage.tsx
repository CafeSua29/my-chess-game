// Lessons for beginners (roadmap 45): small boards with something to do on each. The host holds the
// board and says whether a move did it, as it does for the puzzles.
import { useCallback, useEffect, useRef, useState } from 'react';
import type { LessonInfo, LessonView, Move, Request, VariantInfo } from '../../../../shared/protocol/index';
import { AMBUSH, type Flight, flightsBetween, squareName } from '../../shared/lib/logic';
import { PieceImage } from '../../shared/board/PieceIcon';
import { type Progress, addLesson } from '../../shared/lib/progress';
import type { Settings } from '../../shared/lib/settings';
import { playSound } from '../../shared/lib/sound';
import { language, strings } from '../../shared/i18n/strings';
import { TrialBoard } from '../../shared/board/TrialBoard';
import { ask } from '../../shared/lib/transport';

interface LessonsPageProps {
  settings: Settings;
  progress: Progress;
  record: (change: (progress: Progress) => Progress) => void;
  /** Starts the setup of a game of the variant the lesson is about. */
  onPlay: (variant: string) => void;
}

interface Current {
  info: VariantInfo;
  lesson: LessonView;
  flights: Flight[];
}

const NO_FLIGHTS: Flight[] = [];
/** The pieces of xiangqi on the cards of its lessons. */
const TOKENS: Readonly<Record<string, string>> = { general: '帥', cannon: '炮' };

const titleOf = (lesson: LessonInfo): string => (language() === 'en' ? lesson.title_en : lesson.title);

export function LessonsPage({ settings, progress, record, onPlay }: LessonsPageProps) {
  const [lessons, setLessons] = useState<LessonInfo[] | null>(null);
  const [current, setCurrent] = useState<Current | null>(null);
  const [hint, setHint] = useState<Move | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  /** Counts the questions: the answer to an older one is dropped. */
  const asked = useRef(0);

  useEffect(() => {
    void ask({ type: 'ListLessons' }).then((res) => {
      if (res.type === 'Lessons') setLessons(res.lessons);
      else setError(res.type === 'Error' ? res.message : strings.errorUnexpectedReply);
    });
  }, []);

  const open = useCallback(async (id: string, step: number): Promise<void> => {
    asked.current += 1;
    const mine = asked.current;
    setBusy(true);
    setError(null);
    setHint(null);
    const res = await ask({ type: 'StartLesson', id, step });
    if (mine !== asked.current) return;
    setBusy(false);
    if (res.type === 'Lesson') setCurrent({ info: res.info, lesson: res.lesson, flights: NO_FLIGHTS });
    else setError(res.type === 'Error' ? res.message : strings.errorUnexpectedReply);
  }, []);

  const request = async (req: Request): Promise<void> => {
    if (!current || busy) return;
    const mine = asked.current;
    setBusy(true);
    const res = await ask(req);
    if (mine !== asked.current) return;
    setBusy(false);
    if (res.type === 'Best') {
      setHint(res.mv ?? null);
      return;
    }
    if (res.type !== 'LessonBoard') {
      setError(res.type === 'Error' ? res.message : strings.errorUnexpectedReply);
      return;
    }
    const { lesson } = res;
    const wrong = lesson.state === 'wrong';
    const solved = lesson.state === 'solved';
    if (settings.sound) playSound(solved ? 'end' : wrong ? 'lowtime' : 'move');
    setHint(null);
    setCurrent({
      ...current,
      lesson,
      flights: settings.animation && !wrong ? flightsBetween(current.lesson.board.view, lesson.board.view) : NO_FLIGHTS,
    });
    if (solved && lesson.step === lesson.steps) record((before) => addLesson(before, lesson.id, Date.now()));
  };

  if (!current) {
    const groups = [...new Set(lessons?.map((lesson) => lesson.group) ?? [])];
    const done = lessons?.filter((lesson) => progress.lessons.includes(lesson.id)).length ?? 0;
    return (
      <div className="club-page lessons" data-lessons={lessons?.length ?? ''}>
        <header className="club-head">
          <h1 className="page-title">{strings.lessonsTitle}</h1>
          {lessons && <span className="meta">{strings.lessonsDone(done, lessons.length)}</span>}
        </header>
        <p className="hint">{strings.lessonsIntro}</p>
        {error && (
          <p className="error" role="alert">
            {error}
          </p>
        )}
        {groups.map((group) => (
          <section key={group} className="club-section">
            <h2>{strings.lessonGroup[group] ?? group}</h2>
            <div className="drill-grid">
              {lessons
                ?.filter((lesson) => lesson.group === group)
                .map((lesson) => {
                  const passed = progress.lessons.includes(lesson.id);
                  return (
                    <button
                      key={lesson.id}
                      type="button"
                      className={`drill-card lesson-card${passed ? ' done' : ''}`}
                      data-lesson={lesson.id}
                      disabled={busy}
                      onClick={() => void open(lesson.id, 1)}
                    >
                      <span className="drill-art" aria-hidden="true">
                        {TOKENS[lesson.piece] ? (
                          <span className="piece token disc white">
                            <span className="token-text">{TOKENS[lesson.piece]}</span>
                          </span>
                        ) : (
                          <PieceImage kind={lesson.piece} color="White" />
                        )}
                      </span>
                      <span className="drill-name">{titleOf(lesson)}</span>
                      <span className="drill-foot">
                        <span className="chip">{strings.lessonSteps(lesson.steps)}</span>
                        {passed && <span className="chip good">✓ {strings.lessonFinished}</span>}
                      </span>
                    </button>
                  );
                })}
            </div>
          </section>
        ))}
      </div>
    );
  }

  const { info, lesson } = current;
  const view = lesson.board.view;
  const solved = lesson.state === 'solved';
  const last = lesson.step === lesson.steps;
  const index = lessons?.findIndex((entry) => entry.id === lesson.id) ?? -1;
  const next = index >= 0 ? lessons?.[index + 1] : undefined;
  const self = lessons?.[index];
  const ambush = view.legal_moves.filter((move) => move.action === AMBUSH);
  const tone = solved ? ' good' : lesson.state === 'wrong' ? ' bad' : '';
  const back = (): void => {
    asked.current += 1;
    setBusy(false);
    setCurrent(null);
    setHint(null);
    setError(null);
  };
  return (
    <div
      className="trial-page lesson"
      data-lesson-open={lesson.id}
      data-lesson-step={lesson.step}
      data-lesson-state={lesson.state}
    >
      <div className="trial-stage">
        <TrialBoard
          info={info}
          view={view}
          orientation={lesson.student}
          interactive={!solved && !busy}
          onMove={(mv) => void request({ type: 'LessonMove', mv })}
          hint={hint}
          marks={solved ? [] : lesson.targets}
          autoPromote={settings.autoPromote}
          flights={current.flights}
          coordinates={settings.coordinates}
          showLegal={settings.showLegal}
        />
      </div>
      <aside className="trial-side">
        <h2 className="panel-title">{self ? titleOf(self) : lesson.id}</h2>
        <p className="meta">{strings.lessonStep(lesson.step, lesson.steps)}</p>
        <div className={`puzzle-task${tone}`} role="status">
          <p className="puzzle-story">{language() === 'en' ? lesson.text_en : lesson.text}</p>
          {!solved && lesson.moves_left !== undefined && (
            <p className="hint">{strings.lessonMovesLeft(lesson.moves_left)}</p>
          )}
          {solved && <p className="hint">{strings.lessonRight}</p>}
          {lesson.state === 'wrong' && <p className="hint">{strings.lessonWrong}</p>}
        </div>
        {error && (
          <p className="error" role="alert">
            {error}
          </p>
        )}
        {!solved && ambush.length > 0 && (
          <div className="builder-tools">
            {ambush.map((move) => (
              <button
                key={squareName(move.from)}
                type="button"
                data-lesson-ambush={squareName(move.from)}
                disabled={busy}
                onClick={() => void request({ type: 'LessonMove', mv: move })}
              >
                {strings.ambushAt(squareName(move.from))}
              </button>
            ))}
          </div>
        )}
        <div className="builder-tools">
          {solved ? (
            last ? (
              <>
                {next && (
                  <button
                    type="button"
                    className="primary"
                    data-lesson-next=""
                    disabled={busy}
                    onClick={() => void open(next.id, 1)}
                  >
                    {strings.lessonNext}
                  </button>
                )}
                {self && (
                  <button type="button" data-lesson-play="" onClick={() => onPlay(self.variant)}>
                    {strings.lessonPlay}
                  </button>
                )}
              </>
            ) : (
              <button
                type="button"
                className="primary"
                data-lesson-next=""
                disabled={busy}
                onClick={() => void open(lesson.id, lesson.step + 1)}
              >
                {strings.lessonNextStep}
              </button>
            )
          ) : (
            <button
              type="button"
              data-lesson-hint=""
              disabled={busy || hint !== null}
              onClick={() => void request({ type: 'LessonHint' })}
            >
              {strings.lessonHint}
            </button>
          )}
          <button type="button" data-lesson-again="" disabled={busy} onClick={() => void open(lesson.id, lesson.step)}>
            {strings.lessonAgain}
          </button>
          <button type="button" data-lesson-list="" onClick={back}>
            {strings.lessonList}
          </button>
        </div>
      </aside>
    </div>
  );
}
