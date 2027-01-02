// The leaderboard without a server: everybody who wants to be on it leaves their card on a topic of
// the public brokers. Some keep the last text of a topic for whoever comes later, some do not; so
// who looks also asks, and the apps that are connected answer. A card proves itself (proof.ts): the
// brokers and the other players cannot raise a rating, only withhold a card.
import {
  type BoardEntry,
  type BoardSpan,
  type LadderGame,
  KEY_BYTES,
  LADDERS,
  PROVISIONAL_RD,
  SIGNATURE_BYTES,
  type Standing,
  TAIL,
  isBytes,
  isCard,
  isFields,
  readJson,
  seasonBefore,
  seasonOf,
  sideOf,
  otherSide,
} from '../../shared/ladder';
import type { Book } from './book';
import { sign, tagOf, verify } from './keys';
import { TOPIC } from './matchmaker';
import { standingIn } from './proof';

const CARD_TOPIC = `${TOPIC}/card`;
const WHO_TOPIC = `${TOPIC}/who`;
const cardTopic = (ladder: string, player: string): string => `${CARD_TOPIC}/${ladder}/${player}`;

/** Cards older than this are of people who stopped playing. */
const MAX_AGE_MS = 90 * 24 * 3600 * 1000;
/** A clock may be this much ahead of ours. */
const MAX_AHEAD_MS = 24 * 3600 * 1000;
const MAX_SHOWN = 100;
/** Checking a card takes some twenty signatures: a few at a time, so that the app stays quick. */
const CHECKS_AT_ONCE = 4;
const CHECK_EVERY_MS = 25;
const MAX_WAITING = 1000;
/** Questions are answered after a random moment, and not more often than this. */
const ANSWER_WITHIN_MS = 1500;
const ANSWER_AGAIN_MS = 10_000;

export interface BoardHooks {
  publish(topic: string, text: string, retain: boolean): void;
  changed(): void;
}

export class Board {
  /** The ladder being looked at. */
  private ladder: string | null = null;
  /** The games it goes by. */
  span: BoardSpan = 'all';
  private readonly waiting = new Map<string, { topic: string; text: string }>();
  private timer: ReturnType<typeof setInterval> | undefined;
  private readonly answered = new Map<string, number>();

  constructor(
    private readonly book: Book,
    private readonly hooks: BoardHooks,
    /** The player's own standing must not change now: a game is being set up or played. */
    private readonly settled: () => boolean,
  ) {}

  /** What to listen to. */
  get topics(): string[] {
    const asked =
      this.book.me && this.book.describe()?.listed
        ? Object.keys(this.book.standings()).map((ladder) => `${WHO_TOPIC}/${ladder}`)
        : [];
    return this.ladder ? [`${CARD_TOPIC}/${this.ladder}/+`, ...asked] : asked;
  }

  get following(): boolean {
    return this.ladder !== null;
  }

  follow(ladder: string | null, span: BoardSpan = 'all'): void {
    const known = LADDERS.find((entry) => entry.id === ladder)?.id ?? null;
    if (known !== this.ladder) this.waiting.clear();
    this.span = span;
    this.ladder = known;
    if (this.ladder === null) this.book.savePlayers();
    this.hooks.changed();
  }

  /** Asks those who are connected for their cards. */
  ask(): void {
    if (this.ladder) this.hooks.publish(`${WHO_TOPIC}/${this.ladder}`, '{}', false);
  }

  /** Leaves the player's card of `ladder` on the brokers. */
  announce(ladder: string): void {
    const account = this.book.me;
    if (!account || !this.book.describe()?.listed || this.book.standing(ladder).games === 0) return;
    this.hooks.publish(cardTopic(ladder, account.player), JSON.stringify(this.book.card(ladder)), true);
  }

  /** Takes the player's cards off the brokers, and off the pages of those who look right now. */
  withdraw(): void {
    const account = this.book.me;
    if (!account) return;
    for (const ladder of Object.keys(this.book.standings())) {
      const gone = { t: 'gone', player: account.player, ladder, at: Date.now() };
      const topic = cardTopic(ladder, account.player);
      this.hooks.publish(topic, JSON.stringify({ ...gone, sig: sign(account, 'card', gone) }), false);
      this.hooks.publish(topic, '', true);
      this.book.dropCard(ladder, account.player);
    }
    this.hooks.changed();
  }

