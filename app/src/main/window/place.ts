// Where the window stood when the app was closed, for the next start (`window.json`, roadmap 53).
import type { Rectangle } from 'electron';
import { LEAST_PAGE } from '../../shared/window';
import type { Place } from './modes';

/** The title bar, and how much of it has to be on a screen for the player to take hold of it. */
const BAR = 32;
const GRIP = { width: 160, height: 16 } as const;

function readBounds(value: unknown): Rectangle | null {
  if (typeof value !== 'object' || value === null) return null;
  const { x, y, width, height } = value as Record<string, unknown>;
  const numbers = [x, y, width, height];
  if (!numbers.every((entry): entry is number => typeof entry === 'number' && Number.isSafeInteger(entry))) return null;
  const [left, top, across, down] = numbers;
  return across > 0 && down > 0 ? { x: left, y: top, width: across, height: down } : null;
}

/** The saved place, fitted to the screens there are now (`areas`: what the task bar leaves of each).
 * Null when nothing usable was saved, or when it lay on a screen that is gone. */
export function fitPlace(saved: unknown, areas: readonly Rectangle[]): Place | null {
  if (typeof saved !== 'object' || saved === null) return null;
  const { bounds, maximized } = saved as { bounds?: unknown; maximized?: unknown };
  const read = readBounds(bounds);
  if (!read) return null;
  const overlap = (start: number, length: number, from: number, size: number): number =>
    Math.min(start + length, from + size) - Math.max(start, from);
  const area = areas.find(
    (entry) =>
      overlap(read.x, read.width, entry.x, entry.width) >= GRIP.width &&
      overlap(read.y, BAR, entry.y, entry.height) >= GRIP.height,
  );
  if (!area) return null;
  const size = (length: number, least: number, most: number): number => Math.max(least, Math.min(length, most));
  return {
    bounds: {
      ...read,
      width: size(read.width, LEAST_PAGE.width, area.width),
      height: size(read.height, LEAST_PAGE.height, area.height),
    },
    maximized: maximized === true,
  };
}
