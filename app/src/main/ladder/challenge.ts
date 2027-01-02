// Challenges (roadmap 43): one player asks another, seen on the leaderboard, for a rated game. Who
// looks at the leaderboard asks on the brokers who can be challenged; the apps whose player allows
// it answer, with the address of their door. What is said at a door is sealed. Once a challenge is
// accepted, the matchmaker sets the game up as it does after a search, but with that player only.
import {
  type Card,
  type DuelEnd,
  type DuelView,
  type Offer,
  type PlayerRef,
  ID_BYTES,
  KEY_BYTES,
  SIGNATURE_BYTES,
  isBytes,
  isFields,
  isHex,
  parseWant,
  readJson,
} from '../../shared/ladder';
import type { Book } from './book';
import { type Meeting, newMeeting, openFrom, reachable, sealFor, sign, tagOf, verify } from './keys';
import { type Appointment, type Seek, type Terms, TOPIC, isSeek, newMatchId, newTerms, topicFor } from './matchmaker';

const WHO_TOPIC = `${TOPIC}/open/who`;
const HERE_TOPIC = `${TOPIC}/open/here`;

/** Who looks at a leaderboard asks this often who can be challenged, */
const ASK_EVERY_MS = 20_000;
/** which is answered after a random moment, not more often than this, */
const ANSWER_WITHIN_MS = 1500;
const ANSWER_AGAIN_MS = 10_000;
/** and an answer is good for this long: two questions may get lost. */
const HERE_LASTS_MS = 50_000;
const MAX_PRESENT = 1000;

const RESEND_MS = 2000;
/** Without a word from the other app for this long, the player is not there. */
export const HEARD_WITHIN_MS = 12_000;
/** How long the other player has to answer, */
export const ANSWER_MS = 60_000;
/** and how much longer this app waits for what they said: the clocks run apart by the way there. */
const ANSWER_LATE_MS = 5000;

export const MAX_OFFERS = 5;
/** Somebody who was refused may ask again after this long. */
export const REST_MS = 120_000;
/** Checking a challenge takes some twenty signatures: strangers get so many of them in ten seconds. */
const CHECKS = 20;
const CHECKS_WITHIN_MS = 10_000;
const MAX_ANSWERED = 100;

type Refusal = 'declined' | 'busy' | 'silent' | 'away';
const isRefusal = (value: unknown): value is Refusal =>
  value === 'declined' || value === 'busy' || value === 'silent' || value === 'away';

type Note =
  | { t: 'dare'; m: string; want: string; seek: Seek; sig: string; card: Card }
  | { t: 'withdraw'; m: string }
  | { t: 'heard'; m: string }
  | { t: 'refuse'; m: string; why: Refusal };

/** An offer and the way back to who made it. */
interface Held {
  offer: Offer;
  want: string;
  seek: Seek;
}

/** The game this player asked for, or agreed to. */
interface Duel {
  mine: boolean;
  m: string;
  with: PlayerRef;
  want: string;
  /** Where the other app hears notes about it. */
  to: string;
  terms: Terms;
  step: 'sent' | 'shown';
  until: number;
  sentAt: number;
}

export interface DuelHooks {
  publish(topic: string, text: string): void;
  /** Hands the game to the matchmaker. */
  meet(appointment: Appointment): void;
  /** Takes it away from there again. */
  drop(): void;
  /** The matchmaker is setting the game up. */
  pairing(): boolean;
  /** A note at the door that is not about a challenge, from the door `from` (friends.ts). */
  note?(from: string, m: string, note: Record<string, unknown>): void;
  /** Whether an answer to such a note is awaited at the door. */
  awaits?(): boolean;
  over(end: { name: string; mine: boolean; why: DuelEnd }): void;
  changed(): void;
}

export class Duels {
  /** The address others find this player at. It stays the same while the app runs. */
  private readonly door: Meeting = newMeeting();
  /** The player may be challenged, */
  private listening = false;
  /** and nothing keeps them from it. */
  private free = false;
  private watching = false;
  /** `k`: the door of the player, "" when they left. */
  private readonly present = new Map<string, { k: string; at: number; heard: number }>();
  private readonly offers = new Map<string, Held>();
  private readonly resting = new Map<string, number>();
  /** What was said to challenges that are over: the answer may have been lost. */
  private readonly answered = new Map<string, Refusal>();
  private readonly checked: number[] = [];
  private duel: Duel | null = null;
  private nextAsk = 0;
  private saidHere = 0;
  private lastAt = 0;
  private answering: ReturnType<typeof setTimeout> | undefined;
  private timer: ReturnType<typeof setInterval> | undefined;

