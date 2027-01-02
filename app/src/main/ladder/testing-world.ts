// Whole apps but for the window, the network and the chess-host, on one made-up broker: what the
// tests of the ladder play with. Time is the test's (`vi.useFakeTimers`).
import { expect, vi } from 'vitest';
import { type BoardSpan, type LadderEvent, type MatchInfo, type PastGame, NEW_STANDING } from '../../shared/ladder';
import type { AppEvent, NetCommand } from '../../shared/online';
import type { Request, Response } from '../../shared/protocol/index';
import type { HostClient } from '../host';
import { Online } from '../online';
import { LadderService } from './service';
import { box, memoryStore } from './testing';

export const SECOND = 1000;

/** The brokers and the rooms of the made-up network. */
export class World {
  readonly apps: App[] = [];
  readonly retained = new Map<string, string>();
  /** The rooms that are open: the code and who holds it. */
  readonly rooms = new Map<string, App>();
  /** How likely a message is lost, and how often it comes. */
  loss = 0;
  copies = 1;
  /** Every message that crossed the brokers. */
  readonly traffic: { topic: string; text: string }[] = [];

  publish(topic: string, text: string, retain: boolean): void {
    this.traffic.push({ topic, text });
    if (retain && text === '') this.retained.delete(topic);
    else if (retain) this.retained.set(topic, text);
    for (const app of this.apps) {
      for (let copy = 0; copy < this.copies; copy += 1) {
        if (Math.random() >= this.loss) setTimeout(() => app.hear(topic, text), 20 + Math.random() * 200);
      }
    }
  }

  /**
   * The ones of `secrets` that somebody at the brokers could read; the cards of the players are public.
   * A secret is read when it stands as a whole string, also as a string inside a string (`\"An\"`).
   * Its first letters alone prove nothing: a key or a sealed text is random base64, and one in 4096
   * begins with "An".
   */
  overheard(secrets: string[]): string[] {
    const texts = this.traffic.filter(({ topic }) => !topic.includes('/card/')).map(({ text }) => text);
    const shows = (text: string, secret: string): boolean =>
      text.includes(`"${secret}"`) || text.includes(`"${secret}\\`);
    return secrets.filter((secret) => texts.some((text) => shows(text, secret)));
  }
}

const matches = (filter: string, topic: string): boolean => {
  const [want, have] = [filter.split('/'), topic.split('/')];
  return want.length === have.length && want.every((part, index) => part === '+' || part === have[index]);
};

const snapshot = (outcome?: unknown, ply = 0) => ({
  view: { perspective: 'White', ply, to_move: ply % 2 === 0 ? 'White' : 'Black', ...(outcome ? { outcome } : {}) },
  moves: [],
});

export class App {
  readonly accounts = memoryStore();
  readonly events: AppEvent[] = [];
  service!: LadderService;
  online!: Online;
  topics: string[] = [];
  /** No broker can be reached. */
  offline = false;
  private nextPeer = 1;
  /** Hosting: peer number → the guest; as a guest: the host and the number it gave. */
  readonly guests = new Map<number, App>();
  room: { host: App; peer: number } | null = null;
  /** What the made-up chess-host of this app was asked by guests. */
  readonly asked: string[] = [];
  match: MatchInfo | null = null;
  /** What the room says it is, when it lies about the game. */
  lie: Record<string, unknown> = {};

  constructor(
    readonly world: World,
    readonly name: string,
  ) {
    world.apps.push(this);
    this.boot();
  }

  /** Starts the app, or starts it again with the same profile. */
  boot(): void {
    const emit = (event: AppEvent): void => {
      this.events.push(event);
      if (event.type === 'ladder') this.onLadder(event.event);
    };
    const net = { send: (command: NetCommand) => this.net(command) };
    this.service = new LadderService({
      accounts: this.accounts,
      players: memoryStore(),
      box: box(),
      protocol: 34,
      net,
      brokers: () => ['ws://test'],
      emit: (event) => emit({ type: 'ladder', event }),
      alone: () => true,
    });
    const host = {
      request: async (): Promise<Response> => ({ type: 'Done' }),
      forward: (peer: number, id: number, req: { type: string }) => this.forward(peer, id, req),
    } as unknown as HostClient;
    this.online = new Online(host, net, emit, () => ({ signal: ['ws://test'], ice: [] }), this.service);
  }

