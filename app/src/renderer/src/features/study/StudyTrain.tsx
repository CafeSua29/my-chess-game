// Training with an opening book (roadmap 47): the machine answers with the moves of the book, and says
// so at once when the player leaves it.
import { useEffect, useRef, useState } from 'react';
import type { Color, Move } from '../../../../shared/protocol/index';
import { moveName, nameIn } from '../../shared/lib/logic';
import type { Settings } from '../../shared/lib/settings';
import { playSound } from '../../shared/lib/sound';
import { strings } from '../../shared/i18n/strings';
import {
  type StudyDoc,
  answerCard,
  bookReply,
  childrenOf,
  dayNumber,
  newBranches,
  pathTo,
  sideAfter,
  studyAt,
  studyNaming,
  textOf,
  trainMove,
} from '../../shared/lib/study';
import { StudyBoard, StudyHead, usePosition } from './StudyBoard';
import { WhyWrong } from '../club/WhyWrong';

/** How long the machine waits before it answers, in milliseconds. */
const ANSWER_MS = 450;

interface StudyTrainProps {
  doc: StudyDoc;
  color: Color;
  /** The move training begins after; the start by default. */
  from?: number | null;
  settings: Settings;
  /** Keeps what was learned of the book (roadmap 49). */
  onChange: (doc: StudyDoc) => void;
  onBack: () => void;
}

export function StudyTrain({ doc, color, from = null, settings, onChange, onBack }: StudyTrainProps) {
  const { nodes } = doc;
  const [at, setAt] = useState<number | null>(from);
  const [said, setSaid] = useState<'none' | 'right' | 'left' | 'shown'>('none');
  /** The last move that was not in the book. */
  const [wrong, setWrong] = useState<Move | null>(null);
  const [tally, setTally] = useState({ right: 0, wrong: 0 });
  const { position, fresh, flights, error } = usePosition(studyAt(doc, at));
  const children = childrenOf(nodes, at);
  const over = children.length === 0;
  const mine = position !== null && fresh && position.study.view.to_move === color;
  const wanted = children.map((index) => textOf(nodes[index].mv, settings.traditional)).join(', ');

  // The other side's move.
  const answers = fresh && position !== null && !mine && !over;
  const latest = useRef({ doc, at, color });
  latest.current = { doc, at, color };
  useEffect(() => {
    if (!answers) return undefined;
    const timer = setTimeout(() => {
      const { doc, at, color } = latest.current;
      const reply = bookReply(doc.nodes, at, Math.random(), newBranches(doc.nodes, sideAfter(doc, null) === color));
      if (reply !== null) setAt(reply);
    }, ANSWER_MS);
    return () => clearTimeout(timer);
  }, [answers, at]);

  const play = (mv: Move): void => {
    const judged = trainMove(nodes, at, mv);
    // One mistake counts once, however often the player tries.
    if (judged.inBook ? said !== 'left' && said !== 'shown' : said !== 'left') {
      onChange({
        ...doc,
        nodes: answerCard(nodes, at, judged.inBook ? judged.at : null, dayNumber(Date.now())),
        updated: Date.now(),
      });
    }
    if (judged.inBook) {
      setTally((before) => ({ ...before, right: before.right + 1 }));
      setSaid('right');
      setAt(judged.at);
      return;
    }
    if (settings.sound) playSound('lowtime');
    setTally((before) => ({ ...before, wrong: before.wrong + 1 }));
    setSaid('left');
    setWrong(mv);
  };
  /** Having to look is not knowing it. */
  const show = (): void => {
    if (said !== 'left')
      onChange({ ...doc, nodes: answerCard(nodes, at, null, dayNumber(Date.now())), updated: Date.now() });
    setSaid('shown');
  };
  const again = (): void => {
    setAt(from);
    setSaid('none');
  };
  const note = at === null ? doc.comment : nodes[at]?.comment;
  const story = over
    ? at === from
      ? strings.trainEmpty
      : strings.trainEnd
    : said === 'left'
      ? strings.trainLeft
      : said === 'shown'
        ? strings.trainWanted(wanted)
        : said === 'right'
          ? strings.trainRight
          : strings.trainYou(nameIn(studyNaming(doc.variant), color));
  const tone = said === 'left' ? ' bad' : said === 'right' || over ? ' good' : '';
  const first = childrenOf(nodes, at)[0];
  return (
    <div
      className="trial-page study-train"
      data-train={over ? 'over' : said}
      data-train-depth={pathTo(nodes, at).length}
    >
      <div className="trial-stage">
        <StudyBoard
          settings={settings}
          position={position}
          flights={flights}
          bottom={color}
          interactive={mine && !over}
          onMove={play}
          hint={said === 'shown' && first !== undefined ? nodes[first].mv.mv : null}
        />
      </div>
      <aside className="trial-side">
        <StudyHead title={strings.trainTitle(doc.name)} onBack={onBack} />
        <div className={`puzzle-task${tone}`} role="status">
          <p className="puzzle-story">{story}</p>
          <p className="hint">{strings.trainTally(tally.right, tally.wrong)}</p>
        </div>
        {error && (
          <p className="error" role="alert">
            {error}
          </p>
        )}
        {note && <p className="study-said">{note}</p>}
        <p className="study-line">
          {pathTo(nodes, at)
            .map((index) => textOf(nodes[index].mv, settings.traditional))
            .join(' ')}
        </p>
        <div className="builder-tools">
          {!over && wrong && (said === 'left' || said === 'shown') && (
            <WhyWrong
              key={moveName(wrong)}
              request={{ type: 'StudyTry', at: studyAt(doc, at), mv: wrong }}
              color={color}
              traditional={settings.traditional}
            />
          )}
          {!over && (
            <button type="button" data-train-show="" disabled={!mine || said === 'shown'} onClick={show}>
              {strings.trainShow}
            </button>
          )}
          <button type="button" className={over ? 'primary' : ''} data-train-again="" onClick={again}>
            {strings.trainAgain}
          </button>
        </div>
      </aside>
    </div>
  );
}
