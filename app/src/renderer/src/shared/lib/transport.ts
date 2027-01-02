// The ways the game window reaches a chess-host: its own (bot games, rooms it opened) or the
// one of the room it joined. Failures of the bridge itself become protocol errors.
import type { LadderCommand, LadderReply } from '../../../../shared/ladder';
import type { OnlineCommand, OnlineReply } from '../../../../shared/online';
import type { EngineCommand, EngineStatus } from '../../../../shared/engine';
import type { PageRect } from '../../../../shared/ipc';
import type { Request, Response } from '../../../../shared/protocol/index';
import { strings } from '../i18n/strings';

export type Mode = 'solo' | 'host' | 'guest';

async function guarded(call: () => Promise<Response>): Promise<Response> {
  if (!window.chess) return { type: 'Error', message: strings.errorNoBridge };
  try {
    return await call();
  } catch (error) {
    return { type: 'Error', message: error instanceof Error ? error.message : String(error) };
  }
}

/** A request to the local host. */
export function ask(req: Request): Promise<Response> {
  return guarded(() => window.chess.request(req));
}

/** A request to the host of the room this app joined. */
export function askRemote(req: Request): Promise<Response> {
  return guarded(() => window.chess.remote(req));
}

/** A request for the game being played in `mode`. */
export function askFor(mode: Mode, req: Request): Promise<Response> {
  return mode === 'guest' ? askRemote(req) : ask(req);
}

export async function online(command: OnlineCommand): Promise<OnlineReply> {
  if (!window.chess) return { ok: false, message: strings.errorNoBridge };
  try {
    return await window.chess.online(command);
  } catch (error) {
    return { ok: false, message: error instanceof Error ? error.message : String(error) };
  }
}

/** Puts a picture of that part of the window on the clipboard; false when it did not work. */
export async function copyBoard(rect: PageRect): Promise<boolean> {
  try {
    return (await window.chess?.copyImage(rect)) ?? false;
  } catch {
    return false;
  }
}

/** A picture of that part of the window as PNG bytes; null when it did not work (roadmap 47). */
export async function takeImage(rect: PageRect): Promise<Uint8Array | null> {
  try {
    return (await window.chess?.takeImage(rect)) ?? null;
  } catch {
    return null;
  }
}

/** Asks about an engine (Pikafish, Stockfish), or to get or remove it; null when the bridge does not answer. */
export async function engine(command: EngineCommand): Promise<EngineStatus | null> {
  try {
    return (await window.chess?.engine(command)) ?? null;
  } catch {
    return null;
  }
}

export async function askLadder(command: LadderCommand): Promise<LadderReply> {
  if (!window.chess) return { ok: false, message: strings.errorNoBridge };
  try {
    return await window.chess.ladder(command);
  } catch (error) {
    return { ok: false, message: error instanceof Error ? error.message : String(error) };
  }
}