  // ---------- the network window ----------

  private net(command: NetCommand): void {
    switch (command.type) {
      case 'bus': {
        const added = command.topics.filter((topic) => !this.topics.includes(topic));
        const was = this.topics.length;
        this.topics = command.topics;
        if (this.offline) break;
        if (was === 0 && command.topics.length > 0) setTimeout(() => this.service.onBusState(1), 50);
        for (const [topic, text] of this.world.retained)
          if (added.some((filter) => matches(filter, topic))) setTimeout(() => this.hear(topic, text), 60);
        break;
      }
      case 'bus-publish':
        if (!this.offline) this.world.publish(command.topic, command.text, command.retain);
        break;
      case 'host':
        setTimeout(() => {
          if (this.offline) {
            this.online.onNetMessage({ type: 'failed', message: 'no signalling server answered (test)' });
            return;
          }
          this.world.rooms.set(command.code, this);
          this.online.onNetMessage({ type: 'listening' });
        }, 300);
        break;
      case 'join':
        this.hidden = command.config.hide === true;
        setTimeout(() => {
          const host = this.world.rooms.get(command.code);
          if (this.offline || !host || host.offline) {
            const message = this.offline ? 'no signalling server answered (test)' : 'the room did not answer: test';
            this.online.onNetMessage({ type: 'failed', message });
            return;
          }
          const peer = host.nextPeer;
          host.nextPeer += 1;
          host.guests.set(peer, this);
          this.room = { host, peer };
          host.online.onNetMessage({ type: 'peer-open', peer });
          this.online.onNetMessage({ type: 'joined', via: 'relay' });
        }, 500);
        break;
      case 'send':
        if (command.peer !== undefined)
          this.guests.get(command.peer)?.online.onNetMessage({ type: 'line', line: command.line });
        else if (this.room)
          this.room.host.online.onNetMessage({ type: 'peer-line', peer: this.room.peer, line: command.line });
        break;
      case 'close':
        this.cut();
        for (const [code, app] of this.world.rooms) if (app === this) this.world.rooms.delete(code);
        break;
      // The apps of this world never ask for a relay server to be tried.
      case 'check-turn':
        break;
    }
  }

  hidden = false;

  hear(topic: string, text: string): void {
    if (!this.offline && this.topics.some((filter) => matches(filter, topic))) this.service.onBusMessage(topic, text);
  }

  /** The connections of this app break. */
  cut(): void {
    const { room } = this;
    this.room = null;
    if (room?.host.guests.delete(room.peer)) {
      room.host.online.onNetMessage({ type: 'peer-closed', peer: room.peer });
      this.online.onNetMessage({ type: 'closed' });
    }
    for (const [peer, guest] of [...this.guests]) {
      this.guests.delete(peer);
      guest.room = null;
      this.online.onNetMessage({ type: 'peer-closed', peer });
      guest.online.onNetMessage({ type: 'closed' });
    }
  }

  // ---------- the chess-host of the app that opened the room ----------

  private forward(peer: number, id: number, req: { type: string }): void {
    this.asked.push(req.type);
    const answer = (res: unknown): void => this.online.onHostPeerLine(peer, JSON.stringify({ id, res }));
    if (req.type === 'JoinRoom' || req.type === 'Reconnect') {
      const match = this.match!;
      const room = {
        variant: { id: match.variant },
        color: match.side === 'white' ? 'Black' : 'White',
        watching: false,
        clock: match.clock,
        series: false,
        people: [{}, {}],
        ...this.lie,
      };
      answer({ type: 'Joined', token: 't', room, info: {}, game: snapshot(this.outcome, this.ply) });
      this.online.onHostSays({ type: 'Game', info: {}, game: snapshot(this.outcome, this.ply) } as never);
    } else {
      answer({ type: 'Done' });
    }
  }

  outcome: unknown;
  ply = 0;

  /** A move in the room this app opened. */
  moved(): void {
    this.ply += 1;
    this.show();
  }

  /** The game of the room this app opened ends. */
  decide(outcome: unknown): void {
    this.outcome = outcome;
    this.show();
  }

  private show(): void {
    const event = { type: 'View', game: snapshot(this.outcome, this.ply) };
    this.online.onHostSays(event as never);
    for (const peer of this.guests.keys()) this.online.onHostPeerLine(peer, JSON.stringify({ event }));
  }

