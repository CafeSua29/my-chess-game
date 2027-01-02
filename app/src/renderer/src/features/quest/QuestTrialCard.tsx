// A trial of the way (roadmap 63): a battle with a goal of its own and a limit of turns. The host
// judges it; this says what it asks for before the battle.
import type { ReactNode } from 'react';
import type { QuestTrial } from '../../../../shared/protocol/index';
import { QuestIcon } from '../../shared/board/QuestIcon';
import { localName, strings } from '../../shared/i18n/strings';

interface QuestTrialCardProps {
  trial: QuestTrial;
  /** What it asks for, in one line. */
  goal: string;
  /** The turns it leaves, with what the relics of the run add. */
  turns: number;
  /** The piece a hunt is after, drawn. */
  quarry?: ReactNode;
}

export function QuestTrialCard({ trial, goal, turns, quarry }: QuestTrialCardProps) {
  return (
    <div className="quest-trial" data-trial={trial.entry.id}>
      <h3>
        <QuestIcon icon={trial.entry.icon} /> {localName(trial.entry)}
      </h3>
      <p className="quest-trial-goal" data-trial-goal={trial.goal.kind}>
        <QuestIcon icon="target" /> <b>{goal}</b>
      </p>
      {quarry && (
        <p className="quest-trial-quarry">
          {strings.questTrialQuarry}: {quarry}
        </p>
      )}
      <ul className="quest-facts">
        <li data-trial-turns={turns}>
          <QuestIcon icon="hourglass" /> {strings.questTrialTurns(turns)}
        </li>
        <li>
          <QuestIcon icon="coin" /> {strings.questTrialGold(trial.gold)}
        </li>
        <li>
          <QuestIcon icon="heart" /> {strings.questTrialSafe}
        </li>
      </ul>
    </div>
  );
}
