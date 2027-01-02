// Friends (roadmap 46): the players this one keeps on a list of their own, on this computer only. No
// server knows who is whose friend. A friend whose app says it is there (challenge.ts) can be asked
// into the room this player has open, and can be told that they were put on the list. Both go to the
// friend's door, sealed like a challenge and signed by the account that sends them.
import {
  type Invited,
  type InviteStep,
  type PlayerRef,
  type RoomInvite,
  ID_BYTES,
  KEY_BYTES,
  SIGNATURE_BYTES,
  cleanName,
  isBytes,
  isHex,
  isVariantId,
} from '../../shared/ladder';
import { normalizeRoomCode } from '../../shared/room-code';
import type { Book } from './book';
import { sign, tagOf, verify } from './keys';
import { newMatchId } from './matchmaker';

const RESEND_MS = 2000;
/** Without a word from the other app for this long, the friend is not there. */
export const HEARD_WITHIN_MS = 12_000;
/** An invitation lapses after this long: the room may be full or closed by then. */
export const INVITE_MS = 120_000;
export const MAX_INVITES = 5;
export const MAX_GREETINGS = 5;
/** Strangers get so many signatures checked in ten seconds. */
const CHECKS = 20;
const CHECKS_WITHIN_MS = 10_000;
const MAX_SEEN = 200;

type Reply = 'heard' | 'coming' | 'declined' | 'busy' | 'stranger' | 'silent';
const REPLIES: readonly Reply[] = ['heard', 'coming', 'declined', 'busy', 'stranger', 'silent'];

export interface FriendHooks {
  /** Sends a sealed note from the door of this player to the door `to`. */
  send(to: string, note: Record<string, unknown>): void;
  /** The door of `player`, when their app says it is there. */
  doorOf(player: string): string | undefined;
  /** This player's own door. */
  door(): string;
  /** Whether others may reach this player, and whether nothing keeps them from a game now. */
  open(): { listening: boolean; free: boolean };
  changed(): void;
}

/** An invitation on its way. */
interface Sent {
  invited: Invited;
  to: string;
  note: Record<string, unknown>;
  until: number;
  sentAt: number;
}

interface Received {
  invite: RoomInvite;
  /** The door of who sent it. */
  from: string;
}

export class Friends {
  private readonly sent = new Map<string, Sent>();
  private readonly received = new Map<string, Received>();
  private readonly greeted = new Map<string, PlayerRef>();
  /** What was answered to invitations that are over: the answer may have been lost. */
  private readonly answered = new Map<string, Reply>();
  private readonly checked: number[] = [];
  private timer: ReturnType<typeof setInterval> | undefined;

  constructor(
    private readonly book: Book,
    private readonly hooks: FriendHooks,
    private readonly now: () => number = Date.now,
  ) {}

  // ---------- what the player does ----------

  /** Puts `player` on the list and lets them know, when they are there. */
  add(player: string, name: string): void {
    this.book.befriend(player, name, true);
    this.greeted.delete(player);
    const account = this.book.me;
    const to = this.hooks.doorOf(player);
    if (account && to) this.hooks.send(to, this.signed('friend', { m: newMatchId(), name: this.book.name, to }));
    this.hooks.changed();
  }

  remove(player: string, name: string): void {
    this.book.befriend(player, name, false);
    this.forget(player);
  }

  /** The player does not want to put who greeted them on the list. */
  dismiss(player: string): void {
    if (this.greeted.delete(player)) this.hooks.changed();
  }

