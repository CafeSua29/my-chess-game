// Accounts, matchmaking and the leaderboard as the rest of the app sees them: commands of the game
// window go in, events come out, and one line to the brokers (net/bus.ts) serves the search and the
// leaderboard together.
import {
  type LadderCommand,
  type LadderEvent,
  type LadderReply,
  type LadderState,
  type PastGame,
  BOARD_SPANS,
  REACHES,
  isFields,
  wantId,
} from '../../shared/ladder';
import type { NetCommand } from '../../shared/online';
import { Board } from './board';
import { Book, type SecretBox, type Store } from './book';
import { Duels } from './challenge';
import { Friends } from './friends';
import { type Agreed, Matchmaker } from './matchmaker';
import { RatedGame, type RatedMessage } from './rated';

/** Changes come in bursts; the window is told once. */
const TELL_AFTER_MS = 150;
/** How long the line stays open to leave a card after a game, once a broker answered. */
const LEAVE_CARD_MS = 4000;
/** And how long to wait for a broker to answer. */
const LEAVE_CARD_WITHIN_MS = 30_000;

export interface LadderOptions {
  accounts: Store;
  players: Store;
  box: SecretBox;
  protocol: number;
  net: { send(command: NetCommand): void };
  brokers: () => readonly string[];
  emit: (event: LadderEvent) => void;
  /** Another copy of the app with the same profile would count games against this one. */
  alone: () => boolean;
}

export function isLadderCommand(value: unknown): value is LadderCommand {
  if (!isFields(value)) return false;
  const text = (key: string, most: number): boolean => typeof value[key] === 'string' && value[key].length <= most;
  const list = (key: string): boolean =>
    Array.isArray(value[key]) && value[key].length <= 50 && value[key].every((entry) => typeof entry === 'string');
  switch (value.type) {
    case 'state':
    case 'forget':
    case 'stop':
    case 'withdraw':
    case 'uninvite':
      return true;
    case 'create':
    case 'rename':
      return text('name', 200);
    case 'list':
      return typeof value.listed === 'boolean';
    case 'backup':
      return text('password', 1000);
    case 'restore':
      return text('text', 1_000_000) && text('password', 1000);
    case 'search':
      return list('ladders') && list('tempos') && typeof value.direct === 'boolean';
    case 'board':
      return (
        (value.ladder === undefined || text('ladder', 60)) &&
        (value.span === undefined || BOARD_SPANS.some((span) => span === value.span))
      );
    case 'reach':
      return REACHES.some((reach) => reach === value.reach);
    case 'challenge':
      return (
        text('player', 100) &&
        text('name', 200) &&
        text('ladder', 60) &&
        text('tempo', 60) &&
        typeof value.direct === 'boolean'
      );
    case 'answer':
      return text('id', 100) && typeof value.accept === 'boolean' && typeof value.direct === 'boolean';
    case 'block':
      return text('player', 100) && text('name', 200) && typeof value.blocked === 'boolean';
    case 'friend':
      return text('player', 100) && text('name', 200) && typeof value.friend === 'boolean';
    case 'dismiss':
      return text('player', 100);
    case 'watch':
      return typeof value.on === 'boolean';
    case 'invite':
      return text('player', 100) && text('name', 200) && text('code', 40) && text('variant', 40);
    case 'invite-answer':
      return text('id', 100) && typeof value.accept === 'boolean';
    default:
      return false;
  }
}

export class LadderService {
  readonly book: Book;
  private readonly matchmaker: Matchmaker;
  private readonly duels: Duels;
  private readonly friends: Friends;
  /** A page shows which friends are there. */
  private watching = false;
  private readonly board: Board;
  private loading: Promise<void> | undefined;
  private left: PastGame | null = null;
  private agreed: Agreed | null = null;
  private rated: RatedGame | null = null;
  /** The topics of the search. */
  private searchTopics: string[] = [];
  private listening = '';
  private brokers = 0;
  /** Things to say on the brokers as soon as one answers. */
  private readonly errands: (() => void)[] = [];
  private errandTimer: ReturnType<typeof setTimeout> | undefined;
  private telling: ReturnType<typeof setTimeout> | undefined;

