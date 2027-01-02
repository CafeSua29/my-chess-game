// The table of a league (roadmap 60): the player and the rivals of the mode, by points, as the host
// keeps it. It plays the games of the rivals among themselves too.
import type { QuestCodex, QuestStanding } from '../../../../shared/protocol/index';
import { QuestIcon } from '../../shared/board/QuestIcon';
import { localName, strings } from '../../shared/i18n/strings';

export function QuestTable({ codex, table }: { codex: QuestCodex; table: readonly QuestStanding[] }) {
  const mine = table.find((row) => row.foe === '');
  const played = mine ? mine.won + mine.drawn + mine.lost : 0;
  return (
    <div className="quest-league" data-league-round={played}>
      <h3>
        <QuestIcon icon="trophy" /> {strings.questTable}{' '}
        <small>{strings.questRound(Math.min(played + 1, table.length - 1), table.length - 1)}</small>
      </h3>
      <table className="quest-league-table">
        <thead>
          <tr>
            <th />
            <th>{strings.questTableTeam}</th>
            <th>{strings.questTableWon}</th>
            <th>{strings.questTableDrawn}</th>
            <th>{strings.questTableLost}</th>
            <th>{strings.questTablePoints}</th>
          </tr>
        </thead>
        <tbody>
          {table.map((row, at) => {
            const foe = codex.foes.find((entry) => entry.entry.id === row.foe);
            return (
              <tr key={row.foe} className={row.foe === '' ? 'you' : ''} data-standing={row.foe || 'you'}>
                <td>{at + 1}</td>
                <td>{row.foe === '' ? strings.questTableYou : foe ? localName(foe.entry) : row.foe}</td>
                <td>{row.won}</td>
                <td>{row.drawn}</td>
                <td>{row.lost}</td>
                <td data-points={row.points}>
                  <b>{row.points}</b>
                </td>
              </tr>
            );
          })}
        </tbody>
      </table>
    </div>
  );
}
