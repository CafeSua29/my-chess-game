// Finding an opponent without a server. Everybody who looks for a game says so every few seconds
// on one topic of the public brokers; of two that fit, the one with the smaller search key invites
// the other. From there on they talk sealed for each other's search key, so that nobody else learns
// the code of their room. Every message may be lost or come twice: it is sent again until the next
// step came, and a step that came before is answered again.
import { bytesToHex } from '@noble/hashes/utils.js';
import {
  type Card,
  type Contract,
  type Ladder,
  type MatchInfo,
  type SearchView,
  type SideName,
  type Tempo,
  ID_BYTES,
  KEY_BYTES,
  LADDERS,
  SIGNATURE_BYTES,
  canonical,
  isBytes,
  isContract,
  isFields,
  isHex,
  parseWant,
  readJson,
  wantId,
} from '../../shared/ladder';
import { normalizeRoomCode } from '../../shared/room-code';
import type { Book } from './book';
import { type Meeting, hash, newMeeting, openFrom, reachable, sealFor, sign, tagOf, verify } from './keys';
import { contractSigned, sameStanding, signContract } from './proof';

export const TOPIC = 'fogchess/ladder/v1';
const SEEK_TOPIC = `${TOPIC}/seek`;
export const topicFor = (key: string): string => `${TOPIC}/to/${key}`;

const SEEK_EVERY_MS = 3000;
/** With many searching everybody says so less often: the brokers limit the messages of a client. */
const SEEK_SLOWER_FROM = 40;
/** Not heard for this long: the search ended. */
const SEEK_LASTS_MS = 12_000;
/** Time to hear who else is there before the first invitation. */
const LISTEN_FIRST_MS = 1500;
const RESEND_MS = 2000;
const INVITE_LASTS_MS = 9000;
/** From the acceptance until the room is open: the other app has to reach the brokers first. */
const ROOM_LASTS_MS = 45_000;
/** From the open room until the guest is in it. */
const JOIN_LASTS_MS = 80_000;
/** Somebody a game could not be set up with is left alone for this long, */
const AVOID_MS = 60_000;
/** and somebody who was busy with another, or did not answer, for this long. */
const BUSY_MS = 10_000;
const MAX_OTHERS = 1000;
/** The contract is dated by the other app's clock; this is only to refuse nonsense. */
const MAX_CLOCK_DIFFERENCE_MS = 2 * 24 * 3600 * 1000;

/** The ratings may be this far apart at first, and this much more with every second of waiting. */
const GAP_AT_FIRST = 100;
const GAP_PER_SECOND = 15;
/** After this long anybody will do. */
const ANYBODY_AFTER_MS = 45_000;

export interface Seek {
  t: 'seek';
  /** The key of this search, and its address. */
  k: string;
  player: string;
  /** Version of the game protocol: the two apps must speak the same. */
  protocol: number;
  wants: string[];
  /** Rating on each ladder it looks for. */
  ratings: Record<string, number>;
  direct: boolean;
}

interface Other {
  seek: Seek;
  text: string;
  heard: number;
  /** When it began to search, by this computer's clock. */
  since: number;
}

type Whisper =
  | { t: 'invite'; m: string; want: string; seek: Seek; sig: string; card: Card }
  | { t: 'accept'; m: string; card: Card }
  | { t: 'no'; m: string }
  | { t: 'room'; m: string; code: string; contract: Contract; sig: string };

/** A game being set up with the search `with`. */
interface Pairing {
  m: string;
  with: string;
  player: string;
  ladder: Ladder;
  tempo: Tempo;
  step: 'inviting' | 'opening' | 'room-open' | 'accepted' | 'joining';
  /** Until when this step may last. */
  until: number;
  /** Sent again until the next step. */
  repeat?: { whisper: Whisper; at: number };
  theirs?: Card;
  mine: Card;
  direct: boolean;
}

/** What somebody looks for, signed, and the key to talk about it. */
export interface Terms {
  meeting: Meeting;
  seek: Seek;
  sig: string;
}

