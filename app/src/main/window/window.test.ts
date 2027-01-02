import type { Rectangle } from 'electron';
import { describe, expect, it } from 'vitest';
import { fitZoom, isWindowCommand, modeOn, modesOn, nextZoom } from '../../shared/window';
import { scaleRect } from '../../shared/ipc';
import { CloseGuard, type ModeWindow, WindowModes } from './modes';
import { fitPlace } from './place';

const SCREENS: Rectangle[] = [
  { x: 0, y: 0, width: 1920, height: 1080 },
  { x: 1920, y: 0, width: 2560, height: 1440 },
];
const screenAt = (area: Rectangle): Rectangle => SCREENS[area.x >= 1920 ? 1 : 0];
const START: Rectangle = { x: 100, y: 80, width: 1320, height: 860 };

/** Keeps its size as Windows does: neither maximizing nor the full screen touch the normal bounds. */
class FakeWindow implements ModeWindow {
  normal = START;
  maximized = false;
  full = false;
  resizable = true;
  getNormalBounds = (): Rectangle => this.normal;
  getBounds = (): Rectangle => (this.maximized || this.full ? screenAt(this.normal) : this.normal);
  setBounds = (bounds: Partial<Rectangle>): void => {
    this.normal = { ...this.normal, ...bounds };
  };
  isMaximized = (): boolean => this.maximized;
  maximize = (): void => {
    this.maximized = true;
  };
  unmaximize = (): void => {
    this.maximized = false;
  };
  isFullScreen = (): boolean => this.full;
  setFullScreen = (on: boolean): void => {
    this.full = on;
  };
  setResizable = (on: boolean): void => {
    this.resizable = on;
  };
}

describe('WindowModes', () => {
  it('covers the screen without a border, and goes back to where the window was', () => {
    const window = new FakeWindow();
    const modes = new WindowModes(window, screenAt);
    modes.set('borderless');
    expect(window.getBounds()).toEqual(SCREENS[0]);
    expect(window.resizable).toBe(false);
    // What is remembered for the next start is the window, not the screen it covers.
    expect(modes.place()).toEqual({ bounds: START, maximized: false });
    modes.set('windowed');
    expect(window.getBounds()).toEqual(START);
    expect(window.resizable).toBe(true);
  });

  it('covers the screen the window is on, and maximizes it again afterwards', () => {
    const window = new FakeWindow();
    window.normal = { ...START, x: 2100 };
    window.maximized = true;
    const modes = new WindowModes(window, screenAt);
    modes.set('borderless');
    expect(window.maximized).toBe(false);
    expect(window.getBounds()).toEqual(SCREENS[1]);
    expect(modes.place()).toEqual({ bounds: { ...START, x: 2100 }, maximized: true });
    modes.set('windowed');
    expect(window.maximized).toBe(true);
    expect(window.normal).toEqual({ ...START, x: 2100 });
  });

  it('leaves nothing of one covering mode in the other', () => {
    const window = new FakeWindow();
    const modes = new WindowModes(window, screenAt);
    modes.set('fullscreen');
    expect(window.full).toBe(true);
    modes.set('borderless');
    expect(window.full).toBe(false);
    expect(window.getBounds()).toEqual(SCREENS[0]);
    modes.set('fullscreen');
    expect([window.full, window.resizable]).toEqual([true, true]);
    modes.set('windowed');
    expect(window.full).toBe(false);
    expect(window.getBounds()).toEqual(START);
  });

  it('does not touch a window that is in the mode already', () => {
    const window = new FakeWindow();
    const modes = new WindowModes(window, screenAt);
    window.normal = { ...START, x: 300 };
    modes.set('windowed');
    expect(window.getBounds()).toEqual({ ...START, x: 300 });
    expect(modes.place().bounds.x).toBe(300);
  });

  it('covers the screen again when it changes, in the borderless mode only', () => {
    const window = new FakeWindow();
    let now = SCREENS[0];
    const modes = new WindowModes(window, () => now);
    now = { x: 0, y: 0, width: 1280, height: 720 };
    modes.screensChanged();
    expect(window.getBounds()).toEqual(START);
    modes.set('borderless');
    now = SCREENS[0];
    modes.screensChanged();
    expect(window.getBounds()).toEqual(SCREENS[0]);
  });

  it('follows a system that changes the full screen by itself', () => {
    const window = new FakeWindow();
    const modes = new WindowModes(window, screenAt);
    window.full = true;
    expect(modes.fullScreenChanged()).toBe(true);
    expect(modes.mode).toBe('fullscreen');
    window.full = false;
    expect(modes.fullScreenChanged()).toBe(true);
    expect(modes.mode).toBe('windowed');
    // The late word of a change this app made says nothing new.
    modes.set('borderless');
    expect(modes.fullScreenChanged()).toBe(false);
    expect(modes.mode).toBe('borderless');
  });

  it('opens maximized only once it is shown, whatever the first mode is', () => {
    const plain = new FakeWindow();
    const first = new WindowModes(plain, screenAt, true);
    expect(plain.maximized).toBe(false);
    first.opened();
    expect(plain.maximized).toBe(true);

    const covering = new FakeWindow();
    const second = new WindowModes(covering, screenAt, true);
    second.set('borderless');
    second.opened();
    expect(covering.maximized).toBe(false);
    expect(second.place()).toEqual({ bounds: START, maximized: true });
    second.set('windowed');
    expect(covering.maximized).toBe(true);
  });
});