  constructor(
    private readonly book: Book,
    private readonly protocol: number,
    private readonly hooks: DuelHooks,
    private readonly now: () => number = Date.now,
  ) {}

  /** What to listen to, beside what the matchmaker does. */
  get topics(): string[] {
    const door =
      this.listening || (this.duel !== null && !this.duel.mine) || this.hooks.awaits?.()
        ? [topicFor(this.door.publicKey)]
        : [];
    return [...(this.listening ? [WHO_TOPIC] : []), ...door, ...(this.watching ? [HERE_TOPIC] : [])];
  }

  /** The door of this player, and that of `player` when their app says it is there. */
  get address(): string {
    return this.door.publicKey;
  }

  doorOf(player: string): string | undefined {
    return this.present.get(player)?.k || undefined;
  }

  /** Whether others may reach the player, and whether nothing keeps them from a game now. */
  get open(): { listening: boolean; free: boolean } {
    return { listening: this.listening, free: this.free };
  }

  /** Sends a sealed note from the player's door to the door `to`. */
  sendFromDoor(to: string, note: object): void {
    this.send(this.door, to, note);
  }

  /** `listening`: the player may be challenged; `free`: right now; `watching`: a leaderboard is open. */
  set(listening: boolean, free: boolean, watching: boolean): void {
    const before = { listening: this.listening, free: this.free, watching: this.watching };
    if (before.listening === listening && before.free === free && before.watching === watching) return;
    Object.assign(this, { listening, free, watching });
    const was = before.listening && before.free;
    const open = listening && free;
    if (was && !open) this.sayGone();
    else if (open && !was) this.sayHere();
    if (before.listening && !listening) this.refuseAll('away');
    else if (before.free && !free) this.refuseAll('busy');
    if (!watching) this.present.clear();
    else if (!before.watching) this.nextAsk = 0;
    this.keepTime();
  }

  /** The brokers are there (again). */
  connected(): void {
    this.nextAsk = 0;
    if (this.listening && this.free) this.sayHere();
    if (this.duel?.mine && this.duel.step === 'sent') this.sendDare(this.duel);
  }

  // ---------- what the player does ----------

  /** Asks `player` for a game of `want`. */
  challenge(player: string, name: string, want: string, direct: boolean): void {
    const parsed = parseWant(want);
    const door = this.present.get(player)?.k;
    if (!parsed) throw new Error('nothing to look for');
    // They asked for the same first.
    const theirs = [...this.offers.values()].find((held) => held.seek.player === player && held.want === want);
    if (theirs) {
      this.accept(theirs.offer.id, direct);
      return;
    }
    if (!door || this.book.isBlocked(player)) throw new Error('the player is not there');
    this.leave();
    const terms = newTerms(this.book, this.protocol, [want], direct);
    const m = newMatchId();
    this.duel = {
      mine: true,
      m,
      with: { player, tag: tagOf(player), name },
      want,
      to: door,
      terms,
      step: 'sent',
      until: this.now() + HEARD_WITHIN_MS,
      sentAt: 0,
    };
    // From now on: their app sends the invitation as soon as they accept.
    this.hooks.meet({ terms, match: m, want, player });
    this.sendDare(this.duel);
    this.keepTime();
    this.hooks.changed();
  }

  accept(id: string, direct: boolean): void {
    const held = this.offers.get(id);
    if (!held) throw new Error('the challenge is over');
    const { offer, seek, want } = held;
    this.offers.delete(id);
    this.leave();
    this.refuseAll('busy');
    const terms = newTerms(this.book, this.protocol, [want], direct);
    this.duel = {
      mine: false,
      m: id,
      with: offer.from,
      want,
      to: seek.k,
      terms,
      step: 'shown',
      until: offer.until,
      sentAt: 0,
    };
    this.hooks.meet({ terms, match: id, want, player: seek.player, invites: seek });
    this.keepTime();
    this.hooks.changed();
  }