/** A game two people agreed on by a challenge (challenge.ts). */
export interface Appointment {
  terms: Terms;
  match: string;
  want: string;
  player: string;
  /** The other player's terms, for the app that sets the game up; without them it waits for the
   * invitation. */
  invites?: Seek;
}

/** Both agreed: what the online layer needs to run the game. */
export interface Agreed {
  role: 'host' | 'guest';
  contract: Contract;
  side: SideName;
  /** The other player's signature under the contract; a host gets it over the connection. */
  theirs?: string;
  match: MatchInfo;
}

export interface MatchmakerHooks {
  publish(topic: string, text: string): void;
  /** The topics this search listens to changed. */
  listen(topics: string[]): void;
  matched(agreed: Agreed): void;
  /** The game that was being set up will not take place; the search goes on. */
  unmatched(): void;
  /** The game of an appointment will not take place. `silent`: the other app did not even answer. */
  missed(silent: boolean): void;
  changed(): void;
}

export const isSeek = (value: unknown): value is Seek =>
  isFields(value) &&
  value.t === 'seek' &&
  isBytes(value.k, KEY_BYTES) &&
  isBytes(value.player, KEY_BYTES) &&
  Number.isInteger(value.protocol) &&
  Array.isArray(value.wants) &&
  value.wants.length > 0 &&
  value.wants.length <= 64 &&
  value.wants.every((want) => typeof want === 'string' && want.length <= 60) &&
  isFields(value.ratings) &&
  Object.values(value.ratings).every((rating) => Number.isInteger(rating)) &&
  typeof value.direct === 'boolean';

export const newMatchId = (): string => bytesToHex(crypto.getRandomValues(new Uint8Array(ID_BYTES)));

/** Terms for a game of any of `wants`, under a new key. */
export function newTerms(book: Book, protocol: number, wants: string[], direct: boolean): Terms {
  const account = book.me;
  if (!account) throw new Error('there is no account');
  const meeting = newMeeting();
  const ladders = new Set(wants.flatMap((want) => parseWant(want)?.ladder.id ?? []));
  const seek: Seek = {
    t: 'seek',
    k: meeting.publicKey,
    player: account.player,
    protocol,
    wants,
    ratings: Object.fromEntries([...ladders].map((id) => [id, book.standing(id).rating])),
    direct,
  };
  return { meeting, seek, sig: sign(account, 'seek', seek) };
}

/** Of two searches, who has White: settled by both keys, chosen by neither player. */
export function whiteOf(a: string, b: string): string {
  const [first, second] = a < b ? [a, b] : [b, a];
  return parseInt(hash([first, second]).slice(0, 2), 16) % 2 === 0 ? first : second;
}

export class Matchmaker {
  private meeting: Meeting | null = null;
  private seek: Seek | null = null;
  private seekSignature = '';
  private ladders: string[] = [];
  private tempos: string[] = [];
  private began = 0;
  private nextSeek = 0;
  private readonly others = new Map<string, Other>();
  private readonly avoided = new Map<string, number>();
  private pairing: Pairing | null = null;
  /** Set: this is no search but one game with one player. */
  private appointment: Appointment | null = null;
  private timer: ReturnType<typeof setInterval> | undefined;

  constructor(
    private readonly book: Book,
    private readonly protocol: number,
    private readonly hooks: MatchmakerHooks,
    private readonly now: () => number = Date.now,
  ) {}

  get searching(): boolean {
    return this.meeting !== null;
  }

  /** A game is being set up: the ratings it was agreed on must stay as they are. */
  get pairingUp(): boolean {
    return this.pairing !== null;
  }

  view(brokers: number): SearchView | null {
    if (!this.meeting || this.appointment) return null;
    return {
      ladders: this.ladders,
      tempos: this.tempos,
      since: this.began,
      others: this.others.size,
      fitting: [...this.others.values()].filter((other) => this.common(other.seek).length > 0).length,
      brokers,
      pairing: this.pairing !== null && this.pairing.step !== 'inviting',
    };
  }

