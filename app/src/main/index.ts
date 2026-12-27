import { execFile } from 'node:child_process';
import path from 'node:path';
import { promisify } from 'node:util';
import { app, BrowserWindow, clipboard, ClipboardItem, ipcMain, net } from 'electron';
import { type EngineId, type EngineStatus, PIKAFISH, STOCKFISH, isEngineCommand, stockfishBuild } from '../shared/engine';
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
  readRect,
} from '../shared/ipc';
import type { AppEvent, NetCommand, NetMessage } from '../shared/online';
import type { LadderReply } from '../shared/ladder';
import type { Request, Response } from '../shared/protocol';
import { PROTOCOL_VERSION } from '../shared/protocol-version';
import { HostClient } from './host';
import { fileStore, systemBox } from './ladder/files';
import { LadderService, isLadderCommand } from './ladder/service';
import { Online, isOnlineCommand, netConfig } from './online';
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

// Tests run two copies of the app side by side; each needs its own profile folder.
if (process.env.FOG_CHESS_USER_DATA) app.setPath('userData', path.resolve(process.env.FOG_CHESS_USER_DATA));
// WebRTC hides local addresses behind mDNS names by default; two players on one network (or two
// copies on one machine) then often fail to reach each other. The other player learns these
// addresses anyway once connected.
app.commandLine.appendSwitch('disable-features', 'WebRtcHideLocalIpsWithMdns');

let gameWindow: BrowserWindow | null = null;
let netWindow: BrowserWindow | null = null;
/** Commands sent before the network page finished loading. */
let netQueue: NetCommand[] | null = null;

function emit(event: AppEvent): void {
  if (gameWindow && !gameWindow.isDestroyed()) gameWindow.webContents.send(APP_EVENT_CHANNEL, event);
}

/** What every engine the player may download is got with; chess-host takes it out of its archive. */
const getting = (engine: EngineId) => ({
  // Of Chromium: it knows the proxy of the system.
  fetch: (url: string, signal: AbortSignal) => net.fetch(url, { signal }),
  unpack: async (archive: string, folder: string): Promise<void> => {
    await promisify(execFile)(resolveHostPaths().binary, [`--install-${engine}`, archive, '--into', folder], { windowsHide: true, timeout: 180_000 });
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

const host = new HostClient(() => ({ ...resolveHostPaths(), pikafish: pikafish.places, stockfish: stockfish?.places ?? otherStockfish() }), {
  onEvent: (event) => {
    online.onHostSays(event);
    emit({ type: 'host', event });
  },
  onPeerLine: (peer, line) => online.onHostPeerLine(peer, line),
  onGone: () => online.onHostGone(),
});

const ladderFile = (name: string): string => path.join(app.getPath('userData'), 'ladder', name);
const ladder = new LadderService({
  accounts: fileStore(ladderFile('account.json')),
  players: fileStore(ladderFile('players.json')),
  box: systemBox,
  protocol: PROTOCOL_VERSION,
  net: { send: sendToNet },
  brokers: () => netConfig().signal,
  emit: (event) => {
    // The player may be doing something else while the app looks for an opponent.
    if (event.type === 'match' && gameWindow && !gameWindow.isDestroyed() && !gameWindow.isFocused()) {
      const window = gameWindow;
      window.flashFrame(true);
      window.once('focus', () => window.flashFrame(false));
    }
    emit({ type: 'ladder', event });
  },
  // Two copies of the app may run; only one of them at a time has the account.
  alone: () => app.requestSingleInstanceLock(),
});

const online = new Online(host, { send: sendToNet }, emit, () => netConfig(), ladder);

function isRequest(value: unknown): value is Request {
  return typeof value === 'object' && value !== null && typeof (value as { type?: unknown }).type === 'string';
}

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
  const window = new BrowserWindow({
    width: 1320,
    height: 860,
    minWidth: 1000,
    minHeight: 640,
    show: false,
    autoHideMenuBar: true,
    title: 'Fog Chess',
    backgroundColor: '#302e2b',
    webPreferences: securePreferences('index.js'),
  });
  gameWindow = window;
  window.once('ready-to-show', () => window.show());
  window.on('closed', () => {
    gameWindow = null;
    // The hidden network window would keep the app running.
    if (netWindow && !netWindow.isDestroyed()) netWindow.destroy();
  });
  lockDown(window);
  loadPage(window, 'index.html');
}

/** The hidden window that runs the WebSocket and WebRTC connections; created on first use. */
function sendToNet(command: NetCommand): void {
  if (!netWindow || netWindow.isDestroyed()) {
    if (command.type === 'close' || command.type === 'bus-publish' || (command.type === 'bus' && command.topics.length === 0)) return;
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

// Failures are returned as protocol errors, so the renderer has a single way to handle them.
ipcMain.handle(HOST_REQUEST_CHANNEL, async (event, request: unknown): Promise<Response> => {
  if (event.sender !== gameWindow?.webContents) return { type: 'Error', message: 'not allowed' };
  if (!isRequest(request)) return { type: 'Error', message: 'invalid request: expected an object with a string "type"' };
  // Only main may say which guest a request comes from.
  if (request.type === 'PeerLeft') return { type: 'Error', message: 'not allowed' };
  try {
    const response = await host.request(request);
    online.onHostSays(response);
    return response;
  } catch (error) {
    return { type: 'Error', message: error instanceof Error ? error.message : String(error) };
  }
});

ipcMain.handle(REMOTE_REQUEST_CHANNEL, async (event, request: unknown): Promise<Response> => {
  if (event.sender !== gameWindow?.webContents) return { type: 'Error', message: 'not allowed' };
  if (!isRequest(request)) return { type: 'Error', message: 'invalid request: expected an object with a string "type"' };
  return online.remoteRequest(request);
});

ipcMain.handle(ONLINE_COMMAND_CHANNEL, async (event, command: unknown) => {
  if (event.sender !== gameWindow?.webContents) return { ok: false, message: 'not allowed' };
  if (!isOnlineCommand(command)) return { ok: false, message: 'invalid online command' };
  return online.command(command);
});

ipcMain.handle(LADDER_COMMAND_CHANNEL, async (event, command: unknown): Promise<LadderReply> => {
  if (event.sender !== gameWindow?.webContents) return { ok: false, message: 'not allowed' };
  if (!isLadderCommand(command)) return { ok: false, message: 'invalid ladder command' };
  return ladder.command(command);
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
  const rect = readRect(part, { width, height });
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
    await clipboard.write([new ClipboardItem({ 'image/png': new Blob([new Uint8Array(image.toPNG())], { type: 'image/png' }) })]);
    return true;
  } catch {
    return false;
  }
});

ipcMain.on(NET_MESSAGE_CHANNEL, (event, message: NetMessage) => {
  if (!netWindow || event.sender !== netWindow.webContents) return;
  if (message.type === 'bus-state') ladder.onBusState(message.brokers);
  else if (message.type === 'bus-message') ladder.onBusMessage(message.topic, message.text);
  else online.onNetMessage(message);
});

app.on('window-all-closed', () => {
  host.dispose();
  app.quit();
});

void app.whenReady().then(() => {
  cleanDevHostCopies();
  createGameWindow();
});
