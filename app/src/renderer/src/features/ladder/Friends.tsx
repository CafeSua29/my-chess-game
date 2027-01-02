// The list of friends (roadmap 46): on the page of ratings, in the room one opened, and the cards of
// invitations. It is kept on this computer; no server knows it.
import { type FormEvent, useState } from 'react';
import {
  type LadderCommand,
  type LadderReply,
  type LadderState,
  type PlayerRef,
  type RoomInvite,
  LADDERS,
  friendCode,
  readFriendCode,
} from '../../../../shared/ladder';
import { ChallengeButton, Countdown } from './Duels';
import { PlayerName, ladderName } from './ladderNames';
import { strings } from '../../shared/i18n/strings';

type Act = (command: LadderCommand) => Promise<LadderReply>;

/** Puts a player met elsewhere on the list. Nothing when they are on it, or blocked. */
export function FriendButton({ player, state, act }: { player: PlayerRef; state: LadderState; act: Act }) {
  const known = [...state.friends, ...state.blocked].some((entry) => entry.player === player.player);
  if (known || !state.account || state.account.player === player.player) return null;
  return (
    <button
      type="button"
      className="ghost add-friend"
      title={strings.friendAddHint(player.name)}
      onClick={() => void act({ type: 'friend', player: player.player, name: player.name, friend: true })}
    >
      {strings.friendAdd}
    </button>
  );
}

/** Whether the app of a friend is open and may be reached. */
function Presence({ here }: { here: boolean }) {
  return (
    <span className={`presence${here ? ' here' : ''}`} data-here={here ? 'yes' : 'no'}>
      {here ? strings.friendHere : strings.friendAway}
    </span>
  );
}

function RemoveButton({ friend, act }: { friend: PlayerRef; act: Act }) {
  const [sure, setSure] = useState(false);
  return (
    <button
      type="button"
      className={`remove-friend ${sure ? 'danger' : 'ghost'}`}
      title={strings.friendRemoveHint(friend.name)}
      onClick={() => {
        if (sure) {
          void act({ type: 'friend', player: friend.player, name: friend.name, friend: false });
          return;
        }
        setSure(true);
        setTimeout(() => setSure(false), 4000);
      }}
    >
      {sure ? strings.friendRemoveConfirm : strings.friendRemove}
    </button>
  );
}

/** The list itself: the player's own code, a field for the code of somebody else, and who is there. */
export function FriendsPanel({
  state,
  ladder,
  direct,
  act,
}: {
  state: LadderState;
  /** The kind of chess first offered for a challenge. */
  ladder: string;
  direct: boolean;
  act: Act;
}) {
  const [text, setText] = useState('');
  const [wrong, setWrong] = useState(false);
  const [copied, setCopied] = useState(false);
  const [kind, setKind] = useState(ladder);
  if (!state.account) return null;
  const own = friendCode(state.account);
  const add = async (event: FormEvent): Promise<void> => {
    event.preventDefault();
    const friend = readFriendCode(text);
    setWrong(!friend);
    if (!friend) return;
    const reply = await act({ type: 'friend', player: friend.player, name: friend.name, friend: true });
    if (reply.ok) setText('');
  };
  const anyHere = state.friends.some((friend) => state.here.includes(friend.player));
  return (
    <section className="club-section friends" data-friends={state.friends.length}>
      <header className="club-head">
        <h2>{strings.friendsTitle}</h2>
        {anyHere && (
          <select
            name="friend-ladder"
            aria-label={strings.boardKind}
            title={strings.boardKind}
            value={kind}
            onChange={(event) => setKind(event.target.value)}
          >
            {LADDERS.map(({ id }) => (
              <option key={id} value={id}>
                {ladderName(id)}
              </option>
            ))}
          </select>
        )}
      </header>
      {state.greetings.map((player) => (
        <div key={player.player} className="notice greeting" data-greeting={player.tag}>
          <span>
            <PlayerName player={player} /> {strings.friendGreets}
          </span>
          <span className="board-actions">
            <button
              type="button"
              className="primary add-back"
              onClick={() => void act({ type: 'friend', player: player.player, name: player.name, friend: true })}
            >
              {strings.friendAdd}
            </button>
            <button
              type="button"
              className="ghost dismiss-greeting"
              onClick={() => void act({ type: 'dismiss', player: player.player })}
            >
              {strings.friendDismiss}
            </button>
          </span>
        </div>
      ))}
      {state.friends.length === 0 ? (
        <p className="meta">{strings.friendsNone}</p>
      ) : (
        <ul className="friend-list">
          {state.friends.map((friend) => {
            const here = state.here.includes(friend.player);
            return (
              <li key={friend.player} data-friend={friend.tag}>
                <PlayerName player={friend} />
                <Presence here={here} />
                <span className="board-actions">
                  {here && (
                    <ChallengeButton
                      player={friend}
                      ladder={kind}
                      disabled={state.playing || state.duel !== null}
                      direct={direct}
                      act={act}
                    />
                  )}
                  <RemoveButton friend={friend} act={act} />
                </span>
              </li>
            );
          })}
        </ul>
      )}
      <form className="account-form" onSubmit={(event) => void add(event)}>
        <label className="field">
          <span>{strings.friendCodeLabel}</span>
          <span className="account-row">
            <input
              name="friend-code"
              type="text"
              spellCheck={false}
              autoComplete="off"
              maxLength={200}
              value={text}
              placeholder={strings.friendCodePlaceholder}
              onChange={(event) => {
                setText(event.target.value);
                setWrong(false);
              }}
            />
            <button type="submit" className="add-friend-code" disabled={text.trim() === ''}>
              {strings.friendAdd}
            </button>
          </span>
        </label>
        {wrong && (
          <p className="error" role="alert">
            {strings.ladderErrorFriendCode}
          </p>
        )}
        <label className="field">
          <span>{strings.friendOwnCode}</span>
          <span className="account-row">
            <input name="own-friend-code" type="text" readOnly value={own} onFocus={(event) => event.target.select()} />
            <button
              type="button"
              className="copy-friend-code"
              onClick={() => void navigator.clipboard?.writeText(own).then(() => setCopied(true))}
            >
              {copied ? strings.copied : strings.copyCode}
            </button>
          </span>
          <span className="hint">{strings.friendOwnCodeHint}</span>
        </label>
      </form>
      <p className="hint">{strings.friendsHint}</p>
    </section>
  );
}

