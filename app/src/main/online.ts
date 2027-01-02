// The online layer on the main side (roadmap 07). Hosting: lines of guests go to the local
// chess-host with their `peer` number set here, never by the guest, and the host's lines for a
// peer go back to that peer only. Joining: the game window's requests go to the room and its
// replies and events come back. The network itself runs in the hidden network window.
import type { AppEvent, NetCommand, NetConfig, NetMessage, OnlineCommand, OnlineReply } from '../shared/online';
import type { Event, Request, Response } from '../shared/protocol/index';
import { normalizeRoomCode, roomCodeFromBytes } from '../shared/room-code';
import { type TurnServer, isTurnServer, turnUrls } from '../shared/turn';
import type { HostClient } from './host';
import type { RatedGame, RatedMessage } from './ladder/rated';
import { isFields, readJson } from '../shared/ladder';

/** Public brokers that carry MQTT over secure WebSocket, checked to work without an account. */
const DEFAULT_SIGNAL = ['wss://broker.emqx.io:8084/mqtt', 'wss://broker.hivemq.com:8884/mqtt'];
const DEFAULT_ICE = ['stun:stun.l.google.com:19302', 'stun:stun.cloudflare.com:3478'];

const LISTEN_TIMEOUT_MS = 20_000;
/**
 * Signalling, gathering addresses, the answer, trying the direct connection and then the relay,
 * each with its own limit.
 */
const JOIN_TIMEOUT_MS = 75_000;
const REMOTE_TIMEOUT_MS = 30_000;
const TURN_CHECK_TIMEOUT_MS = 20_000;
/** A guest line longer than this is not a request. */
const MAX_LINE = 1024 * 1024;
const MAX_LADDER_LINE = 1000;
/** Lets the last lines (a "room closed" notice) reach the guest before the connection is cut. */
const CLOSE_DELAY_MS = 400;

/** Where to signal and which STUN servers to use; tests point both at the local machine. */
export function netConfig(env: Record<string, string | undefined>): NetConfig {
  const list = (value: string | undefined, fallback: string[]): string[] => {
    if (value === undefined) return fallback;
    if (value.trim() === 'none') return [];
    return value
      .split(',')
      .map((entry) => entry.trim())
      .filter((entry) => entry !== '');
  };
  return { signal: list(env.FOG_CHESS_SIGNAL_URLS, DEFAULT_SIGNAL), ice: list(env.FOG_CHESS_ICE, DEFAULT_ICE) };
}

export function isOnlineCommand(value: unknown): value is OnlineCommand {
  if (typeof value !== 'object' || value === null) return false;
  const command = value as Record<string, unknown>;
  const turn =
    (command.turn === undefined || isTurnServer(command.turn)) &&
    (command.match === undefined || typeof command.match === 'string');
  switch (command.type) {
    case 'leave':
    case 'call-off':
      return true;
    case 'host':
      return turn;
    case 'join':
      return turn && typeof command.code === 'string';
    case 'check-turn':
      return isTurnServer(command.turn);
    default:
      return false;
  }
}

/** The entered TURN server the way WebRTC takes it. */
function turnConfig(server: TurnServer): NonNullable<NetConfig['turn']> {
  return { urls: turnUrls(server.url) ?? [], username: server.username.trim(), credential: server.credential };
}

/** A request line of a guest: `{ id, req }` with a 32-bit id and a request object. */
export function parseGuestLine(line: string): { id: number; req: { type: string } } | null {
  if (line.length > MAX_LINE) return null;
  let value: unknown;
  try {
    value = JSON.parse(line);
  } catch {
    return null;
  }
  if (typeof value !== 'object' || value === null) return null;
  const { id, req } = value as Record<string, unknown>;
  if (typeof id !== 'number' || !Number.isInteger(id) || id < 1 || id > 0xffff_ffff) return null;
  if (typeof req !== 'object' || req === null || typeof (req as { type?: unknown }).type !== 'string') return null;
  return { id, req: req as { type: string } };
}

