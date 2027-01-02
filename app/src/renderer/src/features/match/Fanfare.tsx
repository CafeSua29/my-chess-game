// A word across the board when a king is in check, and confetti for a win (roadmap 65). Both are
// drawn by the stylesheet and fade by themselves; neither takes a click from the board under it.
import type { CSSProperties } from 'react';
import { strings } from '../../shared/i18n/strings';

const PIECES = 40;

interface FanfareProps {
  /** The ply of a position with a check, so that each check is announced once; null without one. */
  check: number | null;
  /** The player has just won. */
  won: boolean;
}

export function Fanfare({ check, won }: FanfareProps) {
  return (
    <>
      {check !== null && (
        <div key={check} className="check-banner" role="status" data-check={check}>
          {strings.checkBanner}
        </div>
      )}
      {won && (
        <div className="confetti" aria-hidden="true">
          {Array.from({ length: PIECES }, (_, index) => (
            // Where a piece falls and how late: spread over the board, no two in step.
            <span
              key={index}
              style={{ '--at': index / PIECES, '--lag': ((index * 17) % PIECES) / PIECES } as CSSProperties}
            />
          ))}
        </div>
      )}
    </>
  );
}