/** In the room this player opened, while it waits: asks the friends whose apps are open. */
export function InviteFriends({
  state,
  code,
  variant,
  act,
}: {
  state: LadderState | null;
  code: string;
  variant: string;
  act: Act;
}) {
  if (!state?.account || state.friends.length === 0) return null;
  const invited = new Map(state.invited.map((entry) => [entry.player, entry.step]));
  const shown = state.friends.filter((friend) => state.here.includes(friend.player) || invited.has(friend.player));
  return (
    <div className="invite-friends" data-friends-here={shown.length}>
      <span className="hint">{strings.inviteTitle}</span>
      {shown.length === 0 ? (
        <p className="hint">
          {state.account.listed && state.account.reach !== 'off' ? strings.inviteNone : strings.inviteUnreachable}
        </p>
      ) : (
        <ul className="friend-list">
          {shown.map((friend) => {
            const step = invited.get(friend.player);
            const waits = step === 'sent' || step === 'shown' || step === 'coming';
            return (
              <li key={friend.player} data-invite={friend.tag} data-step={step ?? ''}>
                <PlayerName player={friend} />
                {step && (
                  <span className="invite-step" role="status">
                    {strings.inviteSteps[step]}
                  </span>
                )}
                {!waits && (
                  <button
                    type="button"
                    className="invite-friend"
                    disabled={!state.here.includes(friend.player)}
                    onClick={() =>
                      void act({ type: 'invite', player: friend.player, name: friend.name, code, variant })
                    }
                  >
                    {step ? strings.inviteAgain : strings.inviteSend}
                  </button>
                )}
              </li>
            );
          })}
        </ul>
      )}
    </div>
  );
}

/** A friend asks this player into a room. */
export function InviteCard({
  invite,
  variant,
  blocked,
  onAnswer,
}: {
  invite: RoomInvite;
  /** What is played there, in words. */
  variant: string;
  /** Why it cannot be accepted now. */
  blocked: string | null;
  onAnswer: (accept: boolean) => void;
}) {
  return (
    <section className="duel-card" data-room-invite={invite.from.tag} role="alert">
      <p>
        <PlayerName player={invite.from} /> {strings.inviteAsks}
      </p>
      <p className="meta">
        {variant} <Countdown until={invite.until} />
      </p>
      {blocked && <p className="hint">{blocked}</p>}
      <div className="duel-actions">
        <button
          type="button"
          className="primary accept-invite"
          disabled={blocked !== null}
          onClick={() => onAnswer(true)}
        >
          {strings.inviteAccept}
        </button>
        <button type="button" className="decline-invite" onClick={() => onAnswer(false)}>
          {strings.duelDecline}
        </button>
      </div>
    </section>
  );
}