  constructor(private readonly options: LadderOptions) {
    this.book = new Book(options.accounts, options.players, options.box);
    this.matchmaker = new Matchmaker(this.book, options.protocol, {
      publish: (topic, text) => this.publish(topic, text, false),
      listen: (topics) => {
        this.searchTopics = topics;
        this.listen();
      },
      matched: (agreed) => {
        this.agreed = agreed;
        options.emit({ type: 'match', match: agreed.match });
      },
      unmatched: () => {
        this.agreed = null;
        options.emit({ type: 'unmatched' });
      },
      missed: (silent) => this.duels.missed(silent),
      changed: () => this.refresh(),
    });
    this.duels = new Duels(this.book, options.protocol, {
      publish: (topic, text) => this.publish(topic, text, false),
      meet: (appointment) => {
        this.drop();
        this.matchmaker.meet(appointment);
      },
      drop: () => this.drop(),
      pairing: () => this.matchmaker.pairingUp,
      over: (end) => options.emit({ type: 'duel-over', ...end }),
      changed: () => this.refresh(),
      note: (from, m, note) => this.friends.onNote(from, m, note),
      awaits: () => this.friends.waiting,
    });
    this.friends = new Friends(this.book, {
      send: (to, note) => this.duels.sendFromDoor(to, note),
      doorOf: (player) => this.duels.doorOf(player),
      door: () => this.duels.address,
      open: () => this.duels.open,
      changed: () => this.refresh(),
    });
    this.board = new Board(
      this.book,
      { publish: (topic, text, retain) => this.publish(topic, text, retain), changed: () => this.tell() },
      () => !this.matchmaker.pairingUp && !this.rated?.playing,
    );
  }

  async command(command: LadderCommand): Promise<LadderReply> {
    if (!this.options.alone()) return { ok: false, message: 'another copy of the app is open' };
    try {
      await (this.loading ??= this.load());
      const text = await this.run(command);
      return { ok: true, state: this.state(), ...(text === undefined ? {} : { text }) };
    } catch (error) {
      return { ok: false, message: error instanceof Error ? error.message : String(error) };
    }
  }

  state(): LadderState {
    const ladder = this.board.shown;
    return {
      account: this.book.describe(),
      locked: this.book.locked,
      standings: this.book.standings(),
      games: this.book.pastGames(),
      blocked: this.book.blocked,
      friends: this.book.friends,
      greetings: this.friends.greetings,
      invites: this.friends.invites,
      invited: this.friends.invited,
      search: this.matchmaker.view(this.brokers),
      duel: this.duels.view(),
      offers: this.duels.offered,
      here: this.duels.here,
      seasons: this.book.seasons(),
      board:
        ladder === null
          ? null
          : { ladder, span: this.board.span, entries: this.board.entries(), brokers: this.brokers },
      playing: this.rated?.playing ?? false,
      left: this.left,
    };
  }

  // ---------- for the online layer ----------

  /** The rated game of the match `id`: the one going on, or a new one when it was just agreed on.
   * `send` carries lines to the other app. */
  ratedGame(id: string, role: Agreed['role'], send: (message: RatedMessage) => void): RatedGame | null {
    if (this.rated?.id === id) return this.rated;
    if (this.rated?.playing || this.agreed?.match.id !== id || this.agreed.role !== role) return null;
    this.rated = new RatedGame(this.agreed, this.book, send, {
      begun: (match) => {
        this.agreed = null;
        this.left = null;
        this.matchmaker.settled(match);
        this.duels.begun();
        this.refresh();
      },
      counted: (game) => {
        this.options.emit({ type: 'counted', game });
        this.runErrand(() => this.board.announce(game.ladder));
        this.refresh();
      },
      off: (match, why) => {
        this.options.emit({ type: 'off', match, why });
        this.refresh();
      },
    });
    return this.rated;
  }

  roomOpened(id: string, code: string): void {
    this.matchmaker.roomOpened(id, code);
  }

  /** The room of the match could not be opened or reached, or was left before the game began. */
  failed(id: string): void {
    if (this.agreed?.match.id === id) this.agreed = null;
    this.matchmaker.failed(id);
  }

  // ---------- for the network window ----------

  onBusState(brokers: number): void {
    const came = brokers > this.brokers;
    this.brokers = brokers;
    if (came) {
      this.matchmaker.connected();
      this.duels.connected();
      this.board.ask();
      for (const errand of this.errands) errand();
      if (this.errands.length > 0) this.endErrands(LEAVE_CARD_MS);
    }
    this.tell();
  }

  onBusMessage(topic: string, text: string): void {
    try {
      if (!this.board.onMessage(topic, text) && !this.duels.onMessage(topic, text))
        this.matchmaker.onMessage(topic, text);
    } catch (error) {
      // Anybody can write there: no message may stop the app.
      console.warn(`a message of the brokers was dropped: ${error instanceof Error ? error.message : String(error)}`);
    }
  }

  // ---------- inside ----------

  private async load(): Promise<void> {
    await this.book.load();
    this.left = this.book.settleOpen();
    if (this.left) {
      const { ladder } = this.left;
      this.runErrand(() => this.board.announce(ladder));
    }
  }