describe('CloseGuard', () => {
  it('asks once while something would be lost', () => {
    const guard = new CloseGuard();
    expect(guard.asks()).toBe(false);
    guard.hold(true);
    expect(guard.asks()).toBe(true);
    // Closed again with the question open, or by a page that hangs: it closes.
    expect(guard.asks()).toBe(false);
    guard.stay();
    expect(guard.asks()).toBe(true);
    guard.hold(false);
    expect(guard.asks()).toBe(false);
    guard.hold(true);
    expect(guard.asks()).toBe(true);
  });
});

describe('fitPlace', () => {
  const areas = [{ x: 0, y: 0, width: 1920, height: 1040 }];

  it('gives back a window that is still on a screen', () => {
    expect(fitPlace({ bounds: START, maximized: true }, areas)).toEqual({ bounds: START, maximized: true });
    // Half outside is where the player put it; its title bar can be reached.
    expect(fitPlace({ bounds: { ...START, x: 1700 } }, areas)).toEqual({
      bounds: { ...START, x: 1700 },
      maximized: false,
    });
  });

  it('forgets a window nobody could take hold of', () => {
    expect(fitPlace({ bounds: { ...START, x: 2000 } }, areas)).toBeNull();
    expect(fitPlace({ bounds: { ...START, y: 1035 } }, areas)).toBeNull();
    expect(fitPlace({ bounds: { ...START, y: -200 } }, areas)).toBeNull();
    expect(fitPlace({ bounds: START }, [])).toBeNull();
  });

  it('keeps the size to what the page needs and the screen has', () => {
    expect(fitPlace({ bounds: { ...START, width: 9000, height: 20 } }, areas)?.bounds).toEqual({
      ...START,
      width: 1920,
      height: 640,
    });
  });

  it('ignores a file that says something else', () => {
    for (const saved of [
      undefined,
      null,
      'here',
      {},
      { bounds: null },
      { bounds: { x: 1, y: 2, width: 'wide', height: 3 } },
      { bounds: { ...START, x: 1.5 } },
      { bounds: { ...START, width: 0 } },
    ]) {
      expect(fitPlace(saved, areas)).toBeNull();
    }
  });
});

describe('what the page and main agree on', () => {
  it('has a borderless mode on Windows only', () => {
    expect(modesOn('win32')).toEqual(['windowed', 'borderless', 'fullscreen']);
    expect(modeOn('win32', 'borderless')).toBe('borderless');
    expect(modeOn('linux', 'borderless')).toBe('fullscreen');
    expect(modeOn('linux', 'windowed')).toBe('windowed');
  });

  it('enlarges the page only as far as it fits', () => {
    expect(fitZoom(150, { width: 1920, height: 1080 })).toBe(150);
    expect(fitZoom(200, { width: 1920, height: 1080 })).toBe(168);
    expect(fitZoom(150, { width: 1000, height: 640 })).toBe(100);
    expect(fitZoom(150, { width: 1000, height: 500 })).toBe(100);
    expect(fitZoom(80, { width: 1000, height: 640 })).toBe(80);
  });

  it('steps through the zooms and stops at the ends', () => {
    expect(nextZoom(100, 1)).toBe(110);
    expect(nextZoom(100, -1)).toBe(90);
    expect(nextZoom(200, 1)).toBe(200);
    expect(nextZoom(80, -1)).toBe(80);
    expect(nextZoom(130, -1)).toBe(125);
  });

  it('knows a command from anything else', () => {
    for (const command of [
      { type: 'mode', mode: 'borderless' },
      { type: 'zoom', percent: 125 },
      { type: 'hold', on: false },
      { type: 'close' },
      { type: 'quit' },
    ]) {
      expect(isWindowCommand(command)).toBe(true);
    }
    for (const value of [
      null,
      'quit',
      {},
      { type: 'mode' },
      { type: 'mode', mode: 'toString' },
      { type: 'zoom', percent: 1000 },
      { type: 'hold' },
      { type: 'constructor' },
    ]) {
      expect(isWindowCommand(value)).toBe(false);
    }
  });

  it('finds the part of the window a zoomed page speaks of', () => {
    const size = { width: 1500, height: 900 };
    expect(scaleRect({ x: 10, y: 20, width: 100, height: 50 }, 1.5, size)).toEqual({
      x: 15,
      y: 30,
      width: 150,
      height: 75,
    });
    expect(scaleRect({ x: 10, y: 20, width: 100, height: 50 }, 1, size)).toEqual({
      x: 10,
      y: 20,
      width: 100,
      height: 50,
    });
    expect(scaleRect({ x: 900, y: 0, width: 200, height: 700 }, 1.5, size)).toEqual({
      x: 1350,
      y: 0,
      width: 150,
      height: 900,
    });
  });
});
