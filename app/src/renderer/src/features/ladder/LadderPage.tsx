import { type FormEvent, useEffect, useState } from 'react';
import {
  type BoardEntry,
  type BoardSpan,
  type CalledOff,
  type LadderCommand,
  type LadderReply,
  type LadderState,
  type MatchInfo,
  type PastGame,
  type Reach,
  ABANDONED,
  BOARD_SPANS,
  FIRST_MOVE_MS,
  LADDERS,
  MAX_NAME,
  NEW_STANDING,
  PROVISIONAL_RD,
  REACHES,
  TEMPOS,
  seasonBefore,
  seasonOf,
} from '../../../../shared/ladder';
import { ChallengeButton } from './Duels';
import { FriendButton, FriendsPanel } from './Friends';
import { PlayerName, ladderName, ratingText, seasonDaysLeft, seasonName, tempoName } from './ladderNames';
import { formatDateTime } from '../../shared/lib/logic';
import type { Settings } from '../../shared/lib/settings';
import { strings } from '../../shared/i18n/strings';

export type RunLadder = (command: LadderCommand) => Promise<LadderReply>;

/** What main says, in the player's language. */
export function ladderError(message: string): string {
  if (message === 'the password is too short') return strings.ladderErrorPassword;
  if (message === 'wrong password') return strings.ladderErrorWrongPassword;
  if (message === 'not a backup' || message === 'not the key of an account') return strings.ladderErrorNotBackup;
  if (message === 'a name is needed') return strings.ladderErrorName;
  if (message === 'nothing to look for') return strings.ladderErrorNothing;
  if (message === 'a rated game is going on') return strings.ladderErrorPlaying;
  if (message === 'there is an account already') return strings.ladderErrorAccount;
  if (message === 'another copy of the app is open') return strings.ladderErrorCopy;
  if (message === 'no such match' || message === 'the challenge is over') return strings.ladderErrorGone;
  if (message === 'the player is not there') return strings.ladderErrorAway;
  if (message === 'not a friend code') return strings.ladderErrorFriendCode;
  if (message === 'that is your own code') return strings.ladderErrorOwnCode;
  if (message === 'the list of friends is full') return strings.ladderErrorFriendsFull;
  if (message === 'not a friend') return strings.ladderErrorNotFriend;
  if (message === 'no such room' || message === 'the invitation is over') return strings.ladderErrorInviteOver;
  return message;
}

interface LadderPageProps {
  state: LadderState | null;
  settings: Settings;
  update: (patch: Partial<Settings>) => void;
  /** Two apps agreed on a game that has not begun yet. */
  match: MatchInfo | null;
  /** In a room: no search can start. */
  inRoom: boolean;
  notice: string | null;
  run: RunLadder;
  onGame: () => void;
}

/** The page shows one of these at a time; who has no account yet sees only the leaderboard. */
const TABS = ['play', 'friends', 'board', 'games'] as const;
type Tab = (typeof TABS)[number];

