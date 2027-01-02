// Everything the game page asks for that is not the window or the system it runs on: the chess-host of
// this computer, online rooms and the ladder, put together. Electron's main process (index.ts) and the
// app for phones (mobile/main.ts) each give it their own ways to start a host, keep files and reach
// the network page; the page itself is not trusted by either, so what it sends is checked here.
import type { LadderReply } from '../shared/ladder';
import type { AppEvent, NetCommand, NetConfig, NetMessage, OnlineReply } from '../shared/online';
import type { Request, Response } from '../shared/protocol/index';
import { PROTOCOL_VERSION } from '../shared/protocol-version';
import { HostClient, type OpenHost } from './host';
import type { SecretBox, Store } from './ladder/book';
import { LadderService, isLadderCommand } from './ladder/service';
import { Online, isOnlineCommand } from './online';

export interface BackendParts {
  openHost: OpenHost;
  /** The file `name` of the ladder. */
  store(name: 'account' | 'players'): Store;
  box: SecretBox;
  /** To the page that holds the connections. */
  sendToNet(command: NetCommand): void;
  config(): NetConfig;
  emit(event: AppEvent): void;
  /** Whether no other copy of the app has the account open. */
  alone(): boolean;
}

function isRequest(value: unknown): value is Request {
  return typeof value === 'object' && value !== null && typeof (value as { type?: unknown }).type === 'string';
}

const NO_REQUEST: Response = { type: 'Error', message: 'invalid request: expected an object with a string "type"' };

/** Whether `command` is worth opening the network page for: closing what is not open is not. */
export function opensNet(command: NetCommand): boolean {
  if (command.type === 'bus') return command.topics.length > 0;
  return command.type !== 'close' && command.type !== 'bus-publish';
}

export class Backend {
  private readonly host: HostClient;
  private readonly rooms: Online;
  private readonly rated: LadderService;

  constructor(parts: BackendParts) {
    this.host = new HostClient(parts.openHost, {
      onEvent: (event) => {
        this.rooms.onHostSays(event);
        parts.emit({ type: 'host', event });
      },
      onPeerLine: (peer, line) => this.rooms.onHostPeerLine(peer, line),
      onGone: () => this.rooms.onHostGone(),
    });
    const net = { send: parts.sendToNet };
    this.rated = new LadderService({
      accounts: parts.store('account'),
      players: parts.store('players'),
      box: parts.box,
      protocol: PROTOCOL_VERSION,
      net,
      brokers: () => parts.config().signal,
      emit: (event) => parts.emit({ type: 'ladder', event }),
      alone: parts.alone,
    });
    this.rooms = new Online(this.host, net, parts.emit, parts.config, this.rated);
  }

  /** Failures come back as protocol errors, so the page has a single way to handle them. */
  async request(request: unknown): Promise<Response> {
    if (!isRequest(request)) return NO_REQUEST;
    // Only the online layer may say which guest a request comes from.
    if (request.type === 'PeerLeft') return { type: 'Error', message: 'not allowed' };
    try {
      const response = await this.host.request(request);
      this.rooms.onHostSays(response);
      return response;
    } catch (error) {
      return { type: 'Error', message: error instanceof Error ? error.message : String(error) };
    }
  }

  async remote(request: unknown): Promise<Response> {
    return isRequest(request) ? this.rooms.remoteRequest(request) : NO_REQUEST;
  }

  async online(command: unknown): Promise<OnlineReply> {
    if (!isOnlineCommand(command)) return { ok: false, message: 'invalid online command' };
    return this.rooms.command(command);
  }

  async ladder(command: unknown): Promise<LadderReply> {
    if (!isLadderCommand(command)) return { ok: false, message: 'invalid ladder command' };
    return this.rated.command(command);
  }

  onNetMessage(message: NetMessage): void {
    if (message.type === 'bus-state') this.rated.onBusState(message.brokers);
    else if (message.type === 'bus-message') this.rated.onBusMessage(message.topic, message.text);
    else this.rooms.onNetMessage(message);
  }

  dispose(): void {
    this.host.dispose();
  }
}