  /** Asks a friend into the room `code`, in which `variant` is played: the id of a variant, or "". */
  invite(player: string, name: string, code: string, variant: string): void {
    const room = normalizeRoomCode(code);
    const to = this.hooks.doorOf(player);
    if (!this.book.isFriend(player)) throw new Error('not a friend');
    if (!room || !isVariantId(variant)) throw new Error('no such room');
    if (!to || this.book.isBlocked(player)) throw new Error('the player is not there');
    for (const [id, other] of this.sent) if (other.invited.player === player) this.sent.delete(id);
    const m = newMatchId();
    const sent: Sent = {
      invited: { player, name, step: 'sent' },
      to,
      note: this.signed('invite', { m, code: room, variant, name: this.book.name, to }),
      until: this.now() + HEARD_WITHIN_MS,
      sentAt: this.now(),
    };
    this.sent.set(m, sent);
    this.hooks.send(to, sent.note);
    this.keepTime();
    this.hooks.changed();
  }

  /** The room is closed or full: nobody has to answer any more. */
  uninvite(): void {
    if (this.sent.size === 0) return;
    for (const [m, { to, invited }] of this.sent)
      if (invited.step === 'sent' || invited.step === 'shown') this.hooks.send(to, { t: 'uninvite', m });
    this.sent.clear();
    this.keepTime();
    this.hooks.changed();
  }

  /** Accepts the invitation `id` or says no; returns the way into the room. */
  answer(id: string, accept: boolean): string {
    const held = this.received.get(id);
    if (!held) throw new Error('the invitation is over');
    this.finish(id, accept ? 'coming' : 'declined');
    this.hooks.changed();
    return held.invite.code;
  }

  /** Nothing of `player` is heard any more. */
  forget(player: string): void {
    for (const [id, { invite }] of this.received) if (invite.from.player === player) this.received.delete(id);
    for (const [id, { invited }] of this.sent) if (invited.player === player) this.sent.delete(id);
    this.greeted.delete(player);
    this.hooks.changed();
  }

  /** The account is gone. */
  clear(): void {
    this.uninvite();
    this.received.clear();
    this.greeted.clear();
    this.keepTime();
  }

  // ---------- what the page shows ----------

  get invites(): RoomInvite[] {
    return [...this.received.values()].map(({ invite }) => invite);
  }

  get invited(): Invited[] {
    return [...this.sent.values()].map(({ invited }) => ({ ...invited }));
  }

  get greetings(): PlayerRef[] {
    return [...this.greeted.values()];
  }

  /** The door has to be listened at: an answer may come. */
  get waiting(): boolean {
    return [...this.sent.values()].some(({ invited }) => invited.step === 'sent' || invited.step === 'shown');
  }

  // ---------- at the door ----------

  /** A note at the door that is not about a challenge, from the door `from`. */
  onNote(from: string, m: string, note: Record<string, unknown>): void {
    if (note.t === 'invite') this.onInvite(from, m, note);
    else if (note.t === 'friend') this.onFriend(note);
    else if (note.t === 'uninvite') {
      if (this.received.get(m)?.from !== from) return;
      this.received.delete(m);
      this.hooks.changed();
    } else if (note.t === 'room') this.onReply(from, m, note.how);
  }

  private onInvite(from: string, m: string, note: Record<string, unknown>): void {
    const answer = (how: Reply): void => this.hooks.send(from, { t: 'room', m, how });
    if (this.received.get(m)?.from === from) {
      answer('heard');
      return;
    }
    const said = this.answered.get(m);
    if (said) {
      answer(said);
      return;
    }
    const { listening, free } = this.hooks.open();
    if (!listening) return;
    const sender = this.reads('invite', note);
    if (!sender || typeof note.code !== 'string' || !isVariantId(note.variant)) return;
    const code = normalizeRoomCode(note.code);
    if (!code) return;
    // A room connects the two computers: only somebody the player knows may ask for that.
    if (!this.book.isFriend(sender.player)) {
      this.remember(m, 'stranger');
      answer('stranger');
      return;
    }
    if (!free || this.received.size >= MAX_INVITES) {
      answer('busy');
      return;
    }
    for (const [id, held] of this.received) if (held.invite.from.player === sender.player) this.received.delete(id);
    this.received.set(m, {
      from,
      invite: { id: m, from: sender, code, variant: note.variant, until: this.now() + INVITE_MS },
    });
    answer('heard');
    this.keepTime();
    this.hooks.changed();
  }