/** Accounts, ratings and games against strangers (roadmap 42). */
export function LadderPage({ state, settings, update, match, inRoom, notice, run, onGame }: LadderPageProps) {
  const [error, setError] = useState<string | null>(null);
  const [managing, setManaging] = useState(false);
  const [tab, setTab] = useState<Tab>('play');
  const [boardLadder, setBoardLadder] = useState<string>(() => settings.ladderKinds[0] ?? LADDERS[0].id);
  const [span, setSpan] = useState<BoardSpan>('now');
  const act = async (command: LadderCommand): Promise<LadderReply> => {
    setError(null);
    const reply = await run(command);
    if (!reply.ok) setError(ladderError(reply.message));
    return reply;
  };
  const hasState = state !== null;
  // The leaderboard is followed while the page is open.
  useEffect(() => {
    if (!hasState) return undefined;
    void run({ type: 'board', ladder: boardLadder, span });
  }, [hasState, boardLadder, span, run]);
  useEffect(() => () => void run({ type: 'board' }), [run]);

  if (!state) return <div className="club-page ladder" />;
  const { account } = state;
  const tabNames: Record<Tab, string> = {
    play: strings.ladderSearchTitle,
    friends: strings.friendsTitle,
    board: strings.boardTitle,
    games: strings.pastTitle,
  };
  const board = (
    <Leaderboard
      state={state}
      ladder={boardLadder}
      span={span}
      direct={settings.ladderDirect}
      onLadder={setBoardLadder}
      onSpan={setSpan}
      act={act}
    />
  );
  return (
    <div className="club-page ladder" data-ladder-account={account ? account.tag : ''}>
      <header className="club-head">
        <h1 className="page-title">{strings.ladderTitle}</h1>
        {account && (
          <div className="ladder-me">
            <PlayerName player={account} />
            <button
              type="button"
              className="manage-account"
              aria-expanded={managing}
              onClick={() => setManaging(!managing)}
            >
              {managing ? strings.accountClose : strings.accountManage}
            </button>
          </div>
        )}
      </header>
      <p className="hint">{strings.ladderNote}</p>
      {error && (
        <p className="error" role="alert">
          {error}
        </p>
      )}
      {notice && <p className="notice warning ladder-notice">{notice}</p>}
      {state.left && (
        <p className="notice warning ladder-left">
          {strings.ladderLeft(state.left.opponent.name, state.left.before, state.left.after)}
        </p>
      )}
      {account ? (
        <>
          {managing && (
            <AccountPanel state={state} name={account.name} listed={account.listed} reach={account.reach} act={act} />
          )}
          <div className="segmented ladder-tabs" role="tablist" aria-label={strings.ladderTitle}>
            {TABS.map((id) => (
              <button
                key={id}
                type="button"
                role="tab"
                aria-selected={tab === id}
                className={tab === id ? 'active' : ''}
                data-ladder-tab={id}
                onClick={() => setTab(id)}
              >
                {tabNames[id]}
                {id === 'friends' && state.greetings.length > 0 && ` (${state.greetings.length})`}
              </button>
            ))}
          </div>
          {tab === 'play' && (
            <SearchPanel
              state={state}
              settings={settings}
              update={update}
              match={match}
              inRoom={inRoom}
              act={act}
              onGame={onGame}
            />
          )}
          {tab === 'friends' && (
            <FriendsPanel state={state} ladder={boardLadder} direct={settings.ladderDirect} act={act} />
          )}
          {tab === 'board' && board}
          {tab === 'games' && (
            <>
              <Seasons state={state} />
              <PastGames state={state} direct={settings.ladderDirect} act={act} />
            </>
          )}
        </>
      ) : (
        <>
          <NewAccount locked={state.locked} suggested={settings.playerName} act={act} />
          {board}
        </>
      )}
      <details className="online-help ladder-how">
        <summary>{strings.ladderHowTitle}</summary>
        {strings.ladderHow.map((line) => (
          <p key={line} className="hint">
            {line}
          </p>
        ))}
      </details>
    </div>
  );
}

type Act = (command: LadderCommand) => Promise<LadderReply>;

function NewAccount({ locked, suggested, act }: { locked: boolean; suggested: string; act: Act }) {
  const [name, setName] = useState(suggested);
  const create = (event: FormEvent): void => {
    event.preventDefault();
    void act({ type: 'create', name });
  };
  return (
    <section className="club-section new-account">
      {locked ? (
        <>
          <p className="notice warning account-locked">{strings.accountLocked}</p>
          <ForgetButton act={act} />
        </>
      ) : (
        <form className="account-form" onSubmit={create}>
          <h2>{strings.accountCreateTitle}</h2>
          <p className="hint">{strings.accountCreateNote}</p>
          <label className="field">
            <span>{strings.accountName}</span>
            <input
              name="account-name"
              type="text"
              maxLength={MAX_NAME}
              value={name}
              onChange={(event) => setName(event.target.value)}
            />
          </label>
          <button type="submit" className="primary create-account" disabled={name.trim() === ''}>
            {strings.accountCreate}
          </button>
        </form>
      )}
      <details className="advanced restore-account" open={locked}>
        <summary>{strings.accountRestoreTitle}</summary>
        <RestoreForm act={act} />
      </details>
    </section>
  );
}

