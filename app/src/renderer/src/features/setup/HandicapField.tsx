// The pieces one side starts without, and the time it gives away (roadmap 45): the part of the
// setup of a game of two that makes up for players who are not equally strong.
import { useEffect, useState } from 'react';
import type { Color, Request, RoomOdds, TimeControl } from '../../../../shared/protocol/index';
import { ROOM_TIME_PARTS, TIME_ODDS, parseClock, parseOdds, partOfTime } from '../../shared/lib/clocks';
import { type Handicap, type StartBoard, handicapSquares, handicapsOf } from './handicaps';
import { setupRequest } from '../../shared/lib/logic';
import type { Settings } from '../../shared/lib/settings';
import { strings } from '../../shared/i18n/strings';
import { studiedAs } from '../../shared/lib/study';
import { TEMPO_IDS, tempoCount } from './tempo';
import { ask } from '../../shared/lib/transport';

type Choice = Pick<Settings, 'mode' | 'board' | 'variant'>;

const forWhite = (start: StartBoard): Handicap[] => handicapsOf(start, 'White');

/** The question that shows the starting board of the chosen game. */
function startQuestion(choice: Choice): Request {
  const request = setupRequest(choice);
  return request.mode !== undefined && request.board !== undefined
    ? { type: 'PreviewGame', mode: request.mode, board: request.board, seed: 0 }
    : { type: 'PreviewVariant', variant: request.variant };
}

async function loadStart(choice: Choice): Promise<StartBoard | null> {
  const res = await ask(startQuestion(choice));
  return res.type === 'Preview' ? { info: res.info, cells: res.cells } : null;
}

/** The squares the settings leave empty on the side of `giver`; none without a handicap, or when the
 * chosen game does not have it. */
export async function chosenHandicap(
  choice: Choice,
  id: string,
  giver: Color,
): Promise<ReturnType<typeof handicapSquares>> {
  if (id === '') return [];
  const start = await loadStart(choice);
  return start ? handicapSquares(start, giver, id) : [];
}

/** What a player at this computer can give or get: pieces, and in chess and xiangqi moves too. */
function withMoves(start: StartBoard): Handicap[] {
  const moves =
    studiedAs(start.info.id) === null
      ? []
      : TEMPO_IDS.map((id, index) => ({ id, label: strings.tempoOdds(index + 1), squares: [] }));
  return [...moves, ...forWhite(start)];
}

/** What can be given away in the chosen game whichever colour the giver has: in a room the colours
 * change hands. */
function eitherWay(start: StartBoard): Handicap[] {
  const black = handicapsOf(start, 'Black');
  return handicapsOf(start, 'White').filter((entry) => black.some((other) => other.id === entry.id));
}

/** What the settings of a room say that one of the two gives the other in every game; undefined when
 * that is nothing. `pieces`: the game starts the same every time, so that pieces can be named. */
export async function chosenRoomOdds(
  settings: Pick<Settings, 'onlineOdds' | 'onlineHandicap' | 'onlineTimePart'>,
  choice: Choice,
  clock: TimeControl | undefined,
  pieces: boolean,
): Promise<RoomOdds | undefined> {
  if (settings.onlineOdds === 'none') return undefined;
  const id = pieces ? settings.onlineHandicap : '';
  const [white, black] = [await chosenHandicap(choice, id, 'White'), await chosenHandicap(choice, id, 'Black')];
  const named = white.length > 0 && black.length > 0;
  const initial = clock ? partOfTime(clock, settings.onlineTimePart) : undefined;
  if (!named && initial === undefined) return undefined;
  return {
    creator: settings.onlineOdds === 'me',
    ...(named ? { white, black } : {}),
    ...(initial === undefined ? {} : { initial_ms: initial }),
  };
}

/** What can be given away in the chosen game; null while the host is asked. */
function useHandicaps(choice: Choice, find: (start: StartBoard) => Handicap[] = forWhite): Handicap[] | null {
  const [found, setFound] = useState<{ key: string; list: Handicap[] } | null>(null);
  const { mode, board, variant } = choice;
  const key = `${mode}|${board}|${variant}`;
  useEffect(() => {
    let cancelled = false;
    void loadStart({ mode, board, variant }).then((start) => {
      if (!cancelled) setFound({ key: `${mode}|${board}|${variant}`, list: start ? find(start) : [] });
    });
    return () => {
      cancelled = true;
    };
  }, [mode, board, variant, find]);
  return found?.key === key ? found.list : null;
}

