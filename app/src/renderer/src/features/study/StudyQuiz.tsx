// "Khai cuộc tinh luyện" (roadmap 47): a position from an opening, and the engine says how close the
// player's move comes to the best one.
import { useRef, useState } from 'react';
import type { Move, OpeningInfo, StudyAt, TriedMove } from '../../../../shared/protocol/index';
import { nameIn, scoreText } from '../../shared/lib/logic';
import { type Progress, addQuiz } from '../../shared/lib/progress';
import type { Settings } from '../../shared/lib/settings';
import { playSound } from '../../shared/lib/sound';
import { language, strings } from '../../shared/i18n/strings';
import { type QuizQuestion, type StudyVariant, quizQuestion, studyNaming, textOf } from '../../shared/lib/study';
import { StudyBoard, usePosition } from './StudyBoard';
import { ask } from '../../shared/lib/transport';
import { whyText } from '../club/WhyWrong';

interface StudyQuizProps {
  variant: StudyVariant;
  /** Those of `variant`. */
  openings: readonly OpeningInfo[];
  settings: Settings;
  progress: Progress;
  record: (change: (progress: Progress) => Progress) => void;
}

function drawFrom(openings: readonly OpeningInfo[], id: string): QuizQuestion | null {
  return quizQuestion(id ? openings.filter((entry) => entry.id === id) : openings, [
    Math.random(),
    Math.random(),
    Math.random(),
  ]);
}

export function StudyQuiz({ variant, openings, settings, progress, record }: StudyQuizProps) {
  /** The opening the questions come from; empty for all of them. */
  const [which, setWhich] = useState('');
  const [question, setQuestion] = useState<QuizQuestion | null>(() => drawFrom(openings, ''));
  const [tried, setTried] = useState<TriedMove | null>(null);
  const [judging, setJudging] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const asked = useRef(0);
  const base: StudyAt = { variant, ...(question ? { moves: question.moves.map((entry) => entry.mv) } : {}) };
  const { position, fresh, flights, error } = usePosition(
    tried ? { ...base, moves: [...(base.moves ?? []), tried.mv.mv] } : base,
  );
  const nameOf = (opening: OpeningInfo): string => (language() === 'en' ? opening.name_en : opening.name);
  // The side the question is about: after the answer it is the other one's turn.
  const side = (question?.moves.length ?? 0) % 2 === 0 ? 'White' : 'Black';
  const next = (id = which): void => {
    asked.current += 1;
    setJudging(false);
    setTried(null);
    setProblem(null);
    setQuestion(drawFrom(openings, id));
  };
  const answer = async (mv: Move): Promise<void> => {
    if (!question || judging || tried) return;
    const mine = asked.current;
    setJudging(true);
    setProblem(null);
    const res = await ask({ type: 'StudyTry', at: base, mv });
    if (mine !== asked.current) return;
    setJudging(false);
    if (res.type !== 'Tried') {
      setProblem(res.type === 'Error' ? res.message : strings.errorUnexpectedReply);
      return;
    }
    setTried(res.tried);
    if (settings.sound) playSound(res.tried.points >= 80 ? 'end' : 'lowtime');
    record((before) => addQuiz(before, question.opening.id, res.tried.points, Date.now()));
  };
  /** A score of the side that moved, as White's. */
  const white = (score: number): string => scoreText(side === 'White' ? score : -score);
  const list = openings.flatMap((opening) => {
    const tally = progress.quiz.openings[opening.id];
    return tally && tally.asked > 0
      ? [{ opening, asked: tally.asked, average: Math.round(tally.points / tally.asked) }]
      : [];
  });
  const story = tried
    ? tried.verdict === 'best'
      ? strings.quizPerfect
      : strings.quizPoints(tried.points)
    : judging
      ? strings.quizJudging
      : strings.quizTask(nameIn(studyNaming(variant), side));
  return (
    <div
      className="trial-page study-quiz"
      data-quiz={tried ? 'judged' : judging ? 'judging' : 'asked'}
      data-quiz-points={tried?.points}
    >
      <div className="trial-stage">
        <StudyBoard
          settings={settings}
          position={position}
          flights={flights}
          bottom={side}
          interactive={fresh && !judging && !tried}
          onMove={(mv) => void answer(mv)}
          hint={tried && tried.verdict !== 'best' ? tried.best.moves[0].mv : null}
        />
      </div>
      <aside className="trial-side">
        <p className="hint">{strings.quizHint}</p>
        <label className="field">
          <span>{strings.quizWhich}</span>
          <select
            name="quiz-opening"
            value={which}
            onChange={(event) => {
              setWhich(event.target.value);
              next(event.target.value);
            }}
          >
            <option value="">{strings.quizAny}</option>
            {openings.map((opening) => (
              <option key={opening.id} value={opening.id}>
                {nameOf(opening)}
              </option>
            ))}
          </select>
        </label>
        <div
          className={`puzzle-task${tried ? (tried.points >= 80 ? ' good' : tried.points < 35 ? ' bad' : '') : ''}`}
          role="status"
        >
          <p className="puzzle-story">{story}</p>
          {question && <p className="hint">{nameOf(question.opening)}</p>}
        </div>
        {question && question.moves.length > 0 && (
          <p className="study-line">{question.moves.map((mv) => textOf(mv, settings.traditional)).join(' ')}</p>
        )}
        {tried && (
          <>
            <p className="notice">{strings.quizYours(textOf(tried.mv, settings.traditional), white(tried.score))}</p>
            {tried.verdict !== 'best' && (
              <p className="notice" data-quiz-best="">
                {strings.quizBest(
                  tried.best.moves.map((mv) => textOf(mv, settings.traditional)).join(' '),
                  white(tried.best.score),
                )}
              </p>
            )}
            {tried.points < 80 && (
              <p className="notice" data-why="told">
                {whyText(tried, side, settings.traditional)}
              </p>
            )}
          </>
        )}
        {(problem ?? error) && (
          <p className="error" role="alert">
            {problem ?? error}
          </p>
        )}
        <button
          type="button"
          className={tried ? 'primary' : ''}
          data-quiz-next=""
          disabled={judging}
          onClick={() => next()}
        >
          {strings.quizNext}
        </button>
        <section className="quiz-stats">
          <h3>{strings.quizStats}</h3>
          <p className="meta">{strings.quizStreak(progress.quiz.streak)}</p>
          {list.length === 0 && <p className="hint">{strings.quizNone}</p>}
          <ul>
            {list
              .sort((a, b) => a.average - b.average)
              .map(({ opening, asked: count, average }) => (
                <li key={opening.id} data-quiz-opening={opening.id}>
                  <span>{nameOf(opening)}</span>
                  <span className="meta">
                    {strings.quizAsked(count)} · {strings.quizAverage(average)}
                  </span>
                </li>
              ))}
          </ul>
        </section>
      </aside>
    </div>
  );
}