  /** Starts to look for a game of any of `ladders` at any of `tempos`. */
  start(ladders: readonly string[], tempos: readonly string[], direct: boolean): void {
    this.stop();
    const wants = ladders
      .flatMap((ladder) => tempos.map((pace) => wantId(ladder, pace)))
      .filter((want) => parseWant(want) !== null);
    if (wants.length === 0) throw new Error('nothing to look for');
    this.ladders = LADDERS.map((ladder) => ladder.id).filter((id) => ladders.includes(id));
    this.tempos = [...tempos];
    this.begin(newTerms(this.book, this.protocol, wants, direct), [SEEK_TOPIC]);
  }

  /** Sets up the one game of `appointment` and looks for no other. */
  meet(appointment: Appointment): void {
    this.stop();
    this.appointment = appointment;
    this.begin(appointment.terms, []);
    if (appointment.invites) this.inviteTo(appointment.invites, appointment.want, appointment.match);
  }

  private begin(terms: Terms, topics: string[]): void {
    this.meeting = terms.meeting;
    this.seek = terms.seek;
    this.seekSignature = terms.sig;
    this.began = this.now();
    this.nextSeek = 0;
    this.timer = setInterval(() => this.tick(), 500);
    this.hooks.listen([...topics, topicFor(terms.meeting.publicKey)]);
    this.hooks.changed();
  }

  stop(): void {
    if (!this.meeting) return;
    if (this.seek && this.book.me && !this.appointment) {
      const gone = { t: 'gone', k: this.seek.k };
      this.hooks.publish(SEEK_TOPIC, JSON.stringify({ ...gone, sig: sign(this.book.me, 'seek', gone) }));
    }
    clearInterval(this.timer);
    this.meeting = null;
    this.seek = null;
    this.pairing = null;
    this.appointment = null;
    this.others.clear();
    this.hooks.listen([]);
    this.hooks.changed();
  }

  /** The brokers are there (again): say at once that somebody is looking. */
  connected(): void {
    this.nextSeek = 0;
  }

  /** The room of the game that was agreed on is open under `code`. */
  roomOpened(match: string, code: string): void {
    const pairing = this.pairing;
    if (!pairing || pairing.m !== match || pairing.step !== 'opening' || !this.book.me) return;
    const contract = this.contract(pairing);
    const whisper: Whisper = { t: 'room', m: match, code, contract, sig: signContract(this.book.me, contract) };
    pairing.step = 'room-open';
    pairing.until = this.now() + JOIN_LASTS_MS;
    this.repeat(pairing, whisper);
  }

  /** The two are connected and both signed. */
  settled(match: string): void {
    if (this.pairing?.m === match) this.stop();
  }

  /** The room could not be opened or reached. */
  failed(match: string): void {
    if (this.pairing?.m === match) this.giveUp();
  }

  onMessage(topic: string, text: string): void {
    if (!this.meeting) return;
    const value = readJson(text);
    if (topic === SEEK_TOPIC) this.onSeek(value, text);
    else if (topic === topicFor(this.meeting.publicKey)) this.onSealed(value);
  }

  // ---------- who else is there ----------

  private onSeek(value: unknown, text: string): void {
    if (!isFields(value) || !isBytes(value.k, KEY_BYTES) || value.k === this.seek?.k) return;
    const known = this.others.get(value.k);
    if (known?.text === text) {
      known.heard = this.now();
      return;
    }
    const { sig, since, ...signed } = value;
    if (!isBytes(sig, SIGNATURE_BYTES)) return;
    if (value.t === 'gone') {
      if (known && verify(known.seek.player, 'seek', signed, sig) && this.others.delete(value.k)) this.hooks.changed();
      return;
    }
    if (!isSeek(signed)) return;
    // The same player, on another computer or in a search that just ended.
    if (signed.player === this.seek?.player) return;
    if (!known && this.others.size >= MAX_OTHERS) return;
    if (!known || canonical(known.seek) !== canonical(signed)) {
      if (!verify(signed.player, 'seek', signed, sig)) return;
    }
    if (!known && this.meeting && !reachable(this.meeting, signed.k)) return;
    const waited = typeof since === 'number' && since >= 0 && since < 24 * 3600 ? since * 1000 : 0;
    this.others.set(signed.k, { seek: signed, text, heard: this.now(), since: known?.since ?? this.now() - waited });
    if (!known) this.hooks.changed();
  }

