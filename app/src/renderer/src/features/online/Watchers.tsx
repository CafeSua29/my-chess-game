import { useState } from 'react';
import type { Color, RoomView } from '../../../../shared/protocol/index';
import { formatRoomCode } from '../../../../shared/room-code';
import { colorName } from '../../shared/lib/logic';
import { colorClass } from '../../shared/board/pieces';
import { strings } from '../../shared/i18n/strings';

interface Props {
  room: RoomView;
  code: string;
  /** This app opened the room: it may put somebody out. */
  hosting: boolean;
  /** Something is hidden from the players of the game going on. */
  hides: boolean;
  /** The colours of the game, in turn order; empty before one. */
  colors: readonly Color[];
  busy: boolean;
  onShow: (shown: boolean) => void;
  onFrom: (color: Color) => void;
  onRemove: (id: number) => void;
}

/** Those who watch the games of a room (roadmap 39): who they are, what a player lets them see, and
 * for one of them the side to look from. */
export function Watchers({ room, code, hosting, hides, colors, busy, onShow, onFrom, onRemove }: Props) {
  const [copied, setCopied] = useState(false);
  const me = room.people.find((person) => person.you);
  const nameOf = (color: Color): string =>
    room.people.find((person) => person.color === color)?.name || colorName(color);
  const shows = (color: Color): boolean => room.people.some((person) => person.color === color && person.shows);
  return (
    <section
      className="room-people room-watchers"
      data-watchers={room.watchers.length}
      data-watching={room.watching ? 'yes' : 'no'}
    >
      <div className="room-watchers-head">
        <span className="hint">
          {room.watching ? strings.watchingTitle : strings.watchersTitle(room.watchers.length)}
        </span>
        <button
          type="button"
          className="link copy-watch-code"
          title={strings.watchCodeHint}
          onClick={() => {
            void navigator.clipboard?.writeText(code).then(() => setCopied(true));
          }}
        >
          {copied ? strings.copied : formatRoomCode(code)}
        </button>
      </div>
      {room.watchers.length > 0 && (
        <ul>
          {room.watchers.map((watcher) => (
            <li key={watcher.id} className="room-person" data-watcher={watcher.id}>
              <span className="room-person-name">
                {watcher.name || strings.watcherUnnamed}
                {watcher.you && <small> ({strings.roomYou})</small>}
              </span>
              {hosting && (
                <button
                  type="button"
                  className="remove-guest remove-watcher ghost"
                  title={strings.roomRemove(watcher.name || strings.watcherUnnamed)}
                  aria-label={strings.roomRemove(watcher.name || strings.watcherUnnamed)}
                  disabled={busy}
                  onClick={() => onRemove(watcher.id)}
                >
                  ×
                </button>
              )}
            </li>
          ))}
        </ul>
      )}
      {room.watching && colors.length > 0 && (
        <div className="watch-sides" role="group" aria-label={strings.watchFrom}>
          <span className="hint">{strings.watchFrom}</span>
          {colors.map((color) => (
            <button
              key={color}
              type="button"
              className={`chip-button watch-from${room.color === color ? ' active' : ''}`}
              aria-pressed={room.color === color}
              data-watch-from={color}
              disabled={busy}
              onClick={() => onFrom(color)}
            >
              <span className={`color-chip ${colorClass(color)}`} aria-hidden="true" />
              {nameOf(color)}
            </button>
          ))}
        </div>
      )}
      {room.watching && hides && (
        <p className="notice watch-hidden" data-shown={shows(room.color) ? 'yes' : 'no'}>
          {shows(room.color) ? strings.watchShown(nameOf(room.color)) : strings.watchHidden(nameOf(room.color))}
        </p>
      )}
      {me && hides && room.watchers.length > 0 && (
        <label className="check show-watchers">
          <input
            type="checkbox"
            name="show-watchers"
            checked={me.shows}
            disabled={busy}
            onChange={(event) => onShow(event.target.checked)}
          />
          <span>{strings.watchAllow}</span>
        </label>
      )}
    </section>
  );
}