  // ---------- the game window ----------

  /** The window does nothing about a match. */
  idle = false;

  private onLadder(event: LadderEvent): void {
    if (event.type !== 'match') return;
    this.match = event.match;
    if (this.idle) return;
    if (event.match.role === 'host') void this.online.command({ type: 'host', match: event.match.id });
    else void this.join();
  }

  async join(type: 'JoinRoom' | 'Reconnect' = 'JoinRoom'): Promise<Response | null> {
    const reply = await this.online.command({ type: 'join', code: this.match!.code!, match: this.match!.id });
    if (!reply.ok) return null;
    const res = await this.online.remoteRequest({ type, name: this.name } as unknown as Request);
    if (res.type !== 'Joined') await this.online.command({ type: 'leave' });
    return res;
  }

  async create(): Promise<this> {
    expect(await this.service.command({ type: 'create', name: this.name })).toMatchObject({ ok: true });
    return this;
  }

  async search(ladders = ['standard'], tempos = ['10+5'], direct = false): Promise<void> {
    expect(await this.service.command({ type: 'search', ladders, tempos, direct })).toMatchObject({ ok: true });
  }

  get counted(): PastGame[] {
    return this.events.flatMap((event) =>
      event.type === 'ladder' && event.event.type === 'counted' ? [event.event.game] : [],
    );
  }

  /** Why games of this app did not count. */
  get off(): string[] {
    return this.events.flatMap((event) =>
      event.type === 'ladder' && event.event.type === 'off' ? [event.event.why] : [],
    );
  }

  get unmatched(): number {
    return this.events.filter((event) => event.type === 'ladder' && event.event.type === 'unmatched').length;
  }

  /** How the challenges of this app came to nothing. */
  get ends(): string[] {
    return this.events.flatMap((event) =>
      event.type === 'ladder' && event.event.type === 'duel-over' ? [event.event.why] : [],
    );
  }

  get key(): string {
    return this.service.state().account?.player ?? '';
  }

  /** Opens the page with the leaderboard, or closes it. */
  async watch(ladder: string | null = 'standard', span: BoardSpan = 'all'): Promise<void> {
    await this.service.command(ladder === null ? { type: 'board' } : { type: 'board', ladder, span });
  }

  /** Waits until `other` can be challenged and asks them for a game. */
  async challenge(other: App, ladder = 'standard', tempo = '10+5', direct = false): Promise<void> {
    await until(() => this.service.state().here.includes(other.key));
    expect(
      await this.service.command({ type: 'challenge', player: other.key, name: other.name, ladder, tempo, direct }),
    ).toMatchObject({ ok: true });
  }

  async answer(accept: boolean, direct = false): Promise<void> {
    await until(() => this.service.state().offers.length > 0);
    expect(
      await this.service.command({ type: 'answer', id: this.service.state().offers[0].id, accept, direct }),
    ).toMatchObject({ ok: true });
  }

  rating(ladder = 'standard'): number {
    return (this.service.state().standings[ladder] ?? NEW_STANDING).rating;
  }

  get playing(): boolean {
    return this.service.state().playing;
  }
}

export const pass = (ms: number): Promise<unknown> => vi.advanceTimersByTimeAsync(ms);

export async function until(what: () => boolean, most = 120 * SECOND): Promise<void> {
  for (let spent = 0; !what(); spent += 250) {
    if (spent > most) throw new Error('it did not happen');
    await pass(250);
  }
}

/** Two apps with accounts in the middle of a rated game. */
export async function atPlay(
  world = new World(),
): Promise<{ world: World; host: App; guest: App; white: App; black: App }> {
  const [ann, bob] = [await new App(world, 'An').create(), await new App(world, 'Bình').create()];
  await ann.search();
  await bob.search();
  await until(() => ann.playing && bob.playing);
  const [host, guest] = ann.match!.role === 'host' ? [ann, bob] : [bob, ann];
  const [white, black] = ann.match!.side === 'white' ? [ann, bob] : [bob, ann];
  return { world, host, guest, white, black };
}

export const won = (app: App) => ({
  type: 'Win',
  winner: app.match!.side === 'white' ? 'White' : 'Black',
  reason: 'checkmate',
});
