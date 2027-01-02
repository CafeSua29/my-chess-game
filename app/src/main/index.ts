import { execFile } from 'node:child_process';
import path from 'node:path';
import { promisify } from 'node:util';
import { app, BrowserWindow, clipboard, ClipboardItem, ipcMain, Menu, net } from 'electron';
import {
  type EngineId,
  type EngineStatus,
  PIKAFISH,
  STOCKFISH,
  isEngineCommand,
  stockfishBuild,
} from '../shared/engine';
import {
  APP_EVENT_CHANNEL,
  COPY_IMAGE_CHANNEL,
  ENGINE_COMMAND_CHANNEL,
  HOST_REQUEST_CHANNEL,
  LADDER_COMMAND_CHANNEL,
  NET_COMMAND_CHANNEL,
  NET_MESSAGE_CHANNEL,
  ONLINE_COMMAND_CHANNEL,
  REMOTE_REQUEST_CHANNEL,
  TAKE_IMAGE_CHANNEL,
  WINDOW_COMMAND_CHANNEL,
  readRect,
  scaleRect,
} from '../shared/ipc';
import type { AppEvent, NetCommand, NetMessage, OnlineReply } from '../shared/online';
import type { LadderReply } from '../shared/ladder';
import type { Response } from '../shared/protocol/index';
import { LEAST_PAGE, type WindowState, isWindowCommand } from '../shared/window';
import windowIcon from '../../build/icons/256x256.png?asset';
import { Backend, opensNet } from './backend';
import { hostProcess } from './host-process';
import { fileStore, systemBox } from './ladder/files';
import { netConfig } from './online';
import {
  bundledPikafish,
  bundledStockfish,
  cleanDevHostCopies,
  otherPikafish,
  otherStockfish,
  PIKAFISH_NAME,
  pikafishFolder,
  resolveHostPaths,
  STOCKFISH_NAME,
  stockfishFolder,
} from './paths';
import { EngineInstaller } from './pikafish';
import { GameWindow, openingPlace, ownBar } from './window/game-window';

// Tests run two copies of the app side by side; each needs its own profile folder.
if (process.env.FOG_CHESS_USER_DATA) app.setPath('userData', path.resolve(process.env.FOG_CHESS_USER_DATA));
// WebRTC hides local addresses behind mDNS names by default; two players on one network (or two
// copies on one machine) then often fail to reach each other. The other player learns these
// addresses anyway once connected.
app.commandLine.appendSwitch('disable-features', 'WebRtcHideLocalIpsWithMdns');

let gameWindow: BrowserWindow | null = null;
/** What the game page may do with its window. */
let frame: GameWindow | null = null;
let netWindow: BrowserWindow | null = null;
/** Commands sent before the network page finished loading. */
let netQueue: NetCommand[] | null = null;

function emit(event: AppEvent): void {
  // The player may be doing something else while the app looks for an opponent.
  if (event.type === 'ladder' && event.event.type === 'match') frame?.attention();
  if (gameWindow && !gameWindow.isDestroyed()) gameWindow.webContents.send(APP_EVENT_CHANNEL, event);
}

/** What every engine the player may download is got with; chess-host takes it out of its archive. */
const getting = (engine: EngineId) => ({
  // Of Chromium: it knows the proxy of the system.
  fetch: (url: string, signal: AbortSignal) => net.fetch(url, { signal }),
  unpack: async (archive: string, folder: string): Promise<void> => {
    await promisify(execFile)(resolveHostPaths().binary, [`--install-${engine}`, archive, '--into', folder], {
      windowsHide: true,
      timeout: 180_000,
    });
  },
  onStatus: (status: EngineStatus) => emit({ type: 'engine', engine, status }),
});

const pikafish = new EngineInstaller({
  release: PIKAFISH,
  folder: pikafishFolder(),
  binary: PIKAFISH_NAME,
  elsewhere: otherPikafish(),
  bundled: bundledPikafish(),
  ...getting('pikafish'),
});

/** Stockfish has one archive for each kind of computer; none where there is no official build.
 * The download is only for a copy of the app that came without the engine. */