  /** Returns whether the message was one of the leaderboard. */
  onMessage(topic: string, text: string): boolean {
    if (topic.startsWith(`${WHO_TOPIC}/`)) {
      this.answer(topic.slice(WHO_TOPIC.length + 1));
      return true;
    }
    if (!topic.startsWith(`${CARD_TOPIC}/`)) return false;
    const [ladder, player] = topic.slice(CARD_TOPIC.length + 1).split('/');
    // An empty text takes a card off a broker; anybody could send one, so it says nothing here.
    if (ladder !== this.ladder || !isBytes(player, KEY_BYTES) || text === '') return true;
    if (this.waiting.size < MAX_WAITING || this.waiting.has(player)) this.waiting.set(player, { topic, text });
    this.timer ??= setInterval(() => this.check(), CHECK_EVERY_MS);
    return true;
  }

  entries(): BoardEntry[] {
    const { ladder, book, span } = this;
    if (!ladder) return [];
    const now = Date.now();
    const own = book.me?.player;
    const season = span === 'now' ? seasonOf(now) : seasonBefore(seasonOf(now));
    const rows: BoardEntry[] = [];
    const add = (
      player: string,
      name: string,
      at: number,
      standing: Standing,
      games: readonly LadderGame[],
      more: boolean,
    ): void => {
      const then = span === 'all' ? { standing, games } : standingIn(player, games, standing, season);
      if (!then) return;
      rows.push({
        player,
        tag: tagOf(player),
        name,
        standing: then.standing,
        games: span === 'all' ? standing.games : then.games.length,
        // A season that began before the first game shown.
        more: span !== 'all' && more && then.games[0] === games[0],
        opponents: new Set(
          then.games
            .slice(-TAIL)
            .map((game) => game.contract[otherSide(sideOf(game.contract, player) ?? 'white')].player),
        ).size,
        at,
        you: player === own,
      });
    };
    for (const card of span === 'last' ? book.finalsOf(ladder) : book.cardsOf(ladder)) {
      if (card.player === own || book.isBlocked(card.player) || (span === 'all' && now - card.at >= MAX_AGE_MS))
        continue;
      add(card.player, card.name, card.at, card.standing, card.tail, card.standing.games > card.tail.length);
    }
    // The player's own row is as it stands here, listed or not.
    const mine = book.standing(ladder);
    if (own !== undefined && mine.games > 0)
      add(own, book.name, now, mine, book.gamesOf(ladder), mine.games > book.gamesOf(ladder).length);
    const sure = (entry: BoardEntry): number => (entry.standing.rd <= PROVISIONAL_RD ? 0 : 1);
    return rows
      .sort((a, b) => sure(a) - sure(b) || b.standing.rating - a.standing.rating || (a.player < b.player ? -1 : 1))
      .slice(0, MAX_SHOWN);
  }

  get shown(): string | null {
    return this.ladder;
  }

  private answer(ladder: string): void {
    const now = Date.now();
    if (now - (this.answered.get(ladder) ?? 0) < ANSWER_AGAIN_MS || !LADDERS.some((entry) => entry.id === ladder))
      return;
    this.answered.set(ladder, now);
    setTimeout(() => this.announce(ladder), Math.random() * ANSWER_WITHIN_MS);
  }

  private check(): void {
    let changed = false;
    for (const [player, { topic, text }] of [...this.waiting].slice(0, CHECKS_AT_ONCE)) {
      this.waiting.delete(player);
      changed = this.take(topic, player, text) || changed;
    }
    if (this.waiting.size === 0) {
      clearInterval(this.timer);
      this.timer = undefined;
    }
    if (changed) this.hooks.changed();
  }

  private take(topic: string, player: string, text: string): boolean {
    const value = readJson(text);
    const ladder = this.ladder;
    if (
      !ladder ||
      !isFields(value) ||
      value.player !== player ||
      value.ladder !== ladder ||
      topic !== cardTopic(ladder, player)
    )
      return false;
    const known = this.book.cardsOf(ladder).find((card) => card.player === player);
    if (value.t === 'gone') {
      const { sig, ...signed } = value;
      if (
        !known ||
        typeof value.at !== 'number' ||
        value.at < known.at ||
        !isBytes(sig, SIGNATURE_BYTES) ||
        !verify(player, 'card', signed, sig)
      )
        return false;
      this.book.dropCard(ladder, player);
      return true;
    }
    if (known && known.sig === value.sig) return false;
    if (!isCard(value) || value.at > Date.now() + MAX_AHEAD_MS) return false;
    if (player === this.book.me?.player) return this.settled() && this.book.adopt(value);
    if (this.book.judge(value) !== 'good') return false;
    this.book.keepCard(value);
    return true;
  }
}
