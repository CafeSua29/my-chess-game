import { useEffect, useRef, useState } from 'react';
import type { Color } from '../../../../shared/protocol/index';
import { colorClass } from '../../shared/board/pieces';
import { strings } from '../../shared/i18n/strings';

/** One thing somebody in the room said. */
export interface ChatLine {
  id: number;
  /** Absent for somebody who only watches. */
  color?: Color;
  name: string;
  text: string;
  mine: boolean;
}

/** Longest message the host takes (`MAX_CHAT` in the host). */
const MAX_CHAT = 200;
/** How many lines are kept. */
export const CHAT_KEPT = 100;

/** Talking in a room (roadmap 28): a few ready-made phrases, or words of one's own. */
export function RoomChat({
  lines,
  disabled,
  hidden,
  onHide,
  onSay,
}: {
  lines: readonly ChatLine[];
  disabled: boolean;
  /** The player does not want to read along: nothing is shown until they do again. */
  hidden: boolean;
  onHide: (hidden: boolean) => void;
  /** Resolves to whether the host passed it on. */
  onSay: (text: string) => Promise<boolean>;
}) {
  const [text, setText] = useState('');
  const list = useRef<HTMLUListElement>(null);
  useEffect(() => {
    list.current?.scrollTo({ top: list.current.scrollHeight });
  }, [lines, hidden]);
  const say = async (words: string): Promise<void> => {
    const wanted = words.trim();
    if (!wanted || disabled) return;
    if (await onSay(wanted)) setText((now) => (now.trim() === wanted ? '' : now));
  };
  return (
    <section className="room-chat" data-chat={lines.length}>
      <div className="room-chat-head">
        <h3>{strings.chatTitle}</h3>
        <button type="button" className="link" data-chat-toggle="" onClick={() => onHide(!hidden)}>
          {hidden ? strings.chatShow : strings.chatHide}
        </button>
      </div>
      {!hidden && (
        <>
          <ul ref={list} className="chat-lines" aria-live="polite">
            {lines.length === 0 && <li className="hint">{strings.chatEmpty}</li>}
            {lines.map((line) => (
              <li key={line.id} className={line.mine ? 'mine' : ''} data-said-by={line.color ?? 'watcher'}>
                <strong className={`chat-name ${line.color ? colorClass(line.color) : 'watcher'}`}>
                  {line.mine
                    ? strings.you
                    : line.color
                      ? line.name || strings.opponent
                      : strings.chatWatcher(line.name)}
                </strong>{' '}
                {line.text}
              </li>
            ))}
          </ul>
          <div className="chat-phrases">
            {strings.chatPhrases.map((phrase) => (
              <button
                key={phrase}
                type="button"
                className="chip-button"
                disabled={disabled}
                onClick={() => void say(phrase)}
              >
                {phrase}
              </button>
            ))}
          </div>
          <form
            className="chat-form"
            onSubmit={(event) => {
              event.preventDefault();
              void say(text);
            }}
          >
            <input
              name="chat"
              type="text"
              maxLength={MAX_CHAT}
              autoComplete="off"
              value={text}
              placeholder={strings.chatPlaceholder}
              aria-label={strings.chatPlaceholder}
              disabled={disabled}
              onChange={(event) => setText(event.target.value)}
            />
            <button type="submit" disabled={disabled || text.trim() === ''}>
              {strings.chatSend}
            </button>
          </form>
        </>
      )}
    </section>
  );
}
