import { useEffect, useState } from 'react';
import type { ReactNode } from 'react';
import type { MatchInfo } from '../../../../shared/ladder';
import type { Via } from '../../../../shared/online';
import type {
  BoardInfo,
  BrainInfo,
  Color,
  ModeInfo,
  PieceInfo,
  RoomView,
  VariantSummary,
} from '../../../../shared/protocol/index';
import { formatRoomCode } from '../../../../shared/room-code';
import {
  ArmyChecks,
  ClockField,
  ColorField,
  CountField,
  RuleChecks,
  SeriesField,
  VariantField,
} from '../setup/SetupForm';
import { formatClock } from '../../shared/lib/clocks';
import { RoomOddsField } from '../setup/HandicapField';
import { startsTheSame } from '../setup/handicaps';
import {
  LEVELS,
  boardFor,
  boardForPlayers,
  brainSupports,
  colorName,
  comboBoards,
  comboPlayers,
  countsPoints,
  gameNaming,
  parseCombo,
  setupKind,
  setupPlayers,
  setupVariantId,
  squareName,
  teamNames,
} from '../../shared/lib/logic';
import { colorClass } from '../../shared/board/pieces';
import { tempoName } from '../ladder/ladderNames';
import { PrepareStep } from '../setup/PrepareStep';
import type { Prepare } from '../../shared/lib/prepare';
import type { Settings } from '../../shared/lib/settings';
import { localName, strings } from '../../shared/i18n/strings';

/** The online room this app is in, as the game window keeps it. */
export interface OnlineRoom {
  role: 'host' | 'guest';
  code: string;
  view: RoomView;
  /** The guest's seat, for reconnecting. */
  token?: string;
  connection: 'open' | 'lost' | 'reconnecting';
  /** The guest: how its app reaches the room. */
  via?: Via;
  /** The room is for a rated game (roadmap 42). */
  match?: MatchInfo;
  /** Hosting: the brokers are gone, new guests cannot join. */
  warning?: string;
  /** The room no longer exists, or this guest was put out of it. */
  closed?: boolean;
  removed?: boolean;
}

interface LobbyProps {
  variants: readonly VariantSummary[];
  modes: readonly ModeInfo[];
  boards: readonly BoardInfo[];
  brains: readonly BrainInfo[];
  settings: Settings;
  update: (patch: Partial<Settings>) => void;
  /** Every piece of the catalog, once it has been asked for. */
  pieces: readonly PieceInfo[] | null;
  prepare: Prepare;
  updatePrepare: (patch: Partial<Prepare>) => void;
  busy: 'idle' | 'creating' | 'joining';
  onCreate: () => void;
  /** `watch`: only to look on (roadmap 39). */
  onJoin: (code: string, watch: boolean) => void;
}