  /** What both look for, or nothing when they cannot play each other. */
  private common(seek: Seek): string[] {
    if (seek.protocol !== this.protocol || this.book.isBlocked(seek.player)) return [];
    return seek.wants.filter((want) => this.seek?.wants.includes(want) && parseWant(want) !== null);
  }

  private gap(seek: Seek, want: string): number {
    const ladder = parseWant(want)?.ladder.id ?? '';
    return Math.abs((seek.ratings[ladder] ?? this.book.standing(ladder).rating) - this.book.standing(ladder).rating);
  }

  /** What to play against `other` now: the game whose ratings are closest, if close enough yet. */
  private offer(other: Other): { want: string; gap: number } | null {
    if ((this.avoided.get(other.seek.player) ?? 0) > this.now()) return null;
    const waited = this.now() - Math.min(this.began, other.since);
    const allowed = waited >= ANYBODY_AFTER_MS ? Infinity : GAP_AT_FIRST + (GAP_PER_SECOND * waited) / 1000;
    const wants = this.common(other.seek)
      .map((want) => ({ want, gap: this.gap(other.seek, want) }))
      .filter((entry) => entry.gap <= allowed);
    const closest = Math.min(...wants.map((entry) => entry.gap));
    const best = wants.filter((entry) => entry.gap === closest);
    return best.length === 0 ? null : best[crypto.getRandomValues(new Uint32Array(1))[0] % best.length];
  }

  // ---------- setting a game up ----------

  private tick(): void {
    const now = this.now();
    let changed = false;
    for (const [key, other] of this.others) {
      if (now - other.heard > SEEK_LASTS_MS) changed = this.others.delete(key) || changed;
    }
    const pairing = this.pairing;
    if (pairing) {
      if (now > pairing.until) this.giveUp(pairing.step === 'inviting' ? BUSY_MS : AVOID_MS);
      else if (pairing.repeat && now - pairing.repeat.at >= RESEND_MS) this.repeat(pairing, pairing.repeat.whisper);
    } else if (!this.appointment) {
      if (now >= this.nextSeek) this.sayHere(now);
      if (now - this.began >= LISTEN_FIRST_MS) this.invite();
    }
    if (changed) this.hooks.changed();
  }

  private sayHere(now: number): void {
    const crowd = Math.max(1, this.others.size / SEEK_SLOWER_FROM);
    this.nextSeek = now + Math.min(SEEK_LASTS_MS / 3, SEEK_EVERY_MS * crowd);
    this.hooks.publish(
      SEEK_TOPIC,
      JSON.stringify({ ...this.seek, sig: this.seekSignature, since: Math.round((now - this.began) / 1000) }),
    );
  }

  private invite(): void {
    const { seek } = this;
    if (!seek) return;
    const offers = [...this.others.values()]
      .filter((other) => seek.k < other.seek.k)
      .flatMap((other) => {
        const offer = this.offer(other);
        return offer ? [{ other, ...offer }] : [];
      })
      .sort((a, b) => a.gap - b.gap);
    const [best] = offers;
    if (best) this.inviteTo(best.other.seek, best.want, newMatchId());
  }

