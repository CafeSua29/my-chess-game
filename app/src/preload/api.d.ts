import type { EngineCommand, EngineStatus } from '../shared/engine';
import type { PageRect } from '../shared/ipc';
import type { LadderCommand, LadderReply } from '../shared/ladder';
import type { AppEvent, NetCommand, NetMessage, OnlineCommand, OnlineReply } from '../shared/online';
import type { Request, Response } from '../shared/protocol/index';
import type { WindowCommand, WindowState } from '../shared/window';

/** What the preload script exposes to the game window as `window.chess`. */
export interface ChessApi {
  /** A request to the local chess-host. */
  request(req: Request): Promise<Response>;
  /** A request to the chess-host of the room this app joined as a guest. */
  remote(req: Request): Promise<Response>;
  online(command: OnlineCommand): Promise<OnlineReply>;
  ladder(command: LadderCommand): Promise<LadderReply>;
  /** Puts a picture of a part of the window on the clipboard; false when it did not work. */
  copyImage(rect: PageRect): Promise<boolean>;
  /** Downloads or removes an engine, Pikafish (roadmap 47) or Stockfish; how it goes comes as events. */
  engine(command: EngineCommand): Promise<EngineStatus>;
  /** A picture of a part of the window as PNG bytes; null when it did not work. */
  takeImage(rect: PageRect): Promise<Uint8Array | null>;
  /** Its own window: the mode, the zoom, closing it (roadmap 53); null when main refused. */
  window(command: WindowCommand): Promise<WindowState | null>;
  /** Hands a file to the system, where the page itself cannot save one (on phones). */
  saveFile?(name: string, file: Blob): Promise<void>;
  /** Listens to events from main; returns the function that stops listening. */
  onEvent(listener: (event: AppEvent) => void): () => void;
}

/** What the preload script of the hidden network window exposes as `window.net`. */
export interface NetApi {
  onCommand(listener: (command: NetCommand) => void): void;
  send(message: NetMessage): void;
}

declare global {
  interface Window {
    chess: ChessApi;
    net: NetApi;
  }
}
