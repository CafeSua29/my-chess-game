// The window the page is in (roadmap 53): what main last told of it, for every component that shows it.
import { useSyncExternalStore } from 'react';
import type { WindowCommand, WindowState } from '../../../../shared/window';

let state: WindowState | null = null;
const listeners = new Set<() => void>();

function put(next: WindowState): void {
  state = next;
  // The stylesheet keeps the room of the title bar free (`--window-bar`).
  document.documentElement.toggleAttribute('data-window-bar', next.ownBar && next.mode === 'windowed');
  for (const listener of listeners) listener();
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

/** The window as main last told of it; null before that. */
export function useWindowState(): WindowState | null {
  return useSyncExternalStore(subscribe, () => state);
}

/** Whether the page has the whole screen of a phone: there is no window to arrange. */
export function useWholeScreen(): boolean {
  return useWindowState()?.modes.length === 0;
}

/** Whether the app can be left by a button of its own: an app of iOS cannot. */
export function useQuits(): boolean {
  return useWindowState()?.quits ?? true;
}

/** Draws what shows the window once more: the language changed. */
export function redrawWindow(): void {
  if (state) put({ ...state });
}

/** Asks main something about the window. One that does not answer leaves everything as it is. */
export async function windowCommand(command: WindowCommand): Promise<void> {
  try {
    const next = await window.chess?.window(command);
    if (next) put(next);
  } catch (error) {
    console.error('the window did not answer:', error);
  }
}

/** Hears of the window from now on. Called once, outside of React: the title bar has to work even when
 * the game cannot be drawn. */
export function watchWindow(): void {
  window.chess?.onEvent((event) => {
    if (event.type === 'window' && event.event.type === 'state') put(event.event.state);
  });
}

/** Keeps the page from acting like one of a browser: nothing of it is dragged away, and the middle button
 * does not start scrolling. */
export function feelLikeAGame(): void {
  document.addEventListener('dragstart', (event) => event.preventDefault());
  document.addEventListener('mousedown', (event) => {
    if (event.button === 1) event.preventDefault();
  });
  // A file dropped on the window would otherwise be opened in its place; a field may take what is dropped.
  for (const type of ['dragover', 'drop'] as const) {
    document.addEventListener(type, (event) => {
      if (!(event.target instanceof Element && event.target.closest('input, textarea'))) event.preventDefault();
    });
  }
}
