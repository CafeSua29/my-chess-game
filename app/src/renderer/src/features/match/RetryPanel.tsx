import { colorName } from '../../shared/lib/logic';
import type { Mistake, RetryState } from './retry';
import { strings } from '../../shared/i18n/strings';

/** One mistake of the game to try again on the analysis board (roadmap 45). */
export function RetryPanel({
  mistake,
  at,
  total,
  state,
  neutral,
  onShow,
  onNext,
  onExit,
}: {
  mistake: Mistake;
  /** From 0. */
  at: number;
  total: number;
  state: RetryState;
  /** Nobody in particular is "you". */
  neutral: boolean;
  onShow: () => void;
  onNext: () => void;
  onExit: () => void;
}) {
  const said: Record<RetryState, string> = {
    find: '',
    checking: strings.retryThinking,
    best: strings.retryBest,
    good: strings.retryGood(mistake.bestText),
    wrong: strings.retryWrong,
    shown: strings.retryShown(mistake.bestText),
  };
  const open = state === 'find' || state === 'wrong';
  const last = at + 1 >= total;
  const tone = state === 'best' || state === 'good' ? ' good' : state === 'wrong' ? ' bad' : '';
  return (
    <div className="retry-panel" data-retry={state} data-retry-turn={mistake.turn}>
      <h3>{strings.retryTitle(at + 1, total)}</h3>
      <div className={`puzzle-task${tone}`} role="status">
        <p className="puzzle-story">
          {neutral ? strings.retryTaskOf(colorName(mistake.color), mistake.played) : strings.retryTask(mistake.played)}
        </p>
        {said[state] && <p className="hint">{said[state]}</p>}
      </div>
      <div className="game-actions">
        <button type="button" className="retry-show" disabled={!open} onClick={onShow}>
          {strings.retryShow}
        </button>
        {!last && (
          <button
            type="button"
            className={`retry-next${open ? '' : ' primary'}`}
            disabled={state === 'checking'}
            onClick={onNext}
          >
            {strings.retryNext}
          </button>
        )}
        <button type="button" className={`retry-exit${last && !open ? ' primary' : ''}`} onClick={onExit}>
          {last && !open ? strings.retryDone : strings.retryExit}
        </button>
      </div>
    </div>
  );
}
