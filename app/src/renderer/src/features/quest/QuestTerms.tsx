// What a battle says before it is fought (roadmap 67): what the enemy forbids the player, and the
// way round it. Both come from the host; taking the detour is an action like any other.
import type { QuestBan, QuestEntry } from '../../../../shared/protocol/index';
import { QuestIcon } from '../../shared/board/QuestIcon';
import { localDescription, localName, strings } from '../../shared/i18n/strings';

/** What the enemy forbids the player in the battle. */
export function QuestBans({ bans }: { bans: readonly QuestBan[] }) {
  return (
    <div className="quest-bans" data-bans={bans.join(' ')}>
      <h3>
        <QuestIcon icon="lock" /> {strings.questBansTitle}
      </h3>
      <ul>
        {bans.map((ban) => (
          <li key={ban} data-ban={ban}>
            {strings.questBan[ban]}
          </li>
        ))}
      </ul>
    </div>
  );
}

interface QuestDetourCardProps {
  detour: QuestEntry;
  disabled: boolean;
  onTake: () => void;
}

/** The way round the battle, and what is found on it. */
export function QuestDetourCard({ detour, disabled, onTake }: QuestDetourCardProps) {
  return (
    <div className="quest-detour" data-detour={detour.id}>
      <h3>
        <QuestIcon icon={detour.icon} /> {strings.questDetourTitle(localName(detour))}
      </h3>
      <p>{localDescription(detour)}</p>
      <p className="hint">{strings.questDetourNote}</p>
      <button type="button" data-take-detour="" disabled={disabled} onClick={onTake}>
        {strings.questDetourTake}
      </button>
    </div>
  );
}
