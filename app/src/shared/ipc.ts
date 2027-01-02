// IPC channels between the main process and the two pages: the game window and the hidden
// network window. Every message that crosses them is checked by the receiving side.

/** Game window → main: a request to the local chess-host; answered with its response. */
export const HOST_REQUEST_CHANNEL = 'host:request';
/** Game window → main: a request to the chess-host of the room this app joined as a guest. */
export const REMOTE_REQUEST_CHANNEL = 'remote:request';
/** Game window → main: open, join or leave an online room (`OnlineCommand`). */
export const ONLINE_COMMAND_CHANNEL = 'online:command';
/** Game window → main: accounts, matchmaking and the leaderboard (`LadderCommand`). */
export const LADDER_COMMAND_CHANNEL = 'ladder:command';
/** Game window → main: put a picture of a part of the window (`PageRect`) on the clipboard; answered
 * with whether it worked. */
export const COPY_IMAGE_CHANNEL = 'window:copy-image';
/** Game window → main: the engine the player may download (`EngineCommand`); answered with its
 * `EngineStatus`. */
export const ENGINE_COMMAND_CHANNEL = 'engine:command';
/** Game window → main: a picture of a part of the window (`PageRect`) as PNG bytes, or null. */
export const TAKE_IMAGE_CHANNEL = 'window:take-image';
/** Game window → main: the window itself, its mode, its zoom, closing it (`WindowCommand`); answered with
 * its `WindowState`. */
export const WINDOW_COMMAND_CHANNEL = 'window:command';
/** Main → game window: what happened without a request (`AppEvent`). */
export const APP_EVENT_CHANNEL = 'app:event';

/** Main → network window: `NetCommand`. */
export const NET_COMMAND_CHANNEL = 'net:command';
/** Network window → main: `NetMessage`. */
export const NET_MESSAGE_CHANNEL = 'net:message';

/** A part of the game window, in CSS pixels. */
export interface PageRect {
  x: number;
  y: number;
  width: number;
  height: number;
}

/** The rectangle in whole pixels, or null when it is not one that lies in a window of that size. */
export function readRect(value: unknown, size: { width: number; height: number }): PageRect | null {
  if (typeof value !== 'object' || value === null) return null;
  const { x, y, width, height } = value as Record<string, unknown>;
  const numbers = [x, y, width, height];
  if (!numbers.every((entry): entry is number => typeof entry === 'number' && Number.isFinite(entry))) return null;
  const left = Math.max(0, Math.floor(numbers[0] as number));
  const top = Math.max(0, Math.floor(numbers[1] as number));
  const right = Math.min(size.width, Math.ceil((numbers[0] as number) + (numbers[2] as number)));
  const bottom = Math.min(size.height, Math.ceil((numbers[1] as number) + (numbers[3] as number)));
  return right > left && bottom > top ? { x: left, y: top, width: right - left, height: bottom - top } : null;
}

/** A rectangle of a page drawn `zoom` times as large, in the pixels of its window (of that size). */
export function scaleRect(rect: PageRect, zoom: number, size: { width: number; height: number }): PageRect | null {
  return readRect({ x: rect.x * zoom, y: rect.y * zoom, width: rect.width * zoom, height: rect.height * zoom }, size);
}