  /** Asks the app that wrote `other` for a game of `want`. */
  private inviteTo(other: Seek, want: string, m: string): void {
    const { seek } = this;
    const parsed = parseWant(want);
    if (!seek || !parsed) return;
    const mine = this.book.card(parsed.ladder.id);
    const pairing: Pairing = {
      m,
      with: other.k,
      player: other.player,
      ...parsed,
      step: 'inviting',
      until: this.now() + INVITE_LASTS_MS,
      mine,
      direct: seek.direct && other.direct,
    };
    this.pairing = pairing;
    this.repeat(pairing, { t: 'invite', m, want, seek, sig: this.seekSignature, card: mine });
  }

  private onSealed(value: unknown): void {
    if (!this.meeting || !isFields(value) || !isBytes(value.f, KEY_BYTES) || typeof value.b !== 'string') return;
    const whisper = openFrom(this.meeting, value.f, value.b);
    if (!isFields(whisper) || !isHex(whisper.m, ID_BYTES)) return;
    const from = value.f;
    if (whisper.t === 'invite') {
      this.onInvite(from, whisper);
      return;
    }
    const pairing = this.pairing;
    if (!pairing || pairing.m !== whisper.m || pairing.with !== from) return;
    if (whisper.t === 'no') {
      if (pairing.step === 'inviting' || pairing.step === 'accepted') this.giveUp(BUSY_MS);
      else if (pairing.step === 'room-open') this.giveUp();
    } else if (whisper.t === 'accept' && pairing.step === 'inviting') {
      this.onAccept(pairing, whisper.card);
    } else if (whisper.t === 'room' && pairing.step === 'accepted') {
      this.onRoom(pairing, whisper);
    }
  }

  private onInvite(from: string, whisper: Record<string, unknown>): void {
    const m = whisper.m as string;
    const pairing = this.pairing;
    if (pairing) {
      // The answer to it was lost.
      if (pairing.m === m && pairing.with === from && pairing.step === 'accepted')
        this.whisper(from, { t: 'accept', m, card: pairing.mine });
      else if (pairing.m !== m) this.whisper(from, { t: 'no', m });
      return;
    }
    const { seek, sig, want, card } = whisper;
    const parsed = typeof want === 'string' ? parseWant(want) : null;
    const theirs = parsed ? this.cardOf(card, isSeek(seek) ? seek.player : '', parsed.ladder.id) : null;
    const fits =
      isSeek(seek) &&
      seek.k === from &&
      typeof sig === 'string' &&
      verify(seek.player, 'seek', seek, sig) &&
      seek.player !== this.seek?.player &&
      this.common(seek).includes(want as string) &&
      (this.appointment ? this.isAwaited(seek, m) : (this.avoided.get(seek.player) ?? 0) <= this.now());
    if (!fits || !parsed || !theirs || !this.seek) {
      this.whisper(from, { t: 'no', m });
      return;
    }
    const mine = this.book.card(parsed.ladder.id);
    this.pairing = {
      m,
      with: from,
      player: seek.player,
      ...parsed,
      step: 'accepted',
      until: this.now() + ROOM_LASTS_MS,
      mine,
      theirs,
      direct: this.seek.direct && seek.direct,
    };
    this.repeat(this.pairing, { t: 'accept', m, card: mine });
    this.hooks.changed();
  }

  /** Whether this is the invitation the appointment is about. */
  private isAwaited(seek: Seek, m: string): boolean {
    const { appointment } = this;
    return (
      appointment !== null && !appointment.invites && appointment.player === seek.player && appointment.match === m
    );
  }

  /** The card a player shows of `ladder`, when it can be trusted. */
  private cardOf(card: unknown, player: string, ladder: string): Card | null {
    if (this.book.judge(card) !== 'good') return null;
    const good = card as Card;
    return good.player === player && good.ladder === ladder ? good : null;
  }

  private onAccept(pairing: Pairing, card: unknown): void {
    const theirs = this.cardOf(card, pairing.player, pairing.ladder.id);
    if (!theirs) {
      this.whisper(pairing.with, { t: 'no', m: pairing.m });
      this.giveUp();
      return;
    }
    pairing.theirs = theirs;
    pairing.step = 'opening';
    pairing.until = this.now() + ROOM_LASTS_MS;
    pairing.repeat = undefined;
    const contract = this.contract(pairing);
    this.hooks.matched(this.agreed(pairing, 'host', contract));
    this.hooks.changed();
  }

