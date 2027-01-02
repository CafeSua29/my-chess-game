import { useState } from 'react';
import type { SaveInfo } from '../../../../shared/protocol/index';
import { formatDateTime, gameNaming, nameIn } from '../../shared/lib/logic';
import { language, strings } from '../../shared/i18n/strings';

interface SavesPanelProps {
  saves: readonly SaveInfo[] | null;
  /** The game that was going on last, saved by itself (roadmap 45). */
  current: SaveInfo | null;
  disabled: boolean;
  onLoad: (file: string) => void;
  /** Opens a room to play a game of an online room on (roadmap 35). */
  onResume: (file: string) => void;
  onDelete: (file: string) => void;
  /** Opens the box to paste a game or a position in. */
  onImport: () => void;
}

/** The games saved by the host, newest first. */
export function SavesPanel({ saves, current, disabled, onLoad, onResume, onDelete, onImport }: SavesPanelProps) {
  const [confirming, setConfirming] = useState<string | null>(null);
  return (
    <div className="saves">
      <h2 className="panel-title">{strings.savesTitle}</h2>
      <button type="button" className="import-game" onClick={onImport}>
        {strings.menuImport}
      </button>
      {saves === null && <p className="hint">…</p>}
      {saves?.length === 0 && !current && <p className="hint">{strings.savesEmpty}</p>}
      <ul className="save-list">
        {[...(current ? [current] : []), ...(saves ?? [])].map((save) => {
          const unfinished = save === current;
          const variant = language() === 'en' && save.variant_name_en ? save.variant_name_en : save.variant_name;
          const online = save.guests.length > 0;
          const naming = gameNaming(save.variant);
          const color = (online ? [save.human] : save.people).map((entry) => nameIn(naming, entry)).join(', ');
          const watched = !online && save.people.length === 0;
          const bot = save.bot && save.level ? `${save.bot} · ${strings.levelShort(save.level)}` : save.bot;
          const goesOn = online && !save.finished;
          return (
            <li key={save.file} className={`save-item${unfinished ? ' unfinished' : ''}`} data-save={save.file}>
              <div className="save-text">
                <span className="save-name">{unfinished ? strings.savesCurrent : save.name}</span>
                <span className="hint">
                  {watched
                    ? strings.saveWatched(variant, save.ply)
                    : strings.saveDetails(variant, color, bot, save.ply)}
                </span>
                {unfinished && <span className="hint">{strings.savesCurrentHint}</span>}
                {online && (
                  <span className="hint save-guests">
                    {strings.saveOnline(save.guests.map((name) => name || strings.opponent).join(', '))}
                  </span>
                )}
                <span className="hint">
                  {formatDateTime(new Date(save.saved_at * 1000))}
                  {save.finished ? ` · ${strings.saveFinished}` : ''}
                </span>
              </div>
              <div className="save-actions">
                <button
                  type="button"
                  className={`primary ${goesOn ? 'resume-save' : 'load-save'}`}
                  title={goesOn ? strings.resumeSaveHint : undefined}
                  disabled={disabled}
                  onClick={() => (goesOn ? onResume : onLoad)(save.file)}
                >
                  {goesOn ? strings.resumeSave : strings.loadSave}
                </button>
                <button
                  type="button"
                  className={`delete-save${confirming === save.file ? ' danger' : ''}`}
                  disabled={disabled}
                  onClick={() => {
                    if (confirming === save.file) {
                      setConfirming(null);
                      onDelete(save.file);
                    } else {
                      setConfirming(save.file);
                    }
                  }}
                >
                  {confirming === save.file ? strings.confirmDelete : strings.deleteSave}
                </button>
              </div>
            </li>
          );
        })}
      </ul>
    </div>
  );
}
