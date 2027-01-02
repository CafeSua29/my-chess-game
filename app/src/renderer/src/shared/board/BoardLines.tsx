import type { Color, Square, VariantInfo } from '../../../../shared/protocol/index';
import { kingdomsLayout, nativeBoard, pointLines, roundLayout } from '../lib/logic';

/** The lines of a xiangqi or janggi board, under the pieces: the stylesheet shows them where the
 * settings ask for the boards the games come from (roadmap 28). */
export function PointLines({ info, bottom }: { info: VariantInfo; bottom: Color }) {
  if (nativeBoard(info) !== 'points') return null;
  const { aspect, lines, river } = pointLines(info, bottom);
  return (
    <svg className="board-lines point-lines" viewBox={`0 0 ${aspect * 100} 100`} aria-hidden="true">
      {river && <rect className="river" x={river.x} y={river.y} width={river.width} height={river.height} />}
      {lines.map((line, index) => (
        <line key={index} className={`line-${line.kind}`} x1={line.x1} y1={line.y1} x2={line.x2} y2={line.y2} />
      ))}
      {river && (
        <>
          <text className="river-name" x={river.x + river.width * 0.27} y={river.y + river.height / 2}>
            楚河
          </text>
          <text className="river-name" x={river.x + river.width * 0.73} y={river.y + river.height / 2}>
            漢界
          </text>
        </>
      )}
    </svg>
  );
}

/** What is drawn besides the cells on a board that is no grid: the lines and the river of the three
 * kingdoms; the middle, the names of the sectors and the rings of a round board. */
export function ShapeLines({
  info,
  bottom,
  hole,
}: {
  info: VariantInfo;
  bottom: Color;
  hole: (square: Square) => boolean;
}) {
  if (info.geometry === 'kingdoms') {
    const { aspect, river, lines } = kingdomsLayout(info, bottom);
    return (
      <svg className="board-lines" viewBox={`0 0 ${aspect * 100} 100`} aria-hidden="true">
        <polygon className="river" points={river} />
        {lines.map((line, index) => (
          <line key={index} className={`line-${line.kind}`} x1={line.x1} y1={line.y1} x2={line.x2} y2={line.y2} />
        ))}
      </svg>
    );
  }
  if (info.geometry !== 'round') return null;
  const { middle, spokes, letters, numbers } = roundLayout(info, bottom);
  return (
    <>
      <svg className="round-frame" viewBox="0 0 100 100" aria-hidden="true">
        {/* The middle of a ring is a hole nobody crosses. */}
        {!hole({ file: 0, rank: info.height - 1 }) && (
          <>
            <circle className="round-middle" cx={50} cy={50} r={middle} />
            {spokes.map((spoke, index) => (
              <line key={index} x1={spoke.x1} y1={spoke.y1} x2={spoke.x2} y2={spoke.y2} />
            ))}
          </>
        )}
        {letters.map((label) => (
          <text key={label.text} x={label.x} y={label.y}>
            {label.text}
          </text>
        ))}
      </svg>
      <svg className="round-frame round-numbers" viewBox="0 0 100 100" aria-hidden="true">
        {numbers.map(
          (label) =>
            !hole(label.square) && (
              <text key={label.text} x={label.x} y={label.y}>
                {label.text}
              </text>
            ),
        )}
      </svg>
    </>
  );
}