const stockfishArchive = stockfishBuild(process.platform, process.arch);
const stockfish = stockfishArchive
  ? new EngineInstaller({
      release: { ...stockfishArchive, notice: STOCKFISH.notice },
      folder: stockfishFolder(),
      binary: STOCKFISH_NAME,
      elsewhere: otherStockfish(),
      bundled: bundledStockfish(),
      ...getting('stockfish'),
    })
  : null;

const backend = new Backend({
  openHost: hostProcess(() => ({
    ...resolveHostPaths(),
    pikafish: pikafish.places,
    stockfish: stockfish?.places ?? otherStockfish(),
  })),
  store: (name) => fileStore(path.join(app.getPath('userData'), 'ladder', `${name}.json`)),
  box: systemBox,
  sendToNet,
  config: () => netConfig(process.env),
  emit,
  // Two copies of the app may run; only one of them at a time has the account.
  alone: () => app.requestSingleInstanceLock(),
});

const securePreferences = (preload: string): Electron.WebPreferences => ({
  preload: path.join(__dirname, `../preload/${preload}`),
  contextIsolation: true,
  nodeIntegration: false,
  sandbox: true,
});

/** Loads a page of the renderer bundle: from the dev server while "electron-vite dev" runs. */
function loadPage(window: BrowserWindow, page: string): void {
  // electron-vite sets this variable to the dev server address while "electron-vite dev" runs.
  const devServerUrl = process.env.ELECTRON_RENDERER_URL;
  if (!app.isPackaged && devServerUrl) {
    void window.loadURL(`${devServerUrl}/${page}`);
  } else {
    void window.loadFile(path.join(__dirname, `../renderer/${page}`));
  }
}

function lockDown(window: BrowserWindow): void {
  // The app is local pages only: no popups, no navigation away from them.
  window.webContents.setWindowOpenHandler(() => ({ action: 'deny' }));
  // (A reload of the current page is allowed: the dev server uses it for full reloads.)
  window.webContents.on('will-navigate', (event, url) => {
    if (url !== window.webContents.getURL()) event.preventDefault();
  });
}

function createGameWindow(): void {
  const store = fileStore(path.join(app.getPath('userData'), 'window.json'));
  const { place, maximized } = openingPlace(store);
  const window = new BrowserWindow({
    width: 1320,
    height: 860,
    ...place,
    minWidth: LEAST_PAGE.width,
    minHeight: LEAST_PAGE.height,
    show: false,
    // The border cannot be taken off later, for the borderless mode: where there is one, the page draws
    // the title bar (roadmap 53).
    frame: !ownBar,
    autoHideMenuBar: true,
    title: 'Fog Chess',
    backgroundColor: '#302e2b',
    // Windows takes the icon out of the program; an AppImage has nothing on the desktop to take it from.
    ...(process.platform === 'linux' ? { icon: windowIcon } : {}),
    webPreferences: securePreferences('index.js'),
  });
  gameWindow = window;
  // Shows the window, once the page has said in which mode.
  frame = new GameWindow(window, maximized, store, (event) => emit({ type: 'window', event }));
  window.on('closed', () => {
    gameWindow = null;
    frame = null;
    // The hidden network window would keep the app running.
    if (netWindow && !netWindow.isDestroyed()) netWindow.destroy();
  });
  lockDown(window);
  loadPage(window, 'index.html');
}

/** The hidden window that runs the WebSocket and WebRTC connections; created on first use. */
function sendToNet(command: NetCommand): void {
  if (!netWindow || netWindow.isDestroyed()) {
    if (!opensNet(command)) return;
    // Never shown: without this Chromium would slow its timers down (to one a minute in the end), and
    // the pings that keep a room alive would come too late.
    const window = new BrowserWindow({
      show: false,
      webPreferences: { ...securePreferences('net.js'), backgroundThrottling: false },
    });
    netWindow = window;
    netQueue = [];
    lockDown(window);
    window.webContents.once('did-finish-load', () => {
      const queued = netQueue ?? [];
      netQueue = null;
      for (const entry of queued) window.webContents.send(NET_COMMAND_CHANNEL, entry);
    });
    window.on('closed', () => {
      if (netWindow === window) netWindow = null;
    });
    loadPage(window, 'net.html');
  }
  if (netQueue) netQueue.push(command);
  else netWindow.webContents.send(NET_COMMAND_CHANNEL, command);
}