function RestoreForm({ act }: { act: Act }) {
  const [text, setText] = useState('');
  const [password, setPassword] = useState('');
  const [busy, setBusy] = useState(false);
  const restore = async (event: FormEvent): Promise<void> => {
    event.preventDefault();
    setBusy(true);
    await act({ type: 'restore', text, password });
    setBusy(false);
  };
  return (
    <form className="account-form" onSubmit={(event) => void restore(event)}>
      <label className="field">
        <span>{strings.accountRestoreText}</span>
        <textarea
          name="backup-text"
          rows={3}
          spellCheck={false}
          value={text}
          onChange={(event) => setText(event.target.value)}
        />
      </label>
      <label className="field">
        <span>{strings.accountPassword}</span>
        <input
          name="restore-password"
          type="password"
          autoComplete="off"
          value={password}
          onChange={(event) => setPassword(event.target.value)}
        />
      </label>
      <button type="submit" className="restore" disabled={busy || text.trim() === '' || password === ''}>
        {strings.accountRestore}
      </button>
    </form>
  );
}

function ForgetButton({ act }: { act: Act }) {
  const [sure, setSure] = useState(false);
  return (
    <div className="account-forget">
      <button
        type="button"
        className={`forget-account${sure ? ' danger' : ''}`}
        onClick={() => {
          if (sure) {
            void act({ type: 'forget' });
            return;
          }
          setSure(true);
          setTimeout(() => setSure(false), 4000);
        }}
      >
        {sure ? strings.accountForgetConfirm : strings.accountForget}
      </button>
      <p className="hint">{strings.accountForgetHint}</p>
    </div>
  );
}

function AccountPanel({
  state,
  name,
  listed,
  reach,
  act,
}: {
  state: LadderState;
  name: string;
  listed: boolean;
  reach: Reach;
  act: Act;
}) {
  const [newName, setNewName] = useState(name);
  const [password, setPassword] = useState('');
  const [backup, setBackup] = useState<string | null>(null);
  const [copied, setCopied] = useState(false);
  const makeBackup = async (event: FormEvent): Promise<void> => {
    event.preventDefault();
    setCopied(false);
    const reply = await act({ type: 'backup', password });
    if (reply.ok && reply.text) {
      setBackup(reply.text);
      setPassword('');
    }
  };
  return (
    <section className="club-section account-panel">
      <form
        className="account-form"
        onSubmit={(event) => {
          event.preventDefault();
          void act({ type: 'rename', name: newName });
        }}
      >
        <label className="field">
          <span>{strings.accountName}</span>
          <span className="account-row">
            <input
              name="account-rename"
              type="text"
              maxLength={MAX_NAME}
              value={newName}
              onChange={(event) => setNewName(event.target.value)}
            />
            <button
              type="submit"
              className="rename-account"
              disabled={newName.trim() === '' || newName.trim() === name || state.playing}
            >
              {strings.accountRename}
            </button>
          </span>
        </label>
        <p className="hint">{strings.accountTagHint}</p>
      </form>
      <label className="toggle">
        <input
          name="account-listed"
          type="checkbox"
          checked={listed}
          onChange={(event) => void act({ type: 'list', listed: event.target.checked })}
        />
        <span className="toggle-text">
          {strings.accountListed}
          <span className="hint">{strings.accountListedHint}</span>
        </span>
      </label>
      <label className="field account-reach">
        <span>{strings.accountReach}</span>
        <select
          name="account-reach"
          value={reach}
          disabled={!listed}
          onChange={(event) => void act({ type: 'reach', reach: event.target.value as Reach })}
        >
          {REACHES.map((entry) => (
            <option key={entry} value={entry}>
              {strings.accountReaches[entry]}
            </option>
          ))}
        </select>
        <span className="hint">{listed ? strings.accountReachHint : strings.accountReachUnlisted}</span>
      </label>
      <form className="account-form" onSubmit={(event) => void makeBackup(event)}>
        <h3>{strings.accountBackupTitle}</h3>
        <p className="hint">{strings.accountBackupHint}</p>
        <label className="field">
          <span>{strings.accountPassword}</span>
          <span className="account-row">
            <input
              name="backup-password"
              type="password"
              autoComplete="new-password"
              value={password}
              onChange={(event) => setPassword(event.target.value)}
            />
            <button type="submit" className="make-backup" disabled={password === ''}>
              {strings.accountBackup}
            </button>
          </span>
        </label>
        {backup && (
          <>
            <p className="notice">{strings.accountBackupReady}</p>
            <textarea name="backup-made" rows={4} readOnly value={backup} onFocus={(event) => event.target.select()} />
            <button
              type="button"
              className="copy-backup"
              onClick={() => void navigator.clipboard?.writeText(backup).then(() => setCopied(true))}
            >
              {copied ? strings.copied : strings.copyCode}
            </button>
          </>
        )}
      </form>
      <div>
        <h3>{strings.accountBlocked}</h3>
        {state.blocked.length === 0 ? (
          <p className="hint">{strings.accountBlockedNone}</p>
        ) : (
          <ul className="blocked-list">
            {state.blocked.map((entry) => (
              <li key={entry.player}>
                <PlayerName player={entry} />
                <button
                  type="button"
                  className="unblock"
                  onClick={() => void act({ type: 'block', player: entry.player, name: entry.name, blocked: false })}
                >
                  {strings.accountUnblock}
                </button>
              </li>
            ))}
          </ul>
        )}
      </div>
      {!state.playing && <ForgetButton act={act} />}
    </section>
  );
}