/** Opening a room or joining one by its code. */
export function OnlineLobby({
  variants,
  modes,
  boards,
  brains,
  settings,
  update,
  pieces,
  prepare,
  updatePrepare,
  busy,
  onCreate,
  onJoin,
}: LobbyProps) {
  const [code, setCode] = useState('');
  const [lineupOpen, setLineupOpen] = useState(false);
  const disabled = busy !== 'idle';
  const choice = { mode: settings.onlineMode, board: settings.onlineBoard, variant: settings.onlineVariant };
  const kind = setupKind(choice.mode);
  const combo = parseCombo(choice.mode, modes);
  const playable = comboBoards(combo, modes, boards).map((entry) => entry.id);
  const players = setupPlayers(choice, boards, variants);
  const sides = kind === 'mode' ? comboPlayers(combo, modes, boards) : [players];
  const guests = Math.min(Math.max(1, settings.onlineGuests), players - 1);
  const bots = players - 1 - guests;
  const partners = variants.find((entry) => entry.id === settings.onlineVariant)?.partners;
  // Rules that the chosen board does not take: the board that does, as in the setup of a game.
  const fitting = kind === 'mode' ? boardFor(combo, settings.onlineBoard, modes, boards) : null;
  const wantedBoard = fitting !== null && fitting !== settings.onlineBoard ? fitting : null;
  useEffect(() => {
    if (wantedBoard) update({ onlineBoard: wantedBoard });
  }, [wantedBoard, update]);
  const variantId = setupVariantId(choice, boards);
  const bot = brains.find((entry) => entry.id === settings.onlineBot);
  const ready =
    kind === 'preset' ? settings.onlineVariant !== '' : kind === 'kingdoms' || playable.includes(settings.onlineBoard);
  return (
    <div className="online">
      <h2 className="panel-title">{strings.onlineTitle}</h2>
      <p className="hint">{strings.onlineIntro}</p>
      <label className="field">
        <span>{strings.playerNameLabel}</span>
        <input
          name="player-name"
          type="text"
          maxLength={24}
          value={settings.playerName}
          placeholder={strings.playerNamePlaceholder}
          disabled={disabled}
          onChange={(event) => update({ playerName: event.target.value })}
        />
      </label>

      <section className="card">
        <h3>{strings.joinRoomTitle}</h3>
        <div className="join-row">
          <input
            name="room-code"
            type="text"
            maxLength={9}
            value={code}
            placeholder={strings.roomCodePlaceholder}
            aria-label={strings.roomCodeLabel}
            disabled={disabled}
            onChange={(event) => setCode(event.target.value)}
            onKeyDown={(event) => {
              if (event.key === 'Enter' && code.trim()) onJoin(code, false);
            }}
          />
          <button
            type="button"
            className="primary join-room"
            disabled={disabled || code.trim() === ''}
            onClick={() => onJoin(code, false)}
          >
            {busy === 'joining' ? strings.joiningRoom : strings.joinRoom}
          </button>
          <button
            type="button"
            className="watch-room"
            title={strings.watchRoomHint}
            disabled={disabled || code.trim() === ''}
            onClick={() => onJoin(code, true)}
          >
            {strings.watchRoom}
          </button>
        </div>
        <p className="hint">{strings.watchRoomHint}</p>
      </section>

      <section className="card">
        <h3>{strings.createRoomTitle}</h3>
        <div className="field">
          <span>{strings.setupStepArmy}</span>
          <ArmyChecks
            modes={modes}
            variants={variants}
            mode={settings.onlineMode}
            board={boards.find((entry) => entry.id === settings.onlineBoard)}
            onChange={(onlineMode) => update({ onlineMode })}
            disabled={disabled}
          />
        </div>
        {kind === 'preset' ? (
          <VariantField
            variants={variants}
            value={settings.onlineVariant}
            disabled={disabled}
            name="online-variant"
            onChange={(onlineVariant) => update({ onlineVariant })}
          />
        ) : (
          <div className="field">
            <span>{strings.setupStepRules}</span>
            <RuleChecks
              modes={modes}
              boards={boards}
              settings={settings}
              field="onlineMode"
              update={update}
              map={prepare.map}
              onMap={(map) => updatePrepare({ map })}
              disabled={disabled}
            />
          </div>
        )}
        {sides.length > 1 && (
          <CountField
            label={strings.setupSides}
            name="online-sides"
            values={sides}
            value={players}
            disabled={disabled}
            onChange={(wanted) =>
              update({ onlineBoard: boardForPlayers(combo, wanted, settings.onlineBoard, modes, boards) })
            }
          />
        )}
        {kind === 'mode' && (
          <label className="field">
            <span>{strings.setupStepBoard}</span>
            <select
              name="online-board"
              value={settings.onlineBoard}
              disabled={disabled}
              onChange={(event) => update({ onlineBoard: event.target.value })}
            >
              {boards
                .filter((board) => board.players === players)
                .map((board) => (
                  <option key={board.id} value={board.id} disabled={!playable.includes(board.id)}>
                    {localName(board)}
                  </option>
                ))}
            </select>
          </label>
        )}
        {kind === 'mode' && playable.includes(settings.onlineBoard) && (
          <details
            className="advanced room-lineup"
            open={lineupOpen}
            onToggle={(event) => setLineupOpen(event.currentTarget.open)}
          >
            <summary>
              {strings.setupStepPrepare}
              {settings.onlineLineup === 'army'
                ? `: ${strings.prepareArmy}`
                : settings.onlineLineup === 'position'
                  ? `: ${strings.preparePosition}`
                  : ''}
              {settings.onlineLineup !== 'position' && settings.onlineOwnArmies ? ` · ${strings.roomArmiesOwn}` : ''}
              {settings.onlineLineup !== 'position' && settings.onlineBans > 0
                ? ` · ${strings.roomLineupBans(settings.onlineBans)}`
                : ''}
            </summary>
            <p className="hint">{strings.roomLineupHint}</p>
            {lineupOpen && (
              <PrepareStep
                room
                mode={settings.onlineMode}
                modes={modes}
                board={settings.onlineBoard}
                people={['White']}
                library={pieces}
                prepare={{ ...prepare, kind: settings.onlineLineup, bans: settings.onlineBans }}
                update={({ kind: lineup, bans, ...patch }) => {
                  if (lineup) update({ onlineLineup: lineup });
                  if (bans !== undefined) update({ onlineBans: bans });
                  updatePrepare(patch);
                }}
                ownArmies={settings.onlineOwnArmies}
                onOwnArmies={(onlineOwnArmies) => update({ onlineOwnArmies })}
                disabled={disabled}
              />
            )}
          </details>
        )}
        {players > 2 && (
          <>
            <CountField
              label={strings.roomGuests}
              name="guests"
              values={Array.from({ length: players - 1 }, (_, index) => index + 1)}
              value={guests}
              disabled={disabled}
              onChange={(onlineGuests) => update({ onlineGuests })}
            />
            <p className="hint seats-summary" data-guests={guests} data-bots={bots}>
              {strings.roomSeats(guests, bots)}
            </p>
            {kind === 'preset' && partners && (
              <p className="hint" data-teams="">
                {strings.setupTeams(teamNames({ partners }))} {strings.roomTeams}
              </p>
            )}
            {bots > 0 && (
              <div className="field">
                <span>{strings.roomBot}</span>
                <div className="seat-row">
                  <select
                    name="online-bot"
                    aria-label={strings.botLabel}
                    value={settings.onlineBot}
                    disabled={disabled}
                    onChange={(event) => update({ onlineBot: event.target.value })}
                  >
                    {brains.map((entry) => (
                      <option key={entry.id} value={entry.id} disabled={!brainSupports(entry, variantId)}>
                        {brainSupports(entry, variantId) ? entry.id : strings.botOptionUnavailable(entry.id)}
                      </option>
                    ))}
                  </select>
                  <select
                    name="online-level"
                    aria-label={strings.levelLabel}
                    value={settings.onlineLevel}
                    disabled={disabled || !bot?.levels}
                    onChange={(event) => update({ onlineLevel: Number(event.target.value) })}
                  >
                    {LEVELS.map((level) => (
                      <option key={level} value={level}>
                        {strings.levelName(level)}
                      </option>
                    ))}
                  </select>
                </div>
              </div>
            )}
          </>
        )}
        <ColorField
          value={settings.onlineColor}
          players={players}
          naming={gameNaming(setupVariantId(choice, boards))}
          disabled={disabled}
          onChange={(onlineColor) => update({ onlineColor })}
        />
        <ClockField
          value={settings.onlineClock}
          disabled={disabled}
          name="online-clock"
          onChange={(onlineClock) => update({ onlineClock })}
        />
        {players === 2 && (
          <RoomOddsField
            settings={settings}
            pieces={
              startsTheSame(choice.mode, modes, { kind: settings.onlineLineup, bans: settings.onlineBans }) &&
              !settings.onlineOwnArmies
            }
            disabled={disabled}
            update={update}
          />
        )}
        {countsPoints(choice, variants) && (
          <SeriesField
            checked={settings.onlineSeries}
            name="online-series"
            disabled={disabled}
            onChange={(onlineSeries) => update({ onlineSeries })}
          />
        )}
        <button type="button" className="primary big create-room" disabled={disabled || !ready} onClick={onCreate}>
          {busy === 'creating' ? strings.creatingRoom : strings.createRoom}
        </button>
      </section>

      <details className="online-help">
        <summary>{strings.onlineHelpTitle}</summary>
        {strings.onlineHelp.map((line) => (
          <p key={line} className="hint">
            {line}
          </p>
        ))}
      </details>
    </div>
  );
}

