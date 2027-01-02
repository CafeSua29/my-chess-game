// Guessing the moves of a game (roadmap 47): the player takes one side, says what they would play, and
// sees what the game went on with and what the engine thinks of both.
import { useEffect, useRef, useState } from 'react';
import type { Color, Move, TriedMove } from '../../../../shared/protocol/index';
import { moveName, nameIn, scoreText } from '../../shared/lib/logic';
import type { Settings } from '../../shared/lib/settings';
import { playSound } from '../../shared/lib/sound';
import { strings } from '../../shared/i18n/strings';
import {
  type Guess,
  type StudyDoc,
  guessScore,
  lineThrough,
  sideAt,
  studyAt,
  studyNaming,
  textOf,
} from '../../shared/lib/study';
import { StudyBoard, StudyHead, usePosition } from './StudyBoard';
import { ask } from '../../shared/lib/transport';
import { whyText } from '../club/WhyWrong';

/** How long a move of the other side stays before it is played, in milliseconds. */
const ANSWER_MS = 550;

interface StudyGuessProps {
  doc: StudyDoc;
  color: Color;
  /** The move guessing begins after. */
  from?: number | null;
  settings: Settings;
  onBack: () => void;
}

export function StudyGuess({ doc, color, from = null, settings, onBack }: StudyGuessProps) {
  const { nodes } = doc;
  const line = useRef(lineThrough(nodes, null)).current;
  /** How many moves of the game are on the board. */
  const [ply, setPly] = useState(from === null ? 0 : line.indexOf(from) + 1);
  const [guesses, setGuesses] = useState<Guess[]>([]);
  /** What was said to the guess that waits for the player to go on. */
  const [judged, setJudged] = useState<{ same: boolean; points: number; tried: TriedMove | null } | null>(null);
  const [judging, setJudging] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const at = ply === 0 ? null : line[ply - 1];
  const here = studyAt(doc, at);
  const { position, fresh, flights, error } = usePosition(here);
  const first: Color = (doc.fen?.split(/\s+/)[1] ?? 'w') === 'b' ? 'Black' : 'White';
  const over = ply >= line.length;
  const mine = sideAt(first, ply) === color;
  const answers = fresh && !over && !mine;
  useEffect(() => {
    if (!answers) return undefined;
    const timer = setTimeout(() => setPly((before) => before + 1), ANSWER_MS);
    return () => clearTimeout(timer);
  }, [answers, ply]);

  const guess = async (mv: Move): Promise<void> => {
    const played = nodes[line[ply]].mv;
    const same = moveName(played.mv) === moveName(mv);
    setProblem(null);
    if (same) {
      setGuesses((before) => [...before, { at: ply, points: 100, same }]);
      setJudged({ same, points: 100, tried: null });
      if (settings.sound) playSound('end');
      return;
    }
    setJudging(true);
    const res = await ask({ type: 'StudyTry', at: here, mv });
    setJudging(false);
    if (res.type !== 'Tried') {
      setProblem(res.type === 'Error' ? res.message : strings.errorUnexpectedReply);
      return;
    }
    setGuesses((before) => [...before, { at: ply, points: res.tried.points, same }]);
    setJudged({ same, points: res.tried.points, tried: res.tried });
    if (settings.sound) playSound('lowtime');
  };
  const goOn = (): void => {
    setJudged(null);
    setProblem(null);
    setPly(ply + 1);
  };
  const next = over ? null : nodes[line[ply]].mv;
  const score = guessScore(guesses);
  const story = over
    ? strings.guessOver
    : judging
      ? strings.quizJudging
      : judged && next
        ? judged.same
          ? strings.guessSame
          : strings.guessOther(judged.points, textOf(next, settings.traditional))
        : strings.guessTask(
            nameIn(studyNaming(doc.variant), color),
            Math.floor((ply + (first === 'White' ? 0 : 1)) / 2) + 1,
          );
  const tone = judged ? (judged.points >= 80 ? ' good' : judged.points < 35 ? ' bad' : '') : '';
  return (
    <div
      className="trial-page study-guess"
      data-guess={over ? 'over' : judged ? 'judged' : mine && fresh ? 'asked' : 'waiting'}
      data-guess-ply={ply}
      data-guesses={guesses.length}
    >
      <div className="trial-stage">
        <StudyBoard
          settings={settings}
          position={position}
          flights={flights}
          bottom={color}
          interactive={fresh && mine && !over && !judged && !judging}
          onMove={(mv) => void guess(mv)}
          hint={judged && next ? next.mv : null}
        />
      </div>
      <aside className="trial-side">
        <StudyHead title={`${strings.gameGuess}: ${doc.name}`} onBack={onBack} />
        <div className={`puzzle-task${tone}`} role="status">
          <p className="puzzle-story">{story}</p>
          {score !== null && (
            <p className="hint">
              {strings.guessTally(score, guesses.filter((entry) => entry.same).length, guesses.length)}
            </p>
          )}
        </div>
        {judged?.tried && judged.tried.verdict !== 'best' && (
          <p className="notice">
            {strings.quizBest(
              judged.tried.best.moves.map((mv) => textOf(mv, settings.traditional)).join(' '),
              scoreText(color === 'White' ? judged.tried.best.score : -judged.tried.best.score),
            )}
          </p>
        )}
        {judged?.tried && judged.points < 80 && (
          <p className="notice">{whyText(judged.tried, color, settings.traditional)}</p>
        )}
        {(problem ?? error) && (
          <p className="error" role="alert">
            {problem ?? error}
          </p>
        )}
        {!over && (
          <div className="builder-tools">
            <button
              type="button"
              className={judged ? 'primary' : ''}
              data-guess-next=""
              disabled={!judged && (!mine || judging || !fresh)}
              onClick={goOn}
            >
              {judged ? strings.guessGo : strings.guessSkip}
            </button>
          </div>
        )}
        <p className="study-line">
          {line
            .slice(0, ply)
            .map((index) => textOf(nodes[index].mv, settings.traditional))
            .join(' ')}
        </p>
      </aside>
    </div>
  );
}