/** A line of the two apps about a rated game: `{ ladder: … }`. */
function ladderLine(line: string): { ladder: unknown } | null {
  if (line.length > MAX_LADDER_LINE || !line.startsWith('{"ladder":')) return null;
  const value = readJson(line);
  return isFields(value) ? { ladder: value.ladder } : null;
}

export interface NetLink {
  send(command: NetCommand): void;
}

/** The rated games of the ladder (ladder/service.ts), as far as rooms are concerned. */
export interface RatedRooms {
  ratedGame(match: string, role: 'host' | 'guest', send: (message: RatedMessage) => void): RatedGame | null;
  roomOpened(match: string, code: string): void;
  failed(match: string): void;
}

interface Waiting {
  expect: 'listening' | 'joined' | 'turn-checked';
  resolve: (reply: OnlineReply) => void;
  timer: ReturnType<typeof setTimeout>;
}

export class Online {
  private role: 'none' | 'host' | 'guest' = 'none';
  private waiting: Waiting | null = null;
  private readonly peers = new Set<number>();
  private readonly remote = new Map<
    number,
    { resolve: (res: Response) => void; timer: ReturnType<typeof setTimeout> }
  >();
  private nextRemoteId = 1;
  /** The guest's connection to the room is up. */
  private connected = false;
  /** The rated game this room is for. */
  private rated: RatedGame | null = null;
  /** Hosting a rated game: the guests that showed the signature of the other player. */
  private readonly signed = new Set<number>();

  constructor(
    private readonly host: HostClient,
    private readonly net: NetLink,
    private readonly emit: (event: AppEvent) => void,
    private readonly config: () => NetConfig,
    private readonly ladder: RatedRooms | null = null,
  ) {}

  command(command: OnlineCommand): Promise<OnlineReply> {
    switch (command.type) {
      case 'host':
        return this.startHosting(command.turn, command.match);
      case 'join':
        return this.join(command.code, command.turn, command.match);
      case 'check-turn':
        return this.checkTurn(command.turn);
      case 'call-off':
        return Promise.resolve(this.rated?.callOff() ? { ok: true } : { ok: false, message: 'the game goes on' });
      case 'leave':
        this.quitRated();
        this.leave();
        return Promise.resolve({ ok: true });
    }
  }

  /** A request of the game window for the room this app joined. */
  remoteRequest(req: Request): Promise<Response> {
    if (this.role !== 'guest' || !this.connected) {
      return Promise.resolve({ type: 'Error', message: 'not connected to a room' });
    }
    const id = this.nextRemoteId;
    this.nextRemoteId += 1;
    return new Promise((resolve) => {
      const timer = setTimeout(() => {
        this.remote.delete(id);
        resolve({ type: 'Error', message: 'the room did not answer' });
      }, REMOTE_TIMEOUT_MS);
      this.remote.set(id, { resolve, timer });
      this.net.send({ type: 'send', line: JSON.stringify({ id, req }) });
    });
  }

  /** A reply or an event the local host gave the player who sits at this computer. */
  onHostSays(message: Response | Event): void {
    if (this.role !== 'host' || !this.rated) return;
    this.rated.onLocal(message);
    // The room ended for good, e.g. because the host process stopped.
    if (message.type === 'Closed') this.quitRated();
  }

  /** A line of the local host for a guest. */
  onHostPeerLine(peer: number, line: string): void {
    if (this.role === 'host' && this.peers.has(peer)) this.net.send({ type: 'send', peer, line });
  }

  /** The local host stopped: a room it held is gone. */
  onHostGone(): void {
    if (this.role === 'host') {
      this.quitRated();
      this.leave();
      this.emit({ type: 'host', event: { type: 'Closed', reason: 'the chess host stopped' } });
    }
  }

