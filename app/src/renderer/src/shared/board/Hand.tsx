import type { PointerEvent as ReactPointerEvent } from 'react';
import type { Color, HandPiece, VariantInfo } from '../../../../shared/protocol/index';
import { colorName } from '../lib/logic';
import { PieceIcon } from './PieceIcon';
import { localName, strings } from '../i18n/strings';

interface HandProps {
  info: VariantInfo;
  color: Color;
  /** What this side may drop; null when the player is not told. */
  pieces: readonly HandPiece[] | null;
  /** Kinds the player may drop right now: their pieces are buttons. */
  droppable?: readonly string[];
  /** The kind picked up to be dropped. */
  held?: string | null;
  /** A press on a piece: picks it up, and may become a drag to the board. */
  onHold?: (kind: string, event: ReactPointerEvent<HTMLButtonElement>) => void;
  /** Enter or space on a piece: picks it up or puts it back. */
  onToggle?: (kind: string) => void;
  onHover?: (kind: string) => void;
}

/** The pieces a side holds in hand, on its player bar (roadmap 22). */
export function Hand({ info, color, pieces, droppable = [], held, onHold, onToggle, onHover }: HandProps) {
  if (pieces === null) {
    return (
      <span className="hand hand-hidden" data-hand={color} title={strings.handHiddenTitle}>
        {strings.handHidden}
      </span>
    );
  }
  return (
    <span className="hand" role="group" data-hand={color} aria-label={strings.handLabel(colorName(color))}>
      {pieces.length === 0 && <span className="hand-empty">{strings.handEmpty}</span>}
      {pieces.map(({ kind, count }) => {
        const entry = info.pieces.find((piece) => piece.id === kind);
        const name = entry ? localName(entry) : kind;
        const usable = droppable.includes(kind);
        const content = (
          <>
            <PieceIcon info={info} kind={kind} color={color} />
            {count > 1 && <span className="hand-count">{count}</span>}
          </>
        );
        if (!usable) {
          return (
            <span
              key={kind}
              className="hand-piece"
              data-held={kind}
              title={strings.handPiece(name, count)}
              aria-label={strings.handPiece(name, count)}
              onPointerEnter={() => onHover?.(kind)}
            >
              {content}
            </span>
          );
        }
        return (
          <button
            key={kind}
            type="button"
            className={`hand-piece usable${held === kind ? ' held' : ''}`}
            data-held={kind}
            aria-pressed={held === kind}
            title={strings.handPieceDrop(name, count)}
            aria-label={strings.handPieceDrop(name, count)}
            onPointerEnter={() => onHover?.(kind)}
            onPointerDown={(event) => onHold?.(kind, event)}
            onClick={(event) => {
              // Mouse and touch are handled on pointer down; a click without a pointer is the keyboard.
              if (event.detail === 0) onToggle?.(kind);
            }}
          >
            {content}
          </button>
        );
      })}
    </span>
  );
}