export function HandicapField({
  settings,
  names,
  disabled,
  update,
}: {
  settings: Settings;
  /** The two sides: the player and the opponent, or two people by their colours. */
  names: readonly [string, string];
  disabled: boolean;
  update: (patch: Partial<Settings>) => void;
}) {
  const list = useHandicaps(settings, withMoves);
  if (!list || list.length === 0) return null;
  const chosen = list.some((entry) => entry.id === settings.handicap) ? settings.handicap : '';
  const sides = [
    ['them', names[1]],
    ['me', names[0]],
  ] as const;
  return (
    <div className="handicap-field">
      <label className="field">
        <span>{strings.handicapLabel}</span>
        <select
          name="handicap"
          value={chosen}
          disabled={disabled}
          onChange={(event) => update({ handicap: event.target.value })}
        >
          <option value="">{strings.handicapNone}</option>
          {list.map((entry) => (
            <option key={entry.id} value={entry.id}>
              {entry.label}
            </option>
          ))}
        </select>
        <span className="hint">{tempoCount(chosen) > 0 ? strings.tempoHint : strings.handicapHint}</span>
      </label>
      {chosen !== '' && (
        <div className="field">
          <span>{strings.handicapBy}</span>
          <div className="segmented" role="radiogroup" aria-label={strings.handicapBy}>
            {sides.map(([side, name]) => (
              <button
                key={side}
                type="button"
                role="radio"
                aria-checked={settings.handicapBy === side}
                className={settings.handicapBy === side ? 'active' : ''}
                data-handicap-by={side}
                disabled={disabled}
                onClick={() => update({ handicapBy: side })}
              >
                {name}
              </button>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}

/** What one of the two people of a room gives the other in every game of it (roadmap 46): it stays with
 * the person while the colours change hands. */
export function RoomOddsField({
  settings,
  pieces,
  disabled,
  update,
}: {
  settings: Settings;
  /** The game starts the same every time: pieces can be named. */
  pieces: boolean;
  disabled: boolean;
  update: (patch: Partial<Settings>) => void;
}) {
  const list =
    useHandicaps(
      { mode: settings.onlineMode, board: settings.onlineBoard, variant: settings.onlineVariant },
      eitherWay,
    ) ?? [];
  const clock = parseClock(settings.onlineClock);
  const timed = clock !== null && clock.minutes > 0;
  const named = pieces ? list : [];
  if (named.length === 0 && !timed) return null;
  const givers = [
    ['none', strings.roomOddsNone],
    ['me', strings.roomOddsMe],
    ['them', strings.roomOddsThem],
  ] as const;
  return (
    <div className="handicap-field room-odds-field">
      <div className="field">
        <span>{strings.roomOddsLabel}</span>
        <div className="segmented three" role="radiogroup" aria-label={strings.roomOddsLabel}>
          {givers.map(([giver, name]) => (
            <button
              key={giver}
              type="button"
              role="radio"
              aria-checked={settings.onlineOdds === giver}
              className={settings.onlineOdds === giver ? 'active' : ''}
              data-room-odds={giver}
              disabled={disabled}
              onClick={() => update({ onlineOdds: giver })}
            >
              {name}
            </button>
          ))}
        </div>
        {settings.onlineOdds !== 'none' && <span className="hint">{strings.roomOddsHint}</span>}
      </div>
      {settings.onlineOdds !== 'none' && named.length > 0 && (
        <label className="field">
          <span>{strings.roomOddsPieces}</span>
          <select
            name="room-handicap"
            value={named.some((entry) => entry.id === settings.onlineHandicap) ? settings.onlineHandicap : ''}
            disabled={disabled}
            onChange={(event) => update({ onlineHandicap: event.target.value })}
          >
            <option value="">{strings.handicapNone}</option>
            {named.map((entry) => (
              <option key={entry.id} value={entry.id}>
                {entry.label}
              </option>
            ))}
          </select>
        </label>
      )}
      {settings.onlineOdds !== 'none' && timed && (
        <label className="field">
          <span>{strings.roomOddsTime}</span>
          <select
            name="room-time-part"
            value={settings.onlineTimePart}
            disabled={disabled}
            onChange={(event) => update({ onlineTimePart: Number(event.target.value) })}
          >
            {ROOM_TIME_PARTS.map((part) => (
              <option key={part} value={part}>
                {part === 1 ? strings.roomOddsTimeFull : strings.roomOddsTimePart(part)}
              </option>
            ))}
          </select>
        </label>
      )}
    </div>
  );
}

/** Less time for one side: only with a main time to take from. */
export function OddsField({
  settings,
  shared,
  names,
  disabled,
  update,
}: {
  settings: Settings;
  /** Two people at this computer: nobody is "you". */
  shared: boolean;
  names: readonly [string, string];
  disabled: boolean;
  update: (patch: Partial<Settings>) => void;
}) {
  const clock = parseClock(settings.clock);
  if (!clock || clock.minutes === 0) return null;
  const label = (id: string): string => {
    const odds = parseOdds(id);
    if (!odds) return strings.oddsEven;
    if (shared) return strings.oddsOf(names[odds.side === 'me' ? 0 : 1], odds.part);
    return odds.side === 'me' ? strings.oddsMe(odds.part) : strings.oddsThem(odds.part);
  };
  return (
    <label className="field">
      <span>{strings.oddsLabel}</span>
      <select
        name="odds"
        value={settings.timeOdds}
        disabled={disabled}
        onChange={(event) => update({ timeOdds: event.target.value })}
      >
        {TIME_ODDS.map((id) => (
          <option key={id} value={id}>
            {label(id)}
          </option>
        ))}
      </select>
    </label>
  );
}
