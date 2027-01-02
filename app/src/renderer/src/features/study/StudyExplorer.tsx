// A tree of moves on a board (roadmap 47): an opening book, a named opening or a game. Moves are added
// by playing them, noted and judged by the engine.
import { type ReactNode, useEffect, useMemo, useRef, useState } from 'react';
import type { Color, Move, OpeningInfo, StudyLine, WrittenMove } from '../../../../shared/protocol/index';
import { ScoreGraph } from '../match/GameReview';
import { moveName, nameIn, scoreText } from '../../shared/lib/logic';
import type { Settings } from '../../shared/lib/settings';
import { language, strings } from '../../shared/i18n/strings';
import {
  MARKS,
  type StudyDoc,
  type TreeLine,
  addLine,
  addMove,
  changeNode,
  childWith,
  childrenOf,
  lineThrough,
  namedOpening,
  pathTo,
  promote,
  removeBranch,
  studyAt,
  studyNaming,
  textOf,
  treeLines,
} from '../../shared/lib/study';
import { StudyBoard, StudyHead, StudyIcon, keyOf, positionOf, usePosition } from './StudyBoard';
import { StudyExport } from './StudyExport';
import { ask } from '../../shared/lib/transport';

/** Lines asked for at once (`MAX_LINES` in crates/host/src/study.rs). */
const LINES = 5;
/** How long a position has to stay before the engine is asked about it, in milliseconds. */
const SETTLE_MS = 220;

interface Told {
  lines: StudyLine[];
  by: string;
}

const NO_LINES: Told = { lines: [], by: '' };
const told = new Map<string, Told>();

/** The best moves of the position `key`, from the engine of the host. */
async function linesOf(key: string, at: ReturnType<typeof studyAt>, count: number): Promise<Told | string> {
  const kept = told.get(`${count} ${key}`);
  if (kept) return kept;
  const res = await ask({ type: 'StudyLines', at, count });
  if (res.type !== 'Lines') return res.type === 'Error' ? res.message : strings.errorUnexpectedReply;
  const answer: Told = { lines: res.lines, by: res.by };
  // An engine installed later says more than our own search.
  if (res.by === 'alphabeta') return answer;
  told.set(`${count} ${key}`, answer);
  if (told.size > 300) {
    const [oldest] = told.keys();
    told.delete(oldest);
  }
  return answer;
}

/** What a line is worth: for the side to move, or for White with `mover`. */
function lineText(line: StudyLine, mover: Color): string {
  return line.mate !== undefined
    ? strings.engineMate(line.mate)
    : scoreText(mover === 'White' ? line.score : -line.score);
}

export interface ExplorerProps {
  doc: StudyDoc;
  onChange: (doc: StudyDoc) => void;
  onBack: () => void;
  settings: Settings;
  openings: readonly OpeningInfo[];
  /** The move the board starts at; the start by default. */
  startAt?: number | null;
  bottom?: Color;
  /** Under the name: what the book or the game is about. */
  about?: ReactNode;
  /** What else can be done with it; they are told where the board is. */
  actions: (at: number | null, bottom: Color) => ReactNode;
  onNotice: (text: string) => void;
}