  private onRoom(pairing: Pairing, whisper: Record<string, unknown>): void {
    const { contract, sig, code } = whisper;
    const room = typeof code === 'string' ? normalizeRoomCode(code) : null;
    if (!isContract(contract) || !room || typeof sig !== 'string') return;
    const expected = { ...this.contract(pairing), at: contract.at };
    const theirSide: SideName = contract.white.player === pairing.player ? 'white' : 'black';
    const fair =
      canonical(expected) === canonical(contract) &&
      Math.abs(contract.at - this.now()) < MAX_CLOCK_DIFFERENCE_MS &&
      contractSigned(contract, theirSide, sig) &&
      sameStanding(pairing.mine.standing, this.book.standing(pairing.ladder.id));
    if (!fair) {
      this.whisper(pairing.with, { t: 'no', m: pairing.m });
      this.giveUp();
      return;
    }
    pairing.step = 'joining';
    pairing.until = this.now() + JOIN_LASTS_MS;
    pairing.repeat = undefined;
    const agreed = this.agreed(pairing, 'guest', contract);
    this.hooks.matched({ ...agreed, theirs: sig, match: { ...agreed.match, code: room } });
    this.hooks.changed();
  }

  /** What the two sign. Both can work it out alone, but for the date. */
  private contract(pairing: Pairing): Contract {
    const { mine, theirs } = pairing;
    if (!theirs || !this.seek) throw new Error('no contract without both cards');
    const side = (card: Card): Contract['white'] => ({ player: card.player, name: card.name, standing: card.standing });
    const white = whiteOf(this.seek.k, pairing.with) === this.seek.k ? mine : theirs;
    return {
      v: 1,
      id: pairing.m,
      ladder: pairing.ladder.id,
      tempo: pairing.tempo.id,
      white: side(white),
      black: side(white === mine ? theirs : mine),
      at: mine.at,
    };
  }

  private agreed(pairing: Pairing, role: 'host' | 'guest', contract: Contract): Agreed {
    const side: SideName = contract.white.player === this.seek?.player ? 'white' : 'black';
    const theirs = pairing.theirs as Card;
    return {
      role,
      contract,
      side,
      match: {
        id: pairing.m,
        role,
        ladder: pairing.ladder.id,
        variant: pairing.ladder.variant,
        tempo: pairing.tempo.id,
        clock: pairing.tempo.clock,
        side,
        name: pairing.mine.name,
        rating: pairing.mine.standing.rating,
        opponent: {
          player: theirs.player,
          tag: tagOf(theirs.player),
          name: theirs.name,
          rating: theirs.standing.rating,
          rd: theirs.standing.rd,
        },
        hidden: !pairing.direct,
      },
    };
  }

  private giveUp(avoid = AVOID_MS): void {
    const pairing = this.pairing;
    if (!pairing) return;
    const late = pairing.step !== 'inviting' && pairing.step !== 'accepted';
    if (this.appointment) {
      this.stop();
      if (late) this.hooks.unmatched();
      this.hooks.missed(pairing.step === 'inviting');
      return;
    }
    this.pairing = null;
    this.avoided.set(pairing.player, this.now() + avoid);
    this.nextSeek = 0;
    if (late) this.hooks.unmatched();
    this.hooks.changed();
  }

  private repeat(pairing: Pairing, whisper: Whisper): void {
    pairing.repeat = { whisper, at: this.now() };
    this.whisper(pairing.with, whisper);
  }

  private whisper(to: string, whisper: Whisper): void {
    if (!this.meeting) return;
    this.hooks.publish(
      topicFor(to),
      JSON.stringify({ f: this.meeting.publicKey, b: sealFor(this.meeting, to, whisper) }),
    );
  }
}
