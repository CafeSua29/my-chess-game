// One rated game, on either side of the connection: the two apps show each other their signatures
// under the contract before the first move and under the result after the last one. They talk in
// lines of their own next to the requests of the game (`{ "ladder": … }`); the chess-host never
// sees them, and they never carry anything about the position.
import {
  ABANDONED,
  type CalledOff,
  FIRST_MOVE_MS,
  type LadderResult,
  type PastGame,
  type SideName,
  isFields,
  isReason,
  isResult,
  otherSide,
} from '../../shared/ladder';
import type { Response, RoomView, TimeControl } from '../../shared/protocol/index';
import type { Book } from './book';
import type { Agreed } from './matchmaker';
import { contractSigned, offSigned, resultSigned, signContract, signOff } from './proof';

export type RatedMessage =
  | { t: 'start'; sig: string }
  | { t: 'end'; result: LadderResult; reason: string; sig: string }
  /** Asks that the game does not count, and agrees to it. */
  | { t: 'off'; sig: string };

/** Requests of the guest that have no place in a rated game. */
const REFUSED: ReadonlySet<string> = new Set(['Takeback', 'DeclineTakeback', 'Rematch', 'WatchRoom']);
/** The guest gives the room up after asking this often without an answer, while the brokers answer. */
const SILENT_TRIES = 4;
/** The host waits this long for a guest that lost its connection. */
export const ABSENT_MS = 120_000;
/** A win over somebody who is gone waits this long: until then nobody can tell which of the two
 * computers lost its connection. */
const TELL_APART_MS = 45_000;
/** A guest that was away this long owns up to it when the host says it left. */
const OWN_ABSENCE_MS = 90_000;
/** The two computers do not see the clock start at the same moment. */
const CLOCKS_APART_MS = 15_000;

export interface RatedHooks {
  /** The game began: the search is over. */
  begun(match: string): void;
  counted(game: PastGame): void;
  /** The game ended without counting. */
  off(match: string, why: CalledOff): void;
}

/** Whether the clock of a room is the one agreed on, with nothing more to it: a delay, byoyomi or time
 * odds (roadmap 45) would be a surprise. */
function sameClock(room: TimeControl | undefined, agreed: TimeControl): boolean {
  if (!isFields(room)) return false;
  const known = Object.keys(room).every((key) => key === 'initial_ms' || key === 'increment_ms');
  return known && room.initial_ms === agreed.initial_ms && room.increment_ms === agreed.increment_ms;
}

export class RatedGame {
  private theirStart: string | undefined;
  private begun = false;
  private ended: { result: LadderResult; reason: string; sig: string } | null = null;
  /** What the other player says came out, before this app knows. */
  private claim: { result: LadderResult; reason: string; sig: string } | null = null;
  private silent = 0;
  private otherHere = false;
  /** This computer reached no broker while the other player was gone. */
  private cutOff = false;
  /** The guest: when it lost the room, and how long it was gone the last time. */
  private lostAt: number | undefined;
  private wasAway = 0;
  private absence: ReturnType<typeof setTimeout> | undefined;
  /** Hosting: when the guest went away. */
  private goneAt = 0;
  /** A win that waits (`TELL_APART_MS`). */
  private decided: { result: LadderResult; reason: string } | null = null;
  /** The game does not count. */
  private off: CalledOff | null = null;
  /** Who has yet to make a first move, and since when it is their turn. */
  private first: { side: SideName; since: number } | null = null;
  /** This player wants to call the game off. */
  private asked = false;

  constructor(
    readonly agreed: Agreed,
    private readonly book: Book,
    private readonly send: (message: RatedMessage) => void,
    private readonly hooks: RatedHooks,
  ) {
    this.theirStart = agreed.theirs;
  }

  get id(): string {
    return this.agreed.contract.id;
  }

  private get side(): SideName {
    return this.agreed.side;
  }