const toggled = (list: readonly string[], entry: string, order: readonly { id: string }[]): string[] =>
  order.map(({ id }) => id).filter((id) => (id === entry ? !list.includes(id) : list.includes(id)));

function SearchPanel({
  state,
  settings,
  update,
  match,
  inRoom,
  act,
  onGame,
}: {
  state: LadderState;
  settings: Settings;
  update: (patch: Partial<Settings>) => void;
  match: MatchInfo | null;
  inRoom: boolean;
  act: Act;
  onGame: () => void;
}) {
  const { search } = state;
  const { ladderKinds: kinds, ladderTempos: tempos, ladderDirect: direct } = settings;
  if (state.playing) {
    return (
      <section className="club-section search-panel" data-search="playing">
        <p className="notice">{strings.ladderPlaying}</p>
        <button type="button" className="primary to-game" onClick={onGame}>
          {strings.ladderToGame}
        </button>
      </section>
    );
  }
  if (search) {
    const found = match ? strings.ladderFound(match.opponent.name, ratingText(match.opponent)) : strings.ladderPairing;
    return (
      <section
        className="club-section search-panel"
        data-search={search.pairing ? 'pairing' : 'looking'}
        data-brokers={search.brokers}
        aria-live="polite"
      >
        <div className="search-state">
          <span className="searching-dot" aria-hidden="true" />
          <strong>{search.pairing ? found : strings.ladderSearching}</strong>
          <Elapsed since={search.since} />
        </div>
        <p className="meta search-what">
          {search.ladders.map(ladderName).join(', ')} · {search.tempos.map(tempoName).join(', ')}
        </p>
        <p className="hint search-count">
          {search.brokers === 0 ? strings.ladderNoBrokers : strings.ladderSearchingCount(search.others, search.fitting)}
        </p>
        <p className="hint">{strings.ladderSearchHint}</p>
        <button type="button" className="stop-search" onClick={() => void act({ type: 'stop' })}>
          {strings.ladderStop}
        </button>
      </section>
    );
  }
  return (
    <section className="club-section search-panel" data-search="idle">
      <h2>{strings.ladderSearchTitle}</h2>
      <fieldset className="pick-field">
        <legend>{strings.ladderKinds}</legend>
        <div className="picks">
          {LADDERS.map(({ id }) => {
            const standing = state.standings[id] ?? NEW_STANDING;
            return (
              <label key={id} className={`pick${kinds.includes(id) ? ' active' : ''}`}>
                <input
                  type="checkbox"
                  name="ladder-kind"
                  value={id}
                  className="sr-only"
                  checked={kinds.includes(id)}
                  onChange={() => update({ ladderKinds: toggled(kinds, id, LADDERS) })}
                />
                <span className="pick-name">{ladderName(id)}</span>
                <span className="pick-note" data-rating={standing.rating}>
                  {ratingText(standing)}
                </span>
              </label>
            );
          })}
        </div>
      </fieldset>
      <fieldset className="pick-field">
        <legend>{strings.ladderTempos}</legend>
        <div className="picks">
          {TEMPOS.map(({ id }) => (
            <label key={id} className={`pick${tempos.includes(id) ? ' active' : ''}`}>
              <input
                type="checkbox"
                name="ladder-tempo"
                value={id}
                className="sr-only"
                checked={tempos.includes(id)}
                onChange={() => update({ ladderTempos: toggled(tempos, id, TEMPOS) })}
              />
              <span className="pick-name">{tempoName(id)}</span>
            </label>
          ))}
        </div>
      </fieldset>
      <label className="toggle">
        <input
          name="ladder-direct"
          type="checkbox"
          checked={direct}
          onChange={(event) => update({ ladderDirect: event.target.checked })}
        />
        <span className="toggle-text">
          {strings.ladderDirect}
          <span className="hint">{strings.ladderDirectHint}</span>
        </span>
      </label>
      <p className="hint">{strings.ladderRules}</p>
      {inRoom && <p className="notice warning">{strings.ladderInRoom}</p>}
      <button
        type="button"
        className="primary big find-game"
        disabled={inRoom || kinds.length === 0 || tempos.length === 0}
        onClick={() => void act({ type: 'search', ladders: kinds, tempos, direct })}
      >
        {strings.ladderSearch}
      </button>
    </section>
  );
}