  private onFriend(note: Record<string, unknown>): void {
    if (!this.hooks.open().listening || this.greeted.size >= MAX_GREETINGS) return;
    const sender = this.reads('friend', note);
    if (!sender || this.book.isFriend(sender.player) || this.greeted.has(sender.player)) return;
    this.greeted.set(sender.player, sender);
    this.hooks.changed();
  }

  private onReply(from: string, m: string, how: unknown): void {
    const sent = this.sent.get(m);
    if (!sent || sent.to !== from || !REPLIES.includes(how as Reply)) return;
    const { invited } = sent;
    if (how === 'heard') {
      if (invited.step !== 'sent') return;
      sent.until = this.now() + INVITE_MS;
      this.step(sent, 'shown');
    } else if (invited.step === 'sent' || invited.step === 'shown')
      this.step(sent, how === 'silent' ? 'away' : (how as InviteStep));
  }

  // ---------- inside ----------

  private step(sent: Sent, step: InviteStep): void {
    sent.invited.step = step;
    this.keepTime();
    this.hooks.changed();
  }

  private signed(kind: 'invite' | 'friend', content: Record<string, unknown>): Record<string, unknown> {
    const account = this.book.me;
    if (!account) throw new Error('there is no account');
    const note = { t: kind, player: account.player, ...content };
    return { ...note, sig: sign(account, kind, note) };
  }

  /** Who signed `note` for this door; null when it was somebody else, or nobody this player hears. */
  private reads(kind: 'invite' | 'friend', note: Record<string, unknown>): PlayerRef | null {
    const { sig, ...signed } = note;
    const { player, name, to } = signed;
    // Meant for another door: somebody passes on what they were told.
    if (to !== this.hooks.door() || !isBytes(player, KEY_BYTES) || !isBytes(sig, SIGNATURE_BYTES)) return null;
    if (typeof name !== 'string' || name === '' || cleanName(name) !== name || !isHex(signed.m, ID_BYTES)) return null;
    // Who is blocked is not told so.
    if (player === this.book.me?.player || this.book.isBlocked(player) || !this.mayCheck()) return null;
    return verify(player, kind, signed, sig) ? { player, tag: tagOf(player), name } : null;
  }

  private mayCheck(): boolean {
    const now = this.now();
    while (this.checked.length > 0 && now - this.checked[0] > CHECKS_WITHIN_MS) this.checked.shift();
    if (this.checked.length >= CHECKS) return false;
    this.checked.push(now);
    return true;
  }

  private remember(m: string, how: Reply): void {
    this.answered.set(m, how);
    for (const old of this.answered.keys()) {
      if (this.answered.size <= MAX_SEEN) break;
      this.answered.delete(old);
    }
  }

  private finish(id: string, how: Reply): void {
    const held = this.received.get(id);
    if (!held) return;
    this.received.delete(id);
    this.remember(id, how);
    this.hooks.send(held.from, { t: 'room', m: id, how });
    this.keepTime();
  }

  private keepTime(): void {
    if (this.waiting || this.received.size > 0) this.timer ??= setInterval(() => this.tick(), 500);
    else {
      clearInterval(this.timer);
      this.timer = undefined;
    }
  }

  private tick(): void {
    const now = this.now();
    let changed = false;
    for (const [id, { invite }] of [...this.received]) {
      if (now < invite.until) continue;
      this.finish(id, 'silent');
      changed = true;
    }
    for (const sent of this.sent.values()) {
      const { step } = sent.invited;
      if (step !== 'sent' && step !== 'shown') continue;
      if (now >= sent.until) {
        sent.invited.step = 'away';
        changed = true;
      } else if (step === 'sent' && now - sent.sentAt >= RESEND_MS) {
        sent.sentAt = now;
        this.hooks.send(sent.to, sent.note);
      }
    }
    this.keepTime();
    if (changed) this.hooks.changed();
  }
}
