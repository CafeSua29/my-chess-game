import { type MouseEvent, useState } from 'react';
import type { Color, MoveRecord, TurnAnalysis } from '../../../../shared/protocol/index';
import { colorName, recordText, scoreText } from '../../shared/lib/logic';
import { colorClass } from '../../shared/board/pieces';
import {
  PHASES,
  RARE_KINDS,
  REVIEW_KINDS,
  type ReviewKind,
  advantage,
  keyTurn,
  reviewSides,
  standings,
  winChance,
} from './review';
import { strings } from '../../shared/i18n/strings';

const LABELS: Record<ReviewKind, () => string> = {
  brilliant: () => strings.reviewBrilliant,
  great: () => strings.reviewGreat,
  miss: () => strings.reviewMiss,
  book: () => strings.reviewBook,
  best: () => strings.reviewBest,
  good: () => strings.reviewGood,
  inaccuracy: () => strings.reviewInaccuracy,
  mistake: () => strings.reviewMistake,
  blunder: () => strings.reviewBlunder,
};

interface GameReviewProps {
  turns: readonly TurnAnalysis[];
  moves: readonly MoveRecord[];
  /** How many turns followed a known opening. */
  book: number;
  /** The turn on the board. */
  current: number;
  nameOf: (color: Color) => string;
  /** More than two play: a line for each instead of White against Black. */
  many: boolean;
  /** Moves of xiangqi as they are written in Vietnam. */
  traditional?: boolean;
  onPick: (turn: number) => void;
}

/** How a finished game went (roadmap 28): who was ahead when, how accurate each side was, and the
 * moves of each kind. */