  private async run(command: LadderCommand): Promise<string | undefined> {
    const { book } = this;
    let text: string | undefined;
    switch (command.type) {
      case 'state':
        break;
      case 'create':
        await book.create(command.name);
        break;
      case 'rename':
        this.duels.leave();
        this.drop();
        book.rename(command.name);
        this.runErrand(() => Object.keys(book.standings()).forEach((ladder) => this.board.announce(ladder)));
        break;
      case 'list':
        book.list(command.listed);
        this.runErrand(() =>
          command.listed
            ? Object.keys(book.standings()).forEach((ladder) => this.board.announce(ladder))
            : this.board.withdraw(),
        );
        break;
      case 'backup':
        return book.backup(command.password);
      case 'restore':
        this.free();
        this.duels.set(false, false, false);
        await book.restore(command.text, command.password);
        break;
      case 'forget':
        this.free();
        this.friends.clear();
        this.duels.set(false, false, false);
        book.forget();
        this.left = null;
        break;
      case 'search':
        this.free();
        this.matchmaker.start(command.ladders, command.tempos, command.direct);
        break;
      case 'stop':
        this.duels.leave();
        this.drop();
        break;
      case 'board': {
        const asked = this.board.shown;
        this.board.follow(command.ladder ?? null, command.span);
        if (this.board.shown !== asked) this.board.ask();
        break;
      }
      case 'reach':
        book.setReach(command.reach);
        break;
      case 'challenge':
        this.notPlaying();
        this.duels.challenge(command.player, command.name, wantId(command.ladder, command.tempo), command.direct);
        break;
      case 'withdraw':
        this.duels.leave();
        break;
      case 'answer':
        if (command.accept) this.notPlaying();
        if (command.accept) this.duels.accept(command.id, command.direct);
        else this.duels.decline(command.id);
        break;
      case 'block':
        book.block(command.player, command.name, command.blocked);
        if (command.blocked) {
          this.duels.forget(command.player);
          this.friends.forget(command.player);
        }
        break;
      case 'friend':
        if (command.friend) this.friends.add(command.player, command.name);
        else this.friends.remove(command.player, command.name);
        break;
      case 'dismiss':
        this.friends.dismiss(command.player);
        break;
      case 'watch':
        this.watching = command.on;
        break;
      case 'invite':
        this.friends.invite(command.player, command.name, command.code, command.variant);
        break;
      case 'uninvite':
        this.friends.uninvite();
        break;
      case 'invite-answer':
        if (command.accept) this.free();
        text = this.friends.answer(command.id, command.accept);
        break;
    }
    this.listen();
    this.tell();
    return text;
  }

  private notPlaying(): void {
    if (this.rated?.playing) throw new Error('a rated game is going on');
  }

  /** Stops the search and any challenge; refuses while a rated game goes on. */
  private free(): void {
    this.notPlaying();
    this.duels.leave();
    this.drop();
  }

  /** Nothing is being looked for or set up any more: a room that was opened for it is of no use. */
  private drop(): void {
    this.matchmaker.stop();
    if (!this.agreed) return;
    this.agreed = null;
    this.options.emit({ type: 'unmatched' });
  }

  private publish(topic: string, text: string, retain: boolean): void {
    this.options.net.send({ type: 'bus-publish', topic, text, retain });
  }

  /** Something to say on the brokers even when nothing else needs them. */
  private runErrand(errand: () => void): void {
    if (this.brokers > 0 && this.listening !== '') {
      errand();
      return;
    }
    this.errands.push(errand);
    this.listen();
    this.endErrands(LEAVE_CARD_WITHIN_MS);
  }

  private endErrands(after: number): void {
    clearTimeout(this.errandTimer);
    this.errandTimer = setTimeout(() => {
      this.errands.length = 0;
      this.listen();
    }, after);
  }

  /** Keeps the line open for exactly what is needed now. */
  private listen(): void {
    const account = this.book.describe();
    // Friends are looked for on the page of rooms too (roadmap 46).
    const following = this.board.following || (this.watching && account !== null && this.book.friends.length > 0);
    // Who is not on the leaderboard cannot be found there either.
    const reachable =
      account !== null &&
      account.listed &&
      (account.reach === 'always' || (account.reach === 'page' && (following || this.matchmaker.view(0) !== null)));
    this.duels.set(reachable, !this.matchmaker.pairingUp && !this.rated?.playing, following);
    const challenges = this.duels.topics;
    const needed = this.searchTopics.length > 0 || following || challenges.length > 0 || this.errands.length > 0;
    const topics = needed ? [...this.searchTopics, ...challenges, ...this.board.topics] : [];
    // An errand alone has nothing to hear, and the line needs a topic.
    if (needed && topics.length === 0) topics.push('fogchess/ladder/v1/who/none');
    const key = topics.join(' ');
    if (key === this.listening) return;
    this.listening = key;
    if (topics.length === 0) this.brokers = 0;
    this.options.net.send({ type: 'bus', urls: [...this.options.brokers()], topics });
  }

  private refresh(): void {
    this.listen();
    this.tell();
  }

  private tell(): void {
    this.telling ??= setTimeout(() => {
      this.telling = undefined;
      this.options.emit({ type: 'state', state: this.state() });
    }, TELL_AFTER_MS);
  }
}