interface RoomHeaderProps {
  room: OnlineRoom;
  /** A game of the room is going on: nobody new can sit down. */
  playing: boolean;
  busy: boolean;
  /** Friends to ask in, while the room waits (roadmap 46). */
  invite?: ReactNode;
  onReconnect: () => void;
  onStart: () => void;
  onRemove: (color: Color) => void;
}

/** Who gives the other what in every game of the room, in words; null without odds. */
export function roomOddsText(room: Pick<OnlineRoom, 'role' | 'view'>): string | null {
  const { odds, people, watching } = room.view;
  if (!odds) return null;
  // The creator comes first in the list; until a guest is there nobody else has a name.
  const giver = people[odds.creator ? 0 : 1];
  const squares = giver?.color === 'Black' ? odds.black : odds.white;
  const parts: string[] = [];
  if (squares?.length) parts.push(strings.roomOddsSquares(squares.map(squareName).join(', ')));
  if (odds.initial_ms !== undefined) parts.push(strings.roomOddsStarts(formatClock(odds.initial_ms)));
  const what = parts.join(', ');
  if (giver?.you && !watching) return strings.roomOddsGivesYou(what);
  return strings.roomOddsGives(giver ? giver.name || colorName(giver.color) : strings.opponent, what);
}

/** The code of the room this app opened while seats are free, who is there, and the state of the
 * connection. */