  /** The game counts and is not over. */
  get playing(): boolean {
    return this.begun && this.ended === null && this.off === null;
  }

  refuses(request: string): boolean {
    return REFUSED.has(request);
  }

  /** Shows this player's signatures, again after every reconnection. */
  greet(): void {
    const account = this.book.me;
    if (!account) return;
    this.send({ t: 'start', sig: signContract(account, this.agreed.contract) });
    if (this.ended) this.send({ t: 'end', ...this.ended });
  }

  /** Returns whether `message` was the other player's signature under the contract. */
  onMessage(message: unknown): boolean {
    if (!isFields(message) || typeof message.sig !== 'string') return false;
    const { contract } = this.agreed;
    const other = otherSide(this.side);
    if (message.t === 'start') {
      if (!contractSigned(contract, other, message.sig)) return false;
      this.theirStart = message.sig;
      return true;
    }
    if (message.t === 'off') {
      if (offSigned(contract, other, message.sig)) this.otherCallsOff();
      return false;
    }
    if (message.t !== 'end' || !isResult(message.result) || !isReason(message.reason)) return false;
    if (!resultSigned(contract, other, message.result, message.sig)) return false;
    const claim = { result: message.result, reason: message.reason, sig: message.sig };
    if (this.ended) {
      if (this.ended.result === claim.result) this.book.countersign(contract, claim.sig);
      return false;
    }
    this.claim = claim;
    // Nobody signs that they lost without having lost; and this player knows how long it was gone.
    const left = claim.reason === ABANDONED && this.wasAway >= OWN_ABSENCE_MS;
    if (this.playing && (claim.result === this.side || left)) this.end(claim.result, claim.reason);
    return false;
  }

  /** Whether the room is the game that was agreed on. Asked by the guest before anything counts; the
   * room is on a stranger's computer and may say anything. */
  fits(response: Response): boolean {
    if (!isFields(response)) return false;
    if (response.type !== 'Joined') return true;
    const { match } = this.agreed;
    const room = response.room as RoomView | undefined;
    return (
      isFields(room) &&
      isFields(room.variant) &&
      Array.isArray(room.people) &&
      room.variant.id === match.variant &&
      room.color === (this.side === 'white' ? 'White' : 'Black') &&
      sameClock(room.clock, match.clock) &&
      !room.series &&
      !room.watching &&
      room.prepare === undefined &&
      room.odds === undefined &&
      room.people.length === 2
    );
  }

  /** Every reply and event the local player gets: the game began, or ended. */
  onLocal(message: unknown): void {
    if (!isFields(message) || !isFields(message.game) || !isFields(message.game.view) || this.theirStart === undefined)
      return;
    if (!this.begun) this.begin();
    const { outcome } = message.game.view;
    this.watchFirst(message.game.view);
    if (!this.playing || this.decided || !isFields(outcome)) return;
    const reason = isReason(outcome.reason) ? outcome.reason : ABANDONED;
    if (outcome.type === 'Draw') this.end('draw', reason);
    else if (outcome.winner === 'White' || outcome.winner === 'Black')
      this.end(outcome.winner === 'White' ? 'white' : 'black', reason);
  }

  // ---------- a game nobody plays ----------

  /** The opponent has made no first move for a minute: asks its app to forget the game. Nothing is
   * decided before that app agrees; it will unless its player moved meanwhile. */
  callOff(): boolean {
    if (!this.playing || this.decided || !this.waitedFor(otherSide(this.side), FIRST_MOVE_MS)) return false;
    this.asked = true;
    this.sayOff();
    return true;
  }

  private otherCallsOff(): void {
    // The answer may have been lost.
    if (this.off === 'other') this.sayOff();
    if (!this.playing || this.decided) return;
    if (this.asked) this.drop('me');
    else if (this.waitedFor(this.side, FIRST_MOVE_MS - CLOCKS_APART_MS)) {
      this.sayOff();
      this.drop('other');
    }
  }