  onNetMessage(message: NetMessage): void {
    switch (message.type) {
      case 'listening':
        this.settle('listening', { ok: true });
        break;
      case 'joined':
        this.connected = true;
        this.rated?.connected();
        this.settle('joined', { ok: true, via: message.via });
        break;
      case 'turn-checked':
        this.settle(
          'turn-checked',
          message.ok ? { ok: true } : { ok: false, message: message.message ?? 'the TURN server did not answer' },
        );
        break;
      case 'failed':
        if (this.waiting && this.waiting.expect !== 'turn-checked') {
          // Whose fault it is that a rated game cannot go on: the brokers did not answer, or the room.
          if (message.message.startsWith('no signalling server')) this.rated?.offline();
          else if (message.message.startsWith('the room did not answer')) this.rated?.roomSilent();
          this.settle(this.waiting.expect, { ok: false, message: message.message });
          if (this.role === 'guest') this.role = 'none';
        } else if (this.role === 'host') {
          this.rated?.offline();
          this.emit({ type: 'unreachable', message: message.message });
        }
        break;
      case 'peer-open':
        if (this.role === 'host') {
          this.peers.add(message.peer);
          this.rated?.greet();
        }
        break;
      case 'peer-line':
        this.onGuestLine(message.peer, message.line);
        break;
      case 'peer-closed':
        if (this.peers.delete(message.peer) && this.role === 'host') {
          if (this.signed.delete(message.peer) && this.signed.size === 0) this.rated?.guestGone();
          this.host.request({ type: 'PeerLeft', peer: message.peer }).catch(() => {});
        }
        break;
      case 'line':
        this.onRoomLine(message.line);
        break;
      case 'closed':
        if (this.role === 'guest' && this.connected) {
          this.connected = false;
          this.rated?.roomGone();
          this.failRemote('the connection to the room was lost');
          this.emit({ type: 'disconnected' });
        }
        break;
      case 'bus-state':
      case 'bus-message':
        break;
    }
  }

  private configFor(turn: TurnServer | undefined): NetConfig {
    return {
      ...this.config(),
      ...(turn ? { turn: turnConfig(turn) } : {}),
      ...(this.rated?.agreed.match.hidden ? { hide: true } : {}),
    };
  }

  /** Makes the room the one of the rated game of `match`. Returns false when there is no such game. */
  private rate(match: string | undefined, role: 'host' | 'guest'): boolean {
    if (this.rated?.id !== match) this.quitRated();
    if (match === undefined) return true;
    this.rated = this.ladder?.ratedGame(match, role, (message) => this.tellOther(message)) ?? null;
    return this.rated !== null;
  }

  /** This player goes away from the rated game: lost when it is not over, off when it did not begin. */
  private quitRated(): void {
    const { rated } = this;
    if (!rated) return;
    this.rated = null;
    rated.leave();
    this.ladder?.failed(rated.id);
  }

  private tellOther(message: RatedMessage): void {
    const line = JSON.stringify({ ladder: message });
    if (this.role === 'guest') this.net.send({ type: 'send', line });
    else for (const peer of this.peers) this.net.send({ type: 'send', peer, line });
  }

  /** Asks the server for an address without touching a room. One thing at a time. */
  private async checkTurn(turn: TurnServer): Promise<OnlineReply> {
    if (this.waiting) return { ok: false, message: 'busy' };
    return this.wait('turn-checked', TURN_CHECK_TIMEOUT_MS, () =>
      this.net.send({ type: 'check-turn', turn: turnConfig(turn) }),
    );
  }

  private async startHosting(turn?: TurnServer, match?: string): Promise<OnlineReply> {
    this.leave();
    if (!this.rate(match, 'host')) return { ok: false, message: 'no such match' };
    const code = roomCodeFromBytes(crypto.getRandomValues(new Uint8Array(6)));
    this.role = 'host';
    const reply = await this.wait('listening', LISTEN_TIMEOUT_MS, () =>
      this.net.send({ type: 'host', code, config: this.configFor(turn) }),
    );
    if (!reply.ok) {
      this.role = 'none';
      this.net.send({ type: 'close' });
      this.quitRated();
      return reply;
    }
    if (match !== undefined) this.ladder?.roomOpened(match, code);
    return { ok: true, code };
  }