export function RoomHeader({ room, playing, busy, invite, onReconnect, onStart, onRemove }: RoomHeaderProps) {
  const [copied, setCopied] = useState(false);
  /** The guest whose removal waits for a second click. */
  const [removing, setRemoving] = useState<Color | null>(null);
  const { people, free } = room.view;
  const drafting = room.view.prepare?.drafting === true;
  const hosting = room.role === 'host' && !room.closed;
  const waiting = hosting && free > 0 && !playing && !room.match;
  const others = people.filter((person) => !person.you);
  const oddsText = roomOddsText(room);
  const gone = others.filter((person) => !person.connected).map((person) => person.name || colorName(person.color));
  let action: ReactNode = null;
  if (waiting && others.length > 0) {
    action = (
      <button
        type="button"
        className="primary start-room"
        title={strings.roomStartHint}
        disabled={busy}
        onClick={onStart}
      >
        {strings.roomStart}
      </button>
    );
  }
  return (
    <section className="room-header" data-free={free}>
      <div className="room-variant">
        <span className="hint">{localName(room.view.variant)}</span>
        {room.view.series && <span className="badge room-series">{strings.seriesOption}</span>}
        {room.match && (
          <span className="badge room-rated" data-match={room.match.id}>
            {strings.ladderRoom(tempoName(room.match.tempo))}
          </span>
        )}
      </div>
      {oddsText && !room.closed && (
        <p className="hint room-odds" data-odds={room.view.odds?.creator ? 'creator' : 'guest'}>
          {oddsText}
        </p>
      )}
      {waiting && (
        <div className="room-code-box">
          <span className="hint">{strings.roomCodeTitle}</span>
          <div className="room-code-row">
            <span className="room-code" data-room-code={room.code}>
              {formatRoomCode(room.code)}
            </span>
            <button
              type="button"
              className="copy-code"
              onClick={() => {
                void navigator.clipboard?.writeText(room.code).then(() => setCopied(true));
              }}
            >
              {copied ? strings.copied : strings.copyCode}
            </button>
          </div>
          <p className="hint">{strings.roomCodeHint(free)}</p>
          {invite}
        </div>
      )}
      {!room.closed && (people.length > 2 || free > 0 || drafting) && (
        <div className="room-people">
          <span className="hint">{strings.roomPeople}</span>
          <ul>
            {people.map((person) => (
              <li key={person.color} className="room-person" data-person={person.color}>
                <span className={`color-chip ${colorClass(person.color)}`} aria-hidden="true" />
                <span className="room-person-name">
                  {person.name || colorName(person.color)}
                  {person.you && <small> ({strings.roomYou})</small>}
                  {!person.connected && <span className="badge offline">{strings.offline}</span>}
                  {drafting && (
                    <span
                      className={`badge room-ready${person.ready ? ' ready' : ''}`}
                      data-ready={person.ready ? 'yes' : 'no'}
                    >
                      {person.ready ? strings.roomReady : strings.roomChoosing}
                    </span>
                  )}
                </span>
                {hosting && !person.you && (
                  <button
                    type="button"
                    className={`remove-guest${removing === person.color ? ' danger' : ' ghost'}`}
                    title={strings.roomRemove(person.name || colorName(person.color))}
                    aria-label={strings.roomRemove(person.name || colorName(person.color))}
                    disabled={busy}
                    onClick={() => {
                      if (removing === person.color) {
                        setRemoving(null);
                        onRemove(person.color);
                      } else {
                        setRemoving(person.color);
                      }
                    }}
                  >
                    {removing === person.color ? strings.roomRemoveConfirm : '×'}
                  </button>
                )}
              </li>
            ))}
          </ul>
          {free > 0 && !playing && <p className="hint">{strings.roomFree(free)}</p>}
          {room.view.awaits.length > 0 && (
            <p className="hint room-awaits">
              {strings.roomAwaits(room.view.awaits.map((name) => name || strings.opponent).join(', '))}
            </p>
          )}
          {room.role === 'guest' && !room.view.watching && free > 0 && !playing && (
            <p className="hint">{strings.roomWaitingHost}</p>
          )}
          {action}
        </div>
      )}
      {room.closed && !room.match && (
        <p className="notice warning">{room.removed ? strings.roomRemoved : strings.roomClosed}</p>
      )}
      {room.role === 'guest' && room.via === 'relay' && room.connection === 'open' && !room.closed && (
        <p className="notice relay" data-via="relay">
          {room.match?.hidden ? strings.ladderRelayNotice : strings.relayNotice}
        </p>
      )}
      {room.role === 'guest' && room.via === 'turn' && room.connection === 'open' && !room.closed && (
        <p className="notice relay" data-via="turn">
          {strings.turnNotice}
        </p>
      )}
      {room.warning && !room.closed && <p className="notice warning">{room.warning}</p>}
      {gone.length > 0 && !room.closed && (
        <p className="notice warning">
          {room.match && playing
            ? strings.ladderOpponentGone(gone.join(', '))
            : strings.opponentDisconnected(gone.join(', '))}
        </p>
      )}
      {room.role === 'guest' && room.connection !== 'open' && !room.closed && (
        <div className="notice warning reconnect-box">
          <span>
            {room.match && playing
              ? strings.ladderReconnecting
              : room.connection === 'lost'
                ? strings.connectionLost
                : strings.reconnecting}
          </span>
          <button
            type="button"
            className="primary reconnect"
            disabled={room.connection === 'reconnecting'}
            onClick={onReconnect}
          >
            {strings.reconnect}
          </button>
        </div>
      )}
    </section>
  );
}