export function GameReview({
  turns,
  moves,
  book,
  current,
  nameOf,
  many,
  traditional = false,
  onPick,
}: GameReviewProps) {
  const sides = reviewSides(turns, book);
  if (sides.length === 0) return null;
  const listed = (kind: ReviewKind): boolean =>
    kind === 'book' ? book > 0 : !RARE_KINDS.has(kind) || sides.some((side) => side.counts[kind] > 0);
  const keys = { back: keyTurn(turns, book, current, false), on: keyTurn(turns, book, current, true) };
  return (
    <div className="review-summary">
      <AdvantageGraph
        turns={turns}
        moves={moves}
        current={current}
        many={many}
        traditional={traditional}
        onPick={onPick}
      />
      <div className="review-keys">
        <button
          type="button"
          className="ghost review-key-back"
          disabled={keys.back === null}
          onClick={() => keys.back !== null && onPick(keys.back)}
        >
          ◀ {strings.reviewKeyBack}
        </button>
        <button
          type="button"
          className="ghost review-key-on"
          disabled={keys.on === null}
          onClick={() => keys.on !== null && onPick(keys.on)}
        >
          {strings.reviewKeyOn} ▶
        </button>
      </div>
      <table className="review-table">
        <thead>
          <tr>
            <td />
            {sides.map((side) => (
              <th key={side.color} scope="col">
                <span className={`color-chip ${colorClass(side.color)}`} aria-hidden="true" /> {nameOf(side.color)}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          <tr className="review-accuracy">
            <th scope="row">{strings.reviewAccuracy}</th>
            {sides.map((side) => (
              <td key={side.color} data-accuracy={side.color}>
                {side.accuracy === null ? '–' : side.accuracy.toFixed(1)}
              </td>
            ))}
          </tr>
          {PHASES.filter((phase) => sides.some((side) => side.phases[phase] !== null)).map((phase) => (
            <tr key={phase} className="review-phase" data-phase={phase}>
              <th scope="row">{strings.reviewPhases[phase]}</th>
              {sides.map((side) => (
                <td key={side.color}>{side.phases[phase]?.toFixed(1) ?? '–'}</td>
              ))}
            </tr>
          ))}
          {REVIEW_KINDS.filter(listed).map((kind) => (
            <tr key={kind} className={`review-${kind}`}>
              <th scope="row">
                <span className="review-mark" aria-hidden="true" /> {LABELS[kind]()}
              </th>
              {sides.map((side) => (
                <td key={side.color}>{side.counts[kind]}</td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

const GRAPH = { width: 360, height: 90 };

interface GraphPoint {
  turn: number;
  /** For White, in centipawns. */
  score: number;
}

interface ScoreGraphProps {
  /** White's scores, or with `lines` every point of them; by turn. */
  points: readonly GraphPoint[];
  /** A line for each of several players instead of White's chances. */
  lines?: readonly { color: Color; points: readonly GraphPoint[] }[];
  /** The number of turns there are. */
  last: number;
  current: number;
  label: string;
  /** What is said about the point under the pointer. */
  tip: (point: GraphPoint) => string;
  onPick: (turn: number) => void;
}

/** White's chance to win after every turn, filled from below as on the chess sites; or a line for each
 * of several players. */
export function ScoreGraph({ points, lines, last, current, label, tip, onPick }: ScoreGraphProps) {
  const [at, setAt] = useState<number | null>(null);
  const x = (turn: number): number => (turn / Math.max(1, last)) * GRAPH.width;
  const y = (score: number): number => GRAPH.height * (1 - winChance(score) / 100);
  if (points.length < 2) return null;
  const area = points.map((point) => `${x(point.turn)},${y(point.score)}`).join(' ');
  const nearest = (event: MouseEvent<SVGSVGElement>): number => {
    const box = event.currentTarget.getBoundingClientRect();
    const turn = ((event.clientX - box.left) / box.width) * Math.max(1, last);
    return points.reduce((best, point) => (Math.abs(point.turn - turn) < Math.abs(best.turn - turn) ? point : best))
      .turn;
  };
  const shown = at === null ? undefined : points.find((point) => point.turn === at);
  return (
    <div className="advantage" data-chart="advantage">
      <svg
        viewBox={`0 0 ${GRAPH.width} ${GRAPH.height}`}
        preserveAspectRatio="none"
        role="img"
        aria-label={label}
        onPointerMove={(event) => setAt(nearest(event))}
        onPointerLeave={() => setAt(null)}
        onClick={(event) => onPick(nearest(event))}
      >
        {!lines && (
          <polygon
            className="advantage-area"
            points={`${x(points[0].turn)},${GRAPH.height} ${area} ${x(points[points.length - 1].turn)},${GRAPH.height}`}
          />
        )}
        <line className="advantage-middle" x1="0" x2={GRAPH.width} y1={GRAPH.height / 2} y2={GRAPH.height / 2} />
        {lines?.map((line) => (
          <polyline
            key={line.color}
            className={`advantage-line ${colorClass(line.color)}`}
            points={line.points.map((point) => `${x(point.turn)},${y(point.score)}`).join(' ')}
          />
        ))}
        <line className="advantage-now" x1={x(current)} x2={x(current)} y1="0" y2={GRAPH.height} />
        {shown && <line className="chart-cross" x1={x(shown.turn)} x2={x(shown.turn)} y1="0" y2={GRAPH.height} />}
      </svg>
      {shown && (
        <span
          className="chart-tip"
          style={{ left: `${Math.max(14, Math.min(86, (x(shown.turn) / GRAPH.width) * 100))}%` }}
        >
          {tip(shown)}
        </span>
      )}
    </div>
  );
}

/** The graph of a judged game. */
function AdvantageGraph({
  turns,
  moves,
  current,
  many,
  traditional = false,
  onPick,
}: Pick<GameReviewProps, 'turns' | 'moves' | 'current' | 'many' | 'traditional' | 'onPick'>) {
  const lines = many ? standings(turns) : undefined;
  return (
    <ScoreGraph
      points={lines ? lines.flatMap((line) => line.points.slice(1)).sort((a, b) => a.turn - b.turn) : advantage(turns)}
      lines={lines}
      last={moves.length}
      current={current}
      label={many ? strings.reviewGraphMany : strings.reviewGraph(colorName('White'))}
      tip={(point) =>
        point.turn === 0
          ? scoreText(point.score)
          : strings.reviewGraphPoint(point.turn, recordText(moves[point.turn - 1], traditional), scoreText(point.score))
      }
      onPick={onPick}
    />
  );
}

/** Who is ahead in the position on the board, as a bar along its side; `bottom` has its part at
 * the bottom. */
export function EvalBar({ score, bottom }: { score: number; bottom: Color }) {
  const white = winChance(score);
  const label = strings.reviewBar(colorName('White'), scoreText(score));
  return (
    <div
      className={`eval-bar${bottom === 'White' ? '' : ' flipped'}`}
      role="img"
      aria-label={label}
      title={label}
      data-eval={score}
    >
      <span className="eval-white" style={{ height: `${white}%` }} />
    </div>
  );
}