export function StudyExplorer({
  doc,
  onChange,
  onBack,
  settings,
  openings,
  startAt = null,
  bottom: startBottom = 'White',
  about,
  actions,
  onNotice,
}: ExplorerProps) {
  const [picked, setAt] = useState<number | null>(startAt);
  const [bottom, setBottom] = useState<Color>(startBottom);
  const [engineOn, setEngineOn] = useState(false);
  const [best, setBest] = useState<(Told & { key: string }) | null>(null);
  const [scoring, setScoring] = useState<{ done: number; total: number } | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const { nodes } = doc;
  const at = picked !== null && picked < nodes.length ? picked : null;
  const here = studyAt(doc, at);
  const key = keyOf(here);
  const { position, fresh, flights, error } = usePosition(here);
  const latest = useRef({ doc, onChange });
  latest.current = { doc, onChange };
  /** Changes the tree as it is by now: an answer of the engine may come late. */
  const change = (next: (doc: StudyDoc) => StudyDoc): void => {
    const changed = { ...next(latest.current.doc), updated: Date.now() };
    latest.current.doc = changed;
    latest.current.onChange(changed);
  };

  const through = useMemo(() => lineThrough(nodes, at), [nodes, at]);
  const depth = at === null ? 0 : through.indexOf(at) + 1;
  const current = at === null ? undefined : nodes[at];
  const named = doc.fen
    ? null
    : namedOpening(
        openings,
        doc.variant,
        through.slice(0, depth).map((index) => nodes[index].mv),
        language(),
      );
  const first: Color = (doc.fen?.split(/\s+/)[1] ?? 'w') === 'b' ? 'Black' : 'White';
  const mover = position?.study.view.to_move ?? first;
  const lines = best?.key === key ? best : null;

  const go = (next: number | null): void => {
    setProblem(null);
    setAt(next);
  };
  const back = (): void => {
    if (at !== null) go(nodes[at].parent ?? null);
  };
  const forward = (): void => {
    const [next] = childrenOf(nodes, at);
    if (next !== undefined) go(next);
  };

  const play = async (mv: Move): Promise<void> => {
    const existing = childWith(nodes, at, mv);
    if (existing !== undefined) {
      go(existing);
      return;
    }
    // The host says how the move is written.
    const after = await positionOf({ ...here, moves: [...(here.moves ?? []), mv] });
    if (typeof after === 'string') {
      setProblem(after);
      return;
    }
    const written = after.study.moves[after.study.moves.length - 1];
    let place = 0;
    change((before) => {
      const added = addMove(before.nodes, at, written);
      place = added.at;
      return { ...before, nodes: added.nodes };
    });
    go(place);
  };
  const addAll = (line: readonly WrittenMove[]): void =>
    change((before) => ({ ...before, nodes: addLine(before.nodes, at, line).nodes }));

  /** Writes down what the engine thinks of the position after a move. */
  const note = (index: number | null, line: StudyLine | undefined, side: Color): void => {
    if (index === null || !line) return;
    const score = side === 'White' ? line.score : -line.score;
    if (latest.current.doc.nodes[index]?.score !== score)
      change((before) => ({ ...before, nodes: changeNode(before.nodes, index, { score }) }));
  };

  useEffect(() => {
    if (!engineOn || !fresh || best?.key === key) return undefined;
    let gone = false;
    const timer = setTimeout(() => {
      void linesOf(key, here, LINES).then((answer) => {
        if (gone) return;
        setBest({ key, ...(typeof answer === 'string' ? NO_LINES : answer) });
        if (typeof answer === 'string') setProblem(answer);
        else note(at, answer.lines[0], mover);
      });
    }, SETTLE_MS);
    return () => {
      gone = true;
      clearTimeout(timer);
    };
    // The rest is what `key` stands for.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [engineOn, fresh, key, best]);

  // Judging the whole line, a position a request, until it is done or stopped.
  const run = useRef(0);
  useEffect(
    () => () => {
      run.current += 1;
    },
    [],
  );
  const scoreLine = async (): Promise<void> => {
    run.current += 1;
    const mine = run.current;
    const line = through.filter((index) => nodes[index].score === undefined);
    setProblem(null);
    for (const [done, index] of line.entries()) {
      setScoring({ done, total: line.length });
      const point = studyAt(latest.current.doc, index);
      const place = await positionOf(point);
      if (mine !== run.current) return;
      if (typeof place === 'string') {
        setProblem(place);
        break;
      }
      const { outcome, to_move: side } = place.study.view;
      const answer = outcome ? NO_LINES : await linesOf(keyOf(point), point, 1);
      if (mine !== run.current) return;
      if (typeof answer === 'string') {
        setProblem(answer);
        break;
      }
      // The game is over there: as good as won for whoever won it.
      const last: StudyLine | undefined = outcome
        ? { moves: [], depth: 0, score: outcome.type === 'Draw' ? 0 : outcome.winner === side ? 10_000 : -10_000 }
        : answer.lines[0];
      note(index, last, side);
    }
    setScoring(null);
  };
  const stopScoring = (): void => {
    run.current += 1;
    setScoring(null);
  };

  const keys = useRef<(event: KeyboardEvent) => void>(() => {});
  keys.current = (event) => {
    if (event.defaultPrevented || event.ctrlKey || event.metaKey || event.altKey) return;
    if ((event.target as HTMLElement | null)?.closest('input, select, textarea')) return;
    if (event.key === 'ArrowLeft') back();
    else if (event.key === 'ArrowRight') forward();
    else if (event.key === 'Home') go(null);
    else if (event.key === 'End') go(through[through.length - 1] ?? null);
    else if (event.key === 'f' || event.key === 'F') setBottom((side) => (side === 'White' ? 'Black' : 'White'));
    else return;
    event.preventDefault();
  };
  useEffect(() => {
    const listener = (event: KeyboardEvent): void => keys.current(event);
    window.addEventListener('keydown', listener);
    return () => window.removeEventListener('keydown', listener);
  }, []);

  const points = through.flatMap((index, place) => {
    const { score } = nodes[index];
    return score === undefined ? [] : [{ turn: place + 1, score }];
  });
  const bestMove = lines?.lines[0]?.moves[0]?.mv ?? null;
  const steps: ['first' | 'previous' | 'next' | 'last', string, () => void, boolean][] = [
    ['first', strings.studyFirst, () => go(null), at === null],
    ['previous', strings.studyPrevious, back, at === null],
    ['next', strings.studyNext, forward, depth === through.length],
    ['last', strings.studyLast, () => go(through[through.length - 1] ?? null), depth === through.length],
  ];
  return (
    <div className="trial-page study-explorer" data-study-at={at ?? 'start'} data-study-depth={depth}>
      <div className="trial-stage">
        <StudyBoard
          settings={settings}
          position={position}
          flights={flights}
          bottom={bottom}
          interactive={fresh}
          onMove={(mv) => void play(mv)}
          hint={engineOn ? bestMove : null}
        />
      </div>
      <aside className="trial-side">
        <StudyHead title={doc.kind === 'book' ? strings.bookTree : strings.studyGames} onBack={onBack} />
        <input
          className="study-name"
          name="study-name"
          aria-label={strings.bookName}
          value={doc.name}
          maxLength={200}
          onChange={(event) => {
            const name = event.target.value;
            change((before) => ({ ...before, name }));
          }}
        />
        {about}
        <div className="review-bar">
          {steps.map(([id, label, act, disabled]) => (
            <button
              key={id}
              type="button"
              data-study-step={id}
              title={label}
              aria-label={label}
              disabled={disabled}
              onClick={act}
            >
              <StudyIcon id={id} />
            </button>
          ))}
          <button
            type="button"
            className="flip-board"
            title={strings.studyFlip}
            aria-label={strings.studyFlip}
            onClick={() => setBottom(bottom === 'White' ? 'Black' : 'White')}
          >
            <StudyIcon id="flip" />
          </button>
        </div>
        {named && (
          <p className="opening-name" data-opening={named.opening.id}>
            {strings.opening}: {named.name}
          </p>
        )}
        {(problem ?? error) && (
          <p className="error" role="alert">
            {problem ?? error}
          </p>
        )}
        <Tree nodes={nodes} at={at} first={first} traditional={settings.traditional} onPick={go} />
        <div className="study-engine">
          <label className="toggle" data-study-engine={engineOn ? 'on' : 'off'}>
            <input type="checkbox" checked={engineOn} onChange={(event) => setEngineOn(event.target.checked)} />
            <span className="toggle-text">
              <span>{strings.engineTop}</span>
              <span className="hint">{strings.engineTopHint}</span>
            </span>
          </label>
          {engineOn && !lines && <p className="meta">{strings.engineThinking}</p>}
          {engineOn && lines && lines.lines.length > 0 && (
            <>
              <ol className="engine-lines" data-engine-by={lines.by}>
                {lines.lines.map((line) => (
                  <li key={moveName(line.moves[0].mv)}>
                    <button type="button" className="engine-move" onClick={() => void play(line.moves[0].mv)}>
                      <strong>{lineText(line, line.mate !== undefined ? 'White' : mover)}</strong>
                      <span>{line.moves.map((mv) => textOf(mv, settings.traditional)).join(' ')}</span>
                    </button>
                    <button
                      type="button"
                      className="ghost engine-add"
                      title={strings.engineAddLine}
                      aria-label={strings.engineAddLine}
                      onClick={() => addAll(line.moves)}
                    >
                      +
                    </button>
                  </li>
                ))}
              </ol>
              <p className="meta">{strings.engineLineDepth(strings.engineName(lines.by), lines.lines[0].depth)}</p>
            </>
          )}
          <ScoreGraph
            points={points}
            last={through.length}
            current={depth}
            label={strings.scoreChart(nameIn(studyNaming(doc.variant), 'White'))}
            tip={(point) =>
              strings.reviewGraphPoint(
                point.turn,
                textOf(nodes[through[point.turn - 1]].mv, settings.traditional),
                scoreText(point.score),
              )
            }
            onPick={(turn) => go(through[turn - 1] ?? null)}
          />
          {scoring ? (
            <button type="button" data-score-line="stop" onClick={stopScoring}>
              {strings.scoreStop} · {strings.scoreProgress(scoring.done, scoring.total)}
            </button>
          ) : (
            through.some((index) => nodes[index].score === undefined) && (
              <button type="button" data-score-line="start" onClick={() => void scoreLine()}>
                {strings.scoreLine}
              </button>
            )
          )}
        </div>
        <div className="study-notes">
          {current && at !== null && (
            <div className="study-marks" role="radiogroup" aria-label={strings.bookMark}>
              {MARKS.map((mark) => (
                <button
                  key={mark}
                  type="button"
                  role="radio"
                  aria-checked={current.mark === mark}
                  aria-label={strings.bookMarkName(mark)}
                  title={strings.bookMarkName(mark)}
                  className={`worth worth-${MARKS.indexOf(mark)}${current.mark === mark ? ' active' : ''}`}
                  data-mark={mark}
                  onClick={() =>
                    change((before) => ({
                      ...before,
                      nodes: changeNode(before.nodes, at, { mark: current.mark === mark ? undefined : mark }),
                    }))
                  }
                >
                  {mark}
                </button>
              ))}
            </div>
          )}
          <label className="field">
            <span>
              {current ? `${strings.bookNote}: ${textOf(current.mv, settings.traditional)}` : strings.bookNoteStart}
            </span>
            <textarea
              name="study-note"
              rows={3}
              maxLength={5000}
              value={(current ? current.comment : doc.comment) ?? ''}
              placeholder={strings.bookNotePlaceholder}
              onChange={(event) => {
                const comment = event.target.value;
                change((before) =>
                  at === null
                    ? { ...before, comment: comment || undefined }
                    : { ...before, nodes: changeNode(before.nodes, at, { comment }) },
                );
              }}
            />
          </label>
          {current && at !== null && (
            <div className="builder-tools">
              <button
                type="button"
                data-study-promote=""
                disabled={childrenOf(nodes, current.parent ?? null)[0] === at}
                onClick={() => {
                  const moved = promote(nodes, at);
                  change((before) => ({ ...before, nodes: moved.nodes }));
                  go(moved.at);
                }}
              >
                {strings.bookPromote}
              </button>
              <button
                type="button"
                data-study-remove=""
                onClick={() => {
                  change((before) => ({ ...before, nodes: removeBranch(before.nodes, at) }));
                  go(current.parent ?? null);
                }}
              >
                {strings.bookRemove}
              </button>
            </div>
          )}
        </div>
        <div className="study-actions">
          {actions(at, bottom)}
          <StudyExport doc={doc} blackFirst={first === 'Black'} settings={settings} onNotice={onNotice} />
        </div>
      </aside>
    </div>
  );
}

/** The moves with their variations, as in a book. */
function Tree({
  nodes,
  at,
  first,
  traditional,
  onPick,
}: {
  nodes: StudyDoc['nodes'];
  at: number | null;
  first: Color;
  traditional: boolean;
  onPick: (at: number) => void;
}) {
  const box = useRef<HTMLDivElement>(null);
  const lines = useMemo(() => treeLines(nodes), [nodes]);
  useEffect(() => {
    box.current?.querySelector('.current')?.scrollIntoView({ block: 'nearest' });
  }, [at, nodes]);
  if (lines.length === 0) return <p className="hint">{strings.bookNoMoves}</p>;
  const begin = first === 'White' ? 0 : 1;
  const run = (list: readonly TreeLine[], ply: number): ReactNode[] => {
    const out: ReactNode[] = [];
    let place = ply;
    // A number stands before every move of the first side, and before the other's where the text was broken.
    let numbered = true;
    list.forEach((line, piece) => {
      for (const index of line.nodes) {
        const node = nodes[index];
        const turn = place + begin;
        out.push(
          <span key={index} className="tree-move">
            {(numbered || turn % 2 === 0) && (
              <span className="move-number">{turn % 2 === 0 ? `${turn / 2 + 1}.` : `${(turn + 1) / 2}…`}</span>
            )}
            <button
              type="button"
              className={`move${index === at ? ' current' : ''}${node.mark ? ` worth-${MARKS.indexOf(node.mark as (typeof MARKS)[number])}` : ''}`}
              data-study-move={index}
              onClick={() => onPick(index)}
            >
              {textOf(node.mv, traditional)}
              {node.mark}
            </button>
            {node.comment && <span className="tree-note">{node.comment}</span>}
          </span>,
        );
        numbered = node.comment !== undefined;
        place += 1;
      }
      line.variations.forEach((variation, index) => {
        out.push(
          <div key={`${piece}-${index}`} className="tree-variation">
            {run(variation.variations, place - 1)}
          </div>,
        );
        numbered = true;
      });
    });
    return out;
  };
  return (
    <div
      ref={box}
      className="study-tree"
      data-study-moves={nodes.length}
      data-study-main={lineThrough(nodes, null).length}
    >
      {run(lines, 0)}
    </div>
  );
}

/** The path to a move as the host takes it, for training or playing on from there. */
export function lineTo(doc: StudyDoc, at: number | null): WrittenMove[] {
  return pathTo(doc.nodes, at).map((index) => doc.nodes[index].mv);
}
