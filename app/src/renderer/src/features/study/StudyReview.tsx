// Going over the moves of the opening books that are due today (roadmap 49): one position after another,
// from every book, until each has been answered right.
import { useEffect, useRef, useState } from 'react';
import type { Color, Move } from '../../../../shared/protocol/index';
import { nameIn } from '../../shared/lib/logic';
import type { Settings } from '../../shared/lib/settings';
import { playSound } from '../../shared/lib/sound';
import { strings } from '../../shared/i18n/strings';
import {
  type StudyDoc,
  answerCard,
  childrenOf,
  dayNumber,
  dueCards,
  pathTo,
  sideAfter,
  studyAt,
  studyNaming,
  textOf,
  trainMove,
} from '../../shared/lib/study';
import { StudyBoard, StudyHead, usePosition } from './StudyBoard';
import { WhyWrong } from '../club/WhyWrong';

/** How long a right answer stays on the board, in milliseconds. */
const NEXT_MS = 650;

interface StudyReviewProps {
  /** The books with something due. */
  docs: readonly StudyDoc[];
  settings: Settings;
  /** Keeps a book with what was learned. */
  onChange: (doc: StudyDoc) => void;
  onBack: () => void;
}

/** A position to answer: a book and the move before it. */
interface Card {
  book: number;
  at: number | null;
}

export function StudyReview({ docs: given, settings, onChange, onBack }: StudyReviewProps) {
  const [docs, setDocs] = useState<readonly StudyDoc[]>(given);
  const [queue, setQueue] = useState<readonly Card[]>(() =>
    given.flatMap((doc, book) => dueCards(doc.nodes, dayNumber(Date.now())).map((at) => ({ book, at }))),
  );
  const [said, setSaid] = useState<{ right: true; at: number } | { right: false; mv: Move } | null>(null);
  const [tally, setTally] = useState({ right: 0, wrong: 0 });
  const total = useRef(queue.length).current;
  const card = queue.at(0);
  const last = useRef<Card>({ book: 0, at: null });
  if (card) last.current = card;
  const { book, at } = last.current;
  const doc = docs[book];
  const { nodes } = doc;
  const here = studyAt(doc, at);
  const { position, fresh, flights, error } = usePosition(said?.right ? studyAt(doc, said.at) : here);
  const color: Color = sideAfter(doc, at);
  const wanted = childrenOf(nodes, at);

  /** The answer is written down at once: whoever leaves in the middle keeps what is done. */
  const mark = (right: number | null): void => {
    const next: StudyDoc = { ...doc, nodes: answerCard(nodes, at, right, dayNumber(Date.now())), updated: Date.now() };
    setDocs(docs.map((entry, index) => (index === book ? next : entry)));
    onChange(next);
  };
  const play = (mv: Move): void => {
    if (!card || said) return;
    const judged = trainMove(nodes, at, mv);
    if (settings.sound && !judged.inBook) playSound('lowtime');
    setTally((before) =>
      judged.inBook ? { ...before, right: before.right + 1 } : { ...before, wrong: before.wrong + 1 },
    );
    mark(judged.inBook ? judged.at : null);
    setSaid(judged.inBook ? { right: true, at: judged.at } : { right: false, mv });
  };
  /** One that was wrong comes again at the end. */
  const goOn = (): void => {
    setQueue(card && said && !said.right ? [...queue.slice(1), card] : queue.slice(1));
    setSaid(null);
  };
  const next = useRef(goOn);
  next.current = goOn;
  const moving = said?.right === true && fresh;
  useEffect(() => {
    if (!moving) return undefined;
    const timer = setTimeout(() => next.current(), NEXT_MS);
    return () => clearTimeout(timer);
  }, [moving]);

  const moves = wanted.map((index) => textOf(nodes[index].mv, settings.traditional)).join(', ');
  const story = !card
    ? strings.recallDone(total)
    : said
      ? said.right
        ? strings.trainRight
        : strings.recallWrong(moves)
      : strings.recallTask(nameIn(studyNaming(doc.variant), color));
  const tone = said && !said.right ? ' bad' : said || !card ? ' good' : '';
  const note = said?.right ? nodes[said.at]?.comment : said ? nodes[wanted[0]]?.comment : undefined;
  return (
    <div
      className="trial-page study-review"
      data-review={!card ? 'over' : said ? (said.right ? 'right' : 'wrong') : 'asked'}
      data-review-left={queue.length}
    >
      <div className="trial-stage">
        <StudyBoard
          settings={settings}
          position={position}
          flights={flights}
          bottom={color}
          interactive={card !== undefined && fresh && !said}
          onMove={play}
          hint={said && !said.right && wanted.length > 0 ? nodes[wanted[0]].mv.mv : null}
        />
      </div>
      <aside className="trial-side">
        <StudyHead title={strings.recallBooksTitle} onBack={onBack} />
        <div className={`puzzle-task${tone}`} role="status">
          <p className="puzzle-story">{story}</p>
          <p className="hint">
            {doc.name} · {strings.recallLeft(queue.length, total)} · {strings.trainTally(tally.right, tally.wrong)}
          </p>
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
        {said && !said.right && (
          <div className="builder-tools">
            <button type="button" className="primary" data-review-next="" onClick={goOn}>
              {strings.recallNext}
            </button>
            <WhyWrong
              request={{ type: 'StudyTry', at: here, mv: said.mv }}
              color={color}
              traditional={settings.traditional}
            />
          </div>
        )}
        {!card && (
          <button type="button" className="primary" onClick={onBack}>
            {strings.studyBack}
          </button>
        )}
      </aside>
    </div>
  );
}
