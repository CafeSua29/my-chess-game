// The app for phones. Here the page of the game does itself what Electron's main process does on a
// computer (main/index.ts): it makes `window.chess` and then starts the same page on it.
import { App } from '@capacitor/app';
import { Capacitor } from '@capacitor/core';
import { Backend } from '../main/backend';
import { netConfig } from '../main/online';
import type { ChessApi } from '../preload/api';
import type { AppEvent } from '../shared/online';
import type { WindowState } from '../shared/window';
import { phoneHost } from './host';
import { native } from './native';
import { netFrame } from './net-frame';
import { openBox, phoneStore } from './store';

const isAndroid = Capacitor.getPlatform() === 'android';

/** The whole screen, always: nothing of it is for the player to arrange. An app of iOS does not end itself. */
const SCREEN: WindowState = {
  mode: 'fullscreen',
  modes: [],
  ownBar: false,
  maximized: false,
  zoom: 100,
  quits: isAndroid,
};

const fromBase64 = (text: string): Uint8Array => Uint8Array.from(atob(text), (letter) => letter.charCodeAt(0));

/** The bytes of `blob` in base64. */
function toBase64(blob: Blob): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(String(reader.result).replace(/^[^,]*,/, ''));
    reader.onerror = () => reject(reader.error ?? new Error('unreadable'));
    reader.readAsDataURL(blob);
  });
}

async function bridge(): Promise<ChessApi> {
  const listeners = new Set<(event: AppEvent) => void>();
  const env = await native.environment();
  const [openHost, account, players] = await Promise.all([
    phoneHost(),
    phoneStore('account.json'),
    phoneStore('players.json'),
  ]);
  const backend: Backend = new Backend({
    openHost,
    store: (name) => ({ account, players })[name],
    box: openBox,
    sendToNet: netFrame((message) => backend.onNetMessage(message)),
    config: () => netConfig(env),
    emit: (event) => {
      for (const listener of listeners) listener(event);
    },
    // A phone runs an app once.
    alone: () => true,
  });
  return {
    request: (request) => backend.request(request),
    remote: (request) => backend.remote(request),
    online: (command) => backend.online(command),
    ladder: (command) => backend.ladder(command),
    copyImage: (rect) =>
      native.copyImage(rect).then(
        () => true,
        () => false,
      ),
    takeImage: (rect) =>
      native.takeImage(rect).then(
        ({ png }) => fromBase64(png),
        () => null,
      ),
    // The app brings the engines where a program may start others: on Android.
    engine: async () => (isAndroid ? { state: 'ready', bundled: true } : { state: 'absent', unsupported: true }),
    window: async (command) => {
      if (isAndroid && (command.type === 'quit' || command.type === 'close')) await App.exitApp();
      return SCREEN;
    },
    onEvent: (listener) => {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    saveFile: async (name, file) => native.shareFile({ name, type: file.type, data: await toBase64(file) }),
  };
}

/** The back button of Android is the Esc key: it lets go of what is picked up, closes what is open, and
 * opens the menu, where the app can be left. */
function hearBackButton(): void {
  void App.addListener('backButton', () => {
    const target = document.activeElement ?? document.body;
    target.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }));
  });
}

window.chess = await bridge();
if (isAndroid) hearBackButton();
await import('../renderer/src/main');