ipcMain.handle(HOST_REQUEST_CHANNEL, async (event, request: unknown): Promise<Response> => {
  if (event.sender !== gameWindow?.webContents) return { type: 'Error', message: 'not allowed' };
  return backend.request(request);
});

ipcMain.handle(REMOTE_REQUEST_CHANNEL, async (event, request: unknown): Promise<Response> => {
  if (event.sender !== gameWindow?.webContents) return { type: 'Error', message: 'not allowed' };
  return backend.remote(request);
});

ipcMain.handle(ONLINE_COMMAND_CHANNEL, async (event, command: unknown): Promise<OnlineReply> => {
  if (event.sender !== gameWindow?.webContents) return { ok: false, message: 'not allowed' };
  return backend.online(command);
});

ipcMain.handle(LADDER_COMMAND_CHANNEL, async (event, command: unknown): Promise<LadderReply> => {
  if (event.sender !== gameWindow?.webContents) return { ok: false, message: 'not allowed' };
  return backend.ladder(command);
});

ipcMain.handle(ENGINE_COMMAND_CHANNEL, (event, command: unknown): EngineStatus => {
  if (event.sender !== gameWindow?.webContents || !isEngineCommand(command)) return { state: 'absent' };
  if (command.engine !== 'stockfish') return pikafish.command(command);
  return stockfish ? stockfish.command(command) : { state: 'absent', unsupported: true };
});

/** A picture of the part of the game window that `part` (a `PageRect`) names; null when it names none. */
async function takeImage(sender: Electron.WebContents, part: unknown): Promise<Electron.NativeImage | null> {
  if (!gameWindow || sender !== gameWindow.webContents) return null;
  const [width, height] = gameWindow.getContentSize();
  // The page measures in its own pixels, which the zoom makes larger or smaller than those of the window.
  const zoom = sender.getZoomFactor();
  const asked = readRect(part, { width: width / zoom, height: height / zoom });
  const rect = asked && scaleRect(asked, zoom, { width, height });
  if (!rect) return null;
  try {
    const image = await sender.capturePage(rect);
    return image.isEmpty() ? null : image;
  } catch {
    return null;
  }
}

ipcMain.handle(TAKE_IMAGE_CHANNEL, async (event, part: unknown): Promise<Uint8Array | null> => {
  const image = await takeImage(event.sender, part);
  return image && new Uint8Array(image.toPNG());
});

ipcMain.handle(COPY_IMAGE_CHANNEL, async (event, part: unknown): Promise<boolean> => {
  const image = await takeImage(event.sender, part);
  if (!image) return false;
  try {
    await clipboard.write([
      new ClipboardItem({ 'image/png': new Blob([new Uint8Array(image.toPNG())], { type: 'image/png' }) }),
    ]);
    return true;
  } catch {
    return false;
  }
});

ipcMain.handle(WINDOW_COMMAND_CHANNEL, (event, command: unknown): WindowState | null => {
  if (!frame || event.sender !== gameWindow?.webContents || !isWindowCommand(command)) return null;
  return frame.command(command);
});

ipcMain.on(NET_MESSAGE_CHANNEL, (event, message: NetMessage) => {
  if (!netWindow || event.sender !== netWindow.webContents) return;
  backend.onNetMessage(message);
});

app.on('window-all-closed', () => {
  backend.dispose();
  app.quit();
});

/** The menu of Electron takes keys the game uses (F11, Ctrl and +) or should not have (Ctrl+R throws the
 * page away, Ctrl+W closes it). While the app is made, the tools for that stay. */
function setMenu(): void {
  const tools: Electron.MenuItemConstructorOptions[] = app.isPackaged
    ? []
    : [{ label: 'Dev', submenu: [{ role: 'reload' }, { role: 'forceReload' }, { role: 'toggleDevTools' }] }];
  // On a Mac the menu is always there, and is what makes copying, pasting and quitting work.
  const system: Electron.MenuItemConstructorOptions[] =
    process.platform === 'darwin' ? [{ role: 'appMenu' }, { role: 'editMenu' }, { role: 'windowMenu' }] : [];
  const items = [...system, ...tools];
  Menu.setApplicationMenu(items.length > 0 ? Menu.buildFromTemplate(items) : null);
}

void app.whenReady().then(() => {
  cleanDevHostCopies();
  setMenu();
  createGameWindow();
});
