// The help a player can have for a whole game (roadmap 49): a hint on every turn, or the computer making
// the moves of one side.
import { strings } from './strings';

export type Help = 'none' | 'hints' | 'plays';
const KINDS: readonly Help[] = ['none', 'hints', 'plays'];

export function HelperField({ help, disabled, onChange }: { help: Help; disabled: boolean; onChange: (help: Help) => void }) {
  return (
    <div className="field helper-field" data-helper={help}>
      <span>{strings.helperLabel}</span>
      <div className="segmented three" role="radiogroup" aria-label={strings.helperLabel}>
        {KINDS.map((kind) => (
          <button key={kind} type="button" role="radio" aria-checked={help === kind} className={help === kind ? 'active' : ''} data-help={kind} disabled={disabled} onClick={() => onChange(kind)}>
            {strings.helperNames[kind]}
          </button>
        ))}
      </div>
      {help !== 'none' && <span className="hint">{strings.helperHint}</span>}
    </div>
  );
}