  private waitedFor(side: SideName, ms: number): boolean {
    return this.first?.side === side && Date.now() - this.first.since >= ms;
  }

  private watchFirst(view: Record<string, unknown>): void {
    const early = typeof view.ply === 'number' && view.ply <= 1;
    const side = early && view.to_move === 'White' ? 'white' : early && view.to_move === 'Black' ? 'black' : null;
    if (side === (this.first?.side ?? null)) return;
    this.first = side ? { side, since: Date.now() } : null;
    this.asked = false;
  }

  private sayOff(): void {
    const account = this.book.me;
    if (account) this.send({ t: 'off', sig: signOff(account, this.agreed.contract) });
  }

  private drop(why: CalledOff): void {
    clearTimeout(this.absence);
    this.decided = null;
    this.off = why;
    this.book.drop();
    this.hooks.off(this.id, why);
  }

  // ---------- who is there ----------

  /** The two are connected (again). */
  connected(): void {
    if (this.lostAt !== undefined) this.wasAway = Date.now() - this.lostAt;
    this.lostAt = undefined;
    this.silent = 0;
    this.otherHere = true;
    this.cutOff = false;
    clearTimeout(this.absence);
    this.greet();
    if (this.decided) this.end(this.decided.result, this.decided.reason);
  }

  /** Hosting: the guest's connection is gone. It may come back. */
  guestGone(): void {
    if (!this.otherHere) return;
    this.otherHere = false;
    this.goneAt = Date.now();
    clearTimeout(this.absence);
    this.absence = setTimeout(() => this.otherLeft(), ABSENT_MS);
  }

  /** The guest: the connection to the room is gone. */
  roomGone(): void {
    this.otherHere = false;
    this.lostAt ??= Date.now();
  }

  /** This computer reaches no broker. */
  offline(): void {
    this.cutOff = true;
  }

  /** The guest asked for the room and nobody answered, though the brokers did. */
  roomSilent(): void {
    this.silent += 1;
    if (this.silent >= SILENT_TRIES) this.otherLeft();
  }

  /** The other player left for good: the game is won. */
  otherLeft(): void {
    if (this.playing) this.end(this.side, ABANDONED);
  }

  /** This player leaves the room: a game that is not over is lost. */
  leave(): void {
    if (this.decided) this.count(this.decided.result, this.decided.reason);
    else if (this.playing) this.end(otherSide(this.side), ABANDONED);
    clearTimeout(this.absence);
  }

  // ---------- inside ----------

  private begin(): void {
    const account = this.book.me;
    if (!account || this.theirStart === undefined || this.ended) return;
    const { contract } = this.agreed;
    const mine = signContract(account, contract);
    try {
      this.book.begin({
        contract,
        start:
          this.side === 'white' ? { white: mine, black: this.theirStart } : { white: this.theirStart, black: mine },
      });
    } catch (error) {
      console.warn(`a rated game does not count: ${error instanceof Error ? error.message : String(error)}`);
      return;
    }
    this.begun = true;
    this.hooks.begun(this.id);
  }

  private end(result: LadderResult, reason: string): void {
    clearTimeout(this.absence);
    const gone = Date.now() - this.goneAt;
    if (result === this.side && !this.otherHere && gone < TELL_APART_MS) {
      this.decided = { result, reason };
      this.absence = setTimeout(() => this.end(result, reason), TELL_APART_MS - gone);
      return;
    }
    this.count(result, reason);
  }

  private count(result: LadderResult, reason: string): void {
    this.decided = null;
    // This computer was offline and the other player's clock or patience ran out: nobody's win.
    if (this.cutOff && !this.otherHere && result === this.side) {
      this.drop('offline');
      return;
    }
    const { game, signature } = this.book.finish(
      result,
      reason,
      this.claim?.result === result ? this.claim.sig : undefined,
    );
    this.ended = { result, reason, sig: signature };
    this.send({ t: 'end', ...this.ended });
    this.hooks.counted(game);
  }
}
