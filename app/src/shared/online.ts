// Types of the online layer (roadmap 07) shared by main, the preloads and both pages.
// There is no server: the app that opens a room runs the game in its own chess-host and the guest
// reaches it through a WebRTC data channel. Public MQTT brokers carry the two encrypted connection
// offers and, when the two computers cannot connect directly, the encrypted lines of the game
// (the relay; see docs/protocol.md, "Chơi online"). A player who has a TURN server can enter it.
import type { EngineId, EngineStatus } from './engine';
import type { LadderEvent } from './ladder';
import type { Event } from './protocol/index';
import type { TurnServer } from './turn';
import type { WindowEvent } from './window';

/** Game window → main. */
export type OnlineCommand =
  /** Start listening for a guest of the room the local host just opened. */
  | { type: 'host'; turn?: TurnServer; match?: string }
  /** Connect to the app that opened the room `code`. `match`, here and above: the room is for the
   * rated game of that match (roadmap 42). */
  | { type: 'join'; code: string; turn?: TurnServer; match?: string }
  /** Ask a TURN server for an address, to see whether it works. */
  | { type: 'check-turn'; turn: TurnServer }
  /** The opponent of a rated game makes no first move: it is not to count. */
  | { type: 'call-off' }
  /** Close every connection of the online layer. */
  | { type: 'leave' };

/** How a guest reaches the room: a WebRTC connection, direct or through a TURN server, or the relay
 * through the brokers. */
export type Via = 'direct' | 'turn' | 'relay';

export type OnlineReply = { ok: true; code?: string; via?: Via } | { ok: false; message: string };

/** Main → game window. */
export type AppEvent =
  /** An event of the local chess-host (this app opened the room). */
  | { type: 'host'; event: Event }
  /** An event of the chess-host of the room this app joined. */
  | { type: 'remote'; event: Event }
  /** The connection to the room this app joined was lost. */
  | { type: 'disconnected' }
  /** The room this app opened can no longer be reached by new guests (no broker answers). */
  | { type: 'unreachable'; message: string }
  /** Accounts, matchmaking and rated games (roadmap 42). */
  | { type: 'ladder'; event: LadderEvent }
  /** The download of an engine, Pikafish (roadmap 47) or Stockfish, goes on or is over. */
  | { type: 'engine'; engine: EngineId; status: EngineStatus }
  /** The game window changed, or the player closes it (roadmap 53). */
  | { type: 'window'; event: WindowEvent };

/** Where the signalling and the WebRTC connection go, set by main. */
export interface NetConfig {
  /** WebSocket addresses of MQTT brokers; the first ones that answer are used together. */
  signal: string[];
  /** STUN servers. Empty: only addresses of this machine and its networks are tried. */
  ice: string[];
  /** The TURN server the player entered. */
  turn?: { urls: string[]; username: string; credential: string };
  /** Go through the relay at once: the two players do not know each other, and a direct connection
   * would show each the address of the other. */
  hide?: boolean;
}

/** Main → network window. */
export type NetCommand =
  | { type: 'host'; code: string; config: NetConfig }
  | { type: 'join'; code: string; config: NetConfig }
  | { type: 'check-turn'; turn: NonNullable<NetConfig['turn']> }
  /** A line for a guest (`peer`) or, as a guest, for the room (`peer` absent). */
  | { type: 'send'; peer?: number; line: string }
  | { type: 'close' }
  /** The line for matchmaking and the leaderboard: listen to exactly these topics; none closes it. */
  | { type: 'bus'; urls: string[]; topics: string[] }
  | { type: 'bus-publish'; topic: string; text: string; retain: boolean };

/** Network window → main. */
export type NetMessage =
  /** Hosting: at least one broker carries the room. */
  | { type: 'listening' }
  /** Hosting: no broker answers any more (or none did). Joining: the connection failed. */
  | { type: 'failed'; message: string }
  /** Hosting: a guest connected and got the number `peer`. */
  | { type: 'peer-open'; peer: number }
  | { type: 'peer-line'; peer: number; line: string }
  | { type: 'peer-closed'; peer: number }
  /** The TURN server gave an address, or `message` says why not. */
  | { type: 'turn-checked'; ok: boolean; message?: string }
  /** Joining: connected to the room. */
  | { type: 'joined'; via: Via }
  /** Joining: a line from the room. */
  | { type: 'line'; line: string }
  /** Joining: the connection to the room is gone. */
  | { type: 'closed' }
  /** How many brokers carry the line for matchmaking. */
  | { type: 'bus-state'; brokers: number }
  | { type: 'bus-message'; topic: string; text: string };