  private async join(text: string, turn?: TurnServer, match?: string): Promise<OnlineReply> {
    const code = normalizeRoomCode(text);
    if (!code) return { ok: false, message: 'invalid room code' };
    this.leave();
    if (!this.rate(match, 'guest')) return { ok: false, message: 'no such match' };
    this.role = 'guest';
    const reply = await this.wait('joined', JOIN_TIMEOUT_MS, () =>
      this.net.send({ type: 'join', code, config: this.configFor(turn) }),
    );
    if (!reply.ok) {
      this.role = 'none';
      this.net.send({ type: 'close' });
      // A game that is going on is tried again; one that never began is off.
      if (this.rated && !this.rated.playing) this.quitRated();
    }
    return reply;
  }

  private leave(): void {
    if (this.waiting) this.settle(this.waiting.expect, { ok: false, message: 'cancelled' });
    const wasHosting = this.role === 'host' && this.peers.size > 0;
    this.role = 'none';
    this.connected = false;
    this.peers.clear();
    this.signed.clear();
    this.failRemote('left the room');
    if (wasHosting) setTimeout(() => this.role === 'none' && this.net.send({ type: 'close' }), CLOSE_DELAY_MS);
    else this.net.send({ type: 'close' });
  }

  private wait(expect: Waiting['expect'], timeoutMs: number, start: () => void): Promise<OnlineReply> {
    return new Promise((resolve) => {
      const timer = setTimeout(() => this.settle(expect, { ok: false, message: 'timed out' }), timeoutMs);
      this.waiting = { expect, resolve, timer };
      start();
    });
  }

  private settle(expect: Waiting['expect'], reply: OnlineReply): void {
    const waiting = this.waiting;
    if (!waiting || waiting.expect !== expect) return;
    this.waiting = null;
    clearTimeout(waiting.timer);
    waiting.resolve(reply);
  }

  private onGuestLine(peer: number, line: string): void {
    if (this.role !== 'host' || !this.peers.has(peer)) return;
    const { rated } = this;
    const about = rated ? ladderLine(line) : null;
    if (rated && about) {
      if (rated.onMessage(about.ladder) && !this.signed.has(peer)) {
        this.signed.add(peer);
        rated.connected();
      }
      return;
    }
    const request = parseGuestLine(line);
    if (!request) {
      const error: Response = { type: 'Error', message: 'invalid request line' };
      this.net.send({ type: 'send', peer, line: JSON.stringify({ id: 0, res: error }) });
      return;
    }
    // A rated game is between the two who signed for it, by its own rules.
    if (rated && request.req.type !== 'Hello' && (!this.signed.has(peer) || rated.refuses(request.req.type))) {
      const error: Response = { type: 'Error', message: 'not in a rated game' };
      this.net.send({ type: 'send', peer, line: JSON.stringify({ id: request.id, res: error }) });
      return;
    }
    this.host.forward(peer, request.id, request.req);
  }

  private onRoomLine(line: string): void {
    if (this.role !== 'guest') return;
    let value: unknown;
    try {
      value = JSON.parse(line);
    } catch {
      return;
    }
    if (!isFields(value)) return;
    if (typeof value.id === 'number' && isFields(value.res)) {
      const waiting = this.remote.get(value.id);
      if (!waiting) return;
      this.remote.delete(value.id);
      clearTimeout(waiting.timer);
      const res = value.res as unknown as Response;
      if (this.rated && !this.rated.fits(res)) {
        waiting.resolve({ type: 'Error', message: 'the room is not the game that was agreed on' });
        return;
      }
      this.rated?.onLocal(res);
      waiting.resolve(res);
    } else if (isFields(value.event)) {
      const event = value.event as unknown as Event;
      this.rated?.onLocal(event);
      if (event.type === 'Closed') this.rated?.otherLeft();
      this.emit({ type: 'remote', event });
    } else if ('ladder' in value) {
      this.rated?.onMessage(value.ladder);
    }
  }

  private failRemote(message: string): void {
    const waiting = [...this.remote.values()];
    this.remote.clear();
    for (const entry of waiting) {
      clearTimeout(entry.timer);
      entry.resolve({ type: 'Error', message });
    }
  }
}
