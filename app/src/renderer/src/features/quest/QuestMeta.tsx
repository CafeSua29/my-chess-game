// What lasts between runs (roadmap 60), on the first page of the adventure: the level a run is
// begun at, the perks bought with shards, the missions of the day and the list of past runs. The
// numbers are worked out in `meta.ts`; the host only checks a level and a perk when a run begins.
import type { QuestCodex, QuestMission, QuestPerk } from '../../../../shared/protocol/index';
import { QuestIcon } from '../../shared/board/QuestIcon';
import { localDescription, localName, strings } from '../../shared/i18n/strings';
import { type QuestMeta, heatOf, isClaimed, missionDone, missionsOf, runsOn } from './meta';
import { entryOf } from './quest';

/** The levels of a mode: the plain run, then one more curse with each level. */
export function LevelPicker({
  codex,
  level,
  open,
  onChoose,
}: {
  codex: QuestCodex;
  level: number;
  /** The highest level that may be chosen. */
  open: number;
  onChoose: (level: number) => void;
}) {
  const borne = codex.curses.slice(0, level);
  return (
    <div className="quest-levels" data-level={level} data-level-open={open}>
      <h2>{strings.questChooseLevel}</h2>
      <div className="quest-level-row" role="radiogroup" aria-label={strings.questChooseLevel}>
        {Array.from({ length: codex.curses.length + 1 }, (_, at) => (
          <button
            key={at}
            type="button"
            role="radio"
            aria-checked={at === level}
            className={`quest-level${at === level ? ' active' : ''}`}
            data-level-choice={at}
            disabled={at > open}
            title={at > open ? strings.questLevelLocked(at) : strings.questLevelName(at)}
            onClick={() => onChoose(at)}
          >
            {at > open ? <QuestIcon icon="lock" /> : at}
          </button>
        ))}
      </div>
      <p className="quest-level-name">
        <b>{strings.questLevelName(level)}</b>
        {level > 0 && <span className="quest-heat">{strings.questLevelHeat(heatOf(codex.curses, level))}</span>}
      </p>
      {borne.length === 0 ? (
        <p className="hint">
          {strings.questLevelPlain} {strings.questLevelNote}
        </p>
      ) : (
        <ul className="quest-items">
          {borne.map((curse) => (
            <li key={curse.entry.id} className="quest-item" data-item={curse.entry.id} data-item-kind="curse">
              <QuestIcon icon={curse.entry.icon} />
              <span>
                <b>{localName(curse.entry)}</b>
                <small>{localDescription(curse.entry)}</small>
              </span>
            </li>
          ))}
        </ul>
      )}
      {open < codex.curses.length && <p className="hint">{strings.questLevelLocked(open + 1)}</p>}
    </div>
  );
}

/** The perks: what is owned, and what the shards buy. */
export function QuestPerkShop({
  codex,
  meta,
  onBuy,
}: {
  codex: QuestCodex;
  meta: QuestMeta;
  onBuy: (perk: QuestPerk) => void;
}) {
  return (
    <div className="quest-meta" data-quest-meta="perks">
      <p className="hint">{strings.questPerksIntro}</p>
      <div className="quest-perks">
        {codex.perks.map((perk) => {
          const owned = meta.perks.includes(perk.entry.id);
          return (
            <div
              key={perk.entry.id}
              className={`quest-perk${owned ? ' owned' : ''}`}
              data-perk={perk.entry.id}
              data-owned={owned || undefined}
            >
              <QuestIcon icon={perk.entry.icon} />
              <b>{localName(perk.entry)}</b>
              <span>{localDescription(perk.entry)}</span>
              {owned ? (
                <small className="quest-perk-owned">{strings.questPerkOwned}</small>
              ) : (
                <button type="button" data-buy="" disabled={meta.shards < perk.cost} onClick={() => onBuy(perk)}>
                  {strings.questPerkBuy(perk.cost)}
                </button>
              )}
            </div>
          );
        })}
      </div>
    </div>
  );
}

/** The missions of `today`, with how far the runs of the day are. */
export function QuestMissions({
  codex,
  meta,
  today,
  onClaim,
}: {
  codex: QuestCodex;
  meta: QuestMeta;
  today: string;
  onClaim: (mission: QuestMission) => void;
}) {
  const runs = runsOn(meta, today);
  return (
    <div className="quest-meta" data-quest-meta="missions">
      <p className="hint">{strings.questMissionsIntro}</p>
      <ul className="quest-missions">
        {missionsOf(codex.missions, today).map((mission) => {
          const done = missionDone(mission.goal, runs);
          const claimed = isClaimed(meta, mission, today);
          return (
            <li
              key={mission.entry.id}
              className={`quest-mission${claimed ? ' claimed' : ''}`}
              data-mission={mission.entry.id}
              data-done={done}
            >
              <QuestIcon icon={mission.entry.icon} />
              <span className="quest-mission-text">
                <b>{localName(mission.entry)}</b>
                <small>{localDescription(mission.entry)}</small>
                <progress value={done} max={mission.goal.count} />
              </span>
              <span className="quest-mission-count">
                {done}/{mission.goal.count}
              </span>
              {claimed ? (
                <small>{strings.questMissionClaimed}</small>
              ) : done >= mission.goal.count ? (
                <button type="button" className="primary" data-claim="" onClick={() => onClaim(mission)}>
                  {strings.questMissionClaim(mission.shards)}
                </button>
              ) : (
                <small>{strings.questMissionReward(mission.shards)}</small>
              )}
            </li>
          );
        })}
      </ul>
    </div>
  );
}

/** The runs that ended, the latest first. */
export function QuestHistory({ codex, meta }: { codex: QuestCodex; meta: QuestMeta }) {
  if (meta.history.length === 0) {
    return (
      <div className="quest-meta" data-quest-meta="history">
        <p className="hint">{strings.questHistoryEmpty}</p>
      </div>
    );
  }
  const modeName = (id: string): string => {
    const mode = entryOf(
      codex.modes.map((entry) => entry.entry),
      id,
    );
    return mode ? localName(mode) : id;
  };
  return (
    <div className="quest-meta" data-quest-meta="history">
      <p className="hint">{strings.questHistoryIntro(meta.history.length)}</p>
      <table className="quest-history">
        <thead>
          <tr>
            <th>{strings.questHistoryDate}</th>
            <th>{strings.questHistoryMode}</th>
            <th>{strings.questHistoryResult}</th>
            <th>{strings.questHistoryScore}</th>
          </tr>
        </thead>
        <tbody>
          {meta.history.map((run, at) => (
            <tr key={at} data-run-won={run.won}>
              <td>{run.date}</td>
              <td>
                {modeName(run.mode)}
                {run.endless ? ` · ${strings.questEndless}` : ''}
                {run.level > 0 ? ` · ${strings.questLevelName(run.level)}` : ''}
              </td>
              <td>
                <b>{run.won ? strings.questHistoryWon : strings.questHistoryLost}</b>{' '}
                <small>{strings.questHistoryBattles(run.battles, run.bosses)}</small>
              </td>
              <td>{run.score}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