  decline(id: string): void {
    const held = this.offers.get(id);
    if (!held) return;
    this.resting.set(held.seek.player, this.now() + REST_MS);
    this.refuse(held, 'declined');
    this.hooks.changed();
  }

  /** Takes back the game this player asked for or agreed to, as long as it has not begun. */
  leave(): void {
    const { duel } = this;
    if (!duel) return;
    this.duel = null;
    this.tell(duel, duel.mine ? { t: 'withdraw', m: duel.m } : { t: 'refuse', m: duel.m, why: 'away' });
    this.hooks.drop();
    this.hooks.changed();
  }

  /** Nothing of `player` is heard any more. */
  forget(player: string): void {
    for (const [id, held] of this.offers) if (held.seek.player === player) this.offers.delete(id);
    if (this.duel?.with.player === player) this.leave();
    this.hooks.changed();
  }

  // ---------- what becomes of it ----------

  /** The game began. */
  begun(): void {
    this.duel = null;
    this.keepTime();
  }

  /** The matchmaker could not set the game up. */
  missed(silent: boolean): void {
    this.end(silent ? 'away' : 'failed');
  }

  view(): DuelView | null {
    const { duel } = this;
    const parsed = duel && parseWant(duel.want);
    if (!duel || !parsed) return null;
    return {
      mine: duel.mine,
      with: duel.with,
      ladder: parsed.ladder.id,
      tempo: parsed.tempo.id,
      step: this.hooks.pairing() ? 'pairing' : duel.step,
      until: duel.until,
    };
  }

  get offered(): Offer[] {
    return [...this.offers.values()].map((held) => held.offer);
  }

  /** The players who can be challenged now. */
  get here(): string[] {
    const own = this.book.me?.player;
    return [...this.present]
      .filter(([player, { k }]) => k !== '' && player !== own && !this.book.isBlocked(player))
      .map(([player]) => player);
  }

  /** Returns whether the message was one about challenges. */
  onMessage(topic: string, text: string): boolean {
    if (topic === WHO_TOPIC) {
      this.answerWho();
      return true;
    }
    if (topic === HERE_TOPIC) {
      this.onHere(readJson(text));
      return true;
    }
    if (topic === topicFor(this.door.publicKey)) {
      this.onDoor(readJson(text));
      return true;
    }
    // The address of a challenge: the matchmaker listens there too, for the invitation.
    if (this.duel?.mine && topic === topicFor(this.duel.terms.meeting.publicKey))
      this.onAnswer(this.duel, readJson(text));
    return false;
  }

  // ---------- who is there ----------

  private answerWho(): void {
    if (!this.listening || !this.free || this.answering) return;
    // Who asks too early after another hears it later, not never.
    const rest = Math.max(0, this.saidHere + ANSWER_AGAIN_MS - this.now());
    this.answering = setTimeout(
      () => {
        this.answering = undefined;
        if (this.listening && this.free) this.sayHere();
      },
      rest + Math.random() * ANSWER_WITHIN_MS,
    );
  }

  private sayHere(): void {
    const account = this.book.me;
    if (!account) return;
    this.saidHere = this.now();
    this.say({ t: 'here', k: this.door.publicKey, player: account.player, protocol: this.protocol, at: this.stamp() });
  }

  private sayGone(): void {
    const account = this.book.me;
    if (account) this.say({ t: 'gone', player: account.player, at: this.stamp() });
  }

  private say(message: Record<string, unknown>): void {
    const account = this.book.me;
    if (account) this.hooks.publish(HERE_TOPIC, JSON.stringify({ ...message, sig: sign(account, 'here', message) }));
  }

  /** Later than the last one, even within one tick of the clock. */
  private stamp(): number {
    this.lastAt = Math.max(this.now(), this.lastAt + 1);
    return this.lastAt;
  }

