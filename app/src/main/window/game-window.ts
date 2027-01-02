// The game window as main sees it (roadmap 53): its modes, its place, its zoom and whether it may close.
import { type BrowserWindow, app, screen } from 'electron';
import { type WindowCommand, type WindowEvent, type WindowState, fitZoom, modeOn, modesOn } from '../../shared/window';
import type { Store } from '../ladder/book';
import { CloseGuard, WindowModes } from './modes';
import { fitPlace } from './place';

/** The page says how the window is to look before it is shown; one that does not is shown all the same,
 * so that its trouble is seen. */
const SHOW_ANYWAY_MS = 5_000;

/** Only Windows gets a title bar of the page: the other systems have no borderless mode here, and keep
 * the border and the buttons their desktops give every window. */
export const ownBar = process.platform === 'win32';

/** Where the window opens; empty for the middle of the main screen. */
export function openingPlace(store: Store): { place: Partial<Electron.Rectangle>; maximized: boolean } {
  const place = fitPlace(
    store.load(),
    screen.getAllDisplays().map((display) => display.workArea),
  );
  return { place: place?.bounds ?? {}, maximized: place?.maximized ?? false };
}

export class GameWindow {
  private readonly modes: WindowModes;
  private readonly guard = new CloseGuard();
  private wanted = 100;
  private painted = false;
  private told = false;
  private quitting = false;
  private flashing = false;

  constructor(
    private readonly window: BrowserWindow,
    maximized: boolean,
    private readonly store: Store,
    private readonly emit: (event: WindowEvent) => void,
  ) {
    this.modes = new WindowModes(window, (area) => screen.getDisplayMatching(area).bounds, maximized);
    const screensChanged = (): void => this.modes.screensChanged();
    const beforeQuit = (): void => {
      this.quitting = true;
    };
    screen.on('display-metrics-changed', screensChanged);
    screen.on('display-removed', screensChanged);
    app.on('before-quit', beforeQuit);
    const anyway = setTimeout(() => {
      this.painted = true;
      this.told = true;
      this.show();
    }, SHOW_ANYWAY_MS);

    window.once('ready-to-show', () => {
      this.painted = true;
      this.show();
    });
    window.on('resize', () => this.zoom());
    window.on('maximize', () => this.tell());
    window.on('unmaximize', () => this.tell());
    const fullScreenChanged = (): void => {
      if (this.modes.fullScreenChanged()) this.emit({ type: 'mode', mode: this.modes.mode });
      this.tell();
    };
    window.on('enter-full-screen', fullScreenChanged);
    window.on('leave-full-screen', fullScreenChanged);
    window.on('close', (event) => {
      if (!this.quitting && this.guard.asks()) {
        event.preventDefault();
        if (window.isMinimized()) window.restore();
        this.emit({ type: 'closing' });
        return;
      }
      this.keepPlace();
    });
    window.once('closed', () => {
      clearTimeout(anyway);
      screen.off('display-metrics-changed', screensChanged);
      screen.off('display-removed', screensChanged);
      app.off('before-quit', beforeQuit);
    });
  }

  command(command: WindowCommand): WindowState {
    const { window } = this;
    switch (command.type) {
      case 'mode':
        this.modes.set(modeOn(process.platform, command.mode));
        this.told = true;
        this.show();
        this.zoom();
        break;
      case 'zoom':
        this.wanted = command.percent;
        this.zoom();
        break;
      case 'minimize':
        window.minimize();
        break;
      case 'maximize':
        if (this.modes.mode !== 'windowed') break;
        if (window.isMaximized()) window.unmaximize();
        else window.maximize();
        break;
      case 'attention':
        this.attention();
        break;
      case 'hold':
        this.guard.hold(command.on);
        break;
      case 'stay':
        this.guard.stay();
        break;
      case 'close':
        setImmediate(() => {
          if (!window.isDestroyed()) window.close();
        });
        break;
      case 'quit':
        // After the answer: it is about a window that is still there.
        setImmediate(() => app.quit());
        break;
      case 'state':
        break;
    }
    return this.state();
  }

  /** The task bar says that something happened, until the player looks. */
  attention(): void {
    const { window } = this;
    if (window.isFocused() || this.flashing) return;
    this.flashing = true;
    window.flashFrame(true);
    window.once('focus', () => {
      this.flashing = false;
      window.flashFrame(false);
    });
  }

  private state(): WindowState {
    return {
      mode: this.modes.mode,
      modes: modesOn(process.platform),
      ownBar,
      maximized: this.window.isMaximized(),
      zoom: Math.round(this.window.webContents.getZoomFactor() * 100),
      quits: true,
    };
  }

  private tell(): void {
    this.emit({ type: 'state', state: this.state() });
  }

  private show(): void {
    if (!this.painted || !this.told || this.window.isVisible()) return;
    this.modes.opened();
    this.window.show();
  }

  /** Draws the page as large as it was asked for, or as the window has room for. */
  private zoom(): void {
    const [width, height] = this.window.getContentSize();
    const factor = fitZoom(this.wanted, { width, height }) / 100;
    if (Math.abs(this.window.webContents.getZoomFactor() - factor) < 0.001) return;
    this.window.webContents.setZoomFactor(factor);
    this.tell();
  }

  private keepPlace(): void {
    try {
      this.store.save(this.modes.place());
    } catch (error) {
      // A full disk: the window opens in the middle next time.
      console.error('the place of the window was not saved:', error);
    }
  }
}
