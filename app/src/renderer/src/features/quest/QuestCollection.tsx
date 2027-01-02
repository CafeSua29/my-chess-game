// The collection (roadmap 67): every relic, potion, gear, mark, medal and enemy of the adventure by
// kind, those the player has never met dimmed. What was met is kept by `collection.ts`.
import type { QuestCodex } from '../../../../shared/protocol/index';
import { QuestIcon } from '../../shared/board/QuestIcon';
import { localDescription, localName, strings } from '../../shared/i18n/strings';
import { SHELVES, type Seen, seenCount, shelfEntries } from './collection';

export function QuestCollection({ codex, seen }: { codex: QuestCodex; seen: Seen }) {
  return (
    <div className="quest-meta quest-collection" data-quest-meta="collection">
      <p className="hint">{strings.questCollectionIntro}</p>
      {SHELVES.map((shelf) => {
        const entries = shelfEntries(codex, shelf);
        const met = seenCount(codex, seen, shelf);
        return (
          <section key={shelf} className="quest-shelf" data-shelf={shelf} data-shelf-seen={met}>
            <h2>
              {strings.questShelfName[shelf]} <small>{strings.questShelfCount(met, entries.length)}</small>
            </h2>
            <ul className="quest-shelf-items">
              {entries.map((entry) => {
                const known = seen[shelf].includes(entry.id);
                return (
                  <li
                    key={entry.id}
                    className={`quest-item${entry.rarity ? ` rarity-${entry.rarity}` : ''}${known ? '' : ' quest-unseen'}`}
                    data-item={entry.id}
                    data-seen={known}
                  >
                    <QuestIcon icon={entry.icon} />
                    <span>
                      <b>{localName(entry)}</b>
                      <small>{localDescription(entry)}</small>
                    </span>
                  </li>
                );
              })}
            </ul>
          </section>
        );
      })}
    </div>
  );
}
