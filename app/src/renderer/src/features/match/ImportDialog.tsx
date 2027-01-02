import { useState } from 'react';
import type { Color } from '../../../../shared/protocol/index';
import { looksLikeFen, nameIn } from '../../shared/lib/logic';
import { strings } from '../../shared/i18n/strings';

interface ImportDialogProps {
  /** The bot and level the game will be played against, in words. */
  opponent: { bot: string; level: string };
  disabled: boolean;
  /** Why the host could not open the text, in its words. */
  error: string | null;
  onImport: (text: string, human: Color | null) => void;
  onClose: () => void;
}

/** Opening a game from a PGN or a FEN (roadmap 17): the host reads it and plays it out. */
export function ImportDialog({ opponent, disabled, error, onImport, onClose }: ImportDialogProps) {
  const [text, setText] = useState('');
  const [side, setSide] = useState<'auto' | Color>('auto');
  const filled = text.trim() !== '';
  const sides: ['auto' | Color, string][] = [
    ['auto', strings.importSideToMove],
    ['White', strings.importFirst],
    ['Black', nameIn('colors', 'Black')],
  ];
  return (
    <div
      className="modal-backdrop"
      onPointerDown={(event) => {
        if (event.target === event.currentTarget) onClose();
      }}
    >
      <div className="modal import-dialog" role="dialog" aria-label={strings.importTitle}>
        <div className="modal-head">
          <h2>{strings.importTitle}</h2>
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
        <p className="hint">{strings.importIntro}</p>
        <label className="field">
          <span>{strings.importText}</span>
          <textarea
            name="import-text"
            rows={9}
            spellCheck={false}
            value={text}
            placeholder={
              '[Event "…"]\n1. e4 e5 2. Nf3 Nc6\n\nrnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1'
            }
            disabled={disabled}
            onChange={(event) => setText(event.target.value)}
          />
        </label>
        {filled && (
          <p className="hint import-kind">
            {looksLikeFen(text) ? strings.importDetectedFen : strings.importDetectedPgn}
          </p>
        )}
        <div className="field">
          <span>{strings.importSide}</span>
          <div className="segmented three" role="radiogroup" aria-label={strings.importSide}>
            {sides.map(([id, label]) => (
              <button
                key={id}
                type="button"
                role="radio"
                aria-checked={side === id}
                className={side === id ? 'active' : ''}
                data-side={id}
                disabled={disabled}
                onClick={() => setSide(id)}
              >
                {label}
              </button>
            ))}
          </div>
        </div>
        <p className="hint">{strings.importBot(opponent.bot, opponent.level)}</p>
        {error && (
          <p className="error" role="alert">
            {strings.errorPrefix}: {error}
          </p>
        )}
        <div className="modal-actions">
          <button type="button" className="ghost" onClick={onClose}>
            {strings.cancel}
          </button>
          <button
            type="button"
            className="primary import-start"
            disabled={disabled || !filled}
            onClick={() => onImport(text, side === 'auto' ? null : side)}
          >
            {strings.importStart}
          </button>
        </div>
      </div>
    </div>
  );
}