/** Minutes and seconds since `since`, a time of `Date.now()`. */
function Elapsed({ since }: { since: number }) {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    const timer = setInterval(() => setNow(Date.now()), 1000);
    return () => clearInterval(timer);
  }, []);
  const seconds = Math.max(0, Math.floor((now - since) / 1000));
  return <span className="elapsed">{`${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, '0')}`}</span>;
}

/** What the player did this season, and in those before. */
function Seasons({ state }: { state: LadderState }) {
  const season = seasonOf(Date.now());
  const now = state.seasons.filter((record) => record.season === season);
  const before = state.seasons.filter((record) => record.season !== season);
  if (state.seasons.length === 0) return null;
  const table = (records: LadderState['seasons'], dated: boolean) => (
    <table className="board-table season-table">
      <thead>
        <tr>
          {dated && <th scope="col">{strings.seasonOne}</th>}
          <th scope="col">{strings.seasonKind}</th>
          <th scope="col" className="number">
            {strings.boardGames}
          </th>
          <th scope="col" className="number">
            {strings.seasonResults}
          </th>
          <th scope="col" className="number">
            {strings.boardRating}
          </th>
          <th scope="col" className="number">
            {strings.seasonBest}
          </th>
        </tr>
      </thead>
      <tbody>
        {records.map((record) => (
          <tr key={`${record.season} ${record.ladder}`} data-season-row={`${record.season} ${record.ladder}`}>
            {dated && <td>{seasonName(record.season)}</td>}
            <td>{ladderName(record.ladder)}</td>
            <td className="number">{record.games}</td>
            <td className="number">
              {record.wins} – {record.draws} – {record.losses}
            </td>
            <td className="number">
              {record.from} → {record.to}
            </td>
            <td className="number">{record.best}</td>
          </tr>
        ))}
      </tbody>
    </table>
  );
  return (
    <section className="club-section seasons" data-season={season}>
      <h2>{strings.seasonOwn(seasonName(season))}</h2>
      {now.length === 0 ? <p className="meta">{strings.seasonNone}</p> : table(now, false)}
      {before.length > 0 && (
        <details className="advanced season-past">
          <summary>{strings.seasonPast}</summary>
          {table(before, true)}
        </details>
      )}
    </section>
  );
}

