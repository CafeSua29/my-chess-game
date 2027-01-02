// The board on which the weaker side makes its moves before the game (roadmap 49).
import { useEffect, useMemo, useState } from 'react';
import type { Color, Move } from '../../../../shared/protocol/index';
import { sideName } from '../../shared/lib/logic';
import type { Settings } from '../../shared/lib/settings';
import { strings } from '../../shared/i18n/strings';
import type { StudyVariant } from '../../shared/lib/study';
import { StudyBoard, usePosition } from '../study/StudyBoard';
import { firstFen, oneMore, quietMoves, usualMoves } from './tempo';

interface TempoDialogProps {
  settings: Settings;
  variant: StudyVariant;
  receiver: Color;
  /** How many moves there are to make. */
  count: number;
  seed: number;
  disabled: boolean;
  onDone: (moves: readonly Move[]) => void;
  onClose: () => void;
}

export function TempoDialog({ settings, variant, receiver, count, seed, disabled, onDone, onClose }: TempoDialogProps) {
  /** The moves made, and the position before each and after the last. */
  const [line, setLine] = useState<{ fens: readonly string[]; moves: readonly Move[] }>({ fens: [], moves: [] });
  const [problem, setProblem] = useState<string | null>(null);
  useEffect(() => {
    let gone = false;
    void firstFen(variant, receiver).then((start) => {
      if (gone) return;
      if ('error' in start) setProblem(start.error);
      else setLine({ fens: [start.fen], moves: [] });
    });
    return () => {
      gone = true;
    };
  }, [variant, receiver]);

  const fen = line.fens.at(-1);
  const { position, fresh, flights, error } = usePosition({ variant, ...(fen ? { fen } : {}) });
  const left = count - line.moves.length;
  const shown = useMemo(() => {
    if (!position) return null;
    const { info, study } = position;
    return { ...position, study: { ...study, view: { ...study.view, legal_moves: quietMoves(study.view, info) } } };
  }, [position]);
  const ready = fen !== undefined && fresh && !disabled;

  const play = async (mv: Move): Promise<void> => {
    if (!fen || left === 0) return;
    const next = await oneMore(variant, fen, mv, receiver);
    if (next === 'check') setProblem(strings.tempoCheck);
    else if ('error' in next) setProblem(next.error);
    else {
      setProblem(null);
      setLine((now) => (now.fens.at(-1) === fen ? { fens: [...now.fens, next.fen], moves: [...now.moves, mv] } : now));
    }
  };
  const back = (): void => {
    setProblem(null);
    setLine((now) => ({ fens: now.fens.slice(0, -1), moves: now.moves.slice(0, -1) }));
  };

  return (
    <div className="modal-backdrop">
      <div className="modal tempo-dialog" role="dialog" aria-label={strings.tempoTitle} data-tempo-left={left}>
        <div className="modal-head">
          <h2>{strings.tempoTitle}</h2>
          <button
            type="button"
            className="ghost modal-close"
            title={strings.closeDialog}
            aria-label={strings.closeDialog}
            onClick={onClose}
          >
            ×
          </button>
        </div>
        <p className="hint">{strings.tempoRule}</p>
        <p className="tempo-task" aria-live="polite">
          {position && (left > 0 ? strings.tempoLeft(sideName(position.info, receiver), left) : strings.tempoReady)}
        </p>
        <StudyBoard
          settings={settings}
          position={shown}
          flights={flights}
          bottom={receiver}
          interactive={ready && left > 0}
          onMove={(mv) => void play(mv)}
        />
        {(problem ?? error) && (
          <p className="error" role="alert">
            {problem ?? error}
          </p>
        )}
        <div className="modal-actions">
          <button type="button" className="tempo-back" disabled={!ready || line.moves.length === 0} onClick={back}>
            {strings.tempoBack}
          </button>
          <button
            type="button"
            className="tempo-usual"
            disabled={disabled}
            onClick={() => onDone(usualMoves(variant, receiver, count, seed))}
          >
            {strings.tempoUsual}
          </button>
          <button
            type="button"
            className="primary tempo-start"
            disabled={!ready || left > 0}
            onClick={() => onDone(line.moves)}
          >
            {strings.tempoStart}
          </button>
        </div>
      </div>
    </div>
  );
}
