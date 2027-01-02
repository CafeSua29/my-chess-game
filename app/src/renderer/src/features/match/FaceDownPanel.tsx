import type { Color, HandPiece, PlayerView, VariantInfo } from '../../../../shared/protocol/index';
import { colorName, mayLieUnder, underNames } from '../../shared/lib/logic';
import { PieceIcon } from '../../shared/board/PieceIcon';
import { strings } from '../../shared/i18n/strings';

/** Some pieces of one side, with how many there are of each. */
function Pieces({
  info,
  color,
  pieces,
  label,
}: {
  info: VariantInfo;
  color: Color;
  pieces: readonly HandPiece[];
  label: string;
}) {
  return (
    <span
      className="facedown-pieces"
      role="img"
      aria-label={`${label}: ${underNames(info, pieces)}`}
      title={underNames(info, pieces)}
    >
      {pieces.map(({ kind, count }) => (
        <span key={kind} className="hand-piece" data-held={kind}>
          <PieceIcon info={info} kind={kind} color={color} />
          {count > 1 && <span className="hand-count">{count}</span>}
        </span>
      ))}
    </span>
  );
}

/**
 * What the player knows of the pieces that lie face down (roadmap 44): what is left to turn up of
 * every side, and what they took face down themselves, which its owner is not told.
 */
export function FaceDownPanel({ info, view }: { info: VariantInfo; view: PlayerView }) {
  if (!view.facedown) return null;
  const left = view.facedown.pools
    .map(({ color }) => ({ color, pieces: mayLieUnder(view, color) }))
    .filter(({ pieces }) => pieces.length > 0);
  const { taken } = view.facedown;
  if (left.length === 0 && taken.length === 0) return null;
  return (
    <section className="facedown-panel" data-facedown-panel="">
      {left.map(({ color, pieces }) => (
        <div key={color} className="facedown-row" data-under={color}>
          <span className="facedown-label">{strings.facedownLeft(colorName(color))}</span>
          <Pieces info={info} color={color} pieces={pieces} label={strings.facedownLeft(colorName(color))} />
        </div>
      ))}
      {taken.map(({ color, pieces }) => (
        <div key={color} className="facedown-row taken" data-taken-down={color}>
          <span className="facedown-label" title={strings.facedownTakenTitle}>
            {strings.facedownTaken(colorName(color))}
          </span>
          <Pieces info={info} color={color} pieces={pieces} label={strings.facedownTaken(colorName(color))} />
        </div>
      ))}
    </section>
  );
}
