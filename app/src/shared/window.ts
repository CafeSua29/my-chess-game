// The game window (roadmap 53): what the game page asks of it and what main tells back.

/** In a window with a title bar; without a border over the whole screen; the full screen of the system. */
export const WINDOW_MODES = ['windowed', 'borderless', 'fullscreen'] as const;
export type WindowMode = (typeof WINDOW_MODES)[number];

/** The modes a system has. Elsewhere than on Windows a program may not put its window over the panels
 * of the desktop (Wayland does not even let it choose a place), and the full screen is borderless. */
export function modesOn(platform: string): readonly WindowMode[] {
  return platform === 'win32' ? WINDOW_MODES : ['windowed', 'fullscreen'];
}

/** The mode in place of one this system does not have. */
export function modeOn(platform: string, mode: WindowMode): WindowMode {
  return modesOn(platform).includes(mode) ? mode : 'fullscreen';
}

/** How large the page is drawn, in percent. */
export const ZOOMS = [80, 90, 100, 110, 125, 150, 175, 200] as const;

/** The next step up or down from `percent`; the last one stays. */
export function nextZoom(percent: number, step: 1 | -1): number {
  const further = step > 0 ? ZOOMS.find((zoom) => zoom > percent) : ZOOMS.findLast((zoom) => zoom < percent);
  return further ?? percent;
}

/** The page needs this much room, in CSS pixels; it is also the least size of the window. */
export const LEAST_PAGE = { width: 1000, height: 640 } as const;

/** The zoom a page of that size (in pixels of the screen) can take: enlarged only as far as everything
 * still fits. */
export function fitZoom(percent: number, size: { width: number; height: number }): number {
  if (percent <= 100) return percent;
  const room = Math.floor(100 * Math.min(size.width / LEAST_PAGE.width, size.height / LEAST_PAGE.height));
  return Math.max(100, Math.min(percent, room));
}

export interface WindowState {
  mode: WindowMode;
  /** The modes this system has; none on a phone, where the app has the whole screen. */
  modes: readonly WindowMode[];
  /** The window has no border of the system, so the page draws the title bar. */
  ownBar: boolean;
  maximized: boolean;
  /** The zoom in use: less than what was asked for in a small window. */
  zoom: number;
  /** The app can end itself. */
  quits: boolean;
}

/** Game window → main. Every command is answered with the `WindowState` after it. */
export type WindowCommand =
  /** The window stays hidden until the first of these. */
  | { type: 'mode'; mode: WindowMode }
  | { type: 'zoom'; percent: number }
  | { type: 'state' }
  | { type: 'minimize' }
  /** Maximizes the window, or gives it back its size. */
  | { type: 'maximize' }
  /** Something happened the player should see: the task bar says so when they look elsewhere. */
  | { type: 'attention' }
  /** Closing the window now would lose something: ask the player first (`closing`). */
  | { type: 'hold'; on: boolean }
  /** The player was asked and stays. */
  | { type: 'stay' }
  /** Closes the window as its system does, with the question first when the page holds it. A page that
   * calls `window.close()` itself skips the `close` event of the window: no question, no saved place. */
  | { type: 'close' }
  /** Ends the app without asking. */
  | { type: 'quit' };

/** Main → game window. */
export type WindowEvent =
  | { type: 'state'; state: WindowState }
  /** The system itself put the window in another mode. */
  | { type: 'mode'; mode: WindowMode }
  /** The player closes the window while the page holds it. */
  | { type: 'closing' };

export function isWindowMode(value: unknown): value is WindowMode {
  return (WINDOW_MODES as readonly unknown[]).includes(value);
}

export function isWindowCommand(value: unknown): value is WindowCommand {
  if (typeof value !== 'object' || value === null) return false;
  const { type, mode, percent, on } = value as Record<string, unknown>;
  switch (type) {
    case 'mode':
      return isWindowMode(mode);
    case 'zoom':
      return (ZOOMS as readonly unknown[]).includes(percent);
    case 'hold':
      return typeof on === 'boolean';
    case 'state':
    case 'minimize':
    case 'maximize':
    case 'attention':
    case 'stay':
    case 'close':
    case 'quit':
      return true;
    default:
      return false;
  }
}
