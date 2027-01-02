import { useEffect, useState } from 'react';
import {
  type DuelEnd,
  type DuelView,
  type LadderCommand,
  type LadderReply,
  type LadderState,
  type Offer,
  type PlayerRef,
  TEMPOS,
} from '../../../../shared/ladder';
import { InviteCard } from './Friends';
import { PlayerName, ladderName, ratingText, tempoName } from './ladderNames';
import { strings } from '../../shared/i18n/strings';

type Act = (command: LadderCommand) => Promise<LadderReply>;

/** What became of the last challenge. */
export interface DuelOver {
  name: string;
  mine: boolean;
  why: DuelEnd;
}

/** The time left until `until`, "0:42". */
export function Countdown({ until }: { until: number }) {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    const timer = setInterval(() => setNow(Date.now()), 1000);
    return () => clearInterval(timer);
  }, []);
  const seconds = Math.max(0, Math.ceil((until - now) / 1000));
  return <span className="countdown">{`${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, '0')}`}</span>;
}

const terms = (game: { ladder: string; tempo: string }): string =>
  `${ladderName(game.ladder)} · ${tempoName(game.tempo)}`;

function OfferCard({
  offer,
  direct,
  blocked,
  act,
}: {
  offer: Offer;
  direct: boolean;
  blocked: string | null;
  act: Act;
}) {
  const answer = (accept: boolean): void => void act({ type: 'answer', id: offer.id, accept, direct });
  return (
    <section className="duel-card" data-offer={offer.from.tag} role="alert">
      <p>
        <PlayerName player={offer.from} /> ({ratingText(offer)}) {strings.duelAsks}
      </p>
      <p className="meta">
        {terms(offer)} <Countdown until={offer.until} />
      </p>
      {blocked && <p className="hint">{blocked}</p>}
      <div className="duel-actions">
        <button type="button" className="primary accept-duel" disabled={blocked !== null} onClick={() => answer(true)}>
          {strings.duelAccept}
        </button>
        <button type="button" className="decline-duel" onClick={() => answer(false)}>
          {strings.duelDecline}
        </button>
      </div>
    </section>
  );
}

function OwnDuel({ duel, act }: { duel: DuelView; act: Act }) {
  return (
    <section className="duel-card" data-duel={duel.step} aria-live="polite">
      <p className="duel-state">
        <span className="searching-dot" aria-hidden="true" />
        {strings.duelSteps[duel.step](duel.with.name)}
      </p>
      <p className="meta">
        {terms(duel)} {duel.step === 'shown' && <Countdown until={duel.until} />}
      </p>
      <div className="duel-actions">
        <button type="button" className="withdraw-duel" onClick={() => void act({ type: 'withdraw' })}>
          {duel.step === 'pairing' ? strings.duelCancel : strings.duelWithdraw}
        </button>
      </div>
    </section>
  );
}

/** Challenges, on whatever page the player is: those that wait for an answer, the player's own, and
 * what became of the last one (roadmap 43); and the invitations of friends (roadmap 46). */
export function DuelBox({
  state,
  over,
  direct,
  inRoom,
  act,
  variantName,
  onInvite,
  onSeen,
}: {
  state: LadderState | null;
  over: DuelOver | null;
  /** The setting: connect the two computers directly. */
  direct: boolean;
  /** In a room with friends, which a rated game would end. */
  inRoom: boolean;
  act: Act;
  /** What is played in a friend's room, by the id of the variant. */
  variantName: (id: string) => string;
  onInvite: (id: string, accept: boolean) => void;
  /** The player has read what became of it. */
  onSeen: () => void;
}) {
  const duel = state?.duel ?? null;
  const offers = state?.offers ?? [];
  const invites = state?.invites ?? [];
  if (!duel && offers.length === 0 && invites.length === 0 && !over) return null;
  return (
    <aside className="duel-box" aria-label={strings.duelTitle}>
      {offers.map((offer) => (
        <OfferCard
          key={offer.id}
          offer={offer}
          direct={direct}
          blocked={inRoom ? strings.duelInRoom : null}
          act={act}
        />
      ))}
      {invites.map((invite) => (
        <InviteCard
          key={invite.id}
          invite={invite}
          variant={variantName(invite.variant)}
          blocked={inRoom ? strings.inviteInRoom : state?.playing ? strings.ladderErrorPlaying : null}
          onAnswer={(accept) => onInvite(invite.id, accept)}
        />
      ))}
      {duel && <OwnDuel duel={duel} act={act} />}
      {over && !duel && (
        <section className="duel-card" data-duel-over={over.why} role="status">
          <p>{strings.duelOver[over.why](over.name)}</p>
          <div className="duel-actions">
            <button type="button" className="close-duel" onClick={onSeen}>
              {strings.accountClose}
            </button>
          </div>
        </section>
      )}
    </aside>
  );
}

/** The button beside a player who can be challenged; it asks for the time before anything is sent. */
export function ChallengeButton({
  player,
  ladder,
  disabled,
  direct,
  act,
}: {
  player: PlayerRef;
  ladder: string;
  disabled: boolean;
  direct: boolean;
  act: Act;
}) {
  const [open, setOpen] = useState(false);
  if (!open) {
    return (
      <button
        type="button"
        className="challenge-player"
        disabled={disabled}
        title={strings.duelHint(player.name)}
        onClick={() => setOpen(true)}
      >
        {strings.duelChallenge}
      </button>
    );
  }
  return (
    <span className="challenge-tempos" role="group" aria-label={strings.duelPickTempo}>
      {TEMPOS.map(({ id }) => (
        <button
          key={id}
          type="button"
          className="challenge-tempo"
          data-tempo={id}
          disabled={disabled}
          aria-label={tempoName(id)}
          title={tempoName(id)}
          onClick={() => {
            setOpen(false);
            void act({ type: 'challenge', player: player.player, name: player.name, ladder, tempo: id, direct });
          }}
        >
          {id}
        </button>
      ))}
      <button
        type="button"
        className="ghost close-tempos"
        aria-label={strings.accountClose}
        title={strings.accountClose}
        onClick={() => setOpen(false)}
      >
        ×
      </button>
    </span>
  );
}