  private onHere(value: unknown): void {
    if (!this.watching || !isFields(value)) return;
    const { sig, ...signed } = value;
    const { t, player, at } = signed;
    if ((t !== 'here' && t !== 'gone') || !isBytes(player, KEY_BYTES) || !isBytes(sig, SIGNATURE_BYTES)) return;
    if (typeof at !== 'number' || !Number.isSafeInteger(at) || player === this.book.me?.player) return;
    const known = this.present.get(player);
    // One that came before, by another broker or from somebody who kept it.
    if (known && known.at >= at) return;
    if (!known && this.present.size >= MAX_PRESENT) return;
    if (!verify(player, 'here', signed, sig)) return;
    const open =
      t === 'here' &&
      signed.protocol === this.protocol &&
      isBytes(signed.k, KEY_BYTES) &&
      reachable(this.door, signed.k);
    this.present.set(player, { k: open ? (signed.k as string) : '', at, heard: this.now() });
    if ((known?.k ?? '') !== (this.present.get(player)?.k ?? '')) this.hooks.changed();
  }

  // ---------- at the door ----------

  private onDoor(value: unknown): void {
    if (!isFields(value) || !isBytes(value.f, KEY_BYTES) || typeof value.b !== 'string') return;
    const from = value.f;
    const note = openFrom(this.door, from, value.b);
    if (!isFields(note) || !isHex(note.m, ID_BYTES)) return;
    if (note.t === 'dare') this.onDare(from, note.m, note);
    else if (note.t === 'withdraw') this.onWithdraw(from, note.m);
    else this.hooks.note?.(from, note.m, note);
  }

  private onDare(from: string, m: string, note: Record<string, unknown>): void {
    const answer = (reply: Note): void => this.send(this.door, from, reply);
    const known = this.offers.get(m);
    if (known) {
      if (known.seek.k === from) answer({ t: 'heard', m });
      return;
    }
    // Accepted already: the invitation is on its way.
    if (this.duel?.m === m) return;
    const said = this.answered.get(m);
    if (said) {
      answer({ t: 'refuse', m, why: said });
      return;
    }
    if (!this.listening) return;
    if (!this.free) {
      answer({ t: 'refuse', m, why: 'busy' });
      return;
    }
    if (!this.mayCheck()) return;
    const { seek, sig, want, card } = note;
    const parsed = typeof want === 'string' ? parseWant(want) : null;
    if (
      !parsed ||
      !isSeek(seek) ||
      seek.k !== from ||
      seek.protocol !== this.protocol ||
      !seek.wants.includes(want as string)
    )
      return;
    if (typeof sig !== 'string' || !verify(seek.player, 'seek', seek, sig) || seek.player === this.book.me?.player)
      return;
    // Who is blocked is not told so.
    if (this.book.isBlocked(seek.player)) return;
    if ((this.resting.get(seek.player) ?? 0) > this.now()) {
      answer({ t: 'refuse', m, why: 'declined' });
      return;
    }
    if (this.book.judge(card) !== 'good') return;
    const { player, name, ladder, standing } = card as Card;
    if (player !== seek.player || ladder !== parsed.ladder.id) return;
    const offer: Offer = {
      id: m,
      from: { player, tag: tagOf(player), name },
      rating: standing.rating,
      rd: standing.rd,
      ladder,
      tempo: parsed.tempo.id,
      until: this.now() + ANSWER_MS,
    };
    const { duel } = this;
    if (duel?.mine && duel.with.player === player && duel.want === want && !this.hooks.pairing()) {
      // The two asked each other for the same game: it is agreed, and one of them sets it up.
      answer({ t: 'heard', m });
      if ((this.book.me?.player ?? '') > player) return;
      this.offers.set(m, { offer, want, seek });
      this.accept(m, duel.terms.seek.direct);
      return;
    }
    // Everybody has one challenge at a time: the newest.
    for (const [id, held] of this.offers) if (held.seek.player === player) this.offers.delete(id);
    if (this.offers.size >= MAX_OFFERS) {
      answer({ t: 'refuse', m, why: 'busy' });
      return;
    }
    this.offers.set(m, { offer, want: want as string, seek });
    answer({ t: 'heard', m });
    this.keepTime();
    this.hooks.changed();
  }

  private onWithdraw(from: string, m: string): void {
    if (this.offers.get(m)?.seek.k === from) {
      this.offers.delete(m);
      this.hooks.changed();
    } else if (this.duel && !this.duel.mine && this.duel.m === m && this.duel.to === from) {
      this.hooks.drop();
      this.end('away');
    }
  }

