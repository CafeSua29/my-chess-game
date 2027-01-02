// How the game window changes between a window, borderless and the full screen (roadmap 53). The border
// of the system cannot be put on or taken off while a window is open, so on Windows it never has one and
// the page draws the title bar.
import type { BrowserWindow, Rectangle } from 'electron';
import type { WindowMode } from '../../shared/window';

/** What the modes use of a window; the tests have one of their own. */
export type ModeWindow = Pick<
  BrowserWindow,
  | 'getBounds'
  | 'getNormalBounds'
  | 'setBounds'
  | 'isMaximized'
  | 'maximize'
  | 'unmaximize'
  | 'isFullScreen'
  | 'setFullScreen'
  | 'setResizable'
>;

/** Where the window stands when it is one. */
export interface Place {
  bounds: Rectangle;
  maximized: boolean;
}

export class WindowModes {
  mode: WindowMode = 'windowed';
  /** Where the window was when it stopped being one. */
  private left: Place;

  /** `screenAt` tells the whole screen (the task bar too) an area lies on. `toMaximize`: the window is to
   * open maximized, but is not yet, as maximizing a hidden window would show it. */
  constructor(
    private readonly window: ModeWindow,
    private readonly screenAt: (area: Rectangle) => Rectangle,
    private toMaximize = false,
  ) {
    this.left = this.now();
  }

  private now(): Place {
    return { bounds: this.window.getNormalBounds(), maximized: this.toMaximize || this.window.isMaximized() };
  }

  /** The window is about to be shown for the first time. */
  opened(): void {
    if (this.mode === 'windowed' && this.toMaximize) this.window.maximize();
    this.toMaximize = false;
  }

  /** Where the window stands, or will stand once it is one again. */
  place(): Place {
    return this.mode === 'windowed' ? this.now() : this.left;
  }

  set(mode: WindowMode): void {
    if (mode === this.mode) return;
    // The screen the window is on now, before it goes back to its old place.
    const area = this.window.getBounds();
    this.leave();
    this.mode = mode;
    this.enter(area);
  }

  private leave(): void {
    switch (this.mode) {
      case 'windowed':
        this.left = this.now();
        this.toMaximize = false;
        if (this.window.isMaximized()) this.window.unmaximize();
        break;
      case 'borderless':
        this.window.setResizable(true);
        break;
      case 'fullscreen':
        this.window.setFullScreen(false);
        break;
    }
  }

  private enter(area: Rectangle): void {
    switch (this.mode) {
      case 'windowed':
        this.window.setBounds(this.left.bounds);
        if (this.left.maximized) this.window.maximize();
        break;
      case 'borderless':
        this.window.setBounds(this.screenAt(area));
        // Dragging an edge would uncover the desktop.
        this.window.setResizable(false);
        break;
      case 'fullscreen':
        this.window.setFullScreen(true);
        break;
    }
  }

  /** A screen changed its size or went away: a borderless window covers what is there now. */
  screensChanged(): void {
    if (this.mode === 'borderless') this.window.setBounds(this.screenAt(this.window.getBounds()));
  }

  /** The window came to the full screen or left it; true when the system did that by itself. */
  fullScreenChanged(): boolean {
    const full = this.window.isFullScreen();
    if (full && this.mode === 'windowed') this.mode = 'fullscreen';
    else if (!full && this.mode === 'fullscreen') this.mode = 'windowed';
    else return false;
    return true;
  }
}

/** Closing the window: at once, or only after the page asked the player. */
export class CloseGuard {
  private held = false;
  private asked = false;

  hold(on: boolean): void {
    this.held = on;
    if (!on) this.asked = false;
  }

  /** The player was asked and stays. */
  stay(): void {
    this.asked = false;
  }

  /** The window is about to close; true when the player has to be asked instead. Whoever closes it once
   * more while the question is open means it, and a page that hangs cannot keep its window open. */
  asks(): boolean {
    if (!this.held || this.asked) return false;
    this.asked = true;
    return true;
  }
}