function Leaderboard({
  state,
  ladder,
  span,
  direct,
  onLadder,
  onSpan,
  act,
}: {
  state: LadderState;
  ladder: string;
  span: BoardSpan;
  /** The setting: connect the two computers directly. */
  direct: boolean;
  onLadder: (ladder: string) => void;
  onSpan: (span: BoardSpan) => void;
  act: Act;
}) {
  const board = state.board?.ladder === ladder && state.board.span === span ? state.board : null;
  const entries = board?.entries ?? [];
  const now = Date.now();
  const season = seasonOf(now);
  const note = {
    now: strings.boardNow(seasonName(season), seasonDaysLeft(season, now)),
    last: strings.boardLast(seasonName(seasonBefore(season))),
    all: strings.boardAll,
  }[span];
  const empty = { now: strings.boardEmptyNow, last: strings.boardEmptyLast, all: strings.boardEmpty }[span];
  const block = (entry: BoardEntry): void =>
    void act({ type: 'block', player: entry.player, name: entry.name, blocked: true });
  return (
    <section
      className="club-section leaderboard"
      data-board={ladder}
      data-board-span={span}
      data-board-entries={entries.length}
    >
      <header className="club-head">
        <h2>{strings.boardTitle}</h2>
        <select
          name="board-ladder"
          aria-label={strings.boardKind}
          value={ladder}
          onChange={(event) => onLadder(event.target.value)}
        >
          {LADDERS.map(({ id }) => (
            <option key={id} value={id}>
              {ladderName(id)}
            </option>
          ))}
        </select>
      </header>
      <div className="segmented three board-spans" role="radiogroup" aria-label={strings.boardSpan}>
        {BOARD_SPANS.map((entry) => (
          <button
            key={entry}
            type="button"
            role="radio"
            aria-checked={span === entry}
            className={span === entry ? 'active' : ''}
            data-span={entry}
            onClick={() => onSpan(entry)}
          >
            {strings.boardSpans[entry]}
          </button>
        ))}
      </div>
      <p className="hint board-note">{note}</p>
      {entries.length === 0 ? (
        <p className="meta board-empty">{board && board.brokers > 0 ? empty : strings.boardWaiting}</p>
      ) : (
        <table className="board-table">
          <thead>
            <tr>
              <th scope="col">#</th>
              <th scope="col">{strings.boardPlayer}</th>
              <th scope="col" className="number">
                {strings.boardRating}
              </th>
              <th scope="col" className="number">
                {span === 'all' ? strings.boardGames : strings.boardSeasonGames}
              </th>
              <th scope="col" className="number" title={strings.boardOpponentsHint}>
                {strings.boardOpponents}
              </th>
              <th />
            </tr>
          </thead>
          <tbody>
            {entries.map((entry, index) => (
              <tr
                key={entry.player}
                className={entry.you ? 'you' : ''}
                data-player={entry.tag}
                data-games={entry.games}
              >
                <td>{index + 1}</td>
                <td>
                  <PlayerName player={entry} />
                  {entry.you && <span className="badge">{strings.boardYou}</span>}
                </td>
                <td className="number">{ratingText(entry.standing)}</td>
                <td className="number" title={entry.more ? strings.boardMoreHint : undefined}>
                  {entry.games}
                  {entry.more && '+'}
                </td>
                <td className="number">{entry.opponents}</td>
                <td className="number">
                  {!entry.you && state.account && (
                    <span className="board-actions">
                      {state.here.includes(entry.player) && (
                        <ChallengeButton
                          player={entry}
                          ladder={ladder}
                          disabled={state.playing || state.duel !== null}
                          direct={direct}
                          act={act}
                        />
                      )}
                      <FriendButton player={entry} state={state} act={act} />
                      <button
                        type="button"
                        className="ghost block-player"
                        title={strings.boardBlockHint(entry.name)}
                        onClick={() => block(entry)}
                      >
                        {strings.boardBlock}
                      </button>
                    </span>
                  )}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
      {entries.some((entry) => entry.standing.rd > PROVISIONAL_RD) && <p className="hint">{strings.boardSure}</p>}
      {state.account && entries.some((entry) => !entry.you) && <p className="hint">{strings.duelWho}</p>}
    </section>
  );
}

function PastGames({ state, direct, act }: { state: LadderState; direct: boolean; act: Act }) {
  const { games, here, blocked } = state;
  /** Whom to offer another game: beside the latest one against them. */
  const latest = new Map([...games].reverse().map((game) => [game.opponent.player, game.id]));
  return (
    <section className="club-section past-games" data-past={games.length}>
      <h2>{strings.pastTitle}</h2>
      {games.length === 0 ? (
        <p className="meta">{strings.pastNone}</p>
      ) : (
        <ul className="history">
          {games.map((game) => (
            <li key={game.id} data-history={game.result}>
              <span className={`result ${game.result}`}>
                {game.result === 'win'
                  ? strings.statsWins
                  : game.result === 'loss'
                    ? strings.statsLosses
                    : strings.statsDraws}
              </span>
              <span className="history-text">
                <strong>
                  <PlayerName player={game.opponent} /> ({game.opponentRating})
                </strong>
                <span>
                  {ladderName(game.ladder)} · {tempoName(game.tempo)} · {formatDateTime(new Date(game.at))}
                </span>
              </span>
              {/* One cell of the row, however many buttons there are. */}
              <span className="past-side">
                {latest.get(game.opponent.player) === game.id &&
                  here.includes(game.opponent.player) &&
                  !blocked.some((entry) => entry.player === game.opponent.player) && (
                    <ChallengeButton
                      player={game.opponent}
                      ladder={game.ladder}
                      disabled={state.playing || state.duel !== null}
                      direct={direct}
                      act={act}
                    />
                  )}
                {latest.get(game.opponent.player) === game.id && (
                  <FriendButton player={game.opponent} state={state} act={act} />
                )}
                <span className="past-rating">
                  {game.before} → {game.after}
                </span>
              </span>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

/** Offers to call the game off once the opponent has made no first move for a minute. Mounted when
 * their first turn begins. */
export function CallOff({ onCallOff }: { onCallOff: () => void }) {
  const [late, setLate] = useState(false);
  /** The answer is a matter of a second; without one the player may ask again. */
  const [asked, setAsked] = useState(false);
  useEffect(() => {
    const timer = setTimeout(() => setLate(true), FIRST_MOVE_MS);
    return () => clearTimeout(timer);
  }, []);
  useEffect(() => {
    if (!asked) return undefined;
    const timer = setTimeout(() => setAsked(false), 5000);
    return () => clearTimeout(timer);
  }, [asked]);
  if (!late) return null;
  return (
    <section className="card ladder-idle">
      <p>{strings.ladderIdle}</p>
      <div className="draw-offer-actions">
        <button
          type="button"
          className="call-off"
          disabled={asked}
          onClick={() => {
            setAsked(true);
            onCallOff();
          }}
        >
          {strings.ladderCallOff}
        </button>
      </div>
    </section>
  );
}

/** What became of a rated game that did not count. */
export function LadderOff({ why, busy, onAgain }: { why: CalledOff; busy: boolean; onAgain: () => void }) {
  return (
    <section className="card ladder-result" data-off={why}>
      <p>{strings.ladderOff[why]}</p>
      <div className="draw-offer-actions">
        <button type="button" className="primary find-next" disabled={busy} onClick={onAgain}>
          {strings.ladderAgain}
        </button>
      </div>
    </section>
  );
}

/** What a rated game brought, over the moves of it. */
export function LadderResult({
  game,
  sure,
  blocked,
  busy,
  onAgain,
  onBlock,
}: {
  game: PastGame;
  /** The rating is settled by now. */
  sure: boolean;
  blocked: boolean;
  busy: boolean;
  onAgain: () => void;
  onBlock: () => void;
}) {
  const left =
    game.reason === ABANDONED ? (game.result === 'win' ? strings.ladderWonLeft : strings.ladderLostLeft) : null;
  return (
    <section className="card ladder-result" data-counted={game.result} data-rating-after={game.after}>
      {left && <strong className="ladder-left-text">{left}</strong>}
      <p className="ladder-change">{strings.ladderRated(game.before, game.after, sure)}</p>
      <div className="draw-offer-actions">
        <button type="button" className="primary find-next" disabled={busy} onClick={onAgain}>
          {strings.ladderAgain}
        </button>
        <button type="button" className="ghost block-opponent" disabled={blocked} onClick={onBlock}>
          {blocked ? strings.ladderBlocked : strings.ladderBlock}
        </button>
      </div>
    </section>
  );
}