  private mayCheck(): boolean {
    const now = this.now();
    while (this.checked.length > 0 && now - this.checked[0] > CHECKS_WITHIN_MS) this.checked.shift();
    if (this.checked.length >= CHECKS) return false;
    this.checked.push(now);
    return true;
  }

  private refuse(held: Held, why: Refusal): void {
    const m = held.offer.id;
    this.offers.delete(m);
    this.answered.set(m, why);
    for (const old of this.answered.keys()) {
      if (this.answered.size <= MAX_ANSWERED) break;
      this.answered.delete(old);
    }
    this.send(this.door, held.seek.k, { t: 'refuse', m, why });
  }

  private refuseAll(why: Refusal): void {
    if (this.offers.size === 0) return;
    for (const held of [...this.offers.values()]) this.refuse(held, why);
    this.hooks.changed();
  }

  // ---------- the player's own ----------

  private onAnswer(duel: Duel, value: unknown): void {
    if (!isFields(value) || value.f !== duel.to || typeof value.b !== 'string') return;
    const note = openFrom(duel.terms.meeting, duel.to, value.b);
    if (!isFields(note) || note.m !== duel.m) return;
    if (note.t === 'heard' && duel.step === 'sent') {
      duel.step = 'shown';
      duel.until = this.now() + ANSWER_MS;
      this.hooks.changed();
    } else if (note.t === 'refuse' && isRefusal(note.why)) {
      this.hooks.drop();
      this.end(note.why);
    }
  }

  private sendDare(duel: Duel): void {
    const parsed = parseWant(duel.want);
    if (!parsed) return;
    duel.sentAt = this.now();
    const { seek, sig } = duel.terms;
    this.tell(duel, { t: 'dare', m: duel.m, want: duel.want, seek, sig, card: this.book.card(parsed.ladder.id) });
  }

  /** The game came to nothing. */
  private end(why: DuelEnd): void {
    const { duel } = this;
    if (!duel) return;
    this.duel = null;
    this.keepTime();
    this.hooks.over({ name: duel.with.name, mine: duel.mine, why });
    this.hooks.changed();
  }

  // ---------- inside ----------

  /** A note to the other player of `duel`. */
  private tell(duel: Duel, note: Note): void {
    this.send(duel.mine ? duel.terms.meeting : this.door, duel.to, note);
  }

  private send(as: Meeting, to: string, note: object): void {
    if (!reachable(as, to)) return;
    this.hooks.publish(topicFor(to), JSON.stringify({ f: as.publicKey, b: sealFor(as, to, note) }));
  }

  private keepTime(): void {
    const needed = this.watching || this.duel !== null || this.offers.size > 0;
    if (needed) this.timer ??= setInterval(() => this.tick(), 500);
    else {
      clearInterval(this.timer);
      this.timer = undefined;
    }
  }

  private tick(): void {
    const now = this.now();
    let changed = false;
    for (const held of [...this.offers.values()]) {
      if (now < held.offer.until) continue;
      this.refuse(held, 'silent');
      changed = true;
    }
    for (const [player, until] of this.resting) if (now >= until) this.resting.delete(player);
    for (const [player, { k, heard }] of this.present) {
      if (now - heard <= HERE_LASTS_MS) continue;
      this.present.delete(player);
      changed ||= k !== '';
    }
    if (this.watching && now >= this.nextAsk) {
      this.nextAsk = now + ASK_EVERY_MS;
      this.hooks.publish(WHO_TOPIC, '{}');
    }
    const { duel } = this;
    if (duel?.mine && !this.hooks.pairing()) {
      if (duel.step === 'sent' && now >= duel.until) {
        this.tell(duel, { t: 'withdraw', m: duel.m });
        this.hooks.drop();
        this.end('away');
      } else if (duel.step === 'shown' && now >= duel.until + ANSWER_LATE_MS) {
        this.hooks.drop();
        this.end('silent');
      } else if (duel.step === 'sent' && now - duel.sentAt >= RESEND_MS) this.sendDare(duel);
    }
    this.keepTime();
    if (changed) this.hooks.changed();
  }
}
