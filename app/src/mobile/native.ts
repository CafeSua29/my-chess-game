// What the native side of the phone apps does for the page: android/app/src/main/java/com/fogchess/app
// and ios/App/App hold the two implementations of this plugin.
import { type PluginListenerHandle, registerPlugin } from '@capacitor/core';
import type { PageRect } from '../shared/ipc';

export interface NativePlugin {
  /**
   * What stands for the environment variables of a computer: a test sets some, no player does. The first
   * call of the page: a listener added before it is answered may be forgotten by Android.
   */
  environment(): Promise<Record<string, string>>;

  /** Starts chess-host, as the `run`th of this page; one that still runs is ended. */
  openHost(options: { run: number }): Promise<void>;
  /** A line of JSON for the host that runs. */
  sendToHost(options: { line: string }): Promise<void>;
  closeHost(): Promise<void>;
  /** A line of the host. */
  addListener(event: 'line', listener: (said: { run: number; line: string }) => void): Promise<PluginListenerHandle>;
  /** The host stopped. */
  addListener(event: 'gone', listener: (said: { run: number; reason: string }) => void): Promise<PluginListenerHandle>;

  /** A small file only this app can read; `text` is absent when there is none. */
  readFile(options: { name: string }): Promise<{ text?: string }>;
  /** Writes it whole or not at all. Without `text` it is removed. */
  writeFile(options: { name: string; text?: string }): Promise<void>;

  /** A picture of a part of the page as PNG, base64. */
  takeImage(options: PageRect): Promise<{ png: string }>;
  /** Puts such a picture on the clipboard. */
  copyImage(options: PageRect): Promise<void>;
  /** Lets the player send a file to another app or keep it; `data` is base64. */
  shareFile(options: { name: string; type: string; data: string }): Promise<void>;
}

export const native = registerPlugin<NativePlugin>('FogChess');
