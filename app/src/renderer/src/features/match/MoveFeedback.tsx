// Help of the fourth kind (roadmap 65): after each turn of the player the computer says what it was
// worth, and what was better. It asks the host for the analysis of that one turn, so it only runs where
// the analysis is open: nothing hidden, against bots on this computer.
import { useEffect, useRef, useState } from 'react';
import type { Color, MoveRecord, TurnAnalysis } from '../../../../shared/protocol/index';
import { recordText, turnKind } from '../../shared/lib/logic';
import { ask } from '../../shared/lib/transport';
import { strings } from '../../shared/i18n/strings';

/** The last turn `color` played, 1 for the first of the list; 0 before its first. */
export function lastTurnOf(moves: readonly MoveRecord[], color: Color): number {
  return moves.findLastIndex((record) => record.color === color) + 1;
}

interface MoveFeedbackProps {
  moves: readonly MoveRecord[];
  /** Whose turns are judged. */
  color: Color;
  traditional: boolean;
  /** Takes the turn back; null where that cannot be done now. */
  onTakeback: (() => void) | null;
}

export function MoveFeedback({ moves, color, traditional, onTakeback }: MoveFeedbackProps) {
  const turn = lastTurnOf(moves, color);
  const [judged, setJudged] = useState<TurnAnalysis | null>(null);
  /** The turn last seen: a turn taken back is not judged again. */
  const seen = useRef(turn);
  useEffect(() => {
    const played = turn > seen.current;
    seen.current = turn;
    if (!played) return undefined;
    let stale = false;
    void ask({ type: 'AnalyzeGame', from: turn, count: 1 }).then((res) => {
      if (!stale && res.type === 'Analysis' && res.turns.length > 0) setJudged(res.turns[0]);
    });
    return () => {
      stale = true;
    };
  }, [turn]);
  if (judged?.turn !== turn) return null;
  const kind = turnKind(judged);
  const wrong = judged.verdict === 'mistake' || judged.verdict === 'blunder';
  return (
    <p className="meta move-feedback" data-verdict={judged.verdict} data-mark={judged.mark} data-turn={turn}>
      {strings.feedbackTurn(recordText(moves[turn - 1], traditional), strings.verdictName(kind))}
      {judged.best !== undefined &&
        ` ${strings.feedbackBetter(recordText({ notation: judged.best, traditional: judged.best_traditional }, traditional))}`}
      {wrong && onTakeback && (
        <button type="button" className="feedback-takeback" onClick={onTakeback}>
          {strings.feedbackTakeback}
        </button>
      )}
    </p>
  );
}
