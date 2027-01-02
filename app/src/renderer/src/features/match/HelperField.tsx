// The help a player can have for a whole game (roadmap 49): a hint on every turn, the computer making
// the moves of one side, or (roadmap 65) a word on each move once it is played.
import { strings } from '../../shared/i18n/strings';

export type Help = 'none' | 'hints' | 'plays' | 'feedback';
const KINDS: readonly Help[] = ['none', 'hints', 'plays', 'feedback'];

export function HelperField({
  help,
  disabled,
  judged,
  onChange,
}: {
  help: Help;
  disabled: boolean;
  /** The analysis is open in this game: its moves can be commented on. */
  judged: boolean;
  onChange: (help: Help) => void;
}) {
  return (
    <div className="field helper-field" data-helper={help}>
      <span>{strings.helperLabel}</span>
      <div className="segmented" role="radiogroup" aria-label={strings.helperLabel}>
        {KINDS.filter((kind) => judged || kind !== 'feedback').map((kind) => (
          <button
            key={kind}
            type="button"
            role="radio"
            aria-checked={help === kind}
            className={help === kind ? 'active' : ''}
            data-help={kind}
            disabled={disabled}
            onClick={() => onChange(kind)}
          >
            {strings.helperNames[kind]}
          </button>
        ))}
      </div>
      {help !== 'none' && <span className="hint">{strings.helperHint}</span>}
    </div>
  );
}
